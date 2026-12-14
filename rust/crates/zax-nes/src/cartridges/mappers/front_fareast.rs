//! The Front Fareast copiers' file formats, mappers **6, 8 and 17** as one board (lot NES20DB
//! step 2).
//!
//! A `.nes` image of these numbers is a game as the Magic Card 1M/2M/4M or the Super Magic Card
//! ran it: the copier's own registers at `$42FC-$451B`, its PRG and CHR in DRAM, its IRQ. The
//! board follows NintendulatorNRS `mapper006.cpp` — the emulator of the NES 2.0 header database's
//! author, which is also nesdev's reference for the numbers — rather than Mesen2's
//! `FrontFareast.h`, which this build used before and which knows only the 1M copier's mode 1:
//!
//! * **NES 2.0 mapper 6's submapper is the copier's start mode** (`mc1Mode = submapper << 5`),
//!   the eight 1M modes below. An iNES 1.0 6 is mode 1, which is Mesen2's one mode; mapper 8 is
//!   6.4. The database files 343 images under 6 with submappers 0-7, 217 of them 6.1; a 6.2 image
//!   (UNROM, the last 16 KiB fixed at page 15) froze on Mesen2's mode 1, which fixes page 7.
//! * `$42FC-$42FF` set the 1M mode, its mirroring (A0, and D4) and whether `$8000-$FFFF` writes
//!   go to the latch (A1) or to the PRG DRAM; `$43FC-$43FF` the 2M/4M mode and the latch;
//!   `$4500` the Super Magic Card's CHR and mirroring mode; `$4501-$4503` its IRQ counter;
//!   `$4504-$4507` and `$4510-$451B` its 8 KiB PRG and 1 KiB CHR pages; `$4024`/`$4025` the
//!   Disk System timer the 1M and 2M games pace their frames with.
//! * `$5000-$5FFF` is the copier's 4 KiB scratch RAM.
//!
//! **What is not here**: the copier's BIOS (`smc5000`) itself. Its entry at `$5000`, the one
//! thing a Magic Card trainer needs, is `JSR $7003`, `JMP ($FFFC)`: lot 10e runs a Magic Card
//! image's trainer that way at power-on ([`Mapper::boot_program`], the stub the copier loaders
//! already use), so that it sets the copier's modes before the game's reset (*Kyonshies 2*,
//! Kyonshies 2's Game Doctor conversion under mapper 6, which NintendulatorNRS starts at
//! `$5000`). Not here either: the Super Magic Card's NMI redirection into that BIOS, its
//! trainers entered at their own address, and the copier's write to `$4017` at reset, which the
//! board cannot make. `docs/review/FIDELITY-LEADS.md` lists them.
//!
//! **CHR-ROM images stay CHR-ROM.** NintendulatorNRS copies a CHR-ROM into CHR-RAM, since the
//! copier only has RAM; a dumped commercial game never writes its patterns, so reading the ROM is
//! the same picture, and it keeps the size of every savestate of these games. A CHR-RAM image has
//! the copier's write protection and its CHR-RAM nametables.
//!
//! **Savestates written by the old board load**: their register block (Mesen2's layout, from
//! `IrqLatch`) has no marker, and [`FrontFareast::load_legacy`] rebuilds the copier's registers
//! from it; the bank windows, saved first, are the ones the game was on.

use std::collections::BTreeMap;

use super::{windows_for, Mapper};
use crate::cartridges::{BankWindows, Cartridge, CartridgeMemory};
use crate::state::{InvalidState, StateReader, StateWriter};
use crate::NametableMirroring;

/// The first four bytes of this board's register block, which the old layout never starts with
/// (its first two bytes were a PRG page and the next one).
const STATE_MARKER: u32 = 0x3145_4646;

