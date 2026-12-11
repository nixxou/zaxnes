//! Lot KEYBOARDS (owner request, 2026-12-10): the Famicom Data Recorder, the cassette player of
//! Family BASIC (and of the level editors of Excitebike, Wrecking Crew, Mach Rider...).
//!
//! Reference (read, not copied): MesenCE `FamilyBasicDataRecorder.h`. The signal is sampled
//! once every 88 master clocks. Recording takes D0 of the `$4016` writes; playing answers on D1
//! of `$4016`, while D2 of the last write is set. A tape file holds the samples, 8 a byte, the
//! first in the least significant bit: MesenCE's files play here and the other way round.
//!
//! Where the tape is follows the CPU cycle, so the run-ahead's extra frames move nothing that
//! the real frame's restore does not put back ([`TapeMark`]).

use std::sync::Arc;

/// The master clocks of one sample.
const CLOCKS_PER_SAMPLE: u64 = 88;

/// A tape being played: its samples and the CPU cycle its first one started on.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Playback {
    samples: Arc<[u8]>,
    start: i64,
}

/// A tape being recorded: the samples so far, how many, the level of the line, and the CPU
/// cycle the first one started on.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Recording {
    samples: Vec<u8>,
    count: u64,
    level: bool,
    start: i64,
}

/// Which lines a tape player is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TapeWiring {
    /// Nintendo's Data Recorder behind the Family BASIC keyboard: out D0 of the `$4016`
    /// writes, in `$4016` D1 while D2 of the last write is set (MesenCE).
    Family,
    /// The Bit-79's: out D1, in `$4016` D2 (NintendulatorNRS).
    Bit79,
    /// The Dongda PEC-586's: out D1, in `$4016` D1 and D2 (NintendulatorNRS).
    Pec586,
    /// The Spanish PEC-586's (mapper 371): the board's own lines, out `$51xx` D0, in `$55xx`
    /// D2 (NintendulatorNRS `mapper371.cpp`, and mapper 257's small board); `$4016` reaches
    /// nothing.
    Pec586Board,
    /// Mapper 257's large board: out `$51xx` D2, in `$53xx` D2 (`mapper257-Large.h`).
    Pec586BoardLarge,
}

/// The Data Recorder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DataRecorder {
    /// The master clocks of one CPU cycle (12 NTSC, 16 PAL, 15 Dendy).
    clocks_per_cycle: u64,
    wiring: TapeWiring,
    /// D2 of the last `$4016` write.
    enabled: bool,
    playback: Option<Playback>,
    recording: Option<Recording>,
}

/// Where a recording was, for the run-ahead's restore: the extra frames' samples are cut off.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TapeMark {
    enabled: bool,
    recorded: Option<(u64, bool)>,
}

impl DataRecorder {
    /// A recorder with no tape, for a console of `clocks_per_cycle` master clocks a CPU cycle.
    #[must_use]
    pub const fn new(clocks_per_cycle: u32) -> Self {
        Self::wired(clocks_per_cycle, TapeWiring::Family)
    }

    /// A player with no tape on the lines `wiring`.
    #[must_use]
    pub const fn wired(clocks_per_cycle: u32, wiring: TapeWiring) -> Self {
        Self {
            clocks_per_cycle: clocks_per_cycle as u64,
            wiring,
            enabled: false,
            playback: None,
            recording: None,
        }
    }

    /// The samples elapsed from `start` to `cycle`.
    fn samples(&self, start: i64, cycle: i64) -> u64 {
        u64::try_from(cycle - start).unwrap_or(0) * self.clocks_per_cycle / CLOCKS_PER_SAMPLE
    }

    /// Plays the tape `samples` from CPU cycle `cycle` on; a recording stops (and is lost: the
    /// host takes it first with [`Self::stop`]).
    pub fn play(&mut self, samples: &[u8], cycle: i64) {
        self.recording = None;
        self.playback = Some(Playback {
            samples: Arc::from(samples),
            start: cycle,
        });
    }

    /// Records from CPU cycle `cycle` on; a tape playing stops.
    pub fn record(&mut self, cycle: i64) {
        self.playback = None;
        self.recording = Some(Recording {
            samples: Vec::new(),
            count: 0,
            level: false,
            start: cycle,
        });
    }

    /// Stops at CPU cycle `cycle`: the recording made, none when the recorder was not
    /// recording.
    pub fn stop(&mut self, cycle: i64) -> Option<Vec<u8>> {
        self.playback = None;
        self.fill_to(cycle);
        self.recording.take().map(|recording| recording.samples)
    }

    /// Whether a tape plays.
    #[must_use]
    pub const fn is_playing(&self) -> bool {
        self.playback.is_some()
    }

    /// Whether the recorder records.
    #[must_use]
    pub const fn is_recording(&self) -> bool {
        self.recording.is_some()
    }

    /// Where the tape is at CPU cycle `cycle`, in seconds of a CPU of `cpu_hz`, and its length
    /// when it plays.
    #[must_use]
    pub fn position(&self, cycle: i64, cpu_hz: f64) -> (f64, Option<f64>) {
        // Sample counts of a tape: far below 2^52, exact as f64.
        #[allow(clippy::cast_precision_loss)]
        let seconds = |samples: u64| {
            samples as f64 * CLOCKS_PER_SAMPLE as f64 / self.clocks_per_cycle as f64 / cpu_hz
        };
        if let Some(playback) = &self.playback {
            let length = playback.samples.len() as u64 * 8;
            let at = self.samples(playback.start, cycle).min(length);
            return (seconds(at), Some(seconds(length)));
        }
        if let Some(recording) = &self.recording {
            return (seconds(self.samples(recording.start, cycle)), None);
        }
        (0.0, None)
    }

