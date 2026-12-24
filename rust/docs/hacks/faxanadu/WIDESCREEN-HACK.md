# Faxanadu (USA): the widescreen and its aids

This document describes the hack pack Zaxnes ships for *Faxanadu (USA)*. The appendix holds the
build script, which assembles the pack's code and writes every hook after checking the bytes it
replaces: with it the pack can be rebuilt identically.

The widescreen itself is not the pack's work: the emulator's Faxanadu margin decoder
(`rust/crates/zax-nes/src/wide_decode/faxanadu.rs`) draws the margins from the area's screens in
PRG-ROM, the neighbouring rooms the game would slide to. The pack holds testing aids and, since the
lot WIDE-PARITY, the smooth scrolling and the "No slowdown" option of the other widescreen games.

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Faxanadu (USA)*, MMC1, 256 KiB PRG (16 banks of 16 KiB, bank 15 fixed at `$C000`), CHR-RAM |
| Source data (iNES header excluded) | CRC-32 `57DD23D1` |
| Pack | `faxanadu-usa.zxpk` (`python -I tools/build_pack.py <rom> <out.zxpk>`, `ZAXNES_TOOLS` set to Zaxnes' `rust/tools`), format 2, MMC1, NTSC |
| Code | in the extension's execution zone at `$2000` (shown to instruction fetches only, from power-on while an aid is on); the ROM keeps its size |
| Other builds | (USA) Rev 1 and the translations by the (USA) pack's signatures; (Europe), PAL, with an NTSC twin (`--ntsc`), and (Japan) have their own packs with the first three aids only |

Disassembly: `disasm/` (byte-identical rebuild of the (USA) ROM, `disasm/HANDOFF.md`).

---

## 2. The game's engine, as far as the hack is concerned

* **Rooms.** The world is cut into screens of 16 x 13 blocks under a four-row status bar. The game
  keeps only the screen on display (`$0600`); when the hero walks past an edge it slides to the
  neighbour, 4 pixels a frame (`$D31E` right, `$D34A` left, fixed bank), after some 17 frames of
  decoding it. An area's entry slides 40 pixels a frame.
* **Camera.** `$0C` the pixels of the slide under way, `$0D` the screens slid through (bit 0 the
  nametable); the slides carry into and borrow from `$0D`, so `$0D:$0C` is one 16-bit camera. The
  NMI writes `$0C` to `$2005` and `$0D & 1` into `$2000` (`$CA11`).
* **Frame.** The main loop's wait is `$CA25`: `LDA #0 / STA $10`, then `LDA $10 / BEQ` until the
  NMI (`$C999`) does its work and sets `$10`. An NMI that finds `$10` still set does nothing.
* **Objects.** Up to eight enemies (`$02CC,X` the type, `$BA,X` x, `$C2,X` y), all in the room's own
  8-bit coordinates. A room's enemies are made from its list where they stand (`$C205`); one that
  walks to an edge is put back into the edge's column and turned round (bank 14 `$8427`: x of
  `$F0` or more). Every distance (to the hero `$9E`, aiming, collisions) is 8-bit within the room.

---

## 3. The options

| Key | Bit | Default | What it does |
|---|---|---|---|
| `level_select` | 0 | off | hold up or down at START: the new game starts at a town's temple with a rank and an outfit made for it (up Apolune, up+B Forepaw, up+A Mascon, up+A+B Victim, down Conflate, down+B Daybreak, down+A Dartmoor) |
| `invincible` | 1 | off | the routine taking the HP (`$C08E`) returns at once; a hit still throws the hero back |
| `infinite_money` | 2 | off | the shops always find gold enough; paying or getting gold fills the purse to 9,999,999 |
| `smooth_scroll` | 3 | off | the camera reported at the frame's wait (below) |
| `no_slowdown` | 4 | on | 255 lines of overclock each frame (below) |

