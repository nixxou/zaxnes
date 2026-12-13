//! Lot nes20db 10i: boards that read the cartridge's switch word, checked on synthetic images
//! where no dump the switch table lists is at hand.

// Test helpers: a failed setup panics.
#![allow(clippy::unwrap_used)]

mod common;

use common::{machine_with, minimal_rom};
use zax_nes::NesCore;

/// A mapper 45 image whose `$8000-$FFFF` bytes are all `$A5` past the reset loop.
fn mapper_45() -> Vec<u8> {
    let mut image = minimal_rom(0xD0, None, None);
    image[7] = 0x20;
    for byte in &mut image[16 + 0x1000..16 + 0x7FF0] {
        *byte = 0xA5;
    }
    image
}

/// The machine with switch word `word`, reset so that the board takes it.
fn with_switches(image: &[u8], word: u32) -> NesCore {
    let mut core = machine_with(image, "Switches.nes");
    core.set_cartridge_switches(Some(word));
    core.reset();
    core
}

/// `mapper045.cpp` `readSolderPad`: 1 when an address bit the switches leave clear is set.
#[test]
fn mapper_45_reads_its_solder_pad() {
    let core = with_switches(&mapper_45(), 1);
    assert_eq!(core.read_memory(0x5000), 0);
    assert_eq!(core.read_memory(0x5001), 0, "A0 is a switch that is set");
    assert_eq!(core.read_memory(0x5002), 1, "A1 is a switch that is clear");
}

/// `mapper045.cpp` `sync`: menu value 1 floats the ROM while register 1's D7 is set; value 2
/// waits for register 2's D6 and so keeps the ROM.
#[test]
fn mapper_45_floats_the_rom_on_its_menu_line() {
    let image = mapper_45();
    let read = |word: u32| {
        let mut core = with_switches(&image, word);
        core.write_memory(0x6000, 0x00);
        core.write_memory(0x6000, 0x80);
        core.read_memory(0x9000)
    };
    let kept = read(2);
    assert_eq!(kept, 0xA5);
    assert_ne!(read(1), kept, "menu value 1 with register 1 D7 set reads open bus");
}

/// A game the switch table does not list keeps the board as it was: no pad, the ROM always on.
#[test]
fn mapper_45_without_a_switch_word_is_unchanged() {
    let mut core = machine_with(&mapper_45(), "Plain.nes");
    assert_eq!(core.cartridge_switches(), None);
    core.write_memory(0x6000, 0x00);
    core.write_memory(0x6000, 0x80);
    assert_eq!(core.read_memory(0x9000), 0xA5);
}

/// A minimal image of mapper `number` (an iNES 1 header).
fn image_of(number: u8) -> Vec<u8> {
    let mut image = minimal_rom(number << 4, None, None);
    image[7] = number & 0xF0;
    image
}

/// `mapper212.cpp` `readProtection`: D7 high with A4 clear, D3-D0 the switches.
#[test]
fn mapper_212_reads_its_switches_in_the_low_nibble() {
    let core = with_switches(&image_of(212), 0x05);
    assert_eq!(core.read_memory(0x6000), 0xE5);
    assert_eq!(core.read_memory(0x6010), 0x65, "A4 set leaves D7 low");
}

/// `mapper221.cpp` `readPad`: `$6000-$7FFF` read the switches.
#[test]
fn mapper_221_reads_its_switches_at_6000() {
    let core = with_switches(&image_of(221), 0x02);
    assert_eq!(core.read_memory(0x6000), 0x02);
    assert_eq!(core.read_memory(0x7FFF), 0x02);
}

/// A minimal NES 2.0 image of mapper `number`, submapper `sub`.
fn nes2_image_of(number: u16, sub: u8) -> Vec<u8> {
    let [low, high] = number.to_le_bytes();
    let mut image = minimal_rom(low << 4, None, None);
    image[7] = (low & 0xF0) | 0x08;
    image[8] = (sub << 4) | (high & 0x0F);
    image
}

/// The MMC3's work RAM switched on and writable, which the outer registers of these boards
/// need.
fn enable_ram(core: &mut NesCore) {
    core.write_memory(0xA001, 0x80);
}

