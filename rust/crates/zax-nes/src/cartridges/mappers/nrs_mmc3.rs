//! Lot NES20DB step 8: the MMC3 multicarts NintendulatorNRS builds on its `MMC3` helper
//! (`Hardware/h_MMC3.cpp`, read, not copied). The chip is this build's [`Mmc3`], unchanged; each
//! kind's `sync` turns its bank registers and the board's own into windows, in the reference's
//! vocabulary ([`NrsMmc3::sync_prg`] is `MMC3::syncPRG(AND, OR)`, [`NrsMmc3::prg_bank`] its
//! `getPRGBank` with the kind's override).
//!
//! Every kind here is the reference's `MMC3Type::AX5202P` unless it says otherwise: its work RAM
//! ignores `$A001` and is always readable and writable, and a write to `$6000-$7FFF` reaches both
//! the RAM and the board (`wramWrite_MMC3`'s callback). The DIP switches are all off.

use super::{Mapper, Mmc3};
use crate::cartridges::{BankWindows, CartridgeMemory, ChrFetch, ChrView};
use crate::state::{InvalidState, StateReader, StateWriter};

/// What `$8000-$FFFF` reads answer besides ROM.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Pad {
    #[default]
    None,
    /// The DIP switches over the whole window (`trapCartRead`).
    Dip,
}

/// An `MMC3` multicart of NintendulatorNRS.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NrsMmc3 {
    mmc3: Mmc3,
    mapper: u16,
    /// The NES 2.0 submapper, 0 on an iNES 1.0 header.
    sub: u8,
    /// The DIP switches (`ROM->dipValue`), all off.
    dip: u8,
    /// The board's registers.
    reg: [u16; 8],
    /// A write cursor (`mapper373.cpp` `index`).
    index: u8,
    /// Whether the image has CHR-ROM.
    chr_rom: bool,
    /// Derived by [`NrsMmc3::sync`]: the four 8 KiB PRG banks, the bank at `$6000` when it is
    /// ROM, the eight 1 KiB CHR banks, the `$8000-$FFFF` reads.
    prg: [i32; 4],
    rom_6000: Option<i32>,
    chr: [i32; 8],
    pad: Pad,
}

impl NrsMmc3 {
    pub(crate) fn new(memory: &CartridgeMemory, mapper: i32) -> Self {
        let header = memory.rom().header();
        let mut board = Self {
            mmc3: Mmc3::new(memory, mapper),
            mapper: u16::try_from(mapper).unwrap_or(0),
            sub: if header.is_nes20 {
                u8::try_from(header.submapper & 0x0F).unwrap_or(0)
            } else {
                0
            },
            dip: 0,
            reg: [0; 8],
            index: 0,
            chr_rom: !memory.rom().chr_rom().is_empty(),
            prg: [0; 4],
            rom_6000: None,
            chr: [0; 8],
            pad: Pad::None,
        };
        board.power_on_registers();
        board.refresh();
        board
    }

    /// Each kind's `reset(RESET_HARD)`.
    fn power_on_registers(&mut self) {
        self.reg = [0; 8];
        self.index = 0;
        match self.mapper {
            // `mapper373.cpp`.
            373 => self.reg[2] = 0x0F,
            // `mapper376.cpp`, submapper 1.
            376 if self.sub == 1 => self.reg[0] = 0x80,
            _ => {}
        }
    }

    /// `MMC3::getPRGBank`.
    fn mmc3_prg(&self, bank: usize) -> i32 {
        let mut bank = bank;
        if self.mmc3.select() & 0x40 != 0 && bank & 1 == 0 {
            bank ^= 2;
        }
        if bank & 2 != 0 {
            0xFE | i32::try_from(bank & 1).unwrap_or(0)
        } else {
            i32::from(self.mmc3.bank_register(6 | (bank & 1)))
        }
    }

    /// `MMC3::getCHRBank`.
    fn mmc3_chr(&self, bank: usize) -> i32 {
        let mut bank = bank;
        if self.mmc3.select() & 0x80 != 0 {
            bank ^= 4;
        }
        if bank & 4 != 0 {
            i32::from(self.mmc3.bank_register(bank - 2))
        } else {
            (i32::from(self.mmc3.bank_register(bank >> 1)) & !1) | i32::try_from(bank & 1).unwrap_or(0)
        }
    }

