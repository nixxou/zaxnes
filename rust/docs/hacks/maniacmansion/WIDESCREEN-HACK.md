# Maniac Mansion (USA): the widescreen hack

This document describes completely the modification of *Maniac Mansion (USA)* that Zaxnes ships
as a built-in hack pack, with its USA beta and its six European builds. The appendices hold the
new code and the build script, which writes every hook after checking the bytes it replaces.

Studied from the game's own code, disassembled locally (`maniacmansionwide/disasm/zaxnes-local`:
the fixed bank and bank 0 as linear listings, `HANDOFF.md` and `ram.inc` for the facts, each
checked with the probe). The two public repositories copied beside it are not disassemblies of the
code: `gzip-decoded` (a mod that decodes the game's graphics) names the room loader's addresses
and lists every room's layout header; `dovgalyuk-mm-nes-reverse` reads the game's resource index.

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Maniac Mansion (USA)*, MMC1, 256 KiB PRG (16 banks of 16 KiB, the last fixed at `$C000`), CHR-RAM, battery |
| Source data (iNES header excluded) | CRC-32 `0D9F5BD1` |
| Pack | `maniacmansion-widescreen.zxpk` (format 2, NTSC, MMC1), also taken by the USA beta (`DE0C29A9`) |
| European packs | `maniacmansion-europe-widescreen.zxpk` (`F59CFC3D`), and the same with `france` (`F4B70BFE`), `germany` (`60EA98A0`), `italy` (`DC529482`), `spain` (`F5B2AFCA`), `sweden` (`3F2BDA65`): PAL |
| Changes | new code in the zone fantome (`$2000`; the extension's registers and RAM at `$3000`-`$3FFF`), hooks in the fixed bank and in bank 0; nothing in the game's free space |

## 2. The game

- **A SCUMM engine.** The kids, the Edisons, the tentacles and the others are actors (26 of them,
  their tables from `$6B0F` up: `$6B5D` + actor their room, `$6B77` + actor their y, `$6B91` +
  actor their x in 8-pixel columns). `$6100` is the actor the player controls (SCUMM's
  `VAR_EGO`), `$63C6` the room shown. The kids are actors 1 to 7 (Syd, Razor, Dave, Michael,
  Bernard, Wendy, Jeff), Fred, Edna and Ed 9 to 11, the tentacles 13 and 14.
- **The main loop** (`$C049`) runs a tick of the engine (scripts, walking, camera, actors drawn)
  and waits for its next one at `$C126` (`LDA $B8 / CMP $6119 / BCC`: `$B8` counts the NMIs since
  the tick began, `$6119` the frames a tick lasts). The keys: `$02` held (A `$80`, B `$40`, Select
  `$20`, Start `$10`, Up, Down, Left `$02`, Right `$01`), newly pressed B, Select and Start in
  `$2F`, read and cleared by `$FBB7` and given to the input script at `$F7B1`. Select cycles the
  verb in play; Start opens the pause menu, the room `$32` ("Back to the Mansion", save,
  restore, new game). The cursor is `$7116` (x) and `$7118` (y), moved by bank 0 `$94F8`.
- **A room** is drawn whole into the two nametables side by side (vertical mirroring) when the
  game enters it (`$C13A`, the room's layout loaded by `$E4B8`): room column c is plane column
  c + 2, the room's width in `$63B5` (its layout's first byte, 28 to 60 columns), rows 4 to 19 of
  the plane; the plane's other columns are blank (tile 0; the loader clears them: a 28-column room
  after a 60-column one leaves the second nametable all 0). Tile 0 is colour 1, black in the
  fourth palette, which the rooms' borders take. The room's objects (doors, items) are drawn
  into those nametables as their states change.
- **The camera.** Its centre `$6C33`, in columns, moves one column a tick towards its aim
  (`$E001`: following an actor, `$6C34` = 2, or panning, `$6C36`), kept within the room;
  `$6C31` = `$6C33` - 16 is the column at screen x 0. At `$E49D` the main loop sets the playfield's
  scroll `$07` = (`$6C33` - 14) x 8, 0 to 248, always the first nametable (`$00` bits 0-1 clear):
  the camera moves by whole 8-pixel columns.
- **The NMI** (`$E365`, through `JMP ($72D9)`): the sprites' DMA from `$0200` unless the sprite
  build runs (`$72B4`), the PPU queue (bank 0 `$834A`) and the sound (`$8304`) unless the main
  loop is switching banks (`$710D`), then, with a room shown (`$6D41`), the split: scroll 0 for
  the text line at the top, a wait for the sprite 0 hit, the playfield's scroll `$07` (`$E3C2`),
  a timed wait, scroll 0 for the verbs (`$E3D6`). The main loop has the frame's lines after that
  split only: the NMI ends near line 160.
- **The actors drawn** (`$D92A`, each tick): an actor of the room has one of four slots from the
  room's entry (`$D9E5`: `$6D22` + actor its slot, `$6CBE` + slot its x, `$6CC2` + slot its y),
  whatever the camera; it walks and acts by its scripts off the screen as on it. The visibility
  test (bank 0 `$97D0`) draws a slot whose column less `$6C31` is 1 to 31; its screen x
  (`$F36D`) is that times 8, the actor not placed past 0-255; its sprites (`$EC64`-`$EDCA`) are
  its picture's pieces at a signed offset from that x (flipped: `$6D4B` bit 6), each dropped when
  its x leaves 0-255 (`$ED48`-`$ED74`), each behind the room's objects where the room's mask says
  (`$DFBC`: a bitmap of 64 columns by rows at `$6D7C`, the column from the sprite's x plus
  `$6C31`). The sprite page is built with the NMI's DMA held off (`$72B4` = 1, `$D981`-`$D99E`),
  the unused sprites hidden after (`$EE2B`). No collision uses the sprites: the actors walk in the
  room's boxes in room coordinates.
- **The Edisons' capture.** An Edison who finds a kid sends him to the dungeon, the room 4, by the
  script opcode putActorInRoom (`$CFCC`, its store at `$CFD6`): seen when Ed, answering the
  doorbell, found Bernard in the hall `$0B` ("I got you! To the dungeon, intruder!"). A kid
  walks into a room through its door by another path (`$CBD9`, the store at `$CC09`).
- **No stage select, no debug menu** in the code looked at; the cheats of the disassembly's
  `docs/cheats.txt` move an actor by poking its room in the pause menu, which the game then loads
  through the camera's following of the kid (`$D256`: the kid's room loaded when it is not the
  one shown, the kid put in the room's nearest box by `$F416`).

## 3. The hack

- **The margins** are Zaxnes' margin decoder for this game
  (`rust/crates/zax-nes/src/wide_decode/maniacmansion.rs`): on the playfield's rows (plane rows
  4 to 19) each margin column is read from the nametables where the game drew the room (the
  row's own scroll, room column = plane column - 2), past the room's ends the blank tile, black,
  as the console shows the two blank columns at the room's ends; the text line, the verbs and the
  screen's first row (the split's vertical scroll `$EC` puts the plane's last row across the top
  edge) get the blank tile too. Nothing is decoded without the split (`$6D41` 0: the title, the
  character choice): their margins stay empty. The room is whole in the nametables, so the margins
  show every change the game makes there (a door opened, an item taken) as soon as it makes it;
  read with the game's own state, no copy of the screen. The decoder fills the host's whole
  margin by itself: a room is at most 480 pixels wide, so from 128 a side the whole room shows.
