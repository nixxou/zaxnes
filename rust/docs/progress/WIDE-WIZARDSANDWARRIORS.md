# WIDE: Wizards & Warriors (USA, Rev 1, Europe, Japan, beta)

Night lot of 2026-12-27 (`widescreen-nuit/AGENT-BRIEF.md`): every option of the Options window.

## State: done for USA, USA Rev 1, Europe, Densetsu no Kishi Elrond and Tale-EnE

| | |
|---|---|
| A1 margins | done: decoder `wide_decode/wizardsandwarriors.rs` from the level's map (bank 2 `$8587`: screens, 64- and 32-pixel blocks, tiles), palettes 4-7 from `$05B7`-`$05C5`, self-check on the edge columns, the masked left column and the row above composed |
| A2 enemies in the margins | done: spawner passes moved by OM (at most 128, `$EDC6`/`$EDCD`), sprite builder band and emitters on 16 bits (bank 3 `$FA87`, `$FB23`, `$FC0F`, `$FB7B`, `$FC6C`), the game's own objects' band (`$CFFF`) |
| A3 asleep, tint | done: list entries made outside `[-16, 272)` skip their handler (`$8A20`) until inside or their state changes; grey |
| A4 attacks 4:3 | done: Kuros' item shot (slot 1) on the game's band when on, wide band off; it falls 45-80 px from Kuros |
| A5 edge spawns | done: the generator (`$A5E1`: `$A667`, `$A67A`, `$A60D`) at the wide edge |
| A6 reserve, slotless | done: two slots kept free, waiting spawns retried at the spawner's start (`$ED93`), slotless records drawn by `$FA56` in a lent slot (`$8857`) |
| A7 invincible | done: `$E32A` (every hurt through `$E328`) and the drain (bank 1 `$B448`) |
| A8 no slowdown | done (`$8852`); off: no overclock at all (0 lines) |
| A9 smooth scrolling | done (`$885C`): x and y in play; 221 moving frames, offset 0 or 256 |
| A10 level select | done: pause + Select starts the next level's first area as a boss's door (`$B21C`, `$B843`), chain of 8 checked |
| A11 parity | every hook but the reset in its option's component; the reset's path ends on the game's own cycle: power-on, margin 0, every option off vs no pack, 6000 frames into play: RAM equal byte for byte, stack included, for all five builds |
| A12 | Rev 1 (`26535EF5`, bank 3 +12), Europe (`5E6D9975`, PAL, banks 0/3 moved), Densetsu no Kishi Elrond (`A72FDE03`: RAM and routines moved, aligned by instruction sequences, bus conflicts) and Tale-EnE (`A8B1D1D1`, routines moved): each its pack and catalogue entry, run in play |
| A13 | done |

Also fixed on the way: the pause's letters (written straight into the sprite page) kept stale
high bytes (`$B217`); the other screens' sprites cleared (`$B18C`; treasure and initials screens
checked); the pad read inside the next frame's overclock read `$FF` and paused the game: fixed in
the core on feat/wide-new (the ports see the overclock's cycles), merged here, the pack's
workaround removed and the run re-checked.

Doc: `docs/hacks/wizardsandwarriors/WIDESCREEN-HACK.md`. Probes: `wizardsandwarriorswide/probes`.
