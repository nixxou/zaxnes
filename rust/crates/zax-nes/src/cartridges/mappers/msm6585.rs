//! The OKI MSM6585 ADPCM speech chip of mapper 594's Rinco FSG2 board, fed by a 1 KiB FIFO
//! (NES20DB lot 8).
//!
//! NintendulatorNRS `Hardware/Sound/s_MSM6585.cpp` and `Hardware/h_FIFO.cpp` (read, not copied)
//! are the reference. The chip takes a byte from the FIFO every other sample, high nibble first,
//! and steps its 12-bit signal by the OKI (Dialogic) ADPCM table: the 49 step sizes of the
//! datasheet, each difference `s/8 + s/4·b0 + s/2·b1 + s·b2`, negated by b3. The sample rate is
//! 4, 8, 16 or 32 kHz (`$5001` D6-D7). The reference low-passes the output (a fourth-order
//! Butterworth at 0.4 times the rate); here the steps go to the mixer as they are
//! (FIDELITY-LEADS NS17).
use crate::state::{InvalidState, StateReader, StateWriter};

/// The datasheet's 49 step sizes.
const STEP_SIZES: [i16; 49] = [
    16, 17, 19, 21, 23, 25, 28, 31, 34, 37, 41, 45, 50, 55, 60, 66, 73, 80, 88, 97, 107, 118, 130,
    143, 157, 173, 190, 209, 230, 253, 279, 307, 337, 371, 408, 449, 494, 544, 598, 658, 724, 796,
    876, 963, 1060, 1166, 1282, 1411, 1552,
];

/// How the step index moves for the nibble's magnitude.
const INDEX_SHIFT: [i8; 8] = [-1, -1, -1, -1, 2, 4, 6, 8];

/// The CPU clock the reference runs the chip against.
const HOST_CLOCK: i32 = 1_789_773;

/// The FIFO's size.
const FIFO_SIZE: usize = 1024;

/// The chip and its FIFO.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Msm6585 {
    fifo: Box<[u8; FIFO_SIZE]>,
    front: usize,
    back: usize,
    second_nibble: bool,
    input: u8,
    signal: i16,
    count: i32,
    rate: i32,
    step: u8,
}

impl Default for Msm6585 {
    fn default() -> Self {
        let mut chip = Self {
            fifo: Box::new([0; FIFO_SIZE]),
            front: 0,
            back: 0,
            second_nibble: false,
            input: 0,
            signal: 0,
            count: 0,
            rate: 4000,
            step: 0,
        };
        chip.reset();
        chip
    }
}

impl Msm6585 {
    /// The difference a nibble makes at step `step`.
    fn difference(step: u8, nibble: u8) -> i16 {
        let size = STEP_SIZES[usize::from(step)];
        let mut value = size / 8;
        if nibble & 1 != 0 {
            value += size / 4;
        }
        if nibble & 2 != 0 {
            value += size / 2;
        }
        if nibble & 4 != 0 {
            value += size;
        }
        if nibble & 8 != 0 {
            -value
        } else {
            value
        }
    }

    /// The board's reset: the FIFO empty, the chip back to silence (`MSM6585::reset`).
    pub(crate) fn reset(&mut self) {
        self.front = 0;
        self.back = 0;
        self.count = 0;
        self.step = 0;
        self.signal = -2;
    }

    fn fifo_len(&self) -> usize {
        (self.back + FIFO_SIZE - self.front) % FIFO_SIZE
    }

    /// `$5000-$5FFF` read: D6 clear once the FIFO is half full.
    pub(crate) fn status(&self) -> u8 {
        if self.fifo_len() >= FIFO_SIZE / 2 {
            0x00
        } else {
            0x40
        }
    }

