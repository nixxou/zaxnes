//! R.O.B., the Robotic Operating Buddy (Famicom Robot): the accessory that watches the
//! television and moves gyros or blocks (lot ROB, `docs/rd/ROB-EVALUATION.md`).
//!
//! The console has no wire to the robot. A game talks to it by flashing the whole picture, one
//! bit per frame, and hears back only through pad 2, whose A and B buttons the Gyromite trays
//! press when a gyro sits on them. This module is that loop, outside the machine: the host hands
//! it the frame just drawn ([`Rob::end_frame`]) and ORs [`Rob::pad_two_bits`] into the next
//! frame's input word. A game played without it pays nothing.
//!
//! The simulation ([`robot`]) is a port of Robert (github.com/Aluminite/Robert, GPL-3.0, by
//! Aluminite), advanced on emulated time instead of the wall clock.

pub mod robot;

use crate::ppu::Ppu2C02;
use zax_core_api::TileRecord;

pub use robot::{Accessory, Action, Block, Gyro, Robot};

/// What a game can ask of the robot: the 4-bit code of a 13-frame message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    /// Code 0, the TEST screen: the LED blinks as long as the message keeps coming.
    BlinkLed,
    /// Code 1: arms up, open, turned fully right then back to the centre.
    Reset,
    /// Code 2.
    DownOne,
    /// Code 4.
    Left,
    /// Code 5.
    UpTwo,
    /// Code 6.
    CloseArms,
    /// Code 8.
    Right,
    /// Code 9: the LED is lit whenever the robot is idle.
    LedOn,
    /// Code 10.
    OpenArms,
    /// Code 12.
    UpOne,
    /// Code 13.
    DownTwo,
}

impl Command {
    /// The command a 4-bit code stands for, `None` for the five codes that mean nothing.
    #[must_use]
    pub const fn from_code(code: u8) -> Option<Self> {
        Some(match code {
            0 => Self::BlinkLed,
            1 => Self::Reset,
            2 => Self::DownOne,
            4 => Self::Left,
            5 => Self::UpTwo,
            6 => Self::CloseArms,
            8 => Self::Right,
            9 => Self::LedOn,
            10 => Self::OpenArms,
            12 => Self::UpOne,
            13 => Self::DownTwo,
            _ => return None,
        })
    }

    /// The 4-bit code of the command.
    #[must_use]
    pub const fn code(self) -> u8 {
        match self {
            Self::BlinkLed => 0,
            Self::Reset => 1,
            Self::DownOne => 2,
            Self::Left => 4,
            Self::UpTwo => 5,
            Self::CloseArms => 6,
            Self::Right => 8,
            Self::LedOn => 9,
            Self::OpenArms => 10,
            Self::UpOne => 12,
            Self::DownTwo => 13,
        }
    }
}

/// The 13-frame message, read one frame at a time.
///
/// Measured on Gyromite (the probe of `examples/rob_probe.rs`): light is 1, dark is 0, and a
/// message is `0 0 0 1 0 1 w 1 x 1 y 1 z`, the code being `wxyz`. The TEST screen sends no such
/// message: it alternates light and dark for ever, which stands for code 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Decoder {
    bits: u16,
}

impl Default for Decoder {
    fn default() -> Self {
        Self::new()
    }
}

impl Decoder {
    const WINDOW: u16 = 0x1FFF;
    /// The fixed bits of a message: the six of the header and the 1 before each code bit.
    const FIXED: u16 = 0b1_1111_1010_1010;
    const EXPECTED: u16 = 0b0_0010_1010_1010;
    /// The two phases of the TEST screen's alternation.
    const BLINK: [u16; 2] = [0b1_0101_0101_0101, 0b0_1010_1010_1010];

    /// A decoder that has seen nothing that could start a message.
    #[must_use]
    pub const fn new() -> Self {
        Self { bits: Self::WINDOW }
    }

    /// Takes the frame just seen and returns the code of the message it completes, if any.
    pub fn push(&mut self, light: bool) -> Option<u8> {
        self.bits = ((self.bits << 1) | u16::from(light)) & Self::WINDOW;
        let bit = |mask: u16| u8::from(self.bits & mask != 0);
        let code = if Self::BLINK.contains(&self.bits) {
            0
        } else if self.bits & Self::FIXED == Self::EXPECTED {
            (bit(0x40) << 3) | (bit(0x10) << 2) | (bit(0x04) << 1) | bit(0x01)
        } else {
            return None;
        };
        // The frames of a message cannot start the next one.
        self.bits = Self::WINDOW;
        Some(code)
    }
}