/// One of the three formats.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FrontFareast {
    banks: BankWindows,
    /// The header's number, 6, 8, 12 (the Magic Card 4M, 12.1) or 17.
    number: i32,
    /// `$42FC-$42FF`: D5-D7 the 1M mode, D4 and A0 the mirroring, A1 the latch enable.
    mc1: u8,
    /// `$43FC-$43FF`: A0 clear selects the 2M/4M PRG mode, A1 shifts the page registers.
    mc2: u8,
    /// `$4500`: D0 the Super Magic Card CHR mode, D1 CIRAM nametables, D2 1 KiB CHR, D3 the IRQ
    /// counter on PPU A12.
    smc: u8,
    latch: u8,
    lock_chr: bool,
    prg: [u8; 4],
    chr: [u8; 12],
    mmc4: [u8; 2],
    smc_irq: bool,
    smc_counter: u16,
    previous_ppu_address: u16,
    fds_io: u8,
    fds_counter: i16,
    irq: bool,
    /// The legacy state names no mirroring bits: taken from the memory at the next update.
    mirroring_unknown: bool,
    /// The PRG DRAM bytes the game wrote, by PRG-ROM offset: the original byte and the one
    /// written. The writes go into the PRG-ROM itself, so that reads stay on the fast path; this
    /// is what a savestate carries and what a power-on puts back.
    dram: BTreeMap<u32, (u8, u8)>,
    /// After a savestate load, the writes of the session it replaced, to undo before the loaded
    /// ones are applied (at the next CPU cycle, the first hook with the memory).
    dram_restore: Option<BTreeMap<u32, (u8, u8)>>,
    scratch: Box<[u8; 0x1000]>,
    has_chr_rom: bool,
    chr_ram_len: usize,
}

impl FrontFareast {
    pub(crate) fn new(memory: &CartridgeMemory, number: i32) -> Self {
        let mut board = Self {
            banks: windows_for(memory),
            number,
            mc1: 0,
            mc2: 0,
            smc: 0,
            latch: 0,
            lock_chr: false,
            prg: [0; 4],
            chr: [0; 12],
            mmc4: [0; 2],
            smc_irq: false,
            smc_counter: 0,
            previous_ppu_address: 0,
            fds_io: 0,
            fds_counter: 0,
            irq: false,
            mirroring_unknown: false,
            dram: BTreeMap::new(),
            dram_restore: None,
            scratch: Box::new([0; 0x1000]),
            has_chr_rom: !memory.rom().chr_rom().is_empty(),
            chr_ram_len: memory.chr_ram().len(),
        };
        board.power_on_registers(memory);
        board
    }

    /// The copier's 1M mode the image starts in: NES 2.0 6's submapper, 1 for an iNES 1.0 6, 4
    /// for mapper 8 (NintendulatorNRS's "iNES 1.0 to NES 2.0 translation").
    fn start_mode(&self, memory: &CartridgeMemory) -> u8 {
        let header = memory.rom().header();
        match self.number {
            6 if header.is_nes20 => u8::try_from(header.submapper & 0x07).unwrap_or(1),
            8 => 4,
            _ => 1,
        }
    }

    fn power_on_registers(&mut self, memory: &CartridgeMemory) {
        let vertical = memory.rom().header().mirroring == NametableMirroring::Vertical;
        self.mc1 = (self.start_mode(memory) << 5) | if vertical { 0x01 } else { 0x11 } | 0x02;
        self.lock_chr = false;
        // "4M Mode is initially set for Magic Card 4M files (mapper 12) and Super Magic Card
        // files (mapper 17)."
        self.mc2 = if matches!(self.number, 12 | 17) { 0x00 } else { 0x03 };
        self.smc = if self.number == 17 { 0x47 } else { 0x42 };
        self.latch = 0;
        // `prg8K[3 - bank] = ROM->INES_PRGSize * 2 - bank - 1`: the file's own PRG count, which
        // `load` leaves alone on a Magic Card 4M file whose CHR it moved behind the PRG.
        let prg_len = if self.number == 12 {
            crate::rom::InesHeader::try_parse(memory.rom().raw())
                .map_or(memory.rom().prg_rom().len(), |header| header.prg_rom_size)
        } else {
            memory.rom().prg_rom().len()
        };
        let pages = i32::try_from(prg_len / 0x2000).unwrap_or(4);
        for (bank, page) in self.prg.iter_mut().enumerate() {
            *page = u8::try_from((pages - 4 + i32::try_from(bank).unwrap_or(0)).rem_euclid(256))
                .unwrap_or(0);
        }
        self.chr = std::array::from_fn(|bank| if bank < 8 { u8::try_from(bank).unwrap_or(0) } else { 0 });
        self.mmc4 = [0; 2];
        self.smc_irq = false;
        self.smc_counter = 0;
        self.previous_ppu_address = 0;
        self.fds_io = 0;
        self.fds_counter = 0;
        self.irq = false;
        self.mirroring_unknown = false;
    }

