//! Lot NES20DB step 8: the mapper numbers the NES 2.0 header database uses that this build did not
//! run, one test per board at least, each after NintendulatorNRS's own file for the number.

#![allow(clippy::unwrap_used)]

mod common;

#[allow(unused_imports)]
use common::mapper_fixture::{MapperMachine, MapperRom};
#[allow(unused_imports)]
use zax_nes::NametableMirroring::{
    Horizontal as H, SingleScreenA as S0, SingleScreenB as S1, Vertical as V,
};

/// Writes `value` to CHR address 0 and answers what it reads back.
#[allow(dead_code)]
fn chr_ram_takes(core: &mut zax_nes::NesCore, value: u8) -> u8 {
    core.cartridge_mut().unwrap().ppu_write(0x0000, value);
    core.chr_bank(0x0000)
}

/// `mapper239.cpp`: A2 the 32 KiB mode, A4 the mirroring, the address the banks.
#[cfg(feature = "board-239")]
#[test]
fn nes20db_239_banks_on_the_address() {
    let mut core = MapperRom::new(239).prg(128).chr(256).load();
    core.mapper_write(0x8014, 0);
    assert_eq!([40, 41, 42, 43], core.prg_windows());
    assert_eq!(160, core.chr_bank(0));
    assert_eq!(H, core.mirroring());
}

/// `mapper277.cpp`: starts in its 32 KiB mode, D0 the 16 KiB one, D5 locks the latch.
#[cfg(feature = "board-277")]
#[test]
fn nes20db_277_locks_on_d5() {
    let mut core = MapperRom::new(277).prg(64).chr(0).load();
    assert_eq!([16, 17, 18, 19], core.prg_windows());
    core.mapper_write(0x8000, 0x09);
    assert_eq!([18, 19, 18, 19], core.prg_windows());
    assert_eq!(V, core.mirroring());
    core.mapper_write(0x8000, 0x3B);
    assert_eq!([54, 55, 54, 55], core.prg_windows());
    core.mapper_write(0x8000, 0x09);
    assert_eq!([54, 55, 54, 55], core.prg_windows());
}

/// `mapper280.cpp`: A7 the NROM modes, which protect CHR-RAM.
#[cfg(feature = "board-280")]
#[test]
fn nes20db_280_protects_chr_ram_in_its_nrom_modes() {
    let mut core = MapperRom::new(280).prg(64).chr(0).load();
    assert_eq!(0x11, chr_ram_takes(&mut core, 0x11));
    core.mapper_write(0x8089, 0);
    assert_eq!([4, 5, 6, 7], core.prg_windows());
    assert_eq!(0x11, chr_ram_takes(&mut core, 0x22));
    assert_eq!(V, core.mirroring());
}

/// `mapper294.cpp`: `$4100` the outer bank, the latch the inner one.
#[cfg(feature = "board-294")]
#[test]
fn nes20db_294_has_an_outer_register_at_4100() {
    let mut core = MapperRom::new(294).prg(64).chr(0).load();
    core.mapper_write(0x4100, 0x01);
    assert_eq!([16, 17, 30, 31], core.prg_windows());
    core.mapper_write(0x8000, 0x03);
    assert_eq!([22, 23, 30, 31], core.prg_windows());
}

/// `mapper363.cpp`: the address latches on a rising edge of A4 only.
#[cfg(feature = "board-363")]
#[test]
fn nes20db_363_latches_the_address_on_a4_rising() {
    let mut core = MapperRom::new(363).prg(64).chr(0).load();
    core.mapper_write(0x8010, 5);
    assert_eq!([10, 11, 14, 15], core.prg_windows());
    core.mapper_write(0x8000, 2);
    assert_eq!([4, 5, 14, 15], core.prg_windows());
    assert_eq!(V, core.mirroring());
}

/// `mapper378.cpp`: an AND bus conflict; D5 the UNROM mode.
#[cfg(feature = "board-378")]
#[test]
fn nes20db_378_has_bus_conflicts() {
    let mut core = MapperRom::new(378).prg(64).chr(0).prg_bank_all_ones(3).load();
    core.mapper_write(0xE000, 0x25);
    assert_eq!([52, 53, 62, 63], core.prg_windows());
    assert_eq!(H, core.mirroring());
    let mut conflict = MapperRom::new(378).prg(64).chr(0).load();
    // The ROM's byte there is 3: 0x25 & 3 = 1, the second 32 KiB bank.
    conflict.mapper_write(0xE000, 0x25);
    assert_eq!([4, 5, 6, 7], conflict.prg_windows());
}

/// `mapper379.cpp`: D0-D1 the 32 KiB bank, D2-D7 the CHR bank.
#[cfg(feature = "board-379")]
#[test]
fn nes20db_379_is_a_gnrom() {
    let mut core = MapperRom::new(379).prg(16).chr(32).load();
    core.mapper_write(0x8000, 0x0E);
    assert_eq!([8, 9, 10, 11], core.prg_windows());
    assert_eq!(24, core.chr_bank(0));
}