    /// Each kind's `getPRGBank` (the chip's when the kind has none).
    fn prg_bank(&self, bank: usize) -> i32 {
        let r = self.reg.map(i32::from);
        let b = i32::try_from(bank).unwrap_or(0);
        // `bank & 1` through the chip, the rest from the window number under `mask`.
        let gnrom = |mask: i32| (self.mmc3_prg(bank & 1) & !mask) | (b & mask);
        match self.mapper {
            // `mapper367.cpp`, submapper 1.
            367 if self.sub == 1 => {
                if r[0] & 3 == 3 {
                    (self.mmc3_prg(bank) & !0x0C) | ((r[0] >> 2) & 0x0C)
                } else if r[0] & 1 != 0 && self.dip != 0 {
                    self.mmc3_prg(bank) & !4
                } else {
                    self.mmc3_prg(bank)
                }
            }
            373 if r[2] & 0x20 != 0 => gnrom(3),
            391 if r[0] & 0x20 != 0 => gnrom(if r[0] & 0x04 != 0 { 3 } else { 1 }),
            430 if r[0] & 0x08 != 0 => gnrom(3),
            441 if r[0] & 0x04 != 0 => {
                let mask = if r[0] & 0x20 != 0 || self.sub != 3 { 3 } else { 1 };
                let from = if self.sub == 2 { 0 } else { bank & 1 };
                (self.mmc3_prg(from) & !mask) | (b & mask)
            }
            443 | 444 if r[0] & 0x04 != 0 => gnrom(if r[0] & 0x08 != 0 { 1 } else { 3 }),
            _ => self.mmc3_prg(bank),
        }
    }

    /// `MMC3::syncPRG(AND, OR)`.
    fn sync_prg(&mut self, and: i32, or: i32) {
        for slot in 0..4 {
            self.prg[slot] = (self.prg_bank(slot) & and) | or;
        }
    }

    /// `MMC3::syncCHR(AND, OR)`.
    fn sync_chr(&mut self, and: i32, or: i32) {
        for slot in 0..8 {
            self.chr[slot] = (self.mmc3_chr(slot) & and) | or;
        }
    }

    fn prg16(&mut self, slot: usize, bank: i32) {
        self.prg[slot] = bank << 1;
        self.prg[slot + 1] = (bank << 1) | 1;
    }

    fn prg32(&mut self, bank: i32) {
        for slot in 0..4 {
            self.prg[slot] = (bank << 2) | i32::try_from(slot).unwrap_or(0);
        }
    }

    /// `SetCHR_RAM8(0, bank)`: the CHR-RAM's 8 KiB bank on an image without CHR-ROM (an image
    /// with both keeps the ROM here, the CHR memory being one: FIDELITY-LEADS NS17).
    fn chr_ram8(&mut self, bank: i32) {
        for slot in 0..8 {
            self.chr[slot] = (bank << 3) | i32::try_from(slot).unwrap_or(0);
        }
    }

