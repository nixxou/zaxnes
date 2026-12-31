# Super Dodge Ball: the widescreen hack

This document describes completely the modification of *Super Dodge Ball (USA)* and of the
Japanese original *Nekketsu Koukou Dodgeball-bu* that Zaxnes ships as built-in hack packs. The
appendices hold the new code and the build script, which writes every hook after checking the
bytes it replaces.

Studied from the local disassembly in `superdodgeballwide/disasm/zaxnes-local` (`SOURCE.txt`:
rebuilt byte for byte from the USA ROM; its `HANDOFF.md` and `ram.inc` are static notes, checked
where used: `+$19` is the facing, not a screen x, and the HANDOFF's "spawn" `$C2D9` is the pass's
choice of a team-mate).

---

## 1. Identity

| | |
|---|---|
| Source ROMs | *Super Dodge Ball (USA)*, data CRC-32 `689971F9`; its Virtual Console build `BEBB4E01`; *Nekketsu Koukou Dodgeball-bu (Japan)* `62C67984` and its Virtual Console build `AED38D5A`. MMC1, 128 KiB PRG, 128 KiB CHR-ROM, NTSC |
| Packs | `superdodgeball-widescreen.zxpk` (USA and its Virtual Console build), `superdodgeball-japan-widescreen.zxpk` (the Japanese builds); format 2, NTSC, MMC1 |
| Changes | new code in the zone fantome (`$2000`; the extension's registers and RAM at `$3000`-`$3FFF`), the reset vector, a call of the match NMI, the off-screen test's frozen path and the entry of bank 5's sprite build; the aids' calls (`no_flicker`: bank 5's call of its flicker rule and two branches of the players' draw flags, `$C126` and `$C12E`); nothing in the game's free space |

## 2. The game

- **Banks.** MMC1: 8 banks of 16 KiB, the last fixed at `$C000`. The reset (`$FFE8`) resets the
  MMC1 (`INC $FFF1`) and goes on at `$FF61`. Bank 5 holds the sprite build (`$8000`, called
  through `$FA50`).
- **The frame.** The game's frame is four NMIs long. The main loop (`$F09F`, `$F111`) runs one
  phase of its logic per NMI (`$06B0`: the slots 0-3, 4-7, 8-11 at `$C00C`, then the sprites
  at `$F183`), sets `$0106` and waits for the NMI to clear it (`$F1A2`-`$F1A6`, the idle loop),
  then waits for sprite 0 (`$F13D`) before the next phase. The match NMI (`$EFD9`) does the
  sprite DMA (`$FE34`) first; when the logic is late (`$0106` bit 0 clear) it splits the screen
  itself (`$F018`) and returns into the logic. The logic often runs late: about one frame of
  two in a match.
- **The camera.** `$C4:$C3`, following the ball (`$E1/$E2`) between its clamps `$20`-`$E0`
  (`$E500`, phase 2); loaded as the scroll at the frame's start (`$F12E`, `$DB60`: `$FD`, the
  nametable `$EC` bit 0) and applied below the team names at sprite 0 (`$DB42`). A match is
  played on a court drawn whole in the two nametables (vertical mirroring).
- **The match's state.** `$C5` holds the state of play in its low bits (0 play, 1, 3, 4, 5...:
  throw-ins, a player out, the dispatch at bank 3 `$8088`) and in bit 7 the state's "begun"
  flag, not a match's: the game writes each new state without it (bank 3 `$807A`, `$8278`,
  `$9157`, `$9395`, the fixed bank's `$CE44`, `$CEAE`, `$E536`) and its first frame or two then
  set it, so during a match `$C5` has bit 7 clear for one or two frames at each change (owner's
  movie mv3: frames 200, 571-572, 627-628, 640, 716, 965-968, 1159-1160, 1183-1184, 1192, 1248).
  Outside a match it is 0. The match itself is the match's main loop (`$0100` = `$C0`, `$F0C3`,
  its NMI `$EFD9` through `$FF3A`) with `$78` bit 3 set (the match begun, `$CDB9`; `$78` is
  cleared off the match, `$F591`) and bit 2 clear (over, `$C1A9`).
- **The players.** Twelve fixed slots of `$38` bytes (`$031F` + `$38` n, pointers at `$C998`),
  all made when the teams are set (bank 4 `$80BF`); no object is made during a match (the ball
  is not a slot). World x on 16 bits (`+$30/$31`), y `+$33/$34`, the life `+$04`. Everything
  between players and the ball is in world coordinates (`$CA0C`/`$CA2B`: directions and
  distances on 16 bits).
- **The game's off-screen freeze.** `$E3F7`, called for each active slot (`$C05D`): a player
  whose `+$05` has bit 7 and a nonzero low part, not out, is frozen when he is 160 pixels or
  more from the screen's centre (the camera plus 128): `+$1F` bit 6 set, his update skipped
  (`$C062`: `JMP $C15F`), no draw record. The ball is never frozen.
- **The game's flicker.** Two rules keep a line within the PPU's 8 sprites, on alternate frames
  of the game's: the CPU team's active player (`$8D`) gets the hidden flag (bit 5 of `+$2E`,
  `$C12E`-`$C149`, states 0 and 4 of `$C5`, odd `$069E`) and no sort entry (`$E34A`); on even
  frames bank 5 `$8125` takes a back player (`$8173` by `$8A` and his facing: slots 2 or 8) out of
  the sort list (`$8200`) when four records or more are within 32 lines of his (`$81A2`, the list
  being the players the game does not freeze). The original blinks those two players this way.
  They are not alike: the second is a crowding rule, its back player any of two; the first only
  ever hides the player the CPU controls (`$8D`, set by bank 6 where the CPU picks its player),
  in the states of play, and it is the game's only marker of him: the player's own controlled
  player has the "1" above his head (a single sprite, blinking too), the CPU's has nothing else,
  its team only a "C" in the names at the top.
- **The sprites.** Each updated player's draw record (7 bytes at `$0618` + 7 n, pointers at
  `$E3A2`) and an entry of the sort list by y (`$067C`) are made by `$E32D`. The build (bank 5
  `$8040`) sorts them, then draws each record (`$821E`, the meta-sprite `$8348`, the single
  sprites `$8302`: shadows and marks) on a 16-bit screen x, a sprite hidden past the screen's
  edge (`$8485`/`$849A`, `$8307`/`$8342`).
- **Knocked across the screen.** A player hit by the shots of kinds 8 and 11 (`+$0D`, the table
  `$9A8E` of bank 1) flies, and the game puts him back at the screen's other edge when he passes
  one (`$9AC3` right, `$9AD9` left).
- **Damage.** One place: bank 3 `$966D`-`$9676` subtracts the hit's damage from the life `$19`
  (the slot's `+$04`), for every hit and every shot. No pits, no other damage.
- **Teams and modes.** `$70` bits `$60`: 0 World Cup, `$20` Bean Ball, `$40` VS. `$7A`/`$7B` the
  teams of slots 0-5 and 6-11, bit 7 the player's (`$F471`: in World Cup the player's team is
  `$7B`). `$80`/`$81` the players left; `$C17D` ends the match when one is 0 (`$78` bit 2) and
  `$F1DF` goes to the next match (`$71`, 0-7).
- **Buttons.** `$F5` newly pressed (`$FD5D`, bit 4 Start, bit 5 Select); Start toggles the pause
  (`$F63A`, `$06B2` bit 6); in a pause the logic is skipped (`$F145`).

## 3. The hack

