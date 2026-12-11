//! The 3-bit ADPCM chip of mapper 419's Taikee TK-8007 boards (lot NES20DB step 7).
//!
//! NintendulatorNRS `Hardware/Sound/s_ADPCM3Bit.cpp` (read, not copied) is the reference: a chip
//! of unknown name taking 3-bit codes in 8-byte frames (21 codes a frame), with a 96-byte buffer
//! of twelve frames, fed a nibble at a time on the clock's two edges (`$4016` D2 the clock,
//! `$410F` D0-D3 the data). Commands: `$03` the playback period (two bytes), `$04` flush and fill,
//! `$06` frames while READY, `$07` stop, `$55 $AA` reset. Its clock is taken as 8/7 of the NTSC
//! subcarrier (4.09 MHz), as the reference does. The output goes to the board's DAC, 7 bits,
//! instead of being mixed as a channel of its own (FIDELITY-LEADS NS16).
use std::collections::VecDeque;

use crate::state::{InvalidState, StateReader, StateWriter};

const INDEX_STEP: [u8; 4] = [0, 0, 3, 5];
const INDEX_TABLE: [u8; 26] = [
    0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 20, 20, 20, 20,
];
const STEP_TABLE: [[i8; 21]; 4] = [
    [
        0, 1, 1, 1, 1, 1, 2, 2, 2, 3, 3, 4, 5, 5, 6, 7, 8, 10, 11, 13, 15,
    ],
    [
        1, 3, 3, 3, 4, 4, 6, 6, 7, 9, 10, 12, 15, 16, 19, 22, 25, 30, 34, 40, 46,
    ],
    [
        3, 5, 5, 6, 7, 8, 10, 11, 13, 16, 18, 21, 25, 28, 32, 38, 43, 51, 58, 68, 78,
    ],
    [
        4, 7, 7, 8, 10, 11, 14, 15, 18, 22, 25, 29, 35, 39, 45, 53, 60, 71, 81, 95, 109,
    ],
];

/// The chip's clock and the CPU's (`ADPCM3Bit(4'090'090, 1'789'772)`).
const CHIP_CLOCK: i32 = 4_090_090;
const HOST_CLOCK: i32 = 1_789_772;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Adpcm3Bit {
    count: u32,
    period: u32,
    inhibit: u32,
    command: u8,
    latch: u8,
    data: u8,
    bytes_left: u8,
    clock: bool,
    ready: bool,
    playing: bool,
    index: u8,
    output: i8,
    input: Vec<u8>,
    frames: VecDeque<u64>,
    chip_count: i32,
}

impl Default for Adpcm3Bit {
    fn default() -> Self {
        Self {
            count: 0,
            period: 512,
            inhibit: 0,
            command: 0xFF,
            latch: 0,
            data: 0,
            bytes_left: 0,
            clock: false,
            ready: true,
            playing: false,
            index: 0,
            output: 0,
            input: Vec::new(),
            frames: VecDeque::new(),
            chip_count: 0,
        }
    }
}

impl Adpcm3Bit {
    pub(crate) fn reset(&mut self) {
        *self = Self::default();
    }

    fn decode(&mut self, code: u8) {
        let step = i16::from(STEP_TABLE[usize::from(code & 3)][usize::from(self.index)]);
        let predictor = i16::from(self.output) + if code & 4 != 0 { -step } else { step };
        self.output = i8::try_from(predictor.clamp(-128, 127)).unwrap_or(0);
        self.index = INDEX_TABLE[usize::from(self.index + INDEX_STEP[usize::from(code & 3)])];
    }

    /// One CPU cycle; the decoded level when it changes, in -128..=127.
    pub(crate) fn run(&mut self) -> Option<i8> {
        let before = self.output;
        self.chip_count += CHIP_CLOCK;
        while self.chip_count >= HOST_CLOCK {
            self.chip_count -= HOST_CLOCK;
            self.inhibit = self.inhibit.saturating_sub(1);
            if self.playing {
                self.count += 1;
                if self.count % self.period == 0 {
                    if let Some(frame) = self.frames.front_mut() {
                        #[allow(clippy::cast_possible_truncation)] // Three bits.
                        let code = (*frame & 7) as u8;
                        *frame >>= 3;
                        self.decode(code);
                    }
                    if self.count >= self.period * 21 {
                        self.count = 0;
                        self.frames.pop_front();
                    }
                }
            }
        }
        (self.output != before).then_some(self.output)
    }

    /// The decoded level, -128..=127.
    #[cfg(feature = "board-163")]
    pub(crate) const fn output(&self) -> i8 {
        self.output
    }

