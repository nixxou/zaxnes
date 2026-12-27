# WIDE: Life Force (USA)

Night lot of 2026-12-27, game 12 of the list (`widescreen-nuit/PROMPT.md`); second pass the same
day: every option of the Options window. Full description: `docs/hacks/lifeforce/WIDESCREEN-HACK.md`.

## State: done, with written waivers

| | |
|---|---|
| A1 margins | horizontal stages: right from the columns drawn ahead (48-144 px by stage, backdrop beyond), left from the screen's history; vertical stages: waiver (one nametable wide, walls at both sides, the other nametable is the score bar) |
| A2 margin enemies | done: 9-bit x per slot, list read ahead, removal band [-OM-16, 256+OM+16) |
| A3 attacks 4:3 | done (on); off: shots fly into the right margin and kill there; missiles stay 4:3 (waiver: terrain-following) |
| A4 asleep, A5 grey, A6 slotless | done (records of 24, drawn without a slot, woken at x 240) |
| A7 invincible | done (bytes `$D1A9`, `$C3E2`) |
| A8 edge spawns | done (generators at x 240+OM, capped 3, 4 slots free) |
| A9 reserve | done (3 slots kept, eviction of margin enemies for the game's spawns) |
| A10 level select | done (pause + Select) |
| A11 no slowdown, smooth, parity | done; without no_slowdown 48 extra lines keep the lag the original's; parity: RAM equal but `$2D` (RNG stirred by the main loop, hook cycles) and stack bytes |
| A12 other builds | Rev 1, Europe, Europe VC: packs + catalogue + decoder; Japan Salamander (VRC3): waiver, other code everywhere |
| A13 | done (catalogue EN/FR, idle loop `$E761`-`$E76A`) |

Not checked: full playthroughs per option; European builds beyond stage 1.
