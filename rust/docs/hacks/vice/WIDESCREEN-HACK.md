# Vice: Project Doom (USA): the widescreen hack

This document describes completely the modification of *Vice: Project Doom (USA)* (and its
Japanese build *Gun-Dec*) that Zaxnes ships as a built-in hack pack. The appendices hold the new
code and the build script, which writes every hook after checking the bytes it replaces.

Studied from the local disassembly in `vicewide/disasm/zaxnes-local` (`SOURCE.txt`), the fixed
banks and the banked code the hack touches read from the ROM's bytes with a 6502 disassembler, at
the addresses this document gives.

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Vice: Project Doom (USA)*, MMC3, 128 KiB PRG, 128 KiB CHR-ROM |
| Source data (iNES header excluded) | CRC-32 `753768A6` |
| Other build | *Gun-Dec (Japan)*, CRC-32 `619BEA12`: pack `vice-japan-widescreen.zxpk` |
| Pack | `vice-widescreen.zxpk` (format 2, NTSC, MMC3) |
| Changes | new code in the zone fantome (`$2000`; the extension's registers and RAM at `$3000`-`$3FFF`, seen by the CPU at `$5000`-`$5FFF`), hooks in the fixed banks and in banks 10 and 12; nothing in the game's free space |

## 2. The game

- MMC3 in PRG mode 0: 8 KiB banks 14 and 15 fixed at `$C000`/`$E000`; a 16 KiB bank n is mapped
  at `$8000` by `$DFC2` (8 KiB banks 2n and 2n+1, the current one kept in `$0E`).
- **The main loop** `$E427`: `JSR $E97B` (the wait for the NMI: `LDA $0F / CMP $11 / BEQ`, 9
  cycles a turn), the pad (`$D6EC`: held `$05`/`$06`, newly pressed `$07`/`$08`; A `$80`, B `$40`,
  Select `$20`, Start `$10`), the debug test `$E4C2`, the mode's handler from the table at `$E4A6`
  (`$90`), `JMP $E427` at `$E455`.
- **The modes** `$90`: 0 to 9 the side-scrolling stages (0 the platforms, 12 rows of 16 pixels;
  1 the climbing, 24 rows on one screen; 2, 6, 7 and 8 with a scenery the IRQ's splits scroll at
  other speeds; 4 and 5 the shooting galleries), `$0A` the driving stages, `$0B` the scenes (the
  title, the story, the game over), `$0C` the sound test, `$0D` the debug stage menu. `$91` is
  the mode's step (0 its start).
- **The map.** A stage's map is a list of columns of metatiles at `($9E)` in the 16 KiB bank
  `$A2`, `height` bytes a column (the table at `$F0C2`, the rows' band at `$EDF6`/`$EE00`); a
  metatile's four tiles at `($9C) + 4m`, its palette `($9A)[m] & 3`. The camera across is
  `$0C:$0B`, down `$0D`; `$AC` the last screen. The column drawn when the camera moves is the
  camera's column plus 17 scrolling right (`$EEE3`) or less 1 scrolling left (`$EEF0`), a row a
  pixel moved; the drawn metatiles also go to a ring at `$0400`/`$0500`.
- **The stage's list.** Each metatile drawn tests the list (`$F9B6`/`$F9C3`, `JMP $FE05`, bank 6):
  entries of 5 bytes per screen at `($BB)`, their x the column x 16 plus an offset. **Each entry
  has its own slot** (the low nibble of its byte 1, `$FEB3`): when the slot is busy the entry is
  lost (`$FEB8`, `BMI`). The game has no generator: no code reads the camera to place an enemy.
- **The objects.** 16 slots: 0 Quinn (the sight in the galleries), 1 to 3 his attacks (the hit
  loop `$F860` tests them against 15 to 4), 4 to 15 the enemies, their children (bank 12 `$8A97`/
  `$8ABE`: a free slot from 15 down). x on 16 bits in the world (`$01F0` low, `$0200` high), y
  `$0210`/`$0220`; `$0160` the state (bit 7 in use), `$0170` bit 4 off the screen. The objects'
  loop `$F1EE` runs each script (`JSR $F263` at `$F20D`) and its moves (`JSR $F225` at `$F21D`);
  an object is removed past `[-112, 368)` of the camera (`$F283`/`$F28E`). The collisions are on
  16 bits (`$FACE`, `$FB06`).
- **The sprites.** The draw loop `$C356` (slot `$2D`; `$C2EF` sets the screen x `$32:$31` and y
  `$28:$27`) builds the OAM at `$0700` in bank 10: path A `$80A5` (its x test `$80B2`, y `$80C3`),
  path B `$818F` (x `$81D9`); `$EBF4` ends the page (`$E990` hides the rest).
- **Quinn's life** `$27`'s single subtraction `$FCD0`/`$FCD6` (every hit), the enemies' contact
  `$FA53`, the hurting tiles `$D24C`, the crushing `$DD28` (each tested against the blink after a
  hit `$0180`); the time `$035E` counted down at `$FD7F`, its end a death; the pits `$CA61`/`$CA72`.
- **The game's debug.** A held at power-on sets `$93` bit 0; then the second pad's B opens the
  stage menu (mode `$0D`, `$E4D2`): Up and Down choose `$92` (0 to 21), A starts it.

## 3. The hack

### The frame (`wide_frame`, `$E455`)

The main loop's `JMP $E427` goes through the hack: in play (a side-scrolling or driving mode past
its start) the second sprite page's sprites of the last frame are hidden, the margin's edges
started at an area's start, the hack's records aged; out of play every record is dropped. The
layout is written every frame with the second sprite page and the zone's hold (`$5007` = `$44`,
also at the reset, `wide_boot`). No overclock is needed (none in play, 255 with `no_slowdown`):
the hack takes no game time (below, "Cycles").

### The margin decoder (`wide_decode/vice.rs`)

The margins are the stage's map read as the game's column draw reads it (`$9E`, `$9C`, `$9A`,
`$A2`, the tables `$F0C2`, `$EDF6`/`$EE00`), the rows outside the map's band (the parallax
sceneries of modes 2, 6, 7, 8, the status bar) from the nametables. A row is taken as the map's
when the nametable shows its tile and sub-palette on 26 of its 32 columns, and three quarters of
its tiles other than the row's most common one (the sky, a blank) as well: a row of blanks does
not pass for a scenery's row. A tile an object changes
(`$D279`) is drawn on the nametable only: the game draws the column from the map again when it
scrolls back, as the decoder does. The climbing stages (mode 1, one screen) keep empty margins
(their nametables mirror the screen); the driving stages (`$0A`: the road is the screen's width,
`$D3F7`) and the scenes too.

### The enemies in the margins (`margin_enemies`)

- **Band** (`$F28E`, `wide_band`): the removal band moved out by the margin; Quinn's attacks keep
  the original band with `quinn_attacks_4_3`.
- **Edge spawns** (`$EF02`, `wide_col`, `edge_made`): each column the camera's move brings to the
  wide view's edge has its list entries made there (`scan_column`, the game's own `$FEB3` with the
  hack's flag), a sweep of the margin's columns at an area's start or after a jump
  (`edge_start`). An entry the edge made is recorded (`WV_MADE`): when the game's own column
  reaches it, the game's make is suppressed (`wide_entry` at `$FEB3`), the object woken if asleep.
- **Slots** (`entry_x`): the game's own entry whose slot an object of the margins holds takes it
  back while that object is still ahead of its own column (`WV_MADE`; the margin's object
  evicted, its record kept for the reserve); a slot held by a child of such an object is freed the
  same way (`WV_CHILD`: the parent's slot + 1, cleared when the parent's column is reached); a slot
  held past the original band is freed as the original would have. A slot the game's own object
  holds inside the original band (one the game made, or one whose column the game reached) is
  never taken: the game refuses its entry (`$FEB8`) and loses it, as the original does.
- **Sprites** (bank 10 `$80B2`, `$80C3`, `$81D9`): a sprite in the margins goes to the second
  sprite page (`$3300`, its high x byte at `$3400 + 4n`), the game's own page unchanged: no
  on-screen sprite is pushed out of the 64. Each frame the page's sprites the last frame used past
  this frame's count are hidden (y `$F8`), all of them out of play (`frame_hide`).
- **From afar** (`$F3A8`, `wide_seen`): the op that hurts Quinn only when the object is on the
  screen counts the wide view. `$D279` (`wide_break`) the same for the op that turns an object
  into a tile; a tile is changed only in the map columns the RAM's ring of 32 holds for the camera
  `c` (`c - 14` to `c + 17`, drawn at `c - 1` and `c + 17`) or in `c + 18` to `c + 22`, which the
  original's band reaches too (the slots of `c - 14` to `c - 10`, which nothing on the screen or in
  the band uses, and the camera draws again from the map before they show): farther on either
  side (an object of the margins) it would land on a column the screen or the left margin shows,
  and the tile is left as it is.
- **Children** (bank 12 `$8ABE`, `wide_child`): the child of an object still ahead of its column is
  marked with its parent's slot, its slot given back with the parent's. The children's free slot
  search (bank 12 `$8A97`: slots 15 to 5, 4, `$8AB0`: 3 to 1; `wide_free_*` at `$8A99`, `$8AA9`,
  `$8AB2`) finds the slot the original finds: an object of the margins in a slot is given back
  first (`evict_x`: the reserve for an entry the wide edge made ahead, else removed), so the game's
  own test reads it free and takes the original's way (`BPL` taken), and the child is made there.
- **Standing on an object** (`$F557`, `wide_near`): the op that lets Quinn stand on an object
  (`$F552`, the op table `$F363`) tested the low bytes of the x distance only (24 pixels); with
  margins the 16-bit distance is used: an object 256 pixels away is far.
- **The galleries' sight** (`$CE23`, `wide_aim`): slot 0 in modes 4 and 5 is the sight, kept in
  `[16, 240]` of the screen by the game; without `quinn_attacks_4_3` it reaches the margins.

### Asleep, grey, reserve, slotless

- `margin_freeze` (`$F20D`, `$F21D`): an entry the wide edge made runs its first frame (its
  picture), then its script and moves are not run until the game's column makes it (the
  original's moment of its spawn, also for an entry placed left of its column that shows on the
  screen first) or it is hit.
- `margin_freeze_tint`: the asleep objects' sprites carry the second page's grey flag
  (`$3401 + 4n`).
- `margin_reserve`: an entry the edge reaches while its slot is busy, or whose object the game's
  entry evicted, waits in a record (8 at `$52B0`) and is made as soon as its slot is free, its
  place still off the 4:3 screen. The game's own entry is never kept: a slot the original's own
  object holds refuses it in both, and an object of the margins in it is removed or evicted first
  (before, a refused game entry waited for any in-band holder and made in 8-1 an enemy the original
  never has, `$927D`).
- `margin_freeze_slotless` (`$EBF4`): an asleep object gives its slot back; its sprites are kept
  as a picture (8 pictures of 16 sprites, `$5500`, `$5800`-`$59FF`) drawn on the second page at
  its place, the object made again in its slot at the game's column. Past the second page's 64
  sprites the pictures drawn first turn each frame (`WV_SROT`), so none is left out for good.