    /// The acknowledge line.
    pub(crate) const fn ack(&self) -> bool {
        if self.clock && self.inhibit != 0 {
            true
        } else {
            !self.clock
        }
    }

    pub(crate) const fn ready(&self) -> bool {
        self.ready
    }

    pub(crate) const fn set_data(&mut self, value: u8) {
        self.data = value;
    }

    /// The host's clock line: the high nibble on its rise, the low nibble and the byte on its
    /// fall.
    pub(crate) fn set_clock(&mut self, clock: bool) {
        if !self.clock && clock {
            self.latch = self.data << 4;
        } else if self.clock && !clock && self.inhibit == 0 {
            self.latch |= self.data & 0x0F;
            self.receive();
        }
        self.clock = clock;
    }

    fn receive(&mut self) {
        let byte = self.latch;
        if self.command == 0x55 && byte == 0xAA {
            let clock = self.clock;
            self.reset();
            self.clock = clock;
            return;
        }
        if self.bytes_left != 0 {
            self.input.push(byte);
            self.bytes_left -= 1;
        } else {
            match byte {
                0x03 => {
                    self.bytes_left = 2;
                    self.index = 0;
                    self.output = 0;
                }
                0x04 => {
                    self.frames.clear();
                    self.bytes_left = 96;
                }
                0x06 => {
                    if self.frames.len() < 12 {
                        self.bytes_left = 8;
                        self.ready = true;
                    }
                }
                0x07 => {
                    self.index = 0;
                    self.output = 0;
                    self.frames.clear();
                    self.playing = false;
                }
                _ => {}
            }
            self.command = byte;
        }
        if self.bytes_left == 0 {
            match self.command {
                0x03 => {
                    let low = u32::from(self.input.first().copied().unwrap_or(0));
                    let high = u32::from(self.input.get(1).copied().unwrap_or(0));
                    self.period = (low | (high << 8)).max(1);
                }
                0x06 => {
                    let frame = self
                        .input
                        .iter()
                        .take(8)
                        .enumerate()
                        .fold(0u64, |frame, (at, &byte)| frame | (u64::from(byte) << (at * 8)));
                    self.frames.push_back(if frame & (1 << 63) != 0 { 0 } else { frame });
                    if self.frames.len() >= 12 {
                        self.playing = true;
                        self.ready = false;
                        self.inhibit = 16384;
                    } else {
                        self.bytes_left = 8;
                    }
                }
                _ => {}
            }
            self.input.clear();
        }
    }

    pub(crate) fn save(&self, writer: &mut StateWriter) {
        writer.write_u32(self.count);
        writer.write_u32(self.period);
        writer.write_u32(self.inhibit);
        writer.write_raw(&[self.command, self.latch, self.data, self.bytes_left, self.index]);
        writer.write_bool(self.clock);
        writer.write_bool(self.ready);
        writer.write_bool(self.playing);
        writer.write_u8(self.output.to_ne_bytes()[0]);
        writer.write_u8(u8::try_from(self.input.len()).unwrap_or(0));
        writer.write_raw(&self.input);
        writer.write_u8(u8::try_from(self.frames.len()).unwrap_or(0));
        for frame in &self.frames {
            writer.write_raw(&frame.to_le_bytes());
        }
        writer.write_u32(self.chip_count.unsigned_abs());
    }

    pub(crate) fn load(&mut self, reader: &mut StateReader) -> Result<(), InvalidState> {
        self.count = reader.read_u32()?;
        self.period = reader.read_u32()?.max(1);
        self.inhibit = reader.read_u32()?;
        let mut raw = [0; 5];
        reader.read_into(&mut raw)?;
        [self.command, self.latch, self.data, self.bytes_left, self.index] = raw;
        self.index = self.index.min(20);
        self.clock = reader.read_bool()?;
        self.ready = reader.read_bool()?;
        self.playing = reader.read_bool()?;
        self.output = i8::from_ne_bytes([reader.read_u8()?]);
        let length = usize::from(reader.read_u8()?.min(96));
        self.input = vec![0; length];
        reader.read_into(&mut self.input)?;
        self.frames.clear();
        for _ in 0..reader.read_u8()?.min(12) {
            let mut bytes = [0; 8];
            reader.read_into(&mut bytes)?;
            self.frames.push_back(u64::from_le_bytes(bytes));
        }
        self.chip_count = i32::try_from(reader.read_u32()?).unwrap_or(0) % HOST_CLOCK;
        Ok(())
    }
}
