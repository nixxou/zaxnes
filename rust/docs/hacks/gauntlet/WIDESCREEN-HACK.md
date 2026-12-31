# Gauntlet (USA): the widescreen hack

This document describes completely the modification of *Gauntlet (USA)* (Tengen) that Zaxnes
ships as a built-in hack pack. The appendices hold the new code and the build script, which
writes every hook after checking the bytes it replaces.

Studied from the disassembly in `gauntletwide/disasm/cipher544` (`SOURCE.txt`: cipher544's partial
disassembly, commit `eb45171`, of the licensed build; the spans it leaves as `.incbin` were read
from the ROM with a 6502 disassembler at the addresses given here).

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Gauntlet (USA)*, Tengen licensed build ("Licensed by Nintendo"), mapper 206 (Namco 108; Zaxnes' cart database takes it as MMC3), 128 KiB PRG, 64 KiB CHR-ROM, four-screen VRAM |
| Source data (iNES header excluded) | CRC-32 `EC968C51` |
| Other build | *Gauntlet (USA) (Unl)*, the unlicensed Tengen cartridge, CRC-32 `CD50A092`: the same code, only bank 7's title data (`$AE10`-`$AE62`, `$BC00`-`$BC21`) and the CHR differ |
| Packs | `gauntlet-widescreen.zxpk`, `gauntlet-unl-widescreen.zxpk` (format 2, NTSC, mappers 4 and 206) |
| Changes | new code in the zone fantome (`$2000`; the extension's registers and RAM at `$3000`-`$3FFF`), the reset vector, hooks in the fixed bank `$C000` and in banks 1 and 2; nothing in the game's free space |
| Margin decoder | `rust/crates/zax-nes/src/wide_decode/gauntlet.rs` |

## 2. The game

- **Banks.** R6 at `$8000`, R7 at `$A000`, the file's banks 14 and 15 fixed at `$C000`/`$E000`.
  A room runs with bank 1 at `$8000` and bank 2 at `$A000` (`RunRoomGameplay` `$C40F`, `$C42B`).
- **The room's frame** is the main loop `RoomFrameLoop` `$C489`: cooldowns and the health drain
  (`$9824`), the wait for the NMI's frame count `$C48C`-`$C490` (`CMP $05 / BEQ`: the catalogue's
  `idle_loop`), the pads, the shots' hits (`$B0D6`), the players, the camera (`$8E05`), the scroll
  shadows (`$A54C`), the sprite-drawn objects (`$A68D`), the shots' sprites (`$9D6B`), the potion
  buttons (`$9B96`), the doors, the object scan (`$98FD`). The NMI (`$C16A`, the room's handler
  `$8031`) writes the scroll and drains at most five entries of the tile queue.
- **The room.** 32 x 30 cells of 16 pixels, 512 x 480 pixels: exactly the four nametables, which
  the game draws whole when the room starts and then changes cell by cell through its tile queue
  (`$0120`-`$017F`). Coordinates are units of 2 pixels on 8 bits: `ObjectX` `$0480` and `ObjectY`
  `$0500` of the 128 object slots cover the whole room, walls, items, generators, monsters alike
  (a free list from `$65`, column lists `$0100`). The camera is `$5F` (units) and `$60` (its
  fraction), `$61`/`$62` down; it stays within 0 and `$88` across unless the room wraps (`RoomRules`
  `$C4` bit 5, `BIT $B3C0` at `$8E90`).
- **The monsters are background tiles**, moved a cell at a time by queuing their metatiles
  (`$A820`). Death, the acid puddles and the Hydra's heads are sprite-drawn (7 slots `$0180`,
  their OAM placed at `$A716`, clipped at 124 units); the shots are sprites `$0220 + 4k`.
- **What the game runs.** `UpdateVisibleObjects` (`$98FD`) scans 15 columns from the camera plus
  12 units (`$990D`), rows `[2, $70)` of the camera: only there do the monsters move
  (`DispatchMovingObject` `$8FC0`, from `$9980`) and the generators make monsters
  (`TryGeneratorSpawn` `$9AAB`, from `$996A`: one in a free neighbouring cell, its own cooldown,
  two free slots needed). The scan yields while the tile queue holds 3 entries. Off those columns
  everything stays as it is: that is the game's own sleep (REQUIREMENTS D27).
