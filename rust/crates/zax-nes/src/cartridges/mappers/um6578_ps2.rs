//! The UM6578's PS/2 port and serial port (lot UM6578), for the plug-and-play units that read a
//! PS/2 mouse (NES 2.0 expansion device `$42`, "Go! Go! Conny-chan") or a PS/2 keyboard with a
//! serial mouse (`$41`).
//!
//! NintendulatorNRS 2026-11-06 (`h_UM6578.cpp`, `cpuCycle`, GPL-2, read, not copied):
//!
//! * `$4021` latches a byte for the device, `$4022` is the port's control: a write with D0 and
//!   D7 set, D7 having been clear, sends the latch (the device answers `$FA` first, and a write
//!   with D2 raises the PS/2 IRQ 1663 cycles later); `$4020` reads the byte received, `$4022`
//!   reads the control's D0, D2 and D7;
//! * a received byte arrives 2 x 1663 cycles after the last one, while `$4022` D7 is set, and
//!   raises the PS/2 IRQ (`$4033` D5);
//! * the mouse answers reset (`$FF`: `$AA`, `$00`), enable (`$F4`), disable (`$F5`, `$F0`) and
//!   defaults (`$F6`), and while enabled reports every 60 000 cycles: buttons and signs, X, Y
//!   (Y up);
//! * the keyboard answers reset (`$FF`: `$AA`), `$F2` (`$12 $34`), and swallows the option byte
//!   of `$ED`/`$F0`/`$F3`/`$FB`-`$FD`; every 1960 cycles it sends the keys that changed, a
//!   release preceded by `$F0`;
//! * the serial mouse of the keyboard unit: a rise of `$4026` D1 sends its Plug and Play
//!   identifier, then a report every 60 000 cycles, each byte 5 x 1663 cycles apart, inverted, on
//!   `$4024`, raising the mouse IRQ (`$4033` D6).
use std::collections::VecDeque;

use crate::state::{InvalidState, StateReader, StateWriter};

/// The PS/2 IRQ bit of `$4033`.
pub(crate) const IRQ_PS2: u8 = 0x20;
/// The serial mouse's IRQ bit of `$4033`.
pub(crate) const IRQ_MOUSE: u8 = 0x40;

/// One byte time on the PS/2 line, in CPU cycles.
const BYTE_CYCLES: u32 = 1663;

/// What is plugged into the chip's ports.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Um6578Ps2 {
    /// A PS/2 mouse (expansion device `$42`).
    Mouse,
    /// A PS/2 keyboard and a serial mouse (expansion device `$41`).
    KeyboardAndMouse,
}

/// The Plug and Play identifier the serial mouse sends when `$4026` D1 rises.
const MOUSE_ID: [u8; 30] = [
    0x4D, 0x33, 0x08, 0x01, 0x24, 0x28, 0x34, 0x2B, 0x10, 0x10, 0x10, 0x11, 0x3C, 0x3C, 0x2D, 0x2F,
    0x35, 0x33, 0x25, 0x3C, 0x30, 0x2E, 0x30, 0x10, 0x26, 0x10, 0x23, 0x19, 0x12, 0x09,
];

/// The ports and their devices.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Ps2Port {
    kind: Um6578Ps2,
    send_latch: u8,
    return_latch: u8,
    control: u8,
    command_in_progress: bool,
    send_delay: u32,
    return_delay: u32,
    keyboard_scan: u32,
    mouse_scan: u32,
    serial_delay: u32,
    serial_latch: u8,
    reporting: bool,
    to_device: VecDeque<u8>,
    from_device: VecDeque<u8>,
    from_serial: VecDeque<u8>,
    /// The host's keys, by PC set-1 scan code (bit `n` of byte `n / 8`).
    keys: [u8; 32],
    previous_keys: [u8; 32],
    /// The host's mouse moves since the last report, and its buttons (D0 left, D1 right).
    mouse_dx: i32,
    mouse_dy: i32,
    buttons: u8,
}

