//! Lot NES20DB step 8: the MMC1 multicarts NintendulatorNRS builds on its `MMC1` helper
//! (`Hardware/h_MMC1.cpp`, read, not copied). The chip is modelled here in the reference's terms —
//! the serial port, its four registers, the revision's PRG A18 / work RAM rule, the filter that
//! drops a write on the cycle right after another — and each kind's `sync` turns those registers
//! and the board's own into windows ([`NrsMmc1::sync_prg`] is `MMC1::syncPRG(AND, OR)`).

use super::{windows_for, Mapper};
use crate::cartridges::{BankWindows, CartridgeMemory};
use crate::state::{InvalidState, StateReader, StateWriter};
use crate::NametableMirroring;

/// An MMC1 multicart of NintendulatorNRS.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NrsMmc1 {
    banks: BankWindows,
    mapper: u16,
    /// `MMC1Type::MMC1A`: `reg[3]` D4 is PRG A18's bypass rather than the work RAM's disable.
    revision_a: bool,
    reg: [u8; 4],
    shift: u8,
    bits: u8,
    /// The CPU cycle of the last write to `$8000-$FFFF` (`MMC1::filter`).
    last_write: i64,
    /// The board's own register.
    outer: u8,
    /// Whether the image has CHR-ROM.
    chr_rom: bool,
    /// Derived: `$6000-$7FFF` open bus, CHR-RAM write-protected.
    wram_open: bool,
    chr_protect: bool,
    /// `mapper483.cpp`: the discrete latch of its CNROM games (`Latch::data`), and the mirroring
    /// those games impose.
    latch: u8,
    mirror: Option<NametableMirroring>,
    /// `mapper637.cpp` (KL003): the solder pads a read of `$8000-$FFFF` takes A1-A0 from while
    /// the board register's D3 is set — bits 1-0 of the cartridge's switch word, 0 without one
    /// (lot NES20DB 10i). Refreshed at reset.
    pad: u16,
}

impl NrsMmc1 {
    pub(crate) fn new(memory: &CartridgeMemory, mapper: i32) -> Self {
        let mapper = u16::try_from(mapper).unwrap_or(0);
        let mut board = Self {
            banks: windows_for(memory),
            mapper,
            revision_a: !matches!(mapper, 468 | 483 | 499 | 546),
            reg: [0x0C, 0, 0, 0],
            shift: 0,
            bits: 0,
            last_write: i64::MIN,
            outer: 0,
            chr_rom: !memory.rom().chr_rom().is_empty(),
            wram_open: false,
            chr_protect: false,
            latch: 0,
            mirror: None,
            pad: Self::pad_of(memory),
        };
        board.sync();
        board
    }

    /// 637's pads from the switch word.
    fn pad_of(memory: &CartridgeMemory) -> u16 {
        u16::from(memory.switches().unwrap_or(0).to_le_bytes()[0] & 0x03)
    }

    /// Whether 637 reads its pads over the ROM now.
    const fn reads_pad(&self) -> bool {
        self.mapper == 637 && self.outer & 0x08 != 0
    }

    /// `MMC1::getPRGBank`, a 16 KiB bank.
    pub(crate) fn prg_bank(&self, bank: i32) -> i32 {
        let prg = i32::from(self.reg[3]);
        let control = self.reg[0];
        let result = if control & 0x08 != 0 {
            if control & 0x04 != 0 {
                prg | (bank * 0x0F)
            } else {
                prg & (bank * 0x0F)
            }
        } else {
            (prg & !1) | bank
        };
        if prg & 0x10 != 0 && self.revision_a {
            (result & 0x07) | (prg & 0x08)
        } else {
            result & 0x0F
        }
    }

    /// `MMC1::getCHRBank`, a 4 KiB bank.
    pub(crate) fn chr_bank(&self, bank: usize) -> i32 {
        if self.reg[0] & 0x10 != 0 {
            i32::from(self.reg[1 + bank])
        } else {
            i32::from(self.reg[1] & !1) | i32::try_from(bank).unwrap_or(0)
        }
    }

    /// `MMC1::syncPRG(AND, OR)`.
    fn sync_prg(&mut self, and: i32, or: i32) {
        for slot in 0..2 {
            let bank = (self.prg_bank(i32::try_from(slot).unwrap_or(0)) & and) | or;
            self.banks.map_prg_16k(slot * 2, bank);
        }
    }

    /// `MMC1::syncCHR(AND, OR)`.
    fn sync_chr(&mut self, and: i32, or: i32) {
        for slot in 0..2 {
            let bank = (self.chr_bank(slot) & and) | or;
            self.banks.map_chr_4k(slot * 4, bank);
        }
    }

    fn nrom(&mut self, bank: i32) {
        self.banks.map_prg_16k(0, bank);
        self.banks.map_prg_16k(2, bank);
    }