    /// Each kind's `sync`.
    #[allow(clippy::too_many_lines)] // One arm per kind, as the reference has one file each.
    fn sync(&mut self) {
        self.rom_6000 = None;
        self.pad = Pad::None;
        let r = self.reg.map(i32::from);
        let sub = self.sub;
        match self.mapper {
            // `mapper321.cpp`.
            321 => {
                if r[0] & 0x08 != 0 {
                    self.prg32((r[0] & 4) | ((r[0] >> 4) & 3));
                } else {
                    self.sync_prg(0x0F, (r[0] << 2) & !0x0F);
                }
                self.sync_chr(0x7F, (r[0] << 5) & !0x7F);
            }
            // `mapper364.cpp`.
            364 => {
                let (pa, ca) = if r[0] & 0x20 != 0 { (0x0F, 0x7F) } else { (0x1F, 0xFF) };
                let po = if r[0] & 0x40 != 0 { 0x020 } else { 0 };
                let co = if r[0] & 0x10 != 0 { 0x100 } else { 0 };
                self.sync_prg(pa, po & !pa);
                self.sync_chr(ca, co & !ca);
            }
            // `mapper367.cpp`.
            367 => {
                let (pa, ca) = if r[0] & 2 != 0 { (0x0F, 0x7F) } else { (0x1F, 0xFF) };
                self.sync_prg(pa, (r[0] << 4) & !pa);
                self.sync_chr(ca, (r[0] << 7) & !ca);
            }
            // `mapper373.cpp`.
            373 => {
                let pa = !r[3] & 0x3F;
                let ca = 0xFF >> (!r[2] & 0xF);
                self.sync_prg(pa, r[1] | ((r[2] << 2) & 0x300));
                self.sync_chr(ca, r[0] | ((r[2] << 4) & 0xF00));
            }
            // `mapper376.cpp`: two layouts, by submapper.
            376 => {
                let (prg, nrom) = if sub == 1 {
                    (
                        (r[0] & 0x07) | ((r[1] << 3) & 0x08) | ((r[0] >> 2) & 0x10),
                        r[0] & 0x80 == 0,
                    )
                } else {
                    (
                        (r[0] & 0x07) | ((r[0] >> 3) & 0x08) | ((r[1] << 4) & 0x10),
                        r[0] & 0x80 != 0,
                    )
                };
                if nrom {
                    if r[0] & 0x20 != 0 {
                        self.prg32(prg >> 1);
                    } else {
                        self.prg16(0, prg);
                        self.prg16(2, prg);
                    }
                } else {
                    self.sync_prg(0x0F, (prg << 1) & !0x0F);
                }
                if sub == 1 {
                    self.sync_chr(0xFF, (r[0] << 2) & 0x100);
                } else {
                    self.sync_chr(0x7F, ((r[0] << 1) & 0x80) | ((r[1] << 8) & 0x100));
                }
            }
            // `mapper383.cpp`: `reg[0]` A15, `reg[1]` A16, `reg[2]` A17-A18.
            383 => {
                let (a15, a16, high) = (r[0], r[1], r[2]);
                if high == 0x00 {
                    let and = if a16 != 0 { 0x07 } else { 0x03 };
                    let or = if a16 != 0 { a16 } else { a15 | a16 } | high;
                    self.sync_prg(and, or);
                } else if high == 0x30 {
                    self.rom_6000 = Some((self.mmc3_prg(3) & 0xB) | high);
                    self.prg = [
                        (self.mmc3_prg(2) & 0xF) | high,
                        (self.mmc3_prg(3) & 0xF) | high,
                        (self.mmc3_prg(0) & 0xF) | high,
                        (self.mmc3_prg(1) & 0xF) | high,
                    ];
                } else {
                    self.sync_prg(0x0F, high);
                }
                self.sync_chr(0x7F, high << 3);
            }
            // `mapper391.cpp`.
            391 => {
                let pa = if r[0] & 0x08 != 0 { 0x0F } else { 0x1F };
                let ca = if r[0] & 0x40 != 0 { 0x7F } else { 0xFF };
                self.sync_prg(pa, ((r[0] << 4) & 0x30) & !pa);
                self.sync_chr(ca, (((r[0] << 3) & 0x080) | (r[0] & 0x100)) & !ca);
            }
            // `mapper392.cpp`: `syncLarge` on submapper 1, `syncSmall` otherwise.
            392 => {
                if r[0] & 0x10 != 0 {
                    if sub == 1 {
                        let and = if r[0] == 0x16 { 0x1F } else { 0x0F };
                        let or = if r[0] == 0x17 { 0x80 } else { (r[0] << 4) & 0x70 };
                        self.sync_prg(and, or);
                    } else {
                        self.sync_prg(0x0F, r[0] << 4);
                    }
                    self.sync_chr(0x7F, r[0] << 7);
                } else {
                    self.prg32(if sub == 1 { 0x24 } else { 0x20 });
                    self.chr_ram8(0);
                }
            }
            // `mapper430.cpp`.
            430 => {
                self.sync_prg(0x0F, r[0] << 4);
                if r[0] & 4 != 0 {
                    self.sync_chr(0x7F, (r[0] << 6) & 0x180);
                } else {
                    self.sync_chr(0xFF, (r[0] << 6) & 0x100);
                }
            }
            // `mapper441.cpp`.
            441 => {
                let pa = if r[0] & 0x08 != 0 { 0x0F } else { 0x1F };
                let ca = if r[0] & 0x40 != 0 { 0x7F } else { 0xFF };
                self.sync_prg(pa, ((r[0] << 4) & 0x30) & !pa);
                self.sync_chr(ca, ((r[0] << 3) & 0x180) & !ca);
            }
            // `mapper443.cpp`.
            443 => {
                self.sync_prg(0x0F, (((r[0] << 4) & 0x20) | (r[0] & 0x10)) & !0x0F);
                self.sync_chr(0xFF, (r[0] << 8) & !0xFF);
                if r[0] & 0x04 == 0 && r[0] & 0x08 != 0 {
                    self.pad = Pad::Dip;
                }
            }
            // `mapper444.cpp`.
            444 => {
                let a17_mmc3 = sub & 1 != 0;
                let a18_d4 = sub & 2 != 0;
                let pa = if sub & 4 != 0 && r[0] & 0x02 != 0 { 0x1F } else { 0x0F };
                let ca = if a17_mmc3 { 0xFF } else { 0x7F };
                let co = ((r[0] << 7) & if a17_mmc3 { 0 } else { 0x080 })
                    | ((r[0] << if a18_d4 { 4 } else { 7 }) & 0x100);
                self.sync_prg(pa, (r[0] << 4) & !pa);
                self.sync_chr(ca, co);
                if r[0] & 0x04 == 0 && r[0] & 0x08 != 0 {
                    self.pad = Pad::Dip;
                }
            }
            _ => {
                self.sync_prg(0xFF, 0);
                self.sync_chr(0xFF, 0);
            }
        }
    }

