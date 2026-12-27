# Blades of Steel (USA): the widescreen hack

This document describes completely the modification of *Blades of Steel (USA)* that Zaxnes ships
as a built-in hack pack. The appendices hold the new code and the build script, which writes
every hook after checking the bytes it replaces.

Studied from the local disassembly in `bladesofsteelwide/disasm/zaxnes-local` (`SOURCE.txt`:
rebuilt byte for byte; its `HANDOFF.md` and `ram.inc` are static notes, wrong in places: the
sprite table's y is `$0312`, its x `$0324`, a player's x high byte `$03B5`; each fact below was
checked in the ROM's code and with the probe).

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Blades of Steel (USA)*, UNROM, 128 KiB PRG, CHR-RAM |
| Source data (iNES header excluded) | CRC-32 `8AB52A24` |
| Pack | `bladesofsteel-widescreen.zxpk` (format 2, NTSC, UNROM) |
| Other builds | USA Virtual Console `1394B713` (the same pack); Europe `C0EDEDD0` and Europe Virtual Console `811029EE`: `bladesofsteel-europe-widescreen.zxpk` (PAL). Not done yet: *Konamic Ice Hockey* (Japan), the Famicom Disk System release, another format and code |
| Changes | new code in the zone fantome (`$2000`; the extension's registers and RAM at `$3000`-`$3FFF`), the reset vector for the widescreen's core; two places of the fixed bank and one of bank 0 for the skaters in the margins (a component of their own); one place of the fixed bank or bank 0 for each aid; nothing in the game's free space |

## 2. The game

- UNROM: 8 banks of 16 KiB, the last fixed at `$C000`.
- **The frame.** The game runs in its NMI (`$C204`): the sprites' DMA, the nametable upload
  (`JSR $C022` at `$C225`), the scroll, the music (bank 6), the pads (`$C5E2`: held `$F9`, newly
  pressed `$F5`, A `$80`, B `$40`, Select `$20`, Start `$10`), the state machine (`$C464`, `$18`
  = 5 in a game, then `$30`, 7 in play: `$CF62`), the sprite table's sort (bank 0 `$8227`) and
  build (bank 0 `$8001`), last `JSR $C956` (`$C25A`). The main loop (`$C1FB`) only adds the frame
  counter `$1A` to the random number `$24` until the next NMI.
- **The rink.** The camera `$41:$40` follows the puck from 16 to 566, down `$42` from 0 to 47;
  the PPU gets `$FD`, `$FF` bit 0 and `$FC` (bank 1 `$8219`, `$829D`), two nametables side by side.
  Bank 1's column routine (`$835C`) draws the column the camera reaches (its column `$46` plus 34,
  or less 2) from a map of 4 screens across and 2 down: the screen's word at `$A879`
  (`2 x ((c >> 5) & 3) + 8 x v`), 8 x 8 blocks a screen, a block 4 x 4 tiles (the word at
  `$AA09`), its attribute byte at `$B43B` plus the block. Nametable row `r` holds the in-screen
  row `r` of the vertical half `h` for `r` below `$47 & 31` and of the other half from there (`h`:
  bit 5 of `$47` inverted, `$8366`); an attribute half takes the vertical half of its first row
  (`$84E1`). 104 columns are the rink (832 pixels).
- **The players and the puck.** Twelve skaters (X = 0-11, team X & 1, goalies 10 and 11) and the
  puck exist from each face-off (`$D72D`) to the next, and skate, pass and run their AI on the
  whole rink: x on 16 bits (`$03B5:$03A8`; the puck `$97:$96`), y `$03CF` (`$99`). The sprite
  table (bank 0) has a slot per object: 0 the puck, X + 1 the skater X (type `$0300`, y `$0312`,
  x `$0324`, attributes `$0336`). Each frame the screen x is the world x less the camera (`$E095`,
  `$E71B`), and a slot whose high byte is not 0 gets the type 0: not drawn (`$E0B1`, `$E738`).
  The metasprites are bank 0's `$8316` table, drawn by `$81B2` with an 8-bit x.
- **The collisions** all take two drawn slots' 8-bit screen x and y: the checks on a team's
  controlled skater (`$914C`, the loop `$9186`), the pick-up of the puck (`$B192`, `$B1B0`, `$B257`),
  the goalies (`$9809`, `$9862`), others (`$B065`, `$DE0D`, `$E9A7`). A skater off the screen
  takes part in none.
- **The fights.** Two controlled skaters bumped twice (`$924F`, `$9313`): `$62` = 1, the fighters
  `$0608`/`$0609` in state 4. Each punch landed is counted for the puncher's team (bank 0 `$AECC`,
  `$060A` + team); five win the fight (`$AFAF`), the other goes to the penalty box. Team 0 is pad
  1's (`$AD0E`), team 1 the computer's (`$956B`) or pad 2's.
