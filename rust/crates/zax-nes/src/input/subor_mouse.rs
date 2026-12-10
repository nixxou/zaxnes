//! Lot KEYBOARDS (owner request, 2026-12-10): Subor's mouse, on the first controller port in place
//! of the pad (`$4016` D0), with the Subor keyboard. Two protocols, by the game database:
//!
//! - 24 bits (NES 2.0 expansion `$28`, NintendulatorNRS `c_s_mouse_subor.cpp`, read not
//!   copied): latched when the strobe falls, the strobe being a write of D0 set with D1 and D2
//!   clear. From the first bit read: the two buttons (left, right), a "something happened" bit,
//!   unused, then up, down, left, right, then the X amount and the Y amount, 8 bits each, the
//!   amounts at most 127 a latch (the rest waits for the next).
//! - 3 x 8 bits (`$27`, MesenCE `SuborMouse.h`, read not copied): each fall of D0 gives the
//!   next byte of a packet of 1 byte (moves of at most 1) or 3 (moves of up to 31).

/// Which protocol the mouse speaks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SuborMouseProtocol {
    /// 24 bits a latch (`$28`).
    Bits24,
    /// Packets of 1 or 3 bytes (`$27`).
    Bytes3x8,
}

/// The mouse.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SuborMouse {
    protocol: SuborMouseProtocol,
    /// The motion not yet sent, in mouse counts (right and down positive).
    dx: i32,
    dy: i32,
    /// Bit 0 left, bit 1 right.
    buttons: u8,
    strobe: bool,
    shift: u32,
    sent: u8,
    packet: [u8; 3],
    packet_size: u8,
    packet_at: u8,
}

impl SuborMouse {
    /// A mouse speaking `protocol`, not moved.
    #[must_use]
    pub const fn new(protocol: SuborMouseProtocol) -> Self {
        Self {
            protocol,
            dx: 0,
            dy: 0,
            buttons: 0,
            strobe: false,
            shift: 0,
            sent: 24,
            packet: [0; 3],
            packet_size: 1,
            packet_at: 0,
        }
    }

    /// The protocol.
    #[must_use]
    pub const fn protocol(&self) -> SuborMouseProtocol {
        self.protocol
    }

    /// Adds a motion, and sets the buttons (bit 0 left, bit 1 right).
    pub fn add_motion(&mut self, dx: i32, dy: i32, buttons: u8) {
        self.dx = self.dx.saturating_add(dx).clamp(-4096, 4096);
        self.dy = self.dy.saturating_add(dy).clamp(-4096, 4096);
        self.buttons = buttons & 0x03;
    }

    /// A `$4016` write.
    pub fn write(&mut self, value: u8) {
        match self.protocol {
            SuborMouseProtocol::Bits24 => {
                if self.strobe && value & 0x01 == 0 {
                    self.latch_24();
                }
                self.strobe = value & 0x07 == 0x01;
            }
            SuborMouseProtocol::Bytes3x8 => {
                let strobe = value & 0x01 != 0;
                if self.strobe && !strobe {
                    self.next_byte();
                }
                self.strobe = strobe;
            }
        }
    }

    fn latch_24(&mut self) {
        let x = self.dx.clamp(-127, 127);
        let y = self.dy.clamp(-127, 127);
        self.dx -= x;
        self.dy -= y;
        let flag = |on: bool, bit: u32| if on { bit } else { 0 };
        let left = u32::from(self.buttons & 0x01);
        let right = u32::from(self.buttons >> 1 & 0x01);
        self.shift = flag(left != 0, 0x80_0000)
            | flag(right != 0, 0x40_0000)
            | flag(x != 0 || y != 0 || self.buttons != 0, 0x20_0000)
            | flag(y < 0, 0x08_0000)
            | flag(y > 0, 0x04_0000)
            | flag(x < 0, 0x02_0000)
            | flag(x > 0, 0x01_0000)
            | (x.unsigned_abs() << 8)
            | y.unsigned_abs();
        self.sent = 0;
    }

