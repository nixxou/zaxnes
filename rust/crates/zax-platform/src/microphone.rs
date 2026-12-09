//! Lot MIC: a microphone of the machine, read for how loud it is and nothing more, so that the
//! player's voice or breath reaches the microphone of the Famicom's second controller (owner
//! request). No sound is kept: the capture callback keeps the loudest sample it saw, and the
//! main thread takes that peak once a displayed frame.
//!
//! SDL captures on the desktop and in the browser (which asks the player first). On Android it
//! needs the `RECORD_AUDIO` permission, which SDL 2.26 does not request by itself: the open fails
//! there until the activity asks for it.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;

use sdl2::audio::{AudioCallback, AudioDevice, AudioSpecDesired};

use crate::PlatformError;

/// The capture callback: the loudest sample since the main thread last looked.
struct PeakMeter {
    /// The bits of a non-negative `f32`, whose order is the order of the numbers.
    peak: Arc<AtomicU32>,
}

impl AudioCallback for PeakMeter {
    type Channel = f32;

    fn callback(&mut self, samples: &mut [f32]) {
        let loudest = samples
            .iter()
            .fold(0.0_f32, |loudest, sample| loudest.max(sample.abs()));
        if loudest.is_finite() {
            self.peak.fetch_max(loudest.min(1.0).to_bits(), Ordering::Relaxed);
        }
    }
}

/// The machine's default microphone, open and listening.
pub struct MicrophoneInput {
    _device: AudioDevice<PeakMeter>,
    peak: Arc<AtomicU32>,
}

impl MicrophoneInput {
    /// Opens the default recording device: one channel, small blocks, so that a breath shows on
    /// the next frame.
    ///
    /// # Errors
    /// [`PlatformError`] if there is no microphone, or the system or the player refuses it.
    pub fn open(sdl: &sdl2::Sdl) -> Result<Self, PlatformError> {
        let audio = sdl.audio()?;
        let desired = AudioSpecDesired {
            freq: Some(16_000),
            channels: Some(1),
            samples: Some(256),
        };
        let peak = Arc::new(AtomicU32::new(0));
        let meter = Arc::clone(&peak);
        let device = audio.open_capture(None, &desired, move |_spec| PeakMeter { peak: meter })?;
        device.resume();
        Ok(Self {
            _device: device,
            peak,
        })
    }

    /// The loudest sample heard since the last call, 0 (silence) to 1 (full scale).
    #[must_use]
    pub fn take_peak(&self) -> f32 {
        f32::from_bits(self.peak.swap(0, Ordering::Relaxed))
    }
}
