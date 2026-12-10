//! The light gun of City Patrolman (lot UM6578, NES 2.0 expansion device `$2F`), a UM6578
//! game. The gun senses no light: the cartridge's own circuit sends the aim's coordinates.
//!
//! NintendulatorNRS 2026-11-06 (`c_e_citypatrolman.cpp`, GPL-2, read, not copied):
//!
//! * a `$4016` write, once 8192 CPU cycles have passed since the last latch, latches 19 bits: X
//!   and Y interleaved over bits 0-15 (X bit 0, Y bit 0, X bit 1, ...), the trigger in bit 16,
//!   the reload in bit 17, "on screen" in bit 18; X 0-255, Y the picture's line minus 8, both
//!   255 off the screen;
//! * D1 of the write is the strobe: while it is set, each `$4016` read shifts two bits out on
//!   D0-D1; while it is clear, the read gives 0.
use super::ZapperPosition;
use crate::state::{InvalidState, StateReader, StateWriter};

/// CPU cycles between two latches.
const LATCH_PERIOD: i64 = 8192;

/// The gun's circuit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CityPatrolman {
    strobe: bool,
    last_latch: i64,
    shift: u32,
}

impl Default for CityPatrolman {
    fn default() -> Self {
        Self::new()
    }
}

impl CityPatrolman {
    /// A gun just plugged in.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            strobe: false,
            last_latch: i64::MIN / 2,
            shift: 0,
        }
    }

    /// The 19 bits of an aim and its buttons.
    #[must_use]
    pub fn word(aim: ZapperPosition, trigger: bool, reload: bool) -> u32 {
        let on_screen = aim.is_on_screen() && aim.y >= 8;
        let (x, y) = if on_screen {
            (
                u32::try_from(aim.x).unwrap_or(255),
                u32::try_from(aim.y - 8).unwrap_or(255),
            )
        } else {
            (255, 255)
        };
        let mut word = 0;
        for bit in 0..8 {
            word |= ((x >> bit) & 1) << (2 * bit);
            word |= ((y >> bit) & 1) << (2 * bit + 1);
        }
        word | (u32::from(trigger) << 16)
            | (u32::from(reload) << 17)
            | (u32::from(x != 255 && y != 255) << 18)
    }

    /// A `$4016` write on CPU cycle `cycle`; `word` gives the bits a latch takes now.
    pub fn write(&mut self, value: u8, cycle: i64, word: impl FnOnce() -> u32) {
        if cycle - self.last_latch >= LATCH_PERIOD {
            self.last_latch = cycle;
            self.shift = word();
        }
        self.strobe = value & 0x02 != 0;
    }

    /// A `$4016` read: D0-D1.
    pub fn read(&mut self) -> u8 {
        if !self.strobe {
            return 0;
        }
        #[allow(clippy::cast_possible_truncation)] // Two bits.
        let bits = (self.shift & 0x03) as u8;
        self.shift >>= 2;
        bits
    }

    /// Writes the circuit's state; the latch time is kept as a distance from `cycle`.
    pub fn save(&self, writer: &mut StateWriter, cycle: i64) {
        writer.write_bool(self.strobe);
        writer.write_i64((cycle - self.last_latch).min(LATCH_PERIOD));
        writer.write_u32(self.shift);
    }

    /// Reads what [`Self::save`] wrote.
    ///
    /// # Errors
    /// [`InvalidState`] when the block is truncated.
    pub fn load(&mut self, reader: &mut StateReader, cycle: i64) -> Result<(), InvalidState> {
        self.strobe = reader.read_bool()?;
        self.last_latch = cycle - reader.read_i64()?;
        self.shift = reader.read_u32()?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_aim_is_interleaved_and_read_two_bits_at_a_time() {
        let word = CityPatrolman::word(
            ZapperPosition::new(0b1010_0101, 8 + 0b0000_1111),
            true,
            false,
        );
        // X bit n at 2n, Y bit n at 2n + 1.
        assert_eq!(word & 0xFFFF, 0b0100_0100_1011_1011);
        assert_eq!(word >> 16, 0b101);
        let mut gun = CityPatrolman::new();
        gun.write(0x02, 10_000, || word);
        let mut back = 0u32;
        for pair in 0..10 {
            back |= u32::from(gun.read()) << (2 * pair);
        }
        assert_eq!(back, word);
        // A write before 8192 cycles keeps the old bits; strobe off reads 0.
        gun.write(0x00, 12_000, || 0);
        assert_eq!(gun.read(), 0);
    }

    #[test]
    fn off_the_screen_is_255_and_no_flag() {
        let word = CityPatrolman::word(ZapperPosition::OFF_SCREEN, false, true);
        assert_eq!(word & 0xFFFF, 0xFFFF);
        assert_eq!(word >> 16, 0b010);
    }
}
