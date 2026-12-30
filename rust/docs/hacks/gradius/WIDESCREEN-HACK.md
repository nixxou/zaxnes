# Gradius: the widescreen hack

This document describes completely the modification of *Gradius (USA)* (and its European and
Japanese builds) that Zaxnes ships as built-in hack packs. The appendices hold the new code and
the build script, which writes every hook after checking the bytes it replaces.

The background of the margins is the emulator's Gradius margin decoder
(`zax-nes/src/wide_decode/gradius.rs`, with `history.rs`). Studied from the owner's byte-identical
disassembly (`gradiuswide/disasm`, its `HANDOFF.md` and `ram.inc`, static notes checked where used).

Every option of the Options window that applies to the game is offered (section 4). What is not
here, and why, is in section 3, "Not here, for this game".

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Gradius (USA)*, CNROM, 32 KiB PRG, 32 KiB CHR-ROM, vertical mirroring |
| Source data (iNES header excluded) | CRC-32 `350D835E` |
| Pack | `gradius-widescreen.zxpk` (format 2, NTSC, CNROM) |
| Other builds | *Gradius (Europe)* `51C51C35` (`gradius-europe-widescreen.zxpk`, PAL; `gradius-europe-ntsc-widescreen.zxpk` for its ROMs whose header says NTSC); *Gradius (Japan)* `D8EFF0DF` (`gradius-japan-widescreen.zxpk`, NTSC) |
| Changes | new code in the zone fantôme (`$2000`, widescreen MMC5: the extension's registers and RAM at `$3000`-`$3FFF`, the hack's RAM at `$3200`-`$32FF` and `$3500`-`$39BF`, the second sprite page `$3300`-`$34FF`), hooks in both 16 KiB banks listed in `tools/build.py`, each checked; nothing in the game's free space, the ROM keeps its size |

## 2. The game

- The game runs in the NMI (`$8070`, skipped while `$04` says the last one has not ended: a lag
  frame); the main loop is `JMP $8067`. The state `$00` 5 is the gameplay (`$9650`), its sub-state
  `$1B`: `$8x` flying, `$81` no sends, `$82` the stage's own generator (the volcanoes), bit 4 the
  next stage (`$96CF`), bit 5 the ship's death.
- A stage scrolls right by itself (`$98EE`: `$3D` += `$80`, the camera `$3F:$3E`) across the ring
  of two nametables. The game draws each column about 144 pixels past the screen's right edge.
  The status bar is nametable rows 27-29, after a sprite 0 split (`$8BC3`).
