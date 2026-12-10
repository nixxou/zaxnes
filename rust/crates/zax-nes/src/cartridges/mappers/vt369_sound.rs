//! The VT369's sound processor, emulated at a high level (NES20DB step 7d).
//!
//! NintendulatorNRS (`OneBus_VT369.cpp` `APU_VT369::Run` with `VT369SoundHLE`, its default;
//! `ADPCM_VT369.cpp`, `ADPCM_VT1682.cpp`; read, not copied) is the reference. The VT369 runs its
//! sound program on a second 6502 whose RAM's `$1800-$1FFF` the main CPU sees at `$4800-$4FFF`.
//! Rather than that CPU, the high-level form reads the tables the known sound drivers keep there
//! (picked by the timer vector at `$1FF8`), plays their ADPCM channels at the driver's timer rate
//! and updates the flags the game waits on (`$4162` = `$0D` starts it). Output goes to the
//! `OneBus` DAC (`$4011`, 7 bits), an approximation of the chip's 16-bit DAC (FIDELITY-LEADS NS14).
use crate::state::{InvalidState, StateReader, StateWriter};

/// `ADPCM_VT369.cpp`'s step table.
const STEP_VT369: [[i16; 16]; 16] = [
    [
        0, 14, 28, 42, 56, 70, 84, 97, -111, -97, -84, -70, -56, -42, -28, -14,
    ],
    [
        0, 13, 26, 39, 52, 65, 78, 91, -104, -91, -78, -65, -52, -39, -26, -13,
    ],
    [
        0, 11, 21, 32, 43, 54, 64, 75, -86, -75, -64, -54, -43, -32, -21, -11,
    ],
    [
        0, 9, 18, 27, 35, 44, 53, 62, -71, -62, -53, -44, -35, -27, -18, -9,
    ],
    [
        0, 7, 13, 20, 27, 34, 40, 47, -54, -47, -40, -34, -27, -20, -13, -7,
    ],
    [
        0, 6, 11, 17, 22, 28, 33, 39, -44, -39, -33, -28, -22, -17, -11, -6,
    ],
    [
        0, 5, 9, 14, 18, 23, 27, 32, -36, -32, -27, -23, -18, -14, -9, -5,
    ],
    [
        0, 4, 8, 11, 15, 19, 23, 26, -30, -26, -23, -19, -15, -11, -8, -4,
    ],
    [
        0, 3, 6, 9, 12, 15, 17, 20, -23, -20, -17, -15, -12, -9, -6, -3,
    ],
    [
        0, 2, 5, 7, 10, 12, 14, 17, -19, -17, -14, -12, -10, -7, -5, -2,
    ],
    [
        0, 2, 4, 6, 8, 10, 12, 14, -16, -14, -12, -10, -8, -6, -4, -2,
    ],
    [0, 2, 3, 5, 6, 8, 10, 11, -13, -11, -10, -8, -6, -5, -3, -2],
    [0, 1, 2, 4, 5, 6, 7, 9, -10, -9, -7, -6, -5, -4, -2, -1],
    [0, 1, 2, 3, 4, 5, 6, 7, -8, -7, -6, -5, -4, -3, -2, -1],
    [0, 1, 2, 3, 3, 4, 5, 6, -7, -6, -5, -4, -3, -3, -2, -1],
    [0, 1, 1, 2, 3, 4, 4, 5, -6, -5, -4, -4, -3, -2, -1, -1],
];

/// `ADPCM_VT1682.cpp`'s tables.
const INDEX_STEP: [u8; 4] = [0, 0, 3, 5];
const INDEX_TABLE: [u8; 26] = [
    0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 20, 20, 20, 20,
];
const STEP_VT1682: [[i8; 21]; 4] = [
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

/// `vt1682DecodeADPCM`: one 3-bit code.
fn decode_vt1682(code: u8, output: &mut i8, index: &mut u8) {
    let step = i16::from(STEP_VT1682[usize::from(code & 3)][usize::from(*index).min(20)]);
    let predictor = i16::from(*output) + if code & 4 != 0 { -step } else { step };
    *output = i8::try_from(predictor.clamp(-128, 127)).unwrap_or(0);
    *index = INDEX_TABLE[(usize::from(*index) + usize::from(INDEX_STEP[usize::from(code & 3)]))
        .min(INDEX_TABLE.len() - 1)];
}

/// The high-level sound processor's state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Vt369Sound {
    /// The sound RAM's `$1800-$1FFF`, the main CPU's `$4800-$4FFF`.
    ram: Vec<u8>,
    period: i16,
    last_period: i16,
    count: i16,
    frame: [u64; 3],
    frame_count: [u8; 3],
}

