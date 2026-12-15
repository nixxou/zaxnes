//! NES 2.0 mapper 128, the MXM-1 build of *Bad Apple!! Ultimate NES Demake* for the EverDrive N8
//! Pro (lot MXM).
//!
//! **Ported from nesgoemu** (`retroenv/nesgoemu`, Apache-2.0, `mxm1/mapper0128_mxm1.go` and
//! `mapper0128_media.go`, commit `20300f0c`), whose author took the register behaviour from the
//! release ROM and its FPGA configuration (`BAD_APPLE.RBF`).
//!
//! The ROM streams `fmv/bad_apple.bin` from the SD card: each 32 KiB frame record holds the
//! patterns of the 960 tiles in nametable order, a 16-byte palette at `$3C00` and 735 PCM samples
//! at `$3C10`. A file read the board has armed (`$5097` on, `$5095` off, `$5093` = `$11`) does not
//! reach the CPU's FIFO: the EverDrive hands it to [`Mapper::file_stream`], and the board writes
//! it into one of four frame slots by its file position. The background then shows the slot
//! `$5098` selects, its palette is read through `$5099`, and an IRQ every 1131 ticks of the N8's
//! 50 MHz clock lets the game copy `$50B9`, the next sample, into `$4011`.
use super::{Mapper, NO_ROM_WINDOW};
use crate::cartridges::{BankWindows, Cartridge, CartridgeMemory, ChrFetch, ChrView};
use crate::state::{InvalidState, StateReader, StateWriter};

const PRG_BANK: usize = 0x2000;
const CHR_BANK: usize = 0x0200;
const NT_BANK: usize = 0x0400;
const DESCRIPTOR_BANK: usize = 0x0800;

const FRAME_SLOTS: u8 = 4;
const FRAME_SIZE: usize = 0x8000;
const FRAME_PALETTE: usize = 0x3C00;
const FRAME_PCM: usize = FRAME_PALETTE + 16;
const PCM_SAMPLES: usize = 735;
const WORK_SIZE: usize = FRAME_SLOTS as usize * FRAME_SIZE + 4 * NT_BANK;
const MEDIA_BLOCK: usize = 0x2000;

const READBACK: [u8; 6] = [0x8C, 0x00, 0x00, 0x00, 0x00, 0x00];
const TRANSFER_READY: u8 = 0x11;

/// The PCM IRQ in phase units: 50 MHz ticks against the NTSC CPU clock, 39 375 000 / 22 Hz.
const CPU_NUMERATOR: u64 = 39_375_000;
const CPU_DENOMINATOR: u64 = 22;
const PCM_INCREMENT: u64 = 50_000_000 * CPU_DENOMINATOR;
const PCM_PERIOD: u64 = 1131 * CPU_NUMERATOR;
const PCM_WIDTH: u64 = 300 * CPU_NUMERATOR;
const PCM_IDLE_SAMPLE: u8 = 0x20;

/// The Bad Apple board.
#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)] // One per register bit.
pub struct Mxm128 {
    work: Vec<u8>,
    prg_low: u8,
    prg_select: u8,
    prg_banks: [u8; 4],
    chr_high: u8,
    chr_select: u8,
    chr_banks: [u16; 16],
    descriptor_enabled: bool,
    descriptor_selected: u8,
    descriptor_banks: [u16; 4],
    nt_enabled: bool,
    nt_selected: u8,
    nt_banks: [u16; 4],
    name_address: u16,
    palette_cursor: u8,
    palette_slot: u8,
    slot: u8,
    pcm_cursor: u16,
    pcm_enabled: bool,
    pcm_irq: bool,
    pcm_phase: u64,
    pcm_sample: u8,
    transfer_enabled: bool,
    direct_fifo: bool,
    armed: bool,
}

const fn nametable_slot(address: u16) -> usize {
    ((address >> 10) & 0x03) as usize
}

fn set_bank_byte(bank: &mut u16, high: bool, value: u8) {
    *bank = if high {
        (*bank & 0x00FF) | (u16::from(value) << 8)
    } else {
        (*bank & 0xFF00) | u16::from(value)
    };
}

