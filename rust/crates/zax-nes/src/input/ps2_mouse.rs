//! NES20DB step 8: the BBK computers' PS/2 mouse on the second controller port, after
//! NintendulatorNRS `PS2DevicePort.cpp` and `c_s_mouse_ps2.cpp` (read, not copied): a PS/2 device
//! whose clock and data lines the CPU drives bit by bit through `$4016` and reads on `$4017` D0.
//!
//! * the wire (`PS2DevicePort`): the device clocks a bit every 70 CPU cycles, receives the host's
//!   bytes (start bit, eight bits from the lowest, parity, stop bit, its line-control bit) and
//!   sends its own the same way; the host holding the clock low ends any transfer;
//! * the mouse: Read Data (`$EB`) answers `$FA` then a packet of buttons and signs, X and Y;
//!   Reset (`$FF`) answers `$FA`, `$AA`, `$00`; Set Remote Mode (`$F0`) `$FA`; any other command
//!   is dropped;
//! * BBK's wiring: a `$4016` write's D2 clear turns the read to the data line (inverted), set to
//!   the clock; D0 clear pulls the data line low. The mouse is mounted a quarter turn to the right
//!   (X its forward motion, Y its left one) and its buttons arrive as left D2, right D1.
//!
//! The reference steps the device every CPU cycle; this one is caught up to the CPU's cycle at
//! each `$4016` write and `$4017` read, which comes to the same, since nothing but the host's
//! lines and its own clock moves it (an idle device with nothing to send is left asleep).

use std::collections::VecDeque;

/// `PS2_CLOCKS`: "Too low, and BBKDOS' mouse driver will fail."
const PS2_CLOCKS: u32 = 70;

/// The mouse and its wire.
#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)] // The wire's lines, one bool each.
pub struct Ps2Mouse {
    host_clock: bool,
    host_data: bool,
    device_clock: bool,
    device_data: bool,
    state: u16,
    cycles: u32,
    latch: u8,
    one_bits: u8,
    from_host: VecDeque<u8>,
    to_host: VecDeque<u8>,
    /// Whether a read sees the data line (`direction`) rather than the clock.
    reads_data: bool,
    /// The motion not yet reported (right and down positive) and the buttons (D0 left, D1 right).
    dx: i32,
    dy: i32,
    buttons: u8,
    /// The CPU cycle the device has been run up to.
    cycle: i64,
}

impl Default for Ps2Mouse {
    fn default() -> Self {
        Self {
            host_clock: true,
            host_data: true,
            device_clock: true,
            device_data: true,
            state: 0,
            cycles: 0,
            latch: 0,
            one_bits: 0,
            from_host: VecDeque::new(),
            to_host: VecDeque::new(),
            reads_data: false,
            dx: 0,
            dy: 0,
            buttons: 0,
            cycle: 0,
        }
    }
}

impl Ps2Mouse {
    const fn clock(&self) -> bool {
        self.host_clock && self.device_clock
    }

    const fn data(&self) -> bool {
        self.host_data && self.device_data
    }

    const fn next(&mut self, state: u16) {
        self.cycles = PS2_CLOCKS;
        self.state = state;
    }

    fn check_for_send_request(&mut self) {
        self.device_data = true;
        self.one_bits = 0;
        if !self.data() {
            self.next(100);
        } else if let Some(byte) = self.to_host.pop_front() {
            self.latch = byte;
            self.next(200);
        } else {
            self.state = 0;
        }
    }

    /// Whether a cycle would change nothing: idle, its clock still, nothing to send or answer,
    /// the host not asking to send.
    fn asleep(&self) -> bool {
        self.state == 0
            && self.cycles == 0
            && self.device_clock
            && self.clock()
            && self.data()
            && self.to_host.is_empty()
            && self.from_host.is_empty()
    }

    /// `PS2DevicePort::cpuCycle`.
    #[allow(clippy::match_same_arms)] // The states read as the reference's.
    fn wire_cycle(&mut self) {
        if self.cycles != 0 && self.device_clock == self.clock() {
            self.cycles -= 1;
            if self.cycles == 0 {
                self.device_clock = !self.device_clock;
                if !self.device_clock {
                    self.cycles = PS2_CLOCKS;
                }
            }
            return;
        }
        if !self.device_clock {
            return;
        }
        if !self.clock() {
            // The host holds the clock low: the transfer ends.
            self.state = 0;
            self.cycles = 0;
            return;
        }
        match self.state {
            0 => self.check_for_send_request(),
            100 => self.next(if self.data() { 0 } else { 101 }),
            101..=108 => {
                self.latch = (self.latch >> 1) | if self.data() { 0x80 } else { 0 };
                if self.data() {
                    self.one_bits += 1;
                }
                self.next(self.state + 1);
            }
            // The parity is not checked (the reference only notes it).
            109 => self.next(110),
            110 => {
                if self.data() {
                    self.device_data = false;
                    self.from_host.push_back(self.latch);
                } else {
                    self.device_data = true;
                    self.to_host.push_back(0xFE);
                }
                self.next(111);
            }
            111 => {
                self.device_data = true;
                self.check_for_send_request();
            }
            200..=208 => {
                self.device_data = true;
                if !self.data() {
                    // The host wants to send: its byte comes first.
                    self.to_host.clear();
                    self.next(101);
                } else if self.state == 200 {
                    self.next(201);
                    self.device_data = false;
                } else {
                    self.next(self.state + 1);
                    self.device_data = self.latch & 1 != 0;
                    if self.latch & 1 != 0 {
                        self.one_bits += 1;
                    }
                    self.latch >>= 1;
                }
            }
            209 => {
                self.device_data = self.one_bits & 1 == 0;
                self.next(210);
            }
            210 => {
                self.device_data = true;
                self.next(211);
            }
            211 => self.check_for_send_request(),
            _ => {}
        }
    }

