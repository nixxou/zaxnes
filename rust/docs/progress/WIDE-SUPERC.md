# WIDE: Super C (USA)

Night lot of 2026-12-27, game 14 of the list (`widescreen-nuit/PROMPT.md`).

## State: not done (the disassembly only)

Done: cyneprepou4uk's disassembly (`supercwide/disasm/cyneprepou4uk`), rebuilt byte for byte
without running the folder's scripts (`prep_without_lua.py` does preparations.lua's work, then
our own ca65/ld65: SHA-1 `32F706C6...`, data CRC `305B4E62`); the probe wrapper (`sc.sh`).

## Why it stopped there

- The disassembly's RAM names for the level are generic (`area_config`, `scroll_type` `$71`/`$7D`,
  `scroll_X` `$FA`, `scroll_Y` `$F9`); the level's screen and block format was not read yet.
- In the probe run (Start twice, Right held), the player dies before the first scroll (`$FA` stays
  0); a run through level 1 needs a play input or the invincibility first.
- Next step: Contra's decoder (`wide_decode/contra.rs`) is the model; find Super C's equivalent of
  Contra's level header (its screens' and super-tiles' pointers) from the column drawer.