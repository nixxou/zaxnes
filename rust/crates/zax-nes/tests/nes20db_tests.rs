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