    /// Recomputes the windows.
    fn refresh(&mut self) {
        self.sync();
        let (prg, chr) = (self.prg, self.chr);
        if let Some(banks) = self.mmc3.banks_mut() {
            for (slot, bank) in prg.iter().enumerate() {
                banks.map_prg_8k(slot, *bank);
            }
            for (slot, bank) in chr.iter().enumerate() {
                banks.map_chr_1k(slot, *bank);
            }
        }
    }

    /// The board's `$6000-$7FFF` write callback (`writeReg` handed to `MMC3::load`).
    fn write_wram_register(&mut self, address: u16, value: u8) {
        let v = u16::from(value);
        let low = address & 0xFF;
        match self.mapper {
            321 | 364 => self.reg[0] = v,
            367 => self.reg[0] = low,
            373 => {
                if self.reg[3] & 0x40 == 0 {
                    self.reg[usize::from(self.index & 3)] = v;
                    self.index = self.index.wrapping_add(1);
                }
            }
            376 => self.reg[usize::from(address & 3)] = v,
            391 => {
                if self.reg[0] & 0x80 == 0 {
                    self.reg[0] = v | (address & 0x100);
                }
            }
            392 => {
                if self.reg[0] & 0x10 == 0 {
                    self.reg[0] = v;
                }
            }
            430 | 443 | 444 => self.reg[0] = low,
            441 => {
                if self.reg[0] & 0x80 == 0 {
                    self.reg[0] = if self.sub == 1 || self.sub == 3 {
                        (v & !4) | (address & 4)
                    } else {
                        v
                    };
                }
            }
            _ => {}
        }
    }

    /// The `$6000-$7FFF` reads a kind answers itself (`readWRAM` handed to `MMC3::load`).
    fn read_wram(&self, address: u16) -> Option<Option<u8>> {
        match self.mapper {
            // `mapper376.cpp` `readPad`: A1 set the DIP switches, else open bus.
            376 => Some((address & 2 == 2).then_some(self.dip)),
            _ => None,
        }
    }

    /// `mapper383.cpp` `readLatch`: in its first mode a read of `$8000-$BFFF` latches A16 from the
    /// chip's bank of the window read.
    fn read_latch_383(&mut self, address: u16) {
        if self.mapper == 383 && self.reg[2] == 0 && (0x8000..=0xBFFF).contains(&address) {
            let window = if address & 0x2000 != 0 { 1 } else { 0 };
            self.reg[1] = u16::try_from(self.mmc3_prg(window) & 0x08).unwrap_or(0);
            self.refresh();
        }
    }
}

impl Mapper for NrsMmc3 {
    fn mapper_number(&self) -> i32 {
        i32::from(self.mapper)
    }

    fn banks(&self) -> Option<&BankWindows> {
        self.mmc3.banks()
    }

    fn banks_mut(&mut self) -> Option<&mut BankWindows> {
        self.mmc3.banks_mut()
    }

    fn save_registers(&self, writer: &mut StateWriter) {
        self.mmc3.save_registers(writer);
        for value in self.reg {
            writer.write_u16(value);
        }
        writer.write_u8(self.index);
    }

    fn load_registers(&mut self, reader: &mut StateReader) -> Result<(), InvalidState> {
        self.mmc3.load_registers(reader)?;
        for value in &mut self.reg {
            *value = reader.read_u16()?;
        }
        self.index = reader.read_u8()?;
        self.refresh();
        Ok(())
    }

    fn reset(&mut self, memory: &mut CartridgeMemory) {
        self.mmc3.reset(memory);
        self.power_on_registers();
        self.refresh();
    }