- A new area (`$9E` reloaded, `$ED9D`, `records_area`): the sweeps start again, the reserve and the
  pictures are dropped (the game's columns make those entries), the records of the live objects the
  wide edge made are kept.

### Cycles

Every hook is the `margin_enemies` component's: with it off (and every aid off) the pack applies
no hook and costs no cycle. With it on the hack's code runs in the execution zone with the machine
held (`$5007` bit 6, set at the reset and at each frame's end): it takes none of the game's frame
time. A patch is a `JMP` where the game's first replaced instruction takes 3 cycles or more (the
`JMP`'s 3 stand for it), a `JSR` where the game's code is itself a `JSR` (`$EF02`, `$F20D`,
`$F21D`), a `JMP` too for the 2-cycle first instructions (`$80B2`, `$80C3`, `$8ABE`, where an
interrupt raised in that first instruction is taken one cycle late). Each replaced instruction's
work is done in the zone, then its own cycles given back by a `$501E` charge (`CHARGE`, less the
patch's 3 on the first), so that an interrupt raised in one instruction is taken after it, as the
original takes it; a `$5020` debt (`DEBT`) where the patch's way is longer than the game's. The
counts are the 6502's own, page crossings included (path B's skip 4, its `BNE $820A` crossing a
page; the free slot's `BPL $F220` 4). No constant is tuned.

The game's work for the objects the original does not have runs held (`HOLD_ON`/`HOLD_OFF`,
`$501F`, back to `WV_HB` when an object's own hold runs). An object of the margins (`extra_of`) is
an entry the wide edge made ahead of its column and still in its slot, a child of one, or an object
the band kept past the original's `[-112, 368)` (`WV_GONE`: the original removed it at its band
test). An object that has just gone past it is still the original's until its band test: its
script, its removal and its moves run in the game's time that frame, the moves on status 0 as the
original runs them on the object it has removed (`band_x`, `wide_post`), its status put back after
them (unless they made a child in that slot, then the game's). Each slot
loop's test of such an object takes the original's free-slot way (its cycles charged as the
original's `BPL` skip), then its work runs held: the object loop from `$F1F9` (`wide_it`, a debt of
1: `LDA 4`, `BPL 2` and the `JMP`'s 3 against `LDA 4`, `BPL 4`) to its moves' end (`wide_post`),
the draw loops (`$C366`, `$C38A`: the mask's test and the draw), the contact and hit loops
(`$FA36`, `$F873`: the mask's test, the overlap test, and on a touch or a hit the game's handling
to its routine's `RTS`, `held_return`), the gallery's mover (`$CDC6`) and the slots' fall
(`$D118`, its body made by the hack). The wide edge's reads and the reserve's remakes run the
game's spawn and bank calls held. When the game's own column reaches an entry the wide edge made,
its make is suppressed and the original's spawn path (`$FEB8`-`$FF10`, about 330 cycles, its
branches and page crossings read from the entry) is charged (`handover_charge`, in runs of 4).
The objects of the margins thus cost the game nothing, and the game is not spared the work the
original does.

An interrupt (the status bar's IRQ, the NMI) taken in the zone, in a charge or right after the
game's `JMP` into it, has its entry counted as game time by the core (feat/wide-new 5cdbdf8d): the
IRQ vector (`$E1DA`) is the game's. Two residuals remain, both the core's to settle (its open
poll-placement item), not the pack's: an interrupt raised during a hook's entry (the game's `JMP`
or `JSR`, the first instructions in the zone) is taken 1 to 6 cycles early, and one raised in a
charge's last cycle is taken at once, where the 6502 polls on its instruction's penultimate cycle
and takes it one instruction later. Either starts the handler a few cycles early; when that moves
a write of the game's across a frame's end the RAM differs (the margin-0 checks' scratch byte
`$1E`, below), never the lag.

The NMI vector points at `wide_nmi` (`$FFFA`): when the layout's bit 6 is off (a savestate made
without the pack's hold: an earlier pack, the option off, or the original), it writes `$5007`
before the game's NMI code (`$E5A2`) and gives back its own 18 cycles that ran before the hold as
a debt; otherwise it passes straight on, held. On that path it also sets the hack's RAM as at
power-on (`$5200`-`$52FF`, `$5500`-`$56FF` but the saved registers `$5631`-`$5637`: zero), hides the
second page's sprites and writes overclock 0: a state made with the pack off after a session with
it carries that session's hack RAM (its margin `$5202`, its records), which no hook may read before
`wide_frame` has run (from a state made at a frame's end every hook runs after this NMI). So a state made with `PATCH=0` and loaded with the
pack has its hold from the first NMI: the cycles from the load to that NMI (a state is saved at a
frame's end, so none of the hooks) are the only ones not held.

Limits of the hold, by design: with `margin_enemies` off the layout's bit 6 is never set, so the
aids' hooks (`no_slowdown`, `smooth_scroll`, `invincible`, `level_select`) run on the game's time
and their debts are ignored.

A limit of the asleep pictures, by design: the pack cannot know the original's later slot state. In
8-1 (`walk1`, `$6E5`, margin 128) the entry `$92AB` is made ahead as an asleep picture at frame
530; at its column (frame 629) the game refuses it, its slot 4 busy with the game's own enemy as in
the original, so the picture is dropped where it stands, in the margin at the 4:3 edge, as the
original never shows that enemy. Dropping it earlier would need the original's slot 4 at frame 629,
which only running the original ahead would give.

The code takes 2 KiB resident (`$2000`-`$27FF`: the hooks' entries, the charges, the frame, the
shared routines), page 0 (`$2800`-`$2FFF`, the margins' paths of the hooks) and page 1 (shown at
`$2800` for its calls, `$500B` = `$C1`, `p1_*`: the wide edge, the records, the reserve, the
pictures, the handover).

### Hack RAM (`EXT` = `$3000`, CPU `$5000`)

`$5200`-`$521F` scalars; `$5220`/`$5230` the made entries' pointers per slot, `$5240`/`$5250` their
column and row, `$5260` alive, `$5270` asleep, `$5280`/`$5290` the scripts, `$52A0` captured,
`$52B0`-`$52D7` the reserve, `$52E0` children, `$52F0` play; `$5601`-`$5602` the pictures' turn,
`$5629`-`$562B` the asleep cache, `$5630`-`$5641` the hold's base, the hooks' and the NMI's saved
registers, the long charges; `$5642`-`$5643` the object in its first frame past the band and its status; `$5650`-`$565F` the slots kept past the original's band (`WV_GONE`); `$5500`-`$554F` the slotless records,
`$5800`-`$59FF` their sprites. The second sprite page `$5300`-`$54FF` and the report `$57F0` are
left free.

## 4. Options and aids

| Key | Bit | Default | Label (EN / FR) | Code |
|---|---|---|---|---|
| `margin_enemies` | 0 | on | Enemies in the margins / Ennemis dans les marges | every hook of section 3 (component) |
| `invincible` | 1 | off | Invincible (pits still kill; the time stops at 1) / Invincible (les trous tuent toujours ; le temps s'arrête à 1) | `$FA53`, `$D24C`, `$DD28` tested as during the blink; `$FCD6` subtracts 0; `$FD7F` stops at 1 |
| `no_slowdown` | 2 | on | No slowdown / Sans ralentissements | `$E5C1`: overclock 255 each frame |
| `smooth_scroll` | 3 | off | Smooth scrolling (from game RAM) / Défilement lissé (RAM du jeu) | `$E427`: the camera reported before the wait, frames on time only |
| `level_select` | 4 | off | Level select (Select on the title or a story scene: Up/Down, then A) / Choix du niveau (Select sur le titre ou une scène : Haut/Bas, puis A) | `$E4C2`: Select newly pressed in mode `$0B` opens `$E4D2` |
| `margin_freeze` | 5 | off | Enemies ahead in the margins wait asleep / Les ennemis en avance dans les marges attendent endormis | `$F20D`, `$F21D` |
| `margin_freeze_tint` | 6 | off | Asleep enemies greyed / Ennemis endormis grisés | the second page's flag |
| `quinn_attacks_4_3` | 7 | off | Quinn's attacks limited to 4:3 / Attaques de Quinn limitées au 4:3 | slots 1-3: band and sprites 4:3, the sight `[16, 240]` |
| `margin_reserve` | 9 | on | Enemies of the margins wait for their slot (reserve) / Les ennemis des marges attendent leur emplacement (réserve) | `reserve_slot_*` |
| `margin_freeze_slotless` | 10 | off | Asleep enemies take no slot (pictures) / Les ennemis endormis ne prennent pas d'emplacement (images) | `$EBF4`, `slotless_frame` |

**Not here, with their reasons.**

- `margin_edge_spawns`: the game has no generator (every enemy is a list entry with its own slot,
  `$FE05`, or a child of an object, bank 12 `$8ABE`; the camera is read only by the follow, the
  scroll and the removal band).
- The driving stages: their road is the screen's width (`$D3F7`): no margins, no margin enemies.
- The climbing stages (mode 1) keep empty margins: one screen, its nametables mirrored; their
  vertical-scroll spawns (`$EF08`/`$EF1A`) are left to the game.
- `smooth_scroll` reports nothing in the parallax modes 2, 6, 7 and 8 (the IRQ splits scroll the
  scenery at other speeds) and on a late frame (a slowdown).
- No flicker option: the game hides no sprite of its own; it only starts the OAM 4 sprites lower
  each frame in play (`$E432`: `$1C` less 16), so the flicker past 8 sprites on a line is the
  console's, which Zaxnes' own sprite limit setting removes. The margins' sprites go to the second
  page.

## 5. Checks

- **Parity.** A 6000-frame play from power-on (the debug start, stage 3-1 and on), every option
  off: CPU RAM equal to the original's at every 250 frames, margins 0 and 128, USA and Japan.
- **Decoder.** The model against the nametables in 3-1: 1456 tiles equal, 32 different (the
  column being drawn); pictures continuous at margin 128 in 3-1, 2-1 (parallax from the
  nametables), the gallery 4-2; driving and climbing empty.
- **The game's entries** (`entrychk`: the frames the spawn reaches `$FEBD`, with its entry `$26:$25`
  and slot): from the starts of stages 1, 2, 3, 5, 6, 7, 8 and 9, 2000 frames of `walk1`, `$6E5`
  and `$6E7`, every entry the original makes is made by the pack at margin 128 on the same frame
  or before (the wide edge's), none later, none lost (16 runs). 9-1: `$941D`, slot 12, at frame 444
  in both (before, its slot held by an object the band had kept past the original's: refused until
  frame 1720).
- **Entries.** An entry log build (`ENTRYLOG`) over 2000 frames from the starts of stages 1, 2,
  3, 5, 6, 7, 8, 9, 14 and 15 with the same pad: with margin 128, the defaults and `invincible`
  (the same play as the original's run with `invincible`), every entry the original makes is made at margins 128 and 64, but one of 1-1 at 128, whose column the wide run never reaches: its Quinn falls in a pit twice and starts again.
  With the defaults alone one entry of 8-1 (`$92CA`, slot 4) is not: the original's run stalls 200
  frames and dies at another place, its slot-4 enemy leaving the band, while the wide run goes on
  with that enemy alive inside the original band (58 pixels left of the screen): its entry waits in
  the reserve, the slot never freed before the death. A reserve test build (`RES_TEST`, every edge
  spawn waits for the game's column) makes the original's entries.
- **Lag, margin 0** (`no_slowdown` off, missed NMIs = the change of `$94` less that of `$11` each
  frame; the pack with `margin_enemies` and the enemies' options on, invincible off, `$6E1`,
  against the original): `walk1` and `walk2`, 2000 frames each, from 1-1, 3-1, 8-1 and 9-1 (USA:
  states at those stages made with the pack, so the zone's hold is on from the first frame) and
  from the Japanese 2-1, 3-1, 8-1 and 9-1 (made by the level select): the lag frames are the
  original's frame for frame in all 16 runs (`walk1` USA 128, 34, 151, 124, Japan 170, 18, 300,
  120; `walk2` USA 61, 10, 8, 51, Japan 41, 16, 9, 52 frames with lag). The CPU RAM
  (`$0100`-`$013F`, the stack, aside) equal at every 20th frame in 1596 of 1600 snapshots; the 4
  others differ in one scratch byte (`$1E`) of a frame that ends mid-logic (the charge's last-cycle
  poll above).
- **Lag, margins 64 and 128** (the same `walk1` plays, compared when the camera first reaches the
  same places before the first death): 1-1 54/54/54, 3-1 7/7/7, 8-1 40/40/40, 78/78/78, 107/107/107,
  9-1 19/19/19 (original/64/128); `walk1` 600 frames 1-1 39/39/39, 8-1 0/0/0; 300 frames then
  standing 7-1 7/7/7. Over the whole 2000 frames (deaths at other moments, the plays parting):
  1-1 128/128/128, 3-1 34/33/69, 8-1 151/150/150, 9-1 124/115/115 (at 128 now 128, 70, 150 and
  124, the original's last frame of an object past the band run in the game's time). 64 and 128 give the same frames
  but 3-1's second life.
- **The galleries' end** (4-1 gallery, `sh.st`, the judge's `gal.txt`): from a state made with
  `PATCH=0` (`shn.st`, `gal.txt` one frame later), `$6E1`, margin 0: the lag frames the original's
  frame for frame over 8000 frames (21 and 21), the layout `$44` from frame 1, the CPU RAM equal at
  37 snapshots (frames 1, 2, 3, every 240th, 8000). With `$6E3` the stage ends at frame 2567 from
  `sh.st` at margins 0 and 128, as the original's (2869 at 128 before objects in their last frame
  past the band were run as the original's).
- **A state from an earlier session with the pack** (the judge's `shn.st`: `sh.st`, 60 frames with
  `PATCH=0`, its hack RAM that session's, `$5202` = `$80`), `gal.txt` 60 frames later, `$6E1`,
  margin 0, 2000 frames: lag 12 and 12 frame for frame, the CPU RAM equal at all 100 snapshots
  (every 20th frame; 48 differed before `wide_nmi` set the hack RAM as at power-on).
- **Objects of the margins in the game's time** (the judge's `EXTRACHK`: an indexed read of
  `$0160`-`$035F` for a slot whose object is the margins' while the machine is not held), stages
  1, 2, 3, 5, 6, 7, 8, 9, 14 and 15, `walk1` 1500 frames, `$001`, `$021`, `$6E5`, margin 128 (30
  runs): for the objects the hack's state marks (`WV_MADE`, `WV_CHILD`, `WV_GONE`) only the object
  loop's own slot test `$F1F4` (`LDA $0160,X`, the original's cycles, its `BPL` then the original's
  free way, `wide_it`); none at the children's search `$8A99` (hooked). The other reads the check
  counts by position alone (an object past `[-112, 368)` whose band test has not run yet) are the
  original's own: the frame it moves out (its moves, its draw) and the next, its script and its
  band test, the original's last frame of it; and the transient x of `$8902`/`$8912` (`INC`/`DEC
  $0200,X` before the low byte's `STA`).
- **Aids.** Level select: Select in a scene opens the menu, Up x3 then A starts 4-1. Invincible: an
  enemy pinned on Quinn leaves his life at 20 (13 without), the time poked to 2 stays at 1 alive.
  Smooth scrolling: the report equal to the picture's camera over 126 frames at margins 0 and 128.
- **Gun-Dec (Japan).** Built from the same source (its code from `$D58B` to `$DFD2` 31 bytes lower:
  `$DD09`, `$DFA3`), run to 3-1 with the margins and their enemies.

## Appendices

### A. `src/wide.s`

```asm
; Vice: Project Doom (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates and the extension's RAM). Its registers and RAM are at
; $3000-$3FFF. Talks to the Zaxnes widescreen extension (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The margins are the decoder's (rust/crates/zax-nes/src/wide_decode/vice.rs): the stage's map.
;
; The game's logic runs in its main loop ($E427): it waits for the NMI at $E97B, reads the pads
; ($E446, JSR $D6EC) and runs the mode's handler. The frame's settings are made at the loop's end
; (wide_frame). The enemies' code runs in the main loop too (hooks of the core, their options'
; bits read by the code); with no objects' margin it gives the game's own results. Each aid's
; code runs only while its option is on.
;
; The hack's time. Its code runs from the execution zone with the machine held ($5007 bit 6, set
; at the reset and each frame): it takes none of the game's frame time. Each hook does the game's
; replaced instructions one by one and gives back each one's cycles after its work (CHARGE n runs
; the machine n cycles now, less the patch's JMP on the first; DEBT n keeps it held n cycles once
; the zone is left), so that an interrupt is taken where the original takes it. The counts are
; the 6502's own, the page crossings included (each hook's comment). The game's work for objects
; the original does not have (an object past the original's band now or since, an entry the wide
; edge made ahead of the game's column, its children) runs held (HOLD_ON .. HOLD_OFF, $501F): their
; update, draw, collision tests and hits, the spawns of the wide edge and of the reserve; the
; original's spawn the hack's handover suppresses is charged. The game keeps its own frame
; timing: without an objects' margin its lag frames are the original's one for one, with one
; the objects of the margins cost it nothing.

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: the margin the host offers
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_LAYOUT     = EXT + $007    ; bit 2: the second sprite page; bit 6: the zone's code held
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
WIDE_OPTIONS_HI = EXT + $01D    ; R: the options' bits 8-15
WIDE_CHARGE     = EXT + $01E    ; W: with the zone's hold, the machine runs that many CPU cycles now
WIDE_HOLD       = EXT + $01F    ; W: bit 0, the hold kept through the game's code
WIDE_DEBT       = EXT + $020    ; W: cycles the machine stays held once the zone is left
PAGE2           = EXT + $300    ; the second sprite page: 64 sprites, OAM format
PAGE2_HI        = EXT + $400    ; their x's high byte at +4n, flags at +4n+1 (bit 0: grey)
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling
LAYOUT          = $44           ; the second sprite page, the zone's code held

.ifndef MAX_MARGIN
MAX_MARGIN      = 248           ; the decoder fills any margin the host offers
.endif

; Options.
OPT_ENEMIES     = $01           ; bit 0: margin_enemies
OPT_NO_SLOWDOWN = $04           ; bit 2: no_slowdown
.ifndef RES_TEST
RES_TEST        = 0             ; (a test build sets 1: every wide spawn waits in the reserve)
.endif
OM_MAX          = 128

; Hack RAM ($3200-$32FF, then $3500 up: $3300-$34FF is the second sprite page).
WV_LO           = EXT + $200    ; scratch
WV_HI           = EXT + $201
WV_OM           = EXT + $202    ; the objects' margin of this frame (0: the original)
WV_P2N          = EXT + $203    ; the second page's sprites placed this frame (x 4)
WV_P2OLD        = EXT + $204    ; and the last frame's
WV_DIRTY        = EXT + $21F    ; the records were used since they were last cleared
WV_PLAY         = EXT + $2F0    ; $FF in play (a side-scrolling mode past its start), else 0
WV_HB           = EXT + $630    ; the hold's base: 1 while an object of the margins' update runs
WV_SA           = EXT + $631    ; a hook's saved A, X, Y
WV_SX           = EXT + $632
WV_SY           = EXT + $633
WV_PY           = EXT + $634    ; page2_put's saved Y
WV_NA           = EXT + $637    ; wide_nmi's saved A
WV_KSL          = EXT + $642    ; the slot (+1) the band keeps in its first frame past the original's
WV_KST          = EXT + $643    ; that object's status, while its moves run as the original's
WV_GONE         = EXT + $650    ; per slot: kept past the original's band (an object it removed)
WV_CX           = EXT + $635    ; a charge's saved X, its count
WV_CN           = EXT + $636

; The game.
RESET_GO        = $E3A0         ; the reset after its SEI and CLD
MAIN_LOOP       = $E427         ; the main loop's start (its wait for the NMI)
CAMERA_X        = $0B           ; the camera across, pixels
CAMERA_X_HIGH   = $0C
SUBSTATE        = $91           ; the mode's state: 0 its start
MODE            = $90           ; the mode: 0-9 the side-scrolling stages, $0A driving, $0B-$0D
                                ; the scenes, the title and the debug menus
DRAW_ONE        = $C2EF         ; draws object $2D
BOX_TEST        = $FACB         ; the overlap test of objects X and Y

; CHARGE n and DEBT n call the entries of their counts (charge_go, debt_go below); HOLD_ON and
; HOLD_OFF the hold's. A, X, Y and the flags kept.
.macro CHARGE n
    JSR      .ident(.sprintf("charge_%d", n))
.endmacro
.macro DEBT n
    JSR      .ident(.sprintf("debt_%d", n))
.endmacro
.macro HOLD_ON
    JSR      hold_on
.endmacro
.macro HOLD_OFF
    JSR      hold_off
.endmacro

.segment "CODE"
.org $2000

; ---------------------------------------------------------------------------------------------
; The reset (the vector at $FFFC points here instead of $E39E): the game's SEI and CLD, the
; hack's code made timeless (from the store on the zone's code runs with the machine held), then
; the game's reset. Its waits for the PPU poll $2002 every 7 cycles (BIT 4, BPL 3, $E3AC): this
; path takes 14 cycles more than the game's (8 of NOPs, the load and the store before the hold,
; the JMP held), so that the waits end on the same cycle and the game runs as without the hack.
wide_boot:
    SEI
    CLD
    NOP
    NOP
    NOP
    NOP
    LDA      #LAYOUT
    STA      WIDE_LAYOUT
    JMP      RESET_GO

; ---------------------------------------------------------------------------------------------
; The hooks' entries. A patch is a JMP where the game's first replaced instruction takes 3 cycles
; or more (the JMP's 3 stand for it), a JSR where the game's own code is a JSR. Each replaced
; instruction's work is done, then its own cycles given back (CHARGE, less the patch's on the
; first), so that an interrupt raised in one of them is taken after it, as the original takes it.
; Without an objects' margin each hook is the game's own work, its cycles the game's.

; The removal band ($F28E, JMP in place of LDA $01F0,X / SEC / SBC $0B / TAY / LDA $0200,X /
; SBC $0C: 4, 2, 3, 2, 4, 3; on at $F29A).
wide_band:
    LDA      WV_OM
    BEQ      band_game
    JMP      band_x
band_game:
    LDA      OBJ_X,X
    CHARGE   1
    SEC
    CHARGE   2
    SBC      CAMERA_X
    CHARGE   3
    TAY
    CHARGE   2
    LDA      OBJ_XHI,X
    CHARGE   4
    SBC      CAMERA_X_HIGH
    CHARGE   3
    JMP      BAND_BACK

; The objects' column draw ($EF02, JSR in place of JSR $F99E: the game's JSR, the routine's own
; code and its RTS unchanged).
wide_col:
    JSR      TILE_DRAW
    PHP                             ; (the routine's A and flags kept)
    PHA
    LDA      WV_OM
    BEQ      :+
    JSR      p1_col
:   PLA
    PLP
    RTS

; The entry's spawn ($FEB3, JMP in place of LDA ($25),Y / AND #$0F / TAX: 5 (6 across a page),
; 2, 2; on at $FEB8). With an objects' margin entry_x (C set: not made, back to the spawn's
; caller).
wide_entry:
    LDA      ($25),Y
    JSR      entry_charge
    AND      #$0F
    CHARGE   2
    TAX
    CHARGE   2
    LDA      WV_OM
    BEQ      @go
    JSR      p1_entry
    BCC      @go
    RTS
@go:
    LDA      OBJ_STATUS,X           ; a free slot: its next object not one the original removed
    BMI      :+
    LDA      #$00
    STA      WV_GONE,X
:
.ifdef ENTRYLOG
    JSR      log_entry
.endif
    JMP      ENTRY_GO

; The spawn's LDA ($25),Y less the JMP's 3: 2, 3 across a page. A, Y and the flags kept.
entry_charge:
    PHP
    STA      WV_SA
    STY      WV_SY
    LDA      $25
    CLC
    ADC      WV_SY
    BCS      :+
    LDA      WV_SA
    PLP
    CHARGE   2
    RTS
:   LDA      WV_SA
    PLP
    CHARGE   3
    RTS

; A sprite's x and y tests (bank 10 $80B2 and $80C3, JMP in place of TXA / ADC $32 and $28: 2, 3;
; on at the game's BNE). A sprite in a margin (path A) goes to the second page in sxa_x.
wide_sxa:
    LDA      WV_OM
    BNE      @x
    TXA
    ADC      $32
    CHARGE   2
    JMP      SXA_BACK
@x:
    JMP      sxa_x

wide_sya:
    TXA
    ADC      $28
    CHARGE   2
    JMP      SYA_BACK

; Path B's x test (bank 10 $81D9, JMP in place of LDA $30 / BNE $820A / LDY $2E: 3, then 4 on
; the skip (taken across a page), or 2 and 3).
wide_sxb:
    LDA      WV_OM
    BNE      @x
    LDA      $30
    BNE      @skip
    CHARGE   2
    LDY      $2E
    CHARGE   3
    JMP      SXB_ON
@skip:
    CHARGE   4
    JMP      SXB_SKIP
@x:
    JMP      sxb_x

; The object loop's script and moves ($F20D and $F21D, JSR in place of JSR $F263 and $F225: the
; game's JSR, the routines' code and their RTS unchanged). The moves end the hold of an object of
; the margins (wide_it).
wide_ai:
    LDA      WV_SLEEP,X
    BNE      @x
    JMP      OBJ_RUN
@x:
    JMP      ai_x

wide_post:
    LDA      WV_HB
    BNE      @held
    LDA      WV_KSL
    BNE      @kept
    LDA      WV_SLEEP,X
    BNE      @x
    JMP      OBJ_AFTER
@kept:
    JSR      OBJ_AFTER              ; the original's moves of the object it has just removed
    LDX      OBJ_SLOT
    LDA      OBJ_STATUS,X           ; its slot taken by them (a child made in the free slot): the
    BMI      :+                     ; game's new object, the kept one gone as in the original
    LDA      WV_KST                 ; else the object of the margins again
    STA      OBJ_STATUS,X
    LDA      #$00
    STA      WV_KSL
    RTS
:   LDA      #$00
    STA      WV_GONE,X
    STA      WV_KSL
    RTS
@x:
    JMP      post_x
@held:
    JSR      post_x
    LDA      #$00
    STA      WV_HB
    HOLD_OFF
    RTS

; The object loop's slot X in use ($F1F9, JMP in place of LDA $02B0,X / AND #$7F: 4, 2; on at
; $F1FE). An object of the margins runs held from here to the end of its moves (wide_post), the
; loop's cycles past a free slot's given back: LDA 4, BPL 2, the JMP's 3, against LDA 4 and BPL
; 4 (taken across a page, $F1F7 to $F220), a debt of 1.
wide_it:
    PHP
    LDA      WV_OM
    BEQ      @game
    JSR      extra_of
    BEQ      @game
    DEBT     1
    LDA      #$01
    STA      WV_HB
    HOLD_ON
    PLP
    LDA      $02B0,X
    AND      #$7F
    JMP      IT_BACK
@game:
    PLP
    LDA      $02B0,X
    CHARGE   1
    AND      #$7F
    CHARGE   2
    JMP      IT_BACK

; The draw loops' slot test ($C366 and $C38A, JMP in place of LDA $0160,X: 4; on at its TAY).
; An object of the margins takes the original's free-slot way (TAY 2, BPL 3 taken) and is drawn
; held, its mask's test included.
.macro DRAW_HOOK back, next
    .local game, extra, done
    LDA      WV_OM
    BEQ      game
    LDA      OBJ_STATUS,X
    BPL      game
    JSR      extra_of
    BNE      extra
game:
    LDA      OBJ_STATUS,X
    CHARGE   1
    JMP      back
extra:
    LDA      OBJ_STATUS,X
    CHARGE   1
    TAY
    CHARGE   2
    CHARGE   3
    AND      #$10
    BNE      done
    HOLD_ON
    TYA
    AND      #$40
    STA      $23
    JSR      DRAW_ONE
    HOLD_OFF
done:
    LDA      OBJ_STATUS,X
    TAY
    JMP      next
.endmacro
wide_draw:
    DRAW_HOOK $C369, $C378
wide_draw2:
    DRAW_HOOK $C38D, $C39C

; The contact loop's slot test ($FA36, JMP in place of LDA $0160,X: 4; on at its BPL) and the
; hit loop's ($F873, LDA $0160,Y, the same): an object of the margins takes the original's
; free-slot way (BPL 3 taken), its overlap test is made held, and a touch's or a hit's handling
; runs held to its routine's RTS (held_return).
wide_cbox:
    LDA      WV_OM
    BEQ      @game
    LDA      OBJ_STATUS,X
    BPL      @game
    JSR      extra_of
    BNE      @x
@game:
    LDA      OBJ_STATUS,X
    CHARGE   1
    JMP      $FA39
@x:
    LDA      OBJ_STATUS,X
    CHARGE   1
    CHARGE   3
    AND      #$32
    BNE      @skip
    HOLD_ON
    LDA      #$00
    JSR      BOX_TEST
    BCS      @hit
    HOLD_OFF
@skip:
    JMP      $FA2E
@hit:
    JSR      held_return
    JMP      $FA44

wide_hbox:
    STX      WV_HX
    LDA      WV_OM
    BEQ      @game
    LDA      OBJ_STATUS,Y
    BPL      @game
    TYA
    TAX
    JSR      extra_of
    LDX      WV_HX
    CMP      #$00
    BNE      @x
@game:
    LDA      OBJ_STATUS,Y
    CHARGE   1
    JMP      $F876
@x:
    LDA      OBJ_STATUS,Y
    CHARGE   1
    CHARGE   3
    AND      #$2A
    BNE      @skip
    HOLD_ON
    LDA      #$00
    JSR      BOX_TEST
    LDX      $2D
    BCS      @hit
    HOLD_OFF
    LDX      WV_HX
@skip:
    JMP      $F86B
@hit:
    JSR      held_return
    JMP      $F883

; The hold kept to the RTS of the routine the game is in: its return address made held_back's,
; which ends the hold and goes on to the game's.
held_return:
    STX      WV_SX
    PHA
    TSX
    LDA      $0104,X                ; (A, this JSR, then the game's return address)
    CLC
    ADC      #$01
    STA      WV_RV
    LDA      $0105,X
    ADC      #$00
    STA      WV_RV + 1
    LDA      #<(held_back - 1)
    STA      $0104,X
    LDA      #>(held_back - 1)
    STA      $0105,X
    PLA
    LDX      WV_SX
    RTS
held_back:
    HOLD_OFF
    JMP      (WV_RV)

; The gallery's mover ($CDC6, the slots' x one pixel on, JMP in place of LDA $0160,X: 4; on at
; its BPL): an object of the margins the original's free-slot way (BPL 3 taken), its move made
; held.
wide_mover:
    LDA      WV_OM
    BEQ      @game
    LDA      OBJ_STATUS,X
    BPL      @game
    JSR      extra_of
    BNE      @x
@game:
    LDA      OBJ_STATUS,X
    CHARGE   1
    JMP      $CDC9
@x:
    LDA      OBJ_STATUS,X
    CHARGE   1
    CHARGE   3
    AND      #$04
    BNE      :+
    INC      OBJ_X,X
    BNE      :+
    INC      OBJ_XHI,X
:   JMP      $CDD7

; The slots' fall and removal ($D118, from $D03D, JMP in place of LDA $0160,X: 4; on at its
; BPL): an object of the margins the original's free-slot way (BPL 3 taken), its loop's body
; ($D11D-$D148) made held.
wide_fall:
    LDA      WV_OM
    BEQ      @game
    LDA      OBJ_STATUS,X
    BPL      @game
    JSR      extra_of
    BNE      @x
@game:
    LDA      OBJ_STATUS,X
    CHARGE   1
    JMP      $D11B
@x:
    LDA      OBJ_STATUS,X
    CHARGE   1
    CHARGE   3
    AND      #$04
    BEQ      @side
    LDA      OBJ_Y,X
    CLC
    ADC      $2D
    STA      OBJ_Y,X
    BCC      @tail
    INC      OBJ_YHI,X
@side:
    LDA      OBJ_XHI,X
    BNE      @remove
    LDA      OBJ_YHI,X
    BEQ      @tail
    CPX      #$04
    BCC      @remove
    CMP      #$FF
    BNE      @remove
    LDA      OBJ_Y,X
    BMI      @tail
@remove:
    LDA      #$00
    STA      OBJ_STATUS,X
@tail:
    JMP      $D14B

; The gallery's end ($CDE2, JMP in place of LDA $0160,X: 4; on at its BMI): it waits until slots
; 4-15 are free; an object of the margins (one the original does not have) counts as free: the
; original's way, BMI 2 not taken.
wide_gal_end:
    LDA      WV_OM
    BEQ      @game
    LDA      OBJ_STATUS,X
    BPL      @game
    JSR      extra_of
    BNE      @x
@game:
    LDA      OBJ_STATUS,X
    CHARGE   1
    JMP      $CDE5
@x:
    CHARGE   1
    CHARGE   2
    JMP      $CDE7

; After the game's objects are drawn ($EBF4, JMP in place of LDA $21 / BEQ / JSR $E990: 3, then
; 3 taken, or 2 and the JSR's 6; on at $EBFB): first the pictures with an objects' margin.
wide_after_draw:
    LDA      WV_OM
    BEQ      :+
    JSR      p1_after
:   LDA      $21
    BEQ      @none
    CHARGE   2
    CHARGE   6
    JSR      SPRITES_HIDE
    JMP      $EBFB
@none:
    CHARGE   3
    JMP      $EBFB

; An object's child (bank 12 $8ABE, JMP in place of ASL A / TAY / LDA $9E10,Y: 2 + 2 against the
; JMP's 3, then 4 (5 across a page); on at $8AC3).
wide_child:
    ASL      A
    TAY
    CHARGE   1
    PHP
    LDA      WV_OM
    BEQ      :+
    JSR      child_x
:   PLP
    LDA      CHILD_SCRIPTS,Y
    PHP
    CPY      #$F0
    BCS      :+
    PLP
    CHARGE   4
    JMP      $8AC3
:   PLP
    CHARGE   5
    JMP      $8AC3

; The children's free slot search (bank 12 $8A97: slots 15 to 5, then 4 but in mode $0A; $8AB0:
; slots 3 to 1), each test a JMP in place of LDA $0160,X (4: 3 for the JMP, 1 charged; on at its
; BPL $8ABC). An object of the margins in the slot (extra_of: one the original does not have) is
; given back first (evict_x: the reserve for one the wide edge made ahead, else removed), so the
; test reads the slot free and the game's BPL takes the original's way to the same slot.
.macro FREE_HOOK back
    LDA      WV_OM
    BEQ      :+
    LDA      OBJ_STATUS,X
    BPL      :+
    JSR      p1_evict