/// `mapper344.cpp` `readPad`: with the latch's A3 set, `$8000-$FFFF` reads the switches.
#[test]
fn mapper_344_reads_its_switches_over_the_rom() {
    let mut core = with_switches(&nes2_image_of(344, 0), 0x5A);
    enable_ram(&mut core);
    core.write_memory(0x6008, 0x00);
    assert_eq!(core.read_memory(0x8000), 0x5A);
}

/// `mapper370.cpp` `readPad`: D7 the switch, the rest the bus.
#[test]
fn mapper_370_reads_its_switch_in_d7() {
    let on = with_switches(&nes2_image_of(370, 0), 0x80);
    let off = with_switches(&nes2_image_of(370, 0), 0x00);
    assert_eq!(on.read_memory(0x5000) & 0x80, 0x80);
    assert_eq!(off.read_memory(0x5000) & 0x80, 0x00);
}

/// `mapper401.cpp` `prgCE`: switch 1 with `reg[1]` D7 floats the ROM.
#[test]
fn mapper_401_floats_the_rom_on_switch_one() {
    let image = nes2_image_of(401, 0);
    let read = |word: u32| {
        let mut core = with_switches(&image, word);
        enable_ram(&mut core);
        core.write_memory(0x6000, 0x00);
        core.write_memory(0x6000, 0x80);
        core.read_memory(0xFFFD)
    };
    let kept = read(0);
    assert_eq!(kept, 0x80, "the reset vector's high byte");
    assert_ne!(read(1), kept, "switch 1 with reg[1] D7 reads open bus");
}

/// `mapper237.cpp` `readPad`: with A0 of the address register set, `$8000-$FFFF` reads the
/// switches.
#[test]
fn mapper_237_reads_its_switches_over_the_rom() {
    let mut core = with_switches(&image_of(237), 0x03);
    core.write_memory(0x8001, 0x00);
    assert_eq!(core.read_memory(0xC123), 0x03);
}

/// `mapper338.cpp`: with `$F008` latched, the ROM reads the switches' high byte.
#[test]
fn mapper_338_reads_the_high_byte_at_f008() {
    let mut core = with_switches(&nes2_image_of(338, 0), 0x1234);
    core.write_memory(0xF008, 0x00);
    assert_eq!(core.read_memory(0x8000), 0x12);
}

/// `mapper360.cpp` submapper 0: the register is the switches with D5 set, a 16 KiB bank from
/// D0-D4 past 1.
#[test]
fn mapper_360_banks_by_its_switches() {
    let mut image = nes2_image_of(360, 0);
    // A different first byte in each 16 KiB bank of the 32 KiB image.
    image[16 + 0x4000] = 0x77;
    let banked = with_switches(&image, 0x03);
    assert_eq!(banked.read_memory(0x8000), 0x77, "bank 3 wraps to the second 16 KiB");
    let plain = machine_with(&image, "Plain360.nes");
    assert_eq!(plain.read_memory(0x8000), 0x4C, "unlisted: 32 KiB bank 0");
}

/// `mapper227.cpp` `readPad`: with A10 latched, the ROM is read at the address with the switches
/// set in it.
#[test]
fn mapper_227_ors_its_switches_into_the_address() {
    let mut image = image_of(227);
    image[16 + 0x10] = 0x99;
    let mut core = with_switches(&image, 0x10);
    core.write_memory(0x8400, 0x00);
    assert_eq!(core.read_memory(0x8000), 0x99);
}

/// `mapper289.cpp` `readPad`: `$6000-$7FFF` D1-D0 the switches.
#[test]
fn mapper_289_reads_its_switches_at_6000() {
    let core = with_switches(&nes2_image_of(289, 0), 0x02);
    assert_eq!(core.read_memory(0x6000) & 0x03, 0x02);
}

/// `mapper285.cpp` `readPad`: the menu choice by the address line the menu tests.
#[test]
fn mapper_285_answers_its_menu_choice() {
    let core = with_switches(&nes2_image_of(285, 0), 13);
    assert_eq!(core.read_memory(0x5000), 0, "13 is past the first eight");
    assert_eq!(core.read_memory(0x5010), 4 | 5, "13 % 8 with D2 set");
    assert_eq!(core.read_memory(0x5020), 4 | 1, "13 % 12 with D2 set");
    assert_eq!(core.read_memory(0x5040), 0, "13 is short of 16");
}

