# IronSword: Wizards & Warriors II (USA): the widescreen hack

This document describes completely the modification of *IronSword: Wizards & Warriors II* that
Zaxnes ships as a built-in hack pack, for the USA build and the European (PAL) one. The appendices hold the new code and the
build script, which writes every hook after checking the bytes it replaces.

Studied from the local disassembly in `ironswordwide/disasm/zaxnes-local` (`SOURCE.txt`: rebuilt
byte for byte; its `HANDOFF.md` and `ram.inc` are static notes, wrong in places: the facts below
are the ones checked at run time with the probe and the code coverage of a played run).

---

## 1. Identity

| | |
|---|---|
| Source ROMs | *IronSword - Wizards & Warriors II (USA)* and *(Europe)*, AxROM (mapper 7), 256 KiB PRG in eight 32 KiB banks, CHR-RAM |
| Source data (iNES header excluded) | CRC-32 `2328046E` (USA), `694C801F` (Europe) |
| Packs | `ironsword-widescreen.zxpk` (NTSC), `ironsword-europe-widescreen.zxpk` (PAL), format 2, mapper 7 |
| Changes | new code in the zone fantome (`$2000`; the extension's registers and RAM at `$3000`-`$3FFF`), hooks in banks 0, 1 (none), 4 and 7; nothing in the game's free space, the ROM keeps its size |

## 2. The game

- **AxROM**: the whole of `$8000`-`$FFFF` is one 32 KiB bank, written with the nametable page
  (bit 4) to `$8000` and mirrored in `$C5`. Every bank's reset vector (`$FF91`) maps bank 0 and
  jumps to `$8000` (`SEI / JMP $8013`). The game calls another bank through `$FFC0` (A the bank, Y
  the entry's offset in that bank's table at `$80xx`).
- **The frame** runs from the NMI (`$FFDD`: bank 0, `JMP ($0452)`; in play `$BA66`): the sprite DMA
  from page `$07`, the status bar's updates (nametable page 1), the playfield's row (`$0124`, when
  `$58`) and column (`$0166`, when `$57`) into page 0, the pad (`$A021`: held `$19`, newly pressed
  `$1A`; A `$80`, B `$40`, Select `$20`, Start `$10`), the scroll (`$02`, `$03`), the music (bank
  7), then `PLP / LDX #$FF / TXS / JMP $87B5`: the playing frame, outside the NMI's return. It
  calls the Start test (the pause `$87F4`), `$CA8E` (the room's list, the doors, the
  generators), bank 7 `$A9AA` (the objects' handlers), `$EEEF` (the camera), bank 1 `$835E` (the
  sprite builder), bank 1 `$8BFF` (the status bar's split), `$A0A1`, `$8E2A` (the hits), bank 1
  `$8174` and `$8AD0` (Kuros' next picture), then waits at `$87F1` (`JMP $87F1`). A frame not
  done at the next NMI is cut (the stack reset): the game's lag.
- **The split**: bank 1 `$8BFF` waits for the sprite-0 hit (the NMI puts tile `$B8` under the
  sprite at the playfield's row 22, `$8C8C`), turns the picture off, streams Kuros' picture into
  CHR-RAM (`$039B` in RAM), maps nametable page 1 (the status bar, scroll `$FC`, `$2060`) with the
  sprites off (`$2001 = $0A`). It happens at line 176; in play the frame reaches the wait between
  lines 40 and 131 (2000 frames of the first room).
- **The camera**: `$54:$53` across and `$56:$55` down, world pixels; the scroll `$02` (moved with
  `$53`) and `$03` (moved with `$55`, modulo 240). A room is `$40 + 1` screens across and
  `$41 + 1` down (header bank 2 `$993B`/`$997A`, by the room `$42`); the camera follows Kuros
  within `[$60, $A0)` across.
- **The map** (the level's bank `$C4`, 5 for every room): a screen id `($31)[$038B[y >> 8] +
  (x >> 8)]`, a screen of 8 x 8 blocks of 32 pixels (`($33)`), a block of 4 x 4 tiles (`($35)`),
  read by the drawers of that bank (`$85D8` a row, `$868C` a column, `$8750` a room's first
  screen). The playfield's attributes are all 0. The ring is not aligned on the world: a room's
  first screen is drawn from the camera with the scroll at 0.
- **The objects**: 19 slots, the kind `$02BE` (0 free, 1 Kuros), x `$0226:$0213` and y
  `$025F:$024C` in world pixels, the sprite `$030A`, the facing `$02D1`. Slot 0 is Kuros, slots
  1-2 his spells (`$EDD0`: B with a spell chosen, they end on a timer, `$CA33`), slots 3-10 the
  room list's objects, slots 11-18 the enemies. The handlers (bank 7, table `$A8AD`/`$A92B`) run
  for every object, wherever it is; the collisions (`$8E2A` the spells', `$8F66` the pick-ups,
  `$8FDE` Kuros' contacts) compare 16-bit world places.
- **The sprite builder** (bank 1 `$83E3`, the slot order alternating with `$BB`): an object whose
  x less the camera's has a high byte other than 0, 1 or `$FF`, or whose y does, is removed
  (`$8427`, `$8493`): objects live within `[-256, 512)` of the camera. It is drawn while within
  `[-64, 320)` across (`$842D`, `$8435`) and `[-64, 256)` down; each sprite whose x or y is past
  the screen is left out (`$853A`, `$8559`). The page is filled with `$F8` from the last sprite on
  (`$85A4`). Room `$10` has a builder of its own (`$88A8`), with the same sprite tables.
- **The room's list** (bank 2 `$8C0A`: its count `$52`, the entries' x `$04B4:$046B`, y
  `$0546:$04FD`, kind `$058F`). Bank 0 `$EAC2` looks at four entries a frame (`$51`): a positive
  kind is an object (treasures, keys, gems, food, the shops' items: the kind `$5A`, its sprite
  `$ECB7`), made in a free slot 3-10 (`$EC21`) while within `[-48, 304)` of the camera across and
  down, unless an object of the same entry is already there (`$EBE4`, the entry in `$0330`); a
  negative kind is a spawn point, registered in one of twelve records `$034F` while it is on the
  screen (`$EB7B`), dropped off the screen in rooms `$1C`, `$20`, `$2A` and `$39` (`$EAD4`), used
  by the levels' code to make enemies at that place (bank 0 `$A1C8`, bank 4 `$F510`, ...).
- **The generators**: `$F3E1` (bank 0) and its copy bank 4 `$F9DD` make the flying enemies at the
  screen's edge: camera - 32 or camera + 288 across (the other side tried when past the room), or
  above or under Kuros. Bank 4 `$FAB7` makes others where the ground is.
- **Kuros' life** `$6A`: every hurt is a `SEC / SBC` then `STA $6A` in bank 0 (eleven of them, the
  enemies' contacts and shots, the hurting places), skipped while `$F4`, the blinking after a hit,
  runs.
- **The pause** (`$87F4`, Start; its frame `$8466`) ends on Start (`$84B3`). The doors (records
  `$0415`, bank 0 `$9A43`) end at `$9CDA`: the room `$42`, the door's record `$9DD2 + 5 t` (Kuros'
  place, `$9D82`), the change started (`$70`, `$47`). The domains: Wind (rooms `$00`-`$0E`),
  `$0F`-`$1B`, `$1C`-`$27`, `$28`-`$38`, Icefire mountain `$39`-`$3E`.

## 3. The hack

- **The margins** are Zaxnes' margin decoder for this game
  (`rust/crates/zax-nes/src/wide_decode/ironsword.rs`): each margin tile composed from the room's
  map as the drawers read it, in sub-palette 0. A ring column `c` holds the map at
  `x = 8c + (camera - $02)` modulo 256, a ring row `r` at `y = 8r + (camera - $03)` modulo 240,
  the instance nearest the camera. A row is kept only when, of its 10 edge columns (1-5 and 26-30)
  holding a drawn tile (the blank tile 0 on both the nametable and the map left out), at least 4
  are there and at most one differs: the title, the map, the shops, the spell screen and the
  status bar keep empty margins. The game masks the left 8 pixels: that column and the next are
  redrawn. Past a room's sides nothing is drawn.
- **The reset** (`wide_boot`, bank 0 `$8001`, the `JMP $8013` after the vector's `SEI`): the
  game's `SEI`, `CLD`, `LDX #$FF / TXS`, `INX / STX $2000`, then the margin asked for (248, the
  most the decoder fills) and the game's first wait for the vertical blank (`$801C`). The wait
  polls `$2002` every 7 cycles; the path takes 14 cycles more than the game's (the store 6, `NOP`
  2, `BIT` 3, `JMP` 3), two polls exactly, so the wait ends on the game's own cycle. It is the
  base's only hook: every other one is in its option's component, so with every option off no code
  of the hack runs after the reset.
- **The objects in the margins** (`margin_enemies`). The objects' margin OM is the host's margin,
  at most 160 (the room list's band widened by OM stays within the builder's `[-256, 512)`):
  - the room's list's band across (`$EB19`, `wide_listx`) becomes `[-48 - OM, 304 + OM)`: the
    treasures and items are made in the margins (the game's test down unchanged);
  - a spawn point is registered while within `[-OM, 256 + OM)` across (`$EB7B`, `wide_rec`; its
    mark `$EBB7`), and kept so in the rooms that drop the points off the screen (`$EAE2`,
    `wide_recdrop`): the levels' code makes its enemies in the margins;
  - the second sprite pass (`wide_tail`, at the frame's last call `$87EA`, after the split): the
    sprites of every object within reach of a margin whose x falls in a margin of OM (and whose y
    is above the split, line 176) are written into the page's free entries, after the last one
    the game drew, with the game's own sprite tables (bank 1 `$84A9`-`$8508`: Kuros' slots,
    the list's, the enemies' by the room's table `$8A8C`) and its emitter's rules (x negated and
    the attributes flipped by the facing), their high bytes in `WIDE_SPRHI` (page `$07`, kept per
    page). The screen's sprites are never pushed out; a full page leaves the margins' sprites out,
    in the game's alternating order. The pass runs after the split, where the game's own frame
    ends at lines 211-239: it is paid by the overclock (below);
  - the page's high bytes are cleared at each playing frame's start (`$87B5`, `wide_start`, after
    the DMA has taken them), so that the pause, the spell screen, the map, a room's change or a
    frame cut by the next NMI show no sprite in a margin;
  - Kuros' nearness tested on 8 bits by two handlers (bank 4 `$F5CF`, bank 7 `$B606`, within 16 and
    12 pixels) is taken on 16 bits (`wide_near`): an object 256 pixels off in a margin passed it.
  The other distances the handlers take (bank 7 `$C67B`, `$C2E6`, `$C8F8`, `$CCC8`, `$CD89`,
  `$BE4E`, `$C057`, bank 0 `$8E6D`, `$8F74`, `$8FEC`, bank 4 `$F6F2`) are on 16 bits already.
  Off, or with no margin, every path is the game's (OM = 0).
- **Asleep** (`margin_freeze`, tint `margin_freeze_tint`). A list object made in a margin (outside
  the game's band, `wide_made` at `$EC39`) waits: the objects' loop's call of its handler (bank 7
  `$A9CB`, `wide_ai`) returns at once until it is within `[-48, 304)` across and down, where the
  game makes its objects; an enemy born where a spawn point registered from a margin stands (its
  x the point's, at its first handler's call) waits until that point is on the screen (the game's
  registration test). The spells pass an asleep object (`$8E3F`, `wide_hit`). Asleep objects are
  drawn by the second pass, greyed with the tint.
- **Slotless** (`margin_freeze_slotless`, with `margin_freeze`). A list object of a margin is not
  made: it is a picture (8 at most, the entry and its kind's sprite, `pic_take` at `$EB75`) that
  the second pass draws where the list places it; the game makes it in a slot once its own band
  reaches it (`wide_made` drops the picture), a picture past the objects' band or taken is dropped,
  and a new room drops them all.
- **The reserve** (`margin_reserve`). A list object of a margin is made only when two item slots
  stay free for the game's own (`wide_kind`, `KEEP_FREE`); else it waits, never lost: the list is
  read again, and the game makes it at the latest in its own band. Checked by a build where every
  margin spawn waits (`KEEP_FREE` 9): the first room's 8 objects made as without the pack (same
  entries, within 4 frames), none in a margin.
- **Edge spawns** (`margin_edge_spawns`). The generators' x (`$F3EF`/`$F400`, bank 4 `$F9EB`/`$F9FC`,
  `wide_genl`, `wide_genr`) camera - 32 - OM and camera + 288 + OM; past the room, the other side
  is tried as the game does. The generators above and under Kuros take his x, unchanged.
- **Kuros' spells** (`kuros_attacks_4_3`, on). The spells (slots 1-2) end on a timer (bank 7
  `$CA33`); the original draws them on the screen only, they fly on unseen and hit what is there.
  On: the second pass leaves them out, as the original. Off: drawn in the margins. Their hits are
  the game's either way (16-bit, `$8E2A`).
- **CPU time.** Before the split the hack adds the list's band test, the registration and the
  asleep test of each object (about 5 lines): the split's wait is reached at line 141 at most
  against the original's 129, before the split at 176. After it, the second pass costs up to about
  30 lines, where the game's own frame ends at lines 211-239: with `no_slowdown` the overclock runs
  until the game's wait (`$87F1`), where Zaxnes ends it; without it, `wide_tail` asks for
  `HACK_LINES` = 40 lines with an objects' margin (0 lines without one: no code runs). Measured
  from the first room's start, 2000 frames walking and jumping (section 5).
- **No slowdown** (component `no_slowdown`, on): the playing frame's first call (`$87BE`,
  `JSR $CA8E`) becomes `JSR wide_clock`: overclock 255 first.
