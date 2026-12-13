//! NES20DB lot 10h: iNES mapper 124, the Super Game "Mega Type III" arcade cartridge
//! (NintendulatorNRS `iNES/multi-ASIC/mapper124.cpp`, read, not copied).
//!
//! An ASIC at `$5000-$5FFF` picks one of four mappers — UNROM, AMROM, an MMC1 (an MMC1A) or an
//! MMC3 — and places it inside an outer PRG and CHR bank; the board's BIOS sits at the end of the
//! PRG-ROM (`$5000-$5FFF` always, `$6000-$7FFF` and `$8000-$FFFF` on request), CHR-RAM can take
//! the place of CHR-ROM, and **4 KiB of the cartridge's own RAM answer the console's
//! `$0000-$0FFF`**, which is why the board runs on [`crate::cartridges::CartRamKind`]'s path:
//! no other game's RAM access tests for it. `$4F0F` (and every address with `addr & $F0F` =
//! `$F0F` in `$4000-$4FFF`) reads the coin line in D7 (low while a coin drops, Kevtris's board
//! notes) and the DIP switches below it (a switch on reads 0).
//!
//! Kevtris's board notes (`Super Game Mega Type III.txt`, with the dump, CRC B924AE26) agree
//! with NintendulatorNRS: `$5001` (`mode[1]`, A0 set) is `CVWP PPPP`, `$5002` (`mode[0]`) is
//! `xAMM CCCC`. Checked on that dump: the title, the attract mode cycling through its games
//! (*Super Mario Bros. 3*'s intro, *TMNT 2*'s demo, a *Rockman* intro), a coin giving a credit
//! and the menu of fifteen games, and *Mario 3* started from it.
//!
//! Recorded gap: the ASIC's `$5010` audio enable is latched and saved, but the board mixes no
//! sound of its own (the console's sound plays as on any cartridge).

use super::{windows_for, Mapper, Mmc1, Mmc3};
use crate::cartridges::{BankWindows, CartridgeMemory, ChrFetch, ChrView};
use crate::state::{InvalidState, StateReader, StateWriter};
use crate::NametableMirroring;

/// The mapper `mode[0]` D5-D4 selects.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Chip {
    Unrom,
    Amrom,
    Mmc1,
    Mmc3,
}

/// The cartridge's own RAM at `$0000-$0FFF`.
const RAM_LEN: usize = 0x1000;

/// The board.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MegaType3 {
    /// The discrete modes' windows (UNROM, AMROM).
    banks: BankWindows,
    mmc1: Mmc1,
    mmc3: Mmc3,
    /// `mode[0]`, `mode[1]`: `$5000`/`$5001` (A0).
    mode: [u8; 2],
    /// `$5010` (A4): latched, unused.
    audio_enable: u8,
    /// The discrete latch (`Latch::data`), with the ROM's AND bus conflict.
    latch: u8,
    ram: Box<[u8; RAM_LEN]>,
    /// The coin line, D7 of the `$4F0F` read; held by the host.
    coin: bool,
    /// A dropped coin: the line reads held until this CPU cycle (compared on the read alone).
    coin_until: i64,
}

impl MegaType3 {
    pub(crate) fn new(memory: &CartridgeMemory) -> Self {
        let mut board = Self {
            banks: windows_for(memory),
            mmc1: Mmc1::new(memory),
            mmc3: Mmc3::new(memory, 124),
            mode: [0; 2],
            audio_enable: 0,
            latch: 0,
            ram: Box::new([0; RAM_LEN]),
            coin: false,
            coin_until: i64::MIN,
        };
        board.sync(None);
        board
    }

    const fn chip(&self) -> Chip {
        match (self.mode[0] >> 4) & 0x03 {
            0 => Chip::Unrom,
            1 => Chip::Amrom,
            2 => Chip::Mmc1,
            _ => Chip::Mmc3,
        }
    }

    /// `prgOR`, in 8 KiB banks.
    fn prg_or(&self) -> i32 {
        (i32::from(self.mode[1]) << 4) & 0x1F0
    }

    /// `chrOR`, in 1 KiB banks.
    fn chr_or(&self) -> i32 {
        (i32::from(self.mode[0]) << 7) & 0x780
    }