impl Mxm128 {
    /// nesgoemu's layout check: the release's 2 MiB of PRG-ROM and 256 KiB of CHR-ROM.
    #[must_use]
    pub(crate) fn matches(memory: &CartridgeMemory) -> bool {
        let header = memory.rom().header();
        header.is_nes20
            && header.submapper == 0
            && memory.rom().prg_rom().len() == 0x20_0000
            && memory.rom().chr_rom().len() == 0x4_0000
    }

    pub(crate) fn new(_memory: &CartridgeMemory) -> Self {
        let mut board = Self {
            work: vec![0; WORK_SIZE],
            prg_low: 0,
            prg_select: 0,
            prg_banks: [0; 4],
            chr_high: 0,
            chr_select: 0,
            chr_banks: [0; 16],
            descriptor_enabled: false,
            descriptor_selected: 0,
            descriptor_banks: [0; 4],
            nt_enabled: false,
            nt_selected: 0,
            nt_banks: [0; 4],
            name_address: 0,
            palette_cursor: 0,
            palette_slot: 0,
            slot: FRAME_SLOTS,
            pcm_cursor: 0,
            pcm_enabled: false,
            pcm_irq: false,
            pcm_phase: PCM_WIDTH,
            pcm_sample: PCM_IDLE_SAMPLE,
            transfer_enabled: false,
            direct_fifo: false,
            armed: false,
        };
        board.reset_registers();
        board
    }

    fn reset_registers(&mut self) {
        let work = std::mem::take(&mut self.work);
        *self = Self {
            work,
            prg_banks: [0, 1, 2, 0xFF],
            chr_banks: std::array::from_fn(|slot| u16::try_from(slot).unwrap_or(0)),
            slot: FRAME_SLOTS,
            pcm_phase: PCM_WIDTH,
            pcm_sample: PCM_IDLE_SAMPLE,
            ..self.clone_registers_cleared()
        };
        self.work.fill(0);
    }

    /// Every register at zero, `work` left empty (filled by the caller).
    fn clone_registers_cleared(&self) -> Self {
        Self {
            work: Vec::new(),
            prg_low: 0,
            prg_select: 0,
            prg_banks: [0; 4],
            chr_high: 0,
            chr_select: 0,
            chr_banks: [0; 16],
            descriptor_enabled: false,
            descriptor_selected: 0,
            descriptor_banks: [0; 4],
            nt_enabled: false,
            nt_selected: 0,
            nt_banks: [0; 4],
            name_address: 0,
            palette_cursor: 0,
            palette_slot: 0,
            slot: FRAME_SLOTS,
            pcm_cursor: 0,
            pcm_enabled: false,
            pcm_irq: false,
            pcm_phase: PCM_WIDTH,
            pcm_sample: PCM_IDLE_SAMPLE,
            transfer_enabled: false,
            direct_fifo: false,
            armed: false,
        }
    }

    fn prg_byte(memory: &CartridgeMemory, bank: usize, address: u16) -> u8 {
        let prg = memory.rom().prg_rom();
        if prg.is_empty() {
            return 0;
        }
        prg[(bank * PRG_BANK + usize::from(address) % PRG_BANK) % prg.len()]
    }

    fn read_cpu(&self, memory: &CartridgeMemory, address: u16) -> u8 {
        let banks = memory.rom().prg_rom().len() / PRG_BANK;
        if address < 0x8000 {
            return Self::prg_byte(memory, usize::from(self.prg_low), address);
        }
        let slot = usize::from(address - 0x8000) / PRG_BANK;
        let bank = if self.prg_banks[slot] == 0xFF && slot == 3 {
            banks.saturating_sub(1)
        } else {
            usize::from(self.prg_banks[slot])
        };
        Self::prg_byte(memory, bank, address)
    }

