# G.I. Joe: A Real American Hero (USA): the widescreen hack

This document describes completely the modification of *G.I. Joe: A Real American Hero (USA)*
that Zaxnes ships as a built-in hack pack. The appendices hold the new code and the build script,
which writes every hook after checking the bytes it replaces.

Studied from the local disassembly in `gijoewide/disasm/zaxnes-local` (`SOURCE.txt`: rebuilt byte
for byte, SHA-1 `D64AEE0326D862664EEB35A9010CAE31217A0C69`). Its banks are mostly left as data;
the code used there (the object loop, the lists, the handlers, the player's shots) was read from
the ROM's bytes with a 6502 disassembler, at the addresses this document gives.

**Every option of the list is here.** The game had one release, in the USA; its
fan translations and trainers get the same pack (section 5).

---

## 1. Identity

| | |
|---|---|
| Source ROM | *G.I. Joe: A Real American Hero (USA)*, MMC3, 128 KiB PRG, 256 KiB CHR-ROM |
| Source data (iNES header excluded) | CRC-32 `1D2D93FF` |
| Pack | `gijoe-widescreen.zxpk` (format 2, NTSC, MMC3) |
| Changes | new code in the zone fantome (`$2000`; the extension's registers and RAM at `$3000`-`$3FFF`), the reset vector, hooks in the fixed banks and in banks `$07`, `$0C` and `$0D`; nothing in the game's free space |

## 2. The game

- MMC3 in PRG mode 0: banks `$0E` and `$0F` fixed at `$C000`/`$E000`. A far call (`$C10F`, A =
  bank x 16 + entry) maps a bank pair at `$8000` and jumps through the bank's table there. The
  reset is `$EED2` (`SEI`, `CLD`, then waits polling `$2002`), the NMI `$EF46`; the NMI calls the
  sound at `$F016` (`JSR $8000`, bank `$0C`).
- **The play loop** (bank `$0C`, `$807A`) waits for the NMI at `$82D6` (the idle loop
  `$C205`-`$C20B`, which also stirs the random byte `$B8`), copies its sprite page `$0200` to
  `$0300` for the NMI's DMA (`$65` = 3 at `$832D`), latches the scroll (`$8338`), then runs the
  frame: the player, the objects (`$E972`), the lists' read-ahead, the sprite build. Start pauses
  (`$8089`), the loop ends at `$80F4` when `$BF` bit 0 is set (a stage cleared, or the team lost).
  A second loop of the same shape (`$823A`) calls the same
  routines (`$82D6`, `$8398`, `$E972`): the hooks below serve it too.
- **The world.** The camera is `$CC:$CB` across and `$CE:$CD` down in world pixels; the scroll
  `$57`/`$5A`, PPUCTRL `$54` (8x16 sprites). A stage's map: its screens' table at `($82)` (an entry
  at `x x 2 + y x $8A`), a screen 16 x 12 metatiles of 16 pixels, their tiles at `($84)` and
  attributes at `($86)` (bits 7-6 the palette, the low nibble the kind: 4 a breakable block, whose
  state is a ring of bits at `$0614`), in banks `$7F`-`$80` of the map. The scroll kind `$C0` picks
  the camera's routine (`$C7D3`); kind 2 adds a far layer, the sky, with its own camera
  `$D0:$CF` = the camera / 4, scroll `$58`/`$5B` and nametable `$55`.
- **The objects.** 16 slots, arrays from `$0400` (`$0400` the type, `$FF` free; `$0410` the list
  entry's id). An object's x and y are on 16 bits relative to the screen (`$0470:$0450`,
  `$0480:$0460`). The object loop (`$E972`) takes each type's descriptor (bank `$06`), asks for its
  graphics set (`$E9CB`, `JSR $C143`: three sprite graphics slots `$07C4`-`$07C6`) and runs its
  handler (`$E9E3`). Each handler moves its object with the camera (`$DF3E`) and calls the removal
  band (`$E769`: the centre past `[-40, 297)` across or `[-40, $E8)` down); some sleep off the
  screen (`$E7BE`).
- **The lists.** Each screen has a list of entries in bank `$0B` (`[x, y, id, kind, ...]`), read
  ahead over the span the camera swept (`$EAD9`: scrolling right from the last camera plus `$121`
  to this one's plus `$120`, left from less `$20` to the last less `$21`; down `$EB5E`; at a
  start, `$EBD4`, from less `$20` to plus `$120`). An entry is made at `$ECD8` (its spawn
  routine through `$ED52`) unless its id is already in a slot.
- **The collisions** (`$E19C`, `$E1B4`, `$E206`) take the boxes' low bytes only, an off-screen box
  clipped or left out by its high byte (`$E1BC`): an object off the screen never collides.
- **The player's shots** are another table (`$05C0`, 14 entries) with an 8-bit x (`$05CE`) and no
  high byte, removed when they wrap (bank `$0D` `$B48C`, `$B524`) and tested against the enemies at
  `$E298`.
- **The sprite build** (`$C61A`, its common part `$C634`): a row's first x (`$C6F8`), the next
  sprite 8 more or less (`$C776`), the store (`$C754`); the game keeps only whether the x's high
  byte is 0 (bit 7 of `$F7`).
- **The game's debug** is still there behind constants: in the play loop (bank `$0C` `$80C7`,
  `LDA #0 / AND #8`) A+B+Left ends the stage (`$BF` = `$21`) and A+B+Right kills; the damage
  routine (`$E40C`) skips the player's damage when a constant (`$E40E`, `LDA #$00 / AND #$08`) has
  bit 3.
- The pad: held `$5E`, pressed `$60` (A `$80`, B `$40`, Select `$20`, Start `$10`, Up `$08`, Down
  `$04`, Left `$02`, Right `$01`). Select changes the weapon (bank `$0C` `$9549`). The mission is
  `$B2`, its stage `$B3`.

## 3. The hack

- **The margins** are Zaxnes' margin decoder for this game
  (`rust/crates/zax-nes/src/wide_decode/gijoe.rs`): each row is read from the stage's map, tried
  first as the playfield (camera `$CB`, scroll `$57`/`$5A`, nametable `$54`) and then as the sky
  layer (`$CF`, `$58`/`$5B`, `$55`); a row is kept only when 24 of 32 of its centre columns show the map's tile with the map's palette
  (the attribute table's): the status bar's and the menus' empty rows show the sky's tile 0 too,
  but not with its palette, so the status bar, the menus and the briefings keep empty margins. The breakable blocks
  come from the game's ring. The 4:3 edges' columns are redrawn from the map (the game writes them
  late).
- **The margin** is asked for at the reset: the reset vector (`$FFFC`) points to `wide_boot`, which
  does the game's `SEI` and `CLD`, asks for 248 and goes on to `$EED4`, 14 cycles later (two of the
  waits' polls of `$2002`, 7 cycles each: the wait ends on the same cycle). Each play frame's page
  copy asks for it again. Nothing is added to the NMI.
- **The enemies in the margins** (`margin_enemies`). Every hook of the enemies is this option's
  component: with it off the game's code is untouched. The objects' margin OM is the host's
  margin, at most 208 (the band's right edge 297 + OM stays below 512, the game's x high bytes
  being 0, 1 and `$FF`). With OM:
  - the lists' read-ahead moves out by OM (`$EB5B`, `$EBCC`, `$EC1F`); when OM grows (an option or
    the host's margin changed) the places between the old and the new edges are scanned once
    (`$EAE6`);
  - the removal band becomes `[-40 - OM, 297 + OM)` (`$E769`, `wide_band`);
  - the sprite build keeps the x's true high byte (`$C6F8`, `$C776`); a sprite in a margin of OM is
    put in a buffer (`$C754`), which the extension's second sprite page takes at the page copy
    (bank `$0C` `$832D`): no sprite of the screen is pushed out of the game's 64. The page is hidden
    at the pause (`$8089`) and at the loop's end (`$80F4`), and cleared whole at its first copy (the
    extension's RAM as at power-on, or after a state made without the pack: a ready byte), before
    it is turned on. Past 64 margin sprites in a frame, one is overwritten from a place that moves
    each frame: they take turns, as the game's own sprites past its page;
  - the graphics slots: the original draws nothing off the screen, so an object there holds no
    slot. The margins' sprites count apart (`$E9CB`, `$839A`, `$83CB`): a slot they use stays
    theirs from one frame to the next and two margin objects never take it from each other (which
    showed one's sprites with the other's tiles), but an object of the 4:3 screen takes it as in
    the original; the margins' sprites built with it are then hidden for that frame.
  An object in a margin acts as the original's off the screen: it does not collide (the game's
  test), and the game's soldiers that sleep off the screen (`$E7BE`) sleep there too.
- **Asleep enemies** (`margin_freeze`, tint `margin_freeze_tint`). An entry of the lists made in a
  margin, outside the game's own span (the camera less `$20` to plus `$120`), waits: the object
  loop's call of its handler (`$E9E3`) is skipped until its place reaches that span. It still moves
  with the camera and meets the band. It shows the last picture its handler drew (none yet: its
  kind's first, facing the player), greyed with the tint. With the option on, the game's own
  off-screen sleep (`$E7BE`) is the margins' sleep: the object shows there, still. With it off,
  such an object acts in the margins as on the screen.
- **Slotless sleepers** (`margin_freeze_slotless`). A margin entry takes no slot: it is kept as a
  record (at `$ECD8`, 8 records), drawn each frame after the object loop (`$E9F1`) with its kind's
  first picture where the game would make it, and made by the game's own code when its place
  reaches the game's span. A record whose graphics set is not in one of the three slots is not
  drawn (it never takes one); a record leaving the wide view is dropped (the read-ahead finds it
  again); all are dropped at a stage's start.
- **The reserve** (`margin_reserve`). A margin entry is made only while more than 4 of the 16 slots
  are free; otherwise it waits as a record and is tried again each frame, made at the latest when
  its place reaches the game's span, where the game makes it. Checked by a build where every margin
  entry waits (16 slots kept): the same 85 entries made at the original's camera places, within 2
  pixels, over 2400 frames.
- **Edge spawns** (`margin_edge_spawns`). The one kind the game puts at the screen's edge rather
  than where its entry is: the fliers of kind `$39` (bank `$07` handler `$AA3F`), whose first frame
  sets x to 256 (`$AA71`) and which then drift in from the right. With the option one starts past
  the wide view's edge, 256 + OM, one at a time as the game makes them. They never sleep and are
  never records (`margin_freeze`, `margin_freeze_slotless`): a sleeper would jump to the edge when
  it woke.
- **The player's attacks in the margins** (`player_attacks_4_3`, on). On: the player's shots are
  the original's, unseen past the 4:3 edge and removed there. Off (with an objects' margin): the
  shots' table (`$05C0`, 14 shots; `$05CE` x and `$05DC` y on the screen, 8 bits) gets a ninth bit
  of x in the hack's RAM, set to 0 by the table's one allocator (`$DD0B`: every shot starts at the
  player) and carried through each change of x: the scroll's correction (bank `$0D` `$B475`), the
  moves (`$B524`, `$B58D`, the bouncing shot's step `$B25C`, the blast's `ADC #$08` at a block
  `$B59B`). The edge tests (`$B48C`, `$B27C`,
  `$B524`) remove a shot past `[8 - OM, 248 + OM)` instead of `[8, 256)`. The loop (`$AF8B`) gives the
  high byte to the sprite build (`$21`), which draws the shot in the margin like any object; the
  sparks' single-sprite draw (`$C5DC`) puts theirs in the second page too. The background test
  (`$D16A`) takes the shot's world place with its high byte (`$D17C`); in a margin, a place outside
  the stage's screens hits nothing (`$D1B8`) and a breakable block is a wall (`$D1DC`: the game
  keeps the blocks' state for the screen's columns only, `$0614`). The hit test: an object's box
  wholly in a margin, which the game drops (`$E1BC`), is tested against the shots on 16 bits
  (`wide_box`) and a hit goes to the game's own (`$E2B7`: the damage, the shot removed at `$E344`);
  the game's 8-bit test of a box on the screen (`$E298`) leaves out the shots in a margin, whose
  low byte alone would meet the box on the far side. A box reaching the screen from the left is
  the game's (clipped to the screen). With the option on, or no margin, every hook runs the game's
  code. An asleep enemy runs no handler, so no hit test: the shots pass it as the original's
  off-screen.
- **The enemies' shots** (`$0520`, made at `$DD21`): the original's off-screen enemies never fire
  (`$DD21` drops a shot whose parent is off the screen) and a margin enemy acts as the original's
  off the screen, so it holds its fire until it reaches the 4:3 screen, whatever the options.
- **CPU time.** With `no_slowdown` off, the overclock pays for the frame's work as it is done
  (`work_pay`): each count below adds its cost in eighths of a scanline to the frame's total, and
  the overclock is the frame's base plus the total so far, at least the last frame's whole work,
  written at the page copy, after the object loop (`$E9F1`) and after the player's shots. The line
  240 the extension arms it at falls in the frame's work only when the frame runs late, so the last
  frame's work (a scene changes little from one frame to the next) is paid from the start. The
  counts: with an objects' margin, a base, each object past the game's band `[-40, 297)`, each
  shot in a margin, each margin sprite, each slotless picture; without one, a base, each object
  run, each object past the band, each box tested.
  - The costs were measured in the probe (a test-only cycle count of the zone's code, the hooks'
    JSRs and padding NOPs, less the game's own instructions the hooks replace as measured in the
    original, plus the game's own work the margins add: the handlers of the objects past the band
    and the turns of the shots in a margin), per frame over light and busy play (3 + 3 scripts:
    walking right, jumping every 40, 29, 53 frames and shooting every 8; or jumping every 33, 47,
    61, shooting every 4, 6, 5, one turning back every 400), fitted by least squares: with a margin
    4084 cycles per frame, 569 per object past the band, 909 per margin shot, 187 per margin
    sprite, 499 per picture; without, 2437, 37 per object, 736 per object past the band, 375 per
    box. The lag frames then set a scale (the work the hack adds is not only its own cycles: every
    enemy's hit test meets the margin shots, and the game's frame time is near its whole frame):
    x 1.5 with a margin, x 1.12 without, x 2.5 for the shots.
  - The lag frames over the six scripts (2400 play frames each from power-on), the default options
    without `no_slowdown`: the original 87 + 80 + 51 + 200 + 95 + 117 = 630; margin 0 175 + 134 +
    55 + 166 + 60 + 92 = 682; margin 128 132 + 160 + 51 + 175 + 27 + 90 = 635; margin 128 with
    `player_attacks_4_3` off 150 + 175 + 77 + 162 + 53 + 100 = 717. Each script's own count swings
    with the gameplay (an enemy hit a frame later changes the rest of the run): the fixed lines of
    the first version (36 without a margin, 100 with one) gave the light scripts the original's
    count but the busy ones 40 % less, and 2 to 4 times the original with the shots in the margins.
- Out of the play loop (its pause, a stage's end: the status screen, the briefings, the mission's
  end) the overclock is 0 with `no_slowdown` off.
- **No slowdown** (component `no_slowdown`, on): the NMI's call of the sound (`$F016`) becomes
  `JSR wide_clock`: overclock 255 first.
- **Smooth scrolling** (component `smooth_scroll`): at the play loop's scroll latch (bank `$0C`
  `$8338`), the camera of the picture the next NMI shows, `$CC:$CB` across and `$CE:$CD` down. Only
  the play loops reach it: the menus report nothing. The camera moves by whole pixels.
