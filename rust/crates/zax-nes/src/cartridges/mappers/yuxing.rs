//! iNES mapper 169, the 裕兴 (Yùxīng) educational computers (lot MAPPERS-R): a Famiclone with a
//! keyboard, a 3.5" floppy drive, 512 KiB of RAM and 256 KiB of CHR-RAM, read from
//! NintendulatorNRS `src-mappers/src/iNES/MMC3-based/mapper169.cpp` (GPL-2, read, not copied).
//!
//! Two modes, chosen by `$5501` D7:
//!
//! * **computer mode** (D7 clear): `$4800` D0-D4 a 32 KiB ROM bank, or with `$5500` D2 the RAM
//!   instead (`$5500` D6: a 32 KiB page of `ram_latch >> 1`; clear: the 16 KiB page `ram_latch` at
//!   `$8000` and the last one at `$C000`), the CPU's writes to `$8000-$FFFF` going to that RAM, or
//!   with `$4800` D5 to the RAM latch; CHR-RAM in 8 KiB pages from `$5501`, or with `$4800` D7 one
//!   of two drawing modes: `$5500` D7 splits each nametable in four bands of eight rows, each with
//!   its own 4 KiB page at `$1000` (1024 distinct tiles, a bitmap screen), and without it a 1 bpp
//!   mode where a tile row's plane and pattern half come from PPU A0 and A9 latched on the last
//!   rise of A13 (each nametable byte addresses eight bytes of a monochrome bitmap); `$5500` D3
//!   horizontal mirroring;
//! * **game mode** (D7 set): an MMC3 (the AX5202P, its PRG-RAM always on) whose PRG comes from the
//!   512 KiB of RAM and whose CHR is the CHR-RAM, for the games the computer loads from disk.
//!
//! In both modes `$6000-$7FFF` is 8 KiB of the RAM: page `$5500 & 3`, or page `$3C` when that is
//! 0. The keyboard is a matrix of 14 rows by 8 keys, rows selected through `$4202`/`$4203` (and
//! their mirrors `$4302`/`$4303`, `$5004`/`$5005`), read at `$4207`. The floppy controller
//! ([`Fdc`], drive A) answers `$4204`/`$4205` (status, data), takes `$4200` (data rate), `$4201`
//! (digital output) and `$4205` (data), each mirrored at `$43xx`; it raises no IRQ here. `$5002`
//! reads `$02`, "no VCD screen"; the VCD player interface NintendulatorNRS leaves disabled is not
//! emulated either.
use super::fdc::Fdc;
use super::{windows_for, Mapper};
use crate::cartridges::a12_watcher::A12Watcher;
use crate::cartridges::{BankWindows, CartridgeMemory, ChrFetch, ChrView};
use crate::state::{InvalidState, StateReader, StateWriter};
use crate::NametableMirroring;

/// The RAM behind `$6000-$FFFF`: 512 KiB.
pub const PRG_RAM_SIZE: usize = 512 * 1024;

/// The CHR-RAM: 256 KiB (`$5501` reaches 32 pages of 8 KiB).
pub const CHR_RAM_SIZE: usize = 256 * 1024;

/// Mapper 169.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Yuxing {
    banks: BankWindows,
    reg4800: u8,
    reg5500: u8,
    reg5501: u8,
    ram_latch: u8,
    /// The keyboard rows selected, D0-D13.
    keyboard_row: u16,
    /// The keys held: bit `row * 8 + column`. The host's, outside the savestate.
    keys: u128,
    fdc: Fdc,
    /// The 1 bpp mode's latches: PPU A0 and A9 on the last rise of A13, and A13 itself.
    pa00: bool,
    pa09: bool,
    pa13: bool,
    mmc3_select: u8,
    mmc3_regs: [u8; 8],
    mmc3_mirroring: u8,
    irq_latch: u8,
    irq_counter: u8,
    irq_reload: bool,
    irq_enabled: bool,
    irq_pending: bool,
    a12: A12Watcher,
}

impl Yuxing {
    pub(crate) fn new(memory: &CartridgeMemory) -> Self {
        Self {
            banks: windows_for(memory),
            reg4800: 0,
            reg5500: 0,
            reg5501: 0,
            ram_latch: 0,
            keyboard_row: 0,
            keys: 0,
            fdc: Fdc::new(),
            pa00: false,
            pa09: false,
            pa13: false,
            mmc3_select: 0,
            mmc3_regs: [0; 8],
            mmc3_mirroring: 0,
            irq_latch: 0,
            irq_counter: 0,
            irq_reload: false,
            irq_enabled: false,
            irq_pending: false,
            a12: A12Watcher::new(A12Watcher::MMC3_FILTER_DOTS),
        }
    }

