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
    let mut read = |word: u32| {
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
