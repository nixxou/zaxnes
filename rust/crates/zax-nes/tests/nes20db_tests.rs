//! Lot NES20DB step 6: the submappers the NES 2.0 header database uses that this build did not
//! read, one test per board variant, each after NintendulatorNRS's own code for the number.

#![allow(clippy::unwrap_used)]

mod common;

#[allow(unused_imports)]
use common::mapper_fixture::{MapperMachine, MapperRom};
#[allow(unused_imports)]
use zax_nes::cpu::CpuBus;

/// `mapper268.cpp`, submapper 4 (LD622D): PRG A20-A21 come from `$xxx0` D4-D5 (`<< 3`), where
/// the COOLBOY layout puts them on A23-A24.
#[cfg(feature = "board-268")]
#[test]
fn nes20db_268_4_takes_its_high_prg_bits_from_register_0() {
    let mut core = MapperRom::new(268).prg(256).chr(0).submapper(4).load();
    core.mapper_write(0x6000, 0x31);
    assert_eq!([128, 129, 190, 191], core.prg_windows());
    let mut coolboy = MapperRom::new(268).prg(256).chr(0).submapper(0).load();
    coolboy.mapper_write(0x6000, 0x31);
    assert_eq!([0, 1, 62, 63], coolboy.prg_windows());
}

/// `mapper268.cpp`, submapper 8: a `$xxx1` write with D2 and D3 set loads the second latch
/// rather than register 1 (whose D4 would move PRG A20), and any other `$xxx1` write is
/// register 1 as on a COOLBOY.
#[cfg(feature = "board-268")]
#[test]
fn nes20db_268_8_has_a_second_latch() {
    let mut core = MapperRom::new(268).prg(256).chr(0).submapper(8).load();
    core.mapper_write(0x6001, 0x1C);
    assert_eq!([0, 1, 62, 63], core.prg_windows());
    core.mapper_write(0x6001, 0x10);
    assert_eq!([128, 129, 190, 191], core.prg_windows());
}

/// Submappers 2 to 11 load (they were refused), the odd ones with the MINDKIDS port.
#[cfg(feature = "board-268")]
#[test]
fn nes20db_268_submappers_2_to_11_load() {
    for submapper in 2..=11u8 {
        let core = MapperRom::new(268)
            .prg(64)
            .chr(0)
            .submapper(submapper)
            .load();
        assert!(core.cartridge().is_some(), "268.{submapper}");
    }
}

/// Writes `value` to CHR address 0 and answers what it reads back.
#[allow(dead_code)]
fn chr_ram_takes(core: &mut zax_nes::NesCore, value: u8) -> u8 {
    core.cartridge_mut().unwrap().ppu_write(0x0000, value);
    core.chr_bank(0x0000)
}

/// `mapper242.cpp`: submappers 1-3 protect CHR-RAM in the NROM modes (`$80`) and keep it
/// writable in the UNROM mode; submapper 0 never protects it.
#[cfg(feature = "board-242")]
#[test]
fn nes20db_242_1_protects_chr_ram_in_its_nrom_modes() {
    let mut core = MapperRom::new(242).prg(32).chr(0).submapper(1).load();
    assert_eq!(0x11, chr_ram_takes(&mut core, 0x11));
    core.mapper_write(0x8080, 0);
    assert_eq!(0x11, chr_ram_takes(&mut core, 0x22));
    core.mapper_write(0x8000, 0);
    assert_eq!(0x33, chr_ram_takes(&mut core, 0x33));
    let mut plain = MapperRom::new(242).prg(32).chr(0).load();
    plain.mapper_write(0x8080, 0);
    assert_eq!(0x44, chr_ram_takes(&mut plain, 0x44));
}

/// `mapper242.cpp`: the UNROM mode (`$80` clear) puts the 16 KiB page at `$8000` and the
/// first (`$200` clear) or last (`$200` set) page of its 128 KiB block at `$C000`; NROM-128
/// (`$80`, A0 clear) mirrors one page.
#[cfg(feature = "board-242")]
#[test]
fn nes20db_242_1_has_the_unrom_and_nrom_modes() {
    let mut core = MapperRom::new(242).prg(64).chr(0).submapper(1).load();
    core.mapper_write(0x8000 | (9 << 2), 0);
    assert_eq!([18, 19, 16, 17], core.prg_windows());
    core.mapper_write(0x8200 | (9 << 2), 0);
    assert_eq!([18, 19, 30, 31], core.prg_windows());
    core.mapper_write(0x8080 | (5 << 2), 0);
    assert_eq!([10, 11, 10, 11], core.prg_windows());
    core.mapper_write(0x8081 | (5 << 2), 0);
    assert_eq!([8, 9, 10, 11], core.prg_windows());
}

/// `mapper242.cpp` `readPad`: with A8 set, the low four (submapper 1) or five (submapper 2)
/// address bits come from the solder pads, all off; submapper 3's pad only chooses between ROM
/// and open bus, so its reads stay plain. The fixture's last bank starts `4C 00 E0`.
#[cfg(feature = "board-242")]
#[test]
fn nes20db_242_reads_the_pads_over_the_low_address_bits() {
    let read = |submapper, address| {
        let mut core = MapperRom::new(242)
            .prg(4)
            .chr(0)
            .submapper(submapper)
            .load();
        core.mapper_write(0x8184, 0);
        core.read_memory(address)
    };
    assert_eq!(0x4C, read(1, 0xA001));
    assert_eq!(0x03, read(1, 0xA010));
    assert_eq!(0x4C, read(2, 0xA010));
    assert_eq!(0x00, read(3, 0xA001));
}

/// `mapper227.cpp`: submapper 2 fixes the UNROM mode's `$C000` on the first page of the
/// 512 KiB half, submapper 3 on page 0, and both protect CHR-RAM in the NROM modes.
#[cfg(feature = "board-227")]
#[test]
fn nes20db_227_2_and_3_fix_their_unrom_bank() {
    let bank = 9 << 2;
    let mut two = MapperRom::new(227).prg(64).chr(0).submapper(2).load();
    two.mapper_write(0x8000 | bank, 0);
    assert_eq!([18, 19, 0, 1], two.prg_windows());
    let mut three = MapperRom::new(227).prg(64).chr(0).submapper(3).load();
    three.mapper_write(0x8200 | bank, 0);
    assert_eq!([18, 19, 0, 1], three.prg_windows());
    let mut one = MapperRom::new(227).prg(64).chr(0).submapper(1).load();
    one.mapper_write(0x8000 | bank, 0);
    assert_eq!([18, 19, 16, 17], one.prg_windows());
    one.mapper_write(0x8080, 0);
    assert_eq!(0, chr_ram_takes(&mut one, 0x55));
}

/// `mapper063.cpp` submapper 1 (NTDEC 2291): a 7-bit 16 KiB bank from A2, NROM-256 on A1,
/// open bus past the ROM, CHR-RAM protected by A9.
#[cfg(feature = "board-63")]
#[test]
fn nes20db_63_1_is_the_ntdec_2291() {
    let mut core = MapperRom::new(63).prg(32).chr(0).submapper(1).load();
    core.mapper_write(0x8000 | (5 << 2), 0);
    assert_eq!([10, 11, 10, 11], core.prg_windows());
    core.mapper_write(0x8002 | (5 << 2), 0);
    assert_eq!([8, 9, 10, 11], core.prg_windows());
    core.mapper_write(0x8200, 0);
    assert_eq!(0, chr_ram_takes(&mut core, 0x77));
    core.mapper_write(0x8000, 0);
    assert_eq!(0x77, chr_ram_takes(&mut core, 0x77));
}