    fn irq_asserted(&self) -> bool {
        self.mmc3.irq_asserted()
    }

    /// `MMC3Type::AX5202P`: the work RAM is always on.
    fn prg_ram_enabled(&self) -> bool {
        self.rom_6000.is_none() && self.read_wram_is_plain()
    }

    fn prg_ram_writable(&self) -> bool {
        true
    }

    /// `wramWrite_MMC3`: the RAM, then the board's callback.
    fn intercept_cpu_write(
        &mut self,
        memory: &mut CartridgeMemory,
        address: u16,
        value: u8,
    ) -> bool {
        if !(0x6000..=0x7FFF).contains(&address) {
            return false;
        }
        let ram = memory.prg_ram_mut();
        if !ram.is_empty() {
            let len = ram.len();
            ram[usize::from(address - 0x6000) % len] = value;
        }
        self.write_wram_register(address, value);
        self.refresh();
        true
    }

    fn write_register(&mut self, memory: &mut CartridgeMemory, address: u16, value: u8) {
        if address < 0x8000 {
            return;
        }
        // `mapper383.cpp` `writePAL`: A8 set also latches A15 (from A13) and A17-A18 (A4-A5).
        if self.mapper == 383 && address & 0x100 != 0 {
            self.reg[0] = if address & 0x2000 != 0 { 0x04 } else { 0 };
            self.reg[2] = address & 0x30;
        }
        self.mmc3.write_register(memory, address, value);
        self.refresh();
    }

    fn rom_windows(&self, memory: &CartridgeMemory) -> [usize; 4] {
        if self.pad != Pad::None || self.mapper == 383 {
            return [super::NO_ROM_WINDOW; 4];
        }
        self.mmc3
            .banks()
            .map_or([super::NO_ROM_WINDOW; 4], |banks| {
                banks.rom_windows(memory.rom().prg_rom().len())
            })
    }

    fn cpu_read_override(&mut self, memory: &CartridgeMemory, address: u16) -> Option<Option<u8>> {
        let value = self.cpu_peek_override(memory, address);
        self.read_latch_383(address);
        value
    }

    fn cpu_peek_override(&self, _memory: &CartridgeMemory, address: u16) -> Option<Option<u8>> {
        if (0x6000..=0x7FFF).contains(&address) {
            return self.read_wram(address);
        }
        None
    }

    fn try_read_prg(&self, memory: &CartridgeMemory, address: u16) -> Option<u8> {
        if address >= 0x8000 && self.pad == Pad::Dip {
            return Some(self.dip);
        }
        if (0x6000..=0x7FFF).contains(&address) {
            if let Some(bank) = self.rom_6000 {
                let rom = memory.rom().prg_rom();
                let count = i32::try_from(rom.len() / 0x2000).unwrap_or(1).max(1);
                let offset = usize::try_from(bank.rem_euclid(count)).unwrap_or(0) * 0x2000;
                return rom.get(offset + usize::from(address & 0x1FFF)).copied();
            }
            if let Some(value) = self.read_wram(address) {
                return value;
            }
        }
        self.mmc3.try_read_prg(memory, address)
    }

    fn chr_view<'m>(&self, _memory: &'m CartridgeMemory) -> Option<ChrView<'m>> {
        None
    }

    fn chr_peek_view<'m>(&self, memory: &'m CartridgeMemory) -> Option<ChrView<'m>> {
        self.mmc3.chr_peek_view(memory)
    }

    fn ppu_peek(&self, memory: &CartridgeMemory, address: u16, fetch: ChrFetch) -> u8 {
        self.mmc3.ppu_peek(memory, address, fetch)
    }

    fn ppu_write(&mut self, memory: &mut CartridgeMemory, address: u16, value: u8) {
        if !self.chr_rom {
            self.mmc3.ppu_write(memory, address, value);
        }
    }

    fn on_ppu_address_bus(&mut self, memory: &mut CartridgeMemory, address: u16, clock: i64) {
        self.mmc3.on_ppu_address_bus(memory, address, clock);
    }

    fn nametable_page(&self, table: i32) -> i32 {
        self.mmc3.nametable_page(table)
    }

    fn ppu_irq_horizon(&self) -> Option<i64> {
        self.mmc3.ppu_irq_horizon()
    }
}

impl NrsMmc3 {
    /// Whether `$6000-$7FFF` reads the work RAM plainly.
    const fn read_wram_is_plain(&self) -> bool {
        !matches!(self.mapper, 376)
    }
}