:   LDA      OBJ_STATUS,X
    CHARGE   1
    JMP      back
.endmacro
wide_free_a:
    FREE_HOOK $8A9C
wide_free_b:
    FREE_HOOK $8AAC
wide_free_c:
    FREE_HOOK $8AB5

; The test of an object on the screen before it hurts the player from afar ($F3A8, JMP in place
; of LDA $0170,X / AND #$10: 4, 2) and a tile the player's attack breaks ($D279, the same in
; place of LDA $0170,X / ORA #$0C).
wide_seen:
    LDA      WV_OM
    BNE      @x
    LDA      OBJ_STATE2,X
    CHARGE   1
    AND      #$10
    CHARGE   2
    JMP      $F3AD
@x:
    JSR      seen_x
    CHARGE   1
    CHARGE   2
    JMP      $F3AD

wide_break:
    LDA      WV_OM
    BEQ      @game
    JSR      break_x
    BCC      @game
    CHARGE   1                      ; not broken: back to the terrain's caller
    CHARGE   2
    RTS
@game:
    LDA      OBJ_STATE2,X
    CHARGE   1
    ORA      #$0C
    CHARGE   2
    JMP      $D27E

; The script op that lets the player stand on an object ($F552, the op table $F363): its x test
; |object - player| < 24 takes the low bytes only ($F557, JMP in place of LDA $01F0,X / SEC /
; SBC $01F0: 4, 2, 4; on at $F55E). With margins the 16-bit difference is used: an object 256
; pixels away is far.
wide_near:
    LDA      WV_OM
    BNE      @x
    LDA      $01F0,X
    CHARGE   1
    SEC
    CHARGE   2
    SBC      $01F0
    CHARGE   4
    JMP      $F55E
@x:
    JSR      near_x
    CHARGE   1
    CHARGE   2
    CHARGE   4
    JMP      $F55E

; The gallery's aim (modes 4 and 5: slot 0 is the sight; $CE23, JMP in place of LDA $01F0 / SEC /
; SBC $0B: 4, 2, 3; on at $CE29): the game keeps it in [16, 240] of the screen.
wide_aim:
    LDA      WV_OM
    BEQ      aim_game
    JMP      aim_x
aim_game:
    LDA      OBJ_X
    CHARGE   1
    SEC
    CHARGE   2
    SBC      CAMERA_X
    CHARGE   3
    JMP      AIM_BACK

; A in slot X's object of the margins (1, Z clear) or not (0): an entry the wide edge made ahead
; of the game's own column and still in its slot, a child of one, or one the band kept past the
; original's (WV_GONE: the original removed it at its band test, $F283). An object only now past
; the band, its band test not yet run, is still the original's: its script, its removal and its
; moves run in the game's time this frame as in the original (band_x, wide_post). X and Y kept.
extra_of:
    LDA      WV_MADE_HI,X
    BEQ      :+
    LDA      WV_ALIVE,X
    BNE      @yes
:   LDA      WV_CHILD,X
    ORA      WV_GONE,X
    BNE      @yes
    LDA      #$00
    RTS
@yes:
    LDA      #$01
    RTS

