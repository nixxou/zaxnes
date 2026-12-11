//! The BBK computers (步步高 学生电脑, NES20DB step 8): mapper 171 with CHR-RAM, after
//! NintendulatorNRS `mapper171.cpp` (read, not copied). This build's other mapper 171 is the
//! Kaiser KS-7058 (CHR-ROM), as in Mesen and FCEUX; the registry tells them apart by the CHR.
//!
//! * 16 KiB of work RAM (bank `$1E`) over `$4400-$7FFF` (`$4020-$43FF` stay the APU's);
//! * `$8000-$BFFF`: two 8 KiB ROM banks, or with `$FF04` D7 RAM banks (A16 from `$FF0C`, A17
//!   from `$FF09` D6, which instead opens the bus on images of under 8 MiB of RAM);
//! * `$C000-$FFFF`: the ROM's last 16 KiB, or with `$FF01` D3 (or `$FF11` D7) two 8 KiB RAM
//!   banks; the registers at `$FF00-$FFBF` read over it while the BIOS is mapped (or `$FF09` D1);
//! * eight 1 KiB CHR-RAM banks, or a queue of 2 KiB banks for `$0000-$0FFF` switched by line
//!   (`$FF01` D6), with an IRQ at line 239 (or a line counter without the split);
//! * the PPU's `$2000`, `$2001` and `$2005` copied into RAM at `$6000`/`$7000` while the RAM is at
//!   `$C000`;
//! * a floppy controller with its DMA (`$FF80-$FFB8`) and an LPC-10 chip (`$FF18`).
//!
//! The lines are counted at dot 256 of the PPU as the reference does: the bus hands this board
//! the PPU's position every CPU cycle (`Mapper::see_ppu_position`), the BBK alone.

use super::fdc::Fdc;
use super::lpc10::{Lpc10, Variant};
use crate::cartridges::CartridgeMemory;
use crate::state::{InvalidState, StateReader, StateWriter};

/// The machine's state beside the `NrsSimple` banks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Bbk {
    pub(super) reg: Box<[u8; 256]>,
    irq: bool,
    prev09: u8,
    fdc: Fdc,
    lpc: Lpc10,
    split_index: u8,
    scanline_count: u8,
    split_lines: Vec<u8>,
    temp_split_lines: Vec<u8>,
    split_banks: Vec<u8>,
    temp_split_banks: Vec<u8>,
    /// The PPU position last seen: the line (-1 the pre-render one) and the dot.
    last_line: i32,
    last_dot: i32,
}

impl Default for Bbk {
    fn default() -> Self {
        let mut fdc = Fdc::with_dma();
        // `reset`: "For SC-98, only the first drive may respond, otherwise BBGDOS will destroy
        // some structures."
        fdc.set_drive_mask(0b0001);
        Self {
            reg: Box::new([0; 256]),
            irq: false,
            prev09: 0,
            fdc,
            lpc: Lpc10::new(Variant::Bbk, 800_000, 1_789_773),
            split_index: 0,
            scanline_count: 0,
            split_lines: Vec::new(),
            temp_split_lines: Vec::new(),
            split_banks: Vec::new(),
            temp_split_banks: Vec::new(),
            last_line: 0,
            last_dot: 0,
        }
    }
}

/// Where a CPU address lands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Target {
    Rom(usize),
    Ram(usize),
    Open,
}

impl Bbk {
    /// `reset`.
    pub(super) fn reset(&mut self) {
        self.reg.fill(0);
        self.fdc.reset();
        self.fdc.set_drive_mask(0b0001);
        self.lpc.reset();
        self.irq = false;
    }

    pub(super) const fn irq(&self) -> bool {
        self.irq
    }

    fn split_mode(&self) -> bool {
        self.reg[1] & 0x40 != 0
    }

    fn enable_irq(&self) -> bool {
        self.reg[1] & 0x04 != 0
    }

    fn ram_high(&self) -> bool {
        self.reg[1] & 0x08 != 0 || self.reg[0x11] & 0x80 != 0
    }

