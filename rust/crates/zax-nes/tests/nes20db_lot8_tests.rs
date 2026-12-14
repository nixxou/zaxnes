//! Lot NES20DB step 8: the mapper numbers the NES 2.0 header database uses that this build did not
//! run, one test per board at least, each after NintendulatorNRS's own file for the number.

#![allow(clippy::unwrap_used)]

mod common;

#[allow(unused_imports)]
use common::mapper_fixture::{MapperMachine, MapperRom};
#[allow(unused_imports)]
use zax_nes::cartridges::ChrFetch;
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
    let mut core = MapperRom::new(378)
        .prg(64)
        .chr(0)
        .prg_bank_all_ones(3)
        .load();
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
    let mut core = MapperRom::new(477)
        .prg(64)
        .chr(256)
        .prg_bank_all_ones(3)
        .load();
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
    let mut core = MapperRom::new(493)
        .prg(32)
        .chr(128)
        .prg_bank_all_ones(3)
        .load();
    core.mapper_write(0x6000, 0x01);
    assert_eq!([8, 9, 10, 11], core.prg_windows());
    assert_eq!(64, core.chr_bank(0));
}

/// `mapper494.cpp`: A8 the NROM modes, CHR from A5-A7 and A4.
#[cfg(feature = "board-494")]
#[test]
fn nes20db_494_modes() {
    let mut core = MapperRom::new(494).prg(64).chr(128).load();
    core.mapper_write(0x8118, 0);
    assert_eq!([12, 13, 14, 15], core.prg_windows());
    assert_eq!(64, core.chr_bank(0));
}

/// `mapper500.cpp`: `$6000` the outer bank, `$6001` D7 locks it.
#[cfg(feature = "board-500")]
#[test]
fn nes20db_500_locks_its_registers() {
    let mut core = MapperRom::new(500).prg(64).chr(0).load();
    core.mapper_write(0x6000, 0x01);
    core.mapper_write(0x6001, 0x81);
    core.mapper_write(0x6000, 0x02);
    core.mapper_write(0x8000, 0x02);
    assert_eq!([20, 21, 30, 31], core.prg_windows());
    assert_eq!(V, core.mirroring());
}

/// `mapper501.cpp`: 32 KiB banks added to `$6000 << 2`.
#[cfg(feature = "board-501")]
#[test]
fn nes20db_501_adds_its_banks() {
    let mut core = MapperRom::new(501).prg(64).chr(0).load();
    core.mapper_write(0x6000, 0x01);
    core.mapper_write(0x8000, 0x13);
    assert_eq!([28, 29, 30, 31], core.prg_windows());
    assert_eq!(S1, core.mirroring());
}

/// `mapper502.cpp`: `$6001` D4-D5 the inner size.
#[cfg(feature = "board-502")]
#[test]
fn nes20db_502_inner_size() {
    let mut core = MapperRom::new(502).prg(64).chr(0).load();
    core.mapper_write(0x6001, 0x10);
    core.mapper_write(0x8000, 0x0B);
    assert_eq!([22, 23, 30, 31], core.prg_windows());
}

/// `mapper573.cpp`: A1 the UOROM mode.
#[cfg(feature = "board-573")]
#[test]
fn nes20db_573_uorom_mode() {
    let mut core = MapperRom::new(573).prg(16).chr(0).load();
    core.mapper_write(0x8002, 0x05);
    assert_eq!([10, 11, 30 % 16, 31 % 16], core.prg_windows());
}

/// `mapper574.cpp`: A6 the 32 KiB mode with eight data banks.
#[cfg(feature = "board-574")]
#[test]
fn nes20db_574_modes() {
    let mut core = MapperRom::new(574).prg(128).chr(0).load();
    core.mapper_write(0x8040, 0x13);
    assert_eq!([76, 77, 78, 79], core.prg_windows());
    assert_eq!(S1, core.mirroring());
}

/// `mapper575.cpp`.
#[cfg(feature = "board-575")]
#[test]
fn nes20db_575_modes() {
    let mut core = MapperRom::new(575).prg(32).chr(0).load();
    core.mapper_write(0x800E, 0);
    assert_eq!([28, 29, 30, 31], core.prg_windows());
    assert_eq!(H, core.mirroring());
}

/// `mapper576.cpp`.
#[cfg(feature = "board-576")]
#[test]
fn nes20db_576_modes() {
    let mut core = MapperRom::new(576).prg(64).chr(0).load();
    core.mapper_write(0x8130, 0);
    assert_eq!([38, 39, 38, 39], core.prg_windows());
}

/// `mapper577.cpp`.
#[cfg(feature = "board-577")]
#[test]
fn nes20db_577_banks() {
    let mut core = MapperRom::new(577).prg(64).chr(64).load();
    core.mapper_write(0x8006, 0);
    assert_eq!([12, 13, 12, 13], core.prg_windows());
    assert_eq!(24, core.chr_bank(0));
}

/// `mapper579.cpp`: A7 protects CHR-RAM.
#[cfg(feature = "board-579")]
#[test]
fn nes20db_579_protects_chr_ram() {
    let mut core = MapperRom::new(579).prg(64).chr(0).load();
    core.mapper_write(0x8089, 0);
    assert_eq!([4, 5, 6, 7], core.prg_windows());
    assert_eq!(0, chr_ram_takes(&mut core, 0x22));
}

/// `mapper580.cpp`.
#[cfg(feature = "board-580")]
#[test]
fn nes20db_580_modes() {
    let mut core = MapperRom::new(580).prg(64).chr(64).load();
    core.mapper_write(0x8021, 0);
    assert_eq!([4, 5, 6, 7], core.prg_windows());
}

/// `mapper581.cpp`: A5 the 32 KiB mode, which protects CHR-RAM.
#[cfg(feature = "board-581")]
#[test]
fn nes20db_581_modes() {
    let mut core = MapperRom::new(581).prg(64).chr(0).load();
    core.mapper_write(0x8024, 0);
    assert_eq!([8, 9, 10, 11], core.prg_windows());
    assert_eq!(0, chr_ram_takes(&mut core, 0x22));
}

/// `mapper583.cpp`: the address on a rising edge of A7.
#[cfg(feature = "board-583")]
#[test]
fn nes20db_583_rising_a7() {
    let mut core = MapperRom::new(583).prg(64).chr(0).load();
    core.mapper_write(0x8090, 0x02);
    assert_eq!([0x24, 0x25, 0x2E, 0x2F], core.prg_windows());
}

/// `mapper585.cpp`.
#[cfg(feature = "board-585")]
#[test]
fn nes20db_585_modes() {
    let mut core = MapperRom::new(585).prg(64).chr(64).load();
    core.mapper_write(0x8009, 0);
    assert_eq!([8, 9, 10, 11], core.prg_windows());
    assert_eq!(H, core.mirroring());
}

/// `mapper586.cpp`.
#[cfg(feature = "board-586")]
#[test]
fn nes20db_586_modes() {
    let mut core = MapperRom::new(586).prg(64).chr(64).load();
    core.mapper_write(0x800A, 0);
    assert_eq!([20, 21, 20, 21], core.prg_windows());
    assert_eq!(V, core.mirroring());
}

/// `mapper587.cpp`: a register first, then the latch once its D7 is set.
#[cfg(feature = "board-587")]
#[test]
fn nes20db_587_register_then_latch() {
    let mut core = MapperRom::new(587).prg(64).chr(0).load();
    core.mapper_write(0x8000, 0x88);
    core.mapper_write(0x8000, 0x02);
    assert_eq!([24, 25, 26, 27], core.prg_windows());
}

/// `mapper589.cpp`: the address on a falling edge of D3.
#[cfg(feature = "board-589")]
#[test]
fn nes20db_589_falling_d3() {
    let mut core = MapperRom::new(589).prg(64).chr(0).load();
    assert_eq!([32, 33, 32, 33], core.prg_windows());
    core.mapper_write(0x8000, 0x08);
    core.mapper_write(0x8022, 0x03);
    assert_eq!([6, 7, 14, 15], core.prg_windows());
}

/// `mapper590.cpp`: bus conflicts.
#[cfg(feature = "board-590")]
#[test]
fn nes20db_590_bus_conflicts() {
    let mut core = MapperRom::new(590)
        .prg(64)
        .chr(64)
        .prg_bank_all_ones(1)
        .load();
    core.mapper_write(0xE000, 0x0A);
    assert_eq!([20, 21, 22, 23], core.prg_windows());
}

/// `mapper591.cpp`.
#[cfg(feature = "board-591")]
#[test]
fn nes20db_591_modes() {
    let mut core = MapperRom::new(591).prg(64).chr(64).load();
    core.mapper_write(0x800C, 0);
    assert_eq!([12, 13, 14, 15], core.prg_windows());
    assert_eq!(V, core.mirroring());
}

/// `mapper592.cpp`: submapper 1 has 32 KiB banks.
#[cfg(feature = "board-592")]
#[test]
fn nes20db_592_submappers() {
    let mut core = MapperRom::new(592)
        .prg(64)
        .chr(64)
        .submapper(1)
        .prg_bank_all_ones(0)
        .load();
    core.mapper_write(0x8000, 0x02);
    assert_eq!([8, 9, 10, 11], core.prg_windows());
    let mut other = MapperRom::new(592)
        .prg(64)
        .chr(64)
        .prg_bank_all_ones(0)
        .load();
    other.mapper_write(0x8000, 0x0A);
    assert_eq!([20, 21, 20, 21], other.prg_windows());
    assert_eq!(H, other.mirroring());
}

/// `mapper599.cpp`: the address locks once a write has A14 set.
#[cfg(feature = "board-599")]
#[test]
fn nes20db_599_locks_on_a14() {
    let mut core = MapperRom::new(599).prg(32).chr(0).load();
    core.mapper_write(0xC08C, 0);
    let before = core.prg_windows();
    core.mapper_write(0x8000, 0);
    assert_eq!(before, core.prg_windows());
}

/// `mapper606.cpp`: `$6000` the outer bank until its D4.
#[cfg(feature = "board-606")]
#[test]
fn nes20db_606_outer_bank() {
    let mut core = MapperRom::new(606).prg(64).chr(0).load();
    core.mapper_write(0x6000, 0x40);
    core.mapper_write(0x8000, 0x03);
    assert_eq!([22, 23, 30, 31], core.prg_windows());
}

/// `mapper607.cpp`: `$6000` the mode and bank.
#[cfg(feature = "board-607")]
#[test]
fn nes20db_607_modes() {
    let mut core = MapperRom::new(607).prg(64).chr(0).load();
    core.mapper_write(0x6000, 0x31);
    core.mapper_write(0x8000, 0x02);
    assert_eq!([20, 21, 30, 31], core.prg_windows());
    assert_eq!(H, core.mirroring());
}

/// `mapper608.cpp`: the address from `$FF08-$FF0F` only.
#[cfg(feature = "board-608")]
#[test]
fn nes20db_608_address_window() {
    let mut core = MapperRom::new(608).prg(64).chr(0).load();
    core.mapper_write(0x8009, 0x01);
    assert_eq!([2, 3, 14, 15], core.prg_windows());
    core.mapper_write(0xFF09, 0x01);
    assert_eq!([18, 19, 30, 31], core.prg_windows());
}

/// `mapper610.cpp`: `$5000` until its D5.
#[cfg(feature = "board-610")]
#[test]
fn nes20db_610_register() {
    let mut core = MapperRom::new(610).prg(64).chr(64).load();
    core.mapper_write(0x5000, 0x12);
    assert_eq!([8, 9, 8, 9], core.prg_windows());
}

/// `mapper611.cpp`.
#[cfg(feature = "board-611")]
#[test]
fn nes20db_611_modes() {
    let mut core = MapperRom::new(611).prg(64).chr(64).load();
    core.mapper_write(0x801C, 0);
    assert_eq!([12, 13, 14, 15], core.prg_windows());
}

/// `mapper612.cpp`: RESET moves to the next game.
#[cfg(feature = "board-612")]
#[test]
fn nes20db_612_reset_switches() {
    let mut core = MapperRom::new(612).prg(64).chr(0).load();
    assert_eq!([0, 1, 14, 15], core.prg_windows());
    core.soft_reset();
    assert_eq!([16, 17, 30, 31], core.prg_windows());
}

/// `mapper619.cpp`.
#[cfg(feature = "board-619")]
#[test]
fn nes20db_619_modes() {
    let mut core = MapperRom::new(619).prg(64).chr(64).load();
    core.mapper_write(0x9080, 0);
    assert_eq!([4, 5, 4, 5], core.prg_windows());
}

/// `mapper622.cpp`.
#[cfg(feature = "board-622")]
#[test]
fn nes20db_622_modes() {
    let mut core = MapperRom::new(622).prg(64).chr(128).load();
    core.mapper_write(0x8013, 0);
    assert_eq!([4, 5, 6, 7], core.prg_windows());
}

/// `mapper623.cpp`.
#[cfg(feature = "board-623")]
#[test]
fn nes20db_623_modes() {
    let mut core = MapperRom::new(623).prg(32).chr(0).load();
    core.mapper_write(0x5000, 0x08);
    core.mapper_write(0x8000, 0x03);
    assert_eq!([6, 7, 30, 31], core.prg_windows());
}

/// `mapper624.cpp`.
#[cfg(feature = "board-624")]
#[test]
fn nes20db_624_modes() {
    let mut core = MapperRom::new(624).prg(64).chr(64).load();
    core.mapper_write(0x8003, 0);
    assert_eq!([2, 3, 2, 3], core.prg_windows());
}

/// `mapper625.cpp`.
#[cfg(feature = "board-625")]
#[test]
fn nes20db_625_modes() {
    let mut core = MapperRom::new(625).prg(128).chr(0).load();
    core.mapper_write(0x8000, 0x22);
    assert_eq!([4, 5, 4, 5], core.prg_windows());
}

