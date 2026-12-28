# WIDE-GREMLINS2: Gremlins 2: The New Batch widescreen

Branch `feat/wag-gremlins2` (from `feat/wide-new`), packs repository branch `wag-gremlins2`
(`gremlins2wide/`). The hack doc: `rust/docs/hacks/gremlins2/WIDESCREEN-HACK.md`.

## State

| Point | State |
|---|---|
| A1 margins | done: decoder `wide_decode/gremlins2.rs` (screens, 32x32 blocks, quarters, tiles, attributes of the stage's bank `$E7`), row check: tiles and palettes, the row's blank left out, 7 in 8 of the others |
| A2 enemies in the margins | done: the stage list's margin columns made by the game's spawn at each move of the wide window (OM up to 160), drawn with 16-bit sprites after the screen's |
| A3 asleep + tint | done: made-ahead entries sleep (handler not run, first picture kept and drawn, grey), woken at the game's band [-32, 288) |
| A4 attacks 4:3 | done: `gizmo_attacks_4_3`; off, shots live in the margins, hit list and distance 16-bit |
| A5 edge spawns | waived: no generator (list spawns and children at the parent's place only) |
| A6 reserve + slotless | done: 2 slots kept for the game's own, waiting spawns retried; asleep enemies as records |
| A7 invincible | done: the two `DEC $AD` made `LDA $AD` |
| A8 no slowdown | done: overclock 255; off, the hack's cycles counted and given back as lines |
| A9 smooth scrolling | done: `$C6:$FD`, `$C9 x 240 + $FC`, fractions, at the main loop's wait |
| A10 level select | done: Select in play ends the stage (`$CD` = `$82`) |
| A11 parity | done: options off, margin 0, 6000 frames: RAM and nametables equal |
| A12 builds | done: USA, Europe (PAL, `-D EUROPE`), Europe beta (by signatures), Japan (FME-7, `-D JAPAN`), USA beta (`-D BETA`); the French and Spanish translations take the USA pack and decoder |
| A13 | disassembly (`disasm/zaxnes-local`), doc, probes in `gremlins2wide/` |

## Choices made without asking

- The objects' margin is capped at 160 so that a margin spawn stays inside the screen past each
  side that `$DC21` keeps (the background goes to 248).
- The margins' sprites go in the console's page after the screen's (the second page is 8 x 8
  only, the game's sprites are 8 x 16).
- An asleep enemy runs its handler until it has drawn itself once (its first frame may only set
  it up), then sleeps.
- The level select uses Select (copied by the game to `$A8` bit 0, read nowhere).

## Second pass (2026-12-27)

- Japan (`0897021B`, FME-7) and the USA beta (`DCEC4A59`) ported: every place found by its
  code's context; packs `gremlins2-japan-widescreen.zxpk`, `gremlins2-beta-widescreen.zxpk`;
  both run to stage 2 with margins and asleep enemies.
- The lag: the cost counting replaced by the timeless zone (brief item 23): every hook gives back
  the game's cycles it stands in for, game calls for objects the original lacks run held, an
  asleep enemy the game made is charged its class's measured handler, interrupts taken in the zone
  get their 7 entry cycles back (both replaced in the third pass). Margin 0: the original's lag frames one for one in a heavy scene.
  Margin 128, freeze off: 40 lag frames one for one to frame 3280, then a DMC fetch in the pad
  read parts the paths. The earlier 39 for 57 came from the scene: its copies overwrote slot 4,
  where the hack kept a live enemy (entry `$14`), so the hack's scene had one enemy less.
- Core: the board's clocks stand still in a zone hold and its debt (the FME-7 split).
- The game's latent crash (an NMI in a handler of another bank, `$E6`) avoided by the hack.

## Not checked in play

- A shot of Gizmo's hitting an enemy in a margin (the attacks off): his shots live a few frames
  near him, he stays in the screen's middle.
- A slotless record woken by the camera reaching it (records made in stage 2; the camera stops
  130 pixels before their band).
## Third pass (2026-12-27, the judge's CHANGES)

- Core: own E commits reverted (1f27a707, 3511c422, acf67b30), feat/wide-new merged (eb79229b,
  the core lot's E and C); the core files equal feat/wide-new's. The NMI/IRQ vector stubs
  dropped (C counts an interrupt's entry in the zone). Japan: the split on the same line on 271 of
  276 frames with an IRQ (5 a line apart).
- Margin draws: a game-made object drawn only for the margins runs its drawing branch held up to
  the loop's next slot (the touch test `$DCFB` left out), its state put back (zero page, slot
  columns, list entries, `$015A`, live slots, the stack above), then the original's not-drawn
  path from the branch's target (read from `JSR $DC21`'s return) in game time, the branch
  charged. The draw's start/end hooks dropped. Judge's scene, DMC off: +5.8 game cycles a frame
  (was +4656). Their animation stands still in the margins.
- Enemies the original has never sleep nor become records; charge_class and REC_CL bit 7 gone.
- wide_hitx's 16-bit path: debt 12 (low SBC no borrow) or 9; a listed margin enemy: debt 9.
- Decoder: row check with palettes, blank left out; French `A7B290D4` and Spanish `DCEB3E40`.
- Open: with the attacks off, a kept shot and the margin enemies' hit-test pairs run in game time
  (needs a release point in bank 10's shot and hit loops); +6 a frame left in the hit list
  listing, not found.

## Fourth pass (2026-12-28, coordinator's open items) - state

- Done: the margin draws keep their own animation fields (a per-slot shadow at EXT+$C00 of
  what the held branch changes, but the place, entry and class): margin enemies animate at
  margin 128 (frames 3004-3016 of the judge's scene: the bat's wings, the tomato's squash).
- Done: the +6 a frame was the hit list's slot of an enemy made ahead (the original's slot free,
  its BEQ taken 3): debited 8 (15 listed). The judge's scene, DMC off: 0 a frame on frames
  3001-3300 but one, 3088 (-60): there the original makes from the stage list (bank 0
  $9AE0-$9B5D) an entry the hack had made ahead, code the hack skips.
- Freeze, DMC off, pkH4/pkO4 scene to frame 3400: off, 40 lag frames, the same set; on, 39 for
  40, the paths part at 3364 (not traced yet; lead: an asleep enemy woken at the band runs on
  from the hack's object, the original spawns it then, as at 3088).
- Not done: the attacks-off holds (a kept shot, the hit test's pairs) in bank 10; the play checks
  (a shot hitting a margin enemy with the attacks on and off, a slotless record woken).

## Fifth pass (2026-12-28, the coordinator's tasks 1-7)

- Attacks off: a shot leaving the screen is removed by the game in game time (its RAM and time the
  original's); the hack keeps a ghost (its move of the frame undone) that runs the game's shot code
  held after the game's shots' turn (`JSR $9573` hooked), in the arrays with the game's shots
  hidden, everything but the sprite page's place put back. The pairs the original lacks (ghosts x
  every enemy, game shots x awake margin enemies and enemies made ahead) are tested in zone time
  after `JSR $9D6C` (hooked), 16-bit across; the game's hit list is the original's. The 16-bit
  distance hook `$9DC4` dropped. Checked with a poked shot: removed at 256, its ghost hits the bat
  at 262 (hp `$00`->`$FF`, sound `$21`); with the attacks on, no hit. The beam weapon (`$96D5`)
  keeps no ghost.
- f3088 (-60): the hack's slots full of enemies made ahead, so the game's own spawn stopped at its
  full test. `wide_lspawn` at `$9AC8` (the game's calls): every enemy made ahead hidden from the
  spawn, the entry's own handed over (its columns into the slot the game made), a slot the game
  took for another entry drops the hack's enemy (made again by the scan). Enemies made ahead stay
  so until that spawn (no band test any more); records are made again by the game's spawn only.
  Judge's scene: 0 on all frames 3001-3300.
- Also found: margin_join's page test charged 4 for every BNE (LDA #3 cleared Z); an enemy made
  ahead's held turn owed a charge of 2, not a debt of 4 (the two errors cancelled in the judge's
  scene, -6 a frame in pkH4); column copies of $0400-$04F0 (8-bit index wrap); sh_mark read a
  table from the zone (PPU registers): computed now.
- Lag, pkH4/pkO4, DMC off, to 3400: 6C1 40 for 40 (same set); 6E1 39 for 40 (parts at 3364):
  with slotless off (2E1) the cycles match but for the +n/-n pairs around lag frames; with
  slotless on the frames around each lag frame shift by ~20 cycles from 3005 (open, records'
  path).
- Brief item 26: `hold_in` at every hook's entry; from a PATCH=0 state loaded with the pack (6E1)
  the game's cycles equal the original's on all 300 frames. A state made with the pack loaded
  without it: no hang, same cycles.
- Code: page 1 of the zone ($500B = $C1) for the cold routines; resident 2 KiB holds what the
  game's code reaches from there.
- Parity, options off, margins 0 and 128, 6000 frames: RAM and nametables equal.
- Not done: brief item 27's CDL diff of every slot loop; a record woken by the camera in play.

## Sixth pass (2026-12-28, the coordinator's three items)

- The +n/-n pairs and the 6E1 39 for 40: the NMI's way on an unfinished frame ($E2E4 LDA $F0 /
  BPL $E33D) costs 7, its BPL crossing a page (USA, Europe); the hook gave back 6. Each lag frame
  moved the following frames 1 cycle earlier. Found with a per-instruction trace placed by the PPU
  position (probe TRACEF/TRACEPC, scratch trc.ps1, t/tcmp2.py). Fixed: CHARGE 1 there. Now the
  main loop's start equals the original's on every frame 3000-3400 (6C1, 6E1); pkH4 cycles 0 on
  every frame 3001-3400; lag 40 for 40 with 6C1, 6E1, 2E1.
- CDL-style diff (per-PC game cycles, 3001-3100, 6C1/6E1/2E1/01/21): only hooked places and the
  instructions their debts hold differ.
- Not done: a slotless record woken by the camera in play.

## Seventh pass (2026-12-28, the judge's CHANGES)

- Item 27: the children's free slot $DEF7 (bank 12 $89FD) hooked, wide_freeid: the first slot the
  original would take, when it holds an enemy made ahead, is freed first (the enemy dropped, the
  scan remakes it); the flash item's loop $C98D hooked, wide_flash: an enemy made ahead is a free
  slot there. Judge's repros: children 6C1/2E1 0 a frame 3001-3200; flash 0 a frame 3001-3080.
- RNG: $9E/$9F kept through an enemy made ahead's held handler. st2new.st 6E1, unpinned, 1200
  frames: cycles, lag, $9E/$9F equal.
- Item 26 at margin 0: hold_in's 26 cycles owed (WV_OWE) and paid at the next sprite build's
  start or wait. s0_2999.st, margin 0, 6E1 and 1: cycles, lag, RNG equal 600 frames; RAM equal but
  the stack's free bytes.
- Minor: wide_vis returns Y = $14 as $DC21 does; wide_wait keeps X; the attacks comments fixed.
- pkH4 lag 40 for 40 with 6C1, 6E1, 2E1; judge's scene 0 a frame; pkH4 0 a frame 3001-3400;
  parity off at margins 0 and 128 over 6000 frames.

## Eighth pass (2026-12-28, the judge's one defect)

- Free-slot leftovers: the hack saves a slot's 32 columns and $015A (in the slot's shadow block)
  before making an enemy ahead there, and puts them back on every drop path (children's search,
  game's spawn eviction and handover, records, $DED0 in a held handler or an asleep $DC21). The
  game's spawn path now decides in advance whether the spawn makes the entry (free slot, no dup,
  not done): a first try restored leftovers when the spawn found a dup and broke slot 4 (+281 at
  3089 of the judge's scene), fixed.
- X and Y kept at wide_shots, wide_hits and wide_spr_end (the NMI's $9C/$9D in the wait differed).
- Judge's split repro (pkH4s/pkO4s): 6C1, 2E1, 01, 21: 0 cycles on every frame 3001-3100, zero
  page equal at 3010, 3030, 3100 (slot 4 keeps the hack's enemy made ahead, as designed).
- Re-checked: judge's scene 0 a frame; pkH4 0 a frame 3001-3400; lag 40 for 40 (6C1, 6E1, 2E1);
  flash 0; st2new RNG equal 1200 frames; s0_2999 margin 0 (6E1, 1) cycles and RAM equal but the
  free stack; parity off at margins 0 and 128.

## Ninth pass (2026-12-28, the held calls' scratch; core lot 2)

- Zero page: margin_scan (LIST_TABLES, LIST_SPAWN), every held handler of an enemy made ahead
  (wide_ai to wide_next) and the asleep enemy's held $DC21 run between zp_save and zp_load: the
  game's scratch ($00/$01, $17, $19, $20-$2B, $2E/$2F) and the RNG put back. $0414 equal in the
  split repro now (it came from the same held calls).
- Merged feat/wide-new (96d9d24c, core lot 2, no stash: accessors copied aside and re-applied
  with git apply); catalogue 260 after the merge.
- Per-instruction charges ($501E reads, $5024/$5023 stores): every hook site whose first game
  instruction takes 3 cycles or more is now a JMP into the zone, the rest of the replaced
  instructions charged one by one, back to the game's next instruction; JSR sites stand for the
  game's JSR. The sprite fill's start charged before the margin sprites, the game's fill going on
  from the next place. Three sites start with a 2-cycle instruction (9AC8 LDA #, DEF7 LDY #, JP
  E3BF LDX #): the boundary after it is not kept. Debts left: the object loop's BNE taken for an
  enemy made ahead (1), the hit list's (5).
- DMC on, power-on, margin 128, 6E1: 0 cycles on every frame 1-4000 (was a +-1 drift from 502).
  Japan, beta, Europe: see the checks below.
- DMC off re-checks: judge's scene 0 a frame 3001-3300; pkH4 0 a frame 3001-3400; lag 40 for 40
  (6C1, 6E1, 2E1); split repro 0 cycles, RAM equal outside the stack but slot 4 (as designed);
  power-on 6C1/6E1 RAM equal at 2540-2560; st2new 6C1 RAM equal to 1100 (sprite page aside), 6E1
  cycles and RNG equal 1200 frames; flash 0.
- Open: 6C1/01/2E1/21 from power-on part at 3845-3850 (pre-existing in the eighth pass's pack,
  DMC on or off): a slot loop still to find. st2new 6C1 parts at 1151: the game's spawn hands over
  an enemy made ahead that moved (by design).

## Tenth pass (2026-12-28, the coordinator's three items)

- f3845 (6C1, 01, 2E1, 21 from power-on): the first instruction that differs is the collision
  lookup $C031 for slot 2's x ($DF32 -> $C000): the game's spawn of entry $12 (slot 2, f3844)
  handed over the enemy made ahead, which had moved (x $AF for $A6, $04E2/$04F2). Not a slot loop.
  With margin_freeze on (2E1, 21) the handover now keeps the game's fresh object (spawn_end): 2E1
  and 21 exact to 6000 (cycles and RAM; 2E1 DMC on too). With the freeze off (6C1, 01) the moving
  enemy carried on is the design: cycles part at 3845, RAM at 6000 differs in slot 2 and $9B only.
- Hooks on a 3-cycle-or-longer instruction: the spawn on $9ACC (LDA $0589, after $9AC8's LDA # /
  STA $1C), the children's search on $DEFB (CMP $0370,Y, each loop turn; the loop's first byte is
  the BPL target, allowed as the hook's first byte), Japan's NMI tail on $E3C1 (JSR $E40A; $E3BF is
  a branch target).
- wide_vis reads $14/$20 before charging the RTS. The NMI's paths ($C05F, $C186, the sound engine
  in 8 KiB bank 8) write neither; 400 frames of play watched: no interrupt writes them.
- DMC on, 6E1: USA 0 cycles 1-4000; Japan, beta, Europe 0 on 1-3000 (unpinned); USA 2E1 0 on
  1-6000. DMC off: pkH4 0 on 3001-3400; judge's scene, split (RAM outside the stack but slot 4),
  flash, lag 40/40, st2new 6E1, s0_2999, parity 0/128: equal.
- no_slowdown (6E5): +-1 a frame from frame 6, DMC on or off: the overclock's own timing change.

## Eleventh pass (2026-12-28, no jump at the hand-over)

- margin_freeze on: an enemy made ahead no longer wakes at the band [-32, 288); it sleeps until the
  game's own spawn of its entry (spawn_end keeps the game's fresh object), and wakes only on the
  4:3 screen without one. Its state as the game's spawn made it (32 columns, $015A) is kept at its
  making (sp_save, EXT+$E80-$FC9) and put back when its first-frame run ends (sp_load): the still
  copy stands where the original's spawn makes the object (slotless records too).
- Hand-over frame by frame (2E1, power-on): copy in slot 4 at x $05A0 still to 3837; at 3838 the
  game makes entry $12 in slot 2 at $05A0, the copy gone; $05A1, $05A2 ... as the original's.
- 2E1, 21, 6E1 DMC off: cycles 0 on 1-6000, RAM equal at 3838, 4500, 6000; DMC on: USA 6E1 1-4000,
  2E1 1-6000, Japan/beta/Europe 6E1 1-3000 all 0. pkH4 0 on 3001-3400, judge's scene, split, flash,
  st2new 6E1, s0_2999, lag 40/40 (6C1, 6E1, 2E1), parity 0/128: equal.

