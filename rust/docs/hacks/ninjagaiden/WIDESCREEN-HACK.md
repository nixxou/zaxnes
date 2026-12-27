# Ninja Gaiden (USA): the widescreen hack

This document describes completely the modification of *Ninja Gaiden (USA)* that Zaxnes ships as
a built-in hack pack, and of its other builds. The appendices hold the new code and the build
script, which writes every hook after checking the bytes it replaces.

Studied from the disassembly in `ninjagaidenwide/disasm/0xe1f` (`SOURCE.txt`): 0xe1f's ca65
disassembly of the USA build, rebuilt here with our own ca65/ld65 to the ROM's SHA-1. Its
comments were written in part by an AI: the facts used below were checked against the code.

**Partial.** The enemies are not in the margins yet (A2-A6, see section 3): this pack widens the
rooms and brings the aids.

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Ninja Gaiden (USA)*, MMC1 (SLROM), 128 KiB PRG, 128 KiB CHR-ROM |
| Source data (iNES header excluded) | CRC-32 `7C4A72D8` |
| Pack | `ng-widescreen.zxpk` (format 2, NTSC, MMC1) |
| Changes | new code in the zone fantome (`$2000`; the extension's registers and RAM at `$3000`-`$3FFF`), hooks in the fixed bank (`$C000`); nothing in the game's free space, the ROM keeps its size |

## 2. The game

- MMC1: PRG banks 0-6 at `$8000`, bank 7 fixed at `$C000`; vertical mirroring in play.
- The NMI (`$F91A`) copies the sprites, sends the queued packet, sets the scroll and banks, reads
  the pad twice (`JSR read_joy` at `$F9CC`), plays the sounds and sets `nmi_latch`. The play loop
  (`reset_cont`, `$C085`) waits for it (`wait_nmi`, `$F104`), splits the screen at sprite 0, tests
  the pause (`$C091`), runs Ryu, the scroll, the enemies, the lanterns and the weapons.
- A room (`room`, `$6E`) is a strip of columns of 32 pixels: its layout's address is the word at
  `$AC30` + 2 x the room in bank 0, its width in screens less one `$AD20` + room (low 7 bits). A
  column is 6 big blocks from the top. `queue_column` (`$F47E`) draws half a column (16 pixels)
  through the area's pointers in RAM, into bank 1's tables: a big block's four quarters (`$42`:
  top left, bottom left, top right, bottom right), a quarter's four tiles (`$44`, the same
  order), a big block's attribute byte (`$46`). The playfield is nametable rows 8-29, the status
  bar rows 0-7.
- The camera is `stage_x` (`$51`/`$52`), its fraction `scroll_frac` (`$50`).
- The enemies: 8 slots with an 8-bit screen x (`enemy_x`). `spawn_enemies` (`$E560`) makes the
  room's entries when the screen's right column reaches them, at the right edge; the scroll moves
  them (`scroll_right` `$F21C`) and frees one whose x passes 0 (the left edge); their moves,
  touches (`hurt_ryu` `$E144`) and sprites (`draw_enemies` `$F10D`, `draw_sprite` `$F77C`, a piece
  past 255 hidden) are of that screen x.
- `hurt_ryu` takes health (`$65`) by the enemy's kind (`SBC $B560,Y` at `$E1AC`): the only place
  health is taken. A pit (`height` `$F8`) and the timer kill.
- The game's hidden stage select (`pick_area` `$C0E9`) is called by nothing; a stage's exit tile
  (`$E8A0`) fades the music and the screen and loads the next area (`next_area`).

## 3. The hack

- **The margins** are Zaxnes' margin decoder for this game
  (`rust/crates/zax-nes/src/wide_decode/ninjagaiden.rs`): each margin tile is read from the room's
  layout and the area's tables as `queue_column` reads them, at the room column under it (the
  row's left edge on the ring of 64 columns placed near the camera). A row is decoded only when 26
  of its 32 visible tiles are the room's: the status bar, the cut scenes, the title and the act
  cards keep empty margins. Past the room's ends the margins show the backdrop.