    /// Each kind's `sync`.
    fn sync(&mut self) {
        self.wram_open = !self.revision_a && self.reg[3] & 0x10 != 0;
        self.chr_protect = false;
        self.mirror = None;
        let o = i32::from(self.outer);
        match self.mapper {
            // `mapper461.cpp`.
            461 => {
                if o & 4 != 0 {
                    self.sync_prg(if o & 0x08 != 0 { 0x07 } else { 0x03 }, o & 0x0C);
                    self.sync_chr(0x1F, (o << 2) & 0x20);
                } else {
                    self.nrom(o & 0x03);
                    self.sync_chr(0x07, 0x40);
                }
            }
            // `mapper498.cpp`.
            498 => {
                if o & 0x20 != 0 {
                    self.sync_prg(0x07, ((o >> 1) & 0x20) | (o & 0x18));
                } else if o & 0x05 != 0 {
                    self.banks.map_prg_32k(o >> 1);
                } else {
                    self.nrom(o);
                }
                self.sync_chr(0x1F, ((o << 1) & 0x80) | ((o << 2) & 0x60));
            }
            // `mapper499.cpp`.
            499 => {
                self.sync_prg(0x07, o << 3);
                self.sync_chr(0x1F, o << 5);
            }
            // `mapper546.cpp`: an NROM menu with no work RAM, the MMC1 games on D4.
            546 => {
                if o & 0x10 != 0 {
                    self.sync_prg(0x0F, 0x10);
                } else {
                    self.wram_open = true;
                    if o & 0x20 != 0 {
                        self.banks.map_prg_32k(o >> 1);
                    } else {
                        self.nrom(o);
                    }
                }
                self.banks.map_chr_8k(0);
                self.chr_protect = o & 0x80 != 0;
            }
            // `mapper483.cpp`: `outer` is the game the resets have stepped to: three MMC1 games
            // of 128 KiB, three CNROM ones and one MMC1 game with 32 KiB of PRG.
            483 => {
                let bank128k = if o > 2 { 3 } else { o };
                let bank32k = o - 3;
                match o {
                    0..=2 => {
                        self.sync_prg(0x07, bank128k << 3);
                        self.sync_chr(0x1F, bank128k << 5);
                    }
                    3..=5 => {
                        self.banks.map_prg_32k((bank128k << 2) | bank32k);
                        self.banks.map_chr_8k(
                            (bank128k << 4) | (bank32k << 2) | (i32::from(self.latch) & 3),
                        );
                        self.mirror = Some(NametableMirroring::Vertical);
                    }
                    _ => {
                        self.banks.map_prg_32k((bank128k << 2) | bank32k);
                        self.sync_chr(0x07, (bank128k << 5) | (bank32k << 3));
                    }
                }
            }
            // `mapper637.cpp` (KL003): D2 an NROM mode (D1 NROM-128 on the chip's bank 0, else
            // NROM-256), the outer bank in D2-D0 above the chip's 128 KiB and 128 KiB of CHR.
            637 => {
                for slot in 0..2 {
                    let bank = if o & 0x04 != 0 {
                        if o & 0x02 != 0 {
                            self.prg_bank(0)
                        } else {
                            (self.prg_bank(0) & !1) | slot
                        }
                    } else {
                        self.prg_bank(slot)
                    };
                    self.banks.map_prg_16k(
                        usize::try_from(slot).unwrap_or(0) * 2,
                        (bank & 0x07) | (o << 3),
                    );
                }
                self.sync_chr(0x1F, o << 5);
            }
            // Lot MAPPERS-U (owner request, 2026-12-19): no known dump, written from
            // NintendulatorNRS and flagged untested (`registry::is_untested`).
            // `mapper638.cpp` (ET-4337): the register a 32 KiB PRG bank and the outer CHR bank.
            638 => {
                self.banks.map_prg_32k(o);
                self.sync_chr(0x07, o << 3);
            }
            // `mapper621.cpp`: the chip alone.
            _ => {
                self.sync_prg(0x0F, 0);
                self.sync_chr(0x1F, 0);
            }
        }
    }

    /// `MMC1::syncMirror`.
    pub(crate) const fn mirroring(&self) -> NametableMirroring {
        match self.reg[0] & 3 {
            0 => NametableMirroring::SingleScreenA,
            1 => NametableMirroring::SingleScreenB,
            2 => NametableMirroring::Vertical,
            _ => NametableMirroring::Horizontal,
        }
    }

    fn apply(&mut self, memory: &mut CartridgeMemory) {
        self.sync();
        memory.set_mirroring(self.mirror.unwrap_or_else(|| self.mirroring()));
    }

    /// `MMC1::write`: bit 7 resets the port, else five writes fill a register; a write on the
    /// cycle right after another is dropped.
    pub(crate) fn write_chip(&mut self, cycle: i64, address: u16, value: u8) {
        if value & 0x80 != 0 {
            self.reg[0] |= 0x0C;
            self.shift = 0;
            self.bits = 0;
        } else if cycle.wrapping_sub(self.last_write) != 1 {
            self.shift |= (value & 1) << self.bits;
            self.bits += 1;
            if self.bits == 5 {
                self.reg[usize::from((address >> 13) & 3)] = self.shift;
                self.shift = 0;
                self.bits = 0;
            }
        }
        self.last_write = cycle;
    }

