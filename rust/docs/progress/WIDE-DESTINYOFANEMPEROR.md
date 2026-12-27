# WIDE: Destiny of an Emperor (USA)

Branch `feat/wag-destinyofanemperor` (Zaxnes), `wag-destinyofanemperor` (pack sources,
`destinyofanemperorwide`). Hack doc: `rust/docs/hacks/destinyofanemperor/WIDESCREEN-HACK.md`.

## State

| Point | State |
|---|---|
| A1 margins | done: decoder `wide_decode/destinyemperor.rs` (the world's grid, bank 9), self-checked against the centre |
| A2 people | done (`margin_enemies`, "People in the margins"): the second sprite page from each person's block and 8-bit x |
| A3 asleep, tint | done (`margin_freeze`, `margin_freeze_tint`, both on), the drawing alone: a person out of the game's window (`$F79F` bit 0) is drawn still, grey, where it left the window (a copy in the hack's RAM); the game's person moves on as in the original (RNG and encounters untouched); back in the window it shows where it is |
| A4 attacks 4:3 | waived: no attack on the map, the fights on their own screen |
| A5 edge spawns | waived: no generators |
| A6 reserve, slotless | waived: every person has its slot from the map's start; the margins' people take no game sprite |
| A7 invincible | done: battle damage (bank 14 `$9916`), effect `$1A` (`$BA8D`), the halving event (bank 13 `$AB2F`), the field's loss (`$E5B1`); all checked, the class 7 floor walked, the halving and the effect run by a probe stub |
| A8 no slowdown | done: `$EEFF`, 255; idle loop `$C016`-`$C018`; off, the original's late frames frame for frame (the hack runs in the zone's hold, each hook's site given back by a debt) |
| A9 smooth scrolling | done: `$F70A`, x and y, offset 0 against the playfield |
| A10 level select | done: B held + Select in the field, the next visited place through its door on the world map |
| A11 parity | done: 9000 frames from power-on, RAM and PRG-RAM equal at margins 0 and 128 |
| A12 builds | done: Tenchi o Kurau (Japan) and Rev 1, their own packs (places found by their instructions, `JAPAN_REV0`/`JAPAN_REV1`); parity, margins, people, level select, invincible checked on both |
| A13 disassembly, doc, probes | done (`disasm/zaxnes-local`, rebuilt byte for byte) |

## Choices made without asking

- The disassembly is local (no public one; the catalogue's earlier listing was taken for Mega Man 2).
- Level select on B + Select: Select alone (held, with A) opens the field's menu (`$F152`), so the
  hook sits in front of that test and needs B held; the places are the world map's door records,
  found by `tools/build.py` with a fill of the walkable blocks (the records do not say which map a
  door is in).
- No slowdown's hook at `$EEFF`: the first place (`$EEE4`) covered the target of the NMI's task
  loop (`$EEE6`) and broke the picture.
- The hack's code runs in the zone's hold (`$5007` bit 6, from the reset and each NMI): no frame
  time, no overclock with no_slowdown off; each hook site's JSR and NOP over the instructions it
  replaces given back as a debt (`$5020`), as the Dragon Warrior II pack does (a first version
  counting the hack's cycles into overclock lines was replaced by it).
- The copy of the disassembly first put in `ext-disasm` was removed: `ext-disasm` is read-only;
  the disassembly lives in `destinyofanemperorwide/disasm` only.
- REVIEW point 3: the changed screen checked against the game's drawing; the opened chest seen
  in the margin only (no state near a chest with a fresh screen).
- margin_freeze first skipped the person's step (`$F926`); the step draws the shared random
  numbers (`$F938`-`$F942`, the encounters and battles too), so the 4:3 game changed: replaced by the
  still copy drawn in the margins, the game untouched.
- The decoder's chests: eight places of five bytes (`$D97C`, `CPY #$28`), not ten of four.