/// `mapper357.cpp`: a non-zero switch value starts a UNROM game at that 16 KiB bank.
#[test]
fn mapper_357_starts_the_game_its_switches_pick() {
    // 512 KiB of PRG-ROM, every 16 KiB bank's first byte its number, the reset vector in each.
    let mut image = vec![0u8; 16 + 32 * 0x4000 + 0x2000];
    image[..4].copy_from_slice(b"NES\x1A");
    image[4] = 32;
    image[5] = 1;
    image[6] = 0x50;
    image[7] = 0x68;
    image[8] = 0x01;
    for bank in 0..32usize {
        let base = 16 + bank * 0x4000;
        image[base] = u8::try_from(bank).unwrap();
        image[base + 0x3FFC] = 0x00;
        image[base + 0x3FFD] = 0x80;
    }
    let core = with_switches(&image, 0x08);
    assert_eq!(core.read_memory(0x8000), 8, "the game's first bank");
    assert_eq!(core.read_memory(0xC000), 15, "its last bank fixed at $C000");
}

/// `mapper200.cpp` `interceptCartRead`: with `$F008` latched, the ROM reads the switches' high
/// byte.
#[test]
fn mapper_200_reads_the_high_byte_at_f008() {
    let mut core = with_switches(&image_of(200), 0x1234);
    core.write_memory(0xF008, 0x00);
    assert_eq!(core.read_memory(0x8000), 0x12);
}

/// `mapper288.cpp` `readDIP`: with A5 latched, the ROM at the address with the switches set in it.
#[test]
fn mapper_288_ors_its_switches_into_the_address() {
    let mut image = nes2_image_of(288, 0);
    image[16 + 0x10] = 0x66;
    let mut core = with_switches(&image, 0x10);
    core.write_memory(0x8020, 0x00);
    assert_eq!(core.read_memory(0x8000), 0x66);
}

/// `mapper319.cpp` `readPad`: `$5000-$5FFF` read the switches.
#[test]
fn mapper_319_reads_its_switches_at_5000() {
    let core = with_switches(&nes2_image_of(319, 0), 0x07);
    assert_eq!(core.read_memory(0x5000), 0x07);
}

/// `mapper196.cpp`, `mapper411.cpp` and `mapper412.cpp`: `$5000` reads the switches (412 its
/// low four bits).
#[test]
fn mmc3_boards_read_their_switches_at_5000() {
    assert_eq!(with_switches(&image_of(196), 0x5A).read_memory(0x5000), 0x5A);
    assert_eq!(with_switches(&nes2_image_of(411, 0), 0x5A).read_memory(0x5000), 0x5A);
    assert_eq!(with_switches(&nes2_image_of(412, 0), 0x5A).read_memory(0x5000), 0x0A);
}

/// `mapper361.cpp` and `mapper412.cpp`: `$6000-$7FFF` read the switches instead of the RAM.
#[test]
fn mmc3_boards_read_their_switches_at_6000() {
    let mut core = with_switches(&nes2_image_of(361, 0), 0x33);
    enable_ram(&mut core);
    assert_eq!(core.read_memory(0x6000), 0x33);
    let mut core = with_switches(&nes2_image_of(412, 0), 0x33);
    enable_ram(&mut core);
    assert_eq!(core.read_memory(0x7FFF), 0x03);
}

/// `mapper012.cpp` `readSolderPad`: `$4100` answers the switch word (the language of *Dragon Ball
/// Z 5*); without a word it answers the hard-wired Chinese bit as before.
#[test]
fn mapper_12_reads_its_language_from_the_switches() {
    let image = image_of(12);
    assert_eq!(with_switches(&image, 0).read_memory(0x4132), 0);
    assert_eq!(with_switches(&image, 1).read_memory(0x4132), 1);
    let core = machine_with(&image, "Plain.nes");
    assert_eq!(core.cartridge_switches(), None);
    assert_eq!(core.read_memory(0x4132), 1);
}

