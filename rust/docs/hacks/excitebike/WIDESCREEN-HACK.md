# Excitebike (Japan, USA): the widescreen hack

This document describes completely the modification of *Excitebike (Japan, USA)* that Zaxnes
ships as a built-in patch for the game's **advanced** widescreen mode. The appendices hold the new
code and the build script, which writes every hook after checking the bytes it replaces: with them
the ROM can be rebuilt identically.

The background of the margins is not the hack's work: Zaxnes' Excitebike margin decoder lays the
track out by running the game's own column routine in a sandbox (see
[`../../WIDESCREEN-EXTENSION.md`](../../WIDESCREEN-EXTENSION.md), section 4). In the **simple**
mode the ROM is not patched at all and the decoder alone widens the game; the advanced mode adds
this patch: the riders in the margins, made and removed at the wide view's edges, asleep past the
game's own places, and the options (no slowdown, smooth scrolling).

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Excitebike (Japan, USA) (En)*, NROM-128 (mapper 0), 16 KiB PRG mirrored at `$C000`, 8 KiB CHR |
| Source data (iNES header excluded) | CRC-32 `49AEB3A6` |
| Target data | CRC-32 `7112975E` (the hack's version in savestate headers; `tools/build.py` prints it), 56 KiB: the game's 16 KiB of PRG, a copy of them, a 16 KiB PRG bank added, the 8 KiB of CHR |
| Changes | hooks in both copies of the game's PRG (same size as what they replace); the new code in the added bank |
| Patch | `excitebike-widescreen.bps` (built by `tools/build.py`, kept in the private sources repository, not published), made against the data without header; the copy of the PRG and the CHR-ROM are copied from the player's ROM (BPS SourceCopy), so the patch carries only the hack's bytes |
| Zaxnes declaration | `builtin_patches.rs`: `advanced: true` (applied only in the advanced mode), `boot_window: Some((0x82, 0x00))`, `idle_loop: Some((0xC1D8, 0xC1E0))` |

The game has no free byte in its 16 KiB. The PRG is therefore laid out anew: the game, a copy of
it, then the hack's bank. NROM maps the first 32 KiB at `$8000-$FFFF`, so the copy keeps the
game's mirror at `$C000` (where its vectors are, and most of its calls go), and the game runs as
it was. The hack's bank is only seen through the extension's PRG window: Zaxnes opens it at
power-on and reset for this patch (the boot window): unlocked, the window showing the added bank
(bank 2, page 0) at `$5800-$5FFF`, and on to `$7FFF` (`$5007` bit 4; the game has no PRG-RAM
there). The data grows by two PRG banks; Zaxnes raises the PRG bank count of the player's header
accordingly when it applies the patch.

---

**Hack pack.** Zaxnes ships this hack as hack packs (`tools/build.py <rom> --pack <out.zxpk>`,
with `ZAXNES_TOOLS` set to Zaxnes' `rust/tools`; `docs/HACK-PACKS.md`, `WIDESCREEN-EXTENSION.md`
7.1): `excitebike-widescreen.zxpk`, NTSC, and `excitebike-europe-widescreen.zxpk`, the same for
PAL (Excitebike (Europe), data CRC-32 `8A0C7337`, has the same code at the same places: 17 bytes
differ, the race loop's order of calls at `$C9EB`-`$CA01` and the count of the wait before the
split at `$D17D`). The packs are format 2, written by Zaxnes' shared builder
(`hackpack.py`): NROM, and MMC1 and MMC3 for the ROM hacks that put the game on those mappers, each
hook a 16 KiB bank and a CPU address with the game's bytes it replaces, checked and applied by
Zaxnes; the ROM keeps its size (no bank added, nothing moved or copied). `src/wide.s` is assembled
with `-D PACK` for `$2000`: the zone fantôme, which Zaxnes shows to instruction fetches only from
power-on, the extension unlocked; its registers and RAM are at `$3000`-`$3FFF` (widescreen MMC5:
`$5000`-`$5FFF` stays the cartridge's), no window (`$5007` = `$02`). The code reads no data of its
own (the game's data reads at `$2000`-`$3FFF` reach the PPU; the columns' offsets are read from
the game, a rider's state is copied by unrolled code). The widescreen is in two groups: "core"
(Base: the settings, in the NMI) and "riders" (Riders in the margins, needing it: the columns,
where riders are made and removed, the asleep riders), with checks of the game's code the hack
relies on: the routine that hides a column, the columns' offsets and the game's places for a new
rider (`$E4AD`, `$D8DC`, `$D8DF`). The smooth scrolling is a component of its own
(`smooth_scroll`, its hook applied with or without the widescreen). Europe's race loop calls the
riders' drawing six bytes earlier (`$C9ED`, it calls `$E4C8` and `$DEE2` after the riders): its
pack takes that hook there, every other at the same place. Over the 68 ROMs of the
game in a GoodNES-style set (the Japanese and American, European, Virtual Console, Switch Online,
GameCube and PlayChoice-10 dumps, translations and ROM hacks), 63 take a whole pack; the others
are the VS. System versions and two Polish translations combined with a ROM hack. 3000 frames of
each with scripted inputs (a race of selection A) play as without the pack. The game has no
testing aid. The BPS patch described here is kept to compare.

## 2. What the game does, and what changes

Everything runs in the NMI (`$C23B`); the main loop (`$C1D8`) draws random numbers (`$D326`, a
shift register over `$18-$1F`) while it waits for the next one.

The riders are 4 slots (0 the player): active `$A8,X`, x on its page `$80,X`, the page `$84,X`
(1 the screen, 0 left of it, 2 right of it: the rider's 16-bit x relative to the screen is
`($84 - 1) * 256 + $80`), y `$8C,X`. The game moves them with the screen (`$9A7A`), makes them
appear at an edge (`$9AE3`: x `$A0` on page 0, 96 pixels left of the screen, or `$40` on page 2,
64 right of it) and removes them some 112 to 144 pixels past an edge (`$E47A`: x `$70-$8F` off
the screen's page). Each rider is drawn as 3 columns of 3 sprites (`$E17F`, `sub_D1C7`: 8-bit x)
from its OAM place (`$D8C0`: `$0204`, `$0228`, `$024C`, `$0270`); then `$E456` works out the page
of each column (`$02-$04`: the rider's, one more for a column past the end of its page) and
`sub_E49B` hides (y `$F8`, `sub_E4AD`) every column whose page is not the screen's.

| Part | The game | The hack |
|---|---|---|
| NMI (`$C24B`) | | the extension's settings each frame: `$5003 = min($5002, 248)`, extents 0 (the decoder draws the background), `$5007 = $12` (sprites free of the extents, window to `$7FFF`), `$5006` = 255 with the option "No slowdown" else 0 |
| a rider's columns off the screen (`JSR sub_E49B` at `$E492`, X the rider) | hides them | with the option "Riders in the margins" and a margin: a column within the wide view (`-M-8 < x < 256+M`, x = (page - 1) * 256 + `$80` + 8 x its column) keeps its sprites, the high byte of its x (page - 1) written to `$5100` + each of its three sprites' OAM offset; any other is hidden as the game does (`sub_E4AD`); an asleep rider's 9 sprites take the grey flag (`$5101 + 4n`) with the option; a rider just removed, or the option off: the game's own routine |
| a rider off the screen removed (`$E470`, `LDA $80,X / CMP #$70 / BCC`) | page 0 below `$90` (x < -112), page 2 from `$70` (x >= 368) | the same without the option or a margin; with them past the wide view: page 0 below `max(min($90, 216 - M), 8)` (x < -M-40, at most -248), page 2 from `max($70, min(M + $30, $F8))` (x >= 256+M+48, at most 504): the page never wraps to `$FF` or 3, which the game would take for the screen |
| a rider made (`JSR $DAE3` at `$DADC`, X the rider, Y its lane) | at x `$A0` on page 0 (-96, the rider faster than the player, speed 4) or `$40` on page 2 (320, the player faster, speed 0), its column of the track `$E0` + `$ED` / + `$21` | the game's own, then with the option "Edge spawns" past the wide view's edge when that is farther: left `min(M - 72, 136)` more (x -M-24, at least -232), right `min(M, 208) - 64` more (x 256+M, at most 464), its column of the track moved as far (8 pixels a column); with "Riders asleep" it falls asleep at once, its state saved as the game made it |
| before the riders are drawn (`JSR $E17F` at `$C9F3`, Europe `$C9ED`) | | with "Riders asleep": an awake rider past where the game removes one (page 0 below `$90`, page 2 from `$70`) falls asleep, its state saved; an asleep one back between the game's places (page 0 from `$A0`, the screen, page 2 up to `$40`) wakes; an asleep one gets its saved state back: every table of four the game keeps for a rider but its x, page, column of the track and its phase (`$80`, `$84`, `$E0`, `$64`), the frame's pixels and fraction (`$60`, `$0394`), the x of its extra sprites (`$0390`) and whether it races (`$A8`) |
| the race's camera move (`JSR $DA6A` at `$DA3B`) | `$4D:$12 += $60` | the game's, then with "Smooth scrolling" the camera reported (below) |

M is the margin of the frame (`WV_M`, at most 248). With M = 0 every column off the screen is
hidden, the riders are made and removed at the game's places and none falls asleep, as the game
does.

**The riders' places.** The game keeps a rider alive from -112 to 367 (x relative to the screen)
and runs all of it there, off the screen too: its speed, its jumps, the track under it. The track
it knows is a ring of 64 columns of 8 pixels in RAM (`$0400`-`$057F`, `($03),Y` with Y = `$E0,X`),
drawn about 19 columns past the screen's right edge: from some -100 to 408. With the riders in the
margins they are removed past the wide view instead; a rider past the game's own places would run
on a track the game does not hold (the ring's other side), so with "Riders asleep" on (off by default) it is **asleep** there:
drawn, not run, its whole state held as it was but its move, which the game makes from its speed
(`$9A7A`: x += own pixels - the player's), until it comes back between the game's places. A rider
the game makes is made as fast as the game makes it (speed 4 from the left, 0 from the right); made
at a wide edge it comes at that speed to the game's place and wakes as the game would have made it
there (its state is the game's new rider's, its column of the track kept by the game's own
`$E70B`). A rider gone on past where the game removes it keeps the speed it had and wakes if it
comes back. Off ("Riders asleep" off, the default) they run in the margins, the terrain past the ring wrong.

**Collisions.** The game tests two riders against each other only when both are on the screen's
page (`$9FD7`, `$8F96`: page 1), so the riders of the margins never collide with anything and the
8-bit x the tests take stays on one page: nothing to widen.

**The smooth scrolling.** Everything runs in the NMI; the race's camera moves by the player's
pixels of the frame (`$9A6A`: `$4D:$12 += $60`, `$60` = his speed `$94` + the carry of his fraction
`$0394 += $90`), and the split under the status bar (`$D19B`, after sprite 0) writes it for the
picture of the same frame. The hack follows the 512-pixel scroll in 16 bits and reports it right
after the move with the player's fraction `$0394` (the camera moves as far as he does each frame),
status 3 (across, fraction): the camera of the picture the frame draws.

**The random numbers.** The game draws one random number for every turn of its main loop, while
it waits for the next frame: how many it draws depends on how long the frame's work took. The
hack's code adds some cycles to the NMI (a few hundred while a rider sleeps), which changes that count now and then: the same
inputs do not give the same race as on the console (the rivals' choices), though the race goes on
as the game's own (checked: with the hack and without margins, only the random generator's bytes
and what they decide differ from the original after the same inputs). The emulator's margin
decoder alone changes nothing: with or without margins the original ROM's RAM is the same.

## 3. Variables (extension RAM)

`WV_M $5200` margin, `WV_T0 $5201` scratch, `WV_COLUMN $5202` the rider's column at hand,
`WV_RIDER $5203` the rider, `WV_RIDERS $5204` the riders in the margins (option and margin),
`WV_FREEZE $5205` and `WV_TINT $5206` asleep and grey, `WV_THR_L $5207` / `WV_THR_R $5208` the
removal places, `WV_SPAWN_L $5209` / `WV_SPAWN_R $520A` how much farther a rider is made,
`WV_CAM_LO`/`HI $520B-$520C` the camera in 16 bits, `WV_CAM_X`/`NT $520D-$520E` the scroll of the
last report, `WV_ASLEEP $5210 + rider`, `WV_SNAP $5300 + 4 i + rider` the asleep riders' state (45
tables). In the pack the same at `$3200` up. The code is at `$5800`-`$7FFF` (the window).

## 4. Hooks

Each is checked against the bytes it replaces, in both copies of the game (`$8000 + offset` and
`$C000 + offset`); NOP (`$EA`) fill to the original length.

| Address | Replaces | With |
|---|---|---|
| `$C24B` | `LDA #$00 / STA $2003` (NMI) | `JSR wide_nmi` |
| `$E492` | `JSR sub_E49B` | `JSR wide_rider_columns` |
| `$DADC` | `JSR $DAE3` (a rider made) | `JSR wide_make_rider` |
| `$C9F3` (Europe `$C9ED`) | `JSR $E17F` (the riders drawn) | `JSR wide_riders_asleep` |
| `$E470` | `LDA $80,X / CMP #$70 / BCC` | `JSR wide_removed` / NOP x3 |
| `$DA3B` | `JSR $DA6A` (the camera moves) | `JSR wide_camera` (component `smooth_scroll`) |

## 5. Options

Zaxnes writes their bits at `$500A` every frame (the game's hacks screen, "Advanced mode" on).

| Bit | Key | Label | Default | Effect |
|---|---|---|---|---|
| 0 | `margin_enemies` | Riders in the margins / Pilotes dans les marges | on | the riders shown in the margins and removed past them; off, the game's hiding and places |
| 2 | `no_slowdown` | No slowdown / Sans ralentissements | on | `$5006 = 255`: no lag frame; with Zaxnes' yield (`idle_loop`), a frame that does not need it costs nothing more |
| 3 | `smooth_scroll` | Smooth scrolling (from game RAM) / Défilement lissé (RAM du jeu) | off | the camera reported to Zaxnes (`$57F0`-`$57F3`), a component of its own |
| 5 | `margin_freeze` | Riders asleep in the margins / Pilotes figés dans les marges | off | a rider past the game's places drawn, not run, until it comes back between them |
| 6 | `margin_freeze_tint` | Asleep riders in grey / Pilotes figés en gris | off | their sprites drawn in the extension's grey tint |
| 8 (`$501D` bit 0) | `margin_edge_spawns` | Enemy generators pushed to the widescreen edge / Générateurs d'ennemis repoussés au bord de l'écran élargi | on | the riders made at the wide view's edges when those are farther than the game's places |

The options of the other widescreen hacks that do not apply here: the player's attacks limited to
4:3 (`<hero>_attacks_4_3`): the player's bike never leaves the original screen (the camera follows
it) and the only hits are two riders' wheels touching, which the game tests on the screen only;
`invincible`: no damage nor lives (a crash or the engine's heat costs time only); `level_select`:
the game has its own track select; `margin_reserve` and `margin_freeze_slotless`: three rival
slots, a rider being made only into a free one, nothing waiting outside them.

Measured: the original game did not lag in a Selection B race (three rivals) of 2,500 frames
(`$3F`, counted each NMI, went up once a frame); the option is there for the rest of the game.

Checked (headless probe `probes/zz_excitebike_probe.rs`, a Selection B race, A held then released
in turns, 3000 frames): riders off, made at x -96 / 320 and kept within -113 / 373 at every margin;
on, at margin 64 the same places (the wide view does not reach them); at 128 made at -152 / 384,
asleep, waking at the game's places, kept within -170 / 434; at 248 made at -232 / 464, within
-250 / 505; 9 grey sprites for each asleep rider. Awake (6000 frames, three input scripts, margin
248) within -250 / 509. Smooth scrolling: the camera reported matches the scroll the PPU draws on
every frame of the race (345 of 345), 3.125 pixels a frame at full speed in steady steps.

## 6. Building

Requirements: cc65 (ca65, ld65; run through WSL when not on the PATH), Python 3, the source ROM.

```
python -I tools/build.py "Excitebike (Japan, USA) (En).nes" build/excitebikewide.bps
python -I tools/make_doc.py <zaxnes_zxpksources>/docs/hacks/excitebike/WIDESCREEN-HACK.md
```

`build.py` assembles `src/wide.s` for `$5800` (a 16 KiB bank, `$FF` fill), writes the hooks into
both copies of the game's PRG (checked), the target data (PRG, its copy, the bank, CHR),
`build/excitebikewide.nes` (header with 3 PRG banks) and the BPS patch (`make_bps.py`: SourceRead,
SourceCopy for the copy and the moved CHR, TargetRead, TargetCopy for runs of one value).
`WIDE_SKIP=<hex addresses>` leaves hooks out, for testing. `make_doc.py` writes this document
from `tools/doc_body.md` and the sources.

## 7. Limits

* Past a margin of 208 the riders are made and removed inside the view's edges (at most 232
  pixels left of the screen and 208 right of it, removed past 248 / 248): the rider's page must
  stay 0 or 2, which the game reads as "off the screen" (the page `$FF` or 3 would be the screen's
  to its collisions and its hiding).
* A rider made at a wide edge reaches the original screen later than the game's would (it comes
  from farther, as fast as the game's new rider): the game decides at random when a rider comes,
  nothing is timed to the screen's edge.
* The rider the track makes at its pieces `$30` (`$DBC4`, rider 3, standing in lane 1, `$03A8`) is
  made at the game's place and removed by the game's own rule as soon as it is off the screen
  (page 2, or 22 pixels past the left edge): it pops in and out in a margin wider than 64.
* With "Riders asleep" off, a rider in a margin past the track the game holds (left of about -100,
  right of 408) runs on the ring's other side: its jumps there are not the track's.
* The few sprites a rider has besides its bike (`$A26A`, at the x `$0390,X` keeps) are left as
  the game draws them (on the screen only).
* The races do not repeat the console's for the same inputs (see the random numbers above).

## Appendices

### A. `src/wide.s`

```asm
; Excitebike (Japan, USA): the widescreen hack (Zaxnes, advanced mode).
;
; This code is a 16 KiB PRG bank added after the game's 16 KiB and a copy of them (the game's
; NROM-128 PRG is mirrored at $C000: the copy keeps it so with 48 KiB); the widescreen extension's
; PRG window shows it at $5800-$7FFF ($5007 bit 4), Zaxnes opening it at power-on (the patch's
; boot window: bank 2, page 0). The game reaches this code through hooks in its own, written into
; both copies (tools/build.py). The background of the margins is not the hack's work: Zaxnes'
; margin decoder draws it.
;
; In a Zaxnes hack pack (-D PACK) the code is assembled for $2000 instead: the zone fantôme, which
; Zaxnes shows to instruction fetches only from power-on, the extension unlocked; the game's data
; reads there still reach the PPU, so the code reads no data of its own. Its registers and RAM are
; at $3000-$3FFF, which the zone holds for its own instructions (widescreen MMC5: $5000-$5FFF stays
; the cartridge's), and no window is opened. Excitebike (Europe) has the same code at the same
; places.
;
;  * the riders past the screen's edges show in the margins: the game keeps them up to some 112
;    pixels past an edge and hides their sprites there; the hack gives a column of their sprites
;    within the wide view the high byte of its x instead (option "Riders in the margins");
;  * with that option, the riders are removed past the wide view's edges, not the game's places,
;    and (option "Riders at the wide edges") made at the wide view's edges when they are farther
;    than the game's places (96 pixels left of the screen, 64 right of it);
;  * option "Riders asleep in the margins": a rider past the game's own places (made at a wide
;    edge, or gone on past where the game removes it) is drawn, not run, its state held as it was,
;    only carried at its speed, until it comes back between the game's places; option: drawn grey;
;  * option: smooth scrolling (the camera reported to Zaxnes, a component of its own);
;  * option: no slowdown.
;
; With a margin of 0 every routine does what the code it replaces does.

; ---------------------------------------------------------------------------- ;
; The widescreen extension (see Zaxnes, docs/WIDESCREEN-EXTENSION.md).

.ifdef PACK
EXT             = $3000         ; the extension's registers and RAM, in the zone fantôme
.else
EXT             = $5000
.endif
WIDE_HOST       = EXT + $002    ; R: the margin the host offers
WIDE_REQ        = EXT + $003    ; W: the margin asked for
WIDE_LEFT       = EXT + $004    ; nametable columns shown left of the screen
WIDE_RIGHT      = EXT + $005    ; and right of it
WIDE_OVERCLOCK  = EXT + $006    ; extra scanlines of CPU time per frame
WIDE_LAYOUT     = EXT + $007    ; bit 1 sprites free of the extents, bit 4 window to $7FFF
WIDE_OPTIONS    = EXT + $00A    ; R: the options the player turned on (bits 0-7)
WIDE_OPTIONS2   = EXT + $01D    ; R: their bits 8-15
WIDE_SPRHI      = EXT + $100    ; + 4 n: high byte of the x of sprite n, for the next OAM DMA;
                                ; + 4 n + 1: its flags (bit 0 the "asleep" tint, grey)
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling (+1 x, +2 x high,
                                ; +3 its fraction; the status last)

MAX_MARGIN      = 248           ; the most the extension shows sprites in

; Extension RAM (EXT + $200 to EXT + $7EF; in the BPS build $5800 up is the window).
WV_M            = EXT + $200    ; margin of this frame
WV_T0           = EXT + $201    ; scratch
WV_COLUMN       = EXT + $202    ; the rider's sprite column at hand
WV_RIDER        = EXT + $203    ; the rider at hand
WV_RIDERS       = EXT + $204    ; non-zero: the riders in the margins (option, and a margin)
WV_FREEZE       = EXT + $205    ; non-zero: riders asleep past the game's places
WV_TINT         = EXT + $206    ; 1: asleep riders grey
WV_THR_L        = EXT + $207    ; removal: page 0 below this x (the game's $90)
WV_THR_R        = EXT + $208    ; page 2 from this x on (the game's $70)
WV_SPAWN_L      = EXT + $209    ; how much farther left a rider is made (0: the game's place)
WV_SPAWN_R      = EXT + $20A    ; and right
WV_CAM_LO       = EXT + $20B    ; the smooth scrolling: the camera, 16 bits
WV_CAM_HI       = EXT + $20C
WV_CAM_X        = EXT + $20D    ; the scroll of the last report ($12, $4D bit 0)
WV_CAM_NT       = EXT + $20E
WV_ASLEEP       = EXT + $210    ; + rider: 1 while it is asleep
WV_SNAP         = EXT + $300    ; + 4 i + rider: its state while asleep (RIDER_STATE's i)

; The game.
OAM_POINTER     = $00           ; the column's sprites (sub_E4AD: $07 + its offset, page 2)
RIDER_PAGES     = $02           ; the page of each of the rider's 3 sprite columns ($02-$04):
                                ; 1 on the screen, 0 left of it, 2 right of it
RIDER_OAM       = $07           ; the rider's first sprite in the OAM page ($0200)
SCROLL_X        = $12           ; the track's scroll across
SCROLL_NT       = $4D           ; and its nametable (bit 0)
RIDER_X_LO      = $80           ; + rider: its x on its page
RIDER_PAGE      = $84           ; + rider: its page (rider 0 the player)
RIDER_ACTIVE    = $A8           ; + rider: non-zero while it races
RIDER_COLUMN    = $E0           ; + rider: its column of the track's ring (64)
PLAYER_FRACTION = $0394         ; the player's x fraction (the camera moves as far as he does)
OAM             = $0200

; Places of the game.
HIDE_COLUMN     = $E4AD         ; hides the rider's sprite column Y
HIDE_COLUMNS    = $E49B         ; hides the rider's columns off the screen
COLUMN_OFFSETS  = $D8DC         ; + column: the column's first sprite from the rider's (0, 12, 24)
MAKE_RIDER      = $DAE3         ; makes rider X at its page's place (Y its lane)
MOVE_CAMERA     = $DA6A         ; the camera moves as far as the player
DRAW_RIDERS     = $E17F         ; draws the riders

; The game's places for a rider (x on its page): made at $A0 on page 0 (96 pixels left of the
; screen) or $40 on page 2 (64 right of it); removed below $90 on page 0, from $70 on page 2.
GAME_LEFT       = $A0
GAME_RIGHT      = $40
GAME_THR_L      = $90
GAME_THR_R      = $70

; The options ($500A, $501D).
OPT_RIDERS      = $01
OPT_NO_SLOWDOWN = $04
OPT_SMOOTH      = $08
OPT_FREEZE      = $20
OPT_TINT        = $40
OPT2_EDGE       = $01           ; $501D bit 0: option bit 8
NO_SLOWDOWN_LINES = 255

; The layout: sprites free of the extents; in the BPS build the window on over $6000-$7FFF too.
.ifdef PACK
WIDE_LAYOUT_SET = $02
.else
WIDE_LAYOUT_SET = $12
.endif

; A rider's state: every table of four (one per rider) the game keeps, but what moves it (x,
; page, column of the track and its phase, the pixels of the frame, the fraction, the x of its
; extra sprites) and whether it races. `which` 0 saves rider X's, 1 puts it back.
.macro VAR base, i, which
.if which = 0
    LDA     base,x
    STA     WV_SNAP + 4 * i,x
.else
    LDA     WV_SNAP + 4 * i,x
    STA     base,x
.endif
.endmacro

.macro RIDER_STATE which
    VAR     $58, 0, which
    VAR     $5C, 1, which
    VAR     $68, 2, which
    VAR     $6C, 3, which
    VAR     $70, 4, which
    VAR     $74, 5, which
    VAR     $78, 6, which
    VAR     $7C, 7, which
    VAR     $8C, 8, which
    VAR     $90, 9, which
    VAR     $94, 10, which
    VAR     $98, 11, which
    VAR     $9C, 12, which
    VAR     $A0, 13, which
    VAR     $A4, 14, which
    VAR     $AC, 15, which
    VAR     $B0, 16, which
    VAR     $B4, 17, which
    VAR     $B8, 18, which
    VAR     $BC, 19, which
    VAR     $C0, 20, which
    VAR     $C4, 21, which
    VAR     $C8, 22, which
    VAR     $CC, 23, which
    VAR     $D0, 24, which
    VAR     $D4, 25, which
    VAR     $D8, 26, which
    VAR     $DC, 27, which
    VAR     $E4, 28, which
    VAR     $0360, 29, which
    VAR     $0364, 30, which
    VAR     $0368, 31, which
    VAR     $036C, 32, which
    VAR     $0370, 33, which
    VAR     $0374, 34, which
    VAR     $0378, 35, which
    VAR     $037C, 36, which
    VAR     $0380, 37, which
    VAR     $0384, 38, which
    VAR     $0388, 39, which
    VAR     $038C, 40, which
    VAR     $0398, 41, which
    VAR     $039C, 42, which
    VAR     $03E0, 43, which
    VAR     $03E4, 44, which
.endmacro

.segment "CODE"
.ifdef PACK
.org $2000
.endif

; ---------------------------------------------------------------------------- ;
; NMI ($C24B, in place of LDA #$00 / STA $2003): the extension's settings for the frame, and the
; riders' places for the frame's margin.
wide_nmi:
    LDA     WIDE_HOST
    CMP     #MAX_MARGIN
    BCC     @margin
    LDA     #MAX_MARGIN
@margin:
    STA     WV_M
    STA     WIDE_REQ
    LDA     #$00                        ; no nametable columns: the decoder draws the background
    STA     WIDE_LEFT
    STA     WIDE_RIGHT
    LDA     #WIDE_LAYOUT_SET            ; sprites free of those extents
    STA     WIDE_LAYOUT
    LDA     WIDE_OPTIONS                ; no slowdown (option bit 2)
    AND     #OPT_NO_SLOWDOWN
    BEQ     @overclock
    LDA     #NO_SLOWDOWN_LINES
@overclock:
    STA     WIDE_OVERCLOCK
    ; The riders' places: the game's, unless the riders live in the margins.
    LDA     #GAME_THR_L
    STA     WV_THR_L
    LDA     #GAME_THR_R
    STA     WV_THR_R
    LDA     #$00
    STA     WV_SPAWN_L
    STA     WV_SPAWN_R
    STA     WV_FREEZE
    STA     WV_TINT
    LDA     WV_M
    BEQ     @riders
    LDA     WIDE_OPTIONS
    AND     #OPT_RIDERS
@riders:
    STA     WV_RIDERS
    BEQ     @done
    LDA     WIDE_OPTIONS                ; asleep past the game's places, grey
    AND     #OPT_FREEZE
    STA     WV_FREEZE
    BEQ     @removal
    LDA     WIDE_OPTIONS
    AND     #OPT_TINT
    BEQ     @removal
    LDA     #$01
    STA     WV_TINT
@removal:
    ; Removed past the wide view: page 0 below max(min($90, 216 - M), 8) (x -M-40, at most -248),
    ; page 2 from max($70, min(M + $30, $F8)) (x 256+M+48, at most 504).
    LDA     #216
    SEC
    SBC     WV_M
    BCC     @left_floor
    CMP     #$08
    BCS     @left_cap
@left_floor:
    LDA     #$08
@left_cap:
    CMP     #GAME_THR_L
    BCC     @left
    LDA     #GAME_THR_L
@left:
    STA     WV_THR_L
    LDA     WV_M
    CMP     #$F8 - $30
    BCC     @right_add
    LDA     #$F8
    BNE     @right_floor
@right_add:
    ADC     #$30
@right_floor:
    CMP     #GAME_THR_R
    BCS     @right
    LDA     #GAME_THR_R
@right:
    STA     WV_THR_R
    ; Made at the wide edges (option bit 8) when they are past the game's places: left
    ; min(M - 72, 136) farther (x -M-24, at least -232), right min(M, 208) - 64 farther (x 256+M).
    LDA     WIDE_OPTIONS2
    AND     #OPT2_EDGE
    BEQ     @done
    LDA     WV_M
    SEC
    SBC     #72
    BCC     @spawn_right
    BEQ     @spawn_right
    CMP     #136
    BCC     @spawn_left
    LDA     #136
@spawn_left:
    STA     WV_SPAWN_L
@spawn_right:
    LDA     WV_M
    CMP     #208
    BCC     @spawn_right_cap
    LDA     #208
@spawn_right_cap:
    SEC
    SBC     #64
    BCC     @done
    STA     WV_SPAWN_R
@done:
    LDA     #$00
    STA     $2003
    RTS

; ---------------------------------------------------------------------------- ;
; A rider made ($DADC, in place of JSR $DAE3; X the rider, Y its lane): the game's own, then, its
; place past the wide view's edge when that is farther, moved there (its column of the track as
; far), asleep with the option until it comes to the game's place.
wide_make_rider:
    JSR     MAKE_RIDER
    LDA     RIDER_ACTIVE,x
    BEQ     @done                       ; the game did not make it (a ramp at its place)
    LDA     RIDER_PAGE,x
    BNE     @right
    LDA     WV_SPAWN_L                  ; left: d pixels farther
    BEQ     @done
    STA     WV_T0
    LDA     RIDER_X_LO,x
    SEC
    SBC     WV_T0
    STA     RIDER_X_LO,x
    LDA     WV_T0                       ; d / 8 columns behind
    LSR
    LSR
    LSR
    STA     WV_T0
    LDA     RIDER_COLUMN,x
    SEC
    SBC     WV_T0
    JMP     @moved
@right:
    LDA     WV_SPAWN_R                  ; right: d pixels farther
    BEQ     @done
    STA     WV_T0
    LDA     RIDER_X_LO,x
    CLC
    ADC     WV_T0
    STA     RIDER_X_LO,x
    LDA     WV_T0
    LSR
    LSR
    LSR
    CLC
    ADC     RIDER_COLUMN,x
@moved:
    AND     #$3F
    STA     RIDER_COLUMN,x
    LDA     WV_FREEZE
    BEQ     @done
    LDA     #$01                        ; asleep, its state as the game made it
    STA     WV_ASLEEP,x
    JSR     wide_save_state
@done:
    RTS

; ---------------------------------------------------------------------------- ;
; Before the riders are drawn ($C9F3, in place of JSR $E17F): each rider past the game's places
; falls asleep (its state saved), each asleep one back between them wakes; an asleep rider gets
; its state back, the AI's and the game's work of the frame undone (but its move).
wide_riders_asleep:
    LDX     #$03
@rider:
    LDA     RIDER_ACTIVE,x
    BEQ     @awake
    LDA     WV_FREEZE
    BEQ     @awake
    LDA     WV_ASLEEP,x
    BEQ     @falls
    LDA     RIDER_PAGE,x                ; asleep: back between the game's places?
    CMP     #$01
    BEQ     @awake
    BCS     @asleep_right
    LDA     RIDER_X_LO,x
    CMP     #GAME_LEFT
    BCS     @awake
    BCC     @restore
@asleep_right:
    LDA     RIDER_X_LO,x
    CMP     #GAME_RIGHT + 1
    BCC     @awake
@restore:
    JSR     wide_load_state
    JMP     @next
@falls:
    LDA     RIDER_PAGE,x                ; awake: past where the game removes a rider?
    CMP     #$01
    BEQ     @next
    BCS     @falls_right
    LDA     RIDER_X_LO,x
    CMP     #GAME_THR_L
    BCS     @next
    BCC     @sleep
@falls_right:
    LDA     RIDER_X_LO,x
    CMP     #GAME_THR_R
    BCC     @next
@sleep:
    LDA     #$01
    STA     WV_ASLEEP,x
    JSR     wide_save_state
    JMP     @next
@awake:
    LDA     #$00
    STA     WV_ASLEEP,x
@next:
    DEX
    BNE     @rider
    JMP     DRAW_RIDERS

; Rider X's state saved while it falls asleep, and put back while it sleeps.
wide_save_state:
    RIDER_STATE 0
    RTS

wide_load_state:
    RIDER_STATE 1
    RTS

; ---------------------------------------------------------------------------- ;
; A rider off the screen removed? ($E470, in place of LDA $80,X / CMP #$70 / BCC; X the rider,
; its page 0 or 2): A for the game's next CMP #$90 / BCS kept: below $90 removed, else kept.
; The game: removed from $70 to $8F; with the riders in the margins past the wide view.
wide_removed:
    LDA     WV_RIDERS
    BNE     @wide
    LDA     RIDER_X_LO,x
    CMP     #GAME_THR_R
    BCS     @done
@kept:
    LDA     #$FF
@done:
    RTS
@wide:
    LDA     RIDER_PAGE,x
    BNE     @right
    LDA     RIDER_X_LO,x                ; page 0: removed below the left place
    CMP     WV_THR_L
    BCS     @kept
@removed:
    LDA     #$00
    RTS
@right:
    LDA     RIDER_X_LO,x                ; page 2: removed from the right place on
    CMP     WV_THR_R
    BCS     @removed
    BCC     @kept

; ---------------------------------------------------------------------------- ;
; The riders' sprite columns past the screen ($E492, in place of JSR sub_E49B; X the rider): the
; game hides each column whose page is not the screen's; within the wide view the hack shows it,
; the high byte of its x (WIDE_SPRHI + its sprites' OAM offsets) as its page says (page - 1). An
; asleep rider's sprites take the grey tint with the option.
wide_rider_columns:
    LDA     WV_RIDERS
    BEQ     @game
    LDA     RIDER_ACTIVE,x
    BNE     @riders
@game:
    JMP     HIDE_COLUMNS                ; the riders in the margins off, or a rider just removed
@riders:
    LDA     WV_TINT
    BEQ     @columns
    LDA     WV_ASLEEP,x
    BEQ     @columns
    TXA                                 ; grey: its 9 sprites' flags
    PHA
    LDX     RIDER_OAM
    LDA     #$01
    LDY     #$09
@tint:
    STA     WIDE_SPRHI + 1,x
    INX
    INX
    INX
    INX
    DEY
    BNE     @tint
    PLA
    TAX
@columns:
    LDY     #$00
@column:
    STY     WV_COLUMN
    LDA     RIDER_PAGES,y
    LSR
    BCS     @next                       ; on the screen: as the game has it
    TYA                                 ; the column's x on its page: the rider's + 8 per column
    ASL
    ASL
    ASL
    CLC
    ADC     RIDER_X_LO,x
    STA     WV_T0
    LDA     RIDER_PAGES,y               ; its x's high byte: page - 1
    SEC
    SBC     #$01
    STX     WV_RIDER
    LDY     WV_T0
    JSR     wide_x_shown
    LDX     WV_RIDER
    LDY     WV_COLUMN
    BCC     @hide
    LDA     RIDER_PAGES,y               ; shown: its 3 sprites take the high byte
    SEC
    SBC     #$01
    STA     WV_T0
    TXA
    PHA
    LDA     RIDER_OAM
    CLC
    ADC     COLUMN_OFFSETS,y
    TAX
    LDA     WV_T0
    STA     WIDE_SPRHI,x
    STA     WIDE_SPRHI+4,x
    STA     WIDE_SPRHI+8,x
    PLA
    TAX
    JMP     @next
@hide:
    TXA
    PHA
    JSR     HIDE_COLUMN                 ; as sub_E49B does
    PLA
    TAX
@next:
    LDY     WV_COLUMN
    INY
    CPY     #$03
    BCC     @column
    RTS

; C set when the 16-bit x A:Y (high:low) of a sprite (8 pixels wide) is within the wide view:
; -M-8 < x < 256+M.
wide_x_shown:
    CMP     #$00
    BEQ     @shown
    CMP     #$01
    BEQ     @right
    CMP     #$FF
    BNE     @hidden
    LDA     WV_M
    BEQ     @hidden
    TYA
    CLC
    ADC     #$08
    BCS     @shown
    ADC     WV_M
    BCS     @shown
    BCC     @hidden
@right:
    CPY     WV_M
    BCC     @shown
@hidden:
    CLC
    RTS
@shown:
    SEC
    RTS

; ---------------------------------------------------------------------------- ;
; Smooth scrolling (the component smooth_scroll, option bit 3; applied with or without the
; widescreen): the race's camera move ($DA3B, in place of JSR $DA6A) reports the camera to
; Zaxnes, the scroll $4D:$12 (512 pixels) followed in 16 bits, its fraction the player's ($0394:
; the camera moves as far as he does each frame).
wide_camera:
    JSR     MOVE_CAMERA
    LDA     WIDE_OPTIONS
    AND     #OPT_SMOOTH
    BEQ     @done
    LDA     SCROLL_X                    ; the move since the last report, -256 to 255
    SEC
    SBC     WV_CAM_X
    STA     WV_T0
    LDA     SCROLL_NT
    SBC     WV_CAM_NT
    AND     #$01
    BEQ     @forward
    LDA     #$FF
@forward:
    TAY
    LDA     WV_CAM_LO
    CLC
    ADC     WV_T0
    STA     WV_CAM_LO
    TYA
    ADC     WV_CAM_HI
    STA     WV_CAM_HI
    LDA     SCROLL_X
    STA     WV_CAM_X
    LDA     SCROLL_NT
    STA     WV_CAM_NT
    LDA     WV_CAM_LO
    STA     REPORT + 1
    LDA     WV_CAM_HI
    STA     REPORT + 2
    LDA     PLAYER_FRACTION
    STA     REPORT + 3
    LDA     #$03
    STA     REPORT
@done:
    RTS

wide_end:
.ifdef PACK
.assert wide_end <= $3000, error, "widescreen code past the zone's code half"
.else
.assert wide_end <= $8000, error, "widescreen code past the window"
.endif
```

### B. `tools/build.py`

```python
"""Builds the Excitebike (Japan, USA) widescreen hack (advanced mode) and its BPS patch.

Usage: python -I tools/build.py <Excitebike (Japan, USA) (En).nes> [out.bps]
       python -I tools/build.py <Excitebike (Japan, USA) (En) or (Europe).nes> --pack <out.zxpk>

1. Assembles src/wide.s (ca65 + ld65, run through WSL when not on the PATH) for $5800: a 16 KiB
   PRG bank, which the widescreen extension's PRG window shows at $5800-$7FFF (Zaxnes opens it at
   power-on for this patch: the game has no free byte left for the code that would).
2. Lays the PRG out as the game's 16 KiB, a copy of them, then that bank: NROM maps the first
   32 KiB at $8000-$FFFF, so the copy keeps the game's mirror at $C000 (its vectors, most of its
   calls), and the bank is only seen through the window.
3. Writes the hooks into both copies of the game, each checked against the bytes it replaces.
4. Writes build/excitebikewide.nes (header: 3 PRG banks) and, if asked, the BPS patch (data
   without iNES header; the copy and the CHR-ROM are copied from the player's ROM).

With --pack, a Zaxnes hack pack, format 2, instead, written by Zaxnes' shared builder
(tools/hackpack.py of Zaxnes, its folder in the environment variable ZAXNES_TOOLS): NROM, and the
ROM hacks that put the game on MMC1 or MMC3, each hook a 16 KiB bank and a CPU address, the
widescreen in two groups ("core", Base: the settings; "riders", needing it: the riders in the
margins) with checks of the game's code the hack relies on; src/wide.s assembled with PACK for
$2000, the zone fantôme, which Zaxnes shows to instruction fetches from power-on, the extension
unlocked; the hooks as offsets in the PRG-ROM, the ROM keeping its size. The game's 16 KiB stay as
they are (NROM mirrors them at $C000 itself); it has no testing aid. Excitebike (Europe), the same
code at the same places, gets the same pack for PAL.
"""

import os
import shutil
import subprocess
import sys
import zlib

SOURCE_CRC = 0x49AEB3A6
EUROPE = 0x8A0C7337
PRG_SIZE = 0x4000
CHR_SIZE = 0x2000
BANK_SIZE = 0x4000
CODE_START = 0x5800
PACK_START = 0x2000             # the pack's code: the zone fantôme, below the extension at $3000
PACK_SIZE = 0x1000

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

NOP = 0xEA
# The race loop's call of the riders' drawing (JSR $E17F): Europe's comes six bytes earlier (its
# loop calls $E4C8 and $DEE2 after the riders, not before).
DRAW_CALL = 0xC9F3
DRAW_CALL_EUROPE = 0xC9ED


def jsr(target):
    return bytes([0x20, target & 0xFF, target >> 8])


def hooks(sym, europe=False):
    """The patches of the game's PRG-ROM: (address, original bytes, new bytes); `europe` for
    Excitebike (Europe), whose race loop calls the same routines in another order."""
    out = []

    def put(address, original, new):
        original = bytes.fromhex(original)
        new = bytes(new) + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), hex(address)
        out.append((address, original, new))

    # NMI: the extension's settings for the frame (LDA #0 / STA $2003 done there).
    put(0xC24B, 'a9 00 8d 03 20', jsr(sym['wide_nmi']))
    # The riders' sprite columns past the screen: shown within the wide view.
    put(0xE492, '20 9b e4', jsr(sym['wide_rider_columns']))
    # A rider made: past the wide view's edge when that is farther than the game's place.
    put(0xDADC, '20 e3 da', jsr(sym['wide_make_rider']))
    # Before the riders are drawn: those past the game's places asleep, their state held.
    put(DRAW_CALL_EUROPE if europe else DRAW_CALL, '20 7f e1', jsr(sym['wide_riders_asleep']))
    # A rider off the screen removed past the wide view (LDA $80,X / CMP #$70 / BCC).
    put(0xE470, 'b5 80 c9 70 90 0e', jsr(sym['wide_removed']))
    # The race's camera move: the camera reported (smooth scrolling, a component of its own).
    put(0xDA3B, '20 6a da', jsr(sym['wide_camera']))
    return out


def tool(name):
    return [name] if shutil.which(name) else ['wsl', '-e', name]


def wsl_path(path):
    if shutil.which('ca65'):
        return path
    drive, rest = os.path.splitdrive(os.path.abspath(path))
    return '/mnt/' + drive[0].lower() + rest.replace('\\', '/')


def assemble(pack=False):
    build = os.path.join(ROOT, 'build')
    os.makedirs(build, exist_ok=True)
    cfg = os.path.join(build, 'wide.cfg')
    start, size = (PACK_START, PACK_SIZE) if pack else (CODE_START, BANK_SIZE)
    open(cfg, 'w', newline='\n').write(
        f'MEMORY {{ CODE: start = ${start:04X}, size = ${size:04X}, '
        'fill = yes, fillval = $FF, file = %O; }\n'
        'SEGMENTS { CODE: load = CODE, type = ro; }\n')
    obj = os.path.join(build, 'wide.o')
    binary = os.path.join(build, 'wide.bin')
    labels = os.path.join(build, 'wide.labels')
    subprocess.run(tool('ca65') + ['-g'] + (['-D', 'PACK'] if pack else [])
                   + [wsl_path(os.path.join(ROOT, 'src', 'wide.s')), '-o', wsl_path(obj)], check=True)
    subprocess.run(tool('ld65') + ['-C', wsl_path(cfg), '-o', wsl_path(binary), '-Ln', wsl_path(labels),
                                   wsl_path(obj)], check=True)
    sym = {}
    for line in open(labels):
        parts = line.split()
        if len(parts) >= 3 and parts[0] == 'al':
            sym[parts[2].lstrip('.')] = int(parts[1], 16)
    return open(binary, 'rb').read(), sym


def pack_place(offset, address):
    """The place of format 2 for `offset` in the PRG-ROM, run at `address`: its 16 KiB bank, and
    the address with the offset's place in that bank (an 8 KiB bank's half of it)."""
    return offset // 0x4000, (address & 0xC000) | (offset & 0x3FFF)


# The riders group: their sprite columns past the screen, where they are made and removed, asleep
# past the game's places. The smooth scrolling's hook is a component of its own.
RIDERS = {0xE492, 0xDADC, DRAW_CALL, DRAW_CALL_EUROPE, 0xE470}
SMOOTH = {0xDA3B}

# The game's code the hack's code relies on, by group: (address, length), checked by Zaxnes to be
# the reference ROM's bytes. Riders: the routine that hides a column, and the columns' first
# sprites from the rider's (0, 12, 24), read from the game.
CHECKS = {
    'riders': [(0xE4AD, 3), (0xD8DC, 3)],
}


def pack(data, crc, out):
    tools = os.environ.get('ZAXNES_TOOLS')
    if not tools or not os.path.isfile(os.path.join(tools, 'hackpack.py')):
        sys.exit('ZAXNES_TOOLS: the rust/tools folder of Zaxnes (its hackpack.py) is needed')
    sys.path.insert(0, tools)
    import hackpack
    code, sym = assemble(pack=True)
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF
    europe = crc == EUROPE
    name = 'Excitebike (Europe)' if europe else 'Excitebike (Japan, USA)'
    pack = hackpack.Pack(name + ' widescreen', code[:used], region='pal' if europe else 'ntsc',
                         mappers=(0, 1, 4))
    widescreen = pack.component('widescreen')
    groups = {
        'core': widescreen.group('core', label='Base', label_fr='Base'),
        'riders': widescreen.group('riders', requires=['core'], label='Riders in the margins',
                                   label_fr='Pilotes dans les marges'),
    }
    groups['smooth_scroll'] = pack.component('smooth_scroll').group(
        'smooth_scroll', label='Smooth scrolling (from game RAM)',
        label_fr='Défilement lissé (RAM du jeu)')

    def place(address):
        return pack_place(address & (PRG_SIZE - 1), address)

    for group, checks in CHECKS.items():
        for address, length in checks:
            groups[group].check(*place(address), length)
    for address, original, new in hooks(sym, europe):
        offset = address & (PRG_SIZE - 1)
        assert data[offset:offset + len(original)] == original, f'${address:04X}: not the expected bytes'
        group = 'riders' if address in RIDERS else 'smooth_scroll' if address in SMOOTH else 'core'
        groups[group].hook(*place(address), original, bytes(new))
    # Portable savestates (zax-nes portable_state_tests.rs): a state made with or without the
    # hack goes on the same in the other mode.
    pack.states(to_off=True, to_on=True)
    result = pack.build(data, PRG_SIZE)
    open(out, 'wb').write(result)
    print(f'{out}: {len(result)} bytes ({used} of code, '
          f'{" + ".join(str(len(group.hooks)) for group in groups.values())} hooks), '
          f'pack CRC {zlib.crc32(result):08X}')


def main():
    rom_path = sys.argv[1]
    image = bytearray(open(rom_path, 'rb').read())
    header = 16 if image[:4] == b'NES\x1a' else 0
    data = image[header:header + PRG_SIZE + CHR_SIZE]
    crc = zlib.crc32(data)
    if len(sys.argv) > 3 and sys.argv[2] == '--pack':
        assert crc in (SOURCE_CRC, EUROPE), 'not Excitebike (Japan, USA) or (Europe)'
        pack(bytes(data), crc, sys.argv[3])
        return
    assert crc == SOURCE_CRC, 'not Excitebike (Japan, USA)'

    code, sym = assemble()
    assert len(code) == BANK_SIZE
    prg = bytearray(data[:PRG_SIZE])
    skip = {int(a, 16) for a in os.environ.get('WIDE_SKIP', '').split(',') if a}
    for address, original, new in hooks(sym):
        if address in skip:
            continue
        at = address & (PRG_SIZE - 1)
        assert prg[at:at + len(original)] == original, f'${address:04X}: not the expected bytes'
        prg[at:at + len(new)] = new
    target = bytes(prg) + bytes(prg) + code + bytes(data[PRG_SIZE:])

    out_header = bytearray(image[:header])
    if header:
        out_header[4] = (2 * PRG_SIZE + BANK_SIZE) // 0x4000
    out = os.path.join(ROOT, 'build', 'excitebikewide.nes')
    open(out, 'wb').write(bytes(out_header) + target)
    print(f'{out}: data CRC {zlib.crc32(target):08X}')
    if len(sys.argv) > 2:
        sys.path.insert(0, os.path.join(ROOT, 'tools'))
        import make_bps
        moved = [(PRG_SIZE, 2 * PRG_SIZE, 0),
                 (2 * PRG_SIZE + BANK_SIZE, 2 * PRG_SIZE + BANK_SIZE + CHR_SIZE, PRG_SIZE)]
        patch = make_bps.make(bytes(data), target, moved)
        open(sys.argv[2], 'wb').write(patch)
        print(f'{sys.argv[2]}: {len(patch)} bytes')


if __name__ == '__main__':
    main()
```

### C. `tools/make_bps.py`

```python
"""Writes a BPS patch from an original ROM's data to the widescreen build's, both without their
iNES header.

Only the bytes the hack writes travel in the patch (TargetRead); everything else is copied from the
player's own ROM: SourceRead where a byte sits where it was, SourceCopy for data the build moved
(the CHR-ROM, after the PRG bank the hack adds). The patch carries no data of the game.
"""

import zlib


def number(value):
    out = bytearray()
    while True:
        low = value & 0x7F
        value >>= 7
        if value == 0:
            out.append(0x80 | low)
            return bytes(out)
        out.append(low)
        value -= 1


def make(source, target, moved=()):
    """`moved`: (target start, target end, source start) of data the build moved."""
    patch = bytearray(b'BPS1')
    patch += number(len(source)) + number(len(target)) + number(0)
    source_relative = 0
    target_relative = 0

    def origin(position):
        """Where target byte `position` comes from in the source, when it may come from there."""
        for start, end, from_ in moved:
            if start <= position < end:
                return from_ + position - start
        return position

    position = 0
    while position < len(target):
        def same(at):
            at_source = origin(at)
            return at_source < len(source) and source[at_source] == target[at]

        copied = same(position)
        shifted = origin(position) != position
        end = position
        while end < len(target) and same(end) == copied and (origin(end) != end) == shifted:
            end += 1
        length = end - position
        pending_start = position
        if not copied:
            # Bytes of the hack; a run of one value (the bank's $FF fill) as its first byte, then
            # a TargetCopy of it.
            run = position
            while position < end:
                run = position + 1
                while run < end and target[run] == target[position]:
                    run += 1
                if run - position >= 8:
                    if pending_start < position:
                        patch += number(((position - pending_start - 1) << 2) | 1) + target[pending_start:position]
                    patch += number(1) + target[position:position + 1]
                    delta = position - target_relative
                    patch += number(((run - position - 2) << 2) | 3)
                    patch += number((abs(delta) << 1) | (1 if delta < 0 else 0))
                    target_relative = position + (run - position - 1)
                    pending_start = run
                position = run
            if pending_start < end:
                patch += number(((end - pending_start - 1) << 2) | 1) + target[pending_start:end]
        elif not shifted:
            patch += number(((length - 1) << 2) | 0)
        else:
            start = origin(position)
            delta = start - source_relative
            patch += number(((length - 1) << 2) | 2)
            patch += number((abs(delta) << 1) | (1 if delta < 0 else 0))
            source_relative = start + length
        position = end
    patch += zlib.crc32(source).to_bytes(4, 'little')
    patch += zlib.crc32(target).to_bytes(4, 'little')
    patch += zlib.crc32(bytes(patch)).to_bytes(4, 'little')
    return bytes(patch)
```
