//! Lot BARCODE, step 8 (owner request, 2026-12-10): the barcode reader's camera. A thread reads
//! the chosen camera, sends a small picture of what it sees for the reader's window, and looks
//! for an EAN-13 or EAN-8 in each frame: a code it reads goes to the game as a typed one.
//!
//! The capture is `nokhwa` (the system's camera interface: Media Foundation, `AVFoundation`,
//! `Video4Linux`), the reading `rxing` (`ZXing` in Rust). Both come with the `camera` feature.

use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};

use nokhwa::pixel_format::RgbFormat;
use nokhwa::utils::{CameraIndex, RequestedFormat, RequestedFormatType};
use nokhwa::Camera;
use zax_platform::ui_image::{UiPicture, FIRST_PICTURE_ID};

/// The texture of the camera's picture in the reader's window (after the players' sights and
/// the robot's pictures).
pub const PREVIEW_PICTURE_ID: usize = FIRST_PICTURE_ID + 68;

/// The widest picture sent for the window, in pixels.
const PREVIEW_WIDTH: u32 = 480;

/// The time between two pictures sent for the window.
const PREVIEW_PERIOD: Duration = Duration::from_millis(66);

/// The frame in the middle of the picture where a card is read first, as parts of its width
/// and height: with several cards in sight, the one in the frame is the one swiped.
pub const RETICLE: [f32; 2] = [0.6, 0.4];

/// A card read again within this time is the same swipe.
const SAME_CARD: Duration = Duration::from_millis(2500);

/// A camera of the system.
#[derive(Debug, Clone)]
pub struct CameraDevice {
    /// Its name, as the system gives it (what the settings keep).
    pub name: String,
    index: CameraIndex,
}

/// The cameras of the system, or why they cannot be listed.
///
/// # Errors
/// The system has no camera interface `nokhwa` knows, or it refused the list.
pub fn devices() -> Result<Vec<CameraDevice>, String> {
    let backend = nokhwa::native_api_backend().ok_or_else(|| "no camera interface".to_owned())?;
    let list = nokhwa::query(backend).map_err(|error| error.to_string())?;
    Ok(list
        .into_iter()
        .map(|info| CameraDevice {
            name: info.human_name().trim().to_owned(),
            index: info.index().clone(),
        })
        .collect())
}

/// The cameras listed last: the list takes the system a moment, the windows ask for it each
/// frame.
static LISTED: std::sync::Mutex<Option<Result<Vec<CameraDevice>, String>>> =
    std::sync::Mutex::new(None);

/// The cameras of the system, listed again when `refresh` (or the first time).
///
/// # Errors
/// As [`devices`].
pub fn listed_devices(refresh: bool) -> Result<Vec<CameraDevice>, String> {
    let mut listed = LISTED
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if refresh || listed.is_none() {
        *listed = Some(devices());
    }
    listed.clone().unwrap_or_else(|| Ok(Vec::new()))
}

/// The camera named `name` (the settings' key), or the first one for no name or a camera
/// that is gone.
#[must_use]
pub fn chosen_device(name: &str) -> Option<CameraDevice> {
    let devices = listed_devices(false).ok()?;
    devices
        .iter()
        .find(|device| device.name == name)
        .or_else(|| devices.first())
        .cloned()
}

/// What the camera's thread tells the window.
#[derive(Debug)]
pub enum CameraEvent {
    /// The camera is open: the size of its frames.
    Opened { width: u32, height: u32 },
    /// What it sees, made small.
    Preview(UiPicture),
    /// A code it read on a card.
    Code(String),
    /// It could not be opened, or stopped sending frames.
    Failed(String),
}

/// A camera that reads barcodes, on its own thread; dropping it stops the thread.
#[derive(Debug)]
pub struct CameraReader {
    /// The camera's name.
    pub name: String,
    events: Receiver<CameraEvent>,
    stop: Arc<AtomicBool>,
}

impl CameraReader {
    /// Opens `device` on a new thread.
    #[must_use]
    pub fn start(device: &CameraDevice) -> Self {
        let (sender, events) = mpsc::channel();
        let stop = Arc::new(AtomicBool::new(false));
        let index = device.index.clone();
        let thread_stop = Arc::clone(&stop);
        let spawned = std::thread::Builder::new()
            .name("barcode-camera".to_owned())
            .spawn(move || run(&index, &thread_stop, &sender));
        if let Err(error) = spawned {
            let (sender, failed) = mpsc::channel();
            let _ = sender.send(CameraEvent::Failed(error.to_string()));
            return Self {
                name: device.name.clone(),
                events: failed,
                stop,
            };
        }
        Self {
            name: device.name.clone(),
            events,
            stop,
        }
    }