impl Default for Vt369Sound {
    fn default() -> Self {
        Self {
            ram: vec![0; 0x800],
            period: 0,
            last_period: 0,
            count: 0,
            frame: [0; 3],
            frame_count: [0; 3],
        }
    }
}

impl Vt369Sound {
    /// A byte of the shared RAM at sound address `address` (`$1800-$1FFF`).
    fn at(&self, address: u16) -> u8 {
        self.ram[usize::from(address & 0x07FF)]
    }

    fn set(&mut self, address: u16, value: u8) {
        self.ram[usize::from(address & 0x07FF)] = value;
    }

    /// The main CPU's `$4800-$4FFF`.
    pub(crate) fn read(&self, address: u16) -> u8 {
        self.at(address)
    }

    pub(crate) fn write(&mut self, address: u16, value: u8) {
        self.set(address, value);
    }

    /// `APU_VT369::Reset`.
    pub(crate) fn reset(&mut self) {
        self.period = 0;
        self.last_period = 0;
    }

    /// `vt369DecodeADPCM`: the next sample of the 48-nibble frame at `base` (8 bytes: lead, frame,
    /// volume, last output, output, position).
    fn decode_vt369(&mut self, base: u16) -> i32 {
        let position = self.at(base + 5) % 48;
        let lead = self.at(base);
        let nibble = (self.at(base + 1) >> if position & 1 != 0 { 4 } else { 0 }) & 0x0F;
        let mut index = i16::from(lead);
        if position >= 24 && lead & 0x40 != 0 {
            index -= 1;
        }
        if position >= 24 && lead & 0x80 != 0 {
            index += 2;
        }
        let step = STEP_VT369[usize::try_from(index & 0x0F).unwrap_or(0)][usize::from(nibble)];
        let last = i16::from(i8::from_le_bytes([self.at(base + 3)]));
        let current = i16::from(i8::from_le_bytes([self.at(base + 4)]));
        let output = match (lead >> 4) & 3 {
            0 => step,
            1 => step + current,
            2 => step + current * 2 - last,
            _ => step + current - (last >> 1),
        };
        // `int8_t output = ...`: the C store keeps the low byte.
        let output = i8::from_le_bytes([output.to_le_bytes()[0]]);
        self.set(base + 3, self.at(base + 4));
        self.set(base + 4, output.to_le_bytes()[0]);
        self.set(base + 5, position + 1);
        i32::from(output) * i32::from(self.at(base + 2) & 0x7F)
    }

    /// One CPU cycle of `APU_VT369::Run`'s high-level part, `started` when `$4162` is `$0D`.
    /// `prg` is the PRG-ROM and `relative` the VT369's relative bank in bytes. Returns the DAC's
    /// new value, when the timer ticked.
    pub(crate) fn step(&mut self, started: bool, prg: &[u8], relative: usize) -> Option<i16> {
        if !started {
            return None;
        }
        self.set(0x1FF5, 0x01);
        let vector = u16::from(self.at(0x1FF8)) | (u16::from(self.at(0x1FF9)) << 8);
        if vector == 0x0293 {
            self.step_streaming()
        } else {
            self.step_frames(vector, prg, relative)
        }
    }

    /// Advances the driver's timer by one CPU cycle (prescaler 6), running `tick` for each
    /// period that elapses.
    fn run_timer(&mut self, mut tick: impl FnMut(&mut Self) -> i32) -> Option<i16> {
        self.count = self.count.wrapping_sub(6);
        let mut dac = None;
        let mut guard = 0;
        while self.period != 0 && self.count <= self.period && guard < 4096 {
            self.count = self.count.wrapping_sub(self.period);
            let output = tick(self).clamp(-32768, 32767);
            dac = Some(i16::try_from(output).unwrap_or(0));
            guard += 1;
        }
        dac
    }

