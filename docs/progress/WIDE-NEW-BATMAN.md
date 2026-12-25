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
- [x] Level select aid (bit 4): Start in the pause (Select) ends it with `$CF` = `$40`, the main
      loop's end then loads the next area (probe: areas 0 -> 2 -> 4).
- [x] Smooth scrolling (bit 3, component, `$DD86`): the camera reported equals the scroll the PPU
      draws on 399 of 400 frames of stage 1 (the first, before any report).
- [x] The sprite builder's end without margins exactly the game's: the game reads its scratch
      `$02` later (bank 7 `$998E`, the weapons' flags `$04F1-$04F3`), which the first version's
      longer column loop changed. Parity at margin 0 (options 60): CPU RAM equal to the plain
      game's for 1923 frames of play, then the timing of a frame near its limit differs (the
      hooks' cycles), as with every pack.
- [x] 5. Other builds (Hackset, `[!]`/`[!!]` first): Europe (`D0F70E36`, PAL: the USA's code at
      the same places but bank 15 and a few tables) gets its own pack
      `batman-europe-widescreen.zxpk` (region PAL); its dumps with an NTSC header take the USA
      pack by signatures. Batman (Japan) (`4D7859A9`, Sunsoft FME-7, mapper 69): the same code but
      its main loop 4 bytes later and the area flags at `$E0F3`: pack
      `batman-japan-widescreen.zxpk` (`-D JAPAN`) and the decoder's JAPAN variant. Translations
      (French, German, Chinese tested) take the USA pack by signatures. Beta 2 (`CB8F9AB7`): its
      main loop moved, the widescreen group refused, the margins' background only. Beta 1
      (`816AD178`): another build entirely, nothing. Checked by `probe_variants` (boot, stage 1,
      a walk right at margin 128): every pack applied draws the margins (14378 pixels) and up to
      18 sprites in them.
- [x] 4. Catalogue entries (USA, Europe PAL, Japan), packs in `zaxnes_zxpksources/packs/`
      (`batman-usa-widescreen.zxpk` CRC `1AE13E37`, `batman-europe-widescreen.zxpk` `10F9A4FB`,
      `batman-japan-widescreen.zxpk` `B24DEA16`) copied to `patches/`; hack doc from
      `batmanwide/tools/doc_body.md` (`tools/make_doc.py`) copied to `rust/docs/hacks/batman/`;
      a row in WIDESCREEN-EXTENSION.md's decoder table.

Open: the owner's run in the app; vertical margins (the enemy list's window down is the game's);
the Batarang's and the enemies' own 8-bit distances; `margin_edge_spawns` not found to apply.
