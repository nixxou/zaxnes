# Lot WIDE-NEW8: eight more widescreen games (owner, 2026-12-26 night, autonomous)

The owner's agent prepared byte-identical disassemblies (`G:/LB/FakeCatalog/nes/<game>-disasm`,
read only; copied with `SOURCE.txt` into `zaxnes_zxpksources/<game>wide/disasm`, the ROMs into
`C:/zaxbuild/tmp-widenew/roms8`). Each game: the pack (margins, objects), the aids smooth scrolling,
no slowdown, invincible and level select, checked against `zaxnes_zxpksources/REVIEW.md`. Done by
hand one after the other on `feat/wide-new` (no agents: credits, and C: holds one target).

| Game | ROM (data CRC) | Status |
|---|---|---|
| Kung Fu (Japan, USA) | NROM `D5C64257` | DONE: packs 03f575f, Zaxnes 9c5d7316; margins from the nametables' ring (decoder empties the status bar's), objects in the margins, enemies in at the wide edges; M = 0 RAM equal 2000 frames |
| City Connection | CNROM `AE8666B4` | next |
| Gradius | CNROM `350D835E` | |
| The Legend of Kage | CNROM `BBED6E6E` | |
| The Goonies | mapper 87 `E6DF6616` | |
| Legacy of the Wizard | MMC3 `F181C021` | |
| Castlevania II | MMC1 `C471E42D` | |
| Elevator Action | NROM `2AC87283` (vertical scroll only) | |

Probe: `rust/crates/zax-nes/tests/zz_new.rs` (local, never committed) with the accessor
`zz_nametable` (local `nes_core.rs` / `ppu/mod.rs` edits, never committed); scripts in
`C:/zaxbuild/tmp-widenew` (`nw.sh`, `sheet.py`, `ntdump.py`, `addcat.py` + `cat_<game>.json`,
`finish_game.sh`).
