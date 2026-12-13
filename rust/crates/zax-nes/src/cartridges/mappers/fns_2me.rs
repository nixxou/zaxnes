//! Lot NES20DB step 6: mapper 1 submapper 6, the Famicom Network System's cartridge board (the
//! "2ME", Nintendo's MMC1 in the network adapter), read from NintendulatorNRS `mapper001.cpp`
//! (`sync2ME`, `readFCNS`, `writeFCNS`, `readKanjiROM`, `readEEPROM`, `cpuCycle`; read, not
//! copied).
//!
//! What the adapter adds to the MMC1 cartridge:
//!
//! * `$40A2` (read) the timer's pending flag, cleared by the read; `$40A6`/`$40A7` the timer's
//!   16-bit reload, `$40A8` D0 repeat and D1 enable; the timer counts CPU cycles and asserts
//!   the IRQ when it passes 0;
//! * `$40AD` the mirroring (D7: horizontal), `$40AE` and `$40C0` the RAM control (D0 of both: the
//!   adapter's 8 KiB work RAM at `$6000-$7FFF`; `$40C0` D3: the second 8 KiB of its CHR-RAM),
//!   `$40B0` the kanji ROM's half (a read restarts its byte count), `$40B1` D3 the reset of the
//!   adapter's second CPU, `$40D0-$40D3` its mailbox: the communication controller, emulated
//!   at the level of its commands in [`FnsModem`] (lot FNS-MODEM);
//! * `$5000-$5FFF` the kanji ROM, 32 bytes a glyph read in turn; the ROM is the adapter's, not
//!   the cartridge's, so it comes from the image past its PRG-ROM (the NES 2.0 misc ROM), where
//!   the program puts the player's `systems/fns/bios` file; without it the glyphs are blank;
//! * a 93C46 serial EEPROM (64 words of 16 bits) on the MMC1's lines: CS while `$8000`'s
//!   mirroring bits read 1, CLK `$A000` D1, DI `$A000` D0 with `$8000` D4; read at
//!   `$6000-$7FFF` D0 while `$A000` D4 takes the cartridge RAM off the bus.
//!
//! The EEPROM follows the datasheet rather than NintendulatorNRS's `EEPROM_93Cx6`, which on a
//! 128-byte x16 part decodes the misc commands from `address >> 6` — always 0, so EWEN never
//! takes and nothing is ever written (FIDELITY-LEADS NS11).

use super::{FnsModem, Mapper, Mmc1};
use crate::cartridges::{BankWindows, CartridgeMemory, NametableMirroring};
use crate::state::{InvalidState, StateReader, StateWriter};

/// The 93C46 in its x16 organisation: 64 words, six address bits.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Eeprom93C46 {
    /// 0 standby, 1-2 opcode bits, 3-8 address bits, 9 reading, 10 writing.
    state: u8,
    count: u8,
    opcode: u8,
    address: u8,
    data: u16,
    last_clk: bool,
    write_enabled: bool,
    output: bool,
}

impl Eeprom93C46 {
    const WORDS: usize = 64;
    /// The bytes in the board's PRG-RAM, after the 32 KiB of the cartridge.
    const SIZE: usize = Self::WORDS * 2;

    fn word(bytes: &[u8], address: u8) -> u16 {
        let i = usize::from(address & 0x3F) * 2;
        u16::from_le_bytes([
            bytes.get(i).copied().unwrap_or(0xFF),
            bytes.get(i + 1).copied().unwrap_or(0xFF),
        ])
    }

    fn set_word(bytes: &mut [u8], address: u8, value: u16) {
        let i = usize::from(address & 0x3F) * 2;
        if let Some(slot) = bytes.get_mut(i..i + 2) {
            slot.copy_from_slice(&value.to_le_bytes());
        }
    }