    /// The keys held, bit `row * 8 + column` of the 14 x 8 matrix (`mapper169.cpp` `keyMap`).
    pub(crate) fn set_keys(&mut self, keys: u128) {
        self.keys = keys;
    }

    /// The floppy controller.
    pub(crate) fn fdc_mut(&mut self) -> &mut Fdc {
        &mut self.fdc
    }

    /// The floppy controller, read-only.
    pub(crate) const fn fdc(&self) -> &Fdc {
        &self.fdc
    }

    const fn game_mode(&self) -> bool {
        self.reg5501 & 0x80 != 0
    }

    /// The 1 bpp drawing mode.
    const fn bitmap_mode(&self) -> bool {
        !self.game_mode() && self.reg4800 & 0x80 != 0 && self.reg5500 & 0x80 == 0
    }

    /// The four-band nametable split.
    const fn split_mode(&self) -> bool {
        !self.game_mode() && self.reg4800 & 0x80 != 0 && self.reg5500 & 0x80 != 0
    }

    /// The computer mode's 8 KiB CHR page (`reg5501 &0x10 | reg5501 <<2 &0x0C | reg5501 >>2 &0x03`).
    const fn chr_page(&self) -> i32 {
        let r = self.reg5501;
        ((r & 0x10) | ((r << 2) & 0x0C) | ((r >> 2) & 0x03)) as i32
    }

    /// Whether the CPU's writes to `$8000-$FFFF` go to the RAM (computer mode, RAM mapped,
    /// `$4800` D5 clear).
    const fn ram_writable(&self) -> bool {
        !self.game_mode() && self.reg5500 & 0x04 != 0 && self.reg4800 & 0x20 == 0
    }

    /// `mapper169.cpp` `sync`, less the CHR of the split mode, which the PPU's reads and writes
    /// map themselves.
    fn sync(&mut self, memory: &mut CartridgeMemory) {
        if self.game_mode() {
            let r = self.mmc3_regs.map(i32::from);
            let (first, third) = if self.mmc3_select & 0x40 != 0 {
                (0x3E, r[6] & 0x3F)
            } else {
                (r[6] & 0x3F, 0x3E)
            };
            self.banks.map_prg_ram_8k(0, first);
            self.banks.map_prg_ram_8k(1, r[7] & 0x3F);
            self.banks.map_prg_ram_8k(2, third);
            self.banks.map_prg_ram_8k(3, 0x3F);
            let invert = if self.mmc3_select & 0x80 != 0 { 4 } else { 0 };
            let chr = [
                r[0] & 0xFE,
                r[0] | 1,
                r[1] & 0xFE,
                r[1] | 1,
                r[2],
                r[3],
                r[4],
                r[5],
            ];
            for (slot, bank) in chr.into_iter().enumerate() {
                self.banks.map_chr_1k(slot ^ invert, bank);
            }
            memory.set_mirroring(if self.mmc3_mirroring & 1 != 0 {
                NametableMirroring::Horizontal
            } else {
                NametableMirroring::Vertical
            });
            return;
        }
        if self.reg5500 & 0x04 != 0 {
            let latch = i32::from(self.ram_latch);
            if self.reg5500 & 0x40 != 0 {
                for slot in 0..4 {
                    self.banks
                        .map_prg_ram_8k(slot, (latch >> 1) * 4 + slot as i32);
                }
            } else {
                self.banks.map_prg_ram_8k(0, latch * 2);
                self.banks.map_prg_ram_8k(1, latch * 2 + 1);
                self.banks.map_prg_ram_8k(2, -2);
                self.banks.map_prg_ram_8k(3, -1);
            }
        } else {
            self.banks.map_prg_32k(i32::from(self.reg4800 & 0x1F));
        }
        if !self.split_mode() {
            self.banks.map_chr_8k(self.chr_page());
        }
        memory.set_mirroring(if self.reg5500 & 0x08 != 0 {
            NametableMirroring::Horizontal
        } else {
            NametableMirroring::Vertical
        });
    }

    fn read_keyboard(&self) -> u8 {
        keyboard_byte(self.keyboard_row, self.keys)
    }

    /// The register reads, `None` for the addresses the board does not decode.
    fn register_peek(&self, address: u16) -> Option<u8> {
        match address {
            0x4207 => Some(self.read_keyboard()),
            0x4204 | 0x4205 | 0x4304 | 0x4305 => Some(self.fdc.peek(address & 7)),
            0x5002 => Some(0x02),
            _ => None,
        }
    }

    fn write_mmc3(&mut self, memory: &mut CartridgeMemory, address: u16, value: u8) {
        match address & 0xE001 {
            0x8000 => self.mmc3_select = value,
            0x8001 => self.mmc3_regs[usize::from(self.mmc3_select & 7)] = value,
            0xA000 => self.mmc3_mirroring = value,
            0xC000 => self.irq_latch = value,
            0xC001 => {
                self.irq_counter = 0;
                self.irq_reload = true;
            }
            0xE000 => {
                self.irq_enabled = false;
                self.irq_pending = false;
            }
            _ => self.irq_enabled = true,
        }
        self.sync(memory);
    }