    /// The 3-bit ADPCM streaming driver (timer vector `$0293`).
    fn step_streaming(&mut self) -> Option<i16> {
        let channel = u16::from(self.at(0x1FA3));
        match self.at(0x1FA2) {
            0x01 => {
                self.set(0x1CB0 + channel, 0xFF);
                self.set(0x1CB7 + channel * 2, 0);
                self.set(0x1980 + channel * 2, 0);
                self.set(0x1981 + channel * 2, 0);
                self.set(0x1FA2, 0);
                if let Some(count) = self.frame_count.get_mut(usize::from(channel)) {
                    *count = 0;
                }
            }
            0x02 => {
                let period = u16::from(self.at(0x1FA0)) | (u16::from(self.at(0x1FA1)) << 8);
                self.period = i16::from_le_bytes(period.wrapping_mul(3).to_le_bytes());
                self.set(0x1FA2, 0);
            }
            0x03 => {
                self.set(0x1CB0 + channel, 0);
                self.set(0x1FA2, 0);
            }
            _ => {}
        }
        self.run_timer(|sound| {
            let mut output = 0;
            for channel in 0..3u16 {
                let ch = usize::from(channel);
                if sound.at(0x1CB0 + channel) == 0 {
                    continue;
                }
                if sound.frame_count[ch] == 0 {
                    let read = 0x1800 + channel * 0x80 + u16::from(sound.at(0x1CB7 + channel * 2));
                    let mut frame = 0u64;
                    for byte in 0..8u16 {
                        frame |= u64::from(sound.at(read + byte)) << (byte * 8);
                    }
                    if frame & 0x8000_0000_0000_0000 != 0 {
                        frame = 0;
                    }
                    sound.frame[ch] = frame;
                    sound.frame_count[ch] = 21;
                    let address = (sound.at(0x1CB7 + channel * 2).wrapping_add(8)) & 0x7F;
                    sound.set(0x1CB7 + channel * 2, address);
                }
                let mut predictor = i8::from_le_bytes([sound.at(0x1980 + channel * 2)]);
                let mut index = sound.at(0x1981 + channel * 2);
                #[allow(clippy::cast_possible_truncation)] // Three bits.
                decode_vt1682((sound.frame[ch] & 7) as u8, &mut predictor, &mut index);
                sound.set(0x1980 + channel * 2, predictor.to_le_bytes()[0]);
                sound.set(0x1981 + channel * 2, index);
                output += i32::from(predictor) << 7;
                sound.frame[ch] >>= 3;
                sound.frame_count[ch] = sound.frame_count[ch].saturating_sub(1);
            }
            output
        })
    }

