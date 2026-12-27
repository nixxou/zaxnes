# TMNT II: The Arcade Game (USA): the widescreen hack

This document describes completely the modification of *Teenage Mutant Ninja Turtles II: The
Arcade Game (USA)* that Zaxnes ships as a built-in hack pack. The appendices hold the new code and
the build script, which writes every hook after checking the bytes it replaces.

Studied from the local disassembly in `tmnt2wide/disasm/zaxnes-local` (`SOURCE.txt`: rebuilt byte
for byte; its `HANDOFF.md` and `ram.inc` are static notes, checked where used: some of their
labels are wrong, section 2 gives the ones the probes confirmed).

**Partial.** The enemies are not in the margins (section 3): this pack widens every stage and
brings the CPU time, the smooth scrolling, the level select and the invincibility.

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Teenage Mutant Ninja Turtles II - The Arcade Game (USA)*, MMC3, 256 KiB PRG, 256 KiB CHR-ROM |
| Source data (iNES header excluded) | CRC-32 `A9217EA2` |
| Pack | `tmnt2-widescreen.zxpk` (format 2, NTSC, MMC3) |
| Changes | new code in the zone fantome (`$2000`; the extension's registers and RAM at `$3000`-`$3FFF`), hooks in the fixed bank (`$C000`-`$FFFF`); nothing in the game's free space |

## 2. The game

- MMC3 in PRG mode 0: the file's 8 KiB banks 30 and 31 fixed at `$C000` and `$E000`; a stage's
  data in banks `n` and `n + 1` at `$8000`/`$A000`, `n` the low five bits of `$E1E3 + stage`
  (`$E1DB` writes `$26` or `$2E`: banks 6/7 or 14/15).
- The game runs whole in its NMI (`$FE0C`): the sprite DMA, the PPU queue (`$0300`), the scroll of
  the status bar, the copy of the camera for the raster split (`$FE47`-`$FE5C`: `$AE`-`$B5` to
  `$0656`-`$065E`), the pad (`$FED9`), the game states (`$D172`, `$3C`: 3 in play, 4 a stage's
  end, 5 the next stage, its step in `$4B`), the sprites. The main loop (`$FDE7`) only stirs the
  random number `$22` (`INC $22`, then `$22 + $1B`), which the enemies read.
- The status bar is rows 0-5 of the nametable; the IRQ at its bottom (`$FA74`) scrolls the
  playfield to `$0659` (pixels) and `$065C` bit 0 (nametable); the playfield does not scroll
  down. The camera is `$B4:$B1` (screen, pixels), its fraction `$AE`.
- A stage (`$42`, 0-11) is a row of screens of 256 pixels: the word at `$ECE8 + 2 x stage` points
  to a 3-byte header (the last byte the number of screens) and a screen number per screen; a
  screen's layout is the word at `$EDD6 + 2 x screen`, 48 bytes: a 32x32 block per byte, 8 to a
  row, 6 rows from nametable row 6. A block is 16 tiles, row by row, at the tile set's word
  `$EEBC + 4 x set` plus 16 x the block; its attribute byte, the four 16x16 quarters as an aligned
  byte, at the word `$EEBE + 4 x set` plus the block; the set is `$EEB0 + stage`. The column
  drawer (`$DE39`-`$DF46`) writes a block's four rows of four tiles; `$DF57` splits its
  attribute byte across two of the nametable's (the stage's rows are half an attribute block
  down).
- The objects (18 slots, `$0400` + field x 18 + slot; the players 0 and 2) have 8-bit screen x
  (`$047E`): each scroll subtracts the camera's step from every object's x and stops it at 0
  (`$F793`, `$F7BC`). Nothing lives off the screen. The players' health is `$0568,X` (at most
  60, the bar a segment per 10, `bank 20 $82B0`); a grab takes 3 every 32 frames (`bank 28
  $8EDF`), the hits their own amounts.
- The pause flag is `$3D`; player 1's buttons pressed this frame `$38`.

## 3. The hack

