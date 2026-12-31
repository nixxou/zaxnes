# Darkwing Duck (USA): the widescreen hack

This document describes completely the modification of *Darkwing Duck (USA)* (Capcom, 1992) that
Zaxnes ships as a built-in hack pack. The appendices hold the new code and the build script, which
writes every hook after checking the bytes it replaces.

Studied from the disassembly in `darkwingduckwide/disasm/zaxnes-local` (`SOURCE.txt`: a local
disassembly rebuilt byte for byte from the USA ROM, SHA-1 `7188D8CE3D8D2A0DCD7B10FBC23A6F84FA9C4161`,
with the corrections it lists: the board is MMC1, not UNROM; the pad bits; `$0340` is the bitmap
of the list entries killed for good).

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Darkwing Duck (USA)*, MMC1 (mapper 1), 128 KiB PRG in 16 KiB banks (bank 7 fixed at `$C000`), 128 KiB CHR-ROM, vertical mirroring |
| Source data (iNES header excluded) | CRC-32 `5DCE2EEA` |
| Other builds | *Darkwing Duck (Europe)*, CRC-32 `66F6A39E`, PAL: the same code at every place the hack uses (bank 1's boss code moved, the sound banks 2 and 3, three PAL timings of the fixed bank `$C71E`, `$C773`-`$C779`, `$FFF0` differ); *Darkwing Duck (World) (The Disney Afternoon Collection)*, CRC-32 `EDC7E8C6`: only bank 2's title text `$808C`-`$809F` differs; *Darkwing Duck (Germany)*, CRC-32 `443FC6CD`, PAL: its fixed bank moved by `$0C` from `$C5F8` to about `$F1E6` (the same as the USA's again from there: `$F5FC`, `$FA4E`, `$FBBD` at the USA's places) and bank 5's draw tables moved (below, "The German build"); its CHR and bank 4's metatiles differ |
| Packs | `darkwingduck-widescreen.zxpk` (NTSC), `darkwingduck-europe-widescreen.zxpk` (PAL), `darkwingduck-afternoon-widescreen.zxpk` (NTSC), `darkwingduck-germany-widescreen.zxpk` (PAL); format 2, mapper 1 |
| Changes | new code in the zone fantome (8 KiB of code at `$2000`-`$3FFF`; the extension's registers and RAM at `$5000`-`$5FFF`), the reset vector, hooks in the fixed bank and in banks 1, 4, 5 and 6; nothing in the game's free space |
| Margin decoder | `rust/crates/zax-nes/src/wide_decode/darkwingduck.rs` |

## 2. The game

- **Banks.** `$FF55` switches the 16 KiB bank at `$8000` (A the bank, kept in `$F1`). The reset
  `$FFE0` is `SEI / INC $FFE1` (the MMC1's reset) `/ CLD / JMP $FE00`.
- **Tasks.** The game runs as tasks: the scheduler waits for one to wake at `$FE92`-`$FEA7` (the
  catalogue's `idle_loop`), a task yields with `$FF06`. The NMI (`$C000`) wakes them (`$90 = $FF`,
  `INC $92`) and skips the OAM DMA and the scroll while `$9A` or `$F0` is set: a lag frame.
- **The play loop** `$C9AC`-`$CAE4`: Select switches the gas, Start pauses (bank 4 `$8F00`);
  Darkwing's state dispatch `$CAFC` (state `$50`, table `$CB5F`/`$CB75`), the camera `$DA70`, the
  stage list's scan (bank 4 `$8090`), the objects' routines (bank 6 `$8000` for the classes below
  `$47`, bank 1 `$8800` for the others), the object draw (bank 5 `$8000`, or its copy bank 4
  `$9800` for some screens) after `JSR $C21E` (the rest of the page hidden), the RNG `$C2DE`, then
  `STA $9A` 0 and the yield.
- **The camera** is x `$FD:$FC`, y `$FB:$FA` (lines 0-239 of a screen). The stage is a grid of
  screens: `$22` the camera's index, `$2E` the grid's width, `$2C` its last column, `($32)` the
  screens' ids and `($34)` their flags (bit 6: joined to the screen on the left, so the camera can
  scroll across).
- **The background.** A screen is 64 bytes at `$7FC0 + 64 id` (bank 0, bank 1 from `$36` 6),
  `row x 8 + column` of 32-pixel blocks; a block is 4 metatiles at `$B6E0 + 4 b` of bank `$36`
  (bank 4 when `$31` = 6 and `$6D` = `$0E`); a metatile's tiles at `$BAE0`/`$BBE0`/`$BCE0`/`$BDE0`, its
  palette in `$BEE0` bits 0-1.
- **Objects.** 16 slots: 0 Darkwing, 1 the gauges (screen coordinates), 2-4 his gas, 5-15 the
  list's enemies and their shots. `$0400` flags (bit 7 shown, set by the draw only on the screen and
  required by every collision; 6 facing right; 5 behind; 4 world coordinates; 3 hidden), `$0420`
  state, `$04C0` flash (a hit), `$04D0` active, `$04E0` class, `$04F0`/`$0500` x, `$0510`/`$0520` y,
  `$0570` hitbox, `$0590` the list entry (`$FF` none). The draw removes an object 16 pixels off the
  screen across (bank 5 `$8096`), and at once in some states (`$13`, `$14`, `$17`-`$19`, `$29`:
  Darkwing's gas among them), or off it up and down.
- **The stage list** (bank 4): pointers `$72`-`$7A` (x, x high, y, y high, kind), window indices
  `$70`/`$71`. `$8040` starts it at the camera, `$8090` scans it as the camera moves, `$80DA` tests
  an entry (on the camera's screen), `$80FC` makes it (the bitmap `$0340` of the entries killed for
  good, no second copy of one alive, a free slot from 15 down to 5 at `$8126`). The kind table
  `$8AB3` (`+$100` with kind bit 6): flags, class, state, hitbox.
- **Distances.** `$F928` (the distance across from Darkwing, 8 bits, 54 callers) and the aim
  `$F93F` (its x part `$F95C`); the gas against an enemy `$FAAE` (its distance `$FB08`), an object
  touching Darkwing `$FB7B`. The walkers' edges: bank 6 `$832D`, `$8352`, `$8486`, `$84AB` (the
  8-bit screen x).
- **Damage.** Every heart lost goes through `$F9C2` (8 callers: touches, shots, hurting tiles,
  each first setting the knock-back state 6 and `$7C`); a fall off the bottom kills in the draw
  (`$50` = 7).
- **Stage clear.** Darkwing's state `$11` (`$D838`, then `$D8D1`): the capture scene, `INC $38`,
  back to the map; the last stage goes to the ending.
- **Pads.** `$14` newly pressed, `$16` held (A `$80`, B `$40`, Select `$20`, Start `$10`).

## 3. The hack

### The margins (the decoder)

The decoder follows the stage's grid: a tile's screen is found by walking the bit-6 joints from
the camera's screen (`reachable`), so a margin past a section's end shows nothing; the world line
nearest the camera's, the left column through the 64-column ring of the nametables. A row is kept
only when at least 28 of its 32 on-screen columns match the PPU's (tile and palette), so a
transition, a door or a scene keeps empty margins. The margin asked is 248 (`wide_boot`, the
reset's only change, below).

### The hack's time: the timeless zone

The whole hack runs in the core's timeless zone (`$5007` bit 6): while the CPU runs the zone's
code the machine is held (the PPU, the APU and the clock wait), so the hack's own work costs the
game no time at all. Each hook gives back exactly the cycles of the game's code it replaces, less
the site's own `JSR`, `JMP` and `NOP`s: a charge (`$501E`, the machine runs that many cycles at
once) when the game's code took longer, a debt (`$5020`, that many cycles of the game's code held
once the zone is left) when the site takes longer. Where the hack runs the game's own instructions
(the sprite loop, the slot search, the distances), it gives back each instruction's cycles in
turn, so that an NMI comes after the same instruction as in the original. With no margin, every
frame's NMI and every return to the idle loop come on the original's very dot (section 5).