Each option is a component of the pack: its hooks are applied while it is on, with or without the
widescreen, and the game's bytes put back when it goes off.

### 3.1 Smooth scrolling

The frame's wait (`$CA25`, `LDA #0 / STA $10`, 4 bytes) jumps to the pack's code, which writes the
camera report of the extension: `$57F1`-`$57F2` = `$0C`, `$0D` (the scroll the next frame's NMI
writes), `$57F3` = 0 (whole pixels), then the status `$57F0` = 3; then it does the game's
`STA $10` and jumps back into the wait at `$CA29`. A display faster than the game draws the
4-pixel steps of a slide between two frames. Zaxnes takes a camera step of more than 4 pixels for a
jump (a door, a room changed): the area entries' 40-pixel steps are shown as the game draws them.
A vertical slide moves no camera across: it is drawn as the game draws it. Frames the game spends
decoding a screen without passing through the wait report nothing (no motion then).

Checked (local probe, a level-select start and a walk right): the camera reported is the scroll
the PPU drew, picture for picture (`picture_camera()` 516, 520, ... with the drawn scroll 4, 8, ...),
256 frames of a 4-pixel motion over the walk, with the widescreen at 128 and off.

### 3.2 No slowdown

The NMI's `LDA #0 / STA $2003` (`$C9A8`, before the sprites' DMA) becomes a call of the pack's
code, which writes 255 to the extension's overclock (`$5006`) and does the game's two
instructions. The game's logic then gets nearly a frame more before each vblank; Zaxnes clears the
overclock when the option goes off. The walk measured no frame whose NMI found the game late; the
time saved is in the game's own multi-frame work: an area's entry slide takes 5 frames instead of
10, and the decoding before a room's slide is shorter (the first slide of the walk 17 frames
sooner).

### 3.3 What the other widescreen games have and this one does not

Faxanadu is a game of rooms: the 4:3 screen is the room, and the margins show the rooms next to
it, which the game makes only when the hero slides into them (and makes again, fresh, each time).
So the options of the reference packs about the margins' objects have nothing to work on:

* `margin_enemies`, `margin_freeze`, `margin_freeze_tint`, `margin_reserve`,
  `margin_freeze_slotless`: no enemy is ever in a margin. Each is made from its room's list where
  it stands and turned round at the room's edges; showing the next room's enemies would mean
  running rooms the game does not run, with terrain the game does not hold (`$0600` is the room on
  display only), and they would be made anew when the hero enters.
* The hero's attacks limited to 4:3: there is nothing to hit past the room's edges.
* `margin_edge_spawns`: the game makes nothing at the screen's edge.
* Ghost platforms and 8-bit distances: every distance is within one room of 256 pixels.

---

## 4. Appendix

### A. `tools/build_pack.py`

