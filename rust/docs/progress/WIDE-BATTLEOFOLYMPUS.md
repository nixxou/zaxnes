# WIDE: The Battle of Olympus (USA)

Night lot of 2026-12-27, game 28 of the list (`widescreen-nuit/PROMPT.md`); finished by its own
agent (branch `feat/wag-battleofolympus`, packs `wag-battleofolympus`).

## State: done (every option done or waived), USA, Europe and Japan

- Unblocked: the name entry (`$E9B1`) enters an empty name again (`$E953`); A then Start, twice,
  then Start at the text (`$EBFB`) reaches play. The probe's inputs:
  `920-925:st,1150-1153:a,1200-1203:st,1300-1303:a,1350-1353:st,1500-1503:st` (play at ~1600).
- Margins: `wide_decode/battleofolympus.rs`, the room's map in RAM (`$0500`, 48 x 11 metatiles),
  tiles at the word `$34` in the bank of `$33`, palettes `$04C0`; 726/726 tiles checked.
- Pack `battleofolympuswide` (MMC1): frame settings at the main loop's RNG call `$C05C`; the
  sprite helpers' column tests and the copy of the buffer `$0300` to the page; asleep pictures at
  the object handler's distance test `$902C`; the fire's removal `$8828`; the edge generator
  `$806B`; aids at `$D472` (overclock), `$C0B5` (smooth), bank 0 `$8169`/`$848F` (invincible),
  `$C0D3` (area warp).

| Option | State | Check |
|---|---|---|
| A1 margins | done | 726/726 tiles; pictures in five areas |
| A2 enemies (`margin_enemies`) | done | slots drawn at their x in the margins, high bytes 256 |
| A3 asleep + tint | done (the game's own band: D27) | spider at 265 px tinted, wakes at the original's frame; off: awake |
| A4 `orpheus_attacks_4_3` | done | fire 5 frames on (as the original), 28 off |
| A5 edge spawns | done (the generator `$8058`) | eagles at 288 / 352 (asleep cap 64), same count |
| A6 reserve, slotless | waived | every object has its slot from the room's start (`$F165`), nothing made ahead |
| A7 invincible | done | 15 / 16 / 16 kept vs 3 / 8 / 13 |
| A8 no slowdown | done | HACK_LINES 32 (8 measured enough, 0 was 17 frames late) |
| A9 smooth | done | 370 moving frames, offset 0 |
| A10 level select | done (area warp 0-5) | Attica -> Argolis, -> Arcadia |
| A11 parity | done | margin 0 options off: stack only; options on but no_slowdown: equal |
| A12 builds | done | Europe (PAL pack, fixed bank moved), Japan (fixed bank and bank 0 moved, zero page from $75 up +4); parity at margin 0 and play checked in both |
| A13 | done | disasm, doc, probes in `battleofolympuswide` |

Waivers and choices are written in the hack doc (`rust/docs/hacks/battleofolympus/`).
