# WIDE: Life Force (USA)

Night lot of 2026-12-27, game 12 of the list (`widescreen-nuit/PROMPT.md`); second pass the same
day: every option of the Options window; third pass (coordinator's review): the map decoder, the
missiles in the margins, Salamander (Japan). Full description:
`docs/hacks/lifeforce/WIDESCREEN-HACK.md`.

## State: done, one written waiver (the vertical stages' margins)

| | |
|---|---|
| A1 margins | horizontal stages: both margins from the stage's map at any width (right: the drawn columns, then the map; left: the screen's record, then the map); vertical stages: waiver with the code's places ($E0F1-$E0F5, $E16B-$E185, $E19E-$E1A7: one nametable, 8 blocks across) |
| A2 margin enemies | done: 9-bit x per slot, list read ahead, removal band [-OM-16, 256+OM+16); the enemies' bullets are slots too |
| A3 attacks 4:3 | done (on); off: shots and missiles fly into the margins, their terrain from the map (6502 `map_solid`), hitting the enemies of their margin |
| A4 asleep, A5 grey, A6 slotless | done (records of 24, drawn without a slot, woken at x 240) |
| A7 invincible | done (bytes `$D1A9`, `$C3E2`) |
| A8 edge spawns | done (generators at x 240+OM, capped 3, 4 slots free) |
| A9 reserve | done (3 slots kept, eviction of margin enemies for the game's spawns) |
| A10 level select | done (pause + Select) |
| A11 no slowdown, smooth, parity | done; without no_slowdown 48 extra lines (Salamander 80) keep the lag the original's; parity: every margin hook in the `margin_enemies` component (core = reset vector only), every option off: RAM (stack included) and PRG-RAM byte for byte the original's over 6000 frames, M0 and M128, USA, Europe, Salamander (reference PATCH=0 OPTS=0, nothing pinned) |
| A12 other builds | Rev 1, Europe, Europe VC: packs + catalogue + decoder; Salamander (Japan, VRC3): ported by role (`SAL_HOOKS`), pack + catalogue + decoder, stage 1 played at M128 and M248 |
| A13 | done (catalogue EN/FR, idle loops `$E761`-`$E76A`, Salamander `$E66E`-`$E677`) |

Not checked: full playthroughs per option; the European builds and Salamander beyond the stages
named in the doc; the missiles' terrain in the left margin where walls had grown or broken.