/// `mapper200.cpp`: submapper 1 takes its mirroring from A2 instead of A3.
#[cfg(feature = "board-200")]
#[test]
fn nes20db_200_1_mirrors_on_a2() {
    use zax_nes::NametableMirroring as M;
    let mut one = MapperRom::new(200).prg(16).chr(16).submapper(1).load();
    one.mapper_write(0x8004, 0);
    assert_eq!(M::Horizontal, one.mirroring());
    one.mapper_write(0x8008, 0);
    assert_eq!(M::Vertical, one.mirroring());
    let mut zero = MapperRom::new(200).prg(16).chr(16).load();
    zero.mapper_write(0x8008, 0);
    assert_eq!(M::Vertical, zero.mirroring());
}

/// `mapper221.cpp` submapper 1: the outer bank's bit 6 from A8, UNROM on A9, CHR-RAM protected
/// by A10.
#[cfg(feature = "board-221")]
#[test]
fn nes20db_221_1_takes_unrom_from_a9() {
    let mut core = MapperRom::new(221).prg(256).chr(0).submapper(1).load();
    core.mapper_write(0x8100 | 0x200 | (1 << 5), 0);
    core.mapper_write(0xC003, 0);
    // Outer 8 | 0x40 = 72, inner 3: 75 at $8000, 79 at $C000.
    assert_eq!([150, 151, 158, 159], core.prg_windows());
    core.mapper_write(0x8400, 0);
    assert_eq!(0, chr_ram_takes(&mut core, 0x66));
}

/// `mapper235.cpp` submapper 1: the fourth 256 KiB block (`prg & $18 == $18`) puts the first
/// page of its 128 KiB group at `$C000`, and its horizontal mirroring leaves CHR-RAM writable.
#[cfg(feature = "board-235")]
#[test]
fn nes20db_235_1_has_an_unrom_block() {
    let mut core = MapperRom::new(235).prg(256).chr(0).submapper(1).load();
    core.mapper_write(0x8000 | 0x2000 | 0x1A, 0);
    // 32 KiB bank 26 = 16 KiB pages 52-53; `$C000` = 52 & !7 = 48.
    assert_eq!([104, 105, 96, 97], core.prg_windows());
    assert_eq!(0x12, chr_ram_takes(&mut core, 0x12));
    core.mapper_write(0x8000 | 0x2000 | 0x02, 0);
    assert_eq!([8, 9, 10, 11], core.prg_windows());
    assert_eq!(0x12, chr_ram_takes(&mut core, 0x34));
}

/// `mapper061.cpp` submapper 1: the 8 KiB CHR bank from A7-A8 (bit 0 replaced by A6).
#[cfg(feature = "board-61")]
#[test]
fn nes20db_61_1_banks_its_chr() {
    let mut core = MapperRom::new(61).prg(16).chr(32).submapper(1).load();
    core.mapper_write(0x8000 | 0x100 | 0x40, 0);
    assert_eq!(24, core.chr_windows()[0]);
    core.mapper_write(0x8000 | 0x80, 0);
    assert_eq!(0, core.chr_windows()[0]);
}

/// `mapper336.cpp`: submapper 2 mirrors on D3; submapper 1 has the D3-wins bus conflict.
#[cfg(feature = "board-336")]
#[test]
fn nes20db_336_mirroring_and_bus_conflict() {
    use zax_nes::NametableMirroring as M;
    let mut two = MapperRom::new(336).prg(32).chr(0).submapper(2).load();
    two.mapper_write(0x8000, 0x08);
    assert_eq!(M::Horizontal, two.mirroring());
    // `$8000` reads 0 (bank 0), so a write of $27 latches 0: pages 0 and 7, not 39 and 39.
    let mut one = MapperRom::new(336).prg(32).chr(0).submapper(1).load();
    one.mapper_write(0x8100, 0x27);
    assert_eq!([0, 1, 14, 15], one.prg_windows());
}

/// Enables the MMC3's work RAM, which gates the outer registers of 49 and 52.
#[allow(dead_code)]
fn mmc3_ram_on(core: &mut zax_nes::NesCore) {
    core.mapper_write(0xA001, 0x80);
}

/// `mapper049.cpp` submapper 1: a `$6800` write keeps D0 and D6-D7 of the register.
#[cfg(feature = "board-49")]
#[test]
fn nes20db_49_1_keeps_its_mode_bits_on_a11() {
    let mut core = MapperRom::new(49).prg(64).chr(128).submapper(1).load();
    mmc3_ram_on(&mut core);
    core.mapper_write(0x6000, 0x41);
    core.mapper_write(0x6800, 0x80);
    // D6 kept (block 1 of 128 KiB): $E000 is 16 | 15 = 31.
    assert_eq!(31, core.prg_windows()[3]);
    let mut zero = MapperRom::new(49).prg(64).chr(128).load();
    mmc3_ram_on(&mut zero);
    zero.mapper_write(0x6000, 0x41);
    zero.mapper_write(0x6800, 0x80);
    // D0 cleared: the 32 KiB mode, bank 0.
    assert_eq!([0, 1, 2, 3], zero.prg_windows());
}

/// `mapper052.cpp` submapper 14: CHR A17 from D4 and A18-A19 from D1-D2.
#[cfg(feature = "board-52")]
#[test]
fn nes20db_52_14_takes_chr_a17_from_d4() {
    let mut core = MapperRom::new(52).prg(64).chr(1024).submapper(14).load();
    mmc3_ram_on(&mut core);
    // D6 makes the window 128 KiB, so the OR's A17 shows: R2's power-on page 4 (NS19) | 0x80.
    core.mapper_write(0x6000, 0x50);
    assert_eq!(0x84, core.chr_windows()[4]);
}

/// `mapper196.cpp` submapper 2: the chip's A0 is A2, so `$8004` is the data port.
#[cfg(feature = "board-196")]
#[test]
fn nes20db_196_2_takes_a0_from_a2() {
    let mut core = MapperRom::new(196).prg(32).chr(64).submapper(2).load();
    core.mapper_write(0x8000, 6);
    core.mapper_write(0x8004, 5);
    assert_eq!(5, core.prg_windows()[0]);
    let mut one = MapperRom::new(196).prg(32).chr(64).submapper(1).load();
    one.mapper_write(0x8000, 6);
    one.mapper_write(0x8002, 7);
    assert_eq!(7, one.prg_windows()[0]);
}

/// `mapper196.cpp` submapper 3: one 32 KiB bank from `$6000` D4-D7, from power-on.
#[cfg(feature = "board-196")]
#[test]
fn nes20db_196_3_is_a_32k_bank() {
    let mut core = MapperRom::new(196).prg(32).chr(64).submapper(3).load();
    assert_eq!([0, 1, 2, 3], core.prg_windows());
    core.mapper_write(0x6000, 0x20);
    assert_eq!([8, 9, 10, 11], core.prg_windows());
}

/// `mapper313.cpp`: each RESET moves to the next game, 128 KiB (0), 256 KiB (1, 3) PRG blocks;
/// submapper 4's first game is 256 KiB and the next ones 128 KiB from the third block.
#[cfg(feature = "board-313")]
#[test]
fn nes20db_313_blocks_per_submapper() {
    let last = |submapper, resets| {
        let mut core = MapperRom::new(313)
            .prg(128)
            .chr(256)
            .submapper(submapper)
            .load();
        for _ in 0..resets {
            core.soft_reset();
        }
        core.prg_windows()[3]
    };
    assert_eq!(15, last(0, 0));
    assert_eq!(31, last(0, 1));
    assert_eq!(63, last(1, 1));
    assert_eq!(31, last(4, 0));
    assert_eq!(47, last(4, 1));
}

