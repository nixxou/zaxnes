# WIDE: Teenage Mutant Ninja Turtles III: The Manhattan Project (USA)

Night lot of 2026-12-27, game 30 of the list (`widescreen-nuit/PROMPT.md`); finished by the
widescreen agent of the same day (branches `feat/wag-tmnt3`, packs `wag-tmnt3`), then its
second round (the coordinator's findings: the list read ahead, the decoder's blank rows, the
Japanese build).

## State: USA and Japan done (judge not run yet)

| | |
|---|---|
| A1 margins | done: decoder `wide_decode/tmnt3.rs` from the stage's screen table, blocks and attributes (pointers `$86`/`$88`/`$8A`, bank `$59`), self-check on the centre; a row the game drew over (stage 2's machines and signs, 14-26 of 32 columns) kept when a row within 3 is the stage's |
| A2 enemies in the margins | done (`margin_enemies`, bit 0, on): the enemies live off the screen already (16-bit place relative to the screen, moved by the scroll, acting); the hack draws them (`$973A`, `$9369`/`$93CF`, `$96A7`/`$970B`, high bytes per sprite page) and keeps the stage's objects from kind `$C0` within the wide view when the scroll leaves them (bank 11 `$CF15`) |
| A3 asleep, tint | done (`margin_freeze` bit 5 on, `margin_freeze_tint` bit 6 on): the stage's list (bank 0 `$A001`, call `$839B`) read ahead by OM; its objects placed past the right edge shown asleep in the margin until their entry, where the game makes them (born at the original camera and x); the scan stops at locks and vertical entries; grey through `WIDE_SPRHI + 1` |
| A4 attacks | done (`turtle_attacks_4_3`, bit 7, on): a thrown enemy (the A + B throw, bank 2 `$A744`) keeps its missile bit in a margin and hits enemies of the same margin when off (bank 1 `$DAAD`, bank 14 `$A8C7`) |
| A5 edge spawns | done (`margin_edge_spawns`, bit 8, on): the waves' places at x -1/257 (bank 1 `$DC2E`) and on the side pages (`$DBB9`) pushed out by OM, kept inside the stage |
| A6 reserve, slotless | done (`margin_reserve` bit 9 on: C7 way 2, two slots free to make one, a slot given back when the game finds none at `$A32A`, `$A0A6`, `$D368`; `margin_freeze_slotless` bit 10 on: the asleep are pictures, the last of their kind in the stage, seeded from `tools/kinds.txt`) |
| A7 invincible | done: the four stores of a player's health after a hit and the two drains while held (bank 6 `$AD0C`, `$B22E`); falls still kill (bank 7 `$D826`) |
| A8 no slowdown | done (`$F822`); without it, 6 lines without an objects' margin, 40 with one (frame counter `$23` at 2400 frames: `$5B` as the original at margin 0, `$5C` at 128, `$5B` at 248) |
| A9 smooth scrolling | done (`$F856`): x and y, in play only |
| A10 level select | done: pause, then Select ends the stage the way a boss's defeat does (`$40 = $0F`); the game's own OPTION menu kept as is |
| A11 parity | timing only: options off, margin 0, the frame counter equal at 2400 frames; the random number `$43/$44` differs (D11) |
| A12 | done: Japan (*TMNT 2*, VRC4 mapper 25, CRC `490E8A4C`): its own pack `tmnt3-japan-widescreen.zxpk` (defines `JAPAN`, `JP_MOVED`: fixed banks found by role), catalogue entry `TMNT3_JAPAN`, the USA's decoder; checked booting with margins and margin enemies |
| A13 | done: disassembly, doc `docs/hacks/tmnt3`, probes `tmnt3wide/probes` |

## Choices made without asking

