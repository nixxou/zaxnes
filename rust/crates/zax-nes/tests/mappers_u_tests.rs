//! Lot MAPPERS-U (owner request, 2026-12-19): the boards NintendulatorNRS runs that no known dump
//! uses, written from its files alone and flagged untested (`Cartridge::is_untested`). Each test
//! takes its expected banks from the NintendulatorNRS file it names; with no dump, these tests are
//! the only check the boards have.

#![allow(clippy::unwrap_used)]

mod common;

#[allow(unused_imports)]
use common::mapper_fixture::{MapperMachine, MapperRom};
#[allow(unused_imports)]
use zax_nes::NametableMirroring::{Horizontal as H, Vertical as V};

/// The ten numbers are supported and flagged untested; 761 (preliminary even in
/// NintendulatorNRS, a copier with a floppy drive and a BIOS) is left out.
#[test]
fn mappers_u_the_untested_boards_are_supported_and_flagged() {
    for mapper in [135, 630, 631, 632, 633, 634, 635, 638, 639, 640] {
        assert!(zax_nes::cartridges::Cartridge::is_supported(mapper), "{mapper}");
        assert!(zax_nes::cartridges::Cartridge::is_untested(mapper), "{mapper}");
    }
    assert!(!zax_nes::cartridges::Cartridge::is_untested(4));
    assert!(!zax_nes::cartridges::Cartridge::is_supported(761));
}

/// `mapper141.cpp`, which NintendulatorNRS also runs 135 on: the 8259A, `$4100` the index and
/// `$4101` the data, register 5 the 32 KiB PRG bank.
#[cfg(feature = "board-135")]
#[test]
fn mappers_u_135_is_the_8259a() {
    let mut core = MapperRom::new(135).prg(16).chr(64).load();
    core.mapper_write(0x4100, 5);
    core.mapper_write(0x4101, 2);
    assert_eq!([8, 9, 10, 11], core.prg_windows());
}

/// `mapper630.cpp`: a `$6000-$7FFF` write's address the outer bank (128 KiB of PRG, 128 KiB of
/// CHR), D3 a 32 KiB mode.
#[cfg(feature = "board-630")]
#[test]
fn mappers_u_630_takes_the_outer_bank_from_the_address() {
    let mut core = MapperRom::new(630).prg(64).chr(256).load();
    assert_eq!([0, 1, 14, 15], core.prg_windows());
    // D0 falls under the AND mask (`reg << 3` under 0x0F): no change.
    core.mapper_write(0x6001, 0);
    assert_eq!([0, 1, 14, 15], core.prg_windows());
    core.mapper_write(0x6002, 0);
    assert_eq!([16, 17, 30, 31], core.prg_windows());
    assert_eq!(128, core.chr_bank(0));
    core.mapper_write(0x600A, 0);
    assert_eq!([16, 17, 18, 19], core.prg_windows());
}

/// `mapper631.cpp`: the `$6000-$7FFF` write's data the outer banks.
#[cfg(feature = "board-631")]
#[test]
fn mappers_u_631_takes_the_outer_bank_from_the_data() {
    let mut core = MapperRom::new(631).prg(64).chr(512).load();
    core.mapper_write(0x6000, 0x40);
    assert_eq!([16, 17, 30, 31], core.prg_windows());
    core.mapper_write(0x6000, 0x03);
    assert_eq!([0, 1, 14, 15], core.prg_windows());
    // CHR OR 0x180: 1 KiB bank 384, whose fill byte is 384 & 0xFF.
    assert_eq!(128, core.chr_bank(0));
}

/// `mapper632.cpp`: the address latches on a rising edge of A6 only.
#[cfg(feature = "board-632")]
#[test]
fn mappers_u_632_latches_the_address_on_a6_rising() {
    let mut core = MapperRom::new(632).prg(64).chr(0).load();
    core.mapper_write(0x8058, 3);
    assert_eq!([22, 23, 30, 31], core.prg_windows());
    // A6 already set: the address stays, the data moves.
    core.mapper_write(0x8048, 1);
    assert_eq!([18, 19, 30, 31], core.prg_windows());
}

