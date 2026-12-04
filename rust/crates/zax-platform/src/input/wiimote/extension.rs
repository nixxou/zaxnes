//! The Wii Remote's extensions (lot WIIMOTE, W1): their start-up without encryption, their
//! identification and the data of the Nunchuk and of the Classic Controller, as `WiiBrew`
//! documents them.

/// The register the first start-up byte (0x55) goes to.
pub const REG_INIT_1: u32 = 0x00a4_00f0;
/// The register the second start-up byte (0x00) goes to.
pub const REG_INIT_2: u32 = 0x00a4_00fb;
/// The six identification bytes.
pub const REG_ID: u32 = 0x00a4_00fa;
/// The calibration block (16 bytes).
pub const REG_CALIBRATION: u32 = 0x00a4_0020;

/// What is plugged into the remote.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// The Nunchuk: stick, C, Z, accelerometer.
    Nunchuk,
    /// The Classic Controller.
    Classic,
    /// The Classic Controller Pro (the same data).
    ClassicPro,
    /// A Wii `MotionPlus` (not read yet).
    MotionPlus,
    /// An extension the program does not know, with its identification bytes.
    Unknown([u8; 6]),
}

/// The extension the six identification bytes name.
#[must_use]
pub const fn identify(id: [u8; 6]) -> Kind {
    match id {
        [0x00, 0x00, 0xa4, 0x20, 0x00, 0x00] => Kind::Nunchuk,
        [0x00, 0x00, 0xa4, 0x20, 0x01, 0x01] => Kind::Classic,
        [0x01, 0x00, 0xa4, 0x20, 0x01, 0x01] => Kind::ClassicPro,
        [_, _, 0xa4, 0x20, _, 0x05] => Kind::MotionPlus,
        _ => Kind::Unknown(id),
    }
}

/// The Nunchuk's calibration: its accelerometer's zero and one-g values (10 bits) and its stick's
/// ends and centre.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NunchukCalibration {
    /// The accelerometer at zero g, X Y Z.
    pub zero: [u16; 3],
    /// The accelerometer at one g, X Y Z.
    pub one_g: [u16; 3],
    /// The stick's X maximum, minimum and centre.
    pub stick_x: [u8; 3],
    /// The stick's Y maximum, minimum and centre.
    pub stick_y: [u8; 3],
}

impl Default for NunchukCalibration {
    /// Typical values, for a Nunchuk whose block cannot be read.
    fn default() -> Self {
        Self {
            zero: [512, 512, 512],
            one_g: [716, 716, 716],
            stick_x: [0xe0, 0x20, 0x80],
            stick_y: [0xe0, 0x20, 0x80],
        }
    }
}

impl NunchukCalibration {
    /// The calibration of the 16 bytes at [`REG_CALIBRATION`]; the defaults when the block is
    /// blank (all 0x00 or 0xff, as some third-party Nunchuks have it).
    #[must_use]
    pub fn parse(block: &[u8]) -> Self {
        let Ok(block): Result<[u8; 14], _> = block.get(..14).unwrap_or_default().try_into() else {
            return Self::default();
        };
        if block.iter().all(|byte| *byte == 0) || block.iter().all(|byte| *byte == 0xff) {
            return Self::default();
        }
        let ten = |high: u8, low: u8, shift: u8| {
            (u16::from(high) << 2) | u16::from((low >> shift) & 0x03)
        };
        Self {
            zero: [
                ten(block[0], block[3], 4),
                ten(block[1], block[3], 2),
                ten(block[2], block[3], 0),
            ],
            one_g: [
                ten(block[4], block[7], 4),
                ten(block[5], block[7], 2),
                ten(block[6], block[7], 0),
            ],
            stick_x: [block[8], block[9], block[10]],
            stick_y: [block[11], block[12], block[13]],
        }
    }
}

/// What the Nunchuk reports.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Nunchuk {
    /// The stick, raw.
    pub stick: [u8; 2],
    /// The accelerometer, 10 bits, X Y Z.
    pub accelerometer: [u16; 3],
    /// C held.
    pub c: bool,
    /// Z held.
    pub z: bool,
}

/// The Nunchuk's six data bytes.
#[must_use]
pub fn nunchuk(bytes: &[u8]) -> Option<Nunchuk> {
    let [stick_x, stick_y, ax, ay, az, last, ..] = bytes else {
        return None;
    };
    Some(Nunchuk {
        stick: [*stick_x, *stick_y],
        accelerometer: [
            (u16::from(*ax) << 2) | u16::from((last >> 2) & 0x03),
            (u16::from(*ay) << 2) | u16::from((last >> 4) & 0x03),
            (u16::from(*az) << 2) | u16::from((last >> 6) & 0x03),
        ],
        // The buttons are held at 0.
        z: last & 0x01 == 0,
        c: last & 0x02 == 0,
    })
}

