# The Battle of Olympus (USA): the widescreen hack

This document describes completely the modification of *The Battle of Olympus (USA)* that Zaxnes
ships as a built-in hack pack. The appendices hold the new code and the build script, which
writes every hook after checking the bytes it replaces.

Studied from the local disassembly in `battleofolympuswide/disasm/lb-fakecatalog` (`SOURCE.txt`:
the project's `game.nes` is this ROM, byte for byte). Its `HANDOFF.md` is wrong on several points
(mapper 2 instead of MMC1, `$63:$64` called the camera instead of Orpheus' x) and its bank 0 is
out of step in places: the code used there (the object handler `$900A`, the type handlers, the
edge generator) was read from the ROM's bytes with a 6502 disassembler, at the addresses this
document gives.

Every option of the list is here or waived with the game's reason (section 3, "Not here"), in
the three builds: USA, Europe (PAL) and Japan (*Olympus no Tatakai*), the last two ported from the
USA's code (section 3, "The builds").

---

## 1. Identity

| | |
|---|---|
| Source ROM | *The Battle of Olympus (USA)*, MMC1, 128 KiB PRG, CHR-RAM |
| Source data (iNES header excluded) | CRC-32 `6B53006A`; Europe `A97567A4`; Japan `03D56CF7` |
| Pack | `battleofolympus-widescreen.zxpk` (format 2, NTSC, MMC1); `-europe` (PAL), `-japan` (NTSC) |
| Changes | new code in the zone fantome (`$2000`; the extension's registers and RAM at `$3000`-`$3FFF`), hooks in the fixed bank and in bank 0; nothing in the game's free space |

## 2. The game

- MMC1, 16 KiB at `$8000` (the bank written to `$FFFF` five times, `$E709`: the register is the
  low five bits of `$33`), the last 16 KiB fixed at `$C000`. The reset vector points to `$FFDA`
  (`INC $FFFB`, the MMC1 reset, then `$C002`).
- The NMI (`$D430`) sends the sprites from `$0200`, the VRAM tasks, the status bar's scroll, and
  reads the pad (`JSR $D7B8` at `$D472`). The main loop (`$C05C`) calls the RNG (`$D7DD`), waits
  for the NMI (`$D419`, its wait `$D42B`: `LDA $20 / BEQ`) and runs the frame's logic (`$C082`, by
  the game state `$2E`; 0 is play, `$C08F`).
- **The pad.** `$F8` the new presses, `$F9` held; A `$80`, B `$40`, Select `$20`, Start `$10`, Up
  `$08`, Down `$04`, Left `$02`, Right `$01`. In play, Start pauses (`$C0DA`) and Select opens the
  menu (`$E449`, from `$C0D3`).
- **The name entry** (`$E9B1`, a keyboard of letters): A writes the letter under the cursor, Start
  or `END` ends the name, but an empty name is entered again (`$E953`: `$0169` still `$FF`). Two
  names (the hero, the heroine), then a text that waits for Start (`$EBFB`).
- **Orpheus.** x in the room `$63:$64` (the HANDOFF's "camera"), its fraction `$52` (walking adds
  `$80`: 1.5 pixels a frame), y `$65`; life `$4A` (max `$EF`), changed through `$6A` (`$D8CA`).
- **A room** is three screens wide (768 pixels) and decoded whole into RAM when it starts: 11 rows
  of 48 metatiles at `$0500`, a row every `$30` bytes. The column drawer (`$D0C8`, the world tile
  column in `$10`) reads a metatile's four tiles at the word `$34` plus 4 x its byte (an 8-bit
  index: the byte's top two bits are flags) in the bank of `$33`, its palette in `$04C0 + (byte &
  $3F)`. The playfield is nametable rows 6-27 (the column's address starts at `$20C0`), drawn
  through a 512-pixel ring of two nametables: the game writes the column coming in at the right
  or left edge only.
- **The camera.** The playfield's scroll is the world tile column `$28` and the fine x `$25`,
  written after the sprite 0 split (`$D3EB`, called in the middle of the play frame by `$C45D`):
  `($28 & $3F) x 8 + $25`. The camera follows Orpheus at his x less 128 while his tile column is
  between `$26` and `$27` (`$CE31`: 16 and 80 in nearly every room, `$D613`); at a room's ends it
  stands still. The play frame's `JSR $D019` (`$C0B5`) applies the next frame's scroll; `$1E:$1F`
  is that next camera in pixels (`$F1BE`). The status bar above uses the scroll `$FB` (0).
- **The objects.** 12 slots at `$0400` (16 bytes: the type, the state, x 16-bit in the room at
  `+2`/`+3`, y at `+4`), all made when the room starts from its list (`$F165`, the pointer `$40`).
  Each frame the loop `$F1DC` copies a slot to `$7D`-`$8B` and runs `$900A` (bank 0): the distance
  to Orpheus (`$F26B`: `|x + $78 - $63:$64|`, X its low byte, A its high, Y the side); 256 or
  more, the object is put back in its first state (`$7D`, `$8A`, `$8B` = 0, `$9039`) and neither
  run nor drawn, unless its `$7B` bit 7 is set and it is in its first state; under 256 the
  distance goes to `$79` and the type's handler runs (`$9155` table). Each type wakes on its own
  rule from that distance (the hoppers `$26` at once, the eagle `$39` from the edge generator).
- **The sprites.** A handler draws through the fixed bank's helpers (`$EFBC`-`$F15B`): its screen x
  `$13:$14` = x less `$1E:$1F` (`$F25D`), a column of 8 pixels at a time, each column left out
  unless `$14` is 0 (`$EFC0`, `$F004`, `$F096`, `$F0E0`, `$F103`, `$F113`, and the loops on to the
  next column `$EFE1`, `$F02D`, `$F0B2`, `$F0D8`, `$F151`), its sprites written to a buffer at
  `$0300` (`$F070`, `$F0F2`, `$F129`). Five handlers also skip the whole object when its left
  column is off the screen (`$8BAA`, `$8CB5`, `$981C`, `$A4AA`, `$B1F1`). The loop's end copies
  the buffer to the page from `$0258` (`$F20D`-`$F255`), its first entry turning by five a frame:
  the flicker of a crowded screen.
- **The edge generator** (bank 0 `$8058`): the flying enemies (the eagle, the harpies, the bats:
  the handlers at `$ADA9`, `$AE25`, `$B3E2`, `$B4B1`, `$B562`, `$B820`) come back from their first
  state at a random frame, at 32 pixels outside the left or right edge of the next screen
  (`$809E`: `$FFE0` or `$0120` from `$1E:$1F`), not past the room's ends (`$807A`).
- **Orpheus' attacks.** The club, the sword: a box next to him (`$5E:$5F`, the hit test `$845F`).
  The Staff of Fennel's fire: the object `$71` (its data at `$0100`, run at bank 0 `$8768` while Up
  is held and the staff swung), 3 pixels a frame for 15 frames, removed once its screen x is off
  the screen (`$8828`). The enemies' hit test of it (`$8445`) is 16-bit in the room.
- **The damage.** Only `$C52C` (life less the enemy's `$7B`, the push back), reached from the two
  touch tests `$8169` and `$8489` (`$848F`), both skipped while the blinking after a hit (`$66`)
  runs. Falling past the bottom of a room (`$C0AE`: y `$E0` and up) goes to the room below when
  `$C2CA` lists one, else kills (`$C0D0`, the death state 3 `$C1E7`); the sea at Crete's and
  Phrygia's shores does the same. The fire costs a point of life (`$878C`): a price, not damage.
- **The areas.** `$DF` the area of Greece (0 Arcadia, 1 Attica, 2 Argolis, 3 Peloponnesus, 4
  Laconia, 5 Phthia, 6 Crete, 7 Phrygia; the map names them, `$C13D`; 8 and up have no name),
  `$2F` the room.
  A change of room goes through `$44` and `$C111`: `$44` with bit 7 set changes the area (`$C12D`:
  `$DF` = `$44 - 1` & `$7F`, the map of Greece with its name, Start, its entry room).
- No debug menu or stage select was found in the code read (the title and the name entry,
  `$E917`-`$EBFF`, the play state `$C08F`-`$C0EB`): the level select is a warp (C11, way 5).

## 3. The hack

**The frame's settings** (`$C05C`, the main loop's `JSR $D7DD`): the margin asked for (248, the
decoder's room map fills any margin), the objects' margin OM (the host's, 0 with
`margin_enemies` off), the sprites' high bytes kept per sprite page (`$5007` bit 5), the
overclock that pays for the hack's work, and the page's high bytes cleared after a frame without
an object build (a menu, a map). The reset vector asks for the margin too (`wide_boot`).

**The margins** are the decoder's (`wide_decode/battleofolympus.rs`): for each margin column the
room's map in RAM (`$0500`), its tiles and palette as `$D0C8` reads them, within the room's tile
columns (`$26 - 16` to `$27 + 15`); a row is kept only when 28 of its 32 visible columns match
the nametable, so the title, the name entry, the map of Greece, the dialogs and the status bar
keep empty margins. The playfield rows only (6-27); outside the room the margin is empty.

**Enemies in the margins** (`margin_enemies`): each test of `$14` in the sprite helpers takes a
high byte of `$FF` or 1 within OM (`column_shown`), the five whole-object tests too (`wide_sxv`),
each buffer entry's high byte and tint kept in a shadow (`wide_emit`), written to `WIDE_SPRHI` for
the page entry the copy gives it (`wide_copy`), the page's high bytes cleared right before
(`wide_copy_start`, `$500C`). The game already runs every object within 256 pixels of Orpheus,
some 120 pixels outside the screen: those are drawn in the margins as they act.

**Asleep enemies** (`margin_freeze`, `margin_freeze_tint`): past 256 pixels the game puts an
object back in its first state and hides it. In the wide view (its x within OM + 32 outside the
screen) the hack (`wide_dist`, at `$902C`): with the option on, does the game's reset, runs the
handler for its picture alone (the distance held at 255) and puts its state, the RNG and the
sound back after (`wide_run`, at `$F1F5`), the sprites greyed with the tint; it wakes where the
game wakes it (within 256), or keeps the hit when the fire touched it. With the option off, it
is run awake while it is within OM + 120 outside the screen (the game's own slack past the wide
view), the distance its handler reads held at 255 (no 8-bit wrap reaches a touch or a near test,
D22). Many kinds draw nothing in their first state (the hoppers, the eagle): asleep, they stay
unseen until they wake, as in the original.

**Orpheus' attacks** (`orpheus_attacks_4_3`): on, the fire is removed at the screen's edge as in
the original (`$8828`); off (`wide_shot`), it is kept while it is in a margin of OM, drawn there,
and hits the enemies there (their test is 16-bit). The club and the sword reach no margin.

**Edge spawns** (`margin_edge_spawns`): the generator's place (`wide_edge`, at `$806B`) E pixels
farther out: E = OM with `margin_freeze` off, at most 64 with it on (the game's band, 256 from
Orpheus less the kind's `$78`, must still take them: pushed 80 pixels the eagles were put back
before they flew, D26). Each comes back in its own slot (no slot is taken from the others), and
the game's test of the room's ends stays.

**Not here, for this game:**

- `margin_reserve` and `margin_freeze_slotless` (A6): every object of a room has its slot from the
  room's start (`$F165`, at most 12, the room's list), the generator's enemies come back in their
  own slot, and the hack makes nothing ahead: no spawn ever waits for a slot.

**The builds.** The European (PAL) and Japanese builds, from the Hackset, run the USA's code with
other places, found by matching the USA's bytes around each place (`probes/scan2.py`,
`probes/addrmap.py`, `probes/jpram.py`):

- Europe (`A97567A4`, PAL pack): bank 0 is the USA's but for its calls of the fixed bank; the
  fixed bank moves by 5 from `$C0B5`, `$14` at `$D019`, `$19` from `$D400`, `$2A` for the sprite
  helpers and the objects' loop (`europe()` in `tools/build.py`, `-D EUROPE` in `wide.s`); the
  wait for the NMI at `$D43F`.
- Japan (`03D56CF7`): the fixed bank moves by -1 from `$C0B5` to `$D7FF`, `$C` for the sprite
  helpers, `$B` for the objects' loop; bank 0 moves at the handler (`$9000`) and at the types'
  whole-object tests (`JAPAN_BANK0`); the zero page from `$75` up is 4 bytes higher (the object's
  copy at `$81`-`$8F`, the RNG at `$DE`, the area at `$E3`: `-D JAPAN`, `ZP`); the wait at `$D42A`.
  The room's map, its pointers, the scroll, the pad, Orpheus' x and fraction are where the USA
  keeps them (the same decoder).


## 4. Options and aids

| Option | Key, bit, default | What it does in this game |
|---|---|---|
| Enemies in the margins | `margin_enemies`, 0, on | the room's enemies drawn and acting in the margins (up to 248 pixels) |
| Enemies asleep in the margins | `margin_freeze`, 5, on | an enemy the game puts back past 256 pixels shown asleep in the wide view, woken where the game wakes it; off: awake in the wide view |
| Asleep enemies in grey | `margin_freeze_tint`, 6, on | those sprites in grey |
| Attacks limited to 4:3 | `orpheus_attacks_4_3`, 7, on | the Staff of Fennel's fire removed at the screen's edge; off: on into the margins |
| Enemy generators pushed to the widescreen edge | `margin_edge_spawns`, 8, on | the flying enemies come back from the wide view's edge |
| No slowdown | `no_slowdown`, 2, on | overclock 255, every frame (the NMI's pad read) |
| Smooth scrolling (from game RAM) | `smooth_scroll`, 3, off | the playfield's scroll reported after `$D019`, with Orpheus' fraction while it follows him |
| Invincible (pits and the sea still kill) | `invincible`, 1, off | the touch tests see the game's own blinking (`$8169`, `$848F`: `LDX $66` made `LDX #$01`) |
| Level select (hold Left / Right, press Select: area warp) | `level_select`, 4, off | the previous or next of the areas 0-5, through the game's change of area |

- **No slowdown** writes 255 at the NMI's pad read (`$D472`), every frame of the game. Without it,
  the frame's settings ask for `HACK_LINES` (32) lines with an objects' margin, none without:
  from Laconia's first room (nine objects) at margin 128, 0 lines left the pack 17 frames late
  in 300, 8 matched the original's frame counter `$47` frame for frame (600 frames), 32 is kept;
  at margin 0 nothing is asked and the counter is the original's.
- **Smooth scrolling** (`$C0B5`, in place of `JSR $D019`): the next picture's scroll is then final;
  x = `$28 x 8 + $25`, its fraction Orpheus' `$52` while the camera follows him (that x his less
  128), x alone at a room's end. Only in play (the state 0 handler).
