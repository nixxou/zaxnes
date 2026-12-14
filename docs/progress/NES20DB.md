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
- [x] Lot 6: missing submappers (93 pairs left after lots 2 and 4); the LPC10/ADPCM five go to lot 8.
  - [x] Done after NintendulatorNRS, one test each in `tests/nes20db_tests.rs` (45 tests), listed
        in `data/cartdb_submappers.csv`: 268.2-11, 242.1-3, 227.1-3, 63.1, 200.1, 221.1, 235.1,
        61.1, 336.1-2, 49.1, 52.13-14, 196.1-3, 313.1-4, 333.1, 47.1, 339.1-4, 399.1, 411.1-2,
        432.1-4, 340.1, 341.1, 343.1, 352.1, 360.1, 380.2, 396.1-3, 429.1-2, 438.1, 541.1, 40.1,
        234.1, 116.3, 417.1, 436.1, 447.1-2, 487.1, 178.3, 560.1, 1.7, 1.8.
  - [x] Already right, listed: 4.5, 83.3, 354.1, 394.1, 452.1, 116.1 (NS8); no distinction in
        NintendulatorNRS: 24.3, 338.1, 602.3.
  - [x] Fix found on the way: the Front Fareast board now hears the PPU bus (commit 02b056aa).
  - [x] Re-merge (commit cc377f18): 19 282 rows; the collections' images of every new pair are
        frame-identical to the lot 4 build.
  - [x] Deep boards: 327.1 (f91e03ff), 4.6 (5773123a), 422.1-7 and 534.1 (ceaaa562, the
        NintendulatorNRS CT modes), 446.1-4 (fd498f8f, Pixel fusemap and the extra chips, NS9),
        1.6 (83ff7b4d, the Famicom Network System, NS11; kanji ROM from
        `systems/fns/bios/LH5323M1.bin`). Re-merges: +7, +16, +27 rows, none changed. No
        collection image carries these pairs: fixture tests only.
  - [x] With lot 8's LPC10/ADPCM: 241.1-2, 177.1, 178.2, 163.1 (NS4, done in 8h).
- [~] Lot 7: OneBus and the plug-and-play families. Every step is built; the items marked open
  below are the dumps that still misbehave.
  - [x] 7a (5ee05d2d): 256 submappers 10-15, the CPU's scrambled opcode fetches
        (NintendulatorNRS `CPU_OneBus::Unscramble`, `$411C`/`$4169`); `CpuBus::decode_opcode`,
        compiled out of the specialised paths (`BoardKind::SCRAMBLES_OPCODES`). Submappers 0-5
        were already wired as NintendulatorNRS's `mapper256.cpp`.
  - [ ] 7b: the VT02/VT03/VT09 PPU. The owner chose the full port with a colour frame
        (2026-12-10).
    - [x] The PPU (`ppu/vt.rs`, NintendulatorNRS `PPU_OneBus::RunNoSkip`): its own dot loop for
          `BoardKind::VT` (`OneBusKind`, a 256/436 board with a `OneBus`), 4 bpp background and
          sprites, 16-pixel sprites, BKEXTEN/SPEXTEN, the 256-byte palette, COLCOMP's 12-bit
          colour (GFX.cpp's VT03 decoder, `vt03_rgb`) kept in `Ppu2C02::vt_frame`; the index
          frame takes the nearest NES colour (NS12). The chip's pattern space is
          `Mapper::vt_chr` (`OneBus::vt_chr`, NintendulatorNRS `setCHR`). Fixture test
          `nes20db_256_vt_ppu_draws_2_4_bpp_and_12_bit_colour`. No collection image is a
          256/436 dump (none in the collections' CRCs either), so no owned game changes path.
    - [x] Checked on the owner's MAME VT dumps (local `.nes` built from nes20db, not in the repository):
          VT02 30/31, VT03 most, VT09 21/22 show their menus or games. Fixed on the way (b2286fbc): the
          `$4034` DMA to `$2007` (palettes), the dot-256 line counter, V16BEN on VT09/VT369 only,
          `IrqP::ppu_irq_horizon` (through `OneBusKind` the PPU lagged and split IRQs came late).
    - [x] The colour frame in the hosts: the app's 2D picture (17cd7bda, Android runs the same app,
          the web port too once merged), the libretro core (851a9cc2). The 3D view keeps the indices.
    - [ ] Open: Senario Vs. Maxx 17 (256.15) jams once a game is chosen (PRG lands in data); TimeTop
          36/7-in-1 grey; Technigame (VT02) black; the `$4101` write reloads the counter where
          NintendulatorNRS only sets the reload value.
  - [~] 7c: the VT32 (296, `Vt32` in `one_bus.rs`, the 8 bpp mode in `ppu/vt.rs`; 458ed6ac the RGB
        colour frame and chip selector): modes, outer banks, opcode XOR, ALU, 4 KiB RAM, 8 bpp.
        PCM sound and the Power Console's fade are open (FIDELITY-LEADS NS13).
  - [~] 7d: the VT369. Done: mappers 423, 424, 425 (2255cf54; one outer bank register each), the
        sound processor's high-level form, ALU, embedded ROM, 4 KiB RAM (61515b6b), the enhanced
        and HiRes renderers with RGB 5-5-5, the 512-byte OAM, `$4201`, the `$6000` ROM bank and
        encryption on 423-425 (816f95b0), mappers 426 and 427 with the GPIO ports and their
        devices (FIDELITY-LEADS NS14), the high-speed DMA (915c8ee0), the `$6000` work RAM
        (24efc453), the 3x CPU clock divider (951e0797), the `$1000` window never RAM. Every VT369 dump
        that runs in NintendulatorNRS now starts. The owner's MAME folder
        holds 61 VT369 dumps (`mame2nes.py`, not in the repository); the 256 ones mostly show their
        games through the VT03 PPU already. No collection image is a VT console
        (types 6-10): fixtures only. MAME's Lexibook sets are these chips (nes20db: VT369 x39,
        VT32 x10 with the Power Console, VT09 x2, VT03 x1), as raw dumps.
  - [x] 7e: the neighbouring VT mappers 270, 407, 408 and 419 (c945db7d, then this step), the
        3-bit ADPCM chip, ABL Pinball's controller with its Visualise view, the VT pads' ninth
        bit (FIDELITY-LEADS NS16).