impl Ps2Port {
    pub(crate) fn new(kind: Um6578Ps2) -> Self {
        Self {
            kind,
            send_latch: 0,
            return_latch: 0,
            control: 0,
            command_in_progress: false,
            send_delay: 0,
            return_delay: 0,
            keyboard_scan: 0,
            mouse_scan: 0,
            serial_delay: 0,
            serial_latch: 0,
            reporting: false,
            to_device: VecDeque::new(),
            from_device: VecDeque::new(),
            from_serial: VecDeque::new(),
            keys: [0; 32],
            previous_keys: [0; 32],
            mouse_dx: 0,
            mouse_dy: 0,
            buttons: 0,
        }
    }

    pub(crate) const fn kind(&self) -> Um6578Ps2 {
        self.kind
    }

    /// `reset` in `h_UM6578.cpp`: everything but the host's input.
    pub(crate) fn reset(&mut self) {
        let (keys, kind) = (self.keys, self.kind);
        *self = Self::new(kind);
        self.keys = keys;
    }

    /// The host's keys, set-1 scan codes.
    pub(crate) fn set_keys(&mut self, keys: [u8; 32]) {
        self.keys = keys;
    }

    /// The host's mouse: a move, added to what the next report sends, and the buttons.
    pub(crate) fn move_mouse(&mut self, dx: i32, dy: i32, buttons: u8) {
        self.mouse_dx = self.mouse_dx.saturating_add(dx);
        self.mouse_dy = self.mouse_dy.saturating_add(dy);
        self.buttons = buttons;
    }

    /// `$4020`, `$4022`, `$4024`.
    pub(crate) const fn read(&self, address: u16) -> Option<u8> {
        match address {
            0x4020 => Some(self.return_latch),
            0x4022 => Some(self.control & 0x85),
            0x4024 => Some(self.serial_latch),
            _ => None,
        }
    }

    /// `$4026` as the devices drive it.
    pub(crate) const fn read_4026(&self, value: u8) -> u8 {
        match self.kind {
            Um6578Ps2::KeyboardAndMouse => value & 0x7F,
            // Go! Go! Connie-chan's test (D3) and power-off (D0) buttons, released.
            Um6578Ps2::Mouse => value | 0x09,
        }
    }

    /// `$4021`, `$4022`.
    pub(crate) fn write(&mut self, address: u16, value: u8) {
        match address {
            0x4021 => self.send_latch = value,
            0x4022 => {
                if value & 0x01 != 0 && self.control & 0x80 == 0 && value & 0x80 != 0 {
                    self.to_device.push_back(self.send_latch);
                    self.command_in_progress = true;
                    self.from_device.clear();
                    self.from_device.push_back(0xFA);
                    if value & 0x04 != 0 {
                        self.send_delay = BYTE_CYCLES;
                    }
                }
                self.control = value;
            }
            _ => {}
        }
    }

    /// `$4026`'s write, `previous` its last value: the serial mouse's identifier on a rise of D1.
    pub(crate) fn write_4026(&mut self, previous: u8, value: u8) {
        if self.kind == Um6578Ps2::KeyboardAndMouse && previous & 0x02 == 0 && value & 0x02 != 0 {
            self.from_serial.extend(MOUSE_ID);
            self.reporting = true;
        }
    }

    fn keyboard_command(&mut self) {
        let Some(&command) = self.to_device.front() else {
            return;
        };
        match command {
            0xFF => {
                self.to_device.clear();
                self.from_device.push_back(0xAA);
                self.command_in_progress = false;
            }
            0xF2 => {
                self.to_device.pop_front();
                self.from_device.extend([0x12, 0x34]);
                self.command_in_progress = false;
            }
            0xED | 0xF0 | 0xF3 | 0xFB | 0xFC | 0xFD => {
                if self.to_device.len() >= 2 {
                    self.to_device.pop_front();
                    self.to_device.pop_front();
                }
                self.command_in_progress = false;
            }
            _ => {
                self.to_device.pop_front();
                self.command_in_progress = false;
            }
        }
    }

