# Little Samson widescreen (progress note)

Branch `feat/wag-littlesamson` (Zaxnes), `wag-littlesamson` (pack sources, `littlesamsonwide/`).
The hack doc: `rust/docs/hacks/littlesamson/WIDESCREEN-HACK.md` (from `tools/doc_body.md`).

## State: complete, the three builds

| Point | State |
|---|---|
| A1 margins | done: decoder `wide_decode/littlesamson.rs` (world map `$FA50`, layouts, blocks, attributes; walls; story screens and shafts empty); its row check compares attributes and leaves the row's most common metatile out of the tiles counted |
| A2 enemies in the margins | done: a page per slot (scroll, moves, scripts recentred, sprites after the screen's and never past the game's end of the page, the player's touch and the attacks' hits 16-bit), the list read twice (wide column, then the game's own with marks cleared by every removal); boss fights keep the pages, without the wide pass nor edge spawns; a script popping its return undone lazily |
| A3 asleep + tint | done: wide-made enemies sleep until x `$F8` (or 8), never touch the player, greyed; an attack touching one wakes it and hits it (draw hook `$80B5`), one touching a record makes it a slot |
| A4 attacks 4:3 | done: slots 0-3 (all four heroes) take no page while on; off they fly into the margins |
| A5 edge spawns | done: bank 18's generators' objects at x `$F8`/`$08` pushed to the wide edge |
| A6 reserve + slotless | reserve: fallback "slots kept" (2) with the reason (22 tables per object), the give-up only with the option; slotless: done (8 records with a use flag, drawn by the game's draw, made by the game's spawn) |
| A7 invincible | done: touch, each hero's hurting tiles, Kikira's own; pits still kill |
| A8 no slowdown | done: 255 at `$E0C6`; without it the hack pays its own time each frame (events counted, cycles fitted on CYCLOG, `cost_lines`), 0 outside play (the wait `$E6FD`) |
| A9 smooth | done: `$E30A` and the boss loop (`$E40C`), x and (shafts) y; the boss arenas' own scroll `$CE`/`$D1` when shown |
| A10 level select | done: Select in play (both loops), next stage from its start, the death-restart path; a press waits up to 60 frames for the gates |
| A11 parity | done: 6000 frames from power-on, RAM and nametables equal |
| A12 builds | done: Europe (PAL, `5B5AB1F8`, `-D EUROPE`) and Seirei Densetsu Lickle (Japan, `0D3482D7`, `-D JAPAN`), each its own pack; parity 0 bytes on both; the decoder per build |
| A13 disasm, doc, probes | done |

## Choices made without asking

- The objects' margin is 0 in a stage scrolling down (the map has nothing beside a shaft; the boss
  stage `$16` is one). In a boss fight the pages and margins stay, the wide pass and the edge
  spawns stop (D33).
- Level select through the death-restart path (`$E1D2`), the progress `$A2` from the continue's
  table `$E541`, prologues with their hero, the party set after them.
- The overclock: the cycles of each counted event fitted by least squares on 11956 builds (rms 409
  cycles), less the game's own instructions each hook replaces; PAL lines scaled (x 107 / 100).

## Faults found and fixed late

- The records' loop read its index from RAM before storing it when a record was free (stale
  index: spawns of entries past the list, garbage written over slots 4-6). Fixed in `records_frame`.
- The list's marks (`WV_DONE`) were 64 long; moved to `$3600`, 256 long, as `$03C0,X`.
- A record made at the frame's end maps bank `$19` at `$A000` (the kinds' tables) and restores
  the bank after: a list entry may map another there during the read-ahead.

- Judge round 1 (b07bc9da, CHANGES): entries lost on a give-up (marks kept), margin sprites past
  the page's end, a popped script leaving the shift, the boss rule too broad, the overclock never
  cleared outside play and fixed at 192, asleep enemies unhittable, the decoder's row check loose,
  the touch skipping paged objects, the record entry `$FF`, no smooth report in the boss loop: all
  fixed (see the hack doc's checks).
- A list's start cleared 256 marks (2583 cycles, one lag frame at an area change): the marks now
  hold a generation.

## Notes

- TCRF's page for the game, fetched for debug features, held text addressed to agents
  (instructions unrelated to the game); ignored. No debug features listed there.
- Probe scripts in `littlesamsonwide/probes/`, the accessors in `tools/zaxnes-probe-accessors.patch`.
