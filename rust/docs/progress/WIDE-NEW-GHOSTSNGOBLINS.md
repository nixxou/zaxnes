# Ghosts'n Goblins (USA): a new widescreen pack (lot WIDE-PARITY, new game)

Branch `feat/wn-ghostsngoblins` (worktree `C:/zaxbuild/wt-wn-ghostsngoblins`, from dev). Pack
sources in `zaxnes_zxpksources/ghostsngoblinswide` (not committed there by this lot: the
coordinator commits them). One ROM first (owner rule): Ghosts'n Goblins (USA), UNROM, data CRC-32
`B4E4879E` (file `87ED54AA`), the build the owner's disassembly was made from.

## Steps

- [x] 1. Disassembly copied to `ghostsngoblinswide/disasm` (from the owner's
      `G:/LB/FakeCatalog/nes/ghostsngoblins-disasm`, without the ROM; `SOURCE.txt`). Rebuilt
      byte-identical twice: its own `build.py` (disassembles the ROM again, same listings), and
      the new `rebuild_ca65.py` (the listings assembled with ca65/ld65: references to addresses
      without a label written as addresses, absolute operands below `$0100` forced absolute).
      Warnings for readers: HANDOFF.md's "level script" in bank 3 is the sound driver; the
      enemies come from the generators of bank 2 (`$8400`, called by `$D57C`) and the stage's list
      (`$D596`); many routines of the fixed bank and bank 4 are left as `.byte` blocks (read
      them with a linear disassembler).
- [x] 2. Widescreen.
  - Margin decoder `wide_decode/ghostsngoblins.rs` (the plain widescreen, and the pack's
    background): the stage's map in PRG bank `$C8` (grid of screens `$95` wide `$EB30 + 2 $CF`,
    screens of 15 x 16 metatiles at the word `$800E`, metatile tiles at `$8010`, sub-palettes at
    `$8012`), the camera `$65:$64` / `$68:$67`, checked against the nametables (Mega Man's rule:
    rows that do not match left to the nametables, a current nametable column kept).
  - Pack `ghostsngoblins-usa-widescreen.zxpk` (zone fantôme, widescreen MMC5): the sprite
    builder rewritten with 16-bit x (both of the game's pages, per-page high bytes `$5007` bit 5 /
    `$500C`), the object's 16-bit screen x kept at `$F181`'s end, the "on the screen" test
    `$F0A3` widened for the enemies (slots 1-16, 20-21) and the weapons (17-19, with the option),
    the 8-bit distances to Arthur in 16 bits (5 places), screen x against the edges clamped (12).
- [x] 3. Options (Mega Man's bits): 0 `margin_enemies`, 1 `invincible`, 2 `no_slowdown`, 3
      `smooth_scroll`, 5 `margin_freeze`, 6 `margin_freeze_tint`, 7 `arthur_attacks_4_3`, 8
      `margin_edge_spawns`, 9 `margin_reserve`; defaults the common ones.
- [ ] 4. Catalogue entry (done), hack doc, sync, tests.
- [ ] 5. Other builds (Europe, Makaimura, revisions) at the end.

## Notes

- The game runs its logic every third frame (`$CD` = 3, the task scheduler's wait `$C39C`, the
  idle loop): the camera moves 3 pixels a step when Arthur walks.
- Objects off the screen are hidden, not ended, by most routines (`JSR $F0A3 / BCC / JSR $F346`):
  the game runs them off the screen; the pack shows them in the margins as they act there.
- Arthur is hit in three places: `$F5E3` (touched, bit 0 of `$04F0`) and the pushing bodies of
  bank 4 `$B795`, `$B905`; the timer running out (`$D3B8`) and pits still kill with "Invincible".