- **The margins** are Zaxnes' margin decoder for this game
  (`rust/crates/zax-nes/src/wide_decode/tmnt2.rs`): each margin tile is read from the stage's
  screen list, layouts and blocks as the column drawer reads them, at the world column under it
  (the row's left edge on the ring of 64 columns near the camera), with its palette from the
  block's attribute byte. Rows 0-5, the status bar's, keep empty margins; a row of the playfield
  is decoded only when 28 of its 32 visible tiles are the stage's: the title, the menus, the
  turtle select, the cut scenes keep empty margins. Past the stage's first and last screen the
  margins are empty (the backdrop). Checked against the nametables in stage 1: 792 of 792
  visible tiles, 768 of 768 palettes.
- **No CPU code of the widescreen runs each frame.** Every cycle the NMI takes is a cycle less of
  the main loop that stirs `$22`, and an interrupt is taken at the end of the instruction it
  lands in, so code run in the NMI, even of the same length in cycles, moves the random numbers.
  The widescreen runs code once, at the reset (`wide_boot`, `$FDA6` in place of `LDA #$28 /
  STA $2000`, before the wait for the PPU): it asks for a margin of 248 (the extension gives the
  host's when it is less, so the margin follows the host's setting). The path is 28 cycles longer
  than the game's two instructions, four of the wait's polls of `$2002` (7 cycles each): the
  wait ends on the same cycle and the game runs as the original from there. Each aid's code runs
  only while its option is on (and asks for the margin again, for a savestate made without the
  hack).
- **No slowdown** (component `no_slowdown`, on): the NMI's copy of the camera (`$FE47`, `LDX #$00`
  and its loop, 22 bytes) becomes `JSR wide_clock` and a jump to `$FE5D`: overclock 255, then the
  same copy.
- **Smooth scrolling** (component `smooth_scroll`): at the NMI's end (`$FE75`, in place of
  `LDX $1E / LDA #$00`), the frame's work done, the camera of the next frame's playfield is
  reported (`$B1`, `$B4`, the fraction `$AE`).
- **Level select** (component `level_select`): the NMI's pad reading (`$FE69`, in place of
  `JSR $FED9`): paused in play (state 3, `$3D` set), Select ends the stage the way the game does
  once its last enemy is beaten (state 4, step 2): the stage's end, its scene, then the next
  stage (`$D36C`, `INC $42`). After stage 11 it is the ending.
- **Invincible** (component `invincible`): the NMI's call after the pad (`$FE6C`, in place of
  `JSR $D3FD`): the players' health set back to 60 before the frame's logic (player 2's in a game
  for two, `$47`), so no hit nor grab brings it to 0.

Not here, for this game:
- the enemies in the margins (A2), and with them asleep enemies (A3), the attacks limited to 4:3
  (A4), the edge spawns (A5) and the reserve (A6): the objects have 8-bit screen positions,
  moved back by each scroll and stopped at 0 (`$F793`); an object cannot be off the screen. Making
  them live in the margins means 16-bit positions for every object, their collisions, their
  spawns and their sprites, a rework of the whole object system.

## 4. Options and aids

| Key | Bit | Default | What it does |
|---|---|---|---|
| `invincible` | 1 | off | the players' health refilled each frame |
| `no_slowdown` | 2 | on | extra CPU time each frame (overclock 255): no lag frames |
| `smooth_scroll` | 3 | off | the camera reported to Zaxnes for the smooth scrolling |
| `level_select` | 4 | off | paused, Select: the next stage |

With a margin of 0, or every option off, the game is the original: the RAM the same as the ROM's
without the pack after a played run (section 5), `$22` included.

## 5. Checks

- The model against the nametables: stage 1 at the start and walked right: the margins show the
  burning apartment as the game draws it; the status bar, the title and the turtle select have
  empty margins.
- Smooth scrolling (`SMOOTHLOG`, stage 1 with Right held, M = 128): 61 moving frames, the
  reported camera the playfield's scroll on all (offset 0).
- Level select: paused in stage 1, Select: state 4, then 5, then stage 2 (`$42` = 1, April's
  room) in play.
- Invincible: the run in which player 1 loses a life without it (health 0 at frame 600, a life
  lost by 1500) keeps health 60 and both lives.
- Parity (options off, against the ROM without the pack, 5000 frames from power-on through the
  title and the turtle select into stage 1, fighting): the RAM the same at frames 2000, 3000,
  4000 and 4999, at a margin of 0 and of 128. A first version that set the frame's margin in the
  NMI left the random number `$22` behind from frame 1188 (an interrupt landing in its code); the
  reset-only design keeps it.
- Other builds: the Japanese original and the European build are not done yet (A12, at the end).

### A. `src/wide.s`

