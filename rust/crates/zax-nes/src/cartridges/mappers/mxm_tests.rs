use super::*;
use crate::cartridges::mappers::IrqBoard;
use crate::cartridges::Board;
use crate::rom::RomImage;

#[test]
fn a_palette_fills_the_four_quadrants_of_an_attribute_byte() {
    assert_eq!(repeat_palette(0), 0x00);
    assert_eq!(repeat_palette(2), 0xAA);
    assert_eq!(repeat_palette(3), 0xFF);
}

#[test]
fn bank_bytes_replace_one_half_of_the_word() {
    let mut bank = 0x1234;
    set_bank_byte(&mut bank, true, 0xAB);
    assert_eq!(bank, 0xAB34);
    set_bank_byte(&mut bank, false, 0xCD);
    assert_eq!(bank, 0xABCD);
}

/// A ROM image with these sizes and this header. `ram` and `chr_ram` are the NES 2.0 shift
/// counts of byte 10 and 11 (0 for none); `nes20` false writes an iNES 1.0 header.
fn image(
    mapper: u16,
    submapper: u8,
    prg: usize,
    chr: usize,
    byte6_low: u8,
    ram: u8,
    nes20: bool,
) -> Vec<u8> {
    let mut image = vec![0u8; 16 + prg + chr];
    image[..4].copy_from_slice(b"NES\x1A");
    let prg_units = prg / 0x4000;
    let chr_units = chr / 0x2000;
    image[4] = u8::try_from(prg_units & 0xFF).unwrap();
    image[5] = u8::try_from(chr_units & 0xFF).unwrap();
    image[6] = (u8::try_from(mapper & 0x0F).unwrap() << 4) | byte6_low;
    image[7] = u8::try_from(mapper & 0xF0).unwrap();
    if nes20 {
        image[7] |= 0x08;
        image[8] = (submapper << 4) | u8::try_from((mapper >> 8) & 0x0F).unwrap();
        image[9] = u8::try_from(((chr_units >> 8) << 4) | (prg_units >> 8)).unwrap();
        image[10] = ram;
        image[11] = 0x07; // 8 KiB of CHR-RAM, as every MXM-1 header declares.
    }
    image
}

fn board_of(image: &[u8]) -> Option<Board> {
    let rom = RomImage::try_load(image, "collision.nes").ok()?;
    Cartridge::create(rom)
        .ok()
        .map(|mut cartridge| cartridge.board_mut().clone())
}

/// Lot MXM's numbers are the developer's own, and two of them were taken (800 by
/// NintendulatorNRS's FlameCyclone multicart, 220 by FCEUX for debugging; 128 is the old number
/// of the T-262 multicarts, now 265). Each release's header takes its board; the other users'
/// headers do not.
#[test]
fn the_mxm_boards_take_their_releases_headers_and_no_other() {
    let four_screen_battery = 0x0A;
    // Former Dawn (both v3.2 builds): 4 MiB of PRG, 1 MiB of WorkRAM, four-screen.
    let former_dawn = image(
        800,
        0,
        0x40_0000,
        0x40_0000,
        four_screen_battery,
        0x0E,
        true,
    );
    assert!(matches!(
        board_of(&former_dawn),
        Some(Board::IrqBoard(IrqBoard::Mxm(_)))
    ));
    // The FlameCyclone multicart of the cartridge database (64201CFC): 512 KiB + 512 KiB, no RAM.
    let flame = image(800, 0, 0x8_0000, 0x8_0000, 0, 0, true);
    assert!(!matches!(
        board_of(&flame),
        Some(Board::IrqBoard(IrqBoard::Mxm(_)))
    ));
    // An iNES 1.0 800 cannot exist (the number does not fit), and a NES 2.0 800 with RAM but
    // not four-screen is not Former Dawn either.
    let no_four_screen = image(800, 0, 0x40_0000, 0x40_0000, 0x02, 0x0E, true);
    assert!(!matches!(
        board_of(&no_four_screen),
        Some(Board::IrqBoard(IrqBoard::Mxm(_)))
    ));

    // Hover Boots: 801, its own number.
    let hover_boots = image(801, 0, 0x40_0000, 0x40_0000, 0x1A & 0x0F, 0x0E, true);
    assert!(matches!(
        board_of(&hover_boots),
        Some(Board::IrqBoard(IrqBoard::Mxm(_)))
    ));

    // Bad Apple: NES 2.0 128, 2 MiB + 256 KiB.
    let bad_apple = image(128, 0, 0x20_0000, 0x4_0000, 0x0A, 0, true);
    assert!(matches!(
        board_of(&bad_apple),
        Some(Board::IrqBoard(IrqBoard::Mxm128(_)))
    ));
    // An old iNES 128 (a T-262 multicart before the number moved to 265).
    let t262 = image(128, 0, 0x4_0000, 0, 0, 0, false);
    assert!(!matches!(
        board_of(&t262),
        Some(Board::IrqBoard(IrqBoard::Mxm128(_)))
    ));

    // House of Truth for the N8 Pro: NES 2.0 220.1, 32 KiB + 24 KiB.
    let house_of_truth = image(220, 1, 0x8000, 0x6000, 0x08, 0, true);
    assert!(matches!(
        board_of(&house_of_truth),
        Some(Board::IrqBoard(IrqBoard::Mxm0(_)))
    ));
    // Its N8 build (512 KiB of CHR, MX13), an iNES 220 (FCEUX's debugging number) and a
    // NES 2.0 220.0: none is the MXM-0.
    for other in [
        image(220, 1, 0x8000, 0x8_0000, 0x08, 0, true),
        image(220, 0, 0x8000, 0x6000, 0x08, 0, false),
        image(220, 0, 0x8000, 0x6000, 0x08, 0, true),
    ] {
        assert!(!matches!(
            board_of(&other),
            Some(Board::IrqBoard(IrqBoard::Mxm0(_)))
        ));
    }
}
