//! The Battle Box of IGS on the Famicom's expansion port: a 512-byte serial EEPROM some games keep
//! their saves in. `MesenCE` `BattleBox.h` (read, not copied): 256 words of 16 bits in two chips
//! of 128, picked by a select line a read toggles after a write with bit 0 set; `$4016` bit 0
//! rising clocks one bit of a 16-bit command in (a read, a write, an erase, a lock, an unlock)
//! or of a word to write; `$4017` answers D3 the bit of the word being read and D4 a line that
//! toggles on every read.

/// The size of the Battle Box, in bytes.
pub const BATTLE_BOX_BYTES: usize = 0x200;

/// The Battle Box's state: its words and where its serial exchange is.
#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)] // the chip's own lines and flags
pub struct BattleBox {
    words: [u16; BATTLE_BOX_BYTES / 2],
    last_write: u8,
    address: u8,
    chip_select: bool,
    write_enabled: bool,
    is_read: bool,
    is_write: bool,
    output: u8,
    input: u16,
    position: u8,
}

impl BattleBox {
    /// A Battle Box holding `data` (shorter data padded with zeros), words little-endian.
    #[must_use]
    pub fn new(data: &[u8]) -> Self {
        let mut words = [0_u16; BATTLE_BOX_BYTES / 2];
        for (index, word) in words.iter_mut().enumerate() {
            let low = data.get(index * 2).copied().unwrap_or(0);
            let high = data.get(index * 2 + 1).copied().unwrap_or(0);
            *word = u16::from_le_bytes([low, high]);
        }
        Self {
            words,
            last_write: 0,
            address: 0,
            chip_select: false,
            write_enabled: false,
            is_read: false,
            is_write: false,
            output: 0,
            input: 0,
            position: 0,
        }
    }

    /// Its content, words little-endian.
    #[must_use]
    pub fn data(&self) -> Vec<u8> {
        self.words
            .iter()
            .flat_map(|word| word.to_le_bytes())
            .collect()
    }

    fn slot(&self) -> usize {
        (if self.chip_select { 0x80 } else { 0 }) | usize::from(self.address & 0x7F)
    }

    /// A read of `$4017`.
    pub fn read(&mut self) -> u8 {
        if self.last_write & 0x01 != 0 {
            self.chip_select = !self.chip_select;
            self.input = 0;
            self.position = 0;
        }
        self.output ^= 0x01;
        let read_bit = if self.is_read {
            u8::from((self.words[self.slot()] >> self.position) & 1 != 0) << 3
        } else {
            0
        };
        read_bit | (self.output << 4)
    }

    /// A write of `$4016`.
    pub fn write(&mut self, value: u8) {
        if value & 0x01 != 0 && self.last_write & 0x01 == 0 {
            // The clock: one bit in.
            let bit = 1_u16 << self.position;
            self.input = (self.input & !bit) | (u16::from(self.output) << self.position);
            self.position += 1;
            if self.position > 15 {
                if self.is_write {
                    let slot = self.slot();
                    self.words[slot] = self.input;
                    self.is_write = false;
                } else {
                    self.is_read = false;
                    let [low, high] = self.input.to_le_bytes();
                    let address = low & 0x7F;
                    let command = (high & 0x7F) ^ 0x7F;
                    match command {
                        0x01 => {
                            self.address = address;
                            self.is_read = true;
                        }
                        0x06 if self.write_enabled => {
                            self.address = address;
                            self.is_write = true;
                        }
                        0x0C if self.write_enabled => self.words = [0; BATTLE_BOX_BYTES / 2],
                        0x09 => self.write_enabled = true,
                        0x0B => self.write_enabled = false,
                        _ => {}
                    }
                }
                self.position = 0;
            }
        }
        self.last_write = value;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn its_content_goes_out_as_it_came_in() {
        let mut data = vec![0_u8; BATTLE_BOX_BYTES];
        data[3] = 0x12;
        let battle_box = BattleBox::new(&data);
        assert_eq!(data, battle_box.data());
        assert_eq!(BATTLE_BOX_BYTES, BattleBox::new(&[]).data().len());
    }

    #[test]
    fn each_read_toggles_the_output_line() {
        let mut battle_box = BattleBox::new(&[]);
        assert_eq!(0x10, battle_box.read());
        assert_eq!(0x00, battle_box.read());
    }
}