    fn write(&mut self, bytes: &mut [u8], cs: bool, clk: bool, di: bool) {
        let rising = clk && !self.last_clk;
        self.last_clk = clk;
        if !cs {
            if self.state != 0 {
                self.state = 0;
                self.output = true;
            }
            return;
        }
        if !rising {
            return;
        }
        let bit = u16::from(di);
        match self.state {
            0 => {
                if di {
                    self.state = 1;
                    self.opcode = 0;
                    self.address = 0;
                }
            }
            1 | 2 => {
                self.opcode = (self.opcode << 1) | u8::from(di);
                self.state += 1;
            }
            3..=8 => {
                self.address = (self.address << 1) | u8::from(di);
                self.state += 1;
                if self.state == 9 {
                    self.command(bytes);
                }
            }
            9 => {
                self.output = self.data & 0x8000 != 0;
                self.data <<= 1;
                self.count += 1;
                if self.count == 16 {
                    // Sequential read: the next word follows.
                    self.address = (self.address + 1) & 0x3F;
                    self.data = Self::word(bytes, self.address);
                    self.count = 0;
                }
            }
            10 => {
                self.data = (self.data << 1) | bit;
                self.count += 1;
                if self.count == 16 {
                    if self.write_enabled {
                        if self.opcode == 0 {
                            for word in 0..Self::WORDS {
                                Self::set_word(bytes, u8::try_from(word).unwrap_or(0), self.data);
                            }
                        } else {
                            Self::set_word(bytes, self.address, self.data);
                        }
                    }
                    self.finish();
                }
            }
            _ => self.finish(),
        }
    }

    /// The command once its address is in.
    fn command(&mut self, bytes: &mut [u8]) {
        match self.opcode {
            0 => match self.address >> 4 {
                0 => {
                    self.write_enabled = false;
                    self.finish();
                }
                1 => {
                    self.state = 10;
                    self.count = 0;
                }
                2 => {
                    if self.write_enabled {
                        for byte in bytes.iter_mut().take(Self::SIZE) {
                            *byte = 0xFF;
                        }
                    }
                    self.finish();
                }
                _ => {
                    self.write_enabled = true;
                    self.finish();
                }
            },
            1 => {
                self.state = 10;
                self.count = 0;
            }
            2 => {
                self.data = Self::word(bytes, self.address);
                self.count = 0;
                // The dummy 0 before the data.
                self.output = false;
                self.state = 9;
            }
            _ => {
                if self.write_enabled {
                    Self::set_word(bytes, self.address, 0xFFFF);
                }
                self.finish();
            }
        }
    }

    /// Back to standby, ready (programming is taken as instant).
    const fn finish(&mut self) {
        self.state = 0;
        self.output = true;
    }

    fn save(&self, writer: &mut StateWriter) {
        writer.write_raw(&[self.state, self.count, self.opcode, self.address]);
        writer.write_u16(self.data);
        writer.write_bool(self.last_clk);
        writer.write_bool(self.write_enabled);
        writer.write_bool(self.output);
    }

    fn load(&mut self, reader: &mut StateReader) -> Result<(), InvalidState> {
        let mut raw = [0; 4];
        reader.read_into(&mut raw)?;
        [self.state, self.count, self.opcode, self.address] = raw;
        self.data = reader.read_u16()?;
        self.last_clk = reader.read_bool()?;
        self.write_enabled = reader.read_bool()?;
        self.output = reader.read_bool()?;
        Ok(())
    }
}

/// Mapper 1 submapper 6.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fns2me {
    mmc1: Mmc1,
    eeprom: Eeprom93C46,
    /// `$40AD`.
    mirroring: u8,
    /// `$40C0`, `$40AE`.
    ram_control: u8,
    ram_control2: u8,
    /// The communication controller behind `$40D0-$40D3`.
    modem: FnsModem,
    kanji_count: u8,
    kanji_bank: u8,
    timer_counter: u16,
    timer_latch: u16,
    timer_enabled: bool,
    timer_repeat: bool,
    pending_timer: bool,
    /// The adapter's 8 KiB of work RAM (two 4 KiB chips).
    work_ram: Vec<u8>,
    /// The kanji ROM, from the image past its PRG-ROM; empty without it. Derived from the
    /// image, so not in the state.
    kanji: Vec<u8>,
}

impl Fns2me {
    /// The cartridge's 32 KiB of battery RAM and the EEPROM's 128 bytes after it, all of it
    /// on the battery (the save file).
    pub(crate) const PRG_RAM_SIZE: usize = 0x8000 + Eeprom93C46::SIZE;
    /// The adapter's two 8 KiB CHR-RAM banks.
    pub(crate) const CHR_RAM_SIZE: usize = 0x4000;