- **The clock.** `$C0`-`$C3` (minutes, ten seconds, seconds, tenths), counted down by `$C6AD`
  (called at `$CF91` in play); at 0:00.0 the period ends (`$C6E0`, `JMP $CFE4`: the buzzer, `$30`
  = `$0A`, the next period's face-off, the game's end after the last).

## 3. The hack

- **The margins** are Zaxnes' margin decoder for this game
  (`rust/crates/zax-nes/src/wide_decode/bladesofsteel.rs`): each margin column is read from the
  rink's map exactly as the column routine `$835C` reads it, its tile and its sub-palette, with
  the split `$47` of the moment; nothing past the map's 128 columns. Only in a game (`$18` = 5),
  and each row is checked against what the nametable shows at the screen: a row that does not
  match (the intro's panel, the menus over the rink, a row the game is still redrawing after a
  vertical scroll) keeps empty margins. The split row itself (`$47 & 31`) holds one half's row
  or the other's by the way the camera came (scrolling up, the row routine draws it from the
  first half: at the top, `$47` = 0, nametable row 0 holds the lower half's row): the decoder
  takes the half whose tiles the centre shows. Checked against the nametables in 6 places of a
  game: 990 tiles of 990 and 990 palettes of 990 at the screen, and at the top (`$47` = 0) row 0
  then matched too. The table addresses are read from the code's operands (`$8528`, `$8556`,
  `$8431`): the European builds have them elsewhere.
- **The skaters and the puck in the margins** (`margin_enemies`), a component of its own: its
  three hooks are applied only with the option on, so that with it off no code of the pack runs
  in a frame (the game's random number `$24`, stirred by the main loop between NMIs, depends on
  every cycle the NMI takes). Only their drawing is cut in the game; the hack keeps the cut, so
  the game's logic and its collisions stay the original's:
  - the culls `$E0AF` (`LDA #$00 / STA $0301,X`) and `$E736` (`LDA #$00 / STA $0300`) become
    `JSR wide_cull_player` / `JSR wide_cull_puck`: with the option on and a margin, a slot whose
    screen x's high byte is `$FF` or 1 is recorded first (its type, its y on the screen as the
    game makes it, the high byte; the low byte is already in the table); then the type 0 as in
    the game;
  - the sprite build's end (bank 0 `$802A`, `LDA $07 / BNE / LDX $04`) becomes
    `JSR wide_draw`: after the game's own sprites, each record of this frame is drawn by
    `draw_meta`, the game's `$81B2` done with a 16-bit x: a sprite is placed when its x is in
    `[-M, 256 + M)`, its high byte in `WIDE_SPRHI` (`$5007` bit 5, the page `$02` declared at
    `$500C`, also when stale records are dropped); the page full stops it as the game's draw
    does, and the first record drawn turns with the frame (the frame counter modulo 13), so a
    full page leaves out a different one each frame rather than always the same. The records
    are then emptied. A frame without records after one with them clears the page's high bytes;
  - a skater half over the screen's edge, whose slot the game cuts whole, now shows his part on
    the screen too.
- **CPU time.** The drawing runs in the NMI, which in this game takes most of a frame.
  `wide_draw` writes the overclock every frame of a game: 255 with `no_slowdown`, else 64 lines
  with a margin, else 0 (Zaxnes arms it at line 240: it lets an NMI the drawing made late end
  before the next one), which Zaxnes ends at the main loop (`idle_loop` `$C1FB`-`$C203`). Measured
  from a game, 1200 frames, the same inputs: the frame counter `$1A` `$37` as without the pack at
  margins 128 and 248 with 64 lines; `$0F` (40 frames lost) at 248 with none, 1 frame lost with
  40 at 128. From power-on (3000 frames, into a game, the same inputs, margin 128): `$1A` the
  original's at frames 2000, 2500 and 3000. With every option off no code runs to write it: a
  state saved with `no_slowdown` on and loaded with every option off keeps the 255 the state
  holds (Zaxnes clears it when an aid is turned off, not at a state's load).
- **The reset** (the vector `$FFFC` points to `wide_boot`): the game's `CLD` and `SEI`, a margin
  of 248 asked for (the extension gives the host's when it is less), the game's wait for the PPU
  (`$C1C7`); 14 cycles longer, two of the wait's polls of `$2002`: the wait ends on the game's
  cycle.
- **No slowdown** (component `no_slowdown`, on): the NMI's call at `$C225` (`JSR $C022`) becomes
  `JSR wide_clock`: overclock 255 first. As in every game, the screens the game sets up with its
  NMI off (the title, the menus) are then made in fewer frames.
- **Smooth scrolling** (component `smooth_scroll`): the NMI's last call (`$C25A`, `JSR $C956`),
  the frame's logic done: in a game (`$18` = 5; nothing reported on the title and the menus), the
  camera `$41:$40` across and `$42` down, the camera of the next picture.
- **Invincible** (component `invincible`): the count of a fight's punch landed (bank 0 `$AECC`,
  `LDA $060A,Y / CLC / ADC #$01 / STA $060A,Y`) becomes `JSR wide_punch`: team 1's punches (the
  computer's, or pad 2's) are not counted, so pad 1's skater loses no fight; his own count as in
  the game (five win it). The fights are the game's only damage: a check or a fall costs nothing
  but the puck. No debug or invincibility flag of the game's own was found in its play code.
