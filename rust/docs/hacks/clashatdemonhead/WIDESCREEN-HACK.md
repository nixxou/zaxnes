# Clash at Demonhead (USA): the widescreen hack

This document describes completely the modification of *Clash at Demonhead (USA)* that Zaxnes
ships as a built-in hack pack, and its build for the Japanese release *Dengeki - Big Bang!*. The
appendices hold the new code and the build script, which writes every hook after checking the
bytes it replaces.

Studied from the disassembly in `clashatdemonheadwide/disasm/zaxnes-local` (`SOURCE.txt`): a local
project of the USA build. Its `HANDOFF.md` gives the pad's bits wrong; the game's own bits are
A `$01`, B `$02`, Select `$04`, Start `$08`, Up `$10`, Down `$20`, Left `$40`, Right `$80` (`$26`
held, `$28` new presses), checked at run time. Every fact below was checked in the disassembly and
with the probes in `clashatdemonheadwide/probes` (`zz_new.rs`, with the accessors of
`tools/zaxnes-probe-accessors.patch`).

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Clash at Demonhead (USA)*, MMC1, 128 KiB PRG (8 banks of 16 KiB, bank 7 fixed at `$C000`), 128 KiB CHR-ROM, horizontal mirroring, NTSC |
| Source data (iNES header excluded) | CRC-32 `82AFA828` |
| Packs | `clashatdemonhead-widescreen.zxpk` (format 2, NTSC, MMC1); `clashatdemonhead-japan-widescreen.zxpk` for *Dengeki - Big Bang! (Japan)* (`23BF0507`, NTSC) |
| Other builds | *Dengeki - Big Bang! (Japan)*: banks 4 and 5 identical, the fixed bank's code the hack uses at the same places, bank 6's play loop 330 bytes on, the route map (bank 2) and the new game (bank 3) moved; built with `-D JAPAN` and `JAPAN_PLACES` (`tools/build.py`), the decoder the USA's (same map, same tables, same RAM). Not done: *Dengeki - Big Bang! (Japan) (Beta)* (`0C462638`), a prototype whose eight banks all differ (3758 to 15726 bytes each); the fan hacks and translation of the Hackset (map edit, SRAM saving, Spanish), other CRCs that no pack accepts |
| Changes | new code in the zone fantome (`$2000`; the extension's registers and RAM at `$3000`-`$3FFF`), hooks in the fixed bank and in banks 1 to 6; nothing in the game's free space, the ROM keeps its size |

## 2. The game

- **The frame.** The NMI (`$FF00`) only copies the sprites (`$FF06`-`$FF0E`) and counts the frame
  (`$20`, the clock `$21`-`$23`); it is enabled only inside the wait `$FF1F` (its loop `$FF28`-
  `$FF2B`, `CMP $20 / BEQ`). The play loop (bank 6 `$B69F`-`$B9D1`) does the frame's video work
  right after that wait (it ends near line 257), then the logic, the objects (bank 5, through
  `$CB1F`), then waits for sprite 0 under the status bar (`$B9B5`, `JSR $9323`, the split near
  line 206; the game reaches the wait at line 81 on average, 186 at most over 1500 frames of
  play), does about 26 lines more after it (`$9350`, the terrain probes' addresses, the player's
  sprites) and waits again (frame end at line 232 to 234). A frame that ran into the vblank
  corrupts the terrain probes' VRAM reads (`$BA0F`): the player reads a door tile, `$0343` = 1,
  and the route map comes up. The hack never lets the frame end later than the original's.
- **The camera.** `$29` the scroll's x, `$2A` its y, `$033D` the screen, `$033E` the area's last
  screen; `$39` bit 7 an area up and down (one screen wide). The objects' frame is
  `$033D` x 256 + `$29`; the map's data, `($033D - 1)` x 256 + `$29`.
- **The map.** `($3A)` + screen gives the screen's id (bank 1); bank 1 `$95DF` + 4 id its upper
  and lower strips (bytes 0-1 columns 0-7, 2-3 columns 8-15); `($40)` + 8 strip + (column & 7) a
  block (bank 1); `($4A)` + 8 block (bank 0) its 8 metatiles; the upper strip's rows 1-7 are the
  tile rows 0-13, the lower's 0-7 the rows 14-29; `($42)` + 4 (m & `$3F`) the metatile's four
  tiles (bank 1), m >> 6 its palette. Bank 1 `$8FB2`-`$8FEC` patches nine rooms after events
  (`$057A` bits, `$0591`). The left 8 pixels are hidden by PPUMASK; 13 masking sprites (0-12, x
  248, tile `$FE`, `$C2FC`) hide the right column.
- **The objects** are 10 dense slots of `$12` bytes at `$0350` (+0 status: b7 shown, b0-6 the
  kind; +1 screen y; +2 screen x; +3 world y; +4 world x low; +5 the screen; +6 flags: b7 facing,
  b6 out of the band, b0-3 the frame; +`$10`/`$11` the picture's cache), `$034D` their count,
  removal `$EE96` (the last moved into the removed one). The bands (`$E8EC`): `$044E` the camera's
  16-pixel column, `$044D` 4 columns to the left, `$044F` 16 to the right, `$0450` 20 to the right
  (at most the area's end). `$F6F9` puts each object against them: a hidden object (b7 clear) is
  not moved by its handler, not hit, not drawn; past the far bands it is removed (`$F79A`).
  The objects' AI runs 3 per frame (`$E8`, `$E9`). The sprites are built in bank 0 (`$B000`, 63
  down to 24; the kinds' pictures `$B14E`, `$B20E`).
- **The spawns** come from the area's list (`$E0`, entries of 3 bytes: 16-pixel column, y, kind;
  cursor `$E3`), read by bank 4 (`$8262`: the right edge's column `$82B1`, cam16 + 16; the left
  edge's `$82E2`, cam16), made by `$81C1` (per-kind limits: fewer than 3 objects of kinds 1-3,
  `$8449`; fewer than 4, `$843F`; the entries last made `$045B`/`$045C`). No code makes an enemy
  at the screen's edge from nothing: no generators. Emitters (kind `$47`) make their shots (kind
  `$30`) at their own place.
- **The player's shots**: 4 sprites from `$04F6`, moved by bank 6 `$8974`, removed at x >= `$F8`
  (`$897E`); they hit only shown objects (`$F5D7`, `$FCB0`, `BMI`).
- **The damage**: the energy `$9F`; `$C4F9` takes it (unless `$B4`), called from bank 2 `$A585`
  and bank 6 `$846D`, `$956A`, `$960F`, `$ACAF`, `$AD2D`, `$AD62`, `$AD89`; bank 5 `$907F` empties
  it at once (pits).
- **Routes.** 42 routes (`$0342` 0-`$29`, table bank 1 `$9160`). The route map (bank 2, `$8010`
  with mode `$05B3`): mode 0 at a new game (`$9927`, waits for Start, shows "current route"),
  mode 1 at a route's end (`$9936`: B cycles the connected roads `($DC)`, A confirms; the number
  `$05B8` in BCD, drawn by `$99C0` as two sprites; `$99AE` sets `$0342`). A new game enters route
  `$10` = 0 (bank 3 `$AE52`, then `JSR $CA04`). The far calls: `$E5B5` bank 0, `$E5C9` bank 4,
  `$E1BA` bank 1 (pushed `$E600`, popped `$E614`, which clobbers X; MMC1 writes `$E544`).

## 3. The hack

- **The widescreen** (component `widescreen`, group `core`): the reset vector (`$FFFC`) goes to
  `wide_boot`, which asks for the margin (`WIDE_REQ` 248) and goes on to the game's reset at
  `$C100` in 14 cycles, the reset's PPU waits polling on the same cycles (checked by parity). The
  margins' background is the decoder's (`wide_decode/clashatdemonhead.rs`): the map above, for
  the areas across (`$39` b7 clear), rows 0-29 of nametable 0, the event patches applied, a
  self-check of 28 of 31 columns (tile and palette) against the nametable before any margin is
  shown; the masked column is decoded (`decodes_masked_column`) and the 13 masking sprites are
  given to the host (`masking_sprites`, while sprite 0 is tile `$FE` at x `$F8`). The areas up
  and down are one screen wide: their margins stay empty.
