//! The Wii Remote's IR camera (lot WIIMOTE, W1): its start-up writes, its sensitivity settings
//! and the points it reports, as `WiiBrew` documents them. The camera sees up to four IR spots
//! on a 1024 x 768 grid.

use super::report::{self, Space};

/// The camera's width in its own units.
pub const CAMERA_WIDTH: u16 = 1024;
/// The camera's height in its own units.
pub const CAMERA_HEIGHT: u16 = 768;

/// The register that turns the camera's settings on.
const REG_CONTROL: u32 = 0x00b0_0030;
/// The first sensitivity block (9 bytes).
const REG_SENSITIVITY_1: u32 = 0x00b0_0000;
/// The second sensitivity block (2 bytes).
const REG_SENSITIVITY_2: u32 = 0x00b0_001a;
/// The data mode register.
const REG_MODE: u32 = 0x00b0_0033;

/// The basic data mode: 10 bytes for four points, no size.
pub const MODE_BASIC: u8 = 0x01;

/// The sensitivity settings `WiiBrew` lists: the Wii's five levels, 1 the least sensitive.
pub const SENSITIVITY: [([u8; 9], [u8; 2]); 5] = [
    (
        [0x02, 0x00, 0x00, 0x71, 0x01, 0x00, 0x64, 0x00, 0xfe],
        [0xfd, 0x05],
    ),
    (
        [0x02, 0x00, 0x00, 0x71, 0x01, 0x00, 0x96, 0x00, 0xb4],
        [0xb3, 0x04],
    ),
    (
        [0x02, 0x00, 0x00, 0x71, 0x01, 0x00, 0xaa, 0x00, 0x64],
        [0x63, 0x03],
    ),
    (
        [0x02, 0x00, 0x00, 0x71, 0x01, 0x00, 0xc8, 0x00, 0x36],
        [0x35, 0x03],
    ),
    (
        [0x07, 0x00, 0x00, 0x71, 0x01, 0x00, 0x72, 0x00, 0x20],
        [0x1f, 0x03],
    ),
];

/// The level the camera starts at: the Wii's default (3).
pub const DEFAULT_SENSITIVITY: usize = 2;

/// One step of the camera's start-up.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    /// An output report sent as it is.
    Send(Vec<u8>),
    /// A register write, acknowledged before the next step.
    Write(u32, Vec<u8>),
}

/// The start-up of the camera in `mode` at the sensitivity level `level` (0 to 4).
#[must_use]
pub fn start_up(level: usize, mode: u8) -> Vec<Step> {
    let (block_1, block_2) = SENSITIVITY[level.min(SENSITIVITY.len() - 1)];
    vec![
        Step::Send(report::ir_enable(false, true)),
        Step::Send(report::ir_enable(true, true)),
        Step::Write(REG_CONTROL, vec![0x08]),
        Step::Write(REG_SENSITIVITY_1, block_1.to_vec()),
        Step::Write(REG_SENSITIVITY_2, block_2.to_vec()),
        Step::Write(REG_MODE, vec![mode]),
        Step::Write(REG_CONTROL, vec![0x08]),
    ]
}

/// The camera turned off.
#[must_use]
pub fn shut_down() -> Vec<Step> {
    vec![
        Step::Send(report::ir_enable(false, false)),
        Step::Send(report::ir_enable(true, false)),
    ]
}

/// The register writes of [`Step::Write`] as output reports.
#[must_use]
pub fn write_report(address: u32, data: &[u8]) -> Vec<u8> {
    report::write(Space::Registers, address, data)
}

/// A spot the camera sees, in camera units: x from 0 to 1023, y from 0 to 767 (y grows downwards,
/// x as the camera sees it, mirrored from the player's view).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Point {
    /// Across, 0 to 1023.
    pub x: u16,
    /// Down, 0 to 767.
    pub y: u16,
}

/// The four spots of the basic mode's 10 bytes: two groups of five, each two points.
#[must_use]
pub fn basic_points(bytes: &[u8]) -> [Option<Point>; 4] {
    let mut points = [None; 4];
    for (group, chunk) in bytes.chunks_exact(5).take(2).enumerate() {
        let high = chunk[2];
        let first = (
            u16::from(chunk[0]) | (u16::from((high >> 4) & 0x03) << 8),
            u16::from(chunk[1]) | (u16::from((high >> 6) & 0x03) << 8),
        );
        let second = (
            u16::from(chunk[3]) | (u16::from(high & 0x03) << 8),
            u16::from(chunk[4]) | (u16::from((high >> 2) & 0x03) << 8),
        );
        points[group * 2] = point(first);
        points[group * 2 + 1] = point(second);
    }
    points
}

/// The four spots of the extended mode's 12 bytes, three each.
#[must_use]
pub fn extended_points(bytes: &[u8]) -> [Option<Point>; 4] {
    let mut points = [None; 4];
    for (index, chunk) in bytes.chunks_exact(3).take(4).enumerate() {
        let high = chunk[2];
        points[index] = point((
            u16::from(chunk[0]) | (u16::from((high >> 4) & 0x03) << 8),
            u16::from(chunk[1]) | (u16::from((high >> 6) & 0x03) << 8),
        ));
    }
    points
}

/// A spot, none when the camera reports the empty value (all bits set) or one off its grid.
const fn point((x, y): (u16, u16)) -> Option<Point> {
    if x >= CAMERA_WIDTH || y >= CAMERA_HEIGHT {
        None
    } else {
        Some(Point { x, y })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_basic_and_extended_points_read_back() {
        // Points (0x123, 0x234) and (0x345, 0x056), then two empty ones.
        let basic = [
            0x23,
            0x34,
            0b1001_0111,
            0x45,
            0x56,
            0xff,
            0xff,
            0xff,
            0xff,
            0xff,
        ];
        let points = basic_points(&basic);
        assert_eq!(points[0], Some(Point { x: 0x123, y: 0x234 }));
        assert_eq!(points[1], Some(Point { x: 0x345, y: 0x156 }));
        assert_eq!(points[2], None);
        assert_eq!(points[3], None);
        let extended = [0x23, 0x34, 0b1001_0011, 0xff, 0xff, 0xff, 0, 0, 0, 0, 0, 0];
        let points = extended_points(&extended);
        assert_eq!(points[0], Some(Point { x: 0x123, y: 0x234 }));
        assert_eq!(points[1], None);
        assert_eq!(points[2], Some(Point { x: 0, y: 0 }));
    }

    #[test]
    fn the_start_up_follows_wiibrew() {
        let steps = start_up(DEFAULT_SENSITIVITY, MODE_BASIC);
        assert_eq!(steps.len(), 7);
        assert_eq!(steps[2], Step::Write(0x00b0_0030, vec![0x08]));
        assert_eq!(steps[5], Step::Write(0x00b0_0033, vec![MODE_BASIC]));
        let Step::Write(_, block) = &steps[3] else {
            return;
        };
        assert_eq!(block[6], 0xaa);
    }
}