    /// Whether `$F000-$FFFF` reads reach the registers' handler (`readReg`).
    fn registers_read(&self) -> bool {
        !self.ram_high() || (self.reg[1] & 0x08 == 0 && self.reg[9] & 0x02 != 0)
    }

    /// The mirroring of `$FF01` D0-D1: vertical, horizontal, one-screen A, B.
    pub(super) const fn mirroring(&self) -> u8 {
        self.reg[1] & 3
    }

    /// The eight 1 KiB CHR banks, `None` in the split mode (the queue sets `$0000-$0FFF`).
    pub(super) fn chr_banks(&self) -> Option<[u8; 8]> {
        (!self.split_mode()).then(|| std::array::from_fn(|bank| self.reg[0x23 + bank * 8]))
    }

    fn target(&self, address: u16, ram_len: usize) -> Target {
        let ram8 = |bank: usize| Target::Ram(bank * 0x2000 + usize::from(address & 0x1FFF));
        match address {
            0x4400..=0x7FFF => Target::Ram(0x1E * 0x4000 + usize::from(address & 0x3FFF)),
            0x8000..=0xBFFF => {
                let low = if address < 0xA000 {
                    self.reg[0x14]
                } else {
                    self.reg[0x1C]
                };
                if self.reg[4] & 0x80 != 0 {
                    if self.reg[9] & 0x40 != 0 && ram_len < 8 * 1024 * 1024 {
                        Target::Open
                    } else {
                        ram8(
                            usize::from(low)
                                | ((usize::from(self.reg[0x0C]) << 8) & 0x100)
                                | ((usize::from(self.reg[9]) << 3) & 0x200),
                        )
                    }
                } else {
                    Target::Rom(usize::from(low) * 0x2000 + usize::from(address & 0x1FFF))
                }
            }
            0xC000..=0xFFFF => {
                if self.ram_high() {
                    ram8(usize::from(if address < 0xE000 {
                        self.reg[0x24]
                    } else {
                        self.reg[0x2C]
                    }))
                } else {
                    let bank = if address < 0xE000 { 0x1FE } else { 0x1FF };
                    Target::Rom(bank * 0x2000 + usize::from(address & 0x1FFF))
                }
            }
            _ => Target::Open,
        }
    }

    /// The byte memory holds at `address` (`EMU->ReadPRG`), `None` the open bus.
    pub(super) fn read_memory(&self, memory: &CartridgeMemory, address: u16) -> Option<u8> {
        let ram = memory.prg_ram();
        match self.target(address, ram.len()) {
            Target::Ram(offset) => (!ram.is_empty()).then(|| ram[offset % ram.len()]),
            Target::Rom(offset) => {
                let rom = memory.rom().prg_rom();
                (!rom.is_empty()).then(|| rom[offset % rom.len()])
            }
            Target::Open => None,
        }
    }

    /// `EMU->WritePRG`: RAM takes it, ROM does not.
    pub(super) fn write_memory(&self, memory: &mut CartridgeMemory, address: u16, value: u8) {
        let ram = memory.prg_ram_mut();
        if let Target::Ram(offset) = self.target(address, ram.len()) {
            if !ram.is_empty() {
                let len = ram.len();
                ram[offset % len] = value;
            }
        }
    }

    /// A CPU read of `$4020-$FFFF`: `None` the open bus.
    pub(super) fn read(&mut self, memory: &CartridgeMemory, address: u16) -> Option<u8> {
        if address >= 0xFF00 && self.registers_read() {
            if let Some(value) = self.read_register(address, true) {
                return Some(value);
            }
        }
        self.read_memory(memory, address)
    }

    /// The same without side effects (`readRegDebug` is `ReadPRG`).
    pub(super) fn peek(&self, memory: &CartridgeMemory, address: u16) -> Option<u8> {
        self.read_memory(memory, address)
    }