    fn mouse_command(&mut self) {
        let Some(&command) = self.to_device.front() else {
            return;
        };
        self.to_device.pop_front();
        match command {
            0xFF => {
                self.reporting = false;
                self.to_device.clear();
                self.from_device.extend([0xAA, 0x00]);
            }
            0xF0 | 0xF5 => self.reporting = false,
            0xF4 => self.reporting = true,
            _ => {}
        }
        self.command_in_progress = false;
    }

    /// Takes the host's move for a report, clamped to what a byte carries.
    fn take_move(&mut self) -> (i32, i32) {
        let dx = self.mouse_dx.clamp(-128, 127);
        let dy = self.mouse_dy.clamp(-128, 127);
        self.mouse_dx -= dx;
        self.mouse_dy -= dy;
        (dx, dy)
    }

    /// One CPU cycle; returns the IRQ bits raised.
    pub(crate) fn cycle(&mut self) -> u8 {
        let mut irq = 0;
        match self.kind {
            Um6578Ps2::KeyboardAndMouse => self.keyboard_command(),
            Um6578Ps2::Mouse => self.mouse_command(),
        }
        if self.send_delay != 0 {
            self.send_delay -= 1;
            if self.send_delay == 0 {
                irq |= IRQ_PS2;
            }
        }
        if !self.from_device.is_empty() && self.return_delay == 0 {
            self.return_delay = BYTE_CYCLES * 2;
        }
        if self.send_delay == 0 && self.return_delay != 0 {
            self.return_delay -= 1;
            if self.return_delay == 0 && self.control & 0x80 != 0 {
                if let Some(byte) = self.from_device.pop_front() {
                    self.return_latch = byte;
                    irq |= IRQ_PS2;
                }
            }
        }
        match self.kind {
            Um6578Ps2::KeyboardAndMouse => {
                self.keyboard_scan += 1;
                if self.keyboard_scan == 1960 {
                    self.keyboard_scan = 0;
                    for code in 0..=255u8 {
                        let (byte, bit) = (usize::from(code >> 3), code & 7);
                        let now = (self.keys[byte] >> bit) & 1;
                        if now != (self.previous_keys[byte] >> bit) & 1 {
                            if now == 0 {
                                self.from_device.push_back(0xF0);
                            }
                            self.from_device
                                .push_back((code & 0x7F) | if now == 0 { 0x80 } else { 0 });
                        }
                    }
                    self.previous_keys = self.keys;
                }
                if !self.from_serial.is_empty() && self.serial_delay == 0 {
                    self.serial_delay = BYTE_CYCLES * 5;
                }
                if self.serial_delay != 0 {
                    self.serial_delay -= 1;
                    if self.serial_delay == 0 {
                        if let Some(byte) = self.from_serial.pop_front() {
                            self.serial_latch = !byte;
                            irq |= IRQ_MOUSE;
                        }
                    }
                }
                if self.reporting {
                    self.mouse_scan += 1;
                    if self.mouse_scan == 60_000 {
                        self.mouse_scan = 0;
                        let (dx, dy) = self.take_move();
                        let (x, y) = (dx.to_le_bytes()[0], dy.to_le_bytes()[0]);
                        let right = u8::from(self.buttons & 0x02 != 0);
                        let left = u8::from(self.buttons & 0x01 != 0);
                        self.from_serial.extend([
                            0x40 + right * 0x10
                                + left * 0x20
                                + ((y >> 4) & 0x0C)
                                + ((x >> 6) & 0x03),
                            x & 0x3F,
                            y & 0x3F,
                            0,
                        ]);
                    }
                }
            }
            Um6578Ps2::Mouse => {
                if !self.command_in_progress && self.reporting {
                    self.mouse_scan += 1;
                    if self.mouse_scan == 60_000 {
                        self.mouse_scan = 0;
                        let (dx, dy) = self.take_move();
                        // PS/2 counts Y up.
                        let dy = -dy;
                        let (x, y) = (dx.to_le_bytes()[0], dy.to_le_bytes()[0]);
                        self.from_device.extend([
                            0x08 | (self.buttons & 0x03)
                                | if dx < 0 { 0x10 } else { 0 }
                                | if dy < 0 { 0x20 } else { 0 },
                            x,
                            y,
                        ]);
                    }
                }
            }
        }
        irq
    }