/// `mapper626.cpp`.
#[cfg(feature = "board-626")]
#[test]
fn nes20db_626_modes() {
    let mut core = MapperRom::new(626).prg(64).chr(0).load();
    core.mapper_write(0x8203, 0);
    assert_eq!([12, 13, 14, 15], core.prg_windows());
}

/// `mapper627.cpp`.
#[cfg(feature = "board-627")]
#[test]
fn nes20db_627_modes() {
    let mut core = MapperRom::new(627).prg(64).chr(256).load();
    core.mapper_write(0x8008, 0);
    assert_eq!([4, 5, 4, 5], core.prg_windows());
}

/// `mapper628.cpp`.
#[cfg(feature = "board-628")]
#[test]
fn nes20db_628_modes() {
    let mut core = MapperRom::new(628).prg(64).chr(64).load();
    core.mapper_write(0x8008, 0);
    assert_eq!([4, 5, 14, 15], core.prg_windows());
}

/// `mapper321.cpp`: `$6000` D3 a 32 KiB mode over the MMC3.
#[cfg(feature = "board-321")]
#[test]
fn nes20db_321_nrom_mode() {
    let mut core = MapperRom::new(321).prg(64).chr(256).load();
    core.mapper_write(0x6000, 0x0C);
    assert_eq!([16, 17, 18, 19], core.prg_windows());
}

/// `mapper364.cpp`: D5 halves the inner bank, D6 the outer PRG bank.
#[cfg(feature = "board-364")]
#[test]
fn nes20db_364_outer_bank() {
    let mut core = MapperRom::new(364).prg(64).chr(256).load();
    core.mapper_write(0x6000, 0x60);
    assert_eq!([32, 33, 46, 47], core.prg_windows());
}

/// `mapper367.cpp`: the register is the address's low byte.
#[cfg(feature = "board-367")]
#[test]
fn nes20db_367_address_register() {
    let mut core = MapperRom::new(367).prg(64).chr(256).load();
    core.mapper_write(0x6012, 0);
    assert_eq!([32, 33, 46, 47], core.prg_windows());
}

/// `mapper373.cpp`: four registers written in turn.
#[cfg(feature = "board-373")]
#[test]
fn nes20db_373_four_registers() {
    let mut core = MapperRom::new(373).prg(64).chr(256).load();
    for value in [0x00, 0x10, 0x0F, 0x30] {
        core.mapper_write(0x6000, value);
    }
    assert_eq!([16, 17, 30, 31], core.prg_windows());
}

/// `mapper376.cpp`: `$6000` D7 the NROM mode.
#[cfg(feature = "board-376")]
#[test]
fn nes20db_376_nrom_mode() {
    let mut core = MapperRom::new(376).prg(32).chr(256).load();
    core.mapper_write(0x6000, 0x81);
    assert_eq!([2, 3, 2, 3], core.prg_windows());
}

/// `mapper383.cpp`: a chip write with A8 set latches A17-A18 from A4-A5.
#[cfg(feature = "board-383")]
#[test]
fn nes20db_383_latches_on_chip_writes() {
    let mut core = MapperRom::new(383).prg(64).chr(256).load();
    core.mapper_write(0xA110, 0);
    assert_eq!([16, 17, 30, 31], core.prg_windows());
}

/// `mapper391.cpp`.
#[cfg(feature = "board-391")]
#[test]
fn nes20db_391_outer_bank() {
    let mut core = MapperRom::new(391).prg(64).chr(256).load();
    core.mapper_write(0x6000, 0x09);
    assert_eq!([16, 17, 30, 31], core.prg_windows());
}

/// `mapper392.cpp`: a 32 KiB menu until `$6000` D4 starts the MMC3 games.
#[cfg(feature = "board-392")]
#[test]
fn nes20db_392_menu_then_games() {
    let mut core = MapperRom::new(392).prg(256).chr(256).load();
    assert_eq!([128, 129, 130, 131], core.prg_windows());
    core.mapper_write(0x6000, 0x12);
    assert_eq!([32, 33, 46, 47], core.prg_windows());
}

/// `mapper430.cpp`.
#[cfg(feature = "board-430")]
#[test]
fn nes20db_430_outer_bank() {
    let mut core = MapperRom::new(430).prg(64).chr(256).load();
    core.mapper_write(0x6002, 0);
    assert_eq!([32, 33, 46, 47], core.prg_windows());
}

/// `mapper441.cpp`.
#[cfg(feature = "board-441")]
#[test]
fn nes20db_441_outer_bank() {
    let mut core = MapperRom::new(441).prg(64).chr(256).load();
    core.mapper_write(0x6000, 0x09);
    assert_eq!([16, 17, 30, 31], core.prg_windows());
}

/// `mapper443.cpp`.
#[cfg(feature = "board-443")]
#[test]
fn nes20db_443_outer_bank() {
    let mut core = MapperRom::new(443).prg(64).chr(256).load();
    core.mapper_write(0x6010, 0);
    assert_eq!([16, 17, 30, 31], core.prg_windows());
}

/// `mapper444.cpp`.
#[cfg(feature = "board-444")]
#[test]
fn nes20db_444_outer_bank() {
    let mut core = MapperRom::new(444).prg(64).chr(256).load();
    core.mapper_write(0x6001, 0);
    assert_eq!([16, 17, 30, 31], core.prg_windows());
}

/// `mapper458.cpp`: an NROM-256 or -128 page from the `$6000` address.
#[cfg(feature = "board-458")]
#[test]
fn nes20db_458_nrom_pages() {
    let mut core = MapperRom::new(458).prg(64).chr(256).load();
    core.mapper_write(0x6013, 0);
    assert_eq!([4, 5, 6, 7], core.prg_windows());
}

/// `mapper460.cpp`: a Sharp chip, so `$6000` waits for `$A001`.
#[cfg(feature = "board-460")]
#[test]
fn nes20db_460_needs_the_work_ram_enabled() {
    let mut core = MapperRom::new(460).prg(64).chr(256).load();
    core.mapper_write(0x6003, 0);
    assert_eq!([0, 1, 14, 15], core.prg_windows());
    core.mapper_write(0xA001, 0x80);
    core.mapper_write(0x6002, 0);
    assert_eq!([32, 33, 46, 47], core.prg_windows());
}

/// `mapper467.cpp`: `$9000` the board, MMC3 mode on D5, mirroring on D7.
#[cfg(feature = "board-467")]
#[test]
fn nes20db_467_register_at_9000() {
    let mut core = MapperRom::new(467).prg(128).chr(512).load();
    core.mapper_write(0x9000, 0x05);
    assert_eq!([10, 11, 10, 11], core.prg_windows());
    assert_eq!(V, core.mirroring());
    core.mapper_write(0x9000, 0xA2);
    assert_eq!([68, 69, 70, 71], core.prg_windows());
    assert_eq!(H, core.mirroring());
}

/// `mapper472.cpp`.
#[cfg(feature = "board-472")]
#[test]
fn nes20db_472_outer_bank() {
    let mut core = MapperRom::new(472).prg(64).chr(256).load();
    core.mapper_write(0x6000, 0x10);
    assert_eq!([16, 17, 30, 31], core.prg_windows());
}

/// `mapper473.cpp`: `$4800-$4803`, the PRG mask from `reg[0]` D0-D2.
#[cfg(feature = "board-473")]
#[test]
fn nes20db_473_registers_at_4800() {
    let mut core = MapperRom::new(473).prg(64).chr(256).load();
    assert_eq!([63, 63, 63, 63], core.prg_windows());
    core.mapper_write(0x4801, 0x08);
    core.mapper_write(0x4800, 0x22);
    assert_eq!([8, 9, 14, 15], core.prg_windows());
}

/// `mapper474.cpp`: `$4100`, the NROM modes.
#[cfg(feature = "board-474")]
#[test]
fn nes20db_474_nrom_modes() {
    let mut core = MapperRom::new(474).prg(64).chr(512).load();
    core.mapper_write(0x4100, 0x0C);
    assert_eq!([2, 3, 2, 3], core.prg_windows());
    core.mapper_write(0x4100, 0x20);
    assert_eq!([8, 9, 10, 11], core.prg_windows());
}

/// `mapper475.cpp`: the menu at power-on, the games after a reset.
#[cfg(feature = "board-475")]
#[test]
fn nes20db_475_flips_on_reset() {
    let mut core = MapperRom::new(475).prg(128).chr(1024).load();
    assert_eq!([64, 65, 66, 67], core.prg_windows());
    core.mapper_write(0x6000, 0x20);
    assert_eq!([72, 73, 74, 75], core.prg_windows());
    core.soft_reset();
    assert_eq!([0, 1, 14, 15], core.prg_windows());
}

/// `mapper478.cpp`: the first `$6000` write sets the outer bank and locks it.
#[cfg(feature = "board-478")]
#[test]
fn nes20db_478_outer_bank() {
    let mut core = MapperRom::new(478).prg(64).chr(256).load();
    core.mapper_write(0x600C, 0x00);
    assert_eq!([48, 49, 50, 51], core.prg_windows());
    core.mapper_write(0x6000, 0x00);
    assert_eq!([48, 49, 50, 51], core.prg_windows());
}

/// `mapper479.cpp`: `$4FF0-$4FF5`, an NROM mode latching on `$8000` with one-screen mirroring.
#[cfg(feature = "board-479")]
#[test]
fn nes20db_479_nrom_latch() {
    let mut core = MapperRom::new(479).prg(64).chr(0).load();
    assert_eq!([0, 1, 6, 7], core.prg_windows());
    core.mapper_write(0x4FF1, 0x02);
    assert_eq!([4, 5, 6, 7], core.prg_windows());
    core.mapper_write(0x4FF3, 0x04);
    assert_eq!(S0, core.mirroring());
    core.mapper_write(0x8000, 0x11);
    assert_eq!([4, 5, 6, 7], core.prg_windows());
    assert_eq!(S1, core.mirroring());
}

/// `mapper480.cpp`.
#[cfg(feature = "board-480")]
#[test]
fn nes20db_480_outer_bank() {
    let mut core = MapperRom::new(480).prg(64).chr(256).load();
    core.mapper_write(0x6001, 0);
    assert_eq!([16, 17, 30, 31], core.prg_windows());
}

/// `mapper484.cpp`: `$5000`, locked by D7.
#[cfg(feature = "board-484")]
#[test]
fn nes20db_484_locks_on_d7() {
    let mut core = MapperRom::new(484).prg(64).chr(256).load();
    core.mapper_write(0x5000, 0x80);
    assert_eq!([0, 1, 30, 31], core.prg_windows());
    core.mapper_write(0x5000, 0x01);
    assert_eq!([0, 1, 30, 31], core.prg_windows());
}

/// `mapper490.cpp`.
#[cfg(feature = "board-490")]
#[test]
fn nes20db_490_nrom_modes() {
    let mut core = MapperRom::new(490).prg(128).chr(512).load();
    core.mapper_write(0x6006, 0);
    assert_eq!([12, 13, 12, 13], core.prg_windows());
    core.mapper_write(0x6024, 0);
    assert_eq!([72, 73, 74, 75], core.prg_windows());
}

/// `mapper503.cpp`.
#[cfg(feature = "board-503")]
#[test]
fn nes20db_503_nrom_modes() {
    let mut core = MapperRom::new(503).prg(64).chr(256).load();
    core.mapper_write(0x6003, 0);
    assert_eq!([6, 7, 6, 7], core.prg_windows());
    core.mapper_write(0x6012, 0);
    assert_eq!([36, 37, 38, 39], core.prg_windows());
}

/// `mapper504.cpp`: 367 with an NROM mode.
#[cfg(feature = "board-504")]
#[test]
fn nes20db_504_nrom_mode() {
    let mut core = MapperRom::new(504).prg(64).chr(256).load();
    core.mapper_write(0x6001, 0);
    assert_eq!([0, 1, 30, 31], core.prg_windows());
    core.mapper_write(0x6003, 0);
    assert_eq!([48, 49, 48, 49], core.prg_windows());
}

/// `mapper505.cpp`: the address with A2-A4 inverted, a 32 KiB menu at power-on.
#[cfg(feature = "board-505")]
#[test]
fn nes20db_505_inverted_address() {
    let mut core = MapperRom::new(505).prg(64).chr(512).load();
    assert_eq!([60, 61, 62, 63], core.prg_windows());
    core.mapper_write(0x601D, 0);
    assert_eq!([0, 1, 30, 31], core.prg_windows());
}

/// `mapper506.cpp`: A0-A1.
#[cfg(feature = "board-506")]
#[test]
fn nes20db_506_outer_bank() {
    let mut core = MapperRom::new(506).prg(64).chr(512).load();
    core.mapper_write(0x6001, 0);
    assert_eq!([32, 33, 46, 47], core.prg_windows());
}

/// `mapper507.cpp`.
#[cfg(feature = "board-507")]
#[test]
fn nes20db_507_outer_bank() {
    let mut core = MapperRom::new(507).prg(64).chr(512).load();
    core.mapper_write(0x6000, 0x30);
    assert_eq!([48, 49, 62, 63], core.prg_windows());
}

/// `mapper508.cpp`: an NROM-128 page at power-on, MMC3 games on D7.
#[cfg(feature = "board-508")]
#[test]
fn nes20db_508_nrom_then_mmc3() {
    let mut core = MapperRom::new(508).prg(64).chr(0).load();
    assert_eq!([30, 31, 30, 31], core.prg_windows());
    core.mapper_write(0x6000, 0x80);
    assert_eq!([0, 1, 30, 31], core.prg_windows());
}