    /// The 1M mode, D5-D7 of `$42FC-$42FF`.
    const fn mode(&self) -> u8 {
        self.mc1 >> 5
    }

    /// Whether CHR-RAM writes are dropped: 1M GNROM with two-screen mirroring, 1M (C)NROM, or a
    /// lock taken in modes 5-7 (`mapper006.cpp` `sync`).
    const fn chr_protected(&self) -> bool {
        (self.mc1 & 0xE1) >= 0x81 || self.lock_chr
    }

    /// Whether the nametables are CHR-RAM pages rather than CIRAM (`$4500` D1 clear), which
    /// only a CHR-RAM image can do.
    const fn chr_ram_nametables(&self) -> bool {
        self.smc & 0x02 == 0 && !self.has_chr_rom && self.chr_ram_len >= 0x0C00
    }

    /// `mapper006.cpp` `sync`: the windows and the mirroring from the registers.
    fn update(&mut self, memory: &mut CartridgeMemory) {
        if self.mc2 & 0x01 == 0 {
            for (slot, page) in self.prg.iter().enumerate() {
                self.banks.map_prg_8k(slot, i32::from(*page));
            }
        } else {
            let latch = i32::from(self.latch);
            match self.mode() {
                0 => {
                    self.banks.map_prg_16k(0, latch & 7);
                    self.banks.map_prg_16k(2, 7);
                }
                1 => {
                    self.banks.map_prg_16k(0, (latch >> 2) & 15);
                    self.banks.map_prg_16k(2, 7);
                }
                2 => {
                    self.banks.map_prg_16k(0, latch & 15);
                    self.banks.map_prg_16k(2, 15);
                }
                3 => {
                    self.banks.map_prg_16k(0, 15);
                    self.banks.map_prg_16k(2, latch & 15);
                }
                4 => self.banks.map_prg_32k((latch >> 4) & 3),
                _ => self.banks.map_prg_32k(3),
            }
        }

        if self.smc & 0x01 != 0 {
            if self.smc & 0x04 != 0 {
                for slot in 0..8 {
                    self.banks.map_chr_1k(slot, i32::from(self.chr[slot]));
                }
            } else {
                for half in 0..2 {
                    let register = self.chr[(half * 4) | usize::from(self.mmc4[half])];
                    self.banks.map_chr_4k(half * 4, i32::from(register >> 2));
                }
            }
        } else {
            let latch = i32::from(self.latch);
            let bank = match self.mode() {
                0 | 2 => 0,
                1 | 4 | 5 => latch & 3,
                3 => (latch >> 4) & 3,
                6 => latch & 1,
                _ => 3,
            };
            self.banks.map_chr_8k(bank);
        }

        if self.mirroring_unknown {
            self.mirroring_unknown = false;
            self.mc1 = (self.mc1 & !0x11)
                | match memory.mirroring() {
                    NametableMirroring::SingleScreenA => 0x00,
                    NametableMirroring::SingleScreenB => 0x10,
                    NametableMirroring::Vertical => 0x01,
                    _ => 0x11,
                };
        }
        if !self.chr_ram_nametables() {
            memory.set_mirroring(match self.mc1 & 0x11 {
                0x00 => NametableMirroring::SingleScreenA,
                0x10 => NametableMirroring::SingleScreenB,
                0x01 => NametableMirroring::Vertical,
                _ => NametableMirroring::Horizontal,
            });
        }
    }

    /// `mapper006.cpp` `clockSMCCounter`: the counter runs up while armed and raises the IRQ
    /// once it has reached `$FFFF`.
    fn clock_counter(&mut self) {
        if self.smc_irq {
            if self.smc_counter == 0xFFFF {
                self.smc_irq = false;
                self.irq = true;
            } else {
                self.smc_counter += 1;
            }
        }
    }

