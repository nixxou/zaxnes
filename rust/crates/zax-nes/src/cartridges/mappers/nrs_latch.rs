//! Lot NES20DB step 8: the discrete-logic multicarts NintendulatorNRS builds on its `Latch`
//! helper (`Hardware/h_Latch.cpp`, read, not copied): a latch of the last `$8000-$FFFF` write's
//! address and data, sometimes a register or two below `$8000`, and a `sync` that turns them into
//! banks. Each kind's `sync` is that of the NintendulatorNRS file it names, written against the
//! small vocabulary of [`Sync`], which keeps the reference's own calls (`SetPRG_ROM16`,
//! `SetCHR_RAM8`, `Mirror_H`, `SetPRG_OB4`, `protectCHRRAM`...) one for one.
//!
//! The DIP switches the reference reads (`ROM->dipValue`) are all off here.

use super::{windows_for, Mapper, NO_ROM_WINDOW};
use crate::cartridges::{BankWindows, CartridgeMemory};
use crate::state::{InvalidState, StateReader, StateWriter};
use crate::NametableMirroring;

/// What a `$8000-$FFFF` read answers besides ROM (the reference's `readPad` handlers).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Pad {
    /// Plain ROM.
    #[default]
    None,
    /// ROM at the address with its low four bits replaced by the DIP switches (`readPad8`).
    LowNibble,
}

/// The windows a `sync` sets, in the reference's terms.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Sync {
    /// The 4 KiB slots of `$0000-$FFFF` (bit n for `$n000`) that read open bus (`SetPRG_OB4`).
    open: u16,
    /// The 8 KiB PRG-ROM bank at `$6000-$7FFF` (`SetPRG_ROM8(0x6, …)`).
    rom_6000: Option<i32>,
    /// Whether CHR-RAM is write-protected (`protectCHRRAM`).
    protect: bool,
    /// The mirroring set, `None` when the kind leaves it alone.
    mirroring: Option<NametableMirroring>,
    /// The `$8000-$FFFF` reads.
    pad: Pad,
}

/// A NintendulatorNRS `Latch` board.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NrsLatch {
    banks: BankWindows,
    mapper: u16,
    /// The NES 2.0 submapper, 0 on an iNES 1.0 header.
    sub: u8,
    /// The DIP switches (`ROM->dipValue`), all off.
    dip: u8,
    /// The latch (`Latch::addr`, `Latch::data`).
    addr: u16,
    data: u8,
    /// The kind's own registers.
    reg: [u8; 4],
    /// The header's mirroring (`iNES_SetMirroring`).
    header_mirroring: NametableMirroring,
    /// The PRG-ROM's size in bytes.
    prg_len: usize,
    /// Derived by [`NrsLatch::sync`].
    state: Sync,
}

impl NrsLatch {
    pub(crate) fn new(memory: &CartridgeMemory, mapper: i32) -> Self {
        let header = memory.rom().header();
        let mut board = Self {
            banks: windows_for(memory),
            mapper: u16::try_from(mapper).unwrap_or(0),
            sub: if header.is_nes20 {
                u8::try_from(header.submapper & 0x0F).unwrap_or(0)
            } else {
                0
            },
            dip: 0,
            addr: 0,
            data: 0,
            reg: [0; 4],
            header_mirroring: header.mirroring,
            prg_len: memory.rom().prg_rom().len(),
            state: Sync {
                open: 0,
                rom_6000: None,
                protect: false,
                mirroring: None,
                pad: Pad::None,
            },
        };
        board.power_on_registers();
        board.sync();
        board
    }

    /// The reference's `reset(RESET_HARD)`: the latch cleared, then each kind's own start.
    fn power_on_registers(&mut self) {
        self.addr = 0;
        self.data = 0;
        self.reg = [0; 4];
        // `mapper277.cpp` `reset`.
        if self.mapper == 277 {
            self.data = 0x08;
        }
    }

    fn prg8(&mut self, slot: u16, bank: i32) {
        match slot {
            0x6 => self.state.rom_6000 = Some(bank),
            _ => self.banks.map_prg_8k(usize::from((slot - 8) >> 1), bank),
        }
        self.state.open &= !(3 << slot);
    }

    fn prg16(&mut self, slot: u16, bank: i32) {
        self.banks.map_prg_16k(usize::from((slot - 8) >> 1), bank);
        self.state.open &= !(0xF << slot);
    }

    fn prg32(&mut self, bank: i32) {
        self.banks.map_prg_32k(bank);
        self.state.open &= 0x00FF;
    }

    fn chr8(&mut self, bank: i32) {
        self.banks.map_chr_8k(bank);
    }