    /// `rom8`: the BIOS at `$8000-$FFFF` while `mode[1]` D7 is clear.
    const fn bios_at_8000(&self) -> bool {
        self.mode[1] & 0x80 == 0
    }

    /// `rom6`: the BIOS's 8 KiB at `$6000-$7FFF` while `mode[1]` D5 is set.
    const fn bios_at_6000(&self) -> bool {
        self.mode[1] & 0x20 != 0
    }

    /// `chrram`: CHR-RAM in place of CHR-ROM while `mode[1]` D6 is clear.
    fn chr_ram_on(&self, memory: &CartridgeMemory) -> bool {
        self.mode[1] & 0x40 == 0 && !memory.chr_ram().is_empty()
    }

    /// The windows of the mapper in use.
    fn active(&self) -> &BankWindows {
        match self.chip() {
            Chip::Mmc1 => self.mmc1.banks().unwrap_or(&self.banks),
            Chip::Mmc3 => self.mmc3.banks().unwrap_or(&self.banks),
            Chip::Unrom | Chip::Amrom => &self.banks,
        }
    }

    /// `sync`: the mapper in use inside the outer banks, then the BIOS on top.
    fn sync(&mut self, memory: Option<&mut CartridgeMemory>) {
        let (prg, chr) = (self.prg_or(), self.chr_or());
        let bios = self.bios_at_8000();
        let latch = i32::from(self.latch);
        let mirroring = match self.chip() {
            Chip::Unrom => {
                self.banks.map_prg_16k(0, (prg >> 1) | (latch & 0x07));
                self.banks.map_prg_16k(2, (prg >> 1) | 0x07);
                self.banks.map_chr_8k(chr >> 3);
                if bios {
                    self.banks.map_prg_32k(0x388 >> 3);
                }
                Some(NametableMirroring::Vertical)
            }
            Chip::Amrom => {
                self.banks.map_prg_32k((prg >> 2) | (latch & 0x07));
                self.banks.map_chr_8k(chr >> 3);
                if bios {
                    self.banks.map_prg_32k(0x388 >> 3);
                }
                Some(if latch & 0x10 != 0 {
                    NametableMirroring::SingleScreenB
                } else {
                    NametableMirroring::SingleScreenA
                })
            }
            Chip::Mmc1 => {
                // `MMC1::syncPRG(0x07, prgOR >> 1)` and `syncCHR(0x1F, chrOR >> 2)`, in 8 KiB
                // and 1 KiB units.
                let memory_ref = memory;
                if let Some(memory) = memory_ref {
                    self.mmc1.refresh_banks(memory);
                }
                if let Some(b) = self.mmc1.banks_mut() {
                    b.remap_prg_banks(0x0F, prg);
                    b.remap_chr_banks(0x7F, chr);
                    if bios {
                        b.map_prg_32k(0x388 >> 3);
                    }
                }
                return;
            }
            Chip::Mmc3 => {
                self.mmc3.refresh_banks();
                let prg_and = if self.mode[1] & 0x20 != 0 { 0x0F } else { 0x1F };
                let chr_and = if self.mode[0] & 0x40 != 0 { 0x7F } else { 0xFF };
                let second_last_slot = if self.mmc3.select() & 0x40 != 0 { 0 } else { 2 };
                if let Some(b) = self.mmc3.banks_mut() {
                    b.remap_prg_banks(prg_and, prg);
                    // The chip's two fixed banks are "-2" and "-1" of the game's window, as
                    // NintendulatorNRS's `MMC3::syncPRG(AND, OR)` takes them: the image's 456
                    // banks are no power of two, so the chip's own last bank (455) masked to
                    // the window would be bank 7, not 31, and no game would start.
                    b.map_prg_8k(second_last_slot, (-2 & prg_and) | prg);
                    b.map_prg_8k(3, prg_and | prg);
                    b.remap_chr_banks(chr_and, chr);
                    if bios {
                        b.map_prg_32k(0x388 >> 3);
                    }
                }
                return;
            }
        };
        if let (Some(memory), Some(mirroring)) = (memory, mirroring) {
            memory.set_mirroring(mirroring);
        }
    }

