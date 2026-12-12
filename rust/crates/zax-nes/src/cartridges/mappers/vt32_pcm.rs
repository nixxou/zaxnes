//! NES20DB lot 10f: the VT32's two PCM/ADPCM channels, after NintendulatorNRS's
//! `OneBus_VT32.cpp` `APU_VT32` (GPL-2, read, not copied).
//!
//! Both channels read the PRG-ROM directly, at the address `$4012` (D0-D7 to A6-A13), `$4035`
//! (D0-D6 to A14-A20) and `$4036` (A21-A28) give, with the low six bits clear. `$4032` sets both
//! periods, in CPU cycles per sample (power-on `$6F`). `$4033` starts them: D4 the first, D3 the
//! second, D6 ADPCM rather than PCM; with D7 set, a channel whose bit is clear stops; with D6 and
//! D7 clear, both stop. `$4037` stops the first, `$4038` the second, `$4039` D4/D3 either.
//!
//! PCM is 8-bit unsigned, `$FF` its end, taken to 12 bits. ADPCM is IMA ADPCM, high nibble first,
//! its step table scaled down for 12-bit samples and the predictor clamped to -2048..2047,
//! `00 00 FF` its end. NintendulatorNRS's comments leave the end markers and some stops as
//! guesses; this build follows them. Not followed: `$4014` reads (the channels' playing bits), the
//! `$4010` write NintendulatorNRS drops while a channel plays, and its optional low-pass filter.
use crate::state::{InvalidState, StateReader, StateWriter};

const INDEX_TABLE: [i32; 16] = [-1, -1, -1, -1, 1, 2, 4, 6, -1, -1, -1, -1, 1, 2, 4, 6];
const STEP_TABLE: [i32; 59] = [
    7, 8, 9, 10, 11, 12, 13, 14, 16, 17, 19, 21, 23, 25, 28, 31, 34, 37, 41, 45, 50, 55, 60, 66,
    73, 80, 88, 97, 107, 118, 130, 143, 157, 173, 190, 209, 230, 253, 279, 307, 337, 371, 408, 449,
    494, 544, 598, 658, 724, 796, 876, 963, 1060, 1166, 1282, 1411, 1552, 1707, 1878,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Channel {
    count: i32,
    period: u32,
    address: u32,
    sample: i32,
    playing: bool,
    adpcm: bool,
    predictor: i32,
    step_index: i32,
    second_nibble: bool,
}

impl Channel {
    const POWER_ON: Self = Self {
        count: 0,
        period: 0x6F,
        address: 0,
        sample: 0,
        playing: false,
        adpcm: false,
        predictor: 0,
        step_index: 0,
        second_nibble: false,
    };

    fn start(&mut self, mode: u8, address: u32) {
        self.adpcm = mode & 0x40 != 0;
        if self.adpcm {
            self.predictor = 0;
            self.step_index = 0;
            self.second_nibble = false;
        }
        self.sample = 0;
        self.count = 0;
        self.address = address;
        self.playing = true;
    }

    fn stop(&mut self) {
        self.sample = 0;
        self.count = 0;
        self.playing = false;
    }

    fn run(&mut self, rom: &[u8]) {
        let len = u32::try_from(rom.len()).unwrap_or(u32::MAX);
        if len == 0 {
            self.playing = false;
            return;
        }
        let byte = |address: u32| rom[(address % len) as usize];
        while self.playing && self.count <= 0 {
            self.count += i32::try_from(self.period).unwrap_or(i32::MAX);
            self.address %= len;
            if self.adpcm {
                if byte(self.address) == 0 && byte(self.address + 1) == 0
                    && byte(self.address + 2) == 0xFF
                {
                    self.stop();
                    break;
                }
                let mut nibble = i32::from(byte(self.address));
                if self.second_nibble {
                    nibble &= 0x0F;
                    self.address += 1;
                } else {
                    nibble >>= 4;
                }
                self.second_nibble = !self.second_nibble;
                let step = STEP_TABLE[self.step_index as usize];
                let mut difference = step >> 3;
                if nibble & 4 != 0 {
                    difference += step;
                }
                if nibble & 2 != 0 {
                    difference += step >> 1;
                }
                if nibble & 1 != 0 {
                    difference += step >> 2;
                }
                if nibble & 8 != 0 {
                    difference = -difference;
                }
                self.predictor = (self.predictor + difference).clamp(-2048, 2047);
                self.sample = self.predictor;
                self.step_index = (self.step_index + INDEX_TABLE[nibble as usize]).clamp(0, 58);
            } else {
                let value = byte(self.address);
                self.address += 1;
                if value == 0xFF {
                    self.stop();
                    break;
                }
                self.sample = (i32::from(value) - 0x80) << 4;
            }
        }
        self.count -= 1;
    }

    /// `(sample * volume) >> 4` with the volume NintendulatorNRS never changes from 128.
    const fn output(&self) -> i32 {
        self.sample << 3
    }
}

/// The two channels and the address register they start from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Vt32Pcm {
    address: u32,
    channels: [Channel; 2],
    /// The sum of the two outputs, on the mixer's 32 768 scale.
    level: i32,
}

