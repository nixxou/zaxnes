//! JRA-PAT's line format: digits only, two digits to a byte through a substitution table, each
//! block sent twice.
//!
//! The cartridge (bank 3, encoder at `$B0C8`, decoder at `$B17A`) packs its message, an ASCII
//! string of decimal digits, two digits at a time: the pair `hl` becomes `PAIR[10 * h + l]`, a
//! lone last digit `d` becomes `LONE[d]`. A frame is `$02`, the block, `>`, the same block
//! again, `>`, then `$0D`; the receiver compares the two copies. The tables are the cartridge's
//! own (`$B24F`, 110 bytes): none of their bytes is `$02`, `>` or `$0D`.

/// The byte of each digit pair `00` to `99`.
const PAIR: [u8; 100] = [
    0x94, 0x62, 0x49, 0x79, 0x25, 0x32, 0x4C, 0xCD, 0xFD, 0xE5, //
    0xB3, 0xBA, 0x9D, 0x5E, 0x6B, 0x76, 0x92, 0x70, 0x98, 0xF1, //
    0x73, 0x38, 0xDC, 0x2F, 0xC7, 0x97, 0x91, 0x40, 0xD0, 0xDA, //
    0x7A, 0x57, 0x75, 0xD3, 0xBF, 0xB9, 0x86, 0x54, 0xA2, 0xB5, //
    0xAE, 0x6D, 0x68, 0x46, 0x51, 0xC1, 0xF8, 0x8C, 0x2A, 0xAB, //
    0xFB, 0xD5, 0xE9, 0xA7, 0xDF, 0x8A, 0x43, 0xB0, 0xF2, 0x3D, //
    0x58, 0x61, 0xC4, 0x8F, 0xD6, 0x23, 0x80, 0xF4, 0xC8, 0x9E, //
    0xEF, 0xB6, 0xBC, 0x85, 0xE0, 0x34, 0x3B, 0x5D, 0xA4, 0xCE, //
    0x26, 0xF7, 0xA8, 0x52, 0x9B, 0x4F, 0xEC, 0x2C, 0x31, 0xE3, //
    0x64, 0x89, 0xAD, 0xA1, 0x45, 0x67, 0xD9, 0x29, 0x20, 0x5B, //
];

/// The byte of a lone last digit `0` to `9`.
const LONE: [u8; 10] = [0xCB, 0x6E, 0xFE, 0xC2, 0xE6, 0x83, 0x37, 0x4A, 0xEA, 0x7C];

/// The digits, by value.
const DIGIT: [char; 10] = ['0', '1', '2', '3', '4', '5', '6', '7', '8', '9'];

/// Start of a frame.
pub const STX: u8 = 0x02;
/// End of a block.
pub const END: u8 = b'>';
/// End of a frame.
pub const CR: u8 = 0x0D;

/// The bytes of a digit string. Anything but `0-9` is taken as `0`.
#[must_use]
pub fn encode(digits: &str) -> Vec<u8> {
    let values: Vec<usize> = digits
        .bytes()
        .map(|b| {
            if b.is_ascii_digit() {
                usize::from(b - b'0')
            } else {
                0
            }
        })
        .collect();
    values
        .chunks(2)
        .map(|pair| match pair {
            [high, low] => PAIR[10 * high + low],
            [lone] => LONE[*lone],
            _ => unreachable!(),
        })
        .collect()
}

/// The digits of a block, `None` when a byte is not in the tables.
#[must_use]
pub fn decode(bytes: &[u8]) -> Option<String> {
    let mut digits = String::with_capacity(bytes.len() * 2);
    for &byte in bytes {
        if let Some(pair) = PAIR.iter().position(|&b| b == byte) {
            digits.push(DIGIT[pair / 10]);
            digits.push(DIGIT[pair % 10]);
        } else {
            let lone = LONE.iter().position(|&b| b == byte)?;
            digits.push(DIGIT[lone]);
        }
    }
    Some(digits)
}

/// A whole frame for a digit string: the block twice.
#[must_use]
pub fn frame(digits: &str) -> Vec<u8> {
    let block = encode(digits);
    let mut bytes = Vec::with_capacity(block.len() * 2 + 4);
    bytes.push(STX);
    for _ in 0..2 {
        bytes.extend_from_slice(&block);
        bytes.push(END);
    }
    bytes.push(CR);
    bytes
}

/// Gathers the console's bytes into messages.
#[derive(Debug, Default)]
pub struct FrameReader {
    blocks: Vec<Vec<u8>>,
    current: Option<Vec<u8>>,
}

/// What a frame held.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Message {
    /// The message's digits (its copies agree).
    Digits(String),
    /// The copies disagree, or a byte is not in the tables.
    Garbled,
}

impl FrameReader {
    /// Takes bytes; the messages they complete.
    pub fn push(&mut self, bytes: &[u8]) -> Vec<Message> {
        let mut messages = Vec::new();
        for &byte in bytes {
            match byte {
                STX => {
                    self.blocks.clear();
                    self.current = Some(Vec::new());
                }
                END => {
                    if let Some(block) = self.current.take() {
                        self.blocks.push(block);
                        self.current = Some(Vec::new());
                    }
                }
                CR => {
                    self.current = None;
                    let blocks = std::mem::take(&mut self.blocks);
                    if blocks.is_empty() {
                        continue;
                    }
                    let agree = blocks.windows(2).all(|pair| pair[0] == pair[1]);
                    messages.push(match decode(&blocks[0]) {
                        Some(digits) if agree => Message::Digits(digits),
                        _ => Message::Garbled,
                    });
                }
                _ => {
                    if let Some(block) = self.current.as_mut() {
                        block.push(byte);
                    }
                }
            }
        }
        messages
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tables_round_trip() {
        for n in 0..100 {
            let digits = format!("{n:02}");
            assert_eq!(decode(&encode(&digits)).unwrap(), digits);
        }
        for n in 0..10 {
            let digits = format!("12{n}");
            assert_eq!(decode(&encode(&digits)).unwrap(), digits);
        }
    }

    #[test]
    fn the_cartridges_login_frame_reads_back() {
        // What JRA-PAT sent in the probe (subscriber 12345678, password 1234, 1970/01/01).
        let block = [
            0xBA, 0x73, 0x73, 0x5E, 0x94, 0x94, 0x94, 0x94, 0x94, 0x94, 0x94, 0x9D, 0xBF, 0x43,
            0xA4, 0x94, 0x94, 0x9D, 0xBF, 0xFD, 0xF1, 0xEF, 0x62, 0x62, 0x94, 0x94, 0xCB,
        ];
        let mut bytes = vec![STX];
        bytes.extend_from_slice(&block);
        bytes.push(END);
        bytes.extend_from_slice(&block);
        bytes.push(END);
        bytes.push(CR);
        let mut reader = FrameReader::default();
        assert_eq!(
            reader.push(&bytes),
            vec![Message::Digits(
                "11202013000000000000001234567800001234081970010100000".into()
            )]
        );
        assert_eq!(
            frame("11202013000000000000001234567800001234081970010100000"),
            bytes
        );
    }

    #[test]
    fn copies_that_disagree_are_garbled() {
        let mut bytes = vec![STX, 0x94, END, 0x62, END, CR];
        assert_eq!(FrameReader::default().push(&bytes), vec![Message::Garbled]);
        bytes[1] = 0x00;
        bytes[3] = 0x00;
        assert_eq!(FrameReader::default().push(&bytes), vec![Message::Garbled]);
    }
}
