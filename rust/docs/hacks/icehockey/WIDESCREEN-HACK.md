# Ice Hockey (USA): the widescreen hack

This document describes completely the modification of *Ice Hockey (USA)* that Zaxnes ships as a
built-in hack pack. The appendices hold the new code and the build script, which writes every
hook after checking the bytes it replaces.

Studied from the local disassembly in `icehockeywide/disasm/zaxnes-local` (`SOURCE.txt`: rebuilt
byte for byte; its `HANDOFF.md` and `ram.inc` are static notes, checked where used: its game
state numbers are wrong, and its "2 pixels per unit" holds for the logical copies `$A4`/`$AC`,
not for the positions the sprites are drawn from, section 2).

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Ice Hockey (USA)*, NROM, 32 KiB PRG, 8 KiB CHR-ROM |
| Source data (iNES header excluded) | CRC-32 `AE64CA77` |
| Pack | `icehockey-widescreen.zxpk` (format 2, NTSC, NROM) |
| Changes | new code in the zone fantome (`$2000`; the extension's registers and RAM at `$3000`-`$3FFF`), 15 places of the game patched by the widescreen and 5 by the aids; nothing in the game's free space |

## 2. The game

- NROM: the game's code at `$8000` (the NMI `$805A`, the reset `$8000`), the camera, sprites and
  sound at `$C000`.
- The game runs in its NMI: the sprite DMA of page 2 (`$8077`), the scroll (`$8171`: `$FD`
  across, `$0574` down), the pads (`JSR $82F9` at `$808A`), the state's work (`$80E0`,
  `JSR $8359`), which builds the next sprite page through `$8AD8` (sprite `$DB` from
  `$DC`-`$DF`), the rest of the page hidden and `$DB` put back to 0 (`$80E3`-`$80F7`), last
  `JSR $F900` (`$8108`). The main loop (`$8050`-`$8058`) only clears `$07` and jumps to itself;
  an NMI that comes while `$07` is still set does nothing (`$805B`): the game's lag frames.
- The pads (`$82F9`): bit 7 A, 6 B, 5 Select, 4 Start, then up, down, left, right; `$0F` and `$10`
  pads 1 and 2, the buttons newly pressed while the debounce `$14` is set (the menus) and as held
  once it is cleared (`$8C2F`, `$8F4D`, `$A353`: in play), `$15,X` each team's. `$00` bit 7 is the
  attract game, bit 0 a one-player game (pad 1 plays team `$06`, `$8342`).