/// How bright the composite signal of a NES colour is, from 0 (black) to 1 (white): the mean of
/// the two voltages its square wave alternates between (the NTSC levels of the 2C02, normalised).
#[must_use]
pub fn luma(color_index: u8) -> f64 {
    const LOW: [f64; 4] = [-0.117, 0.0, 0.308, 0.715];
    const HIGH: [f64; 4] = [0.397, 0.681, 1.0, 1.0];
    let level = usize::from((color_index >> 4) & 3);
    match color_index & 0x0F {
        0x0 => HIGH[level],
        0xD => LOW[level].max(0.0),
        0xE | 0xF => 0.0,
        _ => f64::midpoint(LOW[level], HIGH[level]).max(0.0),
    }
}

/// The points of the picture the sensor averages: a 4 by 4 grid over its middle, as Robert's
/// Mesen script samples it. The real field of view depends on where the robot stands.
const SENSOR_COLUMNS: [i32; 4] = [53, 103, 153, 203];
const SENSOR_ROWS: [i32; 4] = [60, 100, 140, 180];

/// From which mean brightness the sensor reads a frame as light. The command green ($2A) is
/// 0.65 and the TEST green ($19) 0.34; the darkest chromas ($01 to $0C) are 0.14. The real
/// threshold is not known.
pub const LIGHT_THRESHOLD: f64 = 0.25;

/// The mean brightness of the frame `ppu` has just drawn, over the sensor's field of view.
#[must_use]
pub fn brightness(ppu: &Ppu2C02) -> f64 {
    mean_luma(|x, y| ppu.compose_recorded_color(x, y))
}

/// The mean brightness of a published frame, from its tile records and its palette (what every
/// engine hands the host), over the sensor's field of view.
#[must_use]
pub fn brightness_of(records: &[TileRecord], palette: &[u8; 32]) -> f64 {
    mean_luma(|x, y| compose(records, palette, x, y))
}

fn mean_luma(mut color_at: impl FnMut(i32, i32) -> u8) -> f64 {
    let mut sum = 0.0;
    for &y in &SENSOR_ROWS {
        for &x in &SENSOR_COLUMNS {
            sum += luma(color_at(x, y));
        }
    }
    sum / 16.0
}

/// The colour shown at (`x`, `y`), composed from `records` in the NES order: a front sprite of
/// the lowest index, else the background, else a sprite behind it, else the backdrop (the rule
/// of `Ppu2C02::compose_recorded_color`).
fn compose(records: &[TileRecord], palette: &[u8; 32], x: i32, y: i32) -> u8 {
    let mut front: Option<(i32, usize)> = None;
    let mut behind: Option<(i32, usize)> = None;
    let mut background: Option<usize> = None;
    for record in records {
        let (Ok(column), Ok(row)) = (
            usize::try_from(x - i32::from(record.x)),
            usize::try_from(y - i32::from(record.y)),
        ) else {
            continue;
        };
        let Some(pixel) = record
            .displayed_pixel(column, row)
            .filter(|&pixel| pixel != 0)
        else {
            continue;
        };
        let entry = usize::from(record.palette & 3) * 4 + usize::from(pixel);
        if record.background {
            background = Some(entry);
        } else {
            let slot = if record.hidden {
                &mut behind
            } else {
                &mut front
            };
            if slot.is_none_or(|(index, _)| record.index < index) {
                *slot = Some((record.index, 0x10 + entry));
            }
        }
    }
    let entry = front
        .map(|(_, entry)| entry)
        .or(background)
        .or(behind.map(|(_, entry)| entry))
        .unwrap_or(0);
    // Entries 0, 4, 8 and 12 of the sprites are those of the background.
    let entry = if entry >= 0x10 && entry % 4 == 0 {
        entry - 0x10
    } else {
        entry
    };
    palette[entry & 0x1F] & 0x3F
}

/// The NES colour (0 to 63) shown at (`x`, `y`) of the frame `records` and `palette` describe,
/// by the sensor's rule.
#[must_use]
pub fn color_at(records: &[TileRecord], palette: &[u8; 32], x: i32, y: i32) -> u8 {
    compose(records, palette, x, y)
}

/// The width and height of the picture [`picture`] composes.
pub const PICTURE_SIZE: (usize, usize) = (256, 240);