- **Shots.** The 10 shots (0-3 the lobbers', 4-7 the monsters' straight ones, 8-9 the heroes') are
  removed outside `[2, $80)` units of the camera (`$B0F7`-`$B105`).
- **Damage.** Every hit goes through `SubtractPlayerHealth` `$8F62` (the monsters' touch, the
  ghosts `$837A`, Death, the shots `$B2EC`/`$B304`, the other contacts `$914A`, `$91E6`, `$93A7`,
  `$95A1`, `$9685`), which skips when the player's invulnerability effect is on (`LDA $AA,X / BIT
  $B3C0 / BNE`). The health also drains with time (`$985C`: one a second, more with the
  protection effects).
- **Exits.** `HandlePlayerExitContact` `$8318`: id `$10` adds one to the level and starts the
  exit's walk (`$85FD`); the room ends when both players have left (`$C4DE`).
- **Pads.** `$9D` held (A `$80`, B `$40`, Select `$20`, Start `$10`), `$9F` last frame's. Select is
  read nowhere in a room.

## 3. The hack

### The margins (the decoder)

The room is in the nametables, so the decoder reads them: world tile column 0-63 is plane column
0-63; a room that does not wrap shows nothing past its edges, a room that wraps shows its other
side as the game scrolls onto it. Only while the room's NMI runs (state `$C2` 1, 2 or `$12`: play
and the demos); the title, the hero select, the panels keep empty margins. The margin asked is
128: the whole room across (`wide_boot`, the reset's only change, its waits ending on the game's
own cycle).

### The monsters in the margins (`margin_enemies`)

A component: applied only with the option on, so with it off no code of the hack runs in a frame.

- `wide_window` (`$990D`): the scan starts OM units earlier and takes OM/8 more columns each side
  (OM = the host's margin, at most 128 pixels, in whole columns). In a room that wraps, 32 columns
  at most (the room); in a room that does not, the extra columns stop at column 0 and column 31,
  the game's own 15 kept whole even where they wrap at the camera's right end. The game's own first
  column is kept (`WV_C0`) for the rules below. With OM 0, the game's window.
- `wide_move` (`$9980`): a moving object in a margin column runs, unless `margin_freeze`.
- `wide_generator` (`$996A`): a generator in a margin column sleeps with `margin_freeze`; awake,
  with `margin_reserve` it makes a monster only while 12 slots stay free.
- `wide_hydra_body` (`$9970`), `wide_pickup` (`$997A`): the Hydra's body controller and the
  pickup `$4B` in a margin column follow the same sleep.
- `wide_shot_band` (bank 2 `$B0FB`): the monsters' shots live in `[2 - OM, $80 + OM)`; the heroes'
  too when their attacks are not limited to 4:3.
- `wide_special_x` (bank 2 `$A716`): Death, the acid and the Hydra drawn when within the margins.
  `classify` takes the side: on the screen as the game does (below `$80`); past it, in a room that
  wraps, by the distance; in a room that does not, by the world x (left only when it is below the
  camera's), so that nothing past the room's far edge is drawn, nor kept as a shot, on the other
  side.
- `wide_sprites` (`$C4BF`, after the frame's last sprites): `$5007` bit 5, the page `$02` declared
  at `$500C`, then each sprite-drawn object's and each shot's sprites get their high byte from
  their 16-bit screen x (from their world x and the camera), the asleep ones the grey flag. The
  game's own sprite slots: nothing is added to the page. Then the overclock.
- `wide_leave` (`$C517`, `$C54E`): the page's high bytes cleared before the panels.

The game's distances are world distances on the whole room (8 bits are the room), so a monster in
a margin touches, aims and is hit with the game's own code (D22 does not arise).

### Asleep, tint, generators, reserve

- `margin_freeze`: the game's own rule kept for the margins: a monster, a generator, the Hydra's
  body there are not run until the game's 15 columns take them; a shot can still hit them (the hit
  is the game's, in any column).
- `margin_freeze_tint`: the grey flag on the sprites of an asleep sprite-drawn object (Death, acid,
  the Hydra).
- `margin_reserve`: an awake margin generator (freeze off) leaves 12 object slots free for the
  screen's.

### The aids

- `no_slowdown` (`$C489`): overclock 255 each room frame. With it off and a margin, 18 lines
  (`HACK_LINES`); without an objects' margin, 1 (`HACK_LINES_0`).
- `smooth_scroll` (`$C4B9`, after the scroll shadows of the next picture): x and y in pixels with
  their fractions, status `$0F`.
- `invincible`: `$8F64` `LDA $AA,X` made `LDA #$20` (the game's invulnerability always on in
  `SubtractPlayerHealth`), `$985F` `SBC #$01` made `SBC #$00` (no drain).
- `level_select` (`$C4C2`): Select pressed (held now, not last frame) sends each free player in
  play through `HandlePlayerExitContact` with id `$10`: the next level, the game's walk, fade and
  password panel.

### Not here, for this game

- **`margin_edge_spawns`**: the game has no edge generators (REQUIREMENTS C6). Its generators
  (ids `$1C`-`$2D`) are objects placed in the room (`DecodeRoom`), run by the same object scan as
  the monsters (`$996A`, inside `UpdateVisibleObjects`), each making a monster in a free cell beside
  it: in the margins they follow `margin_freeze` (asleep) and `margin_reserve` (awake), as the
  monsters do.

- **`margin_freeze_slotless`**: every object of a room has its slot from the room's start
  (`DecodeRoom` `$8293`, `StoreRoomCell` `$85EC` `JSR AllocateAndLinkObject`): an asleep monster in
  a margin is one of those, which the original holds too; the only objects made later are the
  generators' monsters (`$9AAB`), which the reserve caps. There is no slot to give back.
- **The tint of the tile monsters**: they are background metatiles (`$A820`), and the
  extension's grey is a sprite flag (`$5101 + 4n` bit 0); the tint covers the sprite-drawn
  monsters only, and the option's label says so.
- **Other builds (A12)**: the game was released in North America only; the Hackset holds the
  licensed and unlicensed cartridges (both done), the PlayChoice-10 dump (the licensed PRG and CHR
  with its 8 KiB hint ROM: taken by the licensed pack, `PACKDBG`) and over-dumps of the same data.
  No Europe or Japan build exists to port.

## 4. Options and aids