- **The margins** are Zaxnes' margin decoder for this game
  (`rust/crates/zax-nes/src/wide_decode/superdodgeball.rs`): the court's columns the screen does
  not show, read from the nametables where the game drew them, and only the columns the camera
  can show (its clamps `$20`-`$E0`, `$E550`-`$E57F`: world 32-479, tile columns 4-59; the columns
  past them hold the game's leftovers, bars in the Japanese build). Only during a match, and only
  on the rows that scroll with the camera: the team names and the menus keep empty margins.
- **The CPU time.** The game's logic is cut by the NMI wherever it is, and it runs late one
  frame in two: any cycle added to the logic moves where it is late, and so when the game reads
  the pads (once a frame of the game's) and the course of a match. So the hack's per-frame work
  is in the match NMI's path of a phase done (`wide_nmi` at `$F00D`, after its PPU work), never
  on an NMI that cuts a phase running late, and its time is absorbed by the sprite 0 wait. The
  hooks in the logic (the off-screen test's frozen path, the sprite build's entry, the wrap) are
  a component of their own, applied only with `margin_enemies` on (as Blades of Steel's): with
  it off the core keeps the reset vector and that NMI call, and the game runs as the original.
  With it on, they cost 9 cycles once a frame of the game's and 9 per frozen player, enough to
  move a lag frame now and then: section 5 gives what it leaves. With an objects' margin the
  hack's code runs timeless (`$5007` bit 6, set by `wide_nmi` and the copy of the build with the
  second page's bit): the copy of the sprite build and the frozen path take no time of the
  game's, so the margins' players never make the build run past the frame. The overclock alone
  did not do it: even with 255 lines the build of a full court still ran into the next NMI, whose
  sprite DMA then took a page half built (the margins' sprites whose high bytes the build had
  cleared shown 256 pixels off for a frame).
- **The reset** (`$FFFC` points to `wide_boot`): the MMC1's reset as the game's, a margin of 248
  asked for (the extension gives the host's when it is less), the game's reset (`$FF61`); 15
  cycles, as the game's path, so that its wait for the PPU ends on the same cycle.
- **The frame's settings** (`wide_nmi`, in place of the match NMI's `LDA #$00 / STA $0106` at
  `$F00D`, the game's release of its wait): on the NMI that ends the third phase (`$06B0` = 3:
  the sprite build comes next), once a frame of the game's: the high bytes kept per sprite page
  (`$5007` bit 5), the objects' margin OM (the host's margin; 0 with `margin_enemies` off, outside
  a match (`$C5` bit 7, or for a new state of play's first frames `$78` bit 3, section 2), and once the match is over, `$78` bit 2: then the page's high bytes are
  cleared, so that the World Cup's screens, whose sprites the sprite build does not make, show
  none in the margins), the second sprite page shown once the copy of the build has filled it,
  the asleep and margin marks' stamp, and without
  `no_slowdown` the overclock lines that pay for the hack (32 with an objects' margin, 0
  without; Zaxnes ends them at the idle loop `$F1A2`).
- **Players in the margins** (`margin_enemies`): the game's freeze moved out by OM. The
  off-screen test's frozen path (`$E463`, `wide_cull`): a player 160 + OM or more from the
  centre stays frozen and undrawn as the game's; between 160 and 160 + OM he is in a margin:
  awake, his update run (`margin_freeze` off), or asleep (on, below); either way he is marked
  (`WV_WIDE`) as a margin's player for the flicker below. The sprite build: its entry
  (bank 5 `$8000`, `JMP $8040`) goes, with an objects' margin, to the hack's copy of the build
  (`src/build5_usa.inc`, `src/build5_japan.inc`, made from each ROM by `tools/copy_build.py`),
  the game's code as it is but for its flicker call, its draw loop and the two hides past the
  screen's edge. The margins' sprites go on the extension's **second sprite page** (`$5300`, 64
  sprites, their high bytes at `$5400 + 4n`, `$5007` bit 2), so the console's page holds exactly
  the original's sprites. The draw loop (`wide_draw`) makes two passes of the sorted list: first
  the records near the screen (x from the camera within [-24, 280)) with the game's code on the
  console's page, a sprite the game hides there hidden as the game's and, when it is in a margin,
  written on the second page instead (`wide_margin`, `wide_margin_tint`); then the margins'
  records with a second copy of the draw code (`b6_`, its page `SPR2`, its index `WV_IDX2`,
  `wide_margin2`, `wide_margin_tint2`) on the second page. Before the build the second page's high
  bytes and flags of the last build are cleared, after it the sprites it no longer uses hidden,
  and the page is shown from then on (`WV_P2ON`, written into `$5007` by `wide_nmi`; off with the
  margins). The game's flicker (`$80A1`, `wide_flicker`): the sort list is put in two parts, the
  records the original has first (their order kept) then the margins' players (`WV_WIDE`), and
  the game's `$8125` run on the first part only: its count and its choice are the original's, so
  the margins' players, whose sprites take no place on the screen's lines, never make it blink
  more nor blink themselves. A back player the rule takes out while he stands at the screen's
  edge (`flicker_edge`: his record's x, his centre, less than 4 pixels inside the edge or past
  it) is kept, the list put back as it was, and drawn whole on the second page (`WV_P2S`, the
  draw loop's second pass): the original shows half of him or less there, and its blink barely
  shows, while the margin would show him blink whole (the owner's movie mv2, section 5). Outside the match's NMI (`$0100` not `$C0`) the game's build runs.
  The players act, collide and are hit in world coordinates as the
  game does: nothing compares a player's screen position.
- **Asleep players** (`margin_freeze`, `margin_freeze_tint`): the game's own freeze kept past the
  original band, the player shown. In a margin with `margin_freeze` he is frozen as the game
  freezes him (his update skipped, `+$1F` bit 6), and `asleep_record` makes his draw record and
  sort entry from his slot as his update and `$E32D` would: the draw flags of `$C0F9`-`$C149`
  (bit 7, the blink bit 6 and the mark bit 5 under the game's conditions) and no sort entry when
  they hide him (`$E34A`); he wakes where the game wakes him, within 160 of the
  centre. With `margin_freeze_tint` his sprites are grey (`WIDE_SPRHI + 1`, the record's slot kept
  by the copy, `wide_margin_tint`).
- **Knocked players' wrap** (`sam_attacks_4_3`; its hook in `margin_enemies`' component): the wrap at `$9AC3` (bank 1, `wide_wrap`). On, it
  is the game's: at the screen's edges (16-bit, the camera's high byte being 0 as the game
  assumes). Off: at the wide view's edges (the camera less OM, plus 256 plus OM), so a player
  thrown across flies through the margin. The ball itself is never removed nor wrapped by the
  game: it already flies across the whole court.
- **No slowdown** (component `no_slowdown`, on): the match NMI's first call (`$EFDE`,
  `JSR $FE34`) becomes `JSR wide_clock`: overclock 255.
- **Smooth scrolling** (component `smooth_scroll`): the playfield's scroll (`$FD`, `$EC` bit 0)
  reported where the frame's start loads it from the camera (`$F12E`, `JSR $DB60`) and before
  every phase's wait for sprite 0 (`$F13A`, `JSR $FB10`), in a match (`$C5` bit 7), status 0
  else. A frame the game runs late reports nothing (the NMI applies the same scroll).
- **Invincible** (component `invincible`): the damage (bank 3 `$966D`, Japanese `$9653`) keeps
  the life of a player of the player's team (bit 7 of `$7A`/`$7B`, by his slot `$90`): every hit,
  every shot. In VS mode no team is the player's (`$F482`: `$7A` = `$7B` = 0) and nothing changes.
  The game has no invincibility of its own nor a debug flag to use (no such code in the disassembly).
- **No flicker** (component `no_flicker`, off): nothing blinks. The game's crowding rule gone:
  without an objects' margin the game's build runs its own code but for its call of the rule
  (bank 5 `$80A1`, `JSR $8125`, made `NOP`s); with one, `wide_flicker` keeps the back player the
  rule took out (the list put back). The CPU team's active player is no longer hidden on odd
  frames (`$C12E`, `LDA $90 / CMP $8D` made `JMP $C14B`, past his hidden flag `$C145`), and the
  "1" over the player's controlled player is drawn on every frame (`$C126`, the `BNE` of its
  test of `$069E` bit 1, made `NOP`s); `asleep_record` makes an asleep player's flags the same
  way. This gives up the game's only marker of the player the CPU controls (section 2), at the
  owner's request (2026-12-31); the "C" before his team's names still says which team the CPU
  plays. The pictures of Zaxnes (wide, 3D) have no 8-sprites-per-line limit; on a line with
  more than 8, a console would drop sprites instead.
- **Match select** (component `level_select`): the main loop's test of Start (`$F131`,
  `JSR $F63A`, Japanese `$F652`). In a World Cup match, paused, Select empties the other team
  (`$80` or `$81` = 0) and leaves the pause as Start does: the game ends the match won its own
  way (`$C17D`: its winner's scene) and goes on to the next match (`$71` + 1, its intro, its
  court). Select is free in a pause (the game reads only Start there). There is no stage select
  of the game's own (none in the disassembly).

Not here, for this game:

- `margin_edge_spawns` (A5): the game has no generators. Its twelve players are made when the
  teams are set (bank 4 `$80BF`) and no object is made during a match (`$C2D9` chooses a
  team-mate for a pass, it makes nothing).
- `margin_reserve` and `margin_freeze_slotless` (A6): every player has his own fixed slot from
  the match's start (twelve slots for twelve players, `$C998`), none is ever freed or asked for:
  there is no slot to complement, and an asleep player keeps his own, which nothing else could
  take.

## 4. Options and aids

| Key | Bit | Default | What it does |
|---|---|---|---|
| `margin_enemies` | 0 | on | the players acted and drawn in the margins (the game's freeze moved out by the margin) |
| `margin_freeze` | 5 | off | a player past the original view stays frozen as the game freezes him, drawn still |
| `margin_freeze_tint` | 6 | off | the asleep players in grey |
| `sam_attacks_4_3` | 7 | off | a knocked player wraps at the 4:3 edges (off: at the wide view's) |
| `no_slowdown` | 2 | on | extra CPU time each frame (overclock 255): no lag frames |
| `smooth_scroll` | 3 | off | the playfield's scroll reported to Zaxnes |
| `invincible` | 1 | off | your team loses no life |
| `level_select` | 4 | off | in a World Cup match, pause, then Select: the match won, the next one |
| `no_flicker` | 11 | off | nothing blinks: the game's crowding flicker (the back players), the CPU's active player's blink and the "1" over the player's |

With a margin of 0, or every option off, the game is the original's but for the timing of
section 5.

## 5. Checks

Runs with the local probe (`probes/`), USA build unless said.

- **Margins:** in World Cup matches (USA, England): the court, its fences and the city behind
  in the margins, the team names without margins.
- **The page's 64 sprites** (margin 128, a state where the page is full, 40 frames): the
  centre of the picture with `margin_enemies` on equal to it with the option off on every frame
  (the margins' records drawn after the screen's).
- **The World Cup's screens** after a match won by the match select (frames 1625, 1875): no
  sprite in the margins.
- **Players in the margins** (margin 128): the left team's outfielders (slots 0-2, x 67-138,
  162-245 pixels left of the centre), frozen and undrawn without the pack, drawn in the left
  margin; with `margin_freeze` off they act (slot 8 at +278 awake, `+$1F` 0, its y moving
  59 to 64); with it on they are still and grey, as in the pictures, and wake within 160.
- **Invincible:** from power-on, the same inputs, 4200 frames: the hit player's life `28` to
  `1F` without, `28` kept with.
- **Match select:** paused at frame 1300, Select at 1340: `$80` 0, `$78` `0E` (won), the winner's
  scene, then *Elimination round 2, England*, `$71` 1, `$7A` 2, the next match from 2600. The
  same on the Japanese build (`$71` 1, `$7A` 2).
- **Smooth scrolling** (`SMOOTHLOG`, a match, margins 128 and 0): 61 moving frames, the reported
  camera the playfield's on 60 (offset 0), one one picture late right after two frames the game
  ran late; 6 frames without a camera in the match (late frames).
- **Parity, every option off** (against the ROM without the pack, 6000 frames from power-on
  into a match and played on, the same inputs, margins 0 and 128): the RAM the same at every
  500th frame but for stack bytes below the game's own (`$01DD`-`$01EF`, the return addresses
  the NMI's call `$F00D` pushed there, at 1000, 1500 and 2000; nothing at the nine others). A
  movie made without the pack replays with it at margin 0, options off.
- **Parity, `margin_enemies` on at margin 0** (its component's hooks applied, OM 0): the RAM the
  same through frame 1000; about frame 1500 the match goes another way. A timing difference
  only: the hooks' 9 cycles (the sprite build's entry once a frame, the frozen path per frozen
  player) move a lag frame of a game that runs late one frame in two, so when it reads the pads.
  A movie made without the pack desyncs there with `margin_enemies` on, even at margin 0. With one overclock line it ran 4 frames ahead
  at 1600, so none is asked without an objects' margin.
- **The overclock with the margins** (`no_slowdown` off, margin 128): the logic's counter at
  1200 is the original's (`4A`) with 4 lines, `4B` with 8, `49` with 0; past it the margins'
  players change the match. 8 were asked before the second sprite page; since it (the copy draws
  every margin record, clears and hides the second page, splits the list) 32: on the same inputs
  (harness, from power-on into a match, frames 600-1200) the phases done per NMI are 449 of 600
  with 32 lines, against 442 for the earlier pack with 8 and 379 for this one with 8.
- **The owner's movie of 2026-12-30** (`Super Dodge Ball (USA).mv1`, margin 128, options
  `margin_enemies`, `no_slowdown`, `smooth_scroll`; notes at frames 68, 72, 76: "a player
  blinks, and others too"). Cause found: with the margins the console's page of 64 sprites was
  full on every frame (the margins' records drawn into the sprites left, `$0617` wrapping), so the
  last records of the list were cut: the lower left margin's player shown as a head only, the
  others shown or not as the screen's players took more or fewer sprites; and the margins'
  players, in the sort list, added to the count of the game's flicker (`$81A2`). Fixed by the
  second sprite page and `wide_flicker` (section 3). Checked with the movie and `zax-harness`
  (`--trace-ram`, `--png-nes`): the console's page uses 49 to 57 sprites as the original's
  (it was 64 on every frame), the four left margin's players whole and steady on frames 64-76;
  the two players that still blink (slot 5, the CPU team's active player `$8D`, and the back
  player slot 8 at the right edge) blink on alternate frames of the game's as in the original
  replayed without the pack (the game's own flicker, section 2). Default options at margin 128
  (frames 900-907 of a run from power-on): the earlier pack showed two of the left margin's
  players missing and one cut, this one all of them. The Japanese builds run into a match with
  the margins' players drawn.
- **Parity after the fix** (harness, 3000 frames from power-on into a match, the same inputs):
  every option off at margins 0 and 128, and the default options at margin 0, the RAM equal on
  every frame to the earlier pack's (the fix only runs with an objects' margin). Against the
  harness's run without any pack both packs, the earlier one too, part at frame 474 (`$0106`,
  scratch bytes, then the match): not from this fix; the probe's comparison above is the
  reference. With `smooth_scroll` on at margin 0 one scratch byte (`$01`) differs on one frame,
  the hack's code having moved (a branch's page crossing).
- **Builds:** each run into a match with its pack (`PACKDBG`: the 30 checks and hooks found):
  USA, USA Virtual Console, Japan, Japan Virtual Console.

- **The owner's movie of 2026-12-31** (`Super Dodge Ball (USA).mv2`, margin 128, options
  `margin_enemies`, `no_slowdown`, `smooth_scroll`; note at frame 110: "look at the players who
  blink in this movie, I do not move on purpose"). Two players blinked on alternate frames of
  the game's: slot 5, the CPU team's active player (`$8D`), and slot 8, a back player at the
  right edge (world x 445, the camera 184: his centre 5 pixels past the screen). Replayed without
  the pack the same two blink, slot 8 only on his few columns inside the screen. Cause: the
  game's crowding rule (`$8125`, even frames) took slot 8 out of the sort list; with the margins
  the whole of him blinked. Fixed by `flicker_edge` (section 3). The fix first made the build
  run past the frame on the frames both players were drawn (one NMI in nine late, a page DMA'd
  half built: two sprites of the upper left margin's player shown 256 pixels off on frame 100 of
  the movie), cured by the timeless zone (section 3). Checked with `zax-harness` from a state of
  the movie at frame 96 (the replay of a changed pack diverges): slot 8 steady on frames 97-120
  (the pictures change only by his breathing animation every 8 frames), slot 5 and the "1"
  blinking as in the original, no late phase in 40 frames (one in nine before the timeless
  zone). The movie mv1 (frames 60-77) the same: only slot 5 and the "1" blink. On the probe's
  inputs (3000 frames from power-on, margin 128, default options) the phases still running at a
  frame's end in a match, frames 600-3000: 54 with the earlier pack, 0 now; without
  `no_slowdown` 711 and 55.
- **Parity after the mv2 fix** (`zax-harness`, the same 3000 frames, RAM after every frame
  against the earlier pack): margin 0 with the default options and with every option off equal
  on every frame; margin 128 every option off equal; margin 0 with `smooth_scroll` on one
  scratch byte (`$01`) on one frame (frame 761), the code having moved again.
- **No flicker** (`zax-harness` with the catalogue's option): margin 0, the option off against
  the earlier pack, equal on every frame (3000); the option on parts from the option off at
  frame 765 (the sort list), the pictures from frame 965 (the build's time changed, so the
  course of the match). Margin 128, the default options with and without it: on frames
  1182-1185 the left back player (white shirt, x 132-150 of the wide picture) is missing without
  the option and shown with it; with it (then) the CPU's active player kept his blink, given up since (below) (the movies mv1
  and mv2 replayed with the option added to their header: slot 5 still alternates, the other
  players steady). The Japanese builds and the USA Virtual Console build run into a match with
  and without it (margin 128, 1300 frames).

- **The owner's movie mv3 of 2026-12-31** (`Super Dodge Ball (USA).mv3`, margin 200, options
  2061: `margin_enemies`, `no_slowdown`, `smooth_scroll`, `no_flicker`; note at frame 1248:
  "sometimes it flashes, and black appears"). The court's margins went black for one or two
  frames, and on two of them (967-968) the margins' players vanished too. Cause: the hack took
  `$C5` bit 7 for "a match" (the decoder, `wide_decode/superdodgeball.rs`, and `wide_nmi`); it is
  the state's "begun" flag, clear for the first frame or two of every new state of play
  (section 2). With it clear the decoder drew no margin, and `wide_nmi` put the objects' margin
  to 0 (the second page hidden, the margins' players frozen and undrawn as the game's). Fixed:
  the decoder (Zaxnes) takes a match as `$C5` bit 7, or `$0100` = `$C0` with `$78` bits 3 and 2
  `08`; `wide_nmi`, when the old rule drops a margin it had, keeps it while `$78` says the match
  is begun and not over (it runs in the match's NMI), so its cycles on every path without the
  margins are the earlier pack's. The marks' loop of `wide_nmi` is a subroutine now
  (`wide_marks`, run only with the margins, timeless). Checked with `zax-harness` (`--dump-frame`
  every frame, the decoded margin tiles and the margins' sprites counted per frame): mv3 at
  margin 200, before 17 frames with no court in the margins (and 2 without the margins'
  players), after none, the replay in step (`$C5` the same on every frame); at margin 128 the
  same 17 before, none after; the movie mv4 (125 frames, recorded just after) 2 before, none
  after; the picture of frame 1248 with its margins. Parity (`zax-harness`, the probe's 3000
  frames from power-on into a match, RAM after every frame against the earlier pack): margins 0
  and 128 every option off, margin 0 default options, equal on every frame; margin 128 default
  options, the game's RAM equal, only stack bytes below the game's (`$01F0`, `$01F2`, `$01F4`:
  return addresses into the hack's code, moved). Core tests (`zax-nes --lib`) pass. Still
  black at margin 200: the court's columns past the camera's clamps (world 0-31 and 480-511,
  the game's leftovers there, section 3), and past the ring: the wide view (656 pixels) is wider
  than the court (512).
- **No flicker, nothing blinks** (owner's request of 2026-12-31). `zax-harness`, visible sprites
  counted per frame: mv2 (margin 128) frames 90-125 without the option 92, 101, 93, 100 by four
  frames (the CPU's active player's 8 sprites and the "1" on alternate frames), with it 101 on
  every frame; mv1 frames 56-100 the same (101 on every frame with it); mv3 (the option on in its
  header) frames 1180-1248: 101-102, the ball's sprite only; margin 0 (the probe's inputs, frames
  1200-1240) 48-56 without, 57 on every frame with it. Pictures of mv2 frames 96 and 100: without
  the option the CPU's player missing on one and the "1" on the other, with it both on both.
  The option off: the RAM equal to the earlier pack's on every frame (the parity runs above,
  bit 11 clear). The four builds (USA, its Virtual Console build, Japan, its Virtual Console
  build) run into a match with and without it (margin 128, 1300 frames).

Not checked at run time: the wrap of a knocked player (the shots of kinds 8 and 11 were not
reached by the probe's inputs); read from the code only.

## 6. Builds

- *Super Dodge Ball (USA) (Virtual Console)*: nine bytes differ (the flashes, `$F81C`-`$F84A`),
  nowhere the hack or the decoder reads: the USA pack, by its signatures.
- *Nekketsu Koukou Dodgeball-bu (Japan)*: the same code; the fixed bank's routines from `$E32D`
  on are `$6D` further (the off-screen test `$E464`, its frozen path `$E4D0`, the records'
  pointers `$E40F`), the pause's test `$18` further (`$F652`), the damage `$1A` nearer (bank 3
  `$9653`); bank 5's sprite build differs in one operand (`$8299`) and its tables, so its copy
  is made from its own ROM. Its own pack (`-D JAPAN`, `JAPAN_PLACES` in `tools/build.py`).
- *Nekketsu Koukou Dodgeball-bu (Japan) (Virtual Console)*: the flashes differ (`$F834` on): the
  Japanese pack, by its signatures.
- No European build was found on this machine.

### A. `src/wide.s`

```asm
; Super Dodge Ball (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates, the extension's RAM, the game's ROM). Its registers and
; RAM are at $3000-$3FFF. Talks to the Zaxnes widescreen extension
; (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The margins are the decoder's (rust/crates/zax-nes/src/wide_decode/superdodgeball.rs): the
; court, which the game draws whole in the two nametables.
;
; The game's frame is four NMIs long: the main loop ($F09F) runs a phase of its logic ($06B0:
; the slots 0-3, 4-7, 8-11, then the sprites), sets $0106 and waits for the NMI to clear it
; ($F1A2, the idle loop), then waits for sprite 0 ($F13D) before the next phase. The logic often
; runs past a frame (the original lags about one frame in two in a match), so CPU time the hack
; adds to the logic changes where the game lags: the per-frame work is in the match NMI ($EFE1),
; whose time the sprite 0 wait absorbs, and the hooks in the logic cost a few cycles only on the
; paths of a player or a sprite off the screen.
;
; The twelve players live in fixed slots ($031F + $38 n, their pointers at $C998) with a 16-bit
; world x (+$30/$31); the ball, the passes and the hits are all in world coordinates. The game
; freezes a player 160 pixels or more from the screen's centre ($E3F7: his update skipped,
; $C05D) and leaves him out of the sprite build; the sprite build (bank 5 $8040) clips each
; sprite to the screen on a 16-bit x ($8485, $8307).

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: the margin the host offers
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_LAYOUT     = EXT + $007    ; bit 5: the sprites' high bytes kept per sprite page
ZONE_TIMELESS   = $40           ; WIDE_LAYOUT bit 6: the zone's code takes no time
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
WIDE_OPTIONS_HI = EXT + $01D    ; R: the options' bits 8-15
WIDE_PAGE       = EXT + $00C    ; W: the sprite page built (its high bytes cleared)
WIDE_SPRHI      = EXT + $100    ; W: sprite n's high byte of x at +4n, its flags at +4n+1
SPR2            = EXT + $300    ; with WIDE_LAYOUT bit 2: the second page of 64 sprites (OAM format)
SPR2HI          = EXT + $400    ; its sprite n's high byte of x at +4n, its flags at +4n+1
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

OPT_ENEMIES     = $01           ; bit 0: margin_enemies (the players in the margins)
OPT_NO_SLOWDOWN = $04           ; bit 2: no_slowdown
OPT_FREEZE      = $20           ; bit 5: margin_freeze
OPT_TINT        = $40           ; bit 6: margin_freeze_tint
OPT_ATTACKS_4_3 = $80           ; bit 7: sam_attacks_4_3
OPT_NO_FLICKER  = $08           ; bit 11 (WIDE_OPTIONS_HI bit 3): no_flicker

.ifndef MAX_MARGIN
MAX_MARGIN      = 248           ; the decoder fills any margin the host offers
.endif
OM_MAX          = 248           ; the objects' margin: the players' x is 16-bit everywhere
.ifndef HACK_LINES
HACK_LINES      = 32            ; the scanlines the margins' players take (section 5 of the doc)
.endif
.ifndef HACK_LINES_0
HACK_LINES_0    = 0             ; without the objects' margin (section 5 of the doc)
.endif
SPRITE_PAGE     = $02           ; the game's sprite page (OAM DMA from $0200, $FE34)

; Hack RAM.
WV_MO           = EXT + $200    ; the objects' margin of this frame of the game's
WV_SLOT         = EXT + $201    ; the record the copy of the sprite build draws
WV_LO           = EXT + $202    ; scratch
WV_HI           = EXT + $203
WV_TLO          = EXT + $204
WV_THI          = EXT + $205
WV_STAMP        = EXT + $206    ; the asleep marks of the next sprite build
WV_CUR          = EXT + $207    ; the asleep marks of this sprite build
WV_CNT          = EXT + $208    ; the copy's draw loop: its records, its pass, those left
WV_PASS         = EXT + $209
WV_LEFT         = EXT + $20A
WV_IDX2         = EXT + $20B    ; the second page: its index (the game's $0617 there), the end
WV_END2         = EXT + $20C    ; of the last build's sprites in it (0: all 64), its WIDE_LAYOUT
WV_P2ON         = EXT + $20D    ; bit (4 once it was built, 0 without the margins)
WV_ASLEEP       = EXT + $210    ; per slot (12): the stamp of the build that draws him asleep
WV_WIDE         = EXT + $220    ; per slot (12): the stamp of the build he is in a margin for
WV_LIST         = EXT + $230    ; the sort list's copy (26 bytes) while wide_flicker reorders it
WV_N            = EXT + $24C    ; wide_flicker: the list's records, the original's
WV_K            = EXT + $24D
WV_P2S          = EXT + $24E    ; the back player the game's flicker took out, kept on the second page ($FF: none)

; The game.
RESET_GO        = $FF61         ; the reset after the MMC1's reset
NMI_TASK        = $FE34         ; the match NMI's first call the no_slowdown hook goes on to
SCROLL_LOAD     = $DB60         ; the frame's start: the scroll loaded from the camera
PHASE_CALL      = $FB10         ; the main loop's call before its wait for sprite 0
SOUND           = $FA15         ; plays the sound A
.ifdef JAPAN
; Nekketsu Koukou Dodgeball-bu (Japan): the same code, the fixed bank's routines from $E32D on
; $6D further (the off-screen test $E464), the pause's test $18 further.
PAUSE_TEST      = $F652         ; the main loop's test of Start (pause)
RECORDS         = $E40F         ; the draw records' pointers per slot ($0618 + 7 n)
.else
PAUSE_TEST      = $F63A         ; the main loop's test of Start (pause)
RECORDS         = $E3A2         ; the draw records' pointers per slot ($0618 + 7 n)
.endif
WRAP_DONE       = $9AA6         ; bank 1: after the wrap of a player knocked across the screen
CAMERA_X        = $C3           ; the camera across: pixels, high byte
CAMERA_X_HIGH   = $C4
SLOT            = $90           ; the object loop's slot
PHASE           = $06B0         ; the phase of the game's frame (3: the sprite build)
NMI_MODE        = $0100         ; $C0: the match's NMI ($EFD9), set by the match's main loop
FRAME_DONE      = $0106         ; bit 0: the phase's logic is done (set before the wait)
SORT_COUNT      = $067A         ; the sprite build's records, the list's end, the list
SORT_END        = $067B
SORT_LIST       = $067C
PAD_NEW         = $F5           ; pad 1, newly pressed (bit 5 Select, bit 4 Start)
PAUSE           = $06B2         ; bit 6: paused
MODE            = $70           ; $60 bits: 0 World Cup, $20 Bean Ball, $40 VS
TEAMS           = $7A           ; $7A/$7B the teams of slots 0-5 / 6-11, bit 7 the player's
LEFT            = $80           ; $80/$81 the players left in each team
STATE           = $C5           ; bit 7: a match
MATCH_END       = $78           ; bit 2: the match is over

.segment "CODE"
.org $2000

; The reset (the vector at $FFFC points here instead of $FFE8): the MMC1's reset (INC $FFF1, as
; the game's), the margin asked for, the most the decoder fills (the extension gives the host's
; when it is less), then the game's reset. The path takes 15 cycles, as the game's (INC 6, three
; NOP, JMP 3): its wait for the PPU ends on the same cycle.
wide_boot:
    INC      $FFF1
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    JMP      RESET_GO

; OM: the host's margin, at most OM_MAX; 0 with margin_enemies off or no margin: the original.
objects_margin:
    LDA      WIDE_OPTIONS
    AND      #OPT_ENEMIES
    BEQ      :+
    LDA      WIDE_HOST
    CMP      #OM_MAX
    BCC      :+
    LDA      #OM_MAX
:   RTS

; The match NMI's path of a phase done, after its PPU work ($F00D, in place of LDA #$00 /
; STA $0106: the game's release of its wait, done here last), so never on an NMI that cuts a
; phase running late. On the NMI that ends the third phase (the sprite build next), once a frame
; of the game's: the high bytes kept per sprite page (a lag frame shows the page with the ones it
; was built with; the copy of the build clears its page's as it starts), the second sprite page
; shown with the margins once the copy of the build has filled it, the objects' margin of
; the frame (0 outside a match, $C5 bit 7 or $78 bit 3, and once it is over, $78 bit 2: the
; page's high bytes then cleared, as no sprite build may come before the World Cup's screens),
; the asleep marks' stamp moved on, and without no_slowdown (its own 255) the lines that pay for
; the hack's work (Zaxnes ends them at the game's wait, $F1A2).
wide_nmi:
    LDA      PHASE
    CMP      #$03
    BNE      @out
    LDA      #$20
    STA      WIDE_LAYOUT
    LDA      WV_STAMP               ; the build draws the marks made with WV_STAMP
    STA      WV_CUR
    CLC
    ADC      #$01
    STA      WV_STAMP
    JSR      objects_margin
    BIT      STATE
    BPL      :+
    TAY
    LDA      MATCH_END
    AND      #$04
    BNE      :+
    TYA
    .byte    $2C                    ; BIT abs: skips the LDA #$00
:   LDA      #$00                   ; outside a match or the match over: none
    TAX                             ; (the NMI keeps X)
    BNE      @set
    LDA      WV_MO                  ; the margins just gone: the last build's high bytes cleared,
    BEQ      @set                   ; the second page no longer shown
    LDA      MATCH_END              ; still in the match, begun ($78 bit 3) and not over (bit 2):
    AND      #$0C                   ; $C5 bit 7 is its state's "begun" flag, and the game writes a
    CMP      #$08                   ; new state of play without it for its first frame or two (a
    BNE      :+                     ; throw-in, a player out: the margins went black, owner's mv3);
    JSR      objects_margin         ; this NMI is the match's
    TAX
    BNE      @set
:
    LDA      #SPRITE_PAGE
    STA      WIDE_PAGE
    STX      WV_P2ON
@set:
    STX      WV_MO
    TXA
    BEQ      @clock
    LDA      WV_P2ON                ; the second page shown once the copy of the build filled it,
    ORA      #$20 | ZONE_TIMELESS   ; the hack's code timeless with the margins
    STA      WIDE_LAYOUT
    JSR      wide_marks
@clock:
    LDA      WIDE_OPTIONS
    AND      #OPT_NO_SLOWDOWN
    BNE      @out
    LDA      #HACK_LINES_0
    LDY      WV_MO
    BEQ      :+
    LDA      #HACK_LINES
:   STA      WIDE_OVERCLOCK
@out:
    LDA      #$00                   ; the game's
    STA      FRAME_DONE
    RTS

; The asleep and margin marks of earlier builds put out of the stamp's way (wide_nmi, with the
; margins: the hack's code is timeless then).
wide_marks:
    LDY      #$0B                   ; the marks of earlier builds put out of the stamp's way
@each:
    LDA      WV_CUR
    SEC
    SBC      #$01
    STA      WV_LO
    LDA      WV_ASLEEP,Y
    CMP      WV_CUR
    BEQ      :+
    LDA      WV_LO
    STA      WV_ASLEEP,Y
:   LDA      WV_WIDE,Y
    CMP      WV_CUR
    BEQ      :+
    LDA      WV_LO
    STA      WV_WIDE,Y
:   DEY
    BPL      @each
    RTS

; The game's off-screen test, a player 160 or more from the screen's centre ($E463, in place of
; SEC / LDY #$1F / LDA ($4D),Y / ORA #$40 / STA ($4D),Y / RTS: frozen, carry set): A is the
; distance's high byte (1-2, from $E45B) or its low byte ($A0 and up, high byte 0, from $E461),
; $61 the low byte. The hack freezes him from 160 + OM on. Between the two (a margin), with
; margin_freeze he is frozen as the game does, and his draw record made from his slot as his
; update would make it; without, he plays (carry clear). Y is free (the game's LDY #$1F).
wide_cull:
    LDY      WV_MO
    BNE      @wide
@frozen:
    SEC                             ; the game's
    LDY      #$1F
    LDA      ($4D),Y
    ORA      #$40
    STA      ($4D),Y
    RTS
@wide:
    PHA
    TYA
    CLC
    ADC      #$A0
    STA      WV_TLO
    LDA      #$00
    ADC      #$00
    STA      WV_THI
    PLA
    CMP      #$A0
    BCC      :+
    LDA      #$00                   ; from $E461: the high byte is 0
:   STA      WV_HI
    LDA      $61                    ; past 160 + OM: frozen and not drawn, as the game's
    CMP      WV_TLO
    LDA      WV_HI
    SBC      WV_THI
    BCS      @frozen
    LDY      SLOT                   ; in a margin: left out of the game's flicker
    LDA      WV_STAMP
    STA      WV_WIDE,Y
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BNE      @asleep
    CLC                             ; awake
    RTS
@asleep:
    LDY      SLOT
    LDA      WV_STAMP
    STA      WV_ASLEEP,Y
    JSR      asleep_record
    JMP      @frozen

; An asleep player's draw record ($4D his slot, $90 its number), as the game's update and $E32D
; make it: the draw flags as $C0F9-$C149 set them (the low five of +$2E; unless he is out, +$00
; bit 1, or the match over, $78 bit 2: bit 7 from +$01 bit 7, bit 6 the blink of a player with
; +$00 bit 6 on frames with $069E bit 1 clear, bit 5 the mark of the slot $8D in the states 0 and
; 4 of $C5 on odd frames; with no_flicker bit 6 on every frame and never bit 5, as its hooks at
; $C126 and $C12E make the game's), the sort list's entry by y (0 above, $FF below the screen)
; unless the flags hide him (($43 & $70) = $20, $E34A), the record of 7 bytes at $0618 + 7 n.
asleep_record:
    LDA      SLOT                   ; the record's pointer
    ASL      A
    TAY
    LDA      RECORDS,Y
    STA      $65
    LDA      RECORDS + 1,Y
    STA      $66
    LDY      #$2E                   ; the flags
    LDA      ($4D),Y
    AND      #$1F
    STA      WV_LO
    LDY      #$00
    LDA      ($4D),Y
    AND      #$02
    BNE      @flags
    LDA      MATCH_END
    AND      #$04
    BNE      @flags
    LDY      #$01                   ; bit 7: +$01 bit 7
    LDA      ($4D),Y
    AND      #$80
    ORA      WV_LO
    STA      WV_LO
    LDA      MATCH_END              ; bit 6: the blink
    AND      #$01
    BNE      :+
    LDY      #$00
    LDA      ($4D),Y
    AND      #$40
    BEQ      :+
    LDA      WIDE_OPTIONS_HI        ; no_flicker: on every frame ($C126)
    AND      #OPT_NO_FLICKER
    BNE      @one
    LDA      $069E
    AND      #$02
    BNE      :+
@one:
    LDA      WV_LO
    ORA      #$40
    STA      WV_LO
:   LDA      WIDE_OPTIONS_HI        ; no_flicker: never ($C12E)
    AND      #OPT_NO_FLICKER
    BNE      @flags
    LDA      SLOT                   ; bit 5: the mark of the slot $8D
    CMP      $8D
    BNE      @flags
    LDA      STATE
    AND      #$7F
    BEQ      :+
    CMP      #$04
    BNE      @flags
:   LDA      $069E
    AND      #$01
    BEQ      @flags
    LDA      WV_LO
    ORA      #$20
    STA      WV_LO
@flags:
    LDA      WV_LO
    LDY      #$00
    STA      ($65),Y
    AND      #$70
    CMP      #$20
    BEQ      @record                ; hidden: no sort entry
    LDX      SORT_END               ; the sort list: the slot, the y
    LDA      SLOT
    STA      SORT_LIST,X
    LDY      #$34
    LDA      ($4D),Y
    BMI      @top
    BNE      @low
    DEY
    LDA      ($4D),Y
    JMP      @y
@low:
    LDA      #$FF
    BNE      @y
@top:
    LDA      #$00
@y:
    STA      SORT_LIST + 1,X
    INC      SORT_COUNT
    INC      SORT_END
    INC      SORT_END
@record:
    LDY      #$2C                   ; +$2C, +$2D, x
    LDA      ($4D),Y
    LDY      #$01
    STA      ($65),Y
    LDY      #$2D
    LDA      ($4D),Y
    LDY      #$02
    STA      ($65),Y
    LDY      #$30
    LDA      ($4D),Y
    LDY      #$03
    STA      ($65),Y
    LDY      #$31
    LDA      ($4D),Y
    LDY      #$04
    STA      ($65),Y
    LDY      #$33                   ; y + the height
    LDA      ($4D),Y
    LDY      #$36
    CLC
    ADC      ($4D),Y
    LDY      #$05
    STA      ($65),Y
    LDY      #$34
    LDA      ($4D),Y
    LDY      #$37
    ADC      ($4D),Y
    LDY      #$06
    STA      ($65),Y
    RTS

; A sprite the game hides, past the screen's edge: $05:$04 is its x on the screen plus 4,
; $07:$06 its y. In a margin of OM it is drawn there (carry clear: A its high byte, 0 for the
; 252-255 the game hid, Z set then; the game's visible path then stores $04 - 4), else hidden
; (carry set).
margin_test:
    LDA      $06                    ; y: the game's
    CMP      #$04
    BCC      @hide
    LDA      $07
    BNE      @hide
    LDA      $04
    SEC
    SBC      #$04
    STA      WV_LO
    LDA      $05
    SBC      #$00
    BEQ      @shown                 ; 252-255: the game hid them
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @hide
    LDA      #$00                   ; left: x >= -OM
    SEC
    SBC      WV_MO
    CMP      WV_LO
    BEQ      :+
    BCS      @hide
:   CLC
    LDA      #$FF
    RTS
@right:
    LDA      WV_LO                  ; right: x - 256 + 8 <= OM
    CLC
    ADC      #$08
    BCS      @hide
    CMP      WV_MO
    BEQ      :+
    BCS      @hide
:   CLC
    LDA      #$01
    RTS
@shown:
    CLC
    LDA      #$00
    RTS
@hide:
    SEC
    RTS

; The console's page ($0200, X its place there), the records near the screen: a sprite the game
; hides there is hidden there as the game's, so that the page holds the original's sprites only,
; and when it is in a margin it is drawn on the second page instead (its next place WV_IDX2, its
; high byte in SPR2HI). The single sprites (the copy's $8342: tile $02, attributes $03).
wide_margin:
    JSR      margin_test
    BCS      margin_hide
    STA      WV_HI
    LDY      WV_IDX2
    BEQ      margin_hide            ; the second page full
    LDA      $02
    STA      SPR2 + 1,Y
    LDA      $03
    STA      SPR2 + 2,Y
    LDA      #$00
    STA      WV_TLO                 ; no tint
margin_move:
    LDA      $06                    ; y as the game's ($8319)
    CLC
    ADC      #$04
    EOR      #$FF
    SEC
    SBC      #$10
    STA      SPR2,Y
    LDA      WV_LO                  ; x as the game's, $04 - 4
    STA      SPR2 + 3,Y
    LDA      WV_HI
    STA      SPR2HI,Y
    LDA      WV_TLO
    STA      SPR2HI + 1,Y
    TYA
    CLC
    ADC      #$04
    STA      WV_IDX2
margin_hide:
    LDA      #$F8                   ; the game's
    STA      $0200,X
    SEC
    RTS

; An object's sprite (the copy's $849A: its tile and attributes already at $0201,X/$0202,X): the
; same, an asleep player's grey.
wide_margin_tint:
    JSR      margin_test
    BCS      margin_hide
    STA      WV_HI
    JSR      asleep_tint
    LDA      #$00
    ROL      A
    STA      WV_TLO
    LDY      WV_IDX2
    BEQ      margin_hide
    LDA      $0201,X
    STA      SPR2 + 1,Y
    LDA      $0202,X
    STA      SPR2 + 2,Y
    JMP      margin_move

; The second page (the margins' records, X their place in it): drawn in a margin, its high byte
; in SPR2HI (the high bytes and flags cleared before the build, see wide_build_gate), else hidden
; as the game's.
wide_margin2:
    JSR      margin_test
    BCS      @hide
    BEQ      :+
    STA      SPR2HI,X
:   CLC
    RTS
@hide:
    LDA      #$F8
    STA      SPR2,X
    SEC
    RTS

; An object's sprite of a margin's record (the copy's $849A on the second page): drawn there, an
; asleep player's grey.
wide_margin_tint2:
    JSR      wide_margin2
    BCS      @out
    JSR      asleep_tint
    BCC      @out
    LDA      #$01
    STA      SPR2HI + 1,X
    CLC
@out:
    RTS

; Carry set when the record drawn (WV_SLOT) is an asleep player to tint (margin_freeze_tint).
asleep_tint:
    LDA      WIDE_OPTIONS
    AND      #OPT_TINT
    BEQ      @no
    LDY      WV_SLOT
    CPY      #$0C
    BCS      @no
    LDA      WV_ASLEEP,Y
    CMP      WV_CUR
    BNE      @no
    SEC
    RTS
@no:
    CLC
    RTS

; The game's flicker (the copy's $80A1, in place of JSR $8125): on alternate frames, when four
; records or more are within 32 lines of a back player's, the game leaves that player out of the
; sort list ($8200), so that a line holds 8 sprites at most. The original's list holds only the
; players the game does not freeze; the margins' players (WV_WIDE, those the original froze) add
; to its count and make it flicker more, though their sprites take no place on the screen's
; lines. So the list is put in two parts, the original's records first (their order kept, near
; ones all among them) then the margins', and the game's choice made on the first part alone:
; the same choice as the original's. A record it leaves out closes up the rest, but for two
; cases where he is kept, the list put back as it was: a back player at the screen's edge
; (flicker_edge: the original shows half of him or less, the margin would show him blink whole,
; owner's movie mv2), drawn whole on the second page (WV_P2S, wide_draw's second pass); and any,
; where he stands, with the option no_flicker (bit 11), whose hooks in the game's logic also stop
; the two other blinks: the CPU team's active player's ($C12E-$C149, his hidden flag on odd
; frames) and the "1" over the player's ($C11B-$C12C, drawn on alternate pairs of frames).
wide_flicker:
    LDA      #$FF                   ; no back player kept yet
    STA      WV_P2S
    LDA      SORT_COUNT
    STA      WV_N
    ASL      A
    BNE      :+
    JMP      $8125                  ; no record
:   TAX
@copy:
    DEX
    LDA      SORT_LIST,X
    STA      WV_LIST,X
    TXA
    BNE      @copy
    JSR      flicker_split
    LDA      WV_K                   ; the game's choice on the original's records
    STA      SORT_COUNT
    JSR      $8125
    LDA      SORT_COUNT
    CMP      WV_K
    BEQ      @all
    JSR      flicker_edge           ; one left out ($01 his slot): at the screen's edge,
    BCC      :+                     ; kept whole on the second page
    LDA      $01
    STA      WV_P2S
    BCS      @keep
:   LDA      WIDE_OPTIONS_HI        ; no_flicker: kept where he is
    AND      #OPT_NO_FLICKER
    BEQ      @out
@keep:
    JSR      flicker_split          ; the list as before the game's choice, every record
    LDA      WV_N
    STA      SORT_COUNT
    RTS
@out:
    LDA      SORT_COUNT             ; the margins' records closed up
    ASL      A
    TAY
    LDA      WV_K
    ASL      A
    TAX
@close:
    TXA
    LSR      A
    CMP      WV_N
    BCS      @all
    LDA      SORT_LIST,X
    STA      SORT_LIST,Y
    LDA      SORT_LIST + 1,X
    STA      SORT_LIST + 1,Y
    INX
    INX
    INY
    INY
    BNE      @close
@all:
    LDA      WV_N                   ; the records: those left
    SEC
    SBC      WV_K
    CLC
    ADC      SORT_COUNT
    STA      SORT_COUNT
    RTS

; The sort list rebuilt from its copy WV_LIST in two parts, the original's records first (their
; order kept) then the margins' (WV_WIDE); WV_K the original's.
flicker_split:
    LDY      #$00                   ; Y: where the next record goes
    STY      WV_K
    LDA      #$00                   ; the original's first, then the margins'
    STA      WV_PASS
@part:
    LDX      #$00
@each:
    LDA      WV_LIST,X
    STX      WV_TLO
    TAX
    LDA      #$00                   ; A: 1 for a margin's record
    CPX      #$0C
    BCS      @class
    LDA      WV_WIDE,X
    EOR      WV_CUR
    BNE      @orig
    LDA      #$01
    BNE      @class
@orig:
    LDA      #$00
@class:
    LDX      WV_TLO
    CMP      WV_PASS
    BNE      @skip
    LDA      WV_LIST,X
    STA      SORT_LIST,Y
    LDA      WV_LIST + 1,X
    STA      SORT_LIST + 1,Y
    INY
    INY
    LDA      WV_PASS
    BNE      @skip
    INC      WV_K
@skip:
    INX
    INX
    TXA
    LSR      A
    CMP      WV_N
    BCC      @each
    INC      WV_PASS
    LDA      WV_PASS
    CMP      #$02
    BCC      @part
    RTS

; Carry set when the back player the game's flicker took out (slot $01) is at the screen's edge:
; his record's x (his centre) less than 4 pixels inside it or past it (d = x - camera, d < 4 or
; d >= 252). The original shows half of him or less there; with the margins the rest of him is
; seen, and blinking him whole would show the margin a blink the original's screen hardly has.
flicker_edge:
    LDA      $01
    ASL      A
    TAY
    LDA      RECORDS,Y
    STA      $61
    LDA      RECORDS + 1,Y
    STA      $62
    LDY      #$03
    LDA      ($61),Y
    SEC
    SBC      CAMERA_X
    STA      WV_LO
    INY
    LDA      ($61),Y
    SBC      CAMERA_X_HIGH
    BNE      @edge                  ; past an edge (negative, or 256 and up)
    LDA      WV_LO
    CMP      #$04
    BCC      @edge
    CMP      #$FC
    RTS                             ; carry set from 252 on
@edge:
    SEC
    RTS

; The copy's draw loop (its $80A6-$80B6; the game's sorted list at $067C, $067A records): two
; passes, first the records near the screen (x from the camera within [-24, 280): the original's
; view and its band) on the console's page, then the margins' on the extension's second page
; (b6_, 63 sprites of their own), so that the margins never take the console page's sprites from
; a player on the screen, nor run out of sprites themselves (a full page left the last records
; out, a margin's player shown one frame and not the next as the screen's players blink). Each
; in the list's order (its y), the record's slot kept for the tint; $067A left at 0 as the game's
; loop leaves it. The back player wide_flicker kept at the screen's edge (WV_P2S) goes to the
; second pass, his sprites on the screen too (the second page is drawn over the centre).
wide_draw:
    LDA      SORT_COUNT
    STA      WV_CNT
    LDA      #$00
    STA      WV_PASS
@pass:
    LDX      #$00
    LDA      WV_CNT
    STA      WV_LEFT
@loop:
    LDA      SORT_LIST,X            ; the record's x from the camera
    CMP      WV_P2S                 ; the back player kept by wide_flicker: the second page
    BEQ      @far
    ASL      A
    TAY
    LDA      RECORDS,Y
    STA      $61                    ; (the draw sets $61/$62 itself)
    LDA      RECORDS + 1,Y
    STA      $62
    LDY      #$03
    LDA      ($61),Y
    SEC
    SBC      CAMERA_X
    STA      WV_TLO
    INY
    LDA      ($61),Y
    SBC      CAMERA_X_HIGH
    STA      WV_THI
    LDA      WV_TLO                 ; + 24: near when 0 <= d + 24 < 304
    CLC
    ADC      #24
    STA      WV_TLO
    LDA      WV_THI
    ADC      #$00
    BMI      @far
    BEQ      @near
    CMP      #$01
    BNE      @far
    LDA      WV_TLO
    CMP      #$30                   ; 304 - 256
    BCS      @far
@near:
    LDA      #$00
    .byte    $2C                    ; BIT abs: skips the LDA #$01
@far:
    LDA      #$01
    CMP      WV_PASS
    BNE      @next
    TXA
    PHA
    LDA      SORT_LIST,X
    STA      WV_SLOT
    LDY      WV_PASS
    BNE      :+
    JSR      b5_821E                ; near: the console's page
    JMP      @drawn
:   JSR      b6_821E                ; a margin's: the second page
@drawn:
    PLA
    TAX
@next:
    INX
    INX
    DEC      WV_LEFT
    BNE      @loop
    INC      WV_PASS
    LDA      WV_PASS
    CMP      #$02
    BCC      @pass
    LDA      #$00
    STA      SORT_COUNT
    RTS

; The sprite build (bank 5 $8000, in place of JMP $8040): the game's while there is no objects'
; margin; with one, the copy below, the game's code of bank 5 $8040-$80B7 and $821E-$84E5 as it
; is but for the sprites past the screen's edge ($8342, $849A), drawn in the margins, the
; record's slot kept for the tint, and the margins' records drawn on the second sprite page
; (b6_, the same draw code on SPR2 with its own index WV_IDX2): its sprites of the last build
; cleared first, those it no longer uses hidden after, the page shown (WIDE_LAYOUT bit 2). Bank 5 is mapped while it runs ($FA50); its tables are read
; there.
wide_build_gate:
    LDA      WV_MO
    BNE      :+
    JMP      $8040
:   LDA      #SPRITE_PAGE           ; the page built: its high bytes start from 0
    STA      WIDE_PAGE
    LDA      NMI_MODE               ; not the match's NMI (the World Cup's screens):
    CMP      #$C0
    BEQ      :+
    LDA      #$00                   ; no margins until the next match, no second page
    STA      WV_MO
    STA      WV_P2ON
    LDA      #$20
    STA      WIDE_LAYOUT
    JMP      $8040
:   LDX      #$04                   ; the second page: the high bytes and flags of the last
    LDA      #$00                   ; build's sprites cleared (those past them are clear)
@clear:
    CPX      WV_END2
    BEQ      @cleared
    STA      SPR2HI,X
    STA      SPR2HI + 1,X
    INX
    INX
    INX
    INX
    BNE      @clear
@cleared:
    LDA      #$04                   ; filled from its sprite 1, as the game's page ($0617 = 4)
    STA      WV_IDX2
    JSR      b5_8040
    LDX      WV_IDX2                ; the last build's sprites past this one's hidden
    BEQ      @full
    LDA      WV_END2
    BEQ      @hide
    CPX      WV_END2
    BCS      @done
@hide:
    LDA      #$F8
@hiding:
    STA      SPR2,X
    INX
    INX
    INX
    INX
    BEQ      @done
    CPX      WV_END2
    BNE      @hiding
@done:
    LDX      WV_IDX2
@full:
    STX      WV_END2
    LDA      #$04                   ; shown from the next NMI on
    STA      WV_P2ON
    LDA      #$24 | ZONE_TIMELESS
    STA      WIDE_LAYOUT
    RTS

; The copy of the game's sprite build (bank 5, the addresses of its labels), made from the build's
; ROM by tools/copy_build.py; changed only where marked (hack).
.ifdef JAPAN
.include "build5_japan.inc"
.else
.include "build5_usa.inc"
.endif

; A player knocked across the screen (bank 1 $9AC3, the game's kinds 8 and 11 of $9A8E): the game
; puts him back at the screen's other edge when he passes one ($9AC3 right, $9AD9 left). With
; sam_attacks_4_3 the screen's edges, as the game's; without, the wide view's (OM past them).
wide_wrap:
    LDA      WIDE_OPTIONS
    AND      #OPT_ATTACKS_4_3
    BNE      :+
    LDA      WV_MO
    .byte    $2C                    ; BIT abs: skips the LDA #$00
:   LDA      #$00
    STA      WV_TLO                 ; W
    LDA      $45                    ; d = x - camera
    SEC
    SBC      CAMERA_X
    STA      WV_LO
    LDA      $46
    SBC      CAMERA_X_HIGH
    STA      WV_HI
    BMI      @left
    CMP      #$01                   ; d >= 256 + W: to the left edge, camera - W
    BCC      @done
    BNE      @to_left
    LDA      WV_LO
    CMP      WV_TLO
    BCC      @done
@to_left:
    LDA      CAMERA_X
    SEC
    SBC      WV_TLO
    STA      $45
    LDA      CAMERA_X_HIGH
    SBC      #$00
    STA      $46
    JMP      WRAP_DONE
@left:
    CMP      #$FF                   ; d < -W: to the right edge, camera + 256 + W
    BNE      @to_right
    LDA      #$00
    SEC
    SBC      WV_TLO                 ; -W low byte (W = 0: 0, d < 0 always past)
    BEQ      @to_right
    CMP      WV_LO
    BEQ      @done
    BCC      @done
@to_right:
    LDA      CAMERA_X
    CLC
    ADC      WV_TLO
    STA      $45
    LDA      CAMERA_X_HIGH
    ADC      #$01
    STA      $46
@done:
    JMP      WRAP_DONE

; No slowdown (the component no_slowdown): the match NMI's first call ($EFDE, in place of
; JSR $FE34): nearly a frame more of CPU time (overclock 255), then the game's call.
wide_clock:
    LDA      #$FF
    STA      WIDE_OVERCLOCK
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    JMP      NMI_TASK

; Smooth scrolling (the component smooth_scroll): the playfield's scroll the sprite 0 split
; applies ($DB42: $FD, the nametable $EC bit 0; loaded from the camera $C4:$C3 at the frame's
; start, $DB60), in a match ($C5 bit 7), nothing known else. Reported where the frame's start
; loads it ($F12E, in place of JSR $DB60: the NMI applies it itself when the game runs late,
; $F018) and before every phase's wait for sprite 0 ($F13A, in place of JSR $FB10), so on every
; frame the game reaches that wait.
wide_smooth_load:
    JSR      SCROLL_LOAD
    JMP      smooth_report
wide_smooth:
    JSR      smooth_report
    JMP      PHASE_CALL
smooth_report:
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    LDA      STATE
    BPL      @none
    LDA      $FD
    STA      REPORT + 1
    LDA      $EC
    AND      #$01
    STA      REPORT + 2
    LDA      #$01                   ; x
    .byte    $2C                    ; BIT abs: skips the LDA #$00
@none:
    LDA      #$00
    STA      REPORT
    RTS

; Invincible (the component invincible): the hit's damage (bank 3 $966D, in place of
; LDA $19 / SEC / SBC $4D / BCS / LDA #$00; the STA $19 follows): the life of a player of the
; player's team (bit 7 of its $7A/$7B) kept.
wide_hp:
    LDA      SLOT
    CMP      #$06
    BCS      :+
    BIT      TEAMS
    BMI      @keep
    BPL      @hit
:   BIT      TEAMS + 1
    BMI      @keep
@hit:
    LDA      $19
    SEC
    SBC      $4D
    BCS      :+
    LDA      #$00
:   RTS
@keep:
    LDA      $19
    RTS

; Match select (the component level_select): the main loop's test of Start ($F131, in place of
; JSR $F63A). In a World Cup match, paused, Select empties the other team (its players left,
; $80/$81): the game ends the match won its own way ($C17D), and the pause is left as Start does.
wide_select:
    LDA      PAUSE
    AND      #$40
    BEQ      @go
    LDA      PAD_NEW
    AND      #$20
    BEQ      @go
    LDA      MODE
    AND      #$60
    BNE      @go
    LDA      STATE
    BPL      @go
    LDA      MATCH_END
    AND      #$04
    BNE      @go
    BIT      TEAMS + 1
    BPL      :+
    LDA      #$00
    STA      LEFT
    BEQ      @unpause
:   BIT      TEAMS
    BPL      @go
    LDA      #$00
    STA      LEFT + 1
@unpause:
    LDA      PAUSE
    EOR      #$40
    STA      PAUSE
    LDA      #$FF
    JSR      SOUND
@go:
    JMP      PAUSE_TEST

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the Super Dodge Ball widescreen hack packs: USA, and the Japanese original.

Usage: python -I tools/build.py <rom.nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC1 (128 KiB of PRG in 16 KiB banks, the
last fixed at $C000), 128 KiB of CHR-ROM. Each hook carries the game's bytes it replaces, checked
by Zaxnes before it applies them, with checks of the game's code the hack relies on. src/wide.s
is assembled (ca65 + ld65, run through WSL when not on the PATH) for $2000: the zone fantome,
which Zaxnes shows to instruction fetches from power-on, the extension unlocked, its registers
and RAM at $3000-$3FFF. Nothing goes in the game's free space and the ROM keeps its size. The
margins are the decoder's (Zaxnes, wide_decode/superdodgeball.rs).

The Japanese build (Nekketsu Koukou Dodgeball-bu) has the same code: its fixed bank's routines
from $E32D on are $6D further, its pause's test $18 further, its damage (bank 3) $1A nearer, one
operand and the tables of bank 5's sprite build differ (the copy is made from its own ROM,
src/build5_japan.inc). The Virtual Console builds differ in their flashes only ($F81C-$F84A in
the USA's, $F834 on in the Japanese one): the same packs take them by their signatures.
"""

NAME = 'Super Dodge Ball (USA) widescreen'
SOURCE_CRC = 0x689971F9         # Super Dodge Ball (USA), data without the header
JAPAN_NAME = 'Nekketsu Koukou Dodgeball-bu (Japan) widescreen'
# The places of the Japanese build that are not the USA's (USA place: Japanese place).
JAPAN_PLACES = {
    0xE463: 0xE4D0, 0xE32D: 0xE39A, 0xE3F7: 0xE464, 0xE45B: 0xE4C8, 0xE46D: 0xE4DA,
    0xE3A2: 0xE40F, 0xF63A: 0xF652, (3, 0x966D): (3, 0x9653), (3, 0x9676): (3, 0x965C),
}
# The game's bytes that differ at a place (an operand moved).
JAPAN_BYTES = {0xF131: '20 52 f6'}
BUILDS = {
    0x689971F9: (NAME, 'ntsc', (), {}, {}),
    0x62C67984: (JAPAN_NAME, 'ntsc', ('JAPAN',), JAPAN_PLACES, JAPAN_BYTES),
}
DEFINES = ()
PLACES = {}
BYTES = {}
REGION = 'ntsc'
MAPPERS = (1,)
PRG_BANKS = 8                   # of 16 KiB

# The widescreen's patches: (place, the game's bytes, the new bytes); a place is a CPU address of
# the fixed bank. The reset vector: the reset goes through the hack's code first (the margin
# asked for once; the reset's wait ends on the game's own cycle). The match NMI's path of a phase
# done, after its PPU work (the frame's settings: the objects' margin, the page's high bytes
# cleared when it goes to 0, the overclock), whose time the game's wait for sprite 0 absorbs.
HOOKS = [
    (0xFFFC, 'e8 ff', lambda s: bytes([s['wide_boot'] & 0xFF, s['wide_boot'] >> 8])),
    (0xF00D, 'a9 00 8d 06 01', lambda s: jsr(s['wide_nmi'])),
]
# The players in the margins, a component of their own (applied only with the option
# margin_enemies on, as Blades of Steel's: with it off no hook of the pack costs a cycle in the
# game's logic, and a movie made without the pack replays the same): the off-screen test's
# frozen path, the sprite build's entry (its copy with the margins), the wrap of a player knocked
# across the screen (sam_attacks_4_3 reads its bit there).
ENEMIES = ('margin_enemies', 'Players in the margins', 'Joueurs dans les marges', [
    (0xE463, '38 a0 1f b1 4d 09 40 91 4d 60', lambda s: jmp(s['wide_cull'])),
    ((5, 0x8000), '4c 40 80', lambda s: jmp(s['wide_build_gate'])),
    ((1, 0x9AC3), 'a5 45 38', lambda s: jmp(s['wide_wrap'])),
])
# The game's code the hack relies on: (place, length): the reset, the calls the aids go on to,
# the object loop's next slot, the draw record, the places the sprite hooks branch to.
CHECKS = [(0xFFE8, 0x09), (0xFF61, 0x1A), (0xFE34, 0x03), (0xFB10, 0x03), (0xDB42, 0x0B), (0xF012, 0x06),
          (0xF134, 0x03), (0xC15F, 0x03), (0xE32D, 0x08), (0xE3F7, 0x08), (0xE45B, 0x08),
          (0xE46D, 0x02), (0xE3A2, 0x18), (0xF63A, 0x03), (0xFA15, 0x03), (0xC05D, 0x0E),
          ((5, 0x8040), 0x78), ((5, 0x80B8), 0x1A), ((5, 0x821E), 0xF0), ((5, 0x830E), 0xF0),
          ((5, 0x83FE), 0xE8), ((5, 0x84E6), 0x5C), ((1, 0x9AA6), 0x03), ((1, 0x9A8E), 0x18),
          ((3, 0x9676), 0x02)]
# The aids: (component, label, label_fr, hooks).
AIDS = [
    ENEMIES,
    # No slowdown: the match NMI's first call (JSR $FE34): the overclock first.
    ('no_slowdown', 'No slowdown', 'Sans ralentissements', [
        (0xEFDE, '20 34 fe', lambda s: jsr(s['wide_clock'])),
    ]),
    # Smooth scrolling: the frame's load of the scroll (JSR $DB60), every phase's call before its
    # wait for sprite 0 (JSR $FB10).
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'D\u00e9filement liss\u00e9 (RAM du jeu)', [
        (0xF12E, '20 60 db', lambda s: jsr(s['wide_smooth_load'])),
        (0xF13A, '20 10 fb', lambda s: jsr(s['wide_smooth'])),
    ]),
    # Invincible: the hit's damage (bank 3), the life of the player's team kept.
    ('invincible', 'Invincible (your team loses no life)',
     'Invincible (votre \u00e9quipe ne perd pas de vie)', [
        ((3, 0x966D), 'a5 19 38 e5 4d b0 02 a9 00', lambda s: jsr(s['wide_hp'])),
    ]),
    # Match select: the main loop's test of Start (JSR $F63A).
    ('level_select', 'Match select (pause, then Select: the match won)',
     'Choix du match (pause, puis Select : match gagn\u00e9)', [
        (0xF131, '20 3a f6', lambda s: jsr(s['wide_select'])),
    ]),
    # No flicker: nothing blinks. The game's build (bank 5 $80A1, JSR $8125) takes no back player
    # out of the sort list (with the margins the copy's wide_flicker reads the option's bit, 11,
    # instead); the "1" over the player's controlled player is drawn on every frame, not only on
    # those with $069E bit 1 clear ($C126, BNE $C12E); the CPU team's active player is never
    # hidden on odd frames ($C12E, LDA $90 / CMP $8D: on to $C14B, past his hidden flag $C145).
    ('no_flicker', 'No flicker', 'Sans clignotement', [
        ((5, 0x80A1), '20 25 81', 'ea ea ea'),
        (0xC126, 'd0 06', 'ea ea'),
        (0xC12E, 'a5 90 c5 8d', lambda s: jmp(0xC14B)),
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
    subprocess.run(tool('ca65') + ['-g', '-I', wsl_path(os.path.join(ROOT, 'src'))]
                   + [a for d in defines for a in ('-D', d)]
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
    code, sym = assemble(list(DEFINES) + extra)
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF
    result = hackpack.Pack(NAME, code[:used], region=REGION, mappers=MAPPERS)

    def hook(group, address, original, new):
        original = bytes.fromhex(BYTES.get(address, original))
        address = PLACES.get(address, address)
        new = new_bytes(new, sym)
        new = new + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), hex(address)
        at = offset_of(address)
        assert data[at:at + len(original)] == original, f'{address}: not the expected bytes'
        group.hook(*pack_place(address), original, new)

    core = result.component('widescreen').group('core', label='Base', label_fr='Base')
    for address, length in CHECKS:
        core.check(*pack_place(PLACES.get(address, address)), length)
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
    global NAME, REGION, DEFINES, PLACES, BYTES
    crc = zlib.crc32(data)
    assert crc in BUILDS, 'not a known build of Super Dodge Ball'
    NAME, REGION, DEFINES, PLACES, BYTES = BUILDS[crc]
    if len(sys.argv) > 3 and sys.argv[2] == '--pack':
        pack(data, sys.argv[3])
        return
    sys.exit('usage: build.py <rom> --pack <out.zxpk>')


if __name__ == '__main__':
    main()
```

### C. `tools/copy_build.py`

```python
"""Writes the hack's copy of the game's sprite build (bank 5 $8040-$80B7 and $821E-$84E5) from a
ROM, for src/wide.s to include.

Usage: python -I tools/copy_build.py <rom.nes> <out.inc>

The copy is the game's code as it is in that ROM (each target inside the copied ranges given a
label b5_<address>; absolute operands kept absolute, a: for a zero-page address the game reads
absolute), changed only in four places, marked (hack):
- the game's flicker ($80A1, JSR $8125) is wide_flicker: the game's own choice, made on the
  records the original has (the margins' players left out of it);
- the draw loop ($80A6-$80B6) is the hack's wide_draw: the records near the screen first, the
  margins' into the sprites left, each record's slot kept (WV_SLOT) for the tint;
- a single sprite the game hides past the screen's edge ($8342) goes to wide_margin, drawn in a
  margin;
- an object's sprite the game hides ($849A) goes to wide_margin_tint, drawn in a margin, an
  asleep player's grey.

It also writes a second copy of the draw routines ($821E-$84E5, labels b6_<address>) for the
extension's second sprite page, where the margins' records are drawn: the same code, its page
$0200 being the page at SPR2 ($5300, OAM format, their high bytes at SPR2HI + 4n), its index $0617
being WV_IDX2, and its two hides going to wide_margin2 and wide_margin_tint2.
"""

import sys

M = {}
T = """
00 BRK imp|01 ORA izx|05 ORA zp|06 ASL zp|08 PHP imp|09 ORA imm|0A ASL acc|0D ORA abs|0E ASL abs
10 BPL rel|11 ORA izy|15 ORA zpx|16 ASL zpx|18 CLC imp|19 ORA aby|1D ORA abx|1E ASL abx
20 JSR abs|21 AND izx|24 BIT zp|25 AND zp|26 ROL zp|28 PLP imp|29 AND imm|2A ROL acc|2C BIT abs|2D AND abs|2E ROL abs
30 BMI rel|31 AND izy|35 AND zpx|36 ROL zpx|38 SEC imp|39 AND aby|3D AND abx|3E ROL abx
40 RTI imp|41 EOR izx|45 EOR zp|46 LSR zp|48 PHA imp|49 EOR imm|4A LSR acc|4C JMP abs|4D EOR abs|4E LSR abs
50 BVC rel|51 EOR izy|55 EOR zpx|56 LSR zpx|58 CLI imp|59 EOR aby|5D EOR abx|5E LSR abx
60 RTS imp|61 ADC izx|65 ADC zp|66 ROR zp|68 PLA imp|69 ADC imm|6A ROR acc|6C JMP ind|6D ADC abs|6E ROR abs
70 BVS rel|71 ADC izy|75 ADC zpx|76 ROR zpx|78 SEI imp|79 ADC aby|7D ADC abx|7E ROR abx
81 STA izx|84 STY zp|85 STA zp|86 STX zp|88 DEY imp|8A TXA imp|8C STY abs|8D STA abs|8E STX abs
90 BCC rel|91 STA izy|94 STY zpx|95 STA zpx|96 STX zpy|98 TYA imp|99 STA aby|9A TXS imp|9D STA abx
A0 LDY imm|A1 LDA izx|A2 LDX imm|A4 LDY zp|A5 LDA zp|A6 LDX zp|A8 TAY imp|A9 LDA imm|AA TAX imp|AC LDY abs|AD LDA abs|AE LDX abs
B0 BCS rel|B1 LDA izy|B4 LDY zpx|B5 LDA zpx|B6 LDX zpy|B8 CLV imp|B9 LDA aby|BA TSX imp|BC LDY abx|BD LDA abx|BE LDX aby
C0 CPY imm|C1 CMP izx|C4 CPY zp|C5 CMP zp|C6 DEC zp|C8 INY imp|C9 CMP imm|CA DEX imp|CC CPY abs|CD CMP abs|CE DEC abs
D0 BNE rel|D1 CMP izy|D5 CMP zpx|D6 DEC zpx|D8 CLD imp|D9 CMP aby|DD CMP abx|DE DEC abx
E0 CPX imm|E1 SBC izx|E4 CPX zp|E5 SBC zp|E6 INC zp|E8 INX imp|E9 SBC imm|EA NOP imp|EC CPX abs|ED SBC abs|EE INC abs
F0 BEQ rel|F1 SBC izy|F5 SBC zpx|F6 INC zpx|F8 SED imp|F9 SBC aby|FD SBC abx|FE INC abx
"""
for part in T.replace('\n', '|').split('|'):
    part = part.strip()
    if part:
        c, n, m = part.split()
        M[int(c, 16)] = (n, m)
L = {'imp': 1, 'acc': 1, 'imm': 2, 'zp': 2, 'zpx': 2, 'zpy': 2, 'izx': 2, 'izy': 2, 'rel': 2,
     'abs': 3, 'abx': 3, 'aby': 3, 'ind': 3}
BANK = 5
BASE = 0x8000
RANGES = [(0x8040, 0x80B8), (0x821E, 0x84E6)]
EXTRA_LABELS = {0x8319}         # the single sprite's store, which the hack jumps to


def main():
    rom = open(sys.argv[1], 'rb').read()
    header = 16 if rom[:4] == b'NES\x1a' else 0
    data = rom[header + BANK * 0x4000:header + (BANK + 1) * 0x4000]
    lines = emit(data, RANGES, 'b5_', False)
    lines += ['', "; The second page's copy of the draw routines (the margins' records).", '']
    lines += emit(data, [RANGES[1]], 'b6_', True)
    out = ['; Generated by tools/copy_build.py from the ROM: the game\'s sprite build, bank 5.', '']
    open(sys.argv[2], 'w', encoding='utf-8', newline='\n').write('\n'.join(out + lines) + '\n')


def emit(data, ranges, prefix, page2):
    """The copy of `ranges` with labels `prefix`<address>; `page2`: on the second page."""

    def inside(a):
        return any(s <= a < e for s, e in ranges)

    def decode(pc):
        name, mode = M[data[pc - BASE]]
        ln = L[mode]
        raw = data[pc - BASE:pc - BASE + ln]
        v = raw[1] if ln == 2 else (raw[1] | raw[2] << 8 if ln == 3 else 0)
        if mode == 'rel':
            v = (pc + 2 + (v - 256 if v > 127 else v)) & 0xFFFF
        return name, mode, ln, v

    targets = set(EXTRA_LABELS)
    for s, e in ranges:
        pc = s
        while pc < e:
            name, mode, ln, v = decode(pc)
            if (mode == 'rel' or (name in ('JMP', 'JSR') and mode == 'abs')) and inside(v):
                targets.add(v)
            pc += ln
    lines = []
    margin, tint = ('wide_margin2', 'wide_margin_tint2') if page2 else ('wide_margin', 'wide_margin_tint')
    for s, e in ranges:
        pc = s
        while pc < e:
            name, mode, ln, v = decode(pc)
            lab = prefix + '%04X:' % pc if (pc in targets or pc == s) else ''

            def ref(a):
                return prefix + '%04X' % a if inside(a) else '$%04X' % a
            if pc == 0x80A1:            # JSR $8125: the game's flicker
                lines.append('b5_80A1:  JSR      wide_flicker     ; (hack) on the original\'s records')
                pc += 3
                continue
            if pc == 0x80A6:            # the draw loop, up to its RTS at $80B7
                lines.append('b5_80A6:  JMP      wide_draw        ; (hack) the records, near ones first')
                pc = 0x80B7
                continue
            if pc == 0x8342:            # LDA #$F8 / STA $0200,X (then the RTS at $8347)
                lines.append('%s8342:  JSR      %-16s ; (hack) in a margin: drawn' % (prefix, margin))
                lines.append('          BCS      %s8347' % prefix)
                lines.append('          JMP      %s8319' % prefix)
                pc += 5
                continue
            if pc == 0x849A:            # LDA #$F8 / STA $0200,X / BNE $84C1
                lines.append('%s849A:  JSR      %-16s ; (hack) in a margin: drawn, '
                             'an asleep player grey' % (prefix, tint))
                lines.append('          BCC      %s84A1' % prefix)
                lines.append('          JMP      %s84C1' % prefix)
                pc += 7
                continue
            opnd = {
                'imp': '', 'acc': 'A', 'imm': '#$%02X' % v, 'zp': '$%02X' % v,
                'zpx': '$%02X,X' % v, 'zpy': '$%02X,Y' % v, 'izx': '($%02X,X)' % v,
                'izy': '($%02X),Y' % v, 'rel': ref(v), 'ind': '($%04X)' % v,
            }.get(mode)
            if opnd is None:
                r = ref(v) if name in ('JMP', 'JSR') else ('a:$%04X' % v if v < 0x100 else '$%04X' % v)
                if page2 and v == 0x0617:
                    r = 'WV_IDX2'           # (hack) the second page's index
                elif page2 and 0x0200 <= v <= 0x0203 and mode == 'abx':
                    r = 'SPR2 + %d' % (v - 0x0200)  # (hack) the second page
                opnd = r + {'abs': '', 'abx': ',X', 'aby': ',Y'}[mode]
            lines.append(('%-10s%-9s%s' % (lab, name, opnd)).rstrip())
            pc += ln
    return lines


if __name__ == '__main__':
    main()
```
