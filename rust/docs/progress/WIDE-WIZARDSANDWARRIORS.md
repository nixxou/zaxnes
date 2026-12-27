# WIDE: Wizards & Warriors (USA, Rev 1, Europe)

Night lot of 2026-12-27 (`widescreen-nuit/AGENT-BRIEF.md`): every option of the Options window.

## State: done for USA, USA Rev 1 and Europe; Japan and the beta not done (other code)

| | |
|---|---|
| A1 margins | done: decoder `wide_decode/wizardsandwarriors.rs` from the level's map (bank 2 `$8587`: screens, 64- and 32-pixel blocks, tiles), palettes 4-7 from `$05B7`-`$05C5`, self-check on the edge columns, the masked left column and the row above composed |
| A2 enemies in the margins | done: spawner passes moved by OM (at most 128, `$EDC6`/`$EDCD`), sprite builder band and emitters on 16 bits (bank 3 `$FA87`, `$FB23`, `$FC0F`, `$FB7B`, `$FC6C`), the game's own objects' band (`$CFFF`) |
| A3 asleep, tint | done: list entries made outside `[-16, 272)` skip their handler (`$8A20`) until inside or their state changes; grey |
| A4 attacks 4:3 | done: Kuros' item shot (slot 1) on the game's band when on, wide band off; it falls 45-80 px from Kuros |
| A5 edge spawns | done: the generator (`$A5E1`: `$A667`, `$A67A`, `$A60D`) at the wide edge |
| A6 reserve, slotless | done: two slots kept free, waiting spawns retried at the spawner's start (`$ED93`), slotless records drawn by `$FA56` in a lent slot (`$8857`) |
| A7 invincible | done: `$E32A` (every hurt through `$E328`) and the drain (bank 1 `$B448`) |
| A8 no slowdown | done (`$8852`); off: 48 lines with the objects' margin, none without, ended at the sprite-0 wait (`idle_loop`) |
| A9 smooth scrolling | done (`$885C`): x and y in play; 221 moving frames, offset 0 or 256 |
| A10 level select | done: pause + Select starts the next level's first area as a boss's door (`$B21C`, `$B843`), chain of 8 checked |
| A11 parity | widescreen off: the original; margin 0 / options off from a no-pack state: RAM equal but the stack over 1500 frames; from power-on the first level's start one frame later (timing) |
| A12 | Rev 1 (`26535EF5`, bank 3 +12) and Europe (`5E6D9975`, PAL, banks 0/3 moved) built and run; Japan *Densetsu no Kishi Elrond* (`A72FDE03`) and the beta *Tale-EnE* (`A8B1D1D1`): code laid out otherwise in every bank, not done |
| A13 | done |

Also fixed on the way: the pause's letters (written straight into the sprite page) kept stale
high bytes (`$B217`); the other screens' sprites cleared (`$B18C`); the pad read inside the next
frame's overclock reads `$FF` (Zaxnes: the input strobe's reload counts the console's cycles,
which stand still in the overclock) and paused the game: taken as no change (`$8300`). The core
side (the strobe in the overclock) is left for the core's owners.

Doc: `docs/hacks/wizardsandwarriors/WIDESCREEN-HACK.md`. Probes: `wizardsandwarriorswide/probes`.
