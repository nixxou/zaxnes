# WIDE: Kid Icarus (USA, Europe)

Night lot of 2026-12-27, game 6 of the list (`widescreen-nuit/PROMPT.md`), then its own agent
(branch `feat/wag-kidicarus`, packs branch `wag-kidicarus`).

## State: partial (the sky world's waves)

| | |
|---|---|
| A1 margins | done: vertical stages (worlds 1 and 3: the row the game drew, around), world 2 and the sky world (screens decoded from the ROM), fortresses (the rooms left and right on the map, openings and changed cells) |
| A2 objects in the margins | done in the vertical stages (every object's sprites drawn again at the stage's other side) and world 2 (the items' and platforms' lists ahead, the objects leaving left, sprites across the edges); sky world: leaving pictures and sprites across the edges only, its waves not done; fortresses waived (a room's enemies are made when Pit enters it) |
| A3 asleep, tint | done for world 2's platforms and items (pictures, or asleep in their slots); waived elsewhere (nothing made ahead across) |
| A4 attacks 4:3 | waived: nothing Pit can hit is ever in a margin (arrows on a timer; vertical margins are the screen's own places; world 2's margin objects are items and platforms) |
| A5 edge spawns | waived for the stages and fortresses (no generator at the edges: Rokman at the player's column, snakes from on-screen pots, vertical by height); the sky world's edge waves not done |
| A6 reserve, slotless | done for world 2's platforms (a slot taken only while the wave of four cannot come; pictures taking no slot) |
| A7 invincible | done: touches and shots `$DB2E`, hurting tiles `$CFA3`, sky world `$B149`; falls still kill |
| A8 no slowdown | done (`$EB2E`); without it 48 lines with an objects' margin, 4 without |
| A9 smooth scrolling | done: y in the vertical stages, x in world 2 and the sky world (checked: constant offset, 519 of 519 moving frames) |
| A10 level select | done in every stage loop (banks 2, 3, 5); the sky world first on to Medusa |
| A11 parity | done: margin 0, 4000 frames from power-on, frame counter equal at every frame, RAM equal but `$26` (D11) and the stack |
| A12 other builds | done: Rev 1 and its Virtual Console release (`configure` places; decoder `REV1` for the sky world's tables) |
| A13 | done: `kidicaruswide/disasm/zaxnes-local`, `docs/hacks/kidicarus`, `kidicaruswide/probes` |

## Not done

- The sky world's enemy waves (bank 3, slots `$60`-`$90`, kinds `$20`/`$21`, `$30`/`$31`): not
  made in the margins nor pushed to the wide edge.

## Choices made without asking

- Frame work at the NMIs' last call (`$C856`): at the sprite copy it pushed the NMI's PPU writes
  out of the vertical blank (the picture broke).
- No margin: the frame work returns at once (12 cycles), for the margin-0 parity.
- World 2's objects ahead are pictures by default (the game's slots untouched: its spawns the
  original's, same slots and x over 2400 frames of 2-3).
- The fortresses' margins show the neighbouring rooms whenever the map has one (closed walls
  included: they are the real rooms beside).

## Commits

See `git log` of both branches (the final report lists them).
