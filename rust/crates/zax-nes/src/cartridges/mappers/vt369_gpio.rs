//! The VT369's eight GPIO ports and what the boards wire to them (lot NES20DB step 7d).
//!
//! NintendulatorNRS (`Hardware/h_OneBus_GPIO.cpp`, `h_OneBus.cpp` `readAPU`/`writeAPU`,
//! `iNES/OneBus/mapper426.cpp`, `mapper427.cpp`; read, not copied) is the reference. A port has a
//! direction, an attribute, an output latch, a protect mask and the pins' data; `$4140-$4153`
//! are ports 0-4 (four registers each: direction, attribute, latch, data), `$41E0-$41EB` ports
//! 5-7, `$4154-$415B` the protect masks. Reading the data register (or writing any register)
//! drives the attached devices' pins from the outputs, then reads their answers back.
//!
//! The devices: mapper 426's serial ROM (the NES 2.0 misc ROM's last 256 or 512 bytes, command
//! `$30` or `$10` then an address), mapper 427's "inverter" (an I²C-like part answering the
//! negated nibble-swapped byte it was sent) and its 24C04 EEPROM in the battery RAM. Mapper
//! 426 submapper 3's LCD controller is not attached here: the one dump has no serial ROM and the
//! reference attaches nothing then either.
use super::eeprom24c0x::{Eeprom24C0X, EepromKind};
use crate::state::{InvalidState, StateReader, StateWriter};

/// A pin number that is never driven (NintendulatorNRS's 255).
const NO_PIN: u8 = 0xFF;

/// The bit of `data` at `pin`, false for [`NO_PIN`].
fn pin(data: u8, pin: u8) -> bool {
    pin < 8 && (data >> pin) & 1 != 0
}

/// `mapper426.cpp`'s `SerialROM`.
#[derive(Debug, Clone, PartialEq, Eq)]
struct SerialRom {
    first: Vec<u8>,
    second: Option<Vec<u8>>,
    state: u8,
    clock: bool,
    output: bool,
    latch: u8,
    command: u8,
    position: u16,
}

impl SerialRom {
    fn new(first: Vec<u8>, second: Option<Vec<u8>>) -> Self {
        Self {
            first,
            second,
            state: 0,
            clock: true,
            output: true,
            latch: 0,
            command: 0,
            position: 0,
        }
    }

    fn reset(&mut self) {
        self.state = 0;
        self.clock = true;
        self.output = true;
    }

    fn set_pins(&mut self, select: bool, clock: bool, data: bool) {
        if select {
            self.state = 0;
            self.output = true;
        } else if !self.clock && clock {
            if self.state < 16 {
                self.latch = (self.latch << 1) | u8::from(data);
                if self.state == 7 {
                    self.command = self.latch;
                }
                self.state += 1;
                let known = self.command == 0x30 || (self.command == 0x10 && self.second.is_some());
                if self.state == 8 && !known {
                    self.state = 0;
                } else if self.state == 8 && self.command == 0x30 {
                    self.state = 16;
                    self.position = 0;
                } else if self.state == 16 {
                    self.position = u16::from(self.latch) << 3;
                }
                self.output = true;
            }
        } else if self.clock && !clock && self.state >= 16 {
            let rom = if self.command == 0x30 {
                &self.first
            } else {
                self.second.as_ref().unwrap_or(&self.first)
            };
            let byte = rom
                .get(usize::from(self.position >> 3))
                .copied()
                .unwrap_or(0xFF);
            self.output = (byte >> (7 - (self.position & 7))) & 1 != 0;
            self.position += 1;
            if self.position >= 256 * 8 {
                self.state = 0;
            }
        }
        self.clock = clock;
    }
}

/// `mapper427.cpp`'s `Inverter`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Inverter {
    state: u8,
    clock: bool,
    data: bool,
    output: bool,
    command: u8,
    result: u8,
}

impl Inverter {
    fn new() -> Self {
        Self {
            clock: true,
            data: true,
            output: true,
            ..Self::default()
        }
    }