    /// The PRG-ROM byte at `offset`, wrapped to the image.
    fn rom_byte(memory: &CartridgeMemory, offset: usize) -> Option<u8> {
        let rom = memory.rom().prg_rom();
        (!rom.is_empty()).then(|| rom[offset % rom.len()])
    }
}

impl Mapper for MegaType3 {
    fn banks(&self) -> Option<&BankWindows> {
        Some(self.active())
    }

    fn banks_mut(&mut self) -> Option<&mut BankWindows> {
        match self.chip() {
            Chip::Mmc1 => self.mmc1.banks_mut(),
            Chip::Mmc3 => self.mmc3.banks_mut(),
            Chip::Unrom | Chip::Amrom => Some(&mut self.banks),
        }
    }

    fn mapper_number(&self) -> i32 {
        124
    }

    fn save_registers(&self, writer: &mut StateWriter) {
        writer.write_raw(&self.mode);
        writer.write_u8(self.audio_enable);
        writer.write_u8(self.latch);
        writer.write_raw(&self.ram[..]);
        self.mmc1.save_registers(writer);
        self.mmc3.save_registers(writer);
    }

    fn load_registers(&mut self, reader: &mut StateReader) -> Result<(), InvalidState> {
        reader.read_into(&mut self.mode)?;
        self.audio_enable = reader.read_u8()?;
        self.latch = reader.read_u8()?;
        reader.read_into(&mut self.ram[..])?;
        self.mmc1.load_registers(reader)?;
        self.mmc3.load_registers(reader)?;
        Ok(())
    }

    /// `reset(RESET_HARD)`: the ASIC back to UNROM with the BIOS at `$8000`, both chips reset.
    fn reset(&mut self, memory: &mut CartridgeMemory) {
        self.mode = [0; 2];
        self.audio_enable = 0;
        self.latch = 0;
        self.mmc1.reset(memory);
        self.mmc3.reset(memory);
        self.sync(Some(memory));
    }

    fn irq_asserted(&self) -> bool {
        self.chip() == Chip::Mmc3 && self.mmc3.irq_asserted()
    }

    fn prg_ram_enabled(&self) -> bool {
        match self.chip() {
            Chip::Mmc1 => self.mmc1.prg_ram_enabled(),
            Chip::Mmc3 => self.mmc3.prg_ram_enabled(),
            Chip::Unrom | Chip::Amrom => true,
        }
    }

    fn prg_ram_writable(&self) -> bool {
        !self.bios_at_6000()
            && match self.chip() {
                Chip::Mmc1 => self.mmc1.prg_ram_writable(),
                Chip::Mmc3 => self.mmc3.prg_ram_writable(),
                Chip::Unrom | Chip::Amrom => true,
            }
    }

    /// `readCoinDIP` in `$4020-$4FFF`, the BIOS's 4 KiB at `$5000-$5FFF`, its 8 KiB at
    /// `$6000-$7FFF` on request, the windows otherwise.
    fn try_read_prg(&self, memory: &CartridgeMemory, address: u16) -> Option<u8> {
        if address < 0x5000 {
            if address & 0x0F0F == 0x0F0F {
                let dip = memory.switches().unwrap_or(0).to_le_bytes()[0];
                // Kevtris's board notes: the money signal "pulses low when money is inserted,
                // normally is high", which the control EPROM's `$5770` (`AND #$80`, `BEQ`)
                // confirms; NintendulatorNRS reads it the other way round.
                let coin = self.coin || memory.cpu_cycle() < self.coin_until;
                return Some(if coin { 0x00 } else { 0x80 } | (dip & 0x7F));
            }
            return None;
        }
        if address < 0x6000 {
            return Self::rom_byte(memory, 0x38_5000 + usize::from(address & 0x0FFF));
        }
        if address < 0x8000 && self.bios_at_6000() {
            return Self::rom_byte(memory, 0x38_6000 + usize::from(address & 0x1FFF));
        }
        self.active()
            .read_prg(address, memory.rom().prg_rom(), memory.prg_ram())
    }

    fn rom_windows(&self, memory: &CartridgeMemory) -> [usize; 4] {
        self.active().rom_windows(memory.rom().prg_rom().len())
    }