- **Smooth scrolling** (component `smooth_scroll`): the camera's move (`$87C8`, `JSR $EEEF`): the
  camera `$54:$53` across and `$56:$55` down the next picture is scrolled to, and the playfield's
  bottom, line 176 (`REPORT`, status `$15`).
- **Invincible** (component `invincible`), bytes only: the eleven hurts of the life (bank 0
  `$9119`, `$915B`, `$917F`, `$91BE`, `$9247`, `$92B6`, `$930B`, `$9332`, `$94C6`, `$98AD`,
  `$D002`) made `SBC #$00`. The knock-back and the blinking after a hit stay.
- **Level select** (component `level_select`): Select while paused (`$84B3`, `wide_level`, the
  press edge-detected from the held pad) ends the pause as Start does and asks for the next
  domain; the first playing frame (`$87DC`, `wide_warp`) takes Kuros to that domain's main room
  the doors' way (`$9D61`, `$9D82`, `$9CDA`): `$00` by door `$62`, `$0F` by `$2F`, `$1C` by `$20`,
  `$28` by `$26`, `$39` by `$47`, then back to the first. The story's flags are not changed.

Not here, for this game: nothing of the options; the other files of the Hackset set are a Spanish
translation (a hack) and an overdump, not builds.

## 4. Options and aids

| Key | Bit | Default | What it does |
|---|---|---|---|
| `margin_enemies` | 0 | on | the list's treasures and items made, and the spawn points registered, for the margins (up to 160 pixels); every object drawn there |
| `invincible` | 1 | off | nothing hurts Kuros' life; the knock-back stays |
| `no_slowdown` | 2 | on | extra CPU time each frame (overclock 255, ended at the game's wait) |
| `smooth_scroll` | 3 | off | the camera reported to Zaxnes |
| `level_select` | 4 | off | Select while paused: the next domain's main room |
| `margin_freeze` | 5 | on | the margins' treasures and enemies asleep until the game's own band |
| `margin_freeze_tint` | 6 | on | the asleep ones in grey |
| `kuros_attacks_4_3` | 7 | on | Kuros' spells unseen past the screen's edge, as the original's |
| `margin_edge_spawns` | 8 | on | the generators' flying enemies made at the wide view's edge |
| `margin_reserve` | 9 | on | margin objects leave two item slots free and wait when they cannot |
| `margin_freeze_slotless` | 10 | on | asleep list objects are pictures and take no slot |

With the widescreen off, the game is the original. With it on and every option off, only the
reset's path runs, ending on the game's own cycle: the game is the original byte for byte
(section 5), and a movie recorded without the pack keeps its sync.

## 5. Checks

- **Margins**: at margin 128 in the first room and in the five domains' main rooms (through the
  level select): the mountains, caves, rocks and the sea continuous in both margins, the room's
  sides empty past its edge, the title, the map and the status bar with empty margins. The model
  of the map against the nametable of the first room: 31 or 32 of 32 columns on each of the 24
  playfield rows (the one off is the incoming column under the masked left 8 pixels).
- **Parity** from power-on (start, the map, the first room walking, jumping, attacking, hit,
  dying and starting again), 6000 frames, the whole RAM at every 500th frame: without the pack
  (every option off) and with it at margin 0 and every option off, byte for byte, stack included;
  the same at margin 128 with every option off; with `margin_enemies` alone at margin 0, the stack
  alone differs (the hooks' return addresses).
- **Lag** (frames cut by the next NMI before the game's work is done, `$87EA` not reached; 2000
  frames from the first room's start, walking, jumping, attacking): the original 10; the pack at
  margin 0 with every option off 10 (the same run); at margin 128, `margin_enemies` and the
  margins' options on, `no_slowdown` off (40 lines), 9, the second pass cut on 1 frame (on 1948
  of them with 0 lines, 306 with 16, 176 with 24, 15 with 32). The split's wait reached at line
  129 at most in the original, 141 with the margins' options.
- **Objects**: an enemy put at x - 58 of the camera drawn in the left margin; the list's objects
  of the first room made at 425-431 pixels instead of 294-302 (8 of 8 made in both runs); the
  reserve's test build (every margin spawn waits): the same 8 objects at 294-302, within 4 frames
  of the original's.
- **Asleep and slotless**: the margin objects of the first room asleep (`WV_SLEEP` 1) from their
  make at 348-380 pixels until they reach 304, then awake; greyed with the tint, red without; the
  pictures (`margin_freeze_slotless`) drawn grey at the same place and dropped at the make.
- **Edge spawns**: the generator's flying enemy (kind `$27`) of the first room made 128 pixels
  further out with the option at margin 128 (-192 against -64 once it has flown its first frame).
- **Kuros' spells** (the spell `$12` given by setting `$F3`, `$EF` and `$6B`): with the option off
  the spell is drawn at 288 pixels in the right margin; with it on, it is not.
- **Invincible**: the parity run's 6000 frames, the life `$6A` kept at 255 (without the option:
  255, 231, 207, 159, 111, 39, 15, dead, 255 again).