/// `mapper509.cpp`: D5 the MMC3 mode, which also locks the register.
#[cfg(feature = "board-509")]
#[test]
fn nes20db_509_locks_in_mmc3_mode() {
    let mut core = MapperRom::new(509).prg(128).chr(512).load();
    core.mapper_write(0x6002, 0);
    assert_eq!([4, 5, 6, 7], core.prg_windows());
    core.mapper_write(0x6020, 0);
    assert_eq!([64, 65, 78, 79], core.prg_windows());
    core.mapper_write(0x6002, 0);
    assert_eq!([64, 65, 78, 79], core.prg_windows());
}

/// `mapper510.cpp`: locked after the first write.
#[cfg(feature = "board-510")]
#[test]
fn nes20db_510_locks_after_one_write() {
    let mut core = MapperRom::new(510).prg(64).chr(512).load();
    core.mapper_write(0x6000, 0x08);
    assert_eq!([32, 33, 62, 63], core.prg_windows());
    core.mapper_write(0x6000, 0x00);
    assert_eq!([32, 33, 62, 63], core.prg_windows());
}

/// `mapper511.cpp`.
#[cfg(feature = "board-511")]
#[test]
fn nes20db_511_outer_bank() {
    let mut core = MapperRom::new(511).prg(64).chr(512).load();
    core.mapper_write(0x6001, 0);
    assert_eq!([16, 17, 30, 31], core.prg_windows());
}

/// `mapper531.cpp`: `$4C00-$4C01` the high PRG bits of the first two windows.
#[cfg(feature = "board-531")]
#[test]
fn nes20db_531_prg_high_bits() {
    let mut core = MapperRom::new(531).prg(64).chr(256).load();
    assert_eq!([32, 33, 62, 63], core.prg_windows());
    core.mapper_write(0x4C00, 0x00);
    assert_eq!([0, 33, 62, 63], core.prg_windows());
}

/// `mapper537.cpp`: an UNROM-like menu, MMC3 games on `reg[0]` D7.
#[cfg(feature = "board-537")]
#[test]
fn nes20db_537_unrom_then_mmc3() {
    let mut core = MapperRom::new(537).prg(64).chr(512).load();
    assert_eq!([0, 1, 14, 15], core.prg_windows());
    core.mapper_write(0x6001, 1);
    core.mapper_write(0x6000, 0x80);
    assert_eq!([16, 17, 30, 31], core.prg_windows());
}

/// `mapper545.cpp`: `$F120` the outer bank.
#[cfg(feature = "board-545")]
#[test]
fn nes20db_545_outer_bank_at_f120() {
    let mut core = MapperRom::new(545).prg(64).chr(256).load();
    assert_eq!([0, 1, 14, 15], core.prg_windows());
    core.mapper_write(0xF120, 2);
    assert_eq!([32, 33, 46, 47], core.prg_windows());
}

/// `mapper566.cpp`.
#[cfg(feature = "board-566")]
#[test]
fn nes20db_566_outer_bank() {
    let mut core = MapperRom::new(566).prg(64).chr(512).load();
    core.mapper_write(0x600C, 0);
    assert_eq!([32, 33, 46, 47], core.prg_windows());
}

/// `mapper567.cpp`: a Sharp chip, so `$6000` waits for `$A001`.
#[cfg(feature = "board-567")]
#[test]
fn nes20db_567_needs_the_work_ram_enabled() {
    let mut core = MapperRom::new(567).prg(64).chr(1024).load();
    core.mapper_write(0x6001, 0);
    assert_eq!([0, 1, 14, 15], core.prg_windows());
    core.mapper_write(0xA001, 0x80);
    core.mapper_write(0x6001, 0);
    assert_eq!([16, 17, 30, 31], core.prg_windows());
}

/// `mapper568.cpp`: the register is the whole address.
#[cfg(feature = "board-568")]
#[test]
fn nes20db_568_outer_bank() {
    let mut core = MapperRom::new(568).prg(128).chr(512).load();
    core.mapper_write(0x6021, 0);
    assert_eq!([64, 65, 94, 95], core.prg_windows());
}

/// `mapper569.cpp`: a Sharp chip.
#[cfg(feature = "board-569")]
#[test]
fn nes20db_569_outer_bank() {
    let mut core = MapperRom::new(569).prg(64).chr(512).load();
    core.mapper_write(0xA001, 0x80);
    core.mapper_write(0x6001, 0);
    assert_eq!([16, 17, 30, 31], core.prg_windows());
}

/// `mapper572.cpp`: A3 locks.
#[cfg(feature = "board-572")]
#[test]
fn nes20db_572_locks_on_a3() {
    let mut core = MapperRom::new(572).prg(64).chr(512).load();
    core.mapper_write(0x6001, 0);
    assert_eq!([32, 33, 62, 63], core.prg_windows());
    core.mapper_write(0x6008, 0);
    assert_eq!([0, 1, 30, 31], core.prg_windows());
    core.mapper_write(0x6001, 0);
    assert_eq!([0, 1, 30, 31], core.prg_windows());
}

/// `mapper578.cpp`: chip writes with A1 set are the board's.
#[cfg(feature = "board-578")]
#[test]
fn nes20db_578_register_on_a1() {
    let mut core = MapperRom::new(578).prg(64).chr(512).load();
    core.mapper_write(0x8002, 0x01);
    assert_eq!([16, 17, 30, 31], core.prg_windows());
}

/// `mapper593.cpp`: eight plain registers, the eighth the mirroring.
#[cfg(feature = "board-593")]
#[test]
fn nes20db_593_plain_registers() {
    let mut core = MapperRom::new(593).prg(64).chr(256).load();
    core.mapper_write(0xA000, 5);
    core.mapper_write(0xB000, 6);
    assert_eq!([5, 6, 62, 63], core.prg_windows());
    core.mapper_write(0xF000, 1);
    assert_eq!(H, core.mirroring());
}

/// `mapper596.cpp`: D3 locks.
#[cfg(feature = "board-596")]
#[test]
fn nes20db_596_locks_on_d3() {
    let mut core = MapperRom::new(596).prg(64).chr(512).load();
    core.mapper_write(0x6000, 0x09);
    assert_eq!([16, 17, 30, 31], core.prg_windows());
    core.mapper_write(0x6000, 0x02);
    assert_eq!([16, 17, 30, 31], core.prg_windows());
}

/// `mapper597.cpp`: a Sharp chip.
#[cfg(feature = "board-597")]
#[test]
fn nes20db_597_outer_bank() {
    let mut core = MapperRom::new(597).prg(64).chr(512).load();
    core.mapper_write(0xA001, 0x80);
    core.mapper_write(0x6001, 0);
    assert_eq!([16, 17, 30, 31], core.prg_windows());
}

/// `mapper616.cpp`.
#[cfg(feature = "board-616")]
#[test]
fn nes20db_616_outer_bank() {
    let mut core = MapperRom::new(616).prg(64).chr(512).load();
    core.mapper_write(0x6001, 0);
    assert_eq!([16, 17, 30, 31], core.prg_windows());
}

/// `mapper618.cpp`: submapper 0 powers on in its MMC3 mode at 256 KiB.
#[cfg(feature = "board-618")]
#[test]
fn nes20db_618_power_on() {
    let core = MapperRom::new(618).prg(64).chr(512).load();
    assert_eq!([32, 33, 46, 47], core.prg_windows());
}

/// `mapper620.cpp`: `$4100`, an NROM-128 page at power-on.
#[cfg(feature = "board-620")]
#[test]
fn nes20db_620_register_at_4100() {
    let mut core = MapperRom::new(620).prg(64).chr(256).load();
    assert_eq!([16, 17, 16, 17], core.prg_windows());
    core.mapper_write(0x4100, 0x10);
    assert_eq!([4, 5, 6, 7], core.prg_windows());
}

/// `mapper273.cpp`: a VRC2 on A2/A3 with a CPU-cycle IRQ at `$F000`.
#[cfg(feature = "board-273")]
#[test]
fn nes20db_273_vrc2_prg() {
    let mut core = MapperRom::new(273).prg(64).chr(256).load();
    core.mapper_write(0x8000, 3);
    assert_eq!([3, 1, 30, 31], core.prg_windows());
}

/// `mapper450.cpp`: the VRC2's microwire pins are the outer bank.
#[cfg(feature = "board-450")]
#[test]
fn nes20db_450_outer_bank_on_the_pins() {
    let mut core = MapperRom::new(450).prg(64).chr(256).prg_ram(0, 0).load();
    core.mapper_write(0x6000, 1);
    assert_eq!([16, 17, 30, 31], core.prg_windows());
}

/// `mapper520.cpp`: PRG A17 from the CHR register of the window the PPU fetched.
#[cfg(feature = "board-520")]
#[test]
fn nes20db_520_prg_from_the_chr_register() {
    let mut core = MapperRom::new(520).prg(64).chr(256).load();
    assert_eq!([0, 1, 30, 31], core.prg_windows());
    core.mapper_write(0xB000, 8);
    assert_eq!([32, 33, 62, 63], core.prg_windows());
}

/// `mapper563.cpp`: `$F018` the outer bank.
#[cfg(feature = "board-563")]
#[test]
fn nes20db_563_outer_bank() {
    let mut core = MapperRom::new(563).prg(64).chr(512).load();
    core.mapper_write(0xF018, 2);
    assert_eq!([32, 33, 62, 63], core.prg_windows());
}

/// `mapper565.cpp`: a VRC2 on A3/A2.
#[cfg(feature = "board-565")]
#[test]
fn nes20db_565_vrc2_prg() {
    let mut core = MapperRom::new(565).prg(64).chr(256).load();
    core.mapper_write(0x8000, 5);
    assert_eq!([5, 1, 30, 31], core.prg_windows());
}

/// `mapper570.cpp`: `$5000` the outer bank.
#[cfg(feature = "board-570")]
#[test]
fn nes20db_570_outer_bank() {
    let mut core = MapperRom::new(570).prg(64).chr(0).load();
    core.mapper_write(0x5001, 0);
    assert_eq!([16, 17, 30, 31], core.prg_windows());
}

/// `mapper571.cpp`: an NROM menu, the work RAM's writes the register.
#[cfg(feature = "board-571")]
#[test]
fn nes20db_571_register_on_wram_writes() {
    let mut core = MapperRom::new(571).prg(64).chr(256).prg_ram(8192, 0).load();
    assert_eq!([0, 1, 0, 1], core.prg_windows());
    core.mapper_write(0x6002, 0);
    assert_eq!([4, 5, 6, 7], core.prg_windows());
}

/// `mapper617.cpp`: D3 locks.
#[cfg(feature = "board-617")]
#[test]
fn nes20db_617_locks_on_d3() {
    let mut core = MapperRom::new(617)
        .prg(128)
        .chr(512)
        .prg_ram(8192, 0)
        .load();
    core.mapper_write(0x6004, 0);
    assert_eq!([64, 65, 94, 95], core.prg_windows());
    core.mapper_write(0x6008, 0);
    assert_eq!([0, 1, 14, 15], core.prg_windows());
    core.mapper_write(0x6004, 0);
    assert_eq!([0, 1, 14, 15], core.prg_windows());
}

/// `mapper461.cpp`: the work RAM's writes latch the outer bank.
#[cfg(feature = "board-461")]
#[test]
fn nes20db_461_outer_bank() {
    let mut core = MapperRom::new(461).prg(64).chr(512).prg_ram(8192, 0).load();
    core.mapper_write(0x6004, 0);
    assert_eq!([8, 9, 14, 15], core.prg_windows());
}

/// `mapper498.cpp`.
#[cfg(feature = "board-498")]
#[test]
fn nes20db_498_outer_bank() {
    let mut core = MapperRom::new(498).prg(64).chr(512).prg_ram(8192, 0).load();
    core.mapper_write(0x6028, 0);
    assert_eq!([16, 17, 30, 31], core.prg_windows());
}

/// `mapper499.cpp`: D3 locks.
#[cfg(feature = "board-499")]
#[test]
fn nes20db_499_locks_on_d3() {
    let mut core = MapperRom::new(499).prg(64).chr(512).prg_ram(8192, 0).load();
    core.mapper_write(0x6001, 0);
    assert_eq!([16, 17, 30, 31], core.prg_windows());
    core.mapper_write(0x6008, 0);
    assert_eq!([0, 1, 14, 15], core.prg_windows());
    core.mapper_write(0x6001, 0);
    assert_eq!([0, 1, 14, 15], core.prg_windows());
}

/// `mapper546.cpp`: an NROM menu; `$8000-$80FF` latches the address.
#[cfg(feature = "board-546")]
#[test]
fn nes20db_546_nrom_then_mmc1() {
    let mut core = MapperRom::new(546).prg(64).chr(0).load();
    assert_eq!([0, 1, 0, 1], core.prg_windows());
    core.mapper_write(0x8010, 0);
    assert_eq!([32, 33, 62, 63], core.prg_windows());
}

/// `mapper621.cpp`: `$6000-$6003` the chip's registers directly.
#[cfg(feature = "board-621")]
#[test]
fn nes20db_621_registers_at_6000() {
    let mut core = MapperRom::new(621).prg(64).chr(512).prg_ram(8192, 0).load();
    core.mapper_write(0x6000, 0x05);
    assert_eq!([0, 1, 2, 3], core.prg_windows());
    core.mapper_write(0x6003, 0x02);
    assert_eq!([4, 5, 6, 7], core.prg_windows());
}

/// `mapper127.cpp`: four PRG registers on A0-A1, the last one fixed to its top quarter.
#[cfg(feature = "board-127")]
#[test]
fn nes20db_127_prg_registers() {
    let mut core = MapperRom::new(127).prg(64).chr(128).load();
    assert_eq!([15, 15, 15, 15], core.prg_windows());
    core.mapper_write(0x8000, 3);
    core.mapper_write(0x8003, 1);
    assert_eq!([3, 15, 15, 13], core.prg_windows());
}