```python
"""Builds a Zaxnes hack pack of Faxanadu: the testing aids (the widescreen is the margin
decoder's, Rust code of Zaxnes, with no hack). One pack per build whose code moved, built from
that build's ROM (`BUILDS`, picked by its CRC): (USA), whose signatures also take (USA) Rev 1,
the translations and the hacks of both; (Europe), Rev 1's code in a PAL ROM, with an NTSC twin
(`--ntsc`) for its ROMs whose header says NTSC; (Japan), whose fixed bank is laid out otherwise.
The addresses below are (USA)'s; the others' are in `BUILDS`.

Usage: python -I tools/build_pack.py <Faxanadu.nes> <out.zxpk> [--ntsc]
Needs ZAXNES_TOOLS: the rust/tools folder of Zaxnes (its hackpack.py).

The aids' code is in the zone fantôme at `$2000`, which Zaxnes shows to instruction fetches from
power-on (while an aid is on); it reads no data of its own there: every value is an immediate.

* "invincible": the routine that takes the player's HP (`$C08E`, fixed bank: `$0431:$0432`
  minus `$04BD:$04BC`, the damage its four callers worked out, after the armour) returns at once.
  A hit still throws the hero back and makes him flash; he loses nothing.
* "level_select": a new game whose START is pressed with up or down held skips its introduction
  (`$FC98`, fixed bank: the far call of the introduction) and, after the new game's
  initialisation (`$FCA4`: in place of `JMP $DB26`, the start outside Eolis), starts at the temple
  of a town as a password does, with a rank and an outfit made for that town: the rank
  (`$0437`), the inventory lists (`$039D` weapons, `$03A1` armours, `$03A5` shields, `$03A9`
  magic, their counts `$03C2`-`$03C5`) and the best of each equipped (`$03BD`-`$03C0`), then the
  password's own path (`$FC8F`: the far call of `$95B1`, experience and gold from the rank, then
  `JMP $DB0A`: HP and MP full, the spawn point `$0439` set up by `$DD61`). The buttons held at
  START pick the town (`$16`: A `$80`, B `$40`, up `$08`, down `$04`): up Apolune, up + B Forepaw,
  up + A Mascon, up + A + B Victim, down Conflate, down + B Daybreak, down + A Dartmoor; no
  direction, the game's own start. Left and right move the title's cursor.
* "infinite_money": the test "is there gold enough" of the shops (`$87DC`, bank 12) always says
  yes, and paying (`$F9A5`, fixed bank) or getting gold (`$F9C1`; an enemy's, bank 14 `$8B9F`) fills the purse to
  9,999,999 (the HUD's seven digits) and shows it.
* "smooth_scroll" ((USA) only): the frame's wait (`$CA25`, fixed bank: `LDA #0 / STA $10`, then
  the wait for the NMI) reports the camera `$0D:$0C` to Zaxnes (`$57F0`), the scroll the next
  frame's NMI writes: the screens slid through and the pixels of the slide under way, one 16-bit
  value the slides carry into and borrow from. The game slides 4 pixels a frame, which a display
  faster than the game draws between frames; a vertical slide and the 40 pixels a frame of an
  area's entry are left as they are (Zaxnes takes a step past 4 pixels for a jump).
* "no_slowdown" ((USA) only): the NMI's work (`$C9A8`, `LDA #0 / STA $2003`) asks the extension
  for 255 lines of overclock (`$5006`) each frame: the game's logic never runs into the next
  frame. Zaxnes clears the overclock when the option goes off.

