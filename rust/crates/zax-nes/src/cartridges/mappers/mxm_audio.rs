//! The MXM-1's expansion audio (mappers 800 and 801): eight sample voices reading signed 8-bit
//! PCM out of PRG-ROM, a two-phase seven-tap interpolation kernel the game uploads, two delay
//! lines with feedback, and a master volume, mixed at 44 100 Hz.
//!
//! **Reverse-engineered from MesenMXM** (`MesenCore.dll` of the *Former Dawn* demo v3.2 for
//! Mesen, class `MXM1ExpansionAudio`), the only implementation there is: nesgoemu has no sound and
//! the board's documentation is not public. The register file, the voice step, the kernel and the
//! delay lines below are that build's, read from its code; the hardware itself was not measured,
//! so FIDELITY-LEADS MX14 to MX17 list what is that emulator's choice rather than the board's.
//!
//! Registers, all write-only:
//!
//! * `$5120` resets the kernel cursor, `$5121` writes one byte of the 1 KiB kernel and advances;
//!   `$5122`/`$5123` and `$5124`/`$5125` do the same for the two 4 KiB instrument tables, the
//!   first for voices 0-3 and the second for voices 4-7. An instrument is 16 bytes: start, end
//!   and loop length, 24 bits each in the low three bytes of three little-endian words.
//! * `$4200 + $10 v` (voice `v`, 0 to 7): `+0`/`+1` the 16-bit phase step, `+2` the volume
//!   (bits 0-5), interpolation off (bit 6) and key-on (bit 7, back to the instrument's start),
//!   `+3` the instrument, `+4` an offset added to the sample address, in 16-byte units.
//! * `$42F0`/`$42F1`: which voices feed the two delay lines (bits 0-3 delay A for voices 0-3 and
//!   4-7, bits 4-7 delay B).
//! * `$42F2-$42F5` delay A (base and length in pages, return level, feedback), `$42F6-$42F9`
//!   delay B the same.
//! * `$42FE`: master volume (bits 0-5) and a gain of 1/16 to 1/2 (bits 6-7).
//! * `$42FF`: on (bit 7), and the two delay lines' sends (bits 0 and 1).
//!
//! Voices 0-3 step four times per output sample and voices 4-7 once, as MesenMXM's clock does.
//!
//! The `as` casts between signed and unsigned integers of one width are reinterpretations: the
//! chip's samples, kernel and buffers are signed bytes, its sums wrap as MesenMXM's do.
#![allow(
    clippy::cast_possible_wrap,
    clippy::cast_sign_loss,
    clippy::cast_possible_truncation
)]
use crate::apu::mixer::{PULSE_INDEX_MAX, PULSE_TABLE};
use crate::state::{InvalidState, StateReader, StateWriter};
use crate::NesRegion;

/// Mesen's level for the two pulses at full volume, `477600 / (8128 / 30 + 100)` kept to an
/// integer as its mixer keeps it.
const MESEN_PULSE_FULL: i32 = 1_287;

/// Output rate of the chip in MesenMXM: the CPU clock divided down to 44 100 Hz.
const OUTPUT_RATE: u32 = 44_100;

/// MesenMXM's CPU clocks, by region (NTSC, PAL, Dendy).
const CPU_RATE_NTSC: u32 = 1_789_773;
const CPU_RATE_PAL: u32 = 1_662_607;
const CPU_RATE_DENDY: u32 = 1_773_448;

const KERNEL: usize = 0x400;
const TABLE: usize = 0x1000;
const DELAY: usize = 0x1_0000;
const VOICES: usize = 8;
const HISTORY: usize = 7;

/// One sample voice.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Voice {
    /// The 16-bit fraction of the sample position.
    phase: u32,
    step: u16,
    /// The last seven samples, the newest first.
    history: [u8; HISTORY],
    volume: u8,
    interpolate: bool,
    index: u32,
    start: u32,
    end: u32,
    loop_length: u32,
    offset: u32,
}

