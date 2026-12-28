# WIDE: Wizards & Warriors (USA, Rev 1, Europe, Japan, beta)

Night lot of 2026-12-27 (`widescreen-nuit/AGENT-BRIEF.md`): every option of the Options window.

## State: done for USA, USA Rev 1, Europe, Densetsu no Kishi Elrond and Tale-EnE

| | |
|---|---|
| A1 margins | done: decoder `wide_decode/wizardsandwarriors.rs` from the level's map (bank 2 `$8587`: screens, 64- and 32-pixel blocks, tiles), palettes 4-7 from `$05B7`-`$05C5`, self-check on the edge columns, the masked left column and the row above composed |
| A2 enemies in the margins | done: spawner passes the game's first, then held with the camera moved by OM (at most 128), the builder's band with margin objects drawn in a second pass after the screen's (held), objects across an edge through the game's own sprite loop (high bytes at its end), the game's own objects' band (`$CFCF`), Kuros' nearness on 16 bits (`$9EEC`) |
| A3 asleep, tint | done: list entries made outside `[-16, 272)` skip their handler (`$8A20`) until inside or their state changes; grey |
| A4 attacks 4:3 | done: Kuros' dagger and second item (slot 1, ~2.5 px/frame, they reach the margins) on the game's band when on, the wide band off |
| A5 edge spawns | done: the generator (`$A5E1`: `$A667`, `$A67A`, `$A60D`) at the wide edge, the game's band of its objects (`$CFFF`) widened by OM so they keep its slack: births per level as the original's (before: remade every 8 frames) |
| A6 reserve, slotless | done: two slots kept free, waiting spawns retried at the spawner's start (`$ED93`), slotless records drawn by `$FA56` in a lent slot after the split (`$81B6`, only after a sprite build) |
| A7 invincible | done: `$E32A` (every hurt through `$E328`) and the drain (bank 1 `$B448`) |
| A8 no slowdown | done (`$8852`), ended at the main loop's wait `$82F5` (`idle_loop`; `$82CF`, `$8319`, `$82F8` in Europe, Japan, beta); off: no overclock. The hack's time is held, each hook charging back the game's cycles; the objects the original does not have run held in every per-object loop, charged as its empty slot: margin 128, matched frames within half a line of the original's on all builds, defaults and $001 |
| A9 smooth scrolling | done (`$885C`): x and y in play; 221 moving frames, offset 0 or 256 |
| A10 level select | done: pause + Select starts the next level's first area as a boss's door (`$B21C`, `$B843`), chain of 8 checked |
| A11 parity | the reset the base's only hook: power-on, every option off, RAM equal every frame, stack included, margins 0 and 128, all five builds; at margin 0 the split equal to the cycle every frame (each option alone, the defaults without no_slowdown, all builds), also from a state made without the pack |
| A12 | Rev 1 (`26535EF5`, bank 3 +12), Europe (`5E6D9975`, PAL, banks 0/3 moved), Densetsu no Kishi Elrond (`A72FDE03`: RAM and routines moved, aligned by instruction sequences, bus conflicts) and Tale-EnE (`A8B1D1D1`, routines moved): each its pack and catalogue entry, run in play |
| A13 | done |

Also fixed on the way: the pause's letters (written straight into the sprite page) kept stale
high bytes (`$B217`); the other screens' sprites cleared (`$B18C`; treasure and initials screens
checked); the pad read inside the next frame's overclock read `$FF` and paused the game: fixed in
the core on feat/wide-new (the ports see the overclock's cycles), merged here, the pack's
workaround removed and the run re-checked.

Judge round (2026-12-27): split timing (cost cut, OM 96), the decoder's redrawn left columns on rejected rows (nametable's own tiles) and blank tiles out of its check, second sprite pass, idle loop at the main loop, Kuros' nearness on 16 bits, doc corrections (shots, level select's 5000 points).

Re-judge round: late splits removed (drawing of the margins after the split, heavy-frame wait of margin handlers, the game's own band for its objects).

Doc: `docs/hacks/wizardsandwarriors/WIDESCREEN-HACK.md`. Probes: `wizardsandwarriorswide/probes`.

Re-judge round 3 (2026-12-27): the hack's time held in the core's timeless zone (merged from
feat/wide-new: b91b7528, 78bb161d), each hook charging back exactly the game's cycles it stands in
for; the margin enemies' handlers, the margins' spawner passes, the late pass and the reserve's
makes held; no wait of any object, no overclock asked; Europe's own delay kept; OM 128; NMI
stub charging back an NMI's entry taken in the zone.

Re-judge round 4 (2026-12-28): the edge emitters run the game's own edge path (timed) then the
on-screen loop held; the objects the original does not have (margin list enemies, Kuros' shot
past the edge, what a held handler makes) held in the object loop ($8A00), Kuros' collisions
($D71C/$D7F9), the sprite build's draw calls and the spawner's removal loop, charged as the
original's empty slot; margin objects the original has flagged off the screen as it flags them;
nested holds counted; branches across pages charged per build; CFCF's band widened by OM for the
edge spawns; margin passes make no entry past the wide view; the pause clears the whole page;
hold_in at every hook (states made without the pack); the NMI stub removed (the core counts the
entry). Merged feat/wide-new (TMNT, DW2, core lot).