    /// `readReg` above `$FF00`; `None` where it reads memory.
    fn read_register(&mut self, address: u16, _live: bool) -> Option<u8> {
        let low = address & 0xFFF;
        match low & !7 {
            0xF80 => return Some(self.fdc.receive_from_dma()),
            0xF88 => {
                self.fdc.set_terminal_count();
                return Some(self.fdc.receive_from_dma());
            }
            0xF90 => return Some(if self.fdc.dma_request() { 0x40 } else { 0 }),
            0xF98 => return Some(if self.fdc.irq() { 0x40 } else { 0 }),
            _ => {}
        }
        match low {
            0xFB0 => {
                // "For scanline IRQ handler".
                self.irq = false;
                Some(6)
            }
            0xF98..=0xFB8 => Some(self.fdc.read((low >> 3) & 7)),
            0xF18 => Some(if self.lpc.finished() {
                0x8F
            } else if self.lpc.ready() {
                0x80
            } else {
                0
            }),
            _ => None,
        }
    }

    /// A CPU write of `$F000-$FFFF` (`writeReg`). Returns whether the banks may have moved.
    pub(super) fn write_high(
        &mut self,
        memory: &mut CartridgeMemory,
        address: u16,
        value: u8,
    ) -> bool {
        let low = address & 0xFFF;
        if low < 0xF00 {
            self.write_memory(memory, address, value);
            return false;
        }
        if low < 0xF90 {
            let index = usize::from(low & 0xFF);
            if index == 0x10 && self.reg[0x10] & 1 == 0 && value & 1 != 0 {
                self.lpc.reset();
            }
            self.reg[index] = value;
            match index {
                0x01 if !self.enable_irq() => self.irq = false,
                0x02 => self.scanline_count = (self.scanline_count & 0xF0) | (value & 0x0F),
                0x03 | 0x0B | 0x13 | 0x1B => {
                    let at = (index << 1) & 0x30;
                    self.reg[0x23 + at] = value << 1;
                    self.reg[0x2B + at] = (value << 1) | 1;
                }
                0x04 => {
                    self.reg[0x14] = value << 1;
                    self.reg[0x1C] = (value << 1) | 1;
                }
                0x06 => self.scanline_count = (self.scanline_count & 0x0F) | (value << 4),
                0x0A => self.temp_split_lines.push(value),
                0x12 => {
                    self.split_lines.clear();
                    self.split_banks.clear();
                    self.split_index = 0;
                }
                // "Enable RAM in 8000-BFFF. Needed by Crossword."
                0x14 | 0x1C => self.reg[4] = 0x80,
                0x18 => self.lpc.write_bits_lsb(8, value),
                0x19 => self.reg[0x11] = 0,
                0x1A => self.temp_split_banks.push(value),
                0x22 => {
                    self.split_lines = std::mem::take(&mut self.temp_split_lines);
                    self.split_banks = std::mem::take(&mut self.temp_split_banks);
                }
                0x2A => self.split_index = 0,
                0x80 => self.fdc.send_to_dma(value),
                0x88 => {
                    self.fdc.set_terminal_count();
                    self.fdc.send_to_dma(value);
                }
                _ => {}
            }
            return true;
        }
        match low {
            0xFB0 => {
                self.reg[0xB0] = value;
                self.irq = false;
            }
            0xF98 => {
                self.reg[9] = self.prev09;
                self.irq = false;
                return true;
            }
            0xFA0 => self.fdc.set_reset_pin(value & 0x40 != 0),
            0xF90..=0xFB8 => self.fdc.write((low >> 3) & 7, value),
            _ => {}
        }
        false
    }

    /// `interceptPPUWrite`: `$2000`, `$2001` and `$2005` (not their mirrors) into RAM at
    /// `$6000`/`$7000` while the RAM is at `$C000`.
    pub(super) fn see_ppu_register_write(
        &self,
        memory: &mut CartridgeMemory,
        address: u16,
        value: u8,
    ) {
        let offset = address & 0x0FFF;
        if matches!(offset, 0 | 1 | 5) && self.ram_high() {
            let at = if address & 0x1000 != 0 {
                0x7000
            } else {
                0x6000
            } | offset;
            self.write_memory(memory, at, value);
        }
    }

