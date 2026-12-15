//! NES 2.0 mapper 220, submapper 1: Something Nerdy Studios' **MXM-0** "minimapper", the
//! EverDrive N8 Pro release of *House of Truth* (2022) (lot MXM).
//!
//! **Ported from nesgoemu** (`retroenv/nesgoemu`, Apache-2.0, `mxm0/mapper0220_mxm0.go`, commit
//! `20300f0c`), whose author read the release's FPGA configuration (`220.RBF`).
//!
//! 32 KiB of PRG-ROM and 24 KiB of CHR-ROM: four 4 KiB pattern banks, then `$4000-$5FFF`, one
//! KiB of attribute bytes per fine Y. A nametable fetch latches its address; the attribute fetch
//! that follows reads `$4000 + fineY * $400 + address`, whose bits 1-0 pick the pattern bank of
//! the two plane fetches and bits 7-6 (or 5-4, by `$6000`) the palette: a palette per pixel row
//! of every tile. The game alternates `$6000` every frame to mix two palettes on a CRT. The board
//! counts the PPU's reads, 170 a rendered line, to know the fine Y; a `$2005` write restarts it.
//!
//! Registers (bit 0, full decoding): `$6000` blend phase, `$6001` ROM check, `$6002` dim mode;
//! `$6010-$601F` read the palette bytes.
use super::{Mapper, NO_ROM_WINDOW};
use crate::cartridges::{BankWindows, Cartridge, CartridgeMemory, ChrFetch, ChrView};
use crate::state::{InvalidState, StateReader, StateWriter};

/// The palette bytes of phases 0 and 1 (`paletteTable`).
const PALETTES: [[u8; 16]; 2] = [
    [
        0x0F, 0x11, 0x2C, 0x3A, 0x0F, 0x18, 0x28, 0x39, 0x0F, 0x16, 0x28, 0x37, 0x0F, 0x00, 0x26,
        0x37,
    ],
    [
        0x0F, 0x11, 0x2C, 0x3B, 0x0F, 0x19, 0x29, 0x38, 0x0F, 0x17, 0x27, 0x39, 0x0F, 0x17, 0x10,
        0x39,
    ],
];
/// Phase 0's entry 1 in dim mode.
const DIM_ENTRY_1: u8 = 0x1C;
const FETCHES_PER_LINE: u8 = 170;
const ATTRIBUTE_BASE: usize = 0x4000;

/// The `MXM-0` board.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mxm0 {
    blend_phase: u8,
    dim_mode: bool,
    fetch_count: u8,
    fine_y: u8,
    name_latch: u16,
    pattern_bank: u8,
    answer_address: u16,
    answer: Option<u8>,
}

const fn is_attribute(address: u16) -> bool {
    address & 0x03C0 == 0x03C0
}

impl Mxm0 {
    /// The N8 Pro release's layout: NES 2.0 submapper 1, 32 KiB of PRG-ROM, 24 KiB of CHR-ROM.
    /// The N8 (non-Pro) and PowerPak build of the same game, 512 KiB of CHR-ROM, draws its tiles
    /// another way and is left to no board (FIDELITY-LEADS MX13).
    #[must_use]
    pub(crate) fn matches(memory: &CartridgeMemory) -> bool {
        let header = memory.rom().header();
        header.is_nes20
            && header.submapper == 1
            && memory.rom().prg_rom().len() == 0x8000
            && memory.rom().chr_rom().len() == 0x6000
    }

    pub(crate) const fn new() -> Self {
        Self {
            blend_phase: 0,
            // "The mapper also starts with $1C, because it stores the bit inverted and has no
            // reset for it."
            dim_mode: true,
            fetch_count: 0,
            fine_y: 0,
            name_latch: 0,
            pattern_bank: 0,
            answer_address: 0,
            answer: None,
        }
    }

    fn chr(memory: &CartridgeMemory, offset: usize) -> u8 {
        memory.rom().chr_rom().get(offset).copied().unwrap_or(0)
    }

    fn row_attribute(&self, memory: &CartridgeMemory) -> u8 {
        Self::chr(
            memory,
            ATTRIBUTE_BASE | (usize::from(self.fine_y) << 10) | usize::from(self.name_latch),
        )
    }

    const fn palette_attribute(&self, value: u8) -> u8 {
        let shift = if self.blend_phase == 1 { 4 } else { 6 };
        ((value >> shift) & 0x03) * 0x55
    }

    fn pattern_offset(&self, address: u16) -> usize {
        (usize::from(self.pattern_bank) << 12) | (usize::from(address) & 0x0FFF)
    }

    fn count_fetch(&mut self) {
        self.fetch_count += 1;
        if self.fetch_count == FETCHES_PER_LINE {
            self.fetch_count = 0;
            self.fine_y = (self.fine_y + 1) & 0x07;
        }
    }

    fn palette_byte(&self, address: u16) -> u8 {
        let index = usize::from(address & 0x0F);
        if self.blend_phase == 0 && self.dim_mode && index == 1 {
            return DIM_ENTRY_1;
        }
        PALETTES[usize::from(self.blend_phase & 1)][index]
    }

    fn answer_for(&self, address: u16) -> Option<u8> {
        self.answer
            .filter(|_| self.answer_address == address & 0x3FFF)
    }
}

impl Mapper for Mxm0 {
    fn mapper_number(&self) -> i32 {
        220
    }