    /// `readPort`: the registers, with their side effects when `live`.
    fn read_port(&mut self, address: u16, live: bool) -> Option<u8> {
        match address {
            0x5096 => Some(TRANSFER_READY),
            0x5099 => {
                let value = self.palette_byte();
                if live {
                    self.palette_cursor = (self.palette_cursor + 1) % 16;
                    if self.palette_cursor == 0 {
                        self.palette_slot = (self.palette_slot + 1) % FRAME_SLOTS;
                    }
                }
                Some(value)
            }
            0x50B9 => Some(self.pcm_sample),
            _ => address
                .checked_sub(0x5000)
                .and_then(|offset| READBACK.get(usize::from(offset)).copied()),
        }
    }

    fn palette_byte(&self) -> u8 {
        self.work[usize::from(self.palette_slot) * FRAME_SIZE
            + FRAME_PALETTE
            + usize::from(self.palette_cursor)]
    }

    fn write_register(&mut self, address: u16, value: u8) {
        match address {
            0x5011 => self.prg_select = value & 0x03,
            0x5013 => {
                if self.prg_select == 0 {
                    self.prg_low = value;
                } else {
                    self.prg_banks[usize::from(self.prg_select) - 1] = value;
                }
            }
            0x5021 => self.chr_select = value & 0x0F,
            0x5022 => self.chr_high = value,
            0x5023 => {
                self.chr_banks[usize::from(self.chr_select)] =
                    (u16::from(self.chr_high) << 8) | u16::from(value);
            }
            0x5040 => self.descriptor_enabled = value & 0x80 != 0,
            0x5041 => self.descriptor_selected = value & 0x03,
            0x5042 | 0x5043 => set_bank_byte(
                &mut self.descriptor_banks[usize::from(self.descriptor_selected)],
                address == 0x5042,
                value,
            ),
            0x5050 => self.nt_enabled = value & 0x80 != 0,
            0x5051 => self.nt_selected = value & 0x03,
            0x5052 | 0x5053 => set_bank_byte(
                &mut self.nt_banks[usize::from(self.nt_selected)],
                address == 0x5052,
                value,
            ),
            0x5093 => {
                self.armed = self.transfer_enabled && !self.direct_fifo && value == TRANSFER_READY;
            }
            0x5095 => self.direct_fifo = value & 0x01 != 0,
            0x5097 => self.transfer_enabled = value & 0x01 != 0,
            0x5098 => {
                if self.slot != value {
                    self.slot = value;
                    self.pcm_cursor = 0;
                }
            }
            0x50B0 => {
                self.pcm_enabled = value & 0x20 != 0;
                if !self.pcm_enabled {
                    self.pcm_phase = PCM_WIDTH;
                    self.pcm_irq = false;
                }
            }
            _ => {}
        }
    }

    /// The board's nametable offset in `work`, `None` for console VRAM.
    fn nametable_offset(&self, address: u16) -> Option<usize> {
        let index = usize::from(self.nt_banks[nametable_slot(address)]) * NT_BANK
            + usize::from(address & 0x03FF);
        (self.nt_enabled && index < self.work.len()).then_some(index)
    }

    fn chr_byte(&self, memory: &CartridgeMemory, address: u16) -> u8 {
        let chr = memory.rom().chr_rom();
        if chr.is_empty() {
            return 0;
        }
        let slot = usize::from(address) / CHR_BANK;
        chr[(usize::from(self.chr_banks[slot]) * CHR_BANK + usize::from(address) % CHR_BANK)
            % chr.len()]
    }

    fn streamed_pattern(&self, address: u16) -> Option<u8> {
        (self.descriptor_enabled && self.slot < FRAME_SLOTS).then(|| {
            self.work[usize::from(self.slot) * FRAME_SIZE
                + usize::from(self.name_address & 0x03FF) * 16
                + usize::from(address & 0x0F)]
        })
    }
}

impl Mapper for Mxm128 {
    fn mapper_number(&self) -> i32 {
        128
    }

    fn banks(&self) -> Option<&BankWindows> {
        None
    }

    fn banks_mut(&mut self) -> Option<&mut BankWindows> {
        None
    }

