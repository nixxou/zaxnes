# Audit of the recent widescreen packs against REQUIREMENTS.md (2026-12-26)

Scope: the WIDE-NEW games (11), WIDE-NEW8 (7), CV3, Zelda 1, Dragon Warrior, Crystalis, DD2.
Method:

- the catalogue's options of each USA entry (`builtin_patches.rs`), compared with the common keys
  and bits of REQUIREMENTS part A;
- each hack doc searched for a written reason for each key it lacks.

"Gap" = no option and no written reason. "Doc only" = the feature does not apply, but the reason
is not written. "Feature" = the feature applies and is missing.

| Game | Lacking, no written reason | Kind |
|---|---|---|
| Zelda 1 | margin enemies, smooth scrolling, level select, reserve; bits not common (invincible 0, no_slowdown 1) | owner 2026-12-26: "Zelda 1 c'est particulier" (one-screen rooms, the scroll only between rooms): write the reasons, no forced features |
| Castlevania III | edge spawns (6 generators exist), freeze, attacks 4:3, reserve, slotless | feature: edge spawns, attacks; others to study |
| Gradius | attacks 4:3 (the ship's shots), edge spawns (the flyers' sends), freeze, slotless | feature: attacks, edge spawns |
| City Connection | attacks 4:3 (the cans), freeze, reserve, slotless | feature: attacks; doc: one slot per kind |
| Legend of Kage | attacks 4:3 (shurikens), freeze, reserve, slotless | to study (shurikens "never leave the screen") |
| Goonies | level select (stages exist, `$A3`), freeze, attacks 4:3, reserve, slotless | feature: level select; others to study |
| Castlevania II | level select (a town warp, as Crystalis), slotless | feature: town warp; doc: slotless |
| Legacy of the Wizard | level select (a room warp), slotless | to study; doc: slotless |
| Felix the Cat | attacks 4:3, edge spawns, slotless | to study |
| Kung Fu | attacks 4:3 (melee only?), slotless | doc |
| Journey to Silius | edge spawns, slotless | doc |
| Ghosts 'n Goblins | slotless | doc |
| DuckTales, DuckTales 2 | slotless; level select (owner: native stage select enough, not written) | doc |
| Contra, Chip 'n Dale, Batman, Shatterhand, Shadow of the Ninja, Jackie Chan | none | ok |
| Dragon Warrior, Crystalis, DD2 | none (reasons written this lot) | ok |

Other points:

- Chip 'n Dale and Journey to Silius have `level_select` on bit 0 and `margin_enemies` on bit 4
  (keys right, bits not the common ones).
- Smooth scrolling not yet checked for the one-picture lag (`picture_camera` against the PPU
  scroll) on the WIDE-NEW8 games, CV3, Zelda 1 and the three of WIDE-DISASM5.