; The hold on, or back to its base (WV_HB: 1 while an object of the margins' update runs).
hold_on:
    PHP
    PHA
    LDA      #$01
    STA      WIDE_HOLD
    PLA
    PLP
    RTS
hold_off:
    PHP
    PHA
    LDA      WV_HB
    STA      WIDE_HOLD
    PLA
    PLP
    RTS

; A charge of n cycles: the machine runs them now (an interrupt taken in them: game time, the core's).
; A debt of n: the machine stays held as long once the zone is left.
charge_1:
    PHP
    PHA
    LDA      #1
    BNE      charge_go
charge_2:
    PHP
    PHA
    LDA      #2
    BNE      charge_go
charge_3:
    PHP
    PHA
    LDA      #3
    BNE      charge_go
charge_4:
    PHP
    PHA
    LDA      #4
    BNE      charge_go
charge_5:
    PHP
    PHA
    LDA      #5
    BNE      charge_go
charge_6:
    PHP
    PHA
    LDA      #6
    BNE      charge_go
charge_go:
    STA      WIDE_CHARGE
    PLA
    PLP
    RTS
debt_1:
    PHP
    PHA
    LDA      #1
    STA      WIDE_DEBT
    PLA
    PLP
    RTS

debt_18:
    PHP
    PHA
    LDA      #18
    STA      WIDE_DEBT
    PLA
    PLP
    RTS

; The NMI (the vector at $FFFA points here, then the game's $E5A2). A state made without the pack
; (or by one before this layout) has the zone's hold off: its first NMI, which comes before any
; hook from a state made at a frame's end, turns it on, and gives back the 18 cycles its own
; first instructions took before the hold (STA 4, LDA 4, AND 2, BNE 2, LDA 2, STA 4) as a debt.
; With the hold on (every other NMI) the whole path is held: no time.
; Such a state may also carry the hack's RAM of an earlier session with the pack (a state made
; with the pack off after one with it): no hook may read it before wide_frame runs, so the hack's
; RAM is set as at power-on (zero: $5200-$52FF, $5500-$56FF but the saved registers $5631-$5637)
; and the second page's sprites hidden; the overclock is 0 until wide_frame sets it.
wide_nmi:
    STA      WV_NA
    LDA      WIDE_LAYOUT
    AND      #$40
    BNE      @on
    LDA      #LAYOUT
    STA      WIDE_LAYOUT
    STX      WV_SX
    LDX      #$00
    TXA
@zero:
    STA      EXT + $200,X
    STA      EXT + $500,X
    CPX      #$31
    BCC      :+
    CPX      #$38
    BCC      :++
:   STA      EXT + $600,X
:   INX
    BNE      @zero
    STA      WIDE_OVERCLOCK
    LDA      #$F8
@hide:
    STA      PAGE2,X
    INX
    INX
    INX
    INX
    BNE      @hide
    LDX      WV_SX
    DEBT     18
@on:
    LDA      WV_NA
    JMP      NMI_GAME
NMI_GAME        = $E5A2

; A long charge (WV_CL:WV_CH cycles, a spawn the hack stands in for) in runs of 4, the
; remainder first: an interrupt waits 3 cycles at most past its instruction's end.
charge_long:
    PHP
    PHA
    LDA      WV_CL
    AND      #$03
    BEQ      @runs
    STA      WIDE_CHARGE
@runs:
    LSR      WV_CH
    ROR      WV_CL
    LSR      WV_CH
    ROR      WV_CL
@run:
    LDA      WV_CL
    ORA      WV_CH
    BEQ      @done
    LDA      #4
    STA      WIDE_CHARGE
    LDA      WV_CL
    SEC
    SBC      #$01
    STA      WV_CL
    BCS      @run
    DEC      WV_CH
    JMP      @run
@done:
    PLA
    PLP
    RTS

; The calls into the code's page 1 (cold code: the wide edge, the records, the reserve, the
; pictures): the zone shows page 1 at $2800-$2FFF for the call ($500B = $C1, the extension's
; data kept), then the page it showed (a call from page 1 itself, the spawn, keeps page 1). C,
; X and Y as the callee leaves them.
.macro P1_CALL target
    LDA      WIDE_ZONE
    PHA
    LDA      #ZONE_PAGE1
    STA      WIDE_ZONE
    JSR      target
    PLA
    STA      WIDE_ZONE
    RTS
.endmacro
p1_col:
    P1_CALL  col_x
p1_entry:
    P1_CALL  entry_x
p1_after:
    P1_CALL  after_x
p1_edge:
    P1_CALL  edge_start
p1_records:
    P1_CALL  records_frame
p1_clear:
    P1_CALL  records_clear
p1_evict:
    P1_CALL  evict_x

; ---------------------------------------------------------------------------------------------
; The frame's settings (the main loop's end, $E455, in place of JMP $E427: each frame the game
; runs, its logic and its sprites done, before its wait for the NMI): the margin asked for, the
; layout, the second sprite page's sprites of the last frame not placed again hidden, the next
; frame's objects' margin (OM, the host's margin at most OM_MAX in a side-scrolling mode in play
; with margin_enemies on, else 0: the original), the area's records, the overclock (no_slowdown's
; alone: the hack's code takes no frame time). The game's X and Y kept for its wait.
wide_frame:
    STX      WV_FX
    STY      WV_FY
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    LDA      #LAYOUT
    STA      WIDE_LAYOUT
    LDA      #$00
    STA      WV_HB
    STA      WIDE_HOLD
    JSR      frame_hide             ; the last frame's sprites past this frame's
    LDX      #$00                   ; the objects' margin, and in play or not
    LDA      MODE
    CMP      #$0A
    BCS      @off
    LDA      SUBSTATE               ; the mode's start (0): not in play yet
    BEQ      @off
    LDX      #$FF
    LDA      WIDE_OPTIONS
    AND      #OPT_ENEMIES
    BEQ      @om
    LDA      WIDE_HOST
    CMP      #OM_MAX
    BCC      :+
    LDA      #OM_MAX
:   AND      #$F0
    JMP      @om
@off:
    LDA      #$00
@om:
    STX      WV_PLAY
    STA      WV_OM
    BNE      @play
    LDA      WV_DIRTY               ; records left from play: cleared
    BEQ      @clock
    LDA      #$00
    STA      WV_DIRTY
    JSR      p1_clear
    JMP      @clock
@play:
    LDA      #$01
    STA      WV_DIRTY
    JSR      p1_edge
    JSR      p1_records
@clock:
    LDA      WIDE_OPTIONS
    AND      #OPT_NO_SLOWDOWN
    BNE      :+
    STA      WIDE_OVERCLOCK
:   LDX      WV_FX
    LDY      WV_FY
    JMP      MAIN_LOOP

; The second page's sprites of the last frame past this frame's hidden.
frame_hide:
    LDX      WV_P2OLD
    CPX      WV_P2N
    BCC      @done
    BEQ      @done
    LDA      #$F8
:   DEX
    DEX
    DEX
    DEX
    STA      PAGE2,X
    CPX      WV_P2N
    BNE      :-
@done:
    LDA      #$FF                   ; the asleep states kept again from this frame
    STA      WV_CSLOT
    LDA      WV_P2N
    STA      WV_P2OLD
    LDA      #$00
    STA      WV_P2N
    RTS

; The drawn object's (OBJ_SLOT) asleep state, kept for its next sprites (A, Z clear when asleep;
; X kept): its sprites' tests call it for each.
sleep_cached:
    LDA      OBJ_SLOT
    CMP      WV_CSLOT
    BEQ      @hit
    STA      WV_CSLOT
    STX      WV_XS2
    TAX
    JSR      is_asleep
    STA      WV_CASLEEP
    LDX      WV_XS2
    LDA      WV_CASLEEP
    RTS
@hit:
    LDA      WV_CASLEEP
    RTS


; Enemies in the margins (the component margin_enemies).
;
; The game keeps an object's x in the world on 16 bits ($0200 high, $01F0 low) and every test
; between objects in the world (the collisions $FACE/$FB06, the moves and the turns towards the
; player $F778-$F7E4): an object in a margin acts and collides as on the screen. It removes the
; objects past [-112, 368) of the camera ($F283). Its stage's list makes an entry when the game
; draws its metatile at the screen's edge (the column the camera's plus 17 scrolling right,
; less 1 scrolling left: $EEE3, $EEF0, the spawn's test $FE05 for each metatile drawn), each
; entry in its own slot (the low nibble of its second byte; a slot in use: the entry is not made,
; $FEB8). The sprite build (bank 10) leaves out a sprite past the screen's edge ($80B5, $81D9).
;
; The hack moves the band out by the objects' margin OM (the host's margin, at most OM_MAX),
; makes the entries of the column OM/16 past the game's (the wide view's edge), and draws the
; sprites that fall in a margin on the second sprite page; the game's page keeps exactly its own
; sprites. An entry the wide edge made is not made again at the game's own column (WV_MADE, per
; slot): an enemy killed in a margin stays killed, as the original's never was there.

WV_SXH          = EXT + $205    ; the sprite's x high byte (path A, between its x and y tests)
WV_DIRR         = EXT + $206    ; the last wide column made scrolling right, and its flag
WV_RSET         = EXT + $207
WV_DIRL         = EXT + $208    ; the same scrolling left
WV_LSET         = EXT + $209
WV_MAPLO        = EXT + $20A    ; the area of the records (the map's pointer)
WV_MAPHI        = EXT + $20B
WV_COL          = EXT + $20C    ; the column being made
WV_END          = EXT + $20D    ; the sweep's last column
WV_WIDE         = EXT + $20E    ; the hack's own read of the list is running
WV_ROW          = EXT + $20F    ; the scan's row
WV_SAVE1D       = EXT + $210    ; the game's $1D, $1E, $25, $26 kept across the hack's read
WV_SAVE1E       = EXT + $211
WV_SAVE25       = EXT + $212
WV_SAVE26       = EXT + $213
WV_STEP         = EXT + $214    ; the entry's length in the list (5, or 6 in mode 1)
WV_M            = EXT + $215    ; the band: the slot's margin, t (x less the camera plus 112 + m)
WV_TLO          = EXT + $216
WV_THI          = EXT + $217
WV_STARTED      = EXT + $218    ; the area's edges made at its start
WV_YSAVE        = EXT + $219    ; scratch: Y, X kept
WV_XSAVE        = EXT + $21A
WV_FORCE        = EXT + $21B    ; the hack's spawn makes the entry wherever it is, awake
WV_ROUTE        = EXT + $21C    ; the sprite goes to the second page
WV_RIX          = EXT + $21D    ; the reserve's record being tried
WV_SIX          = EXT + $21E    ; the picture being drawn
WV_SX2          = EXT + $2DF    ; scratch
WV_MADE_LO      = EXT + $220    ; per slot: the list entry the wide edge made (high 0: none),
WV_MADE_HI      = EXT + $230
WV_MCOL         = EXT + $240    ; its column and row,
WV_MROW         = EXT + $250
WV_ALIVE        = EXT + $260    ; the slot still holds it,
WV_SLEEP        = EXT + $270    ; asleep (1 its first frame to run, 2 asleep),
WV_SPLO         = EXT + $280    ; its script when it fell asleep,
WV_SPHI         = EXT + $290
WV_CAP          = EXT + $2A0    ; its picture's record + 1 being kept ($FF: none)
WV_RVLO         = EXT + $2B0    ; the reserve: RES_SIZE records of a list entry (high 0: free),
WV_RVHI         = EXT + $2B8
WV_RVCOL        = EXT + $2C0    ; its column, row and slot
WV_RVROW        = EXT + $2C8
WV_RVSLOT       = EXT + $2D0
WV_ELO          = EXT + $2D8    ; a record's entry, column and row; scratch
WV_EHI          = EXT + $2D9
WV_RC           = EXT + $2DA
WV_RR           = EXT + $2DB
WV_RY           = EXT + $2DC
WV_ATTR         = EXT + $2DD
WV_PICT         = EXT + $2DE    ; a picture is being drawn
WV_CHILD        = EXT + $2E0    ; per slot: a child of an entry the wide edge made (its parent's
                                ; slot + 1)
WV_SROT         = EXT + $601    ; the pictures' turning start
WV_SCNT         = EXT + $602    ; the pictures left to draw
WV_CSLOT        = EXT + $629    ; the slot whose asleep state is kept ($FF: none)
WV_CASLEEP      = EXT + $62A
WV_XS2          = EXT + $62B
WV_SLLO         = EXT + $500    ; the sleepers' pictures: SL_SIZE records of a list entry (high 0:
WV_SLHI         = EXT + $508    ; free), its column, row and slot, its place in the world,
WV_SLCOL        = EXT + $510
WV_SLROW        = EXT + $518
WV_SLSLOT       = EXT + $520
WV_SLXLO        = EXT + $528
WV_SLXHI        = EXT + $530
WV_SLYLO        = EXT + $538
WV_SLYHI        = EXT + $540
WV_SLN          = EXT + $548    ; its sprites (SL_SPRITES at most: x and y less the object's,
WV_SLDX         = EXT + $800    ; tile, attributes, at 16 x the record + the sprite)
WV_SLDY         = EXT + $880
WV_SLT          = EXT + $900
WV_SLA          = EXT + $980
SL_SPRITES      = 16
SPRITES_HIDE    = $E990         ; hides the page's sprites left ($21 of them from $1B)

OBJ_STATUS      = $0160         ; bit 7 active
OBJ_X           = $01F0
OBJ_XHI         = $0200
COLUMN          = $1D           ; the metatile column and row the game draws
ROW             = $1E
DRAW_DIR        = $BD           ; the draw's side: $80 right, $40 left, $10/$20 down/up
LISTS           = $BB           ; the stage's lists: a word per screen
LAST_SCREEN     = $AC
LIST_SIDES      = $036D         ; the lists' sides (0: entries from the right, a flag for the left)
MAP_PTR         = $9E
OBJ_SLOT        = $2D           ; the object the loops (update, draw) are on
BANK_NOW        = $0E
.ifndef MAP_BANK
MAP_BANK        = $DFC2         ; maps 16 KiB bank A at $8000 (A kept in $0E; Japan: $DFA3)
.endif
LIST_BANK       = $06
TILE_DRAW       = $F99E         ; the metatile's record and the spawn's test
ENTRY_MAKE      = $FEB3         ; the spawn of the entry at ($25),Y (Y: its slot's byte)
BAND_BACK       = $F29A         ; the band's test, after the x less the camera
FIRST_ROWS      = $EDF6         ; per mode: the map's band of rows (ROM tables)
END_ROWS        = $EE00

; Carry set when object X is past the original's band of the camera ([-112, 368): $F283), where
; the original game would have removed it.
past_band:
    LDA      OBJ_X,X
    SEC
    SBC      CAMERA_X
    STA      WV_TLO
    LDA      OBJ_XHI,X
    SBC      CAMERA_X_HIGH
    STA      WV_THI
    LDA      WV_TLO                 ; t = x - camera + 112
    CLC
    ADC      #112
    STA      WV_TLO
    BCC      :+
    INC      WV_THI
:   LDA      WV_THI
    BMI      @past                  ; t < 0
    CMP      #$02
    BCS      @past
    CMP      #$01
    BCC      @in
    LDA      WV_TLO                 ; t in [256, 512): past from 480 ($1E0)
    CMP      #$E0
    BCS      @past
@in:
    CLC
    RTS
@past:
    SEC
    RTS

; The camera's metatile column (as $F115), in A.
camera_column:
    LDA      CAMERA_X_HIGH
    STA      WV_HI
    LDA      CAMERA_X
    LSR      WV_HI
    ROR      A
    LSR      WV_HI
    ROR      A
    LSR      WV_HI
    ROR      A
    LSR      WV_HI
    ROR      A
    RTS

; Z clear when slot X is asleep.
is_asleep:
    LDA      WV_SLEEP,X
    CMP      #$02
    BNE      :+
    LDA      SCRIPT_LO,X            ; still the same: its script as when it fell asleep
    CMP      WV_SPLO,X
    BNE      @woke
    LDA      SCRIPT_HI,X
    CMP      WV_SPHI,X
    BNE      @woke
    LDA      #$01
    RTS
@woke:
    LDA      #$00
    STA      WV_SLEEP,X
:   LDA      #$00
    RTS

; The object loop's call of the script ($F20D, in place of JSR $F263): not run while asleep.
ai_x:
    LDA      WV_SLEEP,X
    CMP      #$01
    BNE      :+
    LDA      #$02                   ; its first frame: run, asleep from the next
    STA      WV_SLEEP,X
    JSR      OBJ_RUN
    LDA      $B7                    ; (the game stores $B7/$B8 back after the call)
    STA      WV_SPLO,X
    LDA      $B8
    STA      WV_SPHI,X
    RTS
:   JSR      is_asleep              ; asleep until the game's own column reaches its entry
    BEQ      @run                   ; (entry_x) or it is hit (is_asleep), even on the screen:
.ifdef WAKE_ON_SCREEN
    JSR      on_screen
    BCC      :+
    LDA      #$00
    STA      WV_SLEEP,X
    JMP      OBJ_RUN
:
.endif
    RTS
@run:
    JMP      OBJ_RUN

; The object loop's moves and terrain ($F21D, in place of JSR $F225): not while asleep.
post_x:
    JSR      is_asleep
    BEQ      :+
    RTS
:   JMP      OBJ_AFTER

; Carry set when object X's x is on the screen (0 to 255 past the camera).
.ifdef WAKE_ON_SCREEN
on_screen:
    LDA      OBJ_X,X
    SEC
    SBC      CAMERA_X
    LDA      OBJ_XHI,X
    SBC      CAMERA_X_HIGH
    CLC
    BNE      :+
    SEC
:   RTS
.endif

; The tint flag (1: grey) of the object being drawn ($2D), in A.
sprite_tint:
    LDA      WV_PICT                ; a sleeper's picture
    BNE      @tint
    JSR      sleep_cached
    BEQ      @no
@tint:
    LDA      WIDE_OPTIONS
    AND      #OPT_TINT
    BEQ      @no
    LDA      #$01
@no:
    RTS

; ---------------------------------------------------------------------------------------------
; The sprites. Path A ($80A5, one sprite at an offset): its x's test ($80B2, in place of TXA /
; ADC $32, the game's BNE kept: Z set to go on) and its y's ($80C3, the same with $28): a sprite
; in a margin goes to the second page, the game's page left as without the hack. Path B ($818F,
; a grid of sprites): its x's test ($81D9, in place of LDA $30 / BNE / LDY $2E).