- **The core has no hook.** With every option off the game runs its own code, cycle for cycle:
  the decoder needs no ask, and with no margin asked for (`$5003` 0) the nametables show the 256
  pixels of the picture only, the decoder all the rest.
- **The characters in the margins** (component `margin_enemies`, on: its hooks applied only with
  the option, the core keeping it among the widescreen's options). Its first hook gives the
  frame's settings (`wide_nmi`, the NMI's end `$E400`, in place of `LDA $710D / STA $72D7`): the
  margin asked for (up to 248), the characters' margin OM (0 without margin), the background
  extents 0 (the nametables' own columns, which wrap past the room, never shown) and the sprites
  free of them (`$5007` bits 1 and 5), the overclock. Then only the drawing changes:
  - the visibility test (bank 0 `$97DE`, `wide_vis`) takes columns 1 - OM/8 to 31 + OM/8;
  - the actor's screen x (`$F377`, `wide_actx`) on 16 bits, -OM to 255 + OM, its high byte kept
    per slot (`WV_AXH`);
  - each sprite's x (`$ED2F`-`$ED76`, `wide_sprx`): the game's add (or flipped subtract) on 16
    bits, kept from -OM to 255 + OM, its high byte at `WIDE_SPRHI + 4n` (the x's place in the page
    less 3: `$30FD,X`);
  - the mask's column (`$ED9C`, `wide_maskcol`) from the sprite's 16-bit x, within the mask's 64
    columns: a kid in a margin goes behind the room's objects as on the screen;
  - the sprite page declared at the build's start (`$D981`, `wide_spr_start`), its high bytes
    kept per page (`$5007` bit 5); at its end (`$D99E`, `wide_spr_end`) the unused sprites are
    hidden before the DMA is allowed again, so that no sprite of the last build shows for a
    frame with its high byte cleared.
  With OM 0 (the option on, margin 0) every routine takes a quick way through the game's own
  work (its original tests, its scratch `$6D55`, the game's 8-bit mask column, an on-screen
  sprite at x 252-255 included); the hooks jump back past the game's code they replace (`JSR`
  then `JMP $EDAA` at `$ED9C`, `JMP $F387` at `$F377`), no padding run.
- **CPU time.** The main loop has only the lines after the NMI's split, so the hack's few hundred
  cycles a tick matter. With `margin_enemies` on and `no_slowdown` off the NMI's end asks for 6
  lines of overclock at margin 0 and 20 with a margin (USA; 40 and 40 for the European builds),
  which Zaxnes ends at the main loop's wait (`$C126`, the catalogue's `idle_loop`;
  `$C2E9`-`$C2FD` for the European builds); with `margin_enemies` off nothing asks for any.
  Measured with a camera panning to and fro over 2400 frames, the game's tick counter `$6C03`
  against the original's (`$19`): at margin 0, 0 lines `$04`, 2 `$10`, 4 `$17`, 5 `$18`, 6
  `$1A`; at 128, 12 lines `$FF`, 16 `$16`, 20 `$1A`. European build (`$74`): at 0, 8 lines `$67`,
  16 `$6C`, 24 `$70`, 32 `$73`, 40 `$74`; at 128, 24 `$67`, 32 `$6F`, 40 `$74`.
- **No slowdown** (component `no_slowdown`, on): the NMI's first test of the busy flags
  (`$E37F`, `LDA $710D / ORA $72D8`, its flags kept for the `BNE`) asks for overclock 255.
- **Smooth scrolling** (component `smooth_scroll`): the camera of the picture the next frame
  shows, the scroll `$07` the next split writes: each frame after the NMI's split (`$E3E0`, the
  same two instructions), and where the main loop sets a new scroll (`$E4B5`, `STA $07 / RTS`),
  written last in that frame. In a room only (`$6D41`). The camera moves by whole 8-pixel columns:
  no fraction. (First reported from the NMI alone: one picture late on every move, as the
  probe's report showed; the store at `$E4B5` fixed it.)
- **Invincible** (component `invincible`, off): the script opcode putActorInRoom's store
  (`$CFD4`, `wide_put_room`, in place of `LDX $D7 / STA $6B5D,X`) puts no kid (actors 1 to 7) in
  the dungeon: he stays in his room, free, and the capture's script goes on without him (the
  dungeon shown with the Edison alone, then the game back to the kid played). The kids still
  walk into the dungeon through its door (`$CC09`, untouched). The puzzles' deaths (the
  microwaved hamster, the drained pool, the radioactive water...) are the story's, scripted in
  their own ways: they stay, and the label says so. The game has no invincibility of its own.
