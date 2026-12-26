# Widescreen from GitHub disassemblies: Dragon Warrior, Crystalis, Double Dragon II

Owner request 2026-12-26: Super C, Crystalis, Dragon Warrior, Double Dragon II and Metal Gear, from
their disassemblies (downloads approved). Branch `feat/wide-new`, not merged.

| Game | State | Decoder | Pack (zaxnes_zxpksources) |
|---|---|---|---|
| Dragon Warrior (USA), Rev 1 | done | `wide_decode/dragonwarrior.rs` | `dragonwarriorwide` |
| Crystalis (USA) | done | `wide_decode/crystalis.rs` | `crystaliswide` |
| Double Dragon II (USA) | done | `wide_decode/dd2.rs` | `dd2wide` |
| Super C | blocked: no ROM on the machine | | |
| Metal Gear | not doable: only an MSX2 (Z80) disassembly exists | | |

All three games' margins come from the game's own map data (their nametables are one screen
wide or kept around the player, so the plain ring would repeat the screen). Each decoder checks
its rows against the centre and keeps empty margins where the game shows something else.

## Checks run

- Dragon Warrior: model against the nametables on the overworld (960 of 960), in the throne room
  and a town; walked with M = 128.
- Crystalis: Leaf (area 2) and the Valley of Wind (area 3) against the nametables, attributes of
  Leaf; walked; title margins plain; margin 0 against no pack after 300 frames: RAM, PRG-RAM and
  nametables the same but `$01E8` (stack, the hook's return address).
- Double Dragon II: mission 1 against the nametables (24 playfield rows, 762 of 768 attribute
  quarters); fought and walked right; margin 0 against no pack: RAM, PRG-RAM, nametables the same.

## Left

- Crystalis: the swapped screens (`$62F0`) were not seen in play (no flagged screen reached);
  the decoder reads them as `$9AA1` of bank `$0D` does.
- Double Dragon II: vertical sections not reached in play (the plane's rows follow the game's
  `sub_C1D9`); no margin enemies (the game's enemies come in waves on the screen).
- Other builds: Dragon Quest (Japan), Crystalis and Double Dragon II of other regions, at the end.