    /// A register write, `$4020-$5FFF`; whether the board took it.
    fn write_low(&mut self, memory: &mut CartridgeMemory, address: u16, value: u8) -> bool {
        match address {
            0x4024 => self.irq = false,
            0x4025 => {
                self.irq = false;
                if !self.smc_irq {
                    self.fds_io = value;
                    if value & 0x42 != 0 {
                        self.fds_counter = 0;
                    }
                }
            }
            0x42FC..=0x42FF => {
                self.mc1 = (value & 0xF0) | u8::try_from(address & 0x03).unwrap_or(0);
                if self.mc1 >= 0x80 {
                    self.lock_chr = false;
                }
                self.update(memory);
            }
            0x43FC..=0x43FF => {
                self.mc2 = (value & 0xF0) | u8::try_from(address & 0x03).unwrap_or(0);
                self.latch = value;
                self.update(memory);
            }
            0x4500 => {
                self.smc = value;
                self.update(memory);
            }
            0x4501 => {
                self.smc_irq = false;
                self.irq = false;
            }
            0x4502 => {
                self.smc_counter = (self.smc_counter & 0xFF00) | u16::from(value);
                self.irq = false;
            }
            0x4503 => {
                self.smc_irq = true;
                self.smc_counter = (self.smc_counter & 0x00FF) | (u16::from(value) << 8);
                self.irq = false;
            }
            0x4504..=0x4507 => {
                let page = if self.mc2 & 0x02 != 0 { value >> 2 } else { value };
                self.prg[usize::from(address & 0x03)] = page;
                self.update(memory);
            }
            0x4510..=0x451B => {
                self.chr[usize::from(address & 0x0F)] = value;
                self.update(memory);
            }
            0x5000..=0x5FFF => {
                self.scratch[usize::from(address & 0x0FFF)] = value;
                return true;
            }
            _ => return false,
        }
        // `mapper006.cpp` `writeReg`: the Super Magic Card's ports are mirrored into the scratch
        // RAM's own `$x500-$x51F`.
        if (0x4500..=0x451F).contains(&address) {
            self.scratch[usize::from(address & 0x0FFF)] = value;
        }
        true
    }

    /// Restores the old board's register block (`IrqLatch`'s, Mesen2's layout): the page and
    /// bank registers become the copier's 1M latch (6, 8) or its 4M pages (17), its counter the
    /// Super Magic Card's.
    fn load_legacy(&mut self, reader: &mut StateReader) -> Result<(), InvalidState> {
        let mut prg = [0u8; 6];
        let mut chr = [0u8; 8];
        reader.read_into(&mut prg)?;
        reader.read_into(&mut chr)?;
        let counter = reader.read_u16()?;
        let _scaler = reader.read_u16()?;
        let _reload = reader.read_u8()?;
        let enabled = reader.read_bool()?;
        let _second = reader.read_bool()?;
        let pending = reader.read_bool()?;
        let _a12_high = reader.read_bool()?;
        let _a12_low_since = reader.read_i64()?;
        match self.number {
            17 => {
                self.mc2 = 0x00;
                self.smc = 0x47;
                self.prg.copy_from_slice(&prg[..4]);
                self.chr[..8].copy_from_slice(&chr);
            }
            8 => {
                self.mc1 = (4 << 5) | 0x02;
                self.mc2 = 0x03;
                self.latch = ((prg[0] >> 2) << 4) | ((chr[0] >> 3) & 0x03);
            }
            _ => {
                self.mc1 = (1 << 5) | 0x02;
                self.mc2 = 0x03;
                self.latch = ((prg[0] >> 1) << 2) | ((chr[0] >> 3) & 0x03);
            }
        }
        self.smc_irq = enabled;
        self.smc_counter = counter;
        self.irq = pending;
        self.mirroring_unknown = true;
        Ok(())
    }
}