- **Level select** (component `level_select`): a room select, the game having no stages. In the
  pause menu (room `$32`), Select (`$F7B1`, the keys' read, `wide_level`) moves the kid played
  (`$6100`) to the next room of the house, Left held + Select to the previous one; "Back to the
  Mansion" then loads that room the game's own way (`$D256`), the kid put in its nearest walking
  box (`$F416`). The rooms offered: 1 to `$26` but the bottom of the pool (2: the pool full, he
  would drown), the dungeon (4), the stairs the purple tentacle blocks (`$0C`), the crawl space,
  the lab and the purple tentacle's room (`$1D`-`$1F`, the story's last rooms) and the cut scenes
  (`$20`-`$23`). Each press is one room (the game's newly pressed byte); the key is eaten, so the
  pause menu's own Select does nothing more. The story's flags are not changed: a room reached so
  is as walked to.

Not here, for this game:

- **Asleep characters and their tint** (`margin_freeze`, `margin_freeze_tint`): nothing is made
  ahead. Every actor of the room has its slot from the room's entry (`$D9E5`, whatever the camera)
  and acts by its scripts off the screen as on it; the hack draws them only, it makes none.
- **Attacks 4:3**: the kids have no attacks, shots or thrown things; nothing hits anything.
- **Edge spawns** (`margin_edge_spawns`): no generator; the actors come and go by the scripts'
  putActorInRoom and the rooms' doors.
- **The reserve and slotless sleepers** (`margin_reserve`, `margin_freeze_slotless`): the four
  actor slots are given at the room's entry to the actors in the room, whatever the camera; the
  margins take none, so no actor of the original ever lacks one.
- **The Japanese build** (`3DA2085E`) is another game (Jaleco's own Famicom version, UNROM, no
  common code): a port of its own, not done yet.

## 4. Options and aids

| Key | Bit | Default | What it does |
|---|---|---|---|
| `margin_enemies` | 0 | on | the room's characters drawn in the margins (up to 248 pixels) |
| `invincible` | 1 | off | no kid locked in the dungeon by the Edisons; the puzzles' deaths remain |
| `no_slowdown` | 2 | on | extra CPU time each frame (overclock 255): no lag |
| `smooth_scroll` | 3 | off | the camera (the playfield's scroll) reported to Zaxnes |
| `level_select` | 4 | off | in the pause menu, Select: next room (Left + Select: previous), then Back to the Mansion |

With the widescreen off, the game is the original (the pack's widescreen is not applied). With it
on and every option off, no byte of the game is changed: the game is the original cycle for
cycle, its RAM equal to the original's on every frame (section 5), the margins the decoder's.
With an option on, its hooks' work and overclock take their share of the frame (section 3).

## 5. Checks

- The margins (M = 128 and 248): the yard (room 1, 60 columns) panning from end to end, the
  mansion, the mailbox, the fence and the sky in the margins, joined to the centre, black past
  the room's ends; a 28-column room (the hall `$0B`, the pause menu) black around; the living room
  (3) at its left end black from its door on. The text line, the verbs and the top line black.
  The title and the character choice plain.
- The characters: Dave, Razor and Bernard in the yard, the camera panned away (its aim pinned):
  drawn in the left margin out to its edge (x -128 at margin 128, the whole room at 248), and
  Dave in the right margin at x 320 behind the porch's
  bushes as on the screen (the mask). The centre at margin 128 the same as without the pack pixel
  for pixel on still frames (26 pixels of the cursor, whose colour cycles, on one).
- Parity, every option off (the packs of the seven builds): from power-on through the title, the
  character choice, the intro and the yard (the kid walked left, right and back), RAM, PRG-RAM,
  nametables and the picture's centre equal to the original's at every frame checked (USA 1500 to
  10000; the six European builds 3000 to 10000), at margin 0 and at 128. (An earlier pack kept
  the characters' hooks in the core: 14 lines of overclock left the timers `$61D5`/`$61D7`, the
  scripts' delays `$7266`-`$72AB` and the sound's counters a tick apart.)
- Smooth scrolling (`SMOOTHLOG`, the yard panning): 399 frames, the reported camera equal to the
  picture's playfield on every one, at margin 0 and 128 (62 moving frames); European build the
  same (31 moving frames).
- No slowdown: the overclock written 255; off, 6 (20 with the characters' margin), 0 with the
  characters off.
- Invincible: Ed answering the doorbell finds Bernard in the hall `$0B`: without the option
  Bernard goes to room 4 (written at `$CFD6`) and the camera follows him into the dungeon; with
  it Bernard stays in `$0B` over 2400 frames, the capture's lines played in the empty dungeon,
  then the game back to Dave in the yard.
- Level select: from the yard, 1 to 27 presses of Select in the pause menu then Back to the
  Mansion: every room of the list loaded (`$63C6` = 3, 5, 6, 7, 8, 9, `$0A`, `$0B`, `$0D` ...
  `$1C`, `$24`, `$25`, `$26`) and Dave walking there after a click (his slot's x moved); Left +
  Select twice: `$26` then `$25`.
- Builds: the beta and the six European builds, each with all its parts found (`PACKDBG`: the 8
  core checks, the 7 places of the characters, every aid), run from power-on through the
  character choice into the yard, then
  into the mansion's front (room 1) with the camera panned: margins and characters as in the USA
  build; the beta's and the European build's room select checked (room 1 reached).
- Not checked in play: the capture of a kid by Edna or Fred (none met: they wait in room 0 at the
  game's start), the invincible in the European builds (their hook's bytes checked only), the
  rooms past the story's gates (the lab), a vertical margin.

### A. `src/wide.s`

```asm
; Maniac Mansion (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates and the extension's RAM). Its registers and RAM are at
; $3000-$3FFF. Talks to the Zaxnes widescreen extension (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The game (a SCUMM engine) loads a whole room into the two nametables when it enters it: room
; column c is nametable column c + 2 (the first nametable's columns 2-31, then the second's
; 0-29), the room 28 to 60 columns wide, the columns past it blank. The camera scrolls the
; playfield by whole 8-pixel columns ($07, set from the camera's centre $6C33 at $E49D), between
; a text line at the top and the verbs at the bottom, which the NMI's split keeps at scroll 0.
; The margins are the decoder's (Zaxnes, wide_decode/maniacmansion.rs): the room's columns read
; from the nametables, black past the room's ends and beside the text line and the verbs. The
; nametables' own columns are never shown in the margins (no margin asked for, or the extents
; 0), the sprites free of them.
;
; The characters (the kids, the Edisons, the tentacles...) are the room's actors: four slots,
; given at the room's entry (whatever the camera), each actor walking and acting by its scripts
; off the screen as on it. Only the drawing is cut at the screen's edge: the visibility test
; (bank 0 $97D0), the actor's screen x ($F36D) and each sprite's x ($ED08-$ED77). The hack widens
; those three by the objects' margin and gives each sprite its x's high byte.

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: the margin the host offers
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_LEFT       = EXT + $004    ; W: how far left of x = 0 the background may show
WIDE_RIGHT      = EXT + $005    ; W: how far right of x = 255 the background may show
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_LAYOUT     = EXT + $007    ; bit 1: the sprites free of the extents; bit 5: the sprites' high
                                ; bytes kept per sprite page
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
WIDE_PAGE       = EXT + $00C    ; W: the sprite page built (its high bytes cleared)
WIDE_SPRHI      = EXT + $100    ; W: sprite n's high byte of x at +4n
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

OPT_ENEMIES     = $01           ; bit 0: margin_enemies (the characters in the margins)
OPT_NO_SLOWDOWN = $04           ; bit 2: no_slowdown

MAX_MARGIN      = 248           ; the decoder fills any margin the host offers
; The main loop has the frame's lines below the NMI's split only (the NMI waits for the sprite 0
; hit and the bottom split, line 160): the hack's cycles a tick matter. Asked for by the
; characters' component only (off: no overclock, the game's own code). Measured over 2400 frames
; of a camera panning to and fro (lag2.ps1), margin_enemies on, the game's tick counter $6C03
; against the original's ($19): at margin 0, 0 lines $04, 2 $10, 4 $17, 5 $18, 6 $1A; at margin
; 128, 12 lines $FF, 16 $16, 20 $1A. European build ($74, build.py): at 0, 8 lines $67, 16 $6C,
; 24 $70, 32 $73, 40 $74; at 128, 24 $67, 32 $6F, 40 $74.
.ifndef HACK_LINES
HACK_LINES      = 20            ; with the characters' margin
.endif
.ifndef HACK_LINES_0
HACK_LINES_0    = 6             ; the option on at margin 0
.endif

; The hack's RAM (EXT + $200 up).
WV_M            = EXT + $200    ; the margin of this frame
WV_OM           = EXT + $201    ; the objects' margin of this frame (0: the original)
WV_LO           = EXT + $202    ; scratch
WV_HI           = EXT + $203
WV_SG           = EXT + $204
WV_T            = EXT + $205
WV_SX           = EXT + $206
WV_LASTHI       = EXT + $207    ; the last sprite's x high byte (its mask column)
WV_AXH          = EXT + $210    ; the actor slots' x high bytes (4)

; The game.
SCROLL_X        = $07           ; the playfield's scroll across (0-248, first nametable)
SPLIT_ON        = $6D41         ; the NMI's split on: a room is shown
ROOM            = $63C6         ; the current room
CAM_LEFT        = $6C31         ; the camera's left column ($6C33 - 16: screen x 0)
SLOT            = $B7           ; the actor slot drawn
SLOT_X          = $6CBE         ; a slot's x, in room columns
FLIP            = $6D4B         ; bit 6: the actor's picture flipped
; The two routines the hack calls, the USA's places (the European builds give theirs: build.py).
.ifndef KEYS_NEW
KEYS_NEW        = $FBB7         ; the keys newly pressed (B $40, Select $20, Start $10), cleared
.endif
PAD_HELD        = $02           ; the buttons held (A $80 B $40 Sel $20 St $10 U D L $02 R $01)
EGO             = $6100         ; the actor the player controls (SCUMM's VAR_EGO)
ACTOR_ROOM      = $6B5D         ; each actor's room
ROOM_PAUSE      = $32           ; the pause menu's room
SPRITE_PAGE     = $02
.ifndef HIDE_REST
HIDE_REST       = $EE2B         ; the sprite build's end: the unused sprites hidden
.endif

.segment "CODE"
.org $2000

; ---------------------------------------------------------------------------------------------
; The core has no hook: with every option off the game runs its own code, cycle for cycle. Its
; margins need none: the decoder fills the host's whole margin, and with no margin asked for the
; nametables show only the 256 pixels of the picture.
;
; The frame's settings, the first hook of the characters' component (margin_enemies): the NMI's
; end ($E400, in place of LDA $710D / STA $72D7), after its split. The margin asked for (at most
; 248), the objects' margin, the sprites' high bytes kept per page and free of the extents, the
; extents 0 (power-on $FF: the decoder alone draws the background's margins), the overclock.
wide_nmi:
    LDA      WIDE_HOST
    CMP      #MAX_MARGIN + 1
    BCC      :+
    LDA      #MAX_MARGIN
:   AND      #$F8
    STA      WIDE_REQ
    STA      WV_M
    LDA      WIDE_OPTIONS
    AND      #OPT_ENEMIES
    BEQ      :+
    LDA      WV_M
:   STA      WV_OM
    LDA      #$22
    STA      WIDE_LAYOUT
    LDA      #$00
    STA      WIDE_LEFT
    STA      WIDE_RIGHT
    LDA      WIDE_OPTIONS
    AND      #OPT_NO_SLOWDOWN       ; no_slowdown asks for its own 255 (wide_clock)
    BNE      :++
    LDA      #HACK_LINES_0          ; (margin_enemies off: this component not applied, no overclock)
    LDX      WV_OM
    BEQ      :+
    LDA      #HACK_LINES
:   STA      WIDE_OVERCLOCK
:   LDA      $710D                  ; the game's two instructions
    STA      $72D7
    RTS

; ---------------------------------------------------------------------------------------------
; The characters in the margins (the component margin_enemies).

; The visibility test (bank 0 $97DE, in place of LDA $6CBE,X / SEC / SBC $6C31 ..., the game's
; store at $9801 after it): the actor in slot X is drawn when its column less the camera's left
; one is 1 to 31; the hack takes 1 - OM/8 to 31 + OM/8. A = 1 drawn, 0 not. X kept.
wide_vis:
    LDA      WV_OM
    BNE      :+
    LDA      SLOT_X,X               ; no characters' margin: the game's test
    SEC
    SBC      CAM_LEFT
    BEQ      @no
    CMP      #$20
    BCS      @no
    LDA      #$01
    RTS
:   LSR      A
    LSR      A
    LSR      A
    STA      WV_HI                  ; the margin in columns
    LDA      SLOT_X,X
    SEC
    SBC      CAM_LEFT               ; the column on the screen, signed
    CLC
    ADC      WV_HI                  ; t = it + margin: drawn for 1 <= t <= 31 + 2 margin
    BMI      @no
    BEQ      @no
    STA      WV_LO
    LDA      WV_HI
    ASL      A
    CLC
    ADC      #31
    CMP      WV_LO
    BCC      @no
    LDA      #$01
    RTS
@no:
    LDA      #$00
    RTS

; The actor's screen x ($F377, in place of LDA $6CBE,X / SEC / SBC $6C31 / ASL / BCS / ASL /
; BCS / ASL / BCS: the screen x is its column less the camera's left one, times 8, the actor not
; placed (its x 0, its y not computed) past 0-255). The hack takes -OM to 255 + OM, the high
; byte kept for its sprites in WV_AXH + X. Returns the low byte with the carry clear, or the
; carry set: not placed. X kept.
wide_actx:
    LDA      WV_OM
    BNE      :+
    LDA      SLOT_X,X               ; no characters' margin: the game's test
    SEC
    SBC      CAM_LEFT
    ASL      A
    BCS      @out0
    ASL      A
    BCS      @out0
    ASL      A
    BCS      @out0
    RTS                             ; carry clear: placed
@out0:
    RTS                             ; carry set: not placed
:   LDA      #$00
    STA      WV_HI
    LDA      SLOT_X,X
    SEC
    SBC      CAM_LEFT
    BPL      :+
    DEC      WV_HI
:   ASL      A
    ROL      WV_HI
    ASL      A
    ROL      WV_HI
    ASL      A
    ROL      WV_HI
    STA      WV_LO
    LDA      WV_HI
    BEQ      @in
    CMP      #$FF
    BNE      @right
    LDA      WV_OM                  ; left: x >= -OM
    BEQ      @out
    LDA      #$00
    SEC
    SBC      WV_OM
    STA      WV_T
    LDA      WV_LO
    CMP      WV_T
    BCC      @out
    BCS      @in
@right:
    CMP      #$01                   ; right: x < 256 + OM
    BNE      @out
    LDA      WV_LO
    CMP      WV_OM
    BCS      @out
@in:
    LDA      WV_HI
    STA      WV_AXH,X
    LDA      WV_LO
    CLC
    RTS
@out:
    LDA      #$00
    STA      WV_AXH,X
    SEC
    RTS

; Each sprite's x ($ED2F, in place of the game's add and its wrap tests, $ED2F-$ED76): A the
; sprite's offset (signed, -32 to 31), the actor's screen x $6D4D... $6D4E and its high byte;
; flipped (bit 6 of $6D4B) x = base - offset - 8, else base + offset. The game drops a sprite
; whose x leaves 0-255; the hack keeps -OM to 255 + OM and writes the high byte at
; WIDE_SPRHI + 4n (X = 4n + 3, the x's place in the page). Returns the low byte, carry clear,
; or the carry set: dropped. X and Y kept.
wide_sprx:
    STA      WV_T
    LDA      WV_OM
    BNE      :+
    JMP      @game
:   STX      WV_SX
    LDX      SLOT
    LDA      WV_AXH,X
    STA      WV_HI
    LDX      WV_SX
    BIT      FLIP
    BVS      @flip
    LDA      #$00
    STA      WV_SG
    LDA      WV_T
    BPL      :+
    DEC      WV_SG
:   CLC
    ADC      $6D4E
    STA      WV_LO
    LDA      WV_SG
    ADC      WV_HI
    STA      WV_HI
    JMP      @test
@flip:
    LDA      WV_T                   ; t = offset + 8 (-24 to 39)
    CLC
    ADC      #$08
    STA      WV_T
    LDA      #$00
    STA      WV_SG
    LDA      WV_T
    BPL      :+
    DEC      WV_SG
:   LDA      $6D4E
    SEC
    SBC      WV_T
    STA      WV_LO
    LDA      WV_HI
    SBC      WV_SG
    STA      WV_HI
@test:
    LDA      WV_HI
    BEQ      @in
    CMP      #$FF
    BNE      @right
    LDA      WV_OM                  ; left: x >= -OM
    BEQ      @out
    LDA      #$00
    SEC
    SBC      WV_OM
    STA      WV_T
    LDA      WV_LO
    CMP      WV_T
    BCC      @out
    BCS      @in
@right:
    CMP      #$01                   ; right: x < 256 + OM
    BNE      @out
    LDA      WV_LO
    CMP      WV_OM
    BCS      @out
@in:
    LDA      WV_HI
    STA      WV_LASTHI
    STA      WIDE_SPRHI - 3,X
    LDA      WV_LO
    CLC
    RTS
@out:
    SEC
    RTS
; No characters' margin: the game's own add and wrap tests ($ED2F-$ED76), its scratch $6D55
; included, the carry clear for a sprite kept (A its x), set for one dropped.
@game:
    LDA      WV_T
    BIT      FLIP
    BVS      @gflip
    CLC
    ADC      $6D4E
    JMP      @gtest
@gflip:
    CLC
    ADC      #$08
    STA      $6D55
    LDA      $6D4E
    SEC
    SBC      $6D55
@gtest:
    BPL      @gpos
    BVS      @gkeep
    BCS      @gkeep
    STA      $6D55
    LDA      $6D4E
    BMI      @gkeep55
    SEC
    RTS
@gpos:
    BVS      @gkeep
    BCC      @gkeep
    STA      $6D55
    LDA      $6D4E
    BPL      @gkeep55
    SEC
    RTS
@gkeep55:
    LDA      $6D55
@gkeep:
    CLC
    RTS

; The sprite's mask column ($ED9C, in place of LDA $1B / CLC / ADC #$04 / AND #$F8 / LSR / LSR /
; LSR / CLC / ADC $6C31; the game's STA $1B after it): the room column under the sprite's
; middle, for the background's mask ($DFBC). With an objects' margin, from the x's 16 bits and
; kept within the mask's 64 columns; without, the game's own sum.
wide_maskcol:
    LDA      WV_OM
    BNE      :+
    LDA      $1B
    CLC
    ADC      #$04
    AND      #$F8
    LSR      A
    LSR      A
    LSR      A
    CLC
    ADC      CAM_LEFT
    RTS
:   LDA      $1B
    CLC
    ADC      #$04
    STA      WV_LO
    LDA      WV_LASTHI
    ADC      #$00
    ASL      A                      ; (x + 4) >> 3 on 16 bits: the high byte's 5 bits
    ASL      A
    ASL      A
    ASL      A
    ASL      A
    STA      WV_T
    LDA      WV_LO
    LSR      A
    LSR      A
    LSR      A
    ORA      WV_T
    CLC
    ADC      CAM_LEFT
    CMP      #$C0                   ; left of the room: its first column
    BCC      :+
    LDA      #$00
:   CMP      #$40
    BCC      :+
    LDA      #$3F
:   RTS

; The sprite build's start ($D981, in place of LDA #$01 / STA $72B4: the NMI leaves the page
; alone while it is built): the page's high bytes cleared, then the game's store.
wide_spr_start:
    LDA      #SPRITE_PAGE
    STA      WIDE_PAGE
    LDA      #$01
    STA      $72B4
    RTS

; The sprite build's end ($D99E, in place of LDA #$00 / STA $72B4, then on past the game's
; JSR $EE2B at $D9A3, which the hook's BCS skips): with an objects' margin the unused sprites
; are hidden before the NMI may copy the page again, so that no sprite of the last build shows
; for a frame with its high byte cleared; without, the game's order.
wide_spr_end:
    LDA      WV_OM
    BEQ      :+
    JSR      HIDE_REST
    LDA      #$00
    STA      $72B4
    SEC
    RTS
:   LDA      #$00
    STA      $72B4
    JSR      HIDE_REST
    SEC
    RTS

; ---------------------------------------------------------------------------------------------
; The aids (components; each finds its own bytes).

; No slowdown (the component no_slowdown): the NMI's test of the game's busy flags ($E37F, in
; place of LDA $710D / ORA $72D8, its flags kept for the BNE after it): nearly a frame more of
; CPU time each frame (overclock 255).
wide_clock:
    LDA      #$FF
    STA      WIDE_OVERCLOCK
    LDA      $710D
    ORA      $72D8
    RTS

; Smooth scrolling (the component smooth_scroll): the camera of the picture the next frame
; shows, the playfield's scroll $07 the next NMI's split writes. Each frame at the NMI's second
; test of the busy flags ($E3E0, the same two instructions), after its split: the scroll, which
; the next picture keeps unless the main loop moves the camera; and where the main loop moves it
; ($E4B5, its STA $07 / RTS), the new scroll, written last in that frame. In a room only (the
; split on). The camera moves by whole 8-pixel columns: no fraction.
wide_smooth:
    JSR      report_scroll
    LDA      $710D
    ORA      $72D8
    RTS

wide_smooth_set:
    STA      SCROLL_X
report_scroll:
    LDA      SPLIT_ON
    BEQ      :+
    LDA      SCROLL_X
    STA      REPORT + 1
    LDA      #$00
    STA      REPORT + 2
    LDA      #$01                   ; x
    STA      REPORT
:   RTS

; Invincible (the component invincible): the script opcode putActorInRoom ($CFD4, in place of
; LDX $D7 / STA $6B5D,X: actor $D7 to room A). An Edison (Ed, Edna, Fred) who catches a kid sends
; him to the dungeon so (room 4, seen at $CFD6 when Ed found Bernard in the hall); no kid (actors
; 1 to 7) is put there: he stays in his room, the capture's script going on without him. The
; kids walk into the dungeon through its door by another path ($CC09, a room's exit), kept.
; The flags are the store's (the game's CMP #$00 follows).
DUNGEON         = $04
wide_put_room:
    LDX      $D7
    CMP      #DUNGEON
    BNE      :+
    CPX      #$01
    BCC      :+
    CPX      #$08
    BCS      :+
    LDA      ACTOR_ROOM,X           ; a kid: his own room kept
:   STA      ACTOR_ROOM,X
    RTS

; Level select (the component level_select): the keys' read of the main loop ($F7B1, in place of
; JSR $FBB7). In the pause menu (the room $32), Select moves the kid the player controls to the
; next room of the house (Left held: the previous one); "Back to the mansion" then loads that
; room the game's own way (the camera follows the kid into his room, $D256), the kid placed in
; the room's nearest walking box ($F416). The key is eaten; elsewhere the game's keys.
wide_level:
    JSR      KEYS_NEW
    CMP      #$20
    BNE      @done
    LDX      ROOM
    CPX      #ROOM_PAUSE
    BNE      @keep
    LDX      EGO
    LDA      ACTOR_ROOM,X
    TAX
@next:
    LDA      PAD_HELD
    AND      #$02
    BNE      @prev
    INX
    CPX      #$27
    BCC      :+
    LDX      #$01
:   JMP      @test
@prev:
    DEX
    BNE      :+
    LDX      #$26
:
@test:
    JSR      house_room
    BCS      @next
    TXA
    LDX      EGO
    STA      ACTOR_ROOM,X
    LDA      #$00
    RTS
@keep:
    LDA      #$20
@done:
    RTS

; Carry clear when X is a room of the house the select offers: 1 to $26 but the bottom of the
; pool (2), the dungeon (4), the stairs the tentacle blocks ($0C), the crawl space, the lab and
; the purple tentacle's room ($1D-$1F) and the cut scenes ($20-$23).
house_room:
    CPX      #$02
    BEQ      @no
    CPX      #$04
    BEQ      @no
    CPX      #$0C
    BEQ      @no
    CPX      #$1D
    BCC      @yes
    CPX      #$24
    BCC      @no
    CPX      #$27
    BCS      @no
@yes:
    CLC
    RTS
@no:
    SEC
    RTS

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the Maniac Mansion (USA) widescreen hack pack.

Usage: python -I tools/build.py <Maniac Mansion (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC1 (16 banks of 16 KiB, the last fixed
at $C000), each hook a 16 KiB bank and a CPU address with the game's bytes it replaces, checked by
Zaxnes before it applies them, with checks of the game's code the hack relies on. src/wide.s is
assembled (ca65 + ld65, run through WSL when not on the PATH) for $2000: the zone fantome, which
Zaxnes shows to instruction fetches from power-on, the extension unlocked, its registers and RAM
at $3000-$3FFF. Nothing goes in the game's free space and the ROM keeps its size. The margins are
the decoder's (Zaxnes, wide_decode/maniacmansion.rs): the room the game keeps whole in its two
nametables.
"""

NAME = 'Maniac Mansion (USA) widescreen'
SOURCE_CRC = 0x0D9F5BD1         # Maniac Mansion (USA), data without the header

# The European builds (English, French, German, Italian, Spanish, Swedish; PAL) are a later
# version of the engine: the same RAM, the code moved (their NMI's split is rewritten, the main
# loop's wait scaled for 50 Hz), the fixed bank's end placed by each language's texts. The places
# below were found by their bytes, the game's ROM addresses left out (the scratch's mapper2.py),
# and checked by the builder as every hook is. The USA beta has the USA's code at every place.
EUROPE_COMMON = {
    0xE400: 0xE431, 0xE37F: 0xE3B7, 0xE3E0: 0xE411, (0, 0x97DE): (0, 0x991F),
    (0, 0x9801): (0, 0x9942), 0xF377: 0xF3AD, 0xF387: 0xF3BD, 0xED2F: 0xED65, 0xED77: 0xEDAD,
    0xEDC1: 0xEDF7, 0xED9C: 0xEDD2, 0xEDAA: 0xEDE0, 0xD981: 0xD9B6, 0xD99E: 0xD9D3,
    0xD9A3: 0xD9D8, 0xE4B5: 0xE4EB, 0xE49D: 0xE4D3, 0xCFD4: 0xD1B5, 0xEE2B: 0xEE61,
}


def europe(name, keys_read, keys_new):
    """A European build: the common places, its keys' read ($F7B1) and routine ($FBB7)."""
    moved = dict(EUROPE_COMMON)
    moved.update({0xF7B1: keys_read, 0xFBB7: keys_new})
    # The overclock measured on the European build as on the USA's (wide.s), margin_enemies on:
    # its tick counter $6C03 after 2400 frames equal to the original's ($74) with 40 lines (32:
    # $73) at margin 0, 40 at 128 (32: $6F).
    return (name, 'pal', moved, [f'KEYS_NEW=${keys_new:04X}', 'HIDE_REST=$EE61', 'HACK_LINES_0=40',
                                 'HACK_LINES=40'])


# The builds: (name, region, places moved from the USA's, assembler defines).
BUILDS = {
    0x0D9F5BD1: (NAME, 'ntsc', {}, []),
    0xDE0C29A9: ('Maniac Mansion (USA) (Beta) widescreen', 'ntsc', {}, []),
    0xF59CFC3D: europe('Maniac Mansion (Europe) widescreen', 0xF7E7, 0xFBED),
    0xF4B70BFE: europe('Maniac Mansion (France) widescreen', 0xF806, 0xFC0E),
    0x60EA98A0: europe('Maniac Mansion (Germany) widescreen', 0xF802, 0xFC08),
    0xDC529482: europe('Maniac Mansion (Italy) widescreen', 0xF801, 0xFC09),
    0xF5B2AFCA: europe('Maniac Mansion (Spain) widescreen', 0xF805, 0xFC0C),
    0x3F2BDA65: europe('Maniac Mansion (Sweden) widescreen', 0xF800, 0xFC06),
}
BUILD = BUILDS[SOURCE_CRC]       # set by main() for the build being made


def mv(place):
    """A place of the USA build in the build being made."""
    return BUILD[2].get(place, place)
MAPPERS = (1,)
PRG_BANKS = 16


def bcs(at, target):
    return branch(0xB0, at, target)


# The widescreen's patches: (place, the game's bytes, the new bytes); a place is a CPU address of
# the fixed bank or (bank, address). None in the core: with every option off the game runs its own
# code, cycle for cycle (the margins are the decoder's, which needs no ask: with no margin asked
# for the nametables show 256 pixels and the decoder all the rest).
HOOKS = []
# The game's code the hack relies on: (place, length): the store after the visibility test, the
# actor's y after its x, the sprite's store after its x, the store of the mask column, the
# sprite build's end, the keys' read.
CHECKS = [((0, 0x9801), 0x04), (0xF387, 0x13), (0xED77, 0x05), (0xEDAA, 0x02), (0xD9A3, 0x04),
          (0xEE2B, 0x18), (0xFBB7, 0x07), (0xE49D, 0x18)]
# The aids: (component, label, label_fr, hooks).
AIDS = [
    # The characters in the margins: a component of their own, so that with margin_enemies off the
    # game runs its own code (its bit is also read by the code: OM 0, margin 0, gives the game's
    # own work). The actors' visibility test (bank 0, the game's store at $9801 after it), an
    # actor's screen x (then on to its y at $F387), each sprite's x and its wrap tests, its mask
    # column (then on to the game's store at $EDAA), the sprite build's start and end.
    ('margin_enemies', 'Characters in the margins', 'Personnages dans les marges', [
        # The NMI's end (LDA $710D / STA $72D7): the frame's settings (the margin asked for, the
        # sprites' layout, the extents, the overclock).
        (0xE400, 'ad 0d 71 8d d7 72', lambda s: jsr(s['wide_nmi'])),
        ((0, 0x97DE), 'bd be 6c 38 ed 31', lambda s: jsr(s['wide_vis']) + jmp(mv((0, 0x9801))[1])),
        (0xF377, 'bd be 6c 38 ed 31 6c 0a b0 19 0a b0 16 0a b0 13',
         lambda s: jsr(s['wide_actx']) + bcs(0xF37A, 0xF39A) + jmp(mv(0xF387))),
        (0xED2F, '2c 4b 6d 70 07 18 6d 4e 6d 4c 48 ed 18 69 08 8d 55 6d ad 4e 6d 38 ed 55 6d 10 '
         '18 70 13 b0 11 8d 55 6d ad 4e 6d 30 06 ca ca ca 4c c1 ed ad 55 6d 4c 77 ed 70 13 90 11 '
         '8d 55 6d ad 4e 6d 10 06 ca ca ca 4c c1 ed ad 55 6d',
         lambda s: jsr(s['wide_sprx']) + branch(0x90, 0xED32, 0xED77) + bytes.fromhex('ca ca ca')
         + jmp(mv(0xEDC1))),
        (0xED9C, 'a5 1b 18 69 04 29 f8 4a 4a 4a 18 6d 31 6c',
         lambda s: jsr(s['wide_maskcol']) + jmp(mv(0xEDAA))),
        (0xD981, 'a9 01 8d b4 72', lambda s: jsr(s['wide_spr_start'])),
        (0xD99E, 'a9 00 8d b4 72', lambda s: jsr(s['wide_spr_end']) + bcs(0xD9A1, 0xD9A6)),
    ]),
    # No slowdown: the NMI's first test of the busy flags (LDA $710D / ORA $72D8).
    ('no_slowdown', 'No slowdown', 'Sans ralentissements', [
        (0xE37F, 'ad 0d 71 0d d8 72', lambda s: jsr(s['wide_clock'])),
    ]),
    # Smooth scrolling: the NMI's second test of the same flags, after its split's scroll, and the
    # main loop's store of a new scroll (STA $07 / RTS, $E49D's end).
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'Défilement lissé (RAM du jeu)', [
        (0xE3E0, 'ad 0d 71 0d d8 72', lambda s: jsr(s['wide_smooth'])),
        (0xE4B5, '85 07 60', lambda s: jmp(s['wide_smooth_set'])),
    ]),
    # Invincible: the script opcode putActorInRoom's store (LDX $D7 / STA $6B5D,X): no kid
    # (actors 1-7) put in the dungeon (room 4), the Edisons' capture.
    ('invincible', 'Invincible (no kid locked in the dungeon; the puzzles\' deaths remain)',
     'Invincible (aucun enfant enfermé au cachot ; les morts des énigmes restent)', [
         (0xCFD4, 'a6 d7 9d 5d 6b', lambda s: jsr(s['wide_put_room'])),
     ]),
    # Level select: the main loop's read of the keys (JSR $FBB7).
    ('level_select', 'Room select (pause, Select: next room, Left + Select: previous; then Back '
     'to the Mansion)',
     'Choix de la pièce (pause, Select : pièce suivante, Gauche + Select : précédente ; '
     'puis Back to the Mansion)', [
         (0xF7B1, lambda: jsr(mv(0xFBB7)), lambda s: jsr(s['wide_level'])),
     ]),
]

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


def relocated(code, delta):
    """`code` with its JMP and JSR into the fixed bank ($C000-$FFFF) moved by `delta`: the bytes
    of a place of the USA build as they stand in a build whose code moved as a whole."""
    out = bytearray(code)
    for i in range(len(out) - 2):
        if out[i] in (0x20, 0x4C) and out[i + 2] >= 0xC0:
            target = out[i + 1] | (out[i + 2] << 8)
            if target + delta < 0x10000:
                target += delta
                out[i + 1], out[i + 2] = target & 0xFF, target >> 8
    return bytes(out)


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
    name, region, moved, defines = BUILD
    asked = {d.split('=')[0] for d in extra}     # WIDE_DEFINES overrides the build's own
    code, sym = assemble(extra + [d for d in defines if d.split('=')[0] not in asked])
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF
    result = hackpack.Pack(name, code[:used], region=region, mappers=MAPPERS)

    def hook(group, place, original, new):
        own = callable(original)        # this build's bytes given (a call into moved code)
        original = original() if own else bytes.fromhex(original)
        new = new_bytes(new, sym)
        new = new + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), place
        if place in moved and not own:
            # The code moved as a whole: its own jumps (JMP/JSR into the fixed bank) by as much.
            delta = pack_place(moved[place])[1] - pack_place(place)[1]
            original = relocated(original, delta)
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
    # mode (the hack keeps nothing of the game's state of its own: the actors' high bytes are
    # made again at the next sprite build).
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