/// A mapper `number` image of 512 KiB PRG whose 8 KiB page `n` starts with the byte `n`; every
/// page loops at `$E100` and points its vectors there.
fn paged_image_of(number: u8) -> Vec<u8> {
    const PAGES: usize = 64;
    let mut image = vec![0u8; 16 + PAGES * 0x2000 + 0x2000];
    image[..4].copy_from_slice(b"NES\x1A");
    image[4] = u8::try_from(PAGES / 2).unwrap();
    image[5] = 1;
    image[6] = number << 4;
    image[7] = number & 0xF0;
    for page in 0..PAGES {
        let base = 16 + page * 0x2000;
        image[base] = u8::try_from(page).unwrap();
        image[base + 0x100..base + 0x103].copy_from_slice(&[0x4C, 0x00, 0xE1]);
        for vector in 0..3 {
            image[base + 0x1FFA + 2 * vector..base + 0x1FFC + 2 * vector]
                .copy_from_slice(&[0x00, 0xE1]);
        }
    }
    image
}

/// `mapper205.cpp` `writeReg`: with the pad closed, block 1 is taken as block 3; open, as
/// before.
#[test]
fn mapper_205_takes_block_1_as_block_3_with_its_pad_closed() {
    let image = paged_image_of(205);
    let page_after_block_1 = |core: &mut NesCore| {
        enable_ram(core);
        core.write_memory(0x6000, 0x01);
        core.read_memory(0x8000)
    };
    let open = page_after_block_1(&mut with_switches(&image, 0));
    let closed = page_after_block_1(&mut with_switches(&image, 1));
    let plain = page_after_block_1(&mut machine_with(&image, "Plain.nes"));
    assert_eq!(open, plain, "an open pad keeps the board as it was");
    assert_eq!(closed, 0x30, "block 3");
    assert_ne!(open, closed);
}

/// `mapper114.cpp`/`mapper115.cpp` `readSolderPad`: `$6002` answers the pads in D2-D0, open bus
/// above; a game the table does not list keeps the window as before.
#[test]
fn mappers_114_and_115_read_their_solder_pads_at_6002() {
    for number in [114, 115] {
        let image = image_of(number);
        let core = with_switches(&image, 0x05);
        assert_eq!(core.read_memory(0x6002) & 0x07, 0x05, "mapper {number}");
        let plain = machine_with(&image, "Plain.nes");
        assert_eq!(plain.cartridge_switches(), None);
        assert_eq!(
            plain.read_memory(0x6002),
            with_switches(&image, 0x05).read_memory(0x6001),
            "mapper {number}: open bus elsewhere and without a word"
        );
    }
}

/// `mapper519.cpp` `readPad`: in the DIP mode (a write with A6 set) `$8000-$FFFF` reads the
/// switches in place of the address's low nibble; without a word, none are set as before.
#[test]
fn mapper_519_reads_its_switches_in_the_low_nibble_of_the_address() {
    let mut image = nes2_image_of(519, 0);
    for (offset, byte) in image[16 + 3..16 + 16].iter_mut().enumerate() {
        *byte = 0x43 + u8::try_from(offset).unwrap();
    }
    let read = |core: &mut NesCore| {
        core.write_memory(0x8040, 0x00);
        core.read_memory(0x8000)
    };
    assert_eq!(read(&mut with_switches(&image, 0x05)), 0x45);
    assert_eq!(read(&mut machine_with(&image, "Plain.nes")), 0x4C, "offset 0, the JMP");
}

/// `mapper447.cpp` `trapRead`: with the outer register's D3 set and D2 clear, `$8000-$FFFF`
/// reads see the pads in A1-A0; an unlisted game reads the ROM as before.
#[test]
fn mapper_447_reads_its_pads_over_the_rom() {
    let mut image = nes2_image_of(447, 0);
    image[10] = 0x07;
    for (offset, byte) in image[16 + 3..16 + 16].iter_mut().enumerate() {
        *byte = 0x43 + u8::try_from(offset).unwrap();
    }
    let read = |core: &mut NesCore| {
        core.write_memory(0x6008, 0x00);
        core.read_memory(0x8000)
    };
    assert_eq!(read(&mut with_switches(&image, 0x03)), 0x43);
    assert_eq!(read(&mut machine_with(&image, "Plain.nes")), 0x4C);
    let mut nrom = with_switches(&image, 0x03);
    nrom.write_memory(0x600C, 0x00);
    assert_eq!(nrom.read_memory(0x8000), 0x4C, "D2 set: the NROM mode reads the ROM");
}