    fn save_registers(&self, writer: &mut StateWriter) {
        writer.write_blob(&self.work);
        for byte in [
            self.prg_low,
            self.prg_select,
            self.chr_high,
            self.chr_select,
            self.descriptor_selected,
            self.nt_selected,
            self.palette_cursor,
            self.palette_slot,
            self.slot,
            self.pcm_sample,
        ] {
            writer.write_u8(byte);
        }
        writer.write_raw(&self.prg_banks);
        for word in self
            .chr_banks
            .iter()
            .chain(&self.descriptor_banks)
            .chain(&self.nt_banks)
            .chain([&self.name_address, &self.pcm_cursor])
        {
            writer.write_u16(*word);
        }
        for flag in [
            self.descriptor_enabled,
            self.nt_enabled,
            self.pcm_enabled,
            self.pcm_irq,
            self.transfer_enabled,
            self.direct_fifo,
            self.armed,
        ] {
            writer.write_bool(flag);
        }
        writer.write_u64(self.pcm_phase);
    }

    fn load_registers(&mut self, reader: &mut StateReader) -> Result<(), InvalidState> {
        let mut next = self.clone();
        next.work = reader.read_blob()?;
        if next.work.len() != WORK_SIZE {
            return Err(InvalidState::corrupt(
                "MXM-1 128: frame memory of the wrong size".to_string(),
            ));
        }
        for byte in [
            &mut next.prg_low,
            &mut next.prg_select,
            &mut next.chr_high,
            &mut next.chr_select,
            &mut next.descriptor_selected,
            &mut next.nt_selected,
            &mut next.palette_cursor,
            &mut next.palette_slot,
            &mut next.slot,
            &mut next.pcm_sample,
        ] {
            *byte = reader.read_u8()?;
        }
        reader.read_into(&mut next.prg_banks)?;
        for word in next
            .chr_banks
            .iter_mut()
            .chain(next.descriptor_banks.iter_mut())
            .chain(next.nt_banks.iter_mut())
            .chain([&mut next.name_address, &mut next.pcm_cursor])
        {
            *word = reader.read_u16()?;
        }
        for flag in [
            &mut next.descriptor_enabled,
            &mut next.nt_enabled,
            &mut next.pcm_enabled,
            &mut next.pcm_irq,
            &mut next.transfer_enabled,
            &mut next.direct_fifo,
            &mut next.armed,
        ] {
            *flag = reader.read_bool()?;
        }
        next.pcm_phase = reader.read_u64()?;
        if next.prg_select > 3
            || next.chr_select > 15
            || next.palette_cursor > 15
            || next.palette_slot >= FRAME_SLOTS
        {
            return Err(InvalidState::corrupt(
                "MXM-1 128: register out of range".to_string(),
            ));
        }
        *self = next;
        Ok(())
    }

    fn reset(&mut self, _memory: &mut CartridgeMemory) {
        self.reset_registers();
    }

    fn irq_asserted(&self) -> bool {
        self.pcm_irq
    }

    fn ppu_irq_horizon(&self) -> Option<i64> {
        None
    }

    /// `ClockCPU`: the PCM IRQ timer.
    fn on_cpu_cycle(&mut self, _memory: &mut CartridgeMemory) {
        if !self.pcm_enabled {
            return;
        }
        self.pcm_phase += PCM_INCREMENT;
        if self.pcm_phase >= PCM_PERIOD {
            self.pcm_phase -= PCM_PERIOD;
            if self.slot < FRAME_SLOTS && usize::from(self.pcm_cursor) < PCM_SAMPLES {
                self.pcm_sample = self.work[usize::from(self.slot) * FRAME_SIZE
                    + FRAME_PCM
                    + usize::from(self.pcm_cursor)];
                self.pcm_cursor += 1;
            }
        }
        self.pcm_irq = self.pcm_phase < PCM_WIDTH;
    }

    fn prg_ram_enabled(&self) -> bool {
        false
    }

    fn rom_windows(&self, _memory: &CartridgeMemory) -> [usize; 4] {
        [NO_ROM_WINDOW; 4]
    }

    fn cpu_read_override(&mut self, memory: &CartridgeMemory, address: u16) -> Option<Option<u8>> {
        match address {
            0x5000..=0x5FFF => Some(self.read_port(address, true)),
            0x6000..=0xFFFF => Some(Some(self.read_cpu(memory, address))),
            _ => None,
        }
    }