/// The whole picture composed from `records` by the rule of [`compose`] (the same colour at
/// every pixel), but a tile at a time rather than a pixel at a time: the NES colour (0 to 63) of
/// each pixel, row by row, into `out`. For the television the robot looks at.
pub fn picture(records: &[TileRecord], palette: &[u8; 32], out: &mut Vec<u8>) {
    const UNSET: u8 = 0xFF;
    let (width, height) = PICTURE_SIZE;
    let size = width * height;
    let mut background = vec![UNSET; size];
    let mut front = vec![(i32::MAX, UNSET); size];
    let mut behind = vec![(i32::MAX, UNSET); size];
    for record in records {
        if record.is_empty() {
            continue;
        }
        for row in 0..8_usize {
            let Ok(y) = usize::try_from(i32::from(record.y) + i32::try_from(row).unwrap_or(0))
            else {
                continue;
            };
            if y >= height {
                continue;
            }
            for column in 0..8_usize {
                let Ok(x) =
                    usize::try_from(i32::from(record.x) + i32::try_from(column).unwrap_or(0))
                else {
                    continue;
                };
                if x >= width {
                    continue;
                }
                let Some(pixel) = record
                    .displayed_pixel(column, row)
                    .filter(|&pixel| pixel != 0)
                else {
                    continue;
                };
                let entry = (record.palette & 3) * 4 + pixel;
                let at = y * width + x;
                if record.background {
                    background[at] = entry;
                } else {
                    let slot = if record.hidden {
                        &mut behind[at]
                    } else {
                        &mut front[at]
                    };
                    if record.index < slot.0 {
                        *slot = (record.index, 0x10 + entry);
                    }
                }
            }
        }
    }
    out.clear();
    out.extend((0..size).map(|at| {
        let entry = [front[at].1, background[at], behind[at].1]
            .into_iter()
            .find(|&entry| entry != UNSET)
            .unwrap_or(0);
        let entry = if entry >= 0x10 && entry % 4 == 0 {
            entry - 0x10
        } else {
            entry
        };
        palette[usize::from(entry & 0x1F)] & 0x3F
    }));
}

/// The robot in front of the screen: its sensor, its decoder and its body.
#[derive(Clone, Debug)]
pub struct Rob {
    decoder: Decoder,
    robot: Robot,
    last_command: Option<Command>,
}

impl Rob {
    /// A robot set up with `accessory`, switched on now: it starts with its reset movement.
    #[must_use]
    pub fn new(accessory: Accessory) -> Self {
        Self {
            decoder: Decoder::new(),
            robot: Robot::new(accessory),
            last_command: None,
        }
    }

    /// The whole accessory as numbers, for the host's savestates: the frames the sensor has
    /// seen of a message, the last command, then the body ([`Robot::save`]).
    #[must_use]
    pub fn save(&self) -> Vec<f64> {
        let mut out = vec![
            f64::from(self.decoder.bits),
            self.last_command
                .map_or(-1.0, |command| f64::from(command.code())),
        ];
        out.extend(self.robot.save());
        out
    }

    /// Puts the accessory as [`Self::save`] wrote it. Refused, everything left as it is, when
    /// the numbers are not those of a robot with the same set.
    pub fn load(&mut self, values: &[f64]) -> bool {
        let [bits, command, body @ ..] = values else {
            return false;
        };
        let Some(bits) = (0..=Decoder::WINDOW).find(|&seen| (f64::from(seen) - bits).abs() < 0.25)
        else {
            return false;
        };
        let last_command = (0..16_u8)
            .find(|&code| (f64::from(code) - command).abs() < 0.25)
            .and_then(Command::from_code);
        if !self.robot.load(body) {
            return false;
        }
        self.decoder.bits = bits;
        self.last_command = last_command;
        true
    }

    /// The frame `ppu` has just drawn went by, and `seconds` of time with it.
    pub fn end_frame(&mut self, ppu: &Ppu2C02, seconds: f64) {
        self.see(brightness(ppu) >= LIGHT_THRESHOLD, seconds);
    }

    /// A frame of `records` and `palette` went by (what the engine published), and `seconds`
    /// of time with it.
    pub fn end_published_frame(
        &mut self,
        records: &[TileRecord],
        palette: &[u8; 32],
        seconds: f64,
    ) {
        self.see(brightness_of(records, palette) >= LIGHT_THRESHOLD, seconds);
    }