/// `mapper333.cpp` submapper 1: always the MMC3 mode, where submapper 0 starts in 32 KiB.
#[cfg(feature = "board-333")]
#[test]
fn nes20db_333_1_is_always_mmc3() {
    let one = MapperRom::new(333).prg(64).chr(256).submapper(1).load();
    assert_eq!(15, one.prg_windows()[3]);
    let zero = MapperRom::new(333).prg(64).chr(256).load();
    assert_eq!([0, 1, 2, 3], zero.prg_windows());
}

/// `mapper052.cpp` submappers 13 and 14: the register selects the 8 KiB of CHR-RAM beside the
/// CHR-ROM (13 with D0-D1 both set, 14 with D5); submapper 0 never does.
#[cfg(feature = "board-52")]
#[test]
fn nes20db_52_13_and_14_select_their_chr_ram() {
    for (submapper, value) in [(13u8, 0x03u8), (14, 0x20)] {
        let mut core = MapperRom::new(52)
            .prg(64)
            .chr(256)
            .chr_ram(8192)
            .submapper(submapper)
            .load();
        mmc3_ram_on(&mut core);
        core.mapper_write(0x6000, value);
        assert_eq!(0x5A, chr_ram_takes(&mut core, 0x5A), "52.{submapper}");
    }
    let mut zero = MapperRom::new(52).prg(64).chr(256).load();
    mmc3_ram_on(&mut zero);
    zero.mapper_write(0x6000, 0x23);
    assert_eq!(0, chr_ram_takes(&mut zero, 0x5A));
}

/// `mapper047.cpp` submapper 1: the whole byte is the block, and D7 locks it.
#[cfg(feature = "board-mmc3-multicart")]
#[test]
fn nes20db_47_1_locks_its_block() {
    let mut core = MapperRom::new(47).prg(64).chr(512).submapper(1).load();
    mmc3_ram_on(&mut core);
    core.mapper_write(0x6000, 0x82);
    assert_eq!(47, core.prg_windows()[3]);
    core.mapper_write(0x6000, 0x01);
    assert_eq!(47, core.prg_windows()[3]);
}

/// `mapper339.cpp`: the NROM-256 test differs per submapper (1: A2), and 2-4 read the pads
/// over A0-A1 with A7 latched.
#[cfg(feature = "board-339")]
#[test]
fn nes20db_339_submappers() {
    let mut one = MapperRom::new(339).prg(64).chr(256).submapper(1).load();
    mmc3_ram_on(&mut one);
    one.mapper_write(0x6000 | 0x04 | 0x02, 0);
    // A2 set: 32 KiB bank 3 (16 KiB page 6).
    assert_eq!([12, 13, 14, 15], one.prg_windows());
    let mut zero = MapperRom::new(339).prg(64).chr(256).load();
    mmc3_ram_on(&mut zero);
    zero.mapper_write(0x6000 | 0x04 | 0x02, 0);
    // 0: A1-A2 both set too, also 32 KiB; A2 alone is the 16 KiB page 4.
    zero.mapper_write(0x6000 | 0x04, 0);
    assert_eq!([8, 9, 8, 9], zero.prg_windows());
    let mut two = MapperRom::new(339).prg(4).chr(256).submapper(2).load();
    mmc3_ram_on(&mut two);
    two.mapper_write(0x6080 | 0x02, 0);
    assert_eq!(two.read_memory(0xA000), two.read_memory(0xA002));
}

/// `mapper411.cpp`: submapper 1 takes `$5000` writes with A11 only, and boots in 256 KiB mode.
#[cfg(feature = "board-411")]
#[test]
fn nes20db_411_1_registers_need_a11() {
    let mut core = MapperRom::new(411).prg(128).chr(512).submapper(1).load();
    let before = core.prg_windows();
    core.mapper_write(0x5001, 0x10);
    assert_eq!(before, core.prg_windows());
    core.mapper_write(0x5801, 0x10);
    assert_ne!(before, core.prg_windows());
}

/// `mapper432.cpp` submapper 3: `reg[1]` D7 locks both registers.
#[cfg(feature = "board-432")]
#[test]
fn nes20db_432_3_locks_on_d7() {
    let mut core = MapperRom::new(432).prg(64).chr(512).submapper(3).load();
    mmc3_ram_on(&mut core);
    core.mapper_write(0x6001, 0x81);
    let locked = core.prg_windows();
    core.mapper_write(0x6001, 0x00);
    assert_eq!(locked, core.prg_windows());
    assert_eq!(31, locked[3]);
}

/// `mapper399.cpp` submapper 1: `$E000`/`$E001` the board's CHR/PRG registers, a 16 KiB bank
/// at `$8000`, ROM bank `$FE` at `$6000`.
#[cfg(feature = "board-399")]
#[test]
fn nes20db_399_1_has_a_16k_bank() {
    let mut core = MapperRom::new(399).prg(32).chr(0).submapper(1).load();
    core.mapper_write(0xE001, 0x05);
    assert_eq!([10, 11], [core.prg_windows()[0], core.prg_windows()[1]]);
    core.mapper_write(0xE001, 0x83);
    assert_eq!(3, core.prg_windows()[2]);
    assert_eq!(30, core.read_memory(0x6100));
}

/// `mapper340.cpp` submapper 1: the A5 mode is always NROM-256 (A0 does not pick NROM-128).
#[cfg(feature = "board-340")]
#[test]
fn nes20db_340_1_nrom_mode_is_32k() {
    let mut core = MapperRom::new(340).prg(64).chr(0).submapper(1).load();
    core.mapper_write(0x8000 | 0x20 | 0x01 | (3 << 1), 0);
    assert_eq!([12, 13, 14, 15], core.prg_windows());
}

/// `mapper341.cpp` submapper 1: only `$xxAx` writes reach the latch.
#[cfg(feature = "board-341")]
#[test]
fn nes20db_341_1_decodes_xxax() {
    let mut core = MapperRom::new(341).prg(32).chr(32).submapper(1).load();
    core.mapper_write(0x8100, 0);
    assert_eq!([0, 1, 2, 3], core.prg_windows());
    core.mapper_write(0x81A0, 0);
    assert_eq!([4, 5, 6, 7], core.prg_windows());
}

/// `mapper343.cpp` submapper 1: `$5xxx` the outer 128 KiB, the latch the UNROM bank.
#[cfg(feature = "board-343")]
#[test]
fn nes20db_343_1_is_an_unrom_multicart() {
    let mut core = MapperRom::new(343).prg(64).chr(0).submapper(1).load();
    core.mapper_write(0x5000, 1);
    // `$8000` reads bank 16's byte (16), so the bus conflict keeps D4 and drops D0-D1 of 3.
    core.mapper_write(0x8000, 0x13);
    assert_eq!([16, 17, 30, 31], core.prg_windows());
}

/// `mapper352.cpp` submapper 1: every game keeps the header's mirroring.
#[cfg(feature = "board-352")]
#[test]
fn nes20db_352_1_keeps_the_header_mirroring() {
    use zax_nes::NametableMirroring as M;
    let mut core = MapperRom::new(352)
        .prg(16)
        .chr(16)
        .mirroring(1)
        .submapper(1)
        .load();
    core.soft_reset();
    assert_eq!(M::Vertical, core.mirroring());
}

/// `mapper360.cpp` submapper 1: the `$4100` register, bank `$40` everywhere at power-on.
#[cfg(feature = "board-360")]
#[test]
fn nes20db_360_1_has_its_register_at_4100() {
    let mut core = MapperRom::new(360).prg(128).chr(64).submapper(1).load();
    assert_eq!([0x40; 4], core.prg_windows());
    core.mapper_write(0x4100, 0x25);
    assert_eq!([10, 11, 10, 11], core.prg_windows());
}