/// The Classic Controller's buttons, as bits of the last two data bytes (held at 1 here).
pub mod classic_buttons {
    /// The d-pad's right.
    pub const RIGHT: u16 = 0x8000;
    /// The d-pad's down.
    pub const DOWN: u16 = 0x4000;
    /// L, fully pressed.
    pub const L: u16 = 0x2000;
    /// Minus.
    pub const MINUS: u16 = 0x1000;
    /// Home.
    pub const HOME: u16 = 0x0800;
    /// Plus.
    pub const PLUS: u16 = 0x0400;
    /// R, fully pressed.
    pub const R: u16 = 0x0200;
    /// ZL.
    pub const ZL: u16 = 0x0080;
    /// B.
    pub const B: u16 = 0x0040;
    /// Y.
    pub const Y: u16 = 0x0020;
    /// A.
    pub const A: u16 = 0x0010;
    /// X.
    pub const X: u16 = 0x0008;
    /// ZR.
    pub const ZR: u16 = 0x0004;
    /// The d-pad's left.
    pub const LEFT: u16 = 0x0002;
    /// The d-pad's up.
    pub const UP: u16 = 0x0001;
}

/// What the Classic Controller reports.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Classic {
    /// The left stick, 0 to 63, X Y (Y grows upwards).
    pub left: [u8; 2],
    /// The right stick, 0 to 31, X Y.
    pub right: [u8; 2],
    /// The analogue triggers, 0 to 31, L R.
    pub triggers: [u8; 2],
    /// The buttons held, [`classic_buttons`].
    pub buttons: u16,
}

/// The Classic Controller's six data bytes (data format 1).
#[must_use]
pub fn classic(bytes: &[u8]) -> Option<Classic> {
    let [b0, b1, b2, b3, b4, b5, ..] = bytes else {
        return None;
    };
    let right_x = ((b0 >> 3) & 0x18) | ((b1 >> 5) & 0x06) | (b2 >> 7);
    Some(Classic {
        left: [b0 & 0x3f, b1 & 0x3f],
        right: [right_x, b2 & 0x1f],
        triggers: [((b2 >> 2) & 0x18) | (b3 >> 5), b3 & 0x1f],
        // Held at 0 on the wire.
        buttons: !u16::from_be_bytes([*b4, *b5]) & 0xfeff,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extensions_are_named_by_their_bytes() {
        assert_eq!(identify([0, 0, 0xa4, 0x20, 0, 0]), Kind::Nunchuk);
        assert_eq!(identify([0, 0, 0xa4, 0x20, 1, 1]), Kind::Classic);
        assert_eq!(identify([1, 0, 0xa4, 0x20, 1, 1]), Kind::ClassicPro);
        assert_eq!(identify([0, 0, 0xa4, 0x20, 4, 5]), Kind::MotionPlus);
        assert!(matches!(identify([0xff; 6]), Kind::Unknown(_)));
    }

    #[test]
    fn the_nunchuk_reads_back() {
        // Stick centred, accelerometer low bits 1 2 3, C held, Z released.
        let data = nunchuk(&[0x80, 0x7f, 0x80, 0x81, 0xb2, 0b1110_0101]);
        assert_eq!(
            data,
            Some(Nunchuk {
                stick: [0x80, 0x7f],
                accelerometer: [0x201, 0x206, 0x2cb],
                c: true,
                z: false,
            })
        );
        let calibration = NunchukCalibration::parse(&[
            0x80, 0x80, 0x80, 0x00, 0xb3, 0xb3, 0xb3, 0x00, 0xe5, 0x1a, 0x80, 0xe6, 0x1c, 0x7f, 0,
            0,
        ]);
        assert_eq!(calibration.zero, [0x200, 0x200, 0x200]);
        assert_eq!(calibration.one_g, [0x2cc, 0x2cc, 0x2cc]);
        assert_eq!(calibration.stick_y, [0xe6, 0x1c, 0x7f]);
        assert_eq!(
            NunchukCalibration::parse(&[0xff; 16]),
            NunchukCalibration::default()
        );
    }

    #[test]
    fn the_classic_controller_reads_back() {
        // Nothing held: every button bit at 1.
        let idle = classic(&[0x20, 0x20, 0x10, 0x00, 0xff, 0xff]);
        assert_eq!(idle.map(|state| state.buttons), Some(0));
        // A and up held.
        let pressed = classic(&[0x20, 0x20, 0x10, 0x00, 0xff, 0xee]);
        assert_eq!(
            pressed.map(|state| state.buttons),
            Some(classic_buttons::A | classic_buttons::UP)
        );
        // Right stick X = 0b10011 split over three bytes (bits 4, 1 and 0).
        let stick = classic(&[0b1000_0000, 0b0100_0000, 0b1000_0000, 0, 0xff, 0xff]);
        assert_eq!(stick.map(|state| state.right[0]), Some(0b10011));
    }
}
