# WIDE: Kid Icarus (USA, Europe)

Night lot of 2026-12-27, game 6 of the list (`widescreen-nuit/PROMPT.md`), then its own agent
(branch `feat/wag-kidicarus`, packs branch `wag-kidicarus`).

## State: done (judge's second round applied)

| | |
|---|---|
| A1 margins | done: vertical stages (worlds 1 and 3: the row the game drew, around), world 2 and the sky world (screens decoded from the ROM), fortresses (the rooms left and right on the map, openings and changed cells) |
| A2 objects in the margins | done: vertical stages (every object's sprites drawn again at the stage's other side); world 2 (the items' and platforms' lists ahead, the waves born at the edges, the objects leaving left, sprites across the edges); the sky world (its waves born at the edges, leaving, across); fortresses waived (a room's enemies are made when Pit enters it) |
| A3 asleep, tint | done: world 2's platforms and items; the waves at the wide edges are grey pictures with `margin_freeze`, awake in their slots without it |
| A4 attacks 4:3 | done in world 2 and the sky world (`pit_attacks_4_3`: off, the arrows cross 256 on a 9th bit, new from the kind 0 to `$8x`, hit margin objects, world 2's tile test at the true x); waived in vertical stages (margins = the screen's own places) and fortresses (other rooms) |
| A5 edge spawns | done: world 2's `$40`, `$28`, `$38`, the sky's `$30`, `$40`, `$38` from the wide edges (`margin_edge_spawns`); world 2's `$48` held at the wide edge, its y found on the screen ahead the hack decodes (`XMAP`, the game's `$AE66`), a picture or awake; waived: vertical stages and fortresses (born at fixed places inside the screen, routines in the doc) |
| A6 reserve, slotless | done for world 2's platforms (reserve: the slot given back when the other three free); for the waves nothing to reserve (the wave's slots taken by the game when it makes the wave) |
| A7 invincible | done: touches and shots `$DB2E`, hurting tiles `$CFA3` (checked at runtime), sky world `$B149`; falls still kill |
| A8 no slowdown | done (`$EB2E`); without it 48 lines with an objects' margin, 4 without |
| A9 smooth scrolling | done: y in the vertical stages (checked frame by frame in 1-1; Zaxnes smooths x only today), x in world 2 and the sky world |
| A10 level select | done in every stage loop (banks 2, 3, 5); the sky world first on to Medusa |
| A11 parity | done: margin 0, 4000 frames from power-on; with the final hooks, from states saved without the pack, 2-2, 2-3 and the sky world at margin 0 and with every option off (RAM equal but `$26` and the stack until the game first takes something from `$26`, then its own way, D11); with the defaults the waves' slots as the original's |
| A12 other builds | done: Rev 1 and its Virtual Console release (`configure` places; the sky world checked on Rev 1) |
| A13 | done: `kidicaruswide/disasm/zaxnes-local`, `docs/hacks/kidicarus`, `kidicaruswide/probes` |

## Choices made without asking

- Frame work at the NMIs' last call (`$C856`).
- No margin: the frame work returns at once (20 cycles), for the margin-0 parity.
- The code moved to the widescreen fantome (8 KiB at `$2000`, RAM at `$5000`): 4 KiB was 692 bytes short.
- World 2's `$48` held at x 16 = `$F7` + the margin, walking in at a quarter of a pixel a frame (its speed) besides the camera, made by the game when it reaches `$F7`; awake (freeze off) it is handed at `$E7`.
- Arrows: the 9th bit also updated after the frame's move (frame end), so the crossing frame is drawn.
- Awake platform at the hand-over: the game's re-making skipped for its slot (it keeps its y and data byte).
- World 2's objects ahead and the waves at the wide edges are pictures by default (the game's
  slots untouched).
- A timed wave member comes in at 2 pixels a frame (about its first speed).
- An awake wave member runs 16 pixels inside its edge (its frame's move never at the game's
  removal at x `$F8`) and is handed to the game there.
- World 2's `$38` picture at y `$78` (the game picks its y at its making, on a free tile).
- Arrows: a new arrow (its kind going from 0 to `$8x`) takes Pit's side of 256; the 9th bit cleared at every removal.

## Commits

See `git log` of both branches (the final report lists them).
