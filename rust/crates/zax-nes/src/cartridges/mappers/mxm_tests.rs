use super::*;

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