/// `mapper293.cpp`: A13 clear writes the inner register.
#[cfg(feature = "board-293")]
#[test]
fn nes20db_293_modes() {
    let mut core = MapperRom::new(293).prg(64).chr(0).load();
    assert_eq!([0, 1, 14, 15], core.prg_windows());
    core.mapper_write(0xC000, 0x0A);
    assert_eq!([4, 5, 4, 5], core.prg_windows());
}

/// `mapper310.cpp`.
#[cfg(feature = "board-310")]
#[test]
fn nes20db_310_unrom_mode() {
    let mut core = MapperRom::new(310).prg(64).chr(0).load();
    core.mapper_write(0xC001, 0);
    core.mapper_write(0x8003, 3);
    assert_eq!([6, 7, 14, 15], core.prg_windows());
    assert_eq!(V, core.mirroring());
}

/// `mapper326.cpp`.
#[cfg(feature = "board-326")]
#[test]
fn nes20db_326_prg_registers() {
    let mut core = MapperRom::new(326).prg(64).chr(256).load();
    assert_eq!([60, 61, 62, 63], core.prg_windows());
    core.mapper_write(0x8000, 5);
    assert_eq!([5, 61, 62, 63], core.prg_windows());
}

/// `mapper463.cpp`: `$5000-$5FFF` with A4 set (the default DIP value).
#[cfg(feature = "board-463")]
#[test]
fn nes20db_463_registers_with_a4() {
    let mut core = MapperRom::new(463).prg(64).chr(256).load();
    core.mapper_write(0x5010, 4);
    core.mapper_write(0x5011, 3);
    assert_eq!([6, 7, 6, 7], core.prg_windows());
    core.mapper_write(0x5000, 0);
    assert_eq!([6, 7, 6, 7], core.prg_windows());
    core.mapper_write(0x5010, 0);
    assert_eq!([4, 5, 6, 7], core.prg_windows());
}

/// `mapper476.cpp`.
#[cfg(feature = "board-476")]
#[test]
fn nes20db_476_registers_at_5000() {
    let mut core = MapperRom::new(476).prg(64).chr(0).load();
    core.mapper_write(0x5000, 3);
    assert_eq!([6, 7, 6, 7], core.prg_windows());
    core.mapper_write(0x5200, 4);
    assert_eq!([12, 13, 14, 15], core.prg_windows());
}

/// `mapper495.cpp`: three 8 KiB PRG registers.
#[cfg(feature = "board-495")]
#[test]
fn nes20db_495_prg_registers() {
    let mut core = MapperRom::new(495).prg(64).chr(256).load();
    core.mapper_write(0x8000, 5);
    core.mapper_write(0xA000, 6);
    core.mapper_write(0xC000, 7);
    assert_eq!([5, 6, 7, 63], core.prg_windows());
}

/// `mapper497.cpp`: the second pattern table follows the table last fetched while D1 is set.
#[cfg(feature = "board-497")]
#[test]
fn nes20db_497_follows_the_table() {
    let mut core = MapperRom::new(497).prg(4).chr(0).chr_ram(32 * 1024).load();
    core.cartridge_mut().unwrap().ppu_write(0x1000, 0x11);
    assert_eq!(0x11, core.chr_bank(0x1000));
    core.mapper_write(0x8000, 2);
    assert_eq!(0x00, core.chr_bank(0x1000));
}

/// `mapper582.cpp`: two 16 KiB banks, three bits each and an outer field.
#[cfg(feature = "board-582")]
#[test]
fn nes20db_582_prg_registers() {
    let mut core = MapperRom::new(582).prg(64).chr(8).load();
    assert_eq!([62, 63, 62, 63], core.prg_windows());
    core.mapper_write(0x8000, 2);
    core.mapper_write(0xA000, 0);
    assert_eq!([4, 5, 62, 63], core.prg_windows());
}

/// `mapper584.cpp`: `$4100`/`$6100`.
#[cfg(feature = "board-584")]
#[test]
fn nes20db_584_registers_on_a8() {
    let mut core = MapperRom::new(584).prg(32).chr(256).load();
    core.mapper_write(0x4100, 0x22);
    assert_eq!([4, 5, 6, 7], core.prg_windows());
    core.mapper_write(0x4100, 0x03);
    assert_eq!([6, 7, 6, 7], core.prg_windows());
    core.mapper_write(0x6100, 0x20);
    assert_eq!(V, core.mirroring());
}

/// `mapper588.cpp`: `$E000`/`$F000`.
#[cfg(feature = "board-588")]
#[test]
fn nes20db_588_registers() {
    let mut core = MapperRom::new(588).prg(64).chr(128).load();
    core.mapper_write(0xE000, 0x10);
    assert_eq!([4, 5, 6, 7], core.prg_windows());
    assert_eq!(V, core.mirroring());
}

/// `mapper598.cpp`: D7 picks the register.
#[cfg(feature = "board-598")]
#[test]
fn nes20db_598_d7_picks_the_register() {
    let mut core = MapperRom::new(598).prg(64).chr(0).load();
    core.mapper_write(0x8000, 0x05);
    assert_eq!([10, 11, 14, 15], core.prg_windows());
    core.mapper_write(0x8000, 0x8A);
    assert_eq!([26, 27, 30, 31], core.prg_windows());
    assert_eq!(H, core.mirroring());
}

/// `mapper605.cpp`.
#[cfg(feature = "board-605")]
#[test]
fn nes20db_605_inner_bank() {
    let mut core = MapperRom::new(605).prg(64).chr(8).load();
    assert_eq!([0, 1, 2, 3], core.prg_windows());
    core.mapper_write(0xC000, 4);
    assert_eq!([8, 9, 10, 11], core.prg_windows());
}

/// `mapper609.cpp`: D5/D6 let the window's own bits through.
#[cfg(feature = "board-609")]
#[test]
fn nes20db_609_window_bits() {
    let mut core = MapperRom::new(609).prg(64).chr(8).load();
    core.mapper_write(0x4100, 0x05);
    assert_eq!([5, 5, 5, 5], core.prg_windows());
    core.mapper_write(0x4100, 0x64);
    assert_eq!([36, 37, 38, 39], core.prg_windows());
}

/// `mapper614.cpp`.
#[cfg(feature = "board-614")]
#[test]
fn nes20db_614_nrom_inner() {
    let mut core = MapperRom::new(614).prg(64).chr(0).load();
    core.mapper_write(0x8000, 0x08);
    assert_eq!([0, 1, 0, 1], core.prg_windows());
    core.mapper_write(0xC000, 3);
    assert_eq!([6, 7, 6, 7], core.prg_windows());
}

/// `mapper615.cpp`: `$6000` the outer register.
#[cfg(feature = "board-615")]
#[test]
fn nes20db_615_outer_at_6000() {
    let mut core = MapperRom::new(615).prg(64).chr(0).load();
    assert_eq!([0, 1, 2, 3], core.prg_windows());
    core.mapper_write(0x6000, 0x08);
    assert_eq!([0, 1, 14, 15], core.prg_windows());
    core.mapper_write(0x8000, 2);
    assert_eq!([4, 5, 14, 15], core.prg_windows());
}

/// `mapper682.cpp`: mapper 3872, Rainbow v1.3, writes today's `$4118` (the `$8000` PRG bank's
/// low byte) at `$4120`.
#[cfg(feature = "board-682")]
#[test]
fn nes20db_3872_is_rainbow_v13() {
    let mut core = MapperRom::new(3872).prg(64).chr(8).submapper(0).load();
    core.mapper_write(0x4120, 0x05);
    let windows = core.prg_windows();
    let mut reference = MapperRom::new(682).prg(64).chr(8).submapper(0).load();
    reference.mapper_write(0x4118, 0x05);
    assert_eq!(reference.prg_windows(), windows);
}

/// `mapper330.cpp`: the 163 decoded on A10 — `$E000` the first PRG bank, `$8400` the IRQ.
#[test]
fn nes20db_330_bootleg_163() {
    let mut core = MapperRom::new(330).prg(32).chr(256).load();
    assert_eq!([0, 1, 2, 31], core.prg_windows());
    core.mapper_write(0xE000, 5);
    core.mapper_write(0xE800, 6);
    assert_eq!([5, 6, 2, 31], core.prg_windows());
    core.mapper_write(0xE400, 9);
    assert_eq!([5, 6, 2, 31], core.prg_windows());
    assert_eq!(H, core.mirroring());
}

/// `mapper445.cpp`: `$5000-$5003`, the MMC3 or (`$5003` D4) a VRC4 inside the outer bank.
#[cfg(feature = "board-445")]
#[test]
fn nes20db_445_mmc3_or_vrc4() {
    let mut core = MapperRom::new(445).prg(64).chr(256).load();
    assert_eq!([0, 1, 30, 31], core.prg_windows());
    core.mapper_write(0x5000, 0x20);
    core.mapper_write(0x5002, 0x03);
    assert_eq!([32, 33, 46, 47], core.prg_windows());
    core.mapper_write(0x5003, 0x10);
    assert_eq!([32, 33, 46, 47], core.prg_windows());
    core.mapper_write(0x8000, 4);
    assert_eq!([36, 33, 46, 47], core.prg_windows());
}

/// `mapper448.cpp`: a VRC4 whose writes also fill a latch; the work RAM's writes the mode.
#[cfg(feature = "board-448")]
#[test]
fn nes20db_448_vrc4_and_latch() {
    let mut core = MapperRom::new(448).prg(64).chr(0).prg_ram(8192, 0).load();
    assert_eq!([0, 1, 14, 15], core.prg_windows());
    core.mapper_write(0x6002, 0);
    assert_eq!([32, 33, 46, 47], core.prg_windows());
    core.mapper_write(0x8000, 3);
    assert_eq!([38, 39, 46, 47], core.prg_windows());
    core.mapper_write(0x6008, 0);
    assert_eq!([12, 13, 14, 15], core.prg_windows());
    assert_eq!(S0, core.mirroring());
}

/// `mapper483.cpp`: RESET steps through seven games, the fourth a CNROM one.
#[cfg(feature = "board-483")]
#[test]
fn nes20db_483_reset_steps_the_game() {
    let mut core = MapperRom::new(483).prg(64).chr(512).load();
    assert_eq!([0, 1, 14, 15], core.prg_windows());
    for _ in 0..3 {
        core.soft_reset();
    }
    assert_eq!([48, 49, 50, 51], core.prg_windows());
    assert_eq!(V, core.mirroring());
}

/// `mapper613.cpp`: an MMC1 at power-on, the MMC3 after a reset.
#[cfg(feature = "board-613")]
#[test]
fn nes20db_613_mmc1_then_mmc3() {
    let mut core = MapperRom::new(613).prg(64).chr(512).load();
    assert_eq!([0, 1, 14, 15], core.prg_windows());
    core.soft_reset();
    assert_eq!([16, 17, 30, 31], core.prg_windows());
}

/// `mapper535.cpp` (LH53): ROM at `$6000` from `$F000`, work RAM over `$B800-$D7FF`.
#[cfg(feature = "board-535")]
#[test]
fn nes20db_535_rom_at_6000_ram_at_b800() {
    let mut core = MapperRom::new(535).prg(16).chr(0).load();
    // `$C000` is inside the RAM window.
    assert_eq!([12, 13, 0, 15], core.prg_windows());
    core.mapper_write(0xF000, 5);
    assert_eq!(5, core.read_memory(0x6000));
    core.mapper_write(0xC000, 0x5A);
    assert_eq!(0x5A, core.read_memory(0xC000));
    assert_eq!(12, core.read_memory(0x8000));
}

/// `mapper548.cpp` (CTC-15): `$4800` latches A2-A3/A5, `$5000` applies it XOR 5.
#[cfg(feature = "board-548")]
#[test]
fn nes20db_548_latch_then_apply() {
    let mut core = MapperRom::new(548).prg(16).chr(0).load();
    assert_eq!([4, 5, 6, 7], core.prg_windows());
    core.mapper_write(0x4800, 0);
    core.mapper_write(0x5000, 0);
    assert_eq!([10, 11, 6, 7], core.prg_windows());
}

/// `mapper549.cpp` (KS-7016B): the latched address picks the `$6000` ROM bank.
#[cfg(feature = "board-549")]
#[test]
fn nes20db_549_rom_at_6000_from_the_address() {
    let mut core = MapperRom::new(549).prg(16).chr(0).load();
    assert_eq!([8, 9, 10, 11], core.prg_windows());
    core.mapper_write(0x8024, 0xFF);
    assert_eq!(13, core.read_memory(0x6000));
}

/// `mapper486.cpp` (KS-7009): `$8006`/`$8007` the PRG banks directly.
#[cfg(feature = "board-486")]
#[test]
fn nes20db_486_registers_on_a0_a2() {
    let mut core = MapperRom::new(486).prg(16).chr(64).load();
    assert_eq!([0, 1, 14, 15], core.prg_windows());
    core.mapper_write(0x8006, 3);
    core.mapper_write(0x8007, 4);
    assert_eq!([3, 4, 14, 15], core.prg_windows());
}

/// `mapper604.cpp`: `$5000` the PRG bank, `$4016` the CHR bank's high bits.
#[cfg(feature = "board-604")]
#[test]
fn nes20db_604_chr_from_4016() {
    let mut core = MapperRom::new(604).prg(16).chr(64).load();
    core.mapper_write(0x5000, 2);
    assert_eq!([4, 5, 14, 15], core.prg_windows());
    core.write_memory(0x4016, 1);
    assert_eq!(32, core.chr_bank(0x0000));
}