    pub(crate) fn new(memory: &CartridgeMemory) -> Self {
        let rom = memory.rom();
        let kanji = rom
            .raw()
            .get(rom.header().announced_size()..)
            .unwrap_or_default()
            .to_vec();
        let mut board = Self {
            mmc1: Mmc1::new(memory),
            eeprom: Eeprom93C46 {
                output: true,
                ..Eeprom93C46::default()
            },
            mirroring: 0,
            ram_control: 0,
            ram_control2: 0,
            modem: FnsModem::new(),
            kanji_count: 0,
            kanji_bank: 0,
            timer_counter: 0,
            timer_latch: 0,
            timer_enabled: false,
            timer_repeat: false,
            pending_timer: false,
            work_ram: vec![0; 0x2000],
            kanji,
        };
        board.map_chr();
        board
    }

    /// Whether the adapter's work RAM is at `$6000-$7FFF`.
    const fn work_ram_on(&self) -> bool {
        self.ram_control & self.ram_control2 & 0x01 != 0
    }

    /// Whether `$A000` D4 takes the cartridge RAM off the bus (the EEPROM then answers D0).
    const fn ram_off(&self) -> bool {
        self.mmc1.chr0_register() & 0x10 != 0
    }

    /// `sync2ME`'s CHR: the adapter's RAM, bank `$40C0` D3, whatever the MMC1's CHR registers.
    fn map_chr(&mut self) {
        let bank = i32::from(self.ram_control & 0x08 != 0);
        if let Some(banks) = self.mmc1.banks_mut() {
            banks.map_chr_8k(bank);
        }
    }

    /// Everything `sync2ME` redoes after a write: CHR, mirroring, the EEPROM's lines.
    fn sync(&mut self, memory: &mut CartridgeMemory) {
        self.map_chr();
        memory.set_mirroring(if self.mirroring & 0x80 != 0 {
            NametableMirroring::Horizontal
        } else {
            NametableMirroring::Vertical
        });
        let control = self.mmc1.control_register();
        let chr0 = self.mmc1.chr0_register();
        let cs = control & 0x03 == 0x01;
        let clk = chr0 & 0x02 != 0;
        let di = chr0 & 0x01 != 0 && control & 0x10 != 0;
        let ram = memory.prg_ram_mut();
        let bytes = ram.get_mut(0x8000..).unwrap_or_default();
        self.eeprom.write(bytes, cs, clk, di);
    }

    /// `readFCNS` without its side effects.
    fn peek_register(&self, address: u16) -> u8 {
        match address {
            0x40A2 => u8::from(self.pending_timer),
            0x40AD => self.mirroring,
            0x40C0 => self.ram_control | 0x87,
            0x40D0..=0x40D3 => self.modem.read(address.to_le_bytes()[0]),
            // The tone receiver's lines, read `$07` with nothing on the line (thread t=18530).
            0x40D4 => 0x07,
            _ => 0xFF,
        }
    }

    fn kanji_offset(&self, address: u16) -> usize {
        (usize::from(self.kanji_bank) << 17)
            | (usize::from(address & 0x0FFF) << 5)
            | usize::from(self.kanji_count & 0x1F)
    }

    /// The shape of [`Mapper::cpu_peek_override`].
    #[allow(clippy::option_option)]
    fn peek(&self, memory: &CartridgeMemory, address: u16) -> Option<Option<u8>> {
        match address {
            0x4020..=0x4FFF => Some(Some(self.peek_register(address))),
            0x5000..=0x5FFF => Some(Some(
                self.kanji.get(self.kanji_offset(address)).copied().unwrap_or(0),
            )),
            0x6000..=0x7FFF if self.work_ram_on() => {
                Some(Some(self.work_ram[usize::from(address & 0x1FFF)]))
            }
            // `readEEPROM`: D0 the EEPROM, the rest open bus (the high address byte stands in
            // for it, FIDELITY-LEADS J33).
            0x6000..=0x7FFF if self.ram_off() => {
                let _ = memory;
                Some(Some(
                    (address.to_be_bytes()[0] & 0xFE) | u8::from(self.eeprom.output),
                ))
            }
            _ => None,
        }
    }