/// `mapper633.cpp`: an AND bus conflict; D5-D4 set, D2 clear and D1 set halve the inner bank.
#[cfg(feature = "board-633")]
#[test]
fn mappers_u_633_has_bus_conflicts() {
    let mut core = MapperRom::new(633).prg(32).chr(0).prg_bank_all_ones(14).load();
    core.mapper_write(0xC000, 0x3A);
    assert_eq!([20, 21, 22, 23], core.prg_windows());
    assert_eq!(H, core.mirroring());
    // `$C000` now reads bank 22's byte, 0x16: 0x0B & 0x16 = 0x02.
    core.mapper_write(0xC000, 0x0B);
    // Bank 14 is the one filled with $FF.
    assert_eq!([4, 5, 255, 15], core.prg_windows());
    assert_eq!(V, core.mirroring());
}

/// `mapper634.cpp`: starts in its 32 KiB mode (`data = 0x80`); D7 clear the 16 KiB one.
#[cfg(feature = "board-634")]
#[test]
fn mappers_u_634_starts_in_its_32k_mode() {
    let mut core = MapperRom::new(634).prg(8).chr(64).load();
    assert_eq!([0, 1, 2, 3], core.prg_windows());
    core.mapper_write(0x8000, 0x35);
    assert_eq!([6, 7, 6, 7], core.prg_windows());
    assert_eq!(40, core.chr_bank(0));
}

/// `mapper635.cpp`: the `$6000` write's address the game slot until D0 locks it; slot 2 is the
/// 256 KiB game, whose fixed banks are its second half.
#[cfg(feature = "board-635")]
#[test]
fn mappers_u_635_locks_its_slot_on_d0() {
    let mut core = MapperRom::new(635).prg(256).chr(512).load();
    assert_eq!([0, 1, 14, 15], core.prg_windows());
    core.mapper_write(0x6004, 0);
    assert_eq!([32, 33, 126, 127], core.prg_windows());
    core.mapper_write(0x6011, 0);
    assert_eq!([128, 129, 142, 143], core.prg_windows());
    core.mapper_write(0x6004, 0);
    assert_eq!([128, 129, 142, 143], core.prg_windows());
}

/// `mapper638.cpp`: the `$6000-$7FFF` write's address the 32 KiB PRG bank and the outer CHR bank
/// of an MMC1.
#[cfg(feature = "board-638")]
#[test]
fn mappers_u_638_banks_on_the_6000_address() {
    let mut core = MapperRom::new(638).prg(32).chr(256).load();
    core.mapper_write(0x6003, 0);
    assert_eq!([12, 13, 14, 15], core.prg_windows());
    assert_eq!(96, core.chr_bank(0));
}

/// `mapper639.cpp`: the address latches on a rising edge of A5; its A2 the mirroring.
#[cfg(feature = "board-639")]
#[test]
fn mappers_u_639_latches_the_address_on_a5_rising() {
    let mut core = MapperRom::new(639).prg(16).chr(64).load();
    core.mapper_write(0x8024, 0x21);
    assert_eq!([8, 9, 10, 11], core.prg_windows());
    assert_eq!(8, core.chr_bank(0));
    assert_eq!(H, core.mirroring());
    core.mapper_write(0x8000, 0x13);
    assert_eq!([4, 5, 6, 7], core.prg_windows());
    assert_eq!(24, core.chr_bank(0));
}

/// `mapper640.cpp`: `$8000`/`$8100` the bank and the mode, `$C000` the bank's low bits, four bytes
/// of RAM at `$5000`.
#[cfg(feature = "board-640")]
#[test]
fn mappers_u_640_modes_and_scratch_ram() {
    let mut core = MapperRom::new(640).prg(32).chr(0).load();
    core.mapper_write(0x8000, 5);
    assert_eq!([10, 11, 14, 15], core.prg_windows());
    core.mapper_write(0x8100, 0x08);
    assert_eq!([8, 9, 10, 11], core.prg_windows());
    core.mapper_write(0x8100, 0x0D);
    assert_eq!([10, 11, 10, 11], core.prg_windows());
    assert_eq!(H, core.mirroring());
    core.mapper_write(0xC000, 0x02);
    assert_eq!([4, 5, 4, 5], core.prg_windows());
    core.mapper_write(0x5001, 0x5A);
    assert_eq!(0x5A, core.read_memory(0x5001));
}
