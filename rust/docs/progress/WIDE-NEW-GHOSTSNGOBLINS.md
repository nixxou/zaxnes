# Ghosts'n Goblins (USA): a new widescreen pack (lot WIDE-PARITY, new game)

Branch `feat/wn-ghostsngoblins` (worktree `C:/zaxbuild/wt-wn-ghostsngoblins`, from dev). Pack
sources in `zaxnes_zxpksources/ghostsngoblinswide` (not committed there by this lot: the
coordinator commits them). One ROM first (owner rule): Ghosts'n Goblins (USA), UNROM, data CRC-32
`B4E4879E` (file `87ED54AA`), the build the owner's disassembly was made from; then Europe and
Makaimura (Japan) at the end.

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
    rows that do not match left to the nametables, a current nametable column kept). Checked in
    pictures: stages 1 (graveyard, water), 3 (towers, vertical scrolling), 7 (caves), 11, 12.
  - Pack (zone fantôme, widescreen MMC5): the sprite builder rewritten with 16-bit x for both of
    the game's pages (per-page high bytes `$5007` bit 5 / `$500C`), the object's 16-bit screen x
    kept at `$F181`'s end, the "on the screen" test `$F0A3` widened for the enemies (slots 1-16,
    20-21) and the weapons (17-19, with the option), the 8-bit distances to Arthur in 16 bits
    (5 places), screen x against the edges clamped (12), the stage list made ahead at the wide
    edge (asleep until the original's moment), the flyers' generator at the wide edge.
  - Sprite pages: the NMI sends `$0200` and `$0300` in turn and the builder rewrote a page while
    it could be sent: a first version had up to 21 sprites jumping between a margin and the
    centre for a frame, 7 frames a minute (probe: same OAM bytes, other 16-bit x). Now the page
    laid out is the one just sent, the other rewritten after the next NMI (a wait of less than a
    frame), the sprites past 64 in an overflow: 0 such frames in 3600 of each build; late frames
    of the first stage 13 (38 in the original).
- [x] 3. Options (Mega Man's bits): 0 `margin_enemies`, 1 `invincible`, 2 `no_slowdown`, 3
      `smooth_scroll`, 5 `margin_freeze`, 6 `margin_freeze_tint`, 7 `arthur_attacks_4_3`, 8
      `margin_edge_spawns`, 9 `margin_reserve`; defaults the common ones. Not applicable:
      `level_select` (the game has none; the probes poke the checkpoint `$AC`),
      `margin_freeze_slotless` (an asleep object is in its game slot).
- [x] 4. Catalogue entries, hack doc (`ghostsngoblinswide/tools/doc_body.md` + `make_doc.py`,
      `docs/hacks/ghostsngoblins/WIDESCREEN-HACK.md`), packs copied here, zax-nes tests.
- [x] 5. Other builds (Hackset-NES archive "Ghost'n Goblins"): Europe [!] (`9369A2F8`, PAL; pack
      and NTSC twin), Makaimura (Japan) [!!] (`BF3635CF`): their own packs, the USA places found
      by the bytes around them (`tools/build.py`). Every dump, translation and hack of the archive
      takes a pack by its signatures but the MMC3 conversions (mapper 4): see the hack doc.

## Notes

- The game runs its logic every third frame (`$CD` = 3, the task scheduler's wait `$C39C`, the
  idle loop): the camera moves 3 pixels a step when Arthur walks; smooth scrolling has a report
  every third frame.
- Objects off the screen are hidden, not ended, by most routines (`JSR $F0A3 / BCC / JSR $F346`):
  the game runs them off the screen; the pack shows them in the margins as they act there.
- Arthur is hit in three places: `$F5E3` (touched, bit 0 of `$04F0`) and the pushing bodies of
  bank 4 `$B795`, `$B905`; the timer running out (`$D3B8`) and pits still kill with "Invincible".
- Local probe: `ghostsngoblinswide/probes/zz_gng_probe.rs` (not committed here).