- **Invincible**: two bytes in bank 0, the only ways to the hit `$C52C`. Pits and the sea still
  kill (the game has no way out of them but the death); the fire's price in life stays.
- **Level select**: in play, Left or Right held and Select pressed (a new press, `$F8`) sets
  `$44 = $80 + area + 1` and goes on to the room change `$C111`, as a fall into another area does:
  the map of Greece with the area's name, Start, its entry room. Areas 0-5 only: 6 (Crete) and 7
  (Phrygia) begin in the sea, where Orpheus drowns unless he comes by the game's own way
  (checked: the death state 3 on arrival); 8 and up are not offered. Select alone opens the menu as before. The
  story's flags and items are not changed: an area reached early is as walked to.

## 5. Checks

All with the local probe (`probes/`), from power-on with the inputs that pass the name entry
(A then Start, twice, then Start), and from states saved without the pack in play.

- **Decoder**: the model against the nametables of Arcadia's first room: 726 of 726 tiles (rows
  6-27, 33 columns); pictures at margin 128 in Arcadia, Attica, Argolis, Peloponnesus, Laconia:
  the margins go on from the centre; the map of Greece, the name entry and the status bar plain.
- **Objects**: a slot's x put in the right margin is drawn there; Arcadia's second room's hoppers
  drawn in the right margin as they wake; the extension's sprite high bytes 256 (OAM 34, 35) for
  the spider at x `$130` in Peloponnesus.