    fn ob4(&mut self, slot: u16) {
        self.state.open |= 1 << slot;
        if slot >= 6 && slot < 8 {
            self.state.rom_6000 = None;
        }
    }

    fn mirror(&mut self, mirroring: NametableMirroring) {
        self.state.mirroring = Some(mirroring);
    }

    fn mirror_hv(&mut self, horizontal: bool) {
        self.mirror(if horizontal {
            NametableMirroring::Horizontal
        } else {
            NametableMirroring::Vertical
        });
    }

    fn mirror_s(&mut self, screen_b: bool) {
        self.mirror(if screen_b {
            NametableMirroring::SingleScreenB
        } else {
            NametableMirroring::SingleScreenA
        });
    }

    /// Each kind's `sync`.
    #[allow(clippy::too_many_lines)] // One arm per kind, as the reference has one file each.
    fn sync(&mut self) {
        self.state = Sync {
            open: 0,
            rom_6000: None,
            protect: false,
            mirroring: None,
            pad: Pad::None,
        };
        let a = i32::from(self.addr);
        let d = i32::from(self.data);
        let r = self.reg.map(i32::from);
        let sub = self.sub;
        match self.mapper {
            // `mapper239.cpp`.
            239 => {
                if a & 0x04 != 0 {
                    self.prg32(a >> 1);
                } else {
                    self.prg16(0x8, a);
                    self.prg16(0xC, a);
                }
                self.chr8(a);
                self.mirror_hv(a & 0x10 != 0);
            }
            // `mapper277.cpp`.
            277 => {
                if d & 0x08 != 0 {
                    if d & 0x01 != 0 {
                        self.prg16(0x8, d);
                        self.prg16(0xC, d);
                    } else {
                        self.prg32(d >> 1);
                    }
                    self.mirror_hv(d & 0x10 != 0);
                } else {
                    self.prg16(0x8, d);
                    self.prg16(0xC, d | 7);
                    self.mirror(self.header_mirroring);
                }
                self.chr8(0);
            }
            // `mapper280.cpp`.
            280 => {
                self.chr8(0);
                if a & 0x100 != 0 {
                    if sub == 1 {
                        self.prg16(0x8, ((a >> 2) & 7) | 0x20);
                    } else {
                        self.prg16(0x8, 0x20 | (d & 7));
                    }
                    self.prg16(0xC, 0x27);
                    self.mirror_hv(false);
                } else {
                    if a & 0x080 != 0 {
                        if a & 0x001 != 0 {
                            self.prg32((a >> 3) & 0x0F);
                        } else {
                            self.prg16(0x8, (a >> 2) & 0x1F);
                            self.prg16(0xC, (a >> 2) & 0x1F);
                        }
                        self.state.protect = true;
                    } else {
                        self.prg16(0x8, a >> 2);
                        self.prg16(0xC, 0);
                    }
                    self.mirror_hv(a & 0x002 != 0);
                }
            }
            // `mapper294.cpp`.
            294 => {
                self.prg16(0x8, (d & 7) | (r[0] << 3));
                self.prg16(0xC, 7 | (r[0] << 3));
                self.chr8(0);
                self.mirror_hv(r[0] & 0x10 != 0);
            }
            // `mapper363.cpp`.
            363 => {
                self.prg16(0x8, (a << 3) | (d & 7));
                self.prg16(0xC, (a << 3) | 7);
                self.chr8(0);
                self.mirror_hv(a & 0x20 != 0);
            }
            // `mapper378.cpp`.
            378 => {
                if d & 0x20 != 0 {
                    self.prg16(0x8, 0x10 | ((d << 1) & 0x0E) | ((d >> 3) & 0x01));
                    self.prg16(0xC, 0x10 | ((d << 1) & 0x08) | 0x07);
                    self.mirror_hv(d & 0x04 != 0);
                } else {
                    self.prg32(d & 0x07);
                    self.mirror_s(d & 0x10 != 0);
                }
                self.chr8(0);
            }
            // `mapper379.cpp`.
            379 => {
                self.prg32(d & 0x03);
                self.chr8(d >> 2);
                self.mirror(self.header_mirroring);
            }
            // `mapper402.cpp`.
            402 => {
                let prg = a & 0x1F;
                if a & 0x800 != 0 {
                    self.prg8(0x6, (prg << 1) | 3);
                } else {
                    self.ob4(0x6);
                    self.ob4(0x7);
                }
                if a & 0x40 != 0 {
                    self.prg16(0x8, prg);
                    self.prg16(0xC, prg);
                } else {
                    self.prg32(prg >> 1);
                }
                self.chr8(0);
                self.state.protect = a & 0x400 == 0;
                self.mirror_hv(a & 0x80 != 0);
            }
            // `mapper435.cpp`.
            435 => {
                let prg = ((a >> 2) & 0x1F) | ((a >> 3) & 0x20) | ((a >> 4) & 0x40);
                self.chr8(0);
                let pad_bit = if sub == 1 { 0x001 } else { 0x400 };
                if a & 0x200 != 0 {
                    if a & 0x001 != 0 {
                        self.prg16(0x8, prg);
                        self.prg16(0xC, prg);
                    } else {
                        self.prg32(prg >> 1);
                    }
                    self.state.protect = true;
                } else if a & pad_bit != 0 && self.dip != 0 {
                    for slot in 0x8..=0xF {
                        self.ob4(slot);
                    }
                } else {
                    self.prg16(0x8, prg);
                    self.prg16(0xC, prg | 7);
                }
                self.mirror_hv(a & 0x002 != 0);
            }
            // `mapper439.cpp`.
            439 => {
                let and = 0x07 | ((!r[1] >> 1) & 0x38);
                let or = (r[0] >> 1) & 0x38;
                self.prg16(0x8, (d & and) | (or & !and));
                self.prg16(0xC, (0x3F & and) | (or & !and));
                self.chr8(0);
                self.mirror_hv(d & 0x80 != 0);
            }
            // `mapper449.cpp`.
            449 => {
                let prg = ((a >> 2) & 0x1F) | ((a >> 3) & 0x20) | ((a >> 4) & 0x40);
                self.chr8(d);
                if a & 0x080 != 0 {
                    if a & 0x001 != 0 {
                        self.prg32(prg >> 1);
                    } else {
                        self.prg16(0x8, prg);
                        self.prg16(0xC, prg);
                    }
                    self.state.protect = sub == 0;
                } else {
                    self.prg16(0x8, prg);
                    self.prg16(0xC, prg | 7);
                }
                self.mirror_hv(a & 0x002 != 0);
                if (sub == 0 && a & 0x200 != 0) || (sub == 2 && r[0] & 1 != 0) {
                    self.state.pad = Pad::LowNibble;
                }
            }
            // `mapper453.cpp`.
            453 => {
                if d & 0x40 != 0 {
                    self.prg32((d & 7) | ((d >> 3) & 0x18));
                    self.mirror_s(d & 0x10 == 0);
                } else {
                    self.prg16(0x8, (d & 7) | ((d >> 2) & 0x38));
                    self.prg16(0xC, 7 | ((d >> 2) & 0x38));
                    self.mirror_hv(d & 0x10 != 0);
                }
                self.chr8(0);
            }
            _ => {}
        }
    }