    fn set_pins(&mut self, clock: bool, data: bool) {
        if self.clock && clock && self.data && !data {
            // A START: the command and data follow.
            self.state = 1;
            self.output = true;
        } else if self.clock && clock && !self.data && data {
            // A STOP: the result goes out.
            self.state = 19;
            self.output = true;
        } else if !self.clock && clock {
            match self.state {
                1..=8 => {
                    self.command = (self.command << 1) | u8::from(data);
                    self.state += 1;
                    if self.state == 9 && self.command != 0x80 {
                        self.state = 0;
                    }
                }
                9 => self.state += 1,
                10..=17 => {
                    self.result = (self.result << 1) | u8::from(data);
                    self.state += 1;
                    if self.state == 18 {
                        let negated = self.result.wrapping_neg();
                        self.result = ((negated >> 4) & 0x0F) | ((negated << 4) & 0xF0);
                    }
                }
                18 => self.state = 0,
                _ => {}
            }
        } else if self.clock && !clock && (19..=26).contains(&self.state) {
            self.output = self.result & 0x80 != 0;
            self.result <<= 1;
            self.state = if self.state == 26 { 0 } else { self.state + 1 };
        }
        self.clock = clock;
        self.data = data;
    }
}

/// `mapper496.cpp`'s `InverterAdder`, a parallel device on port 2 (NES20DB lot 8): bytes come
/// in as two nibbles on pins 4-7 clocked by pin 2 (rise then fall), and go out MSB first on pin 3
/// with pin 1 toggling once per bit. `$55 $AA` resets it, `$00` sends controller 1 and the
/// mouse, `$02 x` sends `!x + $B0`, `$0A a v` stores `v` at `a` of its 256 bytes, `$0B a`
/// sends the byte at `a`, `$0D x` is swallowed. The 256 bytes are no battery memory: the
/// reference keeps them for the session only.
#[derive(Debug, Clone, PartialEq, Eq)]
struct InverterAdder {
    command: u8,
    state: u8,
    count: u8,
    latch: u8,
    next: u8,
    total: u8,
    buffer: [u8; 8],
    sending: bool,
    clock_to: bool,
    clock_from: bool,
    data_from: u8,
    memory: Box<[u8; 256]>,
    /// Controller 1 as the input word has it (A in D0); the reference reads `$4016`.
    pad: u8,
}

/// The reference's mouse at rest: no host mouse reaches the board (its `stateX`/`stateY` start
/// at 64 and only the mouse moves them).
const MOUSE_AT_REST: [u8; 3] = [0, !64, 64];

impl InverterAdder {
    fn new() -> Self {
        let mut chip = Self {
            command: 0,
            state: 0,
            count: 0,
            latch: 0,
            next: 0,
            total: 0,
            buffer: [0; 8],
            sending: false,
            clock_to: true,
            clock_from: true,
            data_from: 0xFF,
            memory: Box::new([0; 256]),
            pad: 0,
        };
        chip.reset();
        chip
    }

    fn reset(&mut self) {
        self.command = 0xFF;
        self.state = 0;
        self.latch = 0xFF;
        self.next = 0;
        self.total = 0;
        self.count = 0;
        self.sending = false;
    }

    /// A byte is in: the reference's command chain, in its order.
    fn receive(&mut self) {
        let (command, state, latch) = (self.command, self.state, self.latch);
        let answer = |chip: &mut Self, bytes: &[u8]| {
            chip.buffer[..bytes.len()].copy_from_slice(bytes);
            chip.next = 0;
            #[allow(clippy::cast_possible_truncation)] // At most four bytes.
            let total = bytes.len() as u8;
            chip.total = total;
            chip.count = 50;
        };
        if command == 0xFF && latch == 0x55 {
            self.command = latch;
        } else if command == 0x55 && latch == 0xAA {
            self.reset();
        } else if command == 0xFF && latch == 0x00 {
            let [button, y, x] = MOUSE_AT_REST;
            answer(self, &[self.pad.reverse_bits(), button, y, x]);
        } else if command == 0xFF && matches!(latch, 0x02 | 0x0A | 0x0B | 0x0D) {
            self.command = latch;
            self.state = 0;
        } else if command == 0x02 && state == 0 {
            answer(self, &[(!latch).wrapping_add(0xB0)]);
        } else if command == 0x0A && state == 0 {
            self.buffer[0] = latch;
            self.state = 1;
        } else if command == 0x0A && state == 1 {
            self.memory[usize::from(self.buffer[0])] = latch;
            self.command = 0xFF;
            self.state = 0;
        } else if command == 0x0B && state == 0 {
            answer(self, &[self.memory[usize::from(latch)]]);
        } else if command == 0x0D && state == 0 {
            self.command = 0xFF;
            self.state = 0;
        }
    }

