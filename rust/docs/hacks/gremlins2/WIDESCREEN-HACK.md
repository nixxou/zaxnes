# Gremlins 2: The New Batch (USA, Europe, Japan, betas): the widescreen hack

This document describes completely the modification of *Gremlins 2: The New Batch* that Zaxnes
ships as a built-in hack pack. The appendices hold the new code and the build script, which
writes every hook after checking the bytes it replaces.

Studied from the local disassembly in `gremlins2wide/disasm/zaxnes-local` (`SOURCE.txt`: rebuilt
byte for byte). Its recursive disassembler leaves much of the code as data: the parts used here
(the main loop, the object loop, the stage list, the shots, the rows' and columns' drawer) were
read from the ROM's bytes with a plain 6502 listing, at the addresses this document gives. Its
`HANDOFF.md` is wrong in places, corrected here: the pad's bits are the console's order (A `$80`,
B `$40`, Select `$20`, Start `$10`, Up `$08`, Down `$04`, Left `$02`, Right `$01`), Gizmo is not
an object slot (the camera is his place), the main loop is in the fixed bank.

**Builds**: USA, Europe, the Europe beta, the Japanese original (*Gremlin 2: Shinshu Tanjou*,
Sunsoft FME-7) and the USA beta are done (section 4).

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Gremlins 2: The New Batch (USA)*, MMC3, 128 KiB PRG, 256 KiB CHR-ROM |
| Source data (iNES header excluded) | CRC-32 `0ED96F42` (Europe `2B20B022`, Europe beta `8BDD3D93`, Japan `0897021B`, USA beta `DCEC4A59`) |
| Packs | `gremlins2-widescreen.zxpk` (NTSC), `gremlins2-europe-widescreen.zxpk` (PAL, also the Europe beta's), `gremlins2-japan-widescreen.zxpk` (FME-7), `gremlins2-beta-widescreen.zxpk` (the USA beta) |
| Changes | new code in the zone fantome (`$2000`; the extension's registers and RAM at `$3000`-`$3FFF`), hooks in the fixed banks and in banks 0 and 10; nothing in the game's free space |

## 2. The game

- MMC3 in PRG mode 0, the last two 8 KiB banks fixed; `$E6`/`$E7` keep MMC3 registers 6 and 7
  (the bank at `$8000` and at `$A000`, the bank's number modulo 16). The nametables are mirrored
  horizontally (`$CE` = 1): 32 columns across, the two nametables one above the other.
- The reset (`$E3C6`) goes to `$C7B1`; the main loop runs `$C811`-`$C83F`, once a frame: `$C879`
  (the game's states `$CD`), `$C842` (the pause), `$C938`, `$C920` (`$EF` = 0, the sprite page's
  next place), `$C657` (bank 10 `$8000`: the camera, the object loop `$E0AF` through `$C702`),
  `$C6EF` (bank 0 `$9915`: the stage list), `$C67D` (bank 10 `$9D6C`: Gizmo's shots against the
  enemies), `$C6DC` (bank 2 `$9A1E`: the rows and columns drawn), `$C108` (the page's rest
  hidden), then the wait `$C2FB`: `$C303`-`$C308`, `JSR $C1C7 / LDA $F0 / BMI` (the random number
  `$9E`/`$9F` stirred while waiting). The NMI (`$E2DD`) does the sprites' DMA from `$0200`, the
  VRAM queue, the scroll (`$FD`, `$FC`) and the sound only when the frame is finished (`$F0` bit 7).
- **Gizmo** is the camera: `$C0:$C1:$C2` across (screen, pixel, fraction), `$C3:$C4:$C5` down
  (screens of 240 pixels); the pad moves it (bank 10 `$80CA`). The render camera that the screen
  follows is `$C6:$C7:$C8` and `$C9:$CA:$CB`; the NMI writes `$FD` and `$FC`. His hearts are `$AD`,
  his lives `$057C`, his state `$A8` (bit 7 hit, bit 5 dying), his place on the screen `$F3`,`$F4`.
  The pad: new presses `$F5`, held `$F7`.
- **The map.** A screen is at `($ED)` + `screen_x x 16 + screen_y`; a screen's 8 x 8 blocks of
  32 x 32 pixels at `$A000 + row x 256 + (screen & $1F) x 8 + column` (+ `$800` from screen `$20`),
  in the stage's bank at `$A000`; a block's 16 x 16 quarters at `($B0)` (top left), `($B4)` (top
  right), `($B2)` (bottom left), `($B6)` (bottom right); a quarter's tiles at `($B8)`, `($BC)`,
  `($BA)`, `($BE)`; a block's attribute byte at `($EB)`. The collision read is `$C000`, the drawer
  bank 2 `$9A1E` (its screen helper `$9C9F`).
- **The objects.** 16 slots, those of the stage list 0 to 9 (`$9AC8`), the shots and children 8
  to 15 (`$E217`). An object's x is in the world on 16 bits (`$0300` high, `$0310` low), its y in
  screens of 240 (`$0320`, `$0330`). `$0370` is its list entry (`$FF` free, `$FE` a child),
  `$0380` its handler class (bank at `$E163`), `$0589`/`$058A` the slots in use. The object loop
  (`$E0AF`) calls each handler through `$C0F2` (`$E0F6`); a handler ends with `JMP $E0D9`. Each
  handler calls `$DC21`: the place on the screen (`$0450`, `$0460`, `$12`-`$15`), the object freed
  (`$DED0`) past a screen off any side, `$015A` bit 7 off the screen; it returns 0 when the
  object is to be drawn (x from -128 to 255, the same screen down), and the handler then draws it
  with the metasprite routine `$C1D4`, whose `$C24F`-`$C259` leave out a sprite past the edge (a
  9-bit test with `$15`).
- **The collisions.** Gizmo is touched (`$DCFB`) only by objects on the screen (`$14`/`$15`
  clear); his shots (`$0590`/`$059A` in the world, `$05B8`/`$05C2` on the screen, `$05CC` their
  state, removed as soon as they leave the screen at `$9CA5`) are tested at `$9D6C` against the
  enemies of `$015A` bit 7 clear, in 8-bit screen coordinates (`$9DC4`, `$9DD7`).
- **The stage list** (bank 0 `$9915`): its pointers for the stage `$F2` at `$9B5E` (`$9AA7` puts
  them in `$20`-`$2B`, its size in `$19`); its entries sorted across, each with a key across and
  down in 16-pixel units of 32-pixel columns. The camera's window is `[$11, $10]` across and
  `[$13, $12]` down (`$10` = `$11` + one screen); `$96`/`$97` are its first and last entries
  across, `$98`/`$99` down (set at a stage's start from tables, `$CE5E`). When the scroll crosses a
  32-pixel line (`$D4`), the entries of the column coming in at the left or right edge, or of the
  row at the top or bottom, are made by `$9AC8`: a free slot of 0 to 9, not if a slot already
  holds the entry nor if it is done (`$0100` + entry, set when it is killed).
- **A latent bug of the game.** The object loop switches each handler's bank in (`$C726`) but
  leaves `$E6` at the loop's own (bank 10), and the NMI puts `$E6` back at `$8000` after its sound
  (`$E3B2`): an NMI that lands in a handler of another bank (a frame running late) returns into the
  wrong bank and the game crashes. In play the original's late frames land in bank 10's work; a
  probe scene of 16 objects with Gizmo kept alive crashed the original at its frame 3166.
- **The stage's end.** A boss's end sets `$CD` = `$82` (bank 12 `$81AA`, `$99CB`): the fade and the
  next stage (`$CA3E`).

## 3. The hack

| Option | Bit | Default | Label |
|---|---|---|---|
| `margin_enemies` | 0 | on | Enemies in the margins |
| `margin_freeze` | 5 | off | Enemies asleep in the margins |
| `margin_freeze_tint` | 6 | off | Asleep enemies in grey |
| `gizmo_attacks_4_3` | 7 | off | Gizmo's shots limited to 4:3 |
| `margin_reserve` | 9 | on | Extra room for the margins' enemies |
| `margin_freeze_slotless` | 10 | off | Asleep enemies take no slot (pictures until they wake) |
| `no_slowdown` | 2 | on | No slowdown |
| `smooth_scroll` | 3 | off | Smooth scrolling (from game RAM) |
| `invincible` | 1 | off | Invincible (hits and falls cost no heart) |
| `level_select` | 4 | off | Level select (Select in play: next stage) |

- **The margins** are Zaxnes' margin decoder for this game
  (`rust/crates/zax-nes/src/wide_decode/gremlins2.rs`): each margin column read from the map as
  the game reads it (screens, blocks, quarters, tiles, attributes, in the bank `$E7`). A row is
  kept only when 28 of its 32 visible columns are the stage's: the title, the menus, the map
  between stages and the cut scenes keep empty margins. The decoder fills any margin the host
  offers. The game keeps no map in RAM (its collisions read the same ROM tables, `$C000`), so the
  decoder has no RAM state to follow; tiles an object writes to the nametables itself (through the
  VRAM queue, `$C0A1` from banks 7 and 11) are the object's, not the map's, and show in the margins
  as the map has them.
- **The margin** is asked for once, at the reset: the reset vector (`$FFFC`) points to
  `wide_boot`, which does the game's `SEI` and `CLD`, makes the zone timeless (`$5007` bit 6), asks
  for 248 and goes on to `$E3C8`, 14 cycles later (two of the waits' polls of `$2002`, the rest
  held). The NMI and IRQ vectors are the game's (Zaxnes counts an interrupt's entry taken in the
  zone as game time). Nothing else is in the core: every per-frame hook is
  in its option's component, so with every option off the game runs its own code only.
- **The enemies in the margins** (`margin_enemies`, a component). The objects' margin OM is the
  host's margin, at most 160 (a margin spawn at OM + 32 stays within the screen past each side
  that `$DC21` keeps). With OM:
  - the frame's settings (`wide_nmi`, the NMI's `LDA $F0 / BPL` at `$E2E4`, every NMI): the
    margin asked for, OM of the frame, no overclock (no_slowdown off);
  - the stage list's margins (`wide_spawn`, bank 0 `$9953`, the window's keys made): the game's
    window and its own spawns are left as they are. When the wide window (the game's plus OM each
    side, in 32-pixel columns) moved since the last scan (a crossing, a stage's start, a death's
    restart, OM changed), or an entry waits for a slot, the entries just before the game's first
    and just after its last (the list is sorted across) whose column is in a margin and whose row
    is on the screen are made by the game's spawn `$9AC8` (its free slot, its tests of an entry
    made or done). So every column passed is swept, a new start is a new scan, and an entry refused
    for slots is tried again each frame;
  - the drawing: `$DC21`'s end (`wide_vis`) works out the object's x on 16 bits; an object in a
    margin (within OM + 32) is drawn (A = 0) and gets an anchor; one on the screen gets one only
    within 64 pixels of an edge, where its sprites may cross it. The metasprite routine's x test
    (`wide_sx`, `$C24F`) places an anchored object's sprites on 16 bits: on the screen the game's
    x, in a margin kept aside, past it left out (the game's own test for every other sprite:
    Gizmo, his shots, the hearts). A sprite on the screen of an object drawn in a held span (a margin
    draw's, an enemy made ahead) goes to the margins' sprites too, high byte 0: the span's end puts
    the zero page back, the page's place `$EF` with it, so a sprite put in the page there would be
    overwritten by the next object or hidden by the fill (the owner's movie mv3, section 5). At the build's end (`wide_spr_end`, the main loop's call of
    `$C108`) the margins' sprites go in the page's places the screen's left, with their high bytes
    in `WIDE_SPRHI` (`$5007` bit 5, the page declared at `$500C` at the build's start,
    `wide_spr_start`), from a first one turned each frame so that a full page drops other ones each
    frame; the screen's sprites are never pushed out. The frame's wait (`wide_wait`, `$C2FB`)
    clears the high bytes when another loop (the title, a menu, the map) rebuilt the page;
  - `$015A`, `$14` and `$15` stay the game's: an object in a margin acts as the original's off
    the screen; neither Gizmo (`$DCFB`) nor his shots (with `gizmo_attacks_4_3` on) can touch it,
    so no 8-bit test reaches it. Its children (shots) are made at its own place, in the margin.
- **Asleep enemies** (`margin_freeze`, `margin_freeze_tint`). An entry made by the hack in a margin
  (the original makes it later at the screen's edge, or never when its row comes in off the
  screen) runs its handler until it has drawn itself once, its picture kept (`pic_keep`: its
  sprites' places from its own, tiles, attributes), then sleeps (`wide_ai`, the object loop's
  call `$E0F6`), put back first at the state the game's spawn made it in (its 32 columns and
  `$015A`, kept at its making: `sp_save`, `sp_load`): its handler is not run, it does not move, its
  picture is drawn (greyed with the tint, `$5101 + 4n` bit 0) where the original's spawn will
  make it, and `$DC21` still removes it past a screen off the side. It sleeps until the game's own
  spawn of its entry (`wide_lspawn`, below), where the game's fresh object takes its place,
  starting where the still copy stood: nothing jumps. (Only on the screen, an entry the game did
  not make in the band, does it wake, its handler then run held.) Only the list's entries the hack made sleep; the game's own spawns and
  the children never do. The game's own sleep off the screen: none (D27) — every handler runs
  wherever its object is, and its draw is the only part `$DC21`'s result skips.
- **Slotless sleepers** (`margin_freeze_slotless`). An asleep enemy gives its slot back: its entry,
  its place in the world and its picture go in a record (8), the slot freed as the game frees one
  (`$DED0`). Each frame (`rec_frame`, from `wide_spawn`, after the objects are drawn) a record is
  drawn from its picture; dropped when the game has made its entry, the entry is done, the stage
  changed or it is past a screen off the side. The hack never makes it again itself: the game's own
  spawn of its entry, at the original's moment and in game time, makes it (the record then
  dropped), as the original makes it.
- **The reserve** (`margin_reserve`). A margin's spawn leaves 2 of the ten slots free for the
  game's own spawns, and waits (tried again each frame) when it cannot; the game makes the entry at
  its own column at the latest. A test build with every margin spawn waiting (`RES_KEEP=10`) makes
  the original's entries at the original's frames.
- **Gizmo's attacks** (`gizmo_attacks_4_3`). On: his shots are removed at the screen's
  edge and hit the enemies on the screen only, as in the original. Off (default): a shot leaving the screen
  into a margin is removed by the game as in the original (bank 10 `$9CDC`, in game time: the
  game's shots, RAM and time stay the original's), and the hack keeps a copy of it, a ghost
  (`wide_shot` at `$9CA5`, `ghost_keep`: the shot's eleven fields, this frame's move across undone
  from the direction's speed table `$9659`/`$9672`). After the game's shots' turn (its `JSR $9573`
  in `$C66A`, hooked: `wide_shots`) the ghosts run the game's own shot code held (`$501F`), in
  the shots' arrays with the game's shots hidden (`$05CC` `$FF`), no shot fired, the parity bits of
  `$057A` set; the arrays, `$0579`-`$05FD` and the zero page put back after (but the sprite page's
  place `$EF` and its room `$51`). A ghost in a margin is drawn there (an anchor for its sprites);
  past OM, at its lifetime's end, on a hit, out of play, on another stage or weapon it goes. After
  the game's hit test (its `JSR $9D6C` in `$C67D`, hooked: `wide_hits`) the hack tests, in the
  zone's own time (no game code, no game time), the pairs the original does not have: every ghost
  against every enemy, and the game's shots against the awake enemies of the margins on the
  screen's height and those made ahead, with the game's test (`$9DC4`-`$9DE8`: the box tables
  `$C78D`/`$C7A5`, `$0390` bit 7) on 16 bits across; a hit does to the enemy what the game's does
  (`$9DF4`-`$9E26`: its sound, `$015A` bit 6, `$0360` less one, `$03D0`/`$03A0` and the second
  sound at its end) and marks the shot hit (`$05F4` bit 5: removed at its next turn). The game's
  own list (`wide_hitlist`, `$9D77`) is the original's: an enemy made ahead is not in it (its
  `BEQ` there, debt 8). The second weapon (`$96D5`, the beam at Gizmo's place, whose parts all go
  when one leaves the screen) keeps no ghost. Note: a shot
  lives about 28 frames and Gizmo is mostly in the screen's middle, so in play a shot reaches the
  edge only where the camera stops (a stage's side).
- **CPU time** (brief items 23 and 25). The zone is timeless: the machine (the PPU, the APU and,
  in Zaxnes, the board's clocks such as the FME-7's IRQ counter) stands still while its code runs.
  Since the ninth pass every hook site is a `JMP` (3) into the zone where the game's first
  instruction there takes at least 3 cycles (`LDA zp`, `BIT zp`, `SBC zp`, `ADC zp`, `STA zp`, an
  absolute load), or a `JSR` in place of the game's own `JSR` ($C81A, $C829, $C674, $C687, $C83C);
  the zone then charges the rest of the game's instructions **one by one**, with their read and
  write cycles (`$501E` reads, `$5024`/`$5023` for stores: `STA abs,X` 4 reads and a write,
  `STX zp` 2 and 1, the `JSR` of the loop's forward end 3 reads by the `JMP`, `$5024 $82` and 1),
  and jumps back to the game's next instruction, its branch then taken by the game. An interrupt
  or a DMC fetch then lands on the original's instruction and cycle (`exec_zone_tests.rs`, core
  lot 2). The sprite fill's start is charged before the margin sprites' places (`BIT`, `BPL`,
  `LDX`, `BEQ`, `LDA #`, then per place `STA abs,X`, four `INX` and the `BNE`), and the game's fill
  goes on from the next place (or its `RTS` on a full page). Three places where the game's
  instruction is a 2-cycle load have the hook one instruction later (brief items 25 and 31): the
  list's spawn on `$9ACC`'s `LDA $0589` after `$9AC8`'s `LDA #` / `STA $1C` (before any test of the
  live slots); the children's search on `$DEFB`'s `CMP $0370,Y`, each turn of the loop that
  `$DEF7`'s `LDY #` / `LDA #` start (the loop's own first byte, its `BPL`'s target, is the hook's
  first byte, which item 31 allows; the hook drops the enemy made ahead of the slot it reaches);
  the Japanese NMI's tail on `$E3C1`'s `JSR $E40A` after `$E3BF`'s `LDX #$18` (`$E3BF` is the
  target of the NMI's branch). `$DC21`'s end (`wide_vis`) reads `$14` and `$20` before it charges
  the `RTS`, as the original reads them before the instruction's end where an interrupt may come.
  What the hack's slots add to the game's own code is given back by a debt (`$5020`): an enemy made
  ahead met by the object loop (its `BNE` taken 3 for the original's `BNE` 2 and `BEQ` 3: 1), by
  the hit list (5). The turn of an enemy made ahead (its handler held to the loop's next slot) is
  charged 2 (the original's free slot: `BNE` 2, `BEQ` 3, `BIT`/`BPL` 6 or 5, for the `BNE` taken 3,
  the site's `JMP` 3 and the next slot's `BPL`). Every hook starts with `hold_in`: a state made without the pack leaves `$5007` bit 6
  off; the first hook sets it, and the 26 cycles that ran before are owed back at the next sprite
  build's start or wait (`owe_pay`: the NMI's hook has only 14 game cycles before its OAM DMA,
  which a debt does not run through; brief item 26). Every held call into the game's code (a handler of an enemy made
  ahead, the margins' scan with `LIST_TABLES` and `LIST_SPAWN`, the place `$DC21` of an asleep
  enemy) runs between `zp_save` and `zp_load`: the zero page the game's routines use as scratch
  (`$00`/`$01`, `$17`, `$19`, `$20`-`$2B`, `$2E`/`$2F`) and the random number (`$9E`/`$9F`,
  stirred by `$C1C7`) are put back as the original has them (ninth pass).
