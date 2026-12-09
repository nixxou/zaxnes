//! Lot BARCODE (owner request, 2026-12-09): the two barcode readers of the Famicom, the Bandai
//! Datach's (in the base unit, mapper 157) and Epoch's Barcode Battler II on the expansion port
//! (Sunsoft's *Barcode World*). A game reads digits, not a picture: what the player gives is a
//! code, an EAN-13 or an EAN-8, which the reader sends the way its hardware does.
//!
//! References, read and not copied: FCEUX `boards/bandai.cpp` (`FCEUI_DatachSet`, the bars and
//! their timing) and `input/bworld.cpp` (the Barcode Battler's bytes); BizHawk's
//! `DatachBarcode.cs`, from Nestopia, agrees on the bars. Where the two differ FCEUX is
//! followed: thirteen digits are sent as they are, check digit included (*Battle Rush* prints
//! codes whose check digit is its own), and an EAN-8's check digit has the standard weights
//! (3 on the first digit), which BizHawk's has the other way round.

/// The number of CPU cycles one module (one bar or space of the narrowest width) lasts on the
/// Datach's output: FCEUX and BizHawk both say 1000.
pub const DATACH_CYCLES_PER_MODULE: u16 = 1000;

/// The digits of a code a reader takes, `0` to `9` each: 13 or 12 for an EAN-13 (the check
/// digit added to 12), 8 or 7 for an EAN-8 (the check digit added to 7, and recomputed on 8, as
/// FCEUX does). None for anything else.
#[must_use]
pub fn parse(text: &str) -> Option<Vec<u8>> {
    let digits: Vec<u8> = text
        .trim()
        .bytes()
        .map(|byte| byte.wrapping_sub(b'0'))
        .collect();
    if digits.iter().any(|digit| *digit > 9) {
        return None;
    }
    match digits.len() {
        13 => Some(digits),
        12 => {
            let mut digits = digits;
            digits.push(ean13_check(&digits));
            Some(digits)
        }
        7 | 8 => {
            let mut digits = digits[..7].to_vec();
            digits.push(ean8_check(&digits));
            Some(digits)
        }
        _ => None,
    }
}

/// The check digit of the first twelve digits of an EAN-13: weight 1 on the first, 3 on the
/// second, and so on.
#[must_use]
pub fn ean13_check(digits: &[u8]) -> u8 {
    let sum: u32 = digits
        .iter()
        .take(12)
        .enumerate()
        .map(|(index, digit)| u32::from(*digit) * if index % 2 == 1 { 3 } else { 1 })
        .sum();
    // `sum % 10` is under 10.
    #[allow(clippy::cast_possible_truncation)]
    let check = ((10 - sum % 10) % 10) as u8;
    check
}

/// The check digit of the first seven digits of an EAN-8: weight 3 on the first, 1 on the
/// second, and so on.
#[must_use]
pub fn ean8_check(digits: &[u8]) -> u8 {
    let sum: u32 = digits
        .iter()
        .take(7)
        .enumerate()
        .map(|(index, digit)| u32::from(*digit) * if index % 2 == 0 { 3 } else { 1 })
        .sum();
    #[allow(clippy::cast_possible_truncation)]
    let check = ((10 - sum % 10) % 10) as u8;
    check
}

/// Whether the thirteen or eight `digits` end with their standard check digit.
#[must_use]
pub fn check_is_standard(digits: &[u8]) -> bool {
    match digits.len() {
        13 => digits[12] == ean13_check(digits),
        8 => digits[7] == ean8_check(digits),
        _ => false,
    }
}

/// An EAN-13 from twelve digits, its check digit added: what a "random code" button gives.
#[must_use]
pub fn ean13_from(first_twelve: [u8; 12]) -> String {
    let mut digits: Vec<u8> = first_twelve.iter().map(|digit| digit % 10).collect();
    digits.push(ean13_check(&digits));
    digits
        .iter()
        .map(|digit| char::from(b'0' + digit))
        .collect()
}

