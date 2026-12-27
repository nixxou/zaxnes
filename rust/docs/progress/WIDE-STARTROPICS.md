# WIDE: StarTropics (USA, USA VC, Europe, Europe VC)

Night lot of 2026-12-27, game 11 of the list (`widescreen-nuit/PROMPT.md`), finished on
`feat/wag-startropics` (packs: `wag-startropics`). Hack doc: `rust/docs/hacks/startropics`.

## State: done (with the waivers below)

| | |
|---|---|
| A1 margins | done: overworld/villages from the map screens; dungeons: room in play from the nametables, rooms beside and wide rooms' halves from the ROM (`Room_FindRecord` + `RoomDrawOpData` replayed); palette from `PaletteBuffer` |
| A2 margin_enemies (0, on) | done: map people (no enemies on the map) near/drawn within the margins, 16-bit x; dungeon enemies of wide rooms drawn in the margins (record high bytes through the multiplexer), held as the game holds them off the screen |
| A3 margin_freeze (5, on), tint (6, on) | done for the people (asleep: no wander, not solid, until the game's band); dungeon enemies always held (8-bit AI/combat), grey with freeze+tint |
| A4 attacks 4:3 | waived: weapon offset signed 8-bit, shots 8-bit screen x removed at the edge, Combat only bit-7 (on screen) enemies |
| A5 edge spawns | waived: no generators |
| A6 reserve/slotless | waived: 8 map objects made at area entry, 6 dungeon slots at room entry, nothing waits |
| A7 invincible (1, off) | done (falls still kill) |
| A8 no_slowdown (2, on) | done; hack needs 0 extra lines (measured) |
| A9 smooth_scroll (3, off) | done: overworld x/y, dungeon x (NextScroll ring unrolled) |
| A10 level_select (4, off) | done: the game's debug start, walk-anywhere test removed; no saving |
| A11 parity | done: USA and Europe, overworld and dungeon, only dead stack bytes |
| A12 | done: USA VC (USA pack), Europe (PAL pack, `-D EUROPE`), Europe VC (Europe pack); no Japanese release |
| A13 | done: `startropicswide/disasm/jogalleciez`, `docs/hacks/startropics`, `startropicswide/probes` |

## Not checked / known limits

- Neighbour dungeon rooms drawn from the ROM layout (a door opened there shows closed until
  entered); top margin row empty for a frame at room changes; vertical room transitions report
  the x on the ring's other half (a 256 step, taken as a cut).
- The Sub-C in the margins not checked in play; the level select's walk-anywhere removal checked
  by bytes only.
- The Hackset hacks/translations of the game (other CRCs) are not catalogued.

## Study notes

- Probe start without the name entry: a copy of the ROM with an NES 2.0 MMC6 header and bank 30
  `$8001` = 1 (`probes/parity.ps1` and `euparity.ps1` describe both); an iNES copy loses the
  MMC6 by CRC lookup.
- Labels to addresses: assemble a bank with `ca65 -l` (`probes/stlst.sh`).
- The European bank 30 (`probes/dis.py`): logic loop run twice when a frame lagged, mux after it.