- The objects' margin is capped at 224: an enemy's x is never below -256 (bank 1 `$DB1A`).
- The per-frame code runs in the NMI: the random number's timing changes (D11).
- The read ahead takes only the list's entries placed past the right edge: the ones placed on
  the 4:3 screen would show in the 4:3 before their camera, the left ones are behind a camera
  that moves right. Pictures are the default (they take no slot and nothing of the game counts
  them); asleep objects are taken away while the scroll is locked, since the game's lock fights
  count the enemies (bank 11 `$C4C6`).
- A kind not drawn yet in a stage and not seeded has no picture (stages 8 `$D4`, 11 `$D5`, 12-13
  `$E2`, stage 3 `$FC`: not seen in the bot's runs).

## What was learned

- `ram.inc`/`HANDOFF.md` mislabel the objects: `$047A,e`/`$0539,e` are the enemies' x on the
  screen, not a world x; `$04B4` is the height; bit 5 of `$0400` is the blink.
- The list's object entries are 12 bytes (flags, camera, kind, x, y, height, modes, `$05C9`);
  many of them carry the lock bit (`$48`): the camera stops at them until they are beaten.
- The camera only moves with the turtle, and stops while the turtle falls (`$0505,X` = 5).
- Stage 2's top rows show the backdrop on 5 lines where its IRQ split rewrites the scroll; the
  margins draw the tiles there (a host matter, not the decoder's).
- The Japanese build is a different mapper (VRC4) with the same banks 0-29.

## Judge round (2026-12-27)

- Invincible: `wide_hit` put back the subtraction's flags, so the game's death test after the
  store (`BPL $A454`/`$AA4F`, `BMI $D89E`) still killed; now the flags of the kept health
  (`LDA $04F1,X`). Health poked to 3, the bot fighting 3000 frames: no death with the option, a
  death at once without it.
- An asleep object always gives its slot back when the game finds none (the list lost an entry
  otherwise: cursor moved at `$A08E`, `BCS` at `$A0A9`); the reserve option only keeps the last
  slot. Checked with every slot poked full, reserve off: the `$D3` made at its entry.
- Pictures drawn last (`$94A2`, `wide_last`), after the effects' slots.
- Empty slots cleared of their asleep mark each frame.
- States: `to_off` false (asleep objects in the game's slots would run without the hack).
- Japan doc: 20 of banks 0-29 differ in operands; the hooked, checked and called places are the
  USA's.
- Lock releases with held props: the game's release (`$D965`) ignores the list's objects; stage
  0's `$0080` lock released at M = 128; stage 7's `$00C0` stays on for the bot at M = 0 as well
  (a wave enemy it does not beat).
- Sprites (checklist point 8): every margin sprite (and every sprite of a margin object) is kept
  aside during the game's build and put into the sprites the game left free at its end (`$94A2`),
  from a place that turns each frame the page fills; the second page cannot hold 8 x 16 sprites.
  Checked with the main loop's random stir made NOPs in a ROM copy (both runs play the same, M =
  248): the game's sprites identical on all 801 and 600 frames; the 4:3 centre identical on 781 of
  801, the 20 others only at x 237-255 where a margin enemy's body reaches into the 4:3. The page
  never filled in these scenes (the turn not reached in play). Overclock lines with the margin now
  40 (`$23` at 2400 frames: `$5C` at M = 128, `$5B` at 248; the original `$5B`).

## Not checked

- The judge (REVIEW.md) not run.
- A thrown enemy hitting another in a margin was not seen in play (one throw flew into the
  margin, alone there).
- The list's `$43` entries of stage 3 (`$0B00`) not reached by the bot; `$20` (stage 3) and `$35`
  (stages 12-13) were.
- The Japanese build only checked booting into stage 1 (the same code otherwise).

## Commits

- zaxnes_zxpksources `wag-tmnt3`: see `git log` (tmnt3wide).
- Zaxnes `feat/wag-tmnt3`: `builtin_patches` TMNT III entries and options, TMNT 2 (Japan), the
  decoder, the packs, the doc copy, this note.