    /// The MMC3's scanline counter, on a filtered rise of A12 (the Sharp / revision B rule).
    fn clock_counter(&mut self) {
        if self.irq_counter == 0 || self.irq_reload {
            self.irq_counter = self.irq_latch;
            self.irq_reload = false;
        } else {
            self.irq_counter -= 1;
        }
        if self.irq_counter == 0 && self.irq_enabled {
            self.irq_pending = true;
        }
    }

    /// The split mode's pages for a nametable read: `$0000` from `$5501`, `$1000` the band of
    /// the nametable (`ppuReadNTSplit`).
    fn map_split(&mut self, address: u16) {
        let r = i32::from(self.reg5501);
        let high = (r << 3) & 0x18;
        self.banks.map_chr_4k(0, ((r >> 1) & 0x06) | high);
        self.banks
            .map_chr_4k(4, ((i32::from(address) >> 7) & 0x06) | high | 1);
    }
}

impl Mapper for Yuxing {
    banked!();

    fn mapper_number(&self) -> i32 {
        169
    }

    fn save_registers(&self, writer: &mut StateWriter) {
        writer.write_raw(&[
            self.reg4800,
            self.reg5500,
            self.reg5501,
            self.ram_latch,
            u8::from(self.pa00),
            u8::from(self.pa09),
            u8::from(self.pa13),
            self.mmc3_select,
            self.mmc3_mirroring,
            self.irq_latch,
            self.irq_counter,
            u8::from(self.irq_reload),
            u8::from(self.irq_enabled),
            u8::from(self.irq_pending),
        ]);
        writer.write_raw(&self.mmc3_regs);
        writer.write_u16(self.keyboard_row);
        self.a12.save_state(writer);
        self.fdc.save(writer);
    }

    fn load_registers(&mut self, reader: &mut StateReader) -> Result<(), InvalidState> {
        let mut bytes = [0u8; 14];
        reader.read_into(&mut bytes)?;
        [
            self.reg4800,
            self.reg5500,
            self.reg5501,
            self.ram_latch,
            _,
            _,
            _,
            self.mmc3_select,
            self.mmc3_mirroring,
            self.irq_latch,
            self.irq_counter,
            _,
            _,
            _,
        ] = bytes;
        self.pa00 = bytes[4] != 0;
        self.pa09 = bytes[5] != 0;
        self.pa13 = bytes[6] != 0;
        self.irq_reload = bytes[11] != 0;
        self.irq_enabled = bytes[12] != 0;
        self.irq_pending = bytes[13] != 0;
        reader.read_into(&mut self.mmc3_regs)?;
        self.keyboard_row = reader.read_u16()?;
        self.a12.load_state(reader)?;
        self.fdc.load(reader)
    }

    fn reset(&mut self, memory: &mut CartridgeMemory) {
        self.reg4800 = 0;
        self.reg5500 = 0;
        self.reg5501 = 0;
        self.ram_latch = 0;
        self.keyboard_row = 0;
        self.pa00 = false;
        self.pa09 = false;
        self.pa13 = false;
        self.mmc3_select = 0;
        self.mmc3_regs = [0; 8];
        self.mmc3_mirroring = 0;
        self.irq_latch = 0;
        self.irq_counter = 0;
        self.irq_reload = false;
        self.irq_enabled = false;
        self.irq_pending = false;
        self.a12.reset();
        self.fdc.reset();
        self.sync(memory);
    }

    fn irq_asserted(&self) -> bool {
        self.game_mode() && self.irq_pending
    }

    /// `SetPRG_RAM8(0x6, (reg5500 &0x03) ==0? 0x3C: reg5500 &0x03)`.
    fn prg_ram_window(&self, memory: &CartridgeMemory) -> (usize, usize) {
        let page = match self.reg5500 & 0x03 {
            0 => 0x3C,
            page => usize::from(page),
        };
        let len = memory.prg_ram().len();
        if len == 0 {
            return (0, 0);
        }
        ((page * 0x2000) % len, len)
    }

    fn try_read_prg(&self, memory: &CartridgeMemory, address: u16) -> Option<u8> {
        self.banks
            .read_prg(address, memory.rom().prg_rom(), memory.prg_ram())
    }

    /// The floppy controller's data register moves its state when read.
    fn cpu_read_override(&mut self, memory: &CartridgeMemory, address: u16) -> Option<Option<u8>> {
        match address {
            0x4204 | 0x4205 | 0x4304 | 0x4305 => Some(Some(self.fdc.read(address & 7))),
            _ => self.cpu_peek_override(memory, address),
        }
    }