What the reference packs have that this one leaves out, and why: Faxanadu is a game of rooms. The
world is one screen of 256 pixels at a time; the margins show the neighbouring rooms (the margin
decoder), which the game makes only when the hero slides into them. Every object lives in the room's
own 8-bit coordinates and turns round at its edges (bank 14 `$8427`: an x of `$F0` or more is put
back into the edge column and the direction flipped), and a room's enemies are made from its own
list where they stand (`$C205`), not at its edge. So there are no enemies in the margins to spawn,
put to sleep, tint, reserve slots for or hit there (`margin_enemies`, `margin_freeze`,
`margin_freeze_tint`, `margin_reserve`, `margin_freeze_slotless`, the hero's attacks limited to
4:3), nothing made at the screen's edge (`margin_edge_spawns`), and no 8-bit distance across a
margin to widen.
"""

import os
import sys
import zlib

PRG_SIZE = 0x40000
FIXED = 15
SHOPS = 12
ZONE = 0x2000

JOYPAD = 0x16
SPAWN_POINT = 0x0439
TITLE = 0x0437
GAME_START = 0xDB26
GOLD = 0x0392
COIN_SHOW = 0x8BB9
SPRITES = 14

# The builds: the game's routines that move from one to the other.
#   far_call: the far call (JSR, then the bank and the address - 1 in three bytes);
#   far_call_body: a stretch of it the builds share (Rev 1 keeps its operands elsewhere in zero
#     page);
#   intro_call: the new game's first far call of its introduction (the Japanese build has two,
#     a prologue then the walk to Eolis); after_intro: the far call of the new game's set-up;
#   start_jump: its JMP $DB26; password_stats: the password's far call of experience and gold
#     from the rank (stats, bank 12); shop_test, pay, earn, gold_show: the gold's routines.
# The frame's wait and the NMI's work, (USA) only (the other builds' packs are built without
# those two aids, no ROM of theirs here to check the places against):
#   frame_wait: LDA #0 / STA $10, then LDA $10 / BEQ (the wait, at frame_wait + 4);
#   nmi_work: the NMI's LDA #0 / STA $2003, before the sprites' DMA.
FRAME_FLAG = 0x10
CAMERA_X = 0x0C
CAMERA_SCREENS = 0x0D
REPORT = 0x57F0                 # the extension's camera report: status, x low, x high, fraction
OVERCLOCK = 0x5006
NO_SLOWDOWN_LINES = 255
USA = dict(name='Faxanadu (USA) aids', region='ntsc', frame_wait=0xCA25, nmi_work=0xC9A8,
           far_call=0xF859, far_call_body=(0xF85F, 0x39), intro_call=0xFC98,
           after_intro=0xFC9E, start_jump=0xFCA4, password_stats=0xFC8F, stats=0x95B1,
           shop_test=0x87DC, pay=0xF9A5, earn=0xF9C1, gold_show=0xF9E7)
BUILDS = {
    0x57DD23D1: USA,
    # Rev 1's code (banks 12, 13 and a few bytes of 15 apart from (USA)'s), its text in bank 5.
    0x76C161E3: dict({k: v for k, v in USA.items() if k not in ('frame_wait', 'nmi_work')},
                     name='Faxanadu (Europe) aids', region='pal'),
    0xA80FA181: dict(name='Faxanadu (Japan) aids', region='ntsc',
                     far_call=0xF921, far_call_body=(0xF927, 0x39), intro_call=0xFD60,
                     after_intro=0xFD6C, start_jump=0xFD72, password_stats=0xFD57,
                     stats=0x9995, shop_test=0x87B4, pay=0xFA6D, earn=0xFA89,
                     gold_show=0xFAAF),
}
GOLD_MAX = 9_999_999

# The inventory: (list, count, equipped), each list 4 entries; an entry and the equipped one
# are the item's index (weapons: dagger, long sword, giant blade, dragon slayer; armours:
# leather, studded mail, full plate, battle suit; shields: small, large, magic, battle helmet;
# magic: deluge, thunder, fire, death, tilte).
WEAPONS = (0x039D, 0x03C2, 0x03BD)
ARMOURS = (0x03A1, 0x03C3, 0x03BE)
SHIELDS = (0x03A5, 0x03C4, 0x03BF)
MAGIC = (0x03A9, 0x03C5, 0x03C0)

# By town (the spawn point, 1-7): the rank (2 Battler ... 14 Paladin) and the items had of each
# kind, the last of each equipped.
TOWNS = {
    1: ('Apolune', 2, [0], [0], [0], [0]),
    2: ('Forepaw', 4, [0, 1], [0, 1], [0], [0]),
    3: ('Mascon', 6, [0, 1], [0, 1], [0, 1], [0, 1]),
    4: ('Victim', 8, [0, 1, 2], [0, 1, 2], [0, 1], [0, 1]),
    5: ('Conflate', 10, [0, 1, 2], [0, 1, 2], [0, 1, 2], [0, 1, 2]),
    6: ('Daybreak', 12, [0, 1, 2], [0, 1, 2], [0, 1, 2], [0, 1, 2, 3]),
    7: ('Dartmoor', 14, [0, 1, 2], [0, 1, 2, 3], [0, 1, 2, 3], [0, 1, 2, 3]),
}


class Asm:
    """A tiny assembler for the zone's code: bytes, labels and relative branches."""

    def __init__(self, origin):
        self.origin = origin
        self.code = []
        self.labels = {}
        self.fixups = []

    def here(self):
        return self.origin + len(self.code)

    def label(self, name):
        assert name not in self.labels, name
        self.labels[name] = self.here()

    def emit(self, *values):
        self.code.extend(values)

    def branch(self, opcode, target):
        self.emit(opcode, 0)
        self.fixups.append((len(self.code) - 1, target, 'rel'))

    def jmp(self, target):
        if isinstance(target, int):
            self.emit(0x4C, target & 0xFF, target >> 8)
        else:
            self.emit(0x4C, 0, 0)
            self.fixups.append((len(self.code) - 2, target, 'abs'))

    def lda(self, value):
        self.emit(0xA9, value & 0xFF)

    def sta(self, address):
        self.emit(0x8D, address & 0xFF, address >> 8)

    def far_call(self, call, far_call):
        """Makes the game's far call at `call` (JSR `far_call` and three bytes of bank and
        address after it, in the game's ROM): the return address its JSR pushes, then
        `far_call`, which returns past those three bytes."""
        back = call + 2
        self.lda(back >> 8)
        self.emit(0x48)                 # PHA
        self.lda(back & 0xFF)
        self.emit(0x48)                 # PHA
        self.jmp(far_call)

    def assemble(self):
        for at, target, kind in self.fixups:
            address = self.labels[target]
            if kind == 'rel':
                offset = address - (self.origin + at + 1)
                assert -128 <= offset <= 127, target
                self.code[at] = offset & 0xFF
            else:
                self.code[at] = address & 0xFF
                self.code[at + 1] = address >> 8
        return bytes(self.code), self.labels