- **Smooth scrolling**: 445 moving frames of 600, the camera less the playfield's scroll 0 or 256
  only.
- **Level select**: Select while paused from the first room loads room `$0F`, then `$1C`, `$28`,
  `$39` and `$00` again (`$42`), Kuros standing at the door's place in each.

Not checked in play: room `$10` with the margins' objects (its own builder, the same tables:
read in the code only); an enemy born at a spawn point registered from a margin (rooms `$1C`,
`$20`, `$21`, `$28`, `$2A`, `$39`, `$3E`; the mechanism read in the code, none was born within
400 frames of room `$28`'s main door); the bosses' rooms; the ending; a long play of the later
domains.

## 6. Other builds (A12)

- **Europe** (`694C801F`, PAL): 58 733 bytes differ, but banks 2-6 are the same (the map, its
  tables and bank 4's generators: the same decoder) and bank 7 differs only in its table at
  `$8024`; the RAM is the same. Banks 0 and 1 are rebuilt: bank 0's code 11-12 bytes on at the
  frame's start and the pause (`$87C0`, `$84BF`), 22 bytes on from `$8E2A` to `$9DD2`, 56 from
  `$CA8E` on; bank 1's entries, sprite builder and Kuros' picture in place, its split rewritten
  for the PAL timing (`$8C04`), its sprite tables 39 bytes back (`$B0EC`, `$AEC6`,
  `$AB14`, `$ACCC`, `$A916` ...). Every place was found by its bytes (`probes/eumap.py`, then
  checked by hand), the routines and tables the code uses given by their places (`G_xxxx` in
  `src/wide.s`, `EUROPE_GAME` in `tools/build.py`); each moved hook carries the game's bytes at
  its place, checked by the build. The game waits at `$87FC`.

### A. `src/wide.s`

```asm
; IronSword: Wizards & Warriors II (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates, the extension's RAM, the game's RAM and ROM). Its
; registers and RAM are at $3000-$3FFF. Talks to the Zaxnes widescreen extension
; (rust/docs/WIDESCREEN-EXTENSION.md).
;
; AxROM: the whole of $8000-$FFFF is one of eight 32 KiB banks, written with the nametable page
; (bit 4) to $8000, mirrored in $C5. Bank 0 holds the frame and the reset; bank 1 the sprite
; builder and the status bar's split; bank 7 the objects' handlers and the music; the level's
; bank ($C4) its map and its generators. The game calls the others through $FFC0 (A the bank,
; Y the entry's offset in the bank's table at $80xx). Each hook below runs in the bank its
; place is in.
;
; The margins are the decoder's (rust/crates/zax-nes/src/wide_decode/ironsword.rs): the room's
; map, read as the game's drawers read it.

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: the margin the host offers
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_LAYOUT     = EXT + $007    ; bit 5: the sprites' high bytes kept per sprite page
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
WIDE_PAGE       = EXT + $00C    ; W: the sprite page built (its high bytes cleared)
WIDE_OPTIONS_HI = EXT + $01D    ; R: the options' bits 8-15
WIDE_SPRHI      = EXT + $100    ; W: sprite n's high byte of x at +4n, its flags at +4n+1
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

; The game's routines and tables the hack uses, at their USA places; a build whose code is laid
; out otherwise (Europe) gives their places (tools/build.py, its BUILDS).
.macro game_at name, value
.ifndef name
name = value
.endif
.endmacro
game_at G_801C, $801C
game_at G_EB38, $EB38
game_at G_EB5F, $EB5F
game_at G_EB87, $EB87
game_at G_EBA9, $EBA9
game_at G_EB01, $EB01
game_at G_EB06, $EB06
game_at G_EB7B, $EB7B
game_at G_EBE2, $EBE2
game_at G_EC16, $EC16
game_at G_ECB7, $ECB7
game_at G_CA8E, $CA8E
game_at G_EEEF, $EEEF
game_at G_8E2A, $8E2A
game_at G_9D61, $9D61
game_at G_9D82, $9D82
game_at G_9CDA, $9CDA
game_at G_B113, $B113
game_at G_B142, $B142
game_at G_AEED, $AEED
game_at G_AFBF, $AFBF
game_at G_ACF3, $ACF3
game_at G_ADF0, $ADF0
game_at G_AB3B, $AB3B
game_at G_AC17, $AC17
game_at G_A93D, $A93D
game_at G_AA3C, $AA3C

OPT_ENEMIES     = $01           ; bit 0: margin_enemies
OPT_NO_SLOWDOWN = $04           ; bit 2: no_slowdown
OPT_FREEZE      = $20           ; bit 5: margin_freeze
OPT_TINT        = $40           ; bit 6: margin_freeze_tint
OPT_ATTACKS_4_3 = $80           ; bit 7: kuros_attacks_4_3
OPT_EDGE        = $01           ; bit 8: margin_edge_spawns
OPT_RESERVE     = $02           ; bit 9: margin_reserve
OPT_SLOTLESS    = $04           ; bit 10: margin_freeze_slotless

.ifndef MAX_MARGIN
MAX_MARGIN      = 248           ; the decoder fills any margin the host offers
.endif

.segment "CODE"
.org $2000

; ---------------------------------------------------------------------------------------------
; The reset (bank 0 $8001, JMP $8013, now JMP wide_boot; every bank's reset vector, $FF91, maps
; bank 0 and jumps to $8000): the game's CLD, LDX #$FF / TXS, INX / STX $2000, the margin asked
; for (the most the decoder fills; the extension gives the host's when it is less), then the
; game's first wait for the vertical blank ($801C, BIT $2002 / BPL: a poll every 7 cycles). This
; path takes 14 cycles more than the game's (the store 6, NOP 2, BIT 3, JMP 3), two polls
; exactly: the wait ends on the same cycle and the game runs as without the hack from there. No
; other code of the hack runs with every option off: each hook is in its option's component.
wide_boot:
    SEI
    CLD
    LDX      #$FF
    TXS
    INX
    STX      $2000
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    NOP
    BIT      $00
    JMP      G_801C

; ---------------------------------------------------------------------------------------------
; The hack's RAM (EXT + $200 up).
WV_OM           = EXT + $200    ; the objects' margin of this frame (0: the original)
WV_LO           = EXT + $201    ; scratch
WV_HI           = EXT + $202
WV_ORIG         = EXT + $203    ; the list entry tested is in the game's own band (1) or a margin's (0)
WV_DXLO         = EXT + $204    ; the list entry's x less the camera's, low byte
WV_RECO         = EXT + $205    ; the spawn point registered is on the screen (1) or in a margin (0)
WV_X            = EXT + $206    ; the second pass: the page's next sprite
WV_SLOT         = EXT + $207    ; the second pass: the object drawn
WV_FLIP         = EXT + $208    ; its flip ($40) as the game's $18
WV_DXL          = EXT + $209    ; its x less the camera's, 16 bits
WV_DXH          = EXT + $20A
WV_DYL          = EXT + $20B    ; its y less the camera's, 16 bits
WV_DYH          = EXT + $20C
WV_N            = EXT + $20D    ; its sprites left
WV_TINT         = EXT + $20E    ; its sprites greyed (1)
WV_S13          = EXT + $20F    ; the game's $13/$14, kept across the pass
WV_S14          = EXT + $210
WV_LIM          = EXT + $211    ; 256 - OM
WV_ROOM         = EXT + $212    ; the room the pictures were taken in
WV_NPIC         = EXT + $213    ; the slotless pictures held
WV_FREE         = EXT + $214    ; scratch: free item slots
WV_SLEEP        = EXT + $220    ; per slot (19): 0 awake, 1 an asleep list entry, $80 + r asleep at spawn point r
WV_SEEN         = EXT + $240    ; per slot (19): the kind seen at its last handler's call
WV_RECM         = EXT + $260    ; per spawn point record (12): registered from a margin (1)
WV_PICI         = EXT + $270    ; the slotless pictures (8): the list entry
WV_PICS         = EXT + $278    ; and its sprite

OM_MAX          = 160           ; the objects' margin at most: the game keeps an object within
                                ; [-256, 512) of the camera (bank 1 $8407), the list's band
                                ; widened by OM must stay inside it
NPIC            = 8             ; the slotless pictures at most
ITEM_FIRST      = 3             ; the list's objects are made in slots 3-10
ITEM_END        = 11
.ifndef KEEP_FREE
KEEP_FREE       = 2             ; margin_reserve: item slots a margin's spawn leaves free
.endif
.ifndef HACK_LINES
HACK_LINES      = 40            ; the overclock that pays for the second pass (no_slowdown off,
                                ; measured: tools/doc_body.md)
.endif

; The game.
CAMERA_X        = $53
CAMERA_XH       = $54
CAMERA_Y        = $55
CAMERA_YH       = $56
ROOM            = $42
OBJ_KIND        = $02BE         ; per slot (19): the object's kind (0 free, 1 Kuros)
OBJ_X           = $0213
OBJ_XH          = $0226
OBJ_Y           = $024C
OBJ_YH          = $025F
OBJ_DIR         = $02D1
OBJ_SPRITE      = $030A
OBJ_ENTRY       = $0330         ; the list entry an item was made from
LIST_KIND       = $058F         ; the room's list: kind, x, y
LIST_X          = $046B
LIST_XH         = $04B4
LIST_Y          = $04FD
LIST_YH         = $0546
REC_KIND        = $034F         ; the spawn points (12): kind (0 free), x, y
REC_X           = $035B
REC_XH          = $0367
REC_Y           = $0373
REC_YH          = $037F
OAM             = $0700
FARCALL         = $FFC0

; ---------------------------------------------------------------------------------------------
; The frame's end (component margin_enemies; bank 0 $87EA, in place of LDA #$01 / LDY #$0C /
; JSR $FFC0, the last call of the playing frame, after the status bar's split): the game's call
; (bank 1 $8AD0, Kuros' next picture), the objects' margin and the overclock of the next frame,
; then the second sprite pass: the margins' objects, drawn after the game's sprites into the
; page's free entries. NOPs follow, into the game's wait (JMP $87F1).
wide_tail:
    LDA      #$01
    LDY      #$0C
    JSR      FARCALL
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    LDA      #$00
    LDY      WIDE_OPTIONS
    TYA
    AND      #OPT_ENEMIES
    BEQ      @om
    LDA      WIDE_HOST
    CMP      #OM_MAX
    BCC      :+
    LDA      #OM_MAX
:   AND      #$F8
@om:
    STA      WV_OM
    EOR      #$FF                   ; 256 - OM (0 with OM 0: no margin)
    CLC
    ADC      #$01
    STA      WV_LIM
    TYA                             ; no_slowdown asks for its own lines early in the frame;
    AND      #OPT_NO_SLOWDOWN       ; without it the lines that pay for the pass
    BNE      :++
    LDA      WV_OM                  ; (no objects' margin: no pass, no line)
    BEQ      :+
    LDA      #HACK_LINES
:   STA      WIDE_OVERCLOCK
:   LDA      ROOM                   ; a new room: the pictures dropped
    CMP      WV_ROOM
    BEQ      :+
    STA      WV_ROOM
    LDA      #$00
    STA      WV_NPIC
:   LDA      WV_OM
    BNE      :+
    RTS
:   JMP      wide_pass

; ---------------------------------------------------------------------------------------------
; The room's list (bank 0 $EAC2, each frame 4 of its entries: kind, x, y; positive kinds are
; objects, made in slots 3-10 at $EBE2 while within [-48, 304) of the camera across and down;
; negative kinds are spawn points, kept as records $034F while on the screen, $EB7B).

; The list's band across (bank 0 $EB19, in place of the game's test of the x's high byte, A the
; low byte's difference, the carry its borrow): within [-48 - OM, 304 + OM) the entry goes on to
; the game's test across ($EB38, STA $05 of the high byte), else to the next entry ($EB5F).
; WV_ORIG tells whether it is in the game's own band.
wide_listx:
    STA      WV_DXLO
    LDA      LIST_XH,X
    SBC      CAMERA_XH
    STA      WV_HI
    LDY      #$00
    STY      WV_ORIG
    CMP      #$00
    BEQ      @orig
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @far
    LDA      WV_DXLO                ; left: x >= -48 is the game's, x >= -48 - OM a margin's
    CMP      #$D0
    BCS      @orig
    LDA      #$D0
    SEC
    SBC      WV_OM
    BCC      @keep                  ; OM past 208: no limit within the page
    CMP      WV_DXLO
    BCC      @keep
    BEQ      @keep
    BCS      @far
@right:
    LDA      WV_DXLO                ; right: x < 304 the game's, x < 304 + OM a margin's
    CMP      #$30
    BCC      @orig
    LDA      #$30
    CLC
    ADC      WV_OM
    BCS      @keep
    CMP      WV_DXLO
    BCC      @far
    BEQ      @far
    BCS      @keep
@orig:
    INC      WV_ORIG
@keep:
    LDA      WV_HI
    JMP      G_EB38
@far:
    JMP      G_EB5F

; A spawn point's registration (bank 0 $EB7B, in place of LDA $06 / ORA $05 / BNE / LDA $07 /
; CMP #$C0 / BCS: on the screen, across and down): down as the game's, across within
; [-OM, 256 + OM) of the camera. WV_RECO tells whether it is on the screen.
wide_rec:
    LDA      $06
    BNE      @no
    LDA      $07
    CMP      #$C0
    BCS      @no
    LDA      #$01
    STA      WV_RECO
    LDA      $05
    BEQ      @yes
    DEC      WV_RECO
    LDY      WV_OM
    BEQ      @no
    CMP      #$01
    BEQ      @right
    LDA      WV_DXLO                ; $FF: x >= -OM
    CMP      WV_LIM
    BCS      @yes
    BCC      @no
@right:
    LDA      WV_DXLO                ; 1: x < 256 + OM
    CMP      WV_OM
    BCC      @yes
@no:
    JMP      G_EBA9
@yes:
    JMP      G_EB87

; A spawn point registered (bank 0 $EBB7, in place of STA $034F,Y): its margin's mark.
wide_recset:
    STA      REC_KIND,Y
    LDA      WV_RECO
    EOR      #$01
    STA      WV_RECM,Y
    RTS

; The spawn points dropped off the screen in the rooms $1C, $20, $2A and $39 (bank 0 $EAE2, in
; place of the game's test: kept on the screen): kept within [-OM, 256 + OM) across.
wide_recdrop:
    LDA      REC_X,X
    SEC
    SBC      CAMERA_X
    STA      WV_LO
    LDA      REC_XH,X
    SBC      CAMERA_XH
    BEQ      @down
    LDY      WV_OM
    BEQ      @drop
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @drop
    LDA      WV_LO
    CMP      WV_LIM
    BCS      @down
    BCC      @drop
@right:
    LDA      WV_LO
    CMP      WV_OM
    BCS      @drop
@down:
    LDA      REC_Y,X
    SEC
    SBC      CAMERA_Y
    TAY
    LDA      REC_YH,X
    SBC      CAMERA_YH
    BNE      @drop
    CPY      #$C0
    BCS      @drop
    JMP      G_EB06
@drop:
    JMP      G_EB01

; An entry of the list taken (bank 0 $EB75, in place of LDA $058F,X / PHA / BPL $EBE2, X the
; entry): its kind pushed as the game's; a spawn point goes on to the game's registration
; ($EB7B), an object to its make ($EBE2). An object of a margin waits (the kind pulled and the
; next entry, the game's $EC16) when margin_reserve would leave fewer than KEEP_FREE item slots,
; or becomes a picture with margin_freeze_slotless (and margin_freeze); the game's own band always
; goes on.
wide_kind:
    LDA      LIST_KIND,X
    PHA
    BPL      :+
    JMP      G_EB7B
:   LDA      WV_ORIG
    BNE      @go
    LDY      #ITEM_FIRST            ; already made (the game's own test, $EBE4): the game's way
@made:
    LDA      OBJ_KIND,Y
    CMP      #$5A
    BCC      :+
    CMP      #$6E
    BCS      :+
    TXA
    CMP      OBJ_ENTRY,Y
    BEQ      @go
:   INY
    CPY      #ITEM_END
    BNE      @made
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BEQ      @reserve
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_SLOTLESS
    BEQ      @reserve
    JSR      pic_take
    BCS      @wait                  ; a picture now, or already one
@reserve:
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_RESERVE
    BEQ      @go
    LDA      #$00
    STA      WV_FREE
    LDY      #ITEM_FIRST
:   LDA      OBJ_KIND,Y
    BNE      :+
    INC      WV_FREE
:   INY
    CPY      #ITEM_END
    BNE      :--
    LDA      WV_FREE
    CMP      #KEEP_FREE + 1
    BCS      @go
@wait:
    JMP      G_EC16
@go:
    JMP      G_EBE2

; X the entry: the carry set when it is a picture (taken now or held), clear when none is free.
; The sprite is the game's for the kind (bank 0 $ECB7, the make's).
pic_take:
    LDY      WV_NPIC
:   DEY
    BMI      :+
    TXA
    CMP      WV_PICI,Y
    BNE      :-
    SEC
    RTS
:   LDY      WV_NPIC
    CPY      #NPIC
    BCS      @full
    TXA
    STA      WV_PICI,Y
    LDA      LIST_KIND,X
    STY      WV_LO
    TAY
    LDA      G_ECB7,Y
    LDY      WV_LO
    STA      WV_PICS,Y
    INC      WV_NPIC
    SEC
    RTS
@full:
    CLC
    RTS

; An object of the list made (bank 0 $EC39, in place of LDA $51 / TAX / STA $0330,Y; Y the
; slot): asleep when it is a margin's and margin_freeze is on; its picture, if it had one,
; dropped (the game's own band reached).
wide_made:
    LDA      OBJ_KIND,Y
    STA      WV_SEEN,Y
    LDA      #$00
    STA      WV_SLEEP,Y
    LDA      WV_ORIG
    BNE      @pic
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BEQ      @pic
    LDA      #$01
    STA      WV_SLEEP,Y
@pic:
    LDX      WV_NPIC
:   DEX
    BMI      @done
    LDA      WV_PICI,X
    CMP      $51
    BNE      :-
    JSR      pic_drop
@done:
    LDA      $51
    TAX
    STA      OBJ_ENTRY,Y
    RTS

; Drops picture X (the last one moved into its place).
pic_drop:
    DEC      WV_NPIC
    LDA      WV_NPIC
    STY      WV_HI
    TAY
    LDA      WV_PICI,Y
    STA      WV_PICI,X
    LDA      WV_PICS,Y
    STA      WV_PICS,X
    LDY      WV_HI
    RTS

; ---------------------------------------------------------------------------------------------
; Asleep (component margin_freeze; bank 7 $A9CB, in place of LDA $02BE,X / SEC / SBC #$18, the
; objects' loop $A9AA's call of an object's handler, X the slot): an asleep object's handler is
; not run (the call returns at once) until it wakes: a list entry once within the game's band
; (x and y within [-48, 304) of the camera), an enemy of a spawn point registered from a margin
; once that point is on the screen (the game's registration test). A new object (its kind
; changed since its last call) is awake, unless it was born where a margin's spawn point is.
wide_ai:
    LDA      OBJ_KIND,X
    CMP      WV_SEEN,X
    BNE      @new
    LDA      WV_SLEEP,X
    BNE      @asleep
@go:
    LDA      OBJ_KIND,X
    SEC
    SBC      #$18
    RTS
@new:
    STA      WV_SEEN,X
    LDA      #$00
    STA      WV_SLEEP,X
    LDY      #11                    ; born on a margin's spawn point?
@rec:
    LDA      WV_RECM,Y
    BEQ      @next
    LDA      REC_KIND,Y
    BEQ      @next
    LDA      REC_X,Y
    CMP      OBJ_X,X
    BNE      @next
    LDA      REC_XH,Y
    CMP      OBJ_XH,X
    BNE      @next
    JSR      rec_on_screen
    BCC      @next
    TYA
    ORA      #$80
    STA      WV_SLEEP,X
    BNE      @asleep
@next:
    DEY
    BPL      @rec
    BMI      @go
@asleep:
    BMI      @point
    JSR      item_in_band           ; a list entry: the game's band
    BCS      @wake
@skip:
    PLA
    PLA
    RTS
@point:
    AND      #$7F
    TAY
    LDA      REC_KIND,Y
    BEQ      @wake                  ; the point dropped: awake
    JSR      rec_on_screen
    BCS      @skip
@wake:
    LDA      #$00
    STA      WV_SLEEP,X
    BEQ      @go

; Y the spawn point: the carry set while it is off the screen (the game's test, $EB7B).
rec_on_screen:
    LDA      REC_X,Y
    SEC
    SBC      CAMERA_X
    LDA      REC_XH,Y
    SBC      CAMERA_XH
    BNE      @off
    LDA      REC_Y,Y
    SEC
    SBC      CAMERA_Y
    STA      WV_LO
    LDA      REC_YH,Y
    SBC      CAMERA_YH
    BNE      @off
    LDA      WV_LO
    CMP      #$C0
    RTS
@off:
    SEC
    RTS

; X the slot: the carry set when its object is within [-48, 304) of the camera across and down.
item_in_band:
    LDA      OBJ_X,X
    SEC
    SBC      CAMERA_X
    STA      WV_LO
    LDA      OBJ_XH,X
    SBC      CAMERA_XH
    JSR      band_304
    BCC      :+
    LDA      OBJ_Y,X
    SEC
    SBC      CAMERA_Y
    STA      WV_LO
    LDA      OBJ_YH,X
    SBC      CAMERA_YH
    JMP      band_304
:   RTS

; A the high byte, WV_LO the low one: the carry set within [-48, 304).
band_304:
    BEQ      @in
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @out
    LDA      WV_LO
    CMP      #$D0
    RTS
@right:
    LDA      WV_LO
    CMP      #$30
    BCS      @out
@in:
    SEC
    RTS
@out:
    CLC
    RTS

; The spells' hits (component margin_freeze; bank 0 $8E3F, in place of LDA $02BE,X / BEQ, the
; loop of Kuros' spells against the objects): an asleep object is passed over as a free slot.
wide_hit:
    LDA      WV_SLEEP,X
    BNE      :+
    LDA      OBJ_KIND,X
    RTS
:   LDA      #$00
    RTS

; ---------------------------------------------------------------------------------------------
; The second sprite pass (from wide_tail, OM > 0): the game's sprite builder (bank 1 $83E3,
; before the status bar's split) draws each sprite whose x is on the screen; here, after the
; split, the sprites of the objects in a margin of OM are added to the page's free entries
; (after the last one the game drew), their high bytes in WIDE_SPRHI (the page $07, high bytes
; kept per page). The screen's sprites are never pushed out; when the page is full the margins'
; sprites are left out, in the game's alternating slot order ($BB). Bank 1 is mapped for the
; game's sprite tables.
wide_pass:
    LDA      $C5
    PHA
    AND      #$18
    ORA      #$01
    STA      $C5
    STA      $8000
    LDA      $13
    STA      WV_S13
    LDA      $14
    STA      WV_S14
    LDA      #$20
    STA      WIDE_LAYOUT
    LDA      #$07
    STA      WIDE_PAGE
    LDX      #$FC                   ; after the last sprite the game drew (room $10's builder,
                                    ; bank 1 $88A8, the same tables, its sprites from $6C)
:   LDA      OAM,X
    CMP      #$F8
    BNE      :+
    DEX
    DEX
    DEX
    DEX
    CPX      #$44
    BNE      :-
:   TXA
    CLC
    ADC      #$04
    BEQ      @end                   ; the page is full
    STA      WV_X
    LDA      #$01
    LDY      $BB
    CPY      #$01
    BEQ      @up
    LDY      #18
@down:
    JSR      pass_object
    BCS      @pics
    DEY
    BNE      @down
    BEQ      @pics
@up:
    LDY      #1
:   JSR      pass_object
    BCS      @pics
    INY
    CPY      #19
    BNE      :-
@pics:
    JSR      pass_pictures
@end:
    LDA      WV_S13
    STA      $13
    LDA      WV_S14
    STA      $14
    PLA
    STA      $C5
    STA      $8000
    RTS

; Y the slot: its sprites in the margins. The carry set when the page is full. Y kept.
pass_object:
    LDA      OBJ_KIND,Y
    BNE      :+
@none:
    CLC
    RTS
:   CPY      #$03                   ; Kuros' spells (slots 1-2) with kuros_attacks_4_3: unseen
    BCS      :+                     ; past the screen's edge, as the original's
    LDA      WIDE_OPTIONS
    AND      #OPT_ATTACKS_4_3
    BNE      @none
:   STY      WV_SLOT
    LDA      OBJ_X,Y
    SEC
    SBC      CAMERA_X
    STA      WV_DXL
    LDA      OBJ_XH,Y
    SBC      CAMERA_XH
    STA      WV_DXH
    BEQ      @mid
    CMP      #$01
    BEQ      :+
    CMP      #$FF
    BNE      @none
:   JMP      @near
@mid:
    LDA      WV_DXL                 ; on the screen, 64 pixels from both edges: no margin sprite
    CMP      #$40
    BCC      @near
    CMP      #$C0
    BCC      @none
@near:
    LDA      OBJ_Y,Y
    SEC
    SBC      CAMERA_Y
    STA      WV_DYL
    LDA      OBJ_YH,Y
    SBC      CAMERA_YH
    STA      WV_DYH
    CMP      #$00
    BEQ      :+
    CMP      #$FF
    BNE      @none
:   LDA      #$00
    STA      WV_TINT
    LDA      WV_SLEEP,Y
    BEQ      :+
    LDA      WIDE_OPTIONS
    AND      #OPT_TINT
    BEQ      :+
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BEQ      :+
    INC      WV_TINT
:   LDA      OBJ_DIR,Y              ; the flip, as the game's (bank 1 $849F)
    LSR      A
    LDA      #$00
    BCC      :+
    LDA      #$40
:   STA      WV_FLIP
    LDA      OBJ_SPRITE,Y
    CMP      #$FF
    BNE      :+
    CLC
    RTS
:
    JSR      sprite_table
    JSR      emit
    LDY      WV_SLOT
    RTS

; A the sprite, Y the slot: ($13) the game's sprite (bank 1 $84A9-$8508).
sprite_table:
    TAX
    CPY      #$03
    BCS      :+
    LDA      G_B113,X
    STA      $13
    LDA      G_B142,X
    STA      $14
    RTS
:   CPY      #$0B
    BCS      :+
    LDA      G_AEED,X
    STA      $13
    LDA      G_AFBF,X
    STA      $14
    RTS
:   LDY      ROOM
    LDA      $8A8C,Y
    BEQ      @a93d
    BPL      @ab3b
    LDA      G_ACF3,X
    STA      $13
    LDA      G_ADF0,X
    STA      $14
    RTS
@ab3b:
    LDA      G_AB3B,X
    STA      $13
    LDA      G_AC17,X
    STA      $14
    RTS
@a93d:
    LDA      G_A93D,X
    STA      $13
    LDA      G_AA3C,X
    STA      $14
    RTS

; The sprites of ($13) at WV_DX/WV_DY, flipped by WV_FLIP (as the game's emitter, bank 1
; $8508-$8587: count, then x, y, tile, attributes per sprite; x negated when flipped, the
; attributes EOR the flip): those in a margin of OM written from WV_X on, the others left to the
; game's builder. The carry set when the page is full.
WV_OFF          = EXT + $215
WV_SXL          = EXT + $216
WV_SXH          = EXT + $217
WV_SYL          = EXT + $218
emit:
    LDY      #$00
    LDA      ($13),Y
    STA      WV_N
    BNE      :+
    CLC
    RTS
:
    INY
@sprite:
    LDA      ($13),Y                ; x
    INY
    BIT      WV_FLIP
    BVC      :+
    EOR      #$FF
    CLC
    ADC      #$01
:   STA      WV_OFF
    CLC
    ADC      WV_DXL
    STA      WV_SXL
    LDA      #$00
    BIT      WV_OFF
    BPL      :+
    LDA      #$FF
:   ADC      WV_DXH
    STA      WV_SXH
    LDA      ($13),Y                ; y
    INY
    STA      WV_OFF
    CLC
    ADC      WV_DYL
    STA      WV_SYL
    LDA      #$00
    BIT      WV_OFF
    BPL      :+
    LDA      #$FF
:   ADC      WV_DYH
    BNE      @skip                  ; off the playfield down: the game's rule
    LDA      WV_SYL                 ; and above the status bar's split (line 176), under which
    CMP      #176                   ; the game turns the sprites off
    BCS      @skip
    LDA      WV_SXH                 ; across: in a margin of OM only
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @skip
    LDA      WV_SXL
    CMP      WV_LIM
    BCS      @put
    BCC      @skip
@right:
    LDA      WV_SXL
    CMP      WV_OM
    BCS      @skip
@put:
    LDX      WV_X
    LDA      WV_SYL
    STA      OAM,X
    LDA      ($13),Y
    INY
    STA      OAM + 1,X
    LDA      ($13),Y
    INY
    EOR      WV_FLIP
    STA      OAM + 2,X
    LDA      WV_SXL
    STA      OAM + 3,X
    LDA      WV_SXH
    STA      WIDE_SPRHI,X
    LDA      WV_TINT
    STA      WIDE_SPRHI + 1,X
    INX
    INX
    INX
    INX
    STX      WV_X
    BNE      @next
    SEC                             ; the page is full
    RTS
@skip:
    INY
    INY
@next:
    DEC      WV_N
    BEQ      :+
    JMP      @sprite
:
@done:
    CLC
    RTS

; The slotless pictures (margin_freeze_slotless): each list entry held is drawn where the list
; places it, with the sprite of its kind and the tint, the way a list object of slots 3-10 is
; drawn; one past the objects' band ([-256, 512) across, the game's), or taken (its kind 0), is
; dropped. The carry set when the page is full.
pass_pictures:
    LDX      WV_NPIC
@pic:
    DEX
    BMI      @done
    STX      WV_SLOT
    LDY      WV_PICI,X
    LDA      LIST_KIND,Y
    BEQ      @drop
    LDA      LIST_X,Y
    SEC
    SBC      CAMERA_X
    STA      WV_DXL
    LDA      LIST_XH,Y
    SBC      CAMERA_XH
    STA      WV_DXH
    CMP      #$01
    BEQ      :+
    CMP      #$FF
    BNE      @drop
:   LDA      LIST_Y,Y
    SEC
    SBC      CAMERA_Y
    STA      WV_DYL
    LDA      LIST_YH,Y
    SBC      CAMERA_YH
    STA      WV_DYH
    BEQ      :+
    CMP      #$FF
    BNE      @keep
:   LDA      #$00
    STA      WV_FLIP
    STA      WV_TINT
    LDA      WIDE_OPTIONS
    AND      #OPT_TINT
    BEQ      :+
    INC      WV_TINT
:   LDA      WV_PICS,X
    TAX
    LDA      G_AEED,X
    STA      $13
    LDA      G_AFBF,X
    STA      $14
    JSR      emit
    BCS      @full
@keep:
    LDX      WV_SLOT
    JMP      @pic
@drop:
    LDY      #$00
    JSR      pic_drop
    LDX      WV_SLOT
    JMP      @pic
@full:
    RTS
@done:
    CLC
    RTS

; ---------------------------------------------------------------------------------------------
; Edge spawns (component margin_edge_spawns): the generators' x at the screen's edge (bank 0
; $F3E1 and its copy in bank 4 $F9DD, the flying enemies of the edges, in place of the game's
; camera - 32 and camera + 288) pushed out by OM: camera - 32 - OM ($F3EF / $F9EB, A the high
; byte for the game's BPL) and camera + 288 + OM ($F400 / $F9FC, A the high byte for the game's
; CMP $40, the room's last screen: past it the other side is tried, as the game does).
wide_genl:
    LDA      CAMERA_X
    SEC
    SBC      #$20
    STA      WV_LO
    LDA      CAMERA_XH
    SBC      #$00
    STA      WV_HI
    LDA      WV_LO
    SEC
    SBC      WV_OM
    STA      OBJ_X,X
    LDA      WV_HI
    SBC      #$00
    RTS

wide_genr:
    LDA      CAMERA_X
    CLC
    ADC      #$20
    STA      WV_LO
    LDA      CAMERA_XH
    ADC      #$01
    STA      WV_HI
    LDA      WV_LO
    CLC
    ADC      WV_OM
    STA      OBJ_X,X
    LDA      WV_HI
    ADC      #$00
    RTS

; ---------------------------------------------------------------------------------------------
; No slowdown (component no_slowdown; bank 0 $87BE, in place of JSR $CA8E, the playing frame's
; first call): nearly a frame more of CPU time (overclock 255), ended at the game's wait.
wide_clock:
    LDA      #$FF
    STA      WIDE_OVERCLOCK
    JMP      G_CA8E

; Smooth scrolling (component smooth_scroll; bank 0 $87C8, in place of JSR $EEEF, the camera's
; move): the camera the next picture is scrolled to ($02/$03 the NMI writes, from $54:$53 and
; $56:$55 moved together), across and down, and the playfield's bottom (line 176, the status
; bar's split under it).
wide_smooth:
    JSR      G_EEEF
    LDA      CAMERA_X
    STA      REPORT + 1
    LDA      CAMERA_XH
    STA      REPORT + 2
    LDA      CAMERA_Y
    STA      REPORT + 4
    LDA      CAMERA_YH
    STA      REPORT + 5
    LDA      #176
    STA      REPORT + 7
    LDA      #$15                   ; x, y and the bottom
    STA      REPORT
    RTS

; ---------------------------------------------------------------------------------------------
; The playing frame's start (component margin_enemies; bank 0 $87B5, in place of LDA $2002):
; the sprite page's high bytes cleared (the NMI's DMA has just taken those of the last pass), so
; that a frame or a screen without the second pass (a frame cut by the next NMI, the pause, the
; spell screen, the map, a room's change) shows no sprite in a margin; the high bytes kept per
; page.
wide_start:
    LDA      #$20
    STA      WIDE_LAYOUT
    LDA      #$07
    STA      WIDE_PAGE
    LDA      $2002
    RTS

; Kuros' nearness across (component margin_enemies; bank 4 $F5CF and bank 7 $B606, in place of
; LDA $0213,X / SEC / SBC $0213 / BCS / EOR #$FF / ADC #$01, the distance on 8 bits that a
; handler compares with 16 or 12): the distance on 16 bits, $FF past 255. An object in a margin,
; 256 pixels off, passed the game's test.
wide_near:
    LDA      OBJ_X,X
    SEC
    SBC      OBJ_X
    STA      WV_LO
    LDA      OBJ_XH,X
    SBC      OBJ_XH
    BEQ      @pos
    CMP      #$FF
    BNE      @far
    LDA      WV_LO
    BEQ      @far
    EOR      #$FF
    CLC
    ADC      #$01
    RTS
@pos:
    LDA      WV_LO
    RTS
@far:
    LDA      #$FF
    RTS

; ---------------------------------------------------------------------------------------------
; Level select (component level_select). Select pressed while paused (bank 0 $84B3, in place of
; LDA $1A / AND #$10, the pause's test of Start; the press edge-detected from the held pad $19)
; asks for the next domain's main room and leaves the pause as Start does; the first playing
; frame (bank 0 $87DC, in place of JSR $8E2A) takes Kuros there through the game's way into a
; room (bank 0 $9CDA, the doors' end: the room $42, the door's record $9DD2 + 5 t, its place
; $9D82). The domains: Wind (rooms $00-$0E, main room $00), $0F-$1B ($0F), $1C-$27 ($1C),
; $28-$38 ($28), Icefire mountain $39-$3E ($39); the next after the last is the first.
WV_SELH         = EXT + $2F0    ; Select held on the last pause frame
WV_WARP         = EXT + $2F1    ; the domain asked for, plus 1 (0: none)

wide_level:
    LDA      $19
    AND      #$20
    TAY
    EOR      WV_SELH
    AND      #$20
    STY      WV_SELH
    BEQ      @start
    TYA
    BEQ      @start                 ; released
    LDA      ROOM                   ; the next domain
    LDY      #$02
    CMP      #$0F
    BCC      @set
    INY
    CMP      #$1C
    BCC      @set
    INY
    CMP      #$28
    BCC      @set
    INY
    CMP      #$39
    BCC      @set
    LDY      #$01
@set:
    STY      WV_WARP
    LDA      #$10                   ; as Start: the pause ends
    RTS
@start:
    LDA      $1A
    AND      #$10
    RTS

wide_warp:
    LDY      WV_WARP
    BEQ      @none
    LDA      #$00
    STA      WV_WARP
    LDA      $70                    ; a room's change already under way: nothing
    ORA      $47
    BNE      @none
    DEY                             ; the domain's door t and room
    BNE      :+
    LDY      #$62
    LDA      #$00
    BEQ      @go
:   DEY
    BNE      :+
    LDY      #$2F
    LDA      #$0F
    BNE      @go
:   DEY
    BNE      :+
    LDY      #$20
    LDA      #$1C
    BNE      @go
:   DEY
    BNE      :+
    LDY      #$26
    LDA      #$28
    BNE      @go
:   LDY      #$47
    LDA      #$39
@go:
    PHA
    LDA      ROOM                   ; as a door (bank 0 $9A43): the room left
    STA      $43
    JSR      G_9D61                  ; ($05) the door's record
    JSR      G_9D82                  ; Kuros at its place
    PLA
    LDY      #$03
    JSR      G_9CDA                  ; the room, its way in, the change started
@none:
    JMP      G_8E2A

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the IronSword: Wizards & Warriors II (USA) widescreen hack pack.

Usage: python -I tools/build.py <IronSword - Wizards & Warriors II (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, AxROM (mapper 7: 256 KiB of PRG in eight
32 KiB banks, the whole of $8000-$FFFF switched at once; bank 0 holds the game's frame and the
reset, bank 1 the sprite builder and the status bar's split, bank 7 the objects' handlers and the
music, the level's bank its map and its enemy generators). A hook's place is written here as a
32 KiB bank of the file and a CPU address; the pack counts in 16 KiB banks (bank x 2, plus 1 for
$C000-$FFFF). Each hook carries the game's bytes it replaces, checked by Zaxnes before it applies
them, with checks of the game's code the hack relies on. src/wide.s is assembled (ca65 + ld65,
run through WSL when not on the PATH) for $2000: the zone fantome, which Zaxnes shows to
instruction fetches from power-on, the extension unlocked, its registers and RAM at
$3000-$3FFF. Nothing goes in the game's free space and the ROM keeps its size. The margins are the
decoder's (Zaxnes, wide_decode/ironsword.rs).
"""

NAME = 'IronSword: Wizards & Warriors II (USA) widescreen'
SOURCE_CRC = 0x2328046E         # IronSword - Wizards & Warriors II (USA), data without the header
# The builds: (name, region, places moved from the USA's, the assembler's defines, routines moved).
# Europe (PAL, 694C801F): banks 2-6 the same (the map, the generators of bank 4), bank 7 but its
# table at $8024; banks 0 and 1 rebuilt: bank 0's code 11-12 bytes on at the frame's start and
# the pause, 22 bytes on from $8E2A to $9DD2, 56 from $CA8E on; bank 1's code the same but its
# sprite tables 39 bytes back. Each place was found by its bytes (probes/eumap.py), the same RAM.
EUROPE_GAME = {0x8E2A: 0x8E40, 0x9D61: 0x9D77, 0x9D82: 0x9D98, 0x9CDA: 0x9CF0,
               0xCA8E: 0xCAC6, 0xEEEF: 0xEF27, 0xEB38: 0xEB70, 0xEB5F: 0xEB97, 0xEB87: 0xEBBF,
               0xEBA9: 0xEBE1, 0xEB01: 0xEB39, 0xEB06: 0xEB3E, 0xEB7B: 0xEBB3, 0xEBE2: 0xEC1A,
               0xEC16: 0xEC4E, 0xECB7: 0xECEF, 0xF3FB: 0xF433, 0xF40C: 0xF444, 0x87F1: 0x87FC,
               0xB113: 0xB0EC, 0xB142: 0xB11B, 0xAEED: 0xAEC6, 0xAFBF: 0xAF98, 0xACF3: 0xACCC,
               0xADF0: 0xADC9, 0xAB3B: 0xAB14, 0xAC17: 0xABF0, 0xA93D: 0xA916, 0xAA3C: 0xAA15}
EUROPE_MOVED = {
    (0, 0x87EA): (0, 0x87F5), (0, 0x87B5): (0, 0x87C0),
    (0, 0x87BE): ((0, 0x87C9), '20 c6 ca'), (0, 0x87C8): ((0, 0x87D3), '20 27 ef'),
    (0, 0x87DC): ((0, 0x87E7), '20 40 8e'), (0, 0x84B3): (0, 0x84BF), (0, 0x8E3F): (0, 0x8E55),
    (0, 0x9119): (0, 0x912F), (0, 0x915B): (0, 0x9171), (0, 0x917F): (0, 0x9195),
    (0, 0x91BE): (0, 0x91D4), (0, 0x9247): (0, 0x925D), (0, 0x92B6): (0, 0x92CC),
    (0, 0x930B): (0, 0x9321), (0, 0x9332): (0, 0x9348), (0, 0x94C6): (0, 0x94DC),
    (0, 0x98AD): (0, 0x98C3), (0, 0xD002): (0, 0xD03A),
    (0, 0xEB19): (0, 0xEB51), (0, 0xEB7B): (0, 0xEBB3), (0, 0xEBB7): (0, 0xEBEF),
    (0, 0xEAE2): (0, 0xEB1A), (0, 0xEB75): (0, 0xEBAD), (0, 0xEC39): (0, 0xEC71),
    (0, 0xF3EF): (0, 0xF427), (0, 0xF400): (0, 0xF438),
}
EUROPE_MOVED.update({(0, usa): (0, eu) for usa, eu in EUROPE_GAME.items() if usa >= 0xC000 or usa < 0xA000})
BUILDS = {
    0x2328046E: (NAME, 'ntsc', {}, (), {}),
    0x694C801F: ('IronSword: Wizards & Warriors II (Europe) widescreen', 'pal', EUROPE_MOVED,
                 tuple(f'G_{usa:04X}={eu}' for usa, eu in EUROPE_GAME.items()), EUROPE_GAME),
}


def game(address):
    """A routine of bank 0 at its place in the build being made."""
    return BUILD[4].get(address, address)
BUILD = BUILDS[SOURCE_CRC]       # set by main() for the build being made
MAPPERS = (7,)
PRG_BANKS = 16                  # of 16 KiB

# The widescreen's patches: (place, the game's bytes, the new bytes); a place is (32 KiB bank,
# CPU address).
HOOKS = [
    # The reset: bank 0's JMP $8013 after the vector's SEI (every bank's reset stub, $FF91, maps
    # bank 0 and jumps to $8000) to the hack's, which asks for the margin and ends the game's
    # first wait on its own cycle. Every other hook is in its option's component: with every
    # option off, no code of the hack runs after the reset.
    ((0, 0x8001), '4c 13 80', lambda s: jmp(s['wide_boot'])),
]
# The options' components: (component, label, label_fr, hooks), applied when the option is on.
OPTIONS = [
    # The objects in the margins: the frame's end (bank 0 $87EA, the last call, bank 1 $8AD0,
    # after the status bar's split): the objects' margin of the next frame and the second sprite
    # pass; the room's list (bank 0): its band across ($EB19), a spawn point's registration
    # ($EB7B) and its mark ($EBB7), the points kept in the rooms that drop them ($EAE2), an entry
    # taken ($EB75: the reserve's and the pictures' gate) and an object made ($EC39: the sleep's
    # mark). Their bits (margin_freeze, its tint, margin_reserve, margin_freeze_slotless,
    # ironsword's attacks) are read by the code.
    ('margin_enemies', 'Treasures and enemies in the margins', 'Trésors et ennemis dans les marges', [
        ((0, 0x87EA), 'a9 01 a0 0c 20 c0 ff', lambda s: jsr(s['wide_tail'])),
        ((0, 0xEB19), 'bd b4 04 e5 54 f0 18 c9 01 d0 08 a4 05 c0 30 90 0e b0 33 c9 ff d0 2f a4 05 '
                      'c0 d0 b0 02 90 27', lambda s: jmp(s['wide_listx'])),
        ((0, 0xEB7B), 'a5 06 05 05 d0 28 a5 07 c9 c0 b0 22', lambda s: jmp(s['wide_rec'])),
        ((0, 0xEBB7), '99 4f 03', lambda s: jsr(s['wide_recset'])),
        ((0, 0xEAE2), 'bd 5b 03 38 e5 53 bd 67 03 e5 54 d0 12 bd 73 03 38 e5 55 a8 bd 7f 03 e5 56 '
                      'd0 04 c0 c0 90 05', lambda s: jmp(s['wide_recdrop'])),
        ((0, 0xEB75), 'bd 8f 05 48 10 67', lambda s: jmp(s['wide_kind'])),
        ((0, 0xEC39), 'a5 51 aa 99 30 03', lambda s: jsr(s['wide_made'])),
        # The playing frame's start (LDA $2002): the page's high bytes cleared after the DMA.
        ((0, 0x87B5), 'ad 02 20', lambda s: jsr(s['wide_start'])),
        # Two handlers' tests of Kuros' nearness across on 8 bits (bank 4 $F5CF, bank 7 $B606),
        # on 16 bits.
        ((4, 0xF5CF), 'bd 13 02 38 ed 13 02 b0 04 49 ff 69 01', lambda s: jsr(s['wide_near'])),
        ((7, 0xB606), 'bd 13 02 38 ed 13 02 b0 04 49 ff 69 01', lambda s: jsr(s['wide_near'])),
    ]),
    # Asleep: the objects' loop's call of a handler (bank 7 $A9CB), and the spells' hits on the
    # objects (bank 0 $8E3F).
    ('margin_freeze', 'Treasures and enemies asleep in the margins',
     'Trésors et ennemis endormis dans les marges', [
        ((7, 0xA9CB), 'bd be 02 38 e9 18', lambda s: jsr(s['wide_ai'])),
        ((0, 0x8E3F), 'bd be 02', lambda s: jsr(s['wide_hit'])),
    ]),
    # Edge spawns: the generators' x at the left and the right edges (bank 0 $F3E1 and its copy,
    # bank 4 $F9DD).
    ('margin_edge_spawns', 'Edge enemies come in at the widescreen edge',
     'Ennemis des bords nés au bord du widescreen', [
        ((0, 0xF3EF), 'a5 53 38 e9 20 9d 13 02 a5 54 e9 00', lambda s: jsr(s['wide_genl']) + jmp(game(0xF3FB))),
        ((0, 0xF400), 'a5 53 18 69 20 9d 13 02 a5 54 69 01', lambda s: jsr(s['wide_genr']) + jmp(game(0xF40C))),
        ((4, 0xF9EB), 'a5 53 38 e9 20 9d 13 02 a5 54 e9 00', lambda s: jsr(s['wide_genl']) + jmp(0xF9F7)),
        ((4, 0xF9FC), 'a5 53 18 69 20 9d 13 02 a5 54 69 01', lambda s: jsr(s['wide_genr']) + jmp(0xFA08)),
    ]),
]
# The game's code the hack relies on: (place, length): the reset's wait, the list's ways on, the
# game's call of Kuros' picture, the sprite tables of bank 1, the generators' ways on.
CHECKS = [((0, 0x801C), 0x05), ((0, 0xEB38), 0x02), ((0, 0xEB5F), 0x03), ((0, 0xEB87), 0x02),
          ((0, 0xEBA9), 0x03), ((0, 0xEB01), 0x05), ((0, 0xEB06), 0x02), ((0, 0xEBE2), 0x05),
          ((0, 0xEC16), 0x05), ((0, 0xECB7), 0x40), ((0, 0x87F1), 0x03), ((1, 0x800C), 0x03),
          ((1, 0x84A9), 0x60), ((0, 0xF3FB), 0x02), ((0, 0xF40C), 0x02), ((4, 0xF9F7), 0x02),
          ((4, 0xFA08), 0x02), ((0, 0xCA8E), 0x03), ((0, 0xEEEF), 0x03)]
# The aids: (component, label, label_fr, hooks).
AIDS = [
    # No slowdown: the playing frame's first call (JSR $CA8E).
    ('no_slowdown', 'No slowdown', 'Sans ralentissements', [
        ((0, 0x87BE), '20 8e ca', lambda s: jsr(s['wide_clock'])),
    ]),
    # Smooth scrolling: the camera's move (JSR $EEEF), the next picture's scroll decided there.
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'Défilement lissé (RAM du jeu)', [
        ((0, 0x87C8), '20 ef ee', lambda s: jsr(s['wide_smooth'])),
    ]),
    # Invincible, bytes only: every hurt of Kuros' life $6A (bank 0, the contact handlers of the
    # enemies, their shots and the hurting places, each a SEC / SBC then STA $6A) made a
    # subtraction of 0. The knock-back and the blinking after a hit stay.
    ('invincible', 'Invincible (hits still push Kuros back)', 'Invincible (les coups repoussent toujours Kuros)', [
        ((0, 0x9119), 'e9 10', 'e9 00'),
        ((0, 0x915B), 'e9 08', 'e9 00'),
        ((0, 0x917F), 'e9 14', 'e9 00'),
        ((0, 0x91BE), 'e9 06', 'e9 00'),
        ((0, 0x9247), 'e9 60', 'e9 00'),
        ((0, 0x92B6), 'e9 02', 'e9 00'),
        ((0, 0x930B), 'e9 10', 'e9 00'),
        ((0, 0x9332), 'e9 18', 'e9 00'),
        ((0, 0x94C6), 'e5 05', 'e9 00'),
        ((0, 0x98AD), 'e9 20', 'e9 00'),
        ((0, 0xD002), 'e9 02', 'e9 00'),
    ]),
    # Level select: Select while paused (the pause's test of Start, bank 0 $84B3) asks for the
    # next domain and ends the pause; the first playing frame (JSR $8E2A, $87DC) enters it the
    # doors' way.
    ('level_select', 'Level select (pause, then Select: next domain)',
     'Choix du niveau (pause, puis Select : domaine suivant)', [
        ((0, 0x84B3), 'a5 1a 29 10', lambda s: jsr(s['wide_level'])),
        ((0, 0x87DC), '20 2a 8e', lambda s: jsr(s['wide_warp'])),
    ]),
]

# ---------------------------------------------------------------------------------------------
# The builder (AxROM: places in 32 KiB banks, the pack's in 16 KiB ones).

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


def pack_place(place):
    """The pack's place: the 16 KiB bank and the CPU address (its low 14 bits the offset)."""
    bank, address = place
    assert address >= 0x8000, hex(address)
    return bank * 2 + (address >> 14 & 1), address


def offset_of(place):
    bank, address = place
    return bank * 0x8000 + (address - 0x8000)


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
    name, region, moved, defines, _ = BUILD
    extra = [d for d in os.environ.get('WIDE_DEFINES', '').split(',') if d]
    code, sym = assemble(list(defines) + extra)
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF
    result = hackpack.Pack(name, code[:used], region=region, mappers=MAPPERS)

    def hook(group, place, original, new):
        original = bytes.fromhex(original)
        new = new_bytes(new, sym)
        new = new + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), place
        place = moved.get(place, place)
        if isinstance(place[1], str):
            place, original = place[0], bytes.fromhex(place[1])
            new = new + bytes([NOP]) * (len(original) - len(new))
        at = offset_of(place)
        assert data[at:at + len(original)] == original, f'{place}: not the expected bytes'
        group.hook(*pack_place(place), original, new)

    core = result.component('widescreen').group('core', label='Base', label_fr='Base')
    for place, length in CHECKS:
        at = moved.get(place, place)
        core.check(*pack_place(at if isinstance(at[1], int) else at[0]), length)
    for place, original, new in HOOKS:
        hook(core, place, original, new)
    for component, label, label_fr, places in OPTIONS + AIDS:
        group = result.component(component).group(component, label=label, label_fr=label_fr)
        for place, original, new in places:
            hook(group, place, original, new)
    # Portable savestates: a state made with or without the hack goes on the same in the other
    # mode. The hack's own records (the asleep marks) are lost going to the original, whose
    # enemies then wake at once; the margins' enemies made ahead stay where they were.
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