/// `mapper438.cpp` `sync0`: with the latched A7 and switch D0 set, `$8000-$FFFF` floats; with
/// D0 clear or for an unlisted game, the ROM is read as before.
#[test]
fn mapper_438_floats_the_rom_with_a7_and_its_switch() {
    let mut image = nes2_image_of(438, 0);
    image[16 + 0x80] = 0x5A;
    let read = |core: &mut NesCore| {
        core.write_memory(0x8080, 0x00);
        core.read_memory(0x8080)
    };
    let rom = read(&mut machine_with(&image, "Plain.nes"));
    assert_eq!(rom, 0x5A);
    assert_eq!(read(&mut with_switches(&image, 0)), rom);
    assert_ne!(read(&mut with_switches(&image, 1)), rom, "open bus");
}

/// `mapper287.cpp` `sync`: with the pad closed and the latched D2 set, `$8000-$FFFF` floats on
/// an image under 1 MiB; an unlisted game reads the ROM as before.
#[test]
fn mapper_287_floats_the_rom_with_its_pad_closed() {
    let image = nes2_image_of(287, 0);
    let read = |core: &mut NesCore| {
        core.write_memory(0x6004, 0x00);
        core.read_memory(0x8000)
    };
    let rom = read(&mut machine_with(&image, "Plain.nes"));
    assert_eq!(read(&mut with_switches(&image, 0)), rom);
    assert_ne!(read(&mut with_switches(&image, 1)), rom, "open bus");
}

/// NintendulatorNRS `APU_OneBus::IntRead`: with `$410B` at `$14` (Super Joy III), `$4017` D2 is
/// the switch word's D2; an unlisted game reads the port as before. A program reads the port
/// (a peek does not reach the controller ports) and stores the byte at `$0300`.
#[test]
fn one_bus_super_joy_iii_reads_its_switch_at_4017() {
    let program = |mode: u8| {
        let mut image = paged_image_of(0);
        image[6] = 0x00;
        image[7] = 0x08;
        image[8] = 0x01;
        let code = [
            0xA9, mode, 0x8D, 0x0B, 0x41, 0xAD, 0x17, 0x40, 0x8D, 0x00, 0x03, 0x4C, 0x05, 0xE1,
        ];
        for page in 0..64 {
            let base = 16 + page * 0x2000 + 0x100;
            image[base..base + code.len()].copy_from_slice(&code);
        }
        image
    };
    let bit = |image: &[u8], word: Option<u32>| {
        let mut core = match word {
            Some(word) => with_switches(image, word),
            None => machine_with(image, "Plain.nes"),
        };
        core.run_frame(0);
        core.run_frame(0);
        core.read_memory(0x0300) & 0x04
    };
    let super_joy = program(0x14);
    assert_eq!(bit(&super_joy, Some(0x04)), 0x04);
    assert_eq!(bit(&super_joy, Some(0x00)), 0x00);
    let plain = bit(&super_joy, None);
    assert_eq!(bit(&program(0x00), Some(0x04)), plain, "another $410B keeps the port");
}

/// `mapper134.cpp` `readSolderPad`: with `$6000` D6 set, `$8000-$FFFF` reads the switches; an
/// unlisted game keeps the ROM.
#[test]
fn mapper_134_reads_its_pad_over_the_rom() {
    let image = nes2_image_of(134, 0);
    let read = |core: &mut NesCore| {
        enable_ram(core);
        core.write_memory(0x6000, 0x40);
        core.read_memory(0x8000)
    };
    assert_eq!(read(&mut with_switches(&image, 0x5A)), 0x5A);
    assert_eq!(read(&mut machine_with(&image, "Plain.nes")), 0x4C);
}

/// `mapper637.cpp` (KL003): the board register is the address of a `$6000-$7FFF` write; its D3
/// makes `$8000-$FFFF` reads take A1-A0 from the pads (0 without a switch word).
#[test]
fn mapper_637_reads_its_pads_over_the_rom() {
    let mut image = nes2_image_of(637, 0);
    image[10] = 0x07;
    for (offset, byte) in image[16 + 3..16 + 16].iter_mut().enumerate() {
        *byte = 0x43 + u8::try_from(offset).unwrap();
    }
    let read = |core: &mut NesCore, at: u16| {
        core.write_memory(0x6008, 0x00);
        core.read_memory(at)
    };
    assert_eq!(read(&mut with_switches(&image, 0x03), 0x8000), 0x43);
    assert_eq!(read(&mut machine_with(&image, "Plain.nes"), 0x8003), 0x4C, "pads 0");
    let plain = machine_with(&image, "Plain.nes");
    assert_eq!(plain.read_memory(0x8000), 0x4C, "D3 clear reads the ROM");
}