    fn apply(&mut self, memory: &mut CartridgeMemory) {
        self.sync();
        if let Some(mirroring) = self.state.mirroring {
            memory.set_mirroring(mirroring);
        }
    }

    /// `Latch::write`, through each kind's `cbWrite` hook or its own write handler.
    fn write_latch(&mut self, memory: &CartridgeMemory, address: u16, value: u8) {
        let mut address = address;
        let mut value = value;
        match self.mapper {
            // `mapper277.cpp` `writeLatch`: locked once D5 is set.
            277 if self.data & 0x20 != 0 => return,
            // `mapper280.cpp` `trapLatchWrite`: A8 is kept, a reset-switched bit.
            280 => address = (self.addr & 0x100) | (address & !0x100),
            // `mapper363.cpp` `trapLatchWrite`: the address on a rising edge of A4 only.
            363 if !(self.addr & 0x10 == 0 && address & 0x10 != 0) => address = self.addr,
            // `Latch::busConflictAND`.
            378 => {
                let rom = self
                    .banks
                    .read_prg(address, memory.rom().prg_rom(), memory.prg_ram())
                    .unwrap_or(0xFF);
                value &= rom;
            }
            // `mapper439.cpp` `writeLatch`: the data under `$7001`'s mask, the address kept.
            439 => {
                let mask = (self.reg[1] & 0x80) | ((self.reg[1] >> 1) & 0x38);
                self.data = (self.data & mask) | (value & !mask);
                return;
            }
            // `mapper453.cpp` `trapLatchWrite`.
            453 if self.data & 0xE0 != 0 => value = (self.data & 0xE0) | (value & !0xE0),
            _ => {}
        }
        self.addr = address;
        self.data = value;
    }