impl Voice {
    /// One phase step: past a whole sample, the next byte of PRG-ROM enters the history.
    fn advance(&mut self, prg: &[u8]) {
        self.phase += u32::from(self.step);
        if self.phase <= 0xFFFF {
            return;
        }
        self.phase &= 0xFFFF;
        self.index = self.index.wrapping_add(1);
        if self.index == self.end {
            self.index = self.index.wrapping_sub(self.loop_length);
        }
        let address = self
            .offset
            .wrapping_add(self.start)
            .wrapping_add(self.index);
        let sample = if prg.is_empty() {
            0
        } else {
            prg[usize::try_from(address).unwrap_or(0) % prg.len()]
        };
        if self.interpolate {
            self.history.copy_within(0..HISTORY - 1, 1);
            self.history[0] = sample;
        } else {
            self.history = [sample; HISTORY];
        }
    }

    /// The voice's level: the seven samples through one of the kernel's two phases, times the
    /// volume.
    fn level(&self, kernel: &[u8; KERNEL]) -> i32 {
        let h = |i: usize| i32::from(self.history[i] as i8);
        let k = |i: usize| i32::from(kernel[i] as i8);
        let sum = if self.phase & 0x8000 == 0 {
            (h(2) + h(4)) * k(0x100)
                + (h(0) + h(6)) * k(0x300)
                + (h(1) + h(5)) * k(0x200)
                + h(3) * k(0)
        } else {
            (h(1) + h(4)) * k(0x180)
                + (h(0) + h(5)) * k(0x280)
                + (h(2) + h(3)) * k(0x080)
                + h(6) * k(0x380)
        };
        i32::from(self.volume) * sum
    }
}

/// One delay line, a 64 KiB window of signed bytes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Delay {
    base: u16,
    length: u16,
    index: u16,
    /// Set by a write of the base or the length, cleared when the line wraps: until then the
    /// line neither returns nor feeds back what it holds.
    settling: bool,
    level: u8,
    feedback: u8,
    sends: [bool; VOICES],
}

/// The MXM-1 sound chip.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct MxmAudio {
    kernel: Box<[u8; KERNEL]>,
    tables: Box<[u8; 2 * TABLE]>,
    kernel_cursor: u16,
    table_cursors: [u16; 2],
    voices: [Voice; VOICES],
    delays: [Delay; 2],
    buffers: Box<[u8]>,
    on: bool,
    delay_sends: [bool; 2],
    master_volume: u8,
    master_gain: u8,
    cpu_rate: u32,
    clock: u32,
    output: i16,
}

impl MxmAudio {
    pub(crate) fn new(region: NesRegion) -> Self {
        Self {
            kernel: Box::new([0; KERNEL]),
            tables: Box::new([0; 2 * TABLE]),
            kernel_cursor: 0,
            table_cursors: [0; 2],
            voices: [Voice::default(); VOICES],
            delays: [Delay::default(); 2],
            buffers: vec![0; 2 * DELAY].into_boxed_slice(),
            on: false,
            delay_sends: [false; 2],
            master_volume: 0,
            master_gain: 0,
            cpu_rate: match region {
                NesRegion::Pal => CPU_RATE_PAL,
                NesRegion::Dendy => CPU_RATE_DENDY,
                _ => CPU_RATE_NTSC,
            },
            clock: 0,
            output: 0,
        }
    }

    /// `M` of REQ-CORE-073. MesenMXM adds the output to its APU mix at unit gain, where the two
    /// pulses at full volume make [`MESEN_PULSE_FULL`]; here they make `PULSE_TABLE[30]`, so the
    /// output is rescaled by that ratio (MX16). The sign is reversed because this mixer
    /// subtracts `M` where MesenMXM adds.
    pub(crate) fn level(&self) -> i32 {
        -(i32::from(self.output) * PULSE_TABLE[PULSE_INDEX_MAX] / MESEN_PULSE_FULL)
    }

    /// How many of the next CPU cycles leave [`Self::level`] as it is (lot MXM-FAST): the
    /// output only moves on a cycle that renders a sample, and nothing but
    /// [`Self::step_cpu_cycle`] moves the clock, so this is exact.
    pub(crate) const fn quiet_steps(&self) -> u32 {
        self.cpu_rate.saturating_sub(self.clock) / OUTPUT_RATE
    }

