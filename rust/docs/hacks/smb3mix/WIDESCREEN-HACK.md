# Super Mario Bros. 3Mix (rev 2B): the widescreen hack

A Zaxnes hack pack (advanced mode) for Super Mario Bros. 3Mix, Southbird's large hack of Super
Mario Bros. 3: the margins show the level, the enemies live in them, and the aids of the SMB3 pack.
It is the SMB3 pack (`smb3wide`) moved to 3Mix's places, with what 3Mix changed handled on its own.
Every hook is checked against 3Mix's bytes by the builder and by Zaxnes before it applies.

## 1. The ROM

- Super Mario Bros. 3Mix rev 2B: Super Mario Bros. 3 (USA) PRG0 with `smb3mix-rev2B-prg0.ips`, or
  PRG1 with `smb3mix-rev2B-prg1.ips`; both give the same data, CRC `D6985B26` (the headers differ:
  NES 2.0 or iNES). 512 KiB of PRG in 64 banks of 8 KiB, 256 KiB of CHR, MMC3, battery (3Mix saves
  the progress). One build: A12 has nothing else to cover.
- No public source of 3Mix was found. 3Mix is Southbird's SMB3 disassembly (the one in
  `smb3wide/disasm`, SMB3 (USA) PRG1) reassembled with the hack's changes: its code moved
  everywhere, so a byte comparison at fixed places is useless.

## 2. The study

- **The labels and the RAM.** `tools/rammap.py` searches each routine of the SMB3 disassembly in
  3Mix by its code with the operands masked (`maps/labels.tsv`, 3273 found once), and from the
  matched code votes the RAM translation (`maps/ram.tsv`). The zero page is SMB3's but a few
  temporaries; `$0300-$07FF` and `$7xxx` moved: Objects_State `$0661 -> $0647`, Level_ObjectID
  `$0671 -> $0657`, Objects_SprHVis `$0651 -> $0637`, Objects_SprVVis `$0681 -> $0667`, the level's
  objects `$7B40 -> $7A6C` (3 bytes each, the id before the column), their made flags
  `$7B10 -> $7A3C`, Level_7Vertical `$03EF -> $03D6`, Player_DebugNoHit `$7CFF -> $04BF`, Mario's
  projectiles' x `$7CE5 -> $7C11`. `disasm/` holds the listings of the banks the hack touches,
  named with those labels.
- **The banks.** SMB3's fixed banks 30 and 31 are 3Mix's 62 (at `$8000`) and 63 (at `$E000`);
  object groups keep their banks (1-5); Mario's projectiles moved from bank 7 to bank 27 (their
  throw stays in bank 7).
- **The objects.** Still 8 slots per array; the level's enemies get slots 0-4 (`LDX #4`) as in
  SMB3. The object ids the reserve takes are the same enemies in 3Mix: `tools/objids.py` follows
  each id's init and normal routines through its group's jump tables to the routines SMB3 has
  (the troopas, the Bros, the Piranhas, Dry Bones).