/// The parity of the six left digits of an EAN-13, by its first digit: `true` for the even set.
const PREFIX_EVEN: [[bool; 6]; 10] = [
    [false, false, false, false, false, false],
    [false, false, true, false, true, true],
    [false, false, true, true, false, true],
    [false, false, true, true, true, false],
    [false, true, false, false, true, true],
    [false, true, true, false, false, true],
    [false, true, true, true, false, false],
    [false, true, false, true, false, true],
    [false, true, false, true, true, false],
    [false, true, true, false, true, false],
];

/// The seven modules of each digit, 1 a bar: the left odd set (L), the left even set (G), the
/// right set (R) of the EAN standard.
const LEFT_ODD: [[u8; 7]; 10] = [
    [0, 0, 0, 1, 1, 0, 1],
    [0, 0, 1, 1, 0, 0, 1],
    [0, 0, 1, 0, 0, 1, 1],
    [0, 1, 1, 1, 1, 0, 1],
    [0, 1, 0, 0, 0, 1, 1],
    [0, 1, 1, 0, 0, 0, 1],
    [0, 1, 0, 1, 1, 1, 1],
    [0, 1, 1, 1, 0, 1, 1],
    [0, 1, 1, 0, 1, 1, 1],
    [0, 0, 0, 1, 0, 1, 1],
];
const LEFT_EVEN: [[u8; 7]; 10] = [
    [0, 1, 0, 0, 1, 1, 1],
    [0, 1, 1, 0, 0, 1, 1],
    [0, 0, 1, 1, 0, 1, 1],
    [0, 1, 0, 0, 0, 0, 1],
    [0, 0, 1, 1, 1, 0, 1],
    [0, 1, 1, 1, 0, 0, 1],
    [0, 0, 0, 0, 1, 0, 1],
    [0, 0, 1, 0, 0, 0, 1],
    [0, 0, 0, 1, 0, 0, 1],
    [0, 0, 1, 0, 1, 1, 1],
];
const RIGHT: [[u8; 7]; 10] = [
    [1, 1, 1, 0, 0, 1, 0],
    [1, 1, 0, 0, 1, 1, 0],
    [1, 1, 0, 1, 1, 0, 0],
    [1, 0, 0, 0, 0, 1, 0],
    [1, 0, 1, 1, 1, 0, 0],
    [1, 0, 0, 1, 1, 1, 0],
    [1, 0, 1, 0, 0, 0, 0],
    [1, 0, 0, 0, 1, 0, 0],
    [1, 0, 0, 1, 0, 0, 0],
    [1, 1, 1, 0, 1, 0, 0],
];

/// The modules a scan of `digits` (13 or 8, as [`parse`] gives them) passes under the Datach's
/// head, 1 a bar: a quiet zone of 32, the guard, the digits, the centre guard, the digits, the
/// guard, a quiet zone of 32.
#[must_use]
pub fn modules(digits: &[u8]) -> Vec<u8> {
    let mut out = vec![0; 32];
    out.extend([1, 0, 1]);
    let centre = [0, 1, 0, 1, 0];
    if digits.len() == 13 {
        let parity = PREFIX_EVEN[usize::from(digits[0])];
        for (index, digit) in digits[1..7].iter().enumerate() {
            let table = if parity[index] { &LEFT_EVEN } else { &LEFT_ODD };
            out.extend(table[usize::from(*digit)]);
        }
        out.extend(centre);
        for digit in &digits[7..13] {
            out.extend(RIGHT[usize::from(*digit)]);
        }
    } else {
        for digit in &digits[..4] {
            out.extend(LEFT_ODD[usize::from(*digit)]);
        }
        out.extend(centre);
        for digit in &digits[4..8] {
            out.extend(RIGHT[usize::from(*digit)]);
        }
    }
    out.extend([1, 0, 1]);
    out.extend([0; 32]);
    out
}