- **The frame's settings** (`wide_nmi`, `$F9CC` in place of `JSR read_joy`): the margin asked for
  (the host's, whole tiles, up to 248) and the CPU time, then the game's call.
- **Invincible** (component `invincible`): `SBC $B560,Y` made `SBC #$00` at `$E1AC`: a touch takes
  no health. The knockback stays (Ryu can still be knocked into a pit), and the pits and the timer
  still kill.
- **Smooth scrolling** (component `smooth_scroll`): at the play loop's wait (`$C085`, in place of
  `JSR wait_nmi`), the frame's work done, the camera (`stage_x`, its fraction) is reported.
- **Level select** (component `level_select`): the pause test (`$C091`, in place of `LDA $29 /
  BIT $1E`): paused, Select unpauses and goes to the next area the exit tiles' way (`$E8A0`),
  before the ending's areas (`$13` on).
- **No slowdown** (`no_slowdown`, on): overclock 255. Off, none: the hack's code is a few
  instructions a frame.

Not here yet, for this game: the enemies in the margins (A2) and, with them, asleep enemies
(A3), the attacks limited to 4:3 (A4), the reserve (A6). The game keeps an enemy's x on 8 bits of
the screen, makes it at the right edge and frees it past the left one, and all of its moves,
touches and drawing are of that screen x. Living in the margins needs, as in the Ninja Gaiden III
pack: a 9th bit of x the hack tracks for every slot, the right edge's spawns made ahead by the
margin and the left edge's removal moved out, the behaviour and the touches kept to the original
screen (an enemy outside it put away from Ryu), and the sprites drawn with 16-bit x. Edge spawns
(A5): the game has no generators (the enemies come from the rooms' lists).

## 4. Options and aids

| Key | Bit | Default | What it does |
|---|---|---|---|
| `invincible` | 1 | off | no health lost to enemies and shots |
| `no_slowdown` | 2 | on | extra CPU time each frame (overclock 255): no lag frames |
| `smooth_scroll` | 3 | off | the camera reported to Zaxnes for the smooth scrolling |
| `level_select` | 4 | off | paused, Select: the next area |

With a margin of 0, or every option off, the game is the original (RAM the same after a played
run, section 5).

## 5. Checks

- The model against the nametables: stage 1-1 at its start and walked right (`stage_x` to
  `$028C`, `$035B`): the margins show the street, the buildings and the shops on both sides as
  the game draws them when they scroll in; the one-screen room of stage 1-2 (the bar) has empty
  margins.
- Invincible: Right held through stage 1-1 for 2600 frames: health 16, 2 lives kept (without the
  option: health 9 and a life lost).
- Level select: paused in stage 1-1, Select: stage 1-2 (area 1, room 1) loads.
- Smooth scrolling (`SMOOTHLOG`, stage 1-1 with Right held, 2400 frames, M = 128): 976 moving
  frames, the reported camera the PPU's playfield scroll on all of them (offset 0).
- Parity (margin 0, options off, against the ROM without the pack, 2400 frames from power-on
  through the title into stage 1-1, walking, jumping and slashing): the RAM the same at frames
  800, 1200, 1800 and 2399.
- The other builds (`BUILDS` of `tools/build.py`, each its own pack, the hooks' bytes checked by
  the builder): the USA beta and the European Virtual Console (NTSC) have the USA's code at the
  same places; Ninja Ryuuken Den (Japan) and its Wii and Wii U Virtual Console builds have it
  moved (`read_joy` `$E806` from `$F9B9`, `wait_nmi` `$F0F1`, `hurt_ryu` `$E1A3`, the exit
  `$E88D`); Shadow Warriors (Europe, PAL) too (the NMI's call at `$ECB5` of `read_joy` `$E8A1`,
  `wait_nmi` `$F1A0`, `hurt_ryu` `$E1A9`, the exit `$E928`). The rooms' tables and the area's
  pointers are at the same places in all: one decoder. Japan and Europe played into stage 1-1 at
  M = 128: the margins drawn, health kept.

### A. `src/wide.s`

```asm
; Ninja Gaiden (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates and the extension's RAM). Its registers and RAM are at
; $3000-$3FFF. Talks to the Zaxnes widescreen extension (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The margins are the decoder's (rust/crates/zax-nes/src/wide_decode/ninjagaiden.rs): every room
; read from the game's own layouts in PRG banks 0 and 1.
;
; The enemies are not in the margins yet: the game keeps their x on 8 bits of the screen, makes
; them at its right edge and removes them past its left edge (spawn_enemies $E560, scroll_right
; $F21C); living off the screen needs a 9th bit of x the hack would track for every slot, and
; their moves, their touches and their drawing kept to the original screen (see the hack doc).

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
.ifndef READ_JOY
READ_JOY        = $E819         ; read_joy: the NMI's first call after the scroll and banks
.endif
.ifndef WAIT_NMI
WAIT_NMI        = $F104         ; wait_nmi: the play loop's wait
.endif
SCROLL_FRAC     = $50           ; scroll_frac, stage_x, stage_x_hi: the camera in the room
STAGE_X         = $51
STAGE_X_HI      = $52
PAD_EDGE        = $29           ; buttons newly pressed
PAUSED          = $1E           ; bit 7: paused
AREA            = $6D           ; area
LAST_AREA       = $13           ; the ending's areas
.ifndef EXIT_AREA
EXIT_AREA       = $E8A0         ; an exit tile's way to the next area
.endif
BTN_SELECT      = $20

.segment "CODE"
.org $2000

; The NMI's first read of the pad ($F9CC, in place of JSR $E819): the settings of the frame.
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
    JMP      READ_JOY

; Smooth scrolling (the component smooth_scroll): the play loop's wait for the NMI ($C085, in
; place of JSR $F104), its frame's work done: the camera of the next picture reported.
wide_smooth:
    LDA      STAGE_X
    STA      REPORT + 1
    LDA      STAGE_X_HI
    STA      REPORT + 2
    LDA      SCROLL_FRAC
    STA      REPORT + 3
    LDA      #$03
    STA      REPORT
    JMP      WAIT_NMI

; Level select (the component level_select): the play loop's pause test ($C091, in place of
; LDA $29 / BIT $1E): paused, Select unpauses and goes to the next area the way a stage's exit
; tile does ($E8A0: the music faded, the screen faded out, next_area), up to the last areas
; (the game's ending, $13 on, is left to it). The frame goes on as an unpaused one.
wide_pause:
    LDA      PAD_EDGE
    BIT      PAUSED
    BPL      @done
    AND      #BTN_SELECT
    BEQ      @restore
    LDA      AREA
    CMP      #LAST_AREA
    BCS      @restore
    LDA      #$00
    STA      PAUSED
    JSR      EXIT_AREA
    LDA      #$00
    STA      PAD_EDGE
@restore:
    LDA      PAD_EDGE
    BIT      PAUSED
@done:
    RTS

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the Ninja Gaiden (USA) widescreen hack pack.

Usage: python -I tools/build.py <Ninja Gaiden (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC1 (128 KiB of PRG in 16 KiB banks, the
last fixed at $C000). Each hook carries the game's bytes it replaces, checked by Zaxnes before it
applies them, with checks of the game's code the hack relies on. src/wide.s is assembled (ca65 +
ld65, run through WSL when not on the PATH) for $2000: the zone fantome, which Zaxnes shows to
instruction fetches from power-on, the extension unlocked, its registers and RAM at
$3000-$3FFF. Nothing goes in the game's free space and the ROM keeps its size. The margins are
the decoder's (Zaxnes, wide_decode/ninjagaiden.rs), from the rooms' layouts.
"""

# The builds: the places of the game's code the hack hooks and calls, by the data's CRC-32. The
# USA build, its beta and the European Virtual Console (NTSC) have the same code; the Japanese
# builds (Ninja Ryuuken Den, its Wii and Wii U Virtual Console) and the European one (Shadow
# Warriors, PAL) moved it. The rooms' layouts and the area's pointers are at the same places in
# all (the decoder is the same).
USA = {'nmi': 0xF9CC, 'read_joy': 0xE819, 'wait_nmi': 0xF104, 'hurt': 0xE1AC, 'exit': 0xE8A0}
JAPAN = {'nmi': 0xF9B9, 'read_joy': 0xE806, 'wait_nmi': 0xF0F1, 'hurt': 0xE1A3, 'exit': 0xE88D}
EUROPE = {'nmi': 0xECB5, 'read_joy': 0xE8A1, 'wait_nmi': 0xF1A0, 'hurt': 0xE1A9, 'exit': 0xE928}
BUILDS = {
    0x7C4A72D8: ('Ninja Gaiden (USA) widescreen', 'ntsc', USA),
    0x6EEA1B10: ('Ninja Gaiden (USA) (Beta) widescreen', 'ntsc', USA),
    0x2FE4B645: ('Shadow Warriors (Europe) (Virtual Console) widescreen', 'ntsc', USA),
    0xD7CB398F: ('Ninja Ryuuken Den (Japan) widescreen', 'ntsc', JAPAN),
    0x00EBEB79: ('Ninja Ryuuken Den (Japan) (Wii Virtual Console) widescreen', 'ntsc', JAPAN),
    0x7FBFD559: ('Ninja Gaiden (Japan) (Wii U Virtual Console) widescreen', 'ntsc', JAPAN),
    0x709C9399: ('Shadow Warriors (Europe) widescreen', 'pal', EUROPE),
}
SOURCE_CRC = 0x7C4A72D8         # Ninja Gaiden (USA), data without the header
NAME, REGION, PLACES = BUILDS[SOURCE_CRC]
MAPPERS = (1,)
PRG_BANKS = 8                   # of 16 KiB


def configure(crc):
    """Sets the hooks, checks and aids of the build of data CRC `crc`."""
    global NAME, REGION, PLACES, HOOKS, CHECKS, AIDS
    NAME, REGION, PLACES = BUILDS[crc]
    at = PLACES
    jsr_bytes = lambda target: f'20 {target & 0xFF:02x} {target >> 8:02x}'
    # The NMI's first read of the pad (JSR read_joy): the frame's settings.
    HOOKS = [(at['nmi'], jsr_bytes(at['read_joy']), lambda s: jsr(s['wide_nmi']))]
    # The game's code the hack relies on: (place, length): read_joy, the NMI's go-on after it,
    # wait_nmi, the play loop's go-on after its wait, the pause test's branches after its hook,
    # an exit tile's way to the next area.
    CHECKS = [(at['read_joy'], 0x03), (at['nmi'] + 3, 0x04), (at['wait_nmi'], 0x09),
              (0xC088, 0x06), (0xC095, 0x04), (at['exit'], 0x0B)]
    AIDS = [
        # Invincible: an enemy's or a shot's touch takes no health (hurt_ryu, SBC $B560,Y made
        # SBC #$00); the knockback stays, and so do the pits and the timer.
        ('invincible', 'Invincible (no health lost; pits and the timer still kill)',
         'Invincible (aucune perte de vie ; les trous et le chrono tuent encore)', [
             (at['hurt'], 'f9 60 b5', 'e9 00 ea'),
         ]),
        # Smooth scrolling: the play loop's wait for the NMI (JSR wait_nmi at reset_cont).
        ('smooth_scroll', 'Smooth scrolling (from game RAM)',
         'D\u00e9filement liss\u00e9 (RAM du jeu)', [
             (0xC085, jsr_bytes(at['wait_nmi']), lambda s: jsr(s['wide_smooth'])),
         ]),
        # Level select: the play loop's pause test (LDA $29 / BIT $1E): paused, Select goes to
        # the next area the exit tiles' way.
        ('level_select', 'Level select (pause, then Select: next area)',
         'S\u00e9lecteur de niveau (pause, puis Select : zone suivante)', [
             (0xC091, 'a5 29 24 1e', lambda s: jsr(s['wide_pause'])),
         ]),
    ]
    os.environ['WIDE_DEFINES'] = ','.join(
        f'{name}=${at[key]:04X}' for name, key in
        (('READ_JOY', 'read_joy'), ('WAIT_NMI', 'wait_nmi'), ('EXIT_AREA', 'exit')))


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
    crc = zlib.crc32(data)
    assert crc in BUILDS, 'not a known build of Ninja Gaiden'
    configure(crc)
    if len(sys.argv) > 3 and sys.argv[2] == '--pack':
        pack(data, sys.argv[3])
        return
    sys.exit('usage: build.py <rom> --pack <out.zxpk>')


if __name__ == '__main__':
    main()
```