impl Mapper for FrontFareast {
    /// A Magic Card image's trainer (any number but 17) is called at `$7003` before the game's
    /// reset vector: the copier's BIOS at `$5000` (NintendulatorNRS `mapper006.cpp` `reset`,
    /// `SetPC(0x5000)`); a Super Magic Card one (17.0) at `$7000`.
    ///
    /// Not when `$7003` jumps out of the trainer: a Magic Card trainer's entry is its own code
    /// (49 Front Fareast images with trainers, all `$70xx`/`$71xx` or an `RTS`), while a trainer
    /// whose `$7003` is a `JMP`/`JSR` into the game's ROM is a jump table the patched game calls
    /// itself. *Famicom Yakyuu Ban*'s GoodSet image (`JMP $FEF0`) froze when it ran at power-on
    /// (grey in NintendulatorNRS too) and boots as before lot 10e without.
    fn boot_program(&self, memory: &CartridgeMemory) -> Option<super::BootProgram> {
        let trainer = memory.rom().trainer();
        let leaves_trainer = trainer.len() == 512
            && matches!(trainer[3], 0x20 | 0x4C)
            && !(0x70..=0x71).contains(&trainer[5]);
        if trainer.len() != 512 {
            return None;
        }
        if self.number == 17 {
            // A Super Magic Card trainer is entered at its own start, `$7000` on 17.0
            // (`SetPC(trainerAddr)`): *Mizushima Shinji no Daikoushien*'s [p1] image, which the
            // database names 17.0 by its trainer, sets the copier's mode there (`$42FF`) and
            // jumps to the reset vector; without it the screen stayed blank. The other
            // submappers' pages at `$5C00+` are the BIOS scratch RAM, not here.
            let header = memory.rom().header();
            return (header.submapper == 0).then(|| super::BootProgram {
                address: 0x7000,
                init: 0x7000,
                data: trainer.to_vec(),
            });
        }
        (!leaves_trainer).then(|| super::BootProgram {
            address: 0x7000,
            init: 0x7003,
            data: trainer.to_vec(),
        })
    }

    banked!();

    fn mapper_number(&self) -> i32 {
        self.number
    }

    fn save_registers(&self, writer: &mut StateWriter) {
        writer.write_u32(STATE_MARKER);
        for value in [self.mc1, self.mc2, self.smc, self.latch] {
            writer.write_u8(value);
        }
        writer.write_bool(self.lock_chr);
        writer.write_raw(&self.prg);
        writer.write_raw(&self.chr);
        writer.write_raw(&self.mmc4);
        writer.write_bool(self.smc_irq);
        writer.write_u16(self.smc_counter);
        writer.write_u16(self.previous_ppu_address);
        writer.write_u8(self.fds_io);
        writer.write_i16(self.fds_counter);
        writer.write_bool(self.irq);
        writer.write_bool(self.mirroring_unknown);
        writer.write_raw(&self.scratch[..]);
        writer.write_usize(self.dram.len());
        for (offset, (original, value)) in &self.dram {
            writer.write_u32(*offset);
            writer.write_u8(*original);
            writer.write_u8(*value);
        }
    }

    fn load_registers(&mut self, reader: &mut StateReader) -> Result<(), InvalidState> {
        let mut peek = reader.clone();
        if peek.read_u32().ok() != Some(STATE_MARKER) {
            return self.load_legacy(reader);
        }
        let _ = reader.read_u32()?;
        self.mc1 = reader.read_u8()?;
        self.mc2 = reader.read_u8()?;
        self.smc = reader.read_u8()?;
        self.latch = reader.read_u8()?;
        self.lock_chr = reader.read_bool()?;
        reader.read_into(&mut self.prg)?;
        reader.read_into(&mut self.chr)?;
        reader.read_into(&mut self.mmc4)?;
        self.smc_irq = reader.read_bool()?;
        self.smc_counter = reader.read_u16()?;
        self.previous_ppu_address = reader.read_u16()?;
        self.fds_io = reader.read_u8()?;
        self.fds_counter = reader.read_i16()?;
        self.irq = reader.read_bool()?;
        self.mirroring_unknown = reader.read_bool()?;
        reader.read_into(&mut self.scratch[..])?;
        let count = reader.read_index(0x0100_0000)?;
        let mut dram = BTreeMap::new();
        for _ in 0..count {
            let offset = reader.read_u32()?;
            let original = reader.read_u8()?;
            let value = reader.read_u8()?;
            dram.insert(offset, (original, value));
        }
        let previous = std::mem::replace(&mut self.dram, dram);
        self.dram_restore = Some(previous);
        Ok(())
    }

    fn reset(&mut self, memory: &mut CartridgeMemory) {
        let rom = memory.prg_rom_mut();
        for (offset, (original, _)) in std::mem::take(&mut self.dram) {
            if let Some(byte) = rom.get_mut(offset as usize) {
                *byte = original;
            }
        }
        self.dram_restore = None;
        self.power_on_registers(memory);
        self.scratch.fill(0);
        self.update(memory);
    }

