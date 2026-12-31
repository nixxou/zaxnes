# Ninja Gaiden II - The Dark Sword of Chaos (USA): the widescreen hack

This document describes completely the modification of *Ninja Gaiden II - The Dark Sword of
Chaos (USA)* that Zaxnes ships as a built-in hack pack, and its builds for the Virtual Console's
ROM, the January 1990 sample, the European *Shadow Warriors II* and the Japanese *Ninja Ryuuken
Den II*. The appendices hold the new code and the build script, which writes every hook after
checking the bytes it replaces.

Studied from the local disassembly in `ninjagaiden2wide/disasm/benolee` (`SOURCE.txt`: the raw
banks, a CDL and a label file) and our named banks `disasm/named` (made by `tools/ng2dis.py` from
the ROM, the CDL, the labels and `disasm/names.txt`; `disasm/HANDOFF.md` lists what was named).

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Ninja Gaiden II - The Dark Sword of Chaos (USA)*, MMC3, 128 KiB PRG, 128 KiB CHR-ROM |
| Source data (iNES header excluded) | CRC-32 `B780521C` |
| Pack | `ninjagaiden2-widescreen.zxpk` (format 2, NTSC, MMC3) |
| Other builds | Virtual Console `75CE6EE2` (`ninjagaiden2-vc-widescreen.zxpk`), sample `7D5F149B` (`ninjagaiden2-sample-widescreen.zxpk`), Europe `BC25A18B`, PAL (`ninjagaiden2-europe-widescreen.zxpk`), Japan `7BF8A890` (`ninjagaiden2-japan-widescreen.zxpk`) |
| Changes | new code in the zone fantome (`$2000`-`$2FFF`; the extension's registers and RAM at `$3000`-`$3FFF`), the reset vector, 30 hooks in the fixed banks and bank 4 (the component `margin_enemies`), four aids; nothing in the game's free space |

## 2. The game

- MMC3 in PRG mode 0: banks 14 and 15 fixed at `$C000`/`$E000`; in play bank 4 at `$8000`
  (`$C000` maps a bank there, `$C011` one at `$A000`, the NMI puts them back from `$1D`/`$1E`).
- The NMI (bank 14) sends the sprites (`$D4F9`: OAM DMA from `$0200`), updates the PPU and ends
  at `$D618` (`LDA #$80 / STA $15 / INC $C1`). The play loop (bank 15 `$E242`) waits for it at
  `$9BD9` (bank 4: `BIT $15 / BPL`), then for the status bar's IRQ split (`$9A75`), runs the enemy
  list (`$E282`, `JSR $C56F`), the object loop (`$E296`-`$E2D2`), the sprite page's clear and build
  (`$E2F0` `JSR $9E16`, `$E2F3` `JSR $9E24`).
- **The objects.** 24 slots, their arrays every 24 bytes from `$0460`: 0 Ryu, 1 and 2 his shadow
  clones, 3 the status bar's item, 4 to 7 the orbs, 8 to 10 his special weapons, 11 to 23 the
  enemies and their shots. An object's x is 8 bits relative to the screen (`$0550`, fraction
  `$0538`), its y `$0580`, its picture `$04A8`, its attributes `$04F0`; the active bits `$48`-`$4A`.
  `object_move` (`$D41E`) adds the speed less the scroll and removes the object on the 8-bit carry
  (`$D478` to the left, `$D494` to the right). Its behaviour is `$C614` (by id), its animation
  bank 4 `$9293`, its collision with the background `$C49B`, which reads the collision ring
  (`$0300`, 16 columns of 15 bytes) through `$977C` at a 9-bit x.
- **The enemy list** (`$C56F`): an area's entries, one per 16-pixel block (x = 16 times the
  block's nibble); going right an entry is made when its block is the camera's, going left at the
  camera's block plus 1, by `$C5A6` (a free slot, its stats, its x at `$C5FE`), its bit set in
  `$0440` (cleared by the removal `$9D16`). Every enemy of the game is an entry of a list, or a
  shot or child of an enemy or a boss (the spawns in bank 15 make those only): the game has no
  generator at the screen's edge.