/// `mapper402.cpp`: A11 maps ROM at `$6000`, A10 clear protects CHR-RAM.
#[cfg(feature = "board-402")]
#[test]
fn nes20db_402_maps_rom_at_6000() {
    let mut core = MapperRom::new(402).prg(16).chr(0).load();
    core.mapper_write(0x8843, 0);
    assert_eq!([6, 7, 6, 7], core.prg_windows());
    assert_eq!(7, core.read_memory(0x6100));
    assert_eq!(V, core.mirroring());
    assert_eq!(0, chr_ram_takes(&mut core, 0x22));
}

/// `mapper435.cpp`: A9 the NROM modes.
#[cfg(feature = "board-435")]
#[test]
fn nes20db_435_nrom_mode() {
    let mut core = MapperRom::new(435).prg(32).chr(0).load();
    core.mapper_write(0x8215, 0);
    assert_eq!([10, 11, 10, 11], core.prg_windows());
    assert_eq!(V, core.mirroring());
}

/// `mapper439.cpp`: `$6000`/`$6001` the outer bank and the mask of the latch.
#[cfg(feature = "board-439")]
#[test]
fn nes20db_439_masks_its_latch() {
    let mut core = MapperRom::new(439).prg(64).chr(0).load();
    core.mapper_write(0x6000, 0x10);
    core.mapper_write(0x6001, 0x70);
    core.mapper_write(0x8000, 0x03);
    assert_eq!([22, 23, 30, 31], core.prg_windows());
    assert_eq!(0, core.read_memory(0x6000));
}

/// `mapper449.cpp`: A7 the NROM modes.
#[cfg(feature = "board-449")]
#[test]
fn nes20db_449_nrom_mode() {
    let mut core = MapperRom::new(449).prg(32).chr(0).load();
    core.mapper_write(0x8084, 0);
    assert_eq!([2, 3, 2, 3], core.prg_windows());
    assert_eq!(V, core.mirroring());
}

/// `mapper453.cpp`: D6 the 32 KiB mode with one screen; D5-D7 stay once set.
#[cfg(feature = "board-453")]
#[test]
fn nes20db_453_keeps_its_high_bits() {
    let mut core = MapperRom::new(453).prg(64).chr(0).load();
    core.mapper_write(0x8000, 0x45);
    assert_eq!([52, 53, 54, 55], core.prg_windows());
    assert_eq!(S1, core.mirroring());
    core.mapper_write(0x8000, 0x00);
    assert_eq!([32, 33, 34, 35], core.prg_windows());
    let _ = S0;
}

/// `mapper454.cpp`: A8 the UNROM mode, whose writes take D0-D2 alone.
#[cfg(feature = "board-454")]
#[test]
fn nes20db_454_unrom_mode() {
    let mut core = MapperRom::new(454).prg(64).chr(0).load();
    core.mapper_write(0x8108, 0);
    assert_eq!([0, 1, 14, 15], core.prg_windows());
    core.mapper_write(0x8000, 0x0B);
    assert_eq!([6, 7, 14, 15], core.prg_windows());
}

/// `mapper459.cpp`: A2 the 32 KiB mode, A5 and up the PRG bank.
#[cfg(feature = "board-459")]
#[test]
fn nes20db_459_banks_on_the_address() {
    let mut core = MapperRom::new(459).prg(64).chr(128).load();
    core.mapper_write(0x8045, 0);
    assert_eq!([8, 9, 10, 11], core.prg_windows());
    assert_eq!(8, core.chr_bank(0));
}

/// `mapper462.cpp`: `$A000-$BFFF` the outer bank, D6 its 32 KiB mode.
#[cfg(feature = "board-462")]
#[test]
fn nes20db_462_outer_bank_at_a000() {
    let mut core = MapperRom::new(462).prg(64).chr(0).load();
    core.mapper_write(0xA000, 0x20);
    core.mapper_write(0x8000, 0x02);
    assert_eq!([20, 21, 30, 31], core.prg_windows());
    assert_eq!(H, core.mirroring());
}

/// `mapper464.cpp`: A6 the 32 KiB mode, A7 and up the bank, A0-A4 CHR.
#[cfg(feature = "board-464")]
#[test]
fn nes20db_464_banks_on_the_address() {
    let mut core = MapperRom::new(464).prg(64).chr(64).load();
    core.mapper_write(0x8165, 0);
    assert_eq!([4, 5, 6, 7], core.prg_windows());
    assert_eq!(40, core.chr_bank(0));
    assert_eq!(H, core.mirroring());
}

