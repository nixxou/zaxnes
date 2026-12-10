# NES20DB — the NES 2.0 header database 2026-09-26, with no step back

Owner request (2026-12-10): bring the databases to nes20db 2026-09-26 and implement what it needs,
autonomously to the end, with one rule: **once finished, no game, save or setting is worse than
before, on any core.** Branch `feat/nes20db`, worktree `C:/zaxbuild/wt-nes20db` (G: was full),
target `C:/zaxbuild/tgt-nes20db`, base dev `9c3bdbfb`.

The database itself is not in the repository (10 MB); the tools take its path. The audit that led
to this plan, with the owner, is summarised in `docs/review/MAPPER-NUMBERING.md` and below.

## Gates (every lot)

| Gate | What | How |
|---|---|---|
| B1 | golden-core Zaxnes, the 98 originals | identical, or each difference explained and better |
| B2 | golden-core FCEUX, the 98 originals | identical (`cartdb` never reaches it) |
| B4 | the NES20DB bench: the collections' images under their own header and a database NES 2.0 header | `tools/nes20db.py bench-report --baseline`: no image goes from ok to anything else |
| B5 | `cargo test -p zax-nes`, `-p zax-gamedb`, clippy `-D warnings` | green |
| saves | battery RAM and savestates of the games a lot touches | reload after the lot |

## Lots

0. Benches and references — `tools/nes20db.py` (audit, scan, bench-prep, bench-report).
1. Numbering — CRC before number, NES 2.0 included; 122 JY043 for a NES 2.0 header; BBK BIOS
   refused by name; deprecated numbers read only.
2. One Front Fareast board for 6, 8, 17 (the eight 1M modes, 2M/4M, submapper = start mode).
3. Tolerant persistence: battery never removed by the database, battery RAM and savestates of a
   resized RAM migrated, a savestate's region restored.
4. Database merge: Mesen's table stays the base (chips), new CRCs added, fields by rule,
   renumbering table generated from the bench.
5. Expansion devices: nothing removed, port-2 devices only suggested on multicarts.
6. Missing submappers (101 pairs on 57 numbers).
7. OneBus 256 submappers and the plug-and-play families (VT369 296, VT32/VT42xx, Lexibook).
8. Missing mappers (183 numbers) and machines (BBK, SB97 floppy, Bung MFC, Bit-79, LPC10).
9. Upkeep: rerun the audit at every database release.

## État courant

- [x] Lot 0: `rust/tools/nes20db.py` (audit, scan, bench-prep, bench-report). Bench: 626 images of
      the collections (5 per number, plus every image whose header disagrees with the database),
      twice (own header, database NES 2.0 header), `golden-core 900`, 4 processes
      (`run_bench.sh` outside the repository). Baseline on dev 9c3bdbfb: 560 ok/ok.
- [x] Lot 1 (commit 6a48dc10): JY043 for a NES 2.0 122, BBK BIOS refused by name,
      `RENUMBERED` crossing (NES 2.0 included).
- [x] Lot 2 (commit ef20b14a): `FrontFareast`, mappers 6/8/17 after NintendulatorNRS. Bench
      against the baseline: **no regression, 25 gains** (Front Fareast images under their
      database NES 2.0 header); under the dumps' own headers 624 of 626 identical to the frame,
      the two others being the refused BBK BIOS and *Dynamite Batman* (title reached earlier).
- [x] Lot 3: already given by the code: a savestate carries and restores its region, PRG-RAM and
      CHR-RAM are read as a prefix (REQ-CORE-091), a battery file is copied on the common length.
      The one gap, a battery the database removes, is closed by the merge (battery only added).
- [x] Lot 4 (commit c54a1ef6): `tools/cartdb_merge.py` + `data/cartdb_review.csv` (15
      renumberings proven by the baseline bench, also in `cartdb::RENUMBERED`) +
      `data/cartdb_submappers.csv` (pairs the table may take though no dump used them yet);
      merged table 19 015 rows (8 663 added, 135 changed). Bench against lot 1-2: no regression,
      13 gains (the renumbered dumps); B1 identical on the 98 originals.
- [x] Lot 5 (commit 335d6d4a): `gamedb_expansion.csv` regenerated without removals (1 008
      images), multicart port-2 devices only suggested (`gamedb_expansion_suggested.csv`,
      `PortNote::Suggested`, English and French). zax-ports, zax-gamedb, game_ports tests green;
      libretro checks.
- [ ] Lot 6: missing submappers.
  - [x] 268.2-268.11 (commit 0108ff1d) after NRS `mapper268.cpp`, tests `nes20db_tests.rs`.
  - [x] 4.5 already supported (NRS: board name only).
  - [ ] 4.6 (FCEUX IRQ at dot 256) deferred: needs a hook in the PPU hot loop, perf to measure.
  - [ ] 242, 227, 396, 234, 196, 178, 432, 446, 52.14, 200.1, 339, 422, 313, 429, the small ones.