/// `mapper637.cpp` `sync`: D2-D0 of the board register are the 128 KiB outer bank, and D2 with
/// D1 the NROM-128 mode on the chip's first bank.
#[test]
fn mapper_637_banks_its_prg_by_the_board_register() {
    let mut image = paged_image_of(0);
    image[6] = 0xD0;
    image[7] = 0x78;
    image[8] = 0x02;
    let mut core = machine_with(&image, "KL003.nes");
    core.write_memory(0x6001, 0x00);
    assert_eq!(core.read_memory(0x8000), 16, "outer bank 1: 16 KiB bank 8");
    core.write_memory(0x6006, 0x00);
    assert_eq!(core.read_memory(0xC000), core.read_memory(0x8000), "NROM-128");
    assert_eq!(core.read_memory(0x8000), 32, "outer bank 6: 16 KiB bank 48, 16 on 512 KiB");
}

/// NintendulatorNRS `mapper001.cpp` `readSwitch` (NES Test Station, NES20DB lot 10h): a mapper-1
/// game the switch table lists reads its switches at `$1000-$1FFF`, on a path of its own; an
/// unlisted one reads the console's RAM mirror as before. A program stores the read at `$0300`
/// and copies `$0300` to `$0301` through the `$1301` mirror's write side, which stays the RAM's.
#[test]
fn mapper_1_test_station_reads_its_switches_over_the_ram_mirror() {
    let mut image = paged_image_of(1);
    let code = [
        0xA9, 0x00, 0x85, 0x05, // LDA #0; STA $05
        0xAD, 0x05, 0x10, 0x8D, 0x00, 0x03, // LDA $1005; STA $0300
        0xA9, 0x3C, 0x8D, 0x01, 0x13, // LDA #$3C; STA $1301
        0x4C, 0x0F, 0xE1, // JMP *
    ];
    for page in 0..64 {
        let base = 16 + page * 0x2000 + 0x100;
        image[base..base + code.len()].copy_from_slice(&code);
    }
    let run = |core: &mut NesCore| {
        core.run_frame(0);
        core.run_frame(0);
        (core.read_memory(0x0300), core.read_memory(0x0301))
    };
    let mut station = with_switches(&image, 0xFD);
    assert_eq!(run(&mut station), (0xFD, 0x3C));
    let mut plain = machine_with(&image, "Plain.nes");
    assert_eq!(plain.cartridge_switches(), None);
    assert_eq!(run(&mut plain), (0x00, 0x3C));
    // A VS. System image (VS. Dr. Mario is a listed mapper-1 game) keeps its RAM and its path.
    let mut vs_image = image.clone();
    vs_image[7] |= 0x01;
    let mut vs = with_switches(&vs_image, 0xFD);
    assert!(vs.is_vs_system());
    assert_eq!(run(&mut vs).0, 0x00, "a VS image reads the RAM mirror");
}

/// A mapper 124 image: 512 KiB of PRG in 8 KiB pages numbered at their first byte, each running
/// `code` at `$E100`; 8 KiB of CHR-ROM.
fn mega_type3_image(code: &[u8]) -> Vec<u8> {
    let mut image = paged_image_of(124);
    for page in 0..64 {
        let base = 16 + page * 0x2000 + 0x100;
        image[base..base + code.len()].copy_from_slice(code);
    }
    image
}

/// `mapper124.cpp` `readRAM`/`writeRAM`: `$0000-$0FFF` is the cartridge's 4 KiB, so `$0805` is
/// no mirror of `$0005` there; `$1000-$1FFF` stays the console's.
#[test]
fn mapper_124_answers_the_console_ram_with_its_own() {
    let image = mega_type3_image(&[
        0xA9, 0x5A, 0x85, 0x05, // LDA #$5A; STA $05
        0xAD, 0x05, 0x08, 0x8D, 0x00, 0x03, // LDA $0805; STA $0300
        0x4C, 0x0A, 0xE1, // JMP *
    ]);
    let mut core = machine_with(&image, "MegaType3.nes");
    core.run_frame(0);
    core.run_frame(0);
    assert_eq!(core.read_memory(0x0005), 0x5A);
    assert_eq!(core.read_memory(0x0300), 0x00, "$0805 is the cartridge's own byte");
}