def aids_code(build):
    a = Asm(ZONE)

    # --- Level select, $FC98: in place of the far call of the new game's introduction (JSR
    # $F859 / bank $0C, $A79A): skipped when up or down is held (the Japanese build's prologue
    # too, the next far call); otherwise made as the game makes it, A as the game has it there
    # (0: the title's cursor on START).
    a.label('intro')
    a.emit(0xA5, JOYPAD)                # LDA $16
    a.emit(0x29, 0x0C)                  # AND #$0C
    a.branch(0xF0, 'play_intro')        # BEQ play_intro
    a.jmp(build['after_intro'])
    a.label('play_intro')
    a.lda(build['intro_call'] + 2 >> 8)
    a.emit(0x48)
    a.lda(build['intro_call'] + 2 & 0xFF)
    a.emit(0x48)
    a.lda(0)
    a.jmp(build['far_call'])

    # --- Level select, $FCA4: in place of JMP $DB26 (the start outside Eolis), after the new
    # game's set-up: the town the buttons pick (Y, 1-7), or the game's own start.
    a.label('start')
    a.emit(0xA5, JOYPAD)                # LDA $16
    a.emit(0x29, 0x0C)                  # AND #$0C: up or down
    a.branch(0xD0, 'pick')              # BNE pick
    a.jmp(GAME_START)
    a.label('pick')
    a.emit(0xA0, 0x01)                  # LDY #1: up, Apolune...
    a.emit(0xC9, 0x04)                  # CMP #$04
    a.branch(0xD0, 'buttons')           # BNE buttons
    a.emit(0xA0, 0x05)                  # LDY #5: down, Conflate...
    a.label('buttons')
    a.emit(0x24, JOYPAD)                # BIT $16: N = A, V = B
    a.branch(0x50, 'no_b')              # BVC no_b
    a.emit(0xC8)                        # INY
    a.label('no_b')
    a.emit(0x24, JOYPAD)                # BIT $16
    a.branch(0x10, 'no_a')              # BPL no_a
    a.emit(0xC8, 0xC8)                  # INY / INY
    a.label('no_a')
    a.emit(0xC0, 0x08)                  # CPY #8: down + A + B is Dartmoor too
    a.branch(0x90, 'set')               # BCC set
    a.emit(0xA0, 0x07)                  # LDY #7
    a.label('set')
    a.emit(0x8C, SPAWN_POINT & 0xFF, SPAWN_POINT >> 8)      # STY $0439
    for town in TOWNS:
        a.emit(0xC0, town)              # CPY #town
        a.branch(0xD0, f'not_{town}')   # BNE not_town
        a.jmp(f'town_{town}')
        a.label(f'not_{town}')
    a.jmp('town_7')
    for town, (_, rank, *kinds) in TOWNS.items():
        a.label(f'town_{town}')
        a.lda(rank)
        a.sta(TITLE)
        for (items, (first, count, equipped)) in zip(kinds, (WEAPONS, ARMOURS, SHIELDS, MAGIC)):
            for index, item in enumerate(items):
                a.lda(item)
                a.sta(first + index)
            a.lda(len(items))
            a.sta(count)
            a.lda(items[-1])
            a.sta(equipped)
        a.jmp('as_a_password')
    # The password's path: experience and gold from the rank ($95B1), then JMP $DB0A.
    a.label('as_a_password')
    a.far_call(build['password_stats'], build['far_call'])

    # --- Infinite money, $F9A5 (paying) and $F9C1 (picking gold up): the purse full, shown.
    a.label('gold_full')
    a.lda(GOLD_MAX)
    a.sta(GOLD)
    a.lda(GOLD_MAX >> 8)
    a.sta(GOLD + 1)
    a.lda(GOLD_MAX >> 16)
    a.sta(GOLD + 2)
    a.jmp(build['gold_show'])
    # Gold dropped by an enemy (bank 14 $8B9F, which adds it with no cap, then shows it at $8BB9).
    a.label('coin_full')
    a.lda(GOLD_MAX)
    a.sta(GOLD)
    a.lda(GOLD_MAX >> 8)
    a.sta(GOLD + 1)
    a.lda(GOLD_MAX >> 16)
    a.sta(GOLD + 2)
    a.jmp(COIN_SHOW)

    if 'frame_wait' in build:
        # --- Smooth scrolling, the frame's wait: the camera reported, then the game's wait.
        a.label('smooth')
        a.emit(0xA5, CAMERA_X)              # LDA $0C
        a.sta(REPORT + 1)
        a.emit(0xA5, CAMERA_SCREENS)        # LDA $0D
        a.sta(REPORT + 2)
        a.lda(0)
        a.sta(REPORT + 3)                   # no fraction: whole pixels
        a.lda(0x03)
        a.sta(REPORT)                       # the status last: x and its fraction
        a.lda(0)
        a.emit(0x85, FRAME_FLAG)            # STA $10, as the game does
        a.jmp(build['frame_wait'] + 4)
        # --- No slowdown, the NMI's work: 255 lines of overclock, then the game's bytes.
        a.label('no_slowdown')
        a.lda(NO_SLOWDOWN_LINES)
        a.sta(OVERCLOCK)
        a.lda(0)
        a.sta(0x2003)                       # STA $2003, as the game does
        a.emit(0x60)                        # RTS
    return a.assemble()


