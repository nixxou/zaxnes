//! NES20DB lot 10b: Bit Corp's Bit-79 (Taiwan, 1989), a keyboard computer that plugs between the
//! console and a cartridge, after NintendulatorNRS's `plugThruDevice_Bit79.cpp` (read, not
//! copied; the BIOS's own ports in `docs/review/BIT79-NOTES.md`).
//!
//! Its 20 KiB BIOS is 16 KiB of BASIC at `$C000-$FFFF` and a 4 KiB font, the CHR at
//! `$0000-$1FFF` (4 KiB twice). The machine has 8 KiB of RAM at `$0000-$1FFF` in place of the
//! console's mirrored 2 KiB (written to both, read from its own), a printer port (`$3000` data,
//! `$3C00` control, busy on `$4017` D2, ready after one read) and a mode register at `$3800`: D0
//! the nametable arrangement (horizontal when set), D1 hands everything to the cartridge until a
//! power cycle. `$3000-$3FFF` writes never reach the PPU's mirrors while the BIOS runs.
//!
//! This build runs the machine alone (BASIC, its keyboard and tape): the cartridge slot behind it
//! is empty, so `$8000-$BFFF` and, after D1, the whole cartridge space are the open bus. The
//! RAM, the registers and `$4017` are the bus's, on [`crate::cartridges::Bit79Kind`]'s path
//! alone, so no other game's path holds a test for them.
//!
//! The image is the BIOS under a NES 2.0 header ([`package`]); [`is_bios`] knows it by its PRG.

use super::Mapper;
use crate::cartridges::{CartridgeMemory, ChrFetch};
use crate::state::{InvalidState, StateReader, StateWriter};
use crate::NametableMirroring;

/// The CRC-32 of the BIOS's 16 KiB of code (`BIT79.BIN`, CRC 37568BAF over its 20 KiB).
pub const BIOS_PRG_CRC: u32 = 0x465B_41CD;
/// The size of `BIT79.BIN`.
pub const BIOS_SIZE: usize = 20 * 1024;

/// Whether `memory` holds the Bit-79's BIOS as [`package`] builds it.
pub(crate) fn is_bios(memory: &CartridgeMemory) -> bool {
    let prg = memory.rom().prg_rom();
    prg.len() == 0x4000
        && memory.rom().chr_rom().len() == 0x2000
        && crate::builtin_patches::crc32(prg) == BIOS_PRG_CRC
}

/// `BIT79.BIN` as a NES 2.0 image: mapper 0, the 16 KiB of code as PRG, the 4 KiB font twice as
/// 8 KiB of CHR, vertical arrangement (the register's power-on value).
///
/// # Errors
///
/// A message when `bios` is not the 20 KiB BIOS.
pub fn package(bios: &[u8]) -> Result<Vec<u8>, String> {
    if bios.len() != BIOS_SIZE || crate::builtin_patches::crc32(&bios[..0x4000]) != BIOS_PRG_CRC {
        return Err("Not the Bit-79 BIOS (BIT79.BIN, 20 KiB, CRC 37568BAF).".to_owned());
    }
    let mut image = Vec::with_capacity(16 + 0x4000 + 0x2000);
    image.extend_from_slice(&[b'N', b'E', b'S', 0x1A, 1, 1, 0x01, 0x08, 0, 0, 0, 0, 0, 0, 0, 0]);
    image.extend_from_slice(&bios[..0x4000]);
    image.extend_from_slice(&bios[0x4000..]);
    image.extend_from_slice(&bios[0x4000..]);
    Ok(image)
}

/// The Bit-79 in front of an empty slot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bit79 {
    /// Its own 8 KiB at `$0000-$1FFF`.
    ram: Box<[u8; 0x2000]>,
    /// `$3800`.
    mode: u8,
    /// The printer has taken a byte and not yet been polled.
    printer_busy: bool,
    /// The bytes sent to the printer and not yet taken by the host.
    printer: Vec<u8>,
}

impl Bit79 {
    pub(crate) fn new(_memory: &CartridgeMemory) -> Self {
        // The header's vertical arrangement is the register's power-on value.
        Self {
            ram: Box::new([0; 0x2000]),
            mode: 0,
            printer_busy: false,
            printer: Vec::new(),
        }
    }

    /// Whether the BIOS has the machine (`$3800` D1 clear).
    #[must_use]
    pub const fn bios_mode(&self) -> bool {
        self.mode & 2 == 0
    }