impl Default for Vt32Pcm {
    fn default() -> Self {
        Self {
            address: 0,
            channels: [Channel::POWER_ON; 2],
            level: 0,
        }
    }
}

impl Vt32Pcm {
    pub(crate) fn reset(&mut self) {
        let address = self.address;
        *self = Self::default();
        self.address = address;
    }

    /// A write of `$4000-$403F` (`register` its low six bits).
    pub(crate) fn write(&mut self, register: u16, value: u8) {
        match register {
            0x12 => self.address = (self.address & !(0xFF << 6)) | (u32::from(value) << 6),
            0x32 if value != 0 => {
                for channel in &mut self.channels {
                    channel.period = u32::from(value);
                }
            }
            0x33 => {
                let start = self.address & !0x3F;
                for (channel, bit) in self.channels.iter_mut().zip([0x10u8, 0x08]) {
                    if value & bit != 0 && !channel.playing {
                        channel.start(value & 0xC0, start);
                    }
                    // Clearing a channel's bit stops it in PCM mode only.
                    if value & bit == 0 && value & 0x80 != 0 && channel.playing {
                        channel.stop();
                    }
                }
                if value & 0xC0 == 0 {
                    for channel in &mut self.channels {
                        channel.stop();
                    }
                }
            }
            0x35 => self.address = (self.address & !(0x7F << 14)) | (u32::from(value & 0x7F) << 14),
            0x36 => self.address = (self.address & !(0xFF << 21)) | (u32::from(value) << 21),
            0x37 => self.channels[0].stop(),
            0x38 => self.channels[1].stop(),
            0x39 => {
                for (channel, bit) in self.channels.iter_mut().zip([0x10u8, 0x08]) {
                    if value & bit != 0 && channel.playing {
                        channel.stop();
                    }
                }
            }
            _ => {}
        }
        self.refresh_level();
    }

    /// One CPU cycle.
    pub(crate) fn step(&mut self, rom: &[u8]) {
        if !self.channels[0].playing && !self.channels[1].playing {
            return;
        }
        for channel in &mut self.channels {
            channel.run(rom);
        }
        self.refresh_level();
    }

    fn refresh_level(&mut self) {
        self.level = self
            .channels
            .iter()
            .filter(|channel| channel.playing)
            .map(Channel::output)
            .sum();
    }

    pub(crate) const fn level(&self) -> i32 {
        self.level
    }

    pub(crate) fn save(&self, writer: &mut StateWriter) {
        writer.write_u32(self.address);
        for channel in &self.channels {
            writer.write_i32(channel.count);
            writer.write_u32(channel.period);
            writer.write_u32(channel.address);
            writer.write_i32(channel.sample);
            writer.write_bool(channel.playing);
            writer.write_bool(channel.adpcm);
            writer.write_i32(channel.predictor);
            writer.write_i32(channel.step_index);
            writer.write_bool(channel.second_nibble);
        }
    }

    pub(crate) fn load(&mut self, reader: &mut StateReader) -> Result<(), InvalidState> {
        self.address = reader.read_u32()?;
        for channel in &mut self.channels {
            channel.count = reader.read_i32()?;
            channel.period = reader.read_u32()?;
            channel.address = reader.read_u32()?;
            channel.sample = reader.read_i32()?.clamp(-2048, 2047);
            channel.playing = reader.read_bool()?;
            channel.adpcm = reader.read_bool()?;
            channel.predictor = reader.read_i32()?.clamp(-2048, 2047);
            channel.step_index = reader.read_i32()?.clamp(0, 58);
            channel.second_nibble = reader.read_bool()?;
        }
        self.refresh_level();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pcm_channel_plays_to_its_ff_end() {
        let mut rom = vec![0x80u8; 0x100];
        rom[0x40] = 0x90;
        rom[0x41] = 0xFF;
        let mut pcm = Vt32Pcm::default();
        pcm.write(0x12, 0x01);
        pcm.write(0x32, 0x02);
        pcm.write(0x33, 0x90);
        pcm.step(&rom);
        assert_eq!(pcm.level(), (0x10 << 4) << 3);
        for _ in 0..4 {
            pcm.step(&rom);
        }
        assert_eq!(pcm.level(), 0);
        assert!(!pcm.channels[0].playing);
    }

    #[test]
    fn adpcm_starts_from_zero_and_clamps() {
        let rom = vec![0x77u8; 0x100];
        let mut pcm = Vt32Pcm::default();
        pcm.write(0x33, 0x50);
        for _ in 0..0x6F * 200 {
            pcm.step(&rom);
        }
        assert!(pcm.channels[0].predictor <= 2047 && pcm.channels[0].predictor > 0);
    }
}