    /// The PPU's position after a CPU cycle; at dot 256 of each line, `ppuCycle`. Returns the 2
    /// KiB CHR pages a split line now puts at `$0000`.
    pub(super) fn see_ppu_position(
        &mut self,
        line: i32,
        dot: i32,
        rendering: bool,
    ) -> Option<(u8, u8)> {
        let crossed = if line == self.last_line {
            self.last_dot < 256 && dot >= 256
        } else {
            self.last_dot < 256
        };
        let at = if line == self.last_line || dot >= 256 {
            line
        } else {
            self.last_line
        };
        self.last_line = line;
        self.last_dot = dot;
        if crossed {
            self.line_256(at, rendering && (at < 240))
        } else {
            None
        }
    }

    /// `ppuCycle` at dot 256 of `scanline` (-1 the pre-render line).
    fn line_256(&mut self, scanline: i32, rendering: bool) -> Option<(u8, u8)> {
        let mut pages = None;
        if self.split_mode() {
            if scanline == -1 {
                self.split_index = 0;
                self.scanline_count = 0;
            } else if scanline < 241 {
                self.scanline_count = self.scanline_count.wrapping_add(1);
            }
            let index = usize::from(self.split_index);
            if self.scanline_count == 0
                && index < self.split_banks.len()
                && index < self.split_lines.len()
            {
                let bank = self.split_banks[index];
                pages = Some((bank & 0x0F, bank >> 4));
                self.scanline_count = self.split_lines[index];
                self.split_index += 1;
            }
            if scanline == 239 && self.enable_irq() {
                self.raise_irq();
            }
        } else if rendering {
            self.scanline_count = self.scanline_count.wrapping_add(1);
            if self.scanline_count == 0 && self.enable_irq() {
                self.raise_irq();
            }
        }
        pages
    }

    fn raise_irq(&mut self) {
        self.irq = true;
        self.prev09 = self.reg[9];
        // "Ensure that SC-98's IRQ handler can read registers".
        self.reg[9] |= 0x02;
    }

    /// `cpuCycle`: the drive and the speech chip.
    pub(super) fn cpu_cycle(&mut self) {
        self.fdc.cycle();
        self.lpc.run();
    }

    pub(super) fn audio(&self) -> i32 {
        -self.lpc.audio() / 2
    }

    pub(crate) fn fdc_mut(&mut self) -> &mut Fdc {
        &mut self.fdc
    }

    pub(crate) const fn fdc(&self) -> &Fdc {
        &self.fdc
    }

    pub(super) fn save(&self, writer: &mut StateWriter) {
        writer.write_raw(&self.reg[..]);
        writer.write_bool(self.irq);
        writer.write_raw(&[self.prev09, self.split_index, self.scanline_count]);
        for list in [
            &self.split_lines,
            &self.temp_split_lines,
            &self.split_banks,
            &self.temp_split_banks,
        ] {
            writer.write_blob(list);
        }
        writer.write_i64(i64::from(self.last_line));
        writer.write_i64(i64::from(self.last_dot));
        self.fdc.save(writer);
        self.lpc.save(writer);
    }

    pub(super) fn load(&mut self, reader: &mut StateReader) -> Result<(), InvalidState> {
        reader.read_into(&mut self.reg[..])?;
        self.irq = reader.read_bool()?;
        let mut raw = [0; 3];
        reader.read_into(&mut raw)?;
        [self.prev09, self.split_index, self.scanline_count] = raw;
        for list in [
            &mut self.split_lines,
            &mut self.temp_split_lines,
            &mut self.split_banks,
            &mut self.temp_split_banks,
        ] {
            let count = reader.read_usize()?;
            *list = reader.read_raw(count.min(0x1_0000))?.to_vec();
        }
        self.last_line = i32::try_from(reader.read_i64()?).unwrap_or(0);
        self.last_dot = i32::try_from(reader.read_i64()?).unwrap_or(0);
        self.fdc.load(reader)?;
        self.lpc.load(reader)
    }
}