| Option | Key | Bit | Default |
|---|---|---|---|
| Monsters in the margins | `margin_enemies` | 0 | on |
| Monsters asleep in the margins | `margin_freeze` | 5 | off |
| Asleep Death, acid and Hydra in grey (tile monsters keep their colours) | `margin_freeze_tint` | 6 | off |
| Heroes' shots limited to 4:3 | `hero_attacks_4_3` | 7 | off |
| Free slots kept for the screen's generators | `margin_reserve` | 9 | on |
| No slowdown | `no_slowdown` | 2 | on |
| Smooth scrolling (from game RAM) | `smooth_scroll` | 3 | off |
| Invincible (no damage, no health drain) | `invincible` | 1 | off |
| Level select (Select in a room: next level) | `level_select` | 4 | off |

## 5. Checks

All with the probe (`probes/`), the licensed build unless said.

- **Parity**: every option off, 6000 frames from power-on with a played input script (hero select,
  room 1 walked and shot through), at margin 0 and at margin 128: RAM, PRG-RAM and the four
  nametables equal to `PATCH=0 OPTS=0` at frames 1000-6000, nothing pinned; the same over 6000
  frames of the attract mode (its demo rooms).
- **Margins**: room 1 at margin 128 continuous with the centre, nothing past the room's right edge;
  a wrapping room (level `$1E`) shows its other side; title, hero select, pause and password
  panels empty.
- **Monsters**: room 1, the camera moved down (player y poked): over 300 frames, freeze off, two
  margin monsters moved; freeze on, the four there stayed.