    fn next_byte(&mut self) {
        if self.packet_at + 1 < self.packet_size {
            self.packet_at += 1;
            self.shift = u32::from(self.packet[usize::from(self.packet_at)]);
            self.sent = 0;
            return;
        }
        let (left, up) = (self.dx < 0, self.dy < 0);
        let x = self.dx.unsigned_abs().min(31);
        let y = self.dy.unsigned_abs().min(31);
        self.dx = 0;
        self.dy = 0;
        let buttons =
            (u8::from(self.buttons & 0x01 != 0) << 7) | (u8::from(self.buttons & 0x02 != 0) << 6);
        // Amounts of at most 31: they fit a byte.
        #[allow(clippy::cast_possible_truncation)]
        let (x, y) = (x as u8, y as u8);
        if x <= 1 && y <= 1 {
            let horizontal = match (x, left) {
                (0, _) => 0,
                (_, true) => 0x30,
                _ => 0x10,
            };
            let vertical = match (y, up) {
                (0, _) => 0,
                (_, true) => 0x0C,
                _ => 0x04,
            };
            self.packet = [buttons | horizontal | vertical, 0, 0];
            self.packet_size = 1;
        } else {
            self.packet = [
                buttons
                    | if left { 0x20 } else { 0 }
                    | (x & 0x10)
                    | if up { 0x08 } else { 0 }
                    | ((y & 0x10) >> 2)
                    | 0x01,
                ((x & 0x0F) << 2) | 0x02,
                ((y & 0x0F) << 2) | 0x03,
            ];
            self.packet_size = 3;
        }
        self.packet_at = 0;
        self.shift = u32::from(self.packet[0]);
        self.sent = 0;
    }

    /// What it answers on `$4016` D0: the next bit, the most significant first.
    pub fn read(&mut self) -> u8 {
        let width = match self.protocol {
            SuborMouseProtocol::Bits24 => 24,
            SuborMouseProtocol::Bytes3x8 => 8,
        };
        if self.sent >= width {
            return 0;
        }
        let bit = (self.shift >> (width - 1 - self.sent)) & 1;
        self.sent += 1;
        u8::from(bit != 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bits(mouse: &mut SuborMouse, count: u32) -> u32 {
        (0..count).fold(0, |word, _| (word << 1) | u32::from(mouse.read()))
    }

    #[test]
    fn the_24_bit_mouse_sends_its_buttons_directions_and_amounts() {
        let mut mouse = SuborMouse::new(SuborMouseProtocol::Bits24);
        mouse.add_motion(-5, 200, 0x01);
        mouse.write(0x01);
        mouse.write(0x00);
        // Left, moved, down, left, X 5, Y 127.
        assert_eq!(
            0x80_0000 | 0x20_0000 | 0x04_0000 | 0x02_0000 | (5 << 8) | 127,
            bits(&mut mouse, 24)
        );
        // The rest of the motion at the next latch; a keyboard write is no strobe.
        mouse.write(0x05);
        mouse.write(0x04);
        assert_eq!(0, bits(&mut mouse, 24));
        mouse.write(0x01);
        mouse.write(0x00);
        assert_eq!(0x80_0000 | 0x20_0000 | 0x04_0000 | 73, bits(&mut mouse, 24));
    }

    #[test]
    fn the_3x8_mouse_sends_small_moves_in_one_byte_and_large_in_three() {
        let mut mouse = SuborMouse::new(SuborMouseProtocol::Bytes3x8);
        mouse.add_motion(1, 0, 0x02);
        mouse.write(0x01);
        mouse.write(0x00);
        assert_eq!(0x40 | 0x10, bits(&mut mouse, 8));
        mouse.add_motion(-20, 3, 0);
        mouse.write(0x01);
        mouse.write(0x00);
        assert_eq!(0x20 | 0x10 | 0x01, bits(&mut mouse, 8));
        mouse.write(0x01);
        mouse.write(0x00);
        assert_eq!((4 << 2) | 0x02, bits(&mut mouse, 8));
        mouse.write(0x01);
        mouse.write(0x00);
        assert_eq!((3 << 2) | 0x03, bits(&mut mouse, 8));
    }
}