    fn cpu_peek_override(&self, memory: &CartridgeMemory, address: u16) -> Option<Option<u8>> {
        match address {
            0x5000..=0x5FFF => Some(self.clone().read_port(address, false)),
            0x6000..=0xFFFF => Some(Some(self.read_cpu(memory, address))),
            _ => None,
        }
    }

    fn intercept_cpu_write(
        &mut self,
        _memory: &mut CartridgeMemory,
        address: u16,
        value: u8,
    ) -> bool {
        if !(0x5000..=0x5FFF).contains(&address) {
            return false;
        }
        self.write_register(address, value);
        true
    }

    fn takes_file_stream(&self) -> bool {
        self.armed
    }

    /// `readMediaBlock`: an 8 KiB block into the frame slot of its file position.
    fn file_stream(&mut self, _memory: &mut CartridgeMemory, position: u64, data: &[u8]) {
        self.armed = false;
        if data.len() != MEDIA_BLOCK || position % MEDIA_BLOCK as u64 != 0 {
            return;
        }
        let ring = (FRAME_SLOTS as u64) * FRAME_SIZE as u64;
        let offset = usize::try_from(position % ring).unwrap_or(0);
        self.work[offset..offset + MEDIA_BLOCK].copy_from_slice(data);
    }

    /// The nametable reads latch the tile; an attribute read answers the palette of its
    /// descriptor. Sprite-phase and line-end garbage reads move the latch too, harmlessly: the
    /// next background name read sets it again (nesgoemu gates them by dot, MX12).
    fn on_ppu_address_bus(&mut self, _memory: &mut CartridgeMemory, address: u16, _clock: i64) {
        let address = address & 0x3FFF;
        if self.descriptor_enabled
            && (0x2000..0x3F00).contains(&address)
            && address & 0x03FF < 0x03C0
        {
            self.name_address = address;
        }
    }

    fn nametable_page(&self, _table: i32) -> i32 {
        Cartridge::SERVED_BY_CARTRIDGE
    }

    fn read_nametable(&self, _memory: &CartridgeMemory, address: u16) -> u8 {
        self.nametable_offset(address)
            .map_or(0, |index| self.work[index])
    }

    fn read_nametable_from_vram(&self, _memory: &CartridgeMemory, address: u16, vram: &[u8]) -> u8 {
        let address = address & 0x3FFF;
        if self.descriptor_enabled && address & 0x03FF >= 0x03C0 {
            let tile = usize::from(self.name_address & 0x03FF);
            let bank = usize::from(self.descriptor_banks[nametable_slot(self.name_address)]);
            let index = bank * DESCRIPTOR_BANK + tile * 2 + 1;
            if let Some(value) = self.work.get(index) {
                return (value >> 6) * 0x55;
            }
        }
        match self.nametable_offset(address) {
            Some(index) => self.work[index],
            None => vram
                .get(usize::from(address & 0x0FFF))
                .copied()
                .unwrap_or(0),
        }
    }

    fn nametable_write_offset(&self, address: u16) -> Option<usize> {
        self.nametable_offset(address)
            .is_none()
            .then_some(usize::from(address & 0x0FFF))
    }

    fn write_nametable(&mut self, _memory: &mut CartridgeMemory, address: u16, value: u8) {
        if let Some(index) = self.nametable_offset(address) {
            self.work[index] = value;
        }
    }

    fn chr_view<'m>(&self, _memory: &'m CartridgeMemory) -> Option<ChrView<'m>> {
        None
    }

    fn chr_peek_view<'m>(&self, _memory: &'m CartridgeMemory) -> Option<ChrView<'m>> {
        None
    }

    fn ppu_peek(&self, memory: &CartridgeMemory, address: u16, fetch: ChrFetch) -> u8 {
        let address = address & 0x1FFF;
        if fetch == ChrFetch::Background {
            if let Some(value) = self.streamed_pattern(address) {
                return value;
            }
        }
        self.chr_byte(memory, address)
    }

    fn ppu_write(&mut self, _memory: &mut CartridgeMemory, _address: u16, _value: u8) {}
}