/// `mapper429.cpp`: submapper 1 is one-screen from D7, submapper 2 sets CHR A15 from D2 and D3.
#[cfg(feature = "board-429")]
#[test]
fn nes20db_429_submappers() {
    use zax_nes::NametableMirroring as M;
    let mut one = MapperRom::new(429).prg(16).chr(64).submapper(1).load();
    one.mapper_write(0x8000, 0x80);
    assert_eq!(M::SingleScreenB, one.mirroring());
    let mut two = MapperRom::new(429).prg(16).chr(64).submapper(2).load();
    two.mapper_write(0x8000, 0x0D);
    assert_eq!(40, two.chr_windows()[0]);
}

/// `mapper541.cpp` submapper 1: A0 set is horizontal, and A8 protects the CHR-RAM.
#[cfg(feature = "board-541")]
#[test]
fn nes20db_541_1_inverts_its_mirroring() {
    use zax_nes::NametableMirroring as M;
    let mut core = MapperRom::new(541).prg(32).chr(0).submapper(1).load();
    core.mapper_write(0xC001, 0);
    assert_eq!(M::Horizontal, core.mirroring());
    core.mapper_write(0xC100, 0);
    assert_eq!(0, chr_ram_takes(&mut core, 0x42));
}

/// `mapper396.cpp` submapper 3: `$8000-$BFFF` is the outer register and RESET keeps both.
#[cfg(feature = "board-396")]
#[test]
fn nes20db_396_3_keeps_its_registers_on_reset() {
    let mut core = MapperRom::new(396).prg(64).chr(0).submapper(3).load();
    core.mapper_write(0x8000, 0x01);
    core.mapper_write(0xC000, 0x02);
    assert_eq!([20, 21, 30, 31], core.prg_windows());
    core.soft_reset();
    assert_eq!([20, 21, 30, 31], core.prg_windows());
}

/// `mapper438.cpp` submapper 1: RESET toggles the last 128 KiB in as an UNROM game on the
/// CHR-RAM beside the CHR-ROM.
#[cfg(feature = "board-438")]
#[test]
fn nes20db_438_1_toggles_its_unrom_game() {
    let mut core = MapperRom::new(438)
        .prg(32)
        .chr(16)
        .chr_ram(8192)
        .submapper(1)
        .load();
    core.soft_reset();
    // 256 KiB: mask 7, the UNROM game in pages 8-15.
    assert_eq!([16, 17, 30, 31], core.prg_windows());
    assert_eq!(0x24, chr_ram_takes(&mut core, 0x24));
    core.soft_reset();
    assert_eq!([0, 1, 0, 1], core.prg_windows());
}

/// `mapper040.cpp` submapper 1: `$C000-$DFFF` latches the outer register from the address, its
/// D3 switching to NROM (D4 NROM-256) and D1-D2 the CHR bank.
#[cfg(feature = "board-40")]
#[test]
fn nes20db_40_1_has_an_outer_register() {
    let mut core = MapperRom::new(40).prg(16).chr(32).submapper(1).load();
    assert_eq!([4, 5, 0, 7], core.prg_windows());
    core.mapper_write(0xC000 | 0x08 | 0x20 | 0x04, 0);
    // NROM-128 page 5 (4 | 1) and CHR bank 2.
    assert_eq!([10, 11, 10, 11], core.prg_windows());
    assert_eq!(16, core.chr_windows()[0]);
}

/// `mapper234.cpp` submapper 1 (the prototype): a read of `$41xx` arms register `xx & $C0`,
/// and the next PRG-ROM read within five CPU cycles latches its byte there.
#[cfg(feature = "board-234")]
#[test]
fn nes20db_234_1_latches_after_a_41xx_read() {
    use zax_nes::cpu::CpuBus;
    let mut core = MapperRom::new(234).prg(32).chr(64).submapper(1).load();
    assert_eq!([0, 1, 2, 3], core.prg_windows());
    // Without the arming read, ROM reads latch nothing (and writes do nothing).
    core.bus_mut().read(0xA000);
    core.mapper_write(0xFF80, 0x01);
    assert_eq!([0, 1, 2, 3], core.prg_windows());
    core.bus_mut().read(0x4180);
    core.bus_mut().read(0xA000);
    // Register 0 = 1: 32 KiB bank 1.
    assert_eq!([4, 5, 6, 7], core.prg_windows());
}

/// `mapper447.cpp` submapper 1: D3 (not D1) of the outer register picks NROM-128, from the
/// chip's first register alone.
#[cfg(feature = "board-447")]
#[test]
fn nes20db_447_1_nrom_128_on_d3() {
    let mut core = MapperRom::new(447)
        .prg(32)
        .chr(256)
        .submapper(1)
        .prg_ram(8192, 0)
        .load();
    core.mapper_write(0x8000, 5);
    core.mapper_write(0x6000 | 0x04 | 0x08, 0);
    // 16 KiB bank 5 >> 1 = 2: pages 4-5 twice.
    assert_eq!([4, 5, 4, 5], core.prg_windows());
}

/// `mapper447.cpp` submapper 2: the VRC4's register lines are A1-A2, so `$9002` (not `$9004`)
/// is the mirroring/PRG-mode pair's second register.
#[cfg(feature = "board-447")]
#[test]
fn nes20db_447_2_uses_a1_a2() {
    let mut core = MapperRom::new(447)
        .prg(32)
        .chr(256)
        .submapper(2)
        .prg_ram(8192, 0)
        .load();
    // `$9004` is register 2 on A1-A2 (the PRG mode); with the swap `$8000` is fixed -2.
    core.mapper_write(0x8000, 3);
    assert_eq!(3, core.prg_windows()[0]);
    core.mapper_write(0x9004, 0x02);
    assert_eq!(30, core.prg_windows()[0]);
}

/// `mapper417.cpp` submapper 1: D7 of the first four CHR registers picks the CIRAM page and
/// `$8050-$8053` no longer do.
#[cfg(feature = "board-417")]
#[test]
fn nes20db_417_1_takes_the_ciram_page_from_chr_d7() {
    let mut core = MapperRom::new(417).prg(16).chr(256).submapper(1).load();
    core.mapper_write(0x8011, 0x80);
    assert_eq!(1, core.cartridge().unwrap().nametable_page(1));
    core.mapper_write(0x8051, 0x00);
    assert_eq!(1, core.cartridge().unwrap().nametable_page(1));
}

/// `mapper487.cpp` submapper 1: `$4200` (A9) is the outer register, `$4100` (A8) the inner.
#[cfg(feature = "board-487")]
#[test]
fn nes20db_487_1_decodes_a9_and_a8() {
    let mut core = MapperRom::new(487).prg(32).chr(64).submapper(1).load();
    core.mapper_write(0x4200, 0x02);
    assert_eq!([8, 9, 10, 11], core.prg_windows());
    core.mapper_write(0x4100, 0x03);
    assert_eq!(24, core.chr_windows()[0]);
}

/// `mapper116.cpp` submapper 3: the first game has 256 KiB of PRG, and each power cycle moves
/// to the next one (128 KiB blocks from the third).
#[cfg(feature = "board-116")]
#[test]
fn nes20db_116_3_moves_game_on_power_cycle() {
    let mut core = MapperRom::new(116).prg(96).chr(512).submapper(3).load();
    assert_eq!(31, core.prg_windows()[3]);
    // A power cycle before the game ran anything stays on it.
    core.reset();
    assert_eq!(31, core.prg_windows()[3]);
    core.mapper_write(0xA000, 0);
    core.reset();
    assert_eq!(47, core.prg_windows()[3]);
    core.mapper_write(0xA000, 0);
    core.reset();
    assert_eq!(63, core.prg_windows()[3]);
}