    fn set_pins(&mut self, clock: bool, data: u8) {
        if self.sending {
            if self.clock_to != clock {
                self.latch <<= 1;
                self.data_from = (self.latch >> 7) & 1;
                self.state += 1;
                if self.state > 8 {
                    self.sending = false;
                    self.command = 0xFF;
                    self.state = 0;
                    if self.next < self.total {
                        self.count = 10;
                    }
                }
                self.clock_from = !self.clock_from;
            }
        } else if !self.clock_to && clock {
            self.latch = (self.latch & 0x0F) | ((data << 4) & 0xF0);
            self.clock_from = true;
        } else if self.clock_to && !clock {
            self.latch = (self.latch & 0xF0) | (data & 0x0F);
            self.receive();
            self.clock_from = false;
        }
        self.clock_to = clock;
    }

    fn cpu_cycle(&mut self) {
        if self.count != 0 {
            self.count -= 1;
            if self.count == 0 && !self.sending {
                self.latch = self.buffer[usize::from(self.next & 7)];
                self.next += 1;
                self.data_from = (self.latch >> 7) & 1;
                self.sending = true;
                self.state = 1;
                self.clock_from = true;
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Device {
    SerialRom(SerialRom),
    Inverter(Inverter),
    Eeprom(Eeprom24C0X),
}

/// A device and the port pins it hangs on: select, clock, data to it, data from it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Attached {
    device: Device,
    pins: [u8; 4],
}

impl Attached {
    fn output(&self) -> bool {
        match &self.device {
            Device::SerialRom(rom) => rom.output,
            Device::Inverter(inverter) => inverter.output,
            Device::Eeprom(eeprom) => eeprom.output() != 0,
        }
    }

    fn set_pins(&mut self, data: u8, eeprom_bytes: &mut [u8]) {
        let [select, clock, to, _] = self.pins;
        let (select, clock, to) = (pin(data, select), pin(data, clock), pin(data, to));
        match &mut self.device {
            Device::SerialRom(rom) => rom.set_pins(select, clock, to),
            Device::Inverter(inverter) => inverter.set_pins(clock, to),
            Device::Eeprom(eeprom) => eeprom.write(eeprom_bytes, u8::from(clock), u8::from(to)),
        }
    }
}

/// One port (`GPIO`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Port {
    direction: u8,
    attribute: u8,
    latch: u8,
    data: u8,
    protect: u8,
    devices: Vec<Attached>,
    /// Mapper 496's coprocessor (port 2 only): clock in on pin 2, data in on pins 4-7, clock
    /// out on pin 1, data out on pin 3.
    adder: Option<Box<InverterAdder>>,
}

impl Port {
    fn update_data(&mut self) {
        let mut input = 0xFF_u8;
        for device in &self.devices {
            let from = device.pins[3];
            if from < 8 {
                input = (input & !(1 << from)) | (u8::from(device.output()) << from);
            }
        }
        if let Some(adder) = self.adder.as_deref() {
            input =
                (input & !0x0A) | (u8::from(adder.clock_from) << 1) | ((adder.data_from & 1) << 3);
        }
        self.data = (input & !self.direction) | (self.latch & self.direction);
    }

    fn update(&mut self, eeprom_bytes: &mut [u8]) {
        self.update_data();
        let data = self.data;
        for device in &mut self.devices {
            device.set_pins(data, eeprom_bytes);
        }
        if let Some(adder) = self.adder.as_deref_mut() {
            adder.set_pins(data & 0x04 != 0, data >> 4);
        }
        self.update_data();
    }

    fn read(&mut self, register: u8, eeprom_bytes: &mut [u8]) -> u8 {
        match register {
            0 => self.direction,
            1 => self.attribute,
            2 => self.latch,
            4 => self.protect,
            _ => {
                self.update(eeprom_bytes);
                self.data
            }
        }
    }

    fn write(&mut self, register: u8, value: u8, eeprom_bytes: &mut [u8]) {
        let keep = |old: u8, new: u8| (old & self.protect) | (new & !self.protect);
        match register {
            0 => self.direction = keep(self.direction, value),
            1 => self.attribute = keep(self.attribute, value),
            2 => self.latch = keep(self.latch, value),
            3 => {
                let driven = (self.latch & !self.direction) | (value & self.direction);
                self.latch = keep(self.latch, driven);
            }
            // The protect register's write is commented out in the reference.
            _ => {}
        }
        self.update(eeprom_bytes);
    }
}

/// The eight ports of a VT369 board.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Vt369Gpio {
    ports: [Port; 8],
}

impl Vt369Gpio {
    /// The ports with the board's devices: `misc` the NES 2.0 misc ROM, `eeprom` whether the
    /// battery RAM is the 24C04's 512 bytes (`mapper427.cpp`: `INES2_PRGRAM == $30`).
    pub(crate) fn new(mapper: u16, submapper: u8, misc: &[u8], eeprom: bool) -> Self {
        let mut ports: [Port; 8] = Default::default();
        let mut attach = |port: usize, device: Device, pins: [u8; 4]| {
            ports[port].devices.push(Attached { device, pins });
        };
        match mapper {
            426 => {
                let tail = |from_end: usize| {
                    misc.get(misc.len().saturating_sub(from_end)..)
                        .map(|bytes| bytes[..0x100.min(bytes.len())].to_vec())
                };
                let rom = if misc.len() & 0x100 != 0 {
                    tail(0x100).map(|first| SerialRom::new(first, None))
                } else if misc.len() & 0x200 != 0 {
                    tail(0x200).map(|first| SerialRom::new(first, tail(0x100)))
                } else {
                    None
                };
                if let Some(rom) = rom {
                    match submapper {
                        0 | 3 => attach(4, Device::SerialRom(rom), [4, 3, 5, 5]),
                        1 => attach(2, Device::SerialRom(rom), [8, 7, 6, 6]),
                        _ => {}
                    }
                }
            }
            427 => match submapper {
                // MOGIS M320, The Oregon Trail.
                0 => {
                    attach(2, Device::Inverter(Inverter::new()), [NO_PIN, 5, 4, 4]);
                    if eeprom {
                        let chip = Eeprom24C0X::new_driving_on_fall(EepromKind::X24C04);
                        attach(4, Device::Eeprom(chip), [NO_PIN, 2, 3, 3]);
                    }
                }
                // The Lexibook Cyber Arcade Pocket.
                1 => attach(4, Device::Inverter(Inverter::new()), [NO_PIN, 0, 1, 1]),
                _ => {}
            },
            496 => ports[2].adder = Some(Box::new(InverterAdder::new())),
            _ => {}
        }
        for port in &mut ports {
            port.update_data();
        }
        Self { ports }
    }