    /// What the thread told since the last call.
    #[must_use]
    pub fn poll(&self) -> Vec<CameraEvent> {
        self.events.try_iter().collect()
    }
}

impl Drop for CameraReader {
    fn drop(&mut self) {
        // The thread ends after the frame it waits for; it is not waited for here, a camera
        // that stopped answering must not freeze the window.
        self.stop.store(true, Ordering::Relaxed);
    }
}

/// Opens the camera; a few tries, for the thread of a camera closed just before that still
/// holds it.
fn open(index: &CameraIndex) -> Result<Camera, String> {
    let mut last = String::new();
    for _ in 0..5 {
        // The most pixels: bars are thin. A camera that cannot give them gives its default.
        let wanted = [
            RequestedFormatType::AbsoluteHighestResolution,
            RequestedFormatType::None,
        ];
        for kind in wanted {
            match Camera::new(index.clone(), RequestedFormat::new::<RgbFormat>(kind)) {
                Ok(mut camera) => match camera.open_stream() {
                    Ok(()) => return Ok(camera),
                    Err(error) => last = error.to_string(),
                },
                Err(error) => last = error.to_string(),
            }
        }
        std::thread::sleep(Duration::from_millis(300));
    }
    Err(last)
}

/// The camera's thread.
fn run(index: &CameraIndex, stop: &AtomicBool, sender: &Sender<CameraEvent>) {
    let mut camera = match open(index) {
        Ok(camera) => camera,
        Err(error) => {
            let _ = sender.send(CameraEvent::Failed(error));
            return;
        }
    };
    let size = camera.resolution();
    let _ = sender.send(CameraEvent::Opened {
        width: size.width(),
        height: size.height(),
    });
    let mut last_card: Option<(String, Instant)> = None;
    let mut last_preview: Option<Instant> = None;
    while !stop.load(Ordering::Relaxed) {
        let frame = match camera.frame() {
            Ok(frame) => frame,
            Err(error) => {
                let _ = sender.send(CameraEvent::Failed(error.to_string()));
                break;
            }
        };
        let Ok(image) = frame.decode_image::<RgbFormat>() else {
            continue;
        };
        let (width, height) = (image.width(), image.height());
        let rgb = image.into_raw();
        if last_preview.is_none_or(|time| time.elapsed() >= PREVIEW_PERIOD) {
            last_preview = Some(Instant::now());
            if sender
                .send(CameraEvent::Preview(preview(&rgb, width, height)))
                .is_err()
            {
                break;
            }
        }
        let luma = luma(&rgb);
        let Some(code) =
            read_framed(&luma, width, height).or_else(|| read_code(luma, width, height))
        else {
            continue;
        };
        let again = last_card
            .as_ref()
            .is_some_and(|(seen, time)| *seen == code && time.elapsed() < SAME_CARD);
        last_card = Some((code.clone(), Instant::now()));
        if !again && sender.send(CameraEvent::Code(code)).is_err() {
            break;
        }
    }
    let _ = camera.stop_stream();
}

/// The brightness of each pixel of an RGB frame.
fn luma(rgb: &[u8]) -> Vec<u8> {
    rgb.chunks_exact(3)
        .map(|pixel| {
            let sum =
                u32::from(pixel[0]) * 77 + u32::from(pixel[1]) * 150 + u32::from(pixel[2]) * 29;
            // Under 256 after the shift.
            #[allow(clippy::cast_possible_truncation)]
            let value = (sum >> 8) as u8;
            value
        })
        .collect()
}

/// The code seen in the [`RETICLE`] of a frame.
fn read_framed(luma: &[u8], width: u32, height: u32) -> Option<String> {
    // Fractions of the picture's sides, which are under 2^24: exact as f32, and back.
    #[allow(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss
    )]
    let part = |side: u32, share: f32| (side as f32 * share) as u32;
    let (framed_width, framed_height) = (part(width, RETICLE[0]), part(height, RETICLE[1]));
    if framed_width == 0 || framed_height == 0 {
        return None;
    }
    let (left, top) = ((width - framed_width) / 2, (height - framed_height) / 2);
    let mut framed = Vec::with_capacity((framed_width * framed_height) as usize);
    for y in top..top + framed_height {
        let at = (y * width + left) as usize;
        framed.extend_from_slice(luma.get(at..at + framed_width as usize)?);
    }
    read_code(framed, framed_width, framed_height)
}