    fn irq_asserted(&self) -> bool {
        self.irq
    }

    fn intercept_cpu_write(
        &mut self,
        memory: &mut CartridgeMemory,
        address: u16,
        value: u8,
    ) -> bool {
        address < 0x6000 && self.write_low(memory, address, value)
    }

    /// `mapper006.cpp` `writeLatch`: the latch while A1 of the last `$42FC-$42FF` write was set
    /// (the 4M page registers too when the 2M/4M shift is on), otherwise the PRG DRAM.
    fn write_register(&mut self, memory: &mut CartridgeMemory, address: u16, value: u8) {
        if address < 0x8000 {
            return;
        }
        if self.mc1 & 0x02 != 0 {
            self.latch = value;
            if self.mc2 & 0x03 != 0 {
                self.prg[usize::from((address >> 13) & 0x03)] = value >> 2;
            }
            self.update(memory);
        } else if let Some(offset) = self.banks.prg_rom_offset(address) {
            if let Some(byte) = memory.prg_rom_mut().get_mut(offset) {
                let key = u32::try_from(offset).unwrap_or(u32::MAX);
                self.dram.entry(key).or_insert((*byte, value)).1 = value;
                *byte = value;
            }
        }
    }

    fn try_read_prg(&self, memory: &CartridgeMemory, address: u16) -> Option<u8> {
        match address {
            0x4500 => Some(self.smc),
            0x5000..=0x5FFF => Some(self.scratch[usize::from(address & 0x0FFF)]),
            _ => self
                .banks
                .read_prg(address, memory.rom().prg_rom(), memory.prg_ram()),
        }
    }

    /// `mapper006.cpp` `cpuCycle`: the Disk System timer the 1M and 2M games pace their frames
    /// with, and the Super Magic Card counter unless it follows PPU A12.
    fn on_cpu_cycle(&mut self, memory: &mut CartridgeMemory) {
        if let Some(previous) = self.dram_restore.take() {
            let rom = memory.prg_rom_mut();
            for (offset, (original, _)) in previous {
                if let Some(byte) = rom.get_mut(offset as usize) {
                    *byte = original;
                }
            }
            for (offset, (_, value)) in &self.dram {
                if let Some(byte) = rom.get_mut(*offset as usize) {
                    *byte = *value;
                }
            }
        }
        self.fds_counter = self.fds_counter.wrapping_add(3);
        while self.fds_counter >= 448 && self.fds_io & 0x80 != 0 {
            self.irq = true;
            self.fds_counter -= 448;
        }
        if self.smc & 0x08 == 0 {
            self.clock_counter();
        }
    }

    /// `mapper006.cpp` `ppuCycle` (the counter on PPU A12's rise) and `readCHR_MMC4` (the
    /// MMC4-like latch of the Super Magic Card's 4 KiB mode, on fetches of tiles `$FD`/`$FE` of
    /// each pattern table's last 1 KiB).
    fn on_ppu_address_bus(&mut self, memory: &mut CartridgeMemory, address: u16, _clock: i64) {
        if self.smc & 0x08 != 0 && address & 0x1000 != 0 && self.previous_ppu_address & 0x1000 == 0 {
            self.clock_counter();
        }
        self.previous_ppu_address = address;
        if self.smc & 0x05 == 0x01 && address < 0x2000 {
            let bank = address >> 10;
            let tile = address & 0x03F8;
            if bank & 3 == 3 && (tile == 0x03D8 || tile == 0x03E8) {
                let latch = u8::try_from((address >> 4) & 2).unwrap_or(0);
                let half = usize::from((bank >> 2) & 1);
                if self.mmc4[half] != latch {
                    self.mmc4[half] = latch;
                    self.update(memory);
                }
            }
        }
    }

    /// CHR-RAM writes, dropped while protected; in modes 5-7 with one-screen mirroring a write
    /// takes or releases the lock first (`interceptCHRWrite`, *Karnov*).
    fn ppu_write(&mut self, memory: &mut CartridgeMemory, address: u16, value: u8) {
        if self.has_chr_rom {
            return;
        }
        let protected = self.chr_protected();
        if self.mc1 >= 0xA0 && self.mc1 & 0x01 == 0 {
            self.lock_chr = self.mc1 & 0x10 != 0;
        }
        if !protected {
            self.banks.write_chr(address, value, memory.chr_ram_mut());
        }
    }