    /// A reset: the registers cleared, the devices back to idle (the EEPROM's bytes kept).
    pub(crate) fn reset(&mut self) {
        for port in &mut self.ports {
            port.direction = 0;
            port.attribute = 0;
            port.latch = 0;
            port.protect = 0;
            for attached in &mut port.devices {
                match &mut attached.device {
                    Device::SerialRom(rom) => rom.reset(),
                    Device::Inverter(inverter) => *inverter = Inverter::new(),
                    Device::Eeprom(eeprom) => eeprom.reset(),
                }
            }
            if let Some(adder) = port.adder.as_deref_mut() {
                adder.reset();
            }
            port.update_data();
        }
    }

    /// One CPU cycle: mapper 496's coprocessor counts down to its answer.
    pub(crate) fn cpu_cycle(&mut self) {
        if let Some(adder) = self.ports[2].adder.as_deref_mut() {
            adder.cpu_cycle();
        }
    }

    /// Controller 1 for mapper 496's coprocessor (A in D0, as in the input word).
    #[cfg(feature = "board-496")]
    pub(crate) fn set_pad(&mut self, pad: u8) {
        if let Some(adder) = self.ports[2].adder.as_deref_mut() {
            adder.pad = pad;
        }
    }

    /// The port and register of a `$41xx` address, `None` outside the GPIO block.
    const fn locate(address: u16) -> Option<(usize, u8)> {
        let low = address & 0x0FFF;
        #[allow(clippy::cast_possible_truncation)] // Small values.
        match low {
            0x140..=0x153 => Some((((low >> 2) & 7) as usize, (low & 3) as u8)),
            0x154..=0x15B => Some(((low - 0x154) as usize, 4)),
            0x1E0..=0x1EB => Some((((low >> 2) & 7) as usize + 5, (low & 3) as u8)),
            _ => None,
        }
    }