    /// One frame went by, seen as `light` or dark, and `seconds` of time with it.
    pub fn see(&mut self, light: bool, seconds: f64) {
        if let Some(command) = self.decoder.push(light).and_then(Command::from_code) {
            self.last_command = Some(command);
            self.robot.start(command);
        }
        self.robot.tick(seconds);
    }

    /// What the trays hold down on pad 2, as bits of the input word: A is bit 8, B bit 9.
    #[must_use]
    pub fn pad_two_bits(&self) -> u16 {
        let (a, b) = self.robot.buttons();
        (u16::from(a) << 8) | (u16::from(b) << 9)
    }

    /// The body, for whoever draws it.
    #[must_use]
    pub const fn robot(&self) -> &Robot {
        &self.robot
    }

    /// The body, for the player's hand (putting a fallen gyro or block back).
    pub const fn robot_mut(&mut self) -> &mut Robot {
        &mut self.robot
    }

    /// The last command the robot understood, whether it obeyed it or was busy.
    #[must_use]
    pub const fn last_command(&self) -> Option<Command> {
        self.last_command
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn send(decoder: &mut Decoder, bits: &str) -> Vec<u8> {
        bits.chars()
            .filter_map(|bit| decoder.push(bit == '1'))
            .collect()
    }

    #[test]
    fn the_whole_picture_is_the_sensor_composition_at_every_pixel() {
        // Overlapping background tiles, sprites in front and behind, flips, the screen's edges.
        let plane = |seed: u64| seed.wrapping_mul(0x9E37_79B9_7F4A_7C15);
        let mut records = Vec::new();
        for k in 0..40_i16 {
            let seed = u64::try_from(k).unwrap_or(0) + 1;
            records.push(TileRecord::new(
                plane(seed),
                plane(seed * 3),
                k * 7 - 7,
                (k * 13) % 245 - 1,
                i32::from(k % 9),
                k % 2 == 0,
                k % 3 == 0,
                k % 5 == 0,
                u8::try_from(k % 4).unwrap_or(0),
                k % 4 != 1,
            ));
        }
        let palette: [u8; 32] = std::array::from_fn(|k| u8::try_from(k * 2 + 1).unwrap_or(0));
        let mut out = Vec::new();
        picture(&records, &palette, &mut out);
        let (width, height) = PICTURE_SIZE;
        assert_eq!(width * height, out.len());
        for y in 0..height {
            for x in 0..width {
                let (xi, yi) = (i32::try_from(x).unwrap(), i32::try_from(y).unwrap());
                assert_eq!(compose(&records, &palette, xi, yi), out[y * width + x], "{x},{y}");
            }
        }
    }

    #[test]
    fn the_message_measured_on_gyromite_is_up_two() {
        let mut decoder = Decoder::new();
        // Frames 302 to 314 of the DIRECT screen with Up held, between two lit game frames.
        assert_eq!(vec![5], send(&mut decoder, "1110001010111011111"));
        assert_eq!(Some(Command::UpTwo), Command::from_code(5));
    }

    #[test]
    fn a_steady_picture_is_no_message() {
        let mut decoder = Decoder::new();
        assert_eq!(0, send(&mut decoder, &"1".repeat(200)).len());
        assert_eq!(0, send(&mut decoder, &"0".repeat(200)).len());
    }

    #[test]
    fn the_test_screen_blinks_once_per_thirteen_frames() {
        let mut decoder = Decoder::new();
        let codes = send(&mut decoder, &"10".repeat(65));
        assert_eq!(vec![0; 10], codes);
    }

    #[test]
    fn every_code_is_read_back() {
        for code in 0u8..16 {
            let mut message = String::from("000101");
            for shift in (0..4).rev() {
                message.push(if code >> shift & 1 == 1 { '1' } else { '0' });
                if shift > 0 {
                    message.push('1');
                }
            }
            let mut decoder = Decoder::new();
            assert_eq!(vec![code], send(&mut decoder, &message), "code {code}");
        }
    }

    #[test]
    fn the_two_greens_are_light_and_black_is_dark() {
        assert!(luma(0x2A) >= LIGHT_THRESHOLD);
        assert!(luma(0x19) >= LIGHT_THRESHOLD);
        assert!(luma(0x0F) < LIGHT_THRESHOLD);
        assert!(luma(0x0C) < LIGHT_THRESHOLD);
    }
}