    fn banks(&self) -> Option<&BankWindows> {
        None
    }

    fn banks_mut(&mut self) -> Option<&mut BankWindows> {
        None
    }

    fn save_registers(&self, writer: &mut StateWriter) {
        for byte in [
            self.blend_phase,
            self.fetch_count,
            self.fine_y,
            self.pattern_bank,
        ] {
            writer.write_u8(byte);
        }
        writer.write_bool(self.dim_mode);
        writer.write_u16(self.name_latch);
        writer.write_u16(self.answer_address);
        writer.write_u16(self.answer.map_or(0x100, u16::from));
    }

    fn load_registers(&mut self, reader: &mut StateReader) -> Result<(), InvalidState> {
        let mut next = self.clone();
        next.blend_phase = reader.read_u8()?;
        next.fetch_count = reader.read_u8()?;
        next.fine_y = reader.read_u8()?;
        next.pattern_bank = reader.read_u8()?;
        next.dim_mode = reader.read_bool()?;
        next.name_latch = reader.read_u16()?;
        next.answer_address = reader.read_u16()?;
        next.answer = u8::try_from(reader.read_u16()?).ok();
        if next.blend_phase > 1
            || next.pattern_bank > 3
            || next.fine_y > 7
            || next.fetch_count >= FETCHES_PER_LINE
            || next.name_latch > 0x03FF
        {
            return Err(InvalidState::corrupt(
                "MXM-0: register out of range".to_string(),
            ));
        }
        *self = next;
        Ok(())
    }

    fn prg_ram_enabled(&self) -> bool {
        false
    }

    fn rom_windows(&self, _memory: &CartridgeMemory) -> [usize; 4] {
        [NO_ROM_WINDOW; 4]
    }

    fn cpu_read_override(&mut self, memory: &CartridgeMemory, address: u16) -> Option<Option<u8>> {
        self.cpu_peek_override(memory, address)
    }

    fn cpu_peek_override(&self, memory: &CartridgeMemory, address: u16) -> Option<Option<u8>> {
        match address {
            0x6010..=0x601F => Some(Some(self.palette_byte(address))),
            0x8000..=0xFFFF => Some(
                memory
                    .rom()
                    .prg_rom()
                    .get(usize::from(address - 0x8000))
                    .copied(),
            ),
            _ => None,
        }
    }

    fn intercept_cpu_write(
        &mut self,
        _memory: &mut CartridgeMemory,
        address: u16,
        value: u8,
    ) -> bool {
        let value = value & 0x01;
        match address {
            0x6000 => self.blend_phase = value,
            0x6001 => {}
            0x6002 => self.dim_mode = value != 0,
            _ => return false,
        }
        true
    }

    /// `ObservePPURegisterWrite`: a `$2005` write restarts the row count.
    fn snoop_cpu_bus_write(&mut self, address: u16, _value: u8) {
        if address == 0x2005 {
            self.fine_y = 0x07;
            self.fetch_count = 0;
        }
    }

    /// Every PPU read counts; the pattern bank latches on the attribute fetch with the old fine Y,
    /// while the byte it returns already has the new one on a line's last fetch.
    fn on_ppu_address_bus(&mut self, memory: &mut CartridgeMemory, address: u16, _clock: i64) {
        let address = address & 0x3FFF;
        self.answer_address = address;
        self.answer = None;
        if address < 0x2000 {
            self.answer = Some(Self::chr(memory, self.pattern_offset(address)));
            self.count_fetch();
        } else if address < 0x3F00 {
            if is_attribute(address) {
                self.pattern_bank = self.row_attribute(memory) & 0x03;
                self.count_fetch();
                self.answer = Some(self.palette_attribute(self.row_attribute(memory)));
            } else {
                self.name_latch = address & 0x03FF;
                self.count_fetch();
            }
        }
    }

    fn nametable_page(&self, _table: i32) -> i32 {
        Cartridge::SERVED_BY_CARTRIDGE
    }

    fn read_nametable(&self, _memory: &CartridgeMemory, address: u16) -> u8 {
        self.answer_for(address).unwrap_or(0)
    }

    /// Vertical mirroring in console VRAM; the attribute bytes are the board's.
    fn read_nametable_from_vram(&self, memory: &CartridgeMemory, address: u16, vram: &[u8]) -> u8 {
        if is_attribute(address) {
            return self
                .answer_for(address)
                .unwrap_or_else(|| self.palette_attribute(self.row_attribute(memory)));
        }
        vram.get(usize::from(address & 0x07FF))
            .copied()
            .unwrap_or(0)
    }

    /// "The logic disables console memory" for the attribute bytes: those writes are lost.
    fn nametable_write_offset(&self, address: u16) -> Option<usize> {
        (!is_attribute(address)).then_some(usize::from(address & 0x07FF))
    }

    fn chr_view<'m>(&self, _memory: &'m CartridgeMemory) -> Option<ChrView<'m>> {
        None
    }

    fn chr_peek_view<'m>(&self, _memory: &'m CartridgeMemory) -> Option<ChrView<'m>> {
        None
    }

    fn ppu_peek(&self, memory: &CartridgeMemory, address: u16, _fetch: ChrFetch) -> u8 {
        self.answer_for(address)
            .unwrap_or_else(|| Self::chr(memory, self.pattern_offset(address)))
    }

    fn ppu_write(&mut self, _memory: &mut CartridgeMemory, _address: u16, _value: u8) {}
}