- The rink is 512 pixels wide, drawn whole in the two nametables side by side; the camera `$FD`
  (0-255) follows the puck (`$C606`) and never goes past either end. The state `$08` is 0 at the
  title, the menus and the line-ups, 2 a face-off, 3 play, 4 a goal, 6 and 8 a period's end, 7 the
  penalty shots after a tie (the probe's runs); the rink is on screen from 2.
- The players: eight skaters in fixed slots 1-8 (team 0 1-4, team 1 5-8), their state `$24,X`,
  their position `$54,X` down and `$6C:$64,X` across in pixels of the rink (the logical copies
  `$A4`/`$AC` are halves, the collisions' units), all placed at each face-off (`$8BED`, `$8F52`)
  and all run every frame wherever they are. Two goalies (`$B6`-`$B9` the right one, `$BA`-`$BD`
  the left one: down, across within their half, a blink timer). The puck: `$1F` down,
  `$22:$21` across.
- The camera matters to the game's logic in one place only: the goalies (`$A9E7`). The goalie of
  the camera's half (`$D4` = bit 7 of `$FD`) runs its full routine (`$AB10` a pad's, `$AB4F` the
  computer's) and is drawn (`$AD21`); the other one runs `$AAE8` (back to its crease, following
  the puck's height) and is not drawn. Nothing else reads `$FD` but the drawing (all its reads:
  `$8171`, `$A9EF`, `$C606`-`$C654` the camera itself, and the sprites below).
- The sprites, all drawn from world positions less `$FD`:
  - the skaters (`$C027`): drawn only when `$6C:$64 - $FD` has a high byte of 0 (`$C06D`), each
    of their five sprites at that x plus an offset, a sprite wrapped past an edge dropped
    (`$C15D`);
  - the goalie of the camera's half (`$AD7B`, four sprites): drawn when `$D4:x - $FD` has a high
    byte of 0 (`$AD9F`);
  - the puck (`$CC66`): at `$21 - $FD - 4` whatever its high byte (the camera follows it), its
    shadow at the same x;
  - the teams' flags on the rink's board (`$CDF2`): team 0's two columns at `$A0` and `$A8`,
    team 1's at `$150` and `$158` (`$CE0F`, `$CE2E`), each drawn only on the screen;
  - the referee and the face-off marks (`$9109`, `$9840`): at the face-off spot, which the camera
    shows; the title's skaters (`$A148`) and the line-ups' (`$ED21`, through `$C0F5`) in the menus.
- Damage: none. A check (`$AF35`, the skaters' logical positions within 4 and 8), a goalie's bump
  (`$AA47`), a hard shot (`$A604`) and a fight's loser (`$B1DA`-`$B209`) knock a skater down
  through `$B21A` (a fall) or `$B221` (a stagger): the puck lost (`$B233`), a moment on the ice.
  A fight's player goes to the penalty box (`$24,X` = 2).
- The period clock (`$CEB1`, called by the play states at `$8CC1`, `$93AC`, `$96B3`): `$0436`
  minutes, `$0437` seconds, `$0438` frames of a game second; at 0:00 the period ends (`$CF1A`,
  carry set), the period count `$0431` goes on, after the third the match ends (or the penalty
  shots).

## 3. The hack

- **The margins** are Zaxnes' margin decoder for this game
  (`rust/crates/zax-nes/src/wide_decode/icehockey.rs`): the rink's columns the screen does not
  show, from the nametables where the game drew them (world column 0-63 = plane column 0-63, with
  their attribute bits), and nothing past the boards. Only with the rink on screen (`$08` from
  2).
- **The frame's settings** (`wide_nmi`, `$808A` in place of `JSR $82F9`, after the NMI's sprite
  DMA and before the frame's logic): the margin asked for (the host's, whole tiles, up to 248),
  the objects' margin OM (that margin with `margin_enemies`, else 0), the sprite page declared
  (`$500C` = 2: its high bytes cleared, kept per page with `$5007` bit 5, so a lag frame keeps the
  page it shows), the CPU time without `no_slowdown`, then the game's call.
- **The players and the puck in the margins** (`margin_enemies`, on): every one of them already
  exists and acts on the whole rink, so only the drawing changes. Each hooked test computes the
  object's x less the camera on 16 bits; a sprite with a high byte of 0 is drawn as the game's, a
  sprite with `$FF` (left) or 1 (right) within OM is drawn in that margin, its high byte written
  at `WIDE_SPRHI + 4 x $DB` by `wide_put` in place of the hooked `JSR $8AD8`; past OM it is not
  drawn. With OM 0 each test is the game's own.
  - the skaters: `wide_skater_vis` (`$C06D`) lets a skater in a margin through,
    `wide_skater_draw` (`$C091`) marks the draw as a skater on the rink (the line-ups' skaters use
    the same sprite code), `wide_skater_x` (`$C156`) places each sprite;
  - the goalies: `wide_goalies` (`$AA3A`) runs the game's draw of the camera's half's goalie, then
    draws the other one (its four sprites alone, `$AD7B`, with its half in `$D4`, the left one
    hidden while `$0558` is set as the game hides it), so both nets have their goalie in the
    margins; `wide_goalie_x` (`$AD9F`) places each sprite. The far goalie moves as the game moves
    it (`$AAE8`).
  - the puck: `wide_puck_x` (`$CCBE`) with its high byte `$22`; the game always draws it, so on the
    screen nothing changes; in a margin it is drawn there instead of at the wrong side.
  - the teams' flags on the board: `wide_flag0` and `wide_flag1` (`$CE0F`, `$CE2E`), each column in
    the wide view drawn (the board's background in the margins is the decoder's).
  - left as the game draws them: the referee and the face-off marks, always at the face-off spot
    the camera shows; the puck in the net after a goal (`$CC66` first branch), at the net the camera
    shows.
- **No slowdown** (component `no_slowdown`, on): overclock 255 at the NMI's first call after the
  sprite DMA (`$807C`, in place of `JSR $8194`). The main loop is declared as the wait
  (`$8050`-`$8058`), so the overclock stops there.
- **The CPU time without it**: the hack's tests cost the NMI some cycles (the sprites' tests above
  all). Ice Hockey often lags (its NMI finds `$07` still set), so without lines the hack would lag
  more than the original. `wide_nmi` asks for 24 lines without OM and 44 with it (section 5).
- **Smooth scrolling** (component `smooth_scroll`): at the NMI's last call (`$8108`, in place of
  `JSR $F900`), the frame's logic done, the rink's scroll the next frame shows: across `$FD`, down
  `$0574` (signed, -8 to 8, reported plus 8); nothing while `$08` is below 2 (title, menus).
- **Invincible** (component `invincible`, off): the heads of the two knock-downs (`$B21A`,
  `$B221`, in place of their `JSR $B233`) return at once for a skater of a team a pad plays (team
  `$06` in a one-player game, both teams in a two-player one, none in the attract game): checks,
  the goalies' bumps, hard shots and a lost fight no longer make him fall or stagger, and he keeps
  the puck. The game has no other damage. Fights and penalties stay the game's (a penalty is a rule
  of the match).
- **Level select** (component `level_select`, off): at the period clock's head (`$CEB1`, in place
  of `LDA $0412`, the game's `BNE` kept after the call), Select pressed on pad 1 (`$0F` bit 5, held
  in play, so taken on its rising edge against last frame's bit kept in `WV_SELECT`: a held Select
  ends one period; the game reads Select nowhere in play) puts the clock at 0:00 (`$0436`-`$0438`), so the game ends
  the period its own way at its next tick: the next period, or after the third the match's end or
  its penalty shots. A match has no stages; its periods are what this select chooses. Teams, speed
  and the period's length are chosen in the game's own menu.

