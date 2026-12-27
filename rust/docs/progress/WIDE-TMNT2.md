# WIDE: TMNT II: The Arcade Game (USA)

Night lot of 2026-12-27, game 5 of the list (`widescreen-nuit/PROMPT.md`); finished in its own
worktrees the same day (`feat/wag-tmnt2`, packs `wag-tmnt2`).

## State: every option done; other builds not done yet (A12)

| | |
|---|---|
| A1 margins | done: `wide_decode/tmnt2.rs`, every stage from its screen list, layouts and blocks (792/792 tiles, 768/768 palettes against the nametables) |
| A2 objects in the margins | done: the game's off-screen flag `$0556` is the x's ninth bit; the draw's copy (`$CE87` vector) draws flagged objects and edge overhangs in the margins, the flying objects' band (`$F3CB`) moved out by OM (at most 200), the list's foot soldiers made OM further out (bank 9 `$A9C6`), its world objects past the right edge made ahead (`$D2F5`, `$A8EE`) |
| A3 asleep, tint | done: an object made ahead sleeps (`$F0F1` vector: set-up run once, then moved by the scroll as `$F7BC`), greyed, woken at its trigger or on the screen |
| A4 `turtle_attacks_4_3` | done: slots 4-6 (the hit test's attackers besides the turtles, `$E827`) keep the 48-pixel band and stay unseen past the edge; off, drawn in the margins and no hit while flagged (`$E82B`) |
| A5 edge spawns | done: the generators' soldiers (kind `$23`, bank 10 `$815A`) sent OM further out, within the stage's ends |
| A6 reserve, slotless | done: one pair kept free (`RES_KEEP` 1; the enemy state spans 30 tables, so no records for the soldiers), else from the game's edge; slotless: an object made ahead is a picture (frame, palette, place) drawn in a lent slot at `$CE95`, the game making it at its trigger |
| A7 invincible | done (health `$0568`/`$056A` refilled at `$FE6C`) |
| A8 no slowdown | done (overclock 255, `$FE47`); without it 16 lines with OM, none without; `idle_loop` `$FDE7`-`$FDF2` |
| A9 smooth scrolling | done (`$FE75`): stage 11 walked at margin 128, all options: 1601 moving frames, offset 0 |
| A10 level select | done (paused, Select: state 4 step 2, the next stage) |
| A11 parity | timing only: RAM identical (but `$22`, pinned, and the stack) up to frame 1683 at margins 0 and 128 with options off; at 1684 a pad read spoiled by the DMC on one side (the game drops it, `$FF05`). Explained in the doc (D11) |
| A12 other builds | not done yet (Japan, Europe) |
| A13 disassembly, doc, probes | done: `tmnt2wide/disasm/zaxnes-local`, `docs/hacks/tmnt2`, `tmnt2wide/probes` (`zz_new.rs` with `ENTLOG`, `gen.py` runs, `esum.py`, `lists.py`) |

## What was learned

- The game runs whole in its NMI, with a `CLI` (`$F9F9`) for its raster IRQ, and reads the pad
  twice, dropping a read the DMC's fetch spoils. Any cycle of hack code in the NMI moves which
  frame's read is spoiled: a first version testing every sprite in the game's loop moved a press
  at frame 1648. The fix: without a margin the game's own draw and script calls run, through
  vectors set each frame (5 cycles per object); with a margin, a copy of the draw.
- The camera stops while `$8B` is not 0 (bank 6 `$8019`): pinning it to 0 lets a probe walk a
  stage to the end of its section without beating the waves (an artefact: the list then passes
  entries whose screen the camera left while their slots were short, as the game does).
- The enemies all enter from the edges, flagged; the list's world objects (kinds `$80` and up)
  past the right edge are the only things made ahead.
- The `HANDOFF.md` of the local disassembly mislabels the camera (`$B7`/`$BA` are the scroll's
  step, the camera is `$B4:$B1`, fraction `$AE`) and the health (`$0568,X`, named `objTimer`).

## Not checked

- The made-ahead objects of stages 3, 6, 9 and 10 (kinds `$8B`, `$8C`, `$94`, `$96`, `$9A`) in
  play: only stage 11's turrets (`$92`) were seen made ahead (the probe's bot does not beat the
  waves; the sections were walked with `$8B` held at 0).
- The owner's movies: none for this game.

## Commits

- zaxnes_zxpksources (`wag-tmnt2`): `19ec087` (disassembly), `2a2b42b` (pack), `98c4105` (doc),
  then the options lot: `e6ecc88`, `5dc1a6b`, `ca4a434`, `0252108`, `2b57f31`.
- Zaxnes (`feat/wag-tmnt2`): `0013cf8a` (decoder, pack, catalogue), `05f34c08` (doc), then the
  options lot: `14eb1a66`.