```asm
; TMNT II: The Arcade Game (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates and the extension's RAM). Its registers and RAM are at
; $3000-$3FFF. Talks to the Zaxnes widescreen extension (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The margins are the decoder's (rust/crates/zax-nes/src/wide_decode/tmnt2.rs): every stage read
; from the game's own screen layouts.
;
; The game runs whole in its NMI ($FE0C) and the IRQs of its raster split; between them the main
; loop ($FDE7) stirs the random number $22, which the enemies read. Every cycle the NMI takes is a
; cycle less of that loop, and an interrupt lands on another cycle when the instructions it
; interrupts differ: code run each frame would change the random numbers. So the widescreen
; itself runs code only at the reset (the margin asked for once, the host's margin then followed
; by the extension); each aid's code runs only while its option is on.

EXT             = $3000
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

.ifndef MAX_MARGIN
MAX_MARGIN      = 248           ; the decoder fills any margin the host offers
.endif

; The game.
READ_JOY        = $FED9         ; the NMI's pad reading
NMI_TASK        = $D3FD         ; the NMI's call after it
HEALTH_P1       = $0568         ; the players' health (objects 0 and 2), at most 60
HEALTH_P2       = $056A
TWO_PLAYERS     = $47
FULL_HEALTH     = $3C
PPU_CTRL        = $2000
GAME_STATE      = $3C           ; 3 in play, 4 a stage's end, 5 the next stage
GAME_STEP       = $4B           ; the state's step (4: 2 once the players stand still)
PAUSED          = $3D
PAD_EDGE        = $38           ; player 1's buttons pressed this frame
CAMERA_FRACTION = $AE           ; the camera: fraction, pixels, screen
CAMERA_X        = $B1
CAMERA_X_HIGH   = $B4
QUEUE_END       = $1E           ; the PPU queue's end

.segment "CODE"
.org $2000

; The reset ($FDA6, in place of LDA #$28 / STA $2000, before the wait for the PPU): the margin
; asked for, the most the decoder fills (the extension gives the host's when it is less). The
; wait polls $2002 every 7 cycles (BIT 4, BPL 3) until the vertical blank; this path takes 28
; cycles more than the game's two instructions (JSR 6, the stores 12, NOPs 6, RTS 6, the two
; NOPs back at $FDA9 4, less the game's 6), four polls exactly: the wait ends on the same cycle,
; and the game runs as without the hack from there.
wide_boot:
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    LDA      #$28
    STA      PPU_CTRL
    NOP
    NOP
    NOP
    RTS

; No slowdown (the component no_slowdown): the NMI's copy of the camera for the raster split
; ($FE47, in place of LDX #$00 and its loop of two rounds to $FE5C; $FE4A then jumps to $FE5D):
; nearly a frame more of CPU time (overclock 255), then the copy.
wide_clock:
    LDA      #$FF
    STA      WIDE_OVERCLOCK
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    LDX      #$00
@copy:
    LDA      CAMERA_FRACTION,X
    STA      $0656,X
    LDA      CAMERA_X,X
    STA      $0659,X
    LDA      CAMERA_X_HIGH,X
    STA      $065C,X
    INX
    CPX      #$02
    BNE      @copy
    RTS

; The level select (the component level_select): the NMI's pad reading ($FE69, in place of
; JSR $FED9): paused in play, Select ends the stage the way the game does once its last enemy is
; beaten (state 4, step 2: the stage's end, then the next stage).
wide_level:
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    LDA      GAME_STATE
    CMP      #$03
    BNE      @done
    LDA      PAUSED
    BEQ      @done
    LDA      PAD_EDGE
    AND      #$20                   ; Select
    BEQ      @done
    LDA      #$00
    STA      PAUSED
    STA      PAD_EDGE
    LDA      #$04
    STA      GAME_STATE
    LDA      #$02
    STA      GAME_STEP
@done:
    JMP      READ_JOY

; Smooth scrolling (the component smooth_scroll): the NMI's end ($FE75, in place of LDX $1E /
; LDA #$00), the frame's work done: the camera the next frame's playfield is scrolled to (the
; NMI copies it for the raster split at its start).
wide_smooth:
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    LDA      CAMERA_X
    STA      REPORT + 1
    LDA      CAMERA_X_HIGH
    STA      REPORT + 2
    LDA      CAMERA_FRACTION
    STA      REPORT + 3
    LDA      #$03                   ; x and its fraction
    STA      REPORT
    LDX      QUEUE_END
    LDA      #$00
    RTS

; Invincible (the component invincible): the NMI's call after the pad reading ($FE6C, in place of
; JSR $D3FD): the players' health back to full before the frame's logic, so no hit (nor a grab,
; 3 points every 32 frames) brings it to 0.
wide_invincible:
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    LDA      #FULL_HEALTH
    STA      HEALTH_P1
    LDA      TWO_PLAYERS
    BEQ      @one
    LDA      #FULL_HEALTH
    STA      HEALTH_P2
@one:
    JMP      NMI_TASK

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the TMNT II: The Arcade Game (USA) widescreen hack pack.

Usage: python -I tools/build.py <Teenage Mutant Ninja Turtles II (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC3 (256 KiB of PRG in 8 KiB banks, PRG
mode 0: the file's bank 30 fixed at $C000, 31 at $E000), 256 KiB of CHR-ROM. A hook's place is
written here as an 8 KiB bank of the file and a CPU address; the pack counts in 16 KiB banks, of
which only the low 14 bits of the address are the offset, so an 8 KiB bank n is 16 KiB bank n / 2
at the half n % 2. Each hook carries the game's bytes it replaces, checked by Zaxnes before it
applies them, with checks of the game's code the hack relies on. src/wide.s is assembled (ca65 +
ld65, run through WSL when not on the PATH) for $2000: the zone fantome, which Zaxnes shows to
instruction fetches from power-on, the extension unlocked, its registers and RAM at
$3000-$3FFF. Nothing goes in the game's free space and the ROM keeps its size. The margins are
the decoder's (Zaxnes, wide_decode/tmnt2.rs), from the stages' screen layouts.
"""

NAME = 'TMNT II: The Arcade Game (USA) widescreen'
SOURCE_CRC = 0xA9217EA2         # Teenage Mutant Ninja Turtles II (USA), data without the header
# The builds: (name, region, places moved from the USA's).
BUILDS = {
    0xA9217EA2: (NAME, 'ntsc', {}),
}
BUILD = BUILDS[SOURCE_CRC]       # set by main() for the build being made
MAPPERS = (4,)
PRG_BANKS = 16                  # of 16 KiB
FIXED = 0x1F                    # the last 8 KiB bank, at $E000 (the one before it at $C000)

# The widescreen's patches: (place, the game's bytes, the new bytes); a place is a CPU address of
# the fixed banks, or (8 KiB bank, CPU address). The reset, before the wait for the PPU: the margin
# asked for once (src/wide.s: no code of the widescreen runs each frame, and the wait ends on the
# game's own cycle).
HOOKS = [
    (0xFDA6, 'a9 28 8d 00 20', lambda s: jsr(s['wide_boot'])),
]
# The game's code the hack relies on: (place, length): the reset's wait for the PPU after the hook,
# the NMI's calls around the aids' hooks and its end, the game states' dispatch and the stage's end
# (state 4, step 2).
CHECKS = [(0xFDAB, 0x14), (0xFE5D, 0x0C), (0xFE6F, 0x06), (0xD3FD, 0x03), (0xFE79, 0x0E), (0xD172, 0x05),
          (0xD314, 0x06), (0xD33B, 0x0B)]
# The aids: (component, label, label_fr, hooks).
AIDS = [
    # No slowdown: the NMI's copy of the camera for the raster split (LDX #$00 and its loop, 22
    # bytes): the overclock, the copy, then a jump past the loop.
    ('no_slowdown', 'No slowdown', 'Sans ralentissements', [
        (0xFE47, 'a2 00 b5 ae 9d 56 06 b5 b1 9d 59 06 b5 b4 9d 5c 06 e8 e0 02 d0 ec',
         lambda s: jsr(s['wide_clock']) + jmp(0xFE5D)),
    ]),
    # Smooth scrolling: the NMI's end (LDX $1E / LDA #$00), the frame's work done.
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'D\u00e9filement liss\u00e9 (RAM du jeu)', [
        (0xFE75, 'a6 1e a9 00', lambda s: jsr(s['wide_smooth'])),
    ]),
    # Level select: the NMI's pad reading (JSR $FED9); paused, Select ends the stage.
    ('level_select', 'Level select (paused, Select: next stage)',
     'S\u00e9lecteur de niveau (en pause, Select : niveau suivant)', [
        (0xFE69, '20 d9 fe', lambda s: jsr(s['wide_level'])),
    ]),
    # Invincible: the NMI's call after the pad reading (JSR $D3FD); the players' health refilled.
    ('invincible', 'Invincible', 'Invincible', [
        (0xFE6C, '20 fd d3', lambda s: jsr(s['wide_invincible'])),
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