    /// A CPU read of `$0000-$1FFF` while the BIOS runs.
    #[must_use]
    pub fn read_ram(&self, address: u16) -> u8 {
        self.ram[usize::from(address & 0x1FFF)]
    }

    /// A CPU write of `$0000-$1FFF` while the BIOS runs (the console's RAM takes it too).
    pub fn write_ram(&mut self, address: u16, value: u8) {
        self.ram[usize::from(address & 0x1FFF)] = value;
    }

    /// `$4017`'s D2: the printer ready, which one read makes it.
    pub fn printer_status(&mut self) -> u8 {
        let ready = if self.printer_busy { 0 } else { 0x04 };
        self.printer_busy = false;
        ready
    }

    /// A CPU write of `$3000-$3FFF` while the BIOS runs: `cpuWrite_mode`.
    pub fn write_port(&mut self, memory: &mut CartridgeMemory, address: u16, value: u8) {
        match (address >> 10) & 3 {
            0 => {
                self.printer.push(value);
                self.printer_busy = true;
            }
            2 => {
                self.mode = value;
                self.sync(memory);
            }
            // 1 is not decoded; 3 is the printer's strobe, nothing to model on paper.
            _ => {}
        }
    }

    /// The bytes printed since the last call.
    pub fn take_printer(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.printer)
    }

    fn sync(&self, memory: &mut CartridgeMemory) {
        if self.bios_mode() {
            memory.set_mirroring(if self.mode & 1 != 0 {
                NametableMirroring::Horizontal
            } else {
                NametableMirroring::Vertical
            });
        }
    }
}

impl Mapper for Bit79 {
    fn mapper_number(&self) -> i32 {
        0
    }

    fn rom_windows(&self, _memory: &CartridgeMemory) -> [usize; 4] {
        if self.bios_mode() {
            [super::NO_ROM_WINDOW, super::NO_ROM_WINDOW, 0, 0x2000]
        } else {
            [super::NO_ROM_WINDOW; 4]
        }
    }

    fn try_read_prg(&self, memory: &CartridgeMemory, address: u16) -> Option<u8> {
        (self.bios_mode() && address >= 0xC000)
            .then(|| memory.rom().prg_rom()[usize::from(address & 0x3FFF)])
    }

    fn chr_view<'m>(&self, memory: &'m CartridgeMemory) -> Option<crate::cartridges::ChrView<'m>> {
        self.bios_mode()
            .then(|| crate::cartridges::ChrView::linear(memory.rom().chr_rom()))
    }

    fn ppu_peek(&self, memory: &CartridgeMemory, address: u16, _fetch: ChrFetch) -> u8 {
        if self.bios_mode() {
            memory.rom().chr_rom()[usize::from(address & 0x1FFF)]
        } else {
            0
        }
    }

    fn ppu_write(&mut self, _memory: &mut CartridgeMemory, _address: u16, _value: u8) {}

    fn reset(&mut self, memory: &mut CartridgeMemory) {
        // A power cycle gives the machine back to the BIOS (`RESET_HARD`).
        self.mode = 0;
        self.printer_busy = false;
        self.sync(memory);
    }

    fn save_registers(&self, writer: &mut StateWriter) {
        writer.write_u8(self.mode);
        writer.write_bool(self.printer_busy);
        writer.write_raw(&self.ram[..]);
    }

    fn load_registers(&mut self, reader: &mut StateReader) -> Result<(), InvalidState> {
        self.mode = reader.read_u8()?;
        self.printer_busy = reader.read_bool()?;
        let ram = reader.read_raw(self.ram.len())?;
        self.ram.copy_from_slice(ram);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_bios_is_packaged() {
        assert!(package(&[0; 100]).is_err());
        assert!(package(&[0; BIOS_SIZE]).is_err());
    }

    #[test]
    fn the_printer_is_ready_after_one_poll() {
        let mut board = Bit79 {
            ram: Box::new([0; 0x2000]),
            mode: 0,
            printer_busy: true,
            printer: vec![b'A'],
        };
        assert_eq!(board.printer_status(), 0);
        assert_eq!(board.printer_status(), 4);
        assert_eq!(board.take_printer(), b"A");
        board.write_ram(0x1FFF, 7);
        assert_eq!(board.read_ram(0x1FFF), 7);
        assert!(board.bios_mode());
    }
}