/// `mapper124.cpp` `readCoinDIP`: `$4F0F` reads the coin in D7 and the switches below, the
/// coin active low (Kevtris's notes, the control EPROM at `$5770`); the host's dropped coin
/// holds the line for a few frames.
#[test]
fn mapper_124_reads_its_coin_and_switches_at_4f0f() {
    let image = mega_type3_image(&[0x4C, 0x00, 0xE1]);
    let mut core = with_switches(&image, 0x03);
    assert_eq!(core.read_memory(0x4F0F), 0x83, "the coin line high at rest");
    core.vs_insert_coin(1);
    assert_eq!(core.read_memory(0x4F0F), 0x03, "low while the coin drops");
    for _ in 0..6 {
        core.run_frame(0);
    }
    assert_eq!(core.read_memory(0x4F0F), 0x83, "the coin is released");
    core.vs_set_coin(1, true);
    assert_eq!(core.read_memory(0x4F1F) & 0x80, 0x00);
}

/// `mapper124.cpp` `sync`: at power-on the BIOS is at `$8000` (32 KiB bank `$388 >> 3`, page 4
/// on 512 KiB) and at `$5000`; `$5001` D7 hands `$8000` to the UNROM mode, whose `$C000` is the
/// outer bank's last 16 KiB.
#[test]
fn mapper_124_maps_its_bios_then_its_unrom_mode() {
    let mut image = mega_type3_image(&[0x4C, 0x00, 0xE1]);
    // `$5000-$5FFF` is PRG offset `$385000`, `$05000` on 512 KiB.
    image[16 + 0x5000] = 0xB5;
    let mut core = machine_with(&image, "MegaType3.nes");
    assert_eq!(core.read_memory(0x8000), 4, "BIOS");
    assert_eq!(core.read_memory(0x5000), 0xB5, "the BIOS's 4 KiB at $5000");
    core.write_memory(0x5001, 0x80);
    assert_eq!(core.read_memory(0x8000), 0);
    assert_eq!(core.read_memory(0xC000), 14);
}

/// `mapper124.cpp` `sync`, MMC3 mode (`$5000` D5-D4 = 3): the chip's banks under the outer bank
/// `$5001` D4-D0 gives (`prgOR = mode[1] << 4`, in 8 KiB banks).
#[test]
fn mapper_124_runs_its_mmc3_inside_the_outer_bank() {
    let image = mega_type3_image(&[0x4C, 0x00, 0xE1]);
    let mut core = machine_with(&image, "MegaType3.nes");
    core.write_memory(0x5000, 0x30);
    core.write_memory(0x5001, 0x81);
    core.write_memory(0x8000, 0x06);
    core.write_memory(0x8001, 0x05);
    assert_eq!(core.read_memory(0x8000), 0x15, "page 5 of outer bank 1");
    assert_eq!(core.read_memory(0xE000), 0x1F, "the last page of the 256 KiB window");
}

/// NES20DB lot 10h: mapper 124 has a coin slot for the host's coin key; a plain NES game none.
#[test]
fn mapper_124_has_a_coin_slot() {
    let image = mega_type3_image(&[0x4C, 0x00, 0xE1]);
    assert!(machine_with(&image, "MegaType3.nes").has_coin_slot());
    assert!(!machine_with(&image_of(0), "Plain.nes").has_coin_slot());
}

/// `mapper134.cpp` `getPRGBank`: `$6001` D7 an NROM-256 mode on the chip's `$8000` bank, so
/// `$C000` is that bank's third 8 KiB page; `$6000` D7 then locks the registers.
#[test]
fn mapper_134_has_an_nrom_mode_and_a_lock() {
    let mut image = paged_image_of(0);
    image[6] = 0x60;
    image[7] = 0x80;
    let mut core = machine_with(&image, "M134.nes");
    enable_ram(&mut core);
    core.write_memory(0x6001, 0x80);
    assert_eq!(core.read_memory(0x8000), 0);
    assert_eq!(core.read_memory(0xC000), 2, "NROM-256 from the chip's bank 0");
    core.write_memory(0x6000, 0x80);
    core.write_memory(0x6001, 0x00);
    assert_eq!(core.read_memory(0xC000), 2, "locked: $6001 is no longer written");
}