def jmp(address):
    return bytes([0x4C, address & 0xFF, address >> 8])


# (16 KiB bank, CPU address, the game's bytes, the new ones), by component.
def hooks(build, labels):
    far_call = f"20 {build['far_call'] & 0xFF:02x} {build['far_call'] >> 8:02x}"
    return {
        'invincible': [(FIXED, 0xC08E, 'ad 32 04', bytes.fromhex('60'))],
        'level_select': [(FIXED, build['intro_call'], far_call, jmp(labels['intro'])),
                         (FIXED, build['start_jump'], '4c 26 db', jmp(labels['start']))],
        # SEC / RTS: gold enough.
        'infinite_money': [(SHOPS, build['shop_test'], 'ad 94 03', bytes.fromhex('38 60')),
                           (FIXED, build['pay'], 'ad 92 03', jmp(labels['gold_full'])),
                           (FIXED, build['earn'], 'ad 92 03', jmp(labels['gold_full'])),
                           (SPRITES, 0x8B9F, 'ad 92 03', jmp(labels['coin_full']))],
    } | ({
        'smooth_scroll': [(FIXED, build['frame_wait'], 'a9 00 85 10', jmp(labels['smooth']))],
        'no_slowdown': [(FIXED, build['nmi_work'], 'a9 00 8d 03 20',
                         bytes([0x20, labels['no_slowdown'] & 0xFF, labels['no_slowdown'] >> 8]))],
    } if 'frame_wait' in build else {})