    /// One CPU cycle.
    pub(crate) fn step_cpu_cycle(&mut self, prg: &[u8]) {
        self.clock += OUTPUT_RATE;
        if self.clock <= self.cpu_rate {
            return;
        }
        self.clock -= self.cpu_rate;
        let total = if self.on { self.render(prg) } else { 0 };

        // `(uint8 * int) >> 16`, kept to 16 bits, then the gain and the 10-bit wrap MesenMXM
        // applies before scaling by 8.
        let master = (u32::from(self.master_volume).wrapping_mul(total as u32) >> 16) as u16;
        let master = master as i16;
        let gained = match self.master_gain {
            0 => master >> 4,
            1 => master >> 3,
            2 => master >> 2,
            _ => master >> 1,
        };
        // The wrap is the chip's (MesenMXM's).
        let wrapped = (i32::from(gained) << 6) as i16;
        self.output = wrapped >> 3;
    }

    /// One output sample: the voices stepped, mixed and sent through the two delay lines.
    fn render(&mut self, prg: &[u8]) -> i32 {
        for _ in 0..4 {
            for voice in &mut self.voices[..4] {
                voice.advance(prg);
            }
        }
        for voice in &mut self.voices[4..] {
            voice.advance(prg);
        }

        let mut total = 0_i32;
        let mut sends = [0_i32; 2];
        for (v, voice) in self.voices.iter().enumerate() {
            let level = voice.level(&self.kernel);
            for (line, send) in sends.iter_mut().enumerate() {
                if self.delays[line].sends[v] && self.delay_sends[line] {
                    *send = send.wrapping_add(level);
                }
            }
            total = total.wrapping_add(level);
        }

        for (line, send) in sends.iter_mut().enumerate() {
            let delay = &mut self.delays[line];
            let position = line * DELAY + usize::from(delay.base.wrapping_add(delay.index));
            if !delay.settling {
                let held = i32::from(self.buffers[position] as i8);
                total = total.wrapping_add(i32::from(delay.level) * held * 0x400);
                *send = send.wrapping_add((i32::from(delay.feedback) * held + 0x20) * 0x400);
            }
            self.buffers[position] = ((*send as u32) >> 16) as u8;
            delay.index = delay.index.wrapping_add(1);
            if (delay.length as i16) <= (delay.index as i16) {
                delay.index = 0;
                delay.settling = false;
            }
        }
        total
    }

    /// A CPU write the board hands over: `$4200-$42FF` and `$5120-$5125`.
    pub(crate) fn write(&mut self, address: u16, value: u8) {
        match address {
            0x5120 => self.kernel_cursor = 0,
            0x5121 => {
                self.kernel[usize::from(self.kernel_cursor)] = value;
                self.kernel_cursor = (self.kernel_cursor + 1) & 0x3FF;
            }
            0x5122 | 0x5124 => self.table_cursors[usize::from((address - 0x5122) / 2)] = 0,
            0x5123 | 0x5125 => {
                let table = usize::from((address - 0x5123) / 2);
                let cursor = &mut self.table_cursors[table];
                self.tables[table * TABLE + usize::from(*cursor)] = value;
                *cursor = (*cursor + 1) & 0xFFF;
            }
            0x4200..=0x427F if address & 0x0F <= 4 => {
                self.write_voice(usize::from((address >> 4) & 0x07), address & 0x0F, value);
            }
            0x42F0 | 0x42F1 => {
                let group = usize::from(address & 1) * 4;
                for bit in 0..4 {
                    self.delays[0].sends[group + bit] = value & (1 << bit) != 0;
                    self.delays[1].sends[group + bit] = value & (0x10 << bit) != 0;
                }
            }
            0x42F2..=0x42F9 => {
                let line = usize::from(address >= 0x42F6);
                let delay = &mut self.delays[line];
                match (address - 0x42F2) % 4 {
                    0 => {
                        delay.base = u16::from(value) << 8;
                        delay.settling = true;
                    }
                    1 => {
                        delay.length = u16::from(value) << 8;
                        delay.settling = true;
                    }
                    2 => delay.level = value & 0x3F,
                    _ => delay.feedback = value & 0x3F,
                }
            }
            0x42FE => {
                self.master_gain = value >> 6;
                self.master_volume = value & 0x3F;
            }
            0x42FF => {
                self.on = value & 0x80 != 0;
                self.delay_sends = [value & 0x01 != 0, value & 0x02 != 0];
            }
            _ => {}
        }
    }