- **Enemies in the margins** (component `margin_enemies`, bit 0): the NMI (`$FF06`, `wide_nmi`)
  reads the host's margin, works out the objects' margin OM (the margin in whole 16-pixel
  columns, at most 240) and shows the second sprite page (`$3300`, its high bytes and grey flags
  at `$3400`) once the hack has built it, cleared on its first use (`WV_EXINIT`) and hidden after 6
  NMIs without a build (`WV_STALE`: talks, maps, the game building no sprites). Margin 0 or the
  option off: the original. What the margins show:
  - the game's own hidden objects (b7 clear) whose world place is in a margin, drawn on the
    second page from their kind's picture (bank 0's tables, the facing and frame of their flags),
    only their sprites wholly in a margin;
  - the list's entries whose column is in a margin, ahead of the game (`margin_spawns`, a
    sliding window over the list: `WV_KLO`, `WV_NENT`; the entries already made are skipped
    through `WV_ALIVE`, and those met once at `WV_DONE`, cleared out of the band);
  - the pictures of objects the game removed past its far band (`wide_gone`, `$F79A`, records
    of 6 bytes), while they stay in the margin.
  The work is split around the sprite-0 wait: the list's scan before it (`wide_before_split`,
  `$B9B5`: a few lines, where the original waits from line 81 on average), the drawing after
  it (`wide_after_split`, `$B9B8`, after the game's `$9350`, X and Y kept). The bands
  (`wide_bands`, `$E91B`) are the game's unless `margin_freeze` or `margin_freeze_slotless` is
  off, when the far bands move out by OM (the objects then live on in the margins).
- **Asleep in the margins** (`margin_freeze`, bit 5, on): an entry in a margin is a picture (or,
  with `margin_freeze_slotless` off, an object made ahead whose handler is skipped:
  `wide_handler`, bank 5 `$8083`, until its column is within `$044E`-`$044F`), woken when the
  game makes it at its own column: `wide_game_spawn` (bank 4 `$82D3`, `$8301`, `JSR $81C1`) lets
  the game make it there, as in the original. Off: the entries of the margins are made at once
  (object slots permitting) and act as the game acts on its objects off the screen.
- **Grey** (`margin_freeze_tint`, bit 6, on): the asleep pictures and objects drawn grey (the
  second page's flag bit 0).
- **No slot taken** (`margin_freeze_slotless`, bit 10, on): the entries of the margins are
  pictures only, the objects the game's own. With it on (and `margin_freeze` on), the game's RAM
  stays the original's: checked over 900 frames of play at margin 128 (only the stack's
  `$01F0`-`$01FB` differ, the hack's calls), and the births (kind, column, y, frame) identical
  over 1500 frames.
- **The next enemies on time** (`margin_reserve`, bit 9, on): before the game makes an entry at
  its column, the objects only the margins keep leave (`evict`: those made ahead and asleep, and
  hidden objects past the original's far band, through `$EE96`), so the game's per-kind limits
  (`$8449`, `$843F`) see the original's objects. Without it, an entry made ahead can make the game
  refuse its own (a kind 3 at column `$44` was lost before this option).
- **Attacks limited to 4:3**: the game's own rule. The player's shots are removed at x >= `$F8`
  (`$897E`, 8-bit screen x) and hit only shown objects (`$F5D7`, `$FCB0`); the margins' enemies
  are hidden objects or pictures. No option: there is nothing to limit. Letting shots reach the
  margins would take 16-bit shots and hits on hidden objects in the game's code.
- **Edge spawns**: not applicable, the game has no generators (2).
- **The margins' objects awake** (with `margin_freeze` off): they act as the game's hidden
  objects act (they stand still, are not hit and do not hit); the handlers read the 8-bit screen
  x `$0352` at about 52 places, so making them move and fight in a margin would mean 16-bit x in
  all of them: not done.

## 4. Options and aids

| Key | Bit | Default | What it does |
|---|---|---|---|
| `margin_enemies` | 0 | on | the objects and the list's entries of the margins drawn there |
| `invincible` | 1 | off | no energy lost, the pits too |
| `no_slowdown` | 2 | on | overclock 255 each frame: no lag frame |
| `smooth_scroll` | 3 | off | the camera reported to Zaxnes for the smooth scrolling |
| `level_select` | 4 | off | the route chosen on the route map |
| `margin_freeze` | 5 | on | the margins' entries asleep until the game makes them at its column |
| `margin_freeze_tint` | 6 | on | the asleep ones in grey |
| `margin_reserve` | 9 | on | the margins' objects leave when the game makes its own |
| `margin_freeze_slotless` | 10 | on | the asleep ones are pictures: no object slot |

- **CPU time.** The hack's passes cost CPU time. Without `no_slowdown`, `wide_after_split`
  asks for an overclock of `margin_lines` (12 + 7 per picture and object scanned + 56 for the gone
  records; 0 at margin 0 and in the areas up and down): Zaxnes ends the overclock at the game's
  wait `$FF28` (`idle_loop`), so the lines not used cost nothing, and the frame ends where the
  original's does. Measured, NMIs taken (the game's clock `$23` x 60 + `$22`, no state loaded,
  power-on, the menus, then play with right, A and B; 2400 frames): original 2212, the pack 2212
  at margin 128 for options `661` (the defaults without `no_slowdown`), `1`, `21`, `61`, `221`,
  `421`, `441`, and at margin 0. In a busy scene (a state in play, 1500 frames of right, A and B):
  2592 against 2592. With `no_slowdown` 2214 (two lag frames of the original gone).
- **No slowdown** (component `no_slowdown`): the NMI's OAM address write (`$FF09`, `LDA #$00 /
  STA $2003`) becomes `JSR wide_clock`: overclock 255 first. The game itself rarely lags.
- **Smooth scrolling** (component `smooth_scroll`): the play loop's end (bank 6 `$B9D1`, `JMP
  $B69F`) reports the next picture's camera: across, x = (`$033D` - 1) x 256 + `$29`, y `$2A`,
  the playfield's bottom line 208; up and down, y = `$033D` x 240 + `$2A`. Checked over 900 frames
  of play: the camera reported equals the PPU's scroll modulo 256 on all 595 moving frames
  (the nametable bit differs by one screen on 256 of them: horizontal mirroring, the same
  picture).
- **Invincible** (component `invincible`, bytes only): `$C4F9`'s `LDA $B4 / BNE` becomes `LDA #1 /
  BNE`, the game's own no-damage path, for every hit and hurting place (its 8 callers); the pit's
  `STA $9F` (bank 5 `$907F`) becomes two NOPs. Checked: 6000 frames from power-on with fighting
  inputs, the energy stays `$10` (it reaches 0 and the game ends without the option); in the
  Japanese build, 3000 frames, `$10` against 0.
- **Level select** (component `level_select`): on the route map, at a new game (mode 0, `$9927`)
  and at each route's end (mode 1, `$993E`), both `LDA $28 / AND #mask` become `JSR wide_pick0` /
  `wide_pick1` + NOP: a press of Select or Up shows the next route, Down the one before, Right and
  Left ten on and back, over the 42 routes (1-42 shown, wrapping), the map's own number `$05B8`
  redrawn by its own `$99C0`. Mode 1 enters the number shown through the game's own `$99AE`; a new
  game's `LDA #0 / STA $10` (bank 3 `$AE52`) becomes `JSR wide_start_route`: the number - 1 once
  the player changed it (`WV_PICKED`), else 0. The route is entered by the game's own code, so the
  states and the game go on as in any route. Presses only (`$28`): holding a button steps once.
  Checked: at the new game, Select x 2, Up, Left: 36 shown, route `$23` entered and played; at its
  end, Select, Right: 5 shown, A, route 4 entered; the same in the Japanese build (35 shown, route
  `$22`). The map's road marker stays where the game puts it (a picture of the network).

With every option off and margin 0, the game is the original: only the reset hook is applied.
From power-on, 6000 frames with the menus, play with right, jumps and shots, a death and a game
over, every frame's RAM (stack included), nametables and picture identical to the ROM without the
pack (`PATCH=0 OPTS=0`, hashed each frame, `probes/parity1.ps1`), nothing pinned: 0 of 6000
differ, in the USA and Japanese builds. Savestates are
portable: a state made without the pack goes on with it (and the reverse) to the same game RAM.

## 5. Checks

- The decoder's model against the nametables: 960 of 960 tiles of the screen (the game's own
  drawing) in the first route; visual sheets at margin 128 across routes, the talks' screens with
  empty margins, the areas up and down empty.
- Played at margin 128 (USA and Japanese builds): the first routes walked right, the
  margins' enemies grey until the game makes them at their column, then theirs; with
  `margin_freeze` off (options `1`, `21`) the far band widened, the objects kept in the margins.
- The parity, lag, smooth scrolling, invincibility and level select measures above (`probes`:
  `parity1.ps1`, `parity.ps1`, `lag.ps1`, `births.ps1`, `ramdiv.ps1`, `smoothan.py`).

Not checked: every route of the game to its end; the areas up and down at length; the
prototype.

## 6. Appendices

### A. `src/wide.s`

```asm
; Clash at Demonhead (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates and the extension's RAM). Its registers and RAM are at
; $3000-$3FFF. Talks to the Zaxnes widescreen extension (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The margins are the decoder's (rust/crates/zax-nes/src/wide_decode/clashatdemonhead.rs): the
; area's screens, from the game's own map.
;
; MMC1, 16 KiB banks: the fixed bank 7 at $C000. The NMI ($FF00) only copies the sprites and
; counts the frame; it is on only while the main loop waits for it ($FF1F, the wait $FF28). The
; play loop (bank 6 $B69F) does the frame's video work after that wait, then the logic, the
; objects (bank 5, through $CB1F), the wait for sprite 0 under the status bar ($9323), the
; player's sprites, and waits again.

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: the margin the host offers
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_LAYOUT     = EXT + $007    ; bit 2: the second sprite page; bit 5: high bytes kept per page
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
WIDE_PAGE       = EXT + $00C    ; W: the sprite page built (its high bytes cleared)
WIDE_OPTIONS_HI = EXT + $01D    ; R: the options' bits 8-15
WIDE_SPRHI      = EXT + $100    ; W: sprite n's high byte of x at +4n, flags at +4n+1 (bit 0 grey)
EXTRA_OAM       = EXT + $300    ; with WIDE_LAYOUT bit 2: the second sprite page, OAM format
EXTRA_HI        = EXT + $400    ; its sprite n's high byte of x at +4n, flags at +4n+1 (bit 0 grey)
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

OPT_ENEMIES     = $01           ; bit 0: margin_enemies
OPT_NO_SLOWDOWN = $04           ; bit 2: no_slowdown
OPT_FREEZE      = $20           ; bit 5: margin_freeze
OPT_TINT        = $40           ; bit 6: margin_freeze_tint
OPT_HI_RESERVE  = $02           ; bit 9: margin_reserve (the options' high byte)
OPT_HI_SLOTLESS = $04           ; bit 10: margin_freeze_slotless

.ifndef MAX_MARGIN
MAX_MARGIN      = 248           ; the decoder fills any margin the host offers
.endif
OM_MAX          = 240           ; the objects' margin, in whole 16-pixel columns
.ifndef HACK_LINES
HACK_LINES      = 0             ; with the objects' margin (see the doc's measure)
.endif
.ifndef HACK_LINES_0
HACK_LINES_0    = 0             ; without the objects' margin
.endif

; Hack RAM (EXT + $200 up).
WV_OM           = EXT + $200    ; the objects' margin of this frame, a multiple of 16 (0: the original)
WV_OMLEFT       = EXT + $201    ; 256 - OM
WV_LO           = EXT + $202    ; scratch
WV_HI           = EXT + $203
WV_A            = EXT + $204
WV_B            = EXT + $205
WV_OMC          = EXT + $206    ; OM / 16: the objects' margin in the game's 16-pixel columns
WV_EXN          = EXT + $207    ; the second sprite page: the next sprite's offset (4 n)
WV_EXFULL       = EXT + $208    ; 1 once its 64 sprites are taken
WV_EXINIT       = EXT + $209    ; $A5 once the second page is cleared
WV_STALE        = EXT + $20A    ; NMIs since the last objects' build (the page hidden from STALE_NMIS)
WV_SXL          = EXT + $20B    ; an object's screen x on 16 bits, low and high
WV_SXH          = EXT + $20C
WV_SY           = EXT + $20D    ; its screen y
WV_PTR          = EXT + $20E    ; its picture's address (2)
WV_COLS         = EXT + $210    ; the picture's columns, rows, the column left in the row
WV_ROWS         = EXT + $211
WV_COL          = EXT + $212
WV_SPX          = EXT + $213    ; the sprite's x, low and high
WV_SPXH         = EXT + $214
WV_SLOT         = EXT + $215    ; the object drawn (its slot's offset), the slots left
WV_LEFT         = EXT + $216
WV_FIRST        = EXT + $217    ; the slot the margins' pass starts at (turns each build)
WV_TINT         = EXT + $218    ; the sprites' flags (bit 0 grey)
WV_Y            = EXT + $219    ; scratch
WV_IDX          = EXT + $21A    ; the object the margins' pass is at (its number)
WV_LIST         = EXT + $21B    ; the area's spawn list (its address, 2): a new one clears the records
WV_CAM16        = EXT + $21D    ; the camera's 16-pixel column (the objects' frame)
WV_LBAND        = EXT + $21E    ; the wide band's first and last columns
WV_RBAND        = EXT + $21F
WV_K            = EXT + $220    ; the list's entry (its number) and its offset (3 k)
WV_E            = EXT + $221
WV_COUNT        = EXT + $222    ; the objects before a spawn
WV_SAVE         = EXT + $223    ; $045B, $045C kept (2)
WV_SIDE         = EXT + $225    ; the spawn's side: $81 right, $01 left (the game's $03)
WV_NPIC         = EXT + $228    ; the asleep pictures of the last scan (at most PICTURES)
WV_PICN         = EXT + $229    ; the picture drawn
WV_SAVEZP       = EXT + $22A    ; $00-$06 kept by the eviction (7)
WV_PIC          = EXT + $540    ; the pictures: column, y, kind, flags (4 bytes each)
PICTURES        = 16
WV_WY           = EXT + $231    ; the picture's world y, its flags
WV_FL           = EXT + $232
WV_X            = EXT + $233    ; X and Y kept
WV_YS           = EXT + $234
WV_T            = EXT + $235    ; SLOT_OFFSET's scratch
WV_LINES        = EXT + $238    ; the lines the margins' sprites took (the next frame's overclock)
WV_WORK         = EXT + $239    ; their work, in cycles (2)
WV_KLO          = EXT + $236    ; the first list entry in the wide band
WV_NENT         = EXT + $237    ; the list's entries
WV_TINTOK       = EXT + $227    ; 1 with margin_freeze and its tint
WV_ASLEEP       = EXT + $226    ; $80 while the hack makes an entry ahead with margin_freeze (0 else)
WV_DONE         = EXT + $500    ; per list entry (64): 1 once made while its column is in the wide band
WV_FARC         = EXT + $23B    ; the far bands' move this frame, in columns (OM / 16 or 0)
WV_GONE         = EXT + $5C0    ; the pictures of objects gone past the far band: 8 of 6 bytes
GONE_RECORDS    = 8
WV_GONEN        = EXT + $23C    ; the next record to write
WV_ALIVE        = EXT + $580    ; per list entry (64): 1 while an object made from it lives
WV_ENT          = EXT + $600    ; per slot (its offset): the list entry it was made from + 1, 0 none
DONE_ENTRIES    = 64
KEEP_SLOTS      = 3             ; the margins' spawns leave this many of the 10 slots free
STALE_NMIS      = 6
WV_PICKED       = EXT + $23D    ; 1 once the player changed the route on the map (level select)
WV_STEP         = EXT + $23E    ; level select's step, its ones
PAD_SELECT      = $04           ; the game's pad bits ($26 held): A 1, B 2, Select 4, Start 8, Up $10, Down $20, Left $40, Right $80
; The places of the Japanese build (Dengeki - Big Bang!, -D JAPAN) that moved: the play loop
; (bank 6) and the route map's number (bank 2); the rest of the code the hack uses is in place.
.ifdef JAPAN
PLAY_LOOP       = $B7E9         ; bank 6: the play loop's top (its wait for the NMI)
MAP_NUMBER      = $9726         ; bank 2: the route map draws its number $05B8
.else
PLAY_LOOP       = $B69F
MAP_NUMBER      = $99C0
.endif
; The game.
SCROLL_X        = $29           ; the camera: pixel $29 of screen $033D (the objects' frame)
SCROLL_Y        = $2A
AXIS            = $39           ; bit 7: an area up and down
SCREEN          = $033D
OBJ_STATUS      = $0350         ; per object (10, $12 bytes each, dense): b7 on the screen, b0-6 its kind
OBJ_SY          = $0351         ; its screen y and x (the game's, from the world's at $F6F9)
OBJ_SX          = $0352
OBJ_WY          = $0353         ; world y low, x low, the screen (low nibble)
OBJ_WX          = $0354
OBJ_WSCREEN     = $0355
OBJ_FLAGS       = $0356         ; b7 facing, b6 out of the band, b0-3 its picture
OBJ_COUNT       = $034D
BAND_FAR_LEFT   = $044D         ; the objects' bands, in 16-pixel columns (from $E8EC)
BAND_FAR_RIGHT  = $0450
OBJECTS_BUILD   = $B000         ; bank 0: the objects' sprites (sprites 63 down to 24)
PICTURES_RIGHT  = $B14E         ; bank 0: per kind the address of its pictures, facing one way
PICTURES_LEFT   = $B20E         ; or the other (b7 of the flags)
LIST            = $E0           ; the area's spawn list: 3 bytes an entry (column, y, kind), 0 ends it
SPAWN           = $81C1         ; bank 4: an entry made (Y its offset; $03 the side, $05 the record)
SPAWN_RECORD    = $045B         ; the entries last made right and left ($81C1 writes them)
BANK4_RETURN    = $E645         ; the fixed bank's end of the bank 4 call of $E635
BANK4           = $E5C9         ; the fixed bank's switch to bank 4
.segment "CODE"
.org $2000

; A = a slot's number (0-9) -> A = its offset, 18 x the number (WV_T scratch).
.macro SLOT_OFFSET
    STA      WV_T
    ASL
    ASL
    ASL
    CLC
    ADC      WV_T
    ASL
.endmacro

; ---------------------------------------------------------------------------------------------
; The reset (its vector, in place of $C100): the margin asked for once, the only code of the
; widescreen with every option off; then the game's reset. Its waits for the PPU ($C112,
; $C117) poll $2002 every 7 cycles (LDA 4, BPL 3); this path takes 14 cycles (LDA 2, STA 4,
; NOP 2, BIT 3, JMP 3): two polls exactly, so the waits end on the game's own cycle.
wide_boot:
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    NOP
    BIT      $00
    JMP      $C100

; The frame's settings (margin_enemies; $FF06, in place of LDA $2002, in every NMI): the margin
; asked for (again: a state made without the hack), the objects' margin OM (the host's, at most
; OM_MAX, in whole 16-pixel columns as the game's bands), the CPU time; then the game's read of
; $2002. A only: the NMI keeps X and Y.
wide_nmi:
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    LDA      WIDE_OPTIONS
    AND      #OPT_ENEMIES
    BEQ      :+
    LDA      WIDE_HOST
    CMP      #OM_MAX
    BCC      :+
    LDA      #OM_MAX
:   AND      #$F0
    STA      WV_OM
    LSR
    LSR
    LSR
    LSR
    STA      WV_OMC
    LDA      WV_OM
    EOR      #$FF
    CLC
    ADC      #$01
    STA      WV_OMLEFT
    LDA      WV_STALE               ; the second page shown only once cleared and while the game
    CMP      #STALE_NMIS            ; builds its objects' sprites (not on the map, the talks)
    BCS      @hide
    INC      WV_STALE
    LDA      WV_EXINIT
    CMP      #$A5
    BNE      @hide
    LDA      #$04
    BNE      :+
@hide:
    LDA      #$00
:   STA      WIDE_LAYOUT
    LDA      WIDE_OPTIONS
    AND      #OPT_NO_SLOWDOWN
    BNE      @clocked               ; no_slowdown: its component writes 255
    LDA      WV_OM
    BEQ      :+
    LDA      #HACK_LINES
    BNE      :++
:   LDA      #HACK_LINES_0
:   STA      WIDE_OVERCLOCK
@clocked:
    LDA      $2002
    RTS

; ---------------------------------------------------------------------------------------------
; Enemies in the margins (margin_enemies).
;
; The game keeps an object's place in the world: x low $0354,X, the screen in the low nibble of
; $0355,X, y low $0353,X. Each frame $F6F9 puts it against the bands $E8EC worked out from the
; camera, in 16-pixel columns: on the screen ($044E-$044F, the camera's column and 16 more) it is
; shown (b7 of $0350,X set, its screen x and y at $0352,X and $0351,X); in the 4 columns past
; either edge it lives on hidden (b7 clear, its screen place 0: most kinds then stand still, their
; handlers moving them only while shown); farther ($044D, $0450) it is removed. The hack moves the
; two far bands out by the objects' margin: the objects of the margins live on there as the game's
; hidden ones, asleep as the original keeps them off the screen, and the hack draws them on the
; extension's second sprite page from their world place. The game never sees them on the screen:
; its collisions, its terrain probes and its handlers' tests of the screen x are the original's.

; The bands (in place of $E91B-$E93B, the across areas' end of $E8EC; A the camera's column,
; $01 the area's end): the game's, the far ones moved out by OM / 16 columns.
wide_bands:
    STA      $044E
    PHA
    LDA      WV_OMC                 ; the far bands moved out only while the hack makes the margins'
    STA      WV_FARC                ; entries as objects (margin_freeze off, or its slotless off):
    LDA      WIDE_OPTIONS           ; with both on they are pictures, and the game's objects are its
    AND      #OPT_FREEZE            ; own, removed where the original removes them
    BEQ      :+
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_HI_SLOTLESS
    BEQ      :+
    LDA      #$00
    STA      WV_FARC
:   PLA
    PHA
    SEC
    SBC      #$04
    BCC      @zero
    SEC
    SBC      WV_FARC
    BCS      :+
@zero:
    LDA      #$00
:   STA      BAND_FAR_LEFT
    PLA
    CLC
    ADC      #$10
    STA      $044F
    ADC      #$04
    BCS      @end                   ; past 255: the area's end
    CLC
    ADC      WV_FARC
    BCS      @end
    CMP      $01
    BCC      :+
@end:
    LDA      $01
:   STA      BAND_FAR_RIGHT
    RTS

; Before the wait for sprite 0 under the status bar (bank 6 $B9B5, in place of JSR $9323): the
; asleep entries' scan (bank 4, the list's, through the game's far call), then the game's wait.
; The game waits there for the split from line 81 on average, 186 at most (a trace of 1,500
; frames of play); the scan takes a few lines, so the split stays on the original's line.
wide_before_split:
    JSR      spawns_far
    JMP      $9323

; After that wait (bank 6 $B9B8, in place of JSR $9350, the terrain probes' addresses): the game's
; call, then the margins' sprites (bank 0, the kinds' pictures, through the game's far call). The
; game's frame ends 26 lines after the split, 6 lines before the NMI; without no_slowdown the
; overclock is asked for the lines the margins' sprites took the last frame (WV_LINES, from their
; count of work), so the frame ends as the original's: the margins cost no lag frame and save
; none. Keeps the game's X and Y.
wide_after_split:
    JSR      $9350
    STX      WV_X
    STY      WV_YS
    LDA      WIDE_OPTIONS
    AND      #OPT_NO_SLOWDOWN
    BNE      :+
    JSR      margin_lines
    STA      WIDE_OVERCLOCK
:   JSR      draw_far
    LDX      WV_X
    LDY      WV_YS
    RTS
draw_far:
    JSR      $E5B5
    JSR      margins_pass
    JMP      $E614
spawns_far:
    JSR      BANK4
    JSR      margin_spawns
    JMP      $E614

; The margins' pass (bank 0 mapped): the second page cleared, then the hidden objects of the
; margins and the asleep pictures.
margins_pass:
    LDA      WV_EXINIT              ; the page's first use (its RAM 0: 64 sprites at 0, 0): all of it
    CMP      #$A5
    BEQ      :+
    LDA      #$A5
    STA      WV_EXINIT
    STA      WV_EXFULL
    LDA      #$00
    STA      WV_EXN
    LDA      #$00                   ; the work's count: 8ths of a line, 2 bytes
    STA      WV_WORK + 1
    LDA      WV_EXN                 ; the clearing: a line for 8 sprites, 11/8 for the rest
    LSR
    LSR
    CLC
    ADC      #11
    STA      WV_WORK
    BCC      :+
    INC      WV_WORK + 1
:   LDY      WV_EXN                 ; the last build's sprites hidden
    LDA      WV_EXFULL
    BNE      :+
    CPY      #$00
    BEQ      @cleared
:   LDY      #$00
    LDA      #$F8
@clear:
    STA      EXTRA_OAM,Y
    INY
    INY
    INY
    INY
    CPY      WV_EXN
    BNE      @clear
@cleared:
    LDA      #$00
    STA      WV_EXN
    STA      WV_EXFULL
    STA      WV_STALE
    LDA      WV_OM
    BEQ      @lines
    LDA      AXIS
    BMI      @lines
    LDA      WIDE_OPTIONS
    AND      #(OPT_FREEZE | OPT_TINT)
    CMP      #(OPT_FREEZE | OPT_TINT)
    BEQ      :+
    LDA      #$00
    BEQ      :++
:   LDA      #$01
:   STA      WV_TINTOK
    LDA      $0C                    ; the game's scratch the pass uses, kept
    PHA
    LDA      $0D
    PHA
    JSR      pictures_pass
    JSR      gone_pass
    LDA      OBJ_COUNT
    BEQ      @restore
    STA      WV_LEFT
    INC      WV_FIRST               ; the object the pass starts at turns, so that a full page
    LDA      WV_FIRST               ; drops another object each build
    CMP      OBJ_COUNT
    BCC      :+
    LDA      #$00
    STA      WV_FIRST
:   STA      WV_IDX
@object:
    LDA      WV_IDX                 ; the slot's offset: 18 x its number (the slots are dense)
    SLOT_OFFSET
    TAX
    LDA      #2
    JSR      add_work
    JSR      margin_object
    INC      WV_IDX
    LDA      WV_IDX
    CMP      OBJ_COUNT
    BCC      :+
    LDA      #$00
    STA      WV_IDX
:   DEC      WV_LEFT
    BNE      @object
@restore:
    PLA
    STA      $0D
    PLA
    STA      $0C
@lines:
    LDA      WV_WORK + 1            ; the lines: the 8ths / 8, rounded up
    LSR
    STA      WV_WORK + 1
    LDA      WV_WORK
    ROR
    LSR      WV_WORK + 1
    ROR
    LSR      WV_WORK + 1
    ROR
    LDX      WV_WORK + 1
    BEQ      :+
    LDA      #$FF
:   CLC
    ADC      #$01
    BCC      :+
    LDA      #$FF
:   STA      WV_LINES
    RTS

; The asleep pictures of the last scan (margin_freeze_slotless), grey with the tint.
pictures_pass:
    LDA      #$00
    STA      WV_PICN
@picture:
    LDA      WV_PICN
    CMP      WV_NPIC
    BCS      @done
    ASL
    ASL
    TAX
    LDA      WV_PIC,X               ; x: the column's screen and pixel less the camera
    ASL
    ASL
    ASL
    ASL
    SEC
    SBC      SCROLL_X
    STA      WV_SXL
    LDA      WV_PIC,X
    LSR
    LSR
    LSR
    LSR
    SBC      SCREEN
    STA      WV_SXH
    CMP      #$01
    BEQ      :+
    CMP      #$FF
    BNE      @skip
:   LDA      WV_PIC + 1,X
    STA      WV_WY
    LDA      WV_PIC + 2,X
    STA      WV_Y
    LDA      WV_PIC + 3,X
    STA      WV_FL
    LDA      WV_TINTOK
    STA      WV_TINT
    JSR      draw_picture
@skip:
    INC      WV_PICN
    BNE      @picture
@done:
    RTS

; An object past the far band ($F79A, in place of LDA $0356,X / ORA #$40 / STA $0356,X: the game
; then removes it): with margin_freeze_slotless, its picture is kept where it went (kind, frame,
; facing, place), asleep, and drawn while it stays in a margin and the list does not make its
; entry again; then the game's mark.
wide_gone:
    LDA      WV_OM
    BEQ      @mark
    LDA      AXIS
    BMI      @mark
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_HI_SLOTLESS
    BEQ      @mark
    LDA      OBJ_FLAGS,X
    AND      #$40
    BNE      @mark                  ; marked already
    LDA      OBJ_STATUS,X
    AND      #$7F
    BEQ      @mark
    STY      WV_Y
    LDY      WV_GONEN               ; the next record, in turn
    STA      WV_GONE + 3,Y
    LDA      OBJ_WSCREEN,X
    AND      #$0F
    STA      WV_GONE,Y
    LDA      OBJ_WX,X
    STA      WV_GONE + 1,Y
    LDA      OBJ_WY,X
    STA      WV_GONE + 2,Y
    LDA      OBJ_FLAGS,X
    STA      WV_GONE + 4,Y
    LDA      WV_ENT,X
    AND      #$7F
    STA      WV_GONE + 5,Y
    TYA
    CLC
    ADC      #$06
    CMP      #(GONE_RECORDS * 6)
    BCC      :+
    LDA      #$00
:   STA      WV_GONEN
    LDY      WV_Y
@mark:
    LDA      OBJ_FLAGS,X
    ORA      #$40
    STA      OBJ_FLAGS,X
    RTS

; The gone objects' pictures: each drawn while in a margin; dropped once on the screen, past the
; wide view, or made again from its list entry.
gone_pass:
    LDX      #$00
@record:
    LDA      WV_GONE + 3,X
    BEQ      @next
    LDY      WV_GONE + 5,X          ; made again: dropped
    BEQ      :+
    DEY
    CPY      #DONE_ENTRIES
    BCS      :+
    LDA      WV_ALIVE,Y
    BNE      @drop
:   SEC
    LDA      WV_GONE + 1,X
    SBC      SCROLL_X
    STA      WV_SXL
    LDA      WV_GONE,X
    SBC      SCREEN
    STA      WV_SXH
    CMP      #$01
    BEQ      :+
    CMP      #$FF
    BNE      @drop
:   LDA      WV_GONE + 2,X
    STA      WV_WY
    LDA      WV_GONE + 3,X
    STA      WV_Y
    LDA      WV_GONE + 4,X
    AND      #$BF
    STA      WV_FL
    LDA      WV_TINTOK
    STA      WV_TINT
    STX      WV_PICN
    JSR      draw_picture
    LDX      WV_PICN
    JMP      @next
@drop:
    LDA      #$00
    STA      WV_GONE + 3,X
@next:
    TXA
    CLC
    ADC      #$06
    TAX
    CPX      #(GONE_RECORDS * 6)
    BCC      @record
    RTS

; The margins' pass when the game builds no objects' sprites (none left, bank 5 ): from the
; objects' loop's end, bank 0 switched to.
pictures_frame:
    JSR      $E5B5
    JSR      margins_pass
    JMP      $E614

; Object X's sprites on the second page when it is hidden for the game (b7 clear) and in a
; margin: each sprite of its picture placed from its world place, kept when it is wholly in a
; margin (the screen's own picture is the game's).
margin_object:
    LDA      OBJ_STATUS,X
    BMI      @out                   ; shown by the game
    AND      #$7F
    BEQ      @out
    STA      WV_Y                   ; its kind
    SEC                             ; x: world - camera, on 16 bits
    LDA      OBJ_WX,X
    SBC      SCROLL_X
    STA      WV_SXL
    LDA      OBJ_WSCREEN,X
    AND      #$0F
    SBC      SCREEN
    STA      WV_SXH
    CMP      #$01                   ; a screen left or right (the sprites tested one by one)
    BEQ      @in
    CMP      #$FF
    BEQ      @in
@out:
    RTS
@in:
    LDA      WV_ENT,X               ; grey: asleep, with the tint
    ROL
    LDA      #$00
    ROL
    AND      WV_TINTOK
    STA      WV_TINT
    LDA      OBJ_WY,X
    STA      WV_WY
    LDA      OBJ_FLAGS,X
    STA      WV_FL
; The picture of kind WV_Y, flags WV_FL (b7 facing, b0-3 the frame), at WV_SXH:WV_SXL across and
; world y WV_WY, its sprites wholly in a margin on the second page (tint WV_TINT). Keeps X.
draw_picture:
    LDA      #8
    JSR      add_work
    SEC                             ; y: world - the camera's y, the game's way
    LDA      WV_WY
    SBC      SCROLL_Y
    CMP      #$D0
    BCC      :+
    RTS
:   STA      WV_SY
    LDA      WV_Y                   ; its picture: the kind's table by its facing, its frame
    ASL
    TAY
    LDA      WV_FL
    BMI      :+
    LDA      PICTURES_RIGHT,Y
    STA      $0C
    LDA      PICTURES_RIGHT + 1,Y
    STA      $0D
    JMP      :++
:   LDA      PICTURES_LEFT,Y
    STA      $0C
    LDA      PICTURES_LEFT + 1,Y
    STA      $0D
:   LDA      WV_FL
    AND      #$0F
    ASL
    TAY
    LDA      ($0C),Y
    STA      WV_PTR
    INY
    LDA      ($0C),Y
    STA      $0D
    LDA      WV_PTR
    STA      $0C
    LDY      #$00                   ; its size: columns, rows
    LDA      ($0C),Y
    LSR
    LSR
    LSR
    LSR
    STA      WV_COLS
    LDA      ($0C),Y
    AND      #$0F
    STA      WV_ROWS
    BEQ      @out
    INY
@row:
    LDA      WV_SXL
    STA      WV_SPX
    LDA      WV_SXH
    STA      WV_SPXH
    LDA      WV_COLS
    STA      WV_COL
    BEQ      @out
@sprite:
    LDA      ($0C),Y                ; its tile (0: none), then its attributes
    BEQ      @next
    STA      WV_A
    INY
    LDA      ($0C),Y
    STA      WV_B
    DEY
    JSR      margin_sprite
@next:
    INY
    INY
    LDA      WV_SPX
    CLC
    ADC      #$08
    STA      WV_SPX
    BCC      :+
    INC      WV_SPXH
:   DEC      WV_COL
    BNE      @sprite
    LDA      WV_SY                  ; the next row, 16 lines down, to the game's limit $D0
    CLC
    ADC      #$10
    CMP      #$D0
    BCS      @end
    STA      WV_SY
    DEC      WV_ROWS
    BNE      @row
@out:
@end:
    RTS

; ---------------------------------------------------------------------------------------------
; The spawns. An area across has a list of entries ($E0, 3 bytes each: the 16-pixel column, the
; world y, the kind; sorted by column, 0 ends it). The game makes an entry when the screen's edge
; reaches its column, once per column built (bank 4 $8262 with $E2 set from $37): scrolling right
; the entries at the right edge's column ($82B1, its cursor $E3 walking up), left at the left
; edge's ($82E2, walking down), through $81C1, which gives up when the 10 slots are taken (the
; entry is then lost, as the cursor goes on). The hack makes, each frame, the entries whose column
; is in a margin (OM / 16 columns past either edge), asleep there as the game's hidden objects, as
; long as 3 slots stay free for the game's own; an entry made is not made again until its column
; has left the wide band (WV_DONE), nor while the object it made lives (WV_ENT, per slot). When the
; game's cursor reaches an entry the hack already made, the game's spawn is skipped as if made; one
; the hack could not make, the game makes at its own column, as the original.


margin_spawns:
    LDA      WV_OM
    BNE      :+
    RTS
:   LDA      AXIS
    BPL      :+
    RTS
:   LDA      LIST                   ; a new list (an area entered): no entry made yet, no slot made
    CMP      WV_LIST                ; from one
    BNE      @new
    LDA      LIST + 1
    CMP      WV_LIST + 1
    BEQ      @kept
@new:
    LDA      LIST
    STA      WV_LIST
    LDA      LIST + 1
    STA      WV_LIST + 1
    LDA      #$00
    LDY      #DONE_ENTRIES - 1
:   STA      WV_DONE,Y
    STA      WV_ALIVE,Y
    DEY
    BPL      :-
    LDY      #$00
:   STA      WV_ENT,Y
    INY
    BNE      :-
    LDY      #(GONE_RECORDS * 6 - 1)
:   STA      WV_GONE,Y
    DEY
    BPL      :-
    STA      WV_KLO
    STA      WV_NENT                ; the list's entries (at most DONE_ENTRIES)
    TAY
:   LDA      (LIST),Y
    BEQ      @kept
    INY
    INY
    INY
    INC      WV_NENT
    LDA      WV_NENT
    CMP      #DONE_ENTRIES
    BCC      :-
@kept:
    LDA      SCREEN                 ; the camera's column, as $E8EC works it out
    BNE      :+
    LDA      #$10
    BNE      :++
:   ASL
    ASL
    ASL
    ASL
    STA      WV_A
    LDA      SCROLL_X
    LSR
    LSR
    LSR
    LSR
    ORA      WV_A
:   STA      WV_CAM16
    SEC                             ; the wide band: OM / 16 columns past the screen's 17
    SBC      WV_OMC
    BCS      :+
    LDA      #$00
:   STA      WV_LBAND
    LDA      WV_CAM16
    CLC
    ADC      #$10
    BCS      @full
    ADC      WV_OMC
    BCC      :+
@full:
    LDA      #$FF
:   STA      WV_RBAND
    LDA      #$00
    STA      WV_NPIC
@forward:                           ; the band's first entry WV_KLO: those left of the band are
    LDX      WV_KLO                 ; not made (WV_DONE clear), as they leave it
    CPX      WV_NENT
    BCS      @back
    JSR      entry_column
    CMP      WV_LBAND
    BCS      @back
    LDA      #$00
    STA      WV_DONE,X
    INC      WV_KLO
    BNE      @forward
@back:
    LDX      WV_KLO                 ; (the camera gone left: entries back in the band)
    BEQ      @scan
    DEX
    JSR      entry_column
    CMP      WV_LBAND
    BCC      @scan
    DEC      WV_KLO
    BCS      @back
@scan:
    LDA      WV_KLO
    STA      WV_K
@entry:
    LDX      WV_K
    CPX      WV_NENT
    BCS      @end
    JSR      entry_column
    STY      WV_E
    CMP      WV_RBAND
    BEQ      :+
    BCS      @tail                  ; right of the band: the rest too (the list is sorted)
:   LDY      WV_DONE,X
    BNE      @next                  ; made while in the band
    CMP      WV_CAM16
    BCC      @left
    SBC      WV_CAM16
    CMP      #$11
    BCC      @next                  ; on the screen's 17 columns: the game's own
    LDA      #$81                   ; the right margin
    BNE      @make
@left:
    LDA      #$01
@make:
    STA      WV_SIDE
    JSR      entry_alive
    BEQ      @next
    LDA      WIDE_OPTIONS           ; asleep with margin_freeze_slotless: a picture, no slot
    AND      #OPT_FREEZE
    BEQ      @object
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_HI_SLOTLESS
    BEQ      @object
    JSR      add_picture
    JMP      @next
@object:
    LDA      OBJ_COUNT
    CMP      #(10 - KEEP_SLOTS)
    BCS      @next
    JSR      make_entry
@next:
    INC      WV_K
    BNE      @entry
@tail:
    LDA      #$00                   ; out of the band right: not made, they may be made again
:   STA      WV_DONE,X
    INX
    CPX      WV_NENT
    BCC      :-
@end:
    RTS

; The column of list entry X (A), Y its offset (3 X). Keeps X.
entry_column:
    TXA
    STA      WV_T
    ASL
    ADC      WV_T
    TAY
    LDA      (LIST),Y
    RTS
; Z clear when no living object was made from entry WV_K (WV_ALIVE, set when an object is made
; from it, cleared when that object is removed).
entry_alive:
    LDX      WV_K
    LDA      WV_ALIVE,X
    EOR      #$01
    RTS
; Entry WV_K (offset WV_E) made through the game's $81C1 on side WV_SIDE, its records of the entries
; last made ($045B, $045C) kept as they were: the game's cursors' own.
make_entry:
    LDA      SPAWN_RECORD
    STA      WV_SAVE
    LDA      SPAWN_RECORD + 1
    STA      WV_SAVE + 1
    LDA      WV_SIDE
    STA      $03
    LDA      #<SPAWN_RECORD
    STA      $05
    LDA      #>SPAWN_RECORD
    STA      $06
    LDA      OBJ_COUNT
    STA      WV_COUNT
    LDY      WV_E
    JSR      SPAWN
    LDA      WIDE_OPTIONS           ; made ahead: asleep with margin_freeze
    AND      #OPT_FREEZE
    BEQ      :+
    LDA      #$80
:   STA      WV_ASLEEP
    JSR      record_made
    LDA      #$00
    STA      WV_ASLEEP
    LDA      WV_SAVE
    STA      SPAWN_RECORD
    LDA      WV_SAVE + 1
    STA      SPAWN_RECORD + 1
    RTS

; After a spawn of entry WV_K: when an object was made (one more than WV_COUNT), its slot
; records the entry, and the entry is made. Keeps Y.
record_made:
    LDA      OBJ_COUNT
    CMP      WV_COUNT
    BEQ      @none
    BCC      @none
    LDX      WV_K
    CPX      #DONE_ENTRIES
    BCS      @none
    LDA      #$01
    STA      WV_DONE,X
    STA      WV_ALIVE,X
    INX
    STX      WV_A
    LDX      OBJ_COUNT              ; the new object's slot: the last, OBJ_COUNT - 1
    DEX
    LDA      #$00
:   DEX
    BMI      :+
    CLC
    ADC      #$12
    BNE      :-
:   TAX
    LDA      WV_A
    ORA      WV_ASLEEP
    STA      WV_ENT,X
@none:
    RTS

; Entry WV_K (offset WV_E) kept as an asleep picture (margin_freeze_slotless): its column, y, kind
; and the facing the game gives an entry of that side ($81C1: b7 of $03), frame 0, drawn by the
; next build of the sprites. No slot: the game makes it at its own column.
add_picture:
    LDA      WV_NPIC
    CMP      #PICTURES
    BCS      @full
    ASL
    ASL
    TAX
    LDY      WV_E
    LDA      (LIST),Y
    STA      WV_PIC,X
    INY
    LDA      (LIST),Y
    STA      WV_PIC + 1,X
    INY
    LDA      (LIST),Y
    STA      WV_PIC + 2,X
    LDA      WV_SIDE
    AND      #$80
    STA      WV_PIC + 3,X
    INC      WV_NPIC
@full:
    RTS

; margin_reserve: before the game makes an entry, the objects that only the margins keep leave
; (the game's $EE96): those the hack made ahead asleep (their entry made again by the next scan, or
; pictured), and the hidden ones past the original's far bands (4 columns past either edge, where
; the original removes them). The game's spawn then sees the original's objects, its limits per
; kind ($81C1's $A464: some kinds only while fewer than 3 or 4 objects are) the original's. Keeps
; Y and the scratch $00-$06 of the spawn.
evict:
    STY      WV_Y
    LDX      #$06
:   LDA      $00,X
    STA      WV_SAVEZP,X
    DEX
    BPL      :-
    LDA      OBJ_COUNT              ; from the last slot down (the removal moves the last into it)
    STA      WV_IDX
@slot:
    DEC      WV_IDX
    BMI      @done
    LDY      WV_IDX
    LDA      #$00
:   DEY
    BMI      :+
    CLC
    ADC      #$12
    BNE      :-
:   TAX
    LDA      WV_ENT,X
    BPL      @awake
    AND      #$7F                   ; asleep: its entry free to be made again
    TAY
    DEY
    CPY      #DONE_ENTRIES
    BCS      @remove
    LDA      #$00
    STA      WV_DONE,Y
    BEQ      @remove
@awake:
    LDA      OBJ_STATUS,X
    BMI      @slot                  ; shown
    BEQ      @slot
    LDA      OBJ_WSCREEN,X          ; its column against the original's far bands
    ASL
    ASL
    ASL
    ASL
    STA      WV_A
    LDA      OBJ_WX,X
    LSR
    LSR
    LSR
    LSR
    ORA      WV_A
    STA      WV_A
    LDA      $044E
    SEC
    SBC      #$04
    BCC      :+
    CMP      WV_A
    BEQ      :+
    BCS      @remove                ; left of the original's far band
:   LDA      $044F
    CLC
    ADC      #$04
    BCS      @slot
    CMP      WV_A
    BCS      @slot
@remove:
    JSR      $EE96
    JMP      @slot
@done:
    LDX      #$06
:   LDA      WV_SAVEZP,X
    STA      $00,X
    DEX
    BPL      :-
    LDY      WV_Y
    RTS

; The game's spawn of an entry at its own column (bank 4 $82D3 right and $8301 left, in place of
; JSR $81C1, Y the entry's offset): one the hack made (in the wide band since) is skipped as made
; (Y past it, as $81C1 leaves it); else the game's, its slot recording the entry. With OM 0: the
; game's.
wide_game_spawn:
    LDA      WV_OM
    BEQ      @game
    LDA      AXIS
    BMI      @game
    STY      WV_E                   ; the entry's number: its offset / 3
    TYA
    LDX      #$00
:   CMP      #$03
    BCC      :+
    SBC      #$03
    INX
    BNE      :-
:   STX      WV_K
    CPX      #DONE_ENTRIES
    BCS      @game
    JSR      entry_alive
    BNE      @make
    LDY      WV_E                   ; alive, made by the hack: Y past the entry, as made
    INY
    INY
    INY
    CLC
    RTS
@make:
    LDA      WIDE_OPTIONS_HI        ; margin_reserve: the objects only the margins keep leave first
    AND      #OPT_HI_RESERVE
    BEQ      :+
    JSR      evict
:   LDA      OBJ_COUNT
    STA      WV_COUNT
    LDY      WV_E
    JSR      SPAWN
    JMP      record_made
@game:
    JMP      SPAWN

; ---------------------------------------------------------------------------------------------
; Asleep enemies (margin_freeze; the tint margin_freeze_tint).
;
; An entry the hack makes ahead in a margin (its slot's record WV_ENT bit 7) does not run: the
; objects' loop (bank 5 $8083) only puts it against the bands ($F6F9: hidden in the margin, removed
; past the far band), until its column reaches the screen's 17 ($044E-$044F), where the game makes
; its own entries and shows its objects: it wakes there and goes on as made then. Asleep, it cannot
; be touched nor hit (hidden). Without margin_freeze the hack's entries run from the start as the
; game runs its hidden objects (most stand still while hidden; the emitters emit).

; The objects' loop's call of the object's handler (bank 5 $8083, in place of JSR $8174, X its
; slot): an asleep object's band test only, or its waking; else the game's handler.
wide_handler:
    LDA      WV_ENT,X
    BPL      @run
    LDA      OBJ_WSCREEN,X          ; its column
    ASL
    ASL
    ASL
    ASL
    STA      WV_A
    LDA      OBJ_WX,X
    LSR
    LSR
    LSR
    LSR
    ORA      WV_A
    CMP      $044E
    BCC      @asleep
    CMP      $044F
    BEQ      :+
    BCS      @asleep
:   LDA      WV_ENT,X               ; on the screen: awake
    AND      #$7F
    STA      WV_ENT,X
@run:
    JMP      $8174
@asleep:
    JMP      $F6F9

; An object removed ($EE98, in place of LDY $034D / DEY: X its slot): the game moves the last
; slot's object into it, so does the hack its record; then the game's LDY / DEY.
wide_removed:
    LDA      WV_ENT,X               ; the removed object's entry: no longer alive
    AND      #$7F
    BEQ      :+
    TAY
    DEY
    CPY      #DONE_ENTRIES
    BCS      :+
    LDA      #$00
    STA      WV_ALIVE,Y
:   LDY      OBJ_COUNT
    DEY
    LDA      #$00
:   DEY
    BMI      :+
    CLC
    ADC      #$12
    BNE      :-
:   TAY                             ; the last slot
    LDA      WV_ENT,Y
    STA      WV_ENT,X
    LDA      #$00
    STA      WV_ENT,Y
    LDY      OBJ_COUNT
    DEY
    RTS

; A sprite at WV_SPXH:WV_SPX, WV_SY, tile WV_A, attributes WV_B: on the second page when wholly in
; a margin. Keeps X and Y.
margin_sprite:
    LDA      #7
    JSR      add_work
    LDA      WV_EXFULL
    BNE      @out
    LDA      WV_SPXH
    BEQ      @out
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @out
    LDA      WV_SPX                 ; left: from 256 - OM to -8
    CMP      WV_OMLEFT
    BCC      @out
    CMP      #$F9
    BCS      @out
    BCC      @in
@right:
    LDA      WV_SPX                 ; right: from 256 to 256 + OM - 8
    CLC
    ADC      #$08
    BCS      @out
    CMP      WV_OM
    BEQ      @in
    BCS      @out
@in:
    STY      WV_Y
    LDY      WV_EXN
    LDA      WV_SY
    STA      EXTRA_OAM,Y
    LDA      WV_A
    STA      EXTRA_OAM + 1,Y
    LDA      WV_B
    STA      EXTRA_OAM + 2,Y
    LDA      WV_SPX
    STA      EXTRA_OAM + 3,Y
    LDA      WV_SPXH
    STA      EXTRA_HI,Y
    LDA      WV_TINT
    STA      EXTRA_HI + 1,Y
    INY
    INY
    INY
    INY
    STY      WV_EXN
    BNE      :+
    INC      WV_EXFULL
:   LDY      WV_Y
@out:
    RTS

; The lines the margins' sprites may take this frame, at most (A): 12 for the page's clearing and the
; pass, 7 for each picture and object of the scan, each up to 6 sprites of about 100 cycles. The
; overclock ends as soon as the game waits for the NMI: lines asked for but not used cost nothing.
; 0 without the objects' margin. Keeps X and Y.
margin_lines:
    LDA      WV_OM
    BEQ      @none
    LDA      AXIS
    BMI      @zero
    LDA      WV_NPIC
    CLC
    ADC      OBJ_COUNT
    STA      WV_T
    ASL
    ASL
    ASL
    SEC
    SBC      WV_T
    CLC
    ADC      #(12 + 7 * GONE_RECORDS)
    RTS
@zero:
    LDA      #$00
@none:
    RTS

; ---------------------------------------------------------------------------------------------
; The aids (components: their code runs only while their option is on).

; No slowdown: the NMI's OAM address write ($FF09, in place of LDA #$00 / STA $2003): nearly a
; frame more of CPU time (overclock 255), then the game's write.
wide_clock:
    LDA      #$FF
    STA      WIDE_OVERCLOCK
    LDA      #$00
    STA      $2003
    RTS

; Smooth scrolling: the play loop's end (bank 6 $B9D1, in place of JMP $B69F, its wait for the
; NMI): the frame's logic done, the scroll the next vblank writes ($BAFB: $29, $2A) is the next
; picture's. Across: the camera's world x (data screen $033D - 1, pixel $29); y: $2A, the
; playfield above the status bar (line 208). Up and down: y, screen $033D of 240 lines.
wide_smooth:
    LDA      AXIS
    BMI      @vertical
    LDA      SCROLL_X
    STA      REPORT + 1
    LDA      SCREEN
    SEC
    SBC      #$01
    STA      REPORT + 2
    LDA      SCROLL_Y
    STA      REPORT + 4
    LDA      #$00
    STA      REPORT + 5
    BEQ      @report
@vertical:
    LDA      SCROLL_X
    STA      REPORT + 1
    LDA      #$00
    STA      REPORT + 2
    LDA      SCREEN                 ; y = 240 x the screen + $2A = 256 x it - 16 x it + $2A
    ASL
    ASL
    ASL
    ASL
    STA      WV_A
    LDA      SCROLL_Y
    SEC
    SBC      WV_A
    STA      REPORT + 4
    LDA      SCREEN
    SBC      #$00
    STA      REPORT + 5
@report:
    LDA      #208                   ; the status bar's first line
    STA      REPORT + 7
    LDA      #$15                   ; x, y and the playfield's bottom
    STA      REPORT
    JMP      PLAY_LOOP

; Level select, on the game's own route map (bank 2): at a new game (mode 0, Start goes) and at
; each route's end (mode 1, B cycles the roads, A goes), Select and Up give the next route, Down
; the one before, Right / Left ten routes on, all 42 (1-42, the map's own BCD number $05B8, drawn
; by its own $99C0). Presses only ($28, the game's new buttons). Mode 1 enters the number shown
; through the game's own code ($99AE: $0342 = number - 1); a new game enters route $10 (bank 3
; $AE52, LDA #0 / STA $10), the number - 1 once the player changed it.
wide_pick0:
    JSR      pick
    LDA      $28
    AND      #$08
    RTS

wide_pick1:
    JSR      pick
    LDA      $28
    AND      #$03
    RTS

pick:
    LDA      $28
    LDX      #1
    AND      #(PAD_SELECT | $10)
    BNE      @step
    LDA      $28
    LDX      #$FF
    AND      #$20
    BNE      @step
    LDA      $28
    LDX      #10
    AND      #$80
    BNE      @step
    LDA      $28
    LDX      #$F6                   ; -10
    AND      #$40
    BNE      @step
    RTS
@step:
    STX      WV_STEP
    LDA      $05B8                  ; BCD to 0-41
    LSR
    LSR
    LSR
    LSR
    TAX
    LDA      $05B8
    AND      #$0F
:   DEX
    BMI      :+
    CLC
    ADC      #10
    BNE      :-
:   SEC
    SBC      #1
    CLC
    ADC      WV_STEP
    BPL      :+
    CLC
    ADC      #42
:   CMP      #42
    BCC      :+
    SBC      #42
    BCS      :-                     ; up to 10 past: once is enough, again keeps it in range
:   CLC
    ADC      #1                     ; 1-42 to BCD
    LDX      #0
:   CMP      #10
    BCC      :+
    SBC      #10
    INX
    BNE      :-
:   STA      WV_STEP + 1
    TXA
    ASL
    ASL
    ASL
    ASL
    ORA      WV_STEP + 1
    STA      $05B8
    LDA      #1
    STA      WV_PICKED
    JMP      MAP_NUMBER

; A new game's first route (bank 3 $AE52, in place of LDA #0 / STA $10): the one picked on the map.
wide_start_route:
    LDA      #0
    LDX      WV_PICKED
    BEQ      @set
    STA      WV_PICKED
    LDA      $05B8
    LSR
    LSR
    LSR
    LSR
    TAX
    LDA      $05B8
    AND      #$0F
:   DEX
    BMI      :+
    CLC
    ADC      #10
    BNE      :-
:   SEC
    SBC      #1
@set:
    STA      $10
    RTS

; The margins' work count (8ths of a line) plus A. Keeps X and Y.
add_work:
    CLC
    ADC      WV_WORK
    STA      WV_WORK
    BCC      :+
    INC      WV_WORK + 1
:   RTS

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the Clash at Demonhead (USA) widescreen hack pack.

Usage: python -I tools/build.py <Clash at Demonhead (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC1 (8 banks of 16 KiB, the last fixed
at $C000), CHR-ROM. A hook's place is a CPU address of the fixed bank, or (16 KiB bank, CPU
address). Each hook carries the game's bytes it replaces, checked by Zaxnes before it applies
them, with checks of the game's code the hack relies on. src/wide.s is assembled (ca65 + ld65,
run through WSL when not on the PATH) for $2000: the zone fantome, which Zaxnes shows to
instruction fetches from power-on, the extension unlocked, its registers and RAM at
$3000-$3FFF. Nothing goes in the game's free space and the ROM keeps its size. The margins are
the decoder's (Zaxnes, wide_decode/clashatdemonhead.rs), from the game's own map.
"""

NAME = 'Clash at Demonhead (USA) widescreen'
SOURCE_CRC = 0x82AFA828         # Clash at Demonhead (USA), data without the header
# The builds: (name, region, places moved from the USA's, ca65 defines).
# Dengeki - Big Bang! (Japan): banks 4 and 5 and the fixed bank's code the hack uses unchanged,
# the play loop (bank 6) 330 bytes on, the route map (bank 2) and the new game (bank 3) moved; a
# moved place's game bytes given when they differ (a jump to a moved place).
JAPAN_PLACES = {
    (6, 0xB9B5): (6, 0xBAFF), (6, 0xB9B8): (6, 0xBB02),
    (6, 0xB9D1): ((6, 0xBB1B), '4c e9 b7'), (6, 0xB69F): (6, 0xB7E9),
    (2, 0x9927): (2, 0x968D), (2, 0x993E): (2, 0x96A4), (2, 0x99C0): (2, 0x9726),
    (3, 0xAE52): (3, 0xA772),
}
BUILDS = {
    0x82AFA828: (NAME, 'ntsc', {}, ()),
    0x23BF0507: ('Dengeki - Big Bang! (Japan) widescreen', 'ntsc', JAPAN_PLACES, ('JAPAN',)),
}
BUILD = BUILDS[SOURCE_CRC]       # set by main() for the build being made
MAPPERS = (1,)
PRG_BANKS = 8                   # of 16 KiB

# The widescreen's core: the reset vector ($FFFC, $C100): the margin asked for once, the path
# ending on the game's own cycle (src/wide.s wide_boot). With every option off the pack costs
# the game no other cycle.
CORE_HOOKS = [
    (0xFFFC, '00 c1', lambda s: bytes([s['wide_boot'] & 0xFF, s['wide_boot'] >> 8])),
]
# The margin_enemies component: (place, the game's bytes, the new bytes). The NMI's read of
# $2002 (LDA $2002, before its sprites' DMA): the frame's settings.
HOOKS = [
    (0xFF06, 'ad 02 20', lambda s: jsr(s['wide_nmi'])),
    # The objects in the margins (their bit read by the code; a margin of 0: the game's results):
    # the bands of the areas across ($E8EC's end, its far bands moved out), the objects' sprites
    # (JSR $B000, then the margins' pass on the second sprite page).
    (0xE91B, '8d 4e 04 48 38 e9 04 b0 02 a9 00 8d 4d 04 68 18 69 10 8d 4f 04 69 04 c5 01 90 02 a5 01'
             ' 8d 50 04 60', lambda s: jmp(s['wide_bands'])),
    # The spawns: the objects' loop's end (bank 5, JMP $E635, the bank 4 spawn check): the margins'
    # entries made first; the game's spawns of an entry at its column (bank 4, JSR $81C1, right and
    # left): skipped when the hack made it; an object's removal ($EE98, LDY $034D / DEY): its
    # record follows it.
    ((6, 0xB9B5), '20 23 93', lambda s: jsr(s['wide_before_split'])),
    ((6, 0xB9B8), '20 50 93', lambda s: jsr(s['wide_after_split'])),
    # An object past the far band ($F79A, its removal's mark): its picture kept (slotless).
    (0xF79A, 'bd 56 03 09 40 9d 56 03', lambda s: jmp(s['wide_gone'])),
    ((4, 0x82D3), '20 c1 81', lambda s: jsr(s['wide_game_spawn'])),
    ((4, 0x8301), '20 c1 81', lambda s: jsr(s['wide_game_spawn'])),
    (0xEE98, 'ac 4d 03 88', lambda s: jsr(s['wide_removed'])),
    # Asleep enemies (margin_freeze, its bit read by the code: an entry made ahead is marked so):
    # the objects' loop's call of an object's handler (bank 5, JSR $8174).
    ((5, 0x8083), '20 74 81', lambda s: jsr(s['wide_handler'])),
]
# The game's code the hack relies on: (place, length): the reset, the NMI's DMA, the far calls to
# banks 0 and 4 and their return, the play loop's wait, the route map's number drawing (bank 2).
CHECKS = [(0xC100, 0x10), (0xFF0E, 0x07), (0xE5B5, 0x05), (0xE5C9, 0x05), (0xE600, 0x15), (0xE614, 0x10),
          ((6, 0xB69F), 0x03), ((2, 0x99C0), 0x20)]
# The other widescreen options applied as components (their hooks cost nothing while off):
# (component, label, label_fr, hooks).
OPTIONS = []
# The aids: (component, label, label_fr, hooks).
AIDS = [
    # No slowdown: the NMI's OAM address write (LDA #$00 / STA $2003): the overclock first.
    ('no_slowdown', 'No slowdown', 'Sans ralentissements', [
        (0xFF09, 'a9 00 8d 03 20', lambda s: jsr(s['wide_clock'])),
    ]),
    # Smooth scrolling: the play loop's end (bank 6, JMP $B69F), its frame's work done.
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'D\u00e9filement liss\u00e9 (RAM du jeu)', [
        ((6, 0xB9D1), '4c 9f b6', lambda s: jmp(s['wide_smooth'])),
    ]),
    # Invincible, bytes only: the energy's loss ($C4F9, the one routine every hit and hurting
    # place goes through, eight callers) takes the game's own no-damage path (its test of $B4 made
    # a constant), and the kind that empties the energy at once (bank 5 $907F, LDA #$00 / STA $9F)
    # leaves it.
    ('invincible', 'Invincible', 'Invincible', [
        (0xC4F9, 'a5 b4 d0 0d', 'a9 01 d0 0d'),
        ((5, 0x907F), 'a9 00 85 9f', 'a9 00 ea ea'),
    ]),
    # Level select, on the game's own route map (bank 2): its new-game wait for Start (mode 0,
    # $9927) and its end-of-route choice (mode 1, $993E), both LDA $28 / AND: Select and the pad
    # change the route shown first; a new game's first route (bank 3 $AE52, LDA #0 / STA $10).
    ('level_select', 'Level select (on the route map: Select or Up/Down, Left/Right ten)',
     "Choix du niveau (sur la carte : Select ou Haut/Bas, Gauche/Droite dix)", [
        ((2, 0x9927), 'a5 28 29 08', lambda s: jsr(s['wide_pick0']) + bytes([NOP])),
        ((2, 0x993E), 'a5 28 29 03', lambda s: jsr(s['wide_pick1']) + bytes([NOP])),
        ((3, 0xAE52), 'a9 00 85 10', lambda s: jsr(s['wide_start_route']) + bytes([NOP])),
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
    code, sym = assemble(extra + list(BUILD[3]))
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF
    name, region, moved, _ = BUILD
    result = hackpack.Pack(name, code[:used], region=region, mappers=MAPPERS)

    def hook(group, place, original, new):
        original = bytes.fromhex(original)
        new = new_bytes(new, sym)
        new = new + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), place
        place = moved.get(place, place)
        if isinstance(place, tuple) and isinstance(place[0], tuple):
            place, original = place[0], bytes.fromhex(place[1])
        at = offset_of(place)
        assert data[at:at + len(original)] == original, f'{place}: not the expected bytes'
        group.hook(*pack_place(place), original, new)

    core = result.component('widescreen').group('core', label='Base', label_fr='Base')
    for place, length in CHECKS:
        core.check(*pack_place(moved.get(place, place)), length)
    for place, original, new in CORE_HOOKS:
        hook(core, place, original, new)
    margin = result.component('margin_enemies').group(
        'margin_enemies', label='Enemies in the margins', label_fr='Ennemis dans les marges')
    for place, original, new in HOOKS:
        hook(margin, place, original, new)
    for component, label, label_fr, places in OPTIONS + AIDS:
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
