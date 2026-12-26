# The Goonies (Japan): the widescreen hack

This document describes completely the modification of *The Goonies (Japan)* that Zaxnes ships as
a built-in hack pack. The appendices hold the new code and the build script, which writes every
hook after checking the bytes it replaces.

Studied from the owner's byte-identical disassembly (`goonieswide/disasm`, its `HANDOFF.md` and
`ram.inc`).

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Goonies (Japan)*, mapper 87, 32 KiB PRG, 16 KiB CHR-ROM, vertical mirroring |
| Source data (iNES header excluded) | CRC-32 `E6DF6616` |
| Pack | `goonies-widescreen.zxpk` (format 2, NTSC, mapper 87) |
| Changes | new code in the zone fantôme (`$2000`, widescreen MMC5: the extension's registers and RAM at `$3000`-`$3FFF`), hooks in both 16 KiB banks; nothing in the game's free space, the ROM keeps its size |

## 2. The game

- The game runs in the NMI (`$808F`): the status bar, a sprite 0 split, the playfield's scroll
  (`$8400`: `$18`, the nametable `$80` bit 0, `$80E6`), the sound (`$80F8`), then the game logic
  (`$8104`, `$8158`, skipped on a lag frame); the main loop (`$8076`) waits for it, going through
  its tasks (`$0D`).
- The camera is `$80:$18`: the screen `$80` and the scroll in it. A zone is a run of whole screens:
  the scroll stops at its first screen (`$CC19`, the list `$D79E`) and at its last (`$CE43`, the
  list `$D783`). On entering a zone the game draws the whole ring of two nametables; while it
  scrolls it draws the next block of four columns 88 to 120 pixels past the edge it scrolls toward
  (`$CBEB`, `$CC4E`, three frames a block, `$BD1F`). Some things are drawn into the background
  later, as they come in (doors, ladders, bombs), 20 to 50 pixels past the screen's edge.
- The life `$A0` (0-23, `$FF` dead) changes through `$9F` (`$BE36`): bit 7 a loss, else a gain.
- The objects (16 slots: type `$70,X`, x `$0470,X`, y `$0460,X`) are placed on the screen: `$0410,X`
  bit 0 says the object is on the other page, past the right edge for x below 128, before the left
  one from 128 (`$A5C2`-`$A60D`: a move or the scroll carries the page over). On the other page an
  object is removed once x is in `$40`-`$BF`, 64 pixels out (`$A5D7`-`$A5E4`, `$A2E7`); until then it
  runs as on the screen (the rats walk out and back).
- The draw runs in the NMI after the sprites' DMA (`$80D7`, `$8963`, skipped on a lag frame): each
  object through `$8995`, skipped on the other page (`$8997`) or near the edges (x below 8 or from
  `$F8`, `$0C`/`$F4` for the types `$54`-`$58`), its sprites into the OAM page from `$40` (`$8A06`-
  `$8A32`: x the object's plus the frame's signed offset); `$8A69` hides the rest.
- The level's list `$0700` (16 entries of 6 bytes, world x `$0701:$0700`) holds the doors, keys and
  items the player opens or takes; the game keeps an entry placed (`$0704`, x on the screen) 60
  pixels past each edge (`$BAF4`). Its objects come out of doors the player opens (`$B429`-`$B5DE`)
  or are the room's: there are no generators at the screen's edges.

## 3. The hack

| Place | The game's | The hack's |
|---|---|---|
| `$80F8` (`JSR $F201`) | the NMI's sound | `wide_nmi`: the frame's settings (margin up to 88, the extents, the objects' band and CPU time), then the sound |
| `$8997` (`LDA $0410,X`; its `BNE` kept) | the draw's page test | `wide_vis`: off, the game's test; on, an object of the screen, or of the other page within the margin the zone shows and a sprite's 16 pixels, goes to the draw's place past the edge clip (`$89BF`), its page kept |
| `$8A2F` (`CLC`; `ADC $31`; `STA $0200,X`) | a sprite's x | `wide_sx`: the x, and its high byte at `$3100` + 4n: the object's page (0, 1 right, `$FF` left) plus the add's carry less the offset's sign; out of the margin the zone shows the sprite is hidden (y `$F4`). Off, the high byte 0 |
| `$A5DC` (`CMP #$40`, `CMP #$C0`) | the removal band on the other page | `wide_far` (the `BCC` to the kept end follows): on, the band [M + 32, 224 − M), so an object in a margin stays as far past the wide view's edge as the game keeps it past the screen's |

The margins are the ring's, 88 pixels a side (the block drawn ahead), limited to the zone in play
(`$00` = 5): the left extent is the scroll `$18` when the camera is in the zone's first screen
(else the whole margin), the right one 256 − `$18` when the next screen is the zone's last, 0 in
the last one. Outside the game no margin is shown. The things drawn into the background as they
come in appear there 20 to 50 pixels past the original screen's edge, as the game draws them.

With `margin_enemies` (default on) the objects past the screen's edges are drawn in those
margins (the extents limit them, so nothing is drawn past the zone's walls) and kept until M + 32
pixels out (120 at M = 88). The game runs them there as it does off the screen; nothing else of
theirs changes. The draw is in the NMI (after the DMA, before the scroll's writes), so the option
gives it 16 more scanlines of CPU time (`OBJECT_LINES`): the game may lag a frame less than it
would. The list's window (60 pixels) is not moved: it places doors and items the player opens,
not edge generators; the falling things of `$C105` (four sprites from `$021C`, removed as they
leave the screen, `$C235`) stay on the original screen.

With M = 0, or `margin_enemies` off, the game plays the same: 3000 frames walking, jumping and
kicking, the RAM equal to the previous pack's at each of 60 frames but the main loop's task index
`$0D` (which task a frame's NMI interrupts: the hook's few cycles move it); the previous pack's
own run against the unpatched game diverges the same way from frame 2900 (the task index moves
the random numbers).

Level select (component `level_select`): the game goes from one stage to the next through its
doors and keys, the stage `$A3` following from the camera's screen (`$CA93`: the table `$D7CC`,
pairs of screens [first, end) for each stage, `$FE` between stages, `$FF` its end). The NMI's read
of the pads (`$8101`, in place of `JSR $837D`) is followed, in play (`$00` = 5), by a test of
Select pressed (`$05` bit 5, eaten): the camera is put on the next stage's first screen (`$80`,
`$81` = 0; past the last stage, the first) and the screen entered through the game's own entry
(`$CA43`, the way its doors take: the zone, the list, the stage worked out again). The player keeps
his place on the screen; the game's flags (keys, Goonies freed) are not changed.

## 4. Options

| Bit | Key | Label | Default | What it does |
|---|---|---|---|---|
| 0 | `margin_enemies` | Enemies in the margins / Ennemis dans les marges | on | the objects past the screen's edges drawn in the margins the zone shows, kept until M + 32 pixels out, 16 more scanlines for the draw (`$8997`, `$8A2F`, `$A5DC`) |
| 1 | `invincible` | Invincible / Invincible | off | the life's losses skipped, its gains kept (`$BE40`: `BMI` to the change's end) |
| 2 | `no_slowdown` | No slowdown / Sans ralentissements | on | 255 more scanlines of CPU time |
| 3 | `smooth_scroll` | Smooth scrolling (from game RAM) / Défilement lissé (RAM du jeu) | off | the scroll `$80` bit 0 : `$18` reported after the NMI's game logic (`$8104`, the logic run first); before it, it was one picture late |
| 4 | `level_select` | Level select (Select: next stage) / Sélecteur de niveau (Select : niveau suivant) | off | in play, Select enters the next stage's first screen (`$8101`, the game's entry `$CA43`) |