    fn write_voice(&mut self, v: usize, register: u16, value: u8) {
        let table = if v < 4 { 0 } else { TABLE };
        let voice = &mut self.voices[v];
        match register {
            0 => voice.step = (voice.step & 0xFF00) | u16::from(value),
            1 => voice.step = (voice.step & 0x00FF) | (u16::from(value) << 8),
            2 => {
                voice.volume = value & 0x3F;
                voice.interpolate = value & 0x40 == 0;
                if value & 0x80 != 0 {
                    voice.index = 0;
                }
            }
            3 => {
                let entry = &self.tables[table + usize::from(value) * 16..][..16];
                let word = |at: usize| {
                    u32::from(entry[at])
                        | (u32::from(entry[at + 1]) << 8)
                        | (u32::from(entry[at + 2]) << 16)
                };
                voice.start = word(0);
                voice.end = word(4);
                voice.loop_length = word(8);
            }
            _ => voice.offset = u32::from(value) << 4,
        }
    }

    pub(crate) fn save_state(&self, writer: &mut StateWriter) {
        writer.write_raw(&self.kernel[..]);
        writer.write_raw(&self.tables[..]);
        writer.write_raw(&self.buffers[..]);
        writer.write_u16(self.kernel_cursor);
        writer.write_u16(self.table_cursors[0]);
        writer.write_u16(self.table_cursors[1]);
        for voice in &self.voices {
            for word in [
                voice.phase,
                voice.index,
                voice.start,
                voice.end,
                voice.loop_length,
                voice.offset,
            ] {
                writer.write_u32(word);
            }
            writer.write_u16(voice.step);
            writer.write_raw(&voice.history);
            writer.write_u8(voice.volume);
            writer.write_bool(voice.interpolate);
        }
        for delay in &self.delays {
            writer.write_u16(delay.base);
            writer.write_u16(delay.length);
            writer.write_u16(delay.index);
            writer.write_bool(delay.settling);
            writer.write_u8(delay.level);
            writer.write_u8(delay.feedback);
            for send in delay.sends {
                writer.write_bool(send);
            }
        }
        writer.write_bool(self.on);
        writer.write_bool(self.delay_sends[0]);
        writer.write_bool(self.delay_sends[1]);
        writer.write_u8(self.master_volume);
        writer.write_u8(self.master_gain);
        writer.write_u32(self.clock);
        writer.write_u16(self.output as u16);
    }

