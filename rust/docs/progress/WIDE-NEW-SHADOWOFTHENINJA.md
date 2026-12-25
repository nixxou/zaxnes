# Lot WIDE-NEW — Shadow of the Ninja (USA) widescreen

New widescreen hack pack for Shadow of the Ninja (Natsume, MMC3), first ROM the USA build (data
CRC-32 `DDD90C39`). Zaxnes branch `feat/wn-shadowoftheninja`; pack sources
`zaxnes_zxpksources/shadowoftheninjawide` (committed there by the coordinator).

## Step 1 — disassembly (2026-12-25)

- [x] The owner's byte-identical disassembly copied into `shadowoftheninjawide/disasm` (no ROM,
      no `__pycache__`, `SOURCE.txt`). Checked twice: its `build.py` rebuilds the ROM
      byte-identical (and rewrites the same `bank_*.asm`), and `tools/check_disasm.py` assembles
      every `bank_*.asm` with ca65 (equates for the labels the listing leaves inside data runs,
      `a:` for its absolute operands below `$100`): all 16 PRG banks identical.

## Step 2 — widescreen (2026-12-25)

- [x] Margin decoder `wide_decode/shadow_of_the_ninja.rs`: the stage's map ($5C), screens ($34),
      blocks ($32) and pieces ($30) read in the stage's bank (the byte per stage of `$F470`, at
      `$C000`); rows matched to the nametable (20 of 32 centre tiles), columns kept within the
      camera's limits ($26-$29), the backdrop past them. Unit test on a built map.
- [x] Pack `shadow-of-the-ninja-usa-widescreen.zxpk` (`shadowoftheninjawide`, `tools/build.py
      --pack`): code in the zone fantôme ($2000), ext RAM at $3000, no data read at $2000-$2FFF.
      Hooks: frame dispatch `$E0D6`, sprite builder loops `$85EA`/`$85FC`, single and double
      sprites `$8399`/`$8427`, enemies' zone `$8FAB`, list spawner `$CFF1` (bank 6), objects' and
      effects' bounds `$B001`/`$B54F` (bank 4), attack tests `$90AF`/`$90E1`.
- [x] Checks (probes kept in `shadowoftheninjawide/probes`): margin 0 and margin 128 with the
      margins' enemies off, 0 RAM frames differ of 12050 against the plain game (held inputs;
      random inputs differ only in the pad bytes, the game's DPCM-glitch double read seeing the
      hook's cycles); spawns at the wide edge (446 px instead of 318); lag frames 1 plain, 0 with
      the pack (overclock 64 lines).
- Vertical margins: not done (the decoder draws the sides only).

## Step 3 — options (2026-12-25)

- [x] bit 0 `margin_enemies` on, bit 1 `invincible` off, bit 2 `no_slowdown` on, bit 3
      `smooth_scroll` off, bit 5 `margin_freeze` on, bit 6 `margin_freeze_tint` on, bit 7
      `ninja_attacks_4_3` on, bit 8 `margin_edge_spawns` on, bit 9 `margin_reserve` on: the
      common defaults (`packs_follow_the_common_defaults` green).
- [x] Checked: tint 6 sprites at most, none with the tint or the freeze off; no enemy past the
      game's window with the margins' enemies off; invincible keeps the life at 16 (off: 0);
      smooth scrolling reports 1040/1040 frames, all the drawn scroll.
- Not done: `level_select`, `margin_freeze_slotless` (an asleep enemy keeps its game slot).

## Step 4 — catalogue, doc (2026-12-25)

- [x] Catalogue entry, pack in `patches/`, hack doc `docs/hacks/shadowoftheninja/WIDESCREEN-HACK.md`
      (from `tools/doc_body.md`, `tools/make_doc.py`). `cargo test --release -p zax-nes`: green.

## Step 5 — other builds (2026-12-25)

Hackset archive `Blue Shadow.7z` (extracted to a temp folder, data only):

| ROM | Data CRC | Region | Status |
|---|---|---|---|
| Shadow of the Ninja [USA][!!] | `DDD90C39` | NTSC | the reference |
| Shadow of the Ninja [USA][Europe][Virtual Console][!!] | `29A12BEA` | NTSC | the USA pack by its signatures (one byte of bank 15 differs, `$E9DD`, outside the hooks); decoder `USA`; checked: tint, margins, enemies |
| Yami no Shigotonin Kage [Japan][!!] | `98977591` | NTSC | own pack `yami-no-shigotonin-kage-japan-widescreen.zxpk` (CRC `D632C4FE`), decoder `JAPAN` (stages' banks `$F691`); checked: parity 0/6050 at margin 0, tint, enemies, invincible, smooth |
| Blue Shadow [Europe][!] | `C92B814B` | PAL | own pack `blue-shadow-europe-widescreen.zxpk` (CRC `77237591`), decoder `EUROPE` (`$F47F`); checked the same |

- The Japanese build pauses on the probes' fifth Start (no text box to skip there): its probe
  script drops it.
- Translations and other hacks of the archive: not covered (a hack keeping the hooked code takes a
  pack by its signatures).