    fn write_register(&mut self, memory: &mut CartridgeMemory, address: u16, value: u8) {
        match address {
            0x40A6 => self.timer_latch = (self.timer_latch & 0xFF00) | u16::from(value),
            0x40A7 => self.timer_latch = (self.timer_latch & 0x00FF) | (u16::from(value) << 8),
            0x40A8 => {
                self.timer_repeat = value & 0x01 != 0;
                self.timer_enabled = value & 0x02 != 0;
                if self.timer_enabled {
                    self.timer_counter = self.timer_latch;
                } else {
                    self.pending_timer = false;
                }
            }
            0x40AD => {
                self.mirroring = value;
                self.sync(memory);
            }
            0x40AE => {
                self.ram_control2 = value;
                self.sync(memory);
            }
            0x40B0 => self.kanji_bank = value & 0x01,
            // D3: CPU2's reset, held while set.
            0x40B1 => self.modem.set_reset(value & 0x08 != 0),
            0x40C0 => {
                self.ram_control = value;
                self.sync(memory);
            }
            0x40D0..=0x40D3 => self.modem.write(address.to_le_bytes()[0], value),
            _ => {}
        }
    }
}

impl Mapper for Fns2me {
    fn mapper_number(&self) -> i32 {
        1
    }

    fn banks(&self) -> Option<&BankWindows> {
        self.mmc1.banks()
    }

    fn banks_mut(&mut self) -> Option<&mut BankWindows> {
        self.mmc1.banks_mut()
    }

    fn save_registers(&self, writer: &mut StateWriter) {
        self.mmc1.save_registers(writer);
        self.eeprom.save(writer);
        writer.write_raw(&[
            self.mirroring,
            self.ram_control,
            self.ram_control2,
            self.kanji_count,
            self.kanji_bank,
        ]);
        self.modem.save(writer);
        writer.write_u16(self.timer_counter);
        writer.write_u16(self.timer_latch);
        writer.write_bool(self.timer_enabled);
        writer.write_bool(self.timer_repeat);
        writer.write_bool(self.pending_timer);
        writer.write_raw(&self.work_ram);
    }

    fn load_registers(&mut self, reader: &mut StateReader) -> Result<(), InvalidState> {
        self.mmc1.load_registers(reader)?;
        self.eeprom.load(reader)?;
        let mut raw = [0; 5];
        reader.read_into(&mut raw)?;
        [
            self.mirroring,
            self.ram_control,
            self.ram_control2,
            self.kanji_count,
            self.kanji_bank,
        ] = raw;
        self.modem.load(reader)?;
        self.timer_counter = reader.read_u16()?;
        self.timer_latch = reader.read_u16()?;
        self.timer_enabled = reader.read_bool()?;
        self.timer_repeat = reader.read_bool()?;
        self.pending_timer = reader.read_bool()?;
        reader.read_into(&mut self.work_ram)?;
        self.map_chr();
        Ok(())
    }

    fn reset(&mut self, memory: &mut CartridgeMemory) {
        self.mmc1.reset(memory);
        self.mirroring = 0;
        self.ram_control = 0;
        self.ram_control2 = 0;
        self.modem.set_reset(true);
        self.kanji_count = 0;
        self.kanji_bank = 0;
        self.timer_counter = 0;
        self.timer_latch = 0;
        self.timer_enabled = false;
        self.timer_repeat = false;
        self.pending_timer = false;
        self.sync(memory);
    }

    fn irq_asserted(&self) -> bool {
        self.pending_timer
    }

    fn prg_ram_enabled(&self) -> bool {
        self.mmc1.prg_ram_enabled() && !self.ram_off() && !self.work_ram_on()
    }

    fn prg_ram_writable(&self) -> bool {
        self.mmc1.prg_ram_writable() && !self.ram_off() && !self.work_ram_on()
    }

    fn prg_ram_window(&self, memory: &CartridgeMemory) -> (usize, usize) {
        // The 32 KiB of the cartridge only: the EEPROM's bytes behind them are not on the bus.
        let (base, _) = self.mmc1.prg_ram_window(memory);
        (base % 0x8000, 0x8000)
    }