- **Level_ObjectsSpawnByScroll** (bank 5, `$B6F8`; SMB3 `$B836`) has 3Mix's own commands: `$D4`
  (the bonus game's type, `$7958/$7959`), `$D6` (the treasure, `$7956`), `$D9` (`$0549`), and
  `$D5`, `$D7`, `$D8` (a table at `$BE79`, `$BE7F`), which make special objects (SpecialObj, whose x
  is the screen's); `$23` and `$01`-`$04` are made only while flags at `$795B` and `$03FC` allow;
  when slots 0-4 are full, object `$41` takes slot 5 and `$23`, `$01`-`$04` slot 6 (`$B80C`).
- **The area's start.** 3Mix starts an area with Scroll_LastDir (`$5B`) left and the camera at
  the level's left edge, and calls the creation itself twice (`$BDBB`, `$BDBE`).
- **The tile map** (the margin decoder's source) is SMB3's: `Tile_Mem` at `$6000`, the screens'
  table at `$8000` of bank 62 the same; 3Mix has 20 tilesets, `PAGE_C000_ByTileset` at `$83B0`,
  `PAGE_A000_ByTileset` at `$83C4`, `TileLayout_ByTileset` at `$98A2` of bank 62, some tilesets in
  its new banks (`$28`, `$2C`, `$2D`).
- **The frame.** GraphicsBuf_Prep_And_WaitVSync is in bank 62 `$9539`, its wait `$954F-$9552`.
- **The title** was rewritten: SMB3's debug menu and its way in are gone. A new game reads its
  world from `$03C1` (bank 24 `$AB80`), which nothing writes, then the map's start reloads
  World_Num from the player's own (`$7981 + player`, bank 62 `$853C`). The player screen
  (bank 24 `$AB99`) uses A and Left/Right of controller 1, Start of controller 2.

## 3. The hack

- **The margins**: Zaxnes' SMB3 decoder (`rust/crates/zax-nes/src/wide_decode/smb3.rs`), its
  tables and Level_7Vertical made the build's, 3Mix's variant `MIX` (CRC `D6985B26`). It reads the
  tile map the game keeps in PRG-RAM, the tileset's layout from 3Mix's tables, and checks each row
  against the centre.
- **The rest is smb3wide's code** (`src/wide.s` is its copy, the places 3Mix's), in the groups
  of the SMB3 pack: "core" (the objects' sprites in the margins), "enemies" (made and deleted as
  far out as the margin, asleep, the reserve, the edge spawns), "mario" (his limit, the autoscroll's
  edges, his fireballs and hammers). `tools/build.py` lists each hook with SMB3's place it stands
  for and 3Mix's bytes. What 3Mix needs of its own:
  - **its commands wait for the game's column**: the pass ahead (`wide_spawn_test`) leaves the ids
    `$D3-$D9` to the game's own pass, which acts on them at the game's column as in 3Mix (the
    special objects of `$D5/$D7/$D8` have a screen x and would be put 256 pixels off; the others
    set state the game expects then);
  - **its slots 5 and 6 stay the game's**: the slot search's hook (bank 5 `$B802`) goes on at
    3Mix's own fallback (`$B80C`) when the game's own pass finds none of slots 0-4 free; the pass
    ahead, refused (no slot, or the one kept), ends there as SMB3's did (`SPAWN_DONE`, the
    routine's RTS), so that it never puts an object in slot 5 or 6 over the game's;
  - **Mario's projectiles have a high byte of 3Mix's own** (`$05E5`, set at the throw, bank 7
    `$A382`; moved at bank 27 `$BAA1` for the hammer, signed, and at `$BAF5` for the fireball,
    the low byte's carry only, so that going left it climbs every frame, which nothing in 3Mix
    reads). The moves' low bytes are the game's (SMB3's pack hooked them to keep a high byte; at
    3Mix's places those hooks broke the carries and the hammer was removed at a 256-pixel
    boundary even at margin 0, the judge's round 1). The game keeps its byte as it is; the pack
    keeps its own beside it (`WV_PROJ_HI`), set at the throw, moved with the fireball's
    velocity's sign (a fireball thrown left was removed at once or poofed in mid-air with
    3Mix's byte, round 2), copied from 3Mix's for the hammer. The fireball is kept or removed at
    `$BB0A` (`wide_proj_common`), the hammer, whose path skips that, at 3Mix's own 16-bit test
    `$BACE` (`wide_proj_hammer_keep`), which also sets what its drawing and hit test read;
  - **the area's start**: at the level's left edge the pass ahead looks right (its column to the
    left is out of the level), and the game's own calls at an area's start make the next pass
    ahead take the whole band from the game's column (`wide_spawn_ahead`, `wide_swept`).
    Without it, 1-1's first Goomba was never made ahead: the first steps right were a turn. An
    area started looking left (mid-level, after a pipe) takes the whole band again at its first
    turn right (`WV_FRESH`), the right side not swept before;
  - **the level select**: Select on the player screen (controller 1) picks the next world, 1-8,
    with the blip of a player chosen (bank 24 `$AB99`, in place of `LDA $F6 / AND #$10`); the new
    game then starts in it (`$AB80`, in place of `LDA $03C1`), both players' worlds set. The
    story's flags are the game's. The world picked stays for the next new games until the power
    is off (or Select brings it round to World 1).
- **Invincible**: the hurt test's `ORA Player_DebugNoHit` made `ORA #1` (bank 0 `$DBDC`); pits
  still kill.

Not here, for this game: nothing of the contract is waived. A12 has one build (the two patches
give the same data).

Known, inherited from smb3wide: at margin 128 with every option off, the game drifts by a frame
from the original while 1-1 loads (the per-frame work of the margins in the pack's frame end costs
time the original does not spend); SMB3 with smb3wide does the same (the judge's round 1). At
margin 0 it is the original game.

## 4. Options and aids

| Key | Bit | Default | What it does |
|---|---|---|---|
| `level_select` | 0 | off | Select on the player screen: the world the new game starts in (1-8) |
| `invincible` | 1 | off | Mario never hurt (pits still kill) |
| `no_slowdown` | 2 | on | extra CPU time each frame: no lag frames |
| `smooth_scroll` | 3 | off | the camera reported from the game's RAM: Horz_Scroll, and Mario's fraction while the screen follows him (from a frame both moved as far until one moves alone; a frame neither moved keeps it). Owner's movie mv1 of 2026-12-30: slow, the screen moving a pixel every other frame, the frames between reported no fraction and the picture went back and forth; replayed, the reported camera now only goes forward (frames 236-245: 438.31, 438.75 ... 444.38) |
| `margin_enemies` | 4 | on | the enemies made and deleted as far out as the margin |
| `margin_freeze` | 5 | off | the enemies made ahead asleep until the game's own window |
| `margin_freeze_tint` | 6 | off | the asleep enemies drawn in grey |
| `mario_attacks_4_3` | 7 | off | Mario's fireballs and hammers kept to the game's screen |
| `margin_edge_spawns` | 8 | on | the Spike Cheeps and Parabeetles made at the wide view's edges |
| `margin_reserve` | 9 | on | a slot kept for the enemies of the game's own column |
| `margin_freeze_slotless` | 10 | off | the asleep enemies take no slot (a frozen picture) |

## 5. Checks

- The decoder in 1-1 at margin 128: the margins go on from the centre on both sides, the sky left
  of the level's start; the world map's margins plain.
- The pack's parts all found (`zax-harness packs`: widescreen core, enemies, mario, smooth_scroll,
  invincible, level_select).
- Enemies: 1-1's first Goomba (level object 0, x `$130`) made ahead at the area's start in the
  right margin, asleep at its place, woken at the game's window; before the area-start fix it was
  made at the game's column only.
- Parity: margin 0, every option off, after 2900 frames of 1-1 played: RAM and PRG-RAM the same as
  without the pack. Margin 0 with the margins' options on and `no_slowdown` off: one stack byte (a
  hook's return address). With `no_slowdown` on, the timing changes (the aid). Frame by frame
  (judge round 4, up to frame 2500), one byte more differs on a single frame: at frame 1662, while
  the level loads from the map, `$0396` reads 08 with the pack and 06 without, a byte of the PPU
  update buffer (`$0380-$039F`) caught while it is filled, the hooks' few cycles moving the frame
  boundary within that loop; equal again from frame 1663, no object, player, level, score or timer
  byte touched.
- Hit test, a case left (judge round 4, not reproduced): the far test takes the object's x minus
  the scroll of now, the game's value the sprite's x of the last drawing; a projectile going right
  that first touches an object on a frame the camera went left (a skid) could hit one frame late.
- Invincible: running into 1-1's first Goomba, without: Mario dies (back to the map, lives 4 to
  3); with: on in the level (camera 276).
- Hammers (the suit poked at frame 1860, thrown in 1-1): margin 0, every option off, RAM and
  PRG-RAM the same as without the pack at frames 2032, 2120, 2300 but the stack (the hammers
  cross the 256 boundary, `$05E5` = 1, as without it).
- Fireballs (fire suit, thrown at camera scroll): with `mario_attacks_4_3` on, removed at the 4:3
  edge (x 228, then gone); off, on past x 255 into the right margin, where it hits the Goomba
  waiting there (its poof, state 4). Thrown left (Mario turned at frame 2071, B at 2100): it
  flies and bounces left, drawn at its place, with the option on and off; margin 0, options off,
  RAM the same as without the pack but the stack (3Mix's `$05E5` climbing as in the game). The
  hit test (bank 27 `$BE0B`, `wide_proj_hitx`) takes the game's own value, Temp_Var14 less
  Objects_SpriteX (the x the enemy was drawn at, a frame behind its x), the 16-bit difference only
  telling an enemy beyond 256 pixels: with smb3wide's 16-bit value the leftward fireball's hit on
  1-1's Goomba landed a frame late at margin 0 (the judge's round 3); now the same frame, RAM the
  same as without the pack at 2131 (but the stack) and 2400.
- Level select: two Select presses on the player screen, the new game on World 3's map
  (World_Num 2).

The hack's code is `smb3mixwide/src/wide.s` (a copy of `smb3wide/src/wide.s` at 3Mix's places; the SMB3 hack doc describes its routines).

### A. `tools/build.py`

```python
"""Builds the Super Mario Bros. 3Mix (rev 2B) widescreen hack pack (advanced mode).

Usage: python -I tools/build.py <Super Mario Bros. 3Mix (rev2B).nes> --pack <out.zxpk>

3Mix is Super Mario Bros. 3 (USA) PRG0 with the hack's IPS (smb3mix-rev2B-prg0.ips): the SMB3
disassembly reassembled with its changes, 512 KiB of PRG. The hack is smb3wide's, its places moved
(src/wide.s, a copy of smb3wide's; PROGRESS.md). A Zaxnes hack pack, format 2, written by Zaxnes'
shared builder (tools/hackpack.py of Zaxnes, its folder in ZAXNES_TOOLS): src/wide.s assembled
with PACK for $2000, the zone fantôme; the hooks, each with 3Mix's bytes it replaces (checked
here against the ROM and by Zaxnes before it applies them), in the groups of smb3wide's pack:
"core", "enemies", "mario"; the aids smooth_scroll, invincible and level_select (3Mix's own:
SMB3's way in, the title's dead A+B test, is not in 3Mix; Select on the player screen picks the
world a new game starts in, src/wide.s wide_level_pick).
"""

import os
import shutil
import subprocess
import sys
import zlib

SOURCE_CRC = 0xD6985B26
PRG_SIZE = 0x80000
CHR_SIZE = 0x40000
BANK_8K = 0x2000
NOP = 0xEA
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
PACK_START = 0x2000
PACK_SIZE = 0x1000


def jsr(target):
    return bytes([0x20, target & 0xFF, target >> 8])


def jmp(target):
    return bytes([0x4C, target & 0xFF, target >> 8])


def hooks(sym):
    """3Mix's patches: (8 KiB bank, address, 3Mix's bytes, new bytes, group), SMB3's place in the
    comment (smb3wide/tools/build.py says what each does)."""
    out = []

    def put(bank, address, original, new, group='core'):
        original = bytes.fromhex(original)
        new = bytes(new) + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), hex(address)
        out.append((bank, address, original, new, group))

    # Core: the objects' sprite columns in the margins (SMB3 0:D7B8), the high bytes at the frame's
    # end (30:96E5, 3Mix's bank 62), the sprite block kept (0:C9BC), who drew a sprite (0:D680,
    # 0:D6C7).
    put(0, 0xD9A0, 'a9 00 9d 37 06', jmp(sym['wide_horz_vis']))
    put(62, 0x9539, 'a5 5e 0a a8', jsr(sym['wide_frame_end']))
    put(0, 0xCAB6, 'b9 ff c3 9d 85 05', jsr(sym['wide_spr_base']))
    put(0, 0xD84E, 'a5 04 4a', jsr(sym['wide_own2']))
    put(0, 0xD895, 'a5 04 4a', jsr(sym['wide_own3']))
    # The special objects an object creates, from the original screen only (0:C454, 3:B0C1,
    # 4:A5E6: SpecialObj_FindEmptyAbort, the Lava Lotus, the Hammer Bro).
    put(0, 0xC43D, '20 41 df', jsr(sym['wide_original_offscreen']))
    put(3, 0xB0BE, '20 41 df', jsr(sym['wide_original_offscreen']))
    put(4, 0xA4EF, 'bd 37 06', jsr(sym['wide_original_hoffscreen']))
    # Enemies: the creation column as far ahead as the margin (5:B838), the objects between the
    # game's column and it (5:B884), the game's column after (5:B82E), the deletion limits
    # (0:D40F, 0:D41E), the asleep enemies (0:D507), the edge spawns (5:BD7F Spike Cheep, 5:BDDB
    # Parabeetles).
    put(5, 0xB6FA, 'a5 fd 18 79 f4 b6 29 f0 85 05 a5 12 79 f6 b6',
        jsr(sym['wide_spawn_ahead']) + jmp(0xB709), 'enemies')
    put(5, 0xB746, '0a 0a 0a 0a c5 05', jsr(sym['wide_spawn_test']), 'enemies')
    put(5, 0xB6F0, '4c f8 b6', jmp(sym['wide_spawn_twice']), 'enemies')
    put(0, 0xD5D8, 'a5 fd 18 79 a2 d5', jsr(sym['wide_delete_low']), 'enemies')
    put(0, 0xD5E7, '79 a8 d5', jsr(sym['wide_delete_high']), 'enemies')
    put(0, 0xD6D5, 'a5 ce f0 03 4c ee d6', jmp(sym['wide_normal']), 'enemies')
    put(5, 0xBB99, 'a5 12 69 00 95 76', jsr(sym['wide_edge_x']), 'enemies')
    put(5, 0xBC04, 'a5 12 69 00 95 76', jsr(sym['wide_edge_x']), 'enemies')
    # The slot a level's object gets (5:B911). 3Mix searches slots 4 to 0 (LDX #4 ... BPL), takes
    # one at $B82D, and with none goes on at $B80C, where its own objects $41, $23 and $01-$04 take
    # slot 5 or 6: wide_spawn_slot's C set goes to $B82D, C clear on to the game's $B80C.
    put(5, 0xB802, 'a2 04 bd 47 06 f0 24 ca 10 f8',
        jsr(sym['wide_spawn_slot']) + bytes([0x90, 0x03]) + jmp(0xB82D), 'enemies')
    # Mario: his limit on the screen (8:B1CE), where the screen scrolls by itself (9:BCC0),
    # crushed only off the left (8:A45A).
    put(8, 0xAEB5, 'a5 ab a4 bd', jmp(sym['wide_player_limit']), 'mario')
    put(9, 0xBC66, 'a5 ab c9 10 90 04 c9 e0 90 16', jmp(sym['wide_ascroll_edge']), 'mario')
    put(8, 0xA30F, 'a5 ab c9 f8', jsr(sym['wide_crushed']), 'mario')
    # Mario's fireballs and hammers (SMB3 bank 7; in 3Mix bank 27). 3Mix gives them a 16-bit x of
    # its own (PlayerProj_X + $05E5): the throw (7:A37A) and the moves (27:BA9B, 27:BAEB), which
    # SMB3's pack hooked to keep a high byte, are the game's. The fireball kept or removed
    # (27:BB0A, SMB3 7:A3DB); the hammer, whose path skips it, by 3Mix's 16-bit test (27:BACE).
    # 3Mix's high byte is only right for the hammer (the fireball's move adds the carry alone, so
    # going left it climbs): the pack keeps its own beside it, set at the throw (7:A382) and moved
    # with the fireball's velocity's sign (27:BAF5), both doing the game's own update too.
    put(7, 0xA382, 'a5 75 69 00 9d e5 05', jsr(sym['wide_proj_throw_hi']), 'mario')
    put(27, 0xBAF5, 'bd e5 05 69 00 9d e5 05', jsr(sym['wide_proj_fire_hi']), 'mario')
    put(27, 0xBB0A, 'bd 11 7c 38 e5 fd 85 01 18 69 0b c9 13', jsr(sym['wide_proj_common']), 'mario')
    put(27, 0xBACE, 'a5 0e c5 fd a5 0f e5 12', jsr(sym['wide_proj_hammer_keep']), 'mario')
    put(27, 0xBBC0, '99 02 02', jsr(sym['wide_proj_sprite']), 'mario')
    put(27, 0xBC3F, 'a5 12 69 00', jsr(sym['wide_proj_world']), 'mario')
    put(27, 0xBE0B, 'a5 0d 38 f9 ac 00', jsr(sym['wide_proj_hitx']), 'mario')
    put(27, 0xBED2, '18 69 08 99 07 02', jsr(sym['wide_proj_poof']), 'mario')
    return out


# The game's code the hack relies on, by group: (8 KiB bank, address, length). SMB3's checks at
# 3Mix's places (smb3wide/tools/build.py says what each is).
CHECKS = {
    'core': [(0, 0xD986, 13), (0, 0xD9A5, 0x26), (0, 0xD97A, 12)],
    'enemies': [(5, 0xB6F4, 6), (5, 0xB709, 4), (0, 0xD5A2, 12), (0, 0xD6DC, 8), (0, 0xD6EE, 6),
                (5, 0xB82D, 2), (5, 0xB80C, 3), (5, 0xB867, 1)],
    'mario': [(8, 0xAEB9, 10), (8, 0xAEE3, 12), (8, 0xAEEF, 3), (9, 0xBC70, 0x2A),
              (27, 0xBB17, 2), (27, 0xBB1F, 4), (27, 0xBE11, 5), (27, 0xBC45, 2)],
}

# The smooth scrolling (SMB3 30:96F3, GraphicsBuf_Prep_And_WaitVSync's LDA #1 / STA VBlank_TickEn).
SMOOTH = (62, 0x9547, 'a9 01 85 1c')
# Invincible: the hurt test's ORA Player_DebugNoHit made ORA #1 (SMB3 0:D9E4; 3Mix ORs one more
# byte after it, its BNE the same).
INVINCIBLE = (0, 0xDBDC, '0d bf 04', bytes.fromhex('09 01'))
# The level select (3Mix's own, src/wide.s wide_level_pick): the player screen's test of
# controller 2's Start (bank 24 $AB99) and the new game's world (bank 24 $AB80, LDA $03C1).
LEVEL_SELECT = [(24, 0xAB99, 'a5 f6 29 10', 'wide_level_pick'),
                (24, 0xAB80, 'ad c1 03', 'wide_level_world')]


def tool(name):
    return [name] if shutil.which(name) else ['wsl', '-e', name]


def wsl_path(path):
    if shutil.which('ca65'):
        return path
    drive, rest = os.path.splitdrive(os.path.abspath(path))
    return '/mnt/' + drive[0].lower() + rest.replace('\\', '/')


def assemble():
    build = os.path.join(ROOT, 'build')
    os.makedirs(build, exist_ok=True)
    cfg = os.path.join(build, 'wide.cfg')
    window_bin = os.path.join(build, 'window.bin')
    open(cfg, 'w', newline='\n').write(
        'MEMORY {\n'
        f'  WINDOW: start = ${PACK_START:04X}, size = ${PACK_SIZE:04X}, fill = yes, fillval = $FF, '
        f'file = "{wsl_path(window_bin)}";\n'
        '}\nSEGMENTS {\n  WINDOW: load = WINDOW, type = ro;\n}\n')
    obj = os.path.join(build, 'wide.o')
    labels = os.path.join(build, 'wide.labels')
    defines = ['-D', 'PACK']
    for name in os.environ.get('WIDE_DEFINES', '').split(','):
        if name:
            defines += ['-D', name]
    subprocess.run(tool('ca65') + ['-g'] + defines +
                   [wsl_path(os.path.join(ROOT, 'src', 'wide.s')), '-o', wsl_path(obj)], check=True)
    subprocess.run(tool('ld65') + ['-C', wsl_path(cfg), '-Ln', wsl_path(labels), wsl_path(obj)],
                   check=True)
    sym = {}
    for line in open(labels):
        parts = line.split()
        if len(parts) >= 3 and parts[0] == 'al':
            sym[parts[2].lstrip('.')] = int(parts[1], 16)
    return open(window_bin, 'rb').read(), sym


def place(bank, address):
    """The format's place of (8 KiB bank, address): a 16 KiB bank, the 8 KiB half in the address."""
    return bank // 2, (address & ~0x2000) | ((bank & 1) << 13)


def check_bytes(data, bank, address, original):
    at = bank * BANK_8K + (address & (BANK_8K - 1))
    assert data[at:at + len(original)] == original, f'{bank}:{address:04X}: not 3Mix\'s bytes'


def pack(data, out):
    tools = os.environ.get('ZAXNES_TOOLS')
    if not tools or not os.path.isfile(os.path.join(tools, 'hackpack.py')):
        sys.exit('ZAXNES_TOOLS: the rust/tools folder of Zaxnes (its hackpack.py) is needed')
    sys.path.insert(0, tools)
    import hackpack
    window, sym = assemble()
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF
    p = hackpack.Pack('Super Mario Bros. 3Mix (rev 2B) widescreen', window[:used], region='ntsc',
                      mappers=(4, 5))
    widescreen = p.component('widescreen')
    groups = {
        'core': widescreen.group('core', label='Base', label_fr='Base'),
        'enemies': widescreen.group('enemies', requires=['core'], label='Enemies in the margins',
                                    label_fr='Ennemis dans les marges'),
        'mario': widescreen.group('mario', requires=['core'], label='Mario in the margins',
                                  label_fr='Mario dans les marges'),
    }
    for group, checks in CHECKS.items():
        for bank, address, length in checks:
            groups[group].check(*place(bank, address), length)
    for bank, address, original, new, group in hooks(sym):
        check_bytes(data, bank, address, original)
        groups[group].hook(*place(bank, address), original, new)
    bank, address, original, _ = SMOOTH + (None,)
    original = bytes.fromhex(original)
    check_bytes(data, bank, address, original)
    smooth = p.component('smooth_scroll').group('smooth_scroll',
                                                label='Smooth scrolling (from game RAM)',
                                                label_fr='Défilement lissé (RAM du jeu)')
    smooth.hook(*place(bank, address), original, jsr(sym['wide_smooth']) + bytes([NOP]))
    bank, address, original, new = INVINCIBLE
    original = bytes.fromhex(original)
    check_bytes(data, bank, address, original)
    new = new + bytes([NOP]) * (len(original) - len(new))
    p.component('invincible').group('invincible').hook(*place(bank, address), original, new)
    select = p.component('level_select').group('level_select')
    for bank, address, original, routine in LEVEL_SELECT:
        original = bytes.fromhex(original)
        check_bytes(data, bank, address, original)
        new = jsr(sym[routine]) + bytes([NOP]) * (len(original) - 3)
        select.hook(*place(bank, address), original, new)
    p.states(to_off=True, to_on=True)
    result = p.build(data, PRG_SIZE)
    open(out, 'wb').write(result)
    print(f'{out}: {len(result)} bytes ({used} of code, '
          f'{" + ".join(str(len(g.hooks)) for g in groups.values())} hooks), '
          f'pack CRC {zlib.crc32(result):08X}')


def main():
    image = open(sys.argv[1], 'rb').read()
    header = 16 if image[:4] == b'NES\x1a' else 0
    data = image[header:header + PRG_SIZE + CHR_SIZE]
    assert zlib.crc32(data) == SOURCE_CRC, 'not Super Mario Bros. 3Mix (rev 2B)'
    assert len(sys.argv) > 3 and sys.argv[2] == '--pack', 'a pack only: --pack <out.zxpk>'
    pack(bytes(data), sys.argv[3])


if __name__ == '__main__':
    main()
```