    /// `StdPort_PS2Mouse::CPUCycle`'s command handling.
    fn answer(&mut self) {
        let Some(&command) = self.from_host.front() else {
            return;
        };
        self.from_host.pop_front();
        self.to_host.clear();
        match command {
            0xEB => {
                self.to_host.push_back(0xFA);
                let x = self.dy.clamp(-127, 127);
                let y = (-self.dx).clamp(-127, 127);
                self.dy -= x;
                self.dx += y;
                let buttons = (if self.buttons & 1 != 0 { 4 } else { 0 })
                    | (if self.buttons & 2 != 0 { 2 } else { 0 });
                let signs = (if x < 0 { 0x10 } else { 0 }) | (if y < 0 { 0x20 } else { 0 });
                self.to_host.push_back(buttons | 8 | signs);
                self.to_host.push_back(x.to_le_bytes()[0]);
                self.to_host.push_back(y.to_le_bytes()[0]);
            }
            0xFF => self.to_host.extend([0xFA, 0xAA, 0x00]),
            0xF0 => self.to_host.push_back(0xFA),
            _ => {}
        }
    }

    /// Runs the device up to the CPU's `cycle`.
    fn catch_up(&mut self, cycle: i64) {
        let mut left = cycle - self.cycle;
        self.cycle = cycle;
        // A frame's worth at most: an old cycle count (a state loaded, a reset) must not spin.
        left = left.clamp(0, 40_000);
        while left > 0 {
            if self.asleep() {
                return;
            }
            self.wire_cycle();
            self.answer();
            left -= 1;
        }
    }

    /// `$4017` D0 (`StdPort_PS2Mouse::Read`): the data line inverted, or the clock.
    pub fn read(&mut self, cycle: i64) -> u8 {
        self.catch_up(cycle);
        self.host_clock = true;
        u8::from(if self.reads_data {
            !self.data()
        } else {
            self.clock()
        })
    }

    /// A `$4016` write (`StdPort_PS2Mouse::Write`, BBK's wiring).
    pub fn write(&mut self, value: u8, cycle: i64) {
        self.catch_up(cycle);
        self.reads_data = value & 0x04 == 0;
        self.host_data = value & 0x01 == 0;
    }

    /// The host's mouse: a move (right and down positive) and the buttons (D0 left, D1 right).
    pub fn move_by(&mut self, dx: i32, dy: i32, buttons: u8) {
        self.dx = (self.dx + dx).clamp(-1024, 1024);
        self.dy = (self.dy + dy).clamp(-1024, 1024);
        self.buttons = buttons;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Clocks the device for `cycles` with the host's lines released, collecting the bits it
    /// puts on the data line at each falling edge of its clock (where a host reads).
    fn listen(mouse: &mut Ps2Mouse, cycle: &mut i64, cycles: i64) -> Vec<bool> {
        let mut bits = Vec::new();
        let mut clock = mouse.clock();
        for _ in 0..cycles {
            *cycle += 1;
            mouse.catch_up(*cycle);
            if !mouse.clock() && clock {
                bits.push(mouse.data());
            }
            clock = mouse.clock();
        }
        bits
    }

    #[test]
    fn a_reset_command_is_answered_and_sent_bit_by_bit() {
        let mut mouse = Ps2Mouse::default();
        mouse.from_host.push_back(0xFF);
        let mut cycle = 0;
        let bits = listen(&mut mouse, &mut cycle, 20_000);
        // Three bytes of twelve falling edges: the reference's state machine lets the clock fall
        // once on the released line before its start bit, then start 0, eight bits from the
        // lowest, parity, stop 1.
        assert!(bits.len() >= 36, "{}", bits.len());
        let byte = |frame: &[bool]| {
            assert!(frame[0] && !frame[1] && frame[11]);
            frame[2..10]
                .iter()
                .enumerate()
                .fold(0u8, |acc, (n, bit)| acc | (u8::from(*bit) << n))
        };
        assert_eq!(
            [0xFA, 0xAA, 0x00],
            [byte(&bits[0..12]), byte(&bits[12..24]), byte(&bits[24..36])]
        );
        assert!(mouse.asleep());
    }

    #[test]
    fn an_idle_device_sleeps() {
        let mut mouse = Ps2Mouse::default();
        mouse.catch_up(1_000_000);
        assert!(mouse.asleep());
    }
}