    /// `writeASIC`: `$5000-$5FFF`, A4 the audio enable, A0 the mode register.
    fn intercept_cpu_write(
        &mut self,
        memory: &mut CartridgeMemory,
        address: u16,
        value: u8,
    ) -> bool {
        if !(0x5000..=0x5FFF).contains(&address) {
            return false;
        }
        if address & 0x10 != 0 {
            self.audio_enable = value;
        } else {
            self.mode[usize::from(address & 1)] = value;
            self.sync(Some(memory));
        }
        true
    }

    fn write_register(&mut self, memory: &mut CartridgeMemory, address: u16, value: u8) {
        if address < 0x8000 {
            return;
        }
        match self.chip() {
            Chip::Unrom | Chip::Amrom => {
                // `Latch::busConflictAND`.
                let rom = self
                    .active()
                    .read_prg(address, memory.rom().prg_rom(), memory.prg_ram())
                    .unwrap_or(0xFF);
                self.latch = value & rom;
            }
            Chip::Mmc1 => self.mmc1.write_register(memory, address, value),
            Chip::Mmc3 => self.mmc3.write_register(memory, address, value),
        }
        self.sync(Some(memory));
    }

    fn chr_view<'m>(&self, memory: &'m CartridgeMemory) -> Option<ChrView<'m>> {
        if self.chr_ram_on(memory) {
            return Some(ChrView::linear(memory.chr_ram()));
        }
        let chr_rom = memory.rom().chr_rom();
        let chr = if chr_rom.is_empty() {
            memory.chr_ram()
        } else {
            chr_rom
        };
        Some(ChrView::new(chr, self.active()))
    }

    fn ppu_peek(&self, memory: &CartridgeMemory, address: u16, _fetch: ChrFetch) -> u8 {
        if self.chr_ram_on(memory) {
            let ram = memory.chr_ram();
            return ram[usize::from(address & 0x1FFF) % ram.len()];
        }
        let chr_rom = memory.rom().chr_rom();
        let chr = if chr_rom.is_empty() {
            memory.chr_ram()
        } else {
            chr_rom
        };
        self.active().read_chr(address, chr)
    }

    fn ppu_read(&mut self, memory: &mut CartridgeMemory, address: u16, fetch: ChrFetch) -> u8 {
        self.ppu_peek(memory, address, fetch)
    }

    fn ppu_write(&mut self, memory: &mut CartridgeMemory, address: u16, value: u8) {
        if self.chr_ram_on(memory) {
            let ram = memory.chr_ram_mut();
            let len = ram.len();
            ram[usize::from(address & 0x1FFF) % len] = value;
        } else if memory.rom().chr_rom().is_empty() {
            self.active()
                .write_chr(address, value, memory.chr_ram_mut());
        }
    }

    fn on_ppu_address_bus(&mut self, memory: &mut CartridgeMemory, address: u16, clock: i64) {
        if self.chip() == Chip::Mmc3 {
            self.mmc3.on_ppu_address_bus(memory, address, clock);
        }
    }

    fn nametable_page(&self, table: i32) -> i32 {
        if self.chip() == Chip::Mmc3 {
            return self.mmc3.nametable_page(table);
        }
        super::super::Cartridge::FOLLOW_MIRRORING
    }

    #[cfg(feature = "board-cpu-ram")]
    fn answers_cpu_ram(&self, _memory: &CartridgeMemory) -> bool {
        true
    }

    /// `readRAM`: `$0000-$0FFF` is the cartridge's; `$1000-$1FFF` stays the console's mirror.
    #[cfg(feature = "board-cpu-ram")]
    fn cpu_ram_read(&self, _memory: &CartridgeMemory, address: u16) -> Option<u8> {
        (address < 0x1000).then(|| self.ram[usize::from(address)])
    }

    #[cfg(feature = "board-cpu-ram")]
    fn cpu_ram_write(&mut self, _memory: &mut CartridgeMemory, address: u16, value: u8) -> bool {
        if address < 0x1000 {
            self.ram[usize::from(address)] = value;
            return true;
        }
        false
    }

    fn set_coin(&mut self, held: bool) {
        self.coin = held;
    }

    /// Four NTSC frames, as long as a VS. System's dropped coin stays down (`COIN_FRAMES`).
    fn pulse_coin(&mut self, memory: &CartridgeMemory) {
        self.coin_until = memory.cpu_cycle().saturating_add(4 * 29_781);
    }
}