- **Invincible** (component `invincible`), bytes only: the game's own debug constant at `$E40E`
  made `LDA #$08`, so the damage routine skips every hit, and the auto-scrolling stages' crush
  (bank `$0D` `$ABE2`) made `RTS`. The pits still kill (bank `$0C` `$94B0`) and so does the clock
  run out (`$8409`); the label says both.
- **Level select** (component `level_select`): hold Up and press Select in play (bank `$0C`
  `$9549`, the weapon change's test, `wide_level`): the stage ends the way the game's debug does
  (`$BF` = `$21`), the next stage follows. Its own edge from the held pad: held Select ends one
  stage. Not while the team dies or a stage ends (`$BF` bits 5-7). The Select is eaten (no weapon
  change); without Up, Select is the game's.

Not here, for this game: nothing of the list. The enemies' shots from the margins are not added:
the original's off-screen enemies never fire (`$DD21`), and the margins' enemies are the
original's off-screen ones. A shot in a margin breaks no block (the game keeps no block state
there).

## 4. Options and aids

| Key | Bit | Default | What it does |
|---|---|---|---|
| `margin_enemies` | 0 | on | the enemies made, moving and drawn in the margins (up to 208 pixels) |
| `invincible` | 1 | off | no damage, no crush in the auto-scrolling stages; pits and the clock still kill |
| `no_slowdown` | 2 | on | extra CPU time each frame (overclock 255): no lag frames |
| `smooth_scroll` | 3 | off | the camera reported to Zaxnes |
| `level_select` | 4 | off | Up held and Select in play: the next stage |
| `margin_freeze` | 5 | on | enemies made in a margin asleep until the game's own place |
| `margin_freeze_tint` | 6 | on | the asleep enemies in grey |
| `player_attacks_4_3` | 7 | on | the player's shots unseen past the 4:3 edge, as the original's; off: they fly into the margins and hit the enemies there |
| `margin_edge_spawns` | 8 | on | the kind `$39` fliers made at the wide view's edge |
| `margin_reserve` | 9 | on | margin spawns leave 4 slots free and wait when they cannot |
| `margin_freeze_slotless` | 10 | on | asleep enemies are pictures and take no slot |

With the widescreen off, the game is the original (the pack is not applied). With every option off
the game's code is the original's but for the reset's 14 cycles, which end its first wait on the
same cycle: the RAM is the original's (section 5). With `margin_enemies` on at margin 0, the logic
is the original's but the overclock lines change the lag frames, so a movie recorded without the
pack may lose sync.

## 5. Checks

- The margins (margin 128): mission 1 stages 1 to 4 and mission 2's snow (the sky layer), the
  rows of the map matching the screen 32 of 32 in stage 1-1; the status bar and the menus with
  empty margins; no seam at the 4:3 edges.
- The enemies (margin 128, every enemy option on): the stage's entries made ahead in the right
  margin and drawn there, the ones left behind drawn in the left margin; the same 85 list ids made
  over 2400 play frames as at margin 0 (also with only `margin_enemies`, and with the freeze
  options).
- The reserve: the build where every margin spawn waits makes the 85 entries at the original's
  camera places, within 2 pixels.
- The graphics slots: the jet at the end of stage 1-1 drawn without other objects' tiles (its rear
  unseen in the margin while the screen's objects hold the slots).
- Asleep and its tint: the second page's flags carry the grey bit for the asleep objects.
- The player's shots (margin 128, `player_attacks_4_3` off, from power-on through mission 1 with
  the gun selected): shots drawn in the right margin; a test build recording each
  margin hit (`DEBUG_HIT`) gives at least 13 hits over 1800 play frames, each with the shot's x within the
  box (e.g. shot `$0120`, box `$0114` width 16; shot `$010F`, box `$0102`), its y within the box's
  height, none on the far side; the game's on-screen test no longer meets margin shots by their
  low byte (before that hook, some hits there were the far side's). Option on: the shots stop at
  the 4:3 edge as the original's.
- Edge spawns: a kind `$39` flier made by RAM in a free slot at stage 1-1 (margin 128): x `$0180`
  (256 + 128) with the option, `$0100` without, drifting left on screen.
- Invincible: 3000 frames walking into everything: the energy kept at 13 (14 after a pickup);
  without it 13, 9, 5 then a loss.
- Level select: Up and Select in stage 1-1: `$B3` from 1 to 2, the next stage played.
- Smooth scrolling (`SMOOTHLOG`): offsets 0 (and the whole screen of 256) at margins 128 and 0.
- The second page's first frame (from power-on through the title, margin 128, the default
  options, frames 3640 and 3700 of a play run; and the first frame after a state made without
  the pack): nothing at the top left, where the second page's never-written entries showed tile 0.
- The decoder's palette check: stage 1-1, 1-2 and mission 2's snow keep their margins (the sky
  layer included), the status bar's rows empty.
- Parity: from power-on, the same inputs (title, mission 1, 2400 play frames), margin 0, every
  option off: the RAM equal to the original's at each 100th frame up to 6600, the random byte
  `$B8` included (also with `$B8` pinned).
- States: one made without the pack (stage 1-1) played on with it at margin 128 (the margins and
  their enemies drawn at once), and one made with it (stage 1-2, enemies in the margins) played on
  without it: the game goes on, its margin objects off the screen until the band removes them.
- Other builds: the game had no release out of the USA. The Hackset archive's fan translations
  (French, Portuguese, Polish, three Spanish, Indonesian) and trainers (`t1` to `t5`) keep the
  USA's code and maps: every part of the pack is found in each, the decoder takes their CRCs and
  stage 1-1's margins are the USA's (French, Indonesian and `t3` looked at). The mapper 238 pirate
  (`contra_fighter_unl`) is refused.
- Not checked in play: every stage past mission 2's first (the probe's path stops there), the
  kind `$39` fliers made by the game itself (only by RAM), a shot hitting an enemy in the left
  margin (the probe's runs face right; the code is the right's, signed), the crush in an
  auto-scrolling stage with Invincible, the smooth scrolling's y in a vertical stage, the second
  loop `$823A` beyond the hooks it shares.

### A. `src/wide.s`