/// `mapper383.cpp` `readLatch`: in the first mode a read of `$8000-$BFFF` latches A16 from the
/// chip's bank of the window read.
#[cfg(feature = "board-383")]
#[test]
fn nes20db_383_latches_a16_on_reads() {
    let mut core = MapperRom::new(383).prg(64).chr(256).load();
    core.mapper_write(0x8000, 6);
    core.mapper_write(0x8001, 8);
    assert_eq!([0, 1, 2, 3], core.prg_windows());
    core.cartridge_mut().unwrap().try_cpu_read(0x8000);
    assert_eq!([8, 9, 14, 15], core.prg_windows());
}

/// `mapper439.cpp` `readPad`: `$6000-$7FFF` reads the DIP switches (all off).
#[cfg(feature = "board-439")]
#[test]
fn nes20db_439_reads_the_dip_switches_at_6000() {
    let mut core = MapperRom::new(439).prg(16).chr(64).load();
    assert_eq!(Some(0), core.cartridge_mut().unwrap().try_cpu_read(0x6000));
}

/// `mapper595.cpp` (*Malasombra*): a five-bit shift register at `$C000`, and the SST39SF040's
/// software-ID mode reached with the register's D0 as chip A14.
#[cfg(feature = "board-595")]
#[test]
fn nes20db_595_shift_register_and_flash_id() {
    let mut core = MapperRom::new(595).prg(64).chr(0).load();
    for value in [1, 0, 0, 0, 0] {
        core.mapper_write(0xC000, value);
    }
    assert_eq!([2, 3, 62, 63], core.prg_windows());
    // D0 set: `$9555` is chip `$5555`; D0 clear: `$AAAA` is chip `$2AAA`.
    core.mapper_write(0x9555, 0xAA);
    core.mapper_write(0xC000, 0);
    core.mapper_write(0xAAAA, 0x55);
    for value in [1, 0, 0, 0, 0] {
        core.mapper_write(0xC000, value);
    }
    core.mapper_write(0x9555, 0x90);
    let cartridge = core.cartridge_mut().unwrap();
    assert_eq!(Some(0xBF), cartridge.try_cpu_read(0x8000));
    assert_eq!(Some(0xB7), cartridge.try_cpu_read(0x8001));
}

/// `mapper030.cpp`: mapper 3870 runs UNROM 512 without bus conflicts, its latch at `$C000`.
#[test]
fn nes20db_3870_is_unrom512_without_conflicts() {
    let mut core = MapperRom::new(3870).prg(32).chr(0).load();
    core.mapper_write(0xC000, 3);
    assert_eq!([6, 7, 30, 31], core.prg_windows());
}

/// `mapper496.cpp` `sync`: `$4142` selects the 2 MiB of PRG the VT369 banks within; a 2 MiB
/// image (the fixture's largest) sees the same banks either way. The coprocessor on port 2 has
/// its unit test in `vt369_gpio.rs`.
#[cfg(feature = "board-496")]
#[test]
fn nes20db_496_banks_within_the_2_mib_at_4142() {
    let mut core = MapperRom::new(496).prg(256).chr(0).load();
    let before = core.prg_windows();
    core.mapper_write(0x4142, 1);
    assert_eq!(before, core.prg_windows());
}

/// `mapper469.cpp` (BlazePro FDS): a 32 KiB ROM bank at power-on (`$5701` = `$FF`), then mode 4
/// puts the RAM adapter's 32 KiB over `$6000-$DFFF` and the bank's BIOS at `$E000`; `$5103`
/// reads the disk side from the ROM.
#[cfg(feature = "board-469")]
#[test]
fn nes20db_469_fds_mode_and_disk_reads() {
    let mut core = MapperRom::new(469).prg(128).chr(0).load();
    assert_eq!([124, 125, 126, 127], core.prg_windows());
    core.mapper_write(0x5701, 0);
    core.mapper_write(0x5700, 0x40);
    core.write_memory(0x8000, 0x5A);
    assert_eq!(0x5A, core.read_memory(0x8000));
    assert_eq!(7, core.read_memory(0xE000));
    // Disk 2, pointer 0 (five increments past `$FFFB`): ROM `$38000`, bank 28's first byte.
    core.mapper_write(0x5110, 2);
    core.mapper_write(0x5100, 0);
    for _ in 0..5 {
        core.mapper_write(0x5102, 0);
    }
    let cartridge = core.cartridge_mut().unwrap();
    assert_eq!(Some(28), cartridge.try_cpu_read(0x5103));
}

/// `mapper594.cpp` (Rinco FSG2): `$9000` the ROM bank at `$6000`, `$B000` D6 the outer bank,
/// `$5000` the MSM6585's FIFO (D6 of a read set until it is half full).
#[cfg(feature = "board-594")]
#[test]
fn nes20db_594_rom_at_6000_outer_bank_and_fifo() {
    let mut core = MapperRom::new(594).prg(256).chr(256).load();
    core.mapper_write(0x9000, 5);
    assert_eq!(5, core.read_memory(0x6000));
    core.mapper_write(0xB000, 0x40);
    assert_eq!(0xC5, core.read_memory(0x6000));
    assert_eq!([0xC0, 0xC1, 0xFE, 0xFF], core.prg_windows());
    let cartridge = core.cartridge_mut().unwrap();
    assert_eq!(Some(0x40), cartridge.try_cpu_read(0x5000));
    for _ in 0..512 {
        cartridge.cpu_write(0x5000, 0x77);
    }
    assert_eq!(Some(0x00), cartridge.try_cpu_read(0x5000));
}

/// `mapper542.cpp` (JYV610): ROM bank 15 at `$6000`; `$D800` maps the CIRAM's second page over
/// `$0C00-$0FFF` (written through a nametable, read back as patterns), `$E800` the CHR-ROM back.
#[cfg(feature = "board-542")]
#[test]
fn nes20db_542_ciram_page_in_the_pattern_table() {
    let mut core = MapperRom::new(542).prg(32).chr(256).load();
    assert_eq!(15, core.read_memory(0x6000));
    // Horizontal mirroring: `$2800` is the second page.
    core.mapper_write(0x9000, 1);
    let rom = core.chr_bank(0x0C00);
    core.mapper_write(0xD800, 0);
    let cartridge = core.cartridge_mut().unwrap();
    cartridge.write_nametable(0x2810, 0xA5);
    assert_eq!(0xA5, cartridge.ppu_peek(0x0C10, ChrFetch::Background));
    cartridge.cpu_write(0xE800, 0);
    assert_eq!(rom, cartridge.ppu_peek(0x0C00, ChrFetch::Background));
}

/// `mapper544.cpp` (FS306): pages `$28-$2B` are CHR-RAM at power-on (mask `$FC`, compare `$28`),
/// the others CHR-ROM; `$9C04-$9C07` give each nametable a page, `$9C00` the `$C000` bank.
#[cfg(feature = "board-544")]
#[test]
fn nes20db_544_chr_ram_pages_nametables_and_c000() {
    let mut core = MapperRom::new(544).prg(32).chr(256).load();
    // CHR register 0 (`$B000` low, `$B400` high nibble) = `$28`.
    core.mapper_write(0xB000, 0x08);
    core.mapper_write(0xB400, 0x02);
    let cartridge = core.cartridge_mut().unwrap();
    cartridge.ppu_write(0x0010, 0x5A);
    assert_eq!(0x5A, cartridge.ppu_peek(0x0010, ChrFetch::Background));
    // Register 1 (`$B800`/`$BC00`) = 5, ROM: the write is lost.
    cartridge.cpu_write(0xB800, 0x05);
    cartridge.ppu_write(0x0410, 0x5A);
    assert_eq!(5, cartridge.ppu_peek(0x0400, ChrFetch::Background));
    cartridge.cpu_write(0x9C00, 3);
    for (address, page) in [(0x9C04, 0), (0x9C05, 1), (0x9C06, 0), (0x9C07, 1)] {
        cartridge.cpu_write(address, page);
    }
    assert_eq!(
        [0, 1, 0, 1],
        [0, 1, 2, 3].map(|table| cartridge.nametable_page(table))
    );
    assert_eq!([3], [core.prg_windows()[2]]);
}

/// `mapper800.cpp` (FlameCyclone): 8 KiB PRG banks with D15 the RAM, the `$5000` window on the
/// board RAM, served nametables, and the DMA copying PRG-ROM into CHR-RAM.
#[cfg(feature = "board-800")]
#[test]
fn nes20db_800_banks_windows_and_dma() {
    let mut core = MapperRom::new(800).prg(32).chr(0).prg_ram(32768, 0).load();
    // Power-on: `$8000` and `$A000` both 0 (registers 0-3 clear), `$C000` `$7FFE`, `$E000`
    // `$7FFF`, wrapped to the image.
    assert_eq!([0, 0, 30, 31], core.prg_windows());
    // `$6000` as RAM bank 1.
    core.mapper_write(0x4028, 1);
    core.mapper_write(0x4029, 0x80);
    core.write_memory(0x6005, 0x99);
    assert_eq!(0x99, core.read_memory(0x6005));
    // The `$5000` window, bank 3.
    core.mapper_write(0x405D, 3);
    core.write_memory(0x5010, 0x42);
    assert_eq!(0x42, core.read_memory(0x5010));
    // CHR page 0 as RAM page 0, then a DMA of 16 bytes of `$C000` (bank 30) to PPU `$0000`.
    core.mapper_write(0x4031, 0x80);
    for (address, value) in [
        (0x4050, 0x00),
        (0x4051, 0xC0),
        (0x4052, 0),
        (0x4053, 0),
        (0x4054, 16),
        (0x4055, 0),
    ] {
        core.mapper_write(address, value);
    }
    core.mapper_write(0x4056, 1);
    let cartridge = core.cartridge_mut().unwrap();
    assert_eq!(30, cartridge.ppu_peek(0x0000, ChrFetch::Background));
    // The board RAM's `$5000` arrangement serves the nametables.
    cartridge.cpu_write(0x404F, 2);
    assert_eq!(
        zax_nes::cartridges::Cartridge::SERVED_BY_CARTRIDGE,
        cartridge.nametable_page(0)
    );
}

/// `mapper468.cpp` (BlazePro FPGA): power-on is the MMC1 in the outer bank `$FFC` (16 KiB);
/// register 7 = `$0020` (submapper 0) makes it an MMC3 at outer 0; `$0098` a UNROM.
#[cfg(feature = "board-468")]
#[test]
fn nes20db_468_mmc1_mmc3_and_unrom_modes() {
    let mut core = MapperRom::new(468).prg(256).chr(0).load();
    // `prgOR` = `$1FF0` (register 7 `$FF0F`), MMC1: `$FF8 | 6` under AND 3, so 16 KiB `$FFC`.
    assert_eq!([0xF8, 0xF9, 0xFE, 0xFF], core.prg_windows());
    core.mapper_write(0x5701, 0x00);
    core.mapper_write(0x5700, 0x20);
    core.mapper_write(0x8000, 6);
    core.mapper_write(0x8001, 5);
    assert_eq!(5, core.prg_windows()[0]);
    core.mapper_write(0x5700, 0x98);
    core.mapper_write(0x8000, 3);
    assert_eq!([6, 7], [core.prg_windows()[0], core.prg_windows()[1]]);
}

/// `mapper371.cpp` (Spanish PEC-586): `$5000`/`$5100` the 16 KiB bank and its D4, the
/// 512 KiB mode (`$5000` D4-D6 = 5), the mirroring on `$5100` D1.
#[cfg(feature = "board-371")]
#[test]
fn nes20db_371_banks_and_mirroring() {
    let mut core = MapperRom::new(371).prg(64).chr(0).load();
    assert_eq!([0, 1, 6, 7], core.prg_windows());
    core.mapper_write(0x5000, 0x02);
    assert_eq!([4, 5, 6, 7], core.prg_windows());
    core.mapper_write(0x5000, 0x51);
    core.mapper_write(0x5100, 0x03);
    // Bank `$11 + 4` = 21, both halves.
    assert_eq!([42, 43, 42, 43], core.prg_windows());
    assert_eq!(V, core.cartridge().unwrap().mirroring());
}

/// `mapper257-Small.h` (Dongda PEC-586, under 512 KiB): mode `$0E` at power-on, column 14 of
/// `BankLUT`'s first row: `$23`, 16 KiB banks 2 and 3.
#[cfg(feature = "board-257")]
#[test]
fn nes20db_257_small_board_modes() {
    let mut core = MapperRom::new(257).prg(32).chr(0).load();
    assert_eq!([4, 5, 6, 7], core.prg_windows());
    // Mode `$11`: column 17, an odd one, `$67`.
    core.mapper_write(0x5000, 0x11);
    assert_eq!([12, 13, 14, 15], core.prg_windows());
    // Mode `$6C`: row 3 column 12, `$00`.
    core.mapper_write(0x5000, 0x6C);
    assert_eq!([0, 1, 0, 1], core.prg_windows());
}

/// `mapper257-Large.h` (512 KiB and more): `$5000` D4 a 32 KiB bank, the protection at `$5500`.
#[cfg(feature = "board-257")]
#[test]
fn nes20db_257_large_board_bank_and_protection() {
    let mut core = MapperRom::new(257).prg(64).chr(0).load();
    core.mapper_write(0x5000, 0x13);
    assert_eq!([12, 13, 14, 15], core.prg_windows());
    core.mapper_write(0x5400, 0x10);
    let cartridge = core.cartridge_mut().unwrap();
    assert_eq!(Some(9), cartridge.try_cpu_read(0x5500));
}