/// `mapper178.cpp` submapper 3: `$6000` D0 makes every PRG read take D0-D1 from the solder
/// pads (all off).
#[cfg(feature = "board-178")]
#[test]
fn nes20db_178_3_reads_the_solder_pads() {
    let mut core = MapperRom::new(178).prg(16).chr(0).submapper(3).load();
    core.mapper_write(0x4800, 0x02); // UNROM: $E000 is the last bank, which starts 4C 00 E0.
    assert_eq!(0x4C, core.read_memory(0xE000));
    core.mapper_write(0x6000, 0x01);
    assert_eq!(0x4C & !0x03, core.read_memory(0xE000));
    assert_eq!(0xE0 & !0x03, core.read_memory(0xE002));
}

/// `mapper560.cpp` submapper 1 (Subor): with no extension byte on the tile, CHR reads are the
/// plain 8 KiB, where submapper 0 (HongDa) folds A10-A12 down a bit.
#[cfg(feature = "board-560")]
#[test]
fn nes20db_560_1_reads_plain_chr_without_an_extension_byte() {
    let one = MapperRom::new(560).prg(8).chr(128).submapper(1).load();
    assert_eq!(1, one.chr_bank(0x0400));
    let zero = MapperRom::new(560).prg(8).chr(128).load();
    assert_eq!(0, zero.chr_bank(0x0400));
}

/// `mapper001.cpp` submapper 7 (Kaiser KS-7058): a fixed 32 KiB and the header's mirroring.
#[test]
fn nes20db_1_7_is_fixed_with_header_mirroring() {
    use zax_nes::NametableMirroring as M;
    let mut core = MapperRom::new(1)
        .prg(16)
        .chr(16)
        .mirroring(1)
        .submapper(7)
        .load();
    core.mmc1_write(0x8000, 0x0F);
    core.mmc1_write(0xE000, 0x03);
    assert_eq!([0, 1, 2, 3], core.prg_windows());
    assert_eq!(M::Vertical, core.mirroring());
}

/// `mapper001.cpp` submapper 8 (SFEXPROM): `$6000-$7FFF` reads the PRG register's D1-D3 on
/// D4-D6.
#[test]
fn nes20db_1_8_reads_its_prg_register_at_6000() {
    let mut core = MapperRom::new(1).prg(16).chr(16).submapper(8).load();
    core.mmc1_write(0xE000, 0x05);
    assert_eq!(0x20, core.read_memory(0x6000));
}

/// Drives one rendered line's fetches as the PPU does: per tile the nametable, attribute and
/// two pattern fetches two dots apart, the sprite phase's two nametable fetches and patterns,
/// the two prefetched tiles and the two nametable fetches of dots 337 and 339.
#[allow(dead_code)]
fn fceux_line(core: &mut zax_nes::NesCore, start: i64) {
    let cart = core.cartridge_mut().unwrap();
    let mut dot = start + 1;
    let mut fetch = |address: u16, dot: &mut i64| {
        cart.on_ppu_address_bus(address, *dot);
        *dot += 2;
    };
    for _ in 0..32 {
        fetch(0x2000, &mut dot);
        fetch(0x23C0, &mut dot);
        fetch(0x0000, &mut dot);
        fetch(0x0008, &mut dot);
    }
    for _ in 0..8 {
        fetch(0x2000, &mut dot);
        fetch(0x2000, &mut dot);
        fetch(0x1000, &mut dot);
        fetch(0x1008, &mut dot);
    }
    for _ in 0..2 {
        fetch(0x2000, &mut dot);
        fetch(0x23C0, &mut dot);
        fetch(0x0000, &mut dot);
        fetch(0x0008, &mut dot);
    }
    fetch(0x2000, &mut dot);
    fetch(0x2000, &mut dot);
}

/// NintendulatorNRS `h_MMC3.cpp`, `MMC3Type::FCEUX` (4.6): one clock per rendered line,
/// whatever A12 does (here the background and sprites both use `$0xxx` and `$1xxx`), none for
/// the pre-render line after vertical blank, and the work RAM always on.
#[cfg(feature = "board-mmc3-clones")]
#[test]
fn nes20db_4_6_clocks_once_per_rendered_line() {
    let mut core = MapperRom::new(4).prg(16).chr(64).submapper(6).load();
    core.mapper_write(0xC000, 2); // latch 2
    core.mapper_write(0xC001, 0); // reload
    core.mapper_write(0xE001, 0); // enable
                                  // The pre-render line, after vertical blank: no clock.
    fceux_line(&mut core, 100_000);
    // Line 0 reloads to 2, line 1 counts to 1, line 2 to 0: the IRQ.
    fceux_line(&mut core, 100_341);
    fceux_line(&mut core, 100_682);
    assert!(!core.cartridge().unwrap().irq_asserted());
    fceux_line(&mut core, 101_023);
    assert!(core.cartridge().unwrap().irq_asserted());
    // The work RAM is on with $A001 never written.
    core.mapper_write(0x6000, 0x5A);
    assert_eq!(0x5A, core.read_memory(0x6000));
}

/// 4.6 on the real PPU: with rendering on, a latch of 239 reaches 0 on the 240th rendered line
/// of a frame and a latch of 240 never does — 240 clocks a frame, none on the pre-render line.
#[cfg(feature = "board-mmc3-clones")]
#[test]
fn nes20db_4_6_counts_the_240_rendered_lines_of_a_frame() {
    let fired = |latch: u8| {
        let mut core = MapperRom::new(4).prg(16).chr(64).submapper(6).load();
        core.run_frame(0);
        core.mapper_write(0x2001, 0x18);
        core.run_frame(0);
        core.mapper_write(0xC000, latch);
        core.mapper_write(0xC001, 0);
        core.mapper_write(0xE000, 0);
        core.mapper_write(0xE001, 0);
        // Settle on a frame boundary, then one whole frame.
        core.run_frame(0);
        core.mapper_write(0xE000, 0); // acknowledge whatever the partial frame raised
        core.mapper_write(0xC001, 0);
        core.mapper_write(0xE001, 0);
        core.run_frame(0);
        core.cartridge().unwrap().irq_asserted()
    };
    assert!(fired(200));
    assert!(fired(239));
    assert!(!fired(240));
}

/// `mapper327.cpp` submapper 1 with `$6000` D3 (the 256 KiB mode): each table's CIRAM page is
/// D7 of the chip's CHR bank of the same window.
#[cfg(feature = "board-327")]
#[test]
fn nes20db_327_1_takes_its_mirroring_from_chr_a17() {
    let mut core = MapperRom::new(327).prg(64).chr(512).submapper(1).load();
    mmc3_ram_on(&mut core);
    core.mapper_write(0x6008, 0);
    core.mmc3_bank(0, 0x80); // R0: windows 0-1 at $80-$81
    core.mmc3_bank(1, 0x00); // R1: windows 2-3
    let cart = core.cartridge().unwrap();
    assert_eq!(
        [1, 1, 0, 0],
        [0, 1, 2, 3].map(|table| cart.nametable_page(table))
    );
}

/// `mapper126_422_534.cpp` (422 submapper 2): the UNROM mode (`$6003` = `$0D`) makes R6 a
/// 16 KiB bank at `$8000` over the chip's fixed bank at `$C000`, and sends every write to
/// `$8000-$9FFF` with A0 set (the bank data).
#[cfg(feature = "board-422")]
#[test]
fn nes20db_422_2_has_the_unrom_mode() {
    let mut core = MapperRom::new(422).prg(64).chr(256).submapper(2).load();
    core.mmc3_bank(6, 3);
    core.mapper_write(0x6003, 0x0D);
    assert_eq!([6, 7, 0x1C, 0x1D], core.prg_windows());
    core.mapper_write(0xC000, 5);
    assert_eq!([10, 11, 0x1C, 0x1D], core.prg_windows());
}