Not offered for this game, with the reason:

- `margin_freeze` and its tint: nothing is made ahead (the list's window is not moved); the objects in the margins are the game's own, running as they do off the screen.
- `<hero>_attacks_4_3`: the objects in the margins are those the game itself keeps off the screen and tests as it does there; the hack moves no attack and no hit test, so the attacks reach what they reach in the original.
- `margin_edge_spawns`: there are no generators at the screen's edges (section 2).
- `margin_reserve` and `margin_freeze_slotless`: the objects are made as in the original and kept 32 pixels longer at most (120 at M = 88); the doors and items of the list are placed as the game places them, and no send waits for a slot.

## 5. Checks (REVIEW.md)

- Options: each bit's code is named above. Checked in play: invincible kept the life full over
  3000 frames among the rats (without it the life fell to 5).
- Level select: from stage 1, Select four times: `$A3` 2, 3, 4, 5, the
  camera on screens `$0D`, `$19`, `$24`, `$33`, each stage drawn with the player on its ground.
- Objects: the hack moves no spawn test (the list's window is the game's), so every object the
  game makes is still made; only the removal band on the other page is widened, with the option.
  Checked in play at M = 88: the rats walking out of the first room's right edge drawn in the
  right margin (x 256-276), the one out of its left edge in the left margin (the extent 56 at the
  zone's stop), nothing drawn without the option.
- The margins checked against the screen: each margin column of 200 frames (walking right then
  left across the first zone) compared with what the screen showed there later; the blocks equal,
  the differences only the things drawn as they come in (above).

### A. `src/wide.s`

```asm
; The Goonies (Japan) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates, the extension's RAM, the game's own tables). Its
; registers and RAM are at $3000-$3FFF. Talks to the Zaxnes widescreen extension
; (rust/docs/WIDESCREEN-EXTENSION.md).
;
; A zone is a run of whole screens (the camera $80:$18, the screen $80 and the scroll $18); the
; game draws its columns into the ring of two nametables 32 pixels at a time, the block 88 to
; 120 pixels past the edge it scrolls toward ($CBEB, $CC4E), and the whole ring when it enters
; the zone. The margins are the ring's, 88 pixels a side, limited to the zone: its first screen
; is the last entry of $D79E not past the camera's (the game's left stop, $CC19), its last the
; first entry of $D783 not before it (the right stop, $CE43). With margin_enemies the objects
; past the screen's edges (the game keeps them up to 64 pixels out) are drawn in the margins the
; zone shows, and kept as far past the wide view's edges.

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: margin the host offers on each side
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_LEFT       = EXT + $004    ; W: background extents
WIDE_RIGHT      = EXT + $005
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
OPT_MARGIN_ENEMIES = $01        ; margin_enemies
OPT_NO_SLOWDOWN = $04           ; no_slowdown
WIDE_SPRHI      = EXT + $100    ; W: sprite n's x high byte at $3100 + 4n, taken at the next DMA
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

; The hack's RAM (the extension's, $3200 up), all of it worked out again at each NMI.
WV_M            = EXT + $200    ; the margin in use (0: none)
WV_L            = EXT + $201    ; the left margin the zone shows (the extent, at most M)
WV_R            = EXT + $202    ; the right one
WV_ON           = EXT + $203    ; the objects in the margins (margin_enemies and a margin)
WV_BASEH        = EXT + $204    ; the drawn object's page: 0, 1 (right) or $FF (left)
WV_T0           = EXT + $205    ; a sprite's offset
WV_FLO          = EXT + $206    ; the removal band on the other page: [FLO, FHI)
WV_FHI          = EXT + $207

.ifndef MAX_MARGIN
MAX_MARGIN      = 88            ; the block drawn ahead: 88 pixels past the edge at least
.endif
.ifndef OVERCLOCK_LINES
OVERCLOCK_LINES = 0
NO_SLOWDOWN_LINES = 255
.endif
.ifndef OBJECT_LINES
OBJECT_LINES    = 16            ; the time the margins' objects take in the NMI's draw
.endif

; The game's objects.
OBJ_TYPE        = $70           ; 0: none
OBJ_PAGE        = $0410         ; bit 0: on the other page (off the screen)
OBJ_X           = $0470         ; x on the screen (on its page)
DRAW_GO         = $89BF         ; the draw's part once the object is on screen (A = x)
DRAW_X          = $31           ; the drawn object's x

; The game.
STATE           = $00           ; 5: the game
SCREEN          = $80           ; the camera's screen
SCROLL          = $18           ; the camera's x in its screen
ZONE_FIRST      = $D79E         ; the zones' first screens, $FF ending the list
ZONE_LAST       = $D783         ; the zones' last screens, $FF ending the list
SOUND           = $F201
LOGIC           = $8158

.segment "CODE"
.org $2000

; The NMI's sound ($80F8, in place of JSR $F201): the settings of the frame.
wide_nmi:
    LDA      WIDE_HOST
    CMP      #MAX_MARGIN
    BCC      @margin
    LDA      #MAX_MARGIN
@margin:
    AND      #$F8
    STA      WIDE_REQ
    STA      WV_M
    LDA      #$00
    STA      WIDE_LEFT
    STA      WIDE_RIGHT
    STA      WV_L
    STA      WV_R
    LDA      STATE
    CMP      #$05
    BNE      @clock_set
    ; The zone's first screen: the last entry not past the camera's.
    LDX      #$FF
@first:
    INX
    LDA      ZONE_FIRST,X
    CMP      #$FF
    BEQ      @first_end
    CMP      SCREEN
    BCC      @first
    BEQ      @first
@first_end:
    DEX
    BMI      @left_free             ; none: no stop
    LDA      ZONE_FIRST,X
    CMP      SCREEN
    BNE      @left_free             ; a screen or more before: the whole margin
    LDA      SCROLL
    BCS      @left                  ; (carry set by the equal compare)
@left_free:
    LDA      #$FF
@left:
    STA      WIDE_LEFT
    CMP      WV_M
    BCC      @left_m
    LDA      WV_M
@left_m:
    STA      WV_L
    ; The zone's last screen: the first entry not before the camera's.
    LDX      #$FF
@last:
    INX
    LDA      ZONE_LAST,X
    CMP      #$FF
    BEQ      @right_free
    CMP      SCREEN
    BCC      @last
    BEQ      @right_none            ; the last screen: the right edge is the zone's
    SEC
    SBC      SCREEN
    CMP      #$01
    BNE      @right_free
    LDA      #$00                   ; the next screen is the last: 256 - scroll
    SEC
    SBC      SCROLL
    BNE      @right
@right_free:
    LDA      #$FF
    BNE      @right
@right_none:
    LDA      #$00
@right:
    STA      WIDE_RIGHT
    CMP      WV_M
    BCC      @right_m
    LDA      WV_M
@right_m:
    STA      WV_R
@clock_set:
    ; The objects in the margins: margin_enemies and a margin.
    LDA      #$00
    STA      WV_ON
    LDA      #$40                   ; the game's removal band and list window
    STA      WV_FLO
    LDA      #$C0
    STA      WV_FHI
    LDA      WV_M
    BEQ      @objects_set
    LDA      WIDE_OPTIONS
    AND      #OPT_MARGIN_ENEMIES
    BEQ      @objects_set
    STA      WV_ON
    LDA      WV_M                   ; kept up to M + 32 past the edges
    CLC
    ADC      #$20
    STA      WV_FLO
    LDA      #$E0
    SEC
    SBC      WV_M
    STA      WV_FHI
@objects_set:
    LDA      WIDE_OPTIONS
    AND      #OPT_NO_SLOWDOWN
    BEQ      @normal
    LDA      #NO_SLOWDOWN_LINES
    BNE      @clock
@normal:
    LDA      #OVERCLOCK_LINES
    LDX      WV_ON
    BEQ      @clock
    CLC
    ADC      #OBJECT_LINES
@clock:
    STA      WIDE_OVERCLOCK
    JMP      SOUND

; Smooth scrolling (the component smooth_scroll): the NMI's game logic ($8104, in place of
; JSR $8158), run first: then the scroll it set for the next picture ($80 bit 0 : $18, whole
; pixels) reported. (Reported before the logic it was one picture late.)
wide_smooth:
    JSR      LOGIC
    LDA      SCROLL
    STA      REPORT + 1
    LDA      SCREEN
    AND      #$01
    STA      REPORT + 2
    LDA      #$00
    STA      REPORT + 3
    LDA      #$03
    STA      REPORT
    RTS

; The objects in the margins (margin_enemies). An object off the screen is kept on the other page
; ($0410 bit 0, x its place on that page: past the right edge below 128, before the left one from
; 128) until it is 64 pixels out; the draw ($8995) skips it. Here it is drawn when its page's
; part shows in the margin the zone shows, each sprite given its x high byte.
;
; The draw's test of the page ($8997, in place of LDA $0410,X; the BNE back kept): off, the
; game's test. On, an object of the screen or the margins goes to the draw past the game's edge
; clip (the sprites are clipped to the margins one by one), its page kept for them.
wide_vis:
    LDA      WV_ON
    BNE      @wide
    STA      WV_BASEH               ; (0)
    LDA      OBJ_PAGE,X
    RTS
@wide:
    LDA      OBJ_TYPE,X
    BEQ      @skip
    LDA      OBJ_PAGE,X
    BEQ      @go                    ; the screen's page: 0
    LDA      OBJ_X,X
    BMI      @left
    LDA      WV_R                   ; past the right edge: within the margin and a sprite's 16
    CLC
    ADC      #$10
    CMP      OBJ_X,X
    BCC      @skip
    LDA      #$01
    BNE      @go
@left:
    CLC                             ; before the left edge: x + L + 16 past 255
    ADC      WV_L
    BCS      @left_in
    ADC      #$10
    BCC      @skip
@left_in:
    LDA      #$FF
@go:
    STA      WV_BASEH
    PLA                             ; on at the draw's place for an object on the screen
    PLA
    LDA      OBJ_X,X
    JMP      DRAW_GO
@skip:
    LDA      #$01                   ; (not zero: skipped)
    RTS

; A sprite's x ($8A2F, in place of CLC; ADC $31; STA $0200,X; A = the sprite's signed offset,
; X its x byte in the OAM page): the x and its high byte, the object's page plus the add's carry
; less the offset's sign; out of the margin the zone shows, the sprite is hidden.
wide_sx:
    STA      WV_T0
    CLC
    ADC      DRAW_X
    STA      $0200,X
    LDA      WV_ON
    BEQ      @hi                    ; off: 0
    LDA      WV_BASEH
    ADC      #$00
    BIT      WV_T0
    BPL      @sign
    SEC
    SBC      #$01
@sign:
    CMP      #$00
    BEQ      @hi
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @hide
    LDA      $0200,X                ; left: 256 - L at least
    CLC
    ADC      WV_L
    BCC      @hide
    LDA      #$FF
    BNE      @hi
@right:
    LDA      $0200,X                ; right: below R
    CMP      WV_R
    BCS      @hide
    LDA      #$01
    BNE      @hi
@hide:
    LDA      #$F4
    STA      $01FD,X
    LDA      #$00
@hi:
    STA      WIDE_SPRHI - 3,X
    RTS

; The removal on the other page ($A5DC, in place of the band [$40, $C0) of x; the game's BCC to
; the kept end follows): carry clear for kept. On: [M + 32, 224 - M), so an object in the
; margin stays as long as past the screen's edge in the game.
wide_far:
    CMP      WV_FLO
    BCC      @kept
    CMP      WV_FHI
    BCS      @kept_set
    RTS                             ; (carry set: removed)
@kept_set:
    CLC
@kept:
    RTS

; Level select (the component level_select): the NMI's read of the pads ($8101, in place of
; JSR $837D). In play ($00 = 5), Select pressed ($05 bit 5) puts the camera on the first screen
; of the next stage and enters it through the game's own entry of a screen ($CA43: its doors'
; way, the zone, the list, the stage $A3 worked out again from the screen). The stages are the
; game's table at $D7CC (pairs of screens [first, end) a stage, $FE between stages, $FF its end;
; stage n is the n-th run), read from the ROM; past the last stage, the first. The game's flags
; (keys, Goonies freed) are not changed.
WV_STAGE        = EXT + $2F0    ; the stage being looked for in the table
wide_level:
    JSR      $837D                  ; the game's read of the pads
    LDA      $00
    CMP      #$05
    BNE      @done
    LDA      $05
    AND      #$20
    BEQ      @done
    LDA      $05                    ; Select eaten
    AND      #$DF
    STA      $05
    LDA      $A3
    CLC
    ADC      #$01
    STA      WV_STAGE
@again:
    LDY      #$FF                   ; walk the table: X the stage of the pair at Y
    LDX      #$00
@next:
    INY
    LDA      $D7CC,Y
    CMP      #$FF
    BEQ      @wrap
    CMP      #$FE
    BNE      @pair
    INX
    JMP      @next
@pair:
    CPX      WV_STAGE
    BEQ      @found
    INY                             ; skip the pair's end
    JMP      @next
@wrap:
    LDA      #$01                   ; past the last stage: the first
    STA      WV_STAGE
    JMP      @again
@found:
    STA      $80                    ; the stage's first screen
    LDA      #$00
    STA      $81
    JSR      $CA43
@done:
    RTS

wide_end:
```

### B. `tools/build.py`

```python
"""Builds The Goonies (Japan) widescreen hack pack.

Usage: python -I tools/build.py <Goonies (Japan).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, mapper 87 (32 KiB of PRG, not
bank-switched), each hook a 16 KiB bank and a CPU address with the game's bytes it replaces,
checked by Zaxnes before it applies them, with checks of the game's code the hack relies on.
src/wide.s is assembled (ca65 + ld65, run through WSL when not on the PATH) for $2000: the zone
fantome, which Zaxnes shows to instruction fetches from power-on, the extension unlocked, its
registers and RAM at $3000-$3FFF. Nothing goes in the game's free space and the ROM keeps its size.
"""

NAME = 'The Goonies (Japan) widescreen'
SOURCE_CRC = 0xE6DF6616         # Goonies (Japan), data without the iNES header
MAPPERS = (87,)

# The widescreen's patches: (address, the game's bytes, the new bytes). The NMI's sound
# (JSR $F201): the frame's settings.
HOOKS = [
    (0x80F8, '20 01 f2', lambda s: jsr(s['wide_nmi'])),
    # The objects in the margins (margin_enemies, its bit read by the code): the draw's test of
    # the page (LDA $0410,X; the BNE back kept), a sprite's x (CLC; ADC $31; STA $0200,X), the
    # removal band on the other page (CMP #$40 / #$C0).
    (0x8997, 'bd 10 04', lambda s: jsr(s['wide_vis'])),
    (0x8A2F, '18 65 31 9d 00 02', lambda s: jsr(s['wide_sx'])),
    (0xA5DC, 'c9 40 90 f5 c9 c0 b0 f1',
     lambda s: jsr(s['wide_far']) + branch(0x90, 0xA5DF, 0xA5D5)),
]
# The game's code the hack's code relies on: (address, length): the sound and the game logic the
# hooks go on to, the zones' tables (first and last screens), the life's change's end, the draw
# past its clip, the kept end and the removal of the band.
CHECKS = [(0xF201, 0x06), (0x8158, 0x06), (0xD783, 0x36), (0xBE82, 0x05), (0x899A, 0x02),
          (0x89BF, 0x0A), (0xA5D5, 0x02), (0xA5E4, 0x05)]
# The aids: (component, label, label_fr, hooks).
AIDS = [
    # Invincible: the life's change ($BE36, $9F) skips a loss (bit 7) as when none is pending.
    ('invincible', 'Invincible', 'Invincible', [
        (0xBE40, '30 12', '30 40'),
    ]),
    # Smooth scrolling: the NMI's game logic (JSR $8158).
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'Défilement lissé (RAM du jeu)', [
        (0x8104, '20 58 81', lambda s: jsr(s['wide_smooth'])),
    ]),
    # Level select: the NMI's read of the pads (JSR $837D): in play, Select goes to the next
    # stage's first screen through the game's own entry of a screen ($CA43, as its doors do).
    ('level_select', 'Level select (Select: next stage)', 'S\u00e9lecteur de niveau (Select : niveau suivant)', [
        (0x8101, '20 7d 83', lambda s: jsr(s['wide_level'])),
    ]),
]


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
    result = hackpack.Pack(NAME, code[:used], region='ntsc', mappers=MAPPERS)

    def hook(group, address, original, new):
        original = bytes.fromhex(original)
        new = new_bytes(new, sym)
        new = new + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), hex(address)
        at = offset_of(address)
        assert data[at:at + len(original)] == original, f'${address:04X}: not the expected bytes'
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
    built = result.build(data, PRG_SIZE)
    open(out, 'wb').write(built)
    print(f'{out}: {len(built)} bytes ({used} of code, {len(core.hooks)} hooks), '
          f'pack CRC {zlib.crc32(built):08X}')


def main():
    image = open(sys.argv[1], 'rb').read()
    header = 16 if image[:4] == b'NES\x1a' else 0
    data = image[header:]
    assert zlib.crc32(data) == SOURCE_CRC, f'not {NAME[:-11]}'
    if len(sys.argv) > 3 and sys.argv[2] == '--pack':
        pack(data, sys.argv[3])
        return
    sys.exit('usage: build.py <rom> --pack <out.zxpk>')


if __name__ == '__main__':
    main()
```