/// `mapper365.cpp` (Asder PC-95): `$8000-$8003` four 8 KiB banks (power-on `$FC-$FF`, the last
/// with D0 forced), `$A000-$A007` eight 1 KiB CHR-RAM pages.
#[cfg(feature = "board-365")]
#[test]
fn nes20db_365_banks() {
    let mut core = MapperRom::new(365).prg(32).chr(0).load();
    assert_eq!([28, 29, 30, 31], core.prg_windows());
    core.mapper_write(0x8000, 3);
    core.mapper_write(0x8003, 4);
    assert_eq!([3, 29, 30, 5], core.prg_windows());
    core.mapper_write(0xA001, 2);
    let cartridge = core.cartridge_mut().unwrap();
    cartridge.ppu_write(0x0400, 0x77);
    cartridge.cpu_write(0xA002, 2);
    assert_eq!(0x77, cartridge.ppu_peek(0x0800, ChrFetch::Background));
}

/// `mapper177.cpp` submapper 1 and `mapper241.cpp` submapper 2: the LPC-10 chip answers at
/// `$5000-$5FFF` once its power-on wait is over (177: D7 ready, 241: D6), and the latch's D6-D7
/// pick the work RAM bank.
#[cfg(all(feature = "board-177", feature = "board-241"))]
#[test]
fn nes20db_177_1_and_241_2_speech_chip_and_ram_banks() {
    for (mapper, ready) in [(177, 0x80), (241, 0x40)] {
        let submapper = if mapper == 177 { 1 } else { 2 };
        let mut core = MapperRom::new(mapper)
            .prg(32)
            .chr(0)
            .submapper(submapper)
            .prg_ram(32768, 0)
            .load();
        assert_eq!(Some(0), core.cartridge_mut().unwrap().try_cpu_read(0x5000));
        for _ in 0..3 {
            core.run_frame(0);
        }
        assert_eq!(
            Some(ready),
            core.cartridge_mut().unwrap().try_cpu_read(0x5000)
        );
        core.mapper_write(0x8000, 0x41);
        core.write_memory(0x6000, 0x5A);
        core.mapper_write(0x8000, 0x01);
        assert_ne!(0x5A, core.read_memory(0x6000), "{mapper}");
        core.mapper_write(0x8000, 0x41);
        assert_eq!(0x5A, core.read_memory(0x6000), "{mapper}");
        assert_eq!([4, 5, 6, 7], core.prg_windows(), "{mapper}");
    }
}

/// `mapper163.cpp` submapper 1: the Nanjing banks (A15-A16 fixed until `$5300` D2) and the
/// ADPCM chip's acknowledge at `$5000` D2 (inverted: 0 while the host's clock is low).
#[cfg(feature = "board-163")]
#[test]
fn nes20db_163_1_banks_and_adpcm_ack() {
    let mut core = MapperRom::new(163).prg(32).chr(0).submapper(1).load();
    assert_eq!([12, 13, 14, 15], core.prg_windows());
    core.mapper_write(0x5300, 0x04);
    assert_eq!([0, 1, 2, 3], core.prg_windows());
    assert_eq!(Some(0), core.cartridge_mut().unwrap().try_cpu_read(0x5000));
}

/// `mapper518.cpp` (the Subor learning cards, 512 KiB and up): `$5000` the 16 KiB bank under a
/// fixed bank 0 at `$C000`, `$5200` D2 the 32 KiB mode and D0 the mirroring; `$5000` D7 the
/// card's second RAM over the window; the LPC-10 chip's status at `$5300`; a drive to put a
/// disk in (the SB-97's).
#[cfg(feature = "board-518")]
#[test]
fn nes20db_518_subor_card_banks_ram_and_speech_chip() {
    let mut core = MapperRom::new(518).prg(64).chr(0).load();
    assert!(core.has_floppy_drive());
    core.mapper_write(0x5000, 0x03);
    assert_eq!([6, 7, 0, 1], core.prg_windows());
    core.mapper_write(0x5200, 0x05);
    assert_eq!([12, 13, 14, 15], core.prg_windows());
    assert_eq!(H, core.cartridge().unwrap().mirroring());
    core.mapper_write(0x5000, 0x80);
    core.write_memory(0x8000, 0x5A);
    assert_eq!(0x5A, core.read_memory(0x8000));
    core.mapper_write(0x5000, 0x81);
    assert_ne!(0x5A, core.read_memory(0x8000));
    core.mapper_write(0x5000, 0x80);
    assert_eq!(0x5A, core.read_memory(0x8000));
    assert_eq!(Some(0), core.cartridge_mut().unwrap().try_cpu_read(0x5300));
}

/// The 256 KiB *Dance 2000* images keep their board (`Dance2000.h`), which has no drive.
#[cfg(feature = "board-518")]
#[test]
fn nes20db_518_dance_2000_keeps_its_board() {
    let core = MapperRom::new(518).prg(32).chr(0).load();
    assert!(!core.has_floppy_drive());
}

/// `mapper171.cpp` (the BBK computers): a 171 with CHR-RAM is the BBK, with its RAM at
/// `$4400-$7FFF`, its drive, its keyboard and PS/2 mouse plugged; with `$FF01` D3 the PPU's
/// `$2000` is copied into RAM at `$6000`. A 171 with CHR-ROM stays the Kaiser KS-7058.
#[cfg(feature = "board-bbk")]
#[test]
fn nes20db_171_bbk_ram_drive_and_ppu_copy() {
    let mut core = MapperRom::new(171).prg(16).chr(0).load();
    assert!(core.is_bbk());
    assert!(core.has_floppy_drive());
    assert!(core.input_ports_mut().ps2_mouse_plugged());
    core.write_memory(0x4400, 0x5A);
    assert_eq!(0x5A, core.read_memory(0x4400));
    core.mapper_write(0xFF01, 0x08);
    core.write_memory(0x2000, 0x80);
    assert_eq!(0x80, core.read_memory(0x6000));
    let ks7058 = MapperRom::new(171).prg(16).chr(8).load();
    assert!(!ks7058.is_bbk());
}

/// `mapper767.cpp` (LingTong): the registers read back at their exact addresses (`$50C0` 0, the
/// rest `$FF`); `$5000` = `$50` puts a 32 KiB page of RAM over `$8000-$FFFF`, by `$5400`.
#[cfg(feature = "board-767")]
#[test]
fn nes20db_767_registers_and_ram_page() {
    let mut core = MapperRom::new(767).prg(4).chr(0).load();
    core.mapper_write(0x5388, 0x02);
    let cartridge = core.cartridge_mut().unwrap();
    assert_eq!(Some(0x02), cartridge.try_cpu_read(0x5388));
    assert_eq!(Some(0x00), cartridge.try_cpu_read(0x50C0));
    assert_eq!(Some(0xFF), cartridge.try_cpu_read(0x5001));
    core.mapper_write(0x5000, 0x50);
    core.mapper_write(0x5400, 0x01);
    core.write_memory(0x8000, 0x5A);
    assert_eq!(0x5A, core.read_memory(0x8000));
    core.mapper_write(0x5400, 0x02);
    assert_ne!(0x5A, core.read_memory(0x8000));
}

/// Lot 10j: mapper 304 is the 09-034A (NintendulatorNRS `mapper304.cpp`, nes20db's Zanac LF11,
/// SMB2 LE10, Volleyball LE08): 32 KiB fixed at `$8000`, the 8 KiB page `$4027` D0 | 4 at `$6000`,
/// and the rest of the `$4xxx` page above the APU reads `$FF`.
#[test]
fn mapper_304_is_the_09_034a() {
    let mut core = MapperRom::new(304).prg(6).chr(0).load();
    assert_eq!(0x04, core.read_memory(0x6100), "page 4 at power-on");
    assert_eq!(0x00, core.read_memory(0x8100));
    assert_eq!(0x03, core.read_memory(0xE100));
    core.mapper_write(0x4027, 0x01);
    assert_eq!(0x05, core.read_memory(0x6100));
    assert_eq!(0x00, core.read_memory(0x8100), "the 32 KiB do not move");
    assert_eq!(0xFF, core.read_memory(0x4030));
}

/// No-Intro sweep: 197.1 (Super Fighter III, FC-28 5027) wires R1, R4 and R5 to the 2 KiB windows
/// (NintendulatorNRS `mapper197.cpp` `sync1`), and 197.3 latches an outer PRG/CHR register at
/// `$6000-$7FFF` (`sync3`); 197.0 keeps Mesen2's layout.
#[test]
fn m197_submappers_follow_nintendulatornrs() {
    let mut core = MapperRom::new(197).prg(32).chr(512).submapper(1).load();
    for (index, value) in [(1, 0x10), (4, 0x20), (5, 0x31)] {
        core.mapper_write(0x8000, index);
        core.mapper_write(0x8001, value);
    }
    assert_eq!(
        [0x20, 0x21, 0x22, 0x23, 0x40, 0x41, 0x62, 0x63],
        core.chr_windows()
    );
    let mut core = MapperRom::new(197).prg(256).chr(512).submapper(3).load();
    core.mapper_write(0x8000, 6);
    core.mapper_write(0x8001, 0x13);
    core.mapper_write(0x6000, 0x08);
    assert_eq!(0x83, core.prg_windows()[0]);
    assert_eq!(0x8F, core.prg_windows()[3]);
}

/// Reference rescan: 242.0 runs NintendulatorNRS's 43-272 board like 242.1-3 (16 KiB pages,
/// A7 = NROM, A0 = NROM-256), which the Waixing Shanghai Tycoon (DE41C747) needs to boot.
#[cfg(not(feature = "m242-mesen"))]
#[test]
fn m242_0_takes_the_nrs_board() {
    let mut core = MapperRom::new(242).prg(64).chr(0).submapper(0).load();
    core.mapper_write(0x8084, 0);
    assert_eq!(
        [2, 3, 2, 3],
        core.prg_windows(),
        "NROM-128 on 16 KiB page 1"
    );
    core.mapper_write(0x8085, 0);
    assert_eq!(
        [0, 1, 2, 3],
        core.prg_windows(),
        "NROM-256 on 32 KiB page 0"
    );
    core.mapper_write(0x8008, 0);
    assert_eq!(
        [4, 5, 0, 1],
        core.prg_windows(),
        "UNROM: page 2 then the block's first page"
    );
}

/// Downloads bench: FK23C submapper 1 boots in outer bank `$7F`, and its extended MMC3 registers
/// are masked like the others (NRS `getPRGBank`, `prgAND` `0xFF` in the 2 MiB mode): the BS
/// Super Mario 4-in-1 sets `$5FF3` D1, puts its vector bank `$3D` in R9 and must land there.
#[test]
fn m176_1_extended_registers_mask_the_outer_bank() {
    let mut core = MapperRom::new(176).prg(64).chr(512).submapper(1).load();
    core.mapper_write(0x5FF3, 0x02);
    core.mapper_write(0x8000, 0x09);
    core.mapper_write(0x8001, 0x3D);
    assert_eq!(0x3D, core.prg_windows()[3]);
}

/// Lot 10j audit: mapper 27 is the CC-21 (NintendulatorNRS `mapper027.cpp`, nes20db's 迷魂車 and
/// Super Car), not the pirate VRC4 nes20db moved to 23.1: a `$8000-$FFFF` write latches its
/// address, A0 the 4 KiB CHR bank of both halves and the one-screen nametable; PRG stays put.
#[test]
fn mapper_27_is_the_cc_21() {
    let mut core = MapperRom::new(27).prg(4).chr(8).load();
    assert_eq!([0, 1, 2, 3], core.prg_windows());
    assert_eq!([0, 1, 2, 3, 0, 1, 2, 3], core.chr_windows());
    core.mapper_write(0x8001, 0x00);
    assert_eq!([4, 5, 6, 7, 4, 5, 6, 7], core.chr_windows());
    assert_eq!(S1, core.mirroring());
    core.mapper_write(0xC000, 0xFF);
    assert_eq!([0, 1, 2, 3, 0, 1, 2, 3], core.chr_windows());
    assert_eq!(S0, core.mirroring());
    assert_eq!([0, 1, 2, 3], core.prg_windows(), "the PRG does not move");
}

/// 217 is the GI 9549 / ET-450 address latch (`mapper217.cpp`): A2-A7 pick the 32 KiB PRG bank,
/// A0-A7 the 8 KiB CHR bank, the header keeps the mirroring (lot 10j, audit).
#[test]
fn mapper_217_is_the_gi_9549_address_latch() {
    let mut core = MapperRom::new(217).prg(32).chr(128).load();
    assert_eq!([0, 1, 2, 3], core.prg_windows());
    assert_eq!([0, 1, 2, 3, 4, 5, 6, 7], core.chr_windows());
    let mirroring = core.mirroring();
    core.mapper_write(0x8000 | 0x0D, 0x00);
    assert_eq!([12, 13, 14, 15], core.prg_windows(), "A2-A7 = 3");
    assert_eq!(
        [104, 105, 106, 107, 108, 109, 110, 111],
        core.chr_windows(),
        "A0-A7 = 13"
    );
    assert_eq!(mirroring, core.mirroring(), "the header mirroring stays");
    core.mapper_write(0x8000 | 0x06, 0xFF);
    assert_eq!(
        [4, 5, 6, 7],
        core.prg_windows(),
        "the address latches, not the data"
    );
}

/// 205 is NintendulatorNRS's JC-016-2 (`mapper205.cpp`): block 1 keeps the 256 KiB window at 0
/// (Mesen2's `MMC3_205` ORs `$10` in), block 2 is a 128 KiB window at `$20` (lot 10j audit).
#[test]
fn mapper_205_follows_the_jc_016_2() {
    let mut core = MapperRom::new(205).prg(64).chr(256).load();
    core.mapper_write(0x6000, 0x01);
    assert_eq!([0x00, 0x01, 0x1E, 0x1F], core.prg_windows());
    core.mapper_write(0x6000, 0x02);
    assert_eq!([0x20, 0x21, 0x2E, 0x2F], core.prg_windows());
}

