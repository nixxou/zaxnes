# WIDE: Gradius (USA, Europe, Japan)

Redone 2026-12-30 after the owner's movie (`Gradius_USA.mv1`: "the enemies stay in the 4:3").
Branch feat/wag-gradius (packs: wag-gradius, `gradiuswide`). Doc: `docs/hacks/gradius/WIDESCREEN-HACK.md`.

## State

| | |
|---|---|
| A1 margins | done: decoder `wide_decode/gradius.rs` (nametables ahead, history behind), 120 pixels; the European and Japanese CRCs registered |
| A2 enemies in the margins | done: records of the hack (16, out of the game's 10 slots): the stage's list read ahead by a shadow of the sends; the left margin's enemies (removals `$AEF1` and `$B253`); drawn on the second sprite page |
| A3 asleep, tint | done: asleep records scroll with the stage, greyed, dropped when the game makes the enemy at x 240 (the game's RAM the original's) |
| A4 attacks 4:3 | waived: the shots hit only the game's slots by 8-bit screen distances (`$C000`); what reaching the records would take is in the doc |
| A5 edge spawns | done: the boss phases' fighters (`$C686`) from the wide edge, three at a time; the stage's own generator (`$C413`, fixed places) not concerned |
| A6 reserve, slotless | the records are the reserve by design: never a slot in a margin, a slot at the screen only with another kept free; the two options not offered (nothing to turn off) |
| A7 invincible | done (bytes) |
| A8 no slowdown | done; off: no overclock, the zone timeless, lag as the original's |
| A9 smooth scrolling | done (`$80B0`) |
| A10 level select | done (`$96A5`) |
| A11 parity | options off: RAM equal (stack included) at margins 0 and 120, 6000 frames; enemy options on: equal but stack bytes below its pointer |
| A12 | Europe (PAL, and its NTSC twin) and Japan: places moved by a table (`tools/build.py` BUILDS, `probes/find3.py`) |
| A13 | done: disasm, doc, probes |

Not here: enemies sent from behind (x 16) are not read ahead into the left margin: before their
send the place they come at is on the 4:3 screen (doc section 3).

## Rounds

- Judge round 1 (2026-12-30): the flyers' removal `$B253` hooked (the left margin was empty for
  them), left records seen at x 8, the NOPs after the hooks charged (debts 3 and 4), the records
  made while the shadow catches up awake with their frames run at once, one slot kept free when a
  record takes one, doc corrections, this note.
- Judge round 2 (2026-12-30): a left-margin record never takes a game slot again (rule 33: it
  stays the hack's own object, drawn, until its handler ends it or it leaves the wide view); the
  fake player x of `$80` removed (the handlers see the true player); `$AA`-`$AC` kept over a
  record's run. Sends lost to full slots at M = 120 against M = 0 (invincible, freeze on, 9000
  frames): the same 21, the original's own; the RAM equal but for the stack and `$9A`.