    pub(crate) fn load_state(&mut self, reader: &mut StateReader) -> Result<(), InvalidState> {
        let mut next = self.clone();
        reader.read_into(&mut next.kernel[..])?;
        reader.read_into(&mut next.tables[..])?;
        reader.read_into(&mut next.buffers[..])?;
        next.kernel_cursor = reader.read_u16()?;
        next.table_cursors = [reader.read_u16()?, reader.read_u16()?];
        for voice in &mut next.voices {
            for word in [
                &mut voice.phase,
                &mut voice.index,
                &mut voice.start,
                &mut voice.end,
                &mut voice.loop_length,
                &mut voice.offset,
            ] {
                *word = reader.read_u32()?;
            }
            voice.step = reader.read_u16()?;
            reader.read_into(&mut voice.history)?;
            voice.volume = reader.read_u8()?;
            voice.interpolate = reader.read_bool()?;
        }
        for delay in &mut next.delays {
            delay.base = reader.read_u16()?;
            delay.length = reader.read_u16()?;
            delay.index = reader.read_u16()?;
            delay.settling = reader.read_bool()?;
            delay.level = reader.read_u8()?;
            delay.feedback = reader.read_u8()?;
            for send in &mut delay.sends {
                *send = reader.read_bool()?;
            }
        }
        next.on = reader.read_bool()?;
        next.delay_sends = [reader.read_bool()?, reader.read_bool()?];
        next.master_volume = reader.read_u8()?;
        next.master_gain = reader.read_u8()?;
        next.clock = reader.read_u32()?;
        next.output = reader.read_u16()? as i16;
        if next.kernel_cursor > 0x3FF
            || next.table_cursors.iter().any(|&c| c > 0xFFF)
            || next.clock > next.cpu_rate
            || next.master_gain > 3
            || next
                .voices
                .iter()
                .any(|v| v.phase > 0xFFFF || v.volume > 0x3F)
        {
            return Err(InvalidState::corrupt(
                "MXM-1 audio: register out of range".to_string(),
            ));
        }
        *self = next;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A chip with the kernel's centre tap at 127, voice 0 on instrument 0 of table A (one
    /// 4-byte loop at PRG 0), interpolation off, full volume.
    fn playing(prg_step: u16) -> MxmAudio {
        let mut chip = MxmAudio::new(NesRegion::Ntsc);
        chip.write(0x5120, 0);
        chip.write(0x5121, 0x7F);
        chip.write(0x5122, 0);
        for byte in [0, 0, 0, 0, 4, 0, 0, 0, 4, 0, 0, 0, 0, 0, 0, 0] {
            chip.write(0x5123, byte);
        }
        chip.write(0x4203, 0);
        chip.write(0x4200, prg_step.to_le_bytes()[0]);
        chip.write(0x4201, prg_step.to_le_bytes()[1]);
        chip.write(0x4202, 0xC0 | 0x3F);
        chip.write(0x42FE, 0xFF);
        chip.write(0x42FF, 0x80);
        chip
    }

    #[test]
    fn the_registers_land_where_mesenmxm_puts_them() {
        let mut chip = playing(0x1234);
        assert_eq!(chip.voices[0].step, 0x1234);
        assert_eq!(chip.voices[0].volume, 0x3F);
        assert!(!chip.voices[0].interpolate);
        assert_eq!((chip.voices[0].end, chip.voices[0].loop_length), (4, 4));
        chip.write(0x4274, 0x12);
        assert_eq!(chip.voices[7].offset, 0x120);
        chip.write(0x42F0, 0x21);
        assert!(chip.delays[0].sends[0] && chip.delays[1].sends[1]);
        assert!(!chip.delays[0].sends[1]);
        chip.write(0x42F7, 0x20);
        assert_eq!(chip.delays[1].length, 0x2000);
        assert!(chip.delays[1].settling);
        assert_eq!((chip.master_volume, chip.master_gain), (0x3F, 3));
    }

    #[test]
    fn a_voice_steps_through_its_loop_and_reaches_the_output() {
        // Half a sample a phase step: voice 0 steps four times per output sample, so each output
        // ends on a whole sample, on the kernel's first phase.
        let mut chip = playing(0x8000);
        let prg = [0x40_u8, 0x40, 0x40, 0x40];
        let mut outputs = Vec::new();
        for _ in 0..(CPU_RATE_NTSC / OUTPUT_RATE + 2) * 4 {
            chip.step_cpu_cycle(&prg);
            outputs.push(chip.output);
        }
        assert!(chip.voices[0].index < 4, "the loop keeps the index inside");
        assert_eq!(chip.voices[0].history, [0x40; HISTORY]);
        // 63 x 64 x 127 at full volume, then `>> 16`, `>> 1` and the 10-bit wrap, times 8.
        let total = 63 * 64 * 127;
        let master = ((63 * total) >> 16) >> 1;
        assert_eq!(*outputs.last().unwrap(), i16::try_from(master * 8).unwrap());
        assert!(
            chip.level() < 0,
            "this mixer subtracts M, so a positive output is negative"
        );
    }

    #[test]
    fn the_chip_is_silent_and_still_until_turned_on() {
        let mut chip = playing(0xFFFF);
        chip.write(0x42FF, 0);
        for _ in 0..1000 {
            chip.step_cpu_cycle(&[0x40; 4]);
        }
        assert_eq!(chip.output, 0);
        assert_eq!(chip.voices[0].index, 0);
    }

    #[test]
    fn a_delay_line_neither_returns_nor_feeds_back_until_it_has_wrapped() {
        let mut chip = playing(0);
        chip.write(0x42F3, 0x01);
        chip.write(0x42F4, 0x3F);
        chip.buffers[0] = 0x40;
        chip.render(&[0; 4]);
        assert_eq!(chip.delays[0].index, 1);
        assert!(chip.delays[0].settling);
        for _ in 1..0x100 {
            chip.render(&[0; 4]);
        }
        assert!(!chip.delays[0].settling);
        assert_eq!(chip.delays[0].index, 0);
    }

    #[test]
    fn the_state_survives_a_save_and_restore() {
        let mut chip = playing(0x8000);
        for _ in 0..5000 {
            chip.step_cpu_cycle(&[1, 2, 3, 4]);
        }
        let mut writer = StateWriter::with_capacity(0);
        chip.save_state(&mut writer);
        let bytes = writer.into_vec();
        let mut other = MxmAudio::new(NesRegion::Ntsc);
        other
            .load_state(&mut StateReader::new(&bytes, 0).unwrap())
            .unwrap();
        assert_eq!(other, chip);
    }
}