    /// `$5000-$5FFF` write: A0 set sets the rate and empties the FIFO, clear queues a byte.
    pub(crate) fn write(&mut self, address: u16, value: u8) {
        if address & 1 != 0 {
            self.rate = 4000 << ((value >> 6) & 3);
            self.front = 0;
            self.back = 0;
        } else if self.fifo_len() < FIFO_SIZE - 1 {
            self.fifo[self.back] = value;
            self.back = (self.back + 1) % FIFO_SIZE;
        }
    }

    fn take(&mut self) -> u8 {
        if self.fifo_len() == 0 {
            return 0;
        }
        let value = self.fifo[self.front];
        self.front = (self.front + 1) % FIFO_SIZE;
        value
    }

    /// One CPU cycle (`MSM6585::run`).
    pub(crate) fn run(&mut self) {
        self.count += self.rate;
        while self.count >= HOST_CLOCK {
            self.count -= HOST_CLOCK;
            let nibble = if self.second_nibble {
                self.input & 0x0F
            } else {
                self.input = self.take();
                self.input >> 4
            };
            self.second_nibble = !self.second_nibble;
            self.signal = (self.signal + Self::difference(self.step, nibble)).clamp(-2048, 2047);
            let step = i16::from(self.step) + i16::from(INDEX_SHIFT[usize::from(nibble & 7)]);
            self.step = u8::try_from(step.clamp(0, 48)).unwrap_or(0);
        }
    }

    /// The level for the mixer: the 12-bit signal at a quarter of the APU's full scale, with
    /// the polarity `M` takes (the mix is `A - M`).
    pub(crate) fn output(&self) -> i32 {
        -i32::from(self.signal) * 4
    }

    pub(crate) fn save(&self, writer: &mut StateWriter) {
        writer.write_raw(&self.fifo[..]);
        #[allow(clippy::cast_possible_truncation)] // Both below the FIFO's 1 024.
        {
            writer.write_u16(self.front as u16);
            writer.write_u16(self.back as u16);
        }
        writer.write_bool(self.second_nibble);
        writer.write_u8(self.input);
        writer.write_u16(u16::from_le_bytes(self.signal.to_le_bytes()));
        writer.write_u32(u32::try_from(self.count).unwrap_or(0));
        writer.write_u32(u32::try_from(self.rate).unwrap_or(4000));
        writer.write_u8(self.step);
    }

    pub(crate) fn load(&mut self, reader: &mut StateReader) -> Result<(), InvalidState> {
        reader.read_into(&mut self.fifo[..])?;
        self.front = usize::from(reader.read_u16()?) % FIFO_SIZE;
        self.back = usize::from(reader.read_u16()?) % FIFO_SIZE;
        self.second_nibble = reader.read_bool()?;
        self.input = reader.read_u8()?;
        self.signal = i16::from_le_bytes(reader.read_u16()?.to_le_bytes());
        self.count = i32::try_from(reader.read_u32()?).unwrap_or(0);
        self.rate = i32::try_from(reader.read_u32()?).unwrap_or(4000);
        self.step = reader.read_u8()?.min(48);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::Msm6585;

    /// The generated table is the OKI one: step 0's differences 2, 6, 10 … 30, and the largest
    /// step's 2 910 for nibble 7.
    #[test]
    fn the_differences_are_the_oki_table() {
        let row: Vec<i16> = (0..8).map(|n| Msm6585::difference(0, n)).collect();
        assert_eq!(vec![2, 6, 10, 14, 18, 22, 26, 30], row);
        assert_eq!(-2, Msm6585::difference(0, 8));
        assert_eq!(2910, Msm6585::difference(48, 7));
    }

    /// Bytes queue until half the FIFO is full; a rate write empties it.
    #[test]
    fn the_fifo_reports_half_full() {
        let mut chip = Msm6585::default();
        for _ in 0..511 {
            chip.write(0x5000, 0x77);
        }
        assert_eq!(0x40, chip.status());
        chip.write(0x5000, 0x77);
        assert_eq!(0x00, chip.status());
        chip.write(0x5001, 0xC0);
        assert_eq!(0x40, chip.status());
    }
}