    pub(crate) fn save(&self, writer: &mut StateWriter) {
        writer.write_u8(self.send_latch);
        writer.write_u8(self.return_latch);
        writer.write_u8(self.control);
        writer.write_bool(self.command_in_progress);
        writer.write_u32(self.send_delay);
        writer.write_u32(self.return_delay);
        writer.write_u32(self.keyboard_scan);
        writer.write_u32(self.mouse_scan);
        writer.write_u32(self.serial_delay);
        writer.write_u8(self.serial_latch);
        writer.write_bool(self.reporting);
        for queue in [&self.to_device, &self.from_device, &self.from_serial] {
            let bytes: Vec<u8> = queue.iter().copied().collect();
            writer.write_blob(&bytes);
        }
        writer.write_raw(&self.previous_keys);
    }

    pub(crate) fn load(&mut self, reader: &mut StateReader) -> Result<(), InvalidState> {
        self.send_latch = reader.read_u8()?;
        self.return_latch = reader.read_u8()?;
        self.control = reader.read_u8()?;
        self.command_in_progress = reader.read_bool()?;
        self.send_delay = reader.read_u32()?;
        self.return_delay = reader.read_u32()?;
        self.keyboard_scan = reader.read_u32()?;
        self.mouse_scan = reader.read_u32()?;
        self.serial_delay = reader.read_u32()?;
        self.serial_latch = reader.read_u8()?;
        self.reporting = reader.read_bool()?;
        for queue in [
            &mut self.to_device,
            &mut self.from_device,
            &mut self.from_serial,
        ] {
            let count = reader.read_usize()?;
            let bytes = reader.read_raw(count)?;
            *queue = bytes.iter().copied().collect();
        }
        reader.read_into(&mut self.previous_keys)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(port: &mut Ps2Port, cycles: u32) -> u8 {
        (0..cycles).fold(0, |irq, _| irq | port.cycle())
    }

    #[test]
    fn the_mouse_acknowledges_a_reset_then_reports() {
        let mut port = Ps2Port::new(Um6578Ps2::Mouse);
        port.write(0x4021, 0xFF);
        port.write(0x4022, 0x81);
        // $FA, then $AA $00, each two byte times apart.
        assert_ne!(0, run(&mut port, BYTE_CYCLES * 2) & IRQ_PS2);
        assert_eq!(Some(0xFA), port.read(0x4020));
        run(&mut port, BYTE_CYCLES * 2);
        assert_eq!(Some(0xAA), port.read(0x4020));
        run(&mut port, BYTE_CYCLES * 2);
        assert_eq!(Some(0x00), port.read(0x4020));
        // Enable reporting; a move to the left with the left button.
        port.write(0x4022, 0x00);
        port.write(0x4021, 0xF4);
        port.write(0x4022, 0x81);
        run(&mut port, BYTE_CYCLES * 2);
        assert_eq!(Some(0xFA), port.read(0x4020));
        port.move_mouse(-3, 2, 0x01);
        // The report is made 60 000 cycles after reporting starts, its first byte two byte
        // times later: 60 000 from here.
        run(&mut port, 60_000);
        assert_eq!(Some(0x08 | 0x01 | 0x10 | 0x20), port.read(0x4020));
    }

    #[test]
    fn a_key_released_is_preceded_by_f0() {
        let mut port = Ps2Port::new(Um6578Ps2::KeyboardAndMouse);
        port.write(0x4022, 0x80);
        let mut keys = [0; 32];
        keys[0x1E / 8] |= 1 << (0x1E % 8);
        port.set_keys(keys);
        run(&mut port, 1960 + BYTE_CYCLES * 2);
        assert_eq!(Some(0x1E), port.read(0x4020));
        port.set_keys([0; 32]);
        run(&mut port, 1960 + BYTE_CYCLES * 2);
        assert_eq!(Some(0xF0), port.read(0x4020));
        run(&mut port, BYTE_CYCLES * 2);
        assert_eq!(Some(0x9E), port.read(0x4020));
    }
}
