# WIDE-POWERBLADE

Power Blade widescreen pack, branch feat/wag-powerblade (packs: wag-powerblade, powerbladewide).

- Done: Power Blade (USA) `5CF536F4` (and its PlayChoice-10 and GoodNES overdumps, the same data
  CRC) and (Europe) `D0DF525E`, every option: margin enemies (objects' margin 56), their shots and
  children on their page with margin_freeze off, asleep, grey tint, slotless, room kept for the
  screen's enemies, blades limited to 4:3 (off: into the margins), no slowdown, smooth scrolling,
  invincible (touch, shot, suit, time; pits and deadly tiles still kill), level select (Select on
  the sector map, the gate too). Edge spawns waived: no generator at the edge (doc section 3).
- Margin decoder `wide_decode/powerblade.rs` (sector screens, 90 % self-check, rows 0-23).
- Judge round 1: the extension's zone time (`$500B` bit 5, `$501E`/`$501F`: the zone's code
  holds the machine, its exit runs the game's cycles in order, the clock to owe time back),
  `CpuBus::interrupt_entry`. Every hook a JMP or a JSR for a JSR with its game cycles queued: at
  margin 0 with the options on the NMI's entry, the pads' read and the main loop are the
  original's at every frame of 6000, the RAM too (stack aside). The margins' game code owed back:
  lag equal to the original's frame by frame, overclock 0.
- Not done yet: the objects' margin past 56 (a third page tracked, a band past 128, the terrain
  from ROM past the ring: doc section 5), Power Blazer (Japan, mapper 33), GoodNES translations.
- Not checked: deadly tiles with invincible, a boss room (where the original may lag).
- Doc: docs/hacks/powerblade/WIDESCREEN-HACK.md.