/// `mapper126_422_534.cpp` (534 submapper 1, the GameStar computer): the ANROM mode
/// (`$6003` = `$2B`) is a 32 KiB bank from R6 with one screen from R6 D4.
#[cfg(feature = "board-534")]
#[test]
fn nes20db_534_1_has_the_anrom_mode() {
    use zax_nes::NametableMirroring as M;
    let mut core = MapperRom::new(534).prg(256).chr(0).submapper(1).load();
    core.mmc3_bank(6, 0x11);
    core.mapper_write(0x6003, 0x2B);
    // Submapper 1's chip select: the outer A21 (`$100`) lands on A20 (`$80`).
    assert_eq!([0x84, 0x85, 0x86, 0x87], core.prg_windows());
    assert_eq!(M::SingleScreenB, core.mirroring());
    core.mapper_write(0xE000, 0x02);
    assert_eq!([0x88, 0x89, 0x8A, 0x8B], core.prg_windows());
    assert_eq!(M::SingleScreenA, core.mirroring());
}

/// `mapper126_422_534.cpp`: `$6003` D7 locks every register but `$6002`, whose CNROM bank
/// (`$6003` D4) still moves.
#[cfg(feature = "board-422")]
#[test]
fn nes20db_422_3_locks_all_but_6002() {
    let mut core = MapperRom::new(422).prg(64).chr(256).submapper(3).load();
    core.mapper_write(0x6003, 0x90);
    let prg = core.prg_windows();
    core.mapper_write(0x6000, 0x07);
    assert_eq!(prg, core.prg_windows());
    core.mapper_write(0x6002, 0x02);
    // CHR OR $200 (`reg[0] ^ $20`), so the 8 KiB bank $42: 1 KiB pages $210-$217 of 256.
    assert_eq!([0x10, 0x11], [core.chr_windows()[0], core.chr_windows()[1]]);
}

/// Sets 446's outer bank (`$5001` = `$10`, a 128 KiB mask written inverted) and locks fusemap
/// number `fuse`.
#[allow(dead_code)]
fn lock_446(core: &mut zax_nes::NesCore, mask_register: u8, fuse: u8) {
    core.mapper_write(0x5001, 0x10);
    core.mapper_write(0x5003, mask_register);
    core.mapper_write(0x5000, 0x80 | fuse);
}

/// `mapper446.cpp` submapper 1 (Pixel multicarts): fusemap 2 is a BNROM, its latch moving the
/// 32 KiB bank inside the outer one; submapper 0 (puNES) reads 2 as a fixed NROM.
#[cfg(feature = "board-446")]
#[test]
fn nes20db_446_1_has_the_bnrom() {
    let mut one = MapperRom::new(446).prg(128).chr(0).submapper(1).load();
    lock_446(&mut one, 0xF0, 0x02);
    one.mapper_write(0x8000, 0x01);
    assert_eq!([0x14, 0x15, 0x16, 0x17], one.prg_windows());
    let mut zero = MapperRom::new(446).prg(128).chr(0).load();
    lock_446(&mut zero, 0xF0, 0x02);
    zero.mapper_write(0x8000, 0x01);
    assert_eq!([0x10, 0x11, 0x12, 0x13], zero.prg_windows());
}

/// `mapper446.cpp` submapper 3: fusemap 1 is the Irem H3001 (*Hammerin' Harry 2*), its banks
/// inside the outer one.
#[cfg(feature = "board-446")]
#[test]
fn nes20db_446_3_has_the_h3001() {
    let mut core = MapperRom::new(446).prg(128).chr(0).submapper(3).load();
    lock_446(&mut core, 0xF0, 0x01);
    core.mapper_write(0x8000, 0x02);
    assert_eq!(0x12, core.prg_windows()[0]);
    assert_eq!(0x1F, core.prg_windows()[3]);
}

/// `mapper446.cpp` submapper 4: fusemap 2 is the Sunsoft FME-7 (*Mr. Gimmick!*); submapper 2
/// writes the PRG AND as is.
#[cfg(feature = "board-446")]
#[test]
fn nes20db_446_4_has_the_fme7() {
    let mut core = MapperRom::new(446).prg(128).chr(0).submapper(4).load();
    lock_446(&mut core, 0xF0, 0x02);
    core.mapper_write(0x8000, 0x09);
    core.mapper_write(0xA000, 0x03);
    assert_eq!([0x13, 0x1F], [core.prg_windows()[0], core.prg_windows()[3]]);
    let mut two = MapperRom::new(446).prg(128).chr(0).submapper(2).load();
    lock_446(&mut two, 0x0F, 0x09);
    two.mmc3_bank(6, 0x23);
    assert_eq!(0x13, two.prg_windows()[0]);
}

/// A Famicom Network System image (1.6), 128 KiB of PRG, with `misc` past it (the kanji ROM).
#[allow(dead_code)]
fn fns(misc: &[u8]) -> zax_nes::NesCore {
    let mut image = MapperRom::new(1)
        .prg(16)
        .chr(0)
        .submapper(6)
        .battery()
        .image();
    image.extend_from_slice(misc);
    let mut core = zax_nes::NesCore::new();
    let load = core.load_rom(&image, "fns.nes");
    assert!(load.success, "{:?}", load.error);
    core
}

/// `mapper001.cpp` submapper 6: the timer counts CPU cycles from its `$40A6/7` reload and
/// asserts the IRQ, which a `$40A2` read acknowledges.
#[cfg(feature = "board-fns")]
#[test]
fn nes20db_1_6_has_the_network_timer() {
    let mut core = fns(&[]);
    core.mapper_write(0x40A6, 20);
    core.mapper_write(0x40A7, 0);
    core.mapper_write(0x40A8, 0x02);
    assert!(!core.cartridge().unwrap().irq_asserted());
    for _ in 0..30 {
        core.bus_mut().tick();
    }
    assert!(core.cartridge().unwrap().irq_asserted());
    assert_eq!(1, core.bus_mut().read(0x40A2));
    assert!(!core.cartridge().unwrap().irq_asserted());
}

/// `$40C0` and `$40AE` D0 together put the adapter's own 8 KiB at `$6000-$7FFF`.
#[cfg(feature = "board-fns")]
#[test]
fn nes20db_1_6_has_the_adapter_work_ram() {
    let mut core = fns(&[]);
    core.mapper_write(0x6000, 0x11);
    core.mapper_write(0x40C0, 0x01);
    core.mapper_write(0x40AE, 0x01);
    core.mapper_write(0x6000, 0x22);
    assert_eq!(0x22, core.read_memory(0x6000));
    core.mapper_write(0x40C0, 0x00);
    assert_eq!(0x11, core.read_memory(0x6000));
}

/// The kanji ROM at `$5000-$5FFF`: 32 bytes of a glyph in turn, `$40B0` restarting the count.
#[cfg(feature = "board-fns")]
#[test]
fn nes20db_1_6_reads_the_kanji_rom() {
    let kanji: Vec<u8> = (0..0x4_0000u32).map(|i| (i % 251) as u8).collect();
    let mut core = fns(&kanji);
    let glyph = 0x123usize << 5;
    assert_eq!(kanji[glyph], core.bus_mut().read(0x5123));
    assert_eq!(kanji[glyph + 1], core.bus_mut().read(0x5123));
    core.bus_mut().read(0x40B0);
    core.mapper_write(0x40B0, 0x01);
    assert_eq!(kanji[(1 << 17) | glyph], core.bus_mut().read(0x5123));
}

