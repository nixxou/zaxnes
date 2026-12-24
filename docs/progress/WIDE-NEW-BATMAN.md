# Lot WIDE-NEW — Batman - The Video Game (USA), a new widescreen pack

Branch `feat/wn-batman` (worktree `C:/zaxbuild/wt-wn-batman`, from dev); pack sources in
`zaxnes_zxpksources/batmanwide` (disassembly in `disasm`, the owner's byte-identical one; probes in
`probes`). One ROM first: Batman - The Video Game (USA), data CRC `13C6617E`.

## Steps

- [x] 1. Disassembly copied into `batmanwide/disasm` (no ROM, `SOURCE.txt`); `build.py` run on the
      ROM in a copy: `REBUILD: OK (byte-identical)`, and the listings it writes equal the copied
      ones.
- [x] 2a. Margin decoder `wide_decode/batman.rs`: the map ($B0/$B1, 8 screens across), screens of
      15 x 8 blocks of 32 x 16 ($C422[$E8] + 120 s, bank $B2), blocks of 8 tiles ($C404[$E8]),
      attributes per screen ($C208[$E8] + 64 s, bank $B3). Checked against the nametables on three
      frames of stage 1: 990 of 990 tiles and sub-palettes.
- [x] 2b. Pack skeleton (`src/wide.s`, `tools/build.py`): sprites of the objects in the margins
      (the sprite builder $CA20's column test and high bytes), the enemy list's window widened by
      M / 32 columns (two passes: the original window without removals, the wide one with them),
      enemies asleep outside the original window, smooth scrolling aid.