/// The Datach's reader: the modules of the card being swiped, one per
/// [`DATACH_CYCLES_PER_MODULE`] CPU cycles from the cycle of the swipe, answered on bit 3 of
/// `$6000-$7FFF` (a space reads 1, a bar 0, as FCEUX has it), 0 once the card has passed.
///
/// Where the card is comes from the CPU cycle counter, as Mesen 2 does it, not from a count of
/// its own: the counter is part of the core state, so a restore (run-ahead, rollback, a
/// savestate) puts the card back where it was at that cycle. The card itself is **transient**,
/// outside the savestate (`docs/review/FIDELITY-LEADS.md`, BC5).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DatachReader {
    modules: Vec<u8>,
    /// The CPU cycle of the swipe.
    start: i64,
}

impl DatachReader {
    /// Swipes the card of `digits` (as [`parse`] gives them) on CPU cycle `cycle`.
    pub fn swipe(&mut self, digits: &[u8], cycle: i64) {
        self.modules = modules(digits);
        self.start = cycle;
    }

    /// The module under the head on CPU cycle `cycle`: none before the first one, past the
    /// last, or with no card.
    fn step(&self, cycle: i64) -> Option<usize> {
        if self.modules.is_empty() {
            return None;
        }
        let elapsed = cycle - self.start;
        if elapsed < 0 {
            // A restore to before the swipe: the card is not there yet.
            return None;
        }
        usize::try_from(elapsed / i64::from(DATACH_CYCLES_PER_MODULE)).ok()
    }

    /// Whether a card is passing on CPU cycle `cycle`.
    #[must_use]
    pub fn is_reading(&self, cycle: i64) -> bool {
        self.step(cycle)
            .is_some_and(|step| step <= self.modules.len())
    }

    /// Bit 3 of a `$6000-$7FFF` read on CPU cycle `cycle`: 1 (a space) from the swipe to the
    /// first module, then each module's, then 0.
    #[must_use]
    pub fn output(&self, cycle: i64) -> u8 {
        match self.step(cycle) {
            Some(0) => 0x08,
            Some(step) => self
                .modules
                .get(step - 1)
                .map_or(0, |module| (module ^ 1) << 3),
            None => 0,
        }
    }
}

/// The bytes the Barcode Battler II sends for a code: its thirteen digits as text (an EAN-8
/// left-padded with zeros, an approximation recorded in FIDELITY-LEADS), then `SUNSOFT`
/// (FCEUX `bworld.cpp`).
#[must_use]
pub fn battler_bytes(digits: &[u8]) -> [u8; 20] {
    let mut bytes = [b'0'; 20];
    let start = 13 - digits.len().min(13);
    for (index, digit) in digits.iter().take(13).enumerate() {
        bytes[start + index] = b'0' + digit;
    }
    bytes[13..].copy_from_slice(b"SUNSOFT");
    bytes
}

/// Epoch's Barcode Battler II on the Famicom's expansion port: once a card is swiped, each read
/// of `$4017` gives the next bit on D2, as FCEUX's `bworld.cpp` does it: a start bit, then the
/// eight bits of each of the twenty bytes from the lowest, inverted, then a stop bit.
///
/// **Transient**, as [`DatachReader`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BarcodeBattler {
    bytes: [u8; 20],
    /// Where the sequence is: 0 the start, 1 a byte's start bit, 2 its data bits, 3 its end.
    step: u8,
    byte: usize,
    bits: u8,
    count: u8,
    reading: bool,
}

impl BarcodeBattler {
    /// Swipes the card of `digits` (as [`parse`] gives them).
    pub fn swipe(&mut self, digits: &[u8]) {
        *self = Self {
            bytes: battler_bytes(digits),
            reading: true,
            ..Self::default()
        };
    }

    /// Whether a card is being sent.
    #[must_use]
    pub const fn is_reading(&self) -> bool {
        self.reading
    }