/// Clocks one bit into 1.6's 93C46 on the MMC1's `$A000` (D0 the data, D1 the clock, D4 the
/// cartridge RAM off the bus so that `$6000` D0 is the chip's output); answers that output.
#[allow(dead_code)]
fn eeprom_bit(core: &mut zax_nes::NesCore, bit: u8) -> u8 {
    core.mmc1_write(0xA000, 0x10 | bit);
    core.mmc1_write(0xA000, 0x12 | bit);
    core.bus_mut().read(0x6000) & 0x01
}

#[allow(dead_code)]
fn eeprom_bits(core: &mut zax_nes::NesCore, value: u32, count: u32) {
    for i in (0..count).rev() {
        eeprom_bit(core, ((value >> i) & 1) as u8);
    }
}

/// The 93C46 (x16) on the MMC1's lines: EWEN, WRITE, then READ gives the word back, and it
/// is in the battery RAM after the 32 KiB.
#[cfg(feature = "board-fns")]
#[test]
fn nes20db_1_6_eeprom_keeps_a_word() {
    let mut core = fns(&[]);
    let select = |core: &mut zax_nes::NesCore, on: bool| {
        // `$8000`: mirroring bits 1 = CS, D4 lets the data line through.
        core.mmc1_write(0x8000, if on { 0x11 } else { 0x10 });
    };
    select(&mut core, true);
    eeprom_bits(&mut core, 0b1_0011_0000, 9); // EWEN
    select(&mut core, false);
    select(&mut core, true);
    eeprom_bits(&mut core, 0b1_0100_0101, 9); // WRITE word 5
    eeprom_bits(&mut core, 0xBEEF, 16);
    select(&mut core, false);
    select(&mut core, true);
    eeprom_bits(&mut core, 0b1_1000_0101, 9); // READ word 5
    let mut word = 0u32;
    for _ in 0..16 {
        word = (word << 1) | u32::from(eeprom_bit(&mut core, 0));
    }
    assert_eq!(0xBEEF, word);
    let ram = core.cartridge().unwrap().battery_ram().to_vec();
    assert_eq!([0xEF, 0xBE], [ram[0x8000 + 10], ram[0x8000 + 11]]);
}

/// NintendulatorNRS `CPU_OneBus::Unscramble`: 256 submapper 13 (Cube Tech) swaps opcode bits 1
/// and 4. `$F4 $00` is `INC $00` to that CPU (an illegal NOP elsewhere); `$4169` D0 turns the
/// scrambling off.
#[cfg(feature = "board-256")]
#[test]
fn nes20db_256_13_unscrambles_its_opcodes() {
    let run = |submapper: u8| {
        let rom = MapperRom::new(256).prg(16).chr(8).submapper(submapper);
        let mut image = rom.image();
        let last = 16 + 16 * 8 * 1024 - 8 * 1024;
        // LDA #$41, STA $00, INC $00 (scrambled), JMP $E006.
        image[last..last + 9]
            .copy_from_slice(&[0xA9, 0x41, 0x85, 0x00, 0xF4, 0x00, 0x4C, 0x06, 0xE0]);
        let mut core = zax_nes::NesCore::new();
        assert!(core.load_rom(&image, "vt.nes").success);
        core.run_frame(0);
        core.read_memory(0x0000)
    };
    assert_eq!(0x42, run(13));
    assert_eq!(0x41, run(0));
}

/// `mapper553.cpp` (聖謙 3013): `$8000-$BFFF` reads `$3A`, `$C000-$FFFF` the ROM.
#[cfg(feature = "board-553")]
#[test]
fn nes20db_553_reads_its_protection() {
    let core = MapperRom::new(553).prg(4).chr(8).load();
    assert_eq!(0x3A, core.read_memory(0x8100));
    assert_eq!(0x02, core.read_memory(0xC100));
}

/// `mapper533.cpp` (聖謙 3014): D4 the 8 KiB CHR bank; `$E000-$EFFF` the ROM's high nibble over
/// the latch's.
#[cfg(feature = "board-533")]
#[test]
fn nes20db_533_reads_the_latch_nibble() {
    let mut core = MapperRom::new(533)
        .prg(4)
        .chr(16)
        .prg_bank_all_ones(3)
        .load();
    core.mapper_write(0x8000, 0x50);
    assert_eq!(8, core.chr_windows()[0]);
    assert_eq!(0xF5, core.read_memory(0xE100));
}

/// `mapper418.cpp`: the Namco 108 with CHR-RAM; R5 D0 the mirroring.
#[cfg(feature = "board-418")]
#[test]
fn nes20db_418_mirrors_on_r5() {
    use zax_nes::NametableMirroring as M;
    let mut core = MapperRom::new(418).prg(16).chr(0).load();
    core.mmc3_bank(5, 0x01);
    assert_eq!(M::Horizontal, core.mirroring());
    core.mmc3_bank(6, 0x03);
    assert_eq!(3, core.prg_windows()[0]);
}

/// `mapper176.cpp` for 523 (Jncota KT-xxx): a CHR register names a 2 KiB bank.
#[cfg(feature = "board-523")]
#[test]
fn nes20db_523_has_2k_chr_banks() {
    let mut core = MapperRom::new(523).prg(16).chr(64).load();
    core.mmc3_bank(2, 0x03);
    assert_eq!([6, 7], [core.chr_windows()[4], core.chr_windows()[5]]);
}

