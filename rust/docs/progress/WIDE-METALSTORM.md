# WIDE: Metal Storm (USA)

Night lot of 2026-12-27 (`widescreen-nuit/AGENT-BRIEF.md`): every option of the Options window,
USA and Japan builds. The hack's document: `docs/hacks/metalstorm/WIDESCREEN-HACK.md`.

## State: done, USA and Japan

| | |
|---|---|
| A1 margins | done: decoder `wide_decode/metalstorm.rs` from the stage's map (bank 8 `$803A`), attributes (`$97BC`) and tiles (bank 10 `$8020`), both axes (the 240-line loop); equal to the nametables over 64 x 30 (stages 0, `$10`) |
| A2 enemies in the margins | done (component): band `$DCB0`/`$DA8F` moved out by OM (at most 160), the margins' columns swept through the game's spawn `$CE45`, the terrain past the ring read from the ROM (`$EB22`), margin sprites on the second page, left removals (bank 5 `$A67C`, bank 9 `$B303`) at the wide edge |
| A3 asleep, tint | done: margin spawns skip `$DD48`/`$E32B`/`$DB9B` (`$DCE7`) until their column is the game's own, or a shot reaches them |
| A4 attacks 4:3 | done: on, the shots keep the game's band and stay unseen past the edge; off, drawn and removed at the wide band |
| A5 edge spawns | done: bank 5's walker (`$AF30`), flyer (`$B07C`), zone point (`$AF18`) and bank 7's edge entries (`$AB00`) at the wide edge; stage 6 born at dx 384 instead of 256 |
| A6 reserve, slotless | done: margin spawns leave 4 slots free, wait when they cannot; slotless records (12) drawn by `$F282` in a lent slot, made again awake when a shot reaches them |
| A7 invincible | done: `$E5AF`, bank 1 `$BA1F`, `$B6EB`, the clock `$F5B4`; the crush (`$907B`) still kills, in the label |
| A8 no slowdown | done (`$FD04`); off: 24 lines without the objects' margin (measured: the logic frames `$0431` the original's), 48 with it, in play only |
| A9 smooth scrolling | done (`$FD35`): x with its fraction, y unwrapped; 839 of 839 moving frames at offset 0 (margins 128 and 0) |
| A10 level select | done: Select in play ends the stage the game's way (`$34` = 6, `$35` = `$0439`) |
| A11 parity | every option off: 6000 frames RAM for RAM the original's at margins 0 and 128; options on, no_slowdown off, margin 0: but `$33`, `$0719` and the stack |
| A12 | the Japanese build (*Juuryoku Soukou Metal Storm*, `FDB8AA9A`) done; the Hackset's translations (`CF521D53`, `1C575064`, `F610D497`) are not in the game database |
| A13 | done |

Found in passing, not fixed here (not this lot's files): in `nes_bus.rs` `tick_as`, the stall
and overclock path does not advance `self.cycles`, so the input strobe's reload never lands
during overclock lines: pad reads there return all ones. The pack reads the pads at the NMI's
start to avoid it.

Probes: `metalstormwide/probes` in the packs repository (with `tools/zaxnes-probe-accessors.patch`).