    fn nametable_page(&self, _table: i32) -> i32 {
        if self.chr_ram_nametables() {
            Cartridge::SERVED_BY_CARTRIDGE
        } else {
            Cartridge::FOLLOW_MIRRORING
        }
    }

    /// `iNES_SetCHR_Auto1(bank, chr1K[bank & ~4])` for banks 8-15: each nametable is the 1 KiB
    /// CHR-RAM page of `$4518-$451B`.
    fn read_nametable(&self, memory: &CartridgeMemory, address: u16) -> u8 {
        let ram = memory.chr_ram();
        let page = usize::from(self.chr[8 + usize::from((address >> 10) & 3)]);
        ram[(page * 0x400 + usize::from(address & 0x03FF)) % ram.len()]
    }

    fn write_nametable(&mut self, memory: &mut CartridgeMemory, address: u16, value: u8) {
        let page = usize::from(self.chr[8 + usize::from((address >> 10) & 3)]);
        let ram = memory.chr_ram_mut();
        let len = ram.len();
        ram[(page * 0x400 + usize::from(address & 0x03FF)) % len] = value;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cartridges::registry;
    use crate::rom::RomImage;

    fn memory(mapper: u8, prg_16k: u8, chr_8k: u8) -> CartridgeMemory {
        let mut image =
            vec![0u8; 16 + usize::from(prg_16k) * 0x4000 + usize::from(chr_8k) * 0x2000];
        image[..4].copy_from_slice(b"NES\x1a");
        image[4] = prg_16k;
        image[5] = chr_8k;
        image[6] = mapper << 4;
        let rom = RomImage::try_load(&image, "ffe").unwrap();
        let sizes = registry::board_memory_sizes(i32::from(mapper), rom.header());
        CartridgeMemory::new(rom, sizes)
    }

    /// A savestate the old board (`IrqLatch`, Mesen2's layout) wrote loads: its PRG page and CHR
    /// bank become the 1M latch, its counter the Super Magic Card's, and nothing is left over.
    #[test]
    fn an_old_savestate_loads_as_the_1m_latch() {
        let memory = memory(6, 8, 8);
        let mut board = FrontFareast::new(&memory, 6);
        let mut writer = StateWriter::with_capacity(64);
        writer.write_raw(&[6, 7, 14, 15, 0, 0]);
        writer.write_raw(&[16, 17, 18, 19, 20, 21, 22, 23]);
        writer.write_u16(0x1234);
        writer.write_u16(0);
        writer.write_u8(0);
        writer.write_bool(true);
        writer.write_bool(true);
        writer.write_bool(false);
        writer.write_bool(false);
        writer.write_i64(0);
        let bytes = writer.into_vec();
        let mut reader = StateReader::new(&bytes, 0).unwrap();
        board.load_registers(&mut reader).unwrap();
        assert_eq!(0, reader.remaining());
        assert_eq!((1, (3 << 2) | 2), (board.mode(), board.latch));
        assert!(board.smc_irq);
        assert_eq!(0x1234, board.smc_counter);
        assert!(board.mirroring_unknown);
    }

    /// This board's own block round-trips, DRAM writes included.
    #[test]
    fn a_savestate_round_trips() {
        let memory = memory(17, 8, 0);
        let mut board = FrontFareast::new(&memory, 17);
        board.latch = 0x5A;
        board.chr[10] = 7;
        board.scratch[0x123] = 0x99;
        board.dram.insert(0x10, (1, 2));
        let mut writer = StateWriter::with_capacity(64);
        board.save_registers(&mut writer);
        let bytes = writer.into_vec();
        let mut other = FrontFareast::new(&memory, 17);
        other
            .load_registers(&mut StateReader::new(&bytes, 0).unwrap())
            .unwrap();
        assert_eq!(0x5A, other.latch);
        assert_eq!(7, other.chr[10]);
        assert_eq!(0x99, other.scratch[0x123]);
        assert_eq!(Some(&(1, 2)), other.dram.get(&0x10));
        assert!(other.dram_restore.is_some());
    }
}