- **The orbs** (bank 4 `$9F30`): their list puts orb i in slot `(i & 3) | 4`, at x `$FF` (going
  right, its block less 16 the camera's) or 0 (going left).
- **The layout** (bank 1 `$A700`/`$A730` an area's first column, bank 4 `$8180` its last screen):
  6 bytes per 32-pixel column, blocks `($69)` + 4 b, attributes `($6D)` + b, sub-blocks `($6B)` +
  4 s, collision bytes `($6F)` + 2 b (bank 3). The camera is `$3B:$3A` (fraction `$39`), the
  nametable bit `$3F`, its block `$40`, the direction `$3D` bit 7. The status bar (rows 24 to 29,
  horizontal mirroring) and the playfield (rows 0 to 23, vertical) are split by the IRQ.
- **Ryu.** His health `$80` (16), taken only at `$CBFC` (spikes and fire, `SBC #3`) and `$CC6D`
  (an enemy's touch, `SBC $0670,Y`). The pad: held `$12`, new `$13` (A `$80`, B `$40`, Select
  `$20`, Start `$10`, Up `$08`, Down `$04`, Left `$02`, Right `$01`).
- **The game's debug.** A stage select at `$DC37` (A+Right / A+Left change the area `$3D`, shown in
  hex; Start plays it, `$7E`), whose call at a new game (`$CD36`) the USA build left as
  `BIT $FFFF`; a flag `$BF` that skips the enemies', the spikes' and the pits' collisions.

## 3. The hack

- **The margins** are Zaxnes' margin decoder for this game
  (`rust/crates/zax-nes/src/wide_decode/ninjagaiden2.rs`): each margin column read from the area's
  layout in PRG-ROM (blocks, sub-blocks, attributes), placed from the ring's columns that match the
  screen (20 of the 32, the tile and its sub-palette both: a row of blank tiles matches only with
  the area's attributes); a band scrolled alone (the parallax of the train and the mountains) is
  placed by its own columns. Rows that do not match (the status bar, the cut scenes, the title)
  keep empty margins.
- **What runs when.** The widescreen's own hook is the reset vector (`$FFFC`, `wide_boot`): the
  margin asked for once (248, the core gives the host's), then the game's reset 14 cycles later:
  two turns of its first wait for the vertical blank (`BIT $2002 / BPL`, 7 cycles a turn), which
  then ends at the original's cycle, so the machine runs on in step with the original's. Every other hook is the component `margin_enemies`, applied only while that option is on:
  with it off, at any margin, the game runs the original's code.
- **The settings** (`$D618`, `wide_nmi`, in place of the NMI's end): the margin M (at most 248, a
  multiple of 8), the objects' margin MO (M in whole blocks of 16 with `margin_enemies`, else 0),
  the read-ahead K = MO / 16 blocks, the band `[-MO, 256 + MO)`, the options' flags, the overclock
  lines.
- **16-bit x.** Each slot's screen x is followed on 16 bits (`wide_hi`: a change of the 8-bit x of
  32 or less is a move, a larger one a new place). `object_move`'s two tests (`wide_move_sub`,
  `wide_move_add`) carry the move exactly into the high byte and remove the object past the band
  instead of past the screen; a shot kept on its maker (`$C551`) takes its high byte too.
- **The enemies in the margins** (`margin_enemies`). The enemy list is read up to K blocks ahead
  each play frame (`$E282`, `wide_spawns`, `read_ahead`): an entry of a block the camera has not
  reached yet is made by the game's own `$C5A6` (its bit, a free slot, its stats), its x set
  ahead (`$C5FE`, `wide_spawn_x`). An entry made by the game behind Ryu (x below 32 going right,
  224 and up going left: the game's own spawns there) is pushed out to the wide view's edge by MO.
  The read-ahead stops during a boss (`$4D` bit 4) and starts again at a new area or after a
  death. The orbs' list is read K blocks early too (bank 4 `$9F3A`, `$9F50`), its orbs hung in
  the margin at their 16-bit x (`$9F6C`).
- **Behaviours outside the screen.** An enemy (slots 11 to 23) or a special weapon (8 to 10) in a
  margin runs its behaviour translated (`$E2B6`, `wide_behaviour`): Ryu and it placed at their
  16-bit distance around the screen's middle (each within 120 of 128), so that the game's 8-bit
  aims, distances and turns are right, then put back. Its collision with the background
  (`$C4CF`, `$C4FE`, `wide_tile`) reads the area's collision bytes outside the screen (bank 3),
  as the column fill does, the ring inside it.
- **The sprites.** The build places each piece on 16 bits (bank 4 `$9E74` the origin, `$9ECD`
  and `$9EDA` each piece). A piece on the screen goes to the game's page as the game puts it. A
  piece in a margin goes to the second sprite page (`$5300`, its high bytes and grey flags at
  `$5400`, `$5007` bit 2) with its y, tile and attributes worked out as the game's build does
  (`$9EE2`-`$9F14`), and the game's build skips it as one past the edge: it takes nothing of the
  game's budget of 63 pieces, and the on-screen pieces keep the original's slots. The second page
  is hidden whole at each page clear (`$E2F0`). One difference stays: the game advances its
  rotation (`$73`) at an object's first piece, so an object wholly in a margin moves the rotation
  as an object on the screen does (the same sprites, in another order). Outside the play loop's
  builds (an area's load, Ryu's death, the cut scenes: the game's other calls of `$9E24`) the
  layout is 0 (no second page, sprites within the screen), as the original.
- **The collisions** take 16-bit distances: Ryu's sword facing right and left (`$CA5D`, `$CA70`),
  his special weapons (`$CB2F`), an enemy's touch (`$CC33`, `wide_touch_x`). The orbs' tests (the
  item picked up, the sword, the weapons: bank 4 `$97C4`, `$9976`, `$99D1`) pass over an orb
  outside the screen.
- **Asleep enemies** (`margin_freeze`, tint `margin_freeze_tint`). An entry made ahead runs its
  first turn (translated), then sleeps: no behaviour, no animation, no move of its own, no
  background collision, until it is on the screen, it is hit (`$CAB2`, `$CB68`, `wide_damage`) or a
  reaching attack touches it. It wakes at the screen's edge (x 255 going right, 0 going left), up
  to 15 pixels before the place the game makes the entry at (when the camera reaches its block):
  the edge, not the block, so that no awake-looking enemy waits on the screen. Greyed with the
  tint.
- **Slotless sleepers** (`margin_freeze_slotless`). An asleep enemy gives its slot back: its
  picture is kept in a record (8 at most), the slot freed and its list bit cleared, and the record
  is drawn at each sprite build through a free slot lent for the build alone (`$E2F3`,
  `wide_draw`; 12 lent at most). At its block the game makes the entry again; a record past the
  band is dropped.
- **The reserve** (`margin_reserve`). Awake enemies made ahead (`margin_freeze` off) live in 4
  records of the extension's RAM, each run every frame through a borrowed slot (its 24 columns
  copied in and out), not in the game's slots: the game's own enemies always find theirs. A record
  reaching the screen is handed to a free slot. Off: they take the game's slots, three kept free.
  A record's entry is marked made (`$0440`) only while the lists run (`wide_spawns`, `rs_bits`):
  a state saved with the pack and loaded without it has those entries free, and the original makes
  them at their blocks (a slotless sleeper's entry is free already).
- **Ryu's attacks** (`ryu_attacks_4_3`, off by default). On: his special weapons are removed at the screen's
  edge and nothing outside the screen is hit (`wide_hit_x`, `move_gate`), as the original. Off: the
  weapons fly on in the margins and the sword and the weapons hit what is there, from the 16-bit
  distances; an asleep enemy hit there wakes.
- **CPU time.** With `no_slowdown` off, the NMI asks for overclock lines in the play loop's frames
  only (none at the title, the cut scenes, the menus): 0 without an objects' margin, 64 with one,
  160 when the margins' enemies are awake. Measured (Ryu's timer ticks over 2400 frames, the same
  inputs, invincible): the original's count at M = 128 and M = 248, the enemies asleep (slotless,
  reserve). With them awake the play itself differs (they attack earlier: Ryu falls in a pit at
  M = 160 and 248), so the count cannot be compared; at M = 128 awake, the runs with and without
  `no_slowdown` give the same count.
- **No slowdown** (component `no_slowdown`, on): the NMI's first stores (`$D4F3`, `STA $28 /
  STX $29`) become `JSR wide_clock`: overclock 255 first.
- **Smooth scrolling** (component `smooth_scroll`): the play loop's wait (`$E242`, `JSR $9BD9`)
  becomes `JSR wide_smooth`, the frame's logic done: the camera `$3B:$3A` and its fraction `$39`
  reported (status 3).
- **Invincible** (component `invincible`), bytes only: the two places Ryu's health is taken
  (`$CBFC` `SBC #3`, `$CC6D` `SBC $0670,Y`) take 0. The knockback stays; the pits and the timer
  still kill (the label says so). The game's own flag `$BF` is not used: it skips the pits too,
  where Ryu would fall forever.
- **Level select** (component `level_select`): the left-over `BIT $FFFF` at `$CD36` is
  `JSR $DC37` again, the game's own stage select at a new game: A+Right / A+Left change the area
  (shown in hex), Start plays it. The game's select has no bound (A+Left at 0 gave `$FE`): its
  display of the area (`$DC47`, `JSR $DC73`) becomes `JSR wide_lvl`, which keeps `$3D` to the 48
  areas (`$00`-`$2F`, wrapping round) first. The Japanese build has no left-over call: its new game's
  `JSR $969F` (`$C710`) becomes `JSR wide_level` (`JSR $DCB0 / JMP $969F`).
- **The builds.** The Virtual Console's ROM is the USA code but for an IRQ latch (bank 14 `$D363`)
  and a call in bank 5 (the flashes toned down); the sample's fixed banks, layouts and the hack's
  bank 4 places are the USA's. The European build (PAL) moves bank 4 past `$9700` by -`$11`, bank
  14 from `$C49B` by +6 (by -3 past `$DA00`), bank 15 by -3 (`europe_address`, -D EUROPE); the
  Japanese one moves bank 4 by -`$18` and rearranges its fixed banks (the play loop in bank 14),
  each place found by its code with the ROM operands left out (`JAPAN`, -D JAPAN). Every check and
  hook region was compared with the USA's: only the moved operands differ. The RAM is the same in
  all five.

Not here, for this game:
- **Edge spawns** (`margin_edge_spawns`, A5): the game has no generator; every enemy is an entry
  of an area's list (made in the margins by the read-ahead) or a shot or child of an enemy or a
  boss (bank 15's spawns make those only), so the option has nothing to move.
- A slotless sleeper's picture and a reserve record are not hit by Ryu's reaching attacks (they
  have no slot); they wake or are made at their block on the screen.
- An orb in a margin is neither broken nor picked up until it is on the screen.

## 4. Options and aids

| Key | Bit | Default | What it does |
|---|---|---|---|
| `margin_enemies` | 0 | on | the area's enemies and orbs made, living and drawn in the margins |
| `invincible` | 1 | off | the touch of enemies and shots, spikes and fire take no health; pits and the timer still kill |
| `no_slowdown` | 2 | on | extra CPU time each frame (overclock 255): no lag frames |
| `smooth_scroll` | 3 | off | the camera reported to Zaxnes |
| `level_select` | 4 | off | the game's stage select at a new game (A+Right / A+Left, then Start) |
| `margin_freeze` | 5 | off | enemies made ahead asleep until they are on the screen |
| `margin_freeze_tint` | 6 | off | the asleep enemies in grey |
| `ryu_attacks_4_3` | 7 | off | Ryu's weapons removed at the screen's edge, nothing hit outside it |
| `margin_reserve` | 9 | on | awake margin enemies in 4 extra records, the game's slots left to it |
| `margin_freeze_slotless` | 10 | off | asleep enemies are pictures and take no slot |

With the widescreen on and every option off, at margin 0 and at margin 128, the RAM is the
original's over 6000 frames from power-on (the same inputs, compared every 500 frames, every byte
equal, the stack's too): only the reset's 14 cycles run of the hack, absorbed by its first wait.
The original to compare with is the game with the built-in patches off and every option off: the
aids (`no_slowdown` is on by default) are applied with or without the widescreen, and
`no_slowdown` alone makes the title's loading 2 frames shorter. With `margin_enemies` on, the
on-screen sprites are the original's, in another order where an object stands wholly in a margin
(the game's rotation `$73` moves at an object's first piece).

## 5. Checks

All with the probe kit of `probes/` (the Zaxnes test `zz_new.rs` and the core accessors of
`tools/zaxnes-probe-accessors.patch`), from power-on, the same inputs.

- The margins: area 1-1 at M = 128 and 248 continuous with the centre; an area's start shows the
  backdrop left of it; the status bar's rows empty; the train (area 2-1) with its parallax; the
  cave (2-2), the forest (3-1), the tower (3-2, scrolling left, Ryu stopped by a wall), 4-1, 4-2.
- Enemies ahead (1-1, M = 128): entries 0 and 1 made at frame 675 in the right margin (world x 304
  and 368); without the read-ahead (test build `ALL_WAIT`) the entries' births are the original's,
  frame for frame, an enemy only living longer in the margin.
- Asleep and slotless: slotless off, two sleepers in slots 23 and 22 (high byte 1) woke on the
  screen at about frame 1200; on, records drawn and made again by the game at their blocks.
- Awake with the reserve: records made, walked left and handed over on the screen; awake without
  it, the game's slots taken, three left free.
- Tint: 175 pixels differ between the tint on and off.
- Attacks: on, a thrown star removed at x `$FA`; off (slotless off), it flew to x 364 and killed
  both sleepers in the right margin (woken, score up).
- Test builds `FORCE_LAYOUT` (every tile read from the layout) and `FORCE_TRANSLATE` (every
  behaviour translated), 3000 frames: the RAM the normal build's but for the stack.
- The status bar's item at an area's load and at Ryu's death stays in its box (area 2-2).
- The sprite budget (1-1, M = 248, `margin_enemies` on and off, `no_slowdown` off): the screen's
  centre equal pixel for pixel at frames 700 to 950; from 1000 on the enemies made ahead change the
  play (they woke and moved earlier).
- Level select bounds: A+Left at area 0 gives `$2F`, A+Right at `$2F` gives 0.
- The reserve's entries: with records held (frames 700 to 1100), `$0440` clear for their entries
  between the frames; at the hand-over the slot's entry marked.
- No slowdown: `$5006` 255 with it, 64 without. Lag: as in section 3.
- Invincible: 4000 frames of 1-1, health 16 kept (14 without).
- Level select: the menu at frame 700, A+Right held to area 6, Start: stage 2-2 loaded; in the
  European and the Japanese builds, area 5 reached the same way.
- Smooth scrolling (`SMOOTHLOG`, 1-1, 1500 frames): M = 128 146 moving frames, M = 0 260, offset 0.
- The other builds (1-1 at M = 128, 1250 frames, and area 5): margins, orbs and an enemy in the
  right margin in all four.
- Not checked: the order of sprites (8 per line) where an object wholly in a margin moves the
  game's rotation; a whole playthrough (the probe's inputs stop at 1-1's tower and the areas reached
  by the stage select), the bosses with margins, enemies in a left-scrolling area, the cut scenes
  between acts at M = 248, the PAL build's lag with `no_slowdown` off, the sample's cut scenes
  (its other banks differ).

### A. `src/wide.s`

```asm
; Ninja Gaiden II - The Dark Sword of Chaos (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates, the extension's RAM, and the game's tables in PRG-ROM).
; Its registers and RAM are at $3000-$3FFF. Talks to the Zaxnes widescreen extension
; (rust/docs/WIDESCREEN-EXTENSION.md). The background of the margins is the emulator's margin
; decoder (rust/crates/zax-nes/src/wide_decode/ninjagaiden2.rs); the hack does the objects.
;
; The game (MMC3, PRG mode 0: bank 4 at $8000 and banks 14/15 fixed at $C000/$E000 in play) keeps
; each object's x as an 8-bit screen x (x_pos $0550,X, its fraction $0538,X; 24 slots: 0 Ryu, 1-2
; his shadow clones, 3 the weapon's symbol, 4-7 the orbs, 8-10 Ryu's special weapons, 11-23 the
; enemies and their shots). object_move ($D41E) adds the object's speed less the scroll's and
; removes it when that 8-bit add carries. The hack follows every object's 16-bit screen x in the
; extension's RAM (wide_hi: the change of its 8-bit x since it was last seen, exactly through the
; move's carry), and so:
;
;  * an object lives until it leaves [-MO, 256 + MO) instead of [0, 256);
;  * the area's enemy list ($C56F) makes its entries of the edge the camera goes to up to K = MO / 16
;    blocks of 16 pixels early, where the game will make them, in the margin; the entries the game
;    makes at the edge behind the camera are made at the wide view's edge;
;  * the orbs' list ($9F30) hangs its orbs up to K blocks early in the margin;
;  * an object outside the original screen runs its behaviour with Ryu and itself put on the screen
;    the same distance apart (the game's behaviours compare 8-bit x), its collision with the
;    background read from the area's layout past the game's ring, its collisions with Ryu and his
;    attacks taken from the two objects' 16-bit x;
;  * every sprite gets the high byte of its 16-bit x, so it shows in the margins.
;
; With no objects' margin (MO = 0: the option margin_enemies off, or margin 0) every routine does
; what the code it replaces does.

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: margin the host offers on each side
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_LEFT       = EXT + $004    ; W: background extents (the decoder draws the margins)
WIDE_RIGHT      = EXT + $005
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_LAYOUT     = EXT + $007    ; W: bit 1 sprites free of the extents, bit 5 high bytes per page
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
WIDE_PAGE       = EXT + $00C    ; W: the sprite page built (its high bytes cleared)
WIDE_OPTIONS_HI = EXT + $01D    ; R: the options' bits 8-15
WIDE_SPRHI      = EXT + $100    ; W: + 4 n: high byte of the x of sprite n; + 1: bit 0 grey
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

OPT_ENEMIES     = $01           ; bit 0: margin_enemies
OPT_NO_SLOWDOWN = $04           ; bit 2: no_slowdown (its component writes the overclock)
OPT_FREEZE      = $20           ; bit 5: margin_freeze
OPT_TINT        = $40           ; bit 6: margin_freeze_tint
OPT_ATTACKS_4_3 = $80           ; bit 7: ryu_attacks_4_3
OPT_HI_RESERVE  = $02           ; bit 9: margin_reserve
OPT_HI_SLOTLESS = $04           ; bit 10: margin_freeze_slotless

MAX_MARGIN      = 248
.ifndef HACK_LINES
HACK_LINES      = 64            ; the overclock without no_slowdown, the enemies asleep
HACK_LINES_AWAKE = 160          ; the enemies of the margins awake (margin_freeze off)
.endif
.ifndef HACK_LINES_0
HACK_LINES_0    = 0             ; without the objects' margin
.endif
TELEPORT        = 32            ; a change of x larger than this is a new place, not a move
KEEP            = 3             ; enemy slots a spawn ahead leaves free (game slots)
SR_COUNT        = 8             ; slotless sleepers' records
RS_COUNT        = 4             ; the reserve's records
DB_MAX          = 12            ; slots lent for drawing the records
SPRITE_PAGE     = $02
AREAS           = $30           ; the game's areas ($7E 0 to $2F: 1-1 to 7-5)

; The game.
OBJ_INDEX       = $53           ; the object loop's slot
STATE_TEMP      = $46           ; the object loop's copy of the slot's state ($0520)
FACING_TEMP     = $47           ; and of its attributes ($04F0)
ACTIVE          = $0048         ; a bit per slot ($48 + slot / 8, bit slot & 7)
BIT_MASK        = $92ED         ; bank 4: $01 << n
BIT_INDEX       = $92F5         ; bank 4: per slot, its bit
BYTE_INDEX      = $930D         ; bank 4: per slot, its byte of ACTIVE
SLOT_BASE       = $0460         ; the per-slot arrays, every 24 bytes from $0460 to $069F
SLOT_COLUMNS    = 24
ACTION          = $04A8         ; the picture (the sprite builder's frame)
ATTR            = $04F0         ; bit 6 faces left, bit 2 not drawn
STATE           = $0520         ; bit 6 in the air
XFRAC           = $0538
XPOS            = $0550
YPOS            = $0580
XSPL            = $0598
XSPH            = $05B0
YSPL            = $05C8
YSPH            = $05E0
HEALTH          = $05F8
SPAWN_NUMBER    = $0658         ; the list entry that made it
ENEMY_BITS      = $0440         ; a bit per entry of the area's enemy list: made
COL_ACTION      = (ACTION - SLOT_BASE) / 24
COL_ATTR        = (ATTR - SLOT_BASE) / 24
COL_XFRAC       = (XFRAC - SLOT_BASE) / 24
COL_X           = (XPOS - SLOT_BASE) / 24
COL_Y           = (YPOS - SLOT_BASE) / 24
CAM_FRAC        = $39
CAM_LO          = $3A
CAM_HI          = $3B
DIRECTION       = $3D           ; bit 7: the camera goes left
CUR_BLOCK       = $40           ; the camera x / 16
BG_FINE         = $C2           ; camera x & $1F, added to an object's x for the ring
LEVEL           = $7E
SCROLL_LO       = $8C           ; this frame's scroll, 8.8
SCROLL_HI       = $8D
LIST_BLOCKS     = $C3           ; the enemy list: each entry's block,
LIST_POS        = $C5           ; its place (y high nibble, x / 16 low),
LIST_N          = $C9           ; entries
LIST_IX         = $CA           ; the next entry
ORB_BLOCKS      = $BA           ; the orbs' list: each orb's block
DYING           = $BE           ; non-zero while Ryu dies
BOSS            = $4D           ; bit 4: a boss fight
BANK_8000       = $1D           ; the banks mapped at $8000 and $A000 (the NMI puts them back)
BANK_A000       = $1E
LAST_BANK       = $24
BGCOLL          = $6F           ; pointer: each block's two collision bytes (bank 3 at $A000)
PTR             = $50           ; the game's temporary pointer (saved around its use)
SPRITE_X        = $0D           ; sprite builder: the object's x
SPRITE_OFF      = $0F           ; sprite builder: a piece's offset left
OAM_X           = $0203
SPRITE_Y        = $0E           ; sprite builder: the origin's y,
SPRITE_N        = $0A           ; the piece's number (its attributes' index),
SPRITE_ATTR     = $0C           ; the object's attributes,
OBJ_PTR         = $4E           ; its pieces (x, y, tile each),
ATTR_PTR        = $50           ; its pieces' attributes
SELECT_8000     = $C000         ; maps bank A at $8000
SELECT_A000     = $C011         ; maps bank A at $A000
AREA_START_LO   = $A700         ; bank 1 at $A000: each area's first column, low and high bytes
AREA_START_HI   = $A730
AREA_SCREENS    = $8180         ; bank 4 at $8000: each area's last screen in the low nibble
; The European build (-D EUROPE, Shadow Warriors II): the same code and RAM, bank 4 past $9700
; moved by -$11 and bank 14 from $C49B to $D618 by +6 (tools/build.py, europe()).
; The Japanese one (-D JAPAN, Ninja Ryuuken Den II): bank 4 by -$18, bank 14 to $C614 by -6,
; object_move elsewhere.
.ifdef EUROPE
D4              = -$11
D14             = 6
MOVE            = $D41E + D14   ; the object loop's move
.elseif .defined(JAPAN)
D4              = -$18
D14             = -6
MOVE            = $CDB0
.else
D4              = 0
D14             = 0
MOVE            = $D41E
.endif
BEHAVIOUR       = $C614 + D14   ; the object's routine (by its id)
ANIMATION       = $9293         ; bank 4: the object loop's animation step
BG_COLLISION    = $C49B + D14   ; the object's collision with the background
TILE_AT         = $977C + D4    ; bank 4: Y = the ring's nibble at 9-bit x (A bit 0, X), y Y
SPAWN_ENTRY     = $C5A6 + D14   ; makes entry Y of the enemy list (its bits, a free slot, its stats)
SPAWN_ENEMIES   = $C56F + D14
CLEAR_SPRITES   = $9E16 + D4
BUILD_SPRITES   = $9E24 + D4
WAIT_NMI        = $9BD9 + D4    ; bank 4: the main loop's wait

; Variables in the extension's RAM.
WV_M            = EXT + $200    ; margin of this frame (sprites)
WV_MO           = EXT + $201    ; margin objects live in (0: margin_enemies off or margin 0)
WV_K            = EXT + $202    ; blocks of 16 pixels the lists are read early
WV_LOL          = EXT + $203    ; screen x range objects live in: [LO, HI), signed 16-bit
WV_LOH          = EXT + $204
WV_HIL          = EXT + $205
WV_HIH          = EXT + $206
WV_OH           = EXT + $207    ; high byte of the sprite origin of the object being drawn
T0              = EXT + $208    ; scratch
T1              = EXT + $209
T2              = EXT + $20A
T3              = EXT + $20B
T4              = EXT + $20C
T5              = EXT + $20D
T6              = EXT + $20E
T7              = EXT + $20F    ; wide_hi's own
WV_TINT_ON      = EXT + $210    ; the asleep enemies in grey (option)
WV_REACH        = EXT + $211    ; Ryu's attacks reach the margins (ryu_attacks_4_3 off)
WV_AWAKE        = EXT + $212    ; the enemies made ahead awake (margin_freeze off)
WV_SLOTLESS     = EXT + $213    ; asleep enemies as records (margin_freeze_slotless)
WV_RESERVE      = EXT + $214    ; awake enemies made ahead in the reserve (margin_reserve)
WV_TINT         = EXT + $215    ; the object being drawn is grey
WV_LVL          = EXT + $216    ; the area whose layout is cached, plus 1
WV_STL          = EXT + $217    ; its first column's address (banks 0-1 at $8000)
WV_STH          = EXT + $218
WV_COLS         = EXT + $219    ; its columns of 32 pixels
WV_AHEAD        = EXT + $21A    ; non-zero while the hack makes an entry ahead
WV_AXL          = EXT + $21B    ; its 16-bit screen x
WV_AXH          = EXT + $21C
WV_PLVL         = EXT + $21D    ; the area of the records, plus 1
WV_TRANS        = EXT + $21E    ; the slot whose behaviour runs translated ($FF: none)
WV_SVY          = EXT + $21F
WV_DL           = EXT + $220    ; translation: the object's x less Ryu's, 16-bit
WV_DH           = EXT + $221
WV_OFL          = EXT + $222    ; the 16-bit x less the translated x
WV_OFH          = EXT + $223
WV_SHOTS        = EXT + $224    ; ACTIVE+1, ACTIVE+2 before the behaviour (+1, +2)
WV_SX           = EXT + $227    ; Ryu's x before it
WV_TX           = EXT + $228    ; the object's x it saw
WV_WL           = EXT + $229    ; a probe of the background: its x in the area, 16-bit
WV_WH           = EXT + $22A
WV_WX           = EXT + $22B    ; the game's probe: 9-bit x (WX, WA), y
WV_WA           = EXT + $22C
WV_PY           = EXT + $22D
WV_HALF         = EXT + $22E    ; bit 4 of its x: the right 16 pixels of the column
WV_COLL         = EXT + $22F    ; its column of 32 pixels
WV_COLH         = EXT + $230
WV_ROW          = EXT + $231    ; its row of 16 pixels (0-11)
WV_SV1D         = EXT + $232    ; the game's banks and pointer, kept while the layout is read
WV_SV1E         = EXT + $233
WV_SV24         = EXT + $234
WV_SV50         = EXT + $235
WV_SV51         = EXT + $236
WV_BYTE         = EXT + $237
WV_SPDL         = EXT + $238    ; an orb's x past the original one, signed 16-bit
WV_SPDH         = EXT + $239
WV_I            = EXT + $23A    ; the entry looked at
WV_C            = EXT + $23B    ; entries left to look at
WV_D            = EXT + $23C    ; blocks early
WV_R            = EXT + $23D    ; the record being run
WV_S53          = EXT + $23E    ; the object loop's bytes kept while a record runs
WV_S46          = EXT + $23F
WX_LO           = EXT + $240    ; per slot (24): the 8-bit x last seen,
WX_HI           = EXT + $258    ; the high byte of the 16-bit screen x,
WX_ACT          = EXT + $270    ; and 0 for a slot not followed (free, or a new object)
WAKE            = EXT + $288    ; non-zero once Ryu's attack hit it in a margin
SLEEP           = EXT + $2A0    ; 1 made ahead asleep, 3 its second turn, 2 asleep; 0 awake
SV_XSL          = EXT + $2B8    ; an asleep object's speeds and in-air bit, kept
SV_XSH          = EXT + $2D0
SV_YSL          = EXT + $2E8
SV_YSH          = EXT + $500
SV_ST           = EXT + $518
EARLY           = EXT + $530    ; a bit per entry: made ahead (32 bytes)
SR_ENTRY        = EXT + $550    ; slotless records: the entry + 1 (0: free),
SR_XL           = EXT + $558    ; its x in the area,
SR_XH           = EXT + $560
SR_Y            = EXT + $568    ; y, picture and attributes
SR_ACT          = EXT + $570
SR_ATR          = EXT + $578
RS_ENTRY        = EXT + $580    ; the reserve: the entry + 1 (0: free),
RS_XHI          = EXT + $584    ; the high byte of its screen x,
RS_BYTES        = EXT + $590    ; and its slot's bytes: column C at RS_BYTES + 4 C ($590-$5EF)
SV_COL          = EXT + $5F0    ; a lent slot's bytes ($5F0-$607)
WV_S47          = EXT + $608
DB_N            = EXT + $609    ; the slots lent for the records' pictures
DB_SLOT         = EXT + $610    ; per one (12): the slot,
DB_ACTION       = EXT + $61C    ; and its bytes
DB_ATTR         = EXT + $628
DB_X            = EXT + $634
DB_Y            = EXT + $640
DB_WL           = EXT + $64C
DB_WH           = EXT + $658
DB_WA           = EXT + $664
DB_SL           = EXT + $670
WV_SVX          = EXT + $67C
WV_PLAY         = EXT + $67D    ; non-zero: the play loop ran this frame
WV_IDLE         = EXT + $67E    ; NMIs since the play loop's last sprite page
WV_EXN          = EXT + $67F    ; the second page's sprites placed (4 per sprite)
EXTRA_OAM       = EXT + $300    ; the second sprite page ($5007 bit 2): the margins' pieces
EXTRA_HIGH      = EXT + $400    ; + 4 n: its sprite n's high byte of x; + 1: bit 0 grey

.segment "CODE"
.org $2000

; ---------------------------------------------------------------------------- ;
; The reset (the vector at $FFFC, the widescreen's one hook of its own): the margin asked for once,
; the widest (the core gives the host's), then the game's reset after its SEI / CLD. With the
; margins' enemies off nothing else of the hack runs: the game is the original, cycle for cycle
; after the reset's first wait.
.ifdef EUROPE
RESET           = $FB5F
.elseif .defined(JAPAN)
RESET           = $FB23
.else
RESET           = $FB62
.endif
wide_boot:
    SEI
    CLD
    LDA      #MAX_MARGIN                ; 2
    STA      WIDE_REQ                   ; 4
    NOP                                 ; 2
    JMP      @on                        ; 3
@on:
    JMP      RESET + 2                  ; 3: 14 cycles, two turns of the reset's first wait
                                        ; (BIT $2002 / BPL, 7 cycles a turn), which then ends at
                                        ; the original's cycle

; ---------------------------------------------------------------------------- ;
; The NMI's end ($D618, in place of LDA #$80 / STA $15 / INC $C1): the extension's settings for the
; next frame. The registers are the NMI's (it restores them after).
wide_nmi:
    LDA      WIDE_HOST
    CMP      #MAX_MARGIN
    BCC      @margin
    LDA      #MAX_MARGIN
@margin:
    AND      #$F8
    STA      WV_M
    STA      WIDE_REQ
    LDA      #$00
    STA      WIDE_LEFT
    STA      WIDE_RIGHT
    LDA      #$FF
    STA      WV_TRANS
    LDA      WIDE_OPTIONS
    AND      #OPT_ENEMIES
    BEQ      @objects
    LDA      WV_M
    AND      #$F0                       ; whole blocks of 16 pixels
@objects:
    STA      WV_MO
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    STA      WV_K
    SEC                                 ; LO = -MO, HI = 256 + MO
    LDA      #$00
    SBC      WV_MO
    STA      WV_LOL
    LDA      #$00
    SBC      #$00
    STA      WV_LOH
    LDA      WV_MO
    STA      WV_HIL
    LDA      #$01
    STA      WV_HIH
    LDA      WIDE_OPTIONS
    AND      #OPT_ATTACKS_4_3
    EOR      #OPT_ATTACKS_4_3
    STA      WV_REACH
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    EOR      #OPT_FREEZE
    STA      WV_AWAKE
    LDA      WIDE_OPTIONS               ; without no_slowdown (its component writes 255): the
    AND      #OPT_NO_SLOWDOWN           ; lines that pay for the hack's work
    BNE      @clocked
    LDA      #HACK_LINES_0
    LDX      WV_MO                      ; the lines in play only (the play loop's frame, below):
    BEQ      @lines                     ; elsewhere the game's own timing
    LDX      WV_PLAY
    BEQ      @lines
    LDA      #HACK_LINES
    LDX      WV_AWAKE                   ; the awake enemies of the margins cost more
    BEQ      @lines
    LDA      #HACK_LINES_AWAKE
@lines:
    STA      WIDE_OVERCLOCK
@clocked:
    LDA      WV_IDLE                    ; two frames without the play loop's sprite page (an
    CMP      #2                         ; area's load, Ryu's death, a cut scene: the game's other
    BCS      @idle                      ; builds): the sprites within the screen and no second
    INC      WV_IDLE                    ; page, as the original
    BNE      @kept
@idle:
    LDA      #$00
    STA      WIDE_LAYOUT
@kept:
    LDA      #$00
    STA      WV_PLAY
    LDA      #$80
    STA      $15
    INC      $C1
    RTS

; ---------------------------------------------------------------------------- ;
; No slowdown (the component no_slowdown): the NMI's first stores ($D4F3, in place of STA $28 /
; STX $29): nearly a frame more of CPU time each frame (overclock 255), then the NMI goes on.
wide_clock:
    STA      $28
    STX      $29
    LDA      #$FF
    STA      WIDE_OVERCLOCK
    LDA      $28
    RTS

; Smooth scrolling (the component smooth_scroll): the play loop's wait for the NMI ($E242, in
; place of JSR $9BD9), the frame's logic done: the camera across ($3B:$3A) and its fraction ($39),
; the scroll the IRQ gives the next picture's playfield.
wide_smooth:
    LDA      CAM_LO
    STA      REPORT + 1
    LDA      CAM_HI
    STA      REPORT + 2
    LDA      CAM_FRAC
    STA      REPORT + 3
    LDA      #$03
    STA      REPORT
    JMP      WAIT_NMI

; The level select's menu (the component level_select): its display of the area ($DC47, in place
; of JSR $DC73) after A+Right / A+Left changed it: kept to the game's 48 areas, wrapping round
; (the game's own select has no bound).
.ifdef EUROPE
LVL_SHOW        = $DC70
.elseif .defined(JAPAN)
LVL_SHOW        = $DCEC
.else
LVL_SHOW        = $DC73
.endif
wide_lvl:
    LDA      $3D
    BPL      @up
    LDA      #AREAS - 1
    BNE      @set
@up:
    CMP      #AREAS
    BCC      @show
    LDA      #$00
@set:
    STA      $3D
@show:
    JMP      LVL_SHOW

.ifdef JAPAN
; Level select of the Japanese build (the component level_select): the new game's JSR $969F
; ($C710), the debug stage select ($DCB0) called before it, as the USA's left-over call does.
wide_level:
    JSR      $DCB0
    JMP      $969F
.endif

; ---------------------------------------------------------------------------- ;
; The 16-bit screen x of slot X: A = its high byte (Z set when 0), the carry kept. A slot not
; followed yet, or whose x jumped, is taken where its 8-bit x puts it on the screen. MO = 0: 0.
; The slot whose behaviour runs translated, and Ryu then, keep their bytes.
wide_hi:
    PHP
    LDA      WV_MO
    BEQ      @zero
    CPX      WV_TRANS
    BEQ      @same
    TXA
    BNE      @sync
    LDA      WV_TRANS
    BPL      @same
@sync:
    LDA      WX_ACT,x
    BEQ      @new
    LDA      XPOS,x
    CMP      WX_LO,x
    BEQ      @same
    SEC
    SBC      WX_LO,x
    STA      T7                         ; d, the signed change
    CLC
    ADC      #TELEPORT
    CMP      #2 * TELEPORT + 1
    BCS      @new
    CLC
    LDA      WX_LO,x
    ADC      T7
    LDA      T7
    BMI      @negative
    LDA      WX_HI,x
    ADC      #$00
    JMP      @high
@negative:
    LDA      WX_HI,x
    ADC      #$FF
@high:
    STA      WX_HI,x
    LDA      XPOS,x
    STA      WX_LO,x
@same:
    PLP
    LDA      WX_HI,x
    RTS
@new:
    LDA      XPOS,x
    STA      WX_LO,x
    LDA      #$01
    STA      WX_ACT,x
    LDA      #$00
    STA      WX_HI,x
@zero:
    PLP
    LDA      #$00
    RTS

; The slot bits. Y = slot; X lost.
active_y:
    LDX      BYTE_INDEX,y
    LDA      ACTIVE,x
    LDX      BIT_INDEX,y
    AND      BIT_MASK,x
    RTS

set_active:
    LDX      BIT_INDEX,y
    LDA      BIT_MASK,x
    LDX      BYTE_INDEX,y
    ORA      ACTIVE,x
    STA      ACTIVE,x
    RTS

clear_active:
    LDX      BIT_INDEX,y
    LDA      BIT_MASK,x
    EOR      #$FF
    LDX      BYTE_INDEX,y
    AND      ACTIVE,x
    STA      ACTIVE,x
    RTS

; Y = a free enemy slot (23 down to 11), carry set; carry clear when none. X lost.
find_free:
    LDY      #$17
@next:
    JSR      active_y
    BEQ      @found
    DEY
    CPY      #$0B
    BCS      @next
    CLC
    RTS
@found:
    SEC
    RTS

; A = the free enemy slots. X, Y lost.
free_count:
    LDA      #$00
    STA      T4
    LDY      #$0B
@next:
    JSR      active_y
    BNE      @used
    INC      T4
@used:
    INY
    CPY      #$18
    BCC      @next
    LDA      T4
    RTS

; T3 = the bit of entry WV_I, X its byte.
entry_bit:
    LDA      WV_I
    AND      #$07
    TAX
    LDA      BIT_MASK,x
    STA      T3
    LDA      WV_I
    LSR      A
    LSR      A
    LSR      A
    TAX
    RTS

; ---------------------------------------------------------------------------- ;
; The free slot search's end ($9206, in place of STA $0048,Y; the slot in $09): a new object.
wide_alloc:
    STA      ACTIVE,y
    LDX      $09
    LDA      #$00
    STA      WX_ACT,x
    STA      WAKE,x
    STA      SLEEP,x
    RTS

; The object loop's end of a slot ($E2D5, in place of LDY $53 / DEY): a free slot is no longer
; followed. The flags are DEY's.
wide_slot_end:
    LDY      OBJ_INDEX
    JSR      active_y
    BNE      @on
    LDX      OBJ_INDEX
    LDA      #$00
    STA      WX_ACT,x
    STA      WAKE,x
    STA      SLEEP,x
@on:
    LDY      OBJ_INDEX
    DEY
    RTS

; The object loop's animation ($E2B3, in place of JSR $9293): held while the object sleeps in a
; margin.
wide_anim:
    LDX      OBJ_INDEX
    LDA      SLEEP,x
    CMP      #$02
    BNE      @run
    JSR      wide_hi
    BEQ      @run
    LDA      WAKE,x
    BNE      @run
    RTS
@run:
    JMP      ANIMATION

; ---------------------------------------------------------------------------- ;
; The object loop's behaviour ($E2B6, in place of JSR $C614): an enemy (slots 11-23) outside the
; original screen runs it translated (wide_translated); one made ahead asleep runs its first turn
; (its kind's start), then sleeps until it is on the screen, where the game would have made it.
wide_behaviour:
    LDX      OBJ_INDEX
    CPX      #$0B
    BCS      @enemy
    CPX      #$08                       ; Ryu's weapons in a margin (ryu_attacks_4_3 off): the
    BCC      @game                      ; Windmill Star finds its way back to him from there
    JSR      wide_hi
    BEQ      @game
    JMP      wide_translated
@enemy:
    JSR      wide_hi
    BNE      @margin
.ifdef FORCE_TRANSLATE
    LDA      WV_MO                      ; a test build: translated on the screen too
    BEQ      @screen
    LDA      SLEEP,x
    BNE      @screen
    JMP      wide_translated
@screen:
.endif
    LDA      SLEEP,x                    ; on the screen: an asleep one goes on as made
    BEQ      @game
    JSR      wide_wake
    LDX      OBJ_INDEX
@game:
    JMP      BEHAVIOUR
@margin:
    LDA      WAKE,x
    BNE      @awake
    LDA      SLEEP,x
    BEQ      @awake                     ; walked off, a shot, from behind: awake
    CMP      #$01
    BEQ      @first
    CMP      #$03
    BEQ      @second
    JMP      sleep_hold
@first:
    JSR      wide_translated            ; its kind's start
    LDX      OBJ_INDEX
    JSR      sleep_save
    LDA      #$03
    STA      SLEEP,x
    JMP      sleep_hold
@second:
    LDA      #$02                       ; its picture set by the animation: asleep from now
    STA      SLEEP,x
    JSR      sleep_hold
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_HI_SLOTLESS
    BEQ      @rts
    JMP      slotless_capture
@awake:
    JMP      wide_translated
@rts:
    RTS

; Slot X's speeds and in-air bit kept; held still while it sleeps (the scroll still moves it).
sleep_save:
    LDA      XSPL,x
    STA      SV_XSL,x
    LDA      XSPH,x
    STA      SV_XSH,x
    LDA      YSPL,x
    STA      SV_YSL,x
    LDA      YSPH,x
    STA      SV_YSH,x
    LDA      STATE_TEMP
    AND      #$40
    STA      SV_ST,x
    RTS

sleep_hold:
    LDA      #$00
    STA      XSPL,x
    STA      XSPH,x
    STA      YSPL,x
    STA      YSPH,x
    LDA      STATE_TEMP
    AND      #$BF
    STA      STATE_TEMP
    RTS

; Slot X wakes: its speeds and in-air bit back.
wide_wake:
    LDA      SLEEP,x
    BEQ      @rts
    CMP      #$01
    BEQ      @clear
    LDA      SV_XSL,x
    STA      XSPL,x
    LDA      SV_XSH,x
    STA      XSPH,x
    LDA      SV_YSL,x
    STA      YSPL,x
    LDA      SV_YSH,x
    STA      YSPH,x
    LDA      SV_ST,x
    ORA      STATE,x
    STA      STATE,x
    CPX      OBJ_INDEX                  ; in the object loop: its copy too
    BNE      @clear
    LDA      SV_ST,x
    ORA      STATE_TEMP
    STA      STATE_TEMP
@clear:
    LDA      #$00
    STA      SLEEP,x
@rts:
    RTS

; The behaviour of object X outside the original screen. The game's behaviours compare 8-bit x
; (Ryu's, the object's): for the time of the behaviour, the object and Ryu are put on the screen
; the same distance apart (at most 120 pixels either way, around x 128: the game's differences are
; signed 8-bit), then the object's move is added to its 16-bit x, Ryu put back, and the objects the
; behaviour made (its shots, enemy slots free before) moved by the same offset.
wide_translated:
    STX      WV_TRANS
    LDA      XPOS
    STA      WV_SX
    SEC                                 ; d = the object's 16-bit x - Ryu's
    LDA      WX_LO,x
    SBC      XPOS
    STA      WV_DL
    LDA      WX_HI,x
    SBC      #$00
    STA      WV_DH
    BMI      @left
    BNE      @right_far
    LDA      WV_DL
    CMP      #121
    BCC      @placed
@right_far:
    LDA      #120
    STA      WV_DL
    LDA      #$00
    STA      WV_DH
    BEQ      @placed
@left:
    CMP      #$FF
    BNE      @left_far
    LDA      WV_DL
    CMP      #$88                       ; -120
    BCS      @placed
@left_far:
    LDA      #$88
    STA      WV_DL
    LDA      #$FF
    STA      WV_DH
@placed:
    LDA      WV_DH                      ; Ryu at 128 - d / 2, the object d further
    CMP      #$80
    LDA      WV_DL
    ROR      A
    STA      T0
    SEC
    LDA      #$80
    SBC      T0
    STA      XPOS
    CLC
    ADC      WV_DL
    STA      XPOS,x
    STA      WV_TX
    SEC                                 ; the offset back: 16-bit x - translated x
    LDA      WX_LO,x
    SBC      WV_TX
    STA      WV_OFL
    LDA      WX_HI,x
    SBC      #$00
    STA      WV_OFH
    LDA      ACTIVE + 1                 ; the enemy slots in use before
    STA      WV_SHOTS + 1
    LDA      ACTIVE + 2
    STA      WV_SHOTS + 2
    JSR      BEHAVIOUR
    LDX      WV_TRANS
    CLC                                 ; its move, on its 16-bit x
    LDA      XPOS,x
    ADC      WV_OFL
    STA      WX_LO,x
    STA      XPOS,x
    LDA      #$00
    ADC      WV_OFH
    STA      WX_HI,x
    LDA      #$01
    STA      WX_ACT,x
    LDA      WV_SX
    STA      XPOS
    LDA      #$FF
    STA      WV_TRANS
    LDY      #$0B                       ; the objects it made
@made:
    LDX      BYTE_INDEX,y
    LDA      WV_SHOTS,x
    EOR      #$FF
    AND      ACTIVE,x
    LDX      BIT_INDEX,y
    AND      BIT_MASK,x
    BEQ      @next
    CLC
    LDA      XPOS,y
    ADC      WV_OFL
    STA      XPOS,y
    STA      WX_LO,y
    LDA      #$00
    ADC      WV_OFH
    STA      WX_HI,y
    LDA      #$01
    STA      WX_ACT,y
@next:
    INY
    CPY      #$18
    BCC      @made
    LDX      OBJ_INDEX
    RTS

; The object loop's collision with the background ($E2C6, in place of JSR $C49B): skipped while the
; object sleeps in a margin. Outside the screen, wide_tile reads its tiles.
wide_background:
    LDA      SLEEP,x
    CMP      #$02
    BCC      @run
    JSR      wide_hi
    BEQ      @run
    LDA      WAKE,x
    BNE      @run
    RTS
@run:
    JMP      BG_COLLISION

; Projectiles kept on their maker ($C551, in place of LDA $0550,Y / STA $0550,X): its 16-bit x too.
wide_fix_owner:
    LDA      WV_MO
    BEQ      @plain
    TXA
    PHA
    TYA
    TAX
    JSR      wide_hi
    PLA
    TAX
    CPX      WV_TRANS
    BEQ      @translated
    LDA      WX_LO,y
    STA      XPOS,x
    STA      WX_LO,x
    LDA      WX_HI,y
    STA      WX_HI,x
    LDA      #$01
    STA      WX_ACT,x
    RTS
@translated:                            ; its 8-bit x in the translated frame
    SEC
    LDA      WX_LO,y
    SBC      WV_OFL
    STA      XPOS,x
    RTS
@plain:
    LDA      XPOS,y
    STA      XPOS,x
    RTS

; ---------------------------------------------------------------------------- ;
; A tile of the background under the object of the loop ($C4CF and $C4FE, the object's collision
; with the background, in place of JSR $977C): X and A the 9-bit x of the probe (the object's x
; plus the camera's x & 31, plus or less its half width), Y its y; Y = the collision nibble back.
; The game keeps the collisions around the screen only (the ring at $0300, a column of 32 pixels in
; 15 bytes): a probe of an object outside the original screen reads the area's layout (banks 0-1)
; and the collision bytes of its block (bank 3) instead, as the column fill ($9D92) writes them.
wide_tile:
    STX      WV_WX
    STA      WV_WA
    STY      WV_PY
    LDX      OBJ_INDEX
    JSR      wide_hi
    BNE      @wide
.ifdef FORCE_LAYOUT
    LDA      WV_MO                      ; a test build: the layout on the screen too
    BNE      @wide
.endif
    LDX      WV_WX
    LDA      WV_WA
    LDY      WV_PY
    JMP      TILE_AT
@wide:
    CLC                                 ; the object's own 9-bit x
    LDA      XPOS,x
    ADC      BG_FINE
    STA      T0
    LDA      #$00
    ADC      #$00
    STA      T1
    SEC                                 ; the probe's offset from it
    LDA      WV_WX
    SBC      T0
    STA      T0
    LDA      WV_WA
    AND      #$01
    SBC      T1
    STA      T1
    LDA      T0                         ; sign: a small offset either way
    CMP      #$80
    LDA      #$00
    BCC      @positive
    LDA      #$FF
@positive:
    STA      T1
    CLC                                 ; the area's x: 16-bit x + offset + camera
    LDA      WX_LO,x
    ADC      T0
    STA      WV_WL
    LDA      WX_HI,x
    ADC      T1
    STA      WV_WH
    CLC
    LDA      WV_WL
    ADC      CAM_LO
    STA      WV_WL
    LDA      WV_WH
    ADC      CAM_HI
    STA      WV_WH
    BPL      @column
    LDA      #$00                       ; before the area: its first column
    STA      WV_WL
    STA      WV_WH
@column:
    LDA      WV_WL
    AND      #$10
    STA      WV_HALF
    LDA      WV_WH
    STA      WV_COLH
    LDA      WV_WL
    LDY      #$05
@shift:
    LSR      WV_COLH
    ROR      A
    DEY
    BNE      @shift
    STA      WV_COLL
    SEC                                 ; the row, as the game finds it
    LDA      WV_PY
    SBC      #$30
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    CMP      #12                        ; past the six blocks: nothing
    BCS      @empty
    STA      WV_ROW
    JSR      collision_byte
    LDX      WV_HALF                    ; the left 16 pixels in the high nibble
    BNE      @low
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    TAY
    RTS
@low:
    AND      #$0F
    TAY
    RTS
@empty:
    LDY      #$00
    RTS

; The collision byte of row WV_ROW of column WV_COL: the game's banks mapped for it and put back.
collision_byte:
    LDA      BANK_8000
    STA      WV_SV1D
    LDA      BANK_A000
    STA      WV_SV1E
    LDA      LAST_BANK
    STA      WV_SV24
    LDA      PTR
    STA      WV_SV50
    LDA      PTR + 1
    STA      WV_SV51
    LDX      LEVEL                      ; the area's start and length, once
    INX
    CPX      WV_LVL
    BEQ      @cached
    STX      WV_LVL
    DEX
    LDA      AREA_SCREENS,x             ; bank 4, at $8000 in play
    AND      #$0F
    CLC
    ADC      #$01
    ASL      A
    ASL      A
    ASL      A
    STA      WV_COLS
    LDA      #$01
    JSR      SELECT_A000
    LDX      LEVEL
    LDA      AREA_START_LO,x
    STA      WV_STL
    LDA      AREA_START_HI,x
    STA      WV_STH
@cached:
    LDA      WV_COLH                    ; past the area's end: its last column
    BNE      @last
    LDA      WV_COLL
    CMP      WV_COLS
    BCC      @in
@last:
    LDA      #$00
    STA      WV_COLH
    LDX      WV_COLS
    DEX
    STX      WV_COLL
@in:
    LDA      WV_COLL                    ; the block's address: start + 6 column + row / 2
    ASL      A
    STA      T0
    LDA      #$00
    ROL      A
    STA      T1                         ; 2 column
    LDA      T0
    ASL      A
    STA      T2
    LDA      T1
    ROL      A
    STA      T3                         ; 4 column
    CLC
    LDA      T0
    ADC      T2
    STA      PTR
    LDA      T1
    ADC      T3
    STA      PTR + 1
    LDA      WV_ROW
    LSR      A
    CLC
    ADC      PTR
    STA      PTR
    LDA      PTR + 1
    ADC      #$00
    STA      PTR + 1
    CLC
    LDA      PTR
    ADC      WV_STL
    STA      PTR
    LDA      PTR + 1
    ADC      WV_STH
    STA      PTR + 1
    LDA      #$00                       ; banks 0 and 1: the layouts
    JSR      SELECT_8000
    LDA      #$01
    JSR      SELECT_A000
    LDY      #$00
    LDA      (PTR),y                    ; the block
    ASL      A                          ; its two bytes, the bottom one for an odd row
    STA      T0
    LDA      #$00
    ROL      A
    STA      T1
    LDA      WV_ROW
    AND      #$01
    ORA      T0
    CLC
    ADC      BGCOLL
    STA      PTR
    LDA      T1
    ADC      BGCOLL + 1
    STA      PTR + 1
    LDA      #$03                       ; bank 3: the collision bytes
    JSR      SELECT_A000
    LDY      #$00
    LDA      (PTR),y
    STA      WV_BYTE
    LDA      WV_SV1D                    ; the game's banks back
    JSR      SELECT_8000
    LDA      WV_SV1E
    JSR      SELECT_A000
    LDA      WV_SV24
    STA      LAST_BANK
    LDA      WV_SV50
    STA      PTR
    LDA      WV_SV51
    STA      PTR + 1
    LDA      WV_BYTE
    RTS

; ---------------------------------------------------------------------------- ;
; object_move's sideways move, to the left ($D478, in place of LDA $0550,X / SBC $09 / BCS $D4A7,
; the carry the fraction's): carry set when object X stays. The original keeps it when the 8-bit
; subtract does not borrow; with the objects' margin, while its 16-bit x is in [LO, HI). Ryu's
; weapons (slots 8-10) keep the original test with ryu_attacks_4_3.
wide_move_sub:
    LDA      XPOS,x
    SBC      $09
    STA      T0
    ROL      T1
    JSR      move_gate
    BEQ      @game
    JSR      wide_hi
    LDA      T1
    LSR      A
    LDA      WX_HI,x
    SBC      #$00
    STA      WX_HI,x
    LDA      T0
    STA      WX_LO,x
    LDA      #$01
    STA      WX_ACT,x
    JSR      in_band
    LDA      T0
    RTS
@game:
    LDA      T1
    LSR      A
    LDA      T0
    RTS

; The same to the right ($D494, in place of LDA $0550,X / ADC $09 / BCC $D4A7): carry clear when
; it stays.
wide_move_add:
    LDA      XPOS,x
    ADC      $09
    STA      T0
    ROL      T1
    JSR      move_gate
    BEQ      @game
    JSR      wide_hi
    LDA      T1
    LSR      A
    LDA      WX_HI,x
    ADC      #$00
    STA      WX_HI,x
    LDA      T0
    STA      WX_LO,x
    LDA      #$01
    STA      WX_ACT,x
    JSR      in_band
    LDA      T0
    BCS      @keep
    SEC
    RTS
@keep:
    CLC
    RTS
@game:
    LDA      T1
    LSR      A
    LDA      T0
    RTS

; Z set: slot X takes the game's own test (no objects' margin, or Ryu's weapons kept to 4:3).
move_gate:
    LDA      WV_MO
    BEQ      @rts
    CPX      #$08
    BCC      @wide
    CPX      #$0B
    BCS      @wide
    LDA      WV_REACH
    RTS
@wide:
    LDA      #$01
@rts:
    RTS

; Carry set: slot X's 16-bit x is in [LO, HI).
in_band:
    LDA      WX_LO,x
    CMP      WV_LOL
    LDA      WX_HI,x
    SBC      WV_LOH
    BVC      @lo
    EOR      #$80
@lo:
    BMI      @out
    LDA      WX_LO,x
    CMP      WV_HIL
    LDA      WX_HI,x
    SBC      WV_HIH
    BVC      @hi
    EOR      #$80
@hi:
    BPL      @out
    SEC
    RTS
@out:
    CLC
    RTS

; ---------------------------------------------------------------------------- ;
; The sprites. The play loop's clear of the sprite page ($E2F0, in place of JSR $9E16): the game's
; page keeps the pieces on the screen, at the places and in the order of the original's; the
; pieces in the margins go to the second page ($5007 bit 2, sprites free of the extents, bit 1),
; whose 64 sprites are hidden here.
wide_draw_start:
    LDA      #$06
    STA      WIDE_LAYOUT
    LDX      #$00
    STX      WV_IDLE
    STX      WV_EXN
    LDA      #$F0
@hide:
    STA      EXTRA_OAM,x
    INX
    INX
    INX
    INX
    BNE      @hide
    JMP      CLEAR_SPRITES

; An object's origin (bank 4 $9E74, in place of LDA $0550,X / STA $0D; X the slot, Y kept): the high
; byte of its 16-bit x, and whether it is drawn grey (asleep in a margin, margin_freeze_tint).
wide_draw_origin:
    LDA      XPOS,x
    STA      SPRITE_X
    JSR      wide_hi
    STA      WV_OH
    LDA      #$00
    STA      WV_TINT
    LDA      WIDE_OPTIONS
    AND      #OPT_TINT
    BEQ      @rts
    LDA      WV_OH
    BEQ      @rts
    LDA      SLEEP,x
    CMP      #$02
    BCC      @rts
    LDA      WAKE,x
    BNE      @rts
    LDA      #$01
    STA      WV_TINT
@rts:
    RTS

; A piece to the left of the origin (bank 4 $9ECD, in place of SEC / LDA $0D / SBC $0F / BCC $9F24 /
; STA $0203,X), and one to its right ($9EDA, A its offset, in place of CLC / ADC $0D / BCS $9F24 /
; STA $0203,X): X the OAM offset, Y kept. Carry set: the piece is past the margins, skipped as the
; game skips one past the screen's edge; otherwise its x and its high byte are written.
wide_piece_neg:
    SEC
    LDA      SPRITE_X
    SBC      SPRITE_OFF
    STA      T0
    LDA      WV_OH
    SBC      #$00
    JMP      piece_place
wide_piece_pos:
    CLC
    ADC      SPRITE_X
    STA      T0
    LDA      WV_OH
    ADC      #$00
piece_place:
    BEQ      @screen
    STA      T1
    LDA      WV_MO                      ; no objects' margin: skipped as the original's
    BEQ      @skip
    LDA      T1
    CMP      #$01
    BNE      @left
    LDA      T0                         ; right margin: x - 256 < M
    CMP      WV_M
    BCS      @skip
    BCC      @show
@left:
    CMP      #$FF
    BNE      @skip
    LDA      #$F8                       ; left margin: x >= -M - 8 (a sprite is 8 wide)
    SEC
    SBC      WV_M
    STA      T2
    LDA      T0
    CMP      T2
    BCC      @skip
@show:                                  ; the piece on the second page, skipped by the game's
    STX      T2                         ; build (its sprites and order the original's): its y,
    TYA                                 ; tile and attributes as the game's build works them out
    PHA                                 ; ($9EE2-$9F14), Y and X kept
    INY
    LDA      (OBJ_PTR),y                ; y offset, signed
    BMI      @up
    CLC
    ADC      SPRITE_Y
    BCS      @gone
    BCC      @y
@up:
    CLC
    ADC      SPRITE_Y
    BCC      @gone
@y:
    LDX      WV_EXN                     ; past 64 pieces the page fills again from its start
    STA      EXTRA_OAM,x
    INY
    LDA      (OBJ_PTR),y
    STA      EXTRA_OAM + 1,x
    LDY      SPRITE_N
    LDA      SPRITE_ATTR
    AND      #$E0
    EOR      (ATTR_PTR),y
    STA      EXTRA_OAM + 2,x
    LDA      T0
    STA      EXTRA_OAM + 3,x
    LDA      T1
    STA      EXTRA_HIGH,x
    LDA      WV_TINT
    STA      EXTRA_HIGH + 1,x
    TXA
    CLC
    ADC      #$04
    STA      WV_EXN
@gone:
    PLA
    TAY
    LDX      T2
    SEC
    RTS
@screen:
    LDA      T0
    STA      OAM_X,x
    CLC
    RTS
@skip:
    SEC
    RTS

; The sprite build ($E2F3, in place of JSR $9E24): the records' pictures (slotless sleepers, the
; reserve's objects) drawn through free enemy slots lent for the build, given back after.
wide_draw:
    LDA      #$00
    STA      DB_N
    LDA      WV_MO
    BEQ      @build
    LDX      #SR_COUNT - 1
@slotless:
    LDA      SR_ENTRY,x
    BEQ      @slotless_next
    SEC                                 ; its screen x: the area's less the camera's
    LDA      SR_XL,x
    SBC      CAM_LO
    STA      T0
    LDA      SR_XH,x
    SBC      CAM_HI
    STA      T1
    LDA      SR_ACT,x
    STA      T2
    LDA      SR_ATR,x
    STA      T3
    LDA      SR_Y,x
    STA      T4
    LDA      #$02
    STA      T5
    STX      WV_R
    JSR      draw_lend
    LDX      WV_R
@slotless_next:
    DEX
    BPL      @slotless
    LDX      #RS_COUNT - 1
@reserve:
    LDA      RS_ENTRY,x
    BEQ      @reserve_next
    LDA      RS_BYTES + 4 * COL_X,x
    STA      T0
    LDA      RS_XHI,x
    STA      T1
    LDA      RS_BYTES + 4 * COL_ACTION,x
    STA      T2
    LDA      RS_BYTES + 4 * COL_ATTR,x
    STA      T3
    LDA      RS_BYTES + 4 * COL_Y,x
    STA      T4
    LDA      #$00
    STA      T5
    STX      WV_R
    JSR      draw_lend
    LDX      WV_R
@reserve_next:
    DEX
    BPL      @reserve
@build:
    JSR      BUILD_SPRITES
    LDX      DB_N
    BEQ      @done
@back:
    DEX
    STX      WV_R
    LDY      DB_SLOT,x
    LDA      DB_ACTION,x
    STA      ACTION,y
    LDA      DB_ATTR,x
    STA      ATTR,y
    LDA      DB_X,x
    STA      XPOS,y
    LDA      DB_Y,x
    STA      YPOS,y
    LDA      DB_WL,x
    STA      WX_LO,y
    LDA      DB_WH,x
    STA      WX_HI,y
    LDA      DB_WA,x
    STA      WX_ACT,y
    LDA      DB_SL,x
    STA      SLEEP,y
    JSR      clear_active
    LDX      WV_R
    BNE      @back
@done:
    RTS

; A record drawn through a free enemy slot: T0/T1 its screen x, T2 picture, T3 attributes, T4 y,
; T5 its sleep (2: grey with the tint).
draw_lend:
    LDA      DB_N
    CMP      #DB_MAX
    BCS      @rts
    JSR      find_free
    BCC      @rts
    LDX      DB_N
    TYA
    STA      DB_SLOT,x
    LDA      ACTION,y
    STA      DB_ACTION,x
    LDA      ATTR,y
    STA      DB_ATTR,x
    LDA      XPOS,y
    STA      DB_X,x
    LDA      YPOS,y
    STA      DB_Y,x
    LDA      WX_LO,y
    STA      DB_WL,x
    LDA      WX_HI,y
    STA      DB_WH,x
    LDA      WX_ACT,y
    STA      DB_WA,x
    LDA      SLEEP,y
    STA      DB_SL,x
    INC      DB_N
    LDA      T2
    STA      ACTION,y
    LDA      T3
    STA      ATTR,y
    LDA      T0
    STA      XPOS,y
    STA      WX_LO,y
    LDA      T1
    STA      WX_HI,y
    LDA      #$01
    STA      WX_ACT,y
    LDA      T4
    STA      YPOS,y
    LDA      T5
    STA      SLEEP,y
    LDA      #$00
    STA      WAKE,y
    JSR      set_active
@rts:
    RTS

; ---------------------------------------------------------------------------- ;
; The collisions of Ryu's attacks (bank 14 $CA5D and $CA70: the sword, his slots 0-2 at Y; $CB2F:
; his special weapons, slots 8-10 at Y; in place of LDA $0550,X, X the target): the target's x as
; the game's 8-bit compare sees it from its attacker, the two objects' 16-bit x apart. With
; ryu_attacks_4_3 a target outside the original screen is out of reach, and so is an asleep one
; in a margin; off, both are hit there (an asleep one woken). The carry is kept.
wide_hit_x:
    PHP
    LDA      WV_MO
    BEQ      @plain
    JSR      wide_hi
    BEQ      @relative                  ; on the screen
    LDA      WV_REACH
    BEQ      @away
@relative:
    JSR      relative_x
    PLP
    RTS
@away:
    LDA      XPOS,y
    EOR      #$80
    PLP
    RTS
@plain:
    LDA      XPOS,x
    PLP
    RTS

; An enemy's touch of Ryu (bank 14 $CC33, in place of LDA $0550,Y, Y the enemy): its x as Ryu's
; 8-bit compare sees it, from their 16-bit x; an asleep one in a margin touches nothing. The carry
; is kept; Y kept.
wide_touch_x:
    PHP
    LDA      WV_MO
    BEQ      @plain
    TYA
    TAX
    JSR      wide_hi
    BEQ      @relative
    LDA      SLEEP,x
    CMP      #$02
    BCC      @relative
    LDA      WAKE,x
    BNE      @relative
    LDA      XPOS
    EOR      #$80
    PLP
    RTS
@relative:
    LDY      #$00
    JSR      relative_x
    PHA
    TXA
    TAY
    PLA
    PLP
    RTS
@plain:
    LDA      XPOS,y
    PLP
    RTS

; A = target X's 8-bit x as seen from slot Y: Y's x plus their 16-bit distance within 128 pixels,
; else 128 pixels from Y. X, Y kept.
relative_x:
    TXA
    PHA
    TYA
    TAX
    JSR      wide_hi
    PLA
    TAX
    SEC
    LDA      WX_LO,x
    SBC      WX_LO,y
    STA      T5
    LDA      WX_HI,x
    SBC      WX_HI,y
    BEQ      @positive
    CMP      #$FF
    BNE      @far
    LDA      T5
    BMI      @near
    BPL      @far
@positive:
    LDA      T5
    BMI      @far
@near:
    CLC
    LDA      XPOS,y
    ADC      T5
    RTS
@far:
    LDA      XPOS,y
    EOR      #$80
    RTS

; An enemy hit by Ryu (bank 14 $CAB2 and $CB68, in place of DEC $05F8,X): an asleep one wakes.
; The flags are DEC's.
wide_damage:
    LDA      SLEEP,x
    BEQ      @hit
    LDA      #$01
    STA      WAKE,x
    JSR      wide_wake
@hit:
    DEC      HEALTH,x
    RTS

; The orbs' tests (bank 4 $97C4 its item picked up, $9976 the sword, $99D1 the weapons; in place
; of LDA $04F0,X / AND #$04, X the orb): an orb outside the original screen is passed over, as a
; hidden one is, until it is on the screen.
wide_orb_hidden:
    LDA      ATTR,x
    AND      #$04
    BNE      @rts
    JSR      wide_hi
    BEQ      @rts
    LDA      #$04
@rts:
    RTS

; ---------------------------------------------------------------------------- ;
; The orbs' list, going right (bank 4 $9F3A, in place of SEC / LDA ($BA),Y / SBC #$10 / CMP $40 /
; BNE $9F4B): carry set when orb Y is hung now. The game hangs it at x $FF when its block less 16
; is the camera's; within the margin, up to K blocks earlier, 16 pixels further each, once its slot
; ((Y & 3) | 4) holds no object on the original screen. Y kept.
wide_orb_right:
    CLC
    LDA      CUR_BLOCK
    ADC      #$10
    STA      T0
    LDA      #$00
    STA      WV_SPDL
    STA      WV_SPDH
    LDA      WV_K
    BNE      @wide
    LDA      (ORB_BLOCKS),y
    CMP      T0
    BEQ      orb_yes
    CLC
    RTS
@wide:
    LDA      (ORB_BLOCKS),y
    SEC
    SBC      T0
    BEQ      orb_yes                    ; its own block: as the game
    BCC      orb_no
    CMP      WV_K
    BEQ      @in
    BCS      orb_no
@in:
    JSR      orb_offset
    JMP      orb_slot

; Going left (bank 4 $9F50, in place of LDX $40 / INX / TXA / CMP ($BA),Y / BNE $9F4B): at x 0
; when its block is the camera's + 1; within the margin, up to K blocks earlier.
wide_orb_left:
    LDX      CUR_BLOCK
    INX
    STX      T0
    LDA      #$00
    STA      WV_SPDL
    STA      WV_SPDH
    LDA      WV_K
    BNE      @wide
    LDA      T0
    CMP      (ORB_BLOCKS),y
    BEQ      orb_yes
    CLC
    RTS
@wide:
    LDA      T0
    SEC
    SBC      (ORB_BLOCKS),y
    BEQ      orb_yes
    BCC      orb_no
    CMP      WV_K
    BEQ      @in
    BCS      orb_no
@in:
    JSR      orb_offset
    SEC
    LDA      #$00
    SBC      WV_SPDL
    STA      WV_SPDL
    LDA      #$00
    SBC      WV_SPDH
    STA      WV_SPDH
orb_slot:                               ; slot (Y & 3) | 4 held by an object on the screen: wait
    TYA
    AND      #$03
    ORA      #$04
    TAX
    TYA
    PHA
    TXA
    TAY
    JSR      active_y
    BEQ      orb_free
    TYA
    TAX
    JSR      wide_hi
    BNE      orb_free
    PLA
    TAY
orb_no:
    CLC
    RTS
orb_free:
    PLA
    TAY
orb_yes:
    SEC
    RTS

; WV_SPD = 16 A.
orb_offset:
    STA      WV_SPDL
    LDA      #$00
    STA      WV_SPDH
    LDA      WV_SPDL
    ASL      A
    ROL      WV_SPDH
    ASL      A
    ROL      WV_SPDH
    ASL      A
    ROL      WV_SPDH
    ASL      A
    ROL      WV_SPDH
    STA      WV_SPDL
    RTS

; The orb's x (bank 4 $9F6C, in place of TYA / STA $0550,X; Y its x, $FF or 0): moved by WV_SPD.
wide_orb_x:
    TYA
    CLC
    ADC      WV_SPDL
    STA      XPOS,x
    STA      WX_LO,x
    LDA      #$00
    ADC      WV_SPDH
    STA      WX_HI,x
    LDA      #$01
    STA      WX_ACT,x
    LDA      #$00
    STA      WAKE,x
    STA      SLEEP,x
    STA      WV_SPDL
    STA      WV_SPDH
    RTS

; ---------------------------------------------------------------------------- ;
; The enemy list's spawn x (bank 14 $C5FE, in place of STA $0550,X; X the slot, A 16 x the entry's
; x, Y the entry, kept). An entry the hack makes ahead takes its place in the margin; an entry the
; game makes at the edge behind the camera (x below 32 going right, from 224 going left: the
; enemies that run in from behind Ryu) is made MO pixels further out, at the wide view's edge, so
; that it comes in from outside the wide view instead of appearing in its middle.
wide_spawn_x:
    STY      WV_SVY
    STA      XPOS,x
    STA      WX_LO,x
    LDA      #$01
    STA      WX_ACT,x
    LDA      #$00
    STA      WX_HI,x
    LDA      WV_AHEAD
    BNE      @ahead
    LDA      WV_MO
    BEQ      @rts
    BIT      DIRECTION
    BMI      @left
    LDA      XPOS,x
    CMP      #$20
    BCS      @rts
    SEC
    SBC      WV_MO
    STA      XPOS,x
    STA      WX_LO,x
    LDA      #$00
    SBC      #$00
    STA      WX_HI,x
    JMP      @rts
@left:
    LDA      XPOS,x
    CMP      #$E0
    BCC      @rts
    CLC
    ADC      WV_MO
    STA      XPOS,x
    STA      WX_LO,x
    LDA      #$00
    ADC      #$00
    STA      WX_HI,x
    JMP      @rts
@ahead:
    LDA      WV_AXL
    STA      XPOS,x
    STA      WX_LO,x
    LDA      WV_AXH
    STA      WX_HI,x
@rts:
    LDY      WV_SVY
    RTS

; The play loop's call of the enemy list (bank 15 $E282, in place of JSR $C56F): the records kept
; and run, the list read ahead, then the game's own spawn.
wide_spawns:
    LDA      #$01
    STA      WV_PLAY
    LDA      LEVEL                      ; a new area, Ryu dying or the margins off: the records
    CLC                                 ; and the entries made ahead forgotten
    ADC      #$01
    CMP      WV_PLVL
    BNE      @reset
    LDA      DYING
    BNE      @reset
    LDA      WV_MO
    BEQ      @reset
    SEC                                 ; the reserve's entries marked made while the lists run
    JSR      rs_bits                    ; only: a state saved with the pack and loaded without it
    LDA      BOSS                       ; has them free, made by the game at their blocks;
    AND      #$10                       ; nothing made ahead while a boss fights
    BNE      @game
    JSR      reserve_run
    JSR      slotless_prune
.ifndef ALL_WAIT
    JSR      read_ahead
.endif
@game:
    JSR      SPAWN_ENEMIES
    CLC
    BCC      rs_bits
@reset:
    LDA      LEVEL
    CLC
    ADC      #$01
    STA      WV_PLVL
    JSR      records_clear
    JMP      SPAWN_ENEMIES

; The reserve's entries' bits set (C set) or cleared (C clear).
rs_bits:
    ROR      T6
    LDX      #RS_COUNT - 1
@next:
    LDA      RS_ENTRY,x
    BEQ      @skip
    SEC
    SBC      #$01
    STA      WV_I
    STX      WV_R
    JSR      entry_bit
    LDA      ENEMY_BITS,x
    ORA      T3
    BIT      T6
    BMI      @store
    EOR      T3
@store:
    STA      ENEMY_BITS,x
    LDX      WV_R
@skip:
    DEX
    BPL      @next
    RTS

; The records emptied, the entries made ahead forgotten. A reserve object's entry is free again
; (the game makes it at its own block).
records_clear:
    LDX      #RS_COUNT - 1
@reserve:
    LDA      RS_ENTRY,x
    BEQ      @reserve_next
    SEC
    SBC      #$01
    STA      WV_I
    STX      WV_R
    JSR      entry_bit
    LDA      T3
    EOR      #$FF
    AND      ENEMY_BITS,x
    STA      ENEMY_BITS,x
    LDX      WV_R
    LDA      #$00
    STA      RS_ENTRY,x
@reserve_next:
    DEX
    BPL      @reserve
    LDA      #$00
    LDX      #SR_COUNT - 1
@slotless:
    STA      SR_ENTRY,x
    DEX
    BPL      @slotless
    LDX      #$1F
@early:
    STA      EARLY,x
    DEX
    BPL      @early
    RTS

; The list read ahead. Going right, from the game's next entry, the entries of the next K blocks
; (block - camera's = d, 1 to K): one whose place, 16 (x / 16 + d) less the camera's x & 15, is in
; the right margin is made there now. Going left, from the next entry down, d = camera's + 1 -
; block: at 16 (x / 16 - d) + 15 less the camera's x & 15, in the left margin. Eight entries a
; frame, the list being in the order of its blocks.
read_ahead:
    LDA      #$08
    STA      WV_C
    BIT      DIRECTION
    BMI      @left
    LDY      LIST_IX
@right:
    CPY      LIST_N
    BCS      @done
    STY      WV_I
    LDA      (LIST_BLOCKS),y
    SEC
    SBC      CUR_BLOCK
    BEQ      @right_next
    BCC      @right_next
    CMP      WV_K
    BEQ      @right_in
    BCS      @done
@right_in:
    STA      WV_D
    LDA      (LIST_POS),y
    AND      #$0F
    CLC
    ADC      WV_D
    JSR      times16
    JSR      less_fine
    LDA      WV_AXH                     ; in the right margin: 256 <= x < 256 + MO
    CMP      #$01
    BNE      @right_next
    LDA      WV_AXL
    CMP      WV_MO
    BCS      @right_next
    JSR      try_make
@right_next:
    LDY      WV_I
    INY
    DEC      WV_C
    BNE      @right
@done:
    RTS
@left:
    LDY      LIST_IX
    CPY      LIST_N
    BCC      @left_loop
    LDY      LIST_N
    DEY
@left_loop:
    TYA
    BMI      @done
    STY      WV_I
    LDX      CUR_BLOCK
    INX
    TXA
    SEC
    SBC      (LIST_BLOCKS),y
    BEQ      @left_next
    BCC      @left_next
    CMP      WV_K
    BEQ      @left_in
    BCS      @done
@left_in:
    STA      WV_D
    LDA      (LIST_POS),y
    AND      #$0F
    SEC
    SBC      WV_D
    JSR      times16
    CLC
    LDA      WV_AXL
    ADC      #$0F
    STA      WV_AXL
    LDA      WV_AXH
    ADC      #$00
    STA      WV_AXH
    JSR      less_fine
    LDA      WV_AXH                     ; in the left margin: -MO <= x < 0
    CMP      #$FF
    BNE      @left_next
    SEC
    LDA      #$00
    SBC      WV_MO
    STA      T2
    LDA      WV_AXL
    CMP      T2
    BCC      @left_next
    JSR      try_make
@left_next:
    LDY      WV_I
    DEY
    DEC      WV_C
    BNE      @left_loop
    RTS

; WV_AX = 16 A, A signed.
times16:
    STA      WV_AXL
    AND      #$80
    BEQ      @positive
    LDA      #$FF
@positive:
    STA      WV_AXH
    LDA      WV_AXL
    ASL      A
    ROL      WV_AXH
    ASL      A
    ROL      WV_AXH
    ASL      A
    ROL      WV_AXH
    ASL      A
    ROL      WV_AXH
    STA      WV_AXL
    RTS

; WV_AX -= the camera's x & 15.
less_fine:
    LDA      CAM_LO
    AND      #$0F
    STA      T2
    SEC
    LDA      WV_AXL
    SBC      T2
    STA      WV_AXL
    LDA      WV_AXH
    SBC      #$00
    STA      WV_AXH
    RTS

; Entry WV_I made ahead at WV_AX, when the game did not make it and the hack did not already: by
; the game's own spawn ($C5A6, its bits, a free slot, its stats), the slot then as the options
; say. Asleep: it sleeps after its first turns (slotless: a record then). Awake, with the reserve:
; a record of the reserve, its slot given back the same frame. Otherwise awake in its slot. A
; spawn in the game's slots leaves KEEP of them free: else it waits (tried again each frame; at
; its own block the game makes it as before).
try_make:
    JSR      entry_bit
    LDA      ENEMY_BITS,x
    ORA      EARLY,x
    AND      T3
    BNE      @rts
    LDA      WV_AWAKE
    BEQ      @slots
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_HI_RESERVE
    BEQ      @slots
    LDX      #RS_COUNT - 1              ; the reserve: a free record, and a slot to make it in
@record:
    LDA      RS_ENTRY,x
    BEQ      @room
    DEX
    BPL      @record
    RTS
@room:
    JSR      free_count
    BEQ      @rts
    BNE      @make
@slots:
    JSR      free_count
    CMP      #KEEP + 1
    BCC      @rts
@make:
    LDA      #$01
    STA      WV_AHEAD
    LDY      WV_I
    JSR      SPAWN_ENTRY
    LDA      #$00
    STA      WV_AHEAD
    JSR      entry_bit
    LDA      ENEMY_BITS,x
    AND      T3
    BEQ      @rts                       ; not made (no slot)
    LDA      EARLY,x
    ORA      T3
    STA      EARLY,x
    LDX      $0D                        ; the slot it took
    LDA      WV_AWAKE
    BEQ      @asleep
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_HI_RESERVE
    BEQ      @rts
    JMP      reserve_take
@asleep:
    LDA      #$01
    STA      SLEEP,x
@rts:
    RTS

; ---------------------------------------------------------------------------- ;
; Slotless sleepers (margin_freeze_slotless): object X, asleep in a margin after its first turns,
; becomes a record (its entry, its x in the area, y, picture and attributes), its slot freed and its
; entry's bit cleared, so that the game makes it at its own block as it would have. The record is
; drawn where the object would be, grey with the tint, until the game makes the entry or it leaves
; the band. In the object loop (its copies of the slot's bytes).
slotless_capture:
    LDY      #SR_COUNT - 1
@find:
    LDA      SR_ENTRY,y
    BEQ      @room
    DEY
    BPL      @find
    RTS                                 ; none free: it keeps its slot
@room:
    LDA      SPAWN_NUMBER,x
    CLC
    ADC      #$01
    STA      SR_ENTRY,y
    CLC
    LDA      WX_LO,x
    ADC      CAM_LO
    STA      SR_XL,y
    LDA      WX_HI,x
    ADC      CAM_HI
    STA      SR_XH,y
    LDA      YPOS,x
    STA      SR_Y,y
    LDA      ACTION,x
    STA      SR_ACT,y
    LDA      FACING_TEMP
    STA      SR_ATR,y
    LDA      SPAWN_NUMBER,x             ; the entry free again for the game
    STA      WV_I
    STX      WV_R
    JSR      entry_bit
    LDA      T3
    EOR      #$FF
    AND      ENEMY_BITS,x
    STA      ENEMY_BITS,x
    LDY      WV_R
    JSR      clear_active
    LDX      WV_R
    LDA      #$00
    STA      SLEEP,x
    STA      WX_ACT,x
    RTS

; The records dropped once the game made their entry, or past the band.
slotless_prune:
    LDX      #SR_COUNT - 1
@next:
    LDA      SR_ENTRY,x
    BEQ      @skip
    STX      WV_R
    SEC
    SBC      #$01
    STA      WV_I
    JSR      entry_bit
    LDA      ENEMY_BITS,x
    LDX      WV_R
    AND      T3
    BNE      @drop
    SEC                                 ; its screen x in [LO, HI)
    LDA      SR_XL,x
    SBC      CAM_LO
    STA      T0
    LDA      SR_XH,x
    SBC      CAM_HI
    STA      T1
    LDA      T0
    CMP      WV_LOL
    LDA      T1
    SBC      WV_LOH
    BVC      @lo
    EOR      #$80
@lo:
    BMI      @drop
    LDA      T0
    CMP      WV_HIL
    LDA      T1
    SBC      WV_HIH
    BVC      @hi
    EOR      #$80
@hi:
    BMI      @skip
@drop:
    LDA      #$00
    STA      SR_ENTRY,x
@skip:
    DEX
    BPL      @next
    RTS

; ---------------------------------------------------------------------------- ;
; The reserve (margin_reserve): awake enemies made ahead kept in the extension's RAM, not in the
; game's slots, so that the game's own enemies always find one. Object X just made: into a free
; record, its slot freed (its entry's bit stays set: it is made).
reserve_take:
    LDY      #RS_COUNT - 1
@find:
    LDA      RS_ENTRY,y
    BEQ      @room
    DEY
    BPL      @find
    RTS                                 ; (checked before: one is free)
@room:
    LDA      WV_I
    CLC
    ADC      #$01
    STA      RS_ENTRY,y
    LDA      WX_HI,x
    STA      RS_XHI,y
    JSR      reserve_store
    STX      WV_R
    TXA
    TAY
    JSR      clear_active
    LDX      WV_R
    LDA      #$00
    STA      WX_ACT,x
    STA      SLEEP,x
    RTS

; Each record of the reserve, once a frame before the object loop: on the original screen, given to
; a free slot; otherwise its turn of the object loop (animation, behaviour, move, background, as an
; awake object outside the screen) run through a free enemy slot, whose bytes are put back after.
; One the turn removes (past the margins) leaves the reserve. With no free slot, it only follows
; the scroll this frame.
reserve_run:
    LDX      #RS_COUNT - 1
@next:
    LDA      RS_ENTRY,x
    BEQ      @skip
    STX      WV_R
    JSR      reserve_one
    LDX      WV_R
@skip:
    DEX
    BPL      @next
    RTS

reserve_one:
    JSR      find_free
    BCS      @slot
    JMP      reserve_scroll
@slot:
    LDX      WV_R
    LDA      RS_XHI,x
    BNE      @run
    TYA                                 ; on the screen: the game's from now on
    TAX
    LDY      WV_R
    JSR      reserve_load
    TXA
    TAY
    JSR      set_active
    LDX      WV_R
    LDA      #$00
    STA      RS_ENTRY,x
    RTS
@run:
    TYA
    TAX
    JSR      slot_save
    LDY      WV_R
    JSR      reserve_load
    TXA
    TAY
    JSR      set_active
    LDA      OBJ_INDEX                  ; the object loop's turn ($E296-$E2D2)
    STA      WV_S53
    LDA      STATE_TEMP
    STA      WV_S46
    LDA      FACING_TEMP
    STA      WV_S47
    STY      OBJ_INDEX
    LDA      STATE,y
    STA      STATE_TEMP
    LDA      ATTR,y
    STA      FACING_TEMP
    JSR      ANIMATION
    JSR      wide_behaviour
    JSR      MOVE
    LDX      OBJ_INDEX
    BIT      STATE_TEMP
    BMI      @no_background
    JSR      wide_background
    LDX      OBJ_INDEX
@no_background:
    LDA      STATE_TEMP
    STA      STATE,x
    LDA      FACING_TEMP
    STA      ATTR,x
    LDY      OBJ_INDEX
    JSR      active_y
    BEQ      @gone
    LDX      OBJ_INDEX
    JSR      wide_hi
    LDY      WV_R
    JSR      reserve_store
    LDA      WX_HI,x
    STA      RS_XHI,y
    JMP      @give_back
@gone:
    LDX      WV_R
    LDA      #$00
    STA      RS_ENTRY,x
@give_back:
    LDX      OBJ_INDEX
    JSR      slot_restore
    LDY      OBJ_INDEX
    JSR      clear_active
    LDX      OBJ_INDEX
    LDA      #$00
    STA      WX_ACT,x
    STA      WAKE,x
    STA      SLEEP,x
    LDA      WV_S53
    STA      OBJ_INDEX
    LDA      WV_S46
    STA      STATE_TEMP
    LDA      WV_S47
    STA      FACING_TEMP
    RTS

; No free slot: the record follows the scroll (its x less this frame's scroll, 8.8).
reserve_scroll:
    LDX      WV_R
    SEC
    LDA      RS_BYTES + 4 * COL_XFRAC,x
    SBC      SCROLL_LO
    STA      RS_BYTES + 4 * COL_XFRAC,x
    LDA      RS_BYTES + 4 * COL_X,x
    SBC      SCROLL_HI
    STA      RS_BYTES + 4 * COL_X,x
    LDA      SCROLL_HI                  ; the high byte: less the sign of the scroll and the borrow
    BMI      @negative
    LDA      RS_XHI,x
    SBC      #$00
    JMP      @high
@negative:
    LDA      RS_XHI,x
    SBC      #$FF
@high:
    STA      RS_XHI,x
    RTS

; The slots' 24 columns copied in three runs (an index register reaches 256 bytes): columns 0-9
; from SLOT_BASE, 10-19 from SLOT_BASE + 240, 20-23 from SLOT_BASE + 480. X the slot; the other
; side at Y + 4 C (a record) or C (SV_COL). T4 counts, T5 and T6 keep X and Y.
.macro COPY_RUN src, dst, count, step_y
.local loop
    LDA      #count
    STA      T4
loop:
    LDA      src,x
    STA      dst,y
    TXA
    CLC
    ADC      #24
    TAX
.repeat step_y
    INY
.endrepeat
    DEC      T4
    BNE      loop
.endmacro

.macro COPY_BACK src, dst, count, step_y
.local loop
    LDA      #count
    STA      T4
loop:
    LDA      src,y
    STA      dst,x
    TXA
    CLC
    ADC      #24
    TAX
.repeat step_y
    INY
.endrepeat
    DEC      T4
    BNE      loop
.endmacro

; Record Y into slot X, followed at its 16-bit x.
reserve_load:
    STX      T5
    STY      T6
    COPY_BACK RS_BYTES, SLOT_BASE, 10, 4
    LDX      T5
    LDY      T6
    COPY_BACK RS_BYTES + 40, SLOT_BASE + 240, 10, 4
    LDX      T5
    LDY      T6
    COPY_BACK RS_BYTES + 80, SLOT_BASE + 480, 4, 4
    LDX      T5
    LDY      T6
    LDA      XPOS,x
    STA      WX_LO,x
    LDA      RS_XHI,y
    STA      WX_HI,x
    LDA      #$01
    STA      WX_ACT,x
    LDA      #$00
    STA      WAKE,x
    STA      SLEEP,x
    RTS

; Slot X into record Y.
reserve_store:
    STX      T5
    STY      T6
    COPY_RUN SLOT_BASE, RS_BYTES, 10, 4
    LDX      T5
    LDY      T6
    COPY_RUN SLOT_BASE + 240, RS_BYTES + 40, 10, 4
    LDX      T5
    LDY      T6
    COPY_RUN SLOT_BASE + 480, RS_BYTES + 80, 4, 4
    LDX      T5
    LDY      T6
    RTS

; Slot X's bytes kept and put back.
slot_save:
    STX      T5
    STY      T6
    LDY      #$00
    COPY_RUN SLOT_BASE, SV_COL, 10, 1
    LDX      T5
    COPY_RUN SLOT_BASE + 240, SV_COL, 10, 1
    LDX      T5
    COPY_RUN SLOT_BASE + 480, SV_COL, 4, 1
    LDX      T5
    LDY      T6
    RTS

slot_restore:
    STX      T5
    STY      T6
    LDY      #$00
    COPY_BACK SV_COL, SLOT_BASE, 10, 1
    LDX      T5
    COPY_BACK SV_COL, SLOT_BASE + 240, 10, 1
    LDX      T5
    COPY_BACK SV_COL, SLOT_BASE + 480, 4, 1
    LDX      T5
    LDY      T6
    RTS

wide_end:
.ifndef NOASSERT
.assert wide_end <= $3000, error, "widescreen code past the zone's code half"
.endif
```

### B. `tools/build.py`

```python
"""Builds the Ninja Gaiden II - The Dark Sword of Chaos (USA) widescreen hack pack.

Usage: python -I tools/build.py <Ninja Gaiden II (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC3 (128 KiB of PRG in 8 KiB banks, PRG
mode 0: the file's bank 14 fixed at $C000, 15 at $E000, bank 4 at $8000 in play). A hook's place
is written here as an 8 KiB bank of the file and a CPU address, or a CPU address of the fixed
banks; the pack counts in 16 KiB banks, of which only the low 14 bits of the address are the
offset. Each hook carries the game's bytes it replaces, checked by Zaxnes before it applies them,
with checks of the game's code the hack relies on. src/wide.s is assembled (ca65 + ld65, run
through WSL when not on the PATH) for $2000: the zone fantome, which Zaxnes shows to instruction
fetches from power-on, the extension unlocked, its registers and RAM at $3000-$3FFF. Nothing goes
in the game's free space and the ROM keeps its size. The margins are the decoder's (Zaxnes,
wide_decode/ninjagaiden2.rs). WIDE_DEFINES=A,B passes -D A -D B to ca65 (test builds: ALL_WAIT).
"""

NAME = 'Ninja Gaiden II (USA) widescreen'
SOURCE_CRC = 0xB780521C         # Ninja Gaiden II - The Dark Sword of Chaos (USA), data without header
# The builds: (name, region, places moved from the USA's).
BUILDS = {
    0xB780521C: (NAME, 'ntsc', {}),
    # The Virtual Console's: the USA code but for an IRQ latch (bank 14 $D363) and a call in
    # bank 5 (the flashes toned down), none of the hack's places.
    0x75CE6EE2: ('Ninja Gaiden II (USA, Virtual Console) widescreen', 'ntsc', {}),
    # The January 1990 sample: the fixed banks and the hack's bank 4 places the USA's.
    0x7D5F149B: ('Ninja Gaiden Episode II (USA, Sample) widescreen', 'ntsc', {}),
    # The European one (Shadow Warriors II), PAL: the USA code and RAM, moved (europe_address()
    # below, -D EUROPE for the code's calls into the game).
    0xBC25A18B: ('Shadow Warriors II (Europe) widescreen', 'pal',
                 lambda: moves(europe_address), ('EUROPE',)),
    # The Japanese one (Ninja Ryuuken Den II): the USA RAM and bank 4 (moved), its fixed banks
    # rearranged, the play loop in bank 14 (JAPAN below, -D JAPAN); no left-over call to the
    # debug stage select, which the level select calls from the zone.
    0x7BF8A890: ('Ninja Ryuuken Den II (Japan) widescreen', 'ntsc',
                 lambda: moves(japan_address), ('JAPAN',)),
}
BUILD = BUILDS[SOURCE_CRC]       # set by main() for the build being made
MAPPERS = (4,)
PRG_BANKS = 8                   # of 16 KiB
FIXED = 0x0F                    # the last 8 KiB bank, at $E000 (the one before it at $C000)

BCS, BCC = 0xB0, 0x90


def branch(opcode, at, target):
    offset = target - (at + 2)
    assert -128 <= offset <= 127, (hex(at), hex(target))
    return bytes([opcode, offset & 0xFF])


# The widescreen's patches: (place, the game's bytes, the new bytes). Each routine reads its
# option's bit in the extension; with no objects' margin it gives the game's own results.
HOOKS = [
    # The NMI's end (LDA #$80 / STA $15 / INC $C1): the margin, the objects' margin, the options.
    (0xD618, 'a9 80 85 15 e6 c1', lambda s: jsr(s['wide_nmi'])),
    # The slots: the free slot search's end (bank 4, STA $0048,Y), the object loop's end of a slot
    # (LDY $53 / DEY): a new or a free slot is no longer followed.
    ((4, 0x9206), '99 48 00', lambda s: jsr(s['wide_alloc'])),
    (0xE2D5, 'a4 53 88', lambda s: jsr(s['wide_slot_end'])),
    # The object loop: the animation, the behaviour (translated outside the screen, asleep after a
    # spawn ahead), the collision with the background (bank 14 $C49B), its two reads of the ring.
    (0xE2B3, '20 93 92', lambda s: jsr(s['wide_anim'])),
    (0xE2B6, '20 14 c6', lambda s: jsr(s['wide_behaviour'])),
    (0xE2C6, '20 9b c4', lambda s: jsr(s['wide_background'])),
    (0xC4CF, '20 7c 97', lambda s: jsr(s['wide_tile'])),
    (0xC4FE, '20 7c 97', lambda s: jsr(s['wide_tile'])),
    # object_move's sideways move, left and right: the removal band.
    (0xD478, 'bd 50 05 e5 09 b0 28',
     lambda s: jsr(s['wide_move_sub']) + branch(BCS, 0xD47B, 0xD4A7)),
    (0xD494, 'bd 50 05 65 09 90 0c',
     lambda s: jsr(s['wide_move_add']) + branch(BCC, 0xD497, 0xD4A7)),
    # A projectile kept on its maker: its 16-bit x too.
    (0xC551, 'b9 50 05 9d 50 05', lambda s: jsr(s['wide_fix_owner'])),
    # The sprites: the page's clear (the page declared), the build (the records drawn through
    # lent slots), an object's origin and each piece's x (bank 4).
    (0xE2F0, '20 16 9e', lambda s: jsr(s['wide_draw_start'])),
    (0xE2F3, '20 24 9e', lambda s: jsr(s['wide_draw'])),
    ((4, 0x9E74), 'bd 50 05 85 0d', lambda s: jsr(s['wide_draw_origin'])),
    ((4, 0x9ECD), '38 a5 0d e5 0f 90 50 9d 03 02',
     lambda s: jsr(s['wide_piece_neg']) + branch(BCS, 0x9ED0, 0x9F24)),
    ((4, 0x9EDA), '18 65 0d b0 45 9d 03 02',
     lambda s: jsr(s['wide_piece_pos']) + branch(BCS, 0x9EDD, 0x9F24)),
    # The collisions: Ryu's sword (facing right and left), his special weapons, an enemy's touch;
    # an enemy hit (its health) wakes; the orbs' tests (bank 4: the item picked up, the sword, the
    # weapons) pass over an orb outside the screen.
    (0xCA5D, 'bd 50 05', lambda s: jsr(s['wide_hit_x'])),
    (0xCA70, 'bd 50 05', lambda s: jsr(s['wide_hit_x'])),
    (0xCB2F, 'bd 50 05', lambda s: jsr(s['wide_hit_x'])),
    (0xCC33, 'b9 50 05', lambda s: jsr(s['wide_touch_x'])),
    (0xCAB2, 'de f8 05', lambda s: jsr(s['wide_damage'])),
    (0xCB68, 'de f8 05', lambda s: jsr(s['wide_damage'])),
    ((4, 0x97C4), 'bd f0 04 29 04', lambda s: jsr(s['wide_orb_hidden'])),
    ((4, 0x9976), 'bd f0 04 29 04', lambda s: jsr(s['wide_orb_hidden'])),
    ((4, 0x99D1), 'bd f0 04 29 04', lambda s: jsr(s['wide_orb_hidden'])),
    # The orbs' list (bank 4): its two edges' tests, the orb's x.
    ((4, 0x9F3A), '38 b1 ba e9 10 c5 40 d0 08',
     lambda s: jsr(s['wide_orb_right']) + branch(BCC, 0x9F3D, 0x9F4B)),
    ((4, 0x9F50), 'a6 40 e8 8a d1 ba d0 f3',
     lambda s: jsr(s['wide_orb_left']) + branch(BCC, 0x9F53, 0x9F4B)),
    ((4, 0x9F6C), '98 9d 50 05', lambda s: jsr(s['wide_orb_x'])),
    # The enemy list: the play loop's call (the records, the read-ahead), the spawn's x.
    (0xE282, '20 6f c5', lambda s: jsr(s['wide_spawns'])),
    (0xC5FE, '9d 50 05', lambda s: jsr(s['wide_spawn_x'])),
]
# The game's code the hack relies on: (place, length): the routines it calls (the behaviour, the
# animation, the move, the background collision and its ring read, the spawn of an entry, the
# play loop's sprite calls and wait, the bank mappings), the tables it reads (the slots' bits,
# the areas' starts and lengths), and where its branches go.
CHECKS = [
    (0xC614, 0x25), ((4, 0x9293), 0x3B), (0xD41E, 0x07), (0xD451, 0x56), (0xC49B, 0x30),
    ((4, 0x977C), 0x36), (0xC5A6, 0x58), (0xC56F, 0x37), ((4, 0x9E16), 0x0E),
    ((4, 0x9E24), 0x12), ((4, 0x9BD9), 0x08), (0xC000, 0x22), ((4, 0x91E2), 0x2C),
    ((4, 0x92ED), 0x38), ((1, 0xA700), 0x60), ((4, 0x8180), 0x30), ((4, 0x9F24), 0x0B),
    ((4, 0x9F43), 0x08), (0xD47F, 0x08), (0xD49B, 0x08),
]
# The aids: (component, label, label_fr, hooks).
AIDS = [
    # No slowdown: the NMI's first stores (STA $28 / STX $29): the overclock first.
    ('no_slowdown', 'No slowdown', 'Sans ralentissements', [
        (0xD4F3, '85 28 86 29', lambda s: jsr(s['wide_clock'])),
    ]),
    # Smooth scrolling: the play loop's wait for the NMI (JSR $9BD9), its logic done.
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'Défilement lissé (RAM du jeu)', [
        (0xE242, '20 d9 9b', lambda s: jsr(s['wide_smooth'])),
    ]),
    # Invincible, bytes only: the two places Ryu's health is taken: the spikes and fire (SBC #$03)
    # and the touch of an enemy or its shot (SBC $0670,Y) take 0. The knockback stays; pits and
    # the timer still kill.
    ('invincible', 'Invincible (pits and the timer still kill)',
     'Invincible (les trous et le temps tuent toujours)', [
        (0xCBFC, 'e9 03', 'e9 00'),
        (0xCC6D, 'f9 70 06', 'e9 00 ea'),
    ]),
    # Level select, bytes only: the game's own debug stage select ($DC37), whose call at a new
    # game's start ($CD36) the game left as BIT $FFFF, called again.
    ('level_select', 'Level select (new game: A+Right / A+Left, then Start)',
     'Choix du niveau (nouvelle partie : A+Droite / A+Gauche, puis Start)', [
        (0xCD36, '2c ff ff', '20 37 dc'),
        # Its display of the area, after A+Right / A+Left: the area kept to the game's 48.
        (0xDC47, '20 73 dc', lambda s: jsr(s['wide_lvl'])),
    ]),
]
# The aids' code they rely on.
AID_CHECKS = {'level_select': [(0xDC37, 0x6D), (0xDD7F, 0x0C)]}


def europe_address(bank, address):
    """The European build's place of a USA one: bank 4 past $9700 is $11 bytes earlier, bank 14
    from $C49B to $D9FF 6 bytes later and past it 3 earlier (the hack's places; each one
    compared with the USA's bytes, only the moved operands differ), bank 15 3 earlier; the bank
    mappings ($C000), bank 1's tables and bank 4's start are where they are."""
    if bank == 4:
        return address - 0x11 if address >= 0x9700 else address
    if bank == FIXED - 1:
        if address < 0xC49B:
            return address
        return address + 6 if address < 0xDA00 else address - 3
    if bank == FIXED:
        return address - 3
    return address


# The Japanese build's places of the USA's the hack uses (each found by its code, the ROM
# operands left out, and compared): bank 4 past $9700 $18 bytes earlier, bank 14 from $C49B to
# $C614 6 earlier, the rest of bank 14 and the play loop (bank 15 in the USA, bank 14 here) moved.
JAPAN = {
    0xC49B: 0xC495, 0xC4CF: 0xC4C9, 0xC4FE: 0xC4F8, 0xC551: 0xC54B, 0xC56F: 0xC569,
    0xC5A6: 0xC5A0, 0xC5FE: 0xC5F8, 0xC614: 0xC60E,
    0xCA5D: 0xD6E5, 0xCA70: 0xD6F8, 0xCAB2: 0xD73A, 0xCB2F: 0xD7B7, 0xCB68: 0xD7F0,
    0xCBFC: 0xD884, 0xCC33: 0xD8BB, 0xCC6D: 0xD8F5,
    0xD41E: 0xCDB0, 0xD451: 0xCDE3, 0xD478: 0xCE0A, 0xD47B: 0xCE0D, 0xD47F: 0xCE11,
    0xD494: 0xCE26, 0xD497: 0xCE29, 0xD49B: 0xCE2D, 0xD4A7: 0xCE39, 0xD4F3: 0xCE85,
    0xD618: 0xCFA1, 0xDC37: 0xDCB0, 0xDC47: 0xDCC0, 0xDC73: 0xDCEC, 0xDD7F: 0xDDF8,
    0xE242: 0xD5C7, 0xE282: 0xD607, 0xE2B3: 0xD638, 0xE2B6: 0xD63B, 0xE2C6: 0xD64B,
    0xE2D5: 0xD65A, 0xE2F0: 0xD66B, 0xE2F3: 0xD66E,
    # The new game's call of the stage select: no BIT $FFFF left; its JSR $969F (bank 4,
    # $96B7 in the USA) is taken by the level select's routine.
    0xCD36: 0xC710,
}


# Hooks whose bytes are a build's own: {build name: {USA place: (its bytes, the new ones)}}.
OVERRIDES = {
    'Ninja Ryuuken Den II (Japan) widescreen': {
        0xCD36: ('20 9f 96', lambda s: jsr(s['wide_level'])),
    },
}


def japan_address(bank, address):
    if bank == 4:
        return address - 0x18 if address >= 0x9700 else address
    if bank in (FIXED - 1, FIXED):
        if address < 0xC49B:
            return address
        return JAPAN[address]
    return address


def moves(address_of):
    """The places of the USA build's hooks and checks in a build whose code moved."""
    places = [p for p, _ in CHECKS] + [p for p, _, _ in HOOKS]
    for _, _, _, hooks in AIDS:
        places += [p for p, _, _ in hooks]
    for checks in AID_CHECKS.values():
        places += [p for p, _ in checks]
    moved = {}
    for place in places:
        bank, address = bank8k(place)
        new = address_of(bank, address)
        if isinstance(place, tuple):
            moved[place] = (bank, new)
        else:
            moved[place] = (FIXED - 1 if new < 0xE000 else FIXED, new)
    moved['address_of'] = address_of
    return moved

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
    name, region, moved = BUILD[:3]
    if callable(moved):
        moved = moved()
    extra = [d for d in os.environ.get('WIDE_DEFINES', '').split(',') if d] + list(BUILD[3:4] and BUILD[3])
    code, sym = assemble(extra)
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF
    result = hackpack.Pack(name, code[:used], region=region, mappers=MAPPERS)

    def hook(group, place, original, new):
        original = bytes.fromhex(original)
        if moved and len(original) == 3 and original[0] in (0x20, 0x4C) and original[2] >= 0x80:
            # A call the game makes moves with its target.
            target = original[1] | original[2] << 8
            bank = 4 if target < 0xA000 else (FIXED - 1 if target < 0xE000 else FIXED)
            if not 0xA000 <= target < 0xC000:
                target = moved['address_of'](bank, target)
            original = bytes([original[0], target & 0xFF, target >> 8])
        if place in OVERRIDES.get(BUILD[0], {}):
            original, new = OVERRIDES[BUILD[0]][place]
            original = bytes.fromhex(original)
        new = new_bytes(new, sym)
        new = new + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), place
        place = moved.get(place, place)
        at = offset_of(place)
        assert data[at:at + len(original)] == original, f'{place}: not the expected bytes'
        group.hook(*pack_place(place), original, new)

    # The widescreen itself: the reset vector alone (the margin asked for once), so that with the
    # margins' enemies off the game runs the original's code, cycle for cycle but at the reset.
    core = result.component('widescreen').group('core', label='Base', label_fr='Base')
    vector = offset_of(0xFFFC)
    core.hook(*pack_place(0xFFFC), data[vector:vector + 2],
              bytes([sym['wide_boot'] & 0xFF, sym['wide_boot'] >> 8]))
    # The margins' enemies (option margin_enemies, bit 0), every other widescreen option read by
    # their code: a component, applied only while the option is on.
    enemies = result.component('margin_enemies').group(
        'margin_enemies', label='Enemies in the margins', label_fr='Ennemis dans les marges')
    for place, length in CHECKS:
        enemies.check(*pack_place(moved.get(place, place)), length)
    for place, original, new in HOOKS:
        hook(enemies, place, original, new)
    for component, label, label_fr, places in AIDS:
        group = result.component(component).group(component, label=label, label_fr=label_fr)
        for place, length in AID_CHECKS.get(component, []):
            group.check(*pack_place(moved.get(place, place)), length)
        for place, original, new in places:
            hook(group, place, original, new)
    # Portable savestates: a state made with or without the hack goes on the same in the other
    # mode. The hack's own records (asleep pictures, the reserve) are lost going to the original:
    # their entries are not marked made between the frames' lists (wide_spawns, rs_bits;
    # slotless_capture), so the original makes them again at their blocks.
    result.states(to_off=True, to_on=True)
    built = result.build(data, PRG_BANKS * 0x4000)
    open(out, 'wb').write(built)
    print(f'{out}: {len(built)} bytes ({used} of code, {len(enemies.hooks)} hooks), '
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
