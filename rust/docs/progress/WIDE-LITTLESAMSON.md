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
| A8 no slowdown | done: 255 at `$E0C6`; without it the zone is timeless (`$5007` bit 6) and each hook gives back the exact cycles of the code it replaces (`$501E` charges, `$5020` debts), the work for objects the original lacks under the explicit hold (`$501F`) |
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
- The hack's time: the timeless zone (AGENT-BRIEF item 23), no overclock without no_slowdown. The
  spawn's two searches and the generators' counts read a held slot as the original's free one (its
  object moved to another free slot, or given up); a script's own search of the slots does not.
- Judge 3 item 4: an object back on the screen from a margin, which the original removed, keeps
  its work under the hold (`WV_GONE` kept). A sound asked for by held work is dropped.
- Judge 3 item 5: edge spawns change the run (stage 4 on `ls_slow16`); written in the doc's limits,
  not fixed (margin_edge_spawns off keeps the original's run).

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

- Re-judge (65b942b9 / f385f60, CHANGES): the flags path of the list's kind took the palette path
  for every entry (`A` was the pass): `LDA $02 / AND #$E0` before `$915B`; the player's touch was
  8-bit (an enemy a page away hurt him): `wide_tdx` at `$84EB`; the hero-select screen kept a page's
  high bytes: cleared at the NMI when no sprites were built; the overclock replaced by the timeless
  zone.
- Round 3, found on the way: `$F7B2`'s replaced code ends with the game's own `JMP $F7CF` (22
  cycles, not 19); `$9120` and `$9015` hooks forgot their `NOP`s; the wait hook `$E6FD` moved the
  NMI (the wait's `STA $12` came after the NMI was taken): the wait left to the game, its work at
  the NMI; `cross_move` lost X; `wide_newend` took X as the new slot (the spawn's loop leaves it 16
  past per descriptor byte): pages and sleeps of objects made by objects were written elsewhere
  and the edge spawns never worked; a generator's count saw a flier kept in a margin and sent its
  next ones late; a margin object woke and ran a frame before the original made it (now the
  game's own column makes the entry in its place).

- Judge 3 (CHANGES, the review's `gd` counter): the crossing frames ran the rest of the object's
  turn in game time (now held, the original's `$8018` skip given back); a margin attack's test ran
  in game time (`wide_atk`, `$83FB`); the free-slot searches paid for held slots and put new
  objects elsewhere (`wide_srch_lo` `$9112`, `wide_srch_hi` `$8923`, the generators' flags hide);
  objects back from a margin ran in game time (held). Found on the way: a sound started by held
  work ran the sound driver in game time (`wide_snd`, `$E7BD`); `chg_c34` cleared the carry its
  callers branch on (no object made from frame 1513); a free slot kept the gone mark of its last
  attack (a new attack ran held: `sweep` clears a free slot's page and mark). Result: margin 128,
  `7E1`/`21`/`221`, every frame within one cycle of the original's but one (2), the NMI's latency.

## Notes

- TCRF's page for the game, fetched for debug features, held text addressed to agents
  (instructions unrelated to the game); ignored. No debug features listed there.
- Probe scripts in `littlesamsonwide/probes/`, the accessors in `tools/zaxnes-probe-accessors.patch`.