- **The game's other loops over the slots** (brief item 27). The children's free slot (`$DEF7`,
  its loop's compare `$DEFB`, from bank 12 `$89FD`, an enemy of class 0 split in two): the original
  sees the enemies made ahead as free, so when the slot the search reaches holds one, that enemy is
  dropped (the
  margins' scan makes it again) and the game's search, in game time, takes the original's slot
  (`wide_freeid`). The flash item's damage to every enemy (`$C98B`-`$C9C1`, item 3): an enemy
  made ahead is a free slot there, no damage, the original's cycles (`wide_flash`). A slot the hack takes
  for an enemy made ahead keeps the original's free slot's leftovers (its 32 columns and `$015A`,
  saved in the slot's shadow block before the hack's spawn) and gets them back on every way it is
  given back (dropped for the children or the game's spawn, made a record, removed by `$DED0`,
  handed over at the game's spawn, which then writes on the original's leftovers): a child's
  setup, which writes only some columns, inherits what the original's does. The game's spawn is
  told in advance whether it makes the entry (a free slot, not made already, not done), so those
  leftovers go back only where it writes. The hooks after the game's shots, its hit test and the
  sprite build's end keep the game's X and Y (the NMI saves them, `$9C`/`$9D`, in the wait).
  The game's routines the hack calls for objects the original does not have run held through
  `$501F` (an asleep enemy's `$DC21`, the margins' `$9AA7` and `$9AC8`, a record's `$DED0`), as do
  the handlers of enemies made ahead (wide_ai, ended at the loop's next slot `$E0D9`) until the
  game's own spawn of their entry. There (`wide_lspawn`, bank 0 `$9AC8`, hooked at its `$9ACC`, the game's calls only) the
  enemies made ahead are hidden from the spawn (their live bits taken away; the one of this entry
  its entry too, its 32 columns kept), so that its test of a full set of slots, its search of a
  free one and its test of an entry made already see the original's slots, and it runs as the
  original's in game time; at its end (its return taken over: `spawn_end`) the object the game made
  carries on the hack's (its columns in the new slot; an asleep one, and with margin_freeze on
  any one, keeps the fresh one: the original's object from its spawn on), an enemy
  made ahead whose slot the game took is dropped (the margins' scan makes it again), the others get
  their bits back. The judge's scene's -60 at frame 3088 was that: the hack's slots full of enemies
  made ahead, the game's spawn left at its full test (`$9AE0`) where the original's went on. An enemy the game made is drawn in a margin where the original finds it off the
  screen (`$DC21`'s `$20` not 0) and its handler takes the branch after `JSR $DC21` that skips the
  drawing: wide_vis reads that branch from the return address (`BNE` to its target, or `BEQ +3`
  over a `JMP`: the `JMP`'s target, the join), keeps the game's state (the zero page, the slot's
  32 columns (`$0300`-`$04F0`, both halves: an 8-bit index wraps past `$03FF`), the slots' list
  entries, `$015A,X`, the live slots `$0589`/`$058A`, 32 bytes of
  the stack above the join's pointer) and runs the drawing branch held (its animation, its
  sprite bank `$E2`+group, the draw; the touch test with Gizmo `$DCFB` left out, wide_touch) up
  to the loop's next slot. There the state is put back, the original's branch charged (`BNE`
  taken 3, 4 across a page; `BEQ` 2 and `JMP` 3) and the game goes on from the join in game
  time: the original's path, state and time. A caller with no such branch gets the game's
  result (not drawn in the margins). An enemy the original has is never asleep nor a record
  (wide_ai wakes it, its own handler run in game time); an asleep enemy or a record is one made
  ahead, which the original does not have: a free slot's turn. No overclock is asked for with
  no_slowdown off. Their animation goes on in the margins: what the held branch changes (but the
  place, the entry and the class) is kept per slot in a shadow (EXT+`$C00`) and put in for the next
  frame's branch, the game's own state staying the original's. The code shows page 1 of the zone
  at `$2800`-`$2FFF` (`$500B` = `$C1`) for its cold routines (the margins' scan, the records, the
  ghosts, the zone's pairs); everything the game's code reaches from there is in the resident
  2 KiB.
- **The object loop's bank.** Because the hack's late frames do not land where the original's do,
  `wide_ai` puts each handler's bank in `$E6` for its run and the loop's two ends (`$E0E3`,
  `$E0F0`) put the loop's back before they read it: the latent crash above cannot happen with the
  enemies in the margins on.
- **No slowdown** (`no_slowdown`, a component): the NMI's `STA $9B / STX $9C` (`$E2DE`), before
  the frame's settings: the overclock 255 (Zaxnes ends it at the wait `$C303`, `idle_loop`). In
  the Japanese build the hook is the NMI's tail (`$E3C1`, its `JSR $E40A` after `LDX #$18`): its NMI starts
  the FME-7's IRQ counter right after these stores.
- **Smooth scrolling** (`smooth_scroll`, a component): the main loop's call of its wait (`$C83C`),
  the frame's work done: the scroll the next picture is drawn at (`$C6:$FD` across, with `$DC25`'s
  fix; `$C9 x 240 + $FC` down) and the render camera's fractions (`$C8`, `$CB`), status `$0F`, in
  play only (`$CD` 0). Checked with SMOOTHLOG: across, the picture's camera less the playfield's
  scroll is +256 on all 32 frames that moved (a constant: the ring is 256 wide); down, the report
  equals the next picture's playfield y on all 304 frames that moved.
- **Invincible** (`invincible`, bytes only): the two `DEC $AD` that take a heart (bank 10 `$81CA`,
  the end of a hit's knock-back, which every enemy's touch, shot and hurting floor leads to;
  `$89E1`, the end of a fall into a hole) made `LDA $AD`, their flags the same for the branches
  that follow. Gizmo is knocked back, or put back at the hole's edge, his hearts kept. Every
  change of `$AD` was looked for: `$808C`, `$C80B`, `$C904`, `$CAE0` set it at a stage's or a
  life's start, bank 11 `$80DC` raises it to 8 between stages, bank 11 `$85FC`/`$8619` add
  hearts (an item); no other decrease. The game has no
  debug invincibility.
- **Level select** (`level_select`, a component): the main loop's test of Select held (`$C924`;
  the game copies it to `$A8` bit 0, which nothing reads). Select pressed in play (its own edge,
  from the held pad), not while Gizmo is hit or dying nor out of play, sets the state a boss's end
  sets (`$CD` = `$82`): the stage's fade and the next stage, through the game's password screen
  (Start). The game's own way to choose a stage is its passwords. Checked: `$F2` 0 then 2 then 4.

**Not here, for this game**

- `margin_edge_spawns` (A5): the game has no generator. Every object is made by the stage list
  (`$9AC8`) or as a child at its parent's place (`$E1C0` and the parent's x plus an offset: bank 11
  `$8B5C`, `$95C7`, bank 12 `$980D`, bank 4 `$9BB4`); nothing is made at the screen's edge by a
  timer or a page.

## 4. The builds

| Build | Data CRC | Pack | State |
|---|---|---|---|
| USA | `0ED96F42` | `gremlins2-widescreen.zxpk` (NTSC) | done |
| Europe | `2B20B022` | `gremlins2-europe-widescreen.zxpk` (PAL, `-D EUROPE`) | done: the same code, the fixed bank's from `$C900` and from `$DA00` on 12 bytes earlier (its reset 3 bytes later); every part found, run to stage 2 |
| Europe beta | `8BDD3D93` | the Europe pack, by its signatures | done: every part found, run to stage 2 |
| Japan (*Gremlin 2: Shinshu Tanjou*) | `0897021B` | `gremlins2-japan-widescreen.zxpk` (mapper 69, `-D JAPAN`) | done: the same program (79.6 % of the USA's 16-byte code windows found as they are) and RAM, moved: the fixed bank's main loop 18 then 33 bytes later, `$DA00`-`$E2FF` 67 then 59, the NMI's test 101 (its FME-7 IRQ writes first), bank 10 10 bytes later, bank 0 the same; every place found by context; run to stage 2 with margins and asleep enemies |
| USA beta | `DCEC4A59` | `gremlins2-beta-widescreen.zxpk` (`-D BETA`) | done: the program reworked in places (47.2 % of the USA's windows as they are, its `$C000` bank 43 %), every place found by its code's context (wildcards on the addresses): its own main loop (`$C817`-`$C838`, the build's start `$C8D5` called at `$C823`, its end at `$C832`, the wait `$C2DD`, idle `$C2EA`-`$C2EF`), the draw's x test 4 bytes shorter (`$C235`), no page-full flag (`$51`: its page wraps, its fill stops at 0), the object loop at `$E048`-`$E065`, bank 10 47 bytes earlier, bank 0 7 later; run to stage 2 with margins |

## 5. Checks

- **Margins**: stage 1 (the left room past the corridor, the EXIT sign) and stage 2's start
  (both sides continuous with the centre); the title and the map keep empty margins. Japan and the
  USA beta: stage 2 the same, a bat asleep in the left margin.
- **Parity**: every option off at margins 0 and 128, 6000 frames from power-on through play: RAM
  and nametables equal to the game without the pack at 1000 to 5999 (USA, USA beta). With the
  enemies in the margins on at margin 0 the hack takes no game time, but a DMC fetch that lands in
  a charge starts 1-2 cycles early (FIDELITY-LEADS, the TMNT lead): over the probe's 6000 frames
  the random number stirred in the wait drifts from frame 1159 (USA). With that number pinned at
  the main loop's top (the probe's PINPC), the USA beta at margin 0: RAM the same over 3400 frames.
- **Lag** (brief item 19), a heavy scene made in stage 1 (frame 3000: the 4 live slots copied into
  the 12 free ones, the children as `$FE`), the random number pinned at the main loop's top, the
  same inputs:
  - margin 0, enemies in the margins on, no_slowdown off: the original's 20 lag frames of the
    scene one for one, RAM the same over 3800 frames; with Gizmo kept alive too (hearts pinned,
    more objects left), 54 lag frames one for one to frame 3121, one shifted by a frame at 3122,
    then the original crashes at 3166 (its latent bank bug above), the hack goes on;
  - margin 128: the scene's copies left out of slot 4, where the hack keeps entry `$14` (the
    original has it in slot 3; the hack's slot 1 holds entry `$12`, made ahead in the left
    margin, its handler run held): the same objects on both sides apart from `$12`. Frame 3000,
    the game's cycles out of its waits: 28022 for the original's 28019. Freeze off: the
    original's 40 lag frames one for one to frame 3280; at 3281 the hack takes 86 cycles more
    (its pad read `$C18B` runs a third pass: a DMC fetch corrupts a read, the fetches drifting
    by the DMC lead of FIDELITY-LEADS), lags at 3282 for the original's 3285, and the paths part.
    With the margin draws held to their join: freeze off 62 lag frames for 62 to frame 3400
    (3098 for 3099), freeze on 63 for 62. The earlier copy over slot 4 had taken entry `$14` from
    the hack's scene (39 lag frames for 57).
  - the game's cycles out of its waits, DMC fetches off (the probe's `ZZ_NODMC`), margin 128:
    the judge's scene (`pkHR`/`pkOR`, options `6C1`) 0 on every frame 3001-3300 (was +5.8 a
    frame in the third pass, -60 at 3088 in the fourth); the scene `pkH4`/`pkO4` (an enemy made
    ahead in slot 4) 0 on every frame 3001-3400. The main loop's start (`$C811`), placed in the
    picture by the PPU's position, is the original's on every frame 3000-3400 (options `6C1` and
    `6E1`): the hack's frames take the original's time where the original takes it. Before, the
    NMI's way on an unfinished frame was 1 cycle short (its `BPL` crosses a page), the frames drifted
    a cycle per lag frame and the frames around each lag frame showed +n/-n pairs.
  - lag frames, `pkH4` to 3400: `6C1`, `6E1`, `2E1` 40 for 40, the same set (and `6E1` with the
    original's pokes for the hack too). The earlier 39 for 40 with `6E1` was that drift.
  - the code coverage, original against the pack (the cycles each game instruction takes, frames
    3001-3100, options `6C1`, `6E1`, `2E1`, `01`, `21`, slot 4 made ahead): the only differences are
    at the hooked places and the instructions their debts cover (the object loop's free slot
    `$E0CD`-`$E0DD`, the hit list `$9D75`-`$9D81`, the spawn `$9ACC`, the NMI `$E2E8`, the wait
    `$C2FF`): no other game loop over the slots (the free-slot search `$DEF7`, the children's
    spawn) runs differently in those scenes.
- **Status split**: the IRQ (cut scenes, the stage's intros) at the same scanline as the
  original's on all 740 frames with an IRQ (USA, 6000 frames, two stage changes), its dot within
  one instruction but on 1; Japan (the FME-7's counter of CPU cycles): the same scanline on 271 of
  276, the difference symmetric (mean -0.2 dots, at most 39: the NMI's and the IRQ's own entry on
  an instruction's end), never later on average. Without the board's clocks held in a hold (the
  core lot's change E), the Japanese split came 881 dots earlier on average (2.6 lines).
- **Entries made** (REVIEW point 2): stage 1, 6000 frames, the same inputs, Gizmo's knock-back
  pinned off so that the camera takes the same path: the same 9 entries made with the original,
  with the margins at 128 (reserve on, off, slotless), the margins making entry `$12` 700 frames
  earlier. With every margin spawn waiting (`RES_KEEP=10`): the original's entries.
- **The grey tint**: a bat asleep in stage 2's left margin (frame 3599): its pixels the palette's
  greys `$00`, `$10`, `$30` (the frame's emphasis bits aside) where the awake bat on the screen
  shows `$15`, `$20`, `$27`, `$37`.
- **Asleep and records**: stage 2, margin 128: three enemies fell asleep at the stage's start
  (screen x -110, 414; one at -24, inside the band, woke two frames later), records made for
  them and for entry 1 at -148; none of them reached again in the runs (the camera stops at the
  room's left wall, 130 pixels before the band).
- **Stages 4 and beyond, bosses** (level select every 900 frames to `$F2` `$16`): margins and
  made entries through the stages (entries made ahead in `$F2` `$12` and `$14`); the bosses'
  arenas are `$F2` `$08`, `$10` and `$16`; in the one reached at frame 11000 the boss (slot 0, class `$20`) and its children (slots 10-15, `$FE`,
  some in the margins), list slots 1-9 free: nothing made by the hack there (D33). Records
  dropped at each stage change.
- **The judge's cases** (its scenes, DMC off): the children's split (`pkH4s`/`pkO4s`, pokes at
  3010, margin 128): 0 cycles of difference on every frame 3001-3200 with `6C1` and `2E1` (was
  about -1750 a frame, no child made); the flash item (`3010:00CD:81`, `6C1`): 0 on every frame
  3001-3080 (was +10 at 3044); stage 2's start (`st2new.st`, `6E1`, inputs up, down, left, right,
  nothing pinned): cycles, lag and `$9E`/`$9F` equal over 1200 frames (the held handler stirred the
  random number twice more at 1060); a state made without the pack at frame 2999 (`s0_2999.st`),
  margin 0, options `6E1` and `1`: cycles, lag and `$9E`/`$9F` equal over 600 frames, RAM equal but
  for the stack's free bytes below its pointer.
- **DMC on** (the ninth pass, after core lot 2): from power-on with the probe's inputs, margin 128,
  options `6E1`, the main loop's top pinned: the game's cycles out of its waits equal to the
  original's on every frame 1-4000. Before the per-instruction charges they drifted by a cycle from
  frame 502 (the sprite x test's lump of 10 and the `JSR` in place of `ADC zp`: a DMC fetch halted
  the game a cycle earlier), then 975 (the loop's next slot), 1074 (the loop's forward end), 1552
  (the shots' test), 1606 (the NMI's test), 1652 (the spawn window), 1677 (the handler's call),
  2424 (the wait), 2542 (the hit list), 2646 (the touch test) and 2971 (the sprite fill's start
  charged after the margin sprites instead of before): each found as the first instruction where
  the PPU position drifts, each fixed by its hook's conversion.
- **Freeze on, slots taken** (the tenth and eleventh passes): options `2E1` and `21` from
  power-on, DMC off, and `2E1` DMC on: the game's cycles equal on every frame 1-6000, RAM equal at
  3838, 4500 and 6000. The hand-over of entry `$12` frame by frame: the still copy in slot 4 at
  x `$05A0` from its sleep to 3837; at 3838 the game's spawn makes it in slot 2 at `$05A0`, the
  copy gone; then `$05A1`, `$05A2` ... as the original's slot 2, frame for frame (before, the copy
  woke at the band and was 4 pixels on when the game made it). Japan, the beta and Europe, `6E1`, DMC on, nothing
  pinned: 0 on 1-3000. With no_slowdown (`6E5`) the frames differ by a cycle, DMC on or off: the
  overclock's own time.
- **The held calls' scratch** (the ninth pass): the judge's split (`pkH4s`/`pkO4s`, `6C1`, `2E1`,
  `01`, `21`) RAM equal outside the stack at 3010, 3030 and 3100 but for slot 4 (the hack's enemy
  made ahead, its columns, entry and live bit, as designed); power-on, margin 128, `6C1` and `6E1`:
  RAM equal at 1000, 2000, 2540, 2550, 2560, the sprite page aside at 3000 (the margins' sprites
  in the places the fill hides); stage 2's start (`st2new.st`, `6C1`): RAM equal but the sprite
  page at 300, 600, 1000 and 1100.
- **Gizmo's shots in the margins** (the scene's stage 1, poked: weapon 0, a shot at screen x 253
  going right, a bat put at 262): attacks off, the game's shot removed at 256 as in the original,
  its ghost kept at 257, hitting the wall there (its explosion) and the bat (its `$0360` 0 to `$FF`,
  `$015A` bit 6, the sound `$21`), then gone; a game's shot at x 255 against the bat at 257 (the
  zone's pairs): the same hit. Attacks on: neither. A state made without the pack (frame 3000),
  loaded with it (options `6E1`): the game's cycles equal to the original's on all 300 frames; a
  state made with the pack loaded without it: 300 frames, no hang, the same cycles.
- **The masked left column** (the owner's movie of 2026-12-30, notes at its frames 1200, 1214,
  1219 and 1223: the stage's corridor scrolling left, an 8-pixel stripe of wrong tiles at the
  left edge of the centre, running down the left margin's inner side, always at the same place
  on the screen). The game hides the leftmost 8 pixels of the background and the sprites: the
  NMI writes `$FE` to PPUMASK (`$E2F7`-`$E2F9`), `$18` in play (bits 1 and 2 clear). Its ring is
  32 columns of 8 pixels, so with a fine scroll the screen's column 0 and its partial column 32
  are one nametable column: the game keeps there the column it draws next (the right side's
  tiles), and the original hides it. Measured at frame 1214 (`$C6:$FD` = `$05BB`, fine 3,
  screen `$C9` = 1, the `$2800` nametable): against the map read the decoder's way, the screen's
  column 0 (nametable column 23) differs on 28 rows of 30, the columns 1 to 31 on 8 to 11 (the
  rows of the next screen down, the camera being between two), and nametable column 23 holds
  the tiles of world column `left + 32`. The wide picture shows those masked pixels, half of the
  column in the centre and the rest over the margin's first pixels: that is the stripe. The
  pack's code does not draw it and cannot remove it (any column written ahead earlier shows at
  the other edge instead): the margin decoder must draw column 0 while the game masks it, its
  `decodes_masked_column()` (REQUIREMENTS B3), which `gremlins2.rs` does not have yet: a change
  in Zaxnes' core, see section 6. The pack is unchanged (rebuilt byte for byte the same,
  `gremlins2-widescreen.zxpk` SHA-256 `BDC022AF...4407`), so margin 0 and the requirement list
  are as checked above.
- **Objects across the screen's right edge** (the owner's movie mv3 of 2026-12-31, options `20D`:
  freeze off, notes at its frames 0 and 65, "tomate a moitie disparu": a bouncing tomato in the
  right margin, its part over the screen missing, its shadow too). The tomato is a game-made object
  the original finds off the screen (`$DC21`'s `$20` not 0), so its drawing branch runs held
  (`margin_draw`, up to the loop's next slot `$E0D9`, `margin_join`), where the whole zero page is
  put back, `$EF` (the sprite page's next place) and `$51` with it. `wide_sx` (`$C24F`) placed the
  sprites in a margin in the buffer, but those on the screen (high byte 0) in the page at `$EF`:
  after the join `$EF` is the original's again, so the next object wrote over them, or the
  fill (`$C108`) hid them. The same held the sprites on the screen of an enemy made ahead
  (`wide_ai`, its handler held, the zero page put back at `wide_next`). Fix in the pack: in a held
  span (`WV_HELD` or `WV_MJ`) a sprite on the screen goes to the margins' buffer too, high byte 0,
  and `buf_put` takes a high byte 0 (also for an asleep picture's and a record's sprites over the
  screen, before left out); `wide_spr_end` puts them in the page's places the fill hides, as the
  margins' (the game's own sprites never pushed out). The ghosts' run keeps `$EF` and is
  unchanged. Checked: the movie at frames 2, 30, 65 and 100 (harness `--png-nes`), the tomato and
  its shadow whole across the edge (before: cut at the screen's edge on frames 2 and 65); the
  movie's 119 frames at margin 128, CPU RAM old pack against new frame by frame: only the sprite
  page `$0200`-`$02FF` and three free stack bytes below the pointer (`$01F1`, `$01F2`, `$01F9`:
  the zone's return addresses, its code 8 bytes longer). Margin 0, options `20D`, 3000 frames
  from power-on into stage 1 (Start presses then the pad): RAM equal to the pack before the fix
  but the same free stack bytes, and against the game without the pack the same differences as
  the pack before the fix (from frame 732 the free stack bytes and `$9D`, the NMI's saved Y),
  nothing else. Margin 128, default options and `20D`, the same 3000 frames: RAM equal but the
  free stack bytes. Europe, Japan, the USA beta and the Europe beta rebuilt and run 3000 frames
  into stage 1 at margin 128.
- **Options**: invincible: invincible: hearts 6 kept over 3600 frames that take three
  without it; level select: `$F2` `$00`, `$02`, `$04` ... `$16`.

## 6. Open

- **Core change, made in Zaxnes 2026-12-31 (commit da105c24, with column 0 left out of the check; no stripe at frame 1214 of the movie)** (the masked left column, section 5): in
  `rust/crates/zax-nes/src/wide_decode/gremlins2.rs`, `impl MarginDecoder for Gremlins2`, add
  `fn decodes_masked_column(&self) -> bool { true }` (the core then asks the decoder for screen
  column 0 whenever PPUMASK bit 1 is clear, `ppu/tiles.rs` `decode_margins`; the NesHawk side
  reads the same flag, `zax-neshawk/src/wide_decode.rs`). Advised with it: leave column 0 out of
  `centre_matches` (count columns 1 to 31), since that column is the game's junk on every
  scrolling frame and, on a row of under 4 compared tiles, its mismatch alone empties the row's
  margins. Then check the movie's four frames again (no stripe) and a row of the corridor
  scrolling right (the same column).

- With margin_freeze off (`6C1`, `01`) the enemies move in the margins, and the game's spawn of an
  entry made ahead hands over the moving enemy (its place, its animation): from there the game's
  objects are the hack's, by design, and the cycles part. From power-on with the probe's inputs
  that is frame 3844 (entry `$12`, slot 2: x `$AF` for the fresh one's `$A6`, `$04E2`/`$04F2`),
  at stage 2's start (`st2new.st`) frame 1150 (`$0393` `$18` for `$10`). The first instruction
  that differs is the collision lookup `$C031` for slot 2's x (`$DF32`, then `$C000`), not a slot
  loop.

- A shot of Gizmo's hitting an enemy in a margin was checked with a poked shot only: in play his
  shots live a few frames near him and he stays in the screen's middle.
- A slotless record made again by the game's spawn when the camera reaches it: not reached in
  play (stage 2's camera stops before the band).
- Children made by an enemy made ahead whose held handler splits it (the original has no parent
  there) are made by the game's own search, not hidden from it.

## Appendices

### A. `src/wide.s`

```asm
; Gremlins 2: The New Batch (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates and the extension's RAM). Its registers and RAM are at
; $3000-$3FFF. Talks to the Zaxnes widescreen extension (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The margins are the decoder's (rust/crates/zax-nes/src/wide_decode/gremlins2.rs): the stage's
; screens, from the game's own map.

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: the margin the host offers
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_LAYOUT     = EXT + $007    ; bit 5: the sprites' high bytes kept per sprite page; bit 6:
                                ; the zone timeless (its code runs with the machine held)
TIMELESS        = $40
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
WIDE_PAGE       = EXT + $00C    ; W: the sprite page built (its high bytes cleared)
WIDE_ZONE       = EXT + $00B    ; the execution zone: bit 7 on, bit 6 its data at $3000, the page
ZONE_PAGE1      = $C1           ; of the code shown at $2800-$2FFF
WIDE_OPTIONS_HI = EXT + $01D    ; R: the options' bits 8-15
WIDE_CHARGE     = EXT + $01E    ; W: in the hold, the machine runs that many CPU cycles now
WIDE_CHARGEW    = EXT + $023    ; W: as $501E, write cycles (a store's last), a game instruction's end
WIDE_CHARGEI    = EXT + $024    ; W: cycles of a game instruction that goes on (bit 7: writes)
WIDE_HOLD       = EXT + $01F    ; W: bit 0, the hold kept through the game's code
WIDE_DEBT       = EXT + $020    ; W: in the hold, cycles the machine stays held once out
WIDE_SPRHI      = EXT + $100    ; W: sprite n's high byte of x at +4n, its flags at +4n+1
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

.ifndef MAX_MARGIN
MAX_MARGIN      = 248           ; the decoder fills any margin the host offers
.endif

; The game.
CAM_X_SCREEN    = $C6           ; the render camera across: screen, pixels (the NMI's $FD)
CAM_X           = $C7
SCROLL_X        = $FD
BANK_8000       = $E6           ; the bank the NMI puts back at $8000 ($E3B2)
SLOT            = $FB           ; the object loop's slot
LOOP_DIR        = $CF           ; bit 7: the object loop goes backwards this frame
OBJ_XHI         = $0300
OBJ_X           = $0310
OBJ_YHI         = $0320
OBJ_Y           = $0330
OBJ_ID          = $0370         ; the list entry of a slot ($FF: free)
OBJ_FLAGS       = $015A         ; bit 7: off the screen
ALIVE_LO        = $0589         ; the slots in use, 0-7 and 8-15
ALIVE_HI        = $058A
OAM             = $0200
OAM_NEXT        = $EF           ; the sprite build's next place
OAM_ROOM        = $51           ; bit 7 clear once the page is full
.ifdef BETA
LIST_TABLES     = $9AAE         ; bank 0: the stage list's pointers into $20-$2B, $19 its size
LIST_SPAWN      = $9ACF         ; bank 0: the spawn of entry Y / 2
.else
LIST_TABLES     = $9AA7
LIST_SPAWN      = $9AC8
.endif
LIST_KEYS       = $20           ; the list's keys: across then down, by entry, sorted across
LIST_SIZE       = $19
WIN_LEFT        = $11           ; the window's keys (16 pixels each, even): across, down
WIN_RIGHT       = $10
WIN_TOP         = $13
WIN_BOTTOM      = $12
LIST_FIRST      = $96           ; the first and last entries of the window across
LIST_LAST       = $97
SPR_FILL        = $C108         ; the sprite build's end: the page's rest hidden
.ifdef BETA
GAME_WAIT       = $C2DD         ; the frame's wait
.else
GAME_WAIT       = $C2FB
.endif
; The fixed bank's routines the hack calls: the Europe build (-D EUROPE) has the same code 12
; bytes earlier from $C900 on and from $DA00 on (its reset 3 bytes later).
.ifdef EUROPE
SPR_START       = $C914         ; the main loop's first call of the frame (the build's start)
RESET_GO        = $E3CB         ; the reset after its SEI and CLD
OBJ_POS         = $DC15         ; an object's place on the screen, A = 0: drawn
OBJ_NEXT        = $E0CD         ; the object loop's next slot
OBJ_HANDLER     = $E157         ; the bank of each handler class
AI_CALL         = $E0F0         ; the object loop's JSR of the handler's bank (wide_ai's site + 6)
NMI_SKIP        = $E331
NMI_ON          = $E2DC         ; the NMI's way on, the frame finished (the hook's site + 4)         ; the NMI's way on, the frame not finished
FREE_SLOT       = $DEC4         ; the game's freeing of slot X
LOOP_FWD_STEP   = $E0DC         ; the object loop's step forwards (its BPL's target)
.elseif .defined(BETA)
; The USA beta (-D BETA): its own fixed bank and object loop's places (tools/build.py).
SPR_START       = $C8D5
RESET_GO        = $E337
OBJ_POS         = $DBB1
OBJ_NEXT        = $E048
OBJ_HANDLER     = $E0D2
AI_CALL         = $E06B
NMI_SKIP        = $E2AC
NMI_ON          = $E257
FREE_SLOT       = $DE3F
LOOP_FWD_STEP   = $E057
.elseif .defined(JAPAN)
; The Japanese build (-D JAPAN, FME-7): the main loop 33 bytes later from $C840, $DA00-$E2FF
; 67 then 59 bytes later, the NMI's test 101 bytes later (its FME-7 IRQ writes first).
SPR_START       = $C941
RESET_GO        = $E42C
OBJ_POS         = $DC64
OBJ_NEXT        = $E114
OBJ_HANDLER     = $E19E
AI_CALL         = $E137
NMI_SKIP        = $E3BF
NMI_ON          = $E34D
FREE_SLOT       = $DF0B
LOOP_FWD_STEP   = $E123
.else
SPR_START       = $C920
RESET_GO        = $E3C8
OBJ_POS         = $DC21
OBJ_NEXT        = $E0D9
OBJ_HANDLER     = $E163
AI_CALL         = $E0FC
NMI_SKIP        = $E33D
NMI_ON          = $E2E8
FREE_SLOT       = $DED0
LOOP_FWD_STEP   = $E0E8
.endif

; The CPU time. The zone is timeless ($5007 bit 6, set at the reset): the machine (the PPU, the
; APU, the board's clocks) stands still while the CPU runs the zone's code, from its first
; instruction to the game's code again. A hook site's own JSR (and its NOPs) runs in the game's
; time: each path gives back the cycles of the game's code it stands in for, less those, with a
; charge ($501E: the machine runs them now) or, when the site takes more, a debt ($5020: the
; machine held as long once the zone is left). The game's routines the hack calls for objects the
; original does not have (an asleep enemy's place, the list's pointers and spawns of the
; margins, the handlers of enemies made ahead) run held through $501F. The hack's work then
; costs the game no time: no overclock is asked for with no_slowdown off.
WV_HELD         = EXT + $23C    ; 1: $501F set for a handler of an enemy made ahead
WV_AHEAD        = EXT + $23D    ; 1: the slot's handler runs ahead of the original's spawn
WV_SC           = EXT + $23E    ; a shot's test: the game's carry of its SBC

.macro CHARGE n
    PHP
    PHA
    LDA      #n
    STA      WIDE_CHARGE
    PLA
    PLP
.endmacro
.macro DEBT n
    .if (n) = 2
    JSR      debt2
    .elseif (n) = 3
    JSR      debt3
    .elseif (n) = 4
    JSR      debt4
    .elseif (n) = 7
    JSR      debt4
    JSR      debt3
    .elseif (n) = 8
    JSR      debt4
    JSR      debt4
    .else
    PHP
    PHA
    LDA      #n
    STA      WIDE_DEBT
    PLA
    PLP
    .endif
.endmacro
; CHARGEW n: a charge of any size, in writes of at most 255 (A used).
.macro CHARGEW n
    .repeat (n) / 255
    LDA      #255
    STA      WIDE_CHARGE
    .endrepeat
    .if (n) .mod 255
    LDA      #((n) .mod 255)
    STA      WIDE_CHARGE
    .endif
.endmacro
; The game's code run held (A kept, the flags too): hold_on, hold_off.
.macro HOLD_ON
    JSR      hold_on
.endmacro
.macro HOLD_OFF
    JSR      hold_off
.endmacro

.segment "CODE"
.org $2000

; ---------------------------------------------------------------------------------------------
; The core: the reset only (the vector at $FFFC points here instead of $E3C6): the game's SEI and
; CLD, the zone made timeless, the margin asked for once (the decoder fills any the host offers),
; then the game's reset. Its waits for the PPU poll $2002 every 7 cycles (BIT 4, BPL 3); this
; path takes 14 cycles more than the game's SEI and CLD (four NOP 8, the load and store 6, the
; rest held): two polls exactly, the wait ends on the same cycle, and the game runs as without
; the hack from there. Nothing else of the hack runs while every option is off: each per-frame
; hook is in its option's component.
wide_boot:
    SEI
    CLD
    NOP
    NOP
    NOP
    NOP
    LDA      #TIMELESS
    STA      WIDE_LAYOUT
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    JMP      RESET_GO

; The calls into the code's page 1 (cold code: the margins' scan, the records, the ghosts, the
; zone's pairs): the zone shows page 1 at $2800-$2FFF for the call ($500B = $C1, the extension's
; data kept), then the page it showed. A used; C, X and Y as the callee leaves them.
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
p1_scan:
    P1_CALL  margin_scan
p1_recframe:
    P1_CALL  rec_frame
p1_reckeep:
    P1_CALL  rec_keep
p1_gkeep:
    P1_CALL  ghost_keep
p1_ghosts:
    P1_CALL  ghost_run
p1_hits:
    P1_CALL  hits_pass

; A hook's entry: the zone made timeless when it is not yet (a state made without the pack, whose
; $5007 is still the original's): the cycles run before that store (the JSR 6, PHP 3, PHA 3,
; LDA abs 4, AND # 2, BNE 2, LDA # 2, STA abs 4) owed back, not at once (the NMI's hook has
; 14 game cycles before its OAM DMA, which a debt does not run through) but at the next
; sprite build's start or wait (owe_pay). A and the flags kept.
hold_in:
    PHP
    PHA
    LDA      WIDE_LAYOUT
    AND      #TIMELESS
    BNE      :+
    LDA      #TIMELESS | $20
    STA      WIDE_LAYOUT
    LDA      #26
    CLC
    ADC      WV_OWE
    STA      WV_OWE
:   PLA
    PLP
    RTS
; The cycles hold_in owes, as a debt (A used).
owe_pay:
    LDA      WV_OWE
    BEQ      :+
    STA      WIDE_DEBT
    LDA      #$00
    STA      WV_OWE
:   RTS
; Z set when slot X holds an enemy made ahead, which the original has not made (A used).
ahead_x:
    LDA      WV_MSP,X
    BEQ      :+
    SEC
    SBC      #$01
    CMP      OBJ_ID,X
    RTS
:   LDA      #$01
    RTS
debt4:
    PHP
    PHA
    LDA      #$04
    BNE      debt_put

debt1:
    PHP
    PHA
    LDA      #$01
    BNE      debt_put

debt3:
    PHP
    PHA
    LDA      #$03
    BNE      debt_put

debt2:
    PHP
    PHA
    LDA      #$02

debt_put:
    STA      WIDE_DEBT
    PLA
    PLP
    RTS

hold_on:
    PHP
    PHA
    LDA      #$01
    BNE      :+

hold_off:
    PHP
    PHA
    LDA      #$00
:   STA      WIDE_HOLD
    PLA
    PLP
    RTS

zp01_back:
    LDA      SN_ZP
    STA      $00
    LDA      SN_ZP + 1
    STA      $01
    RTS

; The zero page to SN_ZP and back (X used).
zp_save:
    LDX      #$00
:   LDA      $00,X
    STA      SN_ZP,X
    INX
    BNE      :-
    RTS

zp_load:
    LDX      #$00
:   LDA      SN_ZP,X
    STA      $00,X
    INX
    BNE      :-
    RTS

; Shot X's arrays to its ghost (gh_in) and back (gh_out), X kept.
gh_in:
    STX      WV_LO
:   LDA      SHOT_ARR,X
    STA      GH_BLK,X
    TXA
    CLC
    ADC      #10
    TAX
    CMP      #110
    BCC      :-
    LDX      WV_LO
    RTS

gh_out:
    STX      WV_LO
:   LDA      GH_BLK,X
    STA      SHOT_ARR,X
    TXA
    CLC
    ADC      #10
    TAX
    CMP      #110
    BCC      :-
    LDX      WV_LO
    RTS

; Slot X's 32 columns ($0300-$04F0) to SN_COL and back (X kept).
col_save:
    TXA
    PHA
    LDY      #$00
:   LDA      $0300,X
    STA      SN_COL,Y
    LDA      $0400,X
    STA      SN_COL + 16,Y
    TXA
    CLC
    ADC      #$10
    TAX
    INY
    CPY      #$10
    BNE      :-
    PLA
    TAX
    RTS

col_load:
    TXA
    PHA
    LDY      #$00
:   LDA      SN_COL,Y
    STA      $0300,X
    LDA      SN_COL + 16,Y
    STA      $0400,X
    TXA
    CLC
    ADC      #$10
    TAX
    INY
    CPY      #$10
    BNE      :-
    PLA
    TAX
    RTS

; Slot X's 32 columns and $015A as the game's spawn made it, to SP_* and back (X kept): stored
; column by column, 10 slots a column.
SP_LO           = EXT + $E80    ; columns $0300-$03F0: column c of slot X at c * 10 + X
SP_HI           = EXT + $F20    ; columns $0400-$04F0
SP_FL           = EXT + $FC0    ; $015A
sp_save:
    TXA
    PHA
    TAY
    LDA      OBJ_FLAGS,X
    STA      SP_FL,X
:   LDA      $0300,X
    STA      SP_LO,Y
    LDA      $0400,X
    STA      SP_HI,Y
    TYA
    CLC
    ADC      #10
    TAY
    TXA
    CLC
    ADC      #$10
    TAX
    BCC      :-
    PLA
    TAX
    RTS

sp_load:
    TXA
    PHA
    TAY
    LDA      SP_FL,X
    STA      OBJ_FLAGS,X
:   LDA      SP_LO,Y
    STA      $0300,X
    LDA      SP_HI,Y
    STA      $0400,X
    TYA
    CLC
    ADC      #10
    TAY
    TXA
    CLC
    ADC      #$10
    TAX
    BCC      :-
    PLA
    TAX
    RTS

; Column WV_SI of the slot at offset X (WV_SX), read and written.
col_rd:
    LDA      WV_SI
    CMP      #$10
    BCS      :+
    LDA      $0300,X
    RTS
:   LDA      $0400,X
    RTS

col_wr:
    PHA
    LDA      WV_SI
    CMP      #$10
    PLA
    BCS      :+
    STA      $0300,X
    RTS
:   STA      $0400,X
    RTS

; A = 1 << (A & 7), Y used (no table: the zone's data reads reach the PPU's registers).
bit_of:
    AND      #$07
    TAY
    LDA      #$01
:   DEY
    BMI      :+
    ASL      A
    BNE      :-
:   RTS

; Entry A's slot in Y, Z set ($FF, Z clear: none).
find_id:
    LDY      #$0A
:   CMP      OBJ_ID,Y
    BEQ      :+
    DEY
    BPL      :-
:   RTS

; Slot X's marks of an enemy made ahead cleared (A = 0).
slot_clear:
    LDA      #$00
    STA      WV_MSP,X
    STA      WV_SLEEP,X
    STA      WV_CAPT,X
    RTS

; The children's free slot (fixed $DEFB, in place of the search's CMP $0370,Y, each turn of the
; search of a free list entry from 9 down that $DEF7 starts, bank 12 $89FD, a dying enemy split in
; two; the hook on the loop's own first byte, the branch target of its BPL, where the first
; instruction replaced takes 4 cycles: $DEF7's LDY # and LDA # take 2). The original sees the
; enemies made ahead as free: when the slot the search reaches holds one, that enemy is dropped
; (the margins' scan makes it again) and the game's compare, in game time, finds that slot free
; as the original does. In a held span (a handler run ahead, a margin draw, the ghosts) the
; game's own.
wide_freeid:
    JSR      hold_in
    PHA                             ; (A $FF, the game's)
    LDA      WV_HELD
    ORA      WV_MJ
    ORA      WV_GRUN
    BNE      @game
    TXA
    PHA
    TYA
    TAX
    JSR      ahead_x
    BNE      @back
    LDA      #$FF                   ; made ahead: dropped
    STA      OBJ_ID,X
    JSR      slot_live
    EOR      #$FF
    AND      ALIVE_LO,Y
    STA      ALIVE_LO,Y
    JSR      slot_clear
    JSR      left_load              ; as the original's free slot holds it
    LDA      #$01
    STA      WV_PEND
@back:
    TXA
    TAY
    PLA
    TAX
@game:
    LDA      #1                     ; the site's JMP 3 the CMP abs,Y's first 3: its last read
    STA      WIDE_CHARGE
    PLA
    CMP      OBJ_ID,Y
    JMP      FREEID_ON
.ifdef EUROPE
FREEID_ON       = $DEF2         ; the search's BEQ (the hook's site + 3)
.elseif .defined(BETA)
FREEID_ON       = $DE6D
.elseif .defined(JAPAN)
FREEID_ON       = $DF39
.else
FREEID_ON       = $DEFE
.endif

; The flash item's damage to every enemy (fixed $C98D, in place of LDA $0370,X / CMP #$FF): an
; enemy made ahead, which the original has not made, is a free slot there (no damage).
wide_flash:
    JSR      hold_in
    LDA      #1                     ; the site's JMP 3 the LDA abs,X's first 3: its last read,
    STA      WIDE_CHARGE            ; then the CMP # 2
    LDA      #2
    STA      WIDE_CHARGE
    JSR      ahead_x
    BEQ      :+
    LDA      OBJ_ID,X
    CMP      #$FF
    JMP      FLASH_ON
:   LDA      #$FF
    CMP      #$FF
    JMP      FLASH_ON
.ifdef EUROPE
FLASH_ON        = $C986         ; the flash loop's branch (the hook's site + 5)
.elseif .defined(BETA)
FLASH_ON        = $C947
.elseif .defined(JAPAN)
FLASH_ON        = $C9B3
.else
FLASH_ON        = $C992
.endif

; Slot X's live bit in A, Y its byte (0: $0589, 1: $058A).
slot_live:
    TXA
    JSR      bit_of
    LDY      #$00
    CPX      #$08
    BCC      :+
    INY
:   RTS

; WV_FLAG: the tint's flag of an asleep picture.
tint_flag:
    LDA      WIDE_OPTIONS
    AND      #OPT_TINT
    BEQ      :+
    LDA      #$01
:   STA      WV_FLAG
    RTS

; Z clear when the attacks reach the margins (a margin, gizmo_attacks_4_3 off).
att_wide:
    LDA      WV_OM
    BEQ      :+
    LDA      WIDE_OPTIONS
    AND      #OPT_ATTACKS
    EOR      #OPT_ATTACKS
:   RTS

; The shot's test of the screen (bank 10 $9CA5, in place of SBC $C6 / BCC $9CDC / AND #$FF /
; BNE $9CDC): X the shot, Y its direction, $12 its x on the screen.
wide_shot:
    JSR      hold_in                ; (a state made without the pack)
    SBC      CAM_X_SCREEN
    STA      WV_K
    PHP                             ; the game's carry: its BCC to the shot's removal
    PLA
    STA      WV_SC
    LDA      #$00
    STA      WV_ANCH
    LDA      WV_K
    BNE      @off
    STA      WV_SHOTHI,X
    LDA      WV_GRUN
    BNE      :+
    LDA      #2                     ; the site's JMP 3 the game's SBC zp 3; BCC 2, AND # 2, BNE 2
    STA      WIDE_CHARGE
    STA      WIDE_CHARGE
    STA      WIDE_CHARGE
:   JMP      SHOT_ON
@off:
    JSR      att_wide
    BEQ      @kill
    LDA      WV_K
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @kill
    LDA      $12                    ; left: x >= -OM
    CLC
    ADC      WV_OM
    BCC      @kill
    BCS      @keep
@right:
    LDA      $12                    ; right: x - 256 < OM
    CMP      WV_OM
    BCS      @kill
@keep:
    LDA      WV_K
    STA      WV_SHOTHI,X
    LDA      WV_GRUN
    BNE      @anchor
    JSR      p1_gkeep               ; the game's shot: a ghost kept, the game's removal
@kill:
    LDA      WV_GRUN                ; (a ghost past the margins: removed, held)
    BNE      @out
    LDA      WV_SC                  ; the game's BCC taken 3, or BCC 2, AND # 2 and BNE taken 3
    LSR      A                      ; (both on the same page); the site's JMP 3 its SBC zp
    BCS      :+
    LDA      #3
    STA      WIDE_CHARGE
    BNE      @out
:   LDA      #2
    STA      WIDE_CHARGE
    STA      WIDE_CHARGE
    LDA      #3
    STA      WIDE_CHARGE
@out:
    JMP      SHOT_KILL              ; the game's way out: the shot removed
@anchor:
    STA      WV_ANCH                ; a ghost in a margin: its draw follows, an anchor
    LDA      WV_K
    STA      WV_XHI
    LDA      $12
    STA      WV_X12
    LDA      SLOT
    STA      WV_DCSLOT
    JMP      SHOT_ON

; A sprite's x (the metasprite draw $C24F, in place of ADC $12 / STA $0203,X / ROR / EOR $15 /
; EOR $20; its BMI to the next sprite kept): A the sprite's offset ($20), the carry clear, X its
; place in the page, Y the sprite. N set: not put in the page. The objects $DC21 placed for this
; slot: the x on 16 bits; on the screen, the game's x; in a margin, kept for the build's end
; (wide_spr_end) with its high byte; past it, left out as the game leaves out one past the edge.
; Any other sprite (Gizmo, his shots, the hearts): the game's own test.
wide_sx:
    JSR      hold_in                ; (a state made without the pack)
    STX      WV_OX
    LDX      WV_ANCH                ; an anchor of the object loop's slot ($DC21's this frame)
    BEQ      :+
    LDX      SLOT
    CPX      WV_DCSLOT
    BEQ      @wide
:
    LDX      WV_OX
    CLC                             ; (clear here as at the game's ADC)
    ADC      $12
    STA      OAM + 3,X
    ROR      A
    EOR      $15
    EOR      $20
    BPL      @put
@out:
    JMP      sx_out
@put:
    JMP      sx_put
@wide:
    STA      WV_OFF
    LDA      #$00                   ; the anchor: $DC21's x moved by the handler's change of $12
    STA      WV_HI
    LDA      $12
    SEC
    SBC      WV_X12
    BPL      :+
    DEC      WV_HI
:   CLC
    ADC      WV_X12
    STA      WV_SLO
    LDA      WV_HI
    ADC      WV_XHI
    STA      WV_SHI
    LDA      #$00                   ; plus the sprite's signed offset
    BIT      WV_OFF
    BPL      :+
    LDA      #$FF
:   STA      WV_HI
    LDA      WV_SLO
    CLC
    ADC      WV_OFF
    STA      WV_SLO
    LDA      WV_SHI
    ADC      WV_HI
    STA      WV_SHI
    CPX      #$0A                   ; (the loop's slot: past the list's after the loop)
    BCS      :+
    LDA      WV_CAPT,X              ; the object's picture kept this frame (an asleep enemy)
    CMP      #$02
    BNE      :+
    JSR      pic_keep
:   LDX      WV_OX
    LDA      WV_SHI
    BNE      @margin
    LDA      WV_HELD                ; on the screen in a held span (a margin draw's, an enemy
    ORA      WV_MJ                  ; made ahead): the zero page, the page's place $EF with it,
    BNE      @margin                ; is put back at its end, so kept for the build's end too
    LDA      WV_SLO                 ; on the screen
    STA      OAM + 3,X
    JMP      sx_put                 ; N clear: put
@margin:
    LDA      #$00
    STA      WV_FLAG
    LDA      WV_SLO
    STA      WV_LO
    LDA      OAM,X                  ; the game's y and attributes, written already
    STA      WV_K
    LDA      OAM + 2,X
    STA      WV_N
    TYA
    PHA
    LDA      ($24),Y                ; its tile, as $C25B makes it
    ORA      $10
    TAY
    JSR      buf_put
    PLA
    TAY
    LDX      WV_OX
    JMP      sx_out                 ; N set: not put in the page

; wide_sx's end, the original's instructions charged one by one (the site's JMP 3 the ADC zp's
; 3): STA abs,X 4 reads and a write, ROR 2, EOR zp 3, EOR zp 3; then the game's own BMI, N clear
; (put) or set (not put), X the sprite's place, the carry as the game's ROR left it.
.ifdef BETA
SX_BMI          = $C23F
.else
SX_BMI          = $C259
.endif
sx_put:
    JSR      sx_time
    LDA      #$00
    JMP      SX_BMI
sx_out:
    JSR      sx_time
    LDA      #$FF
    JMP      SX_BMI
sx_time:
    LDA      #4
    STA      WIDE_CHARGEI
    LDA      #1
    STA      WIDE_CHARGEW
    LDA      #2
    STA      WIDE_CHARGE
    LDA      #3
    STA      WIDE_CHARGE
    STA      WIDE_CHARGE
    RTS

; Keeps a margin sprite: x WV_SHI:WV_LO, y WV_K, tile Y, attributes WV_N, flags WV_FLAG; past
; the margins (or the buffer full) left out. A sprite on the screen (high byte 0) of an object
; the hack draws (a held span, an asleep picture, a record) is kept too: an object across the
; screen's edge is drawn whole (the owner's movie mv3).
buf_put:
    LDA      WV_SHI
    BEQ      @in
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @out
    LDA      WV_LO                  ; left: x >= -OM
    CLC
    ADC      WV_OM
    BCC      @out
    BCS      @in
@right:
    LDA      WV_LO                  ; right: x - 256 < OM
    CMP      WV_OM
    BCS      @out
@in:
    LDX      WV_NBUF
    CPX      #BUF_SIZE
    BCS      @out
    LDA      WV_K
    STA      BUF_Y,X
    TYA
    STA      BUF_T,X
    LDA      WV_N
    STA      BUF_A,X
    LDA      WV_LO
    STA      BUF_X,X
    LDA      WV_SHI
    STA      BUF_H,X
    LDA      WV_FLAG
    STA      BUF_F,X
    INC      WV_NBUF
@out:
    RTS

; Keeps sprite Y of slot X's picture (wide_sx, x WV_SHI:WV_SLO): its place from the object's.
pic_keep:
    LDA      WV_CN,X
    CMP      #PIC_SIZE
    BCS      @done
    STA      WV_K
    TXA
    ASL      A
    ASL      A
    ASL      A
    CLC
    ADC      WV_K
    STX      WV_N
    TAX
    LDA      WV_SLO
    SEC
    SBC      WV_X12
    STA      PIC_DX,X
    STY      WV_K
    LDY      WV_OX
    LDA      OAM,Y
    SEC
    SBC      WV_Y13
    STA      PIC_DY,X
    LDA      OAM + 2,Y
    STA      PIC_A,X
    LDY      WV_K
    LDA      ($24),Y
    ORA      $10
    STA      PIC_T,X
    LDX      WV_N
    INC      WV_CN,X
@done:
    RTS

wide_lspawn:
    JSR      hold_in                ; (a state made without the pack)
    LDA      WV_HSP
    BEQ      :+
    JMP      @game
:
    TYA
    LSR      A
    STA      WV_LE
    LDA      #$FF
    STA      WV_LS
    LDA      #$00
    STA      WV_LF                  ; (0: none hidden yet)
    LDX      #$09
@find:
    LDA      #$00
    STA      WV_HID,X
    LDA      WV_MSP,X
    BEQ      @next
    SEC
    SBC      #$01
    CMP      OBJ_ID,X
    BNE      @next
    INC      WV_HID,X               ; made ahead: hidden
    INC      WV_LF
    CMP      WV_LE
    BNE      :+
    STX      WV_LS
:   JSR      slot_live
    EOR      #$FF
    AND      ALIVE_LO,Y
    STA      ALIVE_LO,Y
@next:
    DEX
    BPL      @find
    LDA      WV_LF
    BEQ      @gy
    LDX      WV_LS
    BMI      :+
    JSR      col_save
    LDA      OBJ_FLAGS,X
    STA      SN_MISC
    LDA      #$FF
    STA      OBJ_ID,X
:   LDA      #$00                   ; will the spawn make it? (a slot free, the entry not made
    STA      WV_WS                  ; already, not done: the game's own tests)
    JSR      first_free
    STX      WV_FF
    TXA
    BMI      @nows
    LDA      WV_LE
    JSR      find_id
    BEQ      @nows
    LDX      WV_LE
    LDA      $0100,X
    BNE      @nows
    INC      WV_WS
    LDX      WV_LS                  ; then the slots it writes hold the original's leftovers: the
    BMI      :+                     ; entry's own, and one made ahead it takes for it
    JSR      left_load
:   LDX      WV_FF
    LDA      WV_HID,X
    BEQ      @nows
    CPX      WV_LS
    BEQ      @nows
    JSR      left_load
@nows:
    TSX                             ; the spawn's return (its caller's): through spawn_end
    LDA      $0101,X
    CLC
    ADC      #$01
    STA      WV_LRL
    LDA      $0102,X
    ADC      #$00
    STA      WV_LRH
    LDA      #<(spawn_end - 1)
    STA      $0101,X
    LDA      #>(spawn_end - 1)
    STA      $0102,X
@gy:
    LDA      WV_LE
    ASL      A
    TAY
@game:
    LDA      #1                     ; the site's JMP 3 the LDA abs's first 3: its last read
    STA      WIDE_CHARGE
    LDA      ALIVE_LO
    JMP      LSPAWN_ON
.ifdef BETA
LSPAWN_ON       = $9AD6         ; bank 0: the spawn's CMP (the hook's site + 3)
.else
LSPAWN_ON       = $9ACF
.endif

spawn_end:                          ; (the callers' JMP next: no register kept)
    LDY      #$FF
    LDA      WV_WS
    BEQ      :+
    LDA      WV_LE
    JSR      find_id
:   STY      WV_LF                  ; ($FF: not made)
    LDX      WV_LS
    BMI      @hid
    TYA
    BPL      @made
    JSR      col_load               ; not made: the hack's object back
    LDA      WV_LE
    STA      OBJ_ID,X
    BPL      @hid
@made:
    LDA      WIDE_OPTIONS           ; margin_freeze: the game's fresh object, as the original's
    AND      #OPT_FREEZE            ; (an enemy woken at the band, held ahead of the game's spawn,
    BNE      :+                     ; drops what it did there)
    LDA      WV_SLEEP,X
    BNE      :+
    LDA      SN_MISC                ; awake: its columns in the new slot
    STA      OBJ_FLAGS,Y
    TYA
    TAX
    JSR      col_load
    LDX      WV_LS
:   JSR      slot_clear             ; the original's now
    STA      WV_HID,X
@hid:
    LDX      #$09
@slot:
    LDA      WV_HID,X
    BEQ      @nslot
    CPX      WV_LF
    BNE      @back
    JSR      slot_clear             ; its slot taken by the game: dropped, made again later
    LDA      #$01
    STA      WV_PEND
    BNE      @nslot
@back:
    JSR      slot_live
    ORA      ALIVE_LO,Y
    STA      ALIVE_LO,Y
@nslot:
    DEX
    BPL      @slot
    JMP      (WV_LRL)

; The leftovers of a free slot (brief item 27): the columns ($0300-$04F0) and $015A of a slot
; the hack is about to take for an enemy made ahead, which the original's free slot keeps from its
; last object (a child's setup writes only some of them). Kept in the slot's shadow block (unused
; while the slot holds an enemy made ahead: SH_OK cleared), put back when the slot is given back.
LEFT_OK         = 41            ; in the shadow block: 1 the leftovers kept
WV_L0           = EXT + $262    ; $00/$01 through the copies
WV_L1           = EXT + $263
WV_LX           = EXT + $264
WV_SPX          = EXT + $265    ; X and Y at the sprite build's end
WV_SPY          = EXT + $266
WV_RX           = EXT + $267    ; X and Y after the game's shots and hit test
WV_RY           = EXT + $268
WV_WS           = EXT + $269    ; 1: the game's spawn makes the entry
WV_FF           = EXT + $26A    ; the slot it takes
; $00:$01 to slot X's shadow block ($00/$01 kept in WV_L0/WV_L1).
left_ptr:
    LDA      $00
    STA      WV_L0
    LDA      $01
    STA      WV_L1
    STX      WV_LX
    TXA
    LSR      A
    LSR      A
    CLC
    ADC      #>SH_BASE
    STA      $01
    TXA
    AND      #$03
    LSR      A
    ROR      A
    ROR      A
    STA      $00
    RTS
left_back:
    LDA      WV_L0
    STA      $00
    LDA      WV_L1
    STA      $01
    LDX      WV_LX
    RTS
; Slot X's leftovers kept (X kept, A and Y used).
left_save:
    JSR      left_ptr
    LDY      #$00
:   LDA      $0300,X
    STA      ($00),Y
    LDA      $0400,X
    PHA
    TYA
    ORA      #$10
    TAY
    PLA
    STA      ($00),Y
    TYA
    AND      #$0F
    TAY
    TXA
    CLC
    ADC      #$10
    TAX
    INY
    CPY      #$10
    BNE      :-
    LDX      WV_LX
    LDA      OBJ_FLAGS,X
    LDY      #SH_FLAGS
    STA      ($00),Y
    LDA      #$00
    LDY      #SH_OK
    STA      ($00),Y
    LDA      #$01
    LDY      #LEFT_OK
    STA      ($00),Y
    JMP      left_back
; Slot X given back: its leftovers put in again (when kept), the marks cleared (X kept).
left_load:
    JSR      left_ptr
    LDY      #LEFT_OK
    LDA      ($00),Y
    BEQ      @done
    LDA      #$00
    STA      ($00),Y
    LDY      #$00
:   LDA      ($00),Y
    STA      $0300,X
    TYA
    ORA      #$10
    TAY
    LDA      ($00),Y
    STA      $0400,X
    TYA
    AND      #$0F
    TAY
    TXA
    CLC
    ADC      #$10
    TAX
    INY
    CPY      #$10
    BNE      :-
    LDX      WV_LX
    LDY      #SH_FLAGS
    LDA      ($00),Y
    STA      OBJ_FLAGS,X
@done:
    JMP      left_back
; Slot X's leftovers forgotten (the slot now the original's object's).
left_drop:
    JSR      left_ptr
    LDA      #$00
    LDY      #LEFT_OK
    STA      ($00),Y
    JMP      left_back

; The slot the list's spawn takes ($9AC8: the first free of 0-7, else of 8-9), in X ($FF: none).
first_free:
    LDX      #$00
    LDA      ALIVE_LO
:   LSR      A
    BCC      @done
    INX
    CPX      #$08
    BNE      :-
    LDA      ALIVE_HI
:   LSR      A
    BCC      @done
    INX
    CPX      #$0A
    BNE      :-
    LDX      #$FF
@done:
    RTS

res_end:


; ---------------------------------------------------------------------------------------------
; No slowdown (the component no_slowdown): the NMI's STA $9B / STX $9C ($E2DE, every NMI, before
; the frame's settings of margin_enemies, which then leave the overclock alone): nearly a frame
; more of CPU time (overclock 255), the margin asked for, the game's two stores.
.ifdef JAPAN
; The Japanese build: its NMI starts the FME-7's IRQ counter of CPU cycles ($E31F-$E346) right
; after these stores, so the hook goes to its tail instead ($E3C1, in place of the JSR $E40A after
; $E3BF's LDX #$18, the NMI's way on that a branch reaches; every NMI, finished frame or not: the
; JSR's 6 cycles the site's JMP 3 and its charges): the counter starts on the game's cycle
; and the status split stays at the original's place. A and Y kept.
wide_clock:
    JSR      hold_in                ; (a state made without the pack)
    LDX      #$FF
    STX      WIDE_OVERCLOCK
    LDX      #MAX_MARGIN
    STX      WIDE_REQ
    PHA                             ; the site's JMP 3 the JSR's three reads: its two writes,
    LDA      #$82                   ; its last read
    STA      WIDE_CHARGEI
    LDA      #1
    STA      WIDE_CHARGE
    PLA
    TAX
    LDA      #>(NMI_RET - 1)        ; the JSR's return, as the game's
    PHA
    LDA      #<(NMI_RET - 1)
    PHA
    TXA
    LDX      #$18
    JMP      NMI_TAIL
NMI_RET         = $E3C4         ; after the game's JSR $E40A
NMI_TAIL        = $E40A         ; the NMI's bank set for the sound
.else
wide_clock:
    JSR      hold_in                ; (a state made without the pack)
    STA      $9B
    STX      $9C
    LDA      #$FF
    STA      WIDE_OVERCLOCK
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    LDA      #2                     ; the site's JMP 3 the game's STA zp 3; its STX zp's two reads
    STA      WIDE_CHARGEI           ; and its write
    LDA      #1
    STA      WIDE_CHARGEW
    LDA      $9B
    JMP      CLOCK_ON
.ifdef EUROPE
CLOCK_ON        = $E2D6         ; the NMI's next (the hook's site + 4)
.elseif .defined(BETA)
CLOCK_ON        = $E251
.else
CLOCK_ON        = $E2E2
.endif
.endif

; Smooth scrolling (the component smooth_scroll): the main loop's wait for the frame ($C83C, in
; place of JSR $C2FB), the frame's work done: the scroll the next picture is drawn at, as the NMI
; will write it ($FD across with its screen $C6, the fix $DC25 makes; $FC down in the screen $C9
; of 240 pixels), with the render camera's fractions ($C8, $CB). In play only ($CD 0: not the
; map, a stage's end, the game over).
CAM_X_FRAC      = $C8
CAM_Y_SCREEN    = $C9
CAM_Y           = $CA
CAM_Y_FRAC      = $CB
SCROLL_Y        = $FC
GAME_STATE      = $CD           ; 0 in play; $80-$85 the map, a stage cleared, the game over...
wide_smooth:
    JSR      hold_in                ; (a state made without the pack)
    LDA      #$00
    STA      REPORT
    LDA      GAME_STATE
    BNE      @done
    LDY      CAM_X_SCREEN
    LDA      SCROLL_X
    BNE      :+
    BIT      CAM_X
    BPL      :+
    INY
:   STA      REPORT + 1
    STY      REPORT + 2
    LDA      CAM_X_FRAC
    STA      REPORT + 3
    LDA      SCROLL_Y               ; y = $C9 x 240 + $FC
    STA      REPORT + 4
    LDA      #$00
    STA      REPORT + 5
    TXA
    PHA
    LDX      CAM_Y_SCREEN
    BEQ      @y
:   LDA      REPORT + 4
    CLC
    ADC      #$F0
    STA      REPORT + 4
    BCC      :+
    INC      REPORT + 5
:   DEX
    BNE      :--
@y:
    PLA
    TAX
    LDA      CAM_Y_FRAC
    STA      REPORT + 6
    LDA      #$0F                   ; x, its fraction, y, its fraction
    STA      REPORT
@done:
    JMP      GAME_WAIT

; Level select (the component level_select): the main loop's test of Select held ($C924, in
; place of LDA $F7 / AND #$20; the game copies it to $A8 bit 0, which nothing reads). Select
; pressed in play (its own edge, from the held pad: the last frame's kept) ends the stage the
; game's own way: the state $82 a boss's end sets (bank 12 $81AA), the stage's fade and the
; next stage. Not while Gizmo is hurt or dying ($A8 bits 7 and 5) nor out of play ($CD).
PAD_HELD        = $F7           ; the buttons held (A $80, B $40, Select $20, Start $10)
PAD_SELECT      = $20
PLAY_FLAGS      = $A8           ; bit 7: hurt, bit 5: dying
STAGE_CLEARED   = $82
WV_SEL          = EXT + $232    ; Select held the last frame
wide_level:
    JSR      hold_in                ; (a state made without the pack)
    LDA      PAD_HELD
    AND      #PAD_SELECT
    BEQ      @up
    LDA      WV_SEL
    BNE      @held
    LDA      #$01
    STA      WV_SEL
    LDA      GAME_STATE
    BNE      @held
    LDA      PLAY_FLAGS
    AND      #$A0
    BNE      @held
    LDA      #STAGE_CLEARED
    STA      GAME_STATE
@held:
    LDA      #2                     ; the site's JMP 3 the game's LDA zp 3; its AND # 2
    STA      WIDE_CHARGE
    LDA      PAD_HELD
    AND      #PAD_SELECT
    JMP      LEVEL_ON
@up:
    STA      WV_SEL
    BEQ      @held
.ifdef EUROPE
LEVEL_ON        = $C91C         ; the main loop's next (the hook's site + 4)
.elseif .defined(BETA)
LEVEL_ON        = $C8DD
.elseif .defined(JAPAN)
LEVEL_ON        = $C949
.else
LEVEL_ON        = $C928
.endif

; ---------------------------------------------------------------------------------------------
; Enemies in the margins (the component margin_enemies: none of this is there with the option
; off). The game keeps an object's x on 16 bits in the world ($0300 high, $0310 low) and its y
; in screens of 240 ($0320, $0330). Its list of a stage's objects is read at the screen's edges:
; an entry is made when its 32-pixel column comes in at the left or right edge, or its row at
; the top or bottom, the camera's window [$11, $10] across, [$13, $12] down (bank 0 $9915, the
; spawn $9AC8). The objects are kept a screen past each side ($DC21: high byte -1, 0 or 1) and
; drawn only from 128 pixels left of the screen to its right edge; the shots and the collisions
; take only the objects on the screen ($015A bit 7 clear, 8-bit screen coordinates: bank 10
; $9D6C).
;
; The hack leaves the game's window and its own spawns as they are, and makes, at each move of
; the window, the entries of the margins' columns (OM pixels each side) whose row is on the
; screen (wide_spawn). It draws the objects that fall in a margin (wide_vis, wide_sx), their
; sprites put after the screen's in the page (wide_spr_end), their high bytes in WIDE_SPRHI.
; $015A stays the game's: an object in a margin acts as the original's off the screen, and
; neither shots nor Gizmo can touch it there.

OPT_ENEMIES     = $01           ; bit 0: margin_enemies
OPT_NO_SLOWDOWN = $04           ; bit 2: no_slowdown
OPT_FREEZE      = $20           ; bit 5: margin_freeze
OPT_TINT        = $40           ; bit 6: margin_freeze_tint
OPT_ATTACKS     = $80           ; bit 7: gizmo_attacks_4_3
OPT_EDGE        = $01           ; bit 8 (high byte): margin_edge_spawns
OPT_RESERVE     = $02           ; bit 9 (high byte): margin_reserve
OPT_SLOTLESS    = $04           ; bit 10 (high byte): margin_freeze_slotless

.ifndef OM_MAX
OM_MAX          = 160           ; the objects are kept within a screen of each side ($DC21); a
.endif                          ; margin spawn at OM + 32 stays inside it
.ifndef RES_KEEP
RES_KEEP        = 2             ; slots a margin's spawn leaves free for the game's own (a test
.endif                          ; build sets 10: every margin spawn waits)

; Hack RAM.
WV_OM           = EXT + $200    ; the objects' margin of the frame (0: the game's results)
WV_BUILT        = EXT + $202    ; frames since the last sprite build of the play loop
WV_LO           = EXT + $203    ; scratch
WV_HI           = EXT + $204
WV_DCSLOT       = EXT + $205    ; the slot whose place $DC21 worked out last ($FF: none)
WV_XHI          = EXT + $206    ; its x on the screen: high byte, low byte, its y
WV_X12          = EXT + $207
WV_Y13          = EXT + $208
WV_OFF          = EXT + $209    ; a sprite's offset across
WV_SLO          = EXT + $20A    ; a sprite's x on 16 bits
WV_SHI          = EXT + $20B
WV_NBUF         = EXT + $20C    ; the margins' sprites of this build
WV_ROT          = EXT + $20D    ; the first of them put in the page, turned each frame
WV_APP0         = EXT + $20E    ; the page's place of the first put, how many
WV_APPN         = EXT + $20F
WV_APPY         = EXT + $210    ; that sprite's y, tile, x (to see the page built again)
WV_APPT         = EXT + $211
WV_APPX         = EXT + $212
WV_KL           = EXT + $213    ; the wide window's keys of the last scan: left, right, top
WV_KR           = EXT + $214
WV_KT           = EXT + $215
WV_PEND         = EXT + $216    ; a margin entry waits for a slot: scan again next frame
WV_WL           = EXT + $217    ; the wide window: left, right keys
WV_WR           = EXT + $218
WV_I            = EXT + $219    ; the scan's entry (x 2)
WV_TINT         = EXT + $21A    ; the sprite drawn greyed
WV_K            = EXT + $21B    ; scratch
WV_N            = EXT + $21C
WV_FLAG         = EXT + $21D    ; the flags of a margin sprite
WV_DIRTY        = EXT + $21E    ; high bytes set in the page
WV_ANCH         = EXT + $227    ; an anchor set by $DC21 for the slot WV_DCSLOT
WV_OX           = EXT + $21F    ; the place in the page of the sprite drawn
WV_MSP          = EXT + $330    ; per slot: the list entry + 1 of an object made ahead
WV_SLEEP        = EXT + $300    ; per slot: the list entry + 1 of an asleep enemy, 0 awake
WV_CAPT         = EXT + $310    ; per slot: 1 its picture being kept this frame, 2 kept
WV_CN           = EXT + $320    ; per slot: its picture's sprites
BUF_Y           = EXT + $400    ; the margins' sprites of the build (BUF_SIZE)
BUF_T           = EXT + $440
BUF_A           = EXT + $480
BUF_X           = EXT + $4C0
BUF_H           = EXT + $500
BUF_F           = EXT + $540
BUF_SIZE        = 64
PIC_DX          = EXT + $600    ; per slot (10) 8 sprites of its kept picture: x and y from its
PIC_DY          = EXT + $650    ; place, tile, attributes
PIC_T           = EXT + $6A0
PIC_A           = EXT + $6F0
PIC_SIZE        = 8

; The frame's settings (the NMI's LDA $F0 / BPL $E33D, at $E2E4, reached by every NMI): the
; margin asked for, the objects' margin of the frame, the CPU time; then the game's test, the
; NMI's work skipped on a frame the main loop did not finish (its PLA / PLA and the game's path).
wide_nmi:
    JSR      hold_in                ; (a state made without the pack)
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    LDA      WIDE_OPTIONS
    AND      #OPT_ENEMIES
    BEQ      @om
    LDA      WIDE_HOST
    CMP      #OM_MAX
    BCC      @om
    LDA      #OM_MAX
@om:
    STA      WV_OM
    LDA      WIDE_OPTIONS           ; without no_slowdown (its own 255), no overclock: the hack
    AND      #OPT_NO_SLOWDOWN       ; costs the game no time
    BNE      @game
    STA      WIDE_OVERCLOCK
@game:
    LDA      WV_BUILT
    BMI      :+
    INC      WV_BUILT
:   LDA      $F0                    ; the site's JMP 3 the game's LDA zp 3; its BPL charged
    BMI      :+
.if .defined(JAPAN) .or .defined(BETA)
    LDA      #3                     ; BPL taken 3
.else
    LDA      #4                     ; BPL taken 4 (to another page, $E33D)
.endif
    STA      WIDE_CHARGE
    JMP      NMI_SKIP
:   LDA      #2                     ; BPL 2
    STA      WIDE_CHARGE
    JMP      NMI_ON

; The sprite build's start (the main loop's JSR $C920 at $C81A): the high bytes kept per page,
; the page's cleared, no margin sprite yet, then the game's call.
wide_spr_start:
    JSR      hold_in                ; (a state made without the pack)
    JSR      owe_pay
    LDA      #TIMELESS | $20
    STA      WIDE_LAYOUT
    LDA      #>OAM
    STA      WIDE_PAGE
    LDA      #$00
    STA      WV_NBUF
    STA      WV_BUILT
    STA      WV_DIRTY
    STA      WV_APPN
    STA      WV_ANCH
    JMP      SPR_START

; The sprite build's end (the main loop's JSR $C108 at $C829): the margins' sprites put in the
; page's places the screen's left, each with its high byte (and its grey flag), from a first
; one turned each frame so that a full page drops other ones each frame; then the game's end.
wide_spr_end:
    JSR      hold_in                ; (a state made without the pack)
    STX      WV_SPX                 ; X and Y kept for the game's fill (its BPL out keeps
    STY      WV_SPY                 ; them: the NMI's $9C, $9D in the wait)
    LDX      OAM_NEXT
    STX      WV_APP0
    LDA      WV_NBUF
    BEQ      @none0
.ifndef BETA
    BIT      OAM_ROOM               ; no room left: the game's BPL out
    BPL      @none0
.endif
.ifndef JAPAN
    CPX      #$00                   ; the game's BEQ out (the Japanese build's BEQ goes on: it
    BNE      @some                  ; fills the whole page)
@none0:
    JMP      @none
.else
    JMP      @some
@none0:
    JMP      @none
.endif
@some:
    INC      WV_ROT
    LDA      WV_ROT
    CMP      WV_NBUF
    BCC      :+
    LDA      #$00
    STA      WV_ROT
:   PHA
.ifndef BETA
    LDA      #3                     ; the fill's start, its instructions charged one by one: BIT zp
    STA      WIDE_CHARGE            ; 3, BPL 2 (not the beta's)
    LDA      #2
    STA      WIDE_CHARGE
.endif
    LDA      #3                     ; LDX zp 3, BEQ 2 (the Japanese build's taken on X = 0: 3),
    STA      WIDE_CHARGE            ; LDA # 2
.ifdef JAPAN
    CPX      #$00
    BEQ      :+
.endif
    LDA      #2
:   STA      WIDE_CHARGE
    LDA      #2
    STA      WIDE_CHARGE
    PLA
    TAY
    LDA      WV_NBUF
    STA      WV_N
@put:
    LDA      #4                     ; the fill's turn this place no longer takes ($C112-$C119),
    STA      WIDE_CHARGEI           ; charged by its instructions (STA abs,X 4 reads and a write,
    LDA      #1                     ; INX 2 x 4), an interrupt then taken where the original
    STA      WIDE_CHARGEW           ; takes it
    LDA      #2
    STA      WIDE_CHARGE
    STA      WIDE_CHARGE
    STA      WIDE_CHARGE
    STA      WIDE_CHARGE
    LDA      BUF_Y,Y
    STA      OAM,X
    LDA      BUF_T,Y
    STA      OAM + 1,X
    LDA      BUF_A,Y
    STA      OAM + 2,X
    LDA      BUF_X,Y
    STA      OAM + 3,X
    LDA      BUF_H,Y
    STA      WIDE_SPRHI,X
    LDA      BUF_F,Y
    STA      WIDE_SPRHI + 1,X
    INC      WV_APPN
    INY
    CPY      WV_NBUF
    BCC      :+
    LDY      #$00
:   INX
    INX
    INX
    INX
    BEQ      @full                  ; the page's last place taken
    LDA      #3                     ; BNE taken 3
    STA      WIDE_CHARGE
    DEC      WV_N
    BNE      @put
    JSR      @marks
    LDY      WV_SPY
    LDA      #$F4                   ; the game's fill goes on from the next place
    JMP      FILL_LOOP
@full:
    LDA      #2                     ; BNE 2: the game's RTS
    STA      WIDE_CHARGE
    JSR      @marks
    LDX      #$00
    LDY      WV_SPY
    LDA      #$F4
    JMP      FILL_END
@none:
    LDA      #$01                   ; a play build counted: the wait counts no other loop's frame
    STA      WV_PB
    LDX      WV_SPX
    LDY      WV_SPY
    JMP      SPR_FILL
@marks:
    STX      WV_SPX
    LDA      #$01
    STA      WV_DIRTY
    STA      WV_PB
    LDX      WV_APP0                ; the first put, to see the page built again
    LDA      OAM,X
    STA      WV_APPY
    LDA      OAM + 1,X
    STA      WV_APPT
    LDA      OAM + 3,X
    STA      WV_APPX
    LDX      WV_SPX
    RTS
.ifdef BETA
FILL_LOOP       = $C10E         ; the fill's STA $0200,X and its RTS
FILL_END        = $C115
.else
FILL_LOOP       = $C112
FILL_END        = $C11B
.endif

; The frame's wait (the game's LDA $F0 / ORA #$80 at $C2FB, every loop's): when no play frame
; built the page since the last wait and another loop rewrote the margins' sprites (a menu, a cut
; scene, a stage's start), their high bytes are cleared, as the screen's would show them.
wide_wait:
    JSR      hold_in                ; (a state made without the pack)
    JSR      owe_pay
    LDA      #$00
    STA      WV_ANCH
    LDA      WV_PB                  ; a play build since the last wait (an NMI may have come
    BNE      @game                  ; between it and this wait: a frame running late)
    LDA      WV_BUILT
    BEQ      @game
    LDA      WV_DIRTY
    BEQ      @game
    TXA                             ; (X kept)
    PHA
    LDX      WV_APP0
    LDA      OAM,X
    CMP      WV_APPY
    BNE      @clear
    LDA      OAM + 1,X
    CMP      WV_APPT
    BNE      @clear
    LDA      OAM + 3,X
    CMP      WV_APPX
    BEQ      @same
@clear:
    LDA      #>OAM
    STA      WIDE_PAGE
    LDA      #$00
    STA      WV_DIRTY
@same:
    PLA
    TAX
@game:
    LDA      #$00
    STA      WV_PB
    LDA      $F0                    ; the site's JMP 3 the game's LDA zp 3; its ORA # 2 charged
    ORA      #$80
    PHP
    PHA
    LDA      #2
    STA      WIDE_CHARGE
    PLA
    PLP
    JMP      GAME_WAIT + 4

; An object's place on the screen ($DC21's end, in place of LDA $20 / RTS): with an objects'
; margin, the object of the loop's slot is drawn (A = 0) when its x on 16 bits is within the
; margins plus 32 pixels and its y is the game's; its x kept for its sprites (wide_sx). Without
; one, or another object's place, the game's result. The zone reads $14 and $20 before it charges
; the RTS (the instruction's end, where an interrupt may come): as the original reads them before
; its RTS, whatever an interrupt taken there writes. (The NMI's paths write neither: its own code,
; $C05F, $C186 and the sound engine, 8 KiB bank 8 at $8000; nor did any interrupt in 400 frames of
; play, every write of $14 and $20 watched. The IRQ's $9C00, cut scenes only, was not read.)
wide_vis:
    JSR      hold_in                ; (a state made without the pack)
    LDA      WV_OM
    BEQ      @fast
    CPX      SLOT
    BEQ      :+
@fast:
    LDY      $14                    ; Y as $DC21 leaves it
    LDA      $20
    CHARGE   6                      ; the game's RTS, after the zone's reads of $14 and $20
    RTS
:
    LDA      $13                    ; its y on the screen
    STA      WV_Y13
    LDY      CAM_X_SCREEN           ; the x less the scroll, as $DC25 works it out
    LDA      SCROLL_X
    BNE      :+
    BIT      CAM_X
    BPL      :+
    INY
:   STY      WV_HI
    LDA      OBJ_X,X
    SEC
    SBC      SCROLL_X
    STA      WV_X12
    LDA      OBJ_XHI,X
    SBC      WV_HI
    STA      WV_XHI
    STA      WV_EHI,X               ; kept for the zone's pairs (pair_hit)
    LDY      #$00
    LDA      $14
    BNE      :+
    INY
:   TYA
    STA      WV_EY,X                ; on the screen's height
    LDA      WV_XHI
    BNE      @off
    LDA      WV_X12                 ; on the screen: its sprites made 16-bit (an anchor) only
    CMP      #$40                   ; near an edge, where they may cross it; the game's own
    BCC      @anchor                ; test is exact for the others
    CMP      #$C0
    BCC      @game
@anchor:
    STX      WV_DCSLOT
    LDA      #$01
    STA      WV_ANCH
    LDY      $14                    ; Y as $DC21 leaves it
    LDA      $20
    CHARGE   6                      ; the game's RTS, after the zone's reads of $14 and $20
    RTS
@off:
    STX      WV_DCSLOT
    LDA      #$01
    STA      WV_ANCH
    LDA      $14                    ; the game's y test: below the screen by half a screen
    AND      $13
    BMI      @game
    LDA      WV_XHI
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @game
    LDA      WV_X12                 ; left: x >= -32 - OM
    CLC
    ADC      WV_OM
    BCS      @drawn
    ADC      #$20
    BCS      @drawn
    BCC      @game
@right:
    LDA      WV_OM                  ; right: x - 256 < OM + 32
    CLC
    ADC      #$20
    BCS      @drawn
    CMP      WV_X12
    BCC      @game
    BEQ      @game
@drawn:
    LDA      $20
    BEQ      @zero                  ; the original draws it too
    LDA      WV_HELD                ; a handler run held already (made ahead, or a margin
    ORA      WV_MJ                  ; draw's span): drawn
    BNE      @zero
    LDY      $14
    CHARGE   6                      ; the game's RTS (the span's join charges the branch)
    JMP      margin_draw
@zero:
    LDY      $14
    LDA      #$00
    CHARGE   6                      ; the game's RTS, after the zone's reads of $14 and $20
    RTS
@game:
    LDY      $14                    ; Y as $DC21 leaves it
    LDA      $20
    CHARGE   6                      ; the game's RTS, after the zone's reads of $14 and $20
    RTS




; ---------------------------------------------------------------------------------------------
; Asleep enemies (margin_freeze, margin_freeze_tint). An entry made in a margin by the hack (the
; original makes it later, at the screen's edge, or never when its row comes in off the screen)
; runs its handler for its first frame (its picture kept, pic_keep), then sleeps: its handler is
; not run, it does not move, its kept picture is drawn (greyed with the tint), and $DC21 still
; removes it past a screen off the side. It wakes when it reaches the game's band of spawns, the
; 32 pixels past the screen's edges, as the original makes it there.

; The object loop's call of a slot's handler ($E0F6, in place of LDY $0380,X / LDA $E163,Y).
wide_ai:
    JSR      hold_in                ; (a state made without the pack)
    LDA      #$00
    STA      WV_ANCH
    LDA      WV_SLEEP,X
    BEQ      @run1
    SEC
    SBC      #$01
    CMP      OBJ_ID,X
    BNE      @awake1                ; the slot holds something else
    LDA      WV_MSP,X               ; the original has it (the game made it): awake, its own
    BEQ      @awake1                ; handler run in game time
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BNE      @lb779                 ; the option turned off: awake
@awake1:
    JMP      @awake
@run1:
    JMP      @run
@lb779:
    LDA      WV_CAPT,X
    CMP      #$01
    BNE      :+
    LDA      #$02                   ; its first frame: run, its picture kept (pic_keep)
    STA      WV_CAPT,X
    LDA      #$00
    STA      WV_CN,X
    BEQ      @run1
:   CMP      #$02
    BNE      :+
    LDA      WV_CN,X                ; run until it has drawn itself once
    BEQ      @run
    LDA      #$03                   ; asleep from now on, back at the state the game's spawn made
    STA      WV_CAPT,X              ; (its picture kept): still where the original's spawn will
    JSR      sp_load                ; make it, nothing to jump at the hand-over
:   LDA      WV_OM
    BEQ      @awake
    JSR      zp_save                ; (its scratch put back after)
    LDX      SLOT
    HOLD_ON                         ; the game's place of an enemy it does not have
    JSR      OBJ_POS                ; its place; removed past the screen's side ($DED0)
    HOLD_OFF
    STA      WV_K
    JSR      zp_load
    LDX      SLOT
    LDA      OBJ_ID,X
    CMP      #$FF
    BNE      @here
    JSR      left_load              ; removed: as the original's free slot holds it
    JMP      @skip
@here:
    LDA      WV_ANCH
    BNE      :+
    LDA      WV_K                   ; no anchor: in the screen's middle (awake), or above or
    BEQ      @awake                 ; below it (asleep, not drawn)
    BNE      @slept
:   LDA      WV_XHI                 ; asleep until the game's own spawn of its entry hands it
    BNE      @asleep                ; over (spawn_end: the game's fresh object, where it stands);
    JMP      @awake                 ; on the screen without one (an entry the game did not make
@asleep:                            ; in the band): awake
    JSR      pic_draw
    LDA      WIDE_OPTIONS_HI        ; slotless: kept as a record, its slot given back
    AND      #OPT_SLOTLESS
    BEQ      @slept
    JSR      p1_reckeep
@slept:                             ; an enemy made ahead, which the original does not have:
@skip:                              ; a free slot's turn (BNE 2 / BEQ 3; BNE taken 3 and the
    JSR      debt1                  ; site's JMP 3)
    JMP      OBJ_NEXT               ; the handler not run: on to the next slot
@awake:
    LDA      #$00
    STA      WV_SLEEP,X
@run:
    LDA      #$00
    STA      WV_AHEAD
    LDA      WV_MSP,X
    BEQ      :+
    JSR      ahead_time
:   LDA      WV_INH                 ; the loop's bank kept once ($E6, the object loop's)
    BNE      @inh
    LDA      BANK_8000
    STA      WV_E6
    INC      WV_INH
@inh:
    LDY      $0380,X
    LDA      OBJ_HANDLER,Y
    STA      WV_K                   ; the handler's bank, for an NMI that lands in it
    STA      BANK_8000
    BIT      WV_AHEAD
    BMI      :+
    LDA      #1                     ; the site's JMP 3 the LDY abs,X's first 3: its last read,
    STA      WIDE_CHARGE            ; then the LDA abs,Y's 4 (5 across a page)
    TYA
    CLC
    ADC      #<OBJ_HANDLER
    LDA      #4
    ADC      #0
    STA      WIDE_CHARGE
    LDY      $0380,X
    LDA      OBJ_HANDLER,Y
    JMP      AI_CALL
:   LDA      #$02                   ; made ahead: its whole handler run held until the loop's next
    STA      WIDE_CHARGE            ; slot (to its JSR there, wide_next); the original's free
    TXA                             ; (the game's zero page, the random number with it, put back
    PHA                             ; at its end: the handler's scratch is not the original's)
    JSR      zp_save
    PLA
    TAX
    LDA      #$01                   ; slot's turn there (BNE 2 / BEQ 3, BIT / BPL 6 or 5) for the
    STA      WIDE_HOLD              ; BNE taken 3 and the site's JSR 6 (and, backwards, the NOP 2
    STA      WV_HELD                ; less wide_next's BPL): 2 more
    LDA      WV_K
    JMP      AI_CALL

; The game's object loop switches each handler's bank in ($C726) but leaves $E6, the bank the
; NMI puts back at $8000 after its sound ($E3B2), at the loop's own: an NMI landing in a handler
; (a frame running late) returns into the wrong bank. The original's late frames land in bank 10
; (its heavy work), the hack's elsewhere: wide_ai puts the handler's bank in $E6 for its time,
; the loop's two ends ($E0E3, $E0F0) put the loop's back before they read it.
WV_E6           = EXT + $238    ; the object loop's $E6
WV_INH          = EXT + $239    ; 1: $E6 holds a handler's bank
WV_PB           = EXT + $23A    ; 1: the play loop's build counted since the last wait
.ifdef BETA
BANK_SET        = $C73A         ; A to the bank at $8000
LOOP_BANKS      = $C67E         ; the object loop's end, forwards: the shots' bank call
LOOP_HEARTS     = $C282
.else
BANK_SET        = $C726
LOOP_BANKS      = $C66A
LOOP_HEARTS     = $C2A0
.endif
wide_loop_back:
    JSR      hold_in                ; (a state made without the pack)
    CHARGE   3                      ; LDA zp / JMP 6; the site's JMP 3
    JSR      e6_back
    LDA      BANK_8000
    JMP      BANK_SET
wide_loop_fwd:
    JSR      hold_in                ; (a state made without the pack)
    JSR      e6_back
    LDA      #$82                   ; the site's JMP 3 the JSR's three reads; its two writes and
    STA      WIDE_CHARGEI           ; its last read, then the shots' bank call in game time
    LDA      #1
    STA      WIDE_CHARGE
    JSR      LOOP_BANKS
    LDA      #3                     ; the game's JMP 3
    STA      WIDE_CHARGE
    JMP      LOOP_HEARTS
; A game-made object drawn only for the margins (wide_vis: the original finds it off the screen
; and its handler takes the branch after JSR $DC21 that skips the drawing). The handler's
; drawing branch runs held (its animation, its sprite bank $E2+group, the draw, the touch test
; left out by wide_touch), the margins' sprites kept, up to the loop's next slot ($E0D9,
; wide_next). There the game's state is put back as it was after $DC21 (the zero page, the
; slot's columns, $015A, the list entries and the live slots, the stack above), and the game
; goes on from the original's branch target in game time, the branch's own cycles charged: the
; original's path, its state and its time, exactly.
WV_MJ           = EXT + $23F    ; 1: a margin draw's span held, its join waiting
WV_JL           = EXT + $248    ; the join (the original's branch target)
WV_JH           = EXT + $249
WV_JC           = EXT + $24A    ; the original's branch cycles (BNE taken 3/4, BEQ 2 and JMP 3)
WV_JSP          = EXT + $24B    ; the stack pointer at the join
WV_JX           = EXT + $24C    ; X and Y at the join
WV_JY           = EXT + $24D
SN_ZP           = EXT + $A00    ; the zero page
SN_COL          = EXT + $B00    ; slot X's columns $0300-$04F0
SN_ID           = EXT + $B20    ; the slots' list entries $0370-$037F
SN_STK          = EXT + $B30    ; 32 bytes above the join's stack pointer
SN_MISC         = EXT + $B50    ; $015A,X, $0589, $058A
margin_draw:
    STY      WV_JY
    TSX                             ; the caller's JSR $DC21 return: the branch after it
    LDA      $0101,X
    STA      WV_LO
    LDA      $0102,X
    STA      WV_HI
    INX
    INX
    STX      WV_JSP
    JSR      zp_save                ; the zero page (its two first bytes used as a pointer)
    LDA      WV_LO                  ; the return address + 1: the branch's opcode
    CLC
    ADC      #$01
    STA      $00
    LDA      WV_HI
    ADC      #$00
    STA      $01
    LDY      #$00
    LDA      ($00),Y
    CMP      #$D0                   ; BNE: the target
    BNE      @beq
    LDA      $00                    ; the next instruction: opcode + 2
    CLC
    ADC      #$02
    STA      WV_JL
    LDA      $01
    ADC      #$00
    STA      WV_JH
    STA      WV_JC
    INY
    LDA      ($00),Y                ; plus the offset, signed
    LDX      #$00
    CMP      #$80
    BCC      :+
    DEX
:   CLC
    ADC      WV_JL
    STA      WV_JL
    TXA
    ADC      WV_JH
    STA      WV_JH
    LDY      #$03                   ; 3 cycles, 4 when the target is on another page
    CMP      WV_JC
    BEQ      :+
    LDY      #$04
:   STY      WV_JC
    JMP      @found
@beq:
    CMP      #$F0                   ; BEQ +3 over JMP abs: the JMP's target, 2 + 3 cycles
    BNE      @none
:
    INY
    LDA      ($00),Y
    CMP      #$03
    BNE      @none
:   INY
    LDA      ($00),Y
    CMP      #$4C
    BNE      @none
:
    INY
    LDA      ($00),Y
    STA      WV_JL
    INY
    LDA      ($00),Y
    STA      WV_JH
    LDA      #$05
    STA      WV_JC
@found:
    JSR      zp01_back
    LDX      SLOT
    STX      WV_JX
    JSR      col_save               ; slot X's columns
    LDX      #$0F
:   LDA      OBJ_ID,X
    STA      SN_ID,X
    DEX
    BPL      :-
    LDX      WV_JSP
    LDY      #$00
:   INX
    LDA      $0100,X
    STA      SN_STK,Y
    INY
    CPY      #$20
    BNE      :-
    LDX      WV_JX
    LDA      $015A,X
    STA      SN_MISC
    LDA      $0589
    STA      SN_MISC + 1
    LDA      $058A
    STA      SN_MISC + 2
    JSR      sh_load                ; the drawing's own fields of the last frames
    LDA      #$01
    STA      WV_MJ
    STA      WIDE_HOLD              ; the drawing branch held
    LDY      WV_JY
    LDA      #$00
    RTS
@none:
    JSR      zp01_back
    LDX      SLOT
    LDA      $20
    RTS

; The loop's next slot reached by a margin draw's held span: the game's state put back, the
; original's branch charged, on from its target in game time.
margin_join:
    JSR      sh_keep
    LDA      BANK_8000              ; the handler's bank, if the span switched it
    CMP      SN_ZP + BANK_8000
    BEQ      :+
    LDA      SN_ZP + BANK_8000
    JSR      BANK_SET
:   JSR      zp_load
    LDX      WV_JX
    JSR      col_load
    LDX      #$0F
:   LDA      SN_ID,X
    STA      OBJ_ID,X
    DEX
    BPL      :-
    LDX      WV_JSP
    LDY      #$00
:   INX
    LDA      SN_STK,Y
    STA      $0100,X
    INY
    CPY      #$20
    BNE      :-
    LDX      WV_JX
    LDA      SN_MISC
    STA      $015A,X
    LDA      SN_MISC + 1
    STA      $0589
    LDA      SN_MISC + 2
    STA      $058A
    LDX      WV_JSP
    TXS
    LDA      #$00
    STA      WV_MJ
    STA      WIDE_HOLD
    LDA      WV_JC
    STA      WIDE_CHARGE
    LDX      WV_JX
    LDY      WV_JY
    LDA      $20
    JMP      (WV_JL)

; The drawing branch's own fields. What the held branch changes in the slot's columns (but its
; place, $0300-$0330, its entry and its class, $0370-$0380) and in $015A,X (its animation's
; frame and timer, its sprite group's state) is kept for the slot in a shadow, and the next
; frame's held branch starts from it: the enemy animates in the margins as the game animates it,
; while the game's own state stays the original's (put back at the join). A shadow is the
; slot's entry's, from this frame or the last (a lag frame keeps $F1).
SH_BASE         = EXT + $C00    ; 64 bytes a slot: 32 columns, $015A, 5 bytes of marks, entry, frame
SH_FLAGS        = 32
SH_MARKS        = 33
SH_ID           = 38
SH_FRAME        = 39
SH_OK           = 40
WV_SI           = EXT + $250    ; the column
WV_SX           = EXT + $251    ; the column's offset from $0300
WV_AH2          = EXT + $252    ; the hit list's slot: an enemy made ahead
; $00:$01 to slot WV_JX's shadow.
sh_ptr:
    LDA      WV_JX
    LSR      A
    LSR      A
    CLC
    ADC      #>SH_BASE
    STA      $01
    LDA      WV_JX
    AND      #$03
    ASL      A
    ASL      A
    ASL      A
    ASL      A
    ASL      A
    ASL      A
    STA      $00
    RTS
; Z clear when column WV_SI is one of the drawing's (not the place, the entry, the class).
sh_column:
    LDA      WV_SI
    CMP      #$04
    BCC      @no
    CMP      #$07
    BEQ      @no
    CMP      #$08
    BEQ      @no
    LDA      #$01
    RTS
@no:
    LDA      #$00
    RTS
; Y = the mark's byte of WV_SI, A = its bit.
sh_mark:
    LDA      WV_SI
    JSR      bit_of
    PHA
    LDA      WV_SI
    LSR      A
    LSR      A
    LSR      A
    CLC
    ADC      #SH_MARKS
    TAY
    PLA
    RTS
; At the join (the game's state still the held branch's): the changed fields kept.
sh_keep:
    JSR      sh_ptr
    LDX      WV_JX
    LDY      #SH_ID                 ; another entry, or an old shadow: started anew
    LDA      ($00),Y
    CMP      OBJ_ID,X
    BNE      @new
    LDY      #SH_OK
    LDA      ($00),Y
    BEQ      @new
    JSR      sh_recent
    BEQ      @keep
@new:
    LDA      #$00
    LDY      #SH_MARKS
:   STA      ($00),Y
    INY
    CPY      #SH_MARKS + 5
    BNE      :-
@keep:
    LDA      #$00
    STA      WV_SI
    LDA      WV_JX
    STA      WV_SX
@col:
    JSR      sh_column
    BEQ      @next
    LDX      WV_SX
    JSR      col_rd
    LDY      WV_SI
    STA      ($00),Y
    CMP      SN_COL,Y
    BEQ      @next
    JSR      sh_mark
    ORA      ($00),Y
    STA      ($00),Y
@next:
    LDA      WV_SX
    CLC
    ADC      #$10
    STA      WV_SX
    INC      WV_SI
    LDA      WV_SI
    CMP      #$20
    BNE      @col
    LDX      WV_JX                  ; $015A,X
    LDY      #SH_FLAGS
    LDA      OBJ_FLAGS,X
    STA      ($00),Y
    CMP      SN_MISC
    BEQ      :+
    LDA      #SH_FLAGS
    STA      WV_SI
    JSR      sh_mark
    ORA      ($00),Y
    STA      ($00),Y
:   LDX      WV_JX
    LDY      #SH_ID
    LDA      OBJ_ID,X
    STA      ($00),Y
    LDY      #SH_FRAME
    LDA      $F1
    STA      ($00),Y
    LDY      #SH_OK
    LDA      #$01
    STA      ($00),Y
    RTS
; Z set when the shadow's frame is $F1 or the one before.
sh_recent:
    LDY      #SH_FRAME
    LDA      $F1
    SEC
    SBC      ($00),Y
    BEQ      :+
    CMP      #$01
:   RTS
; At the span's start (the game's state kept in SN_*): the kept fields put in for the held
; branch; $00:$01 back.
sh_load:
    JSR      sh_ptr
    LDX      WV_JX
    LDY      #SH_OK
    LDA      ($00),Y
    BEQ      @done
    LDY      #SH_ID
    LDA      ($00),Y
    CMP      OBJ_ID,X
    BNE      @done
    JSR      sh_recent
    BNE      @done
    LDA      #$00
    STA      WV_SI
    LDA      WV_JX
    STA      WV_SX
@col:
    JSR      sh_column
    BEQ      @next
    JSR      sh_mark
    AND      ($00),Y
    BEQ      @next
    LDY      WV_SI
    LDA      ($00),Y
    LDX      WV_SX
    JSR      col_wr
@next:
    LDA      WV_SX
    CLC
    ADC      #$10
    STA      WV_SX
    INC      WV_SI
    LDA      WV_SI
    CMP      #$20
    BNE      @col
    LDA      #SH_FLAGS
    STA      WV_SI
    JSR      sh_mark
    AND      ($00),Y
    BEQ      @done
    LDY      #SH_FLAGS
    LDA      ($00),Y
    LDX      WV_JX
    STA      OBJ_FLAGS,X
@done:
    JSR      zp01_back
    LDX      WV_JX
    RTS

; The touch test with Gizmo ($DCFB, in place of LDA $14 / ORA $15): left out in a margin
; draw's held span (the original does not test an object it finds off the screen).
wide_touch:
    JSR      hold_in                ; (a state made without the pack)
    PHA
    LDA      WV_MJ
    BEQ      :+
    PLA                             ; back to $DCFB's caller
    RTS
:   PLA
    LDA      $14                    ; the site's JMP 3 the game's LDA zp 3; its ORA zp 3 charged
    ORA      $15
    PHP
    PHA
    LDA      #3
    STA      WIDE_CHARGE
    PLA
    PLP
    JMP      TOUCH_ON
.ifdef EUROPE
TOUCH_ON        = $DCF3         ; the touch test's branch (the hook's site + 4)
.elseif .defined(BETA)
TOUCH_ON        = $DC8F
.elseif .defined(JAPAN)
TOUCH_ON        = $DD42
.else
TOUCH_ON        = $DCFF
.endif

; The loop's next slot ($E0D9, in place of BIT $CF / BPL, every slot's turn's end): the hold of
; a handler run ahead dropped, then the game's direction test.
wide_next:
    JSR      hold_in                ; (a state made without the pack)
    LDA      WV_MJ
    BEQ      :+
    JMP      margin_join
:   LDA      WV_HELD
    BEQ      :+
    LDX      SLOT                   ; its slot freed by the game ($DED0): as the original's
    LDA      OBJ_ID,X
    CMP      #$FF
    BNE      @kept
    JSR      left_load
@kept:
    JSR      zp_load
    LDA      #$00
    STA      WIDE_HOLD
    STA      WV_HELD
:   BIT      LOOP_DIR              ; the site's JMP 3 the game's BIT zp 3; its BPL charged
    BPL      @fwd
    LDA      #2                     ; BPL 2, on to the slot's turn
    STA      WIDE_CHARGE
    JMP      OBJ_NEXT + 4
@fwd:
    LDA      #3                     ; BPL taken 3 (its target on the same page)
    STA      WIDE_CHARGE
    JMP      LOOP_FWD_STEP
e6_back:
    LDA      WV_INH
    BEQ      :+
    LDA      WV_E6
    STA      BANK_8000
    LDA      #$00
    STA      WV_INH
:   RTS

; Slot X, made ahead by the hack, runs its handler held (wide_ai) until the game's own spawn of
; its entry, where the original makes it (wide_lspawn).
ahead_time:
    SEC
    SBC      #$01
    CMP      OBJ_ID,X
    BNE      @gone                  ; the slot holds something else
    LDA      #$80
    STA      WV_AHEAD
    RTS
@gone:
    LDA      #$00
    STA      WV_MSP,X
    RTS


; Draws slot X's kept picture at its place (WV_XHI:WV_X12, WV_Y13) into the margins' sprites.
pic_draw:
    JSR      tint_flag
      LDA      WV_CN,X
    BEQ      @done
    STA      WV_I
    TXA
    ASL      A
    ASL      A
    ASL      A
    TAX
@sprite:
    LDA      #$00
    STA      WV_HI
    LDA      PIC_DX,X
    BPL      :+
    DEC      WV_HI
:   CLC
    ADC      WV_X12
    STA      WV_LO
    LDA      WV_HI
    ADC      WV_XHI
    STA      WV_SHI
    LDA      PIC_DY,X
    CLC
    ADC      WV_Y13
    CMP      #$F0
    BCS      @next                  ; past the screen's bottom
    STA      WV_K
    LDA      PIC_A,X
    STA      WV_N
    LDY      PIC_T,X
    STX      WV_TINT
    JSR      buf_put
    LDX      WV_TINT
@next:
    INX
    DEC      WV_I
    BNE      @sprite
@done:
    LDX      SLOT
    RTS

; ---------------------------------------------------------------------------------------------
; The margins' spawns (bank 0 $9953, in place of LDA $D2 / BIT $D4: the window's keys made,
; before the game's test of a move of its window). When the wide window (the game's plus OM
; each side, in keys of 32 pixels) has moved since the last scan, or an entry waits for a slot,
; the entries of its margins' columns whose row is on the screen are made by the game's spawn
; (its slot, its copy of the entry, its test of an entry made already or done): the list is
; sorted across, so they are the ones just before the game's first and just after its last.
; With margin_reserve a margin's spawn leaves RES_KEEP slots free for the game's own, and waits.
; Then the game's two instructions, their flags kept for its branches.
wide_spawn:
    JSR      hold_in                ; (a state made without the pack)
    JSR      p1_recframe
    LDA      WV_OM
    BEQ      @game
    CLC                             ; k: OM in keys, a whole number of 32-pixel columns
    ADC      #$1F
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    AND      #$FE
    STA      WV_K
    LDA      WIN_LEFT
    SEC
    SBC      WV_K
    BCS      :+
    LDA      #$00
:   STA      WV_WL
    LDA      WIN_RIGHT
    CLC
    ADC      WV_K
    BCC      :+
    LDA      #$FF
:   STA      WV_WR
    LDA      WV_PEND
    BNE      @scan
    LDA      WV_WL
    CMP      WV_KL
    BNE      @scan
    LDA      WV_WR
    CMP      WV_KR
    BNE      @scan
    LDA      WIN_TOP
    CMP      WV_KT
    BEQ      @game
@scan:
    LDA      WV_WL
    STA      WV_KL
    LDA      WV_WR
    STA      WV_KR
    LDA      WIN_TOP
    STA      WV_KT
    LDA      #$00
    STA      WV_PEND
    JSR      p1_scan
@game:
    LDA      $D2                    ; the game's two instructions, read first; the site's JMP 3
    BIT      $D4                    ; its LDA zp 3, the BIT zp 3 charged
    PHP
    PHA
    LDA      #3
    STA      WIDE_CHARGE
    PLA
    PLP
    JMP      SPAWN_ON
.ifdef BETA
SPAWN_ON        = $995E         ; bank 0: the window's test (the hook's site + 4)
.else
SPAWN_ON        = $9957
.endif



; The game's spawn of list entry Y / 2 (bank 0 $9ACC, its LDA $0589 after $9AC8's LDA # / STA $1C:
; the first instruction replaced 4 cycles, not the LDA #'s 2), the game's
; own (not the hack's margin_scan): it runs as the original's, in game time. The enemies the hack
; made ahead, which the original has not made, are hidden from it (their live bits taken away):
; its test of a full set of slots, its search of a free one and its test of an entry made already
; see the original's slots. The one of this entry (slot s), which the original makes here, has
; its entry taken away too and its columns kept. At the spawn's end (spawn_end, its return taken
; over): the object the game made carries on the hack's (its columns in the new slot; an asleep
; one, still at its list place, keeps the game's fresh one); not made (no slot, done), the hack's
; is put back. An enemy made ahead whose slot the game took for its own is dropped (the margins'
; scan makes it again when a slot is free); the others get their live bits back.
WV_LE           = EXT + $259    ; the entry
WV_LS           = EXT + $25A    ; the hack's slot of it ($FF: none)
WV_LF           = EXT + $25B    ; the slot the game made it in ($FF: not made)
WV_LRL          = EXT + $25C    ; the spawn's return, + 1
WV_LRH          = EXT + $25D
WV_HSP          = EXT + $25E    ; 1: the hack's own spawns (margin_scan)
WV_OWE          = EXT + $25F    ; cycles hold_in owes
WV_R9E          = EXT + $260    ; the game's random number through a held handler
WV_R9F          = EXT + $261
WV_HID          = EXT + $370    ; per slot: 1 hidden from the game's spawn





; ---------------------------------------------------------------------------------------------
; Slotless sleepers (margin_freeze_slotless). An asleep enemy gives its slot back: its entry, its
; place in the world and its kept picture go in a record (REC_SIZE of them), the slot freed as the
; game frees one ($DED0). Each frame (wide_spawn, after the objects are drawn) a record is drawn
; from its picture; dropped when the game has made its entry, the entry is done ($0100), the
; stage changed or it is past a screen off the side (where $DC21 removes an object); and made
; again by the game's spawn, from its list entry, when it reaches the game's band of spawns.
REC_SIZE        = 8
REC_ID          = EXT + $800    ; the list entry + 1 (0: free)
REC_XL          = EXT + $808    ; its x in the world
REC_XH          = EXT + $810
REC_YH          = EXT + $818    ; its y: screen of 240, pixels
REC_YL          = EXT + $820
REC_CN          = EXT + $828    ; its picture's sprites
REC_CL          = EXT + $830    ; its handler's class
REC_DX          = EXT + $840    ; 8 sprites a record: x and y from its place, tile, attributes
REC_DY          = EXT + $880
REC_T           = EXT + $8C0
REC_A           = EXT + $900
WV_RSTAGE       = EXT + $233    ; the stage of the records ($F2)
WV_RI           = EXT + $234    ; the record being drawn
STAGE           = $F2
WV_RC           = EXT + $236    ; a record's sprites left to draw







; ---------------------------------------------------------------------------------------------
; Gizmo's attacks (gizmo_attacks_4_3). His shots (10, at $0590/$059A in the world, their screen
; x $05B8) are removed as soon as they leave the screen (bank 10 $9CA5) and hit only the enemies
; on the screen, in 8-bit screen coordinates (bank 10 $9D6C). On, the original's. Off, a shot
; leaving the screen into a margin is removed by the game as in the original (its removal in game
; time, its RAM the original's), and the hack keeps a copy of it, a ghost: each frame, after the
; game's own shots ($9573), the ghosts run the game's shot code held ($501F: no game time), in the
; shots' arrays with the game's own shots hidden and put back after, and are drawn in the margins
; (an anchor for their sprites). After the game's hit test ($9D6C) the hack tests, without game
; time (the zone's own code), the pairs the original does not have: the ghosts against every
; enemy, and the game's shots against the awake enemies of the margins (and those made ahead),
; on 16 bits across; a hit does to the enemy what the game's does ($9DF4-$9E26). The game's own
; list and pairs are the original's: its shots and its time are the original's exactly. Gizmo's
; second weapon (the beam held at his place, $96D5: all its parts go when one leaves) keeps none.
WV_SHOTHI       = EXT + $340    ; per shot: its x's high byte on the screen
WV_EHI          = EXT + $350    ; per slot: its x's high byte on the screen ($DC21, wide_vis)
WV_EY           = EXT + $360    ; per slot: 1 on the screen's height
WV_GRUN         = EXT + $253    ; 1: the ghosts' run (held)
WV_GSO          = EXT + $254    ; the pair test of an enemy: 1 with the game's shots too
WV_PS           = EXT + $255    ; the shot of the pair test
WV_PH           = EXT + $256    ; its x on the screen (high, low) and y
WV_PL           = EXT + $257
WV_PY           = EXT + $258
GH_BLK          = EXT + $940    ; the ghosts' copy of the shots' arrays $0590-$05FD (11 of 10)
GH_ON           = EXT + $9B0    ; per shot: 1 a ghost
GH_HI           = EXT + $9BA    ; per shot: the ghost's x's high byte on the screen
GH_W            = EXT + $9C4    ; the ghosts' weapon ($0579)
GH_STG          = EXT + $9C5    ; the ghosts' stage ($F2)
GB_SAVE         = EXT + $740    ; the game's $0579-$05FD through the ghosts' run
SHOT_ARR        = $0590         ; the shots' arrays: 11 of 10, $0590 + 10 x field
SHOT_DIR        = $05CC         ; the shot's direction ($FF: free)
SHOT_FLAGS      = $05F4         ; bit 5: hit (removed at its next turn)
SHOT_SX         = $05B8         ; its x and y on the screen
SHOT_SY         = $05C2
WEAPON          = $0579
WEAPON_BITS     = $057A         ; bits 0-1: shots of each parity alive
FIRE            = $057D         ; bit 7: a shot fired this frame
.ifdef BETA
SHOT_ON         = $9C7E         ; bank 10: the shot on the screen (the hook's site + 8)
SHOT_KILL       = $9CAD         ; bank 10: the shot removed (its routine's way out)
SHOTS_RUN       = $955A         ; bank 10: the shots' turn ($C688)
HITS_RUN        = $9D3D         ; bank 10: the hit test ($C69B)
SHOT_TX         = $9640         ; bank 10: a direction's speed across, pixels and fraction
SHOT_TF         = $9659
HIT_BX          = $C7A1         ; the enemies' boxes: across, below
HIT_BY          = $C7B9
.elseif .defined(JAPAN)
SHOT_ON         = $9CB7
SHOT_KILL       = $9CE6
SHOTS_RUN       = $957D
HITS_RUN        = $9D76
SHOT_TX         = $9663
SHOT_TF         = $967C
HIT_BX          = $C78D
HIT_BY          = $C7A5
.else
SHOT_ON         = $9CAD
SHOT_KILL       = $9CDC
SHOTS_RUN       = $9573
HITS_RUN        = $9D6C
SHOT_TX         = $9659
SHOT_TF         = $9672
HIT_BX          = $C78D
HIT_BY          = $C7A5
.endif





; The shots' turn (bank 10's JSR $9573 in $C66A, the object loop's end either way): the game's,
; in game time; then the ghosts', held, in the game's arrays (the game's shots hidden, its state
; and zero page put back after, but the sprite page's place).
wide_shots:
    JSR      hold_in                ; (a state made without the pack)
    JSR      SHOTS_RUN
    STX      WV_RX                  ; the game's X and Y kept (the caller's code after keeps them)
    STY      WV_RY
    LDX      #$09
:   LDA      GH_ON,X
    BNE      @some
    DEX
    BPL      :-
    BMI      @out
@some:
    JSR      p1_ghosts
@out:
    LDX      WV_RX
    LDY      WV_RY
    RTS


; The hit test (bank 10's JSR $9D6C in $C67D): the game's, in game time; then the pairs the
; original does not have, in the zone's own time (none of the game's).
wide_hits:
    JSR      hold_in                ; (a state made without the pack)
    JSR      HITS_RUN
    STX      WV_RX                  ; the game's X and Y kept
    STY      WV_RY
    JSR      att_wide
    BEQ      :+
    JSR      p1_hits
:   LDX      WV_RX
    LDY      WV_RY
    RTS




; The hit test's list of the enemies (bank 10 $9D77, in place of LDA $015A,Y, its BMI kept): N
; clear to take slot Y. The game's, but an enemy made ahead, which the original has not made:
; not listed (its BEQ taken there, 3, for the BEQ 2, the site's JMP 3 and the BMI taken 3).
wide_hitlist:
    JSR      hold_in                ; (a state made without the pack)
    LDA      WV_MSP,Y
    BEQ      @orig
    SEC
    SBC      #$01
    CMP      OBJ_ID,Y
    BNE      @orig
    LDA      #5                     ; (the BEQ 2, the site's JMP 3 and the BMI taken 3)
    STA      WIDE_DEBT
    LDA      #$FF
    JMP      HITLIST_ON
@orig:
    LDA      #1                     ; the site's JMP 3 the LDA abs,Y's first 3: its last read
    STA      WIDE_CHARGE
    LDA      OBJ_FLAGS,Y
    JMP      HITLIST_ON
.ifdef BETA
HITLIST_ON      = $9D4B         ; bank 10: the hit list's BMI (the hook's site + 3)
.elseif .defined(JAPAN)
HITLIST_ON      = $9D84
.else
HITLIST_ON      = $9D7A
.endif



wide_end:

.segment "PAGE1"
.org $2800

margin_scan:
    INC      WV_HSP
    JSR      zp_save                ; the game's zero page, which the held calls use as scratch
    HOLD_ON
    JSR      LIST_TABLES
    HOLD_OFF
    LDA      LIST_FIRST             ; left: from the game's first entry down
    ASL      A
    STA      WV_I
@left:
    LDA      WV_I
    BEQ      @right_start
    SEC
    SBC      #$02
    STA      WV_I
    TAY
    LDA      (LIST_KEYS),Y
    CMP      WV_WL
    BCC      @right_start           ; past the wide window
    CMP      WIN_LEFT
    BCS      @left                  ; the game's own column
    JSR      margin_entry
    JMP      @left
@right_start:
    LDA      LIST_LAST
    ASL      A
    STA      WV_I
@right:
    LDA      WV_I
    CLC
    ADC      #$02
    STA      WV_I
    LSR      A
    CMP      LIST_SIZE
    BCS      @done
    LDY      WV_I
    LDA      (LIST_KEYS),Y
    CMP      WIN_RIGHT
    BCC      @right
    BEQ      @right                 ; the game's own column
    CMP      WV_WR
    BEQ      :+
    BCS      @done                  ; past the wide window
:   JSR      margin_entry
    JMP      @right
@done:
    JSR      zp_load
    DEC      WV_HSP
    RTS

; Entry WV_I / 2 of the margins: made when its row is on the screen, a slot free (and with the
; reserve, RES_KEEP more), asleep with margin_freeze.
margin_entry:
    LDY      WV_I
    INY
    LDA      (LIST_KEYS),Y          ; its row
    CMP      WIN_TOP
    BCC      @done
@lb1045:
    LDA      WIN_BOTTOM
    CMP      (LIST_KEYS),Y
    BCC      @done
    LDA      WV_I                   ; made already? (the game's test, $9AF1)
    LSR      A
    JSR      find_id
    BEQ      @done
    TAX
    LDA      $0100,X                ; done (the game's own flag)
    BNE      @done
    TXA
    JSR      is_record              ; a slotless sleeper's: there already
    BEQ      @done
    JSR      free_slots
    STX      WV_N
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_RESERVE
    BEQ      :+
    LDA      WV_N
    CMP      #RES_KEEP + 1
    BCC      @wait
:   LDA      WV_N
    BEQ      @wait
    JSR      entry_spawn
    LDX      $1F                    ; the slot it took
    LDA      WV_I
    LSR      A
    CMP      OBJ_ID,X
    BNE      @done
    LDA      OBJ_ID,X               ; made ahead: its handler's time counted until the band
    CLC
    ADC      #$01
    STA      WV_MSP,X
    LDA      #$00
    STA      WV_SLEEP,X
    STA      WV_CN,X
    STA      WV_CAPT,X
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BEQ      @done
    LDA      OBJ_ID,X
    CLC
    ADC      #$01
    STA      WV_SLEEP,X
    LDA      #$01
    STA      WV_CAPT,X
    JSR      sp_save                ; its state as the game's spawn makes it
@done:
    RTS
@wait:
    LDA      #$01
    STA      WV_PEND
    RTS

; The free slots of the list's enemies (0-9), in X.
free_slots:
    LDX      #$00
    LDA      ALIVE_LO
    LDY      #$08
:   LSR      A
    BCS      :+
    INX
:   DEY
    BNE      :--
    LDA      ALIVE_HI
    LSR      A
    BCS      :+
    INX
:   LSR      A
    BCS      :+
    INX
:   RTS

; Is entry A a record? Z set when it is.
is_record:
    CLC
    ADC      #$01
    LDY      #REC_SIZE - 1
:   CMP      REC_ID,Y
    BEQ      :+
    DEY
    BPL      :-
    LDY      #$00                   ; (Z clear: A is never 0)
    CMP      #$00
:   RTS

; Slot X (asleep, its picture kept) made a record; its slot freed. A full set of records: it stays
; asleep in its slot.
rec_keep:
    LDY      #REC_SIZE - 1
:   LDA      REC_ID,Y
    BEQ      @free
    DEY
    BPL      :-
    RTS
@free:
    LDA      WV_SLEEP,X
    STA      REC_ID,Y
    LDA      OBJ_X,X
    STA      REC_XL,Y
    LDA      OBJ_XHI,X
    STA      REC_XH,Y
    LDA      OBJ_YHI,X
    STA      REC_YH,Y
    LDA      OBJ_Y,X
    STA      REC_YL,Y
    LDA      WV_CN,X
    STA      REC_CN,Y
    STA      WV_N
    LDA      $0380,X                ; the class
    STA      REC_CL,Y
    LDA      STAGE
    STA      WV_RSTAGE
    STX      WV_K
    TXA                             ; the picture: slot X's 8 sprites to record Y's
    ASL      A
    ASL      A
    ASL      A
    STA      WV_LO
    TYA
    ASL      A
    ASL      A
    ASL      A
    TAY
    LDX      WV_LO
    LDA      #PIC_SIZE
    STA      WV_N
:   LDA      PIC_DX,X
    STA      REC_DX,Y
    LDA      PIC_DY,X
    STA      REC_DY,Y
    LDA      PIC_T,X
    STA      REC_T,Y
    LDA      PIC_A,X
    STA      REC_A,Y
    INX
    INY
    DEC      WV_N
    BNE      :-
    LDX      WV_K
    JSR      slot_clear
    HOLD_ON                         ; (the game's freeing, of a slot the original keeps)
    JSR      FREE_SLOT              ; the slot freed as the game frees one
    HOLD_OFF
    LDX      WV_K
    JSR      left_load              ; as the original's free slot holds it
    RTS

; Each frame (wide_spawn, bank 0 at $8000): the records drawn, dropped or woken.
rec_frame:
    LDA      STAGE
    CMP      WV_RSTAGE
    BEQ      :+
    STA      WV_RSTAGE
    LDA      #$00                   ; another stage: all dropped
    LDY      #REC_SIZE - 1
@clr:
    STA      REC_ID,Y
    DEY
    BPL      @clr
    RTS
:   LDA      WV_OM
    BNE      :+
:   LDX      #REC_SIZE - 1
@rec:
    STX      WV_RI
    LDA      REC_ID,X
    BEQ      @next
:
    LDA      REC_ID,X               ; the game made it, or it is done: dropped
    SEC
    SBC      #$01
    JSR      find_id
    BEQ      @drop
    TAY
    LDA      $0100,Y
    BNE      @drop
    LDY      CAM_X_SCREEN           ; its x on the screen, as $DC25 works it out
    LDA      SCROLL_X
    BNE      :+
    BIT      CAM_X
    BPL      :+
    INY
:   STY      WV_HI
    LDA      REC_XL,X
    SEC
    SBC      SCROLL_X
    STA      WV_X12
    LDA      REC_XH,X
    SBC      WV_HI
    STA      WV_XHI
    BEQ      @draw
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @drop                  ; a screen off the side: removed
    LDA      WV_X12
    CMP      #$E0
    BCS      @draw
    BCC      @draw
@right:
    LDA      WV_X12
    CMP      #$20
    BCC      @draw
@draw:
    LDA      WV_OM
    BEQ      @next
    JSR      rec_draw
    JMP      @next
@drop:
    LDX      WV_RI
    LDA      #$00
    STA      REC_ID,X
@next:
    LDX      WV_RI
    DEX
    BMI      :+
    JMP      @rec
:   RTS

; Draws record X (its place WV_XHI:WV_X12) when its y is on the screen.
rec_draw:
    LDY      CAM_Y_SCREEN           ; its y on the screen, as $DC5E works it out
    LDA      SCROLL_Y
    BNE      :+
    BIT      CAM_Y
    BPL      :+
    INY
:   STY      WV_HI
    LDA      REC_YH,X
    SEC
    SBC      WV_HI
    STA      WV_HI
    LDA      REC_YL,X
    SEC
    SBC      SCROLL_Y
    BCS      :+
    SBC      #$0F
    DEC      WV_HI
:   STA      WV_Y13
    LDA      WV_HI
    BNE      @done                  ; above or below the screen
    JSR      tint_flag
      LDA      REC_CN,X
    BEQ      @done
    STA      WV_RC
    TXA
    ASL      A
    ASL      A
    ASL      A
    TAX
@sprite:
    LDA      #$00
    STA      WV_HI
    LDA      REC_DX,X
    BPL      :+
    DEC      WV_HI
:   CLC
    ADC      WV_X12
    STA      WV_LO
    LDA      WV_HI
    ADC      WV_XHI
    STA      WV_SHI
    LDA      REC_DY,X
    CLC
    ADC      WV_Y13
    CMP      #$F0
    BCS      :+
    STA      WV_K
    LDA      REC_A,X
    STA      WV_N
    LDY      REC_T,X
    STX      WV_TINT
    JSR      buf_put
    LDX      WV_TINT
:   INX
    DEC      WV_RC
    BNE      @sprite
@done:
    LDX      WV_RI
    RTS

; Shot X, direction Y, leaving the screen into a margin: kept as a ghost, as it was before this
; frame's move across ($9C5B-$9C93 undone: the ghosts' run makes it again).
ghost_keep:
    LDA      WEAPON
    CMP      #$01
    BEQ      @no                    ; the beam: none kept
    CMP      GH_W
    BEQ      :+
    STX      WV_LO
    STA      GH_W                   ; another weapon: the old ghosts dropped
    JSR      ghost_drop
:   STX      WV_LO
    LDA      STAGE
    STA      GH_STG
    JSR      gh_in
    LDA      SHOT_TX,Y
    BMI      @back
    LDA      GH_BLK + $50,X         ; it went right: fraction, pixels and screen less the move
    SEC
    SBC      SHOT_TF,Y
    STA      GH_BLK + $50,X
    LDA      GH_BLK + $0A,X
    SBC      SHOT_TX,Y
    STA      GH_BLK + $0A,X
    BCS      @on
    DEC      GH_BLK,X
    BCC      @on
@back:
    AND      #$7F                   ; it went left: plus the move
    STA      WV_N
    LDA      GH_BLK + $50,X
    CLC
    ADC      SHOT_TF,Y
    STA      GH_BLK + $50,X
    LDA      GH_BLK + $0A,X
    ADC      WV_N
    STA      GH_BLK + $0A,X
    BCC      @on
    INC      GH_BLK,X
@on:
    LDA      #$01
    STA      GH_ON,X
@no:
    RTS

ghost_drop:
    LDA      #$00
    LDX      #$09
:   STA      GH_ON,X
    DEX
    BPL      :-
    LDX      WV_LO
    RTS

; The pairs the original does not have (page 1).
hits_pass:
    LDY      #$09
@enemy:
    LDA      OBJ_ID,Y               ; (a slot of the list's or a child's)
    CMP      #$FF
    BEQ      @next
    LDA      $0390,Y                ; the game's test: not to be hit
    BMI      @next
    LDA      #$00
    STA      WV_GSO
    LDA      OBJ_FLAGS,Y
    BPL      @screen
    LDA      WV_EHI,Y               ; off the screen: an awake enemy of a margin, on the screen's
    BEQ      @next                  ; height
    LDA      WV_EY,Y
    BEQ      @next
    LDA      WV_SLEEP,Y
    BNE      @next
    BEQ      @all
@screen:
    LDA      WV_MSP,Y               ; on the screen: the game's shots test it, but one made ahead
    BEQ      @test                  ; (not in the game's list, wide_hitlist)
    SEC
    SBC      #$01
    CMP      OBJ_ID,Y
    BNE      @test
@all:
    INC      WV_GSO
@test:
    JSR      hits_shots
@next:
    DEY
    BPL      @enemy
@done:
    RTS

; Enemy Y against every shot (WV_GSO 0: the ghosts only).
hits_shots:
    LDX      #$09
@s:
    STX      WV_PS
    LDA      WV_GSO
    BEQ      @g
    LDA      SHOT_DIR,X
    CMP      #$FF
    BEQ      @g
    LDA      #$00                   ; a game's shot (on the screen)
    STA      WV_PH
    LDA      SHOT_SX,X
    STA      WV_PL
    LDA      SHOT_SY,X
    STA      WV_PY
    JSR      pair_hit
    BCC      @g
    LDA      SHOT_FLAGS,X
    ORA      #$20
    STA      SHOT_FLAGS,X
@g:
    LDA      GH_ON,X
    BEQ      @n
    LDA      GH_HI,X
    STA      WV_PH
    LDA      GH_BLK + $28,X
    STA      WV_PL
    LDA      GH_BLK + $32,X
    STA      WV_PY
    JSR      pair_hit
    BCC      @n
    LDA      GH_BLK + $64,X
    ORA      #$20
    STA      GH_BLK + $64,X
@n:
    DEX
    BPL      @s
    RTS

; Enemy Y against the shot at WV_PH:WV_PL, WV_PY (X kept): the game's test ($9DC4-$9DE8) on 16
; bits across; C set on a hit, the enemy hit as the game hits it ($9DF4-$9E26).
pair_hit:
    LDA      WV_PL
    SEC
    SBC      $0450,Y
    STA      WV_K
    LDA      WV_PH
    SBC      WV_EHI,Y
    BEQ      @pos
    CMP      #$FF
    BNE      @far
    LDA      WV_K
    BEQ      @far
    EOR      #$FF
    CLC
    ADC      #$01
    BNE      @dx
@pos:
    LDA      WV_K
@dx:
    STX      WV_N
    LDX      $03E0,Y                ; the enemy's box
    CMP      HIT_BX,X
    BCS      @farx
    LDA      WV_PY
    SEC
    SBC      $0460,Y
    BCS      @below
    CMP      HIT_BY,X
    BCS      @hit
    BCC      @farx
@below:
    CMP      #$0C
    BCS      @farx
@hit:
    LDX      WV_N
    LDA      #$01
    STA      $81
    LDA      #$32
    STA      $80
    LDA      OBJ_FLAGS,Y
    AND      #$F0
    ORA      #$40
    STA      OBJ_FLAGS,Y
    LDA      $0360,Y
    SEC
    SBC      #$01
    STA      $0360,Y
    BPL      :+
    LDA      #$00
    STA      $03D0,Y
    LDA      $03A0,Y
    ORA      #$80
    STA      $03A0,Y
    LDA      #$01
    STA      $81
    LDA      #$21
    STA      $80
:   SEC
    RTS
@farx:
    LDX      WV_N
@far:
    CLC
    RTS

; The ghosts' run (page 1).
ghost_run:
    JSR      att_wide               ; dropped out of play, with the attacks 4:3, another stage
    BEQ      @drop                  ; or weapon
    LDA      GAME_STATE
    BNE      @drop
    LDA      STAGE
    CMP      GH_STG
    BNE      @drop
    LDA      WEAPON
    CMP      GH_W
    BEQ      @run
@drop:
    JSR      ghost_drop
    RTS
@run:
    LDA      #$01
    STA      WIDE_HOLD
    JSR      zp_save
    LDX      #$85                   ; $0579-$05FD
:   LDA      WEAPON - 1,X
    STA      GB_SAVE - 1,X
    DEX
    BNE      :-
    LDA      #$00
    STA      WV_N
    LDX      #$09
@put:
    LDA      #$FF                   ; the game's shot hidden
    STA      SHOT_DIR,X
    LDA      GH_ON,X
    BEQ      @nput
    TXA                             ; the ghost's parity
    AND      #$01
    TAY
    INY
    TYA
    ORA      WV_N
    STA      WV_N
    JSR      gh_out
@nput:
    DEX
    BPL      @put
    LDA      WEAPON_BITS
    AND      #$FC
    ORA      WV_N
    STA      WEAPON_BITS
    LDA      FIRE                   ; no shot fired
    AND      #$7F
    STA      FIRE
    LDA      #$01
    STA      WV_GRUN
    JSR      SHOTS_RUN
    LDA      #$00
    STA      WV_GRUN
    STA      WV_ANCH
    LDX      #$09
@get:
    LDA      GH_ON,X
    BEQ      @nget
    LDA      SHOT_DIR,X
    CMP      #$FF
    BNE      :+
    LDA      #$00                   ; removed by the game's code
    STA      GH_ON,X
    BEQ      @nget
:   LDA      WV_SHOTHI,X
    STA      GH_HI,X
    JSR      gh_in
@nget:
    DEX
    BPL      @get
    LDX      #$85
:   LDA      GB_SAVE - 1,X
    STA      WEAPON - 1,X
    DEX
    BNE      :-
    LDA      OAM_NEXT               ; the zero page put back but the page's place and room
    STA      WV_K
    LDA      OAM_ROOM
    STA      WV_N
    JSR      zp_load
    LDA      WV_K
    STA      OAM_NEXT
    LDA      WV_N
    STA      OAM_ROOM
    LDA      #$00
    STA      WIDE_HOLD
    RTS

; The hack's spawn of entry WV_I / 2 (held), the free slot it takes kept with its leftovers.
entry_spawn:
    JSR      first_free
    STX      WV_N
    JSR      left_save
    LDY      WV_I
    HOLD_ON
    JSR      LIST_SPAWN
    HOLD_OFF
    LDX      WV_N
    LDA      WV_I
    LSR      A
    CMP      OBJ_ID,X
    BEQ      :+
    JSR      left_drop              ; not made there
:   RTS

p1_end:
```

### B. `tools/build.py`

```python
"""Builds the Gremlins 2: The New Batch (USA) widescreen hack pack.

Usage: python -I tools/build.py <Gremlins 2 - The New Batch (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC3 (128 KiB of PRG in 8 KiB banks, PRG
mode 0: the file's bank 14 fixed at $C000, 15 at $E000). A hook's place is written here as an
8 KiB bank of the file and a CPU address, or a CPU address of the fixed banks; the pack counts in
16 KiB banks, of which only the low 14 bits of the address are the offset. Each hook carries the
game's bytes it replaces, checked by Zaxnes before it applies them, with checks of the game's
code the hack relies on. src/wide.s is assembled (ca65 + ld65, run through WSL when not on the
PATH) for $2000: the zone fantome, which Zaxnes shows to instruction fetches from power-on, the
extension unlocked, its registers and RAM at $3000-$3FFF. Nothing goes in the game's free space
and the ROM keeps its size. The margins are the decoder's (Zaxnes, wide_decode/gremlins2.rs).
"""

NAME = 'Gremlins 2: The New Batch (USA) widescreen'
SOURCE_CRC = 0x0ED96F42         # Gremlins 2: The New Batch (USA), data without the header
# Europe: the USA's code everywhere the hack goes, but the fixed bank's from $C900 and from $DA00
# on 12 bytes earlier (its reset 3 bytes later); wide.s assembled with -D EUROPE for its calls.
EUROPE_PLACES = {
    0xE2E4: 0xE2D8, 0xDCA8: 0xDC9C, 0xDCFB: 0xDCEF, 0xE2DE: 0xE2D2, 0xC924: 0xC918,
    0xE3C6: 0xE3C9, 0xE33D: 0xE331, 0xC920: 0xC914, 0xE0D9: 0xE0CD, 0xE163: 0xE157, 0xDED0: 0xDEC4,
    0xE0E3: 0xE0D7, 0xE0F0: 0xE0E4, 0xDEFB: 0xDEEF, 0xC98D: 0xC981,
}
# The hooks whose bytes differ in the Europe build: (USA place) -> (its place, its bytes).
EUROPE_HOOKS = {
    0xFFFC: (0xFFFC, 'c9 e3'),                          # the reset vector, $E3C9
    0xC81A: (0xC81A, '20 14 c9'),                       # JSR $C914
    0xE0F6: (0xE0EA, 'bc 80 03 b9 57 e1'),              # LDY $0380,X / LDA $E157,Y
}
# Japan (Gremlin 2: Shinshu Tanjou, mapper 69, Sunsoft FME-7): the same program, moved, with the
# same RAM. The fixed bank's main loop is 18 bytes later up to $C82C and 33 bytes later from
# $C840 on, $DA00-$E2FF 67 then 59 bytes later (the NMI's FME-7 IRQ writes put its test of a
# finished frame at $E349), bank 10 10 bytes later from $8200 on, bank 0 the same: wide.s
# assembled with -D JAPAN for its calls. Every hooked and checked byte is the USA's but the
# reset vector, the main loop's call, the handler table's address and the NMI's branches.
JAPAN_PLACES = {
    0xDCA8: 0xDCEB, 0xDCFB: 0xDD3E, 0xE2DE: 0xE319, 0xC924: 0xC945, 0xC829: 0xC84A, 0xC83C: 0xC85D,
    0xE3C6: 0xE42A, 0xC920: 0xC941, 0xE0D9: 0xE114, 0xE163: 0xE19E, 0xDED0: 0xDF0B, 0xE0E3: 0xE11E,
    0xE0F0: 0xE12B, 0xDEFB: 0xDF36, 0xC98D: 0xC9AE,
    (10, 0x9CA5): (10, 0x9CAF), (10, 0x9D77): (10, 0x9D81),
    (10, 0x963A): (10, 0x9644), (10, 0x9DA7): (10, 0x9DB1), (10, 0x9DD0): (10, 0x9DDA),
    (10, 0x89E1): (10, 0x89EB), (10, 0x9C5B): (10, 0x9C65),
}
JAPAN_HOOKS = {
    0xFFFC: (0xFFFC, '2a e4'),                          # the reset vector, $E42A
    0xE2E4: (0xE349, 'a5 f0 10 72'),                    # LDA $F0 / BPL $E3BF
    0xC81A: (0xC82C, '20 41 c9'),                       # JSR $C941
    0xE0F6: (0xE131, 'bc 80 03 b9 9e e1'),              # LDY $0380,X / LDA $E19E,Y
    (10, 0x9CDC): ((10, 0x9CE6), '20 4f 9d'),           # checked: JSR $9D4F
    0xE33D: (0xE3BF, 'a2 18 20'),                       # checked: the NMI's way on
    # no_slowdown: the NMI's tail (its JSR $E40A after LDX #$18) in place of its first stores, which the
    # FME-7's IRQ counter of CPU cycles follows: the counter starts on the game's own cycle.
    0xE2DE: (0xE3C1, '20 0a e4'),
    0xC674: (0xC674, '20 7d 95'),                       # JSR $957D: the shots' turn
    0xC687: (0xC687, '20 76 9d'),                       # JSR $9D76: the hit test
}
# The USA beta (DCEC4A59, MMC3): the same program reworked in places. Every place of the hack
# found by its code's context (tools: the scratch betafind.py): the fixed bank's $C000 code, the
# object loop and the NMI moved, bank 10 47 bytes earlier, bank 0 7 later; its own main loop
# (the build's start at $C823, its end $C832, the wait $C835), its sprite draw without the
# page-full flag ($51: the page wraps), its fill without it either; wide.s assembled with -D BETA.
BETA_PLACES = {
    0xE2E4: 0xE253, (0, 0x9953): (0, 0x995A), 0xE0D9: 0xE048, 0xDCFB: 0xDC8B,
    0xDCA8: 0xDC38, 0xC829: 0xC832, 0xC2FB: 0xC2DD, (10, 0x9CA5): (10, 0x9C76),
    (10, 0x9D77): (10, 0x9D48), 0xE2DE: 0xE24D,
    (10, 0x81CA): (10, 0x81CD), (10, 0x89E1): (10, 0x89E6), 0xC924: 0xC8D9,
    0xE3C6: 0xE335, 0xE33D: 0xE2AC, 0xC920: 0xC8D5, 0xE163: 0xE0D2, 0xDED0: 0xDE3F,
    (0, 0x9AA7): (0, 0x9AAE), (0, 0x9ACC): (0, 0x9AD3), (0, 0x9AED): (0, 0x9AF4),
    (0, 0x9B04): (0, 0x9B0B), (10, 0x9DA7): (10, 0x9D78), (10, 0x9DD0): (10, 0x9DA1),
    (10, 0x9C5B): (10, 0x9C2C), 0xDEFB: 0xDE6A, 0xC98D: 0xC942,
}
BETA_HOOKS = {
    0xFFFC: (0xFFFC, '35 e3'),                          # the reset vector, $E335
    0xE0F6: (0xE065, 'bc 80 03 b9 d2 e0'),              # LDY $0380,X / LDA $E0D2,Y
    0xE0E3: (0xE052, 'a5 e6 4c 3a c7'),                 # LDA $E6 / JMP $C73A
    0xE0F0: (0xE05F, '20 7e c6 4c 82 c2'),              # JSR $C67E / JMP $C282
    # The sprite's x test: JMP in place of ADC $12, back to its BMI at $C23F.
    0xC24F: (0xC235, '65 12 9d 03 02 6a 45 15 45 20 30 0b',
             lambda s: jmp(s['wide_sx']) + bytes.fromhex('03 02 6a 45 15 45 20 30 0b')),
    0xC81A: (0xC823, '20 d5 c8'),                       # JSR $C8D5
    0xC83C: (0xC835, '20 dd c2'),                       # JSR $C2DD
    0xC108: (0xC108, 'a6 ef f0'),                       # checked: the fill without $51
    (10, 0x9CDC): ((10, 0x9CAD), '20 16 9d'),           # checked: JSR $9D16
    (10, 0x963A): ((10, 0x9621), '20 ba c1'),           # checked: JSR $C1BA
    0xC674: (0xC688, '20 5a 95'),                       # JSR $955A: the shots' turn
    0xC687: (0xC69B, '20 3d 9d'),                       # JSR $9D3D: the hit test
}
# The builds: (name, region, places moved from the USA's, wide.s defines, hooks of other bytes).
BUILDS = {
    0x0ED96F42: (NAME, 'ntsc', {}, (), {}),
    0x2B20B022: ('Gremlins 2: The New Batch (Europe) widescreen', 'pal', EUROPE_PLACES, ('EUROPE',),
                 EUROPE_HOOKS),
    0x0897021B: ('Gremlin 2: Shinshu Tanjou (Japan) widescreen', 'ntsc', JAPAN_PLACES, ('JAPAN',),
                 JAPAN_HOOKS),
    0xDCEC4A59: ('Gremlins 2: The New Batch (USA) (Beta) widescreen', 'ntsc', BETA_PLACES,
                 ('BETA',), BETA_HOOKS),
}
# The mapper of each build: MMC3 (4) but the Japanese build's Sunsoft FME-7 (69).
BUILD_MAPPERS = {0x0897021B: (69,)}
BUILD = BUILDS[SOURCE_CRC]       # set by main() for the build being made
MAPPERS = (4,)
PRG_BANKS = 8                   # of 16 KiB
FIXED = 0x0F                    # the last 8 KiB bank, at $E000 (the one before it at $C000)

# The widescreen's patches: (place, the game's bytes, the new bytes).
HOOKS = [
    # The reset vector: the margin asked for once, the reset going on on the game's own cycle.
    # Nothing else is in the core: with every option off the hack runs no code.
    (0xFFFC, 'c6 e3', lambda s: bytes([s['wide_boot'] & 0xFF, s['wide_boot'] >> 8])),
]
# The game's code the hack relies on: (place, length).
CHECKS = [(0xE3C6, 0x04), (0xE33D, 0x03), (0xC920, 0x03), (0xC108, 0x03), (0xE0D9, 0x03),
          (0xE163, 0x03), (0xDED0, 0x04), ((0, 0x9AA7), 0x03),
          ((0, 0x9AED), 0x02), ((0, 0x9B04), 0x03), ((10, 0x9CDC), 0x03), ((10, 0x963A), 0x03),
          ((10, 0x9DA7), 0x09), ((10, 0x9DD0), 0x12),
          ((10, 0x9C5B), 0x09)]
# The components: (component, label, label_fr, hooks). margin_enemies is a widescreen option
# applied as a component: its hooks are not there with the option off (the original game).
AIDS = [
    # Enemies in the margins: the NMI's test of a finished frame (the frame's settings), the
    # stage list's window (bank 0), the object loop's call of a handler, an object's place on
    # the screen and the metasprite draw's x test (the fixed bank), the main loop's calls of the
    # sprite build's start and end, the frame's wait. The code reads the asleep, grey, attacks,
    # reserve and slotless options' bits.
    ('margin_enemies', 'Enemies in the margins', 'Ennemis dans les marges', [
        (0xE2E4, 'a5 f0 10 55', lambda s: jmp(s['wide_nmi'])),
        ((0, 0x9953), 'a5 d2 24 d4', lambda s: jmp(s['wide_spawn'])),
        # The list's spawn (its start): an entry made ahead is made by the game there, as the
        # original makes it.
        ((0, 0x9ACC), 'ad 89 05', lambda s: jmp(s['wide_lspawn'])),
        (0xE0F6, 'bc 80 03 b9 63 e1', lambda s: jmp(s['wide_ai'])),
        # The object loop's two ends (backwards, forwards): $E6 put back to the loop's bank, which
        # wide_ai sets to each handler's for an NMI landing in it.
        (0xE0E3, 'a5 e6 4c 26 c7', lambda s: jmp(s['wide_loop_back'])),
        (0xE0F0, '20 6a c6 4c a0 c2', lambda s: jmp(s['wide_loop_fwd'])),
        # The loop's next slot (BIT $CF / BPL): the hold of a handler run ahead dropped.
        (0xE0D9, '24 cf 10 0b', lambda s: jmp(s['wide_next']) + bytes.fromhex('0b')),
        # The touch test with Gizmo (LDA $14 / ORA $15): left out in a margin draw's held span.
        (0xDCFB, 'a5 14 05 15', lambda s: jmp(s['wide_touch'])),
        (0xDCA8, 'a5 20 60', lambda s: jmp(s['wide_vis'])),
        (0xC24F, '65 12 9d 03 02 6a 45 15 45 20 30 0f',
         lambda s: jmp(s['wide_sx']) + bytes.fromhex('03 02 6a 45 15 45 20 30 0f')),
        (0xC81A, '20 20 c9', lambda s: jsr(s['wide_spr_start'])),
        (0xC829, '20 08 c1', lambda s: jsr(s['wide_spr_end'])),
        (0xC2FB, 'a5 f0 09 80', lambda s: jmp(s['wide_wait'])),
        # Gizmo's shots (bank 10): their test of the screen and the hit test's list of enemies
        # (the gizmo_attacks_4_3 bit read by the code).
        ((10, 0x9CA5), 'e5 c6 90 33 29 ff d0 2f', lambda s: jmp(s['wide_shot']) + bytes.fromhex('33 29 ff d0 2f')),
        ((10, 0x9D77), 'b9 5a 01', lambda s: jmp(s['wide_hitlist'])),
        # The shots' turn and the hit test (the fixed bank's calls of bank 10): the ghosts' run
        # and the pairs the original does not have, after the game's.
        (0xC674, '20 73 95', lambda s: jsr(s['wide_shots'])),
        # The game's other loops over the slots: the children's free slot and the flash item's
        # damage to every enemy (an enemy made ahead is a free slot there, as in the original).
        (0xDEFB, 'd9 70 03', lambda s: jmp(s['wide_freeid'])),
        (0xC98D, 'bd 70 03 c9 ff', lambda s: jmp(s['wide_flash'])),
        (0xC687, '20 6c 9d', lambda s: jsr(s['wide_hits'])),
    ]),
    # No slowdown: the NMI's STA $9B / STX $9C, before the frame's settings: the overclock 255.
    ('no_slowdown', 'No slowdown', 'Sans ralentissements', [
        (0xE2DE, '85 9b 86 9c', lambda s: jmp(s['wide_clock'])),
    ]),
    # Smooth scrolling: the main loop's wait for the frame (JSR $C2FB), its scroll final.
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'Défilement lissé (RAM du jeu)', [
        (0xC83C, '20 fb c2', lambda s: jsr(s['wide_smooth'])),
    ]),
    # Invincible, bytes only: the two DEC $AD that take a heart (bank 10: the end of a hit's
    # knock-back, $81CA, which every enemy's touch, shot and hurting floor leads to; the end of a
    # fall into a hole, $89E1) made LDA $AD: Gizmo is knocked back or put back at the hole's
    # edge as before, his hearts kept.
    ('invincible', 'Invincible (hits and falls cost no heart)',
     'Invincible (coups et chutes sans perte de cœur)', [
        ((10, 0x81CA), 'c6 ad', 'a5 ad'),
        ((10, 0x89E1), 'c6 ad', 'a5 ad'),
    ]),
    # Level select: Select in play ends the stage the game's way (src/wide.s wide_level).
    ('level_select', 'Level select (Select in play: next stage)',
     'Choix du niveau (Select en jeu : stage suivant)', [
        (0xC924, 'a5 f7 29 20', lambda s: jmp(s['wide_level'])),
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
    # of page 0 ($1000-$1FFF), page 1 (file $2000, shown at $2800-$2FFF while $500B = $C1).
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
    name, region, moved, defines, other_hooks = BUILD
    extra = list(defines) + [d for d in os.environ.get('WIDE_DEFINES', '').split(',') if d]
    code, sym = assemble(extra)
    # The routines page 1's code and the game's calls from it reach: in the resident 2 KiB.
    assert sym['res_end'] <= 0x2800, f"resident code to ${sym['res_end']:04X}"
    page1 = sym['p1_end'] - 0x2800
    used = 0x2000 + ((page1 + 0xFF) & ~0xFF)
    mappers = BUILD_MAPPERS.get(zlib.crc32(data), MAPPERS)
    result = hackpack.Pack(name, code[:used], region=region, mappers=mappers)

    def hook(group, place, original, new):
        if place in other_hooks:
            place, original, *own = other_hooks[place]
            if own:
                new = own[0]                # this build's own new bytes
        else:
            place = moved.get(place, place)
        original = bytes.fromhex(original)
        new = new_bytes(new, sym)
        new = new + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), place
        at = offset_of(place)
        assert data[at:at + len(original)] == original, f'{place}: not the expected bytes'
        group.hook(*pack_place(place), original, new)

    core = result.component('widescreen').group('core', label='Base', label_fr='Base')
    for place, length in CHECKS:
        if place in other_hooks:
            # A checked place whose bytes differ in this build: they are checked here first.
            place, original, *_ = other_hooks[place]
            at = offset_of(place)
            assert data[at:at + length] == bytes.fromhex(original)[:length], place
            core.check(*pack_place(place), length)
            continue
        core.check(*pack_place(moved.get(place, place)), length)
    for place, original, new in HOOKS:
        hook(core, place, original, new)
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