- [ ] Lot 8: missing mappers and machines; the LPC10/ADPCM five of lot 6.
  - [x] 8a: the 63 NintendulatorNRS `Latch` multicarts (`NrsLatch`, ef2056f3..f2e90145).
  - [x] 8b: the 48 `MMC3` multicarts (`NrsMmc3`, ef4505f5, 6dedab0c, 78553d39, 550f8b19).
  - [x] 8c: the `VRC24` boards 273, 450, 520, 563, 565, 570, 571, 617 (`NrsVrc24`, dca5a9ea).
  - [x] 8d: the `MMC1` multicarts 461, 498, 499, 546, 621 (`NrsMmc1`, 325b7d6f).
  - [x] 8e: 16 boards with no helper (`NrsSimple`, 112b76eb), 3872 on the Rainbow (c0042671), 330 on
        the Namco 163 (b22a429d). 142 of the 168 numbers run; FIDELITY-LEADS NS17 lists what the
        fixtures cannot tell and what is left.
  - [x] 8f: the rest of the numbers (2026-12-11): FDS conversions 535, 548, 549 and 469 (BlazePro
        FDS); 445 (MMC3 + VRC4), 448, 483, 613 (MMC3 + MMC1); 486, 604, 595 (flash save), 3870;
        496 (VT369 with its "inverter-adder" coprocessor, controller 1 through the input word);
        594 (MMC3 + MSM6585 ADPCM behind a 1 KiB FIFO, `msm6585.rs`); 542 (VRC4, a CIRAM page over
        `$0C00`), 544 (VRC4, CHR pages RAM or ROM by pattern); 800 (FlameCyclone: 2 MiB of board
        RAM, DMA, multiplier, BCD, three IRQ modes, `flame800.rs`); 468 (BlazePro FPGA: twenty
        boards on this build's own chips under an outer AND/OR, `blaze468.rs`). Also fixed on the
        way: `IrqBoard`/`DecodeBoard` did not forward the CPU read overrides to the NRS boards.
        762 and 3927 are bad dumps (wrong PRG order) and stay unsupported.
  - [x] 8g: the machines 371 (Spanish PEC-586), 257 (Dongda PEC-586, small and large boards) and 365
        (Asder PC-95): their boards, the PEC-586 tape on the boards' own lines (`TapeWiring::
        Pec586Board`/`Pec586BoardLarge`, a bus relay at `$51xx`/`$55xx`/`$53xx`) and the keyboard
        the app plugs by mapper (PEC-586 for 257/371, Family BASIC through 365's `$4906`). 186
        (Study Box) already ran with its tape package; the BIOS-only dump stays refused.
  - [x] 8h: the voice chips: `lpc10.rs` (NintendulatorNRS `s_LPC10.cpp`, D6 and PE codecs) on 177.1,
        178.2, 241.1-2 (`NrsSimple` voice boards; submapper 0 keeps its board) and the SB-2000
        (602); 163.1 on the 3-bit ADPCM chip of lot 7. The APU now keeps a state's saved level, so a
        sounding expansion chip round-trips byte for byte (NS18 closed).
  - [x] 8i-a: 518's Subor learning cards (`subor518.rs`, 72ebee73): NintendulatorNRS's board for
        512 KiB and up (the 256 KiB *Dance 2000* keeps `Dance2000.h`'s), 128 KiB of second RAM,
        the LPC-10 chip, the SB-97's drive once a disk is in (no DIP switch here), the frame IRQ
        off at reset; the Systems window's SB-97 (70904a39, `systems/sb97`). The five cards of the
        collections boot in Dendy timing (their headers'; the NTSC bench still sees the V5.0 ones
        frozen: their NMI handler outlasts an NTSC frame).
  - [x] 8i-b: the BBK computers (`bbk171.rs`, b99f1eca, d1fbf9d3): NintendulatorNRS `mapper171.cpp`
        on a 171 without CHR-ROM (the KS-7058 keeps its CHR-ROM board), its RAM, `$FFxx` registers,
        CHR split by line and line-239 IRQ counted at the PPU's dot 256 (the board follows the
        PPU from its own CPU cycles, set again from the PPU once a frame, d566d7ee: a first
        per-cycle hand-off from the bus cost every game +0.3 to +0.4 % of core; now core +0.006
        to +0.008 %, total -0.004 to +0.014 % against dev 9c3bdbfb), the PPU-register copy into RAM, the LPC-10 BBK variant; the
        floppy controller's DMA (`Fdc::with_dma`, the SB-2000 and Yuxing unchanged, their states
        too), the PS/2 mouse wired bit by bit on port 2 (`input/ps2_mouse.rs`) and the Subor
        keyboard plugged with it; the Systems window's BBK. The collection's floppy model 1 BIOS
        (B3D11A3C) boots BBGDOS 2.0 from its disk to the `A:\>` prompt.
  - [x] 8i-c: mapper 767, LingTong (`mapper767.cpp`): its POWER-BIOS v3.0 (the collection's bare
        32 KiB `灵童ROM.BIN`, under a NES 2.0 header) counts its 512 KiB and stops at "disk error"
        as in NintendulatorNRS, which wires no drive either.
  - [ ] 8i, not built: the Bung Master Face Changer (761, preliminary in NintendulatorNRS itself;
        no dump in the collections nor in nes20db). The Dr. PC Jr. was wrongly reported as
        implemented nowhere: NintendulatorNRS has it as a plug-through device
        (`plugThruDevice_DoctorPCJr.cpp`); it moves to lot 10.
- [x] End of plan (2026-12-11): cartdb re-merge with the lots 7-8 pairs (a827d5a0: 21 543 rows,
      +2 192, 6 submappers; 191.1 left out, this build's 191 is not the 4-in-1); bench of the 626
      images verdict for verdict as before (598 ok/ok); B1 identical; pedantic clippy clean on the
      branch's lines; libretro builds. Perf (callgrind, level 2, clean builds against dev 9c3bdbfb):
      the computers' ports inlined in the CPU read path cost +1.3 to +1.7 % of core on every game;
      moved out of line behind one flag (ee203b01): core +0.005 to +0.008 %, total -0.005 to
      +0.010 %.
- [x] Lot 9: upkeep, at every database release (`tools/nes20db.py changes` added):
  1. `nes20db.py changes <old.xml> <new.xml> changes.csv`: what moved, per CRC and field.
  2. `nes20db.py audit <new.xml> <out>`: what a rebuild would change.
  3. `cartdb_merge.py <new.xml> --report <file>`: the table only widens; a new pair goes through
     `data/cartdb_submappers.csv` once implemented, a renumbering or a shrink through
     `data/cartdb_review.csv` once the bench proves it.
  4. `nes20db.py scan` over the collections, `bench-prep`, `run_bench.sh` for both sides,
     `bench-report --baseline` against the previous release's `runtime.csv`: no image goes from
     ok to anything else.
  5. B1 (`zax-harness golden-core G:/3DSen/test-originals`) identical, `cargo test -p zax-nes`,
     `-p zax-gamedb`, clippy on the files touched.

## Lot 10: what is left (owner list, 2026-12-11)

Everything found open while the lots ran, gathered on the owner's request. Same gates as above;
"NRS" is NintendulatorNRS (`cleanroom/nintendulatornrs/src`, readable), MAME is read only.

- [x] 10a, done (f52a8108 core, 7da1afa6 option): the owner turned it into an option,
      `emu.nes20_header`, global and per game (2026-12-11): **Smart** (default, the rule below),
      **ROM header first** (the header whole, not even the proven renumberings), **Database
      first** (every stale field whatever the header holds, then the table's entry as an iNES 1.0
      header takes it, board included). The save guards hold in every mode. `rom/stale.rs`,
      `rom/nes20db_stale.rs` (577 rows on 390 dumps, `nes20db.py stale-table`); the log line is
      the load note ("cartridge database: stale NES 2.0 header: submapper 0 -> 2"). Desktop
      window, console tree, the game's Emulation page, libretro. Collections: 148 NES 2.0 images,
      5 in the table (three expansion-device rows, which this build reads only for the Vs.
      System's wiring, and the two *Legends of Owlia*, 30.0 to 30.2, the same bus-conflict board
      here): nothing changes on screen. Stale headers (the old "lot 6b", agreed 2026-12-10). A NES 2.0
      header whose field holds exactly the value an older nes20db gave that CRC was generated from
      that database, not chosen: the field takes the 2026-09-26 value. Any other value is a choice
      (a hack's battery, a player's region) and stays.
  1. Source: the 2021-12-25 database (10 399 entries) is on disk
     (`ext-tools/puNES-0.111/nes20db.xml`), the same one the owner's changelog
     (`nes20db-changes-2026-09-26.txt`, 579 changes) compares against; `nes20db.py changes old new`
     gives the differences by CRC, no name matching. Generated into `data/nes20db_stale.csv`
     (CRC, field, old value, new value).
  2. Fields corrected: mapper, submapper, mirroring, region, console type, Vs. PPU, expansion
     device. RAM sizes and battery only when they grow (never a smaller RAM, never a battery
     removed: the saves). Changelog counts: 212 submappers, 100 regions, 90 batteries, 55 sizes,
     49 mappers, 46 devices, 23 mirrorings.
  3. A log line per correction ("stale NES 2.0 header, corrected: submapper 1 -> 2"); the game's
     info shows it.
  4. Bench: the collections' NES 2.0 images these CRCs touch, before and after; B1; saves of the
     touched games reload.
  5. Older releases (headers written from a database before 2021-12-25) are not covered; other
     emulators' bundled copies may hold them (puNES, FCEUX, Mesen): look locally first, download
     only with the owner's go.
- [x] 10b, Bit-79 (da434805 core, 50f73009 app), after NRS `plugThruDevice_Bit79.cpp`: the
      BIOS (`BIT79.BIN`, CRC 37568BAF, opened directly or from `systems/bit79/bios`, packaged as a
      NES 2.0 image the registry knows by its code), 8 KiB of RAM over `$0000-$1FFF`, the
      `$3000-$3FFF` ports in place of the PPU mirrors, the printer (busy on `$4017` D2, output
      appended to `systems/bit79/printer.txt`), `$3800`'s arrangement and hand-over; all of it on
      its own path (`Bit79Kind`, chosen per frame like the UM6578's), nothing on any other. The
      keyboard and tape of lot KEYBOARDS plugged with the machine. Checked with the owner's
      BIOS: the menu, "1" into BASIC, `PRINT 7` answers 7. Not built: a cartridge behind the
      machine (menu item 2 runs an empty slot); NRS loads the game under the device.
- [x] 10b-bis, done: 629 (d548bc07, Rinco 12-in-1, an MMC3 clone kind whose `$6000` writes latch
      the outer bits and whose RESET toggles a 32 KiB mode) and 636 (e8a81f79, Top Star: a latch,
      CHR-RAM and a 24C02 EEPROM at `$6000` saved as the battery RAM), both after NintendulatorNRS,
      both dumps boot. The EEPROM save itself is not yet seen written by the game.
- [x] 10c, Dr. PC Jr. (b40de2c2): Bung's Doctor PC Jr. after NintendulatorNRS
      `plugThruDevice_DoctorPCJr.cpp` and the collection's `DrPCJrMemMap.txt`, in
      `mappers/drpcjr.rs` (its BIOS under mapper 0, known by its code, as the Bit-79): the two
      BIOS dumps (v1.5a "Game Genie module" 98F2033B, v1.0a C8FBEF89), 512 KiB of CPU DRAM,
      512 KiB of PPU DRAM, 8 KiB of battery RAM, the floppy drive on our `fdc.rs`, the PS/2
      keyboard driven bit by bit on `$418E` (host set-1 codes sent as set 2), load mode and the
      new game mode with its two tile modes (`$418D`). The collection's DOS disk is a DiskDupe
      `.ddi` (9 KiB header, the empty tracks at the end left out): the core decodes it, its files
      match the unpacked copy, and both BIOS boot it to the MC-DOS desktop. Systems window
      entry `drpcjr` (bios, floppies), `.ddi` opened as a floppy, its writes going to a `.img`
      beside it. Not built, as in NintendulatorNRS: the old, MMC1 and MMC3 game modes, the speech
      chip. Found on the way: mapper 0's 8 KiB of PRG-RAM took `$6000-$7FFF` writes, so the board
      intercepts them.
- [ ] 10d, VT fixes:
  1. Done in step 7d: `$4101` sets the IRQ reload value only (NRS).
  2. Checked again 2026-12-12: Senario Vs. Maxx 17 (256.15) plays the game chosen (fixed on the
     way, lots 10j).
  3. TimeTop 36-in-1 and 7-in-1 grey; Technigame Super 4-in-1 Sports (VT02) black.
     The TimeTop dumps are Dendy (header region 3, nes20db the same): the bench tool ran them
     NTSC, hence the grey. In Dendy their intro starts as in NintendulatorNRS (the logo slides
     in) but its transition breaks the lower half and loops the intro, where NRS reaches the menu.
     The intro counts lines with the dot-256 counter (`$4101` `$97` then `$17`, 152 and 24 lines)
     and, between IRQs, with a cycle-timed loop that writes `$4103` (`$E06D`, left from the IRQ
     handler by a `JMP`, so the stack creeps); the counter and the Dendy timing (3 dots a cycle,
     312 lines, vblank 291) match NRS. Left for a cycle trace against NRS. The TimeTop 25-in-1
     (VT09) has the same intro. Technigame Super 4-in-1 Sports: fixed on the way (menu and game
     as in NRS).
  4. Checked again 2026-12-12, header regions honoured: the 23 VT09 dumps show their menus but
     the TimeTop 25-in-1 (item 3) and WWE Wrestlemania MSI rev1 [overdump], which NRS stops on.
  5. Checked again 2026-12-12: the 27 VT32 dumps (Lexibook Power Console, Orb Gaming,
     dreamGEAR) all reach their menus (fixed on the way, 524be4bf).
  7. Done in lot 10j. Red5 Mini Arcade Machine 240-in-1 (72842), mapper 426: the owner's own `.nes` (2026-12-11,
     `mapper426_roms.7z`, CRC F7835056) carries the 256-byte serial ROM as a misc ROM, which the
     MAME conversion (0E564E73) lacked; that one was black here and in NRS. With the serial ROM
     it boots and plays (a shooter's sprites right) but the background tiles are garbled from the
     menu on: a VT369 background fetch to find (the enhanced or 8 bpp path). The CT-885 of the
     same archive is the dump already checked.
  8. Done in lot 10j (524be4bf VT09 RAM, df7c6280 VT369 `$3000`). Broken here and on dev alike (bench 2026-12-12): six Jungletac VT09 games (Garden Maze,
     Dangerous Zone, Worm Catch, Number Quest, Quick Shot, Fruit) and Cube Tech's Ice Climb
     (256.13) stay black. Garden Maze waits at `$E096` for `$26` with the NMI off and its
     palette never written; it reads `$412C`, NRS's UIO port (`PortExp->ReadIOP(4)`).
  6. VT369 `$2049` vertical and small LCD modes: the Cyber Arcade Pocket's portrait screen. NRS
     has them (`OneBus_VT369.cpp` `PPU_VT369::IntWrite` at `$2049`, reading `$2041`/`$2047`:
     3F/54 small and rotated, FF/A8 small unrotated; `GFX.cpp` `smallLCDMode`/`verticalMode`, the
     160x128 window from the LCD registers, `Draw2xVertical`; the d-pad turned in
     `c_s_stdcont.cpp`). Empirical rules with exceptions: follow the mode per frame (menu against
     games), not one fixed rotation. MAME's `lxcap` is marked not working.
- [x] 10e-0, the Hackset metadata (owner request, 2026-12-11): its 32 538 ROMs crossed with
      nes20db 2026-09-26 by data CRC and by their own header's mapper, looking for real dumps of
      what lots 6 to 8 only tested on fixtures. Few: 196.2 (four bootleg hacks, already in the
      bench, ok), 418 (*Highway Star* LH42, already a proven renumbering), and three numbers that
      had no real image yet, now run here to their screens: 515 *Family Noraebang* (the song
      menu), 533 *Dong Dong Nao II* (its lesson and keyboard screen), 553 *Dong Dong Nao 1* (its
      title). No other number of the 179 the branch added has a dump in the Hackset: they are
      Chinese multicarts and machines that only nes20db's own sets hold.
- [ ] 10e-1, the owner's archives (2026-12-12): 2 486 real images (ProjectPnP2023-12-31's
      2 322 plug and play dumps, about 1 000 of them VT; 23 VT389 of mapper 496; the voice boards
      177.1, 178.2, 241.1-2; ten lot 8 multicarts; 629 and 636, newer than nes20db 2026-09-26),
      benched on dev and on the branch, then the owner's second batch (33 archives, 416 new
      images). Local only; how to resume: `G:/tmp/bigbench/REPRISE.md`. Result: **no regression**.
      The 392 VT images the verdict flagged were checked by picture: 387 draw (the golden-core
      tile hash stays empty under the VT PPU of 7b, a measurement artefact) and the 7 blank ones
      were blank on dev too (10d.8). Gains: 506 VT images went from frozen to drawing, 17 and 8
      refused or frozen dumps now run (515, 533, 553, 116.3, 313, 364, 365, 371, 531, 594...).
      New real dumps for numbers only fixtures had checked: 116.3, 178.2, 196.1-2, 234.1,
      313.1-2, 364, 365, 371, 396.1-2, 496 (23 VT389), 531, 533, 594, 257.2, 177.1, 241.1-2 and
      ten lot 8 multicarts. Open: 365 (Asder PC-95) black, 234.1 and 467 odd, 629/636 missing.
- [x] 10j, black, grey or garbled here and running in NRS (owner request 2026-12-12: compare
      with the other emulator; NRS captured by `G:/tmp/nrsshot/shot.ps1`, pictures in
      `G:/tmp/nrsshot/known`). Our bugs, each to fix:
  1. VT09 Jungletac (Garden Maze, Dangerous Zone, Worm Catch, Number Quest, Quick Shot, Fruit) and
     Ice Climb (VT369 256.13): black here, play in NRS (10d.8).
  2. 467 (72-in-1, 8VDd): black here, menu in NRS.
  3. 534 GameStar Smart Genius (two of four, 534.1 included): black here, menu in NRS.
  4. 234.1 Ultra League Soccer: scrambled here, title in NRS.
  5. 313.2 Batman Returns (JY-039): black by frame 1800 here, title in NRS.
  6. 365 Asder PC-95: black here, menu in NRS without any keyboard.
  7. 314 Dynavision 30-in-1 and 64 Games: black here, menus in NRS.
  8. CNEDC Family Computer System v3.1: "SORRY!! NO KEYBOARD" here, F BASIC in NRS (its keyboard
     plugged by default); v2.1 runs in both.
  9. 176.1 Cornucopia (Super Rich): grey here, title in NRS.
  10. 426 Red5 240-in-1 (with its serial ROM): background garbled here, clean in NRS (10d.7).
  11. The rest of the bench's blank screens (`G:/tmp/nok/blank.txt`), compared the same way.
      Results (2026-12-12): 1 done (524be4bf VT09 4 KiB RAM, df7c6280 VT369 nametables at
      CPU $3000); 2 done (467 menu, from the day's fixes); 3 harness only (the 534s need the
      Subor keyboard the database plugs); 4 done (235fa47f, the 234.1 window never closed);
      5 done; 6 done (422c18e9: the database plugs the Asder's Family BASIC keyboard; without it the game reads open bus as a click); 7 done
      (21d180b0, 314 after NRS); 8 harness only (CNEDC needs the Family keyboard the database
      plugs); 9 done (9bd94081, FK23C submapper 1); 10 done (Red5 clean); 11 done: 224
      (d1929845), 286 (9414173d), 258 (3e7946dd), 235 (8863cda9), 176 submappers (cdefc895,
      9bd94081, 25d45618), three PnP extracts on zero RAM (ef8c8549), OneBus $A001 (2c6b6dec),
      Smart's recorded exceptions (4ee5b772, owner's rule: a proven-wrong header listed by CRC).
      Black in NRS as well, not ours: 286 16604E70 and 44B9ACF2, 004 60EC83AC, 256 06886D00,
      7BB11DE7, DE0A7DB2; the two 011 need Zappers.
- [ ] 10k, numbering and board audit against NintendulatorNRS (owner request 2026-12-14, after
      the iNES 1.0 rule exposed boards numbered after Mesen2/FCEUX/nesdev): every supported
      number checked on nes20db's own dumps where local (353 numbers), the rest by reading NRS
      (257 without a local dump). Working notes: `C:/zaxbuild/audit/AUDIT.md` (local only).
      Fixed so far: 27 (839f1081), 83.2 (2ef9d200), 304 (6d399169), 217/205/219 (ff93c5b1),
      266 (1cc0e382), 319 (04d65720), MMC3 power-on banks (802fffee, NS19: about 385 plug and
      play titles and the 8VDd Chinese RPGs from garbled to right, no regression on 754
      images), 283 (3dda5805), 68.1 (740399ef), 213/249 (12c3868d), 301 (7c4eec69), 343.0
      (44b0ff3e), 221.0 (e728c99f), 487/333 submapper 0 (518c157b). Harness false failures
      (sizes not multiple of 16/8 KiB, byte 13 missing, Start pulses) cleared 34 dumps. Failing
      in NRS too: 286 x2, 518 40A4C574. Submapper splits reviewed: 196.0 moved to NRS (5267f3b7),
      40, 52, 235, 360, 399 equal, 63/340/438 kept (NS22). CaH4e3 bench on the current tree
      (497 dumps, 2026-12-14): 189 *Master Fighter II* (c49d1afb, NS23); UNIF FK23C submapper
      heuristic and 215 (c1c9e698, 700a927f, NS24); FK23C iNES 1.0 memory from the database
      (ea715d96, NS25); iNES PRG count 0 = 256 (c8a0fce8: *101 Games*, *260-in-1*); UNIF
      PEC-586 (c8ff477a); UNIF table and database lookup from NRS, 42.2 KS-018 (e026aa15, NS26:
      *Green Beret* x5, *CK-001*). Every dump marked in the local list: 478 draw, the rest are
      input-dependent (Start, VS coin), the StudyBox BIOS alone (refused by design), or fail in
      NRS too (176.1 FK-8008/Super Contra, 163 NJ010). The owner's five ggdjr archives (2023-09 to
      2025-03, 26 dumps, all in nes20db): every menu draws and its first and second games start
      (one menu takes A, not Start), boards 45, 52, 176, 178.15, 268, 380, 412, 434 (UNIF S-2009),
      534 among them; 439 (UNIF DS-07), 445 and 472, until now checked on synthetic images only,
      run their real dumps. No change needed.
      Submapper audit (owner request, 2026-12-14): every submapper NRS distinguishes (about 130
      mappers) and every non-zero pair in nes20db (241) against this build's code, plus 159 local
      dumps run under their submapper and under 0. Fixed: 206.1 fixed 32 KiB (dc871fdb); 191's
      `$90AA` register, 191.1 boots its 4-in-1 menu as in NRS, all four games start (36dafe21);
      48.1 one line more (f043d4f2); N163 level per submapper, 19.2 silent, 19.4/19.5 louder
      (eec1c897); 12.1 Magic Card 4M runs on the Front Fareast board instead of being refused
      (62832be8). 176.2 FS005 matches NRS on its local dumps. Left (NS27): 176.4/176.5 (no dump),
      86.1, 163.1 and 178.1 sound or sensor hardware.
      Follow-up (owner OK, 2026-12-14), on real dumps from the owner's Hackset set: 48.1 *The
      Jetsons* (Japan) puts its intro's sky/text split on line 142 as NRS does (submapper 0 would
      put it at 140). Mapper 222 moves to NRS's model (`mapper222.cpp`, puNES `mapper_222.c`): a
      VRC2 with whole-byte CHR registers and a 74'161 pair clocked every 128 CPU cycles, `$F000`
      stop, `$F001` load and acknowledge, `$F002` start (df63fcd5, 1c0bc560). Mesen2's A12 model
      (also FCEUX's and BizHawk's) stays behind the off-by-default `m222-a12-irq`. *Dragon Ninja*
      (222.1) and *Super Bros. 8* (222.2) play into their first stage under both models; the
      only difference seen is the phase of a dotted row one line below the status-bar split in
      *Dragon Ninja*, and *Super Bros. 8* is pixel-identical. Old states load: an A12 count is
      turned into the same number of CPU steps left.
      Hackset bench (owner, 2026-12-14): the 25 732 distinct iNES 1.0 images of the Hackset
      set whose data CRC is not in `cartdb.csv`, run 600 frames on dev 9c3bdbfb (before the
      lot) and dev bdc9c0c1: 25 502 identical in pixels and sound, 9 worse, all fixed. 191:
      seven Chinese translations (Downtown Special, Mighty Final Fight...) froze under the
      `$90AA` register; only 191.1 has it now, 191.0 and iNES keep the plain chip and run as
      before (e5f10ed1, bd6f688d). 6: a trainer whose `$7003` jumps out of it is not run at
      power-on, *Famicom Yakyuu Ban* boots again (d02c6980; NRS grey too). 2 -> 17:
      *Mizushima Shinji no Daikoushien* [p1], found in the database through its trainer CRC
      as 17.0, had a blank screen; 17.0 trainers are now entered at `$7000` as in NRS, which
      also makes *Doki! Doki! Yuuenchi* and *Chiyonofuji no Ooichou* match NRS (13ae7b1b).
      The other differences are gains: 180 MMC3 hacks (129 Super Mario Bros. PL) draw their
      title where the old power-on banks gave a jumble (NS19), 196 x4, 2 x1, the 10e Magic
      Card trainers; Fire Emblem's Chinese translation (14) is garbled before and after.
      Reference dumps (owner, 2026-12-14): one or two real dumps per mapper and submapper kept
      outside the repository (Hackset, the archive benches, NotEthanHobbes' Bootleg Collection,
      CaH4e3, VT dumps), 359 mappers. The 93 dumps new to us, run and checked against
      NintendulatorNRS: 85 boot as there, four fixed. 422.0/534.0 PRG A21 is `$6000` D5
      inverted, which only 4 MiB images see (*Power Games 111-in-1* and the GameStar Smart
      Genius computer boot their menus, 6fa7af80); 560 maps its work RAM at `$6000`, where the
      HongYuan 8-in-1 builds the menu it copies into the nametables (9ed6d93d); 51.1 follows
      `mapper051.cpp` `sync1`, the 11-in-1 Ball Series games ran garbled (6442044a); 440 Sonic
      REC-9388 is new (cd75960b), its DongDa 5-in-1 menu boots. Left: 174 171-in-1 grey (grey in
      NRS too), 442 Golden Key 11-in-1 grey and 518 Subor v5.0 grey (both stop NRS).
      The second sweep (owner's downloads, the NES/Famicom archives, MAME's NES software
      lists converted outside their folder): 130 more dumps, 397 mappers covered, two fixed.
      342 (COOLGIRL) lets a `$8000-$FFFF` write reach the mapper while the flash is writable,
      as FCEUX's `COOLGIRL_WRITE` (by the board's author) does: four NotEthanHobbes multicarts
      (3-in-1 Fruit Machine, 4-in-1, 6-in-1, a Shanghai 9-in-1) went grey, now their menus
      and games run as in NRS (5e284c1f). 561/562 take a 512-byte iNES trainer as the
      Game Doctor's launch program, as NRS loads it: Falcom's 561.1 conversion now boots as
      in NRS (5b8104e7).
      The No-Intro sweep (headered NES set, 7100 NES 2.0 images, read in place): 74 more
      dumps, 49 new pairs, 34 more mappers. One divergence from NRS: 197.1-197.3 ran on the
      197.0 layout. They now take NRS's `mapper197.cpp` windows and 197.3 its `$6000` outer
      register: Super Fighter III (197.1) fights instead of garbage, the Mortal Kombat
      medallion (197.2) is whole, the Super 2-in-1 menu (197.3) waits as in NRS.
      The full rescan puts each dump on nes20db's pair first (by CRC), never counts nes20db's bad
      dumps and rejects junk headers that only look like NES 2.0. Its 31 additions and the 25
      reclassified dumps (under both headers) run as in NRS or better, but one: the Waixing
      Shanghai Tycoon (nes20db 242.0) stayed grey on Mesen2's 242 layout. 242.0 now takes
      NRS's 43-272 board like 242.1-3; the 7 other local 242.0 dumps are unchanged, and the old
      layout is parked behind `m242-mesen`.
      The owner's recent downloads (1 594 images new to us, ggdjrs cart dumps and multicarts)
      ran on the bench, dev 9c3bdbfb vs this branch: the 232 VT images that went to "no tiles"
      are the known VT PPU artefact of the bench, and two BS multicarts (Super Mario 4-in-1,
      Super Game Nekketsu 4-in-1, nes20db 176.1) were real regressions of 10j: submapper 1
      boots in outer bank `$7F`, which leaked into the extended MMC3 registers. They are now
      masked as in NRS's `getPRGBank`; both boot again, every other 176 dump unchanged.
      Teletubbies Y2K 420-in-1 (237) joined the reference set.
- [x] 10e, checks owed (2026-12-12): *Mega Man Remastered* (iNES 4, the database's 4.6) plays
      into its stages and pause screen, the same frames under Smart and Database first. The 28
      bench images not ok under both headers, each against NintendulatorNRS: expected for the
      VS. System ones (coin), RacerMate (bike), the UM6578 extracts (their own PPU, the verdict's
      artefact), the 518 learning cards (keyboard and drive), the bad dump of Soap Panic and the
      BBK BIOS (its disk); the same picture as NRS, or better, for 6 (Parodius orig), 17 and the
      561 conversions NRS leaves grey. Four were ours:
      - 6ca4372c *Dancing Blocks* (143) keeps zero RAM under the default pattern (its NMI flushes a
        `$0700` queue while `$04` is not 0).
      - 9818902a mapper 185's disabled CHR reads the open bus (the address's low byte), D0 high on
        Mighty Bomb Jack rev0 alone: *Family Computer Othello* (185.6) boots; the other 185 images
        identical.
      - 85e1c730 Front Fareast Magic Card trainers run at power-on (`JSR $7003`, `JMP ($FFFC)`):
        *Kyonshies 2* (its Game Doctor conversion as iNES 6) and *Elrond* (6.1) boot; Parodius 6.1
        now runs where it was grey, its background garbled where NRS's is black (left).
      - Left: *Ganbare Goemon Gaiden* (25.3, Wii Virtual Console dump) jams in its first frames in
        both headers; it runs code that overlaps instructions and writes mapper registers through
        read-modify-writes and unofficial opcodes (`DCP $9DF4,X` reaching `$9E1C`, `ISC $CC22`,
        `INC $A020,X`) before `JSR $84A0` lands in data. `$9001`/`$9003` as NintendulatorNRS
        decodes them (no swap) did not change it. A cycle trace against NRS is the next step.
- [ ] 10f, sound and missing parts:
  1. Done (bf4f2406, `mappers/vt32_pcm.rs`): the two channels, PCM and ADPCM, on the mapper 296
     path alone; the Lexibook Power Consoles were silent and now play their menu music (ADPCM),
     the Orb Gaming and Micro Arcade dumps start PCM samples. Not followed: `$4014` reads, the
     `$4010` write NRS drops while a channel plays, the optional low-pass filter. A savestate of a
     VT32 game made before this commit does not load. Notes kept: VT32 PCM/ADPCM channels: NRS has them (`OneBus_VT32.cpp` `APU_VT32`, corrected 2026-12-11:
     this plan first said it had none): two channels read straight from the ROM, 8-bit unsigned
     PCM to 12 bits, a modified IMA ADPCM clamped to -2048..2047 high nibble first; address
     `$4012`/`$4035`/`$4036`, period `$4032`, start and mode `$4033`, stops `$4037-$4039`, status
     at `$4014`; mixed in `Run` with an optional filter. Its comments leave the end markers and
     some stops as guesses. MAME does not wire them (its VT APU is the NES one, "TODO").
  2. Done: VT32 CHR-RAM mode (`$411D` D2) and the MMC1 mode's write filter (00726180), sprite 0
     hit in 8 bpp (78020120); the 27 VT32 dumps draw the same frames, none of them seen using
     either in their first 600 frames.
  3. VT369: sound timer IRQ, the A12 counter on enhanced fetches, 426.3's LCD controller, the
     16-bit DAC and its low-pass filter (today the `OneBus` 7-bit DAC).
     Evaluated 2026-12-12, not built: the timer IRQ belongs to the sound CPU, which this build
     runs at high level (no second 6502, nothing to interrupt). The line counter's two VT369
     rules in NRS `h_OneBus.cpp` `ppuCycle` (`$411C` D7: no clock on the pre-render line and line
     0; D5: line 0 skipped and the IRQ 24 CPU cycles late; the line clock at dot 240, not 256)
     and the rest wait for a dump that shows the difference: none of the ~500 VT369 images seen
     so far does, and the change would touch all of them.
  4. 531 (Little-Kim PC-95) keyboard and voice. NRS's chip is a stub (status 0, the bit
     reception commented out); `mapper531.cpp` line 62 notes an unfinished study of `$4C04-$4C07`
     as two lines, SDA and SCL. Reverse engineering: the protocol (what a bit, a command, an end
     are), the decoder variant (coefficient tables, bit order, rate; `lpc10.rs` is a lead, not a
     proof) and the status timing the software waits on. The other voice boards (241, 177, 178.2,
     NRS `s_LPC10.cpp`; 163.1's 3-bit ADPCM) are done since 8h.
  5. Dendy pads: NRS returns 0 after the 8 buttons there too (not followed, lead noted).
  6. 496: a host mouse to the board, the pad read live on `$4016`. Evaluated 2026-12-12: the
     coprocessor and its pad read are there (`vt369_gpio.rs`); the mouse bytes (X, ~Y, button,
     `mapper496.cpp` command 0) read 0. Left until one of the 23 VT389 dumps is seen using it.
  7. NS17's approximations (495 and 468 latches on the address, 800's scanline detection, the
     LPC-10/ADPCM/MSM6585 levels): only with a real dump to check against.
- [ ] 10g, plug-through devices NRS has and this build lacks (to evaluate, then build what has
      dumps and a use): Game Doctor, Mini Doctor, Super Game Doctor, Turbo Game Doctor, Game Master
      (with its Game Doctor, mappers and Master Link parts), Magic Card, Super Magic Card (with its
      transfer), Pro Action Replay, Souseki Fammy; the Game Genie and the Study Box are already
      in this build (check against NRS's versions).
      Evaluated 2026-12-12: each of them runs its own BIOS (NRS `BIOS/dir.txt` names them with
      their CRCs: BGD1M 2892E1B2, BGM-19 5CA68E59, BGM-20 BA65A031, BSGD2M 0D4F9391, BSGD4M
      40BB9252, FFESMC 256C17B8, TCMC2T 97F9085C, PAR12B F0C7A2FD, VGC1M/VGC2M, VHGS, VTGD4/6,
      BML, BMB, GG 1A3A22A1, TONGTIAN 04585E2E). None is on this machine (a CRC scan of the
      collections, archives included, found none), so nothing can be built and checked here;
      they wait for the owner's dumps (a download needs the owner's go). Souseki Fammy needs only
      `DISKSYS.ROM`, but no Souseki Fammy disk image is in the collections either. This build's
      Game Genie is the code-applying one of the cheats lot, not NRS's BIOS-running device.
- [ ] 10i, cartridge switches (owner question, 2026-12-12): DIP switches, solder pads and front
      switches (game count or menu of a multicart, language, region, a 2-in-1's game select).
      Today only the Vs. System's DIP switches are settings (`emu.vs_dip_*`); every other board
      reads a fixed value (NRS ports: `ROM->dipValue` all off, 463's `0x010`; older boards their
      own constants, e.g. a `SOLDER_PAD` of 0). NRS reads `dipValue` in 134 places over about 95
      boards and names the settings per CRC in `dip.cfg` (721 games: mask, default, named
      choices; GPL-2 or later, so usable here with attribution). Plan: one `Cartridge` switch
      word set before power-on and read by every board that has switches (default = the
      board's or `dip.cfg`'s), `dip.cfg` turned into a per-CRC table, a "Cartridge switches"
      section in the game's options (stored per game, named choices, English and French),
      libretro core options, savestates carrying the word.
      Owner's refinement (2026-12-12): the switches are an **accessory** like the others of the
      Controls window, drawn in **Visualise** like the pads and accessories (the cartridge with
      its DIP block, solder pads or front toggle, each switch in its current position). That same
      Visualise drawing is what a hotkey brings up over the game, and its switches are flipped
      by clicking them (or with the hotkeys / a pad for whoever plays without a mouse).
      The word is then read live by the board, so a change acts when the real cartridge would
      see it (most read their pads at reset, some on every access): no forced reset, the
      board's own behaviour decides, as on hardware. The panel shows the names `dip.cfg` gives
      (or the board's own meaning, "game count", "language"), and the game's choice is stored per
      game; libretro keeps core options (no overlay there).
      Every source that gives the switches a meaning is used (owner, 2026-12-12), so that no
      switch is a bare "bit 3": NRS `dip.cfg` (per CRC: named settings and choices), the boards'
      own sources (what each pad selects per mapper in NRS, Mesen 2, puNES, FCEUX: game count,
      menu, language, region), nes20db's titles and the multicarts' own menus seen in the bench
      (an "N-in-1" title against its pad values), and the Vs. System tables already in the app.
      The player picks from ready-made lists: per setting its named choices, and per game named
      presets (the cartridge as sold, "every game", each variant a pad value gives, "Free Play"),
      with the raw switches still reachable. A switch nothing explains is shown as unknown, its
      bit and its observed effect noted in FIDELITY-LEADS. No MAME material.
      Done (2026-12-13, 21e4e040 to e9aa4101): `crates/zax-nes/data/dip.cfg` unchanged, parsed by
      `cartridge_switches.rs`; the word in `CartridgeMemory`, its default at load, kept by both
      states; boards converted to read it (NRS latch and MMC3 families, 45, 57, 59, 105, 150,
      176, 178.3, 196, 200, 204, 212, 221, 227, 236, 237, 242.1-3, 257, 260, 262, 270, 285, 286,
      288, 289, 296, 314, 319, 332, 334, 338, 339, 344, 351, 357, 360, 361, 370, 380, 390, 401,
      411, 412, 414, 428, 432, 463, 518, 555, Cony/Yoko, J.Y.; a listed VS. System's DIP
      switches), an unlisted game reading exactly as before. Checked on real dumps where the
      collections have a listed one (menus change with the word: 57, 176, 236, 260, 314, 332,
      351, 414, 428, 463, 150's credit, Duck Hunt's VS defaults), synthetic tests
      (`tests/cartridge_switch_tests.rs`) for the others. `emu.cartridge_switches` per game,
      a section of the Emulation options page, libretro core options per named setting.
      Then (f2b11bf7): the cartridge's picture (a DIP block a setting, switches flipped by a
      click, the choice named beside, As sold, Reset now) in the Controls window's accessories
      (Cartridge tab), at the end of the Visualiser's console side and in a window Ctrl+D opens
      over the game; a listed VS. System's DIP switches follow the word (367291ba). Perf
      (callgrind, five games, against dev 9c3bdbfb, 3a7a89b8): core +0.007 to +0.010 %, total
      +0.027 to +0.037 % (the table is parsed only for a game it names). Full workspace tests
      green (4 818). Console mode (handheld, Android): one row per switch setting on the game
      options' Emulation page, applied live (f5929537). NS11 boards wired (12, 114/115/182,
      134, 205, 287, 438, 447, 519, Super Joy III); new board 637 (KL003, 0543d1ce); the cartridge RAM path
      (7af01243) gives mapper 1's Test Station its switches and mapper 124 its board (4446ca40),
      which runs the real dump since a5e98fe9 (title, attract mode, coin, menu, games); 134
      rewritten after NRS (1ee23fb0). Mapper 520 checked on its real dump (ae657fed). iNES 1.0
      headers take the database's mapper as in Mesen (owner, 2026-12-13); nes20db's board over
      Mesen's table in `cartdb.csv` (50 rows); UNROM 512 latch at $8000 without the battery bit
      and submapper 3's mirroring bit fixed (iam8bit *Mega Man 2*); bench of 75 + 10 dumps, none
      worse (one exception kept, NS3).
      Real dumps found since (owner's downloads): 493 Maxivision 30-in-1 and 458 K-3102 7-in-1,
      menus and two games each run as they are.
      Mapper 304 rewritten as the 09-034A of nes20db and NintendulatorNRS (it was Mesen's
      `Smb2j.h`, which nes20db numbers 311): the Zanac A.I. LF11 dump (E90F580B, owner's
      download) ran grey and now plays. Audit of every number against NintendulatorNRS and
      Mesen's `MapperFactory`: 304 was the only board number the two give different boards.
- [ ] 10h, owner decisions: VT1682 (another console, MAME only, a lot of its own); modems (none
      built, none in the plan).
- Impossible as things stand: Bung MFC (761, no dump), 762 and 3927 (bad dumps), Go Retro!
  Portable's 408 (serial ROM not dumped, grey in NRS), three VT369 dumps broken in NRS too.