/// 219 is NintendulatorNRS's 卡聖 A9746 (`mapper219.cpp`): `$5001` D5 is PRG A17 from power-on,
/// and in the extended mode (`$8002` D5) index `$25` takes a bit-reversed PRG bank (lot 10j audit).
#[test]
fn mapper_219_follows_the_a9746() {
    let mut core = MapperRom::new(219).prg(64).chr(256).load();
    assert_eq!([0x20, 0x21, 0x3E, 0x3F], core.prg_windows());
    core.mapper_write(0x5001, 0x00);
    assert_eq!([0x00, 0x01, 0x1E, 0x1F], core.prg_windows());
    core.mapper_write(0x8002, 0x25);
    core.mapper_write(0x8001, 0x20);
    assert_eq!(0x01, core.prg_windows()[1], "value D5 is bank D0");
}

/// 319 is NintendulatorNRS's HP-898F (`mapper319.cpp`): `$6004` D3-D4 (A15-A16) and D5 (A14)
/// the 16 KiB bank, D6 a 32 KiB bank of D3-D4; `$6000` D4-D6 the CHR bank, D0 handing CHR A15
/// to the `$8000-$FFFF` data latch (lot 10j audit).
#[test]
fn mapper_319_follows_the_hp_898f() {
    let mut core = MapperRom::new(319).prg(16).chr(64).load();
    core.mapper_write(0x6004, 0x28); // D5 and D3: 16 KiB bank 3
    assert_eq!([6, 7, 6, 7], core.prg_windows());
    core.mapper_write(0x6004, 0x50); // D6 and D4: 32 KiB bank 2
    assert_eq!([8, 9, 10, 11], core.prg_windows());
    core.mapper_write(0x6000, 0x31); // CHR 3, D0: A15 from the latch
    assert_eq!(24, core.chr_windows()[0], "latch 0 clears bank bit 2");
    core.mapper_write(0x8000, 0x01);
    assert_eq!(56, core.chr_windows()[0], "latch D0 sets it");
}

/// An iNES 1.0 PRG count of 0 is 256 (4 MiB), as in Mesen2 and NintendulatorNRS: the Dynavision
/// *101 Games* (mapper 45) and *260-in-1* (235) dumps carry it (lot 10k audit).
#[test]
fn ines_1_0_prg_count_zero_is_4_mib() {
    let mut image = vec![
        0x4E, 0x45, 0x53, 0x1A, 0, 0, 0xD0, 0x20, 0, 0, 0, 0, 0, 0, 0, 0,
    ];
    image.resize(16 + 4 * 1024 * 1024, 0xEA);
    let mut core = zax_nes::NesCore::new();
    let load = core.load_rom(&image, "101.nes");
    assert!(load.success, "{:?}", load.error);
    assert_eq!(
        4 * 1024 * 1024,
        core.cartridge().unwrap().rom().header().prg_rom_size
    );
    image.truncate(16 + 1024 * 1024);
    assert!(
        !zax_nes::NesCore::new()
            .load_rom(&image, "short.nes")
            .success,
        "a short file is truncated"
    );
}

/// A UNIF FK23C image takes NintendulatorNRS's `mapper176.cpp` size heuristic, as NRS reads UNIF
/// as iNES 1.0: 1 MiB PRG + 1 MiB CHR is submapper 1, which boots in the last outer bank (the
/// CaH4e3 *4-in-1* FK23C8078/FK23C8244 carts); 512 KiB + 512 KiB stays 0 (lot 10k audit).
#[test]
fn unif_176_and_215_take_the_nrs_submapper_heuristics() {
    fn unif(board: &[u8], prg: usize, chr: usize) -> Vec<u8> {
        let mut image = b"UNIF".to_vec();
        image.extend_from_slice(&7u32.to_le_bytes());
        image.resize(32, 0);
        for (id, body) in [
            (*b"MAPR", board.to_vec()),
            (*b"PRG0", vec![0xEA; prg]),
            (*b"CHR0", vec![0; chr]),
            (*b"MIRR", vec![5]),
        ] {
            image.extend_from_slice(&id);
            image.extend_from_slice(&u32::try_from(body.len()).unwrap().to_le_bytes());
            image.extend_from_slice(&body);
        }
        image
    }
    for (board, mapper, prg, chr, sub) in [
        (&b"BMC-FK23C\0"[..], 176, 1 << 20, 1 << 20, 1u8),
        (b"BMC-FK23C\0", 176, 1 << 19, 1 << 19, 0),
        (b"BMC-FK23C\0", 176, 1 << 18, 1 << 17, 1),
        // `mapper215.cpp`: 2 MiB of PRG or more is the Realtec 8237A.
        (b"UNL-8237\0", 215, 1 << 21, 1 << 18, 1),
        (b"UNL-8237\0", 215, 1 << 19, 1 << 18, 0),
        // NintendulatorNRS `NES.cpp`: the Dongda PEC-586 board is 257.
        (b"PEC-586\0", 257, 1 << 17, 0, 0),
        // NintendulatorNRS `NES.cpp` numbers over puNES's table (lot 10k).
        (b"BMC-8157\0", 242, 1 << 19, 0, 0),
        (b"MINDKIDS\0", 268, 1 << 20, 0, 1),
        (b"BMC-STREETFIGTER-GAME4IN1\0", 49, 1 << 19, 1 << 18, 1),
        (b"BMC-K-3057\0", 587, 1 << 19, 1 << 19, 0),
    ] {
        let mut core = zax_nes::NesCore::new();
        let load = core.load_rom(&unif(board, prg, chr), "unif.unf");
        assert!(load.success, "{:?}", load.error);
        let header = core.cartridge().unwrap().rom().header();
        assert_eq!(mapper, core.cartridge().unwrap().mapper_number());
        assert_eq!(i32::from(sub), i32::from(header.submapper), "{prg} + {chr}");
    }
}

/// 189 is NintendulatorNRS's TXC/Yoko Soft board (`mapper189.cpp`): the 32 KiB bank is
/// `reg | reg >> 4` from power-on 3, written by `$4100-$5FFF` with A8 set and by every
/// `$6000-$7FFF` write, which the RAM takes too (*Master Fighter II*, lot 10k audit).
#[test]
fn mapper_189_banks_from_either_nibble_and_from_6000() {
    let mut core = MapperRom::new(189).prg(16).chr(64).load();
    assert_eq!([12, 13, 14, 15], core.prg_windows(), "power-on bank 3");
    core.mapper_write(0x4100, 0x10);
    assert_eq!([4, 5, 6, 7], core.prg_windows(), "high nibble");
    core.mapper_write(0x6123, 0x80);
    assert_eq!(
        [0, 1, 2, 3],
        core.prg_windows(),
        "$6000 write, $88 wraps to 0"
    );
    core.mapper_write(0x5100, 0x02);
    assert_eq!([8, 9, 10, 11], core.prg_windows(), "low nibble");
    core.mapper_write(0x5000, 0x01);
    assert_eq!(
        [8, 9, 10, 11],
        core.prg_windows(),
        "A8 clear: not the register"
    );
    assert_eq!(0x80, core.read_memory(0x6123), "the RAM took the byte");
}

/// 283 is NintendulatorNRS's GS-2004/GS-2013 (`mapper283.cpp`): the 32 KiB bank is the whole
/// latch from power-on 0, and `$6000` shows page `$1F` unless the PRG-ROM carries an extra
/// 16 KiB, then `$20` (lot 10j audit).
#[test]
fn mapper_283_follows_the_gs_2004() {
    let mut core = MapperRom::new(283).prg(40).chr(8).load();
    assert_eq!([0, 1, 2, 3], core.prg_windows());
    core.mapper_write(0x8000, 0x03);
    assert_eq!([12, 13, 14, 15], core.prg_windows());
    assert_eq!(0x1F, core.read_memory(0x6100), "320 KiB: page $1F at $6000");
    let core = MapperRom::new(283).prg(34).chr(8).load();
    assert_eq!(0x20, core.read_memory(0x6100), "272 KiB: page $20 at $6000");
}

/// 42.2 is the Kaiser KS-018 of *Green Beret* (NintendulatorNRS `mapper042-2.h`): a fixed 32 KiB
/// (bank 4 of the 160 KiB image), the N118's R5 `>> 1` paging `$6000` from power-on 7, and
/// mirroring at `$4025` D3 (lot 10k audit).
#[test]
fn mapper_42_2_is_the_ks_018() {
    let mut core = MapperRom::new(42).submapper(2).prg(20).chr(0).load();
    assert_eq!([16, 17, 18, 19], core.prg_windows());
    assert_eq!(3, core.read_memory(0x6100), "R5 = 7 at power-on");
    core.mapper_write(0x8000, 0x05);
    core.mapper_write(0x8001, 0x2E);
    assert_eq!(7, core.read_memory(0x6100), "R5 >> 1");
    core.mapper_write(0x8001, 0x3E);
    assert_eq!(15, core.read_memory(0x6100));
    core.mapper_write(0x4025, 0x08);
    assert_eq!(H, core.mirroring());
    core.mapper_write(0x4025, 0x00);
    assert_eq!(V, core.mirroring());
    assert_eq!(
        [16, 17, 18, 19],
        core.prg_windows(),
        "no PRG register at $8000"
    );
}

/// 68.1 is *Nantettatte!! Baseball* (NintendulatorNRS `mapper068.cpp`): bank 7 fixed at `$C000`,
/// `$F000` D3 clear the subboard ROM (bank 8) at `$8000`, readable only after a write to
/// `$6000-$7FFF` with the work RAM off; D3 set an internal bank (lot 10j audit).
#[test]
fn mapper_68_1_reads_the_subboard_rom_inside_its_licence_window() {
    let mut core = MapperRom::new(68).prg(18).chr(16).submapper(1).load();
    assert_eq!([14, 15], core.prg_windows()[2..]);
    assert_ne!(
        16,
        core.read_memory(0x8100),
        "open bus before the licence write"
    );
    core.mapper_write(0x6000, 0x00);
    assert_eq!(16, core.read_memory(0x8100), "the subboard ROM answers");
    core.mapper_write(0xF000, 0x0B);
    assert_eq!(6, core.read_memory(0x8100), "D3 set: internal bank 3");
    assert_eq!(7, core.read_memory(0xA100));
}

/// 213 is NintendulatorNRS's EJ-3003/820428-C (`mapper213.cpp`): A3 picks NROM-128 over a 16 KiB
/// bank of `A >> 1` with A0 as bit 0, else a 32 KiB bank of A2-A7; CHR follows the same bank;
/// A1 the mirroring (lot 10j audit).
#[test]
fn mapper_213_follows_the_ej_3003() {
    let mut core = MapperRom::new(213).prg(16).chr(64).load();
    assert_eq!(V, core.mirroring());
    core.mapper_write(0x8000 | 0x0D, 0x00); // A3, A2, A0: 16 KiB bank (6 & !1) | 1 = 7
    assert_eq!([14, 15, 14, 15], core.prg_windows());
    assert_eq!([56, 57, 58, 59, 60, 61, 62, 63], core.chr_windows());
    core.mapper_write(0x8000 | 0x06, 0x00); // A2, A1: 32 KiB bank 1, horizontal
    assert_eq!([4, 5, 6, 7], core.prg_windows());
    assert_eq!(H, core.mirroring());
}

/// 249 follows NintendulatorNRS's `mapper249.cpp` (lot 10j audit): `reg` at `$5000-$5FFF`,
/// power-on 2, picks one of four PRG and eight CHR bit orders. Order 2 moves PRG bit 1 to bit 3,
/// order 1 bit 1 to bit 2; order 0 is the identity.
#[test]
fn mapper_249_follows_the_43_319() {
    let mut core = MapperRom::new(249).prg(32).chr(256).load();
    core.mmc3_bank(6, 2);
    assert_eq!(
        8,
        core.prg_windows()[0],
        "power-on order 2: bank 2 is bank 8"
    );
    core.mapper_write(0x5800, 0x01);
    assert_eq!(4, core.prg_windows()[0], "order 1: bank 2 is bank 4");
    core.mapper_write(0x5000, 0x00);
    assert_eq!(2, core.prg_windows()[0], "order 0: the identity");
}

/// 301 is NintendulatorNRS's K-3003 (`mapper301.cpp`): `$5000-$5FFF` D0-D1 the 128 KiB block
/// (`reg << 3 & 0x18`) and D2 the mirroring, the `$8000-$FFFF` data latch the inner 16 KiB bank
/// under bank 7 (lot 10j audit).
#[test]
fn mapper_301_follows_the_k_3003() {
    let mut core = MapperRom::new(301).prg(64).chr(8).load();
    assert_eq!([0, 1, 14, 15], core.prg_windows());
    core.mapper_write(0x5000, 0x06);
    assert_eq!([32, 33, 46, 47], core.prg_windows());
    assert_eq!(H, core.mirroring());
    core.mapper_write(0x8000, 0x03);
    assert_eq!([38, 39, 46, 47], core.prg_windows());
}

/// 343 submapper 0 is NintendulatorNRS's `mapper343.cpp` too (lot 10j audit): `$5000-$5FFF` the
/// outer register, a 32 KiB bank while its D0-D2 are clear, UNROM under bank 7 otherwise, D3
/// the mirroring.
#[test]
fn mapper_343_0_follows_nintendulator_nrs() {
    let mut core = MapperRom::new(343).prg(32).chr(0).load();
    assert_eq!([0, 1, 2, 3], core.prg_windows());
    core.mapper_write(0x5000, 0x01);
    assert_eq!([16, 17, 30, 31], core.prg_windows());
    assert_eq!(V, core.mirroring());
    core.mapper_write(0x5000, 0x08);
    assert_eq!(H, core.mirroring());
}