    /// The 48-nibble-frame drivers.
    #[allow(clippy::too_many_lines)] // One dispatch per board kind / the driver's tick, as in the reference.
    fn step_frames(&mut self, vector: u16, prg: &[u8], relative: usize) -> Option<i16> {
        let (masks, period, looping, loop_step, stream) = match vector {
            0x0203 | 0x02A0 => (0x184C, 0x183B, 0x18FC, 1, false),
            0x02E0 => (0x184C, 0x183B, 0x1873, 4, false),
            0x0250 => (0x184C, 0x183B, 0x18FC, 1, true),
            0x1C4C | 0x40AE => (0x18A4, 0x186B, 0, 1, false),
            _ => (0, 0, 0, 1, false),
        };
        if vector == 0x02A0 && self.at(0x18DD) != 0 {
            self.decrypt();
        }
        self.set(0x1FE5, 0);
        let raw = u16::from(self.at(period)) | (u16::from(self.at(period + 4)) << 8);
        self.period = i16::from_le_bytes(raw.to_le_bytes());
        if self.period == !0xE7 {
            // "??? Tetris in a Tin".
            self.period = self.period.wrapping_mul(5) / 2;
        }
        self.last_period = self.period;
        let read = |address: u32| -> u8 {
            if prg.is_empty() {
                0
            } else {
                let index = (usize::try_from(address).unwrap_or(0) + relative)
                    & (prg.len().next_power_of_two() - 1);
                prg[index % prg.len()]
            }
        };
        self.run_timer(|sound| {
            sound.set(0x18F6, sound.at(0x18F6).wrapping_add(1));
            sound.set(masks + 1, sound.at(masks + 1) & !sound.at(masks + 2));
            let mut output = 0;
            for channel in 0..4u16 {
                let bit = 1u8 << channel;
                if sound.at(masks) & bit != 0 {
                    for offset in 0..3 {
                        sound.set(
                            0x1830 + channel * 4 + offset,
                            sound.at(0x1860 + channel * 4 + offset),
                        );
                    }
                }
                if sound.at(masks + 1) & bit == 0 {
                    continue;
                }
                let state = 0x1800 + channel * 8;
                let mut wave = if stream {
                    u32::from(sound.at(0x1D21 + channel * 2))
                } else {
                    u32::from(sound.at(0x1830 + channel * 4))
                        | (u32::from(sound.at(0x1831 + channel * 4)) << 8)
                        | (u32::from(sound.at(0x1832 + channel * 4)) << 16)
                };
                let fetch = |sound: &mut Vt369Sound, wave: &mut u32| -> u8 {
                    let byte = if stream {
                        sound
                            .at(0x1900 + channel * 0x100 + u16::try_from(*wave & 0xFF).unwrap_or(0))
                    } else {
                        read(*wave)
                    };
                    *wave = wave.wrapping_add(1);
                    byte
                };
                if sound.at(state + 5) == 48 {
                    let lead = fetch(sound, &mut wave);
                    sound.set(state, lead);
                    let frame = fetch(sound, &mut wave);
                    sound.set(state + 1, frame);
                    if lead == 0xFF {
                        if looping != 0 && sound.at(looping + channel * loop_step) != 0 {
                            for offset in 0..3 {
                                sound.set(
                                    0x1830 + channel * 4 + offset,
                                    sound.at(0x1860 + channel * 4 + offset),
                                );
                            }
                            sound.set(state + 3, 0);
                            sound.set(state + 4, 0);
                            sound.set(state + 5, 48);
                        } else {
                            sound.set(masks + 1, sound.at(masks + 1) & !bit);
                        }
                        continue;
                    }
                } else if sound.at(state + 5) & 1 == 0 {
                    let frame = fetch(sound, &mut wave);
                    sound.set(state + 1, frame);
                }
                if stream {
                    sound.set(0x1D21 + channel * 2, u8::try_from(wave & 0xFF).unwrap_or(0));
                } else {
                    for (offset, byte) in wave.to_le_bytes().iter().take(3).enumerate() {
                        sound.set(
                            0x1830 + channel * 4 + u16::try_from(offset).unwrap_or(0),
                            *byte,
                        );
                    }
                }
                output += sound.decode_vt369(state);
            }
            sound.set(masks + 1, sound.at(masks + 1) | sound.at(masks));
            output
        })
    }

    /// The Cube Technology decryption routine of the `$02A0` driver.
    fn decrypt(&mut self) {
        const KEY: &[u8; 28] = b"Cube Technology Company 2010";
        let start = u16::from(self.at(0x18DA)) | (u16::from(self.at(0x18DB)) << 8);
        let end = u16::from(self.at(0x18DC)) | (u16::from(self.at(0x18DD)) << 8);
        if start < end && (0x1800..=0x1FFF).contains(&start) && (0x1800..=0x1FFF).contains(&end) {
            for (offset, byte) in KEY.iter().enumerate() {
                self.set(start - 0x1C + u16::try_from(offset).unwrap_or(0), *byte);
            }
            for address in start..end {
                let value = self.at(address) ^ self.at(address - 0x1C);
                self.set(address, value);
            }
        }
        for address in 0x18DA..=0x18DD {
            self.set(address, 0);
        }
    }

    pub(crate) fn save(&self, writer: &mut StateWriter) {
        writer.write_raw(&self.ram);
        for value in [self.period, self.last_period, self.count] {
            writer.write_u16(u16::from_le_bytes(value.to_le_bytes()));
        }
        for frame in self.frame {
            writer.write_raw(&frame.to_le_bytes());
        }
        writer.write_raw(&self.frame_count);
    }

    pub(crate) fn load(&mut self, reader: &mut StateReader) -> Result<(), InvalidState> {
        reader.read_into(&mut self.ram)?;
        for value in [&mut self.period, &mut self.last_period, &mut self.count] {
            *value = i16::from_le_bytes(reader.read_u16()?.to_le_bytes());
        }
        for frame in &mut self.frame {
            let mut raw = [0; 8];
            reader.read_into(&mut raw)?;
            *frame = u64::from_le_bytes(raw);
        }
        reader.read_into(&mut self.frame_count)?;
        Ok(())
    }
}