    /// The board's `$6000-$7FFF` write callback, after the RAM.
    fn write_wram_callback(&mut self, cycle: i64, address: u16, value: u8) {
        let low = address.to_le_bytes()[0];
        match self.mapper {
            461 | 498 | 637 | 638 => self.outer = low,
            499 if self.outer & 8 == 0 => self.outer = low,
            // `mapper621.cpp` `writeReg`: bit 7 the port's reset, else a register directly.
            621 => {
                if value & 0x80 != 0 {
                    self.write_chip(cycle, 0x8000 | (address & 0x7FFF), value);
                } else {
                    self.reg[usize::from(address & 3)] = value;
                }
            }
            _ => {}
        }
    }
}

impl Mapper for NrsMmc1 {
    banked!();

    fn mapper_number(&self) -> i32 {
        i32::from(self.mapper)
    }

    fn save_registers(&self, writer: &mut StateWriter) {
        writer.write_raw(&self.reg);
        writer.write_u8(self.shift);
        writer.write_u8(self.bits);
        writer.write_i64(self.last_write);
        writer.write_u8(self.outer);
        writer.write_u8(self.latch);
    }

    fn load_registers(&mut self, reader: &mut StateReader) -> Result<(), InvalidState> {
        reader.read_into(&mut self.reg)?;
        self.shift = reader.read_u8()?;
        self.bits = reader.read_u8()?;
        self.last_write = reader.read_i64()?;
        self.outer = reader.read_u8()?;
        self.latch = reader.read_u8()?;
        self.sync();
        Ok(())
    }

    fn reset(&mut self, memory: &mut CartridgeMemory) {
        self.reg = [0x0C, 0, 0, 0];
        self.shift = 0;
        self.bits = 0;
        self.last_write = i64::MIN;
        self.outer = 0;
        self.latch = 0;
        self.pad = Self::pad_of(memory);
        self.sync();
    }

    /// `mapper483.cpp` `reset`: each press of RESET steps to the next of the seven games, both
    /// chips back to their power-on state.
    fn soft_reset(&mut self, memory: &mut CartridgeMemory) {
        self.pad = Self::pad_of(memory);
        if self.mapper == 483 {
            self.outer = (self.outer + 1) % 7;
            self.reg = [0x0C, 0, 0, 0];
            self.shift = 0;
            self.bits = 0;
            self.latch = 0;
            self.apply(memory);
        }
    }

    fn prg_ram_enabled(&self) -> bool {
        false
    }

    fn intercept_cpu_write(
        &mut self,
        memory: &mut CartridgeMemory,
        address: u16,
        value: u8,
    ) -> bool {
        if !(0x6000..=0x7FFF).contains(&address) {
            return false;
        }
        if !self.wram_open {
            let ram = memory.prg_ram_mut();
            if !ram.is_empty() {
                let len = ram.len();
                ram[usize::from(address & 0x1FFF) % len] = value;
            }
            let cycle = memory.cpu_cycle();
            self.write_wram_callback(cycle, address, value);
        }
        self.apply(memory);
        true
    }

    fn write_register(&mut self, memory: &mut CartridgeMemory, address: u16, value: u8) {
        if address < 0x8000 {
            return;
        }
        // `mapper546.cpp` `writeExtra`: `$8000-$80FF` and `$9000-$90FF` also latch the address.
        if self.mapper == 546 && address < 0xA000 && address & 0xF00 == 0 {
            self.outer = address.to_le_bytes()[0];
        }
        let cycle = memory.cpu_cycle();
        if self.mapper == 483 && (3..=5).contains(&self.outer) {
            self.latch = value;
        } else {
            self.write_chip(cycle, address, value);
        }
        self.apply(memory);
    }

    fn ppu_write(&mut self, memory: &mut CartridgeMemory, address: u16, value: u8) {
        if !self.chr_rom && !self.chr_protect {
            self.banks.write_chr(address, value, memory.chr_ram_mut());
        }
    }

    fn rom_windows(&self, memory: &CartridgeMemory) -> [usize; 4] {
        if self.reads_pad() {
            return [super::NO_ROM_WINDOW; 4];
        }
        self.banks.rom_windows(memory.rom().prg_rom().len())
    }

    fn cpu_read_override(&mut self, memory: &CartridgeMemory, address: u16) -> Option<Option<u8>> {
        self.cpu_peek_override(memory, address)
    }

    fn cpu_peek_override(&self, memory: &CartridgeMemory, address: u16) -> Option<Option<u8>> {
        if !(0x6000..=0x7FFF).contains(&address) {
            return None;
        }
        if self.wram_open {
            return Some(None);
        }
        let ram = memory.prg_ram();
        Some((!ram.is_empty()).then(|| ram[usize::from(address & 0x1FFF) % ram.len()]))
    }

    fn try_read_prg(&self, memory: &CartridgeMemory, address: u16) -> Option<u8> {
        if let Some(value) = self.cpu_peek_override(memory, address) {
            return value;
        }
        // `mapper637.cpp` `readPad`: A1-A0 from the pads.
        let address = if address >= 0x8000 && self.reads_pad() {
            (address & !0x03) | self.pad
        } else {
            address
        };
        self.banks
            .read_prg(address, memory.rom().prg_rom(), memory.prg_ram())
    }
}
