# WIDE-GREMLINS2: Gremlins 2: The New Batch widescreen

Branch `feat/wag-gremlins2` (from `feat/wide-new`), packs repository branch `wag-gremlins2`
(`gremlins2wide/`). The hack doc: `rust/docs/hacks/gremlins2/WIDESCREEN-HACK.md`.

## State

| Point | State |
|---|---|
| A1 margins | done: decoder `wide_decode/gremlins2.rs` (screens, 32x32 blocks, quarters, tiles, attributes of the stage's bank `$E7`), self-check 28 of 32 |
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
| A12 builds | USA, Europe (PAL, `-D EUROPE`), Europe beta (by signatures) done; USA beta and Japan (FME-7) not done yet: their code differs everywhere |
| A13 | disassembly (`disasm/zaxnes-local`), doc, probes in `gremlins2wide/` |

## Choices made without asking

- The objects' margin is capped at 160 so that a margin spawn stays inside the screen past each
  side that `$DC21` keeps (the background goes to 248).
- The margins' sprites go in the console's page after the screen's (the second page is 8 x 8
  only, the game's sprites are 8 x 16).
- An asleep enemy runs its handler until it has drawn itself once (its first frame may only set
  it up), then sleeps.
- The level select uses Select (copied by the game to `$A8` bit 0, read nowhere).

## Not checked in play

- A shot of Gizmo's hitting an enemy in a margin (the attacks off): the shot was kept and drawn
  in the margin, the hit test's 16-bit distance was not seen hitting.
- A slotless record woken by the camera reaching it (records made and drawn in stage 2's start,
  where Gizmo cannot move across).
- Stages past 3, the bosses.