    /// A read of `$4017`: bit 2 of its answer.
    pub fn read(&mut self) -> u8 {
        if !self.reading {
            return 0;
        }
        match self.step {
            0 => {
                self.step = 1;
                self.byte = 0;
                0x04
            }
            1 => {
                self.step = 2;
                self.bits = self.bytes[self.byte];
                self.count = 0;
                0x04
            }
            2 => {
                let bit = ((self.bits & 1) ^ 1) << 2;
                self.bits >>= 1;
                self.count += 1;
                if self.count > 7 {
                    self.step = 3;
                }
                bit
            }
            _ => {
                self.byte += 1;
                if self.byte > 19 {
                    self.reading = false;
                } else {
                    self.step = 1;
                }
                0
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_are_completed_as_fceux_does() {
        // 12 digits: the check digit is added.
        assert_eq!(
            Some(vec![4, 9, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 4]),
            parse("490123456789")
        );
        // 13 digits stay as typed, a non-standard check digit included (Battle Rush).
        assert_eq!(
            Some(vec![4, 9, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 0]),
            parse("4901234567890")
        );
        // An EAN-8: 9638507 gives 4 (the standard example), recomputed on 8 digits.
        assert_eq!(Some(vec![9, 6, 3, 8, 5, 0, 7, 4]), parse("9638507"));
        assert_eq!(parse("9638507"), parse("96385071"));
        assert_eq!(None, parse("12345"));
        assert_eq!(None, parse("49012345678a"));
        assert!(check_is_standard(&parse("490123456789").unwrap()));
        assert!(!check_is_standard(&parse("4901234567890").unwrap()));
        assert_eq!(
            "4901234567894",
            ean13_from([4, 9, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9])
        );
    }

    #[test]
    fn an_ean_13_has_95_modules_between_its_quiet_zones() {
        let digits = parse("490123456789").unwrap();
        let bars = modules(&digits);
        assert_eq!(32 + 95 + 32, bars.len());
        assert_eq!(&[1, 0, 1], &bars[32..35]);
        assert_eq!(&[1, 0, 1], &bars[32 + 92..32 + 95]);
        assert_eq!(32 + 67 + 32, modules(&parse("9638507").unwrap()).len());
    }

    #[test]
    fn the_datach_sends_a_module_every_thousand_cycles() {
        let mut reader = DatachReader::default();
        assert_eq!(0, reader.output(0));
        let start = 5_000;
        reader.swipe(&parse("490123456789").unwrap(), start);
        let at = |step: i64| start + step * i64::from(DATACH_CYCLES_PER_MODULE);
        // Before the swipe's cycle (a restore to an earlier frame): nothing.
        assert_eq!(0, reader.output(start - 1));
        assert_eq!(0x08, reader.output(start));
        // The quiet zone reads as spaces, the guard's first bar 33 modules in.
        assert_eq!(0x08, reader.output(at(1)));
        assert_eq!(0, reader.output(at(33)));
        assert_eq!(0x08, reader.output(at(34)));
        assert!(reader.is_reading(at(159)));
        assert!(!reader.is_reading(at(160)));
        assert_eq!(0, reader.output(at(160)));
    }

    #[test]
    fn the_barcode_battler_sends_its_bytes_bit_by_bit() {
        let mut battler = BarcodeBattler::default();
        assert_eq!(0, battler.read());
        battler.swipe(&parse("490123456789").unwrap());
        let mut received = Vec::new();
        assert_eq!(0x04, battler.read());
        for _ in 0..20 {
            assert_eq!(0x04, battler.read());
            let mut byte = 0_u8;
            for bit in 0..8 {
                // Inverted on the line.
                byte |= u8::from(battler.read() == 0) << bit;
            }
            received.push(byte);
            assert_eq!(0, battler.read());
        }
        assert!(!battler.is_reading());
        assert_eq!(b"4901234567894SUNSOFT".to_vec(), received);
    }
}