- **Scan window**: room 1 from its start (camera `$0B`), freeze off, 1300 frames: the ghosts at x
  `$D8`-`$F0` (past the view's right end, 406 pixels) stay where the original keeps them.
- **Generators and reserve**: room 1, camera moved down, 900 frames: freeze on 31 monsters (the
  original 30), freeze off 46; a test build with a reserve of 120 slots (every margin spawn waits)
  gave 31, 55 slots 39 (both measured before the generators followed the freeze).
- **Shots**: a hero's shot poked 30 units left of the camera: removed at once with the 4:3 limit,
  flying left and drawn in the left margin (sprite x `$C4`, high byte `$FF`) without it.
- **Sprite-drawn objects**: level `$1E`, the acid puddles 157 units right of the camera drawn in
  the right margin, greyed with the tint on (the picture differs only there with the tint off).
- **Invincible**: 1500 frames walking into the ghosts: health `$332` kept, `$332` down to `$20B`
  without.
- **Level select**: Select in room 1: level `$A8` 0 to 1, the password panel, then room 2.
- **Smooth scrolling**: 400 frames walking left and right, `smoothan.py`: 133 moving frames, all at
  camera - playfield = 0.
- **CPU time**: frames whose end found the CPU out of the idle loop, frames 1150-2400 of the played
  script: the original 449; margin 128 (every widescreen option on but no_slowdown) without lines 500,
  16 lines 452, 18 lines 450, 20 lines 436, 24 lines 414, 32 lines 286; margin 0 with the
  component, 0 lines 452, 1 line 449; no_slowdown 39 (transitions).
- **Unlicensed build**: its pack found whole (`PACKDBG`), run into room 1 with its margins.

Not checked at runtime: the Hydra's wide heads in a margin (its room was not reached); two
players.

### A. `src/wide.s`

```asm
; Gauntlet (USA, Tengen) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates and the extension's RAM). Its registers and RAM are at
; $3000-$3FFF. Talks to the Zaxnes widescreen extension (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The margins are the decoder's (rust/crates/zax-nes/src/wide_decode/gauntlet.rs): a room is
; 512 x 480 pixels, its four nametables, which the game keeps whole; past the edges of a room that
; does not wrap, nothing. No code of the hack runs in a frame but the components': the reset asks
; for the margin once, its wait ending on the game's own cycle; each option's hooks are applied
; with its component only, so with every option off the game runs as without the pack.
;
; The game's coordinates are world units of 2 pixels, 8 bits: the whole room across (256 units,
; 512 pixels), so its distances (contact, aim, shots) are world distances wherever an object is.
; It moves and runs only the objects of the columns it scans each frame (UpdateVisibleObjects,
; bank 1 $98FD: 15 columns of 16 pixels from the camera plus 24 pixels, $990D), the others stay as
; they are, drawn in the nametables (the monsters are background tiles): that scan is what the
; margins widen.

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: the margin the host offers
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_LAYOUT     = EXT + $007    ; bit 5: the sprites' high bytes kept per sprite page
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
WIDE_OPTIONS_HI = EXT + $01D    ; R: the options' bits 8-15
WIDE_PAGE       = EXT + $00C    ; W: the sprite page built (its high bytes and flags cleared)
WIDE_SPRHI      = EXT + $100    ; W: sprite n's high byte of x at +4n, its flags at +4n+1
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

OPT_ENEMIES     = $01           ; bit 0: margin_enemies
OPT_NO_SLOWDOWN = $04           ; bit 2: no_slowdown
OPT_FREEZE      = $20           ; bit 5: margin_freeze
OPT_TINT        = $40           ; bit 6: margin_freeze_tint
OPT_ATTACKS     = $80           ; bit 7: hero_attacks_4_3
OPT_RESERVE     = $02           ; bit 9: margin_reserve

MAX_MARGIN      = 128           ; the room is 512 pixels across: 128 a side shows all of it
.ifndef HACK_LINES
HACK_LINES      = 18            ; with an objects' margin: measured (see the doc)
.endif
.ifndef HACK_LINES_0
HACK_LINES_0    = 1             ; the hooks' own cost without an objects' margin
.endif
.ifndef RESERVE_FREE
RESERVE_FREE    = 12            ; the object slots a margin's generator leaves free
.endif

; The game.
RESET_GO        = $FF90         ; the game's reset (LDX #$00 / STX $2000...)
CAMERA_X        = $5F           ; the camera across, units of 2 pixels; $60 its fraction
CAMERA_X_FRAC   = $60
CAMERA_Y        = $61
CAMERA_Y_FRAC   = $62
PAD             = $9D           ; player 1's buttons held (A $80, B $40, Select $20, Start $10)
PAD_PREV        = $9F           ; the same, last frame
PAD_SELECT      = $20
PLAYER_STATE    = $A6           ; per player: $80 not playing, $40 left the room, $20 dead
PLAYER_ACTION   = $0F           ; per player: stunned, exiting, teleporting (0: free)
FREE_HEAD       = $65           ; the first free object slot (negative: none)
OBJ_NEXT        = $0380         ; an object's next in its list
OBJ_X           = $0480
SPECIAL_SLOTS   = $0180         ; the 7 sprite-drawn objects' slots (negative: none)
CHR_LOWER       = $0C           ; $0C and up: the Hydra's room (wide special sprites)
PROJ_STATE      = $39           ; the 10 shots: negative inactive
PROJ_OWNER      = $2F           ; their owners (the Hydra's room: negative inactive)
PROJ_X          = $43           ; their x, units
ROOM_RULES      = $C4           ; bit 5: the room wraps across
WRAPS           = $20
SCAN_COLUMN     = $85           ; the scan's column
SCAN_COUNT      = $86           ; the columns left in the scan
OAM             = $0200

TRY_GENERATOR   = $9AAB         ; bank 1: a generator makes a monster next to it
DISPATCH_MOVING = $8FC0         ; bank 1: a moving object's handler
SCAN_GO         = $991B         ; bank 1: the scan after its column window is set
PROJ_SPRITES    = $9D6B         ; bank 1: the shots' sprites
COOLDOWNS       = $9824         ; bank 1: the frame's cooldowns and health drain
SCROLL_SHADOWS  = $A54C         ; bank 2: the PPU scroll of the next picture
POTION_BUTTON   = $9B96         ; bank 1: a player's potion button
EXIT_CONTACT    = $8318         ; bank 1: a player on an exit (A = $10: the next level)
HYDRA_BODY      = $9038         ; bank 1: the Hydra's body controller
SPECIAL_TILES   = $A7BD         ; bank 2: a special object's tiles
FADE_OUT        = $C25D         ; the fade to black before a panel (WaitForState0D)

; The hack's RAM.
WV_OM           = EXT + $200    ; the objects' margin, units (0: the original)
WV_C0           = EXT + $201    ; the game's own first column of the scan in progress
WV_T            = EXT + $202    ; scratch
WV_T2           = EXT + $203
WV_Y            = EXT + $204
WV_BLO          = EXT + $205    ; an object's screen x, 16 bits
WV_BHI          = EXT + $206
WV_FLAG         = EXT + $207    ; its sprites' flags (1: asleep tint)
WV_X            = EXT + $208
WV_K            = EXT + $209
WV_C            = EXT + $20A    ; the x is the camera's or more
WV_SIDE         = EXT + $20B    ; 0 right of the camera, $FF left

.segment "CODE"
.org $2000

; The reset (the vector at $FFFC points here instead of $FF90): the margin asked for, then the
; game's reset. Its three waits for the vblank loop on 15 cycles (STX 4, STX 4, LDA 4, BPL 3);
; this path takes 15 cycles more (LDA 2, STA 4, NOP 6, JMP 3): every wait ends on the game's own
; cycle, and the game runs as without the hack from there.
wide_boot:
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    NOP
    NOP
    NOP
    JMP      RESET_GO

; No slowdown (the component no_slowdown): the room frame's first call ($C489, in place of
; JSR $9824): nearly a frame more of CPU time (overclock 255), then the game's call.
wide_clock:
    LDA      #$FF
    STA      WIDE_OVERCLOCK
    JMP      COOLDOWNS

; Smooth scrolling (the component smooth_scroll): the room frame's call of the scroll shadows
; ($C4B9, in place of JSR $A54C), which the next NMI writes: the camera of the next picture, in
; pixels (twice the units, the fraction's top bit the odd pixel), across and down, with their
; fractions. Only rooms run this loop: the menus report nothing.
wide_smooth:
    JSR      SCROLL_SHADOWS
    LDA      CAMERA_X_FRAC
    ASL      A
    STA      REPORT + 3
    LDA      CAMERA_X
    ROL      A
    STA      REPORT + 1
    LDA      #$00
    ROL      A
    STA      REPORT + 2
    LDA      CAMERA_Y_FRAC
    ASL      A
    STA      REPORT + 6
    LDA      CAMERA_Y
    ROL      A
    STA      REPORT + 4
    LDA      #$00
    ROL      A
    STA      REPORT + 5
    LDA      #$0F                   ; x, its fraction, y, its fraction
    STA      REPORT
    RTS

; Level select (the component level_select): the room frame's potion call for player 1 ($C4C2,
; in place of LDX #$00 / JSR $9B96). Select pressed (held now, not last frame; the game reads
; Select nowhere in a room) sends each player in play, free (not stunned, exiting nor
; teleporting), through the game's own exit to the next level (HandlePlayerExitContact $8318 with
; the exit's id $10: level + 1, the exit's walk and fade, the room's end, the password panel).
wide_level:
    LDA      PAD
    AND      #PAD_SELECT
    BEQ      @done
    LDA      PAD_PREV
    AND      #PAD_SELECT
    BNE      @done
    LDX      #$01
@player:
    LDA      PLAYER_STATE,X
    AND      #$E0
    BNE      @next
    LDA      PLAYER_ACTION,X
    BNE      @next
    STX      WV_X
    TXA                             ; the "exit" is the player's own slot: he stays in place
    TAY
    LDA      #$10
    JSR      EXIT_CONTACT
    LDX      WV_X
@next:
    DEX
    BPL      @player
@done:
    LDX      #$00
    JMP      POTION_BUTTON

; ---------------------------------------------------------------------------------------------
; Enemies in the margins (the component margin_enemies, and in its code the bits of
; margin_freeze, margin_freeze_tint, the hero's attacks and margin_reserve).

; OM: the host's margin, at most 128 pixels, in units of whole columns (16 pixels); 0 with
; margin_enemies off or no margin: the original.
objects_margin:
    LDA      WIDE_OPTIONS
    AND      #OPT_ENEMIES
    BEQ      @done
    LDA      WIDE_HOST
    CMP      #MAX_MARGIN
    BCC      :+
    LDA      #MAX_MARGIN
:   LSR      A
    AND      #$F8
@done:
    RTS

; The scan's window ($990D, in place of LDA $5F / CLC / ADC #$0C / LSR x3 / STA $85 / LDA #$0F /
; STA $86, then on to $991B): from the camera plus 12 less OM, 15 columns plus OM's on each side,
; 32 at most (the whole room); the game's own first column kept for the margins' rules.
wide_window:
    JSR      objects_margin
    STA      WV_OM
    LDA      CAMERA_X
    CLC
    ADC      #$0C
    STA      WV_T
    LSR      A
    LSR      A
    LSR      A
    STA      WV_C0
    LDA      ROOM_RULES
    AND      #WRAPS
    BEQ      @flat
    LDA      WV_T                   ; a room that wraps: OM's columns each side, 32 at most
    SEC
    SBC      WV_OM
    LSR      A
    LSR      A
    LSR      A
    STA      SCAN_COLUMN
    LDA      WV_OM
    LSR      A
    LSR      A
    CLC
    ADC      #$0F
    CMP      #$21
    BCC      :+
    LDA      #$20
:   STA      SCAN_COUNT
    RTS
@flat:                              ; a room that does not wrap: the extra columns stop at its
    LDA      WV_T                   ; edges (column 0, column 31); the game's own 15 are kept
    SEC                             ; whole, even where they wrap (camera past $80)
    SBC      WV_OM
    BCS      :+
    LDA      #$00
:   LSR      A
    LSR      A
    LSR      A
    STA      SCAN_COLUMN            ; the first column
    LDA      WV_OM
    LSR      A
    LSR      A
    LSR      A
    CLC
    ADC      WV_C0
    ADC      #$0E                   ; the last: the game's last plus OM's columns
    CMP      #$20
    BCC      :+
    LDA      WV_C0                  ; past column 31: the game's last, or 31
    CLC
    ADC      #$0E
    CMP      #$20
    BCS      :+
    LDA      #$1F
:   SEC
    SBC      SCAN_COLUMN
    CLC
    ADC      #$01
    STA      SCAN_COUNT
    RTS

; Carry set when the scan's column is in a margin: outside the game's own 15.
in_margin:
    LDA      SCAN_COLUMN
    SEC
    SBC      WV_C0
    AND      #$1F
    CMP      #$0F
    RTS

; A moving object of the scan ($9980, in place of JSR $8FC0): in a margin with margin_freeze on,
; it sleeps (not run, as the original leaves it off the screen) until the scan's own columns take
; it, or a shot hits it (a hit is the game's, in any column).
wide_move:
    JSR      in_margin
    BCC      @run
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BEQ      @run
    RTS
@run:
    JMP      DISPATCH_MOVING

; The Hydra's body controller ($9970, in place of JSR $9038) and the ability pickup $4B's
; drawing ($997A, in place of JSR $A7BD) follow the same sleep.
wide_hydra_body:
    JSR      in_margin
    BCC      @run
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BEQ      @run
    RTS
@run:
    JMP      HYDRA_BODY

wide_pickup:
    JSR      in_margin
    BCC      @run
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BEQ      @run
    RTS
@run:
    JMP      SPECIAL_TILES

; A generator of the scan ($996A, in place of JSR $9AAB): a placed room object like the
; monsters, so in a margin it sleeps with margin_freeze on; awake, with margin_reserve on, it makes
; a monster only while RESERVE_FREE slots stay free for the generators of the screen (the game
; itself needs two).
wide_generator:
    JSR      in_margin
    BCC      @run
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BNE      @skip
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_RESERVE
    BEQ      @run
    STY      WV_Y
    LDX      #RESERVE_FREE
    LDA      FREE_HEAD
@walk:
    TAY                             ; the next free slot (negative: none)
    BMI      @full
    LDA      OBJ_NEXT,Y
    DEX
    BNE      @walk
    TAY                             ; the slot past the reserve: free too?
    BMI      @full
    LDY      WV_Y
@run:
    JMP      TRY_GENERATOR
@full:
    LDY      WV_Y
@skip:
    RTS

; Where an object is from the camera (A: its x in units): WV_T its distance (8 bits), WV_SIDE 0
; right of the camera (or on the screen), $FF left. On the screen when below $80, as the game
; takes it. Past it, in a room that wraps, right up to $80 + OM, left from there; in a room that
; does not wrap, right when the object's x is the camera's or more (the room's own order), so that
; nothing past the room's far edge comes back on the other side.
classify:
    SEC
    SBC      CAMERA_X
    STA      WV_T
    LDA      #$00
    ROL      A                      ; 1: the x is the camera's or more
    STA      WV_C
    LDA      WV_T
    BPL      @right
    LDA      ROOM_RULES
    AND      #WRAPS
    BEQ      @flat
    LDA      #$80
    CLC
    ADC      WV_OM
    STA      WV_T2
    LDA      WV_T
    CMP      WV_T2
    BCC      @right
    BCS      @left
@flat:
    LDA      WV_C
    BNE      @right
@left:
    LDA      #$FF
    STA      WV_SIDE
    RTS
@right:
    LDA      #$00
    STA      WV_SIDE
    RTS

; The shots' band (bank 2 $B0FB, in place of SEC / SBC $5F / CMP #$02 / BCC / CMP #$80 / BCS,
; the carry then read by a BCS to the removal $B179; A the shot's x): a shot is removed outside
; [2, $80) of the camera, the screen. The monsters' shots (slots 0-7) get the margins, right below
; $80 + OM, left from 2 - OM; the players' (8-9) only with their attacks not limited to 4:3.
; Returns the carry set to remove.
wide_shot_band:
    JSR      classify
    LDA      WV_T
    CMP      #$02
    BCC      :+
    CMP      #$80
    BCC      @in                    ; the original's band
:   LDA      WV_OM
    BEQ      @out
    CPX      #$08
    BCC      @wide
    LDA      WIDE_OPTIONS
    AND      #OPT_ATTACKS
    BNE      @out
@wide:
    LDA      WV_SIDE
    BNE      @left
    LDA      #$80
    CLC
    ADC      WV_OM
    STA      WV_T2
    LDA      WV_T
    CMP      WV_T2
    BCC      @in
    BCS      @out
@left:
    LDA      #$02
    SEC
    SBC      WV_OM
    STA      WV_T2
    LDA      WV_T
    CMP      WV_T2
    BCS      @in
@out:
    SEC
    RTS
@in:
    CLC
    RTS

; A sprite-drawn object's x (bank 2 $A716, in place of LDA $0480,Y / SEC / SBC $5F / CMP #$7C /
; BCS $A77E): its distance to the camera in units, drawn when below $7C as the game draws it, or
; in a margin: right below $7C + OM, left from $F8 - OM up (its 16 pixels left of the screen).
; Returns it in A, the carry set to hide.
wide_special_x:
    LDA      OBJ_X,Y
    JSR      classify
    LDA      WV_T
    CMP      #$7C
    BCC      @in
    LDA      WV_OM
    BEQ      @out
    LDA      WV_SIDE
    BNE      @left
    LDA      #$7C
    CLC
    ADC      WV_OM
    STA      WV_T2
    LDA      WV_T
    CMP      WV_T2
    BCC      @in
    BCS      @out
@left:
    LDA      #$F8
    SEC
    SBC      WV_OM
    STA      WV_T2
    LDA      WV_T
    CMP      WV_T2
    BCS      @in
@out:
    LDA      WV_T
    SEC
    RTS
@in:
    LDA      WV_T
    CLC
    RTS

; The object's screen x on 16 bits from its x in A (units): twice its distance to the camera, less
; 512 on the left (classify).
screen_x:
    JSR      classify
    LDA      WV_T
    ASL      A
    STA      WV_BLO
    LDA      WV_SIDE
    BNE      @left
    ROL      A                      ; A was 0: the carry of the doubling, page 0 or 1
@left:
    STA      WV_BHI
    RTS

; One sprite at OAM offset Y of the object at WV_BLO/WV_BHI: its high byte, from its own x (a few
; pixels from the object's), and the object's flags. Hidden sprites (y 0) are left alone.
sprite_high:
    LDA      OAM,Y
    BEQ      @done
    LDA      OAM + 3,Y
    SEC
    SBC      WV_BLO
    BMI      @left
    LDA      WV_BHI                 ; right of the object's x: past $FF, the next page
    BCS      @put
    CLC
    ADC      #$01
    BCC      @put
@left:
    LDA      WV_BHI                 ; left of it: below 0, the page before
    BCC      @put
    SEC
    SBC      #$01
@put:
    BEQ      :+
    STA      WIDE_SPRHI,Y
:   LDA      WV_FLAG
    BEQ      @done
    STA      WIDE_SPRHI + 1,Y
@done:
    RTS

; Whether the object at slot Y sleeps in a margin (margin_freeze and its tint on, its column out
; of the scan's own): WV_FLAG 1 then.
sleeping:
    LDA      #$00
    STA      WV_FLAG
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE + OPT_TINT
    CMP      #OPT_FREEZE + OPT_TINT
    BNE      @done
    LDA      OBJ_X,Y
    LSR      A
    LSR      A
    LSR      A
    SEC
    SBC      WV_C0
    AND      #$1F
    CMP      #$0F
    BCC      @done
    LDA      #$01
    STA      WV_FLAG
@done:
    RTS

; The room frame's shots' sprites ($C4BF, in place of JSR $9D6B), the last sprites of the frame:
; then the overclock (255 with no_slowdown, HACK_LINES with an objects' margin, else HACK_LINES_0:
; measured, 2400 frames from power-on with the same inputs, see the doc) and the
; sprites' high bytes of the page: the 7 sprite-drawn objects and the 10 shots.
wide_sprites:
    JSR      PROJ_SPRITES
    LDA      WIDE_OPTIONS
    AND      #OPT_NO_SLOWDOWN
    BEQ      @lines
    LDA      #$FF
    BNE      @clock
@lines:
    LDA      WV_OM
    BNE      @margin
    LDA      #HACK_LINES_0
    BNE      @clock
@margin:
    LDA      #HACK_LINES
@clock:
    STA      WIDE_OVERCLOCK
    LDA      #$20
    STA      WIDE_LAYOUT
    LDA      #>OAM
    STA      WIDE_PAGE
    LDA      WV_OM
    BNE      :+
    RTS
:   LDX      #$06
@special:
    STX      WV_X
    LDY      SPECIAL_SLOTS,X
    BMI      @next
    JSR      sleeping
    LDA      OBJ_X,Y
    JSR      screen_x
    LDA      WV_X                   ; its sprites: 4 n + $48, $64, $80, $9C (and $54, $8C for
    ASL      A                      ; the Hydra's heads 0-2)
    ASL      A
    STA      WV_K
    CLC
    ADC      #$48
    TAY
    JSR      sprite_high
    LDA      WV_K
    CLC
    ADC      #$64
    TAY
    JSR      sprite_high
    LDA      WV_K
    CLC
    ADC      #$80
    TAY
    JSR      sprite_high
    LDA      WV_K
    CLC
    ADC      #$9C
    TAY
    JSR      sprite_high
    LDA      CHR_LOWER
    CMP      #$0C
    BCC      @next
    LDA      WV_X
    CMP      #$03
    BCS      @next
    LDA      WV_K
    CLC
    ADC      #$54
    TAY
    JSR      sprite_high
    LDA      WV_K
    CLC
    ADC      #$8C
    TAY
    JSR      sprite_high
@next:
    LDX      WV_X
    DEX
    BPL      @special
    LDA      #$00
    STA      WV_FLAG
    LDX      #$09                   ; the shots: sprite $20 + 4 k, x = 2 (x - camera), the
@shot:                              ; players' (8, 9) 2 (x - 2 - camera)
    CPX      #$08
    BCS      @state
    LDA      CHR_LOWER
    CMP      #$0C
    BCC      @state
    LDA      PROJ_OWNER,X
    BPL      @live
    BMI      @shot_next
@state:
    LDA      PROJ_STATE,X
    BMI      @shot_next
@live:
    STX      WV_X
    LDA      PROJ_X,X
    CPX      #$08
    BCC      :+
    SEC
    SBC      #$02
:   JSR      screen_x
    LDA      WV_X
    ASL      A
    ASL      A
    CLC
    ADC      #$20
    TAY
    JSR      sprite_high
    LDX      WV_X
@shot_next:
    DEX
    BPL      @shot
    RTS

; The room left for the pause's panel ($C517) or for good ($C54E), in place of JSR $C25D (the
; fade to black): the sprite page's high bytes and flags cleared, so that the panels' sprites,
; built in the same page, are not drawn in the margins; then the game's fade.
wide_leave:
    LDA      #>OAM
    STA      WIDE_PAGE
    JMP      FADE_OUT

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the Gauntlet (USA, Tengen) widescreen hack pack.

Usage: python -I tools/build.py <Gauntlet (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, mapper 206 (Namco 108: 128 KiB of PRG in
8 KiB banks, R6 at $8000, R7 at $A000, the file's banks 14 and 15 fixed at $C000 and $E000),
four-screen VRAM. A room runs with bank 1 at $8000 and bank 2 at $A000 (RunRoomGameplay $C42B).
A hook's place is written here as an 8 KiB bank of the file and a CPU address, or a CPU address of
the fixed banks; the pack counts in 16 KiB banks, of which only the low 14 bits of the address are
the offset. Each hook carries the game's bytes it replaces, checked by Zaxnes before it applies
them, with checks of the game's code the hack relies on. src/wide.s is assembled (ca65 + ld65,
run through WSL when not on the PATH) for $2000: the zone fantome, which Zaxnes shows to
instruction fetches from power-on, the extension unlocked, its registers and RAM at $3000-$3FFF.
Nothing goes in the game's free space and the ROM keeps its size. The margins are the decoder's
(Zaxnes, wide_decode/gauntlet.rs).
"""

NAME = 'Gauntlet (USA) widescreen'
SOURCE_CRC = 0xEC968C51         # Gauntlet (USA), Tengen licensed build, data without the header
# The builds: (name, region, places moved from the licensed build's). The unlicensed Tengen build
# differs only in bank 7's title data ($AE10-$AE62, $BC00-$BC21) and the CHR: no place moves.
BUILDS = {
    0xEC968C51: (NAME, 'ntsc', {}),
    0xCD50A092: ('Gauntlet (USA) (Unl) widescreen', 'ntsc', {}),
}
BUILD = BUILDS[SOURCE_CRC]       # set by main() for the build being made
MAPPERS = (4, 206)        # the header says 206 (Namco 108); Zaxnes' cart database takes the licensed build as MMC3
PRG_BANKS = 8                   # of 16 KiB
FIXED = 0x0F                    # the last 8 KiB bank, at $E000 (the one before it at $C000)

# The core, always applied: the reset vector only (the reset goes through the hack's code first:
# the margin asked for once, the reset's wait ending on the game's own cycle). No code of the
# hack runs in a frame but its components'.
HOOKS = [
    (0xFFFC, '90 ff', lambda s: bytes([s['wide_boot'] & 0xFF, s['wide_boot'] >> 8])),
]
# The monsters and the sprite-drawn objects in the margins, a component of their own (applied only
# with margin_enemies on; their code reads the bits of margin_freeze, margin_freeze_tint, the
# hero's attacks and margin_reserve): the object scan's column window (bank 1), its moving
# objects', generators', Hydra body's and pickups' calls, the shots' band (bank 2), the sprite-drawn objects'
# x (bank 2) and the room frame's last sprite call (the high bytes and the overclock).
ENEMIES = ('margin_enemies', 'Monsters in the margins', 'Monstres dans les marges', [
    ((1, 0x990D), 'a5 5f 18 69 0c 4a 4a 4a 85 85 a9 0f 85 86',
     lambda s: jsr(s['wide_window']) + jmp(0x991B)),
    ((1, 0x9980), '20 c0 8f', lambda s: jsr(s['wide_move'])),
    ((1, 0x996A), '20 ab 9a', lambda s: jsr(s['wide_generator'])),
    ((1, 0x9970), '20 38 90', lambda s: jsr(s['wide_hydra_body'])),
    ((1, 0x997A), '20 bd a7', lambda s: jsr(s['wide_pickup'])),
    ((2, 0xB0FB), '38 e5 5f c9 02 90 77 c9 80 b0 73',
     lambda s: jsr(s['wide_shot_band']) + bytes([0xB0, 0xB179 - 0xB100])),
    ((2, 0xA716), 'b9 80 04 38 e5 5f c9 7c b0 5e',
     lambda s: jsr(s['wide_special_x']) + bytes([0xB0, 0xA77E - 0xA71B])),
    (0xC4BF, '20 6b 9d', lambda s: jsr(s['wide_sprites'])),
    # The room left for the pause's panel and for good (JSR $C25D, the fade): the high bytes
    # cleared before the panels' sprites.
    (0xC517, '20 5d c2', lambda s: jsr(s['wide_leave'])),
    (0xC54E, '20 5d c2', lambda s: jsr(s['wide_leave'])),
])
# The game's code the hack relies on: (place, length): the reset, the room frame's loop around
# the hooks, the scan around its hooks, the routines the hooks go on to.
CHECKS = [(0xFF90, 0x13), ((1, 0x98FD), 0x10), ((1, 0x991B), 0x4F), ((1, 0x9983), 0x15),
          ((1, 0x9AAB), 0x04), ((1, 0x8FC0), 0x04), ((1, 0x9D6B), 0x04), ((1, 0x9824), 0x04),
          ((2, 0xA54C), 0x04), ((1, 0x9B96), 0x04), ((1, 0x8318), 0x0F), ((1, 0x85FD), 0x1E),
          ((2, 0xB0F7), 0x04), ((2, 0xB106), 0x10), ((2, 0xA720), 0x5E), (0xC25D, 0x1B)]
# The aids: (component, label, label_fr, hooks).
AIDS = [
    ENEMIES,
    # No slowdown: the room frame's first call (JSR $9824): the overclock first.
    ('no_slowdown', 'No slowdown', 'Sans ralentissements', [
        (0xC489, '20 24 98', lambda s: jsr(s['wide_clock'])),
    ]),
    # Smooth scrolling: the room frame's call of the scroll shadows (JSR $A54C).
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'D\u00e9filement liss\u00e9 (RAM du jeu)', [
        (0xC4B9, '20 4c a5', lambda s: jsr(s['wide_smooth'])),
    ]),
    # Invincible, bytes only, at the two places a player's health goes down: SubtractPlayerHealth
    # ($8F62, every hit: monsters' touch, Death, the shots, the lobbers', a player's shot with
    # damage on) takes the game's own invulnerability test as always on (LDA $AA,X made LDA #$20
    # before its BIT $B3C0 / BNE), and the health drain over time ($985C, one a second, more with
    # the protection effects) subtracts 0 (SBC #$01 made SBC #$00).
    ('invincible', 'Invincible (no damage, no health drain)',
     'Invincible (aucun d\u00e9g\u00e2t, la sant\u00e9 ne baisse plus)', [
        ((1, 0x8F64), 'b5 aa', 'a9 20'),
        ((1, 0x985F), 'e9 01', 'e9 00'),
    ]),
    # Level select: Select in a room sends the players through the game's own exit to the next
    # level (src/wide.s wide_level).
    ('level_select', 'Level select (Select in a room: next level)',
     'Choix du niveau (Select dans une salle : niveau suivant)', [
        (0xC4C2, 'a2 00 20 96 9b', lambda s: jsr(s['wide_level'])),
    ]),
]

# ---------------------------------------------------------------------------------------------
# The builder (8 KiB banks, the pack's in 16 KiB ones).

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
    and $E000)."""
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
    # mode (the hack keeps nothing an object needs: the margins' objects are the game's own).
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
    crc = zlib.crc32(data[:PRG_BANKS * 0x4000 + 0x10000])
    assert crc in BUILDS, f'not a known build of {NAME[:-11]}'
    BUILD = BUILDS[crc]
    if len(sys.argv) > 3 and sys.argv[2] == '--pack':
        pack(data, sys.argv[3])
        return
    sys.exit('usage: build.py <rom> --pack <out.zxpk>')


if __name__ == '__main__':
    main()
```