    /// A CPU read of a GPIO register; `None` outside the block.
    pub(crate) fn read(&mut self, address: u16, eeprom_bytes: &mut [u8]) -> Option<u8> {
        let (port, register) = Self::locate(address)?;
        Some(self.ports[port].read(register, eeprom_bytes))
    }

    /// A CPU write of a GPIO register; nothing outside the block.
    pub(crate) fn write(&mut self, address: u16, value: u8, eeprom_bytes: &mut [u8]) {
        if let Some((port, register)) = Self::locate(address) {
            self.ports[port].write(register, value, eeprom_bytes);
        }
    }

    pub(crate) fn save(&self, writer: &mut StateWriter) {
        for port in &self.ports {
            writer.write_raw(&[
                port.direction,
                port.attribute,
                port.latch,
                port.data,
                port.protect,
            ]);
            for attached in &port.devices {
                match &attached.device {
                    Device::SerialRom(rom) => {
                        writer.write_raw(&[rom.state, rom.latch, rom.command]);
                        writer.write_bool(rom.clock);
                        writer.write_bool(rom.output);
                        writer.write_u16(rom.position);
                    }
                    Device::Inverter(inverter) => {
                        writer.write_raw(&[inverter.state, inverter.command, inverter.result]);
                        writer.write_bool(inverter.clock);
                        writer.write_bool(inverter.data);
                        writer.write_bool(inverter.output);
                    }
                    Device::Eeprom(eeprom) => eeprom.save_state(writer),
                }
            }
            if let Some(adder) = port.adder.as_deref() {
                writer.write_raw(&[
                    adder.command,
                    adder.state,
                    adder.count,
                    adder.latch,
                    adder.next,
                    adder.total,
                    adder.data_from,
                    adder.pad,
                ]);
                writer.write_raw(&adder.buffer);
                writer.write_bool(adder.sending);
                writer.write_bool(adder.clock_to);
                writer.write_bool(adder.clock_from);
                writer.write_raw(&adder.memory[..]);
            }
        }
    }