    /// A write below `$8000` the kind decodes; whether it took it.
    fn write_low(&mut self, address: u16, value: u8) -> bool {
        match self.mapper {
            // `mapper294.cpp` `writeReg`: `$4100`/`$5100` and their mirrors.
            294 if (0x4020..=0x5FFF).contains(&address) && address & 0x100 != 0 => {
                self.reg[0] = value;
                true
            }
            // `mapper439.cpp` `writeReg`.
            439 if (0x6000..=0x7FFF).contains(&address) => {
                self.reg[usize::from(address & 1)] = value;
                true
            }
            // `mapper449.cpp` `enablePad6`, submapper 2.
            449 if self.sub == 2 && (0x6000..=0x6FFF).contains(&address) => {
                self.reg[0] = value;
                true
            }
            _ => false,
        }
    }

    /// A read below `$8000` the kind answers.
    fn read_low(&self, address: u16) -> Option<u8> {
        match self.mapper {
            // `mapper439.cpp` `readPad`.
            439 if (0x6000..=0x7FFF).contains(&address) => Some(self.dip),
            // `mapper449.cpp` `readPad5`, submapper 1.
            449 if self.sub == 1 && (0x5000..=0x5FFF).contains(&address) => Some(self.dip),
            _ => None,
        }
    }
}

impl Mapper for NrsLatch {
    banked!();

    fn mapper_number(&self) -> i32 {
        i32::from(self.mapper)
    }

    fn save_registers(&self, writer: &mut StateWriter) {
        writer.write_u16(self.addr);
        writer.write_u8(self.data);
        writer.write_raw(&self.reg);
    }

    fn load_registers(&mut self, reader: &mut StateReader) -> Result<(), InvalidState> {
        self.addr = reader.read_u16()?;
        self.data = reader.read_u8()?;
        reader.read_into(&mut self.reg)?;
        self.sync();
        Ok(())
    }

    fn reset(&mut self, memory: &mut CartridgeMemory) {
        self.power_on_registers();
        self.apply(memory);
    }

    /// `mapper280.cpp` `reset`: past 512 KiB, RESET flips PRG A19's latch bit and keeps the rest.
    fn soft_reset(&mut self, memory: &mut CartridgeMemory) {
        if self.mapper == 280 && self.prg_len > 512 * 1024 {
            self.addr = (self.addr & 0x100) ^ 0x100;
            self.apply(memory);
        }
    }

    fn intercept_cpu_write(
        &mut self,
        memory: &mut CartridgeMemory,
        address: u16,
        value: u8,
    ) -> bool {
        let taken = self.write_low(address, value);
        if taken {
            self.apply(memory);
        }
        taken
    }

    fn write_register(&mut self, memory: &mut CartridgeMemory, address: u16, value: u8) {
        if address < 0x8000 {
            return;
        }
        self.write_latch(memory, address, value);
        self.apply(memory);
    }

    fn ppu_write(&mut self, memory: &mut CartridgeMemory, address: u16, value: u8) {
        if !self.state.protect && memory.rom().chr_rom().is_empty() {
            self.banks.write_chr(address, value, memory.chr_ram_mut());
        }
    }

    fn prg_ram_enabled(&self) -> bool {
        self.state.rom_6000.is_none() && self.state.open & 0x00C0 == 0 && !self.reads_low_6000()
    }

    fn rom_windows(&self, memory: &CartridgeMemory) -> [usize; 4] {
        let mut windows = self.banks.rom_windows(memory.rom().prg_rom().len());
        for (slot, window) in windows.iter_mut().enumerate() {
            if self.state.pad != Pad::None || (self.state.open >> (8 + slot * 2)) & 3 != 0 {
                *window = NO_ROM_WINDOW;
            }
        }
        windows
    }

    fn try_read_prg(&self, memory: &CartridgeMemory, address: u16) -> Option<u8> {
        if self.state.open & (1 << (address >> 12)) != 0 {
            return None;
        }
        if let Some(value) = self.read_low(address) {
            return Some(value);
        }
        let rom = memory.rom().prg_rom();
        if (0x6000..=0x7FFF).contains(&address) {
            if let Some(bank) = self.state.rom_6000 {
                let count = i32::try_from(rom.len() / 0x2000).unwrap_or(1).max(1);
                let offset = usize::try_from(bank.rem_euclid(count)).unwrap_or(0) * 0x2000;
                return rom.get(offset + usize::from(address & 0x1FFF)).copied();
            }
        }
        let address = if address >= 0x8000 && self.state.pad == Pad::LowNibble {
            (address & !0x0F) | u16::from(self.dip & 0x0F)
        } else {
            address
        };
        self.banks.read_prg(address, rom, memory.prg_ram())
    }
}

impl NrsLatch {
    /// Whether `$6000-$7FFF` is one of the kind's read handlers rather than work RAM.
    fn reads_low_6000(&self) -> bool {
        matches!(self.mapper, 439)
    }
}