/// 221 submapper 0 follows NintendulatorNRS's `mapper221.cpp` (lot 10j audit): A9 is the outer
/// bank's bit 6, A8 alone selects UNROM, and the `$C000` register's D3 write-protects CHR-RAM.
#[test]
fn mapper_221_0_follows_nintendulator_nrs() {
    let mut core = MapperRom::new(221).prg(256).chr(0).load();
    core.mapper_write(0x8000 | 0x220, 0x00); // A9, A5: outer 0x48
    core.mapper_write(0xC000 | 0x03, 0x00);
    assert_eq!(
        [0x96, 0x97, 0x96, 0x97],
        core.prg_windows(),
        "NROM-128 at 0x48 | 3"
    );
    core.mapper_write(0x8000 | 0x120, 0x00); // A8, A5: UNROM at outer 8
    assert_eq!([0x16, 0x17, 0x1E, 0x1F], core.prg_windows());
}

/// 196 submapper 0 follows NintendulatorNRS's `mapper196.cpp` (lot 10j audit): no register at
/// `$6000`, and the chip's A0 is (A1 | A2 | A3) XOR A0: `$8003` is an index port, `$8002` a
/// data port.
#[test]
fn mapper_196_0_follows_nintendulator_nrs() {
    let mut core = MapperRom::new(196).prg(16).chr(256).load();
    core.mapper_write(0x6000, 0x21);
    assert_eq!([0, 1, 14, 15], core.prg_windows(), "no 32 KiB mode");
    core.mapper_write(0x8003, 0x06); // (A1) XOR A0 = 0: index R6
    core.mapper_write(0x8002, 0x03); // A1 alone: the data port
    assert_eq!([3, 1, 14, 15], core.prg_windows());
}

/// 206.1 (submapper audit, NintendulatorNRS `mapper206.cpp`): the 32 KiB Namco 108 boards
/// have no PRG banking; R6/R7 still answer on 206.0.
#[test]
fn mapper_206_1_fixes_its_32_kib() {
    let mut core = MapperRom::new(206).submapper(1).prg(8).chr(8).load();
    assert_eq!([0, 1, 2, 3], core.prg_windows());
    core.mapper_write(0x8000, 0x06);
    core.mapper_write(0x8001, 0x05);
    assert_eq!([0, 1, 2, 3], core.prg_windows(), "R6 ignored");
    let mut plain = MapperRom::new(206).prg(8).chr(8).load();
    plain.mapper_write(0x8000, 0x06);
    plain.mapper_write(0x8001, 0x05);
    assert_eq!([5, 1, 6, 7], plain.prg_windows());
}

/// 191's `$90AA` register (submapper audit, NintendulatorNRS `mapper191.cpp`): D0-D1 are PRG
/// A14-A15 of the `$C000`/`$E000` banks and, unless both set, CHR-ROM reads its upper half;
/// 191.1 (the 赌神 4-in-1) powers on with 0, 191.0 with 3, and the register survives a state.
#[test]
fn mapper_191_has_its_90aa_register() {
    let plain = MapperRom::new(191).prg(32).chr(256).load();
    assert_eq!([0, 1, 30, 31], plain.prg_windows(), "191.0: reg 3");
    assert_eq!(0, plain.chr_bank(0x0000));
    // 191.0 has no register: `$90AA` is the chip's bank select and `$C000` swaps freely (the
    // Chinese translations on 191 froze when it was decoded there).
    let mut plain = plain;
    plain.mapper_write(0x90AA, 0x46);
    plain.mapper_write(0x8001, 5);
    assert_eq!([30, 1, 5, 31], plain.prg_windows(), "191.0: plain chip");
    let mut core = MapperRom::new(191).submapper(1).prg(32).chr(256).load();
    assert_eq!(
        [0, 1, 24, 25],
        core.prg_windows(),
        "191.1: reg 0, the menu block"
    );
    assert_eq!(0x80, core.chr_bank(0x0000), "the upper CHR half");
    core.mapper_write(0x90AA, 0x01);
    assert_eq!([0, 1, 26, 27], core.prg_windows());
    let state = core.save_state(true).unwrap();
    core.mapper_write(0x90AA, 0x03);
    assert_eq!([0, 1, 30, 31], core.prg_windows());
    assert_eq!(0, core.chr_bank(0x0000));
    core.try_load_state(&state, 0).unwrap();
    assert_eq!([0, 1, 26, 27], core.prg_windows(), "the register came back");
    core.mapper_write(0x90AB, 0x03);
    assert_eq!([0, 1, 26, 27], core.prg_windows(), "only $90AA");
}

/// A Front Fareast trainer runs at power-on only when its `$7003` entry is its own code: a
/// `JMP` out of the trainer is a jump table the patched game calls itself (Famicom Yakyuu Ban's
/// GoodSet image, `JMP $FEF0`, froze when it ran).
#[cfg(feature = "board-ffe")]
#[test]
fn ffe_trainer_runs_only_when_its_entry_stays_in_it() {
    let with_trainer = |entry: [u8; 3]| {
        let mut image = MapperRom::new(6).prg(8).image();
        image[6] |= 4;
        let mut trainer = vec![0u8; 512];
        trainer[..3].copy_from_slice(&[0x4C, 0x12, 0x70]);
        trainer[3..6].copy_from_slice(&entry);
        image.splice(16..16, trainer);
        let mut core = zax_nes::NesCore::new();
        assert!(core.load_rom(&image, "ffe.nes").success);
        core.cartridge().unwrap().boot_program().is_some()
    };
    assert!(with_trainer([0x4C, 0x22, 0x70]), "Magic Card entry");
    assert!(with_trainer([0x60, 0x06, 0x70]), "an RTS");
    assert!(!with_trainer([0x4C, 0xF0, 0xFE]), "a jump into the game");
}

/// A Super Magic Card trainer (17.0) is entered at `$7000` itself (NintendulatorNRS
/// `SetPC(trainerAddr)`): Mizushima Shinji no Daikoushien [p1] sets the copier's mode there.
#[cfg(feature = "board-ffe")]
#[test]
fn smc_trainer_is_entered_at_7000() {
    let mut image = MapperRom::new(17).prg(8).image();
    image[6] |= 4;
    let mut trainer = vec![0u8; 512];
    trainer[..3].copy_from_slice(&[0x6C, 0xFC, 0xFF]);
    image.splice(16..16, trainer);
    let mut core = zax_nes::NesCore::new();
    assert!(core.load_rom(&image, "smc.nes").success);
    let boot = core.cartridge().unwrap().boot_program().unwrap();
    assert_eq!((0x7000, 0x7000), (boot.address, boot.init));
}

/// 422.0/534.0 PRG A21 is `$6000` D5 inverted (NintendulatorNRS `mapper126_422_534.cpp`): a
/// 4 MiB image powers on in its upper 2 MiB (*Power Games 111-in-1*, the Smart Genius
/// education computer); 422.1 keeps puNES's reading.
#[test]
fn m422_prg_a21_is_6000_d5_inverted() {
    // The fixture writes each 8 KiB bank's low number at `$x100`; its high bits go at `$x101`.
    let big = |submapper: Option<u8>| {
        let mut rom = MapperRom::new(422).prg(512).chr_ram(32 * 1024);
        if let Some(s) = submapper {
            rom = rom.submapper(s);
        }
        let mut image = rom.image();
        image[4] = 0; // 256 x 16 KiB: byte 9's PRG MSB on NES 2.0 (the CHR-RAM size makes it one)
        if image[7] & 0x0C == 0x08 {
            image[9] |= 0x01;
        }
        for bank in 0..512 {
            image[16 + bank * 0x2000 + 0x101] = u8::try_from(bank >> 8).unwrap();
        }
        let mut core = zax_nes::NesCore::new();
        assert!(core.load_rom(&image, "422.nes").success);
        core
    };
    let windows = |core: &zax_nes::NesCore| {
        [0x8100u16, 0xA100, 0xC100, 0xE100]
            .map(|a| u16::from(core.read_memory(a)) | (u16::from(core.read_memory(a + 1)) << 8))
    };
    assert_eq!(
        [256, 257, 286, 287],
        windows(&big(None)),
        "422.0, 4 MiB: upper half"
    );
    let mut sub1 = big(Some(1));
    assert_eq!([0, 1, 30, 31], windows(&sub1), "422.1: puNES's chip select");
    sub1.mapper_write(0x6000, 0x20);
    assert_eq!([384, 385, 414, 415], windows(&sub1));
}

/// 440, Sonic REC-9388 (NintendulatorNRS `mapper440.cpp`): `$5000` D5-D6 and D0 the 32 KiB
/// bank (power-on `$0E`), `$5100` D1 the mirroring, `$5400` the protection index read back at
/// `$55xx`, `$53xx` a bit that toggles on each read.
#[cfg(feature = "board-440")]
#[test]
fn m440_sonic_rec9388_registers() {
    let mut core = MapperRom::new(440).prg(16).chr_ram(8 * 1024).load();
    assert_eq!([0, 1, 2, 3], core.prg_windows(), "Mode $0E: bank 0");
    core.mapper_write(0x5000, 0x61);
    assert_eq!(
        [12, 13, 14, 15],
        core.prg_windows(),
        "D5-D6 = 3, D0 = 1: bank 3"
    );
    core.mapper_write(0x5000, 0x20);
    assert_eq!([4, 5, 6, 7], core.prg_windows(), "D5-D6 = 1: bank 1");
    core.mapper_write(0x5400, 0x10);
    assert_eq!(
        0x50 | 0x09,
        core.read_memory(0x5500),
        "$55 & $D8 | ProtLUT[1]"
    );
    core.mapper_write(0x5400, 0x70);
    assert_eq!(
        0x50 | 0x20,
        core.read_memory(0x5500),
        "$55 & $D8 | ProtLUT[7]"
    );
    // `$53xx` toggles on CPU reads only; a peek leaves it.
    assert_eq!(core.read_memory(0x5300), core.read_memory(0x5300));
}

/// 560 has 8 KiB of work RAM at `$6000` (NintendulatorNRS `mapper560.cpp` `SetPRG_RAM8`): the
/// HongYuan 8-in-1 builds its menu there and copies it to the nametables from `$7000`.
#[cfg(feature = "board-560")]
#[test]
fn m560_has_work_ram() {
    let mut core = MapperRom::new(560).prg(8).chr(128).load();
    core.mapper_write(0x7000, 0x5A);
    core.mapper_write(0x6001, 0xA5);
    assert_eq!(0x5A, core.read_memory(0x7000));
    assert_eq!(0xA5, core.read_memory(0x6001));
}

/// 51.1, the 11-in-1 Ball Series (NintendulatorNRS `mapper051.cpp` `sync1`): `$6000` the mode
/// (power-on `$02`, 32 KiB), `$8000` the bank; in 16 KiB mode the register's D0-D2 with D4/D5
/// as outer bits and `x7` fixed; `$6000` shows 8 KiB bank `bank << 1 | $23`.
#[test]
fn m51_1_follows_nrs_sync1() {
    let mut core = MapperRom::new(51)
        .submapper(1)
        .prg(64)
        .chr_ram(8 * 1024)
        .load();
    assert_eq!([0, 1, 2, 3], core.prg_windows(), "32 KiB bank 0");
    assert_eq!(0x23, core.read_memory(0x6100), "$6000 shows bank $23");
    core.mapper_write(0x8000, 0x04);
    assert_eq!([8, 9, 10, 11], core.prg_windows(), "32 KiB bank 4 >> 1 = 2");
    core.mapper_write(0x6000, 0x00);
    // 16 KiB: bank 4 & 7 = 4 low, 7 high.
    assert_eq!([8, 9, 14, 15], core.prg_windows());
    assert_eq!(0x2B, core.read_memory(0x6100), "4 << 1 | $23");
}

/// 342 (COOLGIRL): a write at `$8000-$FFFF` reaches the flash and the mapper alike (FCEUX's
/// `COOLGIRL_WRITE`, by the board's author); 3-in-1 Fruit Machine leaves the flash writable
/// (`$5007` D2) and still banks its MMC3.
#[test]
fn m342_writable_flash_still_banks() {
    let mut core = MapperRom::new(342).prg(16).chr_ram(8 * 1024).load();
    for (address, value) in [(0x5002, 0x78), (0x5006, 0x14), (0x5007, 0x07)] {
        core.mapper_write(address, value);
    }
    core.mapper_write(0x8000, 0x06);
    core.mapper_write(0x8001, 0x0D);
    assert_eq!(13, core.prg_windows()[0]);
}

/// 561: a 512-byte iNES trainer is the Game Doctor's launch program (NintendulatorNRS loads a
/// trainer as the misc ROM), copied to `$7000` and entered at `$7003` from the `$0700` stub;
/// without it Falcom's 561.1 image waited on a bank its trainer sets up.
#[cfg(feature = "board-561")]
#[test]
fn m561_runs_an_ines_trainer() {
    let mut image = MapperRom::new(561).prg(16).chr(8).image();
    image[6] |= 0x04;
    let mut trainer = vec![0u8; 512];
    trainer[0x100] = 0x5A;
    image.splice(16..16, trainer);
    let mut core = zax_nes::NesCore::new();
    assert!(core.load_rom(&image, "Mapper561.nes").success);
    assert_eq!(0x5A, core.read_memory(0x7100));
    assert_eq!(
        [0x20, 0x03, 0x70],
        std::array::from_fn::<u8, 3, _>(|i| core.read_memory(0x0700 + u16::try_from(i).unwrap()))
    );
}