/// The EAN-13 or EAN-8 seen in a frame, its digits as printed.
fn read_code(luma: Vec<u8>, width: u32, height: u32) -> Option<String> {
    let mut hints = rxing::DecodeHints {
        PossibleFormats: Some(HashSet::from([
            rxing::BarcodeFormat::EAN_13,
            rxing::BarcodeFormat::EAN_8,
        ])),
        TryHarder: Some(true),
        ..rxing::DecodeHints::default()
    };
    // `detect_in_luma` swaps the width and the height; this one takes them in order.
    let result =
        rxing::helpers::detect_in_luma_with_hints(luma, width, height, None, &mut hints).ok()?;
    let text = result.getText();
    zax_nes::barcode::parse(text).map(|_| text.to_owned())
}

/// The frame made at most [`PREVIEW_WIDTH`] wide, in RGBA.
fn preview(rgb: &[u8], width: u32, height: u32) -> UiPicture {
    let step = width.div_ceil(PREVIEW_WIDTH).max(1);
    let (small_width, small_height) = (width / step, height / step);
    let mut rgba = Vec::with_capacity((small_width * small_height * 4) as usize);
    for y in 0..small_height {
        for x in 0..small_width {
            let at = (((y * step) * width + x * step) * 3) as usize;
            let pixel = rgb.get(at..at + 3).unwrap_or(&[0, 0, 0]);
            rgba.extend_from_slice(&[pixel[0], pixel[1], pixel[2], 255]);
        }
    }
    UiPicture {
        width: small_width,
        height: small_height,
        rgba,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_small_picture_keeps_the_proportions() {
        let rgb = vec![10_u8; 1920 * 1080 * 3];
        let small = preview(&rgb, 1920, 1080);
        assert_eq!((480, 270), (small.width, small.height));
        assert_eq!(480 * 270 * 4, small.rgba.len());
        assert_eq!(&[10, 10, 10, 255], &small.rgba[..4]);
    }

    #[test]
    fn a_drawn_ean_13_is_read() {
        // The bars of 4901234567894, three pixels a module, on a white page.
        let digits = zax_nes::barcode::parse("4901234567894").unwrap();
        let modules = zax_nes::barcode::modules(&digits);
        let (scale, height) = (3_u32, 80_u32);
        let width = u32::try_from(modules.len()).unwrap() * scale + 40;
        let mut picture = vec![255_u8; (width * height) as usize];
        for y in 10..height - 10 {
            for (index, module) in modules.iter().enumerate() {
                if *module == 1 {
                    for dx in 0..scale {
                        let x = 20 + u32::try_from(index).unwrap() * scale + dx;
                        picture[(y * width + x) as usize] = 0;
                    }
                }
            }
        }
        assert_eq!(
            Some("4901234567894".to_owned()),
            read_code(picture, width, height)
        );
    }
}

#[cfg(test)]
mod picture_probe {
    /// A picture given in `ZAXNES_BARCODE_PICTURE` (a binary PGM, grey levels): the codes read on the whole of it,
    /// then on each cell of a 3 x 3 grid. Prints only; for checking a photo by hand.
    #[test]
    #[ignore = "needs a picture"]
    fn read_a_picture() {
        let Ok(path) = std::env::var("ZAXNES_BARCODE_PICTURE") else {
            return;
        };
        let file = std::fs::read(path).unwrap();
        // P5, the width, the height and the depth, then the pixels.
        let mut fields = file.splitn(5, u8::is_ascii_whitespace);
        let _magic = fields.next();
        let mut number = || -> u32 {
            std::str::from_utf8(fields.next().unwrap())
                .unwrap()
                .parse()
                .unwrap()
        };
        let (width, height, _depth) = (number(), number(), number());
        let luma = file[file.len() - (width * height) as usize..].to_vec();
        println!("framed: {:?}", super::read_framed(&luma, width, height));
        println!("whole: {:?}", super::read_code(luma.clone(), width, height));
        for row in 0..3 {
            for column in 0..3 {
                let (x0, y0) = (column * width / 3, row * height / 3);
                let (w, h) = (width / 3, height / 3);
                let mut cell = Vec::with_capacity((w * h) as usize);
                for y in y0..y0 + h {
                    let at = (y * width + x0) as usize;
                    cell.extend_from_slice(&luma[at..at + w as usize]);
                }
                println!("cell {row},{column}: {:?}", super::read_code(cell, w, h));
            }
        }
    }
}