- **The sites.** Every hook's site is a `JMP` (3 cycles) or a `JSR` (6) that takes the place of a
  game instruction at least as long: a `JSR` site replaces a `JSR` (the play loop's calls at
  `$CA59`, `$CA6B`, `$CAB8`, `$CACE`, `$CAD8`, `$DE9E`, `$DEA1`), every other site is a `JMP`
  over an instruction of 3 cycles or more, whose first cycles it stands for (`wide_slot` at
  `$8128` and `wide_spawned` at `$818E` replace 3-byte instructions; `$C21E`, `$80DC`,
  `$81AB`/`$999C` and `$8FC4` replace 2-byte, 3-cycle ones, the JMP's third byte over the next
  instruction's first, never a branch target). A `JMP`
  hook ends with a `JMP` back to the game's next instruction, so no hook pushes a return address
  the original does not.
- **Per instruction.** The hook gives back the rest of each instruction in turn: the first
  instruction's last cycles, then each of the others whole. An instruction that ends with a read
  is a charge (`$501E`); one that ends with writes is its reads (`$5024`, the instruction goes on,
  no interrupt at its end) then its writes (`$5023`, which end it): `STA abs,X` 4 + 1, `STA zp`
  2 + 1, `PHA` 2 + 1, `INC zp` 3 + 2. A page crossing is one cycle more of the read (`$5024` 1
  before the read's charge). An interrupt is taken only at the end of a game instruction, as in the
  original.
- **The holds.** `HOLD_ON` / `HOLD_OFF` count their depth (`$5525`); the outermost one saves and
  restores the RNG (`$E4`-`$E7`) and the game's scratch bytes (`$00`-`$13`, `$40`-`$44`, `$4A`:
  the collision test `$EB52`'s), so the game
  code the hack runs held (a spawn in a margin, a hidden object's turn, a picture's draw) never
  moves the game's random numbers, and the game's code after the hold reads what it wrote before
  it; the outermost `HOLD_OFF` hides the objects made in a margin meanwhile.
- **The objects the original keeps off the screen.** The original keeps an object up to 16 pixels
  past the screen's edge without drawing it (its animation still, its screen y not written, never
  removed for its y there). When the hack draws such an object in a margin, it keeps those bytes
  over the draw (screen y, animation frame and timer, and the active and entry bytes, which the
  draw clears at an animation's end) and does not remove it for its y: the game's object is the
  original's to the byte.
- **A frame's first hook** (the frame counter `$92` against the last hook's) clears the holds'
  depth and reads the session's settings again (`wide_settings`): a state saved from another
  session (another margin, other options, or saved inside a hold) starts clean. With no enemies'
  margin the hidden objects are dropped.
- **OAM DMA.** The NMI runs about 57 cycles of the game's code before its `$4014` store, more than
  any debt a hook leaves (26 at most), so no debt runs across the DMA.
- **No branch into a hook.** A scan of every branch, `JMP` and `JSR` target of the four builds'
  banks, and of the split dispatch tables (bank 6 `$825F`/`$82A7`, bank 1 `$8836`/`$88B6`, the fixed
  bank's `$CB5F`/`$CB75`), finds none that lands inside a hook's replaced bytes but on its first.


- `wide_boot` (the reset vector, `$FFFC`): the game's `SEI / INC $FFE1 / CLD`, the margin asked,
  then `$5007` = `$40` (the zone made timeless); 14 cycles before the hold (`LDA # / STA`, `NOP`,
  `BIT zp`, `LDA # / STA`) less the game's `JMP` 3, twice the vblank poll's 7: every wait of the
  reset ends on the game's own cycle.
- `wide_hold_in` (`HOLD_IN`, at every hook's entry): a state made without the pack never ran
  `wide_boot`, so `$5007`'s timeless bit is off when it is loaded; the first hook to run sets it
  and gives back with a debt the 26 cycles that ran before it (its `JSR` and the test). An NMI
  taken in the zone's code counts as game time in the core (its entry is not given back here).
- **The objects the original has removed** (`wide_hide`). The original removes an enemy 16 pixels
  past the screen across (Darkwing's gas at once in some states), at its draw; the hack keeps it
  in the margins. From that draw on its slot is hidden: the four bytes the game reads of an empty
  slot stand in place of its own, kept in the hack's RAM: `$04D0` 0, `$04C0` 0, `$0590` `$FF`, and
  `$0570` as the original has it (0 after the draw's removal, the object's own after the walkers'
  edge removal `$FA9A`, which leaves it; for an object the original never made, what the slot held
  before its spawn: `WV_V70`), so every loop of the game over the slots (the objects' turns, the draw, the touches, the
  gas, the slot search, a child's spawn) sees the original's empty slot and takes the original's
  time, whatever the options (with `margin_freeze` or `margin_freeze_slotless` off the margins'
  objects take slots). An entry made in a margin is hidden as soon as its spawn ends. Its turn is
  the hack's: `wide_think` shows the hidden objects and holds (`$501F`) from the slot's test,
  `wide_ai_done` (bank 6 `$8027`, bank 1 `$8827`, in place of `INC $4D / LDX $4D`) hides them
  again, ends the hold and gives back the original's turn of an empty slot (15 cycles less the
  sites' 8). Its draw is the hack's too (`wide_pictures`, held: the game's own draw of the object,
  every sprite on the second page). It stays the hack's even when it walks back onto the camera's
  screen: the original has no such object there, so it plays and draws held, its slot still the
  original's empty one. When the original makes that list entry again (the game's own scan reaches
  it), the object is handed over to the game at that moment (`wide_hand_save` / `wide_hand_over`):
  the game's spawn runs in real time in the slot the original's search takes (the first free one,
  hidden slots counted free), then, held, the object's 27 columns of slot RAM (`$0400`-`$05A0`) replace the fresh
  spawn's, so the enemy goes on where it was, now the game's, in the original's slot. An asleep
  copy has not moved since its spawn, nor has one woken at the spawn's own place (woken that
  frame on reaching the screen, or one that does not walk): the game's fresh spawn is the
  original's and stays as it is (the copy's held draws wrote its shown flag and counters). An
  awake copy elsewhere within the original's band (16 pixels off the screen) is the game's from
  then on where it stood, so the game no longer makes a second one at the entry's place: from that
  frame the game's state differs from the original's (st2 frame 330). A copy past that band would
  be removed by the game's draw at once and its entry lost: the fresh spawn stays instead. The
  slot the game takes is the game's own from then on (not marked new, no leftovers kept). While
  a hand-over waits, a hidden object moved out of the slot the spawn takes keeps the copy's
  bytes intact (`WV_HBK`). One scan of the game may make several entries: a hand-over keeps its
  entry (`WV_HOE`), only that entry's spawn takes it, and it is done before the scan's next spawn
  (`wide_slot`). When the game's spawn of another
  entry takes the slot of a hidden object, the hidden object moves to a free slot the game's gas
  loop skips while empty (`$0570` bit 6 clear: the game reads that byte of an empty slot), keeping
  that slot's four bytes the game reads ($04C0, $04D0, $0570, $0590); with no such slot it is
  dropped. Either way the slot it leaves gets back the 27 columns the original left there when it
  removed the object (`stale_save` / `stale_load`): the game's spawn sets some of them only, and
  the others are the original's leftovers. A slot the game takes by itself (Darkwing's gas, made in
  its own slots 2-4) drops the hidden object and its kept leftovers. The game's clear of the
  object table (`$C235`, at its scenes' starts; `wide_clear` at its six callers) drops every hidden
  object first, each slot back as the original left it, then clears. The hack's slot search (`wide_slot`) gives back the
  original search's time on the original's slots, and its spawn always takes the original's slot.
- **Darkwing's gas against a hidden enemy** (`wide_hidden_hit`). The game's own gas test of its
  objects' loop (bank 6 `$8032`-`$8138`) skips a hidden slot as the original's empty one (its `$0570` bit 6 as the original has it), so the hack
  runs it at the start of the hidden enemy's held turn, with the hidden objects shown: the flash's
  blink and count, `$FAAE` against the gas' slots, and on a hit the game's damage (the bounce off
  `$81C0`, the hit points by the gas' state, the flash, the gas' end `$F872`, or the explosion with
  its sound). On the camera's screen it always runs (the enemy counts as shown for that test, as the
  game's draw would have marked it); in a margin only with the gas free of 4:3.
- The other game code the hack runs for the margins alone is held as well: the draw of an object
  in a margin, a spawn made there (the list's test and make), the reserve's retries.
- `no_slowdown` is the only overclock (255 lines a play frame); without it `$5006` stays 0.

### The enemies in the margins (`margin_enemies`)

A component: applied only with the option on, so with it off no code of the hack runs in a frame.
M is the host's margin (at most 248, whole tiles); MO the enemies' (M, or 0 with the option off),
MA the gas' (MO, or 0 with `darkwing_attacks_4_3`).

- `wide_build` (`$C21E`, every sprite build's start): the frame's settings, `$5007` = `$46`
  (timeless, sprites free of the extents, the second sprite page), the last build's second-page
  sprites hidden (the whole page at the first build: its RAM is not cleared at power-on).
- `wide_scan` / `wide_scan_start` (`$CA6B`, `$DEA1`, `$DE9E`): the game's own scan (or start) runs
  first, with the original's window and indices `$70`/`$71`, in the original's time; then the
  hack runs the same scan again, held, through the wide window on its own indices (the hidden
  objects shown, so that the game's spawn sees them alive; the stage's start moves them back to the
  first entry in the left margin), and the reserve's retries. `wide_spawn_x` (bank 4 `$80DC`): in
  the game's scan an entry is in the window on the camera's screen as the game says; in the hack's,
  within `[camera - MO, camera + 255 + MO]` clamped to the screens joined to the camera's
  (`wide_window`).
- `wide_slot` (bank 4 `$8128`): on the camera's screen, the game's own try; in a margin, the free
  slot from 15 down, unless the reserve or the slotless sleep keeps it (below).
- `wide_place5` / `wide_place4` (bank 5 `$8042`, bank 4 `$9842`): an object off the screen lives to
  16 pixels past the wide view (the game's removal past that, and up and down as the game does);
  in the margins it is drawn (`DRAW5` / `DRAW4` with bit 7 set for the draw only), bit 7 cleared so
  the game's collisions do not see it. Darkwing, the gauges, and the gas kept to 4:3 take the game's
  own path. Not during the stage's intro (`$50` 9 or `$12`: its sprite tiles are the "GO").
- `wide_sprites` (bank 5 `$81AB`, bank 4 `$999C`): on the screen the game's own sprite loop, the
  same instructions; a sprite it hides past the screen's edge goes to the second page with its high
  byte (1 or `$FF`) when it falls in a margin and the object is a world object. An object drawn in
  a margin has every sprite on the second page (`wide_sprites_all2`). The console's 64 sprites are
  never pushed out.
- `wide_think` (bank 6 `$8008`, bank 1 `$8808`): an asleep enemy's routine is skipped while it is
  off the screen; on the screen, hit, or its slot taken by another entry, it wakes.
- `wide_shot_shown` / `wide_target_shown` / `wide_hit_dx` (`$FAB9`, `$FADF`, `$FB0F`): with MA, the gas
  and an enemy in the wide view count as shown, their distance across in 16 bits (`$FF` past 255).
  Where only the wide view makes one of them shown, the original takes its `BPL` to the next gas
  (`$FAFE`): the rest of the test runs held (`gas_test_held`), the `BPL` charged; only a hit (or
  the enemy's early end, its `$0400` bit 2) leaves the original's way, at the game's `$FB07`.
- `wide_dx` (`$F928`, `$F95C`): the distance across from Darkwing and the aim's side in 16 bits,
  saturated at `$FF` past 255 pixels (the game's own 8-bit result with no margin).
- `wide_edge_*` (bank 6 `$832D`, `$8352`, `$8486`, `$84AB`): a walker's edge is the wide view's,
  on the 16-bit screen x (the gas' edge MA's, Darkwing's and the gauges' the game's). Where the
  object walks on but the original removes it there (`$FA9A`; on the left edges only with
  Darkwing's x past its test, `$835C`/`$84B5`), `wide_edge_gone` charges the original's branch,
  test and removal, hides the slot as the removal leaves it and holds the rest of the turn
  (`wide_ai_done` then gives back only the loop's `INC`/`LDX`).

### Asleep, tint, reserve, slotless

- `margin_freeze`: an entry made in a margin sleeps (`wide_spawned`, bank 4 `$818E`) until it
  reaches the screen or is hit; its picture stays still (its frame and timer kept over the draw).
- `margin_freeze_tint`: the grey flag (`$5401 + 4n` bit 0) on the sprites of an asleep object and
  of a picture.
- `margin_reserve`: a spawn in a margin waits (a record, below) while two enemy slots or fewer are
  free, so the screen's spawns always find one. An entry on the camera's screen always gets the
  game's own try at once: the reserve never delays or loses one.
- `margin_freeze_slotless`: with the freeze, an entry made in a margin takes no slot: it is a
  record drawn as a still picture from the draw's own tables (`wide_picture`: the kind's first state
  in bank 5's or bank 4's state, sprite and offset tables, facing Darkwing as the spawn would, the
  hidden flag honoured). On the camera's screen the record is made the game's way. 8 records.
- The records (`wide_record`, `wide_retry`): a waiting or picture entry out of the window is
  dropped (the list makes it again when it comes back, as the game does).

### The aids

- `no_slowdown` (`$CA59`, the play loop's camera call): overclock 255 each play frame. With it off
  there are no extra lines: the hack's own work is held (above).
- `smooth_scroll` (`$CAD8`, the play loop's RNG call at the end of its frame): x `$FD:$FC`, its fraction
  Darkwing's sub-pixel `$0470` when the camera moved as far as he did, y `$FB x 240 + $FA`.
- `invincible`: `$F9C2` returns at once (`RTS`): no heart is lost; the knock-back its callers set
  stays, and a fall still kills (the label says so).
- `level_select` (bank 4 `$8FC4`, the pause's wait for Start): Select pressed (held now, not at the
  last test; a pause just begun counts it held) sets Darkwing's state `$11` and ends the pause:
  the game's own stage clear (the scene, the stage counted, the map; the last stage, the ending).
  It works the same in a boss room (the boss's capture ends in that state).

### Not here, for this game

- **`margin_edge_spawns`**: the game has no edge generators. Every enemy comes from the stage list
  (bank 4 `$80FC`, called only from the scan `$8090` and the start `$8040`); no code places an object
  at the camera's edge: the only reads of the camera with an addition into an object's x are
  Darkwing's clamp in `$DA70`, and the falling debris of bank 1 `$93D6` is a boss's, placed from the
  boss's own x. Spawns made in the margins are the list's, which the hack already widens.
- **The beta** (`8DB43824`) is a different program (another layout of every bank): not built.

### The German build

The same code built with `-D GERMANY` (`tools/build.py` passes it, with the places moved):
the fixed bank's hooks at their German places (`$CA59` to `$CA65`, whose bytes are `20 7C DA`;
`$CA6B` to `$CA77`, `$CAB8` to `$CAC4`, `$CACE` to `$CADA`, `$CAD8` to `$CAE4`, `$DE9E` to
`$DEAA`, `$DEA1` to `$DEAD`; the table clear's callers `$C95C`, `$D42A`, `$D4E9`, `$D986`, `$DE27`
to `$C968`, `$D436`, `$D4F5`, `$D992`, `$DE33`; the RAM clear's callers `$C812`, `$D47C` to `$C81E`,
`$D488`, all three now `JSR $C844` (`$C5BD` stays); the gas slot search `$CE48` to `$CE54`, its
return `$CE57`; the slot 5 spawn `$D2DE` to `$D2EA`), the camera `$DA7C`, and bank 5's draw tables (states `$B43B`/`$B502`,
sprites `$9B11`/`$9C4B` and `$9C11`/`$9D4B`, offsets `$AE65`/`$AF35`). Banks 1, 4 and 6 and every
other place are the USA's. The decoder reads the stage table at `$DF5C` (the USA's `$DF50`); it
reads the metatiles from PRG, so the German bank 4 and its CHR need nothing more.

## 4. Options and aids

| Option | Key | Bit | Default |
|---|---|---|---|
| Enemies in the margins | `margin_enemies` | 0 | on |
| Enemies asleep in the margins | `margin_freeze` | 5 | off |
| Asleep enemies in grey | `margin_freeze_tint` | 6 | off |
| Darkwing's gas limited to 4:3 | `darkwing_attacks_4_3` | 7 | off |
| Extra room for the margins' enemies | `margin_reserve` | 9 | on |
| Asleep enemies take no slot (pictures until they wake) | `margin_freeze_slotless` | 10 | off |
| No slowdown | `no_slowdown` | 2 | on |
| Smooth scrolling (from game RAM) | `smooth_scroll` | 3 | off |
| Invincible (pits still kill) | `invincible` | 1 | off |
| Level select (pause, then Select: stage cleared) | `level_select` | 4 | off |

## 5. Checks

All with the probe (`probes/`), the USA build unless said. The Darkwing builds are in the
catalogue's `ASKED_AT_RESET` list (`margin_at_reset`): a state made without the pack is loaded with
the margin asked, so its margins and second-page sprites show (below).

- **Parity**: every option off, 6000 frames from power-on with a played script (title, map, the
  sewers walked, jumped and shot through), at margin 0 and at margin 128: RAM and PRG-RAM equal to
  `PATCH=0 OPTS=0` every frame, and every frame's NMI and first return to the idle loop on the
  same scanline and dot. The same at margin 128 for the European, the German and the Afternoon
  builds (their own runs of the script).
- **Margins**: the bridge, the city and the sewers at margin 128 continuous with the centre; the map
  and the transitions empty.
- **Enemies**: the three stages from their start, 900 frames: enemies, items and the van drawn in
  the right margin, asleep pictures (the sewers' drops) in grey.
- **Second page**: entries past the last build's hidden (`$F8`) from the first build on.
- **Gas**: with the 4:3 limit its band is the game's (slot 4 removed at x 257 as in the original,
  frame for frame); without it, the gas flies to 383 pixels, and over 3000 frames of fighting it hit
  enemies in the margins 1 (bridge) and 13 (sewers) times, never with the limit.
- **Spawns**: from each stage's start, 2000 frames of the same script, the original against the
  defaults: no entry lost; the pack's run diverges where an enemy the original removes 16 pixels
  off the screen lives on in the margin (the option's purpose), the frames before match exactly.
- **CPU time, margin 0** (the defaults, no_slowdown off: every component on): from power-on,
  6000 frames (USA, Europe, Germany, Afternoon), and 3000 frames from each stage's start (the
  bridge, the city, the sewers, the heaviest), every frame's NMI and first return to the idle loop
  come on the original's scanline and dot, and the busy frames (`$9A` set at the frame's end) are
  the original's one for one (USA power-on 6, Europe 38, the stages 0, 0, 8). The RAM is the
  original's every frame (stack and `$00`-`$0F` aside) but in the few frames whose end comes
  mid-work (1 of 6000 from power-on, 2 of 3000 in the sewers): there the difference is the stack
  under its pointer (the zone's return addresses) and one OAM byte being written, the frames after
  equal again. The same with `margin_freeze` off (`0C1`).
- **States made without the pack**: the sewers' state made with `PATCH=0`, loaded with the pack
  (defaults, and freeze off), margin 0: every frame's NMI and idle on the original's dot and its
  busy frames one for one over 3000 frames (`HOLD_IN` sets the timeless bit at the first hook);
  at margin 128 the margins and their sprites show (`ASKED_AT_RESET`). A state made with the pack
  loaded with `PATCH=0` plays on.
- **CPU time, margins** (128): from power-on, 6000 frames, `6E1` and `661`: every frame's NMI
  and idle on the original's dot in all four builds (Europe included, through frame 3859 where the
  place test's per-instruction charge matters), the busy frames one for one, and the RAM (with
  the hidden slots' four bytes) the original's at every frame's end but a lone sprite-page byte
  being written in the few frames whose end comes mid-work (USA and Afternoon 3240, Europe 3254, 3830, 3850, 5410, Germany none,
  the same as at margin 0). From the stages' states (3000 frames each; `6E1`, `2E1`, `4E1`, `6C1`,
  `2C1`, `661`), the game's RAM outside the hidden slots, and the hidden slots' four bytes, stays
  the original's up to a real change of the game's state, and on every frame before it the NMI
  and idle are on the original's dot:
  - st0, frame 1051: Darkwing's gas hits a hidden enemy back on the 4:3 screen (its sound `$1D`
    queued, the gas ended): the game plays on differently;
  - st1: none in 3000 frames, at margins 64, 128 and 248 (`6E1`, `2E1`, `4E1`, `661`);
  - st2, frame 330: an awake copy handed over at its own place (item 33).
  With freeze off (`6C1`, `2C1`) the awake enemies in the margins change the game earlier, the
  option's purpose: st1 at margin 128 1061 and at 248 1772 (a margin enemy's own shot sound),
  none at 64; USA, Europe and Afternoon power-on 3126 (a moved copy handed over where it stands);
  Germany 3932 (3717 at margin 64); st0 still first at 1051, st2 at 330. With the gas reaching the margins (`darkwing_attacks_4_3` off, `661`) the gas
  lives past the edge where the original removes it (bank 6 `$8335`, st2 frame 57 at x 257): the
  original's branch and removal (`$FA9A`) are charged there, the slot becomes the original's empty
  one (hidden, its leftovers kept) and the rest of the gas' turn is held up to the loop's next
  slot (`wide_edge_gone`, `wide_ai_done`); its test against an enemy only the wide view shows is
  held (`gas_test_held`). The game's RAM and cycles stay the original's (st0 to 1051, st2 to 330,
  as with `6E1`; st1 none) until the gas hits an enemy in a margin (the option's purpose). When
  Darkwing fires into a slot whose gas the hack still keeps, the gas' slot search (`$CE48`,
  `wide_gas_free`) drops it first, the slot's leftovers back. The clears of the objects' RAM
  (`$C838`, `wide_clear_ram`) and table (`$C235`, `wide_clear`) drop the hidden objects first too,
  as do the game's own objects made in slot 5 without a search (`$D2DE`/`$D2E3`, bank 4 `$9144`:
  `wide_slot5_*`). The touch test's distance across (`$FBBD`, `wide_touch_dx`: Darkwing against an
  object, the items' pickup and the enemies' contact) is the game's 8-bit one, but no touch for an
  object past the original's band: a hidden one 268 pixels away no longer wraps into a pickup.
  Children and shots the game makes ($FA4C) and the list spawn take the original's slots: a hidden
  object there moves out and the slot gets back what the original left in it.
- **Invincible**: the bridge, 1500 frames walking into enemies: no heart lost; without it Darkwing
  died at about 1200.
- **Level select**: pause then Select on the bridge: the capture scene, `$38` 0 to 1, the map with
  the bridge marked "OK!".
- **Smooth scrolling**: 1500 frames in each stage, `smoothan.py`: 492, 294 and 571 moving frames,
  all at camera - playfield = 0.
- **Other builds**: the European, the Afternoon and the German packs found whole (`PACKDBG`), run
  into the sewers with their margins and pictures; the German one, `PACKDBG`: every part found
  (24, 26 and the aids' 1 each), its bridge with the margins and their enemies at frame 3600.

Not checked at runtime: the bosses' rooms and the later stages (the scripted runs reach the first
three; the sewers is the heaviest of them); the tint in the app's renderers other than the probe's
picture.

### A. `src/wide.s`

```asm
; Darkwing Duck (USA): the widescreen hack (Zaxnes hack pack).
;
; The code runs in the zone fantome ($2000), which Zaxnes shows to instruction fetches only, from
; power-on (8 KiB of code); the extension's registers and RAM are at $5000-$5FFF. The game reaches the code
; through its hooks (tools/build.py). The background of the margins is Zaxnes' margin decoder's
; work (wide_decode/darkwingduck.rs); the hack does the objects:
;
;  * the stage list's entries are made when they come within the margin of the screen (the list's
;    scan, bank 4), within the section the camera can scroll through; an object lives until it is
;    16 pixels past the wide view (the game: 16 past the screen), is drawn in the margins with the
;    high byte of its x, on the extension's second sprite page: the console's page holds exactly
;    the sprites the original places;
;  * an object in a margin is not "shown" for the game ($0400 bit 7, set by the draw on the screen
;    only): Darkwing's touch and every collision of the game skip it, as the original's 16 pixels
;    past the screen; with darkwing_attacks_4_3 off his gas reaches the margins and hits there
;    (the hit test's distance made 16-bit);
;  * the distances across the game's routines take ($F928, $F95C), and the walkers' screen edges
;    (bank 6), are 16-bit with a margin;
;  * asleep (margin_freeze): an entry made in a margin does not run until it reaches the screen,
;    or is hit; grey with margin_freeze_tint; with margin_freeze_slotless it takes no slot at all,
;    a picture until the game makes it at its own place;
;  * the reserve (margin_reserve): a margin's spawn leaves two enemy slots free; any margin spawn
;    that waits is tried again each frame, and last at the original's place;
;  * every routine does exactly what the code it replaces does with a margin of 0.
;
; With every option off no code of the hack runs but the reset's, which ends on the game's own
; cycle: the game is the original, byte for byte.

; ---------------------------------------------------------------------------- ;
; The widescreen extension (see Zaxnes, docs/WIDESCREEN-EXTENSION.md).

EXT             = $5000         ; the extension's registers and RAM (the zone holds code only)
WIDE_HOST       = EXT + $002    ; R: the margin the host offers
WIDE_REQ        = EXT + $003    ; W: the margin asked for
WIDE_CHARGE     = EXT + $01E    ; W: in the zone's hold, the machine runs that many cycles now
WIDE_WRITE      = EXT + $023    ; W: as $501E, write cycles (a store's last, a push), an instruction's end
WIDE_GOON       = EXT + $024    ; W: cycles of a game instruction that goes on (reads; bit 7 writes)
WIDE_HOLD       = EXT + $01F    ; W: bit 0, the hold kept through the game's code
WIDE_DEBT       = EXT + $020    ; W: in the hold, cycles the machine stays held once out
TIMELESS        = $40           ; $5007 bit 6: the zone's code runs with the machine held
WIDE_OVERCLOCK  = EXT + $006    ; extra scanlines of CPU time per frame
WIDE_LAYOUT     = EXT + $007    ; bit 1 sprites free of the extents, bit 2 second sprite page
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
WIDE_OPTIONS_HI = EXT + $01D    ; R: the options' bits 8-15
EXTRA_OAM       = EXT + $300    ; the second sprite page, OAM format
EXTRA_SPRHI     = EXT + $400    ; + 4 n: high byte of the x of its sprite n; + 1: flags (grey)
REPORT          = EXT + $7F0    ; the camera report

OPT_ENEMIES     = $01           ; bit 0 enemies in the margins
OPT_NO_SLOWDOWN = $04           ; bit 2
OPT_SMOOTH      = $08           ; bit 3
OPT_FREEZE      = $20           ; bit 5 asleep in the margins
OPT_TINT        = $40           ; bit 6 the asleep in grey
OPT_ATTACKS_4_3 = $80           ; bit 7 Darkwing's gas kept to the original screen
OPTH_RESERVE    = $02           ; bit 9 the reserve
OPTH_SLOTLESS   = $04           ; bit 10 asleep pictures take no slot

MAX_MARGIN      = 248
NO_SLOWDOWN_LINES = 255
RESERVE_KEEP    = 2             ; enemy slots a margin's spawn leaves free
RECORDS         = 8             ; the reserve's records (waiting spawns, asleep pictures)

; The hack's RAM (EXT + $200 up; $5300-$54FF is the second sprite page).
WV_M            = EXT + $200    ; the margin shown, this frame
WV_MO           = EXT + $201    ; the enemies' margin (0: margin_enemies off or no margin)
WV_MA           = EXT + $202    ; Darkwing's gas' margin (0: kept to 4:3)
WV_FRZ          = EXT + $203    ; non-zero: margin spawns asleep
WV_TINT_ON      = EXT + $204
WV_RES          = EXT + $205    ; non-zero: the reserve
WV_SLOTLESS     = EXT + $206    ; non-zero: asleep pictures (with WV_FRZ)
WV_SL           = EXT + $207    ; an object's screen x, 16-bit
WV_SH           = EXT + $208
WV_ALL2         = EXT + $209    ; non-zero: the object's sprites all go to the second page
WV_TFLAG        = EXT + $20A    ; the flags of its sprites (1: grey)
WV_P2           = EXT + $20B    ; the second page's next sprite (offset)
WV_P2FULL       = EXT + $20C
WV_T0           = EXT + $20D    ; scratch
WV_T1           = EXT + $20E
WV_T2           = EXT + $20F
WV_X            = EXT + $210    ; X kept
WV_Y            = EXT + $211    ; Y kept
WV_MS           = EXT + $212    ; the margin of the object at hand
WV_WLL          = EXT + $213    ; the spawn window, world x: [WL, WR]
WV_WLH          = EXT + $214
WV_WRL          = EXT + $215
WV_WRH          = EXT + $216
WV_SAVE0        = EXT + $217    ; an asleep object's animation, kept over its draw
WV_SAVE1        = EXT + $218
WV_SELP         = EXT + $219    ; level select: Select held last time
WV_CAMP         = EXT + $21A    ; smooth scrolling: last frame's camera and Darkwing's x
WV_PXP          = EXT + $21B
WV_KIND         = EXT + $21C    ; the spawn at hand: 0 the original's place, 1 a margin
WV_FREE         = EXT + $21D    ; its free enemy slots
WV_BANK         = EXT + $21E    ; the pictures' draw: 0 bank 5's tables, 1 bank 4's
WV_SPY          = EXT + $21F    ; the y of the sprite at hand
WV_MV           = EXT + $280    ; the margin an object's sprites may go to
WV_SELF         = EXT + $281    ; level select: the frame of the last test
WV_OCL          = EXT + $285
WV_NEWM         = EXT + $286    ; + slot: 1 made in a margin by the spawn under way (16)
WV_HELD         = EXT + $298    ; 1: the hold kept for a margin's spawn (wide_spawn_x)
WV_AIM          = EXT + $29B    ; wide_dx's caller: 0 $F928's, 1 the aim's $F95C
WV_PC           = EXT + $29C    ; wide_place_cost's count
WV_AIH          = EXT + $29E    ; 1: an enemy's turn held (wide_think, wide_ai_done)
WV_SC           = EXT + $29F    ; wide_slot's search, the slot tried
WV_HID          = EXT + $2A0    ; + slot: 1 hidden, the original has removed it (wide_hide) (16)
WV_HA           = EXT + $2B0    ; + slot: its own $04D0 (16)
WV_HF           = EXT + $2C0    ; + slot: its own $04C0 (16)
WV_HB           = EXT + $2D0    ; + slot: its own $0570 (16)
WV_HE           = EXT + $2E0    ; + slot: its own $0590 (16)
WV_PASS         = EXT + $2F0    ; 1: the draw of the hidden objects (wide_pictures)
WV_OREM         = EXT + $2F1    ; 1: the original removes the object at hand (wide_place_cost)
WV_HX           = EXT + $2F2
WV_PLAY         = EXT + $2F3    ; 1: the play loop's own sprite build (wide_play_build)
WV_OX           = EXT + $2F4    ; wide_slot: the slot the original's search finds ($FF none)
WV_HX2          = EXT + $2F5
WV_I70          = EXT + $2F6    ; the hack's wide window indices into the list (the game's $70, $71)
WV_I71          = EXT + $2F7
WV_WIDE         = EXT + $2F8    ; 1: the hack's scan through the wide window (wide_scan)
WV_SHOWN        = EXT + $2F9    ; 1: the hidden objects shown (wide_show_all)
WV_HBUF         = EXT + $500    ; a hand-over's object: its 27 columns $0400-$05A0 (27)
WV_RNG          = EXT + $520    ; the game's RNG kept over the held code (4)
WV_STAMP        = EXT + $524    ; the frame of the last settings (FRAMES)
WV_HDEP         = EXT + $525    ; the holds open (HOLD_ON / HOLD_OFF)
WV_HOV          = EXT + $526    ; a hand-over's hidden slot ($FF none)
WV_HOX          = EXT + $527    ; its slot from the game's spawn ($FF none yet)
WV_S96          = EXT + $528
WV_E            = EXT + $529
WV_IX           = EXT + $52A
WV_RTH          = EXT + $52B    ; wide_think's way back (2)
WV_RAI          = EXT + $52D    ; wide_ai_done's (2)
WV_RED          = EXT + $550    ; the edges' (2)
WV_KEEP         = EXT + $545    ; an object the original keeps off the screen: its bytes (5)
WV_KEEPON       = EXT + $54A    ; 0: kept over the margin's draw
WV_HSCR         = EXT + $54B    ; 0: the hidden enemy at hand on the camera's screen
WV_EK           = EXT + $54C    ; the edges' k (the game's compare)
WV_EF           = EXT + $54D    ; wide_edge_gone: the object's own $0400
WV_EE           = EXT + $54E    ; and $04E0
WV_EDW          = EXT + $54F    ; the left edges' test of Darkwing's x (CMP #n), 0 the right's
WV_STALE        = EXT + $560    ; + $0400-$05FF offset: an emptied slot's columns as the original
                                ; leaves them (stale_save, 512)
WV_SVAL         = EXT + $760    ; + slot: 1 while WV_STALE holds that slot's (16)
WV_ZP           = EXT + $530    ; the game's scratch $00-$13, kept over the outermost hold (20)
WV_ZP2          = EXT + $770    ; and $40-$44, $4A (6)
WV_PRE          = EXT + $776    ; an object's $0400, $0410, $0430, $0440 before the margin's draw (4)
WV_V70          = EXT + $780    ; + slot: a hidden slot's $0570 as the original has it (16)
WV_HBK          = EXT + $790    ; WV_HBUF kept over a move during a hand-over (27)
WV_HOE          = EXT + $7AB    ; a hand-over's list entry
WV_PRE0         = EXT + $2FA    ; the slots in use before a held turn (7-0, 15-8)
WV_PRE1         = EXT + $2FB
WV_T8           = EXT + $2FC
WV_T9           = EXT + $2FD
WV_CLEAN        = EXT + $284    ; CLEAN_MARK once the whole second page was hidden
CLEAN_MARK      = $A5
WV_SLEEP        = EXT + $220    ; + slot: non-zero asleep (16)
WV_DORM         = EXT + $230    ; + slot: the list entry it sleeps for (16)
; The reserve's records: RE entry, RF 1 waiting / 2 picture (0 free), RXL/RXH/RY/RYH the entry's
; place, RS its first state, RA its flags (the picture's).
WV_RE           = EXT + $240
WV_RF           = EXT + $248
WV_RXL          = EXT + $250
WV_RXH          = EXT + $258
WV_RY           = EXT + $260
WV_RYH          = EXT + $268
WV_RS           = EXT + $270
WV_RA           = EXT + $278

; The game.
OAM             = $0200
CAM_LO          = $FC           ; the camera: x $FD:$FC, y $FB:$FA (lines 0-239 of a screen)
CAM_HI          = $FD
CAM_YLO         = $FA
CAM_YHI         = $FB
GRID_INDEX      = $22           ; the camera's screen in the stage's grid
GRID_LAST       = $2C           ; the grid's last column
SCREENS         = $32           ; ($32): the grid's screens, ($34): their flags (bit 6: joined to
FLAGS           = $34           ; the one on the left)
OAM_NEXT        = $97
DRAW_SLOT       = $96           ; the object being drawn
PAD_NEW         = $14           ; buttons newly pressed (A $80, B $40, Select $20, Start $10)
PAD_HELD        = $16
STATE           = $50           ; Darkwing's state ($11: the stage cleared)
OBJ_FLAGS       = $0400         ; bit 7 shown, 6 facing right, 5 behind, 4 in the world
OBJ_FRAME       = $0410
OBJ_ANIM        = $0420
OBJ_TIMER       = $0430
OBJ_SY          = $0440
OBJ_SX          = $0450
OBJ_SUBX        = $0470
OBJ_FLASH       = $04C0         ; set when hit
OBJ_ACTIVE      = $04D0
OBJ_CLASS       = $04E0         ; its routine (the objects' loops' index)
OBJ_XLO         = $04F0
OBJ_XHI         = $0500
OBJ_YLO         = $0510
OBJ_YHI         = $0520
OBJ_HITBOX      = $0570
OBJ_ENTRY       = $0590         ; the list entry it came from ($FF none)
LIST_XLO        = $72           ; the stage list: ($72) x, ($74) x high, ($76) y, ($78) y high,
LIST_XHI        = $74           ; ($7A) kind
LIST_YLO        = $76
LIST_YHI        = $78
LIST_KIND       = $7A
FIRST_ENEMY     = $05           ; the list's slots: 5 to 15 (2 to 4 Darkwing's gas, 1 the gauges)

; The game's routines.
RESET_GO        = $FE00
.ifdef GERMANY                  ; (the German build: its fixed bank moved by $0C from $C5F8 on)
CAMERA          = $DA7C
GAS_SEARCH_BPL  = $CE57
CLEAR_RAM       = $C844
.else
CAMERA          = $DA70         ; the play loop's camera
GAS_SEARCH_BPL  = $CE4B         ; Darkwing's gas slot search: its BPL after LDA $04D0,X
CLEAR_RAM       = $C838         ; the clear of the objects' RAM ($0400 up, every byte)
.endif
HIDE_REST       = $C21E
RNG             = $E4           ; the game's RNG, $E4-$E7 ($C2DE)
FRAMES          = $92           ; the NMI's frame count
SCAN            = $8090         ; bank 4: the list's scan, the camera moving
SCAN_START      = $8040         ; bank 4: the list's first entry at the camera
ENTRY_TEST      = $80DA         ; bank 4: entry Y in the window (Z), its place into $00-$03
SPAWN           = $80FC         ; bank 4: entry Y made
SPAWN_SLOT      = $8133         ; bank 4: the spawn, its slot X found
SPAWN_NONE      = $8132         ; bank 4: the spawn's RTS
KIND_TABLE      = $8AB3         ; bank 4: 4 bytes a kind: flags, class, state, hitbox
DRAW5           = $80DB         ; bank 5: an object's draw from its state on
DRAW4           = $98DB         ; bank 4: the same
OBJ_DRAW5       = $802F         ; bank 5: object X's draw (its place test, then DRAW5)
OBJ_DRAW4       = $982F         ; bank 4: the same
; The draw's tables, bank 5 and bank 4: a state's script, its frames' sprites, their offsets.
.ifdef GERMANY                  ; (the German build's bank 5, its tables moved: the draw's operands
STATE_LO5       = $B43B         ; at $8104, $8109, $8164-$8178, $819D-$81A5)
STATE_HI5       = $B502
SPRITES_LO5     = $9B11
SPRITES_HI5     = $9C4B
SPRITES2_LO5    = $9C11
SPRITES2_HI5    = $9D4B
OFFSETS_LO5     = $AE65
OFFSETS_HI5     = $AF35
.else
STATE_LO5       = $B429
STATE_HI5       = $B4F0
SPRITES_LO5     = $9B0B
SPRITES_HI5     = $9C45
SPRITES2_LO5    = $9C0B
SPRITES2_HI5    = $9D45
OFFSETS_LO5     = $AE53
OFFSETS_HI5     = $AF23
.endif
STATE_LO4       = $B222
STATE_HI4       = $B292
SPRITES_LO4     = $A325
SPRITES_HI4     = $A3C5
OFFSETS_LO4     = $AF27
OFFSETS_HI4     = $AFAF

; The CPU time (the zone timeless, $5007 bit 6): the hack's code runs with the machine held,
; and each hook gives back the cycles of the game's code it replaced, less the cycles its site
; (its JSR, JMP and NOPs, which run in the game's time) takes: a charge ($501E, the machine runs
; them now) or a debt ($5020, held as long once the zone is left). The game's code the hack runs
; for the margins alone (the draw of an object there, a spawn there) runs with the hold kept
; ($501F). A, X, Y and the flags kept.
.macro CHARGE n
.if n >= 1 .and n <= 6
    JSR     .ident(.sprintf("charge_%d", n))
.else
    PHP
    PHA
    LDA     #n
    STA     WIDE_CHARGE
    PLA
    PLP
.endif
.endmacro
.macro DEBT n
.if n = 2 .or n = 3 .or n = 5
    JSR     .ident(.sprintf("debt_%d", n))
.else
    PHP
    PHA
    LDA     #n
    STA     WIDE_DEBT
    PLA
    PLP
.endif
.endmacro
; A hook's entry: the zone made timeless when it is not yet (a state made without the pack, whose
; reset never ran wide_boot): wide_hold_in. A, X, Y and the flags kept.
.macro HOLD_IN
    JSR     wide_hold_in
.endmacro
; A game instruction that ends in writes: its reads go on ($5024), then its writes end it ($5023)
; (STA abs 3 + 1, STA abs,X 4 + 1, STA zp 2 + 1, PHA 2 + 1, INC/DEC zp 3 + 2). GOON alone: cycles
; of an instruction the game's code (or the site's last JMP) goes on with. A and the flags kept.
.macro GOON n
    PHP
    PHA
    LDA     #n
    STA     WIDE_GOON
    PLA
    PLP
.endmacro
.macro WRITE n
    PHP
    PHA
    LDA     #n
    STA     WIDE_WRITE
    PLA
    PLP
.endmacro
.macro STORE r, w
    GOON    r
    WRITE   w
.endmacro
.macro HOLD_ON
    JSR     wide_hold_on
.endmacro
.macro HOLD_OFF
    JSR     wide_hold_off
.endmacro
; The sprite loop's count of the game's cycles (wide_sprites): n more; and one more when the
; read (ptr),Y crosses a page (as the game's own read there).
.macro CYC n
    CHARGE  n
.endmacro
.macro XCROSS ptr, times
    JSR     .ident(.sprintf("xcross_%02X", ptr))
.endmacro

.segment "CODE"
.org $2000

; ---------------------------------------------------------------------------- ;
; The reset (the vector at $FFFC points here instead of $FFE0): the game's SEI / INC $FFE1 (the
; MMC1's reset) / CLD, the margin asked for, the zone made timeless (from that store on the zone's
; code runs with the machine held), then the game's reset. Its waits for the vblank loop on 7 cycles
; (LDA $2002 4, BPL 3); this path takes 14 cycles more than the game's (LDA 2, STA 4, NOP 2, BIT 3,
; LDA 2, STA 4 before the hold, against the game's JMP 3; this JMP held): every wait ends on the
; game's own cycle, and the game runs as without the hack from there.
wide_boot:
    SEI
    INC     $FFE1
    CLD
    LDA     #MAX_MARGIN
    STA     WIDE_REQ
    NOP
    BIT     $00
    LDA     #TIMELESS
    STA     WIDE_LAYOUT
    JMP     RESET_GO

; ---------------------------------------------------------------------------- ;
; A sprite build's start ($C21E, in place of LDX $97 / CPX #$04): the frame's settings, the
; second page emptied; then the game's LDX / CPX (its BNE follows).
wide_build:
    HOLD_IN
    CHARGE  2                           ; CPX # (the site's JMP as the LDX zp)
    JSR     wide_settings
    JMP     wide_build_page

; The session's settings (the margins, the options' bits), read again at each frame's first hook
; and at each build: a state may come from another session (another margin, other options).
wide_settings:
    LDA     WIDE_HOST
    CMP     #MAX_MARGIN
    BCC     :+
    LDA     #MAX_MARGIN
:   AND     #$F8
    STA     WV_M
    LDA     WIDE_OPTIONS
    AND     #OPT_ENEMIES
    BEQ     :+
    LDA     WV_M
:   STA     WV_MO
    BEQ     :+                          ; Darkwing's gas: the enemies' margin, unless 4:3
    LDA     WIDE_OPTIONS
    AND     #OPT_ATTACKS_4_3
    BEQ     @reach
    LDA     #$00
    BEQ     :+
@reach:
    LDA     WV_MO
:   STA     WV_MA
    LDA     WIDE_OPTIONS
    AND     #OPT_FREEZE
    STA     WV_FRZ
    LDA     WIDE_OPTIONS
    AND     #OPT_TINT
    STA     WV_TINT_ON
    LDA     WIDE_OPTIONS_HI
    AND     #OPTH_RESERVE
    STA     WV_RES
    LDA     WIDE_OPTIONS_HI
    AND     #OPTH_SLOTLESS
    STA     WV_SLOTLESS
    LDA     WV_MO                       ; no enemies' margin: no object kept hidden
    BNE     :+
    JSR     wide_drop_hidden
:   RTS
wide_build_page:
    LDA     #TIMELESS | $06             ; the zone held, sprites free of the extents, second page
    STA     WIDE_LAYOUT
    LDA     #$00                        ; no extra lines (loads, scenes, menus); the play loop's
    STA     WIDE_OVERCLOCK              ; 255 with no_slowdown: wide_pictures
    LDA     #$00
    LDA     WV_CLEAN                    ; the first build: the whole page hidden (its RAM as it was)
    CMP     #CLEAN_MARK
    BEQ     :+
    LDA     #CLEAN_MARK
    STA     WV_CLEAN
    LDA     #$00
    STA     WV_P2
    LDA     #$01
    STA     WV_P2FULL
:   LDX     WV_P2                       ; the second page's sprites of the last build hidden
    BNE     :+
    LDA     WV_P2FULL                   ; all 64 when it was full (the offset wrapped to 0)
    BEQ     @empty
:   LDA     #$F8
:   DEX
    DEX
    DEX
    DEX
    STA     EXTRA_OAM,x
    BNE     :-
@empty:
    LDA     #$00
    STA     WV_P2
    STA     WV_P2FULL
    STA     WV_ALL2
    STA     WV_TFLAG
    LDX     OAM_NEXT
    CPX     #$04
    JMP     $C222                       ; the game's BNE

; ---------------------------------------------------------------------------- ;
; The screen x of object X (x - camera, 16-bit) into WV_SL/WV_SH.
wide_screen_x:
    LDA     OBJ_XLO,x
    SEC
    SBC     CAM_LO
    STA     WV_SL
    LDA     OBJ_XHI,x
    SBC     CAM_HI
    STA     WV_SH
    RTS

; Whether the 16-bit screen x in WV_SL/WV_SH is within [-A, 256 + A): carry clear when it is.
wide_within:
    STA     WV_T2
    LDA     WV_SH
    BEQ     @in
    CMP     #$FF
    BEQ     @left
    CMP     #$01
    BNE     @out
    LDA     WV_SL                       ; 256 + low < 256 + A
    CMP     WV_T2
    RTS
@left:
    LDA     WV_SL                       ; -256 + low >= -A: low + A >= 256
    CLC
    ADC     WV_T2
    BCS     @in
@out:
    SEC
    RTS
@in:
    CLC
    RTS

; ---------------------------------------------------------------------------- ;
; The object draw's place test (bank 5 $8042, bank 4 $9842, in place of LDA $0500,X / SBC $FD;
; the game's BNE $8096 follows, the carry of its x's low subtraction still in): the high byte of
; the object's screen x. On the screen, the game's path (Z set). Off it, the original's path
; for Darkwing, the gauges, his gas kept to 4:3 and with no margin (Z clear, the carry the
; subtraction's). Else the object lives within 16 pixels past the wide view: in the margins it
; is drawn (its sprites on the second page), not shown for the game's collisions; past that band
; it is removed, as the game removes one 16 pixels past the screen.
wide_place5:
    HOLD_IN
    LDA     OBJ_XHI,x
    SBC     CAM_HI
    STA     WV_SH
    BNE     :+
    CHARGE  1                           ; the LDA abs,X's last cycle (the site's JMP its first 3),
    CHARGE  3                           ; the SBC zp
    LDA     WV_SH
    JMP     $8047
:   LDA     #$00
    BEQ     wide_place_off
wide_place4:
    HOLD_IN
    LDA     OBJ_XHI,x
    SBC     CAM_HI
    STA     WV_SH
    BNE     :+
    CHARGE  1
    CHARGE  3
    LDA     WV_SH
    JMP     $9847
:   LDA     #$01
wide_place_off:
    STA     WV_T1                       ; 0 bank 5's draw, 1 bank 4's
    PHP                                 ; the carry, for the original's path
    CPX     #$02
    BCS     :+                          ; Darkwing (0) and the gauges (1)
    JMP     @original
:
    LDA     WV_MA
    CPX     #FIRST_ENEMY
    BCC     :+                          ; his gas (2-4)
    LDA     WV_MO
:   CMP     #$00
    BNE     :+
    JMP     @original
:   STA     WV_MS
    JSR     wide_place_cost             ; the game's own path from here, charged
    LDA     OBJ_FLAGS,x                 ; its bytes before the margin's draw (the original's removal
    STA     WV_PRE+0                    ; at $807A draws nothing: what it leaves, stale_save)
    LDA     OBJ_FRAME,x
    STA     WV_PRE+1
    LDA     OBJ_TIMER,x
    STA     WV_PRE+2
    LDA     OBJ_SY,x
    STA     WV_PRE+3
    LDA     OBJ_SX,x                    ; the game's low byte of the screen x
    STA     WV_SL
    LDA     WV_MS                       ; within the band, 16 past the margin?
    CLC
    ADC     #$10
    BCC     :+
    LDA     #$FF
:   JSR     wide_within
    BCC     :+
    JMP     @remove
:   PLP
    LDA     WV_OREM                     ; an object the original keeps (16 pixels off the screen
    ORA     WV_PASS                     ; (not the hidden objects' pass: the hack's own objects)
    STA     WV_KEEPON
    BNE     :+                         ; at most): its own bytes the margin's draw writes, kept
    LDA     OBJ_SY,x                    ; (the original does not draw it: its screen y, its
    STA     WV_KEEP                     ; animation, its removal at an animation's end)
    LDA     OBJ_FRAME,x
    STA     WV_KEEP+1
    LDA     OBJ_TIMER,x
    STA     WV_KEEP+2
    LDA     OBJ_ACTIVE,x
    STA     WV_KEEP+3
    LDA     OBJ_ENTRY,x
    STA     WV_KEEP+4
:   LDA     OBJ_YLO,x                   ; the game's screen y (its $8049-$805C)
    SEC
    SBC     CAM_YLO
    BCS     :+
    SBC     #$0F
    CLC
:   STA     OBJ_SY,x
    LDA     OBJ_YHI,x
    SBC     CAM_YHI
    BEQ     :+                          ; above or below the screen: removed, as the game does
    LDA     WV_OREM                     ; (unless the original keeps it: its test across comes
    BEQ     @kept_y                     ; first, it never looks at the y there)
    JMP     @remove_y
@kept_y:
    LDA     OBJ_FLAGS,x
    AND     #$7F
    STA     OBJ_FLAGS,x
    JMP     @done
:
    LDA     OBJ_FLAGS,x                 ; not shown for the game's collisions
    AND     #$7F
    STA     OBJ_FLAGS,x
    LDA     WV_M                        ; drawn when in the margins shown
    JSR     wide_within
    BCC     @shown
    JMP     @done
@shown:
    JSR     wide_intro                  ; not during the stage's intro (its sprite tiles)
    BEQ     @done
    LDA     OBJ_ANIM,x
    BEQ     @done
    STX     WV_X
    LDA     #$01
    STA     WV_ALL2
    LDA     #$00
    STA     WV_TFLAG
    LDA     WV_SLEEP,x                  ; asleep: still, in grey with the tint
    BEQ     @draw
    LDA     WV_TINT_ON
    BEQ     :+
    LDA     #$01
    STA     WV_TFLAG
:   LDA     OBJ_FRAME,x
    STA     WV_SAVE0
    LDA     OBJ_TIMER,x
    STA     WV_SAVE1
@draw:
    LDA     OBJ_FLAGS,x                 ; shown for the draw alone
    ORA     #$80
    STA     OBJ_FLAGS,x
    HOLD_ON                             ; the game's draw, for the margins alone
    LDA     WV_T1
    BNE     :+
    JSR     DRAW5
    JMP     :++
:   JSR     DRAW4
:   HOLD_OFF
    LDX     WV_X
    LDA     OBJ_FLAGS,x
    AND     #$7F
    STA     OBJ_FLAGS,x
    LDA     WV_SLEEP,x
    BEQ     :+
    LDA     WV_SAVE0
    STA     OBJ_FRAME,x
    LDA     WV_SAVE1
    STA     OBJ_TIMER,x
:   LDA     #$00
    STA     WV_ALL2
    STA     WV_TFLAG
@done:
    LDA     WV_KEEPON                   ; the original removes it here: hidden from the game
    BNE     @orem
    LDA     WV_KEEP                     ; kept by the original: its bytes as the original's
    STA     OBJ_SY,x
    LDA     WV_KEEP+1
    STA     OBJ_FRAME,x
    LDA     WV_KEEP+2
    STA     OBJ_TIMER,x
    LDA     WV_KEEP+3
    STA     OBJ_ACTIVE,x
    LDA     WV_KEEP+4
    STA     OBJ_ENTRY,x
    RTS
@orem:
    LDA     WV_PASS
    BNE     :+
    LDA     #$00                        ; the draw's removal zeroes its $0570
    STA     WV_V70,x
    JSR     wide_hide
    JSR     stale_save                  ; the slot as the original leaves it, empty: its bytes as
    LDA     WV_PRE+0                    ; before the margin's draw
    STA     WV_STALE,x
    LDA     WV_PRE+1
    STA     WV_STALE + $10,x
    LDA     WV_PRE+2
    STA     WV_STALE + $30,x
    LDA     WV_PRE+3
    STA     WV_STALE + $40,x
:   RTS                                 ; out of the game's object draw ($802F / $982F)
@original:
    LDA     WV_T1
    BNE     @original4
    PLP
    LDA     WV_SH                       ; Z clear, the carry the subtraction's
    CHARGE  1
    CHARGE  3
    JMP     $8047
@original4:
    PLP
    LDA     WV_SH
    CHARGE  1
    CHARGE  3
    JMP     $9847

@remove:
    PLP
@remove_y:
    LDA     #$00                        ; the game's removal ($807A)
    STA     OBJ_ACTIVE,x
    STA     $04C0,x
    STA     OBJ_HITBOX,x
    LDA     #$FF
    STA     OBJ_ENTRY,x
    RTS

; The game's own path from the place test on, for an object off the screen (WV_SH the high byte
; of its screen x, $0450 the low one), charged instruction by instruction as it takes them (the
; site's JMP the LDA abs,X's first 3): LDA's last cycle, SBC zp, BNE taken, LDA $0450,X, the side
; (BCS taken, or BCS, EOR #, ADC #), CMP #$10; 16 pixels or more past the edge, BCS taken and the
; removal $807A (LDA #, STA abs,X x3, LDA #, STA abs,X, RTS); less, BCS, LDA $0420,X and the
; states' tests (CMP #, BEQ each; one taken: the removal), or the end $80BE (LDA abs,X, AND #,
; STA abs,X, RTS). WV_OREM: 1 when the original removes it. X, Y kept.
wide_place_cost:
    TYA
    PHA
    LDA     #$01
    STA     WV_OREM
    CHARGE  1                           ; LDA abs,X ended
    CHARGE  3                           ; SBC zp
    CHARGE  3                           ; BNE taken
    CHARGE  4                           ; LDA abs,X
    LDA     WV_SH
    BMI     @left
    CHARGE  3                           ; BCS taken
    LDA     OBJ_SX,x
    JMP     @side
@left:
    CHARGE  2                           ; BCS, EOR #, ADC #
    CHARGE  2
    CHARGE  2
    LDA     OBJ_SX,x
    EOR     #$FF
    CLC
    ADC     #$01
@side:
    CHARGE  2                           ; CMP #
    CMP     #$10
    BCC     @band
    CHARGE  3                           ; BCS taken
    JMP     @removal
@band:
    CHARGE  2                           ; BCS
    CHARGE  4                           ; LDA abs,X
    LDA     OBJ_ANIM,x
    CHARGE  2                           ; CMP #$13
    CMP     #$13
    BEQ     @hit
    CHARGE  2                           ; BEQ
    CHARGE  2                           ; CMP #$14
    CMP     #$14
    BEQ     @hit
    CHARGE  2                           ; BEQ
    CHARGE  2                           ; CMP #$17
    CMP     #$17
    BEQ     @hit
    CHARGE  2                           ; BEQ
    CHARGE  2                           ; CMP #$18
    CMP     #$18
    BEQ     @hit
    CHARGE  2                           ; BEQ
    CHARGE  2                           ; CMP #$19
    CMP     #$19
    BEQ     @hit
    CHARGE  2                           ; BEQ
    CHARGE  2                           ; CMP #$29
    CMP     #$29
    BEQ     @hit
    CHARGE  2                           ; BEQ

    LDA     #$00                        ; none: the end $80BE
    STA     WV_OREM
    CHARGE  4                           ; LDA abs,X, AND #, STA abs,X, RTS
    CHARGE  2
    STORE   4, 1
    CHARGE  6
    JMP     @done
@hit:
    CHARGE  3                           ; BEQ taken
@removal:
    CHARGE  2                           ; LDA #, STA abs,X x3, LDA #, STA abs,X, RTS
    STORE   4, 1
    STORE   4, 1
    STORE   4, 1
    CHARGE  2
    STORE   4, 1
    CHARGE  6
@done:
    PLA
    TAY
    RTS
; ---------------------------------------------------------------------------- ;
; The sprite loop of one object (bank 5 $81AB, bank 4 $999C, in place of LDX $97 / BEQ: the page
; full). Y the index in the tile list ($02) and the offsets ($05), $04 the sprites less one, $12
; the object's y, $13 (and WV_SH) its screen x, $10 its flip, $11 its priority.
; An object on the screen: the game's loop itself ($81AF-$81F6, the same instructions and cycles
; for every sprite it places), and a sprite it hides past the screen's edge (its slot not taken,
; its y $F8) is copied to the second page when it falls in a margin, the high byte of its x 1 or
; $FF: only for an object of the world ($0400 bit 4; the gauges are placed on the screen).
wide_sprites:
    HOLD_IN
    LDA     WV_ALL2
    BEQ     :+
    JMP     wide_sprites_all2
:   LDX     DRAW_SLOT
    LDA     OBJ_FLAGS,x
    AND     #$10
    BEQ     :+
    LDA     WV_M
:   STA     WV_MV                       ; the margin its sprites may go to (0: none)
    LDX     OAM_NEXT
    BNE     :+
    CYC     3                           ; the page full: BEQ taken 3, RTS 6 (the site's JMP 3 as
    CYC     6                           ; its LDX zp 3)
    RTS
:   CYC     2                           ; BEQ 2 (the site's JMP 3 as its LDX zp 3)
@sprite:                                ; each of the game's instructions given back as it goes, so
    CYC     2                           ; that an NMI comes where the game's would
    INY
    XCROSS  $02, 1
    CYC     5
    LDA     ($02),y                     ; tile
    STORE   4, 1
    STA     OAM+1,x
    CYC     3
    LDA     $12                         ; y
    CYC     2
    CLC
    XCROSS  $05, 1
    CYC     5
    ADC     ($05),y
    STORE   4, 1
    STA     OAM,x
    XCROSS  $05, 1
    CYC     5
    LDA     ($05),y
    BMI     @up
    CYC     2                           ; BMI
    BCC     @y_on
    CYC     2                           ; BCC, BCS
    CYC     3
    JMP     @hide_y
@y_on:
    CYC     3                           ; BCC
    JMP     @y_ok5
@up:
    CYC     3                           ; BMI
    BCS     @y_up_on
    CYC     3                           ; BCC
    JMP     @hide_y
@y_up_on:
    CYC     2                           ; BCC
@y_ok5:
    CYC     2
    INY
    XCROSS  $02, 1
    CYC     5
    LDA     ($02),y                     ; attributes
    CYC     3
    EOR     $10
    CYC     3
    ORA     $11
    STORE   4, 1
    STA     OAM+2,x
    CYC     3
    LDA     $13                         ; x
    CYC     2
    CLC
    XCROSS  $05, 1
    CYC     5
    ADC     ($05),y
    STORE   4, 1
    STA     OAM+3,x
    XCROSS  $05, 1
    CYC     5
    LDA     ($05),y
    BMI     @left
    CYC     2                           ; BMI
    BCC     @x_on
    CYC     2                           ; BCC, BCS
    CYC     3
    JMP     @right_off
@x_on:
    CYC     3                           ; BCC
    JMP     @on5
@left:
    CYC     3                           ; BMI
    BCS     @x_left_on
    CYC     3                           ; BCC
    JMP     @left_off
@x_left_on:
    CYC     2                           ; BCC
@on5:
    CYC     2                           ; INX x4, STX zp
    INX
    CYC     2
    INX
    CYC     2
    INX
    CYC     2
    INX
    STORE   2, 1
    STX     OAM_NEXT
    BEQ     @full
    CYC     2                           ; BEQ
    STORE   3, 2                        ; DEC zp
@next:
    DEC     $04
    BPL     @more
    CYC     2                           ; BPL, RTS
    CYC     6
    RTS
@more:
    CYC     3
    JMP     @sprite
@full:
    CYC     3                           ; BEQ taken, RTS
    CYC     6
@charge:
    RTS
@hide_y:
    CYC     2
    INY
@hide:                                  ; LDA # 2, STA abs,X 5, BNE 3, DEC zp 5
    CYC     2
    STORE   4, 1
    CYC     3
    STORE   3, 2
    LDA     #$F8
    STA     OAM,x
    JMP     @next
@right_off:                             ; x 256 and up: below 256 + M?
    LDA     WV_MV
    BNE     :+
    JMP     @hide
:
    LDA     OAM+3,x
    CMP     WV_MV
    BCC     :+
    JMP     @hide
:   LDA     #$01
    BNE     @copy
@left_off:                              ; x below 0: -256 + low >= -M?
    LDA     WV_MV
    BNE     :+
    JMP     @hide
:   LDA     OAM+3,x
    CLC
    ADC     WV_MV
    BCS     :+
    JMP     @hide
:
    LDA     #$FF
@copy:                                  ; to the second page, then hidden here as the game does
    STA     WV_T0
    LDA     WV_P2FULL
    BEQ     :+
    JMP     @hide
:   STX     WV_X
    LDA     OAM,x
    STA     WV_SPY
    LDA     OAM+1,x
    STA     WV_T1
    LDA     OAM+2,x
    STA     WV_T2
    LDA     OAM+3,x
    LDX     WV_P2
    STA     EXTRA_OAM+3,x
    LDA     WV_SPY
    STA     EXTRA_OAM,x
    LDA     WV_T1
    STA     EXTRA_OAM+1,x
    LDA     WV_T2
    STA     EXTRA_OAM+2,x
    LDA     WV_T0
    STA     EXTRA_SPRHI,x
    LDA     WV_TFLAG
    STA     EXTRA_SPRHI+1,x
    INX
    INX
    INX
    INX
    STX     WV_P2
    BNE     :+
    INC     WV_P2FULL
:   LDX     WV_X
    JMP     @hide

; Every sprite of an object placed in a margin (or a picture of the reserve) on the second page,
; the x in 16 bits from WV_SH:$13, shown within the margins (the console's page untouched).
wide_sprites_all2:
@loop:
    INY
    LDA     ($02),y                     ; tile
    STA     WV_T1
    LDA     $12                         ; y
    CLC
    ADC     ($05),y
    STA     WV_SPY
    LDA     ($05),y
    BMI     @up
    BCC     @y_ok
    BCS     @hide_y
@up:
    BCS     @y_ok
@hide_y:
    INY
    JMP     @more
@y_ok:
    INY
    LDA     ($02),y                     ; attributes
    EOR     $10
    ORA     $11
    STA     WV_T2
    LDA     ($05),y                     ; x = S + signed offset, 16-bit
    STA     WV_T0
    LDA     $13
    CLC
    ADC     WV_T0
    STA     WV_SL
    LDA     WV_T0
    BMI     @neg
    LDA     WV_SH
    ADC     #$00
    JMP     @high
@neg:
    LDA     WV_SH
    ADC     #$FF
@high:
    STA     WV_T0                       ; the high byte
    BEQ     @put                        ; on the screen: high 0
    CMP     #$01
    BEQ     @right
    CMP     #$FF
    BNE     @more
    LDA     WV_SL                       ; x < 0: x + M >= 0?
    CLC
    ADC     WV_M
    BCC     @more
    BCS     @put
@right:
    LDA     WV_SL                       ; 256 <= x < 256 + M?
    CMP     WV_M
    BCS     @more
@put:
    LDA     WV_P2FULL
    BNE     @more
    LDX     WV_P2
    LDA     WV_SPY
    STA     EXTRA_OAM,x
    LDA     WV_T1
    STA     EXTRA_OAM+1,x
    LDA     WV_T2
    STA     EXTRA_OAM+2,x
    LDA     WV_SL
    STA     EXTRA_OAM+3,x
    LDA     WV_T0
    STA     EXTRA_SPRHI,x
    LDA     WV_TFLAG
    STA     EXTRA_SPRHI+1,x
    INX
    INX
    INX
    INX
    STX     WV_P2
    BNE     @more
    INC     WV_P2FULL
@more:
    DEC     $04
    BMI     @rts
    JMP     @loop
@rts:
    RTS
; ---------------------------------------------------------------------------- ;
; The play loop's sprite build (bank 5's draw $CAB8, bank 4's $CACE, in place of JSR $C21E): the
; build's start, then the reserve's asleep pictures (on the second page).
wide_play_build5:
    HOLD_IN
    JSR     HIDE_REST
    LDA     #$00
    BEQ     wide_pictures
wide_play_build4:
    HOLD_IN
    JSR     HIDE_REST
    LDA     #$01
wide_pictures:
    STA     WV_BANK
    LDA     WIDE_OPTIONS                ; no_slowdown: the play frame's 255 lines (wide_clock's, which
    AND     #OPT_NO_SLOWDOWN            ; this build's wide_build has just set back to 0)
    BEQ     :+
    LDA     #NO_SLOWDOWN_LINES
    STA     WIDE_OVERCLOCK
:
    LDA     WV_MO
    BNE     :+
    RTS
:   JSR     wide_intro
    BNE     :+
    RTS
:   LDY     #RECORDS - 1
@record:
    LDA     WV_RF,y
    CMP     #$02
    BNE     @next
.ifndef NOPIC
    STY     WV_Y
    JSR     wide_picture
    LDY     WV_Y
.endif
@next:
    DEY
    BPL     @record
    LDX     #$0F                        ; the hidden objects, drawn as the game would draw them
@hidden:                                ; (held), each kept hidden while the original would have
    LDA     WV_HID,x                    ; removed it
    BEQ     @hnext
    LDA     OBJ_ACTIVE,x
    BEQ     :+
    LDA     #$00                        ; taken by the game meanwhile (its leftovers kept no more)
    STA     WV_HID,x
    STA     WV_SVAL,x
    BEQ     @hnext
:   STX     WV_HX2
    JSR     wide_unhide
    LDA     OBJ_XLO,x                   ; its screen x, as the draw's $8037
    SEC
    SBC     CAM_LO
    STA     OBJ_SX,x
    LDA     OBJ_XHI,x
    SBC     CAM_HI
    STA     WV_SH                       ; (on the camera's screen too: still the hack's own object)
    LDA     #$01
    STA     WV_PASS
    STA     WV_ALL2                     ; every sprite on the second page: the game's draw after
    LDA     $96                         ; this one finds its page as the original's
    STA     WV_S96
    STX     $96                         ; the draw loop's slot, as the game's loop sets it
    HOLD_ON
    LDA     WV_BANK
    BNE     :+
    JSR     OBJ_DRAW5
    JMP     :++
:   JSR     OBJ_DRAW4
:   HOLD_OFF
    LDA     WV_S96
    STA     $96
    LDA     #$00
    STA     WV_PASS
    STA     WV_ALL2
    STA     WV_TFLAG
    LDX     WV_HX2
    LDA     OBJ_ACTIVE,x
    BMI     :+
    LDA     #$00                        ; removed by the draw (past the wide view's band): its slot
    STA     WV_HID,x                    ; as the original has it
    JSR     stale_load
    JMP     @hnext
:   JSR     wide_hide
@hnext:
    DEX
    CPX     #$02
    BCS     @hidden
@rts:
    RTS

; Z set during a stage's intro (Darkwing's state 9, or $12 after a death, $D517: the sprite tiles
; are the intro's until it ends, $D560): nothing of the margins drawn then.
wide_intro:
    LDA     STATE
    CMP     #$09
    BEQ     :+
    CMP     #$12
:   RTS

; The picture of record Y (bank 5's tables with WV_BANK 0, bank 4's with 1): its first state's first
; frame, drawn as the game draws an object of the margins (every sprite on the second page).
wide_picture_out:
    RTS
wide_picture:
    LDA     WV_RXL,y                    ; screen x
    SEC
    SBC     CAM_LO
    STA     WV_SL
    LDA     WV_RXH,y
    SBC     CAM_HI
    STA     WV_SH
    LDA     WV_RY,y                     ; screen y, as the game's (lines 0-239 of a screen)
    SEC
    SBC     CAM_YLO
    BCS     :+
    SBC     #$0F
    CLC
:   STA     $12
    LDA     WV_RYH,y
    SBC     CAM_YHI
    BNE     wide_picture_out
    LDA     WV_M
    JSR     wide_within
    BCS     wide_picture_out
    LDA     WV_RA,y                     ; hidden (flags bit 3, as the draw's $8136)
    AND     #$08
    BNE     wide_picture_out
    LDA     WV_SL
    STA     $13
    LDA     WV_RA,y                     ; flip and priority
    AND     #$40
    STA     $10
    BEQ     :+
    LDA     #$01
:   STA     $11
    LDA     WV_RA,y
    AND     #$20
    STA     WV_T2
    LDA     WV_RS,y
    TAX
    LDA     WV_BANK
    BNE     @bank4
    LDA     STATE_LO5,x
    STA     $00
    LDA     STATE_HI5,x
    STA     $01
    LDY     #$02
    LDA     ($00),y                     ; the first frame
    BEQ     wide_picture_out
    TAX
    LDY     #$00
    LDA     ($00),y
    BMI     :+
    LDA     SPRITES_LO5,x
    STA     $02
    LDA     SPRITES_HI5,x
    STA     $03
    JMP     @sprites5
:   LDA     SPRITES2_LO5,x
    STA     $02
    LDA     SPRITES2_HI5,x
    STA     $03
@sprites5:
    JSR     @count
    LDA     OFFSETS_LO5,x
    SEC
    SBC     #$02
    STA     $05
    LDA     OFFSETS_HI5,x
    SBC     #$00
    STA     $06
    JMP     @draw
@bank4:
    LDA     STATE_LO4,x
    STA     $00
    LDA     STATE_HI4,x
    STA     $01
    LDY     #$02
    LDA     ($00),y
    BEQ     @rts
    TAX
    LDA     SPRITES_LO4,x
    STA     $02
    LDA     SPRITES_HI4,x
    STA     $03
    JSR     @count
    LDA     OFFSETS_LO4,x
    SEC
    SBC     #$02
    STA     $05
    LDA     OFFSETS_HI4,x
    SBC     #$00
    STA     $06
@draw:
    LDA     WV_T2
    STA     $11
    LDA     #$01
    STA     WV_ALL2
    LDA     #$00
    STA     WV_TFLAG
    LDA     WV_TINT_ON
    BEQ     :+
    LDA     #$01
    STA     WV_TFLAG
:   LDY     #$01
    JSR     wide_sprites
    LDA     #$00
    STA     WV_ALL2
    STA     WV_TFLAG
@rts:
    RTS
@count:                                 ; $04 the sprites less one, X the offsets' list
    LDY     #$00
    LDA     ($02),y
    STA     $04
    INY
    LDA     ($02),y
    CLC
    ADC     $11
    TAX
    RTS

; ---------------------------------------------------------------------------- ;
; The stage list.

; The window of the list's scan (in the play loop, $CA6B and $DEA1, in place of JSR $8090; bank 4
; mapped): the camera's screen, M wider each side within the section the camera can scroll
; through (the grid's screens joined to the camera's, bit 6 of their flags), then the game's
; scan, then the reserve's records tried again.
wide_scan:
    HOLD_IN
    LDA     #$FF
    STA     WV_HOV
    JSR     SCAN                        ; the game's scan, the original's window: the original's time
    JSR     wide_hand_over
    LDA     WV_MO
    BEQ     @rts
    HOLD_ON                             ; then the hack's: the same scan through the wide window,
    JSR     wide_show_all               ; on its own indices, held (the hidden objects shown, so that
    JSR     wide_window                 ; the game's spawn sees them alive)
    JSR     wide_swap_window
    LDA     #$01
    STA     WV_WIDE
    JSR     SCAN
    LDA     #$00
    STA     WV_WIDE
    JSR     wide_swap_window
    JSR     wide_retry
    JSR     wide_hide_all
    HOLD_OFF                            ; (the entries made in the margins hidden)
@rts:
    RTS

; The list's window indices: the game's ($70, $71) and the hack's wide ones swapped.
wide_swap_window:
    LDA     $70
    LDY     WV_I70
    STA     WV_I70
    STY     $70
    LDA     $71
    LDY     WV_I71
    STA     WV_I71
    STY     $71
    RTS

; The stage's (or a room's) list started ($DE9E, in place of JSR $8040): the records and the
; asleep marks dropped, the game's first entry at the camera, then at the wide window's left.
wide_scan_start:
    HOLD_IN
    LDA     #$00
    LDX     #RECORDS - 1
:   STA     WV_RF,x
    DEX
    BPL     :-
    LDX     #$0F
:   STA     WV_SLEEP,x
    DEX
    BPL     :-
    JSR     wide_drop_hidden            ; a new list: the game has cleared every slot
    JSR     SCAN_START                  ; the game's, the original's window
    LDY     $70                         ; the hack's wide indices from it
    STY     WV_I70
    STY     WV_I71
    LDA     WV_MO
    BEQ     @rts
    HOLD_ON
    JSR     wide_window
    LDY     $70                         ; back while the entries before are within the window's
@back:                                  ; left part, on the camera's screen row
    TYA
    BEQ     @set
    DEY
    LDA     (LIST_YHI),y
    CMP     CAM_YHI
    BNE     @stop
    LDA     (LIST_XLO),y
    SEC
    SBC     WV_WLL
    LDA     (LIST_XHI),y
    SBC     WV_WLH
    BCS     @back
@stop:
    INY
@set:
    STY     WV_I70
    STY     WV_I71
    HOLD_OFF
@rts:
    RTS

; The window: [WL, WR] = [camera - MO, camera + 255 + MO] within the section.
wide_window:
    LDA     CAM_LO                      ; WL = camera - MO
    SEC
    SBC     WV_MO
    STA     WV_WLL
    LDA     CAM_HI
    SBC     #$00
    STA     WV_WLH
    BCC     @left_first                 ; before the stage's first pixel
    LDA     CAM_HI                      ; the camera's screen joined to the one on its left?
    BEQ     @left_first
    LDY     GRID_INDEX
    LDA     (FLAGS),y
    AND     #$40
    BEQ     @left_first
    DEY
    LDA     (SCREENS),y
    BNE     @right
@left_first:
    LDA     WV_WLH                      ; the section starts at the camera's screen
    CMP     CAM_HI
    BEQ     @right
    LDA     #$00
    STA     WV_WLL
    LDA     CAM_HI
    STA     WV_WLH
@right:
    LDA     CAM_LO                      ; WR = camera + 255 + MO
    CLC
    ADC     #$FF
    STA     WV_WRL
    LDA     CAM_HI
    ADC     #$00
    STA     WV_WRH
    LDA     WV_WRL
    CLC
    ADC     WV_MO
    STA     WV_WRL
    LDA     WV_WRH
    ADC     #$00
    STA     WV_WRH
    LDA     CAM_HI                      ; the screens joined on the right: the section's end
    STA     WV_T0
    LDY     GRID_INDEX
@join:
    LDA     WV_T0
    CMP     WV_WRH
    BCS     @rts                        ; the window ends within the screens joined
    CMP     GRID_LAST
    BCS     @cut
    INY
    LDA     (FLAGS),y
    AND     #$40
    BEQ     @cut
    LDA     (SCREENS),y
    BEQ     @cut
    INC     WV_T0
    BNE     @join
@cut:
    LDA     #$FF                        ; the last pixel of screen T0
    STA     WV_WRL
    LDA     WV_T0
    STA     WV_WRH
@rts:
    RTS

; An entry's x in the scan's window (bank 4 $80DE, in place of SEC / SBC $FC / LDA ($74),Y /
; STA $01 / SBC $FD; then on to its BNE $80FB; A and $00 the x's low byte, Y the entry): Z set
; when on the camera's screen (the original), or with a margin within the wide window. $01 the
; x's high byte (the spawn's).
wide_spawn_x:
    HOLD_IN
    STA     $00                         ; the game's STA $00 (the site's JMP as its cycles)
    CHARGE  2                           ; SEC
    CHARGE  3                           ; SBC zp
    PHA
    TYA                                 ; LDA ($74),Y: a page crossed, a cycle more
    CLC
    ADC     LIST_XHI
    BCC     :+
    GOON    1
:   PLA
    CHARGE  5
    STORE   2, 1                        ; STA $01
    CHARGE  3                           ; SBC zp
    LDA     (LIST_XHI),y
    STA     $01
    LDA     $00
    SEC
    SBC     CAM_LO
    LDA     $01
    SBC     CAM_HI
    BEQ     @rts                        ; the camera's screen
    LDA     WV_WIDE                     ; the game's own scan: the original's test
    BEQ     @no
    LDA     $00                         ; x - WL >= 0
    SEC
    SBC     WV_WLL
    LDA     $01
    SBC     WV_WLH
    BCC     @no
    LDA     WV_WRL                      ; WR - x >= 0
    SEC
    SBC     $00
    LDA     WV_WRH
    SBC     $01
    BCC     @no
    LDA     #$00
@rts:
    JMP     $80E7                       ; the game's BNE
@no:
    LDA     #$01
    JMP     $80E7

; The spawn's free slot (bank 4 $8126, in place of its search of slots 15 to 5; Y the entry, $00-$03
; its place): on the camera's screen the original's search; in a margin, with the reserve two
; enemy slots stay free, asleep pictures (slotless) take none, and a spawn that cannot be made
; waits in a record, tried again each frame until the original's place.
wide_slot:
    HOLD_IN
    LDA     WV_HOV                      ; one scan makes several entries: the last one's hand-over
    BMI     :+                          ; is done before this spawn (or its copy hidden again when
    TYA                                 ; its spawn was not made)
    PHA
    JSR     wide_hand_over
    PLA
    TAY
:   LDA     WV_WIDE                     ; the game's own scan: a hidden object of this entry (the
    BNE     @nodup                      ; original has removed it, or never made it) is handed over
    LDX     #$0F                        ; to the game, in the slot the original's spawn takes
@dup:
    LDA     WV_HID,x
    BEQ     :+
    TYA
    CMP     WV_HE,x
    BNE     :+
    JSR     wide_hand_save
:   DEX
    CPX     #FIRST_ENEMY
    BCS     @dup
@nodup:
    LDA     #$00
    STA     WV_FREE
    LDX     #$FF
    STX     WV_X
    STX     WV_OX
    LDX     #$0F
@count:
    LDA     OBJ_ACTIVE,x
    BMI     @busy
    LDA     WV_OX                       ; the first free slot from 15 down, as the game's search
    BPL     :+                          ; sees it (a hidden object's slot is free to it)
    STX     WV_OX
:   LDA     WV_HID,x                    ; the hack's: a hidden object's slot is not free
    BNE     @busy
    INC     WV_FREE
    LDA     WV_X
    BPL     @busy
    STX     WV_X
@busy:
    DEX
    CPX     #$04
    BNE     @count
    LDA     $00                         ; on the camera's screen?
    SEC
    SBC     CAM_LO
    LDA     $01
    SBC     CAM_HI
    BEQ     @original
    LDA     WV_MO
    BEQ     @original
.ifdef WAITALL                          ; the test build: every margin spawn waits
    JMP     @wait
.endif
    LDA     WV_FRZ                      ; a margin's: an asleep picture
    BEQ     :+
    LDA     WV_SLOTLESS
    BEQ     :+
    LDA     #$02
    JSR     wide_record
    JMP     SPAWN_NONE
:   LDA     WV_RES                      ; the reserve: two slots kept free
    BEQ     :+
    LDA     WV_FREE
    CMP     #RESERVE_KEEP + 1
    BCC     @wait
:   LDX     WV_X
    BMI     @wait
    JSR     wide_unrecord
    LDX     WV_X
    JSR     stale_save                  ; the slot as the original has it, before the held spawn
    JMP     SPAWN_SLOT
@wait:
    LDA     #$01
    JSR     wide_record
    JMP     SPAWN_NONE
@original:
    JSR     wide_unrecord               ; its last try at the original's place: the game's search,
    LDA     #$0F                        ; its instructions given back in turn (LDX # 2 and the first
    STA     WV_SC                       ; LDA's first 3 cycles as the site's JMP 3)
    CHARGE  1
    LDA     WV_OX
    BMI     @none_all
@try:
    LDA     WV_SC
    CMP     WV_OX
    BNE     @taken
    CHARGE  3                           ; BPL taken
    LDX     WV_OX                       ; the original's slot, always (a hidden object there moves
    JSR     take_slot                   ; out, the slot as the original left it)
@take:
    LDA     WV_HOV                      ; a hand-over: the game's spawn in the original's slot; the
    BMI     :+                          ; copy in that slot itself (its bytes kept by hand_save):
    CPY     WV_HOE                      ; (this spawn the hand-over's entry's)
    BNE     :+
    STX     WV_HOX                      ; the slot as the original left it, the spawn's own bytes
    CPX     WV_HOV                      ; on the original's leftovers
    BNE     :+
    JSR     stale_load
:   LDA     #$00                        ; the game's own object in it from now: no leftovers kept
    STA     WV_SVAL,x
    JMP     SPAWN_SLOT
@taken:
    CHARGE  2                           ; BPL, DEX, CPX #
    CHARGE  2
    CHARGE  2
    LDA     WV_SC
    CMP     #$05
    BEQ     @none
    CHARGE  3                           ; BNE taken, LDA abs,X
    CHARGE  4
    DEC     WV_SC
    JMP     @try
@none_all:                              ; no slot free to the game's search either: its 11 tries
    LDA     #$0F
    STA     WV_SC
@none_try:
    CHARGE  2
    CHARGE  2
    CHARGE  2
    LDA     WV_SC
    CMP     #$05
    BEQ     @none
    CHARGE  3
    CHARGE  4
    DEC     WV_SC
    JMP     @none_try
@none:
    CHARGE  2                           ; BNE (then the game's RTS)
    JMP     SPAWN_NONE

; Record entry Y in the reserve as A (1 waiting, 2 picture), its place from $00-$03, its first
; state and flags from its kind (bank 4's table); a full reserve keeps its records (the entry
; waits for the game's scan to come back to it, as the original's when no slot is free).
wide_record:
    STA     WV_T0
    STY     WV_Y
    LDX     #RECORDS - 1
:   LDA     WV_RF,x                     ; already there
    BEQ     :+
    TYA
    CMP     WV_RE,x
    BEQ     @set
:   DEX
    BPL     :--
    LDX     #RECORDS - 1
:   LDA     WV_RF,x                     ; a free record
    BEQ     @set
    DEX
    BPL     :-
    LDY     WV_Y
    RTS
@set:
    LDA     WV_T0
    STA     WV_RF,x
    TYA
    STA     WV_RE,x
    LDA     $00
    STA     WV_RXL,x
    LDA     $01
    STA     WV_RXH,x
    LDA     $02
    STA     WV_RY,x
    LDA     $03
    STA     WV_RYH,x
    LDA     #<KIND_TABLE                ; the kind's flags and first state, read as the spawn
    STA     $04                         ; reads them ($8153-$8183): ($04) = $8AB3, its high
    LDA     (LIST_KIND),y               ; byte plus the kind's bit 6, Y = 4 x the kind
    ASL     A
    ASL     A
    TAY
    LDA     #>KIND_TABLE
    ADC     #$00
    STA     $05
    LDA     ($04),y
    STA     WV_RA,x
    INY
    INY
    LDA     ($04),y
    STA     WV_RS,x
    LDA     WV_RS,x                     ; facing Darkwing, as the spawn ($F7EE / $F808), but
    CMP     #$1C                        ; the states the spawn leaves as they are ($8194)
    BEQ     @face
    CMP     #$1D
    BEQ     @face
    CMP     #$1E
    BEQ     @face
    CMP     #$9B
    BEQ     @face
    CMP     #$56
    BEQ     @face
    CMP     #$22
    BCC     :+
    CMP     #$29
    BCC     @face
:   LDA     WV_RA,x
    AND     #$BF
    STA     WV_RA,x
    LDA     $00
    SEC
    SBC     OBJ_XLO
    LDA     $01
    SBC     OBJ_XHI
    BCS     :+
    LDA     WV_RA,x
    ORA     #$40
    STA     WV_RA,x
@face:
:   LDY     WV_Y
    RTS

; Entry Y out of the reserve.
wide_unrecord:
    LDX     #RECORDS - 1
:   LDA     WV_RF,x
    BEQ     :+
    TYA
    CMP     WV_RE,x
    BNE     :+
    LDA     #$00
    STA     WV_RF,x
:   DEX
    BPL     :--
    RTS

; The reserve's records tried again (after the scan, bank 4 mapped): a record whose entry left the
; window is dropped (the scan makes it again when it comes back); one on the camera's screen gets
; the original's try; one still in a margin is tried with the margin's rules.
wide_retry:
    LDA     #$00                        ; the free enemy slots, once
    STA     WV_FREE
    LDX     #$0F
:   LDA     OBJ_ACTIVE,x
    BMI     :+
    INC     WV_FREE
:   DEX
    CPX     #$04
    BNE     :--
    LDX     #RECORDS - 1
@record:
    LDA     WV_RF,x
    BNE     @filled
    JMP     @next
@filled:
    LDA     WV_RXL,x                    ; on the camera's screen: the original's try
    SEC
    SBC     CAM_LO
    LDA     WV_RXH,x
    SBC     CAM_HI
    BEQ     @try
    LDA     WV_RXL,x                    ; out of the window: dropped (the scan makes it again)
    SEC
    SBC     WV_WLL
    LDA     WV_RXH,x
    SBC     WV_WLH
    BCC     @drop
    LDA     WV_WRL
    SEC
    SBC     WV_RXL,x
    LDA     WV_WRH
    SBC     WV_RXH,x
    BCC     @drop
    LDA     WV_RF,x                     ; a picture stays one while asleep pictures are on
    CMP     #$02
    BNE     @waiting
    LDA     WV_FRZ
    BEQ     @try
    LDA     WV_SLOTLESS
    BEQ     @try
    BNE     @next
@waiting:
    LDA     WV_RES                      ; waiting for a slot: none to give yet
    BEQ     :+
    LDA     WV_FREE
    CMP     #RESERVE_KEEP + 1
    BCC     @next
:   LDA     WV_FREE
    BEQ     @next
@try:
    STX     WV_T2
    LDA     #$00                        ; tried afresh: out of the reserve unless it waits again
    STA     WV_RF,x
    LDY     WV_RE,x
    HOLD_ON
    JSR     ENTRY_TEST
    BNE     :+
    JSR     SPAWN
:   HOLD_OFF
    LDX     WV_T2
    JMP     @next
@drop:
    LDA     #$00
    STA     WV_RF,x
@next:
    DEX
    BMI     @all
    JMP     @record
@all:
    RTS

; The end of a list spawn (bank 4 $818C, in place of LDA #$80 / STA $04D0,X; X the slot, Y kept):
; made in a margin with margin_freeze, it sleeps.
wide_spawned:
    HOLD_IN
    GOON    1                           ; STA abs,X: its last read (the site's JMP its first 3)
    WRITE   1                           ; and its write
    LDA     #$80
    STA     OBJ_ACTIVE,x
    LDA     #$00
    STA     WV_SLEEP,x
    LDA     WV_MO
    BEQ     @rts
    LDA     $00                         ; its x on the camera's screen: awake
    SEC
    SBC     CAM_LO
    LDA     $01
    SBC     CAM_HI
    BEQ     @rts
    LDA     #$01                        ; made in a margin: the original has no such object, it is
    STA     WV_NEWM,x                   ; hidden once the spawn's hold ends
    LDA     WV_FRZ
    BEQ     @rts
    LDA     OBJ_ENTRY,x
    STA     WV_DORM,x
    LDA     #$01
    STA     WV_SLEEP,x
@rts:
    JMP     $8191

; The objects' loops (bank 6 $8008, bank 1 $8808, in place of LDA $04D0,X; then BPL: next slot):
; an asleep enemy is passed over while in a margin; on the screen, or hit, it wakes.
wide_think6:                            ; bank 6 $8008, back at $800B
    HOLD_IN
    LDA     #<$800B
    STA     WV_RTH
    LDA     #>$800B
    BNE     wide_think
wide_think1:                            ; bank 1 $8808, back at $880B
    HOLD_IN
    LDA     #<$880B
    STA     WV_RTH
    LDA     #>$880B
wide_think:
    STA     WV_RTH+1
    HOLD_IN
    LDA     WV_AIH                      ; (a turn that did not come back through $8027: its hold ends)
    BEQ     :+
    JSR     wide_hide_all
    LDA     #$00
    STA     WV_AIH
    HOLD_OFF
:   LDA     WV_HID,x                    ; an object the original has removed (wide_hide): to the
    BEQ     @seen                       ; game's loops an empty slot
    LDA     OBJ_ACTIVE,x
    BEQ     :+
    LDA     #$00                        ; the game made another object there since: it is lost
    STA     WV_HID,x
    STA     WV_SVAL,x
    BEQ     @seen
:   JSR     wide_show_all               ; its turn, held, with the hidden objects shown
    LDA     WV_RTH+1                    ; bank 6's loop: Darkwing's gas against it first, as the
    CMP     #$80                        ; game's own test before the turn ($8032-$8138), held
    BNE     :+
    HOLD_ON
    JSR     wide_hidden_hit
    HOLD_OFF
:   LDA     WV_SLEEP,x
    BEQ     @held
    JSR     @asleep
    BNE     @held                       ; it wakes
    JSR     wide_hide_all               ; asleep: the empty slot's own test
    LDA     #$00
    CHARGE  1                           ; the LDA abs,X's last cycle (the site's JMP its first 3)
    JMP     (WV_RTH)
@held:
    JSR     wide_slots_mask             ; the slots in use before its turn
    STA     WV_PRE1
    STY     WV_PRE0
    HOLD_ON                             ; its whole turn held, up to the loop's next slot
    LDA     #$01                        ; (wide_ai_done gives back the original's empty turn)
    STA     WV_AIH
    LDA     OBJ_ACTIVE,x
    JMP     (WV_RTH)
@seen:
    LDA     WV_SLEEP,x
    BEQ     @run
    JSR     @asleep
    BNE     @run
    LDA     #$00
    CHARGE  1
    JMP     (WV_RTH)
@run:
    LDA     OBJ_ACTIVE,x
    CHARGE  1
    JMP     (WV_RTH)
; Asleep X: Z set while it sleeps on (in a margin, not hit, its slot its own); else it wakes.
@asleep:
    LDA     WV_DORM,x                   ; another object took the slot since
    CMP     OBJ_ENTRY,x
    BNE     @wake
    LDA     OBJ_FLASH,x                 ; hit
    BNE     @wake
    LDA     OBJ_XLO,x
    SEC
    SBC     CAM_LO
    LDA     OBJ_XHI,x
    SBC     CAM_HI
    BEQ     @wake
    LDA     #$00
    RTS
@wake:
    LDA     #$00
    STA     WV_SLEEP,x
    LDA     #$01
    RTS

; Darkwing's gas against a hidden enemy X (bank 6's classes; held, its bytes shown): the game's own
; test of its loop ($8032-$8138), which the hidden slot skips in the game's time (its $0570 bit 6
; the original's). Only with the gas free of 4:3 (MA): its flash's blink and count, $FAAE (the gas
; slots), and on a hit the game's damage: the bounce off ($81C0), the hit points by the gas' state,
; the flash, the gas' end ($F872), or the explosion (class 5) with its sound.
wide_hidden_hit:
    CPX     #FIRST_ENEMY
    BCC     @rts
    LDA     OBJ_XLO,x                   ; on the camera's screen: the gas reaches it in any case
    SEC
    SBC     CAM_LO
    LDA     OBJ_XHI,x
    SBC     CAM_HI
    STA     WV_HSCR                     ; 0: on the screen
    BEQ     :+
    LDA     WV_MA                       ; in a margin: with the gas free of 4:3 alone
    BEQ     @rts
:   LDA     OBJ_HITBOX,x
    AND     #$40
    BEQ     @rts
    LDA     OBJ_FLASH,x
    BEQ     @test
    LSR     A
    LSR     A
    LSR     A
    BCS     @lit
    LDA     OBJ_FLAGS,x
    ORA     #$08
    STA     OBJ_FLAGS,x
    BNE     @count
@lit:
    LDA     OBJ_FLAGS,x
    AND     #$F7
    STA     OBJ_FLAGS,x
@count:
    DEC     OBJ_FLASH,x
@rts:
    RTS
@test:
    LDA     OBJ_FLAGS,x
    AND     #$F7
    STA     OBJ_FLAGS,x
    LDA     WV_HSCR                     ; on the screen it counts as shown, as the game's draw would
    BNE     :+                          ; have marked it (bit 7, for this test alone)
    LDA     OBJ_FLAGS,x
    ORA     #$80
    STA     OBJ_FLAGS,x
:   JSR     $FAAE
    PHP
    LDA     OBJ_FLAGS,x
    AND     #$7F
    STA     OBJ_FLAGS,x
    PLP
    BCS     @rts
    LDA     $04E0,x
    CMP     #$34
    BEQ     @above
    CMP     #$1E
    BNE     @points
@above:
    LDY     $0F
    LDA     OBJ_YLO,y
    CMP     OBJ_YLO,x
    BCS     @bounce
    SEC
    SBC     OBJ_YLO,x
    CMP     #$FC
    BCS     @bounce
@points:
    LDA     $05A0,x
    BPL     :+
@bounce:
    JMP     $81C0
:   BEQ     @kill
    LDA     #$1D
    JSR     $F850
    LDY     $0F
    LDA     OBJ_ANIM,y
    CMP     #$13
    BEQ     @one
    CMP     #$14
    BEQ     @one
    CMP     #$16
    BEQ     @one
    CMP     #$19
    BEQ     @one
    CMP     #$1A
    BEQ     @one
    CMP     #$18
    BEQ     @two
    DEC     $05A0,x
@two:
    DEC     $05A0,x
@one:
    DEC     $05A0,x
    LDA     $05A0,x
    BMI     @kill
    LDA     #$0F
    STA     OBJ_FLASH,x
    JMP     @gas_ends
@kill:
    LDA     $04E0,x
    CMP     #$05
    BNE     :+
    RTS
:   JSR     @gas_ends
    LDA     #$80
    STA     OBJ_ACTIVE,x
    LDA     #$00
    STA     OBJ_HITBOX,x
    STA     $0540,x
    LDA     #$FF
    STA     OBJ_ENTRY,x
    LDA     #$05
    STA     $04E0,x
    LDA     #$44
    STA     $0550,x
    LDA     #$03
    STA     $0560,x
    LDA     #$80
    STA     $0530,x
    LDA     #$1E
    JMP     $F850
@gas_ends:                              ; the gas ends on it, unless the gas class 7 or states $17-$18
    LDY     $0F
    LDA     $04E0,y
    CMP     #$07
    BEQ     :+
    LDA     OBJ_ANIM,y
    CMP     #$17
    BEQ     :+
    CMP     #$18
    BEQ     :+
    JSR     $F872
:   RTS

; The objects' loops' next slot (bank 6 $8027, bank 1 $8827, in place of INC $4D / LDX $4D, 8
; cycles as the site's JSR and NOP): after the held turn of an object the original has removed,
; it is hidden again, the hold ends and the original's turn of an empty slot is given back
; (LDA abs,X 4, BPL taken 3, INC 5, LDX 3: 15, less the JSR 6 at $8008 and this site's NOP 2).
wide_ai6:                               ; bank 6 $8027, back at $802B
    HOLD_IN
    LDA     #<$802B
    STA     WV_RAI
    LDA     #>$802B
    BNE     wide_ai_done
wide_ai1:                               ; bank 1 $8827, back at $882B
    HOLD_IN
    LDA     #<$882B
    STA     WV_RAI
    LDA     #>$882B
wide_ai_done:
    STA     WV_RAI+1
    HOLD_IN
    LDA     WV_AIH
    BNE     :+
    WRITE   2                           ; INC zp: its writes (the site's JMP its 3 reads)
    CHARGE  3                           ; LDX zp
    JMP     @next
:
    STX     WV_HX2                      ; what its turn made (a shot, a child) is the hack's too
    JSR     wide_slots_mask             ; (in use now and not before: A slots 15-8, Y 7-0)
    LDA     WV_PRE0
    EOR     #$FF
    AND     WV_T8
    TAY
    LDA     WV_PRE1
    EOR     #$FF
    AND     WV_T9
    LDX     #$0F
@mark:
    LSR     A                           ; (bit 0 slot 15, then down)
    BCC     @nomark
    PHA
    LDA     #$01
    STA     WV_HID,x
    JSR     wide_v70_new
    PLA
@nomark:
    DEX
    CPX     #$07
    BNE     @mark
    TYA
@mark0:
    LSR     A
    BCC     @nomark0
    PHA
    LDA     #$01
    STA     WV_HID,x
    JSR     wide_v70_new
    PLA
@nomark0:
    DEX
    CPX     #$01
    BNE     @mark0
    LDX     WV_HX2
    JSR     wide_hide_all
    LDA     WV_AIH
    PHA
    LDA     #$00
    STA     WV_AIH
    HOLD_OFF
    PLA
    CMP     #$02
    BEQ     :+                          ; removed at an edge (wide_edge_gone): its turn's end alone
    CHARGE  1                           ; the original's empty slot: the LDA abs,X's last cycle,
    CHARGE  3                           ; BPL taken,
:   STORE   3, 2                        ; INC zp,
    CHARGE  3                           ; LDX zp
@next:
    INC     $4D
    LDX     $4D
    JMP     (WV_RAI)

; ---------------------------------------------------------------------------- ;
; The objects the original has removed. The original removes an object 16 pixels past the screen
; across (and Darkwing's gas at once, in some states), at its draw; the hack keeps it in the
; margins. From that draw on, its slot is hidden: the four bytes the game's removal writes
; ($04D0 0, $04C0 0, $0570 0, $0590 $FF) are put in place of its own, kept here, so that every loop
; of the game over the slots sees the original's empty slot and takes the original's time. Its
; turn (wide_think) and its draw (wide_pictures) are the hack's: held, with the hidden objects
; shown. A slot the game takes meanwhile (its own search sees it free) drops the hidden object.
wide_hide:                              ; X: hide it
    LDA     OBJ_ACTIVE,x
    STA     WV_HA,x
    LDA     OBJ_FLASH,x
    STA     WV_HF,x
    LDA     OBJ_HITBOX,x
    STA     WV_HB,x
    LDA     OBJ_ENTRY,x
    STA     WV_HE,x
    LDA     #$00
    STA     OBJ_ACTIVE,x
    STA     OBJ_FLASH,x
    LDA     WV_V70,x                    ; $0570: the original's (0 by its draw's removal, the
    STA     OBJ_HITBOX,x                ; object's own by $FA9A's)
    LDA     #$FF
    STA     OBJ_ENTRY,x
    LDA     #$01
    STA     WV_HID,x
    RTS
; A new object of the hack's in slot X (the original's slot empty): the $0570 the original left
; there, kept by stale_save before the spawn, else 0.
wide_v70_new:
    LDA     WV_SVAL,x
    BEQ     :+
    LDA     WV_STALE + $170,x
:   STA     WV_V70,x
    RTS
; Slot X's 27 columns ($0400-$05A0) as the original has them while empty: kept when the original
; removes the object (stale_save), put back when the game takes the slot again and the hidden
; object leaves it (stale_load): the game's spawn sets some columns only, the rest are the
; original's leftovers. X, Y kept.
stale_save:
    LDA     #$01
    STA     WV_SVAL,x
    TXA
    PHA
:   LDA     $0400,x
    STA     WV_STALE,x
    CPX     #$B0                        ; $0500-$05A0 only ($05B0 on: the HUD list, the score)
    BCS     @s2
    LDA     $0500,x
    STA     WV_STALE + $100,x
@s2:
    TXA
    CLC
    ADC     #$10
    TAX
    BCC     :-
    PLA
    TAX
    RTS
stale_load:
    LDA     WV_SVAL,x                   ; none kept (the game has used the slot since): as it is
    BEQ     @rts
    LDA     #$00
    STA     WV_SVAL,x
    TXA
    PHA
:   LDA     WV_STALE,x
    STA     $0400,x
    CPX     #$B0
    BCS     @l2
    LDA     WV_STALE + $100,x
    STA     $0500,x
@l2:
    TXA
    CLC
    ADC     #$10
    TAX
    BCC     :-
    PLA
    TAX
@rts:
    RTS

wide_unhide:                            ; X: its own bytes back (still marked)
    LDA     WV_HA,x
    STA     OBJ_ACTIVE,x
    LDA     WV_HF,x
    STA     OBJ_FLASH,x
    LDA     WV_HB,x
    STA     OBJ_HITBOX,x
    LDA     WV_HE,x
    STA     OBJ_ENTRY,x
    RTS
wide_show_all:                          ; every hidden object shown (X, Y and the flags' A kept)
    LDA     #$01
    STA     WV_SHOWN
    STX     WV_HX
    LDX     #$0F
@next:
    LDA     WV_HID,x
    BEQ     @skip
    LDA     OBJ_ACTIVE,x                ; taken by the game meanwhile: dropped
    BEQ     :+
    LDA     #$00
    STA     WV_HID,x
    STA     WV_SVAL,x
    BEQ     @skip
:   JSR     wide_unhide
@skip:
    DEX
    CPX     #$02
    BCS     @next
    LDX     WV_HX
    RTS
wide_hide_all:                          ; every marked object hidden again (gone: dropped)
    LDA     #$00
    STA     WV_SHOWN
    STX     WV_HX
    LDX     #$0F
@next:
    LDA     WV_HID,x
    BEQ     @skip
    LDA     OBJ_ACTIVE,x
    BMI     :+
    LDA     #$00                        ; removed or ended in its turn: its slot as the original has
    STA     WV_HID,x                    ; it
    JSR     stale_load
    JMP     @skip
:   JSR     wide_hide
@skip:
    DEX
    CPX     #$02
    BCS     @next
    LDX     WV_HX
    RTS
wide_slots_mask:                        ; A: bit 7-0 the slots 15-8 in use ($04D0 bit 7), Y: 7-0
    STX     WV_HX
    LDX     #$08
:   LDA     OBJ_ACTIVE+7,x
    ASL     A
    ROR     WV_T9
    DEX
    BNE     :-
    LDX     #$08
:   LDA     OBJ_ACTIVE-1,x
    ASL     A
    ROR     WV_T8
    DEX
    BNE     :-
    LDY     WV_T8
    LDA     WV_T9
    LDX     WV_HX
    RTS
; A hand-over (wide_slot, the game's own scan making entry Y again while hidden object X has it):
; X's own bytes kept (its 27 columns $0400-$05A0, then its four hidden ones), its record dropped;
; the game's spawn then runs in the original's slot, in the original's time; after the scan
; (wide_hand_over, held) that slot takes the object back: the game's own object from then on.
wide_hand_save:
    STX     WV_HOV
    STY     WV_E
    STY     WV_HOE
    LDA     #$FF
    STA     WV_HOX
    LDY     #$00
    JSR     wide_columns
    LDY     WV_E
    LDA     #$00
    STA     WV_HID,x
    RTS
wide_hand_over:
    LDA     WV_HOV
    BPL     :+
    RTS
:
    LDX     WV_HOX
    BPL     :+
    JMP     @none                       ; no spawn made after all: the object lost
:   LDY     WV_HOV                      ; an asleep copy has not moved since its spawn: the game's
    LDA     WV_SLEEP,y                  ; fresh spawn is the original's, kept as it is (the copy's
    BNE     @left                       ; held draws and turns wrote its shown flag and counters)
    LDA     WV_HBUF + 15                ; nor one past the original's band (16 pixels off the
    SEC                                 ; screen): the game's draw would remove it at once, the
    SBC     CAM_LO                      ; entry lost to the game
    STA     WV_SL
    LDA     WV_HBUF + 16
    SBC     CAM_HI
    STA     WV_SH
    LDA     #$10
    JSR     wide_within
    BCS     @left
    LDY     WV_HOV
    LDA     WV_HBUF + 15                ; nor one woken at the same place as the spawn (woken this
    CMP     OBJ_XLO,x                   ; frame on reaching the screen, or one that does not walk):
    BNE     :+                          ; its x and y (columns $04F0-$0520) the fresh spawn's
    LDA     WV_HBUF + 16
    CMP     OBJ_XHI,x
    BNE     :+
    LDA     WV_HBUF + 17
    CMP     OBJ_YLO,x
    BNE     :+
    LDA     WV_HBUF + 18
    CMP     OBJ_YHI,x
    BEQ     @left
:
    HOLD_ON
    LDY     #$01
    JSR     wide_columns
    LDY     WV_HOV
    LDA     WV_HA,y
    STA     OBJ_ACTIVE,x
    LDA     WV_HF,y
    STA     OBJ_FLASH,x
    LDA     WV_HB,y
    STA     OBJ_HITBOX,x
    LDA     WV_HE,y
    STA     OBJ_ENTRY,x
    LDA     WV_SLEEP,y
    STA     WV_SLEEP,x
    LDA     WV_DORM,y
    STA     WV_DORM,x
    LDA     #$00                        ; the game's own object now: not the hack's (its spawn in
    STA     WV_NEWM,x                   ; a margin marked it new), no leftovers kept
    STA     WV_HID,x
    STA     WV_SVAL,x
    HOLD_OFF
@left:                                  ; the copy's own slot, left: as the original has it, empty
    LDX     WV_HOX                      ; (the game's spawn the game's own, even made past the
    LDA     #$00                        ; screen: not hidden as new)
    STA     WV_NEWM,x
    LDX     WV_HOV
    CPX     WV_HOX
    BEQ     @end
    JSR     stale_load
    LDA     #$00
    STA     WV_SLEEP,x
    STA     WV_DORM,x
    JMP     @end
@none:                                  ; no spawn made after all: hidden again, as it was
    LDX     WV_HOV
    LDA     #$01
    STA     WV_HID,x
@end:
    LDA     #$FF
    STA     WV_HOV
@rts:
    RTS
; Slot X's 27 columns of $0400-$05A0: into WV_HBUF (Y 0) or from it (Y 1). $0E-$0F kept.
wide_columns:
    STY     WV_T8
    LDA     $0E
    PHA
    LDA     $0F
    PHA
    STX     $0E
    LDA     #$04
    STA     $0F
    LDY     #$00
    STY     WV_T9
@col:
    LDY     #$00
    LDA     WV_T8
    BNE     @from
    LDA     ($0E),y
    LDY     WV_T9
    STA     WV_HBUF,y
    JMP     @step
@from:
    LDY     WV_T9
    LDA     WV_HBUF,y
    LDY     #$00
    STA     ($0E),y
@step:
    LDA     $0E
    CLC
    ADC     #$10
    STA     $0E
    BCC     :+
    INC     $0F
:   INC     WV_T9
    LDA     WV_T9
    CMP     #$1B                        ; 27 columns, $0400-$05A0: $05B0-$05F0 are the game's globals
    BNE     @col
    PLA
    STA     $0F
    PLA
    STA     $0E
    RTS

; The game takes slot X (its own search found it free): a hidden object there moves to a free
; slot, not a hand-over's copy's, and one the game's gas loop skips while empty ($0570 bit 6
; clear: it reads that byte of an empty slot); none: it is dropped; the slot gets back what the
; original left there. X, Y kept.
take_slot:
    LDA     WV_HID,x
    BEQ     @rts
    TYA
    PHA
    LDY     #$0F
@mv:
    LDA     OBJ_ACTIVE,y
    BMI     @mvn
    LDA     WV_HID,y
    BNE     @mvn
    CPY     WV_HOV
    BEQ     @mvn
    LDA     OBJ_HITBOX,y
    AND     #$40
    BNE     @mvn
    JSR     wide_move_hidden
    JMP     @done
@mvn:
    DEY
    CPY     #FIRST_ENEMY
    BCS     @mv
    LDA     #$00
    STA     WV_HID,x
    JSR     stale_load
@done:
    PLA
    TAY
@rts:
    RTS

; The game's other free-slot search ($FA4C, slots 15 to 5, for children and shots; $FA4E, in
; place of LDA $04D0,Y, then on to its BPL; the site's JMP the LDA's first 3 cycles). The slot it
; finds free: in the game's time, a hidden object there leaves it (take_slot); in a held turn (a
; hidden object's, a margin spawn's), the slot as the original has it is kept first, so that the
; object made there gives the original's leftovers back when it ends. A, the flags as the LDA's.
wide_free:
    HOLD_IN
    CHARGE  1
    LDA     OBJ_ACTIVE,y
    BMI     @busy
    TXA
    PHA
    TYA
    TAX
    LDA     WV_HDEP
    BEQ     @game
    LDA     WV_HID,x
    BNE     :+
    JSR     stale_save
    JMP     :+
@game:
    JSR     take_slot
    LDA     #$00                        ; the game's own object in it: no leftovers kept
    STA     WV_SVAL,x
:   PLA
    TAX
    LDA     OBJ_ACTIVE,y
@busy:
    JMP     $FA51
; Hidden object X to the free slot Y (wide_slot, the original's spawn taking X's slot): its 32
; columns and its records; slot X left with no hack state for the game's object it gets. Slot Y
; keeps the four bytes the game reads of an empty slot ($04C0, $04D0, $0570, $0590: a hidden
; object's own are in WV_HF/HA/HB/HE), as the original left them.
wide_move_hidden:
    STY     WV_T1
    STX     WV_T2
    LDX     #$1A                        ; a hand-over's copy waits in WV_HBUF: kept over the move
:   LDA     WV_HBUF,x
    STA     WV_HBK,x
    DEX
    BPL     :-
    LDX     WV_T2
    JSR     @move
    LDX     #$1A
:   LDA     WV_HBK,x
    STA     WV_HBUF,x
    DEX
    BPL     :-
    LDX     WV_T2
    LDY     WV_T1
    RTS
@move:
    LDX     WV_T1                       ; the free slot as the original has it, kept for when the
    JSR     stale_save                  ; hidden object leaves it
    LDX     WV_T2
    LDY     #$00
    JSR     wide_columns
    JSR     stale_load                  ; slot X back as the original left it
    LDY     WV_T1
    LDA     OBJ_FLASH,y
    PHA
    LDA     OBJ_ACTIVE,y
    PHA
    LDA     OBJ_HITBOX,y
    PHA
    LDA     OBJ_ENTRY,y
    PHA
    LDX     WV_T1
    LDY     #$01
    JSR     wide_columns
    PLA
    STA     OBJ_ENTRY,x
    PLA
    STA     OBJ_HITBOX,x
    STA     WV_V70,x
    PLA
    STA     OBJ_ACTIVE,x
    PLA
    STA     OBJ_FLASH,x
    LDX     WV_T2
    LDY     WV_T1
    LDA     WV_HA,x
    STA     WV_HA,y
    LDA     WV_HF,x
    STA     WV_HF,y
    LDA     WV_HB,x
    STA     WV_HB,y
    LDA     WV_HE,x
    STA     WV_HE,y
    LDA     WV_SLEEP,x
    STA     WV_SLEEP,y
    LDA     WV_DORM,x
    STA     WV_DORM,y
    LDA     WV_NEWM,x
    STA     WV_NEWM,y
    LDA     #$01
    STA     WV_HID,y
    LDA     #$00
    STA     WV_HID,x
    STA     WV_SLEEP,x
    STA     WV_DORM,x
    STA     WV_NEWM,x
    RTS

; Darkwing's gas slot search (bank 7 $CE48, in place of LDA $04D0,X; then BPL: the slot is free,
; the game makes its gas there): a hidden object in a free slot is dropped first, the slot as the
; original left it (its leftovers), as the original's gas finds it.
wide_gas_free:
    HOLD_IN
    CHARGE  1                           ; the LDA abs,X's last cycle (the site's JMP its first 3)
    LDA     OBJ_ACTIVE,x
    BMI     @busy
    LDA     WV_HID,x
    BEQ     @free
    LDA     #$00
    STA     WV_HID,x
    STA     WV_SLEEP,x
    STA     WV_DORM,x
    STA     WV_NEWM,x
    JSR     stale_load
@free:
    LDA     OBJ_ACTIVE,x
@busy:
    JMP     GAS_SEARCH_BPL

; The clear of the objects' RAM (JSR $C838, its callers $C5BD, $C812, $D47C): as wide_clear.
wide_clear_ram:
    HOLD_IN
    JSR     wide_drop_hidden
    JMP     CLEAR_RAM

; The game's own objects made in slot 5 without a search (bank 7 $D2E3, after JSR $F5FC; bank 4
; $9144, STA $04D5): a hidden object there is dropped first, the slot as the original left it.
wide_slot5_drop:                        ; A, X, Y and the flags kept
    PHP
    PHA
    TXA
    PHA
    LDX     #$05
    LDA     WV_HID,x
    BEQ     :+
    LDA     #$00
    STA     WV_HID,x
    STA     WV_SLEEP,x
    STA     WV_DORM,x
    STA     WV_NEWM,x
    JSR     stale_load
:   PLA
    TAX
    PLA
    PLP
    RTS
wide_slot5_jsr:                         ; bank 7 $D2DE, in place of JSR $F5FC (the JSR as the site's)
    HOLD_IN
    JSR     wide_slot5_drop
    JMP     $F5FC
wide_slot5_sta:                         ; bank 4 $9144, in place of STA $04D5 (then RTS at $9147)
    HOLD_IN
    WRITE   1                           ; STA abs: its write (the site's JMP its 3 reads)
    JSR     wide_slot5_drop
    STA     OBJ_ACTIVE + 5
    JMP     $9147

; The object table's clear (JSR $C235, its callers): the hidden objects dropped (each slot as the
; original left it), the clear's own writes then the original's. The JSR as the site's.
wide_clear:
    HOLD_IN
    JSR     wide_drop_hidden
    JMP     $C235

wide_drop_hidden:                       ; every record dropped, each slot a hidden object had (or
    LDX     #$0F                        ; one the hack kept a copy of) as the original left it
@drop:
    LDA     WV_HID,x
    ORA     WV_SVAL,x
    BEQ     :+
    JSR     stale_load
:   LDA     #$00
    STA     WV_HID,x
    STA     WV_SVAL,x
    DEX
    BPL     @drop
    RTS

; ---------------------------------------------------------------------------- ;
; Darkwing's gas against an enemy ($FAAE). His shot Y, shown ($FAB9, in place of LDA $0400,Y;
; then BPL: no): with his gas reaching the margins, one in the wide view counts as shown.
wide_shot_shown:
    HOLD_IN
    CHARGE  1                           ; the LDA abs's last cycle (the site's JMP its first 3)
    LDA     OBJ_FLAGS,y
    BMI     @rts
    LDA     WV_MA
    BEQ     @off
    STX     WV_X
    TYA
    TAX
    JSR     wide_screen_x
    LDX     WV_X
    LDA     WV_M
    JSR     wide_within
    BCS     @off
    LDA     #$00                        ; shown by the wide view alone: the rest of the test the
    JMP     gas_test_held               ; hack's, held (the original's BPL taken)
@off:
    LDA     OBJ_FLAGS,y
@rts:
    JMP     $FABC

; The enemy X, shown ($FADF, in place of LDA $0400,X; then BPL: no, and its AND #$04).
wide_target_shown:
    HOLD_IN
    CHARGE  1                           ; the LDA abs's last cycle (the site's JMP its first 3)
    LDA     OBJ_FLAGS,x
    BMI     @rts
    LDA     WV_MA
    BEQ     @off
    JSR     wide_screen_x
    LDA     WV_M
    JSR     wide_within
    BCS     @off
    LDA     #$01                        ; shown by the wide view alone: the rest held
    JMP     gas_test_held
@off:
    LDA     OBJ_FLAGS,x
@rts:
    JMP     $FAE2

; The rest of the gas test ($FABE-$FAFC) for gas Y against enemy X, where only the wide view makes
; one of them shown (A: 0 from the gas' test $FAB9, 1 from the enemy's $FADF): the original's BPL
; is taken there ($FAFE, the next gas); the hack's test runs held, and only a hit (or the enemy's
; early end, its $0400 bit 2) leaves the original's way: the game's own return $FB07.
gas_test_held:
    STA     WV_T1
    HOLD_ON
    LDA     WV_T1
    BNE     @target
    LDA     $04E0,y                     ; $FABE-$FADD: the gas' class, the enemy's slot and class
    CMP     #$1F
    BEQ     @skip
    LDA     OBJ_ACTIVE,x
    BEQ     @skip
    LDA     OBJ_CLASS,x
    CMP     #$05
    BCC     @skip
    LDA     OBJ_FLAGS,x                 ; $FADF: the enemy shown, or in the wide view
    BMI     @target
    STY     WV_Y
    STX     WV_X
    JSR     wide_screen_x
    LDA     WV_M
    JSR     wide_within
    LDX     WV_X
    LDY     WV_Y
    BCS     @skip
@target:
    LDA     OBJ_FLAGS,x                 ; $FAE4: its bit 2, the test's early end
    AND     #$04
    BNE     @early
    LDA     OBJ_XLO,y
    STA     $00
    LDA     OBJ_XHI,y
    STA     $01
    LDA     OBJ_YLO,y
    STA     $02
    STY     $0F
    JSR     $FB08
    BCC     @hit
@skip:
    HOLD_OFF
    CHARGE  3                           ; the original's BPL taken
    JMP     $FAFE
@early:
    HOLD_OFF
    CHARGE  3
    SEC                                 ; (the carry of the test's CMP #$04 before it)
    JMP     $FB07
@hit:
    HOLD_OFF                            ; the game's scratch put back by the hold: the hit's again
    CHARGE  3
    LDY     $10
    LDA     OBJ_XLO,y
    STA     $00
    LDA     OBJ_XHI,y
    STA     $01
    LDA     OBJ_YLO,y
    STA     $02
    STY     $0F
    LDA     OBJ_HITBOX,x
    AND     #$1F
    TAY
    CLC
    JMP     $FB07

; The touch test's distance across ($FBBD, Darkwing against object X, in place of the game's 8-bit
; |$0500:$04F0 - x|; then on to its compare $FBD2): the game's own result, but $FF for an object
; past the original's band (16 pixels off the screen), which the original never has: a hidden
; object in a margin no longer wraps into a touch 256 pixels away.
wide_touch_dx:
    HOLD_IN
    JSR     wide_screen_x
    LDA     #$10
    JSR     wide_within
    PHP
    LDA     OBJ_XLO
    SEC
    SBC     OBJ_XLO,x
    STA     WV_T0
    LDA     OBJ_XHI
    SBC     OBJ_XHI,x
    BCC     @neg
    CHARGE  1                           ; LDA abs's last cycle (the site's JMP its first 3)
    CHARGE  2                           ; SEC
    CHARGE  4                           ; SBC abs,X
    STORE   2, 1                        ; PHA
    CHARGE  4                           ; LDA abs
    CHARGE  4                           ; SBC abs,X
    CHARGE  4                           ; PLA
    CHARGE  3                           ; BCS taken
    LDA     WV_T0
    JMP     @out
@neg:
    CHARGE  1
    CHARGE  2
    CHARGE  4
    STORE   2, 1
    CHARGE  4
    CHARGE  4
    CHARGE  4
    CHARGE  2                           ; BCS not taken, EOR #, ADC #
    CHARGE  2
    CHARGE  2
    LDA     WV_T0
    EOR     #$FF
    CLC
    ADC     #$01
@out:
    PLP                                 ; past the band: never a touch
    BCC     :+
    LDA     #$FF
:   JMP     $FBD2

; Their distance across ($FB0F, in place of the game's 8-bit |$01:$00 - x|; then on to its compare
; $FB22): with his gas reaching the margins, $FF past 255 pixels.
wide_hit_dx:
    HOLD_IN
    LDA     $00
    SEC
    SBC     OBJ_XLO,x
    STA     WV_T0
    LDA     $01
    SBC     OBJ_XHI,x
    BCC     @neg
    CHARGE  2                           ; SEC (the site's JMP as the LDA zp)
    CHARGE  4                           ; SBC abs,X
    STORE   2, 1                        ; PHA
    CHARGE  3                           ; LDA zp
    CHARGE  4                           ; SBC abs,X
    CHARGE  4                           ; PLA
    CHARGE  3                           ; BCS taken
    BEQ     @pos                        ; (SBC, PHA, LDA, SBC, PLA, the BCS as the site's JMP: 26 - 9)
    LDA     WV_MA
    BEQ     @pos
    LDA     #$FF
    JMP     $FB22                       ; the game's compare
@pos:
    LDA     WV_T0
    JMP     $FB22                       ; the game's compare
@neg:
    CHARGE  2
    CHARGE  4
    STORE   2, 1
    CHARGE  3
    CHARGE  4
    CHARGE  4
    CHARGE  2                           ; BCS, EOR #, ADC #
    CHARGE  2
    CHARGE  2
    CMP     #$FF                        ; (the same, BCS 2, EOR, ADC: 29 - 9)
    BEQ     :+
    LDA     WV_MA
    BEQ     :+
    LDA     #$FF
    JMP     $FB22                       ; the game's compare
:   LDA     WV_T0
    EOR     #$FF
    CLC
    ADC     #$01
    JMP     $FB22                       ; the game's compare

; The distance across between Darkwing and object X ($F928, its whole routine; and the aim's
; $F95C): |Darkwing's x - its x| and the carry set when Darkwing is right of it (or level), as the
; game's; with an enemies' margin, $FF past 255 pixels (the game's 8-bit result took the low byte).
wide_aim:
    HOLD_IN
    LDA     #$01
    STA     WV_AIM
    JSR     wide_dx_core
    BCS     :+
    INY                                 ; the aim's left side (the game's INY, INY)
    INY
:   JMP     $F973                       ; the aim's STA $01
wide_dx:
    HOLD_IN
    LDA     #$00
    STA     WV_AIM
wide_dx_core:
    LDA     OBJ_XLO
    SEC
    SBC     OBJ_XLO,x
    STA     WV_T0
    LDA     OBJ_XHI
    SBC     OBJ_XHI,x
    BCC     @neg
    JSR     wide_dx_pos
    BEQ     @pos
    LDA     WV_MO
    BEQ     @pos
    LDA     #$FF
    SEC
    RTS
@pos:
    LDA     WV_T0
    SEC
    RTS
@neg:
    JSR     wide_dx_neg
    CMP     #$FF
    BEQ     :+
    LDA     WV_MO
    BEQ     :+
    LDA     #$FF
    CLC
    RTS
:   LDA     WV_T0
    EOR     #$FF
    CLC
    ADC     #$01
    CLC
    RTS

; Each of the original's instructions given back in turn, so that an NMI comes where the game's would
; ($F928: the site's JMP as its first LDA's first 3 cycles; the aim: the site's JSR as its LDA / SEC,
; the site's JMP after the BCS as the last cycles).
wide_dx_pos:
    PHP
    PHA
    JSR     wide_dx_head
    CHARGE  3                           ; BCS taken
    LDA     WV_AIM
    BNE     :+
    CHARGE  6                           ; RTS
:   PLA
    PLP
    RTS
; Both distances' common head ($F928 and the aim $F95C, the site's JMP as the LDA abs's first 3
; cycles): its last, SEC, SBC abs,X, PHA, LDA abs, SBC abs,X, PLA.
wide_dx_head:
    CHARGE  1
    CHARGE  2
    CHARGE  4
    STORE   2, 1
    CHARGE  4
    CHARGE  4
    CHARGE  4
    RTS
wide_dx_neg:
    PHP
    PHA
    JSR     wide_dx_head
    CHARGE  2                           ; BCS, EOR #, ADC #
    CHARGE  2
    CHARGE  2
    LDA     WV_AIM
    BNE     :+
    CHARGE  2                           ; CLC, RTS
    CHARGE  6
    PLA
    PLP
    RTS
:   CHARGE  2                           ; the aim's INY, INY (done after)
    CHARGE  2
    PLA
    PLP
    RTS

; ---------------------------------------------------------------------------- ;
; The walkers' edges (bank 6), in place of LDA $04F0,X / SEC / SBC $FC / CMP #n: the carry the
; game's compare gives, its 8-bit screen x; with an enemies' margin, the same edge of the wide
; view on the 16-bit screen x, never wrapped. Walking right (then BCC: walks on; else removed):
; removed past 256 + M - k. Walking left (then BCS: walks on): removed below k - M.
; The edge test's cycles (LDA abs,X's last, the site's JMP its first 3; SEC; SBC zp; CMP #).
wide_edge_cyc:
    CHARGE  1
    CHARGE  2
    CHARGE  3
    CHARGE  2
    RTS
wide_edge_r4:
    HOLD_IN
    JSR     wide_edge_cyc
    LDA     #<$8335
    STA     WV_RED
    LDA     #>$8335
    STA     WV_RED+1
    LDA     #$00
    STA     WV_EDW
    LDA     #$04
    BNE     wide_edge_right
wide_edge_r12:
    HOLD_IN
    JSR     wide_edge_cyc
    LDA     #<$848E
    STA     WV_RED
    LDA     #>$848E
    STA     WV_RED+1
    LDA     #$00
    STA     WV_EDW
    LDA     #$0C
wide_edge_right:
    STA     WV_T1
    STA     WV_EK
    JSR     wide_edge_margin
    BNE     :+
    LDA     #$00                        ; the game's compare: CMP #256 - k
    SEC
    SBC     WV_T1
    STA     WV_T1
    LDA     OBJ_XLO,x
    SEC
    SBC     CAM_LO
    CMP     WV_T1
    JMP     (WV_RED)
:   JSR     wide_screen_x               ; S - (256 + M - k) >= 0: removed
    LDA     WV_MS
    SEC
    SBC     WV_T1
    STA     WV_T1                       ; 256 + M - k, 16-bit
    LDA     #$01
    SBC     #$00
    STA     WV_T2
    LDA     WV_SL
    SEC
    SBC     WV_T1
    LDA     WV_SH
    SBC     WV_T2
    BVC     :+
    EOR     #$80
:   BMI     @walk
    SEC
    JMP     (WV_RED)
@walk:
    LDA     #$00                        ; the original's compare (CMP #256 - k): removed there?
    SEC
    SBC     WV_EK
    STA     WV_T1
    LDA     OBJ_XLO,x
    SEC
    SBC     CAM_LO
    CMP     WV_T1
    BCC     :+
    JSR     wide_edge_gone              ; the original's BCC not taken, its removal $FA9A
:   CLC
    JMP     (WV_RED)

wide_edge_l8:
    HOLD_IN
    JSR     wide_edge_cyc
    LDA     #<$835A
    STA     WV_RED
    LDA     #>$835A
    STA     WV_RED+1
    LDA     #$04                        ; $835C: LDA $04F0 / CMP #$04 / BCC: walks on
    STA     WV_EDW
    LDA     #$08
    BNE     wide_edge_left
wide_edge_l16:
    HOLD_IN
    JSR     wide_edge_cyc
    LDA     #<$84B3
    STA     WV_RED
    LDA     #>$84B3
    STA     WV_RED+1
    LDA     #$2A                        ; $84B5: LDA $04F0 / CMP #$2A / BCC: walks on
    STA     WV_EDW
    LDA     #$10
wide_edge_left:
    STA     WV_T1
    STA     WV_EK
    JSR     wide_edge_margin
    BNE     :+
    LDA     OBJ_XLO,x                   ; the game's compare: CMP #k
    SEC
    SBC     CAM_LO
    CMP     WV_T1
    JMP     (WV_RED)
:   JSR     wide_screen_x               ; S - (k - M) >= 0: walks on
    LDA     WV_T1
    SEC
    SBC     WV_MS
    STA     WV_T1
    LDA     #$00
    SBC     #$00
    STA     WV_T2
    LDA     WV_SL
    SEC
    SBC     WV_T1
    LDA     WV_SH
    SBC     WV_T2
    BVC     :+
    EOR     #$80
:   BMI     @removed
    LDA     OBJ_XLO,x                   ; walks on: the original's compare (CMP #k): removed there?
    SEC
    SBC     CAM_LO
    CMP     WV_EK
    BCS     :+
    LDA     OBJ_XLO                     ; and Darkwing's x past its test: the original's removal
    CMP     WV_EDW
    BCC     :+
    JSR     wide_edge_gone              ; the original's BCS not taken, its removal $FA9A
:   SEC
    JMP     (WV_RED)
@removed:
    CLC
    JMP     (WV_RED)

; Object X walks on into the margin where the original removes it at this edge: the original's
; branch not taken (2), JMP $FA9A (3) and its removal ($04D0, $0400, $04C0, $04E0 0, $0590 $FF;
; RTS back to the loop) are charged here; the slot is then the original's empty one (hidden, its
; leftovers kept) and the rest of the turn is the hack's, held up to the loop's next slot
; (wide_ai_done, AIH 2: the loop's INC/LDX alone). Within a held turn already, nothing.
wide_edge_gone:
    LDA     WV_AIH
    BEQ     :+
    RTS
:   CHARGE  2                           ; BCC/BCS not taken
    LDA     WV_EDW
    BEQ     :+
    CHARGE  4                           ; the left edges: LDA $04F0, CMP #, BCC not taken
    CHARGE  2
    CHARGE  2
:   CHARGE  3                           ; JMP $FA9A
    CHARGE  2                           ; LDA #$00
    STORE   4, 1                        ; STA $04D0,X
    STORE   4, 1                        ; STA $0400,X
    STORE   4, 1                        ; STA $04C0,X
    STORE   4, 1                        ; STA $04E0,X
    CHARGE  2                           ; LDA #$FF
    STORE   4, 1                        ; STA $0590,X
    CHARGE  6                           ; RTS
    HOLD_ON
    LDA     #$02
    STA     WV_AIH
    LDA     OBJ_FLAGS,x                 ; its own $0400 and $04E0
    STA     WV_EF
    LDA     OBJ_CLASS,x
    STA     WV_EE
    LDA     OBJ_HITBOX,x                ; $FA9A leaves $0570 as it is
    STA     WV_V70,x
    JSR     wide_hide                   ; the hidden slot's four bytes
    LDA     #$00                        ; and $FA9A's $0400 and $04E0, for what it leaves
    STA     OBJ_FLAGS,x
    STA     OBJ_CLASS,x
    JSR     stale_save
    LDA     WV_EF                       ; its own $0400 and $04E0 back
    STA     OBJ_FLAGS,x
    LDA     WV_EE
    STA     OBJ_CLASS,x
    JSR     wide_show_all               ; the held rest: the hidden objects shown, X's own bytes
    JSR     wide_slots_mask             ; the slots in use before the held rest, the hidden ones
    STA     WV_PRE1                     ; shown (X's own among them: it is the hack's already)
    STY     WV_PRE0
    RTS

; The margin object X's edges take (into WV_MS, Z set for none): Darkwing and the gauges none,
; his gas the attacks' margin (0 when kept to 4:3), the enemies the enemies' margin.
wide_edge_margin:
    LDA     #$00
    CPX     #$02
    BCC     @set
    LDA     WV_MA
    CPX     #FIRST_ENEMY
    BCC     @set
    LDA     WV_MO
@set:
    STA     WV_MS
    CMP     #$00
    RTS

; ---------------------------------------------------------------------------- ;
; No slowdown (the component no_slowdown): the play loop's camera call ($CA59, in place of
; JSR $DA70): nearly a frame more of CPU time (overclock 255), then the game's call.
wide_clock:
    HOLD_IN
    LDA     #NO_SLOWDOWN_LINES
    STA     WIDE_OVERCLOCK
    JMP     CAMERA

; Smooth scrolling (the component smooth_scroll): the play loop's end of its frame ($CADB, in
; place of LDA #$00 / STA $9A, before its wait): the camera the next NMI writes to the PPU, x
; $FD:$FC and y $FB x 240 + $FA in world pixels; when the camera moved as far as Darkwing did, its
; fraction is his ($0470).
wide_smooth:
    HOLD_IN
    LDA     CAM_LO
    STA     REPORT+1
    LDA     CAM_HI
    STA     REPORT+2
    LDA     CAM_LO
    SEC
    SBC     WV_CAMP
    BEQ     @still
    STA     WV_T0
    LDA     OBJ_XLO
    SEC
    SBC     WV_PXP
    CMP     WV_T0
    BNE     @still
    LDA     OBJ_SUBX
    JMP     :+
@still:
    LDA     #$00
:   STA     REPORT+3
    LDA     CAM_YHI                     ; y = 256 FB + FA - 16 FB (FB below 16: 16 FB a byte)
    ASL     A
    ASL     A
    ASL     A
    ASL     A
    STA     WV_T0
    LDA     CAM_YLO
    SEC
    SBC     WV_T0
    STA     REPORT+4
    LDA     CAM_YHI
    SBC     #$00
    STA     REPORT+5
    LDA     #$07                        ; x, its fraction, y
    STA     REPORT
    LDA     CAM_LO
    STA     WV_CAMP
    LDA     OBJ_XLO
    STA     WV_PXP
    JMP     $C2DE                       ; the game's RNG, then its $CADB

; Level select (the component level_select): the pause's wait for Start (bank 4 $8FC4, in place of
; LDA $14 / AND #$10; then BEQ: still paused). Select pressed (held now, not at the last test)
; clears the stage the game's own way: Darkwing's state $11, which the boss's capture ends in
; (the scene, the stage counted, back to the map; the last stage, the ending), and the pause ends
; as with Start.
wide_level:
    HOLD_IN
    CHARGE  2                           ; AND # (the site's JMP as the LDA zp)
    LDA     $92                         ; a pause just begun (no test the frame before): Select
    SEC                                 ; held already counts as held before
    SBC     WV_SELF
    CMP     #$02
    BCC     :+
    LDA     PAD_HELD
    AND     #$20
    STA     WV_SELP
:   LDA     $92
    STA     WV_SELF
    LDA     WV_SELP                     ; held now and not at the last test
    EOR     #$FF
    AND     PAD_HELD
    AND     #$20
    PHA
    LDA     PAD_HELD
    AND     #$20
    STA     WV_SELP
    PLA
    BEQ     @start
    LDA     #$11                        ; the stage cleared, the pause ended
    STA     STATE
    LDA     #$10
    JMP     $8FC8                       ; the game's BEQ
@start:
    LDA     PAD_NEW
    AND     #$10
    JMP     $8FC8                       ; the game's BEQ

; HOLD_ON / HOLD_OFF's work: the explicit hold ($501F bit 0) on, or off (the margin spawns made
; meanwhile hidden first: wide_hide_new). A, X, Y and the flags kept.
wide_hold_on:
    PHP
    PHA
    LDA     #$01
    STA     WIDE_HOLD
    LDA     WV_HDEP                     ; the outermost hold: the game's RNG kept, so that the held
    BNE     :+                          ; code leaves it as it was ($E4-$E7, $C2DE)
    LDA     RNG
    STA     WV_RNG
    LDA     RNG+1
    STA     WV_RNG+1
    LDA     RNG+2
    STA     WV_RNG+2
    LDA     RNG+3
    STA     WV_RNG+3
    TXA                                 ; and its scratch ($00-$13, $40): the game's code after the
    PHA                                 ; hold reads what it wrote before it, as without the hack
    LDX     #$13
@zp:
    LDA     $00,x
    STA     WV_ZP,x
    DEX
    BPL     @zp
    LDX     #$04                        ; and $40-$44, $4A (the collision test $EB52's)
@zp2:
    LDA     $40,x
    STA     WV_ZP2,x
    DEX
    BPL     @zp2
    LDA     $4A
    STA     WV_ZP2+5
    PLA
    TAX
:   INC     WV_HDEP
    PLA
    PLP
    RTS
wide_hold_off:
    PHP
    PHA
    LDA     WV_HDEP                     ; (none open: released all the same, nothing given back)
    BEQ     @release
    DEC     WV_HDEP
    BNE     @open
    JSR     wide_hide_new
    LDA     WV_RNG
    STA     RNG
    LDA     WV_RNG+1
    STA     RNG+1
    LDA     WV_RNG+2
    STA     RNG+2
    LDA     WV_RNG+3
    STA     RNG+3
    TXA
    PHA
    LDX     #$13
@zp:
    LDA     WV_ZP,x
    STA     $00,x
    DEX
    BPL     @zp
    LDX     #$04
@zp2:
    LDA     WV_ZP2,x
    STA     $40,x
    DEX
    BPL     @zp2
    LDA     WV_ZP2+5
    STA     $4A
    PLA
    TAX
@release:
    LDA     #$00
    STA     WIDE_HOLD
    STA     WV_HELD
@open:
    PLA
    PLP
    RTS
wide_hide_new:
    STX     WV_HX
    LDX     #$0F
@next:
    LDA     WV_NEWM,x
    BEQ     @skip
    LDA     #$00
    STA     WV_NEWM,x
    LDA     OBJ_ACTIVE,x
    BPL     @skip
    JSR     wide_v70_new
    LDA     WV_SHOWN                    ; the hidden objects shown: marked, hidden with them
    BEQ     :+
    LDA     #$01
    STA     WV_HID,x
    BNE     @skip
:   JSR     wide_hide
@skip:
    DEX
    CPX     #$02
    BCS     @next
    LDX     WV_HX
    RTS

; HOLD_IN's work: the cycles run before the timeless bit is set (the JSR 6, PHP 3, PHA 3, LDA abs 4,
; AND # 2, BNE 2, LDA # 2, STA abs 4: 26) given back with a debt; timeless, all of it is free.
wide_hold_in:
    PHP
    PHA
    LDA     WIDE_LAYOUT
    AND     #TIMELESS
    BNE     :+
    LDA     #TIMELESS
    STA     WIDE_LAYOUT
    LDA     #26
    STA     WIDE_DEBT
:   LDA     FRAMES                      ; a frame's first hook: the settings read again, the
    CMP     WV_STAMP                    ; holds' count from none
    BEQ     :+
    STA     WV_STAMP
    LDA     #$00
    STA     WV_HDEP
    STX     WV_IX
    JSR     wide_settings
    LDX     WV_IX
:   PLA
    PLP
    RTS

; The short debts (DEBT 2, 3, 5) and the sprite loop's page crossings, shared.
debt_2:
    PHP
    PHA
    LDA     #2
    STA     WIDE_DEBT
    PLA
    PLP
    RTS
debt_3:
    PHP
    PHA
    LDA     #3
    STA     WIDE_DEBT
    PLA
    PLP
    RTS
debt_5:
    PHP
    PHA
    LDA     #5
    STA     WIDE_DEBT
    PLA
    PLP
    RTS
xcross_02:                          ; (ptr),Y crossing a page: its cycle more
    PHP
    PHA
    TYA
    CLC
    ADC     $02
    BCC     :+
    LDA     #1
    STA     WIDE_GOON
:   PLA
    PLP
    RTS
xcross_05:                          ; (ptr),Y crossing a page: its cycle more
    PHP
    PHA
    TYA
    CLC
    ADC     $05
    BCC     :+
    LDA     #1
    STA     WIDE_GOON
:   PLA
    PLP
    RTS

; The short charges (CHARGE 1 to 6), shared: A and the flags kept.
charge_1:
    PHP
    PHA
    LDA     #1
    STA     WIDE_CHARGE
    PLA
    PLP
    RTS
charge_2:
    PHP
    PHA
    LDA     #2
    STA     WIDE_CHARGE
    PLA
    PLP
    RTS
charge_3:
    PHP
    PHA
    LDA     #3
    STA     WIDE_CHARGE
    PLA
    PLP
    RTS
charge_4:
    PHP
    PHA
    LDA     #4
    STA     WIDE_CHARGE
    PLA
    PLP
    RTS
charge_5:
    PHP
    PHA
    LDA     #5
    STA     WIDE_CHARGE
    PLA
    PLP
    RTS
charge_6:
    PHP
    PHA
    LDA     #6
    STA     WIDE_CHARGE
    PLA
    PLP
    RTS

wide_end:
.assert wide_end <= $4000, error, "widescreen code past the zone"
```

### B. `tools/build.py`

```python
"""Builds the Darkwing Duck (USA) widescreen hack pack.

Usage: python -I tools/build.py <Darkwing Duck (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC1 (8 banks of 16 KiB, the last fixed
at $C000), each hook a 16 KiB bank and a CPU address with the game's bytes it replaces, checked by
Zaxnes before it applies them, with checks of the game's code the hack relies on. src/wide.s is
assembled (ca65 + ld65, run through WSL when not on the PATH) for $2000: the zone fantome, which
Zaxnes shows to instruction fetches from power-on (8 KiB of code), the extension unlocked, its
registers and RAM at $5000-$5FFF. Nothing goes in the game's free space and the ROM keeps its size. The margins are
the decoder's (Zaxnes, wide_decode/darkwingduck.rs), from the game's screen layouts.

Banks while the hooked code runs: the object draw in bank 5 ($8000) or its copy in bank 4
($9800, for some screens), the stage list's scan and spawn in bank 4 ($8040, $8090, $80DA,
$80FC), the objects' loops in bank 6 ($8000) and bank 1 ($8800), the pause in bank 4 ($8F00).
"""

NAME = 'Darkwing Duck (USA) widescreen'
SOURCE_CRC = 0x5DCE2EEA         # Darkwing Duck (USA), data without the header
# The builds: (name, region, places moved from the USA's).
BUILDS = {
    0x5DCE2EEA: (NAME, 'ntsc', {}, ()),
    # Europe (PAL): the same code at every place the hack uses (bank 1's boss code, the sound
    # banks and three PAL timings in the fixed bank differ).
    0x66F6A39E: ('Darkwing Duck (Europe) widescreen', 'pal', {}, ()),
    # The Disney Afternoon Collection's build: only bank 2's title text differs.
    0xEDC7E8C6: ('Darkwing Duck (World) (The Disney Afternoon Collection) widescreen', 'ntsc', {}, ()),
    # Germany (PAL): its text moved the fixed bank's code by $0C from $C5F8 on (the play loop,
    # the camera $DA7C, the stage table $DF5C) and bank 5's draw tables (wide.s -D GERMANY); the
    # hack's other places are the USA's.
    0x443FC6CD: ('Darkwing Duck (Germany) widescreen', 'pal',
                 {0xCA59: (0xCA65, '20 7c da'), 0xCA6B: 0xCA77, 0xCAB8: 0xCAC4, 0xCACE: 0xCADA, 0xCAD8: 0xCAE4,
                  0xCADB: 0xCAE7, 0xDE9E: 0xDEAA, 0xDEA1: 0xDEAD,
                  0xC95C: 0xC968, 0xD42A: 0xD436, 0xD4E9: 0xD4F5, 0xD986: 0xD992, 0xDE27: 0xDE33, 0xCE48: 0xCE54,
                  0xC5BD: (0xC5BD, '20 44 c8'), 0xC812: (0xC81E, '20 44 c8'), 0xD47C: (0xD488, '20 44 c8'),
                  0xD2DE: 0xD2EA}, ('GERMANY',)),
}
BUILD = BUILDS[SOURCE_CRC]       # set by main() for the build being made
MAPPERS = (1,)
PRG_BANKS = 8

# The core, always applied: the reset vector only (the reset goes through the hack's code first:
# the margin asked for once, the zone made timeless, the reset's waits ending on the game's own
# cycle). No code of the hack costs the game a cycle.
HOOKS = [
    (0xFFFC, 'e0 ff', lambda s: bytes([s['wide_boot'] & 0xFF, s['wide_boot'] >> 8])),
]

# The enemies in the margins, a component of its own (applied only with margin_enemies on; its
# code reads the bits of margin_freeze, margin_freeze_tint, darkwing_attacks_4_3, margin_reserve
# and margin_freeze_slotless).
ENEMIES = ('margin_enemies', 'Enemies in the margins', 'Ennemis dans les marges', [
    # Every sprite build's start (the hiding of the rest of the page, $C21E, LDX $97 / CPX #$04):
    # the frame's settings, the second sprite page emptied.
    (0xC21E, 'a6 97 e0 04', lambda s: jmp(s['wide_build']) + bytes([NOP])),
    # The play loop's two sprite builds (JSR $C21E before the object draw of bank 5 or bank 4):
    # the build, then the asleep pictures of the reserve.
    (0xCAB8, '20 1e c2', lambda s: jsr(s['wide_play_build5'])),
    (0xCACE, '20 1e c2', lambda s: jsr(s['wide_play_build4'])),
    # The object draw (bank 5 and its copy in bank 4): the place test (the x's high byte against
    # the camera's screen, LDA $0500,X / SBC $FD), then the sprite loop of an object.
    ((5, 0x8042), 'bd 00 05 e5 fd', lambda s: jmp(s['wide_place5']) + bytes([NOP, NOP])),
    ((4, 0x9842), 'bd 00 05 e5 fd', lambda s: jmp(s['wide_place4']) + bytes([NOP, NOP])),
    ((5, 0x81AB), 'a6 97 f0 40', lambda s: jmp(s['wide_sprites']) + bytes([NOP])),
    ((4, 0x999C), 'a6 97 f0 40', lambda s: jmp(s['wide_sprites']) + bytes([NOP])),
    # The stage list (bank 4): the scan's x test of an entry (on the camera's screen: in the wide
    # view), its free-slot search, the spawn's end (asleep), the play loop's scan and the stage's
    # start of the list.
    ((4, 0x80DC), '85 00 38 e5 fc b1 74 85 01 e5 fd',
     lambda s: jmp(s['wide_spawn_x']) + bytes([NOP] * 8)),
    ((4, 0x8128), 'bd d0 04 10 06 ca e0 04 d0 f6', lambda s: jmp(s['wide_slot']) + bytes([NOP] * 7)),
    ((4, 0x818E), '9d d0 04', lambda s: jmp(s['wide_spawned'])),
    (0xCA6B, '20 90 80', lambda s: jsr(s['wide_scan'])),
    # The object table's clear ($C235: every slot's $0400, $04D0 0, $0590 $FF), its six callers:
    # the hidden objects dropped first, each slot back as the original left it, then the clear.
    (0xC24B, '20 35 c2', lambda s: jsr(s['wide_clear'])),
    (0xC95C, '20 35 c2', lambda s: jsr(s['wide_clear'])),
    (0xD42A, '20 35 c2', lambda s: jsr(s['wide_clear'])),
    (0xD4E9, '20 35 c2', lambda s: jsr(s['wide_clear'])),
    (0xD986, '20 35 c2', lambda s: jsr(s['wide_clear'])),
    (0xDE27, '20 35 c2', lambda s: jsr(s['wide_clear'])),
    # Darkwing's gas slot search ($CE48, LDA $04D0,X, the loop's branch target, the hook's first
    # byte): a hidden object in the slot the gas takes is dropped first, the slot's leftovers back.
    (0xCE48, 'bd d0 04', lambda s: jmp(s['wide_gas_free'])),
    # The game's objects made in slot 5 without a search ($D2DE JSR $F5FC before its STA $04D5;
    # bank 4 $9144 STA $04D5): a hidden object there dropped first, the slot's leftovers back.
    (0xD2DE, '20 fc f5', lambda s: jsr(s['wide_slot5_jsr'])),
    ((4, 0x9144), '8d d5 04', lambda s: jmp(s['wide_slot5_sta'])),
    # The touch test's distance across ($FBBD-$FBD1, Darkwing against an object, 8 bits): $FF for
    # an object past the original's band (a hidden object in a margin), else the game's own.
    (0xFBBD, 'ad f0 04 38 fd f0 04 48 ad 00 05 fd 00 05 68 b0 04 49 ff 69 01',
     lambda s: jmp(s['wide_touch_dx']) + bytes([NOP] * 18)),
    # The clear of the objects' RAM ($C838, every byte from $0400), its three callers: the hidden
    # objects dropped first, as for the table's clear.
    (0xC5BD, '20 38 c8', lambda s: jsr(s['wide_clear_ram'])),
    (0xC812, '20 38 c8', lambda s: jsr(s['wide_clear_ram'])),
    (0xD47C, '20 38 c8', lambda s: jsr(s['wide_clear_ram'])),
    (0xDE9E, '20 40 80', lambda s: jsr(s['wide_scan_start'])),
    (0xDEA1, '20 90 80', lambda s: jsr(s['wide_scan'])),
    # The objects' loops (bank 6, bank 1): an asleep enemy's routine skipped (LDA $04D0,X; its
    # BPL kept).
    ((6, 0x8008), 'bd d0 04', lambda s: jmp(s['wide_think6'])),
    ((1, 0x8808), 'bd d0 04', lambda s: jmp(s['wide_think1'])),
    ((6, 0x8027), 'e6 4d a6 4d', lambda s: jmp(s['wide_ai6']) + bytes([NOP])),
    ((1, 0x8827), 'e6 4d a6 4d', lambda s: jmp(s['wide_ai1']) + bytes([NOP])),
    # The game's other free-slot search ($FA4C, slots 15 to 5: children, shots), its LDA $04D0,Y
    # (the loop's branch target, the hook's first byte): a hidden object in the slot it takes moves
    # out and the slot gets the original's leftovers back; a held turn's spawn keeps them first.
    (0xFA4E, 'b9 d0 04', lambda s: jmp(s['wide_free'])),
    # Darkwing's gas against an enemy ($FAAE: both shown; $FB0F: their distance across), for the
    # attacks that reach the margins.
    (0xFAB9, 'b9 00 04', lambda s: jmp(s['wide_shot_shown'])),
    (0xFADF, 'bd 00 04', lambda s: jmp(s['wide_target_shown'])),
    (0xFB0F, 'a5 00 38 fd f0 04 48 a5 01 fd 00 05 68 b0 04 49 ff 69 01',
     lambda s: jmp(s['wide_hit_dx']) + bytes([NOP] * 16)),
    # The distance across between Darkwing and an object ($F928, and in the aim $F95C): 16 bits.
    (0xF928, 'ad f0 04 38', lambda s: jmp(s['wide_dx']) + bytes([NOP])),
    (0xF95C, 'ad f0 04 38 fd f0 04 48 ad 00 05 fd 00 05 68 b0 06',
     lambda s: jmp(s['wide_aim']) + bytes([NOP] * 14)),
    # The walkers' edge of the screen (bank 6, two kinds, each way): the wide view's.
    ((6, 0x832D), 'bd f0 04 38 e5 fc c9 fc', lambda s: jmp(s['wide_edge_r4']) + bytes([NOP] * 5)),
    ((6, 0x8352), 'bd f0 04 38 e5 fc c9 08', lambda s: jmp(s['wide_edge_l8']) + bytes([NOP] * 5)),
    ((6, 0x8486), 'bd f0 04 38 e5 fc c9 f4', lambda s: jmp(s['wide_edge_r12']) + bytes([NOP] * 5)),
    ((6, 0x84AB), 'bd f0 04 38 e5 fc c9 10', lambda s: jmp(s['wide_edge_l16']) + bytes([NOP] * 5)),
])
# The game's code the hack relies on: (place, length): the reset and its waits, the routines the
# hooks go on to or return into.
CHECKS = [(0xFFE0, 0x08), (0xFE00, 0x1B), (0xC229, 0x0C), ((5, 0x8047), 0x10),
          ((4, 0x9847), 0x10), ((5, 0x80DB), 0x18), ((4, 0x98DB), 0x18), ((5, 0x81AF), 0x48),
          ((4, 0x99A0), 0x48), ((4, 0x80DA), 0x02), ((4, 0x80E7), 0x15), ((4, 0x80FC), 0x2A),
          ((4, 0x8132), 0x0A), ((4, 0x8040), 0x40), ((4, 0x8090), 0x4A), ((6, 0x800B), 0x1C),
          ((1, 0x880B), 0x1C), (0xFB22, 0x17), (0xF973, 0x0F), ((6, 0x8335), 0x0A),
          ((6, 0x835A), 0x0C), ((6, 0x848E), 0x0A), ((6, 0x84B3), 0x0C),
          ((6, 0x802B), 0x05), ((1, 0x882B), 0x05), (0xC222, 0x07), ((4, 0x8191), 0x08),
          ((4, 0x8FC8), 0x04), (0xFABC, 0x02), (0xFAE2, 0x02), (0xC2DE, 0x1B)]
# The aids: (component, label, label_fr, hooks).
AIDS = [
    ENEMIES,
    # No slowdown: the play loop's call of the camera ($CA59, JSR $DA70): the overclock first.
    ('no_slowdown', 'No slowdown', 'Sans ralentissements', [
        (0xCA59, '20 70 da', lambda s: jsr(s['wide_clock'])),
    ]),
    # Smooth scrolling: the play loop's RNG call at its frame's end ($CAD8, JSR $C2DE).
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'Défilement lissé (RAM du jeu)', [
        (0xCAD8, '20 de c2', lambda s: jsr(s['wide_smooth'])),
    ]),
    # Invincible, one byte: the player's hurt routine $F9C2 (the one way to lose a heart: an
    # enemy's touch, its shots, the hurting tiles; every caller goes through it) returns at once.
    # A fall off the bottom of the screen still kills.
    ('invincible', 'Invincible (pits still kill)', 'Invincible (les trous tuent toujours)', [
        (0xF9C2, 'a5 7c', '60 7c'),
    ]),
    # Level select: the pause's wait for Start (bank 4 $8FC4): Select clears the stage the game's
    # own way (src/wide.s wide_level).
    ('level_select', 'Level select (pause, then Select: stage cleared)',
     'Choix du niveau (pause, puis Select : niveau terminé)', [
         ((4, 0x8FC4), 'a5 14 29 10', lambda s: jmp(s['wide_level']) + bytes([NOP])),
     ]),
]

# ---------------------------------------------------------------------------------------------
# The builder (16 KiB banks, the last one fixed at $C000: a hook's place is a CPU address there,
# or (bank, address) in a switchable bank).

import os
import shutil
import subprocess
import sys
import zlib


PACK_START = 0x2000
PACK_SIZE = 0x2000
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
    code, sym = assemble(list(BUILD[3]) + extra)
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF
    name, region, moved, _ = BUILD
    result = hackpack.Pack(name, code[:used], region=region, mappers=MAPPERS)

    def hook(group, place, original, new):
        original = bytes.fromhex(original)
        new = new_bytes(new, sym)
        new = new + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), place
        place = moved.get(place, place)
        if isinstance(place, tuple) and isinstance(place[1], str):   # moved, its bytes changed too
            place, original = place[0], bytes.fromhex(place[1])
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
    # mode. The hack's own records (asleep pictures, waiting spawns) are lost going to the
    # original, which makes those entries again when they reach its screen.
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