# The game's code the hooks rely on, by component. The far calls' own bytes of bank and address
# are left out: they differ from a build to the other, and the aids make those calls as they are.
def checks(build):
    body, length = build['far_call_body']
    calls = [build['after_intro'], build['password_stats']]
    return {
        'level_select': [(FIXED, GAME_START, 3), (FIXED, 0xDB0A, 22), (FIXED, 0xDD61, 12),
                         (FIXED, body, length)]
        + [(FIXED, call, 3) for call in calls]
        + [(FIXED, build['password_stats'] + 6, 3), (SHOPS, build['stats'], 40)],
        'infinite_money': [(FIXED, build['gold_show'], 23), (SPRITES, COIN_SHOW, 3)],
    } | ({
        # The wait the smooth scrolling's routine jumps back into: LDA $10 / BEQ / RTS.
        'smooth_scroll': [(FIXED, build['frame_wait'] + 4, 5)],
    } if 'frame_wait' in build else {})

LABELS = {
    'invincible': ('Invincible', 'Invincible'),
    'level_select': ('Level select', 'Sélection de niveau'),
    'infinite_money': ('Infinite money', 'Argent infini'),
    'smooth_scroll': ('Smooth scrolling (from game RAM)', 'Défilement lissé (RAM du jeu)'),
    'no_slowdown': ('No slowdown', 'Sans ralentissements'),
}


def main():
    tools = os.environ.get('ZAXNES_TOOLS')
    if not tools or not os.path.isfile(os.path.join(tools, 'hackpack.py')):
        sys.exit('ZAXNES_TOOLS: the rust/tools folder of Zaxnes (its hackpack.py) is needed')
    sys.path.insert(0, tools)
    import hackpack
    rom_path, out = sys.argv[1], sys.argv[2]
    image = open(rom_path, 'rb').read()
    header = 16 if image[:4] == b'NES\x1a' else 0
    data = image[header:header + PRG_SIZE]
    assert len(data) == PRG_SIZE, 'a 256 KiB PRG-ROM is expected'
    build = BUILDS.get(zlib.crc32(data))
    assert build, 'not Faxanadu (USA), (Europe) or (Japan)'
    name, region = build['name'], build['region']
    if '--ntsc' in sys.argv[3:]:
        assert region == 'pal', '--ntsc is for the PAL build'
        name, region = name.replace(' aids', ' (NTSC) aids'), 'ntsc'
    code, labels = aids_code(build)
    pack = hackpack.Pack(name, code, region=region, mappers=(1,))
    build_checks = checks(build)
    for key, component_hooks in hooks(build, labels).items():
        label, label_fr = LABELS[key]
        group = pack.component(key).group(key, label=label, label_fr=label_fr)
        for hook in component_hooks:
            group.hook(*hook)
        for bank, address, length in build_checks.get(key, []):
            group.check(bank, address, length)
    # Portable savestates (zax-nes portable_state_tests.rs): a state made with or without the
    # hack goes on the same in the other mode.
    pack.states(to_off=True, to_on=True)
    result = pack.build(data, PRG_SIZE)
    open(out, 'wb').write(result)
    print(f'{out}: {len(result)} bytes ({len(code)} of code), pack CRC {zlib.crc32(result):08X}')


if __name__ == '__main__':
    main()
```