    fn cpu_read_override(&mut self, memory: &CartridgeMemory, address: u16) -> Option<Option<u8>> {
        match address {
            0x40A2 => {
                let value = u8::from(self.pending_timer);
                self.pending_timer = false;
                Some(Some(value))
            }
            0x40B0 => {
                self.kanji_count = 0;
                Some(Some(0xFF))
            }
            0x5000..=0x5FFF => {
                let value = self.kanji.get(self.kanji_offset(address)).copied().unwrap_or(0);
                self.kanji_count = (self.kanji_count + 1) & 0x1F;
                Some(Some(value))
            }
            _ => self.peek(memory, address),
        }
    }

    fn cpu_peek_override(&self, memory: &CartridgeMemory, address: u16) -> Option<Option<u8>> {
        self.peek(memory, address)
    }

    fn intercept_cpu_write(
        &mut self,
        memory: &mut CartridgeMemory,
        address: u16,
        value: u8,
    ) -> bool {
        match address {
            0x4020..=0x4FFF => {
                self.write_register(memory, address, value);
                true
            }
            0x6000..=0x7FFF if self.work_ram_on() => {
                self.work_ram[usize::from(address & 0x1FFF)] = value;
                true
            }
            0x6000..=0x7FFF if self.ram_off() => true,
            _ => false,
        }
    }

    fn write_register(&mut self, memory: &mut CartridgeMemory, address: u16, value: u8) {
        self.mmc1.write_register(memory, address, value);
        self.sync(memory);
    }

    fn fns_modem(&mut self) -> Option<&mut FnsModem> {
        Some(&mut self.modem)
    }

    fn on_cpu_cycle(&mut self, _memory: &mut CartridgeMemory) {
        self.modem.clock();
        if !self.timer_enabled {
            return;
        }
        if self.timer_counter == 0 {
            self.pending_timer = true;
            if self.timer_repeat {
                self.timer_counter = self.timer_latch;
            } else {
                self.timer_enabled = false;
            }
        } else {
            self.timer_counter -= 1;
        }
    }
}

/// The kanji ROM's size (Sharp LH5323M1, 256 KiB).
pub const KANJI_ROM_SIZE: usize = 0x4_0000;

/// Whether `image` is a Famicom Network System cartridge (NES 2.0 mapper 1 submapper 6, or a dump
/// whose header says less but whose PRG-ROM the cartridge database lists as one, an iNES 1.0
/// JRA-PAT for instance) without the adapter's kanji ROM behind its ROMs, so that the program
/// may append the player's copy ([`package`]).
#[must_use]
pub fn wants_kanji_rom(image: &[u8]) -> bool {
    crate::rom::InesHeader::try_parse(image).is_ok_and(|header| {
        let listed = || {
            let prg = image.get(16..16 + header.prg_rom_size);
            prg.and_then(|prg| crate::rom::cartdb::lookup(crate::builtin_patches::crc32(prg)))
                .is_some_and(|entry| entry.mapper == 1 && entry.submapper == Some(6))
        };
        let fns = if header.is_nes20 {
            header.mapper == 1 && header.submapper == 6
        } else {
            header.mapper == 1 && header.chr_rom_size == 0 && listed()
        };
        fns && image.len() <= header.announced_size()
    })
}

/// `image` with the kanji ROM `kanji` behind its ROMs, where [`Fns2me`] reads it; `None` when
/// the image is not one that wants it or `kanji` is not 256 KiB. A dump whose header is not NES
/// 2.0 gets one: mapper 1 submapper 6, 32 KiB of battery-backed PRG-RAM, 8 KiB of CHR-RAM.
#[must_use]
pub fn package(image: &[u8], kanji: &[u8]) -> Option<Vec<u8>> {
    if !wants_kanji_rom(image) || kanji.len() != KANJI_ROM_SIZE {
        return None;
    }
    let mut packaged = image.to_vec();
    if packaged[7] & 0x0C != 0x08 {
        packaged[6] = (packaged[6] & 0xF0) | 0x02;
        packaged[7] = (packaged[7] & 0xF0) | 0x08;
        packaged[8] = 0x60;
        packaged[9] = 0;
        packaged[10] = 0x90;
        packaged[11] = 0x07;
        packaged[12..16].fill(0);
    }
    packaged.extend_from_slice(kanji);
    Some(packaged)
}
