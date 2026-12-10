//! Lot NES20DB step 6: the submappers the NES 2.0 header database uses that this build did not
//! read, one test per board variant, each after NintendulatorNRS's own code for the number.

#![allow(clippy::unwrap_used)]

mod common;

#[allow(unused_imports)]
use common::mapper_fixture::{MapperMachine, MapperRom};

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
        let core = MapperRom::new(268).prg(64).chr(0).submapper(submapper).load();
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
        let mut core = MapperRom::new(242).prg(4).chr(0).submapper(submapper).load();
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
