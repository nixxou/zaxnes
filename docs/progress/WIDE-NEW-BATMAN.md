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
- [x] 2c. Areas: the decoder keeps to the run of screens the scroll flags ($C02A[$E8], per map
      screen: bit 1 no scroll left of it, bit 0 none right) leave open, and to the camera's
      screen in a boss's area ($E103[$88 / 2] bit 7): no other room's tiles in the margins (the
      boss rooms of areas 4, 12, 20, 28, 32 showed a neighbour screen drawn with another CHR).
      16 areas reached by `$88` = n - 2 and `$CF` = `$40` (next area) checked by pictures.
- [x] 2d. The objects' screen test across (bank 13 `$BC42`, `$22` non-zero removes an object after
      its move) answers "on the screen" within the wide view, so the enemies walking off the
      4:3 screen go on in the margins (asleep past the original window); Batman's weapons (slots
      10-12) keep the screen with `batman_attacks_4_3`. Dirk: gone at x 255 with the option, at
      381 without (margin 128). The gun's own test (bank 12 `$9F7A`) the same; its shot ends by
      its range (50 frames) before either.
- [x] Invincible aid: the five `DEC $B7` (Batman's life) made NOPs (banks 4, 7, 8); 900 frames of
      walking into stage 1's enemies: life 7 kept (0 without).
- [x] Parity with the margins off (margin 0, options 61 and 60): CPU RAM equal to the plain
      game's on 2000 frames of play but for the sprite builder's scratch bytes ($02, $05, $08,
      $26: its column loop goes on past the right edge).
