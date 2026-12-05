//! The Wii Remote's HID reports (lot WIIMOTE, W1): the output reports the program sends and the
//! input reports it reads, as `WiiBrew` documents them. A report here starts with its report id,
//! without the `0xA2`/`0xA1` byte of the Bluetooth HID transaction header (the Windows HID path
//! has none; the passthrough stack adds and strips it).

/// The size of every output report the Windows HID path accepts: the report id and 21 bytes.
pub const OUTPUT_REPORT_SIZE: usize = 22;

/// Output report: rumble only.
pub const OUT_RUMBLE: u8 = 0x10;
/// Output report: the four player lights.
pub const OUT_LEDS: u8 = 0x11;
/// Output report: the data reporting mode.
pub const OUT_REPORT_MODE: u8 = 0x12;
/// Output report: the IR camera's pixel clock.
pub const OUT_IR_ENABLE: u8 = 0x13;
/// Output report: the status request.
pub const OUT_STATUS: u8 = 0x15;
/// Output report: a write to the EEPROM or to a register.
pub const OUT_WRITE: u8 = 0x16;
/// Output report: a read from the EEPROM or from a register.
pub const OUT_READ: u8 = 0x17;
/// Output report: the IR camera's logic.
pub const OUT_IR_ENABLE_2: u8 = 0x1A;

/// Input report: the status.
pub const IN_STATUS: u8 = 0x20;
/// Input report: data read from memory.
pub const IN_READ: u8 = 0x21;
/// Input report: the acknowledgement of an output report.
pub const IN_ACK: u8 = 0x22;

/// Data report: core buttons, accelerometer, 10 IR bytes (basic), 6 extension bytes.
pub const MODE_BUTTONS_ACCEL_IR10_EXT6: u8 = 0x37;
/// Data report: core buttons, accelerometer, 16 extension bytes.
pub const MODE_BUTTONS_ACCEL_EXT16: u8 = 0x35;

/// Where a memory access goes: the EEPROM, or the control registers (camera, extension).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Space {
    /// The EEPROM: calibration, Mii data.
    Eeprom,
    /// The control registers: speaker, extension, IR camera.
    Registers,
}

impl Space {
    const fn flag(self) -> u8 {
        match self {
            Self::Eeprom => 0x00,
            Self::Registers => 0x04,
        }
    }
}

/// The length an output report really has, its id counted: what a remote takes over Bluetooth.
/// Windows' HID path wants every report padded to [`OUTPUT_REPORT_SIZE`]; a remote reached
/// directly refuses a padded one (acknowledgement error 3, seen on hardware 2026-12-05).
#[must_use]
pub const fn output_length(id: u8) -> usize {
    match id {
        // The data mode: its flags and the mode.
        0x12 => 3,
        // A read: the address space, three bytes of address, two of size.
        0x17 => 7,
        // A write, and the speaker's data: the whole report.
        0x16 | 0x18 => OUTPUT_REPORT_SIZE,
        // Rumble, lights, the camera's two switches, the status request, the speaker's two.
        _ => 2,
    }
}

/// An output report, padded to [`OUTPUT_REPORT_SIZE`]. Its rumble bit is set when it is sent
/// ([`with_rumble`]), every output report carrying it.
#[must_use]
fn output(id: u8, payload: &[u8]) -> Vec<u8> {
    let mut report = vec![0u8; OUTPUT_REPORT_SIZE];
    report[0] = id;
    let length = payload.len().min(OUTPUT_REPORT_SIZE - 1);
    report[1..=length].copy_from_slice(&payload[..length]);
    report
}

/// Sets or clears the rumble bit (bit 0 of the first payload byte) of `report`.
pub fn with_rumble(report: &mut [u8], rumble: bool) {
    if let Some(byte) = report.get_mut(1) {
        *byte = (*byte & !1) | u8::from(rumble);
    }
}

/// The player lights: bit 0 is the first light.
#[must_use]
pub fn leds(lights: u8) -> Vec<u8> {
    output(OUT_LEDS, &[(lights & 0x0f) << 4])
}

/// The data reporting mode `mode`, sent continuously.
#[must_use]
pub fn report_mode(mode: u8) -> Vec<u8> {
    output(OUT_REPORT_MODE, &[0x04, mode])
}

/// The status request.
#[must_use]
pub fn status_request() -> Vec<u8> {
    output(OUT_STATUS, &[0x00])
}

/// The rumble alone.
#[must_use]
pub fn rumble() -> Vec<u8> {
    output(OUT_RUMBLE, &[0x00])
}