- **Level select** (component `level_select`): the play state's call of the clock (`$CF91`,
  `JSR $C6AD`) becomes `JSR wide_period`: while the clock runs (`$6C` = 0, the test `$C6AD` makes
  first: not during the stops of play), Select newly pressed (`$F5` bit 5: pad 1's, and in a
  one-player game pad 1's or pad 2's, `$C5FF` ORs them; the game reads no Select in play: no
  `AND #$20` of the pads' bytes there) puts the clock at 0:00.0 and
  takes the clock's own way out (`JMP $CFE4`): the period ends, the next one starts at its
  face-off, the game ends after the last as at the end of the clock. The score is kept. A held
  Select ends one period: the test reads the newly pressed byte.

Not here, for this game:

- **Asleep enemies and their grey** (`margin_freeze`, `margin_freeze_tint`): nothing is made
  ahead. The twelve skaters and the puck exist from each face-off (`$D72D`) and play on the whole
  rink in the original, off the screen too; the hack moves no band and makes nothing: the margins
  only draw them. Asleep, they would stop playing where the original has them play.
- **Edge spawns** (`margin_edge_spawns`): no generator; the game makes no object at all during
  play (fixed teams).
- **The reserve and slotless sleepers** (`margin_reserve`, `margin_freeze_slotless`): every
  object has its own slot of the sprite table for the whole game (0 the puck, 1-12 the skaters);
  no spawn waits for a slot, and the margins' drawing takes none (records in hack RAM).
- **Attacks limited to 4:3** (`<hero>_attacks_4_3`): the game's checks, shots and puck pick-ups
  are collisions between two drawn slots in 8-bit screen coordinates (section 2): a skater off
  the screen takes part in none. That is the original's rule, and with the hack the margins'
  skaters keep it (they are drawn from records, their slots still cut). Letting the checks and the
  pick-ups reach the margins would mean rewriting each collision routine for 16-bit positions
  (`$9186`, `$9828`, `$9881`, `$B065`, `$B192`, `$B1B0`, `$B257`/`$B280`, `$DE0D`, `$E9A7`,
  `$E9E7`): giving every slot a screen x high byte, keeping the margins' slots out of the game's
  own sprite draw, and testing the high bytes before each 8-bit compare (two slots 256 pixels
  apart look the same there). It would also change the game's rules: skaters off the screen
  would pick up the puck and fight there.

## 4. Options and aids

| Key | Bit | Default | What it does |
|---|---|---|---|
| `margin_enemies` | 0 | on | the skaters and the puck drawn in the margins |
| `invincible` | 1 | off | never loses a fight: pad 1's skater takes no punch |
| `no_slowdown` | 2 | on | extra CPU time each frame (overclock 255): no lag frames |
| `smooth_scroll` | 3 | off | the camera reported to Zaxnes |
| `level_select` | 4 | off | Select in play ends the period |

With every option off the game is the original to the cycle (section 5). With a margin of 0
and `margin_enemies` on, the component's code still runs each frame (it draws nothing): the
game's logic is the same, but its random number `$24` takes other values and the game goes
another way after a while (from power-on, the same inputs: first a goal or a pass differs after
some 4000 frames).

## 5. Checks

- **Margins**: the model against the nametables (section 3); pictures at margin 128 across the
  rink: the ice, the lines, the circles, the boards and the stands continuous with the centre on
  both sides, empty past the rink's ends and on the title and the menus.
- **Skaters**: in a game at margin 128, skaters drawn in the left and the right margins, moving
  with their positions. The centre against the option off, pixel by pixel: the same but the
  columns 247-255 of one frame (a skater half over the edge, now shown) until the random number
  differs (below).
- **Logic**: the option on against off, 3000 frames from power-on into a game with the same
  inputs: the CPU RAM the same at frames 2000, 2500 and 3000 but the random number `$24`, the
  stack's return addresses and the sprite build's scratch (`$00`-`$09`) and the sprite page.
- **Parity** (A11): margin 0 and every option off, and margin 128 with every option off, against
  the ROM without the pack, 6000 frames from power-on into a game (goals and periods played) with
  the same inputs: the whole CPU RAM (stack and `$24` included) and the nametables the same at
  frames 2000, 3000, 4000, 5000 and 6000. With `margin_enemies` on at margin 0: the same but `$24`
  and the stack up to frame 3000, the game gone another way by frame 4000 (section 4).
- **Invincible**: a fight between the two controlled skaters (from a game, `$62` = 1, `$0608` =
  6, `$0609` = 1, their state 4), B pressed every 20 frames: 3 hits each and the fight still on
  without the option; with it, 5 to 0, pad 1 wins. Without pressing: the computer wins 5 to 0
  without the option; with it, nothing counted for the computer.
- **Level select**: Select at frame 100 of a game: the clock 0:00, `$30` `$0A`, `$0B`, `$0C`, then
  the next period's face-off with the clock at 20:00; without the option, nothing; with the
  clock stopped (`$6C` held at 1), nothing.
- **Smooth scrolling** (`SMOOTHLOG`, in play, margins 128 and 0, 900 frames): on all 277 moving
  frames the picture's camera is the playfield's (offset 0); the report's x and y equal the
  playfield's scroll of the next picture on all 277.
- **Other builds**: the Europe build, PAL, every part found (`PACKDBG`: all the core's, each
  component's), played into a game at margin 128 (the margins and the skaters). The Virtual
  Console builds have the same bytes at every place (USA: 5 bytes differ at `$ED12`-`$ED2A`,
  Europe: one byte, bank 1 `$811D`, none the hack's or the decoder's).

### A. `src/wide.s`

```asm
; Blades of Steel (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates and the extension's RAM). Its registers and RAM are at
; $3000-$3FFF. Talks to the Zaxnes widescreen extension (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The margins are the decoder's (rust/crates/zax-nes/src/wide_decode/bladesofsteel.rs): the rink,
; from the game's map in bank 1.
;
; The game runs in its NMI ($C204); between two NMIs the main loop ($C1FB) stirs the random
; number $24 at each turn. Every cycle the NMI takes is a turn less, and an interrupt lands on
; another cycle when the instructions it interrupts differ: code run each frame changes the
; random numbers, and the game with them. So the widescreen's core runs code only at the reset
; (the margin asked for once, the host's margin then followed by the extension). The skaters
; and the puck in the margins are a component of their own (margin_enemies), its hooks applied
; only with its option on, as each aid's: with every option off no code of the pack runs in a
; frame, and the game is the original to the cycle.

EXT             = $3000
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

.ifndef MAX_MARGIN
MAX_MARGIN      = 248           ; the decoder fills any margin the host offers
.endif

; The game.
RESET_WAIT      = $C1C7         ; the reset's first wait for the vertical blank
NMI_UPLOAD      = $C022         ; the NMI's call the no_slowdown hook goes on to
NMI_LAST        = $C956         ; the NMI's last call (its logic done)
CAMERA_X        = $40           ; the camera across (16 to 568): pixels, high byte
CAMERA_X_HIGH   = $41

.segment "CODE"
.org $2000

; The reset (the vector at $FFFC points here instead of $C1C5): the game's CLD and SEI, the
; margin asked for, the most the decoder fills (the extension gives the host's when it is less),
; then the game's wait for the PPU. The wait polls $2002 every 7 cycles (LDA 4, BPL 3); this path
; takes 14 cycles more than the game's CLD and SEI (the stores 6, NOP 2, BIT 3, JMP 3), two polls
; exactly: the wait ends on the same cycle, and the game runs as without the hack from there.
wide_boot:
    CLD
    SEI
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    NOP
    BIT      $00
    JMP      RESET_WAIT

; No slowdown (the component no_slowdown): the NMI's call of the nametable upload ($C225, in
; place of JSR $C022): nearly a frame more of CPU time (overclock 255), then the game's call.
wide_clock:
    LDA      #$FF
    STA      WIDE_OVERCLOCK
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    JMP      NMI_UPLOAD

; Smooth scrolling (the component smooth_scroll): the NMI's last call ($C25A, in place of
; JSR $C956), the frame's logic done: the camera the next frame is scrolled to ($41:$40, the
; whole rink: the PPU's $FD and $FF bit 0 wrap at 512).
wide_smooth:
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    LDA      #$00                   ; nothing out of a game ($18 = 5): the title, the menus
    LDY      $18
    CPY      #$05
    BNE      :+
    LDA      CAMERA_X
    STA      REPORT + 1
    LDA      CAMERA_X_HIGH
    STA      REPORT + 2
    LDA      $42                    ; down: $42, 0 to 47 ($FC, $8236-$829F)
    STA      REPORT + 4
    LDA      #$00
    STA      REPORT + 5
    LDA      #$05                   ; x and y
:   STA      REPORT
    JMP      NMI_LAST

; Invincible (the component invincible): a fight's punch landed (bank 0 $AECC, in place of
; LDA $060A,Y / CLC / ADC #$01 / STA $060A,Y): the hits a fighter took, by team (Y = the
; fighter's slot & 1; five lose the fight, $AFAF). Team 0 is pad 1's ($AD16: the pads by team
; through $F5,X): its hits stay as they are, the other team's count as in the game.
wide_punch:
    CPY      #$01
    BEQ      :+
    LDA      $060A,Y
    CLC
    ADC      #$01
    STA      $060A,Y
:   RTS

; Level select (the component level_select): the play state's call of the clock ($CF91, in
; place of JSR $C6AD). While the clock runs ($6C = 0, the test $C6AD makes first), Select newly
; pressed ($F5 bit 5: pad 1, or pad 1 or pad 2 in a one-player game, $C5FF; the game reads no
; Select in play) ends the period the game's own way: the clock put at 0:00.0 and the path the clock
; takes at its end ($C6E0, JMP $CFE4: the buzzer, the next period, the game's end after the
; last). Otherwise the game's clock.
CLOCK           = $C0           ; the period's clock, a digit a byte: minutes, ten seconds,
                                ; seconds, tenths ($C6AD)
PAD_NEW         = $F5
PAD_SELECT      = $20
CLOCK_TICK      = $C6AD
PERIOD_END      = $CFE4
CLOCK_STOP      = $6C           ; the clock stopped (the clock's own gate at $C6AD)
wide_period:
    LDA      CLOCK_STOP
    BNE      @tick
    LDA      PAD_NEW
    AND      #PAD_SELECT
    BNE      :+
@tick:
    JMP      CLOCK_TICK
:   LDA      #$00
    STA      CLOCK
    STA      CLOCK + 1
    STA      CLOCK + 2
    STA      CLOCK + 3
    JMP      PERIOD_END

; ---------------------------------------------------------------------------------------------
; The players and the puck in the margins (margin_enemies).
;
; Every player and the puck live on the whole rink, x on 16 bits (players $03B5:$03A8, the puck
; $97:$96): the game moves them and runs their AI off the screen. Only the drawing is cut: each
; frame the screen x is the world x less the camera ($E095 for the 12 players, slots 1-12 of the
; sprite table; $E71B for the puck, slot 0), and a slot whose high byte is not 0 gets the type 0
; ($E0B1, $E738): not drawn, and left out of every collision, which all take the slots' 8-bit
; screen x and y between drawn slots (the puck carrier's checks $9186, the pick-up $B192, the
; goalies' $9828). The hack keeps that: the slot still gets its type 0, so the game's logic is
; the original's. Before, it records the slot (its type, its y on the screen, its x's high byte;
; the low byte is already in the sprite table) when its x is in the margins (high byte $FF or 1),
; and the sprite build's end ($802A, bank 0) draws the records with the game's own metasprites
; ($8316), each sprite's x on 16 bits, its high byte in WIDE_SPRHI.

WIDE_HOST       = EXT + $002    ; R: the margin the host offers
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
OPT_ENEMIES     = $01           ; bit 0: margin_enemies
OPT_NO_SLOWDOWN = $04           ; bit 2: no_slowdown
WIDE_LAYOUT     = EXT + $007    ; bit 5: the sprites' high bytes kept per sprite page
WIDE_PAGE       = EXT + $00C    ; W: the sprite page built (its high bytes cleared)
WIDE_SPRHI      = EXT + $100    ; W: sprite n's high byte of x at +4n
SPRITE_PAGE     = $02           ; the game's sprite page (OAM DMA from $0200)
.ifndef HACK_LINES
HACK_LINES      = 64            ; the scanlines of CPU time the margins' drawing takes at most
.endif

WV_T            = EXT + $201    ; scratch
WV_LO           = EXT + $202    ; a sprite's x
WV_HI           = EXT + $203
WV_XHI          = EXT + $204    ; the drawn record's x high byte
WV_SLOT         = EXT + $205    ; the drawn record's slot
WV_DIRTY        = EXT + $206    ; high bytes written on the last build
WV_FRAME        = EXT + $207    ; the frame ($1A) the records were made in
REC_N           = EXT + $208    ; the records made this frame
WV_SY           = EXT + $209    ; the game's Y, kept
REC_TYPE        = EXT + $210    ; per slot 0-12: the type the game took away (0: none)
REC_HI          = EXT + $220    ; its screen x's high byte
REC_Y           = EXT + $230    ; its screen y

SLOT_TYPE       = $0300         ; the sprite table: type (0 not drawn), y, x, attributes
SLOT_Y          = $0312
SLOT_X          = $0324
SLOT_ATTR       = $0336
PLAYER_Y        = $03CF         ; a player's y on the rink (X = 0-11, slot X + 1)
PUCK_ON         = $91           ; the puck in play
PUCK_Y          = $99
CAMERA_Y        = $42
FRAME           = $1A
OAM_FULL        = $07           ; the sprite build's flag of a full page
OAM_NEXT        = $04           ; its next sprite
METASPRITES     = $8316         ; bank 0: the metasprites of the sprite table's types

WV_N            = EXT + $20A    ; the records' slots left to draw

; A margin to draw in: margin_enemies on and a margin; Z set when not.
margin_on:
    LDA      WIDE_OPTIONS
    AND      #OPT_ENEMIES
    BEQ      @out
    LDA      WIDE_HOST
@out:
    RTS

; A record when the screen x's high byte (WV_T) is $FF or 1, slot Y; the type and the y in A and
; WV_LO. Then the game's own work.
record:
    LDA      WV_T
    CMP      #$01
    BEQ      :+
    CMP      #$FF
    BNE      @out
:   STA      REC_HI,Y
    LDA      WV_LO
    STA      REC_Y,Y
    LDA      SLOT_TYPE,Y
    STA      REC_TYPE,Y
    LDA      FRAME
    STA      WV_FRAME
    INC      REC_N
@out:
    RTS

; A player's slot taken off the screen ($E0AF, in place of LDA #$00 / STA $0301,X): A the
; screen x's high byte, X the player.
wide_cull_player:
    STA      WV_T
    STY      WV_SY
    JSR      margin_on
    BEQ      @cull
    LDA      PLAYER_Y,X             ; its y on the screen, as $E0A5 makes it
    SEC
    SBC      CAMERA_Y
    STA      WV_LO
    TXA
    TAY
    INY
    JSR      record
@cull:
    LDY      WV_SY
    LDA      #$00
    STA      SLOT_TYPE + 1,X
    RTS

; The puck's slot taken off the screen ($E736, in place of LDA #$00 / STA $0300): A the screen
; x's high byte, or 0 with the puck out of play ($91 = 0).
wide_cull_puck:
    STA      WV_T
    STY      WV_SY
    LDA      PUCK_ON
    BEQ      @cull
    JSR      margin_on
    BEQ      @cull
    LDA      PUCK_Y                 ; its y on the screen, as $E72D makes it
    SEC
    SBC      CAMERA_Y
    STA      WV_LO
    LDY      #$00
    JSR      record
@cull:
    LDY      WV_SY
    LDA      #$00
    STA      SLOT_TYPE
    RTS

; The sprite build's end ($802A, bank 0, in place of LDA $07 / BNE $803B / LDX $04), each frame
; of a game: first the CPU time asked for, written every frame (255 with no_slowdown, else
; HACK_LINES with a margin, else 0: Zaxnes arms it at line 240, where it lets an NMI that the
; drawing made late end before the next one). Then the records of this frame drawn after the
; game's own sprites while the page has room, from a slot that turns each frame (a full page
; leaves out a different record each frame, not always the same); then the game's flags for its
; BNE and X for its fill of the page's rest.
wide_draw:
    LDA      WIDE_OPTIONS
    AND      #OPT_NO_SLOWDOWN
    BEQ      :+
    LDA      #$FF
    BNE      @clock
:   JSR      margin_on
    BEQ      @clock
    LDA      #HACK_LINES
@clock:
    STA      WIDE_OVERCLOCK
    LDA      REC_N
    BEQ      @none
    LDA      #$20
    STA      WIDE_LAYOUT
    LDA      #SPRITE_PAGE           ; the page built: its high bytes start from 0
    STA      WIDE_PAGE
    STA      WV_DIRTY
    LDA      WV_FRAME               ; records of an older frame: dropped
    CMP      FRAME
    BNE      @clear
    LDA      FRAME                  ; the first slot: the frame modulo 13
:   CMP      #13
    BCC      :+
    SBC      #13
    BCS      :-
:   TAY
    LDA      #13
    STA      WV_N
@slot:
    LDA      OAM_FULL
    BNE      @clear
    LDA      REC_TYPE,Y
    BEQ      @next
    STY      WV_SLOT
    LDA      SLOT_ATTR,Y
    STA      $00
    LDA      REC_Y,Y
    STA      $01
    LDA      SLOT_X,Y
    STA      $02
    LDA      REC_HI,Y
    STA      WV_XHI
    LDA      REC_TYPE,Y
    JSR      draw_meta
    LDY      WV_SLOT
@next:
    DEY
    BPL      :+
    LDY      #12
:   DEC      WV_N
    BNE      @slot
@clear:
    LDA      #$00
    STA      REC_N
    LDY      #12
:   STA      REC_TYPE,Y
    DEY
    BPL      :-
    BMI      @end
@none:
    LDA      WV_DIRTY               ; high bytes of the last build: this page's cleared
    BEQ      @end
    LDA      #$00
    STA      WV_DIRTY
    LDA      #SPRITE_PAGE
    STA      WIDE_PAGE
@end:
    LDX      OAM_NEXT
    LDA      OAM_FULL
    RTS

; The game's metasprite draw ($81B2) with a 16-bit x: A the type, $00 the attributes, $01 the
; y, $02 and WV_XHI the x. A sprite is placed when its x is in the wide view, [-M, 256 + M).
draw_meta:
    ASL      A
    TAY
    LDA      METASPRITES,Y
    STA      $08
    LDA      METASPRITES + 1,Y
    STA      $09
    LDY      #$00
    LDA      ($08),Y
    BNE      :+
    RTS
:   INY
    STA      $03                    ; the sprites
    LDA      $00
    AND      #$60
    STA      $0B
    ASL      A
    STA      $0C                    ; bit 7: flipped across
    LDX      OAM_NEXT
@sprite:
    LDA      ($08),Y                ; y
    CLC
    ADC      $01
    STA      $0200,X
    INY
    LDA      ($08),Y                ; tile
    STA      $0201,X
    INY
    LDA      ($08),Y                ; attributes ($821C: bit 7 with $06 bit 2, the object's flips)
    BPL      @own
    BIT      $06
    BEQ      @own
    AND      #$7F
    EOR      $0B
    JMP      @attr
@own:
    EOR      $00
@attr:
    STA      $0202,X
    INY
    LDA      $0C
    ASL      A
    LDA      ($08),Y                ; x
    BCC      :+
    EOR      #$FF                   ; flipped: -x - 8
    ADC      #$F8
:   STA      WV_T
    CLC
    ADC      $02
    STA      WV_LO
    LDA      WV_T
    BMI      :+
    LDA      WV_XHI
    ADC      #$00
    JMP      @high
:   LDA      WV_XHI
    ADC      #$FF
@high:
    STA      WV_HI
    BEQ      @put
    CMP      #$01
    BNE      @left
    LDA      WV_LO                  ; right margin: x below 256 + M
    CMP      WIDE_HOST
    BCS      @skip
    BCC      @put
@left:
    CMP      #$FF
    BNE      @skip
    LDA      WV_LO                  ; left margin: x from -M
    CLC
    ADC      WIDE_HOST
    BCC      @skip
@put:
    LDA      WV_HI
    STA      WIDE_SPRHI,X
    LDA      WV_LO
    STA      $0203,X
    INX
    INX
    INX
    INX
    BEQ      @full
@skip:
    INY
    DEC      $03
    BEQ      :+
    JMP      @sprite
:   STX      OAM_NEXT
    RTS
@full:
    INC      OAM_FULL
    STX      OAM_NEXT
    RTS

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the Blades of Steel (USA) widescreen hack pack.

Usage: python -I tools/build.py <Blades of Steel (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, UNROM (128 KiB of PRG in 16 KiB banks, the
last fixed at $C000), CHR-RAM. Each hook carries the game's bytes it replaces, checked by Zaxnes
before it applies them, with checks of the game's code the hack relies on. src/wide.s is
assembled (ca65 + ld65, run through WSL when not on the PATH) for $2000: the zone fantome, which
Zaxnes shows to instruction fetches from power-on, the extension unlocked, its registers and RAM
at $3000-$3FFF. Nothing goes in the game's free space and the ROM keeps its size. The margins
are the decoder's (Zaxnes, wide_decode/bladesofsteel.rs).
"""

NAME = 'Blades of Steel (USA) widescreen'
SOURCE_CRC = 0x8AB52A24         # Blades of Steel (USA), data without the header
BUILDS = {
    0x8AB52A24: (NAME, 'ntsc'),
    # The USA Virtual Console: 5 bytes of the fixed bank differ ($ED12-$ED2A), none the hack's.
    0x1394B713: ('Blades of Steel (USA) (Virtual Console) widescreen', 'ntsc'),
    # Europe and its Virtual Console: PAL; every hook and check at the USA's place with the USA's
    # bytes (bank 1's map tables moved, which the decoder reads from the code's operands).
    0xC0EDEDD0: ('Blades of Steel (Europe) widescreen', 'pal'),
    0x811029EE: ('Blades of Steel (Europe) (Virtual Console) widescreen', 'pal'),
}
REGION = 'ntsc'
MAPPERS = (2,)
PRG_BANKS = 8                   # of 16 KiB

# The widescreen's patches: (place, the game's bytes, the new bytes); a place is a CPU address of
# the fixed bank. The reset vector: the reset goes through the hack's code first (the margin
# asked for once; src/wide.s: no code of the widescreen runs each frame, and the reset's wait
# ends on the game's own cycle).
HOOKS = [
    (0xFFFC, 'c5 c1', lambda s: bytes([s['wide_boot'] & 0xFF, s['wide_boot'] >> 8])),
]
# The skaters and the puck in the margins, a component of their own (applied only with the option
# margin_enemies on: with it off no code of the pack runs in a frame, and the random number the
# main loop stirs between NMIs stays the original's): a player's slot taken off the screen
# (LDA #$00 / STA $0301,X), the puck's (LDA #$00 / STA $0300), the sprite build's end in bank 0
# (LDA $07 / BNE $803B / LDX $04).
ENEMIES = ('margin_enemies', 'Skaters and puck in the margins', 'Joueurs et palet dans les marges', [
    (0xE0AF, 'a9 00 9d 01 03', lambda s: jsr(s['wide_cull_player'])),
    (0xE736, 'a9 00 8d 00 03', lambda s: jsr(s['wide_cull_puck'])),
    ((0, 0x802A), 'a5 07 d0 0d a6 04', lambda s: jsr(s['wide_draw']) + bytes([0xD0, 0x0C])),
])
# The game's code the hack relies on: (place, length): the reset's start, the NMI's calls around
# the aids' hooks and its end; the screen x of the players ($E095) and of the puck ($E71B) before
# their cull; bank 0's sprite build ($8001-$803B) and its metasprite draw ($81B2-$8226) whose
# work draw_meta does, and its metasprites' table ($8316).
CHECKS = [(0xC1C5, 0x0C), (0xC228, 0x05), (0xC25D, 0x0A), (0xC022, 0x03), (0xC956, 0x03),
          (0xE095, 0x1A), (0xE71B, 0x1B), ((0, 0x8001), 0x29), ((0, 0x8030), 0x0C),
          ((0, 0x81B2), 0x75), ((0, 0x8316), 0x02)]
# The aids: (component, label, label_fr, hooks).
AIDS = [
    ENEMIES,
    # No slowdown: the NMI's call of the nametable upload (JSR $C022): the overclock first.
    ('no_slowdown', 'No slowdown', 'Sans ralentissements', [
        (0xC225, '20 22 c0', lambda s: jsr(s['wide_clock'])),
    ]),
    # Smooth scrolling: the NMI's last call (JSR $C956), its logic done.
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'Défilement lissé (RAM du jeu)', [
        (0xC25A, '20 56 c9', lambda s: jsr(s['wide_smooth'])),
    ]),
    # Invincible: a fight's punch landed (bank 0, LDA $060A,Y / CLC / ADC #$01 / STA $060A,Y):
    # pad 1's team takes no hit.
    ('invincible', 'Invincible (never loses a fight)',
     'Invincible (ne perd aucune bagarre)', [
        ((0, 0xAECC), 'b9 0a 06 18 69 01 99 0a 06', lambda s: jsr(s['wide_punch'])),
    ]),
    # Level select: the play state's call of the clock (JSR $C6AD): Select ends the period.
    ('level_select', 'Level select (Select in play ends the period)',
     'Choix du niveau (Select en jeu finit la période)', [
        (0xCF91, '20 ad c6', lambda s: jsr(s['wide_period'])),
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
    result = hackpack.Pack(NAME, code[:used], region=REGION, mappers=MAPPERS)

    def hook(group, address, original, new):
        original = bytes.fromhex(original)
        new = new_bytes(new, sym)
        new = new + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), hex(address)
        at = offset_of(address)
        assert data[at:at + len(original)] == original, f'{address}: not the expected bytes'
        group.hook(*pack_place(address), original, new)

    core = result.component('widescreen').group('core', label='Base', label_fr='Base')
    for address, length in CHECKS:
        core.check(*pack_place(address), length)
    for address, original, new in HOOKS:
        hook(core, address, original, new)
    for component, label, label_fr, places in AIDS:
        group = result.component(component).group(component, label=label, label_fr=label_fr)
        for address, original, new in places:
            hook(group, address, original, new)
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
    global NAME, REGION
    crc = zlib.crc32(data)
    assert crc in BUILDS, 'not a known build of Blades of Steel'
    NAME, REGION = BUILDS[crc]
    if len(sys.argv) > 3 and sys.argv[2] == '--pack':
        pack(data, sys.argv[3])
        return
    sys.exit('usage: build.py <rom> --pack <out.zxpk>')


if __name__ == '__main__':
    main()
```