- **The enemies**: 10 slots (21 tables at `$0100`-`$04E0` + 12 + slot, and two by slot, `$0460`
  and `$0496`, as `$A527` clears them); `$030C` is the handler (0: free; bit 7: it can be hit),
  `$036C` the x (a screen x, no high byte; the disassembly's names swap x and y), `$038C` its
  fraction, `$032C` the y, `$012C` the picture, `$018C` the attributes. Each frame `$ADAB` runs
  each slot's handler (`$ADE5`, the table at `$AE1C`); most end at `$AEDD`: half a pixel left with
  the scroll, and below 8 the enemy is removed (`$AEF8`). The ship's shots hit only the enemies of
  the slots (`$C000`, 8-bit screen distances); the enemies fire in `$BBB7` (skipped while `$5D` is
  set).
- **The sends** (`$A2C0`, called at `$9A64` in flight and `$968E` while the ship dies, every other
  frame): `$60` their state (0 off, 1 a group's start), `$61` the group (the camera's page & `$0E`,
  a list per two pages, `$A7D0`), `$6A:$6B` the list's place. An entry (`$A30A`) is taken when the
  camera reaches its column (byte 0 x 2 plus the group): a single enemy (`$A3B1`: a free slot from
  9 down, x 240, or 16 when it comes from the left), a formation (`$A3E4`: `$69` members at x 240,
  one each `$6C` + 1 frames, `$A411`), a stage 2 object (`$A466`) or a capsule carrier (`$A4A6`,
  the table `$0600`). Each entry adds one to `$5D`. A send that finds no free slot is lost.
- **The boss phases**: `$3A` set (a stage's end, `$993D`) sends the fighters of `$C686` instead,
  at x 240, every few frames, while the camera's page is below `$0E`; `$1B` = `$82` runs the
  stage's generator (`$C413`), whose objects come at fixed places of the screen (the volcanoes).
- **The sprites** (`$8B10`): 32 objects (`$0120` picture, `$0180` attributes, `$0320` y, `$0360`
  x; the enemies are objects 12-21); each is built by `$8AAC` from the picture tables `$8D9E`
  (pictures below `$80`) and `$8E9E`: a count, then y, tile, attributes, signed x offset per
  sprite.
- A touch that kills (`$C1B8` an object, `$C247` an enemy's shot, `$C28C` an option's, `$C2B5`
  the terrain) first spends the shield `$46`, else goes to `$C1D6` (the player's death).
- **The European and Japanese builds** have the same routines and RAM, their code moved by a few
  bytes (Europe: -6 to +5 by region, Japan -61 for most of it): each place found by the code around
  it, its absolute ROM operands left out (`probes/find3.py`, `probes/find2.py`), in
  `tools/build.py`'s `BUILDS`.

## 3. The hack

| Place | The game's | The hack's |
|---|---|---|
| `$80A1` (`JSR $ED02`), core | the NMI's music | `wide_nmi`: the frame's settings (the zone timeless, the second sprite page with `margin_enemies`, the margin up to 120, the objects' margin `OM` in flight, the holds started again, the overclock), then the music |
| `$9A64`, `$968E` (`JSR $A2C0`) | the sends | `wide_spawn`: the game's sends run as they are; then the send they tried matched with its record, and the shadow stepped ahead |
| `$ADB3` (`LDX #$09` / `STX $A8`) | the enemies' update | `wide_greserve`: the records first (asleep: placed; awake: run in the lent slot), then the game's two instructions |
| `$AEF1` (`LDA $036C,X` / `CMP #$08`; its `BCS` kept) | the common end's removal below 8 | `wide_gtail`: an enemy leaving the left edge made a record; over a record's run nothing removed |
| `$B253` (`LDA $036C,X` / `CMP #$04`; its `BCC` kept) | the flyers' end's removal below 4 (handlers `$B106`, `$B1EE`, `$B2B8`, `$B4E1`, `$B518`, `$B566`) | `wide_gtail2`: the same below 4 |
| `$8B8D` (`LDA $19` / `CMP #$04`) | the objects' draw's end | `wide_gdraw`: the records drawn on the second sprite page, then the game's two instructions |
| `$C6C4` (`LDA #$F0` / `STA $036C,X` / `RTS`) | the boss phase's fighter's x | `wide_gedge` (`margin_edge_spawns`): the fighter made a record at the wide edge |

- **The margins** (A1) are the decoder's: the right one from the nametables (the columns ahead),
  the left one from what the screen showed (`history.rs`: each frame the screen's tiles recorded
  by world column and nametable row, the stage `$19` the record's key). The status bar's margins
  are empty, and outside the gameplay state the nametables are shown as they are. 120 pixels: the
  right margin ends before the columns the game is still writing.
- **The components**: the pack's core is the NMI's music alone (`wide_nmi`); every hook of the
  enemies in the margins is the `margin_enemies` component's, the fighters' the
  `margin_edge_spawns` component's, each aid its own component's. With every option off the game
  runs the original's code but `wide_nmi` (the same cycles, below).
- **The margin used**, `OM`, is the host's margin (at most 120), rounded down to 8, when
  `margin_enemies` is on and the ship is flying (`$1B` = `$8x`); 0 otherwise. With `OM` = 0 every
  hook does the game's own work and nothing more, and the records are dropped.
- **The CPU time**: the zone's code runs held (`$5007` bit 6, the zone timeless): the machine
  stands still while it runs, so the hack's own work takes none of the game's frame time and the
  game keeps its own lag frames. Each site gives back the cycles of the game's code it replaces,
  less its own: `$80A1`, `$9A64`, `$968E` and `$80B0` a `JSR` for a `JSR` (the game's routine
  then run from the zone in its own time); `$ADB3`, `$8B8D` and `$96A5` a debt of 3 (5 cycles, the
  site's `JSR` 6 and the NOP after it 2); `$AEF1` and `$B253` a debt of 4 on the path that runs their
  two NOPs (12 cycles for 8), none on the other (9 for 9); `$C6C4` a charge of 10 (13, the site's
  `JMP` 3). The game's
  code the hack runs for its records (the sends on the lent slot, the handlers) runs with the hold
  kept through it (`$501F` bit 0): the original never runs it. The first hook to run after a state
  made without the pack makes the zone timeless and starts the hack's RAM again (`HOLD_IN`,
  `session_fresh`).

**The enemies in the margins** (A2, `margin_enemies`, on). A slot's x is a screen x of 8 bits, and
the game's collisions compare those x on 8 bits; so the margins' enemies are records of the hack:
16 in the extension's RAM (`REC`, each the 23 fields of a slot, a 16-bit x, its kind, the send it
stands for), never in the game's slots.
- *The right margin: the stage's list read ahead.* A shadow of the sends' state (`$49`-`$4B`,
  `$60`, `$61`, `$63`-`$67`, `$69`-`$6F`) is run `OM` pixels ahead of the game's camera by the
  game's own routine (`$A2C0`): at each step (half a pixel, the camera's pace; up to 8 a frame
  while it catches up) the game's bytes of the sends, its scratch, `$5D` and the camera are
  swapped for the shadow's, the lent slot (9, its 23 fields kept) made free, `$0600`-`$06BF` kept,
  the routine run, everything put back. An enemy it makes at x 240 becomes a record, its handler
  run up to 4 frames for its picture (the zero page kept and put back), placed where the game will
  make it: x 240 when the camera reaches the shadow's camera of that step, `OM` pixels further
  now. Enemies from the left (x 16) are not read ahead. The sends are counted on both sides (a list
  entry taken, or a formation's next member: `list_sent`), so each record knows the game's send
  it stands for; the shadow starts again from the game's state at a new stage, a jump of the camera
  (a death's restart) or when the sends stop (`$60` = 0), and pauses in the boss phases.
- *Asleep* (A3, `margin_freeze`, on): the record scrolls with the stage (its place in the stage
  less the camera), greyed (A3, `margin_freeze_tint`, on: `$3401 + 4n` bit 0), its handler not run:
  it cannot touch the ship, be hit or fire. When the game makes the enemy itself (its send counted)
  the record is dropped: the enemy then appears at x 240 as in the original. So the game's sends,
  its slots, its timing and its RAM are the original's (checked: section 5).
- *Awake* (`margin_freeze` off): the record runs its own handler in the margin; when it reaches the
  screen (x 240 or less) it takes a free game slot (its fields given) and the game's own send of
  it, when it comes, is undone (the slot freed as `$AEF8` frees it); without a free slot it waits
  at the screen's edge. A record made while the shadow catches up (its lead short of `OM`, after a
  death's restart) would in the game's time have been made (`OM` - lead) x 2 frames ago at the wide
  edge: those frames are run at once (held), its x then its x in the shadow's frame plus `OM`.
- *The left margin*: an enemy whose x falls below 8 (`$AEF1`) or, a flyer, below 4 (`$B253`) goes to
  a free record (awake), the
  game's removal then freeing its slot; it goes on by its own handler until `OM` + 16 pixels past
  the edge. The game removed it, so it stays the hack's own object (rule 33): it never takes a game
  slot again, even when its handler brings it back over the 4:3 screen; it stays a record, drawn,
  until its handler ends it or it leaves the wide view (the game's slots and sends stay the
  original's: section 5). Back over the 4:3 screen it is only drawn: the player's shots and the
  player go through it (the game had removed it). Records full: the game removes it as it does.
- *A record's run* (`wide_greserve`): its fields put in the lent slot (the slot's own kept and put
  back), its x seen as its handler expects (8 to 240: past them a handler takes itself for
  gone, `$AEF1` below 8, `$B253` below 4 or past `$F3`), the enemies' fire blocked (`$5D`); the
  player's x left as it is (the handlers aim at the true player; the player's collisions run
  later, `$C0C7`, with the game's slots only); its move (the x after less the x seen) added to its
  16-bit x; the game's scratch `$98`-`$9B` and `$AA`-`$AC` kept over it. It is dropped when its handler ends it, or
  past `OM` + 16 (left) or `OM` + 32 (right).
- *The draw* (`wide_gdraw`): each record's picture built as `$8AAC` builds it, from the ROM's
  picture tables, at its 16-bit x on the extension's second sprite page (64 sprites, their high
  bytes and grey flags at `$3400 + 4n`); a sprite out of the wide view left out; the page's rest
  hidden. The game's own sprite page is untouched.

**Spawns at the edge** (A5, `margin_edge_spawns`, on): the boss phases' fighters (`$C686`, made at
x 240) are made records at the wide view's edge (x 240 + `OM`, awake), at most three at a time
(`EDGE_MAX`), the game's slot freed; they fly in by their own handlers and take a slot at the
screen's edge. Beyond three, or with no free record, the game's x 240.

**No slowdown** (A8, `no_slowdown`, on): `wide_nmi` asks 255 scanlines of overclock. Off, none: the
hack's work takes no time (the zone timeless), so the game lags as the original (section 5).

**Smooth scrolling** (A9, `smooth_scroll`, off): the NMI's last step (`$80B0`, `JSR $8641`): the
camera held there is the next frame's, so the camera kept from the last NMI is reported
(`$37F0`), and this one kept.

**Invincible** (A7, `invincible`, off), bytes only: each killing touch (an object `$C1BF`, an
enemy's shot `$C24B`, an option's `$C290`, the terrain `$C2C1`) goes on as when the shield takes
it, the shield kept.

**Level select** (A10, `level_select`, off): the gameplay state's test of the next stage (`$96A5`):
Select while flying sets `$1B` bit 4, as the stage's end after its boss does: the next stage.

Not here, for this game:
- **The ship's attacks into the margins** (A4, `<hero>_attacks_4_3`): the ship's shots hit only the
  game's slots, by 8-bit screen distances (`$C000`: `$A0 - $036C,Y` against a width), and the
  margins' enemies are records outside those slots. Reaching them would take a second hit test of
  the shots against the records in 16 bits, the shots kept past the screen's edge (their removal
  at `$C047`), and a hit record made a game enemy to take the hit (its death, score and capsule
  being the game's code for a slot). The attacks stay in 4:3, as in the original; the margins'
  enemies cannot be hit nor touch the ship there.
- **`margin_reserve` and `margin_freeze_slotless`** (A6): the records are the reserve, out of the
  game's slots by design (a slot cannot hold a margin's x): the margins' enemies never take a game
  slot while they are in a margin, asleep or awake; a record that reaches the screen takes one only
  while the game keeps another free for its own sends (`slot_spare`). What the two options guard
  is always so; there is nothing to turn off.
- **Enemies sent from behind read ahead into the left margin**: the game places them at x 16 of
  the screen when the camera reaches their entry (`$A3CE`: they then fly in from the left); before
  that moment the place they are sent at is on the 4:3 screen, not in the left margin, and nothing
  of them exists in the stage to show earlier. They appear as in the original; once they leave the
  screen's left edge again they go on in the left margin like the others.
- **The stage's own generator** (`$1B` = `$82`, `$C413`): its objects come at fixed places of the
  screen (the volcanoes' mouths), not at its edge; nothing to push to the wide edge.

## 4. Options

| Bit | Key | Label | Default | What it does |
|---|---|---|---|---|
| 0 | `margin_enemies` | Enemies in the margins / Ennemis dans les marges | on | the margins' enemies: the list read ahead, the left margin's enemies (`$9A64`, `$968E`, `$ADB3`, `$AEF1`, `$B253`, `$8B8D`) |
| 1 | `invincible` | Invincible / Invincible | off | each killing touch goes on as when the shield takes it, the shield kept |
| 2 | `no_slowdown` | No slowdown / Sans ralentissements | on | 255 more scanlines of CPU time |
| 3 | `smooth_scroll` | Smooth scrolling (from game RAM) / Défilement lissé (RAM du jeu) | off | the camera of the last NMI reported at the NMI's last step (`$80B0`) |
| 4 | `level_select` | Level select (Select: next stage) / Sélecteur de niveau (Select : niveau suivant) | off | Select while flying: the next stage (`$96A5`) |
| 5 | `margin_freeze` | Enemies asleep in the margins / Ennemis figés dans les marges | on | the enemies read ahead sleep until the game makes them; off, they fly in the margin |
| 6 | `margin_freeze_tint` | Asleep enemies in grey / Ennemis figés en gris | on | asleep enemies drawn grey |
| 8 | `margin_edge_spawns` | Boss fighters from the wide edge / Chasseurs du boss depuis le bord large | on | the boss phases' fighters sent from the wide edge, three at a time (`$C6C4`) |

Zaxnes idles the game in its main loop (`$8067`-`$806A`, the same in the three builds).

## 5. Checks

All in Zaxnes' headless probe (`probes/zz_new.rs` of the engine) and harness, M = 120 unless said.

- **Parity, every option off** (`probes/par.ps1`, `probes/parcmp.py`: 6000 frames from power-on,
  start, fire, moves up and down, lag frames included, against the ROM without the pack): the RAM
  (stack included) equal byte for byte at frames 1000 to 6000, at a margin of 0 and of 120.
- **Margin 0, the enemies' options on** (`margin_enemies`, freeze, tint, edge, smooth; no
  `no_slowdown`): the RAM equal but for 3 to 6 bytes of the stack below its pointer (`$01ED`-`$01F6`:
  the hooks' own pushes and where a lag frame's nested NMI found the CPU; never read), the lag
  frames the same.
- **M = 120, the default options without `no_slowdown`**: the RAM equal but for 7 to 12 bytes of the
  stack below its pointer (all in `$01C0`-`$01FF`), at frames 1000 to 6000: the game's sends,
  slots, lag frames and state the original's with the margins' enemies asleep and those of the left
  margin running. These runs are without `invincible`: with it the player lives on and the run
  differs from the original's from the first death.
- **Sends at M = 120 against M = 0, the same options** (`invincible` on, freeze on: hex `63`, 9000
  frames, the same inputs): the sends the game loses to full slots the same frames in both runs
  (21, at cameras `$01A2` to `$0A40`, the original's own), and the RAM equal but for the stack and
  the scratch byte `$9A` (403 frames from 6149, overwritten by the game before it reads it).
- **Freeze off** (`margin_freeze` off): the game differs from the original by design (awake enemies
  in the margins take slots at the edge and their sends are undone); over 9000 frames no more sends
  lost to full slots than the original's.
- **The records**: the formations read ahead shown in the right margin at their spawn places
  (members a few pixels apart: the game sends them at the same x one after the other), greyed
  (the flags at `$3401 + 4n` read 1), dropped as the game makes them at x 240; enemies that draw
  only from their second frame (the handler `$88`) given their picture. Awake (`margin_freeze`
  off): the formations fly in the margin, spaced as the original's, and take slots at the edge.
  The left margin: the turrets and flyers leaving the screen go on there (stage 1 from the owner's
  movie start, 3000 frames, defaults and invincible: left margin records on 943 of 1500 samples,
  the first at frame 518 with the flyers' section).
- **Edge spawns**: the stage 1 end forced (the camera at `$0DE0`, `$39` = 1, invincible): the boss
  phase of stage 2's start sends its flying heads from the wide edge, two or three at once, which
  fly into the screen (their handler's own move, 2 pixels a frame).
- **No hang, no lost send**: the owner's movie played to its end with the default options and with
  his own (`margin_freeze` off).
- **Other builds**: Europe and Japan, each hooked and checked place found, the packs built, stage 1
  played 1300 frames from power-on with the margins' enemies at M = 120: records in the right margin,
  enemies in the left one.

Not checked: a full playthrough of every stage with each option; the European and Japanese builds
beyond stage 1; the parity runs of the European and Japanese builds. Known: with `margin_freeze`
off, a state saved with the pack and loaded without it keeps the enemies that took a slot early,
and the game then sends them again (the hack's record of those sends is not in the state).

### A. `src/wide.s`

```asm
; Gradius (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates, the extension's RAM and the ROM's own tables). Its
; registers and RAM are at $3000-$3FFF. Talks to the Zaxnes widescreen extension
; (rust/docs/WIDESCREEN-EXTENSION.md).
;
; A stage scrolls right by itself ($98EE, half a pixel a frame) across the ring of two
; nametables; the game draws each column some 144 pixels past the screen's right edge. The
; margin decoder (wide_decode/gradius.rs) draws the right margin from the nametables and the left
; one from what the screen showed; the margin asked for is 120 pixels, which the columns ahead
; always cover.
;
; The enemies in the margins (margin_enemies, a component of its own): the game's 10 slots hold
; a screen x of 8 bits and no more, and the game's collisions compare those x on 8 bits; so the
; margins' enemies are records of the hack (16, out of the game's slots), each with a 16-bit x:
;   - the right margin: the stage's list read ahead. A shadow of the list's state (its pointer,
;     its formation, its counters) is run M pixels ahead of the game's camera, by the game's own
;     send routine ($A2C0) on a lent slot; each enemy it makes is a record placed where the
;     game will make it (x 240 when the camera reaches it), M pixels ahead. Asleep
;     (margin_freeze, on) it scrolls with the stage, greyed (margin_freeze_tint), and is dropped
;     when the game makes the enemy itself at x 240: the game's sends, its slots and its timing
;     are the original's. Awake (margin_freeze off) it runs its own handler in the margin and
;     takes a game slot when it reaches the screen (the game's own send of it then undone);
;   - the left margin: an enemy leaving the screen's left edge goes on there as a record, run by
;     its own handler, until M + 16 pixels out, given back to a free slot if it comes back;
;   - the boss phases' generator ($C686, the fighters at x 240) sends at the margin's edge
;     (margin_edge_spawns), its fighters records until they reach the screen.
; Records are drawn on the extension's second sprite page with their high bytes.
;
; The CPU time: the zone's code runs held ($5007 bit 6, the zone timeless): the machine stands
; still while the CPU runs it, so the hack's own work takes none of the game's frame time. Each
; hook site gives back the cycles of the game's code it replaces, less its own (a charge, $501E,
; or a debt, $5020). The game's code the hack runs for its records (the send routine on the lent
; slot, the handlers) runs with the hold kept through it ($501F bit 0): the original never runs
; it. No overclock is asked for with no_slowdown off.

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: margin the host offers on each side
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_LEFT       = EXT + $004    ; W: background extents
WIDE_RIGHT      = EXT + $005
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_LAYOUT     = EXT + $007    ; bit 2: second sprite page; bit 6: the zone timeless
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
WIDE_OPTIONS_HI = EXT + $01D    ; R: the options' bits 8-15
WIDE_CHARGE     = EXT + $01E    ; W: in the hold, the machine runs that many CPU cycles now
WIDE_HOLD       = EXT + $01F    ; W: bit 0, the hold kept through the game's code until cleared
WIDE_DEBT       = EXT + $020    ; W: cycles the machine stays held once the zone is left
PAGE2           = EXT + $300    ; the second sprite page (64 sprites, OAM format)
PAGE2_HI        = EXT + $400    ; its sprites' high bytes at +4n, flags at +4n+1 (bit 0: grey)
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling
TIMELESS        = $40
LAYOUT          = $04 | TIMELESS ; the second sprite page, the zone timeless

MAX_MARGIN      = 120           ; the columns ahead: 144 pixels past the screen's edge

OPT_ENEMIES     = $01           ; bit 0: margin_enemies
OPT_NO_SLOWDOWN = $04           ; bit 2: no_slowdown
OPT_FREEZE      = $20           ; bit 5: margin_freeze
OPT_TINT        = $40           ; bit 6: margin_freeze_tint
OPT_EDGE        = $01           ; bit 8 (second byte): margin_edge_spawns

; The game (the disassembly's x and y names are swapped: the draw puts $0320 + n in the sprites'
; y and $0360 + n in their x).
STATE           = $030C         ; an enemy's handler (0: free)
ENEMY_X         = $036C
PLAYER_X        = $0360
FIRE_BLOCK      = $5D           ; nonzero: no enemy fire (each send adds one)
SLOT            = $A8           ; the enemy the handlers run for
CAMERA_FRAC     = $3D           ; the camera's fraction (256ths), $3E:$3F the camera
CAMERA          = $3E
STAGE           = $19
SPAWN_HOLD      = $3A           ; nonzero: the boss phase, the sends go to $C413
SUBSTATE        = $1B           ; the gameplay's: $8x flying, $81 no sends, $82 the stage's generator
PRESSED         = $05           ; the buttons pressed this frame ($20 Select)
LIST_STATE      = $60           ; the sends' state (0 off), $61 the group, $6A:$6B the list

; The game's routines and tables the code goes to (the USA's; the other builds' by -D, tools/build.py).
.ifndef SPAWN
SPAWN           = $A2C0         ; the sends from the stage's list
ENEMY_UPDATE    = $ADE5         ; one enemy's handler
MUSIC           = $ED02
NMI_END         = $8641
PICS_LO         = $8D9E         ; the builder's pictures: pointers, below $80
PICS_HI         = $8E9E         ; ... $80 and up
.endif

; The hack's RAM ($3200 up; $3300-$34FF is the second sprite page).
WV_M            = EXT + $200    ; the margin in use
WV_OM           = EXT + $201    ; the objects' margin of this frame (0: none)
WV_HOLDN        = EXT + $202    ; the holds through the game's code taken
WV_T0           = EXT + $203    ; scratch
WV_T1           = EXT + $204
WV_LENDING      = EXT + $205    ; nonzero over a record's run
WV_ENTRY        = EXT + $206    ; the record run or drawn
WV_VIEW         = EXT + $207    ; the x its run sees
WV_PX           = EXT + $208    ; the player's x kept over a run
WV_FIRE         = EXT + $209    ; $5D kept over it
WV_XLO          = EXT + $20A    ; a record's x (16 bits)
WV_XHI          = EXT + $20B
WV_GSEQ         = EXT + $20C    ; the game's sends counted (attempts, made or not)
WV_SSEQ         = EXT + $20D    ; the shadow's
WV_SVALID       = EXT + $20E    ; the shadow follows the game
WV_SSTAGE       = EXT + $20F    ; its stage
WV_SC           = EXT + $210    ; the shadow's camera: fraction, low, high
WV_LCAM         = EXT + $213    ; the game's camera at the last step (2)
WV_ITER         = EXT + $215
WV_B60          = EXT + $216    ; the list's state before a send: $60, $61, $6A, $6B, $69
WV_B61          = EXT + $217
WV_B6A          = EXT + $218
WV_B6B          = EXT + $219
WV_B69          = EXT + $21A
WV_FREE0        = EXT + $21B    ; the free slots before the game's send (bit per slot 0-7, 8-9)
WV_FREE1        = EXT + $21C
WV_MADE         = EXT + $21D    ; the slot the game's send made ($FF none)
WV_NCANCEL      = EXT + $21E
WV_P2N          = EXT + $21F    ; the second page's sprites placed (x 4)
WV_P2OLD        = EXT + $220    ; ... the last build
WV_FLAGS        = EXT + $221    ; the drawn record's sprite flags
WV_SPN          = EXT + $222    ; the sprites left of its picture
WV_ATTR         = EXT + $223
WV_Y            = EXT + $224
WV_DX           = EXT + $225
WV_EDGES        = EXT + $226    ; the edge records alive
WV_SAVEA        = EXT + $227    ; registers kept over a hook
WV_SAVEX        = EXT + $228
WV_SAVEY        = EXT + $229
WV_SAVEP        = EXT + $22A
WV_SPAN         = EXT + $22B    ; M + 16, M + 32: a record further out is dropped
WV_SPANR        = EXT + $22C
WV_SS           = EXT + $230    ; scratch kept over the shadow: $98-$9B, $A8, $A9, $AA, $5D (8)
WV_GC           = EXT + $238    ; the game's camera kept over the shadow (3)
WV_ITER2        = EXT + $23B
WV_LS           = EXT + $240    ; scratch kept over a record's run: $98-$9B (4), then $AA-$AC (3)
WV_SMX          = EXT + $2F0    ; the smooth scrolling's camera of the last NMI (3) and its flag
WV_SMH          = EXT + $2F1
WV_SMF          = EXT + $2F2
WV_SMOK         = EXT + $2F3

; The records: field f of record e at REC + 16 f + e (the game's 23 fields of a slot).
RN              = 16
REC             = EXT + $500
R_USED          = EXT + $670    ; 0 free, 1 asleep, 2 awake
R_HI            = EXT + $680    ; the x's high byte (x low in field 8)
R_SEQ           = EXT + $690    ; the send it stands for (0: none)
R_ANL           = EXT + $6A0    ; an asleep record's place in the stage (16 bits)
R_ANH           = EXT + $6B0
R_EDGE          = EXT + $6C0    ; where it came from: 0 the list read ahead, R_FROM_EDGE, R_FROM_LEFT
R_FROM_EDGE     = 1             ; an edge spawn (counted in WV_EDGES)
R_FROM_LEFT     = 2             ; an enemy the game removed at the screen's left edge
SAVE9           = EXT + $6D0    ; the lent slot's own fields over a run (23)
SH              = EXT + $6F0    ; the shadow's list state (17, as SPAWN_VARS)
CANCEL          = EXT + $710    ; the sends to undo: their records took a slot before (16)
WV_ZP           = EXT + $800    ; the zero page kept over a shadow record's first frame (256)
WV_T600         = EXT + $900    ; $0600-$06BF kept over the shadow's send (192)
LENT            = 9             ; the slot a record runs in (the sends try it first)
R_ASLEEP        = 1
R_AWAKE         = 2
EDGE_MAX        = 3             ; edge spawns at a time
SEEN_RIGHT      = $F0           ; a right margin record's x, as its handler sees it
SEEN_LEFT       = $08           ; a left margin record's (the handlers' removals: below 8)

; The machine runs n cycles now (the game's code a hook stands in for took that many more).
.macro CHARGE n
    PHP
    PHA
    LDA      #n
    STA      WIDE_CHARGE
    PLA
    PLP
.endmacro
; The machine stays held n cycles once the zone is left (the site took that many more).
.macro DEBT n
    PHP
    PHA
    LDA      #n
    STA      WIDE_DEBT
    PLA
    PLP
.endmacro
; A hook that may be the first of the zone's code to run (a state made without the pack): the
; zone made timeless if it is not yet, the 24 cycles this ran before (PHP 3, PHA 3, LDA 4, AND 2,
; BNE 2, LDA 4, ORA 2, STA 4) given back as a debt, the hack's RAM started again
; (session_fresh); once timeless it costs nothing.
.macro HOLD_IN
    .local held
    PHP
    PHA
    LDA      WIDE_LAYOUT
    AND      #TIMELESS
    BNE      held
    LDA      WIDE_LAYOUT
    ORA      #TIMELESS
    STA      WIDE_LAYOUT
    LDA      #24
    STA      WIDE_DEBT
    JSR      session_fresh
held:
    PLA
    PLP
.endmacro

; A slot's 23 fields (the 21 tables at $0100 + 12 + slot that $A527 clears, and the two by slot).
.macro FIELDS m
    m $010C, 0
    m $012C, 1                      ; the picture
    m $014C, 2
    m $016C, 3
    m $018C, 4                      ; the attributes
    m $030C, 5                      ; the handler (0: free)
    m $032C, 6                      ; y
    m $034C, 7
    m $036C, 8                      ; x
    m $038C, 9                      ; x's fraction
    m $03AC, 10
    m $03BC, 11
    m $03EC, 12
    m $040C, 13
    m $042C, 14
    m $044C, 15
    m $046C, 16
    m $048C, 17
    m $04AC, 18
    m $04CC, 19
    m $04EC, 20
    m $0460, 21
    m $0496, 22
.endmacro
F_PICTURE       = 1
F_ATTR          = 4
F_STATE         = 5
F_Y             = 6
F_X             = 8

.macro F_TAKE addr, fld         ; slot X -> record Y
    LDA      addr,x
    STA      REC + RN * fld,y
.endmacro
.macro F_GIVE addr, fld         ; record Y -> slot X
    LDA      REC + RN * fld,y
    STA      addr,x
.endmacro
.macro F_SAVE addr, fld         ; the lent slot's own kept
    LDA      addr + LENT
    STA      SAVE9 + fld
.endmacro
.macro F_REST addr, fld         ; the lent slot's own put back
    LDA      SAVE9 + fld
    STA      addr + LENT
.endmacro
.macro F_PUT addr, fld          ; record Y into the lent slot
    LDA      REC + RN * fld,y
    STA      addr + LENT
.endmacro
.macro F_KEEP addr, fld         ; the lent slot into record Y
    LDA      addr + LENT
    STA      REC + RN * fld,y
.endmacro

; The shadow's list state: the game's own bytes of the sends, swapped with the shadow's.
.macro SPAWN_VARS m
    m $49, 0
    m $4A, 1
    m $4B, 2
    m $60, 3
    m $61, 4
    m $63, 5
    m $64, 6
    m $65, 7
    m $66, 8
    m $67, 9
    m $69, 10
    m $6A, 11
    m $6B, 12
    m $6C, 13
    m $6D, 14
    m $6E, 15
    m $6F, 16
.endmacro
.macro V_SWAP addr, i
    LDA      addr
    LDX      SH + i
    STA      SH + i
    STX      addr
.endmacro
.macro V_COPY addr, i
    LDA      addr
    STA      SH + i
.endmacro
.macro SCRATCH m
    m $98, 0
    m $99, 1
    m $9A, 2
    m $9B, 3
    m $A8, 4
    m $A9, 5
    m $AA, 6
    m $5D, 7
.endmacro
.macro S_KEEP addr, i
    LDA      addr
    STA      WV_SS + i
.endmacro
.macro S_BACK addr, i
    LDA      WV_SS + i
    STA      addr
.endmacro

.segment "CODE"
.org $2000

; ---------------------------------------------------------------------------------------------
; The frame's settings (the core: the NMI's music, $80A1, in place of JSR $ED02, the same
; cycles): the zone timeless and the second page, the margin asked for, the objects' margin of
; the frame (margin_enemies, a margin, in flight: $1B = $8x), the holds started again, the
; overclock (255 with no_slowdown, else none), then the music.
wide_nmi:
    HOLD_IN
    LDA      WIDE_OPTIONS           ; the second page only with the margins' enemies
    AND      #OPT_ENEMIES
    BEQ      :+
    LDA      #$04
:   ORA      #TIMELESS
    STA      WIDE_LAYOUT
    LDA      WIDE_HOST
    CMP      #MAX_MARGIN
    BCC      :+
    LDA      #MAX_MARGIN
:   AND      #$F8
    STA      WIDE_REQ
    STA      WV_M
    LDA      #$FF
    STA      WIDE_LEFT
    STA      WIDE_RIGHT
    LDA      #$00
    STA      WV_HOLDN
    STA      WIDE_HOLD
    LDX      WV_M
    BEQ      @none
    LDA      SUBSTATE
    AND      #$F0
    CMP      #$80
    BNE      @none
    LDA      WIDE_OPTIONS
    AND      #OPT_ENEMIES
    BEQ      @none
    TXA
    BNE      @om
@none:
    LDA      #$00
@om:
    STA      WV_OM
    BNE      :+
    JSR      records_clear          ; no objects' margin: no records, the shadow stopped
:   LDA      WV_OM
    CLC
    ADC      #$10
    STA      WV_SPAN
    ADC      #$10
    STA      WV_SPANR
    LDA      WIDE_OPTIONS
    AND      #OPT_NO_SLOWDOWN
    BEQ      :+
    LDA      #$FF
:   STA      WIDE_OVERCLOCK
    JMP      MUSIC

; A new session (the zone just made timeless: a state made without the pack, or another
; session's hack RAM): no records, the shadow started again, no holds. Keeps X and Y.
session_fresh:
    LDA      #$00
    STA      WV_HOLDN
    STA      WIDE_HOLD
    STA      WV_P2OLD
    STA      WV_SMOK
records_clear:
    LDA      #$00
    STA      WV_SVALID
    STA      WV_NCANCEL
    STA      WV_EDGES
    STA      WV_LENDING
    TXA
    PHA
    LDX      #RN - 1
    LDA      #$00
:   STA      R_USED,X
    DEX
    BPL      :-
    PLA
    TAX
    RTS

; The hold kept through the game's code (nested: the first takes it, the last drops it). Keeps
; A, X, Y and the flags.
hold_on:
    PHP
    PHA
    LDA      WV_HOLDN
    BNE      :+
    LDA      #$01
    STA      WIDE_HOLD
:   INC      WV_HOLDN
    PLA
    PLP
    RTS
hold_off:
    PHP
    PHA
    LDA      WV_HOLDN
    BEQ      :++
    DEC      WV_HOLDN
    BNE      :+
    LDA      #$00
    STA      WIDE_HOLD
:
:   PLA
    PLP
    RTS

; ---------------------------------------------------------------------------------------------
; The records' fields.
rec_take:                           ; slot X -> record Y
    FIELDS   F_TAKE
    RTS
rec_give:                           ; record Y -> slot X
    FIELDS   F_GIVE
    RTS
lent_save:
    FIELDS   F_SAVE
    RTS
lent_restore:
    FIELDS   F_REST
    RTS
lent_put:                           ; record Y into the lent slot
    FIELDS   F_PUT
    RTS
lent_keep:                          ; the lent slot into record Y
    FIELDS   F_KEEP
    RTS

; A free record in Y (carry set), or none (carry clear).
rec_free:
    LDY      #RN - 1
:   LDA      R_USED,Y
    BEQ      :+
    DEY
    BPL      :-
    CLC
    RTS
:   SEC
    RTS

; A free game slot in X (carry set), or none (carry clear).
slot_free:
    LDX      #LENT
:   LDA      STATE,X
    BEQ      :+
    DEX
    BPL      :-
    CLC
    RTS
:   SEC
    RTS

; A free game slot in X with another free besides (carry set), or not (carry clear): a record
; takes a slot only when the game keeps one for its own sends.
slot_spare:
    JSR      slot_free
    BCC      :+++
    STX      WV_T1
    DEX
    BMI      :++
:   LDA      STATE,X
    BEQ      :+++
    DEX
    BPL      :-
:   LDX      WV_T1
    CLC
:   RTS
:   LDX      WV_T1
    SEC
    RTS

; The game's removal of slot X ($AEF8): its handler and the first fields cleared.
slot_clear:
    LDA      #$00
    STA      STATE,X
    STA      $010C,X
    STA      $012C,X
    STA      $014C,X
    STA      $016C,X
    RTS

; Record Y dropped (an edge record counted out).
rec_drop:
    LDA      R_EDGE,Y
    CMP      #R_FROM_EDGE
    BNE      :+
    DEC      WV_EDGES
:   LDA      #$00
    STA      R_USED,Y
    STA      R_EDGE,Y
    STA      R_SEQ,Y
    RTS

; ---------------------------------------------------------------------------------------------
; The sends ($9A64 in flight and $968E while the ship dies, in place of JSR $A2C0, the same
; cycles): the game's sends, run as they are (its time); then, with an objects' margin, the
; send it made (if any) matched with the record that stood for it, and the shadow stepped ahead.
wide_spawn:
    HOLD_IN
    LDA      WV_OM
    BNE      :+
    JMP      SPAWN                  ; the game's (its RTS returns to the site)
:   JSR      list_before
    JSR      free_mask
    STA      WV_FREE0
    STX      WV_FREE1
    JSR      SPAWN
    PHP
    STA      WV_SAVEA
    STX      WV_SAVEX
    STY      WV_SAVEY
    PLA
    STA      WV_SAVEP
    JSR      game_sent
    JSR      shadow_step
    LDA      WV_SAVEP
    PHA
    LDA      WV_SAVEA
    LDX      WV_SAVEX
    LDY      WV_SAVEY
    PLP
    RTS

; The list's state before a send.
list_before:
    LDA      $60
    STA      WV_B60
    LDA      $61
    STA      WV_B61
    LDA      $6A
    STA      WV_B6A
    LDA      $6B
    STA      WV_B6B
    LDA      $69
    STA      WV_B69
    RTS

; Carry set: the send just run tried to make an enemy (a list entry taken: its pointer moved in
; the same group; or a formation's next member: $69 one less, from above 0). A group's reload
; ($60 or $61 changed) or a formation's wait makes none.
list_sent:
    LDA      $60
    CMP      WV_B60
    BNE      @no
    LDA      $61
    CMP      WV_B61
    BNE      @no
    LDA      $6A
    CMP      WV_B6A
    BNE      @yes
    LDA      $6B
    CMP      WV_B6B
    BNE      @yes
    LDA      WV_B69
    BEQ      @no
    BMI      @no
    SEC
    SBC      #$01
    CMP      $69
    BNE      @no
@yes:
    SEC
    RTS
@no:
    CLC
    RTS

; The free slots (STATE 0): slots 0-7 in A, 8-9 in X.
free_mask:
    LDA      #$00
    STA      WV_T0
    STA      WV_T1
    LDX      #LENT
:   LDA      STATE,X
    CMP      #$01                   ; carry set: taken
    ROL      WV_T0                  ; slot 9 first: it ends at bit 9 (WV_T1 bit 1), slot 0 at bit 0
    ROL      WV_T1
    DEX
    BPL      :-
    LDA      WV_T1
    EOR      #$FF
    AND      #$03
    TAX
    LDA      WV_T0
    EOR      #$FF
    RTS

; The game's send just run: when it tried one, the sends counted, its slot found (WV_MADE), and
; the records standing for it (or before it) settled: an asleep one dropped (the game makes it);
; an awake one in the margin stays (untagged) and the game's own enemy undone; a send whose record
; took a slot earlier undone.
game_sent:
    JSR      list_sent
    BCS      :+
    RTS
:   INC      WV_GSEQ
    BNE      :+
    INC      WV_GSEQ                ; (0 is no send)
:   JSR      free_mask
    EOR      #$FF
    AND      WV_FREE0
    STA      WV_T0                  ; slots 0-7 free before, taken now
    TXA
    EOR      #$FF
    AND      WV_FREE1
    STA      WV_T1                  ; slots 8-9
    JSR      made_slot
    ; The records.
    LDY      #RN - 1
@rec:
    LDA      R_USED,Y
    BEQ      @next
    LDA      R_SEQ,Y
    BEQ      @next
    SEC
    SBC      WV_GSEQ
    BEQ      @this
    BPL      @next                  ; still ahead
    LDA      R_USED,Y               ; missed: an older send
    CMP      #R_AWAKE
    BEQ      @untag
    JSR      rec_drop
    JMP      @next
@this:
    LDA      R_USED,Y
    CMP      #R_AWAKE
    BEQ      @awake
    JSR      rec_drop               ; the game makes it now, at x 240
    JMP      @next
@awake:
    JSR      undo_made
@untag:
    LDA      #$00
    STA      R_SEQ,Y
@next:
    DEY
    BPL      @rec
    ; The sends whose record took a slot before.
    LDX      WV_NCANCEL
    BEQ      @done
    DEX
@can:
    LDA      CANCEL,X
    SEC
    SBC      WV_GSEQ
    BEQ      @undo
    BPL      @keep
    BMI      @gone
@undo:
    JSR      undo_made
@gone:
    LDY      WV_NCANCEL             ; the last one in its place
    DEY
    STY      WV_NCANCEL
    LDA      CANCEL,Y
    STA      CANCEL,X
@keep:
    DEX
    BPL      @can
@done:
    RTS

; The slot the game's send made (WV_T0/WV_T1: taken since), in WV_MADE ($FF none).
made_slot:
    LDA      #$FF
    STA      WV_MADE
    LDX      #$00
    LDA      WV_T0
:   LSR      A
    BCS      @found
    INX
    CPX      #$08
    BNE      :-
    LDA      WV_T1
    LSR      A
    BCS      @found
    INX
    LSR      A
    BCS      @found
    RTS
@found:
    STX      WV_MADE
    RTS

; The game's enemy just made undone (its record stands for it): the slot freed as the game
; frees it. Keeps X and Y.
undo_made:
    TXA
    PHA
    LDX      WV_MADE
    BMI      :+
    JSR      slot_clear
    LDA      #$FF
    STA      WV_MADE
:   PLA
    TAX
    RTS

; ---------------------------------------------------------------------------------------------
; The shadow: the list's state run M pixels ahead of the game's camera. Each step (half a pixel,
; up to 8 a frame while it catches up) runs the game's send routine with the shadow's state and
; camera, the game's own bytes kept, on the lent slot made free; an enemy made at x 240 becomes a
; record M pixels further right (lead) than the game will make it.
shadow_step:
    LDA      SPAWN_HOLD
    BNE      @pause                 ; the boss phase: the generator's
    LDA      SUBSTATE
    CMP      #$81
    BEQ      @pause
    CMP      #$82
    BEQ      @pause
    LDA      LIST_STATE
    BNE      :+
    STA      WV_SVALID              ; no sends: the shadow stopped
@pause:
    RTS
:   LDA      WV_SVALID
    BEQ      @resync
    LDA      STAGE
    CMP      WV_SSTAGE
    BNE      @resync
    LDA      CAMERA                 ; the camera moved 0 to 4 pixels since the last step
    SEC
    SBC      WV_LCAM
    TAX
    LDA      CAMERA + 1
    SBC      WV_LCAM + 1
    BNE      @resync
    CPX      #$05
    BCC      @go
@resync:
    JSR      shadow_start
@go:
    LDA      CAMERA
    STA      WV_LCAM
    LDA      CAMERA + 1
    STA      WV_LCAM + 1
    LDA      #$08
    STA      WV_ITER
@step:
    ; The shadow's camera against the game's plus OM (24 bits, the fraction last).
    LDA      CAMERA
    CLC
    ADC      WV_OM
    STA      WV_T0
    LDA      CAMERA + 1
    ADC      #$00
    STA      WV_T1
    LDA      WV_SC + 2
    CMP      WV_T1
    BCC      @behind
    BNE      @ahead
    LDA      WV_SC + 1
    CMP      WV_T0
    BCC      @behind
    BNE      @ahead
    LDA      WV_SC
    CMP      CAMERA_FRAC
    BCS      @ahead
@behind:
    LDA      WV_SC
    CLC
    ADC      #$80
    STA      WV_SC
    BCC      :+
    INC      WV_SC + 1
    BNE      :+
    INC      WV_SC + 2
:   JSR      shadow_once
    DEC      WV_ITER
    BNE      @step
@ahead:
    RTS

; The shadow started from the game's list state and camera; the records standing for sends
; dropped (or untagged, when awake).
shadow_start:
    SPAWN_VARS V_COPY
    LDA      CAMERA_FRAC
    STA      WV_SC
    LDA      CAMERA
    STA      WV_SC + 1
    LDA      CAMERA + 1
    STA      WV_SC + 2
    LDA      STAGE
    STA      WV_SSTAGE
    LDA      WV_GSEQ
    STA      WV_SSEQ
    LDA      #$01
    STA      WV_SVALID
    LDA      #$00
    STA      WV_NCANCEL
    LDY      #RN - 1
@rec:
    LDA      R_USED,Y
    BEQ      @next
    LDA      R_SEQ,Y
    BEQ      @next
    LDA      R_USED,Y
    CMP      #R_AWAKE
    BEQ      :+
    JSR      rec_drop
    JMP      @next
:   LDA      #$00
    STA      R_SEQ,Y
@next:
    DEY
    BPL      @rec
    RTS

; One step of the shadow, held: the game's list state, scratch, $5D and camera swapped for the
; shadow's, the lent slot made free, $0600-$06BF kept (the capsules' table, which a send may
; write), the send run, its enemy (if any) made a record; everything put back.
shadow_once:
    JSR      hold_on
    SPAWN_VARS V_SWAP
    SCRATCH  S_KEEP
    LDA      CAMERA_FRAC
    STA      WV_GC
    LDA      CAMERA
    STA      WV_GC + 1
    LDA      CAMERA + 1
    STA      WV_GC + 2
    LDA      WV_SC
    STA      CAMERA_FRAC
    LDA      WV_SC + 1
    STA      CAMERA
    LDA      WV_SC + 2
    STA      CAMERA + 1
    JSR      lent_save
    LDA      #$00
    STA      STATE + LENT
    LDX      #$BF
:   LDA      $0600,X
    STA      WV_T600,X
    DEX
    CPX      #$FF
    BNE      :-
    JSR      list_before
    JSR      SPAWN
    JSR      list_sent
    BCC      @put
    INC      WV_SSEQ
    BNE      :+
    INC      WV_SSEQ
:   LDA      STATE + LENT
    BEQ      @put
    LDA      ENEMY_X + LENT
    CMP      #$F0
    BNE      @put                   ; (from the left, x 16: not ahead)
    JSR      shadow_record
@put:
    LDX      #$BF
:   LDA      WV_T600,X
    STA      $0600,X
    DEX
    CPX      #$FF
    BNE      :-
    JSR      lent_restore
    LDA      WV_GC
    STA      CAMERA_FRAC
    LDA      WV_GC + 1
    STA      CAMERA
    LDA      WV_GC + 2
    STA      CAMERA + 1
    SCRATCH  S_BACK
    SPAWN_VARS V_SWAP
    JSR      hold_off
    RTS

; The shadow's enemy (in the lent slot, at x 240 of the shadow's camera) made a record: its first
; frame run by its handler for its picture (the zero page kept and put back), its fields kept, its
; place in the stage (asleep) or its x (awake) M pixels ahead of the game's camera.
shadow_record:
    JSR      rec_free
    BCS      :+
    RTS
:   STY      WV_ENTRY
    LDA      WV_SC + 1              ; the lead: the shadow's camera less the game's (under 256)
    SEC
    SBC      WV_GC + 1
    STA      WV_T0
    LDX      #$00
:   LDA      $00,X
    STA      WV_ZP,X
    INX
    BNE      :-
    LDA      #$01                   ; nothing removed by the handlers' ends: the runs decide
    STA      WV_LENDING
    LDA      #$04                   ; up to 4 frames: some handlers draw from their second
    STA      WV_ITER2
:   JSR      shadow_run
    LDA      STATE + LENT
    BEQ      :+
    LDA      $012C + LENT
    BNE      :+
    DEC      WV_ITER2
    BNE      :-
:   LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BNE      @ran
    ; Awake, made while the shadow caught up (its lead short of M: after a jump of the camera):
    ; in the game's time it would have been made (M - lead) x 2 frames ago, at the wide edge,
    ; and run since: those frames run now.
    LDA      WV_OM
    SEC
    SBC      WV_T0
    BEQ      @ran
    BCC      @ran
    ASL      A
    STA      WV_ITER2
:   LDA      STATE + LENT
    BEQ      @ran
    JSR      shadow_run
    DEC      WV_ITER2
    BNE      :-
@ran:
    LDA      #$00
    STA      WV_LENDING
    LDX      #$00
:   LDA      WV_ZP,X
    STA      $00,X
    INX
    BNE      :-
    LDY      WV_ENTRY
    LDA      STATE + LENT
    BEQ      @none                  ; its handler ended it
    JSR      lent_keep
    LDA      WV_SSEQ
    STA      R_SEQ,Y
    LDA      #$00
    STA      R_EDGE,Y
    ; Its place in the stage: x 240 plus the shadow's camera.
    LDA      #$F0
    CLC
    ADC      WV_SC + 1
    STA      R_ANL,Y
    LDA      #$00
    ADC      WV_SC + 2
    STA      R_ANH,Y
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BEQ      :+
    LDA      #R_ASLEEP              ; asleep: placed from its place in the stage
    STA      R_USED,Y
    RTS
    ; Awake: its x now, its x in the shadow's frame plus M (the lead, plus the frames run to
    ; catch up: half a pixel each).
:   LDA      REC + RN * F_X,Y
    CLC
    ADC      WV_OM
    STA      REC + RN * F_X,Y
    LDA      #$00
    ADC      #$00
    STA      R_HI,Y
    LDA      #R_AWAKE
    STA      R_USED,Y
@none:
    RTS

; One frame of the lent slot's enemy (the shadow's record), its fire blocked.
shadow_run:
    LDA      #LENT
    STA      SLOT
    LDA      #$01
    STA      FIRE_BLOCK
    LDX      #LENT
    JMP      ENEMY_UPDATE
; ---------------------------------------------------------------------------------------------
; The common end's removal ($AEF1, in place of LDA $036C,X / CMP #$08 / BCS; the hook a JSR, the
; game's BCS to the end, then two NOPs: 6 + 2 + 4 = 12 cycles on the removal's path for the
; original's 8 (a debt of 4), 6 + 3 for 9 on the other). No objects' margin: the game's. Else an
; enemy below 8 goes to a free record (awake, its x on the screen's page) and the game's removal
; then frees its slot; over a record's run nothing is removed (the run decides); no free record:
; the game's removal.
wide_gtail:
    HOLD_IN
    LDA      ENEMY_X,X
    CMP      #$08
    BCS      @rts                   ; kept: the BCS taken, the site's 9 cycles the original's
    JSR      tail_take
    BCS      @rts
    DEBT     4
    LDA      ENEMY_X,X
    CMP      #$08                   ; carry clear, the game's flags
@rts:
    RTS

; The flyers' end's removal ($B253, in place of LDA $036C,X / CMP #$04 / BCC: x below 4, past
; $F3 or out of the playfield's height, JMP $AEF8; the hook a JSR, the game's BCC, two NOPs: 9 for
; 9 on the removal's path, 12 for 8 on the other, a debt of 4). The same as wide_gtail below 4.
wide_gtail2:
    HOLD_IN
    LDA      ENEMY_X,X
    CMP      #$04
    BCC      :+
    DEBT     4                      ; on: the BCC not taken, its NOPs run
    RTS
:   JSR      tail_take
    BCC      :+
    DEBT     4                      ; kept over a record's run: on, A its x
    LDA      ENEMY_X,X
    SEC
    RTS
:   LDA      ENEMY_X,X
    CMP      #$04                   ; carry clear: removed
    RTS

; The enemy X leaving the screen's left edge: carry set when kept (over a record's run), else
; carry clear (removed by the game), made a record first when there is an objects' margin and a
; free record. Keeps X and Y.
tail_take:
    LDA      WV_LENDING
    BNE      @kept
    LDA      WV_OM
    BEQ      @removed
    STY      WV_SAVEY
    JSR      rec_free
    BCC      @full
    JSR      rec_take
    LDA      #R_AWAKE
    STA      R_USED,Y
    LDA      #R_FROM_LEFT
    STA      R_EDGE,Y
    LDA      #$00
    STA      R_HI,Y
    STA      R_SEQ,Y
@full:
    LDY      WV_SAVEY
@removed:
    CLC
    RTS
@kept:
    SEC
    RTS
; ---------------------------------------------------------------------------------------------
; The enemies' update ($ADB3, in place of LDX #$09 / STX $A8, 5 cycles, the site's JSR 6 and its NOP 2: a debt
; of 3): the records first, then the game's two instructions. An asleep record takes its x from
; its place in the stage and the camera, and is dropped some pixels past where the game makes it
; (the game's send missed). An awake one runs its own handler in the lent slot (its own fields
; kept and put back), its x seen as the handler expects it (240 in the right margin, 0 in the left
; one), the enemies' fire blocked (and, left of the screen, the player's x far right); its move is
; added to its 16-bit x. It is dropped when its handler ends it or past the band (M + 16 left,
; M + 32 right), and takes a free game slot when it reaches the screen (x 8 to 240); without one
; a right one waits at the screen's edge.
wide_greserve:
    HOLD_IN
    DEBT     3
    LDA      WV_OM
    BNE      :+
    JMP      @game
:   LDY      #RN - 1
@entry:
    STY      WV_ENTRY
    LDA      R_USED,Y
    BNE      :+
    JMP      @next
:   CMP      #R_AWAKE
    BEQ      @awake
    ; Asleep: its place less the camera.
    LDA      R_ANL,Y
    SEC
    SBC      CAMERA
    STA      REC + RN * F_X,Y
    LDA      R_ANH,Y
    SBC      CAMERA + 1
    STA      R_HI,Y
    BMI      @asleep_drop
    BNE      @still
    LDA      REC + RN * F_X,Y
    CMP      #$E8
    BCS      @still
@asleep_drop:
    JSR      rec_drop
    JMP      @next
@still:
    JMP      @next
@awake:
    JSR      lent_save
    JSR      lent_put
    LDY      WV_ENTRY
    LDA      REC + RN * F_X,Y
    STA      WV_XLO
    LDA      R_HI,Y
    STA      WV_XHI
    BMI      :++
    BNE      :+
    LDA      WV_XLO                 ; on the screen's page: its x, 8 to 240 (past them a handler
    CMP      #SEEN_LEFT             ; takes itself for gone: $AEF1 below 8, $B253 below 4 or
    BCC      :++                    ; past $F3)
    CMP      #SEEN_RIGHT + 1
    BCC      @seen
:   LDA      #SEEN_RIGHT
    BNE      @set
:   LDA      #SEEN_LEFT
@set:
    STA      ENEMY_X + LENT
@seen:
    LDA      ENEMY_X + LENT
    STA      WV_VIEW
    LDA      FIRE_BLOCK
    STA      WV_FIRE
    LDA      #$01
    STA      FIRE_BLOCK
    STA      WV_LENDING
    LDA      SLOT
    PHA
    LDX      #$03                   ; the game's scratch kept over the run
:   LDA      $98,X
    STA      WV_LS,X
    DEX
    BPL      :-
    LDX      #$02
:   LDA      $AA,X
    STA      WV_LS + 4,X
    DEX
    BPL      :-
    LDX      #LENT
    STX      SLOT
    JSR      hold_on
    JSR      ENEMY_UPDATE
    JSR      hold_off
    LDX      #$03
:   LDA      WV_LS,X
    STA      $98,X
    DEX
    BPL      :-
    LDX      #$02
:   LDA      WV_LS + 4,X
    STA      $AA,X
    DEX
    BPL      :-
    PLA
    STA      SLOT
    LDA      #$00
    STA      WV_LENDING
    LDA      WV_FIRE
    STA      FIRE_BLOCK
    LDY      WV_ENTRY
    LDA      STATE + LENT
    BNE      :+
    JMP      @drop                  ; its handler ended it
:   ; The move: the x now less the x seen, added to the 16-bit x.
    LDA      ENEMY_X + LENT
    SEC
    SBC      WV_VIEW
    STA      WV_T0
    LDX      #$00
    BIT      WV_T0
    BPL      :+
    DEX
:   LDA      WV_XLO
    CLC
    ADC      WV_T0
    STA      WV_XLO
    STA      ENEMY_X + LENT
    TXA
    ADC      WV_XHI
    STA      WV_XHI
    STA      R_HI,Y
    BEQ      @page
    BMI      @lefts
    CMP      #$01
    BNE      @drop
    LDA      WV_XLO                 ; right: x - 256 at most M + 32
    CMP      WV_SPANR
    BCS      @drop
    BCC      @keep
@lefts:
    CMP      #$FF
    BNE      @drop
    LDA      #$00                   ; left: -x at most M + 16
    SEC
    SBC      WV_XLO
    CMP      WV_SPAN
    BCS      @drop
    BCC      @keep
@page:
    LDA      WV_XLO
    CMP      #$08
    BCC      @keep                  ; still at the left edge
    CMP      #$F1
    BCS      @keep                  ; still at the right edge
    ; On the screen: a record from the left margin stays the hack's (the game removed it: it never
    ; takes a slot again); another to a free slot, one more kept free for the game's own sends.
    LDA      R_EDGE,Y
    CMP      #R_FROM_LEFT
    BEQ      @keep
    JSR      slot_spare
    BCS      @back
    LDA      WV_XLO                 ; none: a right one waits at the edge
    CMP      #$80
    BCC      @keep
    LDA      #$F1
    STA      ENEMY_X + LENT
@keep:
    JSR      lent_keep
    JSR      lent_restore
    JMP      @next
@back:
    ; The record, its fields now in the lent slot, kept back and given to slot X.
    STX      WV_T1
    LDY      WV_ENTRY
    JSR      lent_keep
    JSR      lent_restore
    LDY      WV_ENTRY
    LDX      WV_T1
    JSR      rec_give
    LDA      R_SEQ,Y                ; a send ahead: the game's own of it to be undone
    BEQ      :+
    LDX      WV_NCANCEL
    CPX      #RN
    BCS      :+
    STA      CANCEL,X
    INC      WV_NCANCEL
:   JSR      rec_drop
    JMP      @next
@drop:
    JSR      lent_restore
    LDY      WV_ENTRY
    JSR      rec_drop
@next:
    LDY      WV_ENTRY
    DEY
    BMI      @game
    JMP      @entry
@game:
    LDX      #$09
    STX      SLOT
    RTS

; ---------------------------------------------------------------------------------------------
; The objects' draw's end ($8B8D, in place of LDA $19 / CMP #$04, 5 cycles, the site's JSR 6 and its NOP 2:
; a debt of 3): the records drawn on the second sprite page, each sprite as the game's builder
; ($8AAC) places it (the picture's sprites from the ROM's tables: y, tile, attributes with the
; object's, x offset signed) at the record's 16-bit x, its high byte and the grey flag (asleep,
; margin_freeze_tint); a sprite out of the wide view left out; the page's rest hidden. Then the
; game's two instructions.
wide_gdraw:
    HOLD_IN
    DEBT     3
    STX      WV_SAVEX
    STY      WV_SAVEY
    LDA      $A0
    STA      WV_T0
    LDA      $A1
    STA      WV_T1
    LDA      #$00
    STA      WV_P2N
    LDA      WV_OM
    BNE      :+
    JMP      @hide
:   LDY      #RN - 1
@entry:
    STY      WV_ENTRY
    LDA      R_USED,Y
    BNE      :+
    JMP      @next
:   LDX      #$00
    CMP      #R_ASLEEP
    BNE      :+
    LDA      WIDE_OPTIONS
    AND      #OPT_TINT
    BEQ      :+
    LDX      #$01
:   STX      WV_FLAGS
    LDA      REC + RN * F_ATTR,Y
    STA      WV_ATTR
    LDA      REC + RN * F_Y,Y
    STA      WV_Y
    LDA      REC + RN * F_X,Y
    STA      WV_XLO
    LDA      R_HI,Y
    STA      WV_XHI
    LDA      REC + RN * F_PICTURE,Y
    BNE      :+
    JMP      @next
:   ASL      A
    TAY
    BCS      :+
    LDA      PICS_LO,Y
    STA      $A0
    LDA      PICS_LO + 1,Y
    STA      $A1
    JMP      @pic
:   LDA      PICS_HI,Y
    STA      $A0
    LDA      PICS_HI + 1,Y
    STA      $A1
@pic:
    LDY      #$00
    LDA      ($A0),Y
    BNE      :+
    JMP      @next
:   STA      WV_SPN
    INY
@sprite:
    LDX      WV_P2N
    CPX      #$FC
    BCS      @full
    LDA      ($A0),Y                ; y
    INY
    CLC
    ADC      WV_Y
    STA      PAGE2,X
    LDA      ($A0),Y                ; tile
    INY
    STA      PAGE2 + 1,X
    LDA      ($A0),Y                ; attributes
    INY
    ORA      WV_ATTR
    STA      PAGE2 + 2,X
    LDA      ($A0),Y                ; x offset, signed
    INY
    STA      WV_DX
    CLC
    ADC      WV_XLO
    STA      PAGE2 + 3,X
    LDA      #$00
    BIT      WV_DX
    BPL      :+
    LDA      #$FF
:   ADC      WV_XHI
    STA      PAGE2_HI,X
    ; In the wide view: high byte 0; 1 with x below M; $FF with x at 256 - M and up.
    BEQ      @in
    CMP      #$01
    BEQ      @rightm
    CMP      #$FF
    BNE      @out
    LDA      PAGE2 + 3,X
    CLC
    ADC      WV_OM
    BCS      @in
    BCC      @out
@rightm:
    LDA      PAGE2 + 3,X
    CMP      WV_OM
    BCS      @out
@in:
    LDA      WV_FLAGS
    STA      PAGE2_HI + 1,X
    LDA      #$00
    STA      PAGE2_HI + 2,X
    STA      PAGE2_HI + 3,X
    INX
    INX
    INX
    INX
    STX      WV_P2N
@out:
    DEC      WV_SPN
    BNE      @sprite
@full:
@next:
    LDY      WV_ENTRY
    DEY
    BMI      @hide
    JMP      @entry
@hide:
    LDX      WV_P2N                 ; the page's rest hidden
:   LDA      #$F8
    STA      PAGE2,X
    INX
    INX
    INX
    INX
    BNE      :-
    LDA      WV_T0                  ; the builder's pointer, the registers put back
    STA      $A0
    LDA      WV_T1
    STA      $A1
    LDX      WV_SAVEX
    LDY      WV_SAVEY
    LDA      $19
    CMP      #$04
    RTS

; ---------------------------------------------------------------------------------------------
; The boss phase's generator's x ($C6C4, in place of LDA #$F0 / STA $036C,X / RTS, 13 cycles,
; the site's JMP 3: a charge of 10; margin_edge_spawns): its fighter, made at x 240, made a
; record at the wide view's edge (x 240 + M, awake) when there is an objects' margin, fewer than
; three edge records and a free record; the game's slot then freed. Else the game's x.
wide_gedge:
    HOLD_IN
    CHARGE   10
    LDA      #$F0
    STA      ENEMY_X,X
    LDA      WV_OM
    BEQ      @rts
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_EDGE
    BEQ      @rts
    LDA      WV_EDGES
    CMP      #EDGE_MAX
    BCS      @rts
    JSR      rec_free
    BCC      @rts
    LDA      #$F0
    CLC
    ADC      WV_OM
    STA      ENEMY_X,X
    LDA      #$00
    ADC      #$00
    STA      R_HI,Y
    JSR      rec_take
    LDA      #R_AWAKE
    STA      R_USED,Y
    LDA      #R_FROM_EDGE
    STA      R_EDGE,Y
    LDA      #$00
    STA      R_SEQ,Y
    INC      WV_EDGES
    JSR      slot_clear
@rts:
    RTS

; ---------------------------------------------------------------------------------------------
; Smooth scrolling (the component smooth_scroll): the NMI's last step ($80B0, in place of JSR
; $8641, the same cycles). The camera ($3F:$3E, its fraction $3D) the game holds there is the
; next frame's: the picture that frame shows is drawn with the scroll of the one before. So the
; camera kept from the last NMI is reported, and this one kept.
wide_smooth:
    HOLD_IN
    LDA      WV_SMOK
    BEQ      @keep
    LDA      WV_SMX
    STA      REPORT + 1
    LDA      WV_SMH
    STA      REPORT + 2
    LDA      WV_SMF
    STA      REPORT + 3
    LDA      #$03
    STA      REPORT
@keep:
    LDA      CAMERA
    STA      WV_SMX
    LDA      CAMERA + 1
    STA      WV_SMH
    LDA      CAMERA_FRAC
    STA      WV_SMF
    LDA      #$01
    STA      WV_SMOK
    JMP      NMI_END

; Level select (the component level_select): the gameplay state's test of the next stage ($96A5,
; in place of LDA #$10 / AND $1B, 5 cycles, the site's JSR 6 and its NOP 2: a debt of 3). Select while flying
; ($1B = $8x) sets $1B bit 4, as the stage's end after its boss does ($9926: $1B = $90): the next
; stage, its start ($96CF).
wide_select:
    HOLD_IN
    DEBT     3
    LDA      PRESSED
    AND      #$20
    BEQ      @game
    LDA      SUBSTATE
    AND      #$F0
    CMP      #$80
    BNE      @game
    LDA      SUBSTATE
    ORA      #$10
    STA      SUBSTATE
@game:
    LDA      #$10
    AND      SUBSTATE
    RTS

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the Gradius widescreen hack packs.

Usage: python -I tools/build.py <Gradius (USA|Europe|Japan).nes> --pack <out.zxpk> [--ntsc]

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): CNROM (32 KiB of PRG, not bank-switched), each
hook a 16 KiB bank and a CPU address with the game's bytes it replaces, checked by Zaxnes before it
applies them, with checks of the game's code the hack relies on. src/wide.s is assembled (ca65 +
ld65, run through WSL when not on the PATH) for $2000: the zone fantome, which Zaxnes shows to
instruction fetches from power-on, the extension unlocked, its registers and RAM at $3000-$3FFF.
Nothing goes in the game's free space and the ROM keeps its size.

The European and Japanese builds have the USA's routines and RAM, their code moved by a few bytes
(the European one PAL; with --ntsc the same pack for the ROMs of that code whose header says
NTSC): each place below is the USA's, moved to the build's by its table (BUILDS, found by the code
around it, its absolute ROM operands left out: probes/find3.py); a place between two of the table
moves as the one before it.
"""

NAME = 'Gradius (USA) widescreen'
SOURCE_CRC = 0x350D835E         # Gradius (USA), data without the iNES header
EUROPE_CRC = 0x51C51C35         # Gradius (Europe)
JAPAN_CRC = 0xD8EFF0DF          # Gradius (Japan)
MAPPERS = (3,)

# The widescreen's patches: (USA address, the game's bytes, the new bytes), the bytes a hex
# string or a function of the place mapper p (USA address -> the build's) and the symbols s. The
# core: the NMI's music (JSR $ED02), the frame's settings.
HOOKS = [
    (0x80A1, lambda p, s: jsr(p(0xED02)), lambda p, s: jsr(s['wide_nmi'])),
]
# The enemies in the margins (margin_enemies, a component of its own): the sends' calls (JSR
# $A2C0, in flight and while the ship dies), the enemies' update's start (LDX #$09; STX $A8), the
# handlers' common end's removal below 8 (LDA $036C,X; CMP #$08; its BCS kept), the flyers'
# end's removal below 4 (LDA $036C,X; CMP #$04; its BCC kept), the objects'
# draw's end (LDA $19; CMP #$04).
MARGIN = [
    (0x9A64, lambda p, s: jsr(p(0xA2C0)), lambda p, s: jsr(s['wide_spawn'])),
    (0x968E, lambda p, s: jsr(p(0xA2C0)), lambda p, s: jsr(s['wide_spawn'])),
    (0xADB3, 'a2 09 86 a8', lambda p, s: jsr(s['wide_greserve'])),
    (0xAEF1, 'bd 6c 03 c9 08 b0 11',
     lambda p, s: jsr(s['wide_gtail']) + branch(0xB0, p(0xAEF4), p(0xAF09))),
    (0xB253, 'bd 6c 03 c9 04 90 0f',
     lambda p, s: jsr(s['wide_gtail2']) + branch(0x90, p(0xB256), p(0xB269))),
    (0x8B8D, 'a5 19 c9 04', lambda p, s: jsr(s['wide_gdraw'])),
]
# Spawns at the edge (margin_edge_spawns): the boss phase's generator's x (LDA #$F0; STA
# $036C,X; RTS).
EDGE = [
    (0xC6C4, 'a9 f0 9d 6c 03 60', lambda p, s: jmp(s['wide_gedge'])),
]
# The game's code the hack's code relies on: (USA address, length): the music and the NMI's end
# the hooks go on to, the stage's end test after the level select, the stage ends' table, the
# sends (their routine and helpers), the enemies' loop and update, the common end's removal, the
# builder (the draw copies its reading of the pictures), the generator's path to its x.
CHECKS = [(0xED02, 0x06), (0x8641, 0x06), (0x96A9, 0x06), (0x96CF, 0x1D), (0xA2C0, 0xFF),
          (0xA3BF, 0xFF), (0xA4BE, 0x69), (0xADB7, 0x0A), (0xADE5, 0x06), (0xAEF8, 0x11),
          (0x8AAC, 0x5A), (0xC686, 0x3E)]
# The aids: (component, label, label_fr, hooks).
AIDS = [
    # Invincible: each touch that kills (an object $C1BF, an enemy's shot $C24B, an option's
    # $C290, the terrain $C2C1) goes on as when the shield takes it, the shield kept.
    ('invincible', 'Invincible', 'Invincible', [
        (0xC1BF, 'f0 15', 'f0 0c'),
        (0xC24B, lambda p, s: jmp(p(0xC1D6)), lambda p, s: jmp(p(0xC250))),
        (0xC290, lambda p, s: jmp(p(0xC1D6)), lambda p, s: jmp(p(0xC295))),
        (0xC2C1, lambda p, s: jmp(p(0xC1D6)), lambda p, s: jmp(p(0xC2C4))),
    ]),
    # Level select: the gameplay state's test of the next stage (LDA #$10 / AND $1B).
    ('level_select', 'Level select (Select: next stage)',
     'Sélecteur de niveau (Select : niveau suivant)', [
         (0x96A5, 'a9 10 25 1b', lambda p, s: jsr(s['wide_select'])),
     ]),
    # Smooth scrolling: the NMI's last step (JSR $8641).
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'Défilement lissé (RAM du jeu)', [
        (0x80B0, lambda p, s: jsr(p(0x8641)), lambda p, s: jsr(s['wide_smooth'])),
    ]),
]
# The other builds: their name, region, the places of the USA's code in theirs, and the builder's
# picture tables (the operands of its LDX $8D9E,Y / LDX $8E9E,Y).
BUILDS = {
    EUROPE_CRC: ('Gradius (Europe)', 'pal', {
        0x80A1: 0x8099, 0x80B0: 0x80A8, 0x8641: 0x8646, 0x8AAC: 0x8AB1, 0x8B8D: 0x8B92,
        0x968E: 0x9681, 0x96A5: 0x9698, 0x96A9: 0x969C, 0x96CF: 0x96C2, 0x9A64: 0x9A57,
        0xA2C0: 0xA2BA, 0xA4BE: 0xA4B8, 0xADB3: 0xADAD, 0xADB7: 0xADB1, 0xADE5: 0xADDF,
        0xAEF1: 0xAEEB, 0xAEF8: 0xAEF2, 0xC1BF: 0xC1B9, 0xC1D6: 0xC1D0, 0xC24B: 0xC245,
        0xC250: 0xC24A, 0xC290: 0xC28A, 0xC295: 0xC28F, 0xC2C1: 0xC2BB, 0xC2C4: 0xC2BE,
        0xC686: 0xC680, 0xC6C4: 0xC6BE, 0xED02: 0xECFC, 0xB253: 0xB24D}, (0x8D91, 0x8E91)),
    JAPAN_CRC: ('Gradius (Japan)', 'ntsc', {
        0x80A1: 0x80A1, 0x80B0: 0x80B0, 0x8641: 0x864A, 0x8AAC: 0x8AD2, 0x8B8D: 0x8BB3,
        0x968E: 0x9651, 0x96A5: 0x9668, 0x96A9: 0x966C, 0x96CF: 0x9692, 0x9A64: 0x9A27,
        0xA2C0: 0xA283, 0xA4BE: 0xA481, 0xADB3: 0xAD76, 0xADB7: 0xAD7A, 0xADE5: 0xADA8,
        0xAEF1: 0xAEB4, 0xAEF8: 0xAEBB, 0xC1BF: 0xC182, 0xC1D6: 0xC199, 0xC24B: 0xC20E,
        0xC250: 0xC213, 0xC290: 0xC253, 0xC295: 0xC258, 0xC2C1: 0xC284, 0xC2C4: 0xC287,
        0xC686: 0xC649, 0xC6C4: 0xC687, 0xED02: 0xED30, 0xB253: 0xB216}, (0x8D61, 0x8E61)),
}


def mapper(table):
    """USA address -> the build's: the table's, or moved as the table's place before it."""
    if table is None:
        return lambda a: a
    keys = sorted(table)

    def place(a):
        if a in table:
            return table[a]
        below = [k for k in keys if k <= a]
        assert below and a - below[-1] < 0x200, hex(a)
        return a + table[below[-1]] - below[-1]
    return place

# ---------------------------------------------------------------------------------------------
# The builder (the same for the games of 32 KiB of PRG, not bank-switched: NROM, CNROM, 87).

import os
import shutil
import subprocess
import sys
import zlib

PRG_SIZE = 0x8000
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


def offset_of(address):
    return address - 0x8000


def pack_place(address):
    offset = offset_of(address)
    return offset // 0x4000, (address & 0xC000) | (offset & 0x3FFF)


def new_bytes(value, place, sym):
    """A hook's bytes: bytes, a hex string, or a function of the place mapper and the symbols."""
    if callable(value):
        value = value(place, sym)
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


def pack(data, out, crc, ntsc=False):
    tools = os.environ.get('ZAXNES_TOOLS')
    if not tools or not os.path.isfile(os.path.join(tools, 'hackpack.py')):
        sys.exit('ZAXNES_TOOLS: the rust/tools folder of Zaxnes (its hackpack.py) is needed')
    sys.path.insert(0, tools)
    import hackpack
    name, region, table, pictures = BUILDS.get(crc, ('Gradius (USA)', 'ntsc', None, (0x8D9E, 0x8E9E)))
    if ntsc:
        name, region = name + ' (NTSC)', 'ntsc'
    place = mapper(table)
    extra = [d for d in os.environ.get('WIDE_DEFINES', '').split(',') if d]
    defines = extra + [f'SPAWN=${place(0xA2C0):04X}', f'ENEMY_UPDATE=${place(0xADE5):04X}',
                       f'MUSIC=${place(0xED02):04X}', f'NMI_END=${place(0x8641):04X}',
                       f'PICS_LO=${pictures[0]:04X}', f'PICS_HI=${pictures[1]:04X}']
    code, sym = assemble(defines)
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF
    result = hackpack.Pack(name + ' widescreen', code[:used], region=region, mappers=MAPPERS)

    def hook(group, address, original, new):
        address = place(address)
        original = new_bytes(original, place, sym)
        new = new_bytes(new, place, sym)
        new = new + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), hex(address)
        at = offset_of(address)
        assert data[at:at + len(original)] == original, f'${address:04X}: not the expected bytes'
        group.hook(*pack_place(address), original, new)

    core = result.component('widescreen').group('core', label='Base', label_fr='Base')
    for address, length in CHECKS:
        core.check(*pack_place(place(address)), length)
    for address, length in ((pictures[0], 0xFF), (pictures[0] + 0xFF, 0xFF),
                            (pictures[0] + 0x1FE, 0x02)):
        core.check(*pack_place(address), length)        # the pictures' pointers (the build's)
    for address, original, new in HOOKS:
        hook(core, address, original, new)
    margin = result.component('margin_enemies').group(
        'margin_enemies', label='Enemies in the margins', label_fr='Ennemis dans les marges')
    for address, original, new in MARGIN:
        hook(margin, address, original, new)
    edge = result.component('margin_edge_spawns').group(
        'margin_edge_spawns', label='Spawns at the edge', label_fr='Apparitions au bord')
    for address, original, new in EDGE:
        hook(edge, address, original, new)
    for component, label, label_fr, places in AIDS:
        group = result.component(component).group(component, label=label, label_fr=label_fr)
        for address, original, new in places:
            hook(group, address, original, new)
    # Portable savestates: a state made with or without the hack goes on the same in the other
    # mode (the hack keeps nothing of the game's state of its own).
    result.states(to_off=True, to_on=True)
    built = result.build(data, PRG_SIZE)
    open(out, 'wb').write(built)
    print(f'{out}: {len(built)} bytes ({used} of code, {len(core.hooks)} hooks), '
          f'pack CRC {zlib.crc32(built):08X}')


def main():
    image = open(sys.argv[1], 'rb').read()
    header = 16 if image[:4] == b'NES\x1a' else 0
    data = image[header:]
    crc = zlib.crc32(data)
    assert crc in (SOURCE_CRC, EUROPE_CRC, JAPAN_CRC), 'not Gradius (USA, Europe or Japan)'
    if len(sys.argv) > 3 and sys.argv[2] == '--pack':
        pack(data, sys.argv[3], crc, '--ntsc' in sys.argv[4:])
        return
    sys.exit('usage: build.py <rom> --pack <out.zxpk> [--ntsc]')


if __name__ == '__main__':
    main()
```
