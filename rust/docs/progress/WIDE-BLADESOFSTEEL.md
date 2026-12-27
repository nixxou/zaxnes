# WIDE: Blades of Steel (USA)

Night lot of 2026-12-27, game 24 of the list (`widescreen-nuit/PROMPT.md`); finished on
`feat/wag-bladesofsteel` (packs `wag-bladesofsteel`). Hack doc: `rust/docs/hacks/bladesofsteel/`.

## State: every option done or waived with the game's reason

| | |
|---|---|
| A1 margins | done: decoder `wide_decode/bladesofsteel.rs` reads the rink's map in bank 1 as the column routine `$835C` does (screens `$A879`, blocks `$AA09`, attributes `$B43B`, the split `$47`); checked 990/990 tiles and palettes at the screen in 6 places; each row checked against the centre |
| A2 `margin_enemies` | done: the 12 skaters and the puck drawn in the margins (culls `$E0AF`, `$E736` record the slot, the sprite build's end `$802A` draws it with a 16-bit x, the first record turning each frame); a component of its own (hooks applied only with the option on); the game's slots still cut, so its logic and collisions are the original's |
| A3 `margin_freeze`, tint | waived: nothing is made ahead (the 12 skaters and the puck exist from each face-off and play on the whole rink in the original) |
| A4 attacks 4:3 | waived: every collision (checks, pick-ups, goalies) is between drawn slots in 8-bit screen coordinates, the original's rule kept; reaching the margins means rewriting ten collision routines (listed in the doc) and changing the game's rules |
| A5 edge spawns | not listed: no generator |
| A6 reserve, slotless | waived: fixed slots (0 the puck, 1-12 the skaters) for the whole game; the margins take none |
| A7 invincible | done: team 1's punches not counted in a fight (bank 0 `$AECC`); checked 5-0 for pad 1 |
| A8 no slowdown | done (`$C225`); `wide_draw` writes 255/64/0 each frame; with it off, 64 lines with a margin (measured: none lost at 128 and 248). With every option off nothing runs: a state with 255 loaded with options off keeps it (core clears only on an aid turned off) |
| A9 smooth scrolling | done (`$C25A`): x `$41:$40` and y `$42`, in a game only; 277/277 moving frames offset 0 |
| A10 level select | done: Select in play, while the clock runs (`$6C` = 0), ends the period (`$CF91`, the clock at 0:00 and `JMP $CFE4`) |
| A11 parity | done: every option off (margins 0 and 128) against no pack, 6000 frames from power-on: whole RAM and nametables equal. Margin 0 with `margin_enemies` on: `$24` differs, the game diverges by frame 4000 |
| A12 | done: USA Virtual Console (the USA pack), Europe and Europe Virtual Console (PAL pack `bladesofsteel-europe-widescreen.zxpk`; the decoder reads the moved tables from the code's operands); each run into a game, all parts found. Not done yet: Konamic Ice Hockey (Japan, FDS) |
| A13 | done: disassembly, doc, probes, accessors patch in `bladesofsteelwide/` |

## Not checked

- A natural fight (the checks used a fight set up by pokes between the two controlled skaters).
- The European builds' play past the first face-off beyond pictures (the same code).
- The app's test suite (not run, per the brief).
