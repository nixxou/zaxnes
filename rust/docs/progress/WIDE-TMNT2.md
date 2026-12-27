# WIDE: TMNT II: The Arcade Game (USA)

Night lot of 2026-12-27, game 5 of the list (`widescreen-nuit/PROMPT.md`); finished in its own
worktrees the same day (`feat/wag-tmnt2`, packs `wag-tmnt2`).

## State: every option done, on every build (A12: Europe, Australia, Japan)

| | |
|---|---|
| A1 margins | done: `wide_decode/tmnt2.rs`, every stage from its screen list, layouts and blocks (792/792 tiles, 768/768 palettes against the nametables) |
| A2 objects in the margins | done: the game's off-screen flag `$0556` is the x's ninth bit; the draw's copy (`$CE87` vector) draws flagged objects and edge overhangs in the margins, the flying objects' band (`$F3CB`) moved out by OM (at most 200), the list's foot soldiers made OM further out (bank 9 `$A9C6`), its world objects past the right edge made ahead (`$D2F5`, `$A8EE`) |
| A3 asleep, tint | done: an object made ahead sleeps (`$F0F1` vector: set-up run once, then moved by the scroll as `$F7BC`), greyed, woken at its trigger or on the screen |
| A4 `turtle_attacks_4_3` | done: slots 4-6 (the hit test's attackers besides the turtles, `$E827`) keep the 48-pixel band and stay unseen past the edge; off, drawn in the margins and no hit while flagged (`$E82B`); eight scripts that remove an attacker once flagged read 0 there (`wide_flagged`). Checked in play: stage 6's kicked cone flies into the right margin, drawn, no hit traced |
| A5 edge spawns | done: the generators' soldiers (kind `$23`, bank 10 `$815A`) sent OM further out, within the stage's ends |
| A6 reserve, slotless | done: one pair kept free (`RES_KEEP` 1; the enemy state spans 30 tables, so no records for the soldiers), else from the game's edge; slotless: an object made ahead is a picture (frame, palette, place) drawn in a lent slot at `$CE95`, the game making it at its trigger |
| A7 invincible | done (health `$0568`/`$056A` refilled at `$FE6C`) |
| A8 no slowdown | done (overclock 255, `$FE47`); without it 16 lines with OM, none without; `idle_loop` `$FDE7`-`$FDF2` |
| A9 smooth scrolling | done (`$FE75`): stage 11 walked at margin 128, all options: 1601 moving frames, offset 0 |
| A10 level select | done (paused, Select: state 4 step 2, the next stage) |
| A11 parity | timing only: RAM identical (but `$22`, pinned, and the stack) up to frame 1683 at margins 0 and 128 with options off; at 1684 a pad read spoiled by the DMC on one side (the game drops it, `$FF05`). Explained in the doc (D11) |
| A12 other builds | done: Europe and Australia (PAL, MMC3, places + 4/+ 7 in the fixed banks), Japan (VRC4: its moved code, bank pair mapping `$DAF8`, sprite tables); packs `tmnt2-europe-`, `tmnt2-australia-`, `tmnt2-japan-widescreen.zxpk`, the decoder's tables per build; each played into stage 1 at margin 128 (margins, soldiers from the wide edges, level select, invincible) |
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

## Checked in play since the first report

- The made-ahead objects at margin 128, default options, the waves ended the game's way by the
  probe (`WAVEEND=3`: generators' counts, health 0 before player 1, the mousers' hole, the
  turrets, `$8B` once a wave is empty): stage 3's `$8B` and `$8C`, stage 6's and stage 10's `$8B`
  (pictures, greyed, the game making them at x `$20` at their triggers), stage 9's turrets (list
  kind `$94`), stage 11's `$92` (pictures), `$9A` and `$96` (sleepers, nothing to draw yet), each
  at its original place in the stage and awake at its trigger (doc section 5).
- Two fixes found so: a sleeper whose set-up changes its kind ($94 to $92) woke at once (a turret
  shooting from the margin a screen early); an object with no frame after its set-up was made
  again and freed each frame in slotless mode. Both stay sleepers now.
- The decoder's tables were not at the USA's places in the other builds (Europe + 7, Japan its
  own): found by the code reading them, `tmnt2::EUROPE`, `tmnt2::JAPAN`.

## After the judge's review

- A state made without the pack hung with it (the hooks' vectors 0 until the frame's settings):
  the script call's hook falls back to the game's call (the draw's vector is set earlier in the
  same sprite build); checked with the judge's `np1700.st`,
  options 0 and `7E5`.
- A state made with the pack is no longer offered without it (`to_off` False, reason in
  `build.py`: an object made ahead asleep in a slot, its entry passed, both in the extension's
  RAM). The judge's stall of `s11_2600.st` without the pack is the wave in progress ($8B 1, a
  generator sending, Right held), the same with the pack; the real fault was the early object
  and the entry made twice.
- STAGE_SCREENS moved per build (Europe `$ECEF`, Japan `$ECEA`), checked with its table and the
  game's read (`$DDBB`).
- A lent picture slot is given back with its three y's cleared, as `$F4D1`.
- A4 with the attacks off: the margin soldiers' turns translated (as Ninja Gaiden's
  `wide_turn`): hit in the right and the left margins, knocked back there, hit again there;
  the offset a whole number of 16-pixel blocks (the soldiers' grid alignment `$92D6`) and the
  16 pixels by each edge translated too. Parity at margin 0, options off: the same as before
  (RAM identical to frame 1683, the DMC-spoiled pad read at 1684): the draw hook keeps its
  plain indirect jump, only the script call tests its vector.

## Not checked

- The owner's movies: none for this game.
- Stage 9's `$8B` (entry 36) and stage 10's later sections in slot mode: the probe's bot stalls
  (turrets' knockback); their kinds are covered on other stages.

## Commits

- zaxnes_zxpksources (`wag-tmnt2`): `19ec087` (disassembly), `2a2b42b` (pack), `98c4105` (doc),
  then the options lot: `e6ecc88`, `5dc1a6b`, `ca4a434`, `0252108`, `2b57f31`.
- Zaxnes (`feat/wag-tmnt2`): `0013cf8a` (decoder, pack, catalogue), `05f34c08` (doc), then the
  options lot: `14eb1a66`.
- After the review: zaxnes_zxpksources `bd4f6e7`, `1595686`, `df6f76a`; Zaxnes (see the log of
  `feat/wag-tmnt2`).