/// The camera's clock (`second` false) or logic (`second` true), on or off.
#[must_use]
pub fn ir_enable(second: bool, on: bool) -> Vec<u8> {
    let id = if second {
        OUT_IR_ENABLE_2
    } else {
        OUT_IR_ENABLE
    };
    output(id, &[if on { 0x04 } else { 0x00 }])
}

/// A write of up to 16 bytes of `data` at `address` of `space`.
#[must_use]
pub fn write(space: Space, address: u32, data: &[u8]) -> Vec<u8> {
    let length = data.len().min(16);
    let mut payload = [0u8; 21];
    payload[0] = space.flag();
    payload[1..4].copy_from_slice(&address.to_be_bytes()[1..]);
    // At most 16, it fits.
    payload[4] = u8::try_from(length).unwrap_or(16);
    payload[5..5 + length].copy_from_slice(&data[..length]);
    output(OUT_WRITE, &payload)
}

/// A read of `size` bytes at `address` of `space`.
#[must_use]
pub fn read(space: Space, address: u32, size: u16) -> Vec<u8> {
    let mut payload = [0u8; 6];
    payload[0] = space.flag();
    payload[1..4].copy_from_slice(&address.to_be_bytes()[1..]);
    payload[4..6].copy_from_slice(&size.to_be_bytes());
    output(OUT_READ, &payload)
}

// ------------------------------------------------------------------ input

/// The core buttons, as the two button bytes of every input report give them (bits of the
/// little-endian pair, accelerometer bits masked out).
pub mod buttons {
    /// The d-pad's left.
    pub const LEFT: u16 = 0x0001;
    /// The d-pad's right.
    pub const RIGHT: u16 = 0x0002;
    /// The d-pad's down.
    pub const DOWN: u16 = 0x0004;
    /// The d-pad's up.
    pub const UP: u16 = 0x0008;
    /// Plus.
    pub const PLUS: u16 = 0x0010;
    /// Two.
    pub const TWO: u16 = 0x0100;
    /// One.
    pub const ONE: u16 = 0x0200;
    /// B, the trigger underneath.
    pub const B: u16 = 0x0400;
    /// A.
    pub const A: u16 = 0x0800;
    /// Minus.
    pub const MINUS: u16 = 0x1000;
    /// Home.
    pub const HOME: u16 = 0x8000;
    /// Every button bit.
    pub const ALL: u16 = 0x9f1f;
}

/// The core buttons of an input report (`report[1..3]`).
#[must_use]
pub fn core_buttons(report: &[u8]) -> u16 {
    match report {
        [_, low, high, ..] => u16::from_le_bytes([*low, *high]) & buttons::ALL,
        _ => 0,
    }
}

/// The 10-bit accelerometer values of a report that has them: the three bytes after the
/// buttons, their low bits hidden in the button bytes (X has two, Y and Z one, their bit 0 is 0).
#[must_use]
pub fn accelerometer(report: &[u8]) -> Option<[u16; 3]> {
    let [_, low, high, x, y, z, ..] = report else {
        return None;
    };
    let x = (u16::from(*x) << 2) | u16::from((low >> 5) & 0x03);
    let y = (u16::from(*y) << 2) | (u16::from((high >> 5) & 0x01) << 1);
    let z = (u16::from(*z) << 2) | (u16::from((high >> 6) & 0x01) << 1);
    Some([x, y, z])
}

/// What a status report says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Status {
    /// The battery level, 0 to 255 (about 200 for new batteries).
    pub battery: u8,
    /// Whether the battery is nearly empty.
    pub battery_low: bool,
    /// Whether an extension is plugged in.
    pub extension: bool,
    /// Whether the IR camera is on.
    pub ir: bool,
    /// The player lights lit, bit 0 the first.
    pub leds: u8,
}

/// The status report `report` (id 0x20).
#[must_use]
pub fn status(report: &[u8]) -> Option<Status> {
    match report {
        [IN_STATUS, _, _, flags, _, _, battery, ..] => Some(Status {
            battery: *battery,
            battery_low: flags & 0x01 != 0,
            extension: flags & 0x02 != 0,
            ir: flags & 0x08 != 0,
            leds: flags >> 4,
        }),
        _ => None,
    }
}

/// A read reply (id 0x21): the low 16 bits of its address, its error (0 when none) and its data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadReply {
    /// The low 16 bits of the address the data comes from.
    pub address: u16,
    /// The error: 0 none, 7 write-only or absent, 8 absent.
    pub error: u8,
    /// The bytes read (1 to 16).
    pub data: Vec<u8>,
}

