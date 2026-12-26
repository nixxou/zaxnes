# Widescreen from GitHub disassemblies: Dragon Warrior, Crystalis, Double Dragon II

Owner request 2026-12-26: Super C, Crystalis, Dragon Warrior, Double Dragon II and Metal Gear, from
their disassemblies (downloads approved). Then (same day) every point of
`zaxnes_zxpksources/REQUIREMENTS.md` for the three games done: things in the margins, the
reserve where it applies, invincible, level select, smooth scrolling, no slowdown, every build.
Branch `feat/wide-new`, not merged.

| Game | Decoder | Pack (zaxnes_zxpksources) | Builds |
|---|---|---|---|
| Dragon Warrior | `wide_decode/dragonwarrior.rs` | `dragonwarriorwide` | USA, Rev 1 (one pack) |
| Crystalis | `wide_decode/crystalis.rs` | `crystaliswide` | USA, USA/Europe SNK 40th (one pack) |
| Double Dragon II | `wide_decode/dd2.rs` | `dd2wide` | USA, Rev 1 (one pack), Europe (PAL pack), Japan (own pack) |
| Super C | | | blocked: no ROM on the machine |
| Metal Gear | | | not doable: only an MSX2 (Z80) disassembly exists |

## Per game (REQUIREMENTS.md points 1-4)

| | Dragon Warrior | Crystalis | Double Dragon II |
|---|---|---|---|
| Margins from the game's data | yes | yes (camera screen down signed since this round) | yes |
| Things in the margins (`margin_enemies`, bit 0) | the people of towns and castles (the fights are random) | the area's objects, drawn; a killed one comes back out of the wide view | every object (enemies walk off the screen); thrown things removed past the margin |
| Asleep / tint / edge spawns | not applicable: nothing made ahead | not applicable: objects act off the screen in the original, the respawn is the only generator (moved) | not applicable: enemies come from the mission's lists |
| Reserve | not applicable: all people made at the map's start | not applicable: one slot per spawn | not applicable: two enemies by design, all drawn |
| Attacks into the margins | not applicable: fights on their own screen | stays 4:3: collisions are 8-bit screen coordinates between drawn objects (margin objects out of them, as off the original screen) | not applicable: the players stay on the screen |
| Invincible (bit 1) | hits, swamp, barriers | monsters, swamp, poison | hits to the players |
| No slowdown (bit 2) | yes | yes | yes |
| Smooth scrolling (bit 3) | player x at DoMMC1 | the NMI's camera copy | camera at the scroll copy |
| Level select (bit 4) | field Select: overworld by the next town | hold Left/Right + Select: previous/next town | Select on the title: next starting mission |

## Checks run

- Parity: margin 0 against no pack, RAM/PRG-RAM/nametables the same but the stack (Crystalis,
  DD2); people/objects on against off: the centre of the picture the same.
- Crystalis: an object in the right margin drawn at its place; monster on the hero: 20 of 48 life
  without invincible, none with; Right+Select: Brynmaer, Left+Select: Leaf.
- DD2: an enemy walking off the right edge drawn in the margin; 1500 frames of the first fight: no
  loss with invincible (79 to 49 without; a first version killed the player: the borrow flag,
  fixed); 3 Select on the title: Undersea Base. Rev 1, Europe and Japan started into mission 1.
- Dragon Warrior: people in the right margin entering Brecconary; the hit's `SBC PlyrDamage` read
  as `SBC #$00`; Select: overworld by Brecconary then Garinham, walked on (a first version left a
  bad return address: crash, fixed with the command window's return).
- Tests: builtin/wide/pack 88, app hack_options 3, clippy no new warning.

## Left

- Other builds not done: Crystalis Beta (prototype), God Slayer (Japan: 76k bytes differ, hooks
  moved), Dragon Quest (Japan: other layout). Each needs its own port (hooks and decoder data).
- Crystalis: swapped screens (`$62F0`) not seen in play; DD2: vertical sections not reached.
- Owner's play test of the three games.
