# WIDE-POWERBLADE

Power Blade widescreen pack, branch feat/wag-powerblade (packs: wag-powerblade, powerbladewide).

- Done: Power Blade (USA) `5CF536F4` and (Europe) `D0DF525E`, every option: margin enemies
  (objects' margin 56), asleep, grey tint, slotless, reserve, blades limited to 4:3 (off: into
  the margins), no slowdown, smooth scrolling, invincible (touch, shot, suit, time; pits and
  deadly tiles still kill), level select (Select on the sector map, the gate too). Edge spawns
  waived: the game has no generators (doc section 3).
- Margin decoder `wide_decode/powerblade.rs` (sector screens, 90 % self-check, rows 0-23).
- Checked: parity every option off (6000 frames, 0 bytes, both builds), lag equal with
  margin_enemies on and no_slowdown off (16 lines), no entry lost in three sectors.
- Not done yet: Power Blazer (Japan, mapper 33), GoodNES translations and hacks.
- Not checked: the tint as rendered, deadly tiles with invincible, bosses with margins.
- Doc: docs/hacks/powerblade/WIDESCREEN-HACK.md.