/// `mapper465.cpp`: in the UNROM mode (A9) the writes take the data, the address kept.
#[cfg(feature = "board-465")]
#[test]
fn nes20db_465_unrom_mode() {
    let mut core = MapperRom::new(465).prg(64).chr(0).load();
    core.mapper_write(0x8208, 0);
    assert_eq!([4, 5, 14, 15], core.prg_windows());
    core.mapper_write(0x8000, 0x03);
    assert_eq!([6, 7, 14, 15], core.prg_windows());
}

/// `mapper466.cpp`: `$5000`/`$5800` hold their address's low byte.
#[cfg(feature = "board-466")]
#[test]
fn nes20db_466_address_registers() {
    let mut core = MapperRom::new(466).prg(64).chr(0).load();
    core.mapper_write(0x5052, 0);
    assert_eq!([8, 9, 8, 9], core.prg_windows());
    assert_eq!(V, core.mirroring());
}

/// `mapper470.cpp`: `$5000` the outer bank, D4 the screen.
#[cfg(feature = "board-470")]
#[test]
fn nes20db_470_outer_bank_at_5000() {
    let mut core = MapperRom::new(470).prg(128).chr(0).load();
    core.mapper_write(0x5000, 0x01);
    core.mapper_write(0x8000, 0x12);
    assert_eq!([40, 41, 42, 43], core.prg_windows());
    assert_eq!(S1, core.mirroring());
}

/// `mapper477.cpp`: D1-D3 the UNROM-like mode with `$8000` fixed to the last bank.
#[cfg(feature = "board-477")]
#[test]
fn nes20db_477_modes() {
    let mut core = MapperRom::new(477).prg(64).chr(256).prg_bank_all_ones(3).load();
    core.mapper_write(0xE000, 0x06);
    assert_eq!([62, 63, 12, 13], core.prg_windows());
}

/// `mapper482.cpp`: D7 the 16 KiB mode, D6 the mirroring.
#[cfg(feature = "board-482")]
#[test]
fn nes20db_482_modes() {
    let mut core = MapperRom::new(482).prg(64).chr(0).load();
    core.mapper_write(0x8000, 0xC5);
    assert_eq!([10, 11, 10, 11], core.prg_windows());
    assert_eq!(H, core.mirroring());
}

/// `mapper485.cpp`: `$5000` the outer bank, D6-D7 four mirrorings.
#[cfg(feature = "board-485")]
#[test]
fn nes20db_485_outer_bank_and_mirrorings() {
    let mut core = MapperRom::new(485).prg(256).chr(0).load();
    core.mapper_write(0x5000, 0x01);
    core.mapper_write(0x8000, 0xE3);
    assert_eq!([70, 71, 70, 71], core.prg_windows());
    assert_eq!(S1, core.mirroring());
}

/// `mapper488.cpp`: A2 the 32 KiB mode.
#[cfg(feature = "board-488")]
#[test]
fn nes20db_488_banks_on_the_address() {
    let mut core = MapperRom::new(488).prg(64).chr(64).load();
    core.mapper_write(0x8006, 0);
    assert_eq!([24, 25, 26, 27], core.prg_windows());
}

/// `mapper489.cpp`: a value of 2 in D0-D4 is the 32 KiB mode.
#[cfg(feature = "board-489")]
#[test]
fn nes20db_489_modes() {
    let mut core = MapperRom::new(489).prg(64).chr(64).load();
    core.mapper_write(0x8000, 0x42);
    assert_eq!([4, 5, 6, 7], core.prg_windows());
    assert_eq!(V, core.mirroring());
    core.mapper_write(0x8000, 0x83);
    assert_eq!([6, 7, 6, 7], core.prg_windows());
    assert_eq!(H, core.mirroring());
}

/// `mapper491.cpp`: the address the PRG and mirroring, the data CHR.
#[cfg(feature = "board-491")]
#[test]
fn nes20db_491_address_and_data() {
    let mut core = MapperRom::new(491).prg(64).chr(64).load();
    core.mapper_write(0x801B, 0x05);
    assert_eq!([54, 55, 54, 55], core.prg_windows());
    assert_eq!(40, core.chr_bank(0));
    assert_eq!(H, core.mirroring());
}

/// `mapper492.cpp`.
#[cfg(feature = "board-492")]
#[test]
fn nes20db_492_banks_on_the_address() {
    let mut core = MapperRom::new(492).prg(16).chr(128).load();
    core.mapper_write(0x8037, 0);
    assert_eq!([12, 13, 14, 15], core.prg_windows());
    assert_eq!(120, core.chr_bank(0));
}

/// `mapper493.cpp`: `$6000` the outer bank; bus conflicts.
#[cfg(feature = "board-493")]
#[test]
fn nes20db_493_outer_bank_at_6000() {
    let mut core = MapperRom::new(493).prg(32).chr(128).prg_bank_all_ones(3).load();
    core.mapper_write(0x6000, 0x01);
    assert_eq!([8, 9, 10, 11], core.prg_windows());
    assert_eq!(64, core.chr_bank(0));
}