    fn cpu_peek_override(&self, _memory: &CartridgeMemory, address: u16) -> Option<Option<u8>> {
        self.register_peek(address).map(Some)
    }

    fn write_register(&mut self, memory: &mut CartridgeMemory, address: u16, value: u8) {
        match address {
            0x4200 | 0x4300 => self.fdc.write(7, value),
            0x4201 | 0x4301 => self.fdc.write(2, value),
            0x4202 | 0x4302 | 0x5004 => {
                self.keyboard_row = (self.keyboard_row & 0xFF00) | u16::from(value);
            }
            0x4203 | 0x4303 | 0x5005 => {
                self.keyboard_row = (self.keyboard_row & 0x00FF) | (u16::from(value) << 8);
            }
            0x4205 | 0x4305 => self.fdc.write(5, value),
            0x4800 => {
                self.reg4800 = value;
                self.sync(memory);
            }
            0x5500 => {
                self.reg5500 = value;
                self.sync(memory);
            }
            0x5501 => {
                self.reg5501 = value;
                self.sync(memory);
            }
            0x8000..=0xFFFF => {
                if self.game_mode() {
                    self.write_mmc3(memory, address, value);
                } else if self.reg5500 & 0x04 != 0 && self.reg4800 & 0x20 != 0 {
                    // `writeRAMLatch`.
                    self.ram_latch = value;
                    self.sync(memory);
                } else if self.ram_writable() {
                    let banks = &self.banks;
                    banks.try_write_prg_window(address, value, memory.prg_ram_mut(), true);
                }
            }
            _ => {}
        }
    }

    /// The 1 bpp mode: a pattern fetch's plane (A3) is the latched A0, and its 4 KiB half the
    /// latched A9 (`ppuRead1bpp`).
    fn ppu_peek(&self, memory: &CartridgeMemory, address: u16, _fetch: ChrFetch) -> u8 {
        let address = if self.bitmap_mode() && address < 0x2000 {
            let half = if self.pa09 { 0x1000 } else { 0 };
            let plane = if self.pa00 { 0x0008 } else { 0 };
            (address & 0x0FF7) | half | plane
        } else {
            address
        };
        self.banks.read_chr(address, memory.chr_ram())
    }

    fn chr_view<'m>(&self, _memory: &'m CartridgeMemory) -> Option<ChrView<'m>> {
        None
    }

    fn chr_peek_view<'m>(&self, _memory: &'m CartridgeMemory) -> Option<ChrView<'m>> {
        None
    }

    /// The split mode's write: the 8 KiB page of `$5501` first (`ppuWriteCHRSplit`).
    fn ppu_write(&mut self, memory: &mut CartridgeMemory, address: u16, value: u8) {
        if self.split_mode() {
            self.banks.map_chr_8k(self.chr_page());
        }
        self.banks.write_chr(address, value, memory.chr_ram_mut());
    }

    /// The MMC3's A12 counter in game mode; the 1 bpp mode's A13 latch and the split mode's
    /// band in computer mode.
    fn on_ppu_address_bus(&mut self, _memory: &mut CartridgeMemory, address: u16, clock: i64) {
        if self.game_mode() {
            if self.a12.rose(address, clock) {
                self.clock_counter();
            }
            return;
        }
        // `checkMode1bpp` runs from the 1 bpp mode's handlers only.
        if self.bitmap_mode() {
            let a13 = address & 0x2000 != 0;
            if a13 && !self.pa13 {
                self.pa00 = address & 0x0001 != 0;
                self.pa09 = address & 0x0200 != 0;
            }
            self.pa13 = a13;
        }
        if self.split_mode() && address & 0x3000 == 0x2000 && address & 0x00FF == 0 {
            self.map_split(address);
        }
    }

    fn on_cpu_cycle(&mut self, _memory: &mut CartridgeMemory) {
        self.fdc.cycle();
    }
}

/// `$4207`: the keys of the rows selected in `rows`, each row shifted in from D7 (`readReg`), so
/// that with one row selected D0 is its first key.
fn keyboard_byte(rows: u16, keys: u128) -> u8 {
    let mut result = 0u8;
    for row in 0..14 {
        if rows & (1 << row) == 0 {
            continue;
        }
        for column in 0..8 {
            let held = keys >> (row * 8 + column) & 1 != 0;
            result = (result >> 1) | if held { 0x80 } else { 0 };
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::keyboard_byte;

    #[test]
    fn one_row_reads_its_keys_from_d0() {
        // Row 4: F8, 6, E, ], L, Z, N, Space; hold E (column 2) and Space (column 7).
        let keys = (1u128 << (4 * 8 + 2)) | (1 << (4 * 8 + 7));
        assert_eq!(0x84, keyboard_byte(1 << 4, keys));
        assert_eq!(0, keyboard_byte(1 << 5, keys));
    }
}