OPT_ATTACKS_4_3 = $80           ; bit 7: vice_attacks_4_3

; Puts a sprite on the second page: y $2B, tile WV_HI, attributes A, x $2F, its x's high byte
; WV_SXH; greyed when its object is asleep with the tint; kept in its picture when it is a
; sleeper being kept. 64 at most.
page2_put:
    STY      WV_PY
    LDX      WV_P2N
    CPX      #$FC
    BCS      @full
    STA      PAGE2 + 2,X
    LDA      WV_PICT
    BNE      :+
    LDA      PAGE2 + 2,X
    JSR      capture_sprite
:   LDX      WV_P2N
    LDA      WV_HI
    STA      PAGE2 + 1,X
    LDA      $2F
    STA      PAGE2 + 3,X
    LDA      $2B
    STA      PAGE2,X
    LDA      WV_SXH
    STA      PAGE2_HI,X
    JSR      sprite_tint
    STA      PAGE2_HI + 1,X
    TXA
    CLC
    ADC      #$04
    STA      WV_P2N
@full:
    LDX      $1B                    ; X as the game's sprite paths leave it
    LDY      WV_PY
    RTS

; ---------------------------------------------------------------------------------------------
; The reserve (margin_reserve) and the slotless sleepers (margin_freeze_slotless).
;
; Each entry of the game has its own slot: an entry the wide edge reaches while its slot is in use,
; or whose slot the game's own entry takes back (wide_entry), waits as a record of its list entry
; (RES_SIZE records), made by the game's spawn as soon as its slot is free and its place is still
; out of the screen; the game's own column drops the record and makes the entry itself, as the
; original does. With the slotless sleepers, an asleep enemy gives its slot back: at the frame
; after it fell asleep its sprites, drawn on the second page, are kept as a picture (SL_SIZE
; records of 8 sprites), the slot freed; each frame the picture is drawn at its place (after the
; game's sprites), dropped past the band; on the screen or at the game's own column the entry is
; made again by the game's spawn, in its slot.

OPT_RESERVE     = $02           ; bit 9 (the options' second byte): margin_reserve
OPT_SLOTLESS    = $04           ; bit 10: margin_freeze_slotless
RES_SIZE        = 8
SL_SIZE         = 8
SCREEN_Y        = $A5           ; the sprites' y origin of the build (the camera down or 0)
OBJ_Y           = $0210
OBJ_YHI         = $0220
SCREEN_OX       = $31           ; the object drawn: its screen x (16 bits), y
SCREEN_OXHI     = $32
SCREEN_OY       = $27

; A sprite of the drawn object kept in its picture (page2_put, the sprite on the second page):
; offsets from the object's screen place, tile WV_HI, attributes in A (kept).
capture_sprite:
    PHA
    STX      WV_XSAVE
    LDX      OBJ_SLOT
    LDA      WV_CAP,X
    BEQ      @done
    CMP      #$FF
    BEQ      @done
    SEC
    SBC      #$01
    TAY
    LDA      WV_SLN,Y
    CMP      #SL_SPRITES
    BCS      @done
    STA      WV_SX2                 ; record Y x 16 + sprite n
    TYA
    ASL      A
    ASL      A
    ASL      A
    ASL      A
    CLC
    ADC      WV_SX2
    TAX
    LDA      $2F                    ; x and y less the object's
    SEC
    SBC      SCREEN_OX
    STA      WV_SLDX,X
    LDA      $2B
    SEC
    SBC      SCREEN_OY
    STA      WV_SLDY,X
    LDA      WV_HI
    STA      WV_SLT,X
    PLA
    PHA
    STA      WV_SLA,X
    LDA      WV_SLN,Y
    CLC
    ADC      #$01
    STA      WV_SLN,Y
@done:
    LDX      WV_XSAVE
    PLA
    RTS
; ---------------------------------------------------------------------------------------------
; The aids (components: their hooks are applied only while their option is on).

; No slowdown (no_slowdown): the NMI's INC $0F / INC $94 ($E5C1): nearly a frame more of CPU
; time (overclock 255) before the next, then the game's two counts.
wide_clock:
    LDA      #$FF
    STA      WIDE_OVERCLOCK
    INC      $0F
    INC      $94
    RTS

; Smooth scrolling (smooth_scroll): the main loop's call of its wait for the NMI ($E427, in place
; of JSR $E97B), its frame done: the camera the next picture is scrolled to, in play (a
; side-scrolling mode past its start, or driving): across $0C:$0B, down $0D (the camera moves by
; whole pixels: no fraction), the status bar's top line under the playfield.
PLAYFIELD_END   = 200           ; the status bar's first line (its IRQ split)
NMI_WAIT        = $E97B
wide_smooth:
    LDA      $0F                    ; the frame done before its NMI only (a frame done late, a
    CMP      $11                    ; slowdown, is shown a picture late: no report)
    BNE      @done
    LDX      MODE
    CPX      #$0B
    BCS      @done
    LDA      SUBSTATE
    BEQ      @done
    CPX      #$0A                   ; driving: the whole playfield scrolls with the camera
    BEQ      :+
    LDA      FIRST_ROWS,X           ; a side-scrolling mode whose map fills the playfield (not
    BNE      @done                  ; the ones with a scenery the IRQ's splits scroll at other
    LDA      END_ROWS,X             ; speeds, modes 2, 6, 7 and 8: no report)
    CMP      #12
    BCC      @done
:   LDA      CAMERA_X
    STA      REPORT + 1
    LDA      CAMERA_X_HIGH
    STA      REPORT + 2
    LDA      CAMERA_Y
    STA      REPORT + 4
    LDA      #$00
    STA      REPORT + 5
    LDA      #PLAYFIELD_END
    STA      REPORT + 7
    LDA      #$15                   ; x, y, the playfield's bottom
    STA      REPORT
@done:
    JMP      NMI_WAIT
CAMERA_Y        = $0D

; Invincible (invincible): the player's life ($0280) is taken only by $FCD0 (the enemies' touch
; $DDB0, the hurting tiles $D253, the shots that hit from afar $F3B2, the crushing $DD3B, the
; cars of the driving stages $FAA0); its SBC $27 is made SBC #$00 (bytes only). The time running
; out kills too ($FD7F): it stops at 1 (wide_time). The pits still kill ($CA61).
wide_time:
    LDA      $035E                  ; in place of DEC $035E, its BNE kept: Z clear (the time's
    CMP      #$02                   ; display goes on), the time kept at 1
    BCC      :+
    DEC      $035E
:   LDA      #$01
    RTS

; Level select (level_select): the debug test of the main loop ($E4C2, in place of LDA $93 /
; LSR, the game's BCC kept): Select newly pressed during a scene (mode $0B: the title, the story
; between the stages, the game over) opens the game's own stage menu (mode $0D, $E4D2, the one
; its debug mode gives to the second pad's B): Up and Down choose the stage ($92, 0-21), A starts
; it through its scene.
PAD_NEW         = $07           ; the first pad's buttons newly pressed (Select $20)
DEBUG           = $93
STAGE_MENU      = $E4D2         ; mode $0D set, as from the debug test
wide_level:
    LDA      MODE
    CMP      #$0B
    BNE      @game
    LDA      PAD_NEW
    AND      #$20
    BEQ      @game
    PLA                             ; the menu, then back to the main loop (the debug test's
    PLA                             ; caller)
    JMP      STAGE_MENU
@game:
    DEBT     1                      ; (LDA 3 + LSR 2 against the JSR's 6)
    LDA      DEBUG
    LSR      A
    RTS

; (A test build's log of the entries made: their pointers at EXT + $C00, 128 at most.)
.ifdef ENTRYLOG
log_entry:
    PHA
    LDA      OBJ_STATUS,X
    BMI      :+
    STY      WV_RY
    LDY      EXT + $BFF
    BMI      :+
    LDA      $25
    STA      EXT + $C00,Y
    LDA      $26
    STA      EXT + $C80,Y
    INC      EXT + $BFF
    LDY      WV_RY
:   PLA
    RTS
.endif

resident_end:
.assert resident_end <= $2800, error, "the resident code past $27FF"
.res $2800 - *, $FF

; ---------------------------------------------------------------------------------------------
; Page 0 ($2800-$2FFF, shown but for the calls into page 1): the margins' paths of the hooks.

; The band's margin for slot X: OM, but 0 (the original's) for the player's attacks (slots 1-3:
; the hit loop $F860 tries slots 4-15 only) with the attacks 4:3.
band_margin:
    CPX      #$04
    BCS      :+
    LDA      WIDE_OPTIONS
    AND      #OPT_ATTACKS_4_3
    BEQ      :+
    LDA      #$00
    RTS
:   LDA      MODE                   ; the galleries (modes 4 and 5) at their last screen: the
    CMP      #$04                   ; original's band, for their end waits on the slots 4-15
    BEQ      :+                     ; ($CDB5-$CDEA) as the original's does
    CMP      #$05
    BNE      :++
:   LDA      CAMERA_X_HIGH
    CMP      LAST_SCREEN
    BCC      :+
    LDA      #$00
    RTS
:   LDA      WV_OM
    RTS

; The removal band ($F28E, in place of LDA $01F0,X / SEC / SBC $0B / TAY / LDA $0200,X / SBC $0C):
; without an objects' margin the game's own test (on at $F29A); with one, kept while
; -112 - m <= x - camera < 368 + m (m the slot's band margin).
band_x:
    JSR      past_band              ; in the original's band: the game's own test
    BCS      @past
    JMP      band_game
@past:
    CHARGE   1                      ; past it (held if it was already): the game's removal from
    CHARGE   2                      ; $F28E, instruction by instruction: the six of band_game,
    CHARGE   3                      ; then STA 3, TYA, CLC, ADC, TAY 2 each, LDA 3, ADC, BEQ, CMP 2
    CHARGE   2                      ; each, BCS 3 taken (its t's high byte 2 and up, or negative)
    CHARGE   4                      ; or BCS, CPY, BCC 2 each (1), LDA 2, STA 5, RTS 6
    CHARGE   3
    CHARGE   3
    CHARGE   2
    CHARGE   2
    CHARGE   2
    CHARGE   2
    CHARGE   3
    CHARGE   2
    CHARGE   2
    CHARGE   2
    LDA      WV_THI
    CMP      #$01
    BEQ      :+
    CHARGE   3
    JMP      :++
:   CHARGE   2
    CHARGE   2
    CHARGE   2
:   CHARGE   2
    CHARGE   5
    CHARGE   6
    JSR      band_margin
    STA      WV_M
    LDA      OBJ_X,X                ; t = x - camera + 112 + m, 16 bits
    SEC
    SBC      CAMERA_X
    STA      WV_TLO
    LDA      OBJ_XHI,X
    SBC      CAMERA_X_HIGH
    STA      WV_THI
    LDA      WV_TLO
    CLC
    ADC      #112
    STA      WV_TLO
    BCC      :+
    INC      WV_THI
:   LDA      WV_TLO
    CLC
    ADC      WV_M
    STA      WV_TLO
    BCC      :+
    INC      WV_THI
:   LDA      WV_THI
    BMI      @remove                ; t < 0
    LDA      WV_M                   ; the band's width 480 + 2m ($1E0 + 2m)
    ASL      A
    STA      WV_LO
    LDA      #$01
    ADC      #$00
    STA      WV_HI
    LDA      WV_LO
    CLC
    ADC      #$E0
    STA      WV_LO
    BCC      :+
    INC      WV_HI
:   LDA      WV_TLO                 ; t below it: kept
    CMP      WV_LO
    LDA      WV_THI
    SBC      WV_HI
    BCS      @remove
@keep:
    LDA      #$01                   ; kept past the original's band: from now on an object the
    STA      WV_GONE,X              ; original has removed (extra_of), wherever it goes
    LDA      WV_HB                  ; its first frame past it (not held yet): the original runs
    BNE      :+                     ; its moves ($F21D) on the object it has removed, status 0;
    LDA      OBJ_STATUS,X           ; so do they, in the game's time (wide_post puts the status
    STA      WV_KST                 ; back after them)
    LDA      #$00
    STA      OBJ_STATUS,X
    INX
    STX      WV_KSL
    DEX
:   RTS
@remove:
    LDA      #$00                   ; removed as the game removes it, its record dropped (it
    STA      OBJ_STATUS,X           ; may be made again)
    STA      WV_MADE_HI,X
    STA      WV_ALIVE,X
    STA      WV_SLEEP,X
    RTS

; An object's child (bank 12 $8ABE, wide_child: its shots, the pieces
; it throws, made in a free slot 4-15 at its place): marked when its parent is an entry the wide
; edge made, so that the game's own entry takes that slot back as from its parent.
child_x:
    LDA      #$00
    STA      WV_CHILD,X
    STA      WV_ALIVE,X             ; (the slot's object: no longer an entry the wide edge made)
    STA      WV_GONE,X
    STY      WV_YSAVE
    LDY      OBJ_SLOT
    LDA      WV_MADE_HI,Y           ; its parent an entry the wide edge made ahead: the parent's
    BEQ      :+                     ; slot + 1
    INY
    TYA
    STA      WV_CHILD,X
:   LDY      WV_YSAVE
    RTS
CHILD_SCRIPTS   = $9E10         ; bank 12: the children's scripts

; The stand-on op's x difference in 16 bits ($F557): A the low byte and C as the game's SBC when
; the difference is in [-255, 255], else A = $FF and C set (the game's CMP #24 then fails).
near_x:
    LDA      $01F0,X
    SEC
    SBC      $01F0
    PHA
    LDA      $0200,X
    SBC      $0200
    BEQ      @pos
    CMP      #$FF
    BNE      @far
    PLA
    BEQ      @far2
    CLC
    RTS
@pos:
    PLA
    SEC
    RTS
@far:
    PLA
@far2:
    LDA      #$FF
    SEC
    RTS

; The game's test of an object on the screen before it hurts the player from afar ($F3A8, in place
; of LDA $0170,X / AND #$10, its BNE kept: Z set to hurt): with an objects' margin, an object in
; the wide view (the margins show it) hurts as one on the screen does.
seen_x:
    LDA      OBJ_X,X
    SEC
    SBC      CAMERA_X
    STA      WV_LO
    LDA      OBJ_XHI,X
    SBC      CAMERA_X_HIGH
    BEQ      @yes
    CMP      #$FF
    BEQ      @left
    CMP      #$01
    BNE      @no
    LDA      WV_LO
    CMP      WV_OM
    BCS      @no
    BCC      @yes
@left:
    LDA      WV_LO
    CLC
    ADC      WV_OM
    BCC      @no
@yes:
    LDA      #$00
    RTS
@no:
    LDA      #$01
    RTS
OBJ_STATE2      = $0170         ; bit 4: off the screen at its last draw

; A tile the player's attack breaks ($D279, in place of LDA $0170,X / ORA #$0C): the game keeps
; 32 columns of the map in RAM ($0400, $0500: the column modulo 32), and draws them at the screen's
; edge as the camera moves: the camera's column c less 1 at the left ($EEF0), c + 17 at the right
; ($EEEA), so the ring holds the columns c - 14 to c + 17. With an objects' margin an attack (an
; object kept past the original's band, a shot flying on) reaches farther than the original's
; band [-112, 368), that is the columns c - 7 to c + 22:
; - left, a tile 15 columns and more left of c lands on the ring's slot of a column right of the
;   screen (c + 17 and less);
; - right, a tile 23 columns and more right of c lands on the slot of c - 9 and nearer: the columns
;   the left margin shows (c - 8 to c - 1 at 128 pixels) and its objects stand on.
; Such a tile is not broken (the game draws its column from the map again when the camera brings
; it in, as for any column). Between the two, the game's own: the original too breaks a tile in
; c + 18 to c + 22 (its band reaches 368) and writes the slots of c - 14 to c - 10, which nothing
; on the screen or in the original's band uses (the left band ends at c - 7) and the camera draws
; again from the map before any of them comes into the left margin.
break_x:
    JSR      camera_column
    STA      WV_LO
    LDA      COLUMN
    SEC
    SBC      WV_LO                  ; d = column - c (modulo 256)
    CLC
    ADC      #14                    ; d + 14 in [0, 37): c - 14 to c + 22, the game's
    CMP      #37
    BCC      @game
    SEC                             ; not broken: back to the terrain's caller
    RTS
@game:
    CLC
    RTS

; ---------------------------------------------------------------------------------------------
; Asleep enemies (margin_freeze, its tint margin_freeze_tint). An entry the wide edge makes runs
; its script for its first frame (its picture, its box) and then waits, its script and its moves
; not run, until the place the game makes it is reached (the game's own column, wide_entry) or it
; comes onto the screen; a hit (its script changed by the game, $F8B3) wakes it too. Its sprites,
; on the second page wherever it is, greyed with the tint.

OPT_FREEZE      = $20           ; bit 5: margin_freeze
OPT_TINT        = $40           ; bit 6: margin_freeze_tint
SCRIPT_LO       = $02BF         ; an object's script pointer
SCRIPT_HI       = $02CE
OBJ_RUN         = $F263         ; runs the object's script ($B8:$B7) for this frame
OBJ_AFTER       = $F225         ; its moves and its terrain

; Z set when the sprite of x WV_SXH:$2F is drawn, WV_ROUTE 1 when it goes to the second page: in
; a margin of OM, or anywhere for an asleep object (its sprites greyed there); on the screen
; otherwise, the game's page. A sprite of the player's attacks (slots 1-3) with the attacks 4:3
; stays out of the margins.
sprite_in_view:
    LDA      #$00
    STA      WV_ROUTE
    LDA      WV_OM
    BNE      :+
    LDA      WV_SXH                 ; no objects' margin: the game's test
    RTS
:   LDA      OBJ_SLOT
    BEQ      @kind
    CMP      #$04
    BCS      @kind
    LDA      WIDE_OPTIONS
    AND      #OPT_ATTACKS_4_3
    BEQ      @kind
    LDA      WV_SXH                 ; an attack, 4:3: the game's test
    RTS
@kind:
    JSR      sleep_cached
    STA      WV_ROUTE
    LDA      WV_SXH
    BEQ      @yes
    CMP      #$FF
    BEQ      @left
    CMP      #$01
    BNE      @no
    LDA      $2F                    ; right: x - 256 < OM
    CMP      WV_OM
    BCS      @no
    BCC      @margin
@left:
    LDA      $2F                    ; left: x - 256 + OM >= 0
    CLC
    ADC      WV_OM
    BCC      @no
@margin:
    LDA      #$01
    STA      WV_ROUTE
@yes:
    LDA      #$00
    RTS
@no:
    LDA      #$01
    RTS

; Path A's x test with an objects' margin: the game goes on (Z set) for a sprite on the screen,
; skips one out of the wide view (its cycles as the fast path's); one in a margin goes to the
; second page here, its y's test the game's ($80B7-$80C6, made by the hack on the hack's time),
; then the game's skip ($80F3: TXA 2, ADC 3 against the JMP's 3, BNE 3 taken), its $2B kept.
sxa_x:
    TXA
    ADC      $32
    CHARGE   2
    STA      WV_SXH
    JSR      sprite_in_view
    BNE      @out
    LDA      WV_ROUTE
    BNE      @page2
    LDA      #$00
    JMP      SXA_BACK
@out:
    LDA      #$01
    JMP      SXA_BACK
@page2:
    CHARGE   3                      ; (the game's BNE, 3 taken)
    LDA      $2B
    PHA
    LDX      #$00
    LDA      ($29),Y
    BPL      :+
    DEX
:   CLC
    ADC      $27
    STA      $2B
    TXA
    ADC      $28
    BNE      @skip                  ; off the screen's height: none
    DEY                             ; tile ($25),Y-1 | $23, attributes ($25),Y | $22 (as
    LDA      ($25),Y                ; $80CF-$80DC)
    ORA      $23
    STA      WV_HI
    INY
    LDA      ($25),Y
    ORA      $22
    JSR      page2_put
@skip:
    PLA
    STA      $2B
    JMP      SXA_SKIP


; Path B's x test with an objects' margin: a sprite on the screen goes on past the LDY (2 and 3
; after the JMP's), one out of the wide view or in a margin (the second page's, its tile ($25),$2E
; or none) takes the game's skip ($820A, 4 after the JMP's 3), A and Y as the game's there.
sxb_x:
    STY      WV_SY
    LDA      $30
    STA      WV_SXH
    JSR      sprite_in_view
    BNE      @skip
    LDA      WV_ROUTE
    BEQ      @game
    LDY      $2E
    LDA      ($25),Y
    BEQ      @skip
    ORA      $23
    STA      WV_HI
    LDA      $20
    JSR      page2_put
@skip:
    LDY      WV_SY
    LDA      $30
    CHARGE   4
    JMP      SXB_SKIP
@game:
    LDA      $30
    CHARGE   2
    LDY      $2E
    CHARGE   3
    JMP      SXB_ON

aim_x:
    LDA      WIDE_OPTIONS
    AND      #OPT_ATTACKS_4_3
    BEQ      :+
    JMP      aim_game
:   LDA      OBJ_X                  ; t = x - camera, 16 bits
    SEC
    SBC      CAMERA_X
    STA      WV_TLO
    LDA      OBJ_XHI
    SBC      CAMERA_X_HIGH
    STA      WV_THI
    LDA      #$10                   ; the left bound 16 - OM
    SEC
    SBC      WV_OM
    STA      WV_LO
    LDA      #$00
    SBC      #$00
    STA      WV_HI
    LDA      WV_TLO                 ; t < it: set to it
    CMP      WV_LO
    LDA      WV_THI
    SBC      WV_HI
    BVC      :+
    EOR      #$80
:   BMI      @set
    LDA      #$F0                   ; the right bound 240 + OM
    CLC
    ADC      WV_OM
    STA      WV_LO
    LDA      #$00
    ADC      #$00
    STA      WV_HI
    LDA      WV_LO                  ; it < t: set to it
    CMP      WV_TLO
    LDA      WV_HI
    SBC      WV_THI
    BVC      :+
    EOR      #$80
:   BPL      @done
@set:
    LDA      WV_LO
    CLC
    ADC      CAMERA_X
    STA      OBJ_X
    LDA      WV_HI
    ADC      CAMERA_X_HIGH
    STA      OBJ_XHI
@done:
    CHARGE   1                      ; the game's LDA, SEC, SBC, then its bounds' test in them
    CHARGE   2                      ; ($CE29-$CE35: STA 3, LDA 2, CMP 3, BCS 2, LDA 2, CMP 3, BCS 3)
    CHARGE   3
    CHARGE   3
    CHARGE   2
    CHARGE   3
    CHARGE   2
    CHARGE   2
    CHARGE   3
    CHARGE   3
    JMP      AIM_DONE

wide_end:

.segment "PAGE1"
.org $2800
; ---------------------------------------------------------------------------------------------
; Page 1 ($2800-$2FFF while its calls run, p1_*): the wide edge, the records, the reserve, the
; slotless pictures, the spawns' handover.

; The objects' column draw ($EF02, in place of JSR $F99E; the column the camera's plus 17 or less
; 1, $BD its side): the game's record and spawn, then the wide view's edge column, OM/16 farther,
; and every column passed since the last one on that side (a new area, a jump of the camera or a
; side taken again: from the game's own column on).
col_x:
    LDA      #$00                   ; the other side starts again when taken
    LDX      DRAW_DIR
    CPX      #$80
    BNE      :+
    STA      WV_LSET
:   CPX      #$40
    BNE      edge_made
    STA      WV_RSET

; The wide edge's columns for the game's column COLUMN on side DRAW_DIR, the game's $1D, $1E,
; $25 and $26 kept.
edge_made:
    LDA      COLUMN
    STA      WV_SAVE1D
    LDA      ROW
    STA      WV_SAVE1E
    LDA      $25
    STA      WV_SAVE25
    LDA      $26
    STA      WV_SAVE26
    LDA      WV_OM                  ; OM / 16 columns
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    STA      WV_LO
    LDA      DRAW_DIR
    CMP      #$80
    BEQ      @right
    CMP      #$40
    BEQ      @left
    JMP      @restore
@right:
    LDA      COLUMN                 ; the edge: the game's column plus OM/16 (past 255: none)
    CLC
    ADC      WV_LO
    BCC      :+
    JMP      @restore
:
    STA      WV_END
    LDA      WV_RSET
    BEQ      @rnew
    LDA      WV_END                 ; from the last one made, unless gone back or jumped ahead
    SEC
    SBC      WV_DIRR
    BEQ      @restore               ; this column made already
    BCC      @rnew
    CMP      #$04
    BCS      @rnew
    LDA      WV_DIRR
    JMP      @rfrom
@rnew:
    LDA      COLUMN                 ; a new start: from the game's own column on
@rfrom:
    STA      WV_COL
    LDA      #$01
    STA      WV_RSET
    LDA      WV_END
    STA      WV_DIRR
@rloop:
    INC      WV_COL
    JSR      scan_column
    LDA      WV_COL
    CMP      WV_END
    BNE      @rloop
    JMP      @restore
@left:
    LDA      COLUMN                 ; the edge: the game's column less OM/16 (below 0: none)
    CMP      #$F0                   ; the game's own column below 0 ($FF): none
    BCS      @restore
    SEC
    SBC      WV_LO
    BCC      @restore
    STA      WV_END
    LDA      WV_LSET
    BEQ      @lnew
    LDA      WV_DIRL
    SEC
    SBC      WV_END
    BEQ      @restore
    BCC      @lnew
    CMP      #$04
    BCS      @lnew
    LDA      WV_DIRL
    JMP      @lfrom
@lnew:
    LDA      COLUMN
@lfrom:
    STA      WV_COL
    LDA      #$01
    STA      WV_LSET
    LDA      WV_END
    STA      WV_DIRL
@lloop:
    DEC      WV_COL
    JSR      scan_column
    LDA      WV_COL
    CMP      WV_END
    BNE      @lloop
@restore:
    LDA      WV_SAVE1D
    STA      COLUMN
    LDA      WV_SAVE1E
    STA      ROW
    LDA      WV_SAVE25
    STA      $25
    LDA      WV_SAVE26
    STA      $26
    RTS

; At the frame's start: out of play (no objects' margin: a scene, a death, another mode) no record
; is kept; in another area the same. In play with a side not started (the area's first frame, a
; restart), its edge's columns are made from the game's own on, as the camera stands (the game
; makes them only once the camera moves).
edge_start:
    LDA      WV_OM
    BNE      :+
    JMP      records_clear
:   LDA      MAP_PTR
    CMP      WV_MAPLO
    BNE      :+
    LDA      MAP_PTR + 1
    CMP      WV_MAPHI
    BEQ      :++
:   LDA      MAP_PTR
    STA      WV_MAPLO
    LDA      MAP_PTR + 1
    STA      WV_MAPHI
    JSR      records_area
:   LDA      WV_STARTED
    BEQ      :+
    RTS
:   LDA      #$01
    STA      WV_STARTED
    LDA      DRAW_DIR
    PHA
    LDA      COLUMN
    PHA
    JSR      camera_column          ; the game's right column: the camera's plus 17
    CLC
    ADC      #17
    BCS      :+
    STA      COLUMN
    LDA      #$80
    STA      DRAW_DIR
    JSR      edge_made
:   LDA      WV_LSET
    BNE      :+
    JSR      camera_column          ; the left one: less 1
    SEC
    SBC      #$01
    STA      COLUMN
    LDA      #$40
    STA      DRAW_DIR
    JSR      edge_made
:   PLA
    STA      COLUMN
    PLA
    STA      DRAW_DIR
    RTS

; No record kept (a new area): every slot's and both sides' sweeps.
records_clear:
    LDA      #$00
    STA      WV_STARTED
    STA      WV_RSET
    STA      WV_LSET
    LDX      #$0F
:   STA      WV_MADE_HI,X
    STA      WV_ALIVE,X
    STA      WV_SLEEP,X
    STA      WV_CAP,X
    STA      WV_CHILD,X
    STA      WV_GONE,X
    DEX
    BPL      :-
    LDX      #RES_SIZE - 1
:   STA      WV_RVHI,X
    DEX
    BPL      :-
    LDX      #SL_SIZE - 1
:   STA      WV_SLHI,X
    DEX
    BPL      :-
    RTS

; A new area ($9E reloaded, $ED9D): both sides' sweeps again, the reserve and the pictures
; dropped (the game's own columns make those entries), but the records of the live objects the
; wide edge made kept (their entries not made again, their slots given back as before), their
; pictures to be taken again.
records_area:
    LDA      #$00
    STA      WV_STARTED
    STA      WV_RSET
    STA      WV_LSET
    LDX      #$0F
@slot:
    LDA      OBJ_STATUS,X
    BPL      @clear
    LDA      #$00
    STA      WV_CAP,X
    BEQ      @next
@clear:
    LDA      #$00
    STA      WV_MADE_HI,X
    STA      WV_ALIVE,X
    STA      WV_SLEEP,X
    STA      WV_CAP,X
    STA      WV_CHILD,X
@next:
    DEX
    BPL      @slot
    LDX      #RES_SIZE - 1
:   STA      WV_RVHI,X
    DEX
    BPL      :-
    LDX      #SL_SIZE - 1
:   STA      WV_SLHI,X
    DEX
    BPL      :-
    RTS

; Makes the entries of column WV_COL, every row of the mode's map band, side DRAW_DIR, as the
; game's test does for each metatile it draws ($FE28-$FE74; mode 1: $FE95-$FEB1), through the
; game's spawn ($FEB3) with the list's bank mapped.
scan_column:
    LDA      WV_COL
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    CMP      LAST_SCREEN            ; past the stage's last screen: nothing
    BEQ      :+
    BCC      :+
    JMP      @none
:   HOLD_ON                         ; (the game's routines run held: the original has no such read)
    ASL      A
    TAY
    LDA      BANK_NOW
    PHA
    LDA      #LIST_BANK
    JSR      MAP_BANK
    LDA      (LISTS),Y
    STA      $25
    INY
    LDA      (LISTS),Y
    STA      $26
    LDA      #$01
    STA      WV_WIDE
    LDA      MODE
    CMP      #$01
    BEQ      @tall
    LDA      #$05
    STA      WV_STEP
@entry:
    LDY      #$00
    LDA      ($25),Y
    CMP      #$FF
    BNE      :+
    JMP      @done
:
    LSR      A                      ; its column within the screen
    LSR      A
    LSR      A
    LSR      A
    STA      WV_LO
    LDA      WV_COL
    AND      #$0F
    CMP      WV_LO
    BNE      @next
    LDA      ($25),Y                ; its row, in the mode's band
    AND      #$0F
    JSR      row_in_band
    BCC      @next
    STA      ROW
    INY                             ; its sides ($FE62-$FE74)
    LDA      ($25),Y
    AND      #$10
    ASL      A
    ASL      A
    LDX      LIST_SIDES
    BEQ      :+
    ASL      A
:   ORA      $FE85,X
    AND      DRAW_DIR
    BEQ      @next
    LDA      WV_COL
    STA      COLUMN
    LDY      #$01
    JSR      ENTRY_MAKE
@next:
    LDA      $25
    CLC
    ADC      WV_STEP
    STA      $25
    BCC      @entry
    INC      $26
    BCS      @entry
@tall:
    LDA      #$06                   ; mode 1: column, row, sides and slot ($FE95)
    STA      WV_STEP
@tentry:
    LDY      #$00
    LDA      ($25),Y
    CMP      #$FF
    BEQ      @done
    CMP      WV_COL
    BNE      @tnext
    INY
    LDA      ($25),Y
    AND      #$1F
    JSR      row_in_band
    BCC      @tnext
    STA      ROW
    INY
    LDA      ($25),Y
    AND      #$F0
    AND      DRAW_DIR
    BEQ      @tnext
    LDA      WV_COL
    STA      COLUMN
    LDY      #$02
    JSR      ENTRY_MAKE
@tnext:
    LDA      $25
    CLC
    ADC      WV_STEP
    STA      $25
    BCC      @tentry
    INC      $26
    BCS      @tentry
@done:
    LDA      #$00
    STA      WV_WIDE
    PLA
    JSR      MAP_BANK
    HOLD_OFF
@none:
    RTS

; Carry set when row A is in the mode's map band [$EDF6, $EE00); A kept.
row_in_band:
    STA      WV_ROW
    LDX      MODE
    CMP      FIRST_ROWS,X
    BCC      @out
    CMP      END_ROWS,X
    BCS      @no
    SEC
    LDA      WV_ROW
    RTS
@no:
    CLC
@out:
    LDA      WV_ROW
    RTS

; The entry's spawn ($FEB3, wide_entry, its slot in X, Y on the entry's slot byte, its x's
; offset at Y + 1): C set when it is not made (back to the spawn's caller).
;
; Made by the hack's read (wide_col, the reserve, a sleeper woken): only when the entry's place
; is in a margin or past the wide view (one the game puts on the screen waits for the game's own
; column: the screen shows nothing more than the original's), and its slot free (else it waits
; in the reserve with margin_reserve); kept for its slot (WV_MADE), asleep with margin_freeze.
;
; Made by the game at its own column, with an objects' margin: an entry the wide edge made
; already is not made again (an asleep one wakes: the place the game makes it is reached); one
; waiting in the reserve or as a slotless sleeper is left to the game's spawn (its record
; dropped). A slot held by another entry the wide edge made ahead of its column is given back to
; the game's own entry: that one waits in the reserve (or is dropped without it), as the original
; would not have made it yet.
entry_x:
    LDA      WV_WIDE
    BEQ      :+
    JMP      entry_wide
:   JSR      records_drop_entry     ; the reserve's and the sleepers' records of this entry
    LDA      WV_MADE_HI,X
    BEQ      @other
    CMP      $26
    BNE      @other
    LDA      WV_MADE_LO,X
    CMP      $25
    BNE      @other
    LDA      #$00                   ; made already: its record dropped, awake, not made again;
    STA      WV_MADE_HI,X           ; from now on the game's own object (its children too); the
    STA      WV_SLEEP,X             ; original's spawn of it given back (handover_charge)
    STA      WV_ALIVE,X
    JSR      children_free
    JSR      handover_charge
    SEC
    RTS
@other:
    LDA      OBJ_STATUS,X           ; another entry of the wide edge in the slot (or a child
    BPL      @free                  ; of one): given back
    LDA      WV_CHILD,X
    BEQ      :+
    LDA      #$00
    STA      WV_CHILD,X
    STA      OBJ_STATUS,X
    CLC
    RTS
:   LDA      WV_MADE_HI,X           ; an entry the wide edge made ahead of its column
    BEQ      :+
    LDA      WV_ALIVE,X
    BNE      @ahead
:   LDA      WV_GONE,X              ; an object the band kept past the original's, now or since:
    BNE      @gone                  ; removed as the original removed it; the game's own object in
    JSR      past_band              ; the band: the game refuses the entry ($FEB8), as the original
    BCC      @done
@gone:
    LDA      #$00
    STA      OBJ_STATUS,X
    STA      WV_GONE,X
    STA      WV_ALIVE,X
    STA      WV_SLEEP,X
    STA      WV_MADE_HI,X
    JSR      children_free
    BEQ      @done
@ahead:
    STY      WV_YSAVE
    JSR      reserve_slot_entry     ; it waits (margin_reserve) for its slot
    LDY      WV_YSAVE
    LDA      #$00
    STA      OBJ_STATUS,X
    STA      WV_ALIVE,X
    STA      WV_SLEEP,X
    STA      WV_MADE_HI,X
    JSR      children_free
    BEQ      @done
@free:
    LDA      #$00                   ; a free slot: the game's own object from now on
    STA      WV_ALIVE,X
    STA      WV_CHILD,X
@done:
    CLC
    RTS

; A slot the game's own search finds busy (the children's, wide_free_*): an object of the margins
; in it (one the original does not have, extra_of) is given back as entry_x gives its slot back:
; an entry the wide edge made ahead of its column waits in the reserve (margin_reserve), a child of
; one or an object past the original's band (now or since) is removed; its children are the
; game's from then on. The game's own object is left. X and Y kept.
evict_x:
    JSR      extra_of
    BEQ      @done
    LDA      WV_MADE_HI,X
    BEQ      :+
    LDA      WV_ALIVE,X
    BEQ      :+
    STY      WV_YSAVE
    JSR      reserve_slot_entry
    LDY      WV_YSAVE
:   LDA      #$00
    STA      OBJ_STATUS,X
    STA      WV_GONE,X
    STA      WV_ALIVE,X
    STA      WV_SLEEP,X
    STA      WV_MADE_HI,X
    STA      WV_CHILD,X
    JSR      children_free
@done:
    RTS

; The children marked with slot X as their parent: the game's own from now on.
children_free:
    STX      WV_XSAVE
    INX
    TXA
    LDX      #$0F
:   CMP      WV_CHILD,X
    BNE      :+
    PHA
    LDA      #$00
    STA      WV_CHILD,X
    PLA
:   DEX
    BPL      :--
    LDX      WV_XSAVE
    LDA      #$00
    RTS

; The hack's own spawn of the entry at ($25),Y, slot X.
entry_wide:
    LDA      WV_FORCE               ; a sleeper woken on the screen: made where it is
    BEQ      :+
    JMP      @place_ok
:   STY      WV_YSAVE               ; its x: ($1D x 2 + the offset) x 8 ($FF11)
    INY
    LDA      #$00
    STA      WV_HI
    LDA      ($25),Y
    BPL      :+
    DEC      WV_HI
:   STA      WV_LO
    LDY      WV_YSAVE
    LDA      COLUMN
    ASL      A
    PHP
    CLC
    ADC      WV_LO
    STA      WV_LO
    LDA      WV_HI
    ADC      #$00
    PLP
    ADC      #$00
    STA      WV_HI
    ASL      WV_LO
    ROL      WV_HI
    ASL      WV_LO
    ROL      WV_HI
    ASL      WV_LO
    ROL      WV_HI
    LDA      WV_LO                  ; less the camera: on the screen, the game's column makes it
    SEC
    SBC      CAMERA_X
    STA      WV_LO
    LDA      WV_HI
    SBC      CAMERA_X_HIGH
    STA      WV_HI
    LDA      WV_HI
    BNE      @place_ok
    SEC                             ; not made now (back to the read)
    RTS
@place_ok:
.if RES_TEST
    LDA      WV_FORCE               ; (the test build: every spawn of the wide edge waits for the
    BNE      :+                     ; game's own column)
    JSR      reserve_slot_new
    SEC
    RTS
:
.endif
    LDA      OBJ_STATUS,X
    BPL      :+
    JSR      reserve_slot_new       ; its slot in use: it waits (margin_reserve), the game's
    SEC                             ; test would leave it
    RTS
:   LDA      $25
    STA      WV_MADE_LO,X
    LDA      $26
    STA      WV_MADE_HI,X
    LDA      COLUMN
    STA      WV_MCOL,X
    LDA      ROW
    STA      WV_MROW,X
    LDA      #$01
    STA      WV_ALIVE,X
    LDA      #$00
    STA      WV_SLEEP,X
    LDA      WV_FORCE
    BNE      :+
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BEQ      :+
    LDA      #$01                   ; asleep after its first frame (its picture set)
    STA      WV_SLEEP,X
:
.ifdef ENTRYLOG
    JSR      log_entry
.endif
    CLC
    RTS

; A reserve record of the entry at ($25:$26), its column and row COLUMN and ROW, slot X: margin
; reserve on, once.
reserve_slot_new:
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_RESERVE
    BNE      :+
    RTS
:   LDA      $25
    STA      WV_ELO
    LDA      $26
    STA      WV_EHI
    LDA      COLUMN
    STA      WV_RC
    LDA      ROW
    STA      WV_RR
    JMP      reserve_put

; A reserve record of the entry slot X holds for the wide edge (WV_MADE, WV_MCOL, WV_MROW).
reserve_slot_entry:
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_RESERVE
    BNE      :+
    RTS
:   LDA      WV_MADE_LO,X
    STA      WV_ELO
    LDA      WV_MADE_HI,X
    STA      WV_EHI
    LDA      WV_MCOL,X
    STA      WV_RC
    LDA      WV_MROW,X
    STA      WV_RR

; Stores the record WV_EHI:WV_ELO (column WV_RC, row WV_RR, slot X) once; the reserve full: none.
reserve_put:
    STY      WV_RY
    LDY      #RES_SIZE - 1
:   LDA      WV_RVHI,Y
    CMP      WV_EHI
    BNE      :+
    LDA      WV_RVLO,Y
    CMP      WV_ELO
    BEQ      @done
:   DEY
    BPL      :--
    LDY      #RES_SIZE - 1
:   LDA      WV_RVHI,Y
    BEQ      @store
    DEY
    BPL      :-
    BMI      @done
@store:
    LDA      WV_ELO
    STA      WV_RVLO,Y
    LDA      WV_EHI
    STA      WV_RVHI,Y
    LDA      WV_RC
    STA      WV_RVCOL,Y
    LDA      WV_RR
    STA      WV_RVROW,Y
    TXA
    STA      WV_RVSLOT,Y
@done:
    LDY      WV_RY
    RTS

; The game makes the entry at ($25:$26) at its own column: its reserve and slotless records
; dropped (X and Y kept).
records_drop_entry:
    STY      WV_RY
    LDY      #RES_SIZE - 1
:   LDA      WV_RVHI,Y
    CMP      $26
    BNE      :+
    LDA      WV_RVLO,Y
    CMP      $25
    BNE      :+
    LDA      #$00
    STA      WV_RVHI,Y
:   DEY
    BPL      :--
    LDY      #SL_SIZE - 1
:   LDA      WV_SLHI,Y
    CMP      $26
    BNE      :+
    LDA      WV_SLLO,Y
    CMP      $25
    BNE      :+
    LDA      #$00
    STA      WV_SLHI,Y
:   DEY
    BPL      :--
    LDY      WV_RY
    RTS

; Makes the entry WV_ELO:WV_EHI again (column WV_RC, row WV_RR) through the game's spawn, the list's
; bank mapped, the game's $1D, $1E, $25 and $26 kept; WV_FORCE 1 makes it wherever it is, awake.
remake:
    HOLD_ON                         ; (the game's spawn and bank calls held)
    LDA      COLUMN
    PHA
    LDA      ROW
    PHA
    LDA      $25
    PHA
    LDA      $26
    PHA
    LDA      BANK_NOW
    PHA
    LDA      #LIST_BANK
    JSR      MAP_BANK
    LDA      WV_ELO
    STA      $25
    LDA      WV_EHI
    STA      $26
    LDA      WV_RC
    STA      COLUMN
    LDA      WV_RR
    STA      ROW
    LDA      #$01
    STA      WV_WIDE
    LDY      #$01
    LDA      MODE
    CMP      #$01
    BNE      :+
    INY
:   JSR      ENTRY_MAKE
    LDA      #$00
    STA      WV_WIDE
    STA      WV_FORCE
    PLA
    JSR      MAP_BANK
    PLA
    STA      $26
    PLA
    STA      $25
    PLA
    STA      ROW
    PLA
    STA      COLUMN
    HOLD_OFF
    RTS

; Z clear when slot X holds the entry WV_ELO:WV_EHI made by the hack.
made_here:
    LDA      OBJ_STATUS,X
    BPL      :+
    LDA      WV_MADE_HI,X
    CMP      WV_EHI
    BNE      :+
    LDA      WV_MADE_LO,X
    CMP      WV_ELO
    BNE      :+
    LDA      #$01
    RTS
:   LDA      #$00
    RTS

; Each frame in play: the slots the wide edge filled that are free again, the reserve's records
; whose slots are free made, the sleepers to keep as pictures.
records_frame:
    LDX      #$0F
:   LDA      OBJ_STATUS,X
    BMI      :+
    LDA      #$00
    STA      WV_ALIVE,X
    STA      WV_SLEEP,X
    STA      WV_CHILD,X
    STA      WV_GONE,X
    BEQ      :++
:   LDY      WV_CHILD,X             ; a child whose parent is no longer ahead: the game's own
    BEQ      :+
    LDA      WV_MADE_HI - 1,Y
    BNE      :+
    STA      WV_CHILD,X
:   DEX
    BPL      :---
    JSR      slotless_frame
.if RES_TEST
    RTS
.endif
    LDA      #RES_SIZE - 1
    STA      WV_RIX
@record:
    LDY      WV_RIX
    LDA      WV_RVHI,Y
    BEQ      @next
    LDX      WV_RVSLOT,Y
    LDA      OBJ_STATUS,X
    BMI      @next

    LDA      WV_RVLO,Y
    STA      WV_ELO
    LDA      WV_RVHI,Y
    STA      WV_EHI
    LDA      WV_RVCOL,Y
    STA      WV_RC
    LDA      WV_RVROW,Y
    STA      WV_RR
    LDA      #$00                   ; free while it is tried (a busy slot keeps it again)
    STA      WV_RVHI,Y
    JSR      remake
@next:
    DEC      WV_RIX
    BPL      @record
    RTS

; The sleepers: a picture kept last frame frees its slot now; a sleeper not yet kept gets a
; record, filled by its draw this frame (page2_put).
slotless_frame:
    LDX      #$0F
@slot:
    LDA      WV_CAP,X
    BEQ      @new
    CMP      #$FF
    BNE      :+
    JMP      @next
:
    SEC                             ; the record WV_CAP - 1, filled last frame
    SBC      #$01
    TAY
    JSR      is_asleep
    BEQ      @drop                  ; awake meanwhile: no picture
    LDA      WV_SLN,Y
    BEQ      @drop                  ; not drawn: it stays in its slot
    LDA      #$00                   ; the picture now: the slot freed as the game frees one
    STA      OBJ_STATUS,X
    STA      WV_SLEEP,X
    STA      WV_ALIVE,X
    STA      WV_MADE_HI,X
    STA      WV_CAP,X
    BEQ      @next
@drop:
    LDA      #$00
    STA      WV_SLHI,Y
    LDA      #$FF                   ; not tried again for this sleeper
    STA      WV_CAP,X
    BNE      @next
@new:
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_SLOTLESS
    BEQ      @next
    JSR      is_asleep
    BEQ      @next
    LDY      #SL_SIZE - 1           ; a free record
:   LDA      WV_SLHI,Y
    BEQ      :+
    DEY
    BPL      :-
    BMI      @next
:   LDA      WV_MADE_LO,X
    STA      WV_SLLO,Y
    LDA      WV_MADE_HI,X
    STA      WV_SLHI,Y
    LDA      WV_MCOL,X
    STA      WV_SLCOL,Y
    LDA      WV_MROW,X
    STA      WV_SLROW,Y
    TXA
    STA      WV_SLSLOT,Y
    LDA      OBJ_X,X
    STA      WV_SLXLO,Y
    LDA      OBJ_XHI,X
    STA      WV_SLXHI,Y
    LDA      OBJ_Y,X
    STA      WV_SLYLO,Y
    LDA      OBJ_YHI,X
    STA      WV_SLYHI,Y
    LDA      #$00
    STA      WV_SLN,Y
    TYA
    CLC
    ADC      #$01
    STA      WV_CAP,X
@next:
    DEX
    BMI      :+
    JMP      @slot
:   RTS

; After the game's objects are drawn ($EBF4, in place of LDA $21 / BEQ / JSR $E990): the
; pictures (dropped past the band; made again by the game's spawn once on the screen), then the
; game's own end of the build (the sprites left hidden).
after_x:
    INC      WV_SROT                ; the pictures drawn from a start that turns each frame:
    LDA      WV_SROT                ; past the second page's 64 sprites, a different one is left
    AND      #SL_SIZE - 1           ; out each frame
    STA      WV_SIX
    LDA      #SL_SIZE
    STA      WV_SCNT
@record:
    LDY      WV_SIX
    LDA      WV_SLHI,Y
    BEQ      @next
    LDX      WV_SLSLOT,Y            ; still being kept (its slot not freed yet): drawn by it
    LDA      WV_CAP,X
    SEC
    SBC      #$01
    CMP      WV_SIX
    BEQ      @next
    LDA      WV_SLXLO,Y             ; its screen x
    SEC
    SBC      CAMERA_X
    STA      WV_TLO
    LDA      WV_SLXHI,Y
    SBC      CAMERA_X_HIGH
    STA      WV_THI
    BEQ      @draw                  ; on the screen too: the game's own column makes it
@off:
    CMP      #$FF                   ; the band: x - camera in [-112 - OM, 368 + OM)
    BEQ      @draw
    CMP      #$01
    BEQ      @draw
    LDA      #$00
    STA      WV_SLHI,Y
    BEQ      @next
@draw:
    JSR      picture_draw
@next:
    LDA      WV_SIX
    SEC
    SBC      #$01
    AND      #SL_SIZE - 1
    STA      WV_SIX
    DEC      WV_SCNT
    BNE      @record
@game:
    RTS

; Draws picture WV_SIX (screen x WV_THI:WV_TLO) on the second page.
picture_draw:
    LDY      WV_SIX
    LDA      WV_SLYLO,Y             ; its screen y
    SEC
    SBC      SCREEN_Y
    STA      WV_RY
    LDA      WV_SLYHI,Y
    SBC      #$00
    BEQ      :+
    RTS
:   LDA      WV_SLN,Y
    STA      WV_RC
    TYA
    ASL      A
    ASL      A
    ASL      A
    ASL      A
    STA      WV_RR
@sprite:
    LDA      WV_RC
    BNE      :+
    RTS
:   DEC      WV_RC
    LDX      WV_RR
    LDA      #$00                   ; x: the picture's plus the signed offset
    LDY      WV_SLDX,X
    BPL      :+
    LDA      #$FF
:   STA      WV_SXH
    TYA
    CLC
    ADC      WV_TLO
    STA      $2F
    LDA      WV_SXH
    ADC      WV_THI
    STA      WV_SXH
    LDA      WV_SLDY,X              ; y
    CLC
    ADC      WV_RY
    STA      $2B
    LDA      WV_SLT,X
    STA      WV_HI
    LDA      WV_SLA,X
    STA      WV_ATTR
    INC      WV_RR
    JSR      picture_in_view
    BNE      @sprite
    LDA      #$01
    STA      WV_PICT
    LDA      WV_ATTR
    JSR      page2_put
    LDA      #$00
    STA      WV_PICT
    JMP      @sprite

; Z set when a picture's sprite at x WV_SXH:$2F is in the wide view.
picture_in_view:
    LDA      WV_SXH
    BEQ      @yes
    CMP      #$FF
    BEQ      @left
    CMP      #$01
    BNE      @no
    LDA      $2F
    CMP      WV_OM
    BCS      @no
    BCC      @yes
@left:
    LDA      $2F
    CLC
    ADC      WV_OM
    BCC      @no
@yes:
    LDA      #$00
    RTS
@no:
    LDA      #$01
    RTS

; The gallery's aim with an objects' margin: with Quinn's attacks 4:3 the game's own bounds; off,
; the sight goes into the margins, [16 - OM, 240 + OM] of the screen, and shoots the enemies there.
AIM_BACK        = $CE29         ; the game's bounds, its x less the camera in A
AIM_DONE        = $CE44

; The game's spawn the hack stands in for when an entry it made ahead is reached by the game's own
; column (entry_x, its make suppressed): the original makes it there, from $FEB8 on with its slot
; free, the cycles of its path given back (charge_long): $FEB8-$FEBE 14, $FF11 29 + 56 and its
; offset's way (negative 32, positive 25), 8 to $FF62, its 5 + 47 and its way (26 or 24), the
; rest ($FEC5-$FF10) 128, each ($25),Y read across a page 1 more, and the scripts' table
; ($9D30,Y and $9D31,Y) across a page 1 more each. Y kept.
handover_charge:
    STY      WV_YSAVE
    LDA      #<287
    STA      WV_CL
    LDA      #>287
    STA      WV_CH
    INY                             ; the x offset ($FF11)
    JSR      cross_y
    LDA      #$00
    ROL      A
    STA      WV_P1
    LDA      ($25),Y
    BMI      @xneg
    LDA      #25
    CLC
    ADC      WV_P1
    JSR      cyc_add
    JMP      @y
@xneg:
    LDA      #32
    CLC
    ADC      WV_P1
    ADC      WV_P1
    JSR      cyc_add
@y:
    INY                             ; the y offset ($FF62)
    JSR      cross_y
    LDA      #$00
    ROL      A
    ASL      A
    STA      WV_P1
    LDA      ($25),Y
    BMI      @yneg
    LDA      #24
    BNE      :+
@yneg:
    LDA      #26
:   CLC
    ADC      WV_P1
    JSR      cyc_add
    INY                             ; the script ($FEC6)
    JSR      cross_y
    LDA      #$00
    ROL      A
    JSR      cyc_add
    LDA      ($25),Y
    ASL      A
    STA      WV_P1
    CLC
    ADC      #$30
    LDA      #$00
    ROL      A
    JSR      cyc_add
    LDA      WV_P1
    CLC
    ADC      #$31
    LDA      #$00
    ROL      A
    JSR      cyc_add
    LDY      #$01                   ; the kind ($FEDE)
    JSR      cross_y
    LDA      #$00
    ROL      A
    JSR      cyc_add
    LDY      WV_YSAVE
    JMP      charge_long

; C set when ($25),Y crosses a page.
cross_y:
    TYA
    CLC
    ADC      $25
    RTS

; WV_CL:WV_CH plus A.
cyc_add:
    CLC
    ADC      WV_CL
    STA      WV_CL
    BCC      :+
    INC      WV_CH
:   RTS

WV_FX           = EXT + $638    ; wide_frame's saved X and Y (the game's, for its wait)
WV_FY           = EXT + $639
WV_HX           = EXT + $63A    ; wide_hbox's saved X
WV_RV           = EXT + $63C    ; held_return's game return (2 bytes)
WV_CL           = EXT + $63E    ; a long charge (2 bytes)
WV_CH           = EXT + $63F
WV_P1           = EXT + $640    ; handover_charge's scratch
WIDE_ZONE       = EXT + $00B    ; the execution zone: bit 7 on, bit 6 its data, bits 0-5 the page
ZONE_PAGE1      = $C1
SXA_BACK        = $80B5         ; bank 10: path A's x test's BNE
SXA_SKIP        = $80F3         ; its skip
SYA_BACK        = $80C6         ; its y test's BNE
SXB_ON          = $81DF         ; path B past its x test
SXB_SKIP        = $820A         ; its skip
IT_BACK         = $F1FE         ; the object loop past its slot's test
ENTRY_GO        = $FEB8         ; the spawn past its slot's

p1_end:
```

### B. `tools/build.py`

```python
"""Builds the Vice: Project Doom (USA) widescreen hack pack.

Usage: python -I tools/build.py <Vice - Project Doom (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC3 (128 KiB of PRG in 8 KiB banks, PRG
mode 0: the file's bank 14 fixed at $C000, 15 at $E000). A hook's place is written here as an
8 KiB bank of the file and a CPU address, or a CPU address of the fixed banks; the pack counts in
16 KiB banks, of which only the low 14 bits of the address are the offset. Each hook carries the
game's bytes it replaces, checked by Zaxnes before it applies them, with checks of the game's
code the hack relies on. src/wide.s is assembled (ca65 + ld65, run through WSL when not on the
PATH) for $2000: the zone fantome, which Zaxnes shows to instruction fetches from power-on, the
extension unlocked, its registers and RAM at $3000-$3FFF. Nothing goes in the game's free space
and the ROM keeps its size. The margins are the decoder's (Zaxnes, wide_decode/vice.rs).
"""

NAME = 'Vice - Project Doom (USA) widescreen'
SOURCE_CRC = 0x753768A6         # Vice: Project Doom (USA), data without the header
# The builds: (name, region, places moved from the USA's, the assembler's defines). Gun-Dec
# (Japan): the same game, its code from $D58B to $DFD2 moved down by 31 bytes (the crushing's
# test $DD28 at $DD09, the bank switch $DFC2 at $DFA3); the rest of the code at the same places.
BUILDS = {
    0x753768A6: (NAME, 'ntsc', {}, ()),
    0x619BEA12: ('Gun-Dec (Japan) widescreen', 'ntsc', {0xDD28: 0xDD09}, ('MAP_BANK=$DFA3',)),
}
BUILD = BUILDS[SOURCE_CRC]       # set by main() for the build being made
MAPPERS = (4,)
PRG_BANKS = 8                   # of 16 KiB
FIXED = 0x0F                    # the last 8 KiB bank, at $E000 (the one before it at $C000)

# The widescreen's patches: (place, the game's bytes, the new bytes).
# The main loop's end (each frame the game runs, its logic done): the frame's settings.
HOOKS = [
    (0xE455, '4c 27 e4', lambda s: jmp(s['wide_frame'])),
    # The enemies in the margins (margin_enemies, its bit read by the code; 0 or no margin: the
    # game's results): the removal band, the column draw's spawn test, the entry's spawn, the
    # sprite build's x and y tests (bank 10, paths A and B).
    (0xF28E, 'bd f0 01 38 e5 0b a8 bd 00 02 e5 0c', lambda s: jmp(s['wide_band'])),
    (0xEF02, '20 9e f9', lambda s: jsr(s['wide_col'])),
    (0xFEB3, 'b1 25 29 0f aa', lambda s: jmp(s['wide_entry'])),
    ((10, 0x80B2), '8a 65 32', lambda s: jmp(s['wide_sxa'])),
    ((10, 0x80C3), '8a 65 28', lambda s: jmp(s['wide_sya'])),
    # Asleep enemies (margin_freeze, its tint margin_freeze_tint): the object loop's script and
    # its moves.
    (0xF20D, '20 63 f2', lambda s: jsr(s['wide_ai'])),
    (0xF21D, '20 25 f2', lambda s: jsr(s['wide_post'])),
    # The slotless sleepers' pictures (margin_freeze_slotless): after the game's objects are
    # drawn (LDA $21 / BEQ / JSR $E990).
    (0xEBF4, 'a5 21 f0 03 20 90 e9', lambda s: jmp(s['wide_after_draw'])),
    # An object's child (bank 12): marked when its parent is a wide edge's entry. The test of an
    # object on the screen before it hurts the player from afar; a tile the player's attack breaks.
    ((12, 0x8ABE), '0a a8 b9 10 9e', lambda s: jmp(s['wide_child'])),
    (0xF3A8, 'bd 70 01 29 10', lambda s: jmp(s['wide_seen'])),
    (0xD279, 'bd 70 01 09 0c', lambda s: jmp(s['wide_break'])),
    # The op that lets the player stand on an object: its x distance in 16 bits.
    (0xF557, 'bd f0 01 38 ed f0 01', lambda s: jmp(s['wide_near'])),
    # The gallery's aim (modes 4 and 5): its bounds on the screen.
    (0xCE23, 'ad f0 01 38 e5 0b', lambda s: jmp(s['wide_aim'])),
    ((10, 0x81D9), 'a5 30 d0 2d a4 2e', lambda s: jmp(s['wide_sxb'])),
    # The reset: the hack's code made timeless from the start (the zone's hold, $5007 bit 6).
    (0xFFFC, '9e e3', lambda s: bytes([s['wide_boot'] & 0xFF, s['wide_boot'] >> 8])),
    # The NMI: the zone's hold turned on by the first one after a state made without the pack.
    (0xFFFA, 'a2 e5', lambda s: bytes([s['wide_nmi'] & 0xFF, s['wide_nmi'] >> 8])),
    # The game's work for the objects of the margins, held: the object loop's slot in use (to
    # its moves' end), the draw loops', the contact and hit loops', the gallery's mover and the
    # slots' fall (their slot tests); the gallery's end (its wait for free slots).
    (0xF1F9, 'bd b0 02 29 7f', lambda s: jmp(s['wide_it'])),
    (0xC366, 'bd 60 01', lambda s: jmp(s['wide_draw'])),
    (0xC38A, 'bd 60 01', lambda s: jmp(s['wide_draw2'])),
    (0xFA36, 'bd 60 01', lambda s: jmp(s['wide_cbox'])),
    (0xF873, 'b9 60 01', lambda s: jmp(s['wide_hbox'])),
    (0xCDC6, 'bd 60 01', lambda s: jmp(s['wide_mover'])),
    (0xD118, 'bd 60 01', lambda s: jmp(s['wide_fall'])),
    (0xCDE2, 'bd 60 01', lambda s: jmp(s['wide_gal_end'])),
    # The children's free slot search (bank 12): a slot an object of the margins holds is given
    # back first, the original's free way taken.
    ((12, 0x8A99), 'bd 60 01', lambda s: jmp(s['wide_free_a'])),
    ((12, 0x8AA9), 'bd 60 01', lambda s: jmp(s['wide_free_b'])),
    ((12, 0x8AB2), 'bd 60 01', lambda s: jmp(s['wide_free_c'])),
]
# The game's code the hack relies on: (place, length).
CHECKS = [(0xE427, 0x03)]
# The aids: (component, label, label_fr, hooks).
AIDS = [
    # No slowdown: the NMI's counts (INC $0F / INC $94): the overclock first.
    ('no_slowdown', 'No slowdown', 'Sans ralentissements', [
        (0xE5C1, 'e6 0f e6 94', lambda s: jsr(s['wide_clock'])),
    ]),
    # Smooth scrolling: the main loop's call of its wait for the NMI, the frame done.
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'D\u00e9filement liss\u00e9 (RAM du jeu)', [
        (0xE427, '20 7b e9', lambda s: jsr(s['wide_smooth'])),
    ]),
    # Invincible: the player's touch by an enemy, the hurting tiles and the crushing skipped as
    # during the game's own blinking after a hit (each test of $0180 made a constant), the life's
    # one subtraction made 0 for what hits without that test (the shots from afar, the driving
    # stages' cars), the time's count kept at 1. The pits still kill.
    ('invincible', 'Invincible (pits still kill; the time stops at 1)',
     "Invincible (les trous tuent toujours ; le temps s'arr\u00eate \u00e0 1)", [
        (0xFA53, 'ad 80 01', 'a9 01 ea'),
        (0xD24C, 'ad 80 01', 'a9 01 ea'),
        (0xDD28, 'ad 80 01', 'a9 01 ea'),
        (0xFCD6, 'e5 27', 'e9 00'),
        (0xFD7F, 'ce 5e 03', lambda s: jsr(s['wide_time'])),
    ]),
    # Level select: the main loop's debug test: Select in a scene opens the game's stage menu.
    ('level_select', 'Level select (Select on the title or a story scene: Up/Down, then A)',
     'Choix du niveau (Select sur le titre ou une sc\u00e8ne : Haut/Bas, puis A)', [
        (0xE4C2, 'a5 93 4a', lambda s: jsr(s['wide_level'])),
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
    # The zone's code: the resident 2 KiB and page 0's 2 KiB (file $0000-$0FFF), the unshown rest
    # of page 0 ($1000-$1FFF), page 1 (file $2000, shown at $2800-$2FFF).
    open(cfg, 'w', newline='\n').write(
        f'MEMORY {{ CODE: start = ${PACK_START:04X}, size = ${PACK_SIZE:04X}, '
        'fill = yes, fillval = $FF, file = %O;\n'
        '         GAP: start = $0000, size = $1000, fill = yes, fillval = $FF, file = %O;\n'
        '         PAGE1: start = $2800, size = $0800, fill = yes, fillval = $FF, file = %O; }\n'
        'SEGMENTS { CODE: load = CODE, type = ro; PAGE1: load = PAGE1, type = ro; }\n')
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
    code, sym = assemble(extra + list(defines))
    page1 = sym['p1_end'] - 0x2800
    assert page1 <= 0x800, f'page 1 takes {page1} bytes'
    used = 0x2000 + ((page1 + 0xFF) & ~0xFF)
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

    # The core: the checks alone. Every hook is the margin enemies' component's: with it off (and
    # every aid off) the pack costs the game no cycle, its RAM the original's byte for byte.
    core = result.component('widescreen').group('core', label='Base', label_fr='Base')
    for place, length in CHECKS:
        core.check(*pack_place(moved.get(place, place)), length)
    margin = result.component('margin_enemies').group(
        'margin_enemies', label='Enemies in the margins', label_fr='Ennemis dans les marges')
    # (Test builds: WIDE_NOHOOKS leaves every hook out, WIDE_SKIPHOOKS the listed places, hex.)
    skipped = {int(a, 16) for a in os.environ.get('WIDE_SKIPHOOKS', '').split(',') if a}
    for place, original, new in ([] if os.environ.get('WIDE_NOHOOKS') else HOOKS):
        if (place[1] if isinstance(place, tuple) else place) not in skipped:
            hook(margin, place, original, new)
    for component, label, label_fr, places in AIDS:
        group = result.component(component).group(component, label=label, label_fr=label_fr)
        for place, original, new in places:
            hook(group, place, original, new)
    # Portable savestates: a state made with or without the hack goes on the same in the other
    # mode. The hack's own records (asleep pictures, waiting spawns) are lost going to the
    # original, which makes those entries again at their columns.
    result.states(to_off=True, to_on=True)
    built = result.build(data, PRG_BANKS * 0x4000)
    open(out, 'wb').write(built)
    print(f'{out}: {len(built)} bytes ({used} of code, {len(margin.hooks)} hooks), '
          f'page 0 to {sym["wide_end"]:04X}, page 1 {page1}, pack CRC {zlib.crc32(built):08X}')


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
