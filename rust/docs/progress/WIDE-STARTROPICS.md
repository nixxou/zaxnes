# WIDE: StarTropics (USA, USA VC, Europe, Europe VC)

Night lot of 2026-12-27, game 11 of the list (`widescreen-nuit/PROMPT.md`), finished on
`feat/wag-startropics` (packs: `wag-startropics`). Hack doc: `rust/docs/hacks/startropics`.

## State: done after judge round 1 (2026-12-27), waivers A5 and A6

| | |
|---|---|
| A1 margins | done: overworld/villages from the map screens; dungeons: room in play from the nametables, rooms beside and wide rooms' halves from the ROM (`Room_FindRecord` + `RoomDrawOpData` replayed); palette from `PaletteBuffer` |
| A2 margin_enemies (0, on) | done: map people (no enemies on the map) near/drawn within the margins, 16-bit x; dungeon enemies of wide rooms drawn in the margins (record high bytes through the multiplexer) |
| A3 margin_freeze (5, on), tint (6, on) | done: people asleep until the game's band; dungeon enemies held (bit 7 clear) until the screen or a shot of Mike's; off, awake with a ninth bit of x in every compare (banks 24, 25, 27); grey per record for the held ones |
| A4 mike_attacks_4_3 (7, on) | done: off, Mike's shots fly into the margins within the room with a ninth bit, 16-bit Combat_CheckWeapon1/2, wake asleep enemies; on, the original removal at 8/$F8 |
| A5 edge spawns | waived: no generators |
| A6 reserve/slotless | waived: 8 map objects made at area entry, 6 dungeon slots at room entry, nothing waits |
| A7 invincible (1, off) | done (falls still kill) |
| A8 no_slowdown (2, on) | done; hack needs 0 extra lines (measured) |
| A9 smooth_scroll (3, off) | done: overworld x/y, dungeon x (NextScroll ring unrolled) |
| A10 level_select (4, off) | done: the game's debug start; its other tests off (walk anywhere $A190, Select-held dungeon exit $E411, Select alone ending $E140 to the title); games begun from the selects are not saved, games from the file select save |
| A11 parity | done: USA and Europe, overworld and dungeon (debug start), and the normal title/file select/name entry over 6000 frames: only dead stack bytes |
| A12 | done: USA VC (USA pack), Europe (PAL pack, `-D EUROPE`), Europe VC (Europe pack); no Japanese release |
| A13 | done: `startropicswide/disasm/jogalleciez`, `docs/hacks/startropics`, `startropicswide/probes` |

## Not done / not checked / known limits

- Doors of the rooms beside: done in the decoder (feature pokes give the exits' classes
  $A8/$A9, RoomFlagsTable bits 0/1 the open ones, record 8 + (exit & 3) drawn at the exit);
  record decoding checked against the game's own redraw (29/29 tiles).
- Not seen in play: an awake margin enemy chasing or shooting (the scripts in rooms $1B, $21
  move the same awake and asleep; the aimed shooter of room $31 puts itself back at its tile);
  the 16-bit compares run (counted).
- Top margin row empty for a frame at room changes; vertical room transitions report the x on
  the ring's other half (a 256 step, taken as a cut).
- The Sub-C in the margins not checked in play.
- The Hackset hacks/translations of the game (other CRCs) are not catalogued.

## Study notes

- Probe start without the name entry: a copy of the ROM with an NES 2.0 MMC6 header and bank 30
  `$8001` = 1 (`probes/parity.ps1` and `euparity.ps1` describe both); an iNES copy loses the
  MMC6 by CRC lookup.
- Labels to addresses: assemble a bank with `ca65 -l` (`probes/stlst.sh`).
- The European bank 30 (`probes/dis.py`): logic loop run twice when a frame lagged, mux after it.