- **Asleep**: Peloponnesus' first room, the spider at 265 pixels from Orpheus: on, its sprites
  tinted (the extension's `sprite_tinted`: OAM 34, 35), it wakes at frame 31 as in the original;
  off, awake from frame 2; the game's RAM the original's over 600 frames but the sprite count and
  the edge spawns' x.
- **Edge spawns**: Laconia's first room, the eagles and their riders: the original makes them at
  screen x 288 and 296 (frames 375-377, 788-822); with the option and margin_freeze on, at 352 and
  360 (frames 375-377, 853-884), four of each in 900 frames both; off, 128 farther (416).
- **Attacks**: at Arcadia's second room's right end, the fire lasts 5 frames in the original and
  with the option on, 28 off (into the margin past the room's end).
- **Parity**: 6000 frames from power-on, the same inputs: margin 0 with every option off, and
  margin 128 with `margin_enemies` and `no_slowdown` off: RAM, PRG-RAM and nametables the
  original's but the stack (`$01EA`-`$01F6`, the hooks' returns); margin 0 with every option but
  `no_slowdown` on: equal, the stack too. With `no_slowdown` the frame counter runs ahead (no lag
  frames), as it should.
- **Invincible**: 1500 frames walking right: Peloponnesus 15 kept (3 without), Laconia 16 (8),
  Attica 16 (13).
- **Level select**: Attica, Right + Select: area 2 (Argolis); Left + Select: area 0 (Arcadia, its
  room 3, the entry from Attica).
- **Smooth scrolling**: Arcadia's second room walking right then left, margin 128: 370 moving
  frames, the reported camera's pixels equal to the playfield's scroll on every one, the steps
  1.5 pixels with their quarters.

- **Europe**: every place found (34 checks and hooks of the core, every aid); in play from
  power-on with the same inputs, the hoppers drawn in the right margin of Arcadia's second room;
  4000 frames at margin 0 with every option off: RAM, PRG-RAM and nametables the original's but
  the stack.
- **Japan**: every place found; Arcadia's second room's hoppers in the right margin; the warp
  (Right + Select: area 1; Left + Select twice: area 4); smooth scrolling 514 moving frames at
  offset 0; invincible in Laconia 16 kept (12 without); the Peloponnesus spider asleep and tinted;
  4000 frames at margin 0 with every option off: equal to the original, the stack too.

Not checked: the temples, the underworld and the bosses' rooms (no states there); the owner's
movies (none for this game).

### A. `src/wide.s`

```asm
; The Battle of Olympus (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates, the extension's RAM, the game's ROM at $8000-$FFFF). Its
; registers and RAM are at $3000-$3FFF. Talks to the Zaxnes widescreen extension
; (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The margins are the decoder's (rust/crates/zax-nes/src/wide_decode/battleofolympus.rs): the
; room's map, which the game keeps decoded in RAM ($0500).
;
; MMC1, the last 16 KiB fixed at $C000. The main loop ($C05C) runs the RNG, waits for the NMI
; ($D419, its wait $D42B) and runs the frame's logic ($C082). The core's hooks below run their
; code each frame (their options' bits read by the code); with no objects' margin they give the
; game's own results. Each aid's code runs only while its option is on.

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

OPT_ENEMIES     = $01           ; bit 0: margin_enemies
OPT_NO_SLOWDOWN = $04           ; bit 2: no_slowdown
OPT_FREEZE      = $20           ; bit 5: margin_freeze
OPT_TINT        = $40           ; bit 6: margin_freeze_tint
OPT_ATTACKS_4_3 = $80           ; bit 7: hero_attacks_4_3

.ifndef MAX_MARGIN
MAX_MARGIN      = 248           ; the decoder fills any margin the host offers (the room's map)
.endif
.ifndef HACK_LINES
HACK_LINES      = 32            ; the scanlines of CPU time the margins' objects take at most
.endif
.ifndef HACK_LINES_0
HACK_LINES_0    = 0             ; without the objects' margin
.endif

; The game.
; The game's code the hack calls or jumps to, per build: -D EUROPE the European build (its fixed
; bank moved), -D JAPAN the Japanese one (its fixed bank and bank 0 moved, and the zero page from
; $75 up 4 bytes higher). DRAW is the move of the sprite helpers ($EFBC-$F15B).
RESET           = $FFDA         ; the game's reset (MMC1 reset, then $C002)
EDGE_LEFT       = $809E         ; bank 0: the edge generator's two places, low and high bytes
.if .defined(EUROPE)
RNG             = $D7F6
JOYPAD          = $D7D1
SCROLL_UPDATE   = $D02D
ROOM_CHANGE     = $C11B
GAME_PAUSE      = $C0DF
DRAW            = $2A
DISTANCE        = $F295
SCREEN_X        = $F287
OBJ_HANDLER     = $900A
ZP              = $00
.elseif .defined(JAPAN)
RNG             = $D7DC
JOYPAD          = $D7B7
SCROLL_UPDATE   = $D018
ROOM_CHANGE     = $C110
GAME_PAUSE      = $C0D9
DRAW            = $0C
DISTANCE        = $F276
SCREEN_X        = $F268
OBJ_HANDLER     = $9000
ZP              = $04
.else
RNG             = $D7DD         ; the main loop's call the frame's hook goes on to
JOYPAD          = $D7B8         ; the NMI's joypad read (the no_slowdown hook)
SCROLL_UPDATE   = $D019         ; the play frame's scroll update (the smooth_scroll hook)
ROOM_CHANGE     = $C111         ; the change of room or area ($44)
GAME_PAUSE      = $C0DA         ; the play state's Start: the pause
DRAW            = $00
DISTANCE        = $F26B         ; |object x + A - player x|: X low, A high, Y 1 right of him
SCREEN_X        = $F25D         ; $13:$14 = object x ($7E:$7F) - camera ($1E:$1F)
OBJ_HANDLER     = $900A         ; bank 0: the object handler for the slot copied to $7D-$8B
ZP              = $00           ; the zero page's move from $75 up
.endif
OBJ_KIND        = $7B + ZP      ; the object being run: its kind's flags (bit 7: runs far)
OBJ_STATE       = $7D + ZP      ; its state, the first of the 15 bytes copied from its slot
OBJ_X_LO        = $7E + ZP      ; its x in the room
OBJ_X_HI        = $7F + ZP
OBJ_STATE_A     = $8A + ZP      ; the two more bytes the game's reset clears
OBJ_STATE_B     = $8B + ZP
SOUND           = $99 + ZP      ; the sound asked for
RNG_STATE       = $DA + ZP      ; the RNG's four bytes
AREA            = $DF + ZP      ; the area of Greece
SPRITE_PAGE     = $02           ; the game's sprite page (OAM DMA from $0200)
SX_LO           = $13           ; the sprite column's screen x being drawn
SX_HI           = $14
CAMERA          = $1E           ; the next frame's camera (the playfield's left edge) in the room
CAMERA_HI       = $1F
SHOT            = $71           ; Orpheus' thrown attack (the fire), 0 when there is none

.segment "CODE"
.org $2000

; The reset (the vector at $FFFC points here instead of $FFDA): the margin asked for, then the
; game's reset.
wide_boot:
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    JMP      RESET

; ---------------------------------------------------------------------------------------------
; The frame's settings: the main loop's call of the RNG ($C05C, in place of JSR $D7DD), once a
; frame before its logic: the margin asked for, the objects' margin of this frame, the sprites'
; high bytes kept per page, the overclock that pays for the hack's work, the page's high bytes
; cleared when the last frame built no objects (a menu, a transition), then the game's call.

WV_LO           = EXT + $201    ; scratch
WV_HI           = EXT + $202
WV_OM           = EXT + $203    ; the objects' margin of this frame (0: the original)
WV_BUILT        = EXT + $204    ; the object loop ran since the last frame's settings
WV_DIRTY        = EXT + $205    ; high bytes written in the page
WV_TNOW         = EXT + $206    ; the object being drawn is asleep (its sprites' tint)
WV_MAXX         = EXT + $207    ; past the last entry of $0300 written with a shadow
WV_SNAP         = EXT + $208    ; the object run is an asleep picture: its state put back after
WV_SAVE         = EXT + $210    ; $7D-$8B, the RNG $DA-$DD and the sound $99 of the picture
WV_SHI          = EXT + $400    ; per entry X of the sprite buffer $0300: its high byte of x
WV_STI          = EXT + $500    ; and its tint

wide_frame:
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    LDA      #$20
    STA      WIDE_LAYOUT
    LDA      WIDE_OPTIONS           ; the objects' margin: the host's, 0 with margin_enemies off
    AND      #OPT_ENEMIES
    BEQ      :+
    LDA      WIDE_HOST
    CMP      #MAX_MARGIN
    BCC      :+
    LDA      #MAX_MARGIN
:   STA      WV_OM
    LDA      WIDE_OPTIONS           ; without no_slowdown (its own 255, the NMI's), the lines that
    AND      #OPT_NO_SLOWDOWN       ; pay for the hack's work (Zaxnes ends them at the game's
    BNE      :++                    ; wait, $D42B)
    LDA      #HACK_LINES_0
    LDY      WV_OM
    BEQ      :+
    LDA      #HACK_LINES
:   STA      WIDE_OVERCLOCK
:   LDA      WV_BUILT               ; no objects built last frame: the page's high bytes cleared
    BNE      :+
    LDA      WV_DIRTY
    BEQ      :+
    LDA      #SPRITE_PAGE
    STA      WIDE_PAGE
    LDA      #$00
    STA      WV_DIRTY
:   LDA      #$00
    STA      WV_BUILT
    JMP      RNG

; No slowdown (the component no_slowdown): the NMI's joypad read ($D472, in place of
; JSR $D7B8), every frame of the game (titles and menus too): nearly a frame more of CPU time
; (overclock 255), then the game's call.
wide_clock:
    LDA      #$FF
    STA      WIDE_OVERCLOCK
    JMP      JOYPAD

; ---------------------------------------------------------------------------------------------
; Enemies in the margins (margin_enemies).
;
; The game makes every object of a room when the room starts ($F165: up to 12 slots at $0400,
; their x 16-bit in the room) and runs each one a frame ($F1DC, the handler $900A on a copy at
; $7D-$8B) while it is less than 256 pixels from the player ($902C, the distance $F26B); farther
; it is put back in its first state and neither run nor drawn. A run object draws itself through
; the fixed bank's sprite helpers ($EFBC-$F15B): its screen x ($13:$14 = x - $1E:$1F, $F25D) a
; column at a time, each column left out unless its high byte is 0. The sprites go to a buffer
; at $0300, copied to the page from $0258 at the loop's end ($F20D), its start turning by five
; each frame (the flicker of a crowded screen).
;
; The hack draws the columns that fall in a margin of OM (each test of $14 takes a high byte of
; $FF or 1 within OM), keeps each buffer entry's high byte in a shadow and writes it to WIDE_SPRHI
; for the page entry the copy gives it. With margin_freeze off, an object in the wide view is run
; even past 256 pixels (the distance its handler reads held at 255); with it on, the game's rule
; is the sleep: past 256 pixels it is put back in its first state as the game does, and drawn
; asleep (its handler run for its picture, its state put back after), greyed with the tint.

; The object loop's start ($F1BE, in place of LDA #$00 / STA $1D): the shadow of the last build
; cleared, the page's high bytes cleared, the build marked.
wide_obj_start:
    LDA      #$01
    STA      WV_BUILT
    LDX      WV_MAXX
    BEQ      @none
    LDA      #$00
:   DEX
    STA      WV_SHI,X
    STA      WV_STI,X
    CPX      #$00
    BNE      :-
    STA      WV_MAXX
@none:
    LDA      #$00
    STA      WV_TNOW
    STA      WV_SNAP
    STA      $1D
    RTS

; Whether the column at $13:$14 is drawn: Z set (A = 0) on the screen or in a margin of OM, Z
; clear past it. X and Y kept.
column_shown:
    LDA      SX_HI
    BEQ      @yes
    LDA      WV_OM
    BEQ      @no
    LDA      SX_HI
    CMP      #$FF
    BEQ      @left
    CMP      #$01
    BNE      @no
    LDA      SX_LO                  ; right: x - 256 < OM
    CMP      WV_OM
    BCS      @no
@yes:
    LDA      #$00
    RTS
@left:
    LDA      SX_LO                  ; left: x - 256 + OM >= 0
    CLC
    ADC      WV_OM
    BCS      @yes
@no:
    LDA      #$01
    RTS

; The helpers' tests of the column (in place of LDA $14 / BNE <skip>): on to the helper's next
; instruction with A = 0 when shown, else to its skip.
.macro VIS_TEST skip
    JSR      column_shown
    BNE      :+
    RTS
:   PLA
    PLA
    JMP      skip
.endmacro
wide_vis_efc0:  VIS_TEST $EFE4 + DRAW
wide_vis_f004:  VIS_TEST $F030 + DRAW
wide_vis_f096:  VIS_TEST $F0B5 + DRAW
wide_vis_f0e0:  VIS_TEST $F102 + DRAW
wide_vis_f103:  VIS_TEST $F102 + DRAW
wide_vis_f113:  VIS_TEST $F140 + DRAW

; The helpers' loops on to their next column (in place of TAX / BEQ <draw>, after the column's
; advance $EFEE): to the draw with X = 0 when shown, else to the skip.
.macro COL_TEST draw, skip
    JSR      column_shown
    BNE      :+
    TAX
    JMP      draw
:   JMP      skip
.endmacro
wide_col_efe1:  COL_TEST $EFC4 + DRAW, $EFE4 + DRAW
wide_col_f02d:  COL_TEST $F009 + DRAW, $F030 + DRAW
wide_col_f0b2:  COL_TEST $F09A + DRAW, $F0B5 + DRAW

; $F0D8, in place of BEQ $F0E4 / RTS: the second column of the pair helper.
wide_col_f0d8:
    JSR      column_shown
    BNE      :+
    JMP      $F0E4 + DRAW
:   RTS

; $F151, in place of LDA $14 / ADC #$00 / STA $14 (its BEQ $F117 kept, moved): the pair
; helper's next column, Z set when shown.
wide_col_f151:
    LDA      SX_HI
    ADC      #$00
    STA      SX_HI
    JMP      column_shown

; A sprite's x put in the buffer ($F070 and $F0F2, in place of LDA $13 / STA $0303,X): the
; game's store, its high byte and tint in the shadow. X and Y kept.
wide_emit:
    LDA      SX_LO
    STA      $0303,X
shadow_x:
    LDA      SX_HI
    STA      WV_SHI,X
    LDA      WV_TNOW
    STA      WV_STI,X
    CPX      WV_MAXX
    BCC      :+
    TXA
    CLC
    ADC      #$04
    STA      WV_MAXX
:   RTS

; The pair helper's two sprites ($F129, in place of LDA $13 / STA $0303,X / STA $0307,X).
wide_emit_pair:
    LDA      SX_LO
    STA      $0303,X
    STA      $0307,X
    JSR      shadow_x
    INX
    INX
    INX
    INX
    JSR      shadow_x
    DEX
    DEX
    DEX
    DEX
    RTS

; The copy of a buffer entry to the page ($F239, in place of LDA $0303,X / STA $0203,Y): the
; game's store, its high byte and tint for page entry Y.
wide_copy:
    LDA      $0303,X
    STA      $0203,Y
    LDA      WV_SHI,X
    STA      WIDE_SPRHI,Y
    BEQ      :+
    STA      WV_DIRTY
:   LDA      WV_STI,X
    STA      WIDE_SPRHI + 1,Y
    RTS

; The loop's copy start: the page's high bytes cleared right before the entries' own ($F20D, in
; place of LDA $1D / BEQ $F255 / LSR A, the BEQ moved after the call): A = $1D / 2, Z set when
; nothing was built ($1D counts 4 per sprite).
wide_copy_start:
    LDA      #SPRITE_PAGE
    STA      WIDE_PAGE
    LDA      $1D
    LSR      A
    RTS

; The handlers' own "off the screen" tests of the whole object (bank 0 $8BAA, $8CB5, $981C,
; $A4AA, $B1F1, in place of JSR $F25D, their BNE kept): the game's screen x, then Z set when the
; object's left column is shown. X and Y kept.
wide_sxv:
    JSR      SCREEN_X
    JMP      column_shown

; ---------------------------------------------------------------------------------------------
; Asleep enemies (margin_freeze, margin_freeze_tint) and the objects' band.

; The handler's distance to the player (bank 0 $902C, in place of JSR $F26B, its BEQ $9042
; kept): the game's; past 256 pixels (A non-zero), an object in the wide view (its x within
; OM + 32 of the screen) is run: awake with margin_freeze off (the distance held at 255), or,
; with it on, where the game puts it back in its first state ($9039), put back so and run for
; its picture alone (WV_SNAP: wide_run puts its state back after).
;
; An object's distance outside the screen: d = -x left of it, x - 256 right of it (0 on it). The
; game keeps an object running while it is less than 256 pixels from Orpheus, at the screen's
; centre but at a room's ends: some 120 pixels outside the screen. Awake (margin_freeze off), an
; object runs while d < OM + BAND_SLACK, the same slack past the wide view's edge; asleep (on), it
; is pictured while d < OM + 32 (its width), in the wide view.

BAND_SLACK      = 120
VIEW_SLACK      = 32

wide_dist:
    JSR      DISTANCE
    CMP      #$00
    BNE      :+
    RTS                             ; within 256: the game's
:   PHA
    LDA      WV_OM
    BNE      :+
@game:
    PLA                             ; the game's result: A the high byte, Z clear
    RTS
:   LDA      OBJ_X_LO               ; the object's screen x
    SEC
    SBC      CAMERA
    STA      WV_LO
    LDA      OBJ_X_HI
    SBC      CAMERA_HI
    BEQ      @on
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @game
    LDA      #$00                   ; left: d = 256 - x's low byte
    SEC
    SBC      WV_LO
    BNE      @d
    BEQ      @game                  ; x = -256: past any band
@on:
    LDA      #$00
    BEQ      @d
@right:
    LDA      WV_LO
@d:
    STA      WV_HI                  ; d
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BNE      @asleep
    LDA      WV_OM                  ; awake: d < OM + BAND_SLACK
    CLC
    ADC      #BAND_SLACK
    BCS      :+
    CMP      WV_HI
    BCC      @game
    BEQ      @game
:   PLA                             ; run, the distance held at 255
    LDX      #$FF
    LDA      #$00
    RTS
@asleep:
    LDA      WV_OM                  ; asleep: pictured while d < OM + VIEW_SLACK
    CLC
    ADC      #VIEW_SLACK
    BCS      :+
    CMP      WV_HI
    BCC      @game
    BEQ      @game
:   BIT      OBJ_KIND               ; the game's own rule: run anyway in its first state when
    BPL      @reset                 ; $7B bit 7 is set
    LDA      OBJ_STATE
    BEQ      @game
@reset:
    PLA
    LDA      #$00                   ; the game's reset ($9039)
    STA      OBJ_STATE
    STA      OBJ_STATE_A
    STA      OBJ_STATE_B
    LDX      #$0E                   ; its state kept, put back after its picture
:   LDA      OBJ_STATE,X
    STA      WV_SAVE,X
    DEX
    BPL      :-
    LDX      #$03
:   LDA      RNG_STATE,X
    STA      WV_SAVE + $10,X
    DEX
    BPL      :-
    LDA      SOUND
    STA      WV_SAVE + $14
    LDA      SHOT
    STA      WV_SAVE + $15
    LDA      #$01
    STA      WV_SNAP
    LDA      WIDE_OPTIONS
    AND      #OPT_TINT
    BEQ      :+
    LDA      #$01
:   STA      WV_TNOW
    LDX      #$FF
    LDA      #$00
    RTS

; The object loop's call of the handler ($F1F5, in place of JSR $900A): an asleep picture's state
; put back after, unless Orpheus' shot hit it (the shot used, $71 cleared at $845A): then the hit
; stays, as on an awake enemy (the game's own band puts it back in its first state next frame).
wide_run:
    JSR      OBJ_HANDLER
    LDA      WV_SNAP
    BEQ      @done
    LDA      SHOT
    CMP      WV_SAVE + $15
    BNE      @kept
    LDX      #$0E
:   LDA      WV_SAVE,X
    STA      OBJ_STATE,X
    DEX
    BPL      :-
    LDX      #$03
:   LDA      WV_SAVE + $10,X
    STA      RNG_STATE,X
    DEX
    BPL      :-
    LDA      WV_SAVE + $14
    STA      SOUND
@kept:
    LDA      #$00
    STA      WV_SNAP
    STA      WV_TNOW
@done:
    RTS

; ---------------------------------------------------------------------------------------------
; Orpheus' attacks (orpheus_attacks_4_3). His only thrown attack, the Staff of Fennel's fire (the
; object $71, its data at $0100, run at bank 0 $8768), is removed once its screen x is off the
; screen ($8828); the enemies' hit test of it ($8445) is 16-bit in the room. On (the original):
; removed there. Off: kept while it is in a margin of OM, drawn there, and hits the enemies there.

; Bank 0 $8828, in place of JSR $F25D (its BEQ $8832, kept, keeps the shot).
wide_shot:
    JSR      SCREEN_X
    BEQ      :+
    LDA      WIDE_OPTIONS
    AND      #OPT_ATTACKS_4_3
    BNE      :+                     ; on: the game's (Z clear: removed)
    JMP      column_shown
:   RTS

; ---------------------------------------------------------------------------------------------
; Edge spawns (margin_edge_spawns). The room's flying enemies come back from the screen's edge
; (bank 0 $8058, from their first state: the eagle, the harpies, the bats): at a random frame, at
; 32 pixels outside the left or right edge of the next frame's screen ($809E: $FFE0 or $0120
; from $1E:$1F), not past the room's ends ($807A). With the option, E pixels farther out: E = OM
; awake (margin_freeze off: they keep their slack, BAND_SLACK, past the wide view), at most 64
; asleep (the game's band, some 120 pixels outside the screen, must still take them: D26). Each
; comes back in its own slot: no slot is taken from the others.

OPT_EDGE        = $01           ; bit 8 (the options' second byte): margin_edge_spawns
EDGE_ASLEEP_MAX = 64

; Bank 0 $806B, in place of LDA $809E,Y / CLC / ADC $1E / STA $7E / LDA $809F,Y / ADC $1F /
; STA $7F: the object's x, A its high byte for the game's CMP #$03. Y kept.
wide_edge:
    LDA      #$00                   ; E
    STA      WV_HI
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_EDGE
    BEQ      @place
    LDA      WV_OM
    STA      WV_HI
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BEQ      @place
    LDA      WV_HI
    CMP      #EDGE_ASLEEP_MAX
    BCC      @place
    LDA      #EDGE_ASLEEP_MAX
    STA      WV_HI
@place:
    LDA      EDGE_LEFT,Y            ; the game's place
    CLC
    ADC      CAMERA
    STA      OBJ_X_LO
    LDA      EDGE_LEFT + 1,Y
    ADC      CAMERA_HI
    STA      OBJ_X_HI
    CPY      #$00
    BNE      @right
    LDA      OBJ_X_LO               ; left: E farther left
    SEC
    SBC      WV_HI
    STA      OBJ_X_LO
    LDA      OBJ_X_HI
    SBC      #$00
    STA      OBJ_X_HI
    RTS
@right:
    LDA      OBJ_X_LO               ; right: E farther right
    CLC
    ADC      WV_HI
    STA      OBJ_X_LO
    LDA      OBJ_X_HI
    ADC      #$00
    STA      OBJ_X_HI
    RTS

; ---------------------------------------------------------------------------------------------
; Smooth scrolling (the component smooth_scroll): the play frame's call of the scroll update
; ($C0B5, in place of JSR $D019), the next picture's scroll then final: the playfield's left
; edge in the room, $28 x 8 + $25. While the camera follows Orpheus (that edge his x $63:$64
; less 128) its fraction is his, $52 (his x's 256ths: 1.5 pixels a frame walking adds $80); at a
; room's end it stands still (x alone).

PLAYER_X        = $63
PLAYER_X_HI     = $64
PLAYER_FRAC     = $52

wide_smooth:
    JSR      SCROLL_UPDATE
    LDA      $28                    ; x = $28 x 8 + $25
    STA      REPORT + 2
    LDA      #$00
    ASL      REPORT + 2
    ROL      A
    ASL      REPORT + 2
    ROL      A
    ASL      REPORT + 2
    ROL      A
    STA      WV_HI
    LDA      REPORT + 2
    ORA      $25
    STA      REPORT + 1
    LDA      WV_HI
    STA      REPORT + 2
    LDA      PLAYER_X               ; following: x = his less 128
    SEC
    SBC      #$80
    STA      WV_LO
    LDA      PLAYER_X_HI
    SBC      #$00
    CMP      REPORT + 2
    BNE      @still
    LDA      WV_LO
    CMP      REPORT + 1
    BNE      @still
    LDA      PLAYER_FRAC
    STA      REPORT + 3
    LDA      #$03                   ; x and its fraction
    STA      REPORT
    RTS
@still:
    LDA      #$01                   ; x alone
    STA      REPORT
    RTS

; ---------------------------------------------------------------------------------------------
; Level select (the component level_select): a warp to the areas of Greece. In play, Left or
; Right held and Select pressed ($F8: new presses) gives the previous or next area, through the
; game's own change of area: $44 = $80 + the area + 1 and on to its room change ($C111, as a
; fall to another area does: $C0CC), which shows the map and the area's name and starts it in
; the room its entry from the area left gives. Areas 0-5 (Arcadia, Attica, Argolis,
; Peloponnesus, Laconia, Phthia): the game's areas 6 and 7 (Crete, Phrygia) begin in the sea,
; where Orpheus drowns unless he comes by the game's own way, so the warp leaves them out.
; Select alone opens the game's menu as before ($E449); Start pauses. The story's flags and
; items are not changed.

AREAS           = 6
PAD_NEW         = $F8
PAD_HELD        = $F9
TRANSITION      = $44

; $C0D3, in place of AND #$20 / BEQ $C0DA (A = the new presses of Start and Select).
wide_level:
    AND      #$20
    BNE      :+
    PLA                             ; Start: the pause, as the game's BEQ
    PLA
    JMP      GAME_PAUSE
:   LDA      PAD_HELD
    AND      #$03
    BEQ      @menu
    LDX      AREA
    CPX      #AREAS
    BCS      @menu                  ; not in an area of the warp: the game's menu
    LSR      A
    BCS      @next                  ; Right held
    DEX
    BPL      @go
    LDX      #AREAS - 1
    BNE      @go
@next:
    INX
    CPX      #AREAS
    BCC      @go
    LDX      #$00
@go:
    INX
    TXA
    ORA      #$80
    STA      TRANSITION
    LDA      #$00
    STA      PAD_NEW
    PLA                             ; the hook's return dropped: on to the room change
    PLA
    JMP      ROOM_CHANGE
@menu:
    RTS                             ; on to the game's JMP $E449

wide_end:
```

### B. `tools/build.py`

```python
"""Builds The Battle of Olympus (USA) widescreen hack pack.

Usage: python -I tools/build.py <Battle of Olympus (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC1 (8 banks of 16 KiB, the last fixed
at $C000). A hook's place is a CPU address of the fixed bank, or (bank, address) of a switchable
one; each carries the game's bytes it replaces, checked by Zaxnes before it applies them, with
checks of the game's code the hack relies on. src/wide.s is assembled (ca65 + ld65, run through
WSL when not on the PATH) for $2000: the zone fantome, which Zaxnes shows to instruction fetches
from power-on, the extension unlocked, its registers and RAM at $3000-$3FFF. Nothing goes in the
game's free space and the ROM keeps its size. The margins are the decoder's (Zaxnes,
wide_decode/battleofolympus.rs).
"""

NAME = 'The Battle of Olympus (USA) widescreen'
SOURCE_CRC = 0x6B53006A         # The Battle of Olympus (USA), data without the header
NAME_EUROPE = 'The Battle of Olympus (Europe) widescreen'


def europe(address):
    """The European build's place of a USA fixed-bank address the pack uses (its code is the
    USA's, the fixed bank moved: by 5 after $C0B5, $14 at $D019, $19 from $D400, $2A for the
    sprite helpers and the objects' loop $EF00-$F2FF); bank 0 is the USA's but for the operands
    that call the fixed bank."""
    if isinstance(address, tuple):
        return address
    for low, high, delta in ((0xC0B5, 0xC0D3, 0x05), (0xD019, 0xD019, 0x14),
                             (0xD400, 0xD7FF, 0x19), (0xEF00, 0xF2FF, 0x2A)):
        if low <= address <= high:
            return address + delta
    assert address in (0xC05C, 0xFFDA, 0xFFFC), hex(address)
    return address


NAME_JAPAN = 'Olympus no Tatakai (Japan) widescreen'
# Bank 0's places in the Japanese build (the others are the USA's).
JAPAN_BANK0 = {0x8BAA: 0x8BA2, 0x8CB5: 0x8CAD, 0x981C: 0x9812, 0xA4AA: 0xA49F, 0xB1F1: 0xB1E6,
               0x902C: 0x9022, 0x900A: 0x9000}


def japan(address):
    """The Japanese build's place of a USA address the pack uses: the fixed bank moved (less 1
    from $C0B5 to $D7FF, $C to the sprite helpers, $B to the objects' loop), bank 0 moved at the
    handler and the types' draws (JAPAN_BANK0), the zero page from $75 up 4 bytes higher (-D
    JAPAN, and the hooks' original bytes in JAPAN_ORIGINALS)."""
    if isinstance(address, tuple):
        bank, at = address
        return bank, JAPAN_BANK0.get(at, at)
    if address in JAPAN_BANK0:
        return JAPAN_BANK0[address]
    for low, high, delta in ((0xC0B5, 0xD7FF, -0x01), (0xEF00, 0xF15B, 0x0C),
                             (0xF15C, 0xF2FF, 0x0B)):
        if low <= address <= high:
            return address + delta
    assert address in (0xC05C, 0xFFDA, 0xFFFC), hex(address)
    return address


# The original bytes that differ but for moved calls: the edge generator's place, its x at $82.
JAPAN_ORIGINALS = {(0, 0x806B): 'b9 9e 80 18 65 1e 85 82 b9 9f 80 65 1f 85 83'}

# The builds: (name, region, the place of a USA address in it, assembler defines, original bytes
# of their own).
BUILDS = {
    0x6B53006A: (NAME, 'ntsc', lambda address: address, (), {}),
    0xA97567A4: (NAME_EUROPE, 'pal', europe, ('EUROPE',), {}),
    0x03D56CF7: (NAME_JAPAN, 'ntsc', japan, ('JAPAN',), JAPAN_ORIGINALS),
}
BUILD = BUILDS[SOURCE_CRC]       # set by main() for the build being made
MAPPERS = (1,)
PRG_BANKS = 8                   # of 16 KiB, the last fixed at $C000

# The widescreen's patches: (place, the game's bytes, the new bytes).
HOOKS = [
    # The reset: the margin asked for first.
    (0xFFFC, 'da ff', lambda s: bytes([s['wide_boot'] & 0xFF, s['wide_boot'] >> 8])),
    # The frame's settings: the main loop's call of the RNG, once a frame before its logic.
    (0xC05C, '20 dd d7', lambda s: jsr(s['wide_frame'])),
    # The enemies in the margins (margin_enemies, its bit read by the code; 0 or no margin: the
    # game's results): the object loop's start, the sprite helpers' column tests and their sprites'
    # x, the copy to the page, the handlers' own whole-object tests (bank 0).
    (0xF1BE, 'a9 00 85 1d', lambda s: jsr(s['wide_obj_start'])),
    (0xEFC0, 'a5 14 d0 20', lambda s: jsr(s['wide_vis_efc0'])),
    (0xF004, 'a5 14 d0 28', lambda s: jsr(s['wide_vis_f004'])),
    (0xF096, 'a5 14 d0 1b', lambda s: jsr(s['wide_vis_f096'])),
    (0xF0E0, 'a5 14 d0 1e', lambda s: jsr(s['wide_vis_f0e0'])),
    (0xF103, 'a5 14 d0 fb', lambda s: jsr(s['wide_vis_f103'])),
    (0xF113, 'a5 14 d0 29', lambda s: jsr(s['wide_vis_f113'])),
    (0xEFE1, 'aa f0 e0', lambda s: jmp(s['wide_col_efe1'])),
    (0xF02D, 'aa f0 d9', lambda s: jmp(s['wide_col_f02d'])),
    (0xF0B2, 'aa f0 e5', lambda s: jmp(s['wide_col_f0b2'])),
    (0xF0D8, 'f0 0a 60', lambda s: jmp(s['wide_col_f0d8'])),
    (0xF151, 'a5 14 69 00 85 14 f0 be',
     lambda s: jsr(s['wide_col_f151']) + branch(0xF0, 0xF154, 0xF117)),
    (0xF070, 'a5 13 9d 03 03', lambda s: jsr(s['wide_emit'])),
    (0xF0F2, 'a5 13 9d 03 03', lambda s: jsr(s['wide_emit'])),
    (0xF129, 'a5 13 9d 03 03 9d 07 03', lambda s: jsr(s['wide_emit_pair'])),
    (0xF20D, 'a5 1d f0 44 4a 4a',
     lambda s: jsr(s['wide_copy_start']) + branch(0xF0, 0xF210, 0xF255) + b'\x4a'),
    (0xF239, 'bd 03 03 99 03 02', lambda s: jsr(s['wide_copy'])),
    ((0, 0x8BAA), '20 5d f2', lambda s: jsr(s['wide_sxv'])),
    ((0, 0x8CB5), '20 5d f2', lambda s: jsr(s['wide_sxv'])),
    ((0, 0x981C), '20 5d f2', lambda s: jsr(s['wide_sxv'])),
    ((0, 0xA4AA), '20 5d f2', lambda s: jsr(s['wide_sxv'])),
    ((0, 0xB1F1), '20 5d f2', lambda s: jsr(s['wide_sxv'])),
    # Asleep enemies and the objects' band (margin_freeze, margin_freeze_tint): the handler's
    # distance to the player (bank 0), the object loop's call of the handler.
    ((0, 0x902C), '20 6b f2', lambda s: jsr(s['wide_dist'])),
    (0xF1F5, '20 0a 90', lambda s: jsr(s['wide_run'])),
    # Orpheus' attacks (orpheus_attacks_4_3): the fire's removal off the screen (bank 0).
    ((0, 0x8828), '20 5d f2', lambda s: jsr(s['wide_shot'])),
    # Edge spawns (margin_edge_spawns): the flying enemies' place at the screen's edge (bank 0).
    ((0, 0x806B), 'b9 9e 80 18 65 1e 85 7e b9 9f 80 65 1f 85 7f',
     lambda s: jsr(s['wide_edge'])),
]
# The game's code the hack relies on: (place, length).
CHECKS = [(0xFFDA, 0x06), (0xD7DD, 0x03), (0xD7B8, 0x03), (0xF25D, 0x0E), (0xF26B, 0x23),
          ((0, 0x900A), 0x22)]
# The aids: (component, label, label_fr, hooks).
AIDS = [
    # No slowdown: the NMI's joypad read (JSR $D7B8), every frame: the overclock first.
    ('no_slowdown', 'No slowdown', 'Sans ralentissements', [
        (0xD472, '20 b8 d7', lambda s: jsr(s['wide_clock'])),
    ]),
    # Smooth scrolling: the play frame's scroll update (JSR $D019), the next picture's scroll
    # then final.
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'Défilement lissé (RAM du jeu)', [
        (0xC0B5, '20 19 d0', lambda s: jsr(s['wide_smooth'])),
    ]),
    # Invincible, bytes only: the two touch tests of the enemies and their shots (bank 0 $8169,
    # $848F: the only ways to the hit $C52C) see the game's own blinking after a hit ($66 made
    # the constant 1). Falling into a pit or the sea still kills.
    ('invincible', 'Invincible (pits and the sea still kill)',
     'Invincible (les trous et la mer tuent toujours)', [
        ((0, 0x8169), 'a6 66', 'a2 01'),
        ((0, 0x848F), 'a6 66', 'a2 01'),
    ]),
    # Level select: a warp to the areas, Left or Right held and Select pressed in play.
    ('level_select', 'Level select (hold Left / Right, press Select: area warp)',
     'Choix du niveau (Gauche / Droite tenu, Select : téléportation de région)', [
        (0xC0D3, '29 20 f0 03', lambda s: jsr(s['wide_level'])),
    ]),
]

# ---------------------------------------------------------------------------------------------
# The builder (16 KiB banks, the last one fixed at $C000).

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


def translated(original, moved):
    """A hook's original bytes in another build: the fixed-bank addresses its JSR and JMP call
    moved as the build's own places."""
    out = bytearray(original)
    for i in range(len(out) - 2):
        if out[i] in (0x20, 0x4C):
            target = out[i + 1] | out[i + 2] << 8
            target = moved(target) if target >= 0xC000 else moved((0, target))[1]
            out[i + 1], out[i + 2] = target & 0xFF, target >> 8
    return bytes(out)


def pack(data, out):
    tools = os.environ.get('ZAXNES_TOOLS')
    if not tools or not os.path.isfile(os.path.join(tools, 'hackpack.py')):
        sys.exit('ZAXNES_TOOLS: the rust/tools folder of Zaxnes (its hackpack.py) is needed')
    sys.path.insert(0, tools)
    import hackpack
    extra = [d for d in os.environ.get('WIDE_DEFINES', '').split(',') if d]
    name, region, moved, defines, originals = BUILD
    code, sym = assemble(tuple(defines) + tuple(extra))
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF
    result = hackpack.Pack(name, code[:used], region=region, mappers=MAPPERS)

    def hook(group, place, original, new):
        own = originals.get(place)
        original = bytes.fromhex(original)
        new = new_bytes(new, sym)
        new = new + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), place
        original = bytes.fromhex(own) if own else translated(original, moved)
        place = moved(place)
        at = offset_of(place)
        assert data[at:at + len(original)] == original, f'{place}: not the expected bytes'
        group.hook(*pack_place(place), original, new)

    core = result.component('widescreen').group('core', label='Base', label_fr='Base')
    for place, length in CHECKS:
        core.check(*pack_place(moved(place)), length)
    for place, original, new in HOOKS:
        hook(core, place, original, new)
    for component, label, label_fr, places in AIDS:
        group = result.component(component).group(component, label=label, label_fr=label_fr)
        for place, original, new in places:
            hook(group, place, original, new)
    # Portable savestates: a state made with or without the hack goes on the same in the other
    # mode (the hack keeps nothing of its own between frames but the sprites' shadow).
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