```asm
; G.I. Joe: A Real American Hero (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates, the extension's RAM, the game's ROM at $8000-$FFFF). Its
; registers and RAM are at $3000-$3FFF. Talks to the Zaxnes widescreen extension
; (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The margins are the decoder's (rust/crates/zax-nes/src/wide_decode/gijoe.rs): the area's map.
;
; The game's logic runs in its main loop; the play loop (bank $0C at $8000, $807A) waits for the
; NMI at $82D6 (JSR $C205, the idle loop $C205-$C20B), then copies its sprite page $0200 to $0300,
; which the NMI's OAM DMA shows ($65 = 3), and builds the next frame's into $0200. The margin is
; asked for at the reset and at each play frame's page copy; nothing is added to the NMI. Every
; hook of the enemies is the component margin_enemies, and each aid's code runs only while its
; option is on (a component of its own): with every option off the game is the original's.
; With margin_enemies on and no objects' margin the code gives the game's own results.

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: the margin the host offers
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_LAYOUT     = EXT + $007    ; bit 2: the second sprite page
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
WIDE_OPTIONS_HI = EXT + $01D    ; R: the options' bits 8-15
PAGE2           = EXT + $300    ; the second sprite page (64 sprites, OAM format)
PAGE2_HI        = EXT + $400    ; its sprites' x high bytes at +4n, their flags at +4n+1
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

.ifndef MAX_MARGIN
MAX_MARGIN      = 248           ; the decoder fills any margin the host offers
.endif
OM_MAX          = 208           ; the objects' margin at most: the removal band's right edge,
                                ; 297 + OM, stays below 512 (the game's x high bytes 0, 1, $FF)

OPT_ENEMIES     = $01           ; bit 0: margin_enemies
OPT_NO_SLOWDOWN = $04           ; bit 2: no_slowdown


; The game.
RESET_GO        = $EED4         ; the reset after its SEI and CLD
CAMERA_X        = $CB           ; the camera across, world pixels (low, high)
CAMERA_Y        = $CD           ; the camera down
SPAN_HI_LO      = $0749         ; the read-ahead's span across: its last place (low, high),
SPAN_HI_HI      = $074A
SPAN_LO_LO      = $074B         ; its first place (low, high)
SPAN_LO_HI      = $074C
SPAN_KIND       = $4B           ; 0: scrolled right, 1: left, 2-3: up or down, $FF: a start
STRIDE          = $8A           ; the area's screens across, twice
LIST_SCAN       = $EC22         ; scans the area's lists over the span
BAND_GAME       = $E76C         ; the removal band after its first two instructions
BAND_Y          = $E7A1         ; its test down
BAND_REMOVE     = $E7B5         ; the object removed
SPR_SKIP        = $C776         ; the sprite build: the sprite not written
MAP_BANK        = $C0E3         ; maps bank A at the MMC3's register Y
OBJ_X           = $0450         ; the objects' x on the screen, low and high
OBJ_XHI         = $0470

; Hack RAM ($3200 up; $3300-$34FF is the second sprite page).
WV_OM           = EXT + $200    ; the objects' margin of this frame (latched at its start)
WV_LO           = EXT + $201    ; scratch
WV_HI           = EXT + $202
WV_SXHI         = EXT + $203    ; the sprite being built: its x's high byte
WV_N            = EXT + $204    ; the margins' sprites built this frame
WV_PN           = EXT + $205    ; those shown (the second page's last frame)
WV_Y            = EXT + $206    ; the sprite build's Y kept
WV_TINT         = EXT + $207    ; the sprite build's object is drawn asleep (grey)
WV_OMPREV       = EXT + $208    ; the objects' margin the read-ahead last scanned with
WV_X            = EXT + $209    ; scratch
WV_SEL          = EXT + $20F    ; the level select: Select held last frame ($20)
WV_CUR          = EXT + $20B    ; the object loop's slot (its handler running), $FF out of it
WV_LISTING      = EXT + $20C    ; the lists' scan is making an entry
WV_EXLO         = EXT + $20D    ; that entry's place across in the world
WV_EXHI         = EXT + $20E
WV_SLEEP        = EXT + $210    ; per slot: asleep (made ahead of the game's band, not run)
WV_EXL          = EXT + $220    ; per slot: its entry's place across in the world
WV_EXH          = EXT + $230
WV_FRAME        = EXT + $240    ; per slot: the picture it last drew ($10, $3A, $F8 of $C634)
WV_FLIP         = EXT + $250
WV_PRIO         = EXT + $260
WV_DRAWN        = EXT + $270    ; per slot: a picture was drawn since it was made
BUF             = EXT + $500    ; the margins' sprites of the frame being built (64 x 4)
BUF_HI          = EXT + $600    ; their x's high bytes
BUF_FLAGS       = EXT + $640    ; their flags (bit 0: grey)
BUF_SLOT        = EXT + $680    ; their graphics slot ($80 of $C143)
WV_MUSE         = EXT + $6C0    ; per graphics slot (6): the margins' sprites drawn with it

.segment "CODE"
.org $2000

; The reset (the vector at $FFFC points here instead of $EED2): the game's SEI and CLD, the
; margin asked for, the most the decoder fills (the extension gives the host's when it is less),
; then the game's reset. Its waits for the PPU poll $2002 every 7 cycles (BIT 4, BPL 3); this
; path takes 14 cycles more than the game's SEI and CLD (the load and store 6, BIT 3, NOP 2,
; JMP 3): the wait ends on the same cycle, and the game runs as without the hack from there.
wide_boot:
    SEI
    CLD
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    BIT      $00
    NOP
    JMP      RESET_GO

; Each play frame, at its start (the page copy, wide_copy): the margin asked for, the second
; sprite page on, the overclock that pays for the hack's work (without no_slowdown, whose
; component writes 255 in the NMI): the work of the last frame, counted as it was done (WV_ACC,
; below), in scanlines. Nothing is added to the NMI, whose time the game's boot and menus count.
; The second page is hidden when the play loop pauses or ends.
frame_settings:
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    LDA      #$04
    STA      WIDE_LAYOUT
    LDA      #$00                   ; the frame just done: its whole work, the next one's first
    STA      WV_PREV                ; pay
    STA      WV_PREV + 1
    JSR      work_pay
    LDA      WV_TT
    STA      WV_PREV
    LDA      WV_TT + 1
    STA      WV_PREV + 1
    LDA      #$00
    STA      WV_ACC
    STA      WV_ACC + 1
    RTS

; The overclock (A and the flags lost): the frame's base plus its work so far, at least the last
; frame's whole work. The extension arms it at line 240, which falls in the frame's work only
; when the frame runs late: so the last frame's (a scene changes little from one frame to the
; next) is paid from the page copy, and more as it is done, after the object loop ($E9F1) and
; after the player's shots (their loop's end). Nothing written with no_slowdown on (its 255).
work_pay:
    LDA      WV_OM
    BEQ      @m0
    LDA      #<WORK_BASE
    CLC
    ADC      WV_ACC
    STA      WV_TT
    LDA      #>WORK_BASE
    JMP      @hi
@m0:
    LDA      #<WORK_BASE_0
    CLC
    ADC      WV_ACC
    STA      WV_TT
    LDA      #>WORK_BASE_0
@hi:
    ADC      WV_ACC + 1
    STA      WV_TT + 1
    LDA      WV_TT                  ; less than the last frame's: the last frame's
    CMP      WV_PREV
    LDA      WV_TT + 1
    SBC      WV_PREV + 1
    BCS      :+
    LDA      WV_PREV
    STA      WV_TT
    LDA      WV_PREV + 1
    STA      WV_TT + 1
:   LDA      WIDE_OPTIONS
    AND      #OPT_NO_SLOWDOWN
    BNE      @keep
    LDA      WV_TT + 1              ; the eighths of a line: 2048 and more, 255 lines
    CMP      #$08
    BCS      @max
    STA      WV_T
    LDA      WV_TT
    LSR      WV_T
    ROR      A
    LSR      WV_T
    ROR      A
    LSR      WV_T
    ROR      A
    JMP      @set
@max:
    LDA      #$FF
@set:
    STA      WIDE_OVERCLOCK
.ifdef DEBUG_PAY
    STA      $07F8
.endif
@keep:
    RTS

; The hack's work, counted in eighths of a scanline as it is done, paid by the overclock
; (work_pay). Measured in the probe: the cycles of the hack's code, its hooks' JSRs and NOPs, less
; the game's own instructions the hooks replace (measured in the original), and the game's own
; work the margins add (the handlers of the objects past the game's band, the turns of the shots
; in a margin), per frame over busy and light play, fitted to the counts below (the cycles in the
; comments): a frame's base, each object past the game's band, each shot in a margin, each margin
; sprite, each picture; without an objects' margin, each object run and each box tested. The
; fitted values are then scaled so that the lag frames match the original's over light and busy
; play (the doc's section 3): x 1.5 with an objects' margin, x 1.12 without, x 2.5 for the shots
; (their induced work: every enemy's hit test meets more live shots). Each count's own cost is in.
.ifndef WORK_BASE
WORK_BASE       = 430           ; an objects' margin: 4084 cycles
.endif
.ifndef WORK_BASE_0
WORK_BASE_0     = 193           ; none: 2437 cycles
.endif
.ifndef W_HANDLER_0
W_HANDLER_0     = 3             ; no objects' margin: an object run (37 cycles)
.endif
.ifndef W_OBJ
W_OBJ           = 60            ; an object past the game's band (569 cycles)
.endif
.ifndef W_OBJ_0
W_OBJ_0         = 58            ; the same without an objects' margin (736 cycles)
.endif
.ifndef W_SHOT
W_SHOT          = 160           ; a shot in a margin (909 cycles)
.endif
.ifndef W_SPRITE
W_SPRITE        = 20            ; a margin sprite (187 cycles)
.endif
.ifndef W_PICTURE
W_PICTURE       = 52            ; a slotless sleeper's picture (499 cycles)
.endif
.ifndef W_BOX_0
W_BOX_0         = 29            ; no objects' margin: a box tested (375 cycles)
.endif

; A eighths of a line added to the frame's work (A and the flags lost).
work_add:
    CLC
    ADC      WV_ACC
    STA      WV_ACC
    BCC      :+
    INC      WV_ACC + 1
:   RTS

; Object X about to run: its work counted.
work_object:
    LDA      WV_OM
    BNE      :+
    LDA      #W_HANDLER_0
    JSR      work_add
:   LDA      OBJ_XHI,X              ; past the game's band [-40, 297)?
    BEQ      @in
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @out
    LDA      OBJ_X,X
    CMP      #$D8
    BCS      @in
    BCC      @out
@right:
    LDA      OBJ_X,X
    CMP      #$29
    BCC      @in
@out:
    LDA      WV_OM
    BEQ      :+
    LDA      #W_OBJ
    JMP      work_add
:   LDA      #W_OBJ_0
    JMP      work_add
@in:
    RTS

; The play loop's pause (bank $0C $8089, in place of LDA #$A2 / JSR $C10F): the second page
; hidden while the status screen shows.
wide_pause:
    JSR      page2_hide_all
    JSR      clock_off
    LDA      #$A2
    JMP      $C10F

; Out of the play loop (its pause, its end: the status screen, the briefings, the mission's end):
; no overclock but no_slowdown's, which the menus' time does not need.
clock_off:
    LDA      WIDE_OPTIONS
    AND      #OPT_NO_SLOWDOWN
    BNE      :+
    STA      WIDE_OVERCLOCK
:   RTS

; The play loop's end (bank $0C $80F4, in place of LDA #$00 / STA $07C1: a stage cleared, or the
; player dead): the second page hidden.
wide_leave:
    JSR      page2_hide_all
    JSR      clock_off
    LDA      #$00
    STA      $07C1
    RTS

; No slowdown (the component no_slowdown): the NMI's call of the sound ($F016, in place of
; JSR $8000, bank $0C mapped): nearly a frame more of CPU time (overclock 255), then the game's
; call.
wide_clock:
    LDA      #$FF
    STA      WIDE_OVERCLOCK
    JMP      $8000

; Smooth scrolling (the component smooth_scroll): after the play loop's wait for the NMI, where the
; game latches the scroll the next NMI writes (bank $0C $8338, in place of LDA $54 / STA $56; $57
; and $5A into $59 and $5C): the camera of that picture, across ($CC:$CB) and down ($CE:$CD), in
; world pixels (the scroll's low bytes, $CC40). Only the play loop reaches it: the menus report
; nothing.
wide_smooth:
    LDA      CAMERA_X
    STA      REPORT + 1
    LDA      CAMERA_X + 1
    STA      REPORT + 2
    LDA      CAMERA_Y
    STA      REPORT + 4
    LDA      CAMERA_Y + 1
    STA      REPORT + 5
    LDA      #$05                   ; x and y
    STA      REPORT
    LDA      $54
    STA      $56
    RTS

; Level select (the component level_select): the player's test of Select (bank $0C $9549, in place
; of LDA $EB / AND #$20, Z for its BEQ): Up held and Select pressed (its own edge, from the held
; pad $5E) in play, the game neither dying nor ending a stage ($BF bits 5-7 clear, the gate of its
; pause), ends the stage the way its debug code does ($BF = $21, bank $0C $80E8, A+B+Left behind
; a constant): the stage's end, then the next stage. The Select is eaten (no change of weapon);
; otherwise the game's test.
wide_level:
    LDA      $5E
    AND      #$20
    TAY
    EOR      WV_SEL                 ; pressed this frame
    STY      WV_SEL
    AND      WV_SEL
    BEQ      @game
    LDA      $5E
    AND      #$08                   ; Up held
    BEQ      @game
    LDA      $BF
    AND      #$E0
    BNE      @game
    LDA      #$21
    STA      $BF
    LDA      #$00                   ; Z set: no Select for the game
    RTS
@game:
    LDA      $EB
    AND      #$20
    RTS

; OM: the host's margin, at most OM_MAX, a multiple of 8; 0 with margin_enemies off or no margin.
objects_margin:
    LDA      WIDE_OPTIONS
    AND      #OPT_ENEMIES
    BEQ      :+
    LDA      WIDE_HOST
    CMP      #OM_MAX
    BCC      :++
    LDA      #OM_MAX
:   RTS
:   AND      #$F8
    RTS

; ---------------------------------------------------------------------------------------------
; Enemies in the margins (margin_enemies).
;
; An object keeps its x on 16 bits relative to the screen ($0470 high, $0450 low), moved with the
; camera by its handler ($DF3E). The area's lists are read ahead in a span the camera sweeps
; ($EAD9: from the last frame's camera plus $121 to this one's plus $120 scrolling right, the
; camera less $20 to the last less $21 scrolling left; $EBD4 at a start: less $20 to plus $120);
; an object is removed when its centre is past [-40, 297) ($E769, which every handler calls).
; Collisions take only objects on the screen (the box's high byte 0 or clipped from $FF, $E1BC),
; and the sprite build ($C61A) leaves out a sprite whose x's high byte is not 0.
;
; The hack moves the read-ahead and the band out by the objects' margin OM and draws the sprites
; that fall in a margin on the extension's second sprite page, so that no sprite of the screen is
; pushed out of the game's 64. Off the 4:3 screen an object acts as the original's off the
; screen.

; The read-ahead's spans scrolling across ($EB5B, in place of JSR $EC22): out by OM.
wide_span_across:
    LDA      WV_OM
    BEQ      @scan
    LDA      SPAN_KIND
    BNE      @left
    LDX      #$00                   ; right: both ends plus OM
    JSR      span_add
    LDX      #$02
    JSR      span_add
    JMP      span_scan
@left:
    LDX      #$00                   ; left: both ends less OM
    JSR      span_sub
    LDX      #$02
    JSR      span_sub
    JMP      span_scan
@scan:
    JMP      LIST_SCAN

; The spans up and down ($EBCC) and a start's ($EC1F, in place of STA $0750): across from the
; camera less $20 less OM to the camera plus $120 plus OM.
wide_span_down:
    JSR      span_widen
    JMP      span_scan

wide_span_start:
    STA      $0750
    JSR      records_clear
    LDA      WV_OM
    STA      WV_OMPREV
    JSR      span_widen
    JSR      span_clamp
    BCC      :+
    PLA                             ; nothing of the area there: the scan left out
    PLA
:   RTS

span_widen:
    LDA      WV_OM
    BEQ      :+
    LDX      #$02                   ; the first place less OM
    JSR      span_sub
    LDX      #$00                   ; the last plus OM
    JSR      span_add
:   RTS

; The span's place X (0: the last, 2: the first) plus or less OM.
span_add:
    LDA      SPAN_HI_LO,X
    CLC
    ADC      WV_OM
    STA      SPAN_HI_LO,X
    LDA      SPAN_HI_HI,X
    ADC      #$00
    STA      SPAN_HI_HI,X
    RTS

span_sub:
    LDA      SPAN_HI_LO,X
    SEC
    SBC      WV_OM
    STA      SPAN_HI_LO,X
    LDA      SPAN_HI_HI,X
    SBC      #$00
    STA      SPAN_HI_HI,X
    RTS

; The span kept inside the area's lists: the screens -1 to STRIDE / 2 (the lists' table has one
; empty column each side); carry set when nothing is left to scan.
span_clamp:
    LDA      WV_OM
    BNE      :+
    CLC                             ; no objects' margin: the game's span as it is
    RTS
:   LDA      STRIDE
    LSR      A
    STA      WV_HI
    LDA      SPAN_HI_HI
    BMI      @none                  ; the last place left of the area
    CMP      WV_HI
    BCC      :+
    BEQ      :+
    LDA      WV_HI                  ; past the right column: its last place
    STA      SPAN_HI_HI
    LDA      #$FF
    STA      SPAN_HI_LO
:   LDA      SPAN_LO_HI
    BMI      @first                 ; left of the area: from the left column ($FF) on
    CMP      SPAN_HI_HI
    BCC      @ok
    BNE      @none
    LDA      SPAN_LO_LO
    CMP      SPAN_HI_LO
    BEQ      @ok
    BCS      @none
@ok:
    CLC
    RTS
@first:
    CMP      #$FF
    BEQ      @ok
    LDA      #$FF
    STA      SPAN_LO_HI
    LDA      #$00
    STA      SPAN_LO_LO
    CLC
    RTS
@none:
    SEC
    RTS

span_scan:
    JSR      span_clamp
    BCS      :+
    JMP      LIST_SCAN
:   RTS

; The read-ahead's frame start ($EAE6, in place of LDY #$07 / LDA #$0B / JSR $C0E3, the lists'
; bank mapped at $A000): when OM grew since the last scan (an option or the host's margin
; changed), the places between the old and the new edges are scanned once, so that nothing there
; is lost.
wide_ahead:
    LDY      #$07
    LDA      #$0B
    JSR      MAP_BANK
    JSR      records_run
    LDA      WV_OM
    CMP      WV_OMPREV
    BEQ      @done
    BCC      @less
    LDA      SPAN_KIND
    PHA
    LDA      #$FF
    STA      SPAN_KIND
    JSR      gap_scan
    PLA
    STA      SPAN_KIND
@less:
    LDA      WV_OM
    STA      WV_OMPREV
@done:
    RTS

; The two gaps of a grown OM: right [cam + $121 + old, cam + $120 + OM], left [cam - $20 - OM,
; cam - $21 - old]; down as the start's span.
gap_scan:
    JSR      span_down_start
    LDA      CAMERA_X               ; right
    CLC
    ADC      #$21
    STA      SPAN_LO_LO
    LDA      CAMERA_X + 1
    ADC      #$01
    STA      SPAN_LO_HI
    LDA      SPAN_LO_LO
    CLC
    ADC      WV_OMPREV
    STA      SPAN_LO_LO
    LDA      SPAN_LO_HI
    ADC      #$00
    STA      SPAN_LO_HI
    LDA      CAMERA_X
    CLC
    ADC      #$20
    STA      SPAN_HI_LO
    LDA      CAMERA_X + 1
    ADC      #$01
    STA      SPAN_HI_HI
    LDX      #$00
    JSR      span_add
    JSR      span_scan
    JSR      span_down_start
    LDA      CAMERA_X               ; left
    SEC
    SBC      #$21
    STA      SPAN_HI_LO
    LDA      CAMERA_X + 1
    SBC      #$00
    STA      SPAN_HI_HI
    LDA      SPAN_HI_LO
    SEC
    SBC      WV_OMPREV
    STA      SPAN_HI_LO
    LDA      SPAN_HI_HI
    SBC      #$00
    STA      SPAN_HI_HI
    LDA      CAMERA_X
    SEC
    SBC      #$20
    STA      SPAN_LO_LO
    LDA      CAMERA_X + 1
    SBC      #$00
    STA      SPAN_LO_HI
    LDX      #$02
    JSR      span_sub
    JMP      span_scan

; The span down of a start: the camera less $20 to plus $E0 ($EC04).
span_down_start:
    LDA      CAMERA_Y
    SEC
    SBC      #$20
    STA      $074D
    LDA      CAMERA_Y + 1
    SBC      #$00
    STA      $074E
    LDA      CAMERA_Y
    CLC
    ADC      #$E0
    STA      $074F
    LDA      CAMERA_Y + 1
    ADC      #$00
    STA      $0750
    RTS

; The removal band ($E769, in place of LDA $47 / LSR A): with OM, an object is removed when its
; centre is past [-40 - OM, 297 + OM); without, the game's own test.
wide_band:
    LDA      WV_OM
    BNE      :+
    LDA      $47
    LSR      A
    JMP      BAND_GAME
:   LDA      $47
    LSR      A
    STA      $10
    LDA      $46
    LSR      A
    STA      $11
    CLC
    LDA      $20
    ADC      $10
    STA      $24
    LDA      $21
    ADC      #$00
    STA      $25
    CLC
    LDA      $22
    ADC      $11
    STA      $26
    LDA      $23
    ADC      #$00
    STA      $27
    LDA      $25
    BEQ      @down
    BMI      @left
    LDA      WV_OM                  ; right: kept below 297 + OM
    CLC
    ADC      #$29
    STA      WV_LO
    LDA      #$01
    ADC      #$00
    STA      WV_HI
    LDA      $24
    CMP      WV_LO
    LDA      $25
    SBC      WV_HI
    BCC      @down
    JMP      BAND_REMOVE
@left:
    LDA      #$D8                   ; left: kept from -40 - OM on
    SEC
    SBC      WV_OM
    STA      WV_LO
    LDA      #$FF
    SBC      #$00
    STA      WV_HI
    LDA      $24
    CMP      WV_LO
    LDA      $25
    SBC      WV_HI
    BCS      @down
    JMP      BAND_REMOVE
@down:
    JMP      BAND_Y

; ---------------------------------------------------------------------------------------------
; The sprites. The sprite build ($C61A, its common part from $C634) reads a picture's rows: a
; row's first sprite takes the object's x ($21:$20) plus its offset ($C6F3), the next ones 8 more
; or less ($C776), the game keeping only whether the x's high byte is 0 (bit 7 of $F7, toggled
; at each carry). The hack keeps the true high byte (WV_SXHI); a sprite in a margin of OM is
; written to the frame's buffer of the margins' sprites, which the extension's second sprite
; page takes when the game shows its own page (the page copy, bank $0C $832D).

; A row's first x ($C6F8, in place of LDA $21 / ADC $10 / BEQ / LDA $F7 / ORA #$80 / STA $F7):
; the game's flag, and the high byte kept.
wide_sx:
    LDA      $21
    ADC      $10
    STA      WV_SXHI
    BEQ      :+
    LDA      $F7
    ORA      #$80
    STA      $F7
:   RTS

; The next sprite of the row ($C776, in place of the game's step there): 8 more (or less when
; mirrored), the game's flag toggled at a carry as it does, the high byte followed.
wide_step:
    LDA      #$08
    BIT      $3A
    BPL      @left
    CLC
    ADC      $F1
    STA      $F1
    BCC      @done
    INC      WV_SXHI
    BCS      @flip
@left:
    EOR      #$FF
    SEC
    ADC      $F1
    STA      $F1
    BCS      @done
    DEC      WV_SXHI
@flip:
    LDA      $F7
    EOR      #$80
    STA      $F7
@done:
    RTS

; A sprite's store ($C754, in place of BIT $F7 / BVS $C776 / BMI $C776): on the screen, on to the
; game's store ($C75A, A the picture's byte shifted, the carry set); off it, the sprite in a
; margin of OM put in the buffer; otherwise left out as the game does.
wide_store:
    BIT      $F7
    BVS      @out
    BMI      @margin
    RTS
@margin:
    STA      WV_LO
    LDA      WV_OM
    BEQ      @out
    LDA      WV_SXHI
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @out
    LDA      $F1                    ; left: x - 256 + OM >= 0
    CLC
    ADC      WV_OM
    BCC      @out
    BCS      @put
@right:
    LDA      $F1                    ; right: x - 256 < OM
    CMP      WV_OM
    BCS      @out
@put:
    STY      WV_Y
    JSR      buf_index              ; the buffer's entry (full: one overwritten, rotating)
    STA      WV_BI
    ASL      A
    ASL      A
    TAY
    LDA      $F2
    STA      BUF,Y
    LDA      WV_LO                  ; the tile as the game makes it (ROL with the carry set, + $3B)
    ASL      A
    ORA      #$01
    CLC
    ADC      $3B
    STA      BUF + 1,Y
    LDA      $F0
    STA      BUF + 2,Y
    LDA      $F1
    STA      BUF + 3,Y
    LDY      WV_BI
    LDA      WV_SXHI
    STA      BUF_HI,Y
    LDA      WV_TINT
    STA      BUF_FLAGS,Y
    LDA      $80                    ; the graphics slot it uses ($C143), counted for the margins
    STA      BUF_SLOT,Y
    CMP      #$03
    BCS      :+
    STX      WV_X
    TAX
    INC      WV_MUSE,X
    LDX      WV_X
:   LDY      WV_Y
@out:
    PLA                             ; the hook's return: on to the game's next sprite
    PLA
    JMP      SPR_SKIP

; The page copy of the play loop (bank $0C $832D, in place of LDA #$03 / STA $65): the game
; shows the page it built; the second page takes the margins' sprites built with it. Then the
; next frame's objects' margin, latched for the whole frame.
wide_copy:
    LDA      #$03
    STA      $65
    TXA
    PHA
    TYA
    PHA
    LDA      WV_READY               ; the first copy (the RAM as at power-on, or a state made
    CMP      #READY                 ; without the pack): every entry past the buffer hidden
    BEQ      :+
    LDA      #READY
    STA      WV_READY
    LDA      #$40
    STA      WV_PN
:   LDY      #$00
    LDX      #$00
@copy:
    CPX      WV_N
    BCS      @hide
    LDA      BUF,Y
    STA      PAGE2,Y
    LDA      BUF + 1,Y
    STA      PAGE2 + 1,Y
    LDA      BUF + 2,Y
    STA      PAGE2 + 2,Y
    LDA      BUF + 3,Y
    STA      PAGE2 + 3,Y
    LDA      BUF_HI,X
    STA      PAGE2_HI,Y
    LDA      BUF_FLAGS,X
    STA      PAGE2_HI + 1,Y
    INY
    INY
    INY
    INY
    INX
    BNE      @copy
@hide:
    CPX      WV_PN                  ; the last frame's others hidden
    BCS      @done
    LDA      #$F0
    STA      PAGE2,Y
    INY
    INY
    INY
    INY
    INX
    BNE      @hide
@done:
    LDA      WV_N
    STA      WV_PN
    LDA      #$00
    STA      WV_N
    LDA      WV_ROT                 ; past 64 margin sprites, the ones overwritten rotate
    STA      WV_OVF
    CLC
    ADC      #23
    AND      #$3F
    STA      WV_ROT
    JSR      objects_margin
    STA      WV_OM
    JSR      frame_settings
    PLA
    TAY
    PLA
    TAX
    RTS

; ---------------------------------------------------------------------------------------------
; Asleep enemies (margin_freeze, its tint margin_freeze_tint). An entry of the area's lists made
; in a margin, out of the place the game makes its entries at (the camera less $20 to plus $120
; across, $EBD4), waits there, its handler not run, until its place reaches that span; it still
; moves with the camera ($DF3E) and is removed by the band ($E769). The game's own sleep off the
; screen ($E7BE, which some handlers call: the object neither runs nor is drawn off the 4:3
; screen) is the option's sleep in the margins: with it on such an object shows there, still;
; with it off it acts in the margins as on the screen. An asleep object is drawn with the last
; picture its handler drew (none yet: its first, with its facing), greyed with the tint.

OPT_FREEZE      = $20           ; bit 5: margin_freeze
OPT_TINT        = $40           ; bit 6: margin_freeze_tint
SCROLL_MOVE     = $DF3E         ; moves object X with the camera
OBJ_LOAD        = $DE51         ; object X's place into $20-$23
OBJ_BAND        = $E769         ; the removal band (carry set: removed)
OBJ_RUN         = $C4B1         ; JMP ($0042): the handler or spawn routine
PICTURE         = $C634         ; draws picture $10 of object X ($3A facing, $F8 priority)
OBJ_FLAGS       = $0430         ; bit 7: the facing ($3A)

; The lists' entry being made ($ECD8, in place of LDY #$00 / SEC, the lists' bank at $A000): its
; place across kept. An entry of a margin (out of the game's span) is kept as a record instead of
; made: a picture with margin_freeze_slotless (and margin_freeze) on, a waiting spawn with
; margin_reserve on when RES_KEEP slots or fewer are free; an entry that is a record already is
; left to it.
wide_entry:
    LDY      #$00
    LDA      ($1C),Y
    STA      WV_EXLO
    LDA      $8C
    STA      WV_EXHI
    LDA      WV_RETRY               ; a record being made: as the game
    BNE      @go
    LDA      WV_OM
    BEQ      @go
    LDY      #$03                   ; the kind $39 fliers come in from the edge on their first
    LDA      ($1C),Y                ; frame ($AA71): made as the game makes them, never a record
    CMP      #KIND_FLIER
    BEQ      @go
    LDY      #$02                   ; a record already
    LDA      ($1C),Y
    JSR      find_record
    BCC      @skip
    JSR      ex_window
    BCC      @go                    ; in the game's span: made as the game makes it
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BEQ      @reserve
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_SLOTLESS
    BEQ      @reserve
    LDA      #REC_PICTURE
    JSR      store_record
    BCC      @skip
@reserve:
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_RESERVE
    BEQ      @go
    JSR      free_slots
    CMP      #RES_KEEP + 1
    BCS      @go
    LDA      #REC_WAITING
    JSR      store_record
    BCC      @skip
@go:
    LDY      #$00
    SEC
    RTS
@skip:
    PLA                             ; the hook's return dropped: on to the list's next entry
    PLA
    JMP      LIST_NEXT

; The entry's spawn routine ($ED52, in place of JSR $C4B1): marked as a list's spawn.
wide_list_spawn:
    LDA      #$01
    STA      WV_LISTING
    JSR      OBJ_RUN
    LDA      #$00
    STA      WV_LISTING
    RTS

; A slot made ($DE1B, in place of STA $0400,X): awake, no picture yet; a list's entry made out of
; the game's span with margin_freeze on is asleep.
wide_slot:
    STA      $0400,X
    PHA
    LDA      #$00
    STA      WV_SLEEP,X
    STA      WV_DRAWN,X
    LDA      WV_LISTING
    BEQ      @done
    LDA      WV_EXLO
    STA      WV_EXL,X
    LDA      WV_EXHI
    STA      WV_EXH,X
    LDA      $0400,X                ; the kind $39 fliers never sleep (they place themselves)
    CMP      #KIND_FLIER
    BEQ      @done
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BEQ      @done
    LDA      WV_OM
    BEQ      @done
    JSR      entry_window
    BCC      @done
    LDA      #$01
    STA      WV_SLEEP,X
@done:
    PLA
    RTS

; Carry clear when slot X's entry is in the game's span across: the camera less $20 to plus $120.
entry_window:
    LDA      WV_EXL,X
    STA      WV_TLO
    LDA      WV_EXH,X
    STA      WV_THI
    JMP      span_test

; The same for the entry being made.
ex_window:
    LDA      WV_EXLO
    STA      WV_TLO
    LDA      WV_EXHI
    STA      WV_THI

; The same for the place WV_THI:WV_TLO.
span_test:
    LDA      WV_TLO
    SEC
    SBC      CAMERA_X
    STA      WV_LO
    LDA      WV_THI
    SBC      CAMERA_X + 1
    STA      WV_HI
    LDA      WV_LO
    CLC
    ADC      #$20
    STA      WV_LO
    LDA      WV_HI
    ADC      #$00
    BMI      @out
    CMP      #$01
    BCC      @in
    BNE      @out
    LDA      WV_LO
    CMP      #$41
    BCS      @out
@in:
    CLC
    RTS
@out:
    SEC
    RTS

; The object loop's call of the handler ($E9E3, in place of JSR $C4B1): an asleep object only
; moves with the camera, meets the band and shows its picture; it wakes in the game's span.
wide_handler:
    STX      WV_CUR
    JSR      work_object
    LDA      WV_SLEEP,X
    BEQ      @run
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BEQ      @wake
    LDA      WV_OM
    BEQ      @wake
    JSR      entry_window
    BCC      @wake
    JSR      SCROLL_MOVE
    JSR      OBJ_LOAD
    JSR      OBJ_BAND
    BCS      @gone
    JMP      draw_asleep
@gone:
    LDA      #$00
    STA      WV_SLEEP,X
    RTS
@wake:
    LDA      #$00
    STA      WV_SLEEP,X
@run:
    JMP      OBJ_RUN

; The object loop's next slot ($E9E9, in place of INX / CPX #$10): out of the loop, no slot.
wide_next:
    INX
    CPX      #$10
    BNE      :+
    LDA      #$FF
    STA      WV_CUR
    CPX      #$10
:   RTS

; The picture's draw ($C636, in place of LDA #$00 / STA $74): kept for the object the loop runs.
wide_draw_rec:
    CPX      WV_CUR
    BNE      :+
    LDA      $10
    STA      WV_FRAME,X
    LDA      $3A
    STA      WV_FLIP,X
    LDA      $F8
    STA      WV_PRIO,X
    LDA      #$01
    STA      WV_DRAWN,X
:   LDA      #$00
    STA      $74
    RTS

; Object X drawn asleep: its last picture (or its first), greyed with margin_freeze_tint.
draw_asleep:
    LDA      WV_DRAWN,X
    BEQ      @first
    LDA      WV_FRAME,X
    STA      $10
    LDA      WV_FLIP,X
    STA      $3A
    LDA      WV_PRIO,X
    STA      $F8
    JMP      @draw
@first:
    LDA      #$00
    STA      $10
    STA      $F8
    LDA      OBJ_FLAGS,X
    STA      $3A
@draw:
    LDA      WIDE_OPTIONS
    AND      #OPT_TINT
    BEQ      :+
    LDA      #$01
    STA      WV_TINT
:   JSR      PICTURE
    LDA      #$00
    STA      WV_TINT
    RTS

; The game's test of the screen ($E7BE, in place of LDA $0470,X): carry clear when object X is
; on the 4:3 screen (its handler runs and draws it). With OM, an object in a margin is on it too
; with margin_freeze off; with it on it stays the game's asleep, drawn with its last picture.
wide_onscreen:
    JSR      screen_43
    BCC      @on
    LDA      WV_OM
    BEQ      @off
    LDA      OBJ_XHI,X              ; in a margin of OM across
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @off
    LDA      $47                    ; left: x + width + OM past 0
    CLC
    ADC      OBJ_X,X
    BCC      :+
    BCS      @down
:   CLC
    ADC      WV_OM
    BCC      @off
    BCS      @down
@right:
    LDA      OBJ_X,X
    CMP      WV_OM
    BCS      @off
@down:
    JSR      screen_down            ; the game's test down
    BCS      @off
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BEQ      @on
    JSR      draw_asleep
@off:
    SEC
    RTS
@on:
    CLC
    RTS

; The game's test ($E7BE-$E7F1): carry clear on the 4:3 screen.
screen_43:
    LDA      OBJ_XHI,X
    BPL      @flat
    LDA      $47
    EOR      #$FF
    CMP      OBJ_X,X
    BCS      off_43
    BCC      screen_down
@flat:
    BEQ      screen_down
    LDA      OBJ_X,X
    BNE      off_43
screen_down:
    LDA      $0480,X
    BPL      @flat
    LDA      $46
    EOR      #$FF
    CMP      $0460,X
    BCS      off_43
    BCC      on_43
@flat:
    BNE      off_43
    LDA      $0460,X
    CMP      #$C1
    BCC      on_43
off_43:
    SEC
    RTS
on_43:
    CLC
    RTS

; ---------------------------------------------------------------------------------------------
; The reserve (margin_reserve) and slotless sleepers (margin_freeze_slotless). The game has 16
; object slots for its enemies, items and blasts; the margins' entries take them too. With the
; reserve, a margin's entry (out of the game's span) is made only while more than RES_KEEP slots
; are free; otherwise it waits as a record, tried again each frame, and is made at the latest
; when its place reaches the game's span, where the game makes it (its slot then the game's, free
; or not). With slotless sleepers (and margin_freeze), a margin's entry takes no slot at all: a
; record drawn each frame with its first picture, greyed with the tint, made when its place
; reaches the game's span. A record whose place leaves the wide view is dropped (the lists'
; read-ahead finds it again), and all are dropped at an area's start.

OPT_RESERVE     = $02           ; bit 9 (the options' second byte): margin_reserve
OPT_SLOTLESS    = $04           ; bit 10: margin_freeze_slotless
.ifndef RES_KEEP
RES_KEEP        = 4             ; slots kept free for the game's own (a test build sets 16: every
.endif                          ; margin spawn waits for the game's span)
RES_SIZE        = 8
REC_WAITING     = 1
REC_PICTURE     = 2
LIST_NEXT       = $ECC0         ; the lists' scan: the next entry
LIST_MAKE       = $ECD8         ; the lists' scan: the entry at ($1C) made
DESCRIPTORS     = $8000         ; bank $06: the kinds' descriptors
GRAPHICS        = $07C4         ; the sprites' three graphics slots ($C143)

WV_RFL          = EXT + $280    ; per record: 0 free, REC_WAITING or REC_PICTURE
WV_RID          = EXT + $288    ; the entry's id ($4D)
WV_RPL          = EXT + $290    ; the entry's pointer ($1C)
WV_RPH          = EXT + $298
WV_R8C          = EXT + $2A0    ; its screen across and down ($8C, $8D), the span's kind ($4B)
WV_R8D          = EXT + $2A8
WV_R4B          = EXT + $2B0
WV_RXL          = EXT + $2B8    ; its place across in the world
WV_RXH          = EXT + $2C0
WV_RYL          = EXT + $2C8    ; its place down in its screen
WV_RKIND        = EXT + $2D0    ; its kind ($53)
WV_RIX          = EXT + $2D8    ; the record being run
WV_RETRY        = EXT + $2D9    ; a record is being made
WV_TLO          = EXT + $2DA    ; a place across to test
WV_THI          = EXT + $2DB
WV_T            = EXT + $2DC    ; scratch
WV_SAVE         = EXT + $2E0    ; the game's bytes a picture's draw borrows (16)
WV_GFX          = EXT + $2F0    ; the graphics slots before an object's request (3)

; The free object slots, in A.
free_slots:
    LDY      #$00
    LDX      #$0F
:   LDA      $0400,X
    CMP      #$FF
    BNE      :+
    INY
:   DEX
    BPL      :--
    TYA
    RTS

; Carry clear when a record has the id A.
find_record:
    LDX      #RES_SIZE - 1
:   LDY      WV_RFL,X
    BEQ      :+
    CMP      WV_RID,X
    BEQ      @yes
:   DEX
    BPL      :--
    SEC
    RTS
@yes:
    CLC
    RTS

; The entry at ($1C) kept as a record of kind A: carry clear when kept (none free: set).
store_record:
    STA      WV_T
    LDX      #RES_SIZE - 1
:   LDA      WV_RFL,X
    BEQ      @put
    DEX
    BPL      :-
    SEC
    RTS
@put:
    LDA      WV_T
    STA      WV_RFL,X
    LDY      #$02
    LDA      ($1C),Y
    STA      WV_RID,X
    INY
    LDA      ($1C),Y
    STA      WV_RKIND,X
    LDY      #$01
    LDA      ($1C),Y
    STA      WV_RYL,X
    LDA      $1C
    STA      WV_RPL,X
    LDA      $1D
    STA      WV_RPH,X
    LDA      $8C
    STA      WV_R8C,X
    LDA      $8D
    STA      WV_R8D,X
    LDA      $4B
    STA      WV_R4B,X
    LDA      WV_EXLO
    STA      WV_RXL,X
    LDA      WV_EXHI
    STA      WV_RXH,X
    CLC
    RTS

; All records dropped (an area's start).
records_clear:
    LDA      #$00
    LDX      #RES_SIZE - 1
:   STA      WV_RFL,X
    DEX
    BPL      :-
    RTS

; Carry clear when WV_THI:WV_TLO is in the wide view's span: the camera less $20 less OM to plus
; $120 plus OM.
wide_test:
    LDA      WV_TLO
    SEC
    SBC      CAMERA_X
    STA      WV_LO
    LDA      WV_THI
    SBC      CAMERA_X + 1
    STA      WV_HI
    LDA      WV_OM                  ; + $20 + OM
    CLC
    ADC      #$20
    STA      WV_T
    LDA      WV_LO
    CLC
    ADC      WV_T
    STA      WV_LO
    LDA      WV_HI
    ADC      #$00
    BMI      @out
    STA      WV_HI
    LDA      WV_T                   ; at most $140 + 2 OM: $120 + OM + WV_T
    CLC
    ADC      WV_OM
    STA      WV_T
    LDA      #$01
    ADC      #$00
    STA      WV_X
    LDA      WV_T
    CLC
    ADC      #$20
    STA      WV_T
    LDA      WV_X
    ADC      #$01
    STA      WV_X                   ; WV_X:WV_T = $140 + 2 OM
    LDA      WV_T
    CMP      WV_LO
    LDA      WV_X
    SBC      WV_HI
    BCC      @out
    CLC
    RTS
@out:
    SEC
    RTS

; Each frame, at the read-ahead's start (the lists' bank at $A000): the records tried.
records_run:
    LDX      #RES_SIZE - 1
@next:
    LDA      WV_RFL,X
    BNE      :+
    JMP      @skip
:   STX      WV_RIX
    LDA      WV_RXL,X
    STA      WV_TLO
    LDA      WV_RXH,X
    STA      WV_THI
    JSR      span_test
    BCC      @make                  ; in the game's span: made where the game makes it
    LDA      WV_OM
    BEQ      @make                  ; no margin any more
    JSR      wide_test
    BCS      @drop                  ; out of the wide view
    LDX      WV_RIX
    LDA      WV_RFL,X
    CMP      #REC_PICTURE
    BNE      @waiting
    LDA      WIDE_OPTIONS_HI        ; a picture waits for the span while the option is on
    AND      #OPT_SLOTLESS
    BEQ      @waiting
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BNE      @kept
@waiting:
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_RESERVE
    BEQ      @make
    JSR      free_slots
    CMP      #RES_KEEP + 1
    BCC      @kept
@make:
    LDX      WV_RIX
    LDA      #$00
    STA      WV_RFL,X
    LDA      WV_RPL,X
    STA      $1C
    LDA      WV_RPH,X
    STA      $1D
    LDA      WV_R8C,X
    STA      $8C
    LDA      WV_R8D,X
    STA      $8D
    LDA      WV_R4B,X
    STA      $4B
    LDA      #$01                   ; the scan's span across left empty: no other entry made
    STA      $0D
    STA      WV_RETRY
    LDA      #$00
    STA      $0E
    JSR      LIST_MAKE
    LDA      #$00
    STA      WV_RETRY
    LDY      #$07
    LDA      #$0B
    JSR      MAP_BANK
    JMP      @kept
@drop:
    LDX      WV_RIX
    LDA      #$00
    STA      WV_RFL,X
@kept:
    LDX      WV_RIX
@skip:
    DEX
    BMI      :+
    JMP      @next
:   RTS

; After the object loop ($E9F1, in place of LDA $070B): the slotless sleepers' pictures.
wide_pictures:
    JSR      work_pay
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_SLOTLESS
    BEQ      @done
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BEQ      @done
    LDA      WV_OM
    BEQ      @done
    LDX      #RES_SIZE - 1
@record:
    LDA      WV_RFL,X
    CMP      #REC_PICTURE
    BNE      :+
    STX      WV_RIX
    JSR      draw_picture
    LDX      WV_RIX
:   DEX
    BPL      @record
@done:
    LDA      $070B
    RTS

; Record WV_RIX drawn with its kind's first picture, where the game would make it (its place
; less the kind's offsets, $DDD2), facing the player; nothing when its graphics are not in one
; of the three slots ($C143's, which it does not take). The game's bytes the draw uses are kept.
draw_picture:
    LDA      #W_PICTURE
    JSR      work_add
    LDX      #$0F
:   LDA      $20,X                  ; $20-$2F
    STA      WV_SAVE,X
    DEX
    BPL      :-
    LDA      $51
    PHA
    LDA      $52
    PHA
    LDA      $AD
    PHA
    LDA      $AE
    PHA
    LDA      $46
    PHA
    LDA      $47
    PHA
    LDA      $3B
    PHA
    LDA      $80
    PHA
    LDA      $3A
    PHA
    LDA      $F8
    PHA
    LDA      $10
    PHA
    LDX      WV_RIX
    LDA      WV_RKIND,X             ; the kind's descriptor (bank $06 at $8000, as the loop maps it)
    ASL      A
    TAY
    LDA      DESCRIPTORS,Y
    STA      $51
    LDA      DESCRIPTORS + 1,Y
    STA      $52
    LDY      #$05                   ; its graphics in a slot
    LDA      ($51),Y
    BEQ      @flat
    LDY      #$00
    CMP      GRAPHICS
    BEQ      @slot
    INY
    CMP      GRAPHICS + 1
    BEQ      @slot
    INY
    CMP      GRAPHICS + 2
    BEQ      @slot
    JMP      @none
@slot:
    STY      $80
    INY
    TYA
    LSR      A                      ; slot 0, 1, 2: $40, $80, $C0
    ROR      A
    ROR      A
    BNE      :+
@flat:
    LDA      #$03                   ; no graphics of its own: no slot counted
    STA      $80
    LDA      #$00
:   STA      $3B
    LDY      #$0A                   ; its pictures and size
    LDA      ($51),Y
    STA      $AD
    INY
    LDA      ($51),Y
    STA      $AE
    INY
    LDA      ($51),Y
    STA      $47
    INY
    LDA      ($51),Y
    STA      $46
    LDA      WV_RXL,X               ; its place on the screen
    SEC
    SBC      CAMERA_X
    STA      $20
    LDA      WV_RXH,X
    SBC      CAMERA_X + 1
    STA      $21
    LDA      WV_RYL,X
    SEC
    SBC      CAMERA_Y
    STA      $22
    LDA      WV_R8D,X
    SBC      CAMERA_Y + 1
    STA      $23
    LDY      #$01
    LDA      $20
    SEC
    SBC      ($51),Y
    STA      $20
    LDA      $21
    SBC      #$00
    STA      $21
    INY
    LDA      $22
    SEC
    SBC      ($51),Y
    STA      $22
    LDA      $23
    SBC      #$00
    STA      $23
    LDA      #$00                   ; facing the player: left from the right margin
    STA      $10
    STA      $F8
    LDY      $21
    BMI      :+
    LDA      #$80
:   STA      $3A
    LDA      WIDE_OPTIONS
    AND      #OPT_TINT
    BEQ      :+
    LDA      #$01
    STA      WV_TINT
:   LDX      #$FF
    JSR      PICTURE
    LDA      #$00
    STA      WV_TINT
@none:
    PLA
    STA      $10
    PLA
    STA      $F8
    PLA
    STA      $3A
    PLA
    STA      $80
    PLA
    STA      $3B
    PLA
    STA      $47
    PLA
    STA      $46
    PLA
    STA      $AE
    PLA
    STA      $AD
    PLA
    STA      $52
    PLA
    STA      $51
    LDX      #$0F
:   LDA      WV_SAVE,X
    STA      $20,X
    DEX
    BPL      :-
    RTS

; ---------------------------------------------------------------------------------------------
; Edge spawns (margin_edge_spawns). The one kind the game puts at the screen's edge rather than
; where its list entry is: the kind $39 (fliers drifting in from the right, bank 7 $AA3F), whose first frame sets
; its x to 256, past the right edge ($AA71). With the option it starts past the wide view's right
; edge instead, 256 + OM (its centre 16 pixels within the band's 297 + OM); one at a time, as the
; game makes them.

OPT_EDGE        = $01           ; bit 8 (the options' second byte): margin_edge_spawns

; Its first frame's x (bank 7 $AA71, in place of LDA #$00 / STA $0450,X / LDA #$01 /
; STA $0470,X).
wide_edge:
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_EDGE
    BEQ      :+
    LDA      WV_OM
:   STA      OBJ_X,X
    LDA      #$01
    STA      OBJ_XHI,X
    RTS

; ---------------------------------------------------------------------------------------------
; The sprites' graphics slots. The game has three sprite graphics slots ($07C4-$07C6, each a
; bank of tiles at +$40, +$80, +$C0, the CHR banks set from them after the wait, bank $0C
; $82D9); an object asks for its set before its handler ($E9CB, JSR $C143) and takes a free slot
; when its set is not loaded; a slot is free while nothing drew with it this frame ($07CA
; counts), and one nothing drew with last frame is emptied ($8398). Off the screen the original
; draws nothing, so it holds no slot. The margins' sprites count apart (WV_MUSE): a slot they use
; is busy for the margins' objects (no two of them take it from each other within a frame, which
; showed their sprites with the other's tiles) and kept from one frame to the next, but an object
; on the 4:3 screen may take it as in the original; the margins' sprites already built with it
; are then hidden.

GFX_ASK         = $C143         ; object X asks for graphics set A ($3B, $80 set)
GFX_USED        = $07CA         ; per slot: drawn with this frame

; The object loop's request ($E9CB, in place of JSR $C143).
wide_graphics:
    STA      WV_T
    LDA      WV_OM
    BNE      :+
    JMP      @game
:   JSR      screen_43
    BCC      @screen
    LDY      #$02                   ; a margins' object: the margins' slots look used
:   LDA      WV_MUSE,Y
    BEQ      :+
    LDA      GFX_USED,Y
    BNE      :+
    LDA      #$80
    STA      GFX_USED,Y
:   DEY
    BPL      :--
    LDA      WV_T
    JSR      GFX_ASK
    LDY      #$02
:   LDA      GFX_USED,Y
    CMP      #$80
    BNE      :+
    LDA      #$00
    STA      GFX_USED,Y
:   DEY
    BPL      :--
    RTS
@screen:
    LDA      GRAPHICS               ; the slots before
    STA      WV_GFX
    LDA      GRAPHICS + 1
    STA      WV_GFX + 1
    LDA      GRAPHICS + 2
    STA      WV_GFX + 2
    LDA      WV_T
    JSR      GFX_ASK
    LDY      $80                    ; a slot the margins used, taken for another set: their
    CPY      #$03                   ; sprites of it hidden
    BCS      @done
    LDA      WV_MUSE,Y
    BEQ      @done
    LDA      GRAPHICS,Y
    CMP      WV_GFX,Y
    BEQ      @done
    LDA      #$00
    STA      WV_MUSE,Y
    STX      WV_X
    TYA
    LDX      #$00
    LDY      #$00
:   CPX      WV_N
    BCS      :++
    CMP      BUF_SLOT,X
    BNE      :+
    PHA
    LDA      #$F0
    STA      BUF,Y
    PLA
:   INY
    INY
    INY
    INY
    INX
    BNE      :--
:   LDX      WV_X
@done:
    RTS
@game:
    LDA      WV_T
    JMP      GFX_ASK

; The frame start's test of a slot ($839A, in place of LDA $07CA,X): kept when the margins drew
; with it too.
wide_keep:
    LDA      GFX_USED,X
    ORA      WV_MUSE,X
    RTS

; The counts' reset ($83CB, in place of LDA #$00 / STA $07CA): the margins' too.
wide_use_reset:
    LDA      #$00
    STA      GFX_USED
    LDY      #$05
:   STA      WV_MUSE,Y
    DEY
    BPL      :-
    RTS

; A: the buffer's entry for the next margin sprite. Full (64), one is overwritten, from a place
; that moves each frame (wide_copy): past 64 the margins' sprites take turns, as the game's own
; past its page.
buf_index:
    LDA      #W_SPRITE
    JSR      work_add
    LDA      WV_N
    CMP      #$40
    BCS      :+
    INC      WV_N
    RTS
:   LDA      WV_OVF
    CLC
    ADC      #$01
    AND      #$3F
    STA      WV_OVF
    RTS

; Out of play: the second page's sprites hidden.
page2_hide_all:
    LDA      #$F0
    LDY      #$00
:   STA      PAGE2,Y
    INY
    INY
    INY
    INY
    BNE      :-
    STY      WV_PN
    STY      WV_N
    RTS

; ---------------------------------------------------------------------------------------------
; The player's attacks in the margins (player_attacks_4_3 off, with an objects' margin; on, or
; no margin, the game's own code runs). The player's shots are a table of 14 ($05C0 the kind,
; $FF free; $05CE x and $05DC y on the screen, 8 bits; $05EA the direction, bit 7 to the left),
; run by bank $0D's loop ($AF82), which sets the sprite build's x high byte $21 to 0 for each.
; The game removes a shot when its x leaves [8, 256) (the scroll's correction $B475 and the
; tests $B48C, $B524, $B27C), tests the background at the shot's world place ($D16A, the
; camera plus the screen x, its high byte taken as 0) and the shots against an object's box on
; the screen only ($E298, behind the box's clip $E1BC). The hack keeps a ninth bit for each shot
; (SHOT_HI, its x's high byte: 0, 1 or $FF): 0 when it is made ($DD04, the one allocator of
; the table), carried through every change of x (the scroll, the moves), given to $21 for the
; draw (the sprite build's margins, above; the single sprite's draw $C581 too), to the
; background test, and to a hit test on 16 bits against an object wholly in a margin. A shot is
; removed past [8 - OM, 248 + OM). In a margin a breakable block is a wall (its state is kept
; by the game for the screen's columns only, $0614), and outside the stage's map nothing is hit.
OPT_ATTACKS     = $80           ; bit 7: player_attacks_4_3
SHOT_HI         = EXT + $6D0    ; per shot (14): its x's high byte
WV_BGHI         = EXT + $6E0    ; the shot being run: its x's high byte (0 out of the shots' loop)
WV_NHI          = EXT + $6E1    ; a shot's new high byte
WV_OFS          = EXT + $6E2    ; an offset added to a shot's x
WV_SLO          = EXT + $6E3    ; a shot's new x
WV_ST           = EXT + $6E4    ; scratch
WV_BI           = EXT + $6E5    ; the buffer entry being written
WV_READY        = EXT + $6E6    ; READY once the second page was cleared
WV_ROT          = EXT + $6E7    ; the buffer's overwrite place of the next frame
WV_OVF          = EXT + $6E8    ; the buffer's last overwritten entry
READY           = $5A
WV_ACC          = EXT + $6E9    ; the frame's work in eighths of a line (low, high)
WV_PREV         = EXT + $6EB    ; the last frame's whole work, with its base
WV_TT           = EXT + $6ED    ; the work to pay
KIND_FLIER      = $39          ; the fliers placed at the edge by their first frame ($AA71)

; Z clear (A not 0) when the shots run on 16 bits: an objects' margin, player_attacks_4_3 off.
shots_wide:
    LDA      WV_OM
    BEQ      :+
    LDA      WIDE_OPTIONS
    AND      #OPT_ATTACKS
    EOR      #OPT_ATTACKS
:   RTS

; The table's allocator ($DD0B, in place of BNE $DD0F / CLC / RTS): a free shot found, its high
; byte 0 (the player's shots start on the screen).
wide_shot_alloc:
    BNE      :+
    LDA      #$00
    STA      SHOT_HI,X
    CLC
    RTS
:   JMP      $DD0F

; The loop's start of a shot (bank $0D $AF8B, in place of LDA #$00 / STA $21 / STA $23).
wide_shot_hi:
    LDA      #$00
    STA      $23
    STA      $21
    STA      WV_BGHI
    JSR      shots_wide
    BEQ      :+
    LDA      SHOT_HI,X
    STA      $21
    STA      WV_BGHI
    BEQ      :+
    LDA      #W_SHOT
    JSR      work_add
:   RTS

; The loop's next shot (bank $0D $AFFB, in place of DEX / BMI $B001 / JMP $AF84): at its end,
; the background test and the single sprite's draw back to the game's (WV_BGHI 0).
wide_shot_next:
    DEX
    BMI      :+
    JMP      $AF84
:   JSR      work_pay
    LDA      WV_BGHI
    BEQ      :+
    LDA      #$00
    STA      WV_BGHI
    STA      $21
:   RTS

; The scroll's correction (bank $0D $B475, in place of LDA $05CE,X / CLC / ADC $C4 /
; STA $05CE,X): the camera's move $C4 (signed) on 16 bits; A the new x as the game's.
wide_shot_scroll:
    LDA      $05CE,X
    CLC
    ADC      $C4
    STA      $05CE,X
    PHP
    JSR      shots_wide
    BEQ      @plp
    LDA      #$00
    BIT      $C4
    BPL      :+
    LDA      #$FF
:   PLP
    ADC      SHOT_HI,X
    JSR      shot_set_hi
    JMP      @lo
@plp:
    PLP
@lo:
    LDA      $05CE,X
    RTS

; Shot X's high byte A stored, and given to the draw and the background test.
shot_set_hi:
    STA      SHOT_HI,X
    STA      $21
    STA      WV_BGHI
    RTS

; The edge's test (bank $0D $B48C and $B27C, in place of LDA $20 / CMP #$08, the game's BCC
; to the removal after it): carry clear when the shot is removed.
wide_shot_edge:
    JSR      shots_wide
    BNE      :+
    LDA      $20
    CMP      #$08
    RTS
:   LDA      $21
    STA      WV_NHI
    LDA      $20

; Carry set when the place WV_NHI:A is kept: [8 - OM, 248 + OM).
shot_keep:
    STA      WV_ST
    LDA      WV_NHI
    BEQ      @keep
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @out
    LDA      WV_OM                  ; left: x + OM - 8 >= 0
    SEC
    SBC      #$08
    CLC
    ADC      WV_ST
    RTS
@right:
    LDA      WV_OM                  ; right: x - 256 < OM - 8
    SEC
    SBC      #$08
    CMP      WV_ST
    BEQ      @out
    BCS      @keep
@out:
    CLC
    RTS
@keep:
    SEC
    RTS

; A shot's move (bank $0D $B524, in place of CMP #$08 / BCS $B52B / JMP $B546: A the new x, the
; carry the ADC's or the SBC's, $05EA bit 7 the direction): the high byte followed, the shot
; kept or removed.
wide_shot_move:
    PHP
    PHA
    JSR      shots_wide
    BNE      @wide
    PLA
    PLP
    CMP      #$08
    BCS      @keep
    JMP      $B546
@keep:
    JMP      $B52B
@wide:
    PLA
    STA      WV_SLO
    LDA      $05EA,X
    BMI      @sub
    PLP
    LDA      SHOT_HI,X
    ADC      #$00
    JMP      @hi
@sub:
    PLP
    LDA      SHOT_HI,X
    SBC      #$00
@hi:
    STA      WV_NHI
    LDA      WV_SLO
    JSR      shot_keep
    BCC      @remove
    LDA      WV_NHI
    JSR      shot_set_hi
    LDA      WV_SLO
    JMP      $B52B
@remove:
    JMP      $B546

; The other move (bank $0D $B58D, in place of STA $05CE,X, the carry the ADC's or the SBC's).
wide_shot_move2:
    STA      $05CE,X
    PHP
    JSR      shots_wide
    BEQ      @plp
    LDA      $05EA,X
    BMI      @sub
    PLP
    LDA      SHOT_HI,X
    ADC      #$00
    JMP      shot_set_hi
@sub:
    PLP
    LDA      SHOT_HI,X
    SBC      #$00
    JMP      shot_set_hi
@plp:
    PLP
    RTS

; A shot turned into a blast at a block (bank $0D $B59B, in place of STA $05CE,X after its
; ADC #$08): the carry into the high byte. (A shot in a margin meets no breakable block, and the
; game's alignment $D716 keeps a blast on the screen below $F0: kept for any place.)
wide_shot_x8:
    STA      $05CE,X
    BCC      :+
    JSR      shots_wide
    BEQ      :+
    LDA      SHOT_HI,X
    CLC
    ADC      #$01
    JSR      shot_set_hi
    LDA      $05CE,X
:   RTS

; The bouncing shot's step of 1 (bank $0D $B25C, in place of CLC / ADC $20 / STA $20; A +1 or
; -1).
wide_shot_nudge:
    STA      WV_OFS
    CLC
    ADC      $20
    STA      $20
    PHP
    JSR      shots_wide
    BEQ      @plp
    LDA      #$00
    BIT      WV_OFS
    BPL      :+
    LDA      #$FF
:   PLP
    ADC      SHOT_HI,X
    JMP      shot_set_hi
@plp:
    PLP
    RTS

; The background test's world place ($D17C, in place of LDA $CC / ADC #$00): the shot's high
; byte added (0 out of the shots' loop: the game's own).
wide_bg_hi:
    LDA      $CC
    ADC      WV_BGHI
    RTS

; The background test's map ($D1B8, in place of JSR $D7E3): a shot in a margin outside the
; stage's screens hits nothing.
wide_bg_map:
    LDA      WV_BGHI
    BEQ      @map
    LDA      $25
    ASL      A
    BCS      @none
    CMP      $8A
    BCS      @none
@map:
    JMP      $D7E3
@none:
    PLA
    PLA
    LDA      #$00
    STA      $74
    STA      $48
    JMP      $D1E7

; The breakable block's state ($D1DC, in place of JSR $D6C3): in a margin, a wall.
wide_bg_ring:
    LDA      WV_BGHI
    BNE      :+
    JMP      $D6C3
:   LDA      #$01
    RTS

; The single sprite's x ($C5DC, in place of LDA ($AD),Y / CLC / ADC $20 / STA $0203,X), used by
; the shots' sparks: in a margin, the sprite to the buffer of the margins' sprites, hidden on
; the game's page.
wide_one:
    LDA      ($AD),Y
    STA      WV_OFS
    CLC
    ADC      $20
    STA      $0203,X
    PHP
    LDA      WV_BGHI
    BNE      :+
    PLP
    RTS
:   LDA      #$00
    BIT      WV_OFS
    BPL      :+
    LDA      #$FF
:   PLP
    ADC      WV_BGHI
    BEQ      @out                   ; on the screen
    STA      WV_NHI
    LDA      #$F8                   ; hidden on the game's page
    STA      WV_ST
    LDA      WV_NHI
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @hide
    LDA      $0203,X                ; left: x - 256 + OM >= 0
    CLC
    ADC      WV_OM
    BCC      @hide
    BCS      @put
@right:
    LDA      $0203,X                ; right: x - 256 < OM
    CMP      WV_OM
    BCS      @hide
@put:
    JSR      buf_index
    STA      WV_BI
    ASL      A
    ASL      A
    TAY
    LDA      $0200,X
    STA      BUF,Y
    LDA      $0201,X
    STA      BUF + 1,Y
    LDA      $0202,X
    STA      BUF + 2,Y
    LDA      $0203,X
    STA      BUF + 3,Y
    LDY      WV_BI
    LDA      WV_NHI
    STA      BUF_HI,Y
    LDA      #$00
    STA      BUF_FLAGS,Y
    LDA      #$FF
    STA      BUF_SLOT,Y
@hide:
    LDA      WV_ST
    STA      $0200,X
@out:
    RTS

; The game's hit test of the shots against a box on the screen ($E298, in place of
; LDA $05C0,Y / CMP #$F0, its BCS to the next shot after it): a shot in a margin is left out,
; its low byte alone would meet the box on the far side.
wide_shot_on:
    JSR      shots_wide
    BEQ      :+
    LDA      SHOT_HI,Y
    BEQ      :+
    SEC
    RTS
:   LDA      $05C0,Y
    CMP      #$F0
    RTS

; The box's clip ($E1BC, in place of LDA $25 / BEQ $E1D2): an object's box wholly off the
; screen (x high byte not 0, nor $FF reaching the screen) is tested against the shots on 16
; bits; on the screen, or reaching it, the game's own tests.
wide_box:
    LDA      WV_OM
    BNE      :+
    LDA      #W_BOX_0
    JSR      work_add
:   LDA      $25
    BNE      :+
    JMP      $E1D2
:   CMP      #$FF
    BNE      @off
    LDA      $F0
    CLC
    ADC      $F4
    BCC      @off
    JMP      $E1C4                  ; the game's clip of a box reaching the screen
@off:
    JSR      shots_wide
    BNE      @shots
    RTS                             ; the game's: no collision off the screen
@shots:
    LDA      #$00
    STA      $71
    LDY      #$0D
@loop:
    LDA      $05C0,Y
    CMP      #$F0
    BCS      @next
    LDA      $05CE,Y                ; the shot's x less the box's, on 16 bits: in [0, width)
    SEC
    SBC      $24
    STA      WV_ST
    LDA      SHOT_HI,Y
    SBC      $25
    BNE      @next
    LDA      WV_ST
    CMP      $F4
    BCS      @next
    LDA      $05DC,Y                ; its y less the box's: in [0, height)
    SEC
    SBC      $26
    STA      WV_ST
    LDA      #$00
    SBC      $27
    BNE      @next
    LDA      WV_ST
    CMP      $F5
    BCS      @next
.ifdef DEBUG_HIT
    LDA      SHOT_HI,Y              ; a test build: the hit's shot and box in unused RAM
    STA      $07F1
    LDA      $05CE,Y
    STA      $07F2
    LDA      $05DC,Y
    STA      $07F3
    LDA      $25
    STA      $07F4
    LDA      $24
    STA      $07F5
    LDA      $26
    STA      $07F6
    LDA      $F4
    STA      $07F7
    STY      $07F0
.endif
    JMP      $E2B7                  ; the game's hit by shot Y
@next:
    DEY
    BPL      @loop
    RTS

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the G.I. Joe: A Real American Hero (USA) widescreen hack pack.

Usage: python -I tools/build.py <G.I. Joe (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC3 (128 KiB of PRG in 8 KiB banks, PRG
mode 0: the file's bank 14 fixed at $C000, 15 at $E000). A hook's place is written here as an
8 KiB bank of the file and a CPU address, or a CPU address of the fixed banks; the pack counts in
16 KiB banks, of which only the low 14 bits of the address are the offset. Each hook carries the
game's bytes it replaces, checked by Zaxnes before it applies them, with checks of the game's
code the hack relies on. src/wide.s is assembled (ca65 + ld65, run through WSL when not on the
PATH) for $2000: the zone fantome, which Zaxnes shows to instruction fetches from power-on, the
extension unlocked, its registers and RAM at $3000-$3FFF. Nothing goes in the game's free space
and the ROM keeps its size. The margins are the decoder's (Zaxnes, wide_decode/gijoe.rs).
"""

NAME = 'G.I. Joe (USA) widescreen'
SOURCE_CRC = 0x1D2D93FF         # G.I. Joe - A Real American Hero (USA), data without the header
# The builds: (name, region, places moved from the USA's).
BUILDS = {
    0x1D2D93FF: (NAME, 'ntsc', {}),
}
BUILD = BUILDS[SOURCE_CRC]       # set by main() for the build being made
MAPPERS = (4,)
PRG_BANKS = 8                   # of 16 KiB
FIXED = 0x0F                    # the last 8 KiB bank, at $E000 (the one before it at $C000)

# The widescreen's patches: (place, the game's bytes, the new bytes). The reset vector: the reset
# goes through the hack's code first (the margin asked for once, the reset's wait ending on the
# game's own cycle). Nothing else: the enemies in the margins are a component of their own.
HOOKS = [
    (0xFFFC, 'd2 ee', lambda s: bytes([s['wide_boot'] & 0xFF, s['wide_boot'] >> 8])),
]
# The enemies in the margins, a component of their own (applied only with the option
# margin_enemies on, as Blades of Steel's: with it off no hook of the pack costs a cycle in the
# game's frame, and a movie made without the pack replays the same). The other widescreen options
# read their bits in its code.
ENEMIES = ('margin_enemies', 'Enemies in the margins', 'Ennemis dans les marges', [
    # The play loop's pause and end: the second sprite page hidden.
    ((0x0C, 0x8089), 'a9 a2 20 0f c1', lambda s: jsr(s['wide_pause'])),
    ((0x0C, 0x80F4), 'a9 00 8d c1 07', lambda s: jsr(s['wide_leave'])),
    # The enemies in the margins (margin_enemies, its bit read by the code; 0 or no margin: the
    # game's results): the lists' read-ahead (its spans across, up and down, at a start, and its
    # frame start), the removal band, the sprite build's x, step and store, the page copy.
    (0xEB5B, '20 22 ec', lambda s: jsr(s['wide_span_across'])),
    (0xEBCC, '20 22 ec', lambda s: jsr(s['wide_span_down'])),
    (0xEC1F, '8d 50 07', lambda s: jsr(s['wide_span_start'])),
    (0xEAE6, 'a0 07 a9 0b 20 e3 c0', lambda s: jsr(s['wide_ahead'])),
    (0xE769, 'a5 47 4a', lambda s: jmp(s['wide_band'])),
    (0xC6F8, 'a5 21 65 10 f0 06 a5 f7 09 80 85 f7',
     lambda s: jsr(s['wide_sx']) + jmp(0xC704)),
    (0xC776, 'a9 08 24 3a 10 10 18 65 f1 85 f1 90 06 a5 f7 49 80 85 f7 4c 9b c7 49 ff 38 65 f1'
             ' 85 f1 b0 06 a5 f7 49 80 85 f7',
     lambda s: jsr(s['wide_step']) + jmp(0xC704)),
    (0xC754, '24 f7 70 1e 30 1c', lambda s: jsr(s['wide_store'])),
    ((0x0C, 0x832D), 'a9 03 85 65', lambda s: jsr(s['wide_copy'])),
    # Asleep enemies (margin_freeze and its tint, their bits read by the code): the lists' entry
    # and its spawn routine, a slot made, the object loop's handler call and next slot, the
    # picture's draw, the game's test of the screen.
    (0xECD8, 'a0 00 38', lambda s: jsr(s['wide_entry'])),
    (0xED52, '20 b1 c4', lambda s: jsr(s['wide_list_spawn'])),
    (0xDE1B, '9d 00 04', lambda s: jsr(s['wide_slot'])),
    (0xE9E3, '20 b1 c4', lambda s: jsr(s['wide_handler'])),
    (0xE9E9, 'e8 e0 10', lambda s: jsr(s['wide_next'])),
    (0xC636, 'a9 00 85 74', lambda s: jsr(s['wide_draw_rec'])),
    (0xE7BE, 'bd 70 04', lambda s: jmp(s['wide_onscreen'])),
    # The reserve and slotless sleepers (margin_reserve, margin_freeze_slotless, their bits read
    # by the code): the lists' entry (above, wide_entry), the records run at the read-ahead's
    # start (wide_ahead), the pictures drawn after the object loop.
    (0xE9F1, 'ad 0b 07', lambda s: jsr(s['wide_pictures'])),
    # Edge spawns (margin_edge_spawns, its bit read by the code): the kind $39 fliers' first frame
    # at the right edge (bank 7).
    ((0x07, 0xAA71), 'a9 00 9d 50 04 a9 01 9d 70 04', lambda s: jsr(s['wide_edge']) + jmp(0xAA7B)),
    # The sprites' graphics slots (with the enemies in the margins): an object's request, the
    # frame start's test of a slot and the counts' reset.
    (0xE9CB, '20 43 c1', lambda s: jsr(s['wide_graphics'])),
    ((0x0C, 0x839A), 'bd ca 07', lambda s: jsr(s['wide_keep'])),
    ((0x0C, 0x83CB), 'a9 00 8d ca 07', lambda s: jsr(s['wide_use_reset'])),
    # The player's attacks in the margins (player_attacks_4_3 off, its bit read by the code; on:
    # the game's results): the shots' allocator, the loop's start and next shot, the scroll's
    # correction, the edge's tests, the moves, the bouncing shot's step (bank $0D); the
    # background test's world place, map and breakable blocks, the single sprite's x, the
    # box's clip before the hit test.
    (0xDD0B, 'd0 02 18 60', lambda s: jmp(s['wide_shot_alloc'])),
    ((0x0D, 0xAF8B), 'a9 00 85 21 85 23', lambda s: jsr(s['wide_shot_hi'])),
    ((0x0D, 0xAFFB), 'ca 30 03 4c 84 af', lambda s: jmp(s['wide_shot_next'])),
    ((0x0D, 0xB475), 'bd ce 05 18 65 c4 9d ce 05', lambda s: jsr(s['wide_shot_scroll'])),
    ((0x0D, 0xB48C), 'a5 20 c9 08', lambda s: jsr(s['wide_shot_edge'])),
    ((0x0D, 0xB27C), 'a5 20 c9 08', lambda s: jsr(s['wide_shot_edge'])),
    ((0x0D, 0xB524), 'c9 08 b0 03 4c 46 b5', lambda s: jmp(s['wide_shot_move'])),
    ((0x0D, 0xB58D), '9d ce 05', lambda s: jsr(s['wide_shot_move2'])),
    ((0x0D, 0xB59B), '9d ce 05', lambda s: jsr(s['wide_shot_x8'])),
    ((0x0D, 0xB25C), '18 65 20 85 20', lambda s: jsr(s['wide_shot_nudge'])),
    (0xD17C, 'a5 cc 69 00', lambda s: jsr(s['wide_bg_hi'])),
    (0xD1B8, '20 e3 d7', lambda s: jsr(s['wide_bg_map'])),
    (0xD1DC, '20 c3 d6', lambda s: jsr(s['wide_bg_ring'])),
    (0xC5DC, 'b1 ad 18 65 20 9d 03 02', lambda s: jsr(s['wide_one'])),
    (0xE1BC, 'a5 25 f0 12', lambda s: jmp(s['wide_box'])),
    (0xE298, 'b9 c0 05 c9 f0', lambda s: jsr(s['wide_shot_on'])),
])
# The game's code the hack relies on: (place, length): the reset's start, the lists' scan, the
# band's tests, the sprite build's next sprite.
CHECKS = [(0xEED4, 0x06), (0xEC22, 0x06), (0xE76C, 0x03), (0xE7A1, 0x04), (0xE7B5, 0x09),
          (0xC704, 0x04), (0xC79B, 0x03), (0xC0E3, 0x0C), (0xDF3E, 0x06), (0xDE51, 0x06),
          (0xC4B1, 0x03), (0xC634, 0x02), (0xC7B3, 0x03),
          # The shots' code the attacks' hooks go on to: the allocator's next slot, the loop's
          # shot, the moves' store and removal, the map's lookup, the background test's end and
          # breakable block, the box's clip, the hit by a shot.
          (0xDD0F, 0x04), ((0x0D, 0xAF84), 0x05), ((0x0D, 0xB52B), 0x03), ((0x0D, 0xB546), 0x08),
          (0xD7E3, 0x04), (0xD1E7, 0x06), (0xD6C3, 0x04), (0xE1D2, 0x04), (0xE1C4, 0x07),
          (0xE2B7, 0x04)]
# The aids: (component, label, label_fr, hooks).
AIDS = [
    ENEMIES,
    # No slowdown: the NMI's call of the sound (JSR $8000, bank $0C): the overclock first.
    ('no_slowdown', 'No slowdown', 'Sans ralentissements', [
        (0xF016, '20 00 80', lambda s: jsr(s['wide_clock'])),
    ]),
    # Smooth scrolling: the scroll latched for the next NMI after the play loop's wait (bank $0C
    # $8338, LDA $54 / STA $56).
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'Défilement lissé (RAM du jeu)', [
        ((0x0C, 0x8338), 'a5 54 85 56', lambda s: jsr(s['wide_smooth'])),
    ]),
    # Invincible, bytes only: the game's own debug flag of its damage routine ($E40C: LDA #$00 /
    # AND #$08 / BEQ, the constant made $08: every hit, touch and shot returns at once), and the
    # auto-scrolling stages' deaths pinned at the screen's edge (bank $0D $ABE2, its first byte
    # an RTS: the player stays pinned). Pits still kill, the clock still runs out.
    ('invincible', 'Invincible (pits and the clock still kill)',
     'Invincible (les trous et le chrono tuent toujours)', [
        (0xE40E, 'a9 00', 'a9 08'),
        ((0x0D, 0xABE2), 'a4 d6', '60 d6'),
    ]),
    # Level select: hold Up and press Select in play: the stage ends the way the game's debug
    # code ends it (src/wide.s wide_level).
    ('level_select', 'Level select (hold Up, press Select in play: next stage)',
     'Choix du niveau (Haut tenu, Select en jeu : stage suivant)', [
        ((0x0C, 0x9549), 'a5 eb 29 20', lambda s: jsr(s['wide_level'])),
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
    assert used <= PACK_SIZE, f'code past the zone: {used:#x}'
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
    # mode.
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