/// The read reply `report`.
#[must_use]
pub fn read_reply(report: &[u8]) -> Option<ReadReply> {
    let [IN_READ, _, _, size_error, high, low, data @ ..] = report else {
        return None;
    };
    let size = usize::from(size_error >> 4) + 1;
    Some(ReadReply {
        address: u16::from_be_bytes([*high, *low]),
        error: size_error & 0x0f,
        data: data.iter().copied().take(size).collect(),
    })
}

/// An acknowledgement (id 0x22): the output report it answers and its error (0 when none).
#[must_use]
pub fn ack(report: &[u8]) -> Option<(u8, u8)> {
    match report {
        [IN_ACK, _, _, answered, error, ..] => Some((*answered, *error)),
        _ => None,
    }
}

/// Where the parts of a data report sit: accelerometer, IR bytes, extension bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Layout {
    /// Whether the three accelerometer bytes follow the buttons.
    pub accelerometer: bool,
    /// The offset and length of the IR bytes.
    pub ir: Option<(usize, usize)>,
    /// The offset and length of the extension bytes.
    pub extension: Option<(usize, usize)>,
}

/// The layout of the data report `id` (0x30 to 0x37); `None` for any other report.
#[must_use]
pub const fn layout(id: u8) -> Option<Layout> {
    let (accelerometer, ir, extension) = match id {
        0x30 => (false, None, None),
        0x31 => (true, None, None),
        0x32 => (false, None, Some((3, 8))),
        0x33 => (true, Some((6, 12)), None),
        0x34 => (false, None, Some((3, 19))),
        0x35 => (true, None, Some((6, 16))),
        0x36 => (false, Some((3, 10)), Some((13, 9))),
        0x37 => (true, Some((6, 10)), Some((16, 6))),
        _ => return None,
    };
    Some(Layout {
        accelerometer,
        ir,
        extension,
    })
}

/// The bytes `at` of `report`, when it is long enough.
#[must_use]
pub fn slice(report: &[u8], at: (usize, usize)) -> Option<&[u8]> {
    report.get(at.0..at.0 + at.1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn output_reports_have_the_documented_bytes() {
        assert_eq!(&leds(0b0001)[..2], &[0x11, 0x10]);
        assert_eq!(&leds(0b1010)[..2], &[0x11, 0xa0]);
        assert_eq!(&report_mode(0x37)[..3], &[0x12, 0x04, 0x37]);
        assert_eq!(&ir_enable(true, true)[..2], &[0x1a, 0x04]);
        let written = write(Space::Registers, 0x00b0_0030, &[0x08]);
        assert_eq!(&written[..7], &[0x16, 0x04, 0xb0, 0x00, 0x30, 0x01, 0x08]);
        assert_eq!(written.len(), OUTPUT_REPORT_SIZE);
        let asked = read(Space::Eeprom, 0x0016, 10);
        assert_eq!(&asked[..7], &[0x17, 0x00, 0x00, 0x00, 0x16, 0x00, 0x0a]);
        let mut report = leds(1);
        with_rumble(&mut report, true);
        assert_eq!(report[1], 0x11);
        with_rumble(&mut report, false);
        assert_eq!(report[1], 0x10);
    }

    #[test]
    fn input_reports_read_back() {
        // A and Left held, accelerometer X low bits 3, Y and Z low bits set.
        let report = [0x31, 0x61, 0x68, 0x80, 0x81, 0x9a];
        assert_eq!(core_buttons(&report), buttons::A | buttons::LEFT);
        assert_eq!(accelerometer(&report), Some([0x203, 0x206, 0x26a]));
        let status_report = [0x20, 0x00, 0x00, 0x13, 0x00, 0x00, 0xc8];
        assert_eq!(
            status(&status_report),
            Some(Status {
                battery: 0xc8,
                battery_low: true,
                extension: true,
                ir: false,
                leds: 1
            })
        );
        let reply = [0x21, 0x00, 0x00, 0x50, 0x00, 0xfa, 0, 0, 0xa4, 0x20, 0, 0];
        assert_eq!(
            read_reply(&reply),
            Some(ReadReply {
                address: 0x00fa,
                error: 0,
                data: vec![0, 0, 0xa4, 0x20, 0, 0]
            })
        );
        assert_eq!(ack(&[0x22, 0, 0, 0x16, 0x00]), Some((0x16, 0)));
        assert_eq!(
            layout(0x37).and_then(|layout| layout.extension),
            Some((16, 6))
        );
        assert_eq!(layout(0x3d), None);
    }
}