    /// Writes the line's level into the recording up to CPU cycle `cycle`.
    fn fill_to(&mut self, cycle: i64) {
        let Some(start) = self.recording.as_ref().map(|recording| recording.start) else {
            return;
        };
        let wanted = self.samples(start, cycle);
        let Some(recording) = self.recording.as_mut() else {
            return;
        };
        while recording.count < wanted {
            let bit = recording.count % 8;
            if bit == 0 {
                recording.samples.push(0);
            }
            if recording.level {
                if let Some(last) = recording.samples.last_mut() {
                    *last |= 1 << bit;
                }
            }
            recording.count += 1;
        }
    }

    /// A `$4016` write on CPU cycle `cycle`. MesenCE records the new level for the time
    /// before the write; here that time keeps the level it had (lead KB2).
    pub fn write(&mut self, value: u8, cycle: i64) {
        self.enabled = match self.wiring {
            TapeWiring::Family => value & 0x04 != 0,
            TapeWiring::Bit79
            | TapeWiring::Pec586
            | TapeWiring::Pec586Board
            | TapeWiring::Pec586BoardLarge => true,
        };
        self.fill_to(cycle);
        let out = match self.wiring {
            TapeWiring::Family => 0x01,
            TapeWiring::Bit79 | TapeWiring::Pec586 => 0x02,
            TapeWiring::Pec586Board => 0x01,
            TapeWiring::Pec586BoardLarge => 0x04,
        };
        if let Some(recording) = self.recording.as_mut() {
            recording.level = value & out != 0;
        }
    }

    /// What it answers on `$4016` on CPU cycle `cycle`: the tape's sample, on the wiring's
    /// line.
    #[must_use]
    pub fn read(&self, cycle: i64) -> u8 {
        let Some(playback) = &self.playback else {
            return 0;
        };
        if !self.enabled {
            return 0;
        }
        let at = self.samples(playback.start, cycle);
        usize::try_from(at / 8)
            .ok()
            .and_then(|byte| playback.samples.get(byte))
            .map_or(0, |byte| {
                let level = (byte >> (at % 8)) & 1;
                match self.wiring {
                    TapeWiring::Family => level << 1,
                    TapeWiring::Bit79
                    | TapeWiring::Pec586Board
                    | TapeWiring::Pec586BoardLarge => level << 2,
                    TapeWiring::Pec586 => level * 0x06,
                }
            })
    }

    /// Where the recorder is, for the run-ahead.
    #[must_use]
    pub fn mark(&self) -> TapeMark {
        TapeMark {
            enabled: self.enabled,
            recorded: self
                .recording
                .as_ref()
                .map(|recording| (recording.count, recording.level)),
        }
    }

    /// Goes back to `mark`: the samples recorded since are cut off.
    pub fn restore(&mut self, mark: TapeMark) {
        self.enabled = mark.enabled;
        if let (Some(recording), Some((count, level))) = (self.recording.as_mut(), mark.recorded) {
            if count < recording.count {
                let bytes = usize::try_from(count.div_ceil(8)).unwrap_or(usize::MAX);
                recording.samples.truncate(bytes);
                if count % 8 != 0 {
                    if let Some(last) = recording.samples.last_mut() {
                        *last &= (1_u8 << (count % 8)) - 1;
                    }
                }
                recording.count = count;
            }
            recording.level = level;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 12 master clocks a cycle (NTSC): 88 clocks = 22/3 cycles a sample.
    fn cycles(samples: i64) -> i64 {
        samples * 88 / 12
    }

    #[test]
    fn a_recording_plays_back_the_same_levels() {
        let mut recorder = DataRecorder::new(12);
        recorder.record(0);
        // 0 for 16 samples, 1 for 8, 0 for 8.
        recorder.write(0x04, 0);
        recorder.write(0x05, cycles(16) + 1);
        recorder.write(0x04, cycles(24) + 1);
        let tape = recorder.stop(cycles(32) + 1).unwrap();
        assert_eq!(vec![0x00, 0x00, 0xFF, 0x00], tape);
        recorder.play(&tape, 1000);
        recorder.write(0x04, 1000);
        let at = |samples: i64| recorder.read(1000 + cycles(samples) + 1);
        assert_eq!(0, at(3));
        assert_eq!(0x02, at(17));
        assert_eq!(0, at(25));
        // Off: nothing.
        recorder.write(0x00, 1000);
        assert_eq!(0, recorder.read(1000 + cycles(17) + 1));
    }

    #[test]
    fn the_run_ahead_restore_cuts_the_extra_samples() {
        let mut recorder = DataRecorder::new(12);
        recorder.record(0);
        recorder.write(0x05, 0);
        recorder.write(0x05, cycles(12) + 1);
        let mark = recorder.mark();
        recorder.write(0x04, cycles(40) + 1);
        recorder.restore(mark);
        let tape = recorder.stop(cycles(12) + 1).unwrap();
        assert_eq!(vec![0xFF, 0x0F], tape);
    }
}