Not here, for this game:

- **Asleep enemies and their tint** (A3): nothing is made ahead. The eight skaters, the two
  goalies and the puck exist all match long in fixed slots (`$24`-`$2B`, `$B6`-`$BD`, `$1F`-`$22`),
  are placed at each face-off (`$8BED`, `$8F52`) and act wherever they are; no test of the
  camera removes, makes or stops them (`$FD`'s reads, section 2). The far goalie's routine
  (`$AAE8`) is the game's rule for the half the camera is not in, not a sleep the margins add; it
  stays the game's.
- **Attacks limited to 4:3** (A4): the players' checks (`$AF35`), shots and passes act on world
  positions in the original, anywhere on the rink, never cut at the screen's edge; there is no
  removal band, so nothing to limit or to let reach the margins.
- **Edge spawns** (A5): no generators; nobody is made at an edge.
- **The reserve and slotless sleepers** (A6): no spawns and no slot is ever taken by the margins;
  the game's eight skater slots are its eight skaters.

## 4. Options and aids

| Key | Bit | Default | What it does |
|---|---|---|---|
| `margin_enemies` | 0 | on | the skaters, both goalies, the puck and the teams' flags drawn in the margins |
| `invincible` | 1 | off | your team's skaters never knocked down (checks, bumps, shots, fights); penalties stay |
| `no_slowdown` | 2 | on | extra CPU time each frame (overclock 255): no lag frames |
| `smooth_scroll` | 3 | off | the rink's scroll, across and down, reported to Zaxnes |
| `level_select` | 4 | off | Select in play ends the period (the next one, or the match's end) |

With a margin of 0, or every option off, the game is the original (section 5).

## 5. Checks

The runs start from power-on or from states saved without the pack; a game is started through the
menus (Start, the team, the line-up's End with down then A).

- **Players in the margins** (margin 128 and 248): skaters seen entering and leaving both margins,
  both goalies always at their nets at margin 248, the far goalie in the right margin with the
  camera left, the flags whole on the board; two skaters pinned at x 20 and 496 (camera `$7F`)
  drawn in the left and right margins. The centre against `margin_enemies` off, 1500 frames of
  play, 5 pictures: identical but for 40 pixels of one picture, the left sprite of a skater whose
  centre is past the right edge (the game hides the whole skater, the hack draws it, so its
  first 4 pixels show); the game's RAM identical but for the sprite page and the sprite scratch
  `$DD`-`$DF`. At margin 248 a frame holds at most 53 sprites of the page's 64 (1500 frames of
  play, a goal and face-offs).
- **Parity**: 2400 frames from power-on, the menus then play, the same inputs, `no_slowdown` off:
  the game's RAM (but for the stack, the sprite page and `$D0`-`$DF`) the same as the ROM's without
  the pack at margin 0, 64, 128 and 248, `margin_enemies` on or off. The menus (750 frames from
  power-on): RAM the same but for dead stack bytes, pictures the same.
- **The CPU time** (the same 2400 frames; the ROM's own lag gives `$0D` = `$5A`, the clock 6:01):
  at margin 0, 0 lines give `$27`, 8 `$43`, 16 a different game, 24 `$5A` and the RAM the same,
  32 `$5B`; with OM at margin 128, 24 `$2F`, 32 `$57`, 40 the same, 48 `$5B`; at margin 248, 40
  `$59`, 44 the same. Hence 24 and 44 (44 gives the same RAM at 64, 128 and 248).
- **No slowdown**: `$5006` = 255 with it, 44 with OM, 24 without.
- **Smooth scrolling** (`SMOOTHLOG`, 1500 frames of play, margin 128 and margin 0): 417 moving
  frames each, the reported camera the playfield's scroll on all (offset 0).
- **Invincible**: 3000 frames of play, the same inputs: team 1's skaters (pad 1's) knocked down 11
  times without the option, 0 with it (team 0's, the computer's, 47 times).
- **Level select**: Select at a face-off: the clock 0:00, the period's end (state 6), the next
  period at 7:00 (`$0431` 0, 1, 2); the third: the penalty shots ("PS", state 7) after a 0-0 tie.
  Select held from frame 1300 to 2400 (and from power-on's play to frame 3000) ends one period
  only (`$0431` 0 to 1); two presses end two. Without the option, Select in play changes no byte
  of the game's RAM.
- **Other builds** (A12): no other build of the game is on this machine. Ice Hockey (Europe)
  (`92924548`) and its Virtual Console build (`8C36176E`) are not done yet: their ROMs are not
  here. The Japanese original (Famicom Disk System, which Zaxnes runs) is not done yet either: no
  image of it here. *USA Ice Hockey in
  FC* and *Stick Hunter* are other games. The reference dumps hold a pirate copy of the USA ROM
  (`36BEF702`, `[p1]`: title graphics and text changed, `$DCF9`-`$DD89`, `$DDDE`, `$E450`,
  `$E746` and CHR `$1E00`-`$1FEF`): every place the pack patches is the USA's there, but it is
  not a build and not in the game database, so it is not listed.

Not checked: the hack in the app with a real pad (the probe's runs only), a two-player game.

### A. `src/wide.s`

```asm
; Ice Hockey (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates and the extension's RAM). Its registers and RAM are at
; $3000-$3FFF. Talks to the Zaxnes widescreen extension (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The margins are the decoder's (rust/crates/zax-nes/src/wide_decode/icehockey.rs): the rink the
; game draws whole in its two nametables. The game runs in its NMI ($805A); the main loop ($8050)
; only waits (it clears $07 and jumps to itself).
;
; The skaters, the goalies and the puck keep the game's world positions across the 512-pixel
; rink (the skaters $6C:$64, the goalies their half $D4 and $B7,X, the puck $22:$21); the game
; draws a sprite only when its x less the camera $FD has a high byte of 0. The hack draws the
; ones in a margin of OM (the objects' margin: the host's margin with margin_enemies, else 0)
; with their high byte in WIDE_SPRHI. Every object always exists and acts wherever it is (world
; coordinates), so only the drawing changes; with OM 0 every hooked test is the game's own.

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: margin the host offers on each side
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_LAYOUT     = EXT + $007    ; bit 5: the sprites' high bytes kept per sprite page
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
WIDE_PAGE       = EXT + $00C    ; W: the sprite page built (its high bytes cleared)
WIDE_SPRHI      = EXT + $100    ; W: sprite n's high byte of x at +4n
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling
OPT_ENEMIES     = $01           ; bit 0: margin_enemies (the players and the puck)
OPT_NO_SLOWDOWN = $04           ; bit 2: no_slowdown

.ifndef MAX_MARGIN
MAX_MARGIN      = 248           ; the decoder fills any margin the host offers
.endif
.ifndef HACK_LINES
HACK_LINES      = 44            ; without no_slowdown, with the objects' margin: the lines that
.endif                          ; pay for the hack's work (measured, tools/doc_body.md section 5)
.ifndef HACK_LINES_0
HACK_LINES_0    = 24            ; without the objects' margin: measured, 2400 frames from
.endif                          ; power-on with the same inputs, $0D and the clock as the ROM's

; The hack's RAM.
WV_OM           = EXT + $200    ; the objects' margin of this frame
WV_SXH          = EXT + $201    ; the skater's x less the camera, high byte
WV_SKATER       = EXT + $202    ; 1 while the game draws a skater on the rink ($C091)
WV_SPRHI        = EXT + $203    ; the high byte of the sprite about to be written
WV_LO           = EXT + $204    ; scratch
WV_HI           = EXT + $205
WV_X            = EXT + $206    ; X kept across wide_put
WV_D4           = EXT + $207    ; the goalies' draw: the camera's half, the goalies' indices
WV_GX           = EXT + $208
WV_GX2          = EXT + $209
WV_SELECT       = EXT + $20A    ; level select: last frame's Select ($20 held)

; The game.
READ_PADS       = $82F9         ; the NMI's pad reading
NMI_PALETTE     = $8194         ; the NMI's first call after the sprite DMA
NMI_LAST        = $F900         ; the NMI's last call (its logic done)
OAM_PUT         = $8AD8         ; writes sprite $DB from $DC-$DF
SKATER_SPRITES  = $C0F5         ; a skater's sprites from $0A (y) and $0B (x)
SKATER_DRAWN    = $C07A         ; the skater's draw past its on-screen test
SKATER_NOT      = $C094         ; the skater not drawn
SKATER_PUT      = $C171         ; the skater's sprite drawn
GOALIE_DRAW     = $AD21         ; the goalie's update and draw (X: 0 right, 4 left)
GOALIE_SPRITES  = $AD7B         ; the goalie's four sprites alone
FLAG_0          = $CE15         ; the game's own flags' draw, team 0 then team 1
FLAG_1          = $CE34
FLAG_PUT        = $CE81        ; a column of a flag's sprites at x A, y $0A
CAMERA          = $FD           ; the rink's scroll across (0-255)
CAMERA_Y        = $0574         ; the rink's scroll down, signed (-8 to 8)
STATE           = $08           ; 2 and up: the rink on screen
SIDE            = $D4           ; the goalies' draw: the camera's half ($FD bit 7)
GOAL_FLAG       = $0558         ; non-zero: the left goalie ($B6 + 4) not drawn ($AA3A)

.segment "CODE"
.org $2000

; The NMI's pad reading ($808A, in place of JSR $82F9), each frame the NMI runs, after its sprite
; DMA and before the frame's logic builds the next sprite page: the margin asked for (the
; host's, whole tiles), the objects' margin, the sprite page declared (its high bytes cleared,
; kept per page), the CPU time, then the game's call.
wide_nmi:
    LDA      WIDE_HOST
    CMP      #MAX_MARGIN
    BCC      :+
    LDA      #MAX_MARGIN
:   AND      #$F8
    STA      WIDE_REQ
    LDY      #$00                   ; OM: the margin with margin_enemies, else 0
    LDA      WIDE_OPTIONS
    AND      #OPT_ENEMIES
    BEQ      :+
    LDY      WIDE_REQ
:   STY      WV_OM
    LDA      #$20
    STA      WIDE_LAYOUT
    LDA      #$02                   ; the game's sprite page ($4014 = 2)
    STA      WIDE_PAGE
    LDA      #$00
    STA      WV_SKATER
    STA      WV_SPRHI
    LDA      WIDE_OPTIONS           ; without no_slowdown (its component writes 255), the lines
    AND      #OPT_NO_SLOWDOWN       ; that pay for the hack's work: HACK_LINES with the
    BNE      :++                    ; objects' margin, HACK_LINES_0 without (Zaxnes ends them
    LDA      #HACK_LINES_0          ; at the game's wait, $8050)
    LDY      WV_OM
    BEQ      :+
    LDA      #HACK_LINES
:   STA      WIDE_OVERCLOCK
:   JMP      READ_PADS

; A sprite's place: A the high byte of its x less the camera, $DF the low byte. C set: drawn,
; its high byte in WV_SPRHI (0 on the screen, 1 or $FF in a margin of OM); C clear: past the
; wide view, not drawn. A only.
place:
    CMP      #$00
    BEQ      @screen
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @hide
    LDA      $DF                    ; left: x - 256 + OM >= 0
    CLC
    ADC      WV_OM
    BCC      @hide
    LDA      #$FF
    BNE      @shown
@right:
    LDA      $DF                    ; right: x - 256 < OM
    CMP      WV_OM
    BCS      @hide
    LDA      #$01
    BNE      @shown
@screen:
    LDA      #$00
@shown:
    STA      WV_SPRHI
    SEC
    RTS
@hide:
    CLC
    RTS

; The hooked sprite writes (in place of JSR $8AD8): sprite $DB's high byte, then the game's
; write. X kept.
wide_put:
    STX      WV_X
    LDA      $DB
    ASL      A
    ASL      A
    TAX
    LDA      WV_SPRHI
    STA      WIDE_SPRHI,X
    LDX      WV_X
    JMP      OAM_PUT

; --- The skaters -----------------------------------------------------------------------------

; The skater's on-screen test ($C06D, in place of LDA $64,X / SEC / SBC $FD / STA $0B /
; LDA $6C,X / SBC #$00, the game's BNE $C094 kept after the call): its x less the camera, low in
; $0B, high in WV_SXH. Z set: drawn. The game draws it only with a high byte of 0; with OM, one
; in a margin too (the rink is within [-255, 511] of the camera: high bytes $FF, 0 and 1), each
; of its sprites then tested in wide_skater_x.
wide_skater_vis:
    LDA      $64,X
    SEC
    SBC      CAMERA
    STA      $0B
    LDA      $6C,X
    SBC      #$00
    STA      WV_SXH
    BEQ      @yes
    LDA      WV_OM
    BEQ      @no
    LDA      WV_SXH
    CMP      #$FF
    BEQ      @yes
    CMP      #$01
    BEQ      @yes
@no:
    LDA      #$01
    RTS
@yes:
    LDA      #$00
    RTS

; The skater's sprites ($C091, in place of JSR $C0F5): the same, marked as a skater on the rink
; (the menus' line-ups draw theirs through $C0F5 too, from $ED40).
wide_skater_draw:
    LDA      #$01
    STA      WV_SKATER
    JSR      SKATER_SPRITES
    LDA      #$00
    STA      WV_SKATER
    RTS

; A skater's sprite x ($C156, in place of LDA ($D7),Y / CLC / ADC $0B / STA $DF and the game's
; test of a sprite wrapped past an edge, $C15D-$C170): C set, drawn; C clear, not. On the rink
; with OM: the skater's 16-bit x plus the sprite's signed offset, drawn on the screen or in a
; margin (wide_put writes its high byte). Otherwise the game's own test. X and Y kept.
wide_skater_x:
    LDA      WV_SKATER
    BEQ      @game
    LDA      WV_OM
    BEQ      @game
    LDA      ($D7),Y
    STA      WV_LO
    CLC
    ADC      $0B
    STA      $DF
    LDA      #$00                   ; the offset's sign, the carry kept
    BIT      WV_LO
    BPL      :+
    LDA      #$FF
:   ADC      WV_SXH
    JMP      place
@game:
    LDA      #$00
    STA      WV_SPRHI
    LDA      ($D7),Y
    CLC
    ADC      $0B
    STA      $DF
    LDA      $0B                    ; the game's: near the left edge, a sprite past it ($DF
    AND      #$C0                   ; from $80) is not drawn; near the right edge, one past it
    BNE      @high                  ; ($DF below $80)
    LDA      $DF
    BPL      @draw
    CLC
    RTS
@high:
    CMP      #$C0
    BNE      @draw
    LDA      $DF
    BPL      @skip
@draw:
    SEC
    RTS
@skip:
    CLC
    RTS

; --- The goalies -----------------------------------------------------------------------------

; The goalies' draw ($AA3A, in place of LDA $0558 / BEQ / LDA $D4 / BEQ / JSR $AD21, then the
; RTS at $AA46): the game updates and draws only the goalie of the camera's half (X: 4 left with
; $D4 0, 0 right with $D4 1; the left one hidden while $0558 is set); the other goalie runs the
; game's own routine of the far half ($AAE8: back to its crease, following the puck's height)
; and is not drawn. With OM, it is drawn too (its four sprites alone, $AD7B), in the margin it
; is in.
wide_goalies:
    LDA      SIDE
    STA      WV_D4
    STX      WV_GX
    STX      WV_GX2
    LDA      GOAL_FLAG
    BEQ      :+
    LDA      SIDE
    BEQ      @far
:   JSR      GOALIE_DRAW
    STX      WV_GX2
@far:
    LDA      WV_OM
    BEQ      @done
    LDA      WV_D4
    EOR      #$01
    STA      SIDE
    BNE      :+                     ; the far goalie is the left one: hidden as the game's
    LDA      GOAL_FLAG
    BNE      @done
:   LDA      WV_GX
    EOR      #$04
    TAX
    JSR      GOALIE_SPRITES
@done:
    LDA      WV_D4
    STA      SIDE
    LDX      WV_GX2
    RTS

; A goalie's sprite x ($AD9F, in place of SEC / SBC $FD / STA $DF / ROL / EOR $D4 / ROR and the
; game's BCC $ADC6 kept after the call): A is its x in its half ($D4: 0 left, 1 right). C set,
; drawn. The game draws it when $D4:A less the camera has a high byte of 0; with OM, also in a
; margin. X and Y kept.
wide_goalie_x:
    SEC
    SBC      CAMERA
    STA      $DF
    LDA      SIDE
    SBC      #$00
    STA      WV_HI
    LDA      WV_OM
    BNE      @wide
    LDA      WV_HI
    BNE      @skip
    STA      WV_SPRHI
    SEC
    RTS
@skip:
    CLC
    RTS
@wide:
    LDA      WV_HI
    JMP      place

; --- The puck --------------------------------------------------------------------------------

; The puck's sprite x ($CCBE, in place of LDA $21 / SEC / SBC $FD / SEC / SBC #$04 / STA $DF):
; the game draws the puck at that x whatever its high byte (the camera follows it). With OM, its
; 16-bit x less the camera: in a margin, drawn there.
wide_puck_x:
    LDA      $21
    SEC
    SBC      CAMERA
    STA      WV_LO
    LDA      $22
    SBC      #$00
    STA      WV_HI
    LDA      WV_LO
    SEC
    SBC      #$04
    STA      $DF
    LDA      WV_HI
    SBC      #$00
    STA      WV_HI
    LDA      #$00
    STA      WV_SPRHI
    LDA      WV_OM
    BEQ      @done
    LDA      WV_HI
    JSR      place
    BCS      @done
    LDA      #$00                   ; past the wide view: the game's
    STA      WV_SPRHI
@done:
    RTS

; --- The flags -------------------------------------------------------------------------------

; The teams' flags on the rink's board, sprites of two columns each (team 0's at $A0 and $A8,
; $CE0F; team 1's at $150 and $158, $CE2E; the country chosen, $03 or $04, picks the tiles; in
; place of LDA $03 or $04 / ASL / ASL / ASL / TAX): the game draws a column only on the screen;
; with OM, in the margins too. Without OM, the game's own code on.
wide_flag0:
    LDA      $03
    ASL      A
    ASL      A
    ASL      A
    TAX
    LDA      WV_OM
    BNE      :+
    JMP      FLAG_0
:   LDY      #$00
    LDA      #$A0
    JSR      flag_column
    TXA
    ORA      #$04
    TAX
    LDY      #$00
    LDA      #$A8
    JMP      flag_last

wide_flag1:
    LDA      $04
    ASL      A
    ASL      A
    ASL      A
    TAX
    LDA      WV_OM
    BNE      :+
    JMP      FLAG_1
:   LDY      #$01
    LDA      #$50
    JSR      flag_column
    TXA
    ORA      #$04
    TAX
    LDY      #$01
    LDA      #$58
flag_last:
    JSR      flag_column
    LDA      #$00
    STA      WV_SPRHI
    RTS

; A column of a flag at the world's Y:A.
flag_column:
    SEC
    SBC      CAMERA
    STA      $DF
    TYA
    SBC      #$00
    JSR      place
    BCC      :+
    LDA      $DF
    JMP      FLAG_PUT
:   RTS

; --- The aids --------------------------------------------------------------------------------

; No slowdown (the component no_slowdown): the NMI's first call after its sprite DMA ($807C, in
; place of JSR $8194): nearly a frame more of CPU time (overclock 255), then the game's call.
wide_clock:
    LDA      #$FF
    STA      WIDE_OVERCLOCK
    JMP      NMI_PALETTE

; Smooth scrolling (the component smooth_scroll): the NMI's last call ($8108, in place of
; JSR $F900), the frame's logic done: the rink's scroll the next frame shows, across ($FD) and
; down ($0574, signed -8 to 8, reported plus 8), with the rink on screen ($08 from 2; nothing on
; the title and the menus).
wide_smooth:
    LDA      STATE
    CMP      #$02
    BCC      @done
    LDA      CAMERA
    STA      REPORT + 1
    LDA      #$00
    STA      REPORT + 2
    STA      REPORT + 5
    LDA      CAMERA_Y
    CLC
    ADC      #$08
    STA      REPORT + 4
    LDA      #$05                   ; x and y
    STA      REPORT
@done:
    JMP      NMI_LAST

; Invincible (the component invincible): the head of the two knock-downs ($B21A falls, $B221
; staggers; in place of their JSR $B233, the puck lost): for a skater of a team a pad plays (in
; a one-player game the team $06, both in a two-player one, none in the attract game), nothing
; happens: no fall, no stagger, the puck kept. Checks, the goalies' bumps and hard shots knock
; down through them. Fights and penalties are the game's.
wide_tough:
    LDA      $00                    ; the attract game: the game's
    BMI      @game
    LSR      A                      ; bit 0 clear: two players, both teams
    BCC      @skip
    LDA      #$00                   ; the skater's team: 0 for 1-4, 1 for 5-8 ($A9E1)
    CPX      #$05
    ROL      A
    CMP      $06
    BNE      @game
@skip:
    PLA                             ; the knock-down's return dropped: back to its caller
    PLA
    RTS
@game:
    JMP      $B233

; Level select (the component level_select): the period clock's head ($CEB1, in place of
; LDA $0412, the game's BNE kept after the call). Select on pad 1 ($0F bit 5; the game uses
; Select nowhere in play) puts the clock at 0:00, so the game's own end of the period follows
; ($CF1A): the next period, or the match's end after the last. The pad as held is $0F while the
; debounce $14 is clear (in play: cleared at $8C2F, $8F4D, $A353) and $11 while it is set (then
; $0F holds the new presses, $8319), so Select is read as held and taken on its rising edge only
; (last call's Select kept in WV_SELECT): a held Select ends one period.
wide_level:
    LDA      $14
    BEQ      :+
    LDA      $11
    JMP      :++
:   LDA      $0F
:   AND      #$20
    STA      WV_LO
    EOR      WV_SELECT              ; set only where it changed
    AND      WV_LO                  ; changed and now held: pressed this time
    PHA
    LDA      WV_LO
    STA      WV_SELECT
    PLA
    BEQ      :+
    LDA      #$00
    STA      $0436
    STA      $0437
    STA      $0438
:   LDA      $0412
    RTS

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the Ice Hockey (USA) widescreen hack pack.

Usage: python -I tools/build.py <Ice Hockey (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, NROM (32 KiB of PRG: two 16 KiB halves,
$8000 and $C000), CHR-ROM. Each hook carries the game's bytes it replaces, checked by Zaxnes
before it applies them, with checks of the game's code the hack relies on. src/wide.s is
assembled (ca65 + ld65, run through WSL when not on the PATH) for $2000: the zone fantome, which
Zaxnes shows to instruction fetches from power-on, the extension unlocked, its registers and RAM
at $3000-$3FFF. Nothing goes in the game's free space and the ROM keeps its size. The margins
are the decoder's (Zaxnes, wide_decode/icehockey.rs), the rink from the nametables.
"""

NAME = 'Ice Hockey (USA) widescreen'
SOURCE_CRC = 0xAE64CA77         # Ice Hockey (USA), data without the header
BUILDS = {
    0xAE64CA77: (NAME, 'ntsc'),
}
REGION = 'ntsc'
MAPPERS = (0,)
PRG_BANKS = 2                   # of 16 KiB

# The widescreen's patches: (place, the game's bytes, the new bytes); a place is a CPU address of
# $C000-$FFFF, or (half, address) for $8000-$BFFF (half 0). The NMI's pad reading (JSR $82F9):
# the frame's settings (no_slowdown's bit read by the code).
HOOKS = [
    ((0, 0x808A), '20 f9 82', lambda s: jsr(s['wide_nmi'])),
    # The players and the puck in the margins (margin_enemies, its bit read by wide_nmi: the
    # objects' margin, 0 when off; then every hooked test is the game's own). The skaters: the
    # on-screen test (its BNE $C094 kept, then on to $C07A), their sprites marked as on the rink,
    # each sprite's x and the game's wrap test (BCC $C17E, else on to $C171), the sprite write.
    (0xC06D, 'b5 64 38 e5 fd 85 0b b5 6c e9 00 d0 1a',
     lambda s: jsr(s['wide_skater_vis']) + branch(0xD0, 0xC070, 0xC094) + jmp(0xC07A)),
    (0xC091, '20 f5 c0', lambda s: jsr(s['wide_skater_draw'])),
    (0xC156, 'b1 d7 18 65 0b 85 df a5 0b 29 c0 d0 06 a5 df 10 0a 30 15 c9 c0 d0 04 a5 df 10 0d',
     lambda s: jsr(s['wide_skater_x']) + branch(0x90, 0xC159, 0xC17E) + jmp(0xC171)),
    (0xC17B, '20 d8 8a', lambda s: jsr(s['wide_put'])),
    # The goalies (bank 0): the draw of the camera's half's goalie, and the other one's; each
    # sprite's x (BCC $ADC6, else on to $ADAA), the sprite write.
    ((0, 0xAA3A), 'ad 58 05 f0 04 a5 d4 f0 03 20 21 ad', lambda s: jmp(s['wide_goalies'])),
    ((0, 0xAD9F), '38 e5 fd 85 df 2a 45 d4 6a 90 1c',
     lambda s: jsr(s['wide_goalie_x']) + branch(0x90, 0xADA2, 0xADC6) + jmp(0xADAA)),
    ((0, 0xADC3), '20 d8 8a', lambda s: jsr(s['wide_put'])),
    # The puck: its x (on to $CCC8), its two sprite writes.
    (0xCCBE, 'a5 21 38 e5 fd 38 e9 04 85 df', lambda s: jsr(s['wide_puck_x']) + jmp(0xCCC8)),
    (0xCCE9, '20 d8 8a', lambda s: jsr(s['wide_put'])),
    (0xCD1E, '20 d8 8a', lambda s: jsr(s['wide_put'])),
    # The teams' flags on the rink's board (sprites): the two teams' columns, their sprite writes.
    (0xCE0F, 'a5 03 0a 0a 0a aa', lambda s: jmp(s['wide_flag0'])),
    (0xCE2E, 'a5 04 0a 0a 0a aa', lambda s: jmp(s['wide_flag1'])),
    (0xCE93, '20 d8 8a', lambda s: jsr(s['wide_put'])),
    (0xCEA9, '20 d8 8a', lambda s: jsr(s['wide_put'])),
]
# The game's code the hack relies on: (place, length): the NMI's calls around the hooks, the pad
# reading, the main loop's wait, the sprite write, the skater's and the goalie's draws past the
# hooks, the goalie's sprites, the flags' routines past their heads.
CHECKS = [((0, 0x8082), 0x08), ((0, 0x808D), 0x04), ((0, 0x82F9), 0x04), ((0, 0x8050), 0x09),
          ((0, 0x810B), 0x06), ((1, 0xF900), 0x03), ((0, 0x8AD8), 0x20), (0xC07A, 0x17),
          (0xC0F5, 0x0C), (0xC171, 0x0A), ((0, 0xAD21), 0x04), ((0, 0xAD7B), 0x24),
          ((0, 0xADAA), 0x19), ((0, 0xAA46), 0x01), (0xCCC8, 0x04), (0xCE15, 0x19),
          (0xCE34, 0x1D), (0xCE81, 0x12)]
# The aids: (component, label, label_fr, hooks).
AIDS = [
    # No slowdown: the NMI's first call after its sprite DMA (JSR $8194): the overclock first.
    ('no_slowdown', 'No slowdown', 'Sans ralentissements', [
        ((0, 0x807C), '20 94 81', lambda s: jsr(s['wide_clock'])),
    ]),
    # Smooth scrolling: the NMI's last call (JSR $F900), its logic done.
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'D\u00e9filement liss\u00e9 (RAM du jeu)', [
        ((0, 0x8108), '20 00 f9', lambda s: jsr(s['wide_smooth'])),
    ]),
    # Invincible: the two knock-downs' heads (JSR $B233), nothing done for a skater of a team a
    # pad plays.
    ('invincible', 'Invincible (your skaters never knocked down)',
     'Invincible (vos joueurs jamais renvers\u00e9s)', [
        ((0, 0xB21A), '20 33 b2', lambda s: jsr(s['wide_tough'])),
        ((0, 0xB221), '20 33 b2', lambda s: jsr(s['wide_tough'])),
    ]),
    # Level select: the period clock's head (LDA $0412): Select ends the period.
    ('level_select', 'Level select (Select in play ends the period)',
     'Choix du niveau (Select en jeu finit la p\u00e9riode)', [
        (0xCEB1, 'ad 12 04', lambda s: jsr(s['wide_level'])),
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
    assert crc in BUILDS, 'not a known build of Ice Hockey'
    NAME, REGION = BUILDS[crc]
    if len(sys.argv) > 3 and sys.argv[2] == '--pack':
        pack(data, sys.argv[3])
        return
    sys.exit('usage: build.py <rom> --pack <out.zxpk>')


if __name__ == '__main__':
    main()
```
