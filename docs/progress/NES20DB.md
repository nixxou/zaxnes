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

- [x] Worktree and branch created (2026-12-10).
- [x] Lot 1 code: `LatchKind::Jy043`, `registry` 122 by header age, `cartdb::unsupported_machine`
      (BBK), `RENUMBERED` + `corrected_header_with` (NES 2.0 crossing), tests (13 cartdb unit tests,
      `nes20db_a_nes_2_0_122_is_the_jy043`). `mapper_tests` and `mappers_p_tests` green.
- [x] Lot 0 tool `rust/tools/nes20db.py`; `audit` reproduces the owner audit (10 133 common rows,
      183 missing numbers, 622 entries).
- [ ] Lot 0: scan, bench-prep, baseline bench on dev 9c3bdbfb, B1/B2 references.
- [ ] Lot 1: bench against the baseline, commit.