    pub(crate) fn load(&mut self, reader: &mut StateReader) -> Result<(), InvalidState> {
        for port in &mut self.ports {
            let mut raw = [0; 5];
            reader.read_into(&mut raw)?;
            [
                port.direction,
                port.attribute,
                port.latch,
                port.data,
                port.protect,
            ] = raw;
            for attached in &mut port.devices {
                match &mut attached.device {
                    Device::SerialRom(rom) => {
                        let mut raw = [0; 3];
                        reader.read_into(&mut raw)?;
                        [rom.state, rom.latch, rom.command] = raw;
                        rom.clock = reader.read_bool()?;
                        rom.output = reader.read_bool()?;
                        rom.position = reader.read_u16()?;
                    }
                    Device::Inverter(inverter) => {
                        let mut raw = [0; 3];
                        reader.read_into(&mut raw)?;
                        [inverter.state, inverter.command, inverter.result] = raw;
                        inverter.clock = reader.read_bool()?;
                        inverter.data = reader.read_bool()?;
                        inverter.output = reader.read_bool()?;
                    }
                    Device::Eeprom(eeprom) => eeprom.load_state(reader)?,
                }
            }
            if let Some(adder) = port.adder.as_deref_mut() {
                let mut raw = [0; 8];
                reader.read_into(&mut raw)?;
                [
                    adder.command,
                    adder.state,
                    adder.count,
                    adder.latch,
                    adder.next,
                    adder.total,
                    adder.data_from,
                    adder.pad,
                ] = raw;
                reader.read_into(&mut adder.buffer)?;
                adder.sending = reader.read_bool()?;
                adder.clock_to = reader.read_bool()?;
                adder.clock_from = reader.read_bool()?;
                reader.read_into(&mut adder.memory[..])?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::Vt369Gpio;

    /// Clocks one byte out of port 4's pins 1 (data) and 0 (clock), MSB first.
    fn send(gpio: &mut Vt369Gpio, byte: u8, bytes: &mut [u8]) {
        for bit in (0..8).rev() {
            let data = ((byte >> bit) & 1) << 1;
            gpio.write(0x4152, data, bytes);
            gpio.write(0x4152, data | 0x01, bytes);
        }
    }

    /// `mapper427.cpp`'s inverter: START, command `$80`, a byte and its stop bit, STOP; it then
    /// shifts out the byte negated with its nibbles swapped.
    #[test]
    fn the_inverter_answers_the_negated_nibble_swapped_byte() {
        let mut gpio = Vt369Gpio::new(427, 1, &[], false);
        let mut bytes = [];
        gpio.write(0x4150, 0x03, &mut bytes); // Pins 0 and 1 driven.
        gpio.write(0x4152, 0x03, &mut bytes); // Clock and data high.
        gpio.write(0x4152, 0x01, &mut bytes); // START: data falls with the clock high.
        gpio.write(0x4152, 0x00, &mut bytes);
        send(&mut gpio, 0x80, &mut bytes);
        gpio.write(0x4152, 0x00, &mut bytes);
        gpio.write(0x4152, 0x01, &mut bytes); // The terminating bit.
        gpio.write(0x4152, 0x00, &mut bytes);
        send(&mut gpio, 0x12, &mut bytes);
        gpio.write(0x4152, 0x00, &mut bytes);
        gpio.write(0x4152, 0x01, &mut bytes); // Its terminating bit.
        gpio.write(0x4152, 0x03, &mut bytes); // STOP: data rises with the clock high.
        gpio.write(0x4150, 0x01, &mut bytes); // Data pin now an input.
        let mut answer = 0u8;
        for _ in 0..8 {
            gpio.write(0x4152, 0x00, &mut bytes);
            answer = (answer << 1) | ((gpio.read(0x4153, &mut bytes).unwrap() >> 1) & 1);
            gpio.write(0x4152, 0x01, &mut bytes);
        }
        let negated = 0x12u8.wrapping_neg();
        assert_eq!(negated.rotate_left(4), answer);
    }

    /// Hands mapper 496's coprocessor one byte: high nibble on the clock's rise, low on its fall.
    fn give(gpio: &mut Vt369Gpio, byte: u8, bytes: &mut [u8]) {
        gpio.write(0x414A, (byte & 0xF0) | 0x04, bytes);
        gpio.write(0x414A, byte << 4, bytes);
    }

    /// Reads one byte back after the coprocessor's countdown: a bit on pin 3, then an edge of the
    /// host's clock (pin 2) for the next; the eighth edge ends the byte.
    fn take(gpio: &mut Vt369Gpio, bytes: &mut [u8]) -> u8 {
        for _ in 0..60 {
            gpio.cpu_cycle();
        }
        let mut value = 0u8;
        let mut clock = false;
        for _ in 0..8 {
            value = (value << 1) | ((gpio.read(0x414B, bytes).unwrap() >> 3) & 1);
            clock = !clock;
            gpio.write(0x414A, if clock { 0x04 } else { 0 }, bytes);
        }
        // The eighth edge ended the byte, the host's clock low again for the next one.
        assert!(!clock);
        value
    }

    /// `mapper496.cpp`'s `InverterAdder`: `$02 x` answers `!x + $B0`, `$0A`/`$0B` store and
    /// read its 256 bytes, `$00` sends controller 1 (A first) and the mouse at rest.
    #[test]
    fn the_inverter_adder_answers_its_commands() {
        let mut gpio = Vt369Gpio::new(496, 0, &[], false);
        let mut bytes = [];
        gpio.write(0x4148, 0xF4, &mut bytes); // Pins 2 and 4-7 driven.
        gpio.write(0x414A, 0x00, &mut bytes);
        give(&mut gpio, 0x02, &mut bytes);
        give(&mut gpio, 0x10, &mut bytes);
        assert_eq!((!0x10u8).wrapping_add(0xB0), take(&mut gpio, &mut bytes));
        give(&mut gpio, 0x0A, &mut bytes);
        give(&mut gpio, 0x33, &mut bytes);
        give(&mut gpio, 0x5A, &mut bytes);
        give(&mut gpio, 0x0B, &mut bytes);
        give(&mut gpio, 0x33, &mut bytes);
        assert_eq!(0x5A, take(&mut gpio, &mut bytes));
        gpio.set_pad(0x09); // A and Start.
        give(&mut gpio, 0x00, &mut bytes);
        assert_eq!(
            [0x90, 0, !64, 64],
            [0; 4].map(|_| take(&mut gpio, &mut bytes))
        );
    }
}