/// NES20DB step 7b, `PPU_OneBus::RunNoSkip`: the VT chip's background in 2 bpp, in 4 bpp
/// (`$2010` D1, planes 2-3 from the pattern space's high half, `$C000`), and with `COLCOMP`
/// (`$2010` D7) the 12-bit colour of the palette's two halves, kept in the colour frame. The
/// program fills the nametable with tile 1, writes the palette, turns the background on and
/// copies RAM `$0300` to `$2010` forever.
#[cfg(feature = "board-256")]
#[test]
fn nes20db_256_vt_ppu_draws_2_4_bpp_and_12_bit_colour() {
    let rom = MapperRom::new(256).prg(16).chr(8);
    let mut image = rom.image();
    let chr = 16 + 16 * 8 * 1024;
    image[chr..chr + 8 * 1024].fill(0);
    // Tile 1 in 2 bpp: plane 0 set, plane 1 clear (pixel 1).
    image[chr + 16..chr + 24].fill(0xFF);
    // Tile 1 in 4 bpp, the low set (bytes 32-47): plane 0 set; the high set (48-63): plane 2.
    image[chr + 32..chr + 40].fill(0xFF);
    image[chr + 48..chr + 56].fill(0xFF);
    let mut program = vec![
        0xA9, 0x20, 0x8D, 0x06, 0x20, 0xA9, 0x00, 0x8D, 0x06, 0x20, // $2006 = $2000
        0xA9, 0x01, 0xA0, 0x03, 0xA2, 0x00, // 768 tiles 1
        0x8D, 0x07, 0x20, 0xCA, 0xD0, 0xFA, 0x88, 0xD0, 0xF5, //
        0xA2, 0xC0, 0x8D, 0x07, 0x20, 0xCA, 0xD0, 0xFA, // 192 more
        0xA9, 0x00, 0xA2, 0x40, 0x8D, 0x07, 0x20, 0xCA, 0xD0, 0xFA, // 64 attributes 0
    ];
    let colours = [
        (0x00, 0x0F),
        (0x01, 0x21),
        (0x21, 0x16),
        (0xA1, 0x2A),
        (0x11, 0x30),
        (0x31, 0x1A),
    ];
    for (index, value) in colours {
        program.extend_from_slice(&[
            0xA9, 0x3F, 0x8D, 0x06, 0x20, 0xA9, index, 0x8D, 0x06, 0x20, 0xA9, value, 0x8D, 0x07,
            0x20,
        ]);
    }
    program.extend_from_slice(&[
        0xA9, 0x00, 0x8D, 0x06, 0x20, 0x8D, 0x06, 0x20, 0x8D, 0x00,
        0x20, // $2006 = 0, $2000 = 0
        0xA9, 0x00, 0x8D, 0x03,
        0x20, // OAM: sprite 0 at (96, 100), tile 1, the rest off-screen
        0xA9, 0x63, 0x8D, 0x04, 0x20, 0xA9, 0x01, 0x8D, 0x04, 0x20, //
        0xA9, 0x00, 0x8D, 0x04, 0x20, 0xA9, 0x60, 0x8D, 0x04, 0x20, //
        0xA9, 0xFF, 0xA2, 0xFC, 0x8D, 0x04, 0x20, 0xCA, 0xD0, 0xFA, //
        0xA9, 0x1E, 0x8D, 0x01, 0x20, // background and sprites on
    ]);
    let loop_at = 0xE000 + u16::try_from(program.len()).unwrap();
    let [low, high] = loop_at.to_le_bytes();
    program.extend_from_slice(&[0xAD, 0x00, 0x03, 0x8D, 0x10, 0x20, 0x4C, low, high]);
    let last = 16 + 16 * 8 * 1024 - 8 * 1024;
    image[last..last + program.len()].copy_from_slice(&program);
    let mut core = zax_nes::NesCore::new();
    assert!(core.load_rom(&image, "vt.nes").success);
    let pixel_at = |core: &mut zax_nes::NesCore, mode: u8, x: usize| {
        core.bus_mut().write(0x0300, mode);
        core.run_frame(0);
        core.run_frame(0);
        core.run_frame(0);
        core.pixel_frame_with_mask()[100 * 256 + x] & 0x3F
    };
    let pixel = |core: &mut zax_nes::NesCore, mode: u8| pixel_at(core, mode, 90);
    assert_eq!(0x21, pixel(&mut core, 0x00));
    assert!(core.ppu().vt_frame().is_none());
    assert_eq!(0x16, pixel(&mut core, 0x02));
    let shown = pixel(&mut core, 0x82);
    let twelve = (0x2A << 6) + 0x16;
    let frame = core.ppu().vt_frame().expect("a 12-bit frame");
    assert_eq!(
        zax_nes::ppu::VT_COLOR | zax_nes::ppu::vt03_rgb(twelve),
        frame[100 * 256 + 90]
    );
    assert_eq!(zax_nes::ppu::vt03_nearest_index(twelve), shown);
    // The sprite: 2 bpp, 4 bpp (`SP16EN`, planes 2-3 in bits 5-6), 16 pixels wide (`PIX16EN`,
    // the high set the right half).
    assert_eq!(
        [0x30, 0x21],
        [
            pixel_at(&mut core, 0x00, 100),
            pixel_at(&mut core, 0x00, 106)
        ]
    );
    assert_eq!(
        [0x1A, 0x21],
        [
            pixel_at(&mut core, 0x04, 100),
            pixel_at(&mut core, 0x04, 106)
        ]
    );
    assert_eq!(
        [0x30, 0x30],
        [
            pixel_at(&mut core, 0x05, 100),
            pixel_at(&mut core, 0x05, 106)
        ]
    );
}

/// NES20DB step 7d: the VT369's enhanced mode (`NintendulatorNRS` `PPU_VT369::RunNoSkipEnhanced`,
/// `ProcessSpritesEnhanced`, `GetPalIndex`): `$201E` D3 on, 4 bpp tiles read linearly from the
/// PRG ROM (`$201C` = 1: 32 bytes a tile, two pixels a byte, low nibble first), a 1024-byte
/// palette written at `$3C00-$3FFF` with an RGB 5-5-5 colour in two bytes, and a sprite whose
/// code is its pattern's | `$100`.
#[cfg(feature = "board-256")]
#[test]
fn nes20db_vt369_enhanced_mode_draws_rgb555_tiles_and_sprites() {
    let rom = MapperRom::new(256).prg(16).submapper(0);
    let mut image = rom.image();
    image[7] |= 0x03; // Extended console type,
    image[13] = 0x0A; // VT369.
                      // Tile 1 at PRG offset 32: every byte $21, pixels 1, 2, 1, 2...
    image[16 + 32..16 + 64].fill(0x21);
    let mut program = vec![
        0xA9, 0x20, 0x8D, 0x06, 0x20, 0xA9, 0x00, 0x8D, 0x06, 0x20, // $2006 = $2000
        0xA9, 0x01, 0xA0, 0x03, 0xA2, 0x00, // 768 tiles 1
        0x8D, 0x07, 0x20, 0xCA, 0xD0, 0xFA, 0x88, 0xD0, 0xF5, //
        0xA2, 0xC0, 0x8D, 0x07, 0x20, 0xCA, 0xD0, 0xFA, // 192 more
        0xA9, 0x00, 0xA2, 0x40, 0x8D, 0x07, 0x20, 0xCA, 0xD0, 0xFA, // 64 attributes 0
        0xA9, 0x08, 0x8D, 0x1E, 0x20, // $201E: enhanced
        0xA9, 0x01, 0x8D, 0x1C, 0x20, // $201C: 4 bpp
        0xA9, 0x3C, 0x8D, 0x06, 0x20, 0xA9, 0x02, 0x8D, 0x06, 0x20, // $3C02: colour 1
        0xA9, 0x00, 0x8D, 0x07, 0x20, 0xA9, 0x7C, 0x8D, 0x07, 0x20, // red
        0xA9, 0x1F, 0x8D, 0x07, 0x20, 0xA9, 0x00, 0x8D, 0x07, 0x20, // colour 2 blue
        0xA9, 0x3E, 0x8D, 0x06, 0x20, 0xA9, 0x02, 0x8D, 0x06, 0x20, // $3E02: colour $101
        0xA9, 0xE0, 0x8D, 0x07, 0x20, 0xA9, 0x03, 0x8D, 0x07, 0x20, // green
        0xA9, 0x00, 0x8D, 0x06, 0x20, 0x8D, 0x06, 0x20, 0x8D, 0x00,
        0x20, // $2006 = 0, $2000 = 0
        0xA9, 0x00, 0x8D, 0x03, 0x20, // OAM: sprite 0 at (40, 100), tile 1
        0xA9, 0x63, 0x8D, 0x04, 0x20, 0xA9, 0x01, 0x8D, 0x04, 0x20, //
        0xA9, 0x00, 0x8D, 0x04, 0x20, 0xA9, 0x28, 0x8D, 0x04, 0x20, //
        0xA9, 0xFF, 0xA2, 0xFC, 0x8D, 0x04, 0x20, 0xCA, 0xD0, 0xFA, // the rest off-screen
        0xA9, 0x1E, 0x8D, 0x01, 0x20, // background and sprites on
    ];
    let loop_at = 0xE000 + u16::try_from(program.len()).unwrap();
    let [low, high] = loop_at.to_le_bytes();
    program.extend_from_slice(&[0x4C, low, high]);
    let last = 16 + 16 * 8 * 1024 - 8 * 1024;
    image[last..last + program.len()].copy_from_slice(&program);
    let mut core = zax_nes::NesCore::new();
    assert!(core.load_rom(&image, "vt369.nes").success);
    for _ in 0..3 {
        core.run_frame(0);
    }
    let frame = core.ppu().vt_frame().expect("an RGB 5-5-5 frame");
    let rgb = |x: usize| frame[100 * 256 + x] & 0x00FF_FFFF;
    assert_eq!([0xFF_0000, 0x00_00FF], [rgb(16), rgb(17)]);
    assert_eq!(0x00_FF00, rgb(40));
    assert_eq!(zax_nes::ppu::vt369_rgb(0x03E0), 0x00_FF00);
}
