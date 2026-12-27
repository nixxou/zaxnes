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
