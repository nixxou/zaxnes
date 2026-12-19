//! Lot NES20DB step 8: the VRC2/VRC4 boards NintendulatorNRS builds on its `VRC24` helper
//! (`Hardware/h_VRC24.cpp`, read, not copied). The chip is modelled here in the reference's terms
//! — its two PRG registers, eight 9-bit CHR registers, mirroring, `misc` and the microwire pins —
//! with the address lines each board wires to the chip's A0 and A1, and Konami's IRQ counter
//! ([`VrcIrq`]) on the VRC4 kinds. Each kind's `sync` turns those registers and the board's own
//! into windows ([`NrsVrc24::sync_prg`] is `VRC24::syncPRG(AND, OR)`).
//!
//! The DIP switches are all off. Three kinds replace the chip's `$F000` register with an IRQ of
//! their own (273, 563, 565).

use super::vrc_irq::VrcIrq;
use super::{windows_for, Mapper, NO_ROM_WINDOW};
use crate::cartridges::{BankWindows, CartridgeMemory, ChrFetch, ChrView};
use crate::state::{InvalidState, StateReader, StateWriter};
use crate::NametableMirroring;

/// The work RAM a header declares: NES 2.0 byte 10 as written (the build's
/// `InesHeader::prg_ram_size` floors it at 8 KiB), the iNES 1.0 default otherwise.
fn declared_prg_ram(header: &crate::rom::InesHeader) -> usize {
    if !header.is_nes20 {
        return header.prg_ram_size;
    }
    let size = |shift: u8| if shift == 0 { 0 } else { 64_usize << shift };
    size(header.byte10 & 0x0F) + size(header.byte10 >> 4)
}

/// A board IRQ replacing the chip's (`mapper273.cpp`, `mapper563.cpp`, `mapper565.cpp`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct OwnIrq {
    enabled: u8,
    counter: u16,
    prescaler: u8,
    mask: u8,
    line: bool,
    /// `mapper563.cpp` `prevAddr`, the PPU address last seen.
    prev_address: u16,
}

/// `mapper544.cpp` (外星 FS306): CHR pages the chip selects become CHR-RAM when their number
/// matches a pattern the game sets by writing a page with D7 set, a `$C000` bank and four
/// nametable pages of the board's own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Fs306 {
    mask: u8,
    compare: u8,
    nt: [u8; 4],
    cpu_c: u8,
}

impl Fs306 {
    /// `reset(RESET_HARD)`.
    const POWER_ON: Self = Self {
        mask: 0xFC,
        compare: 0x28,
        nt: [0xE0, 0xE0, 0xE1, 0xE1],
        cpu_c: 0xFE,
    };

    /// `compareMasks`, by D1, D3 and D6 of the page written.
    const COMPARE: [u8; 8] = [0x28, 0x00, 0x4C, 0x64, 0x46, 0x7C, 0x04, 0xFF];

    /// Whether CHR page `bank` is RAM.
    fn is_ram(self, bank: u16) -> bool {
        (bank & u16::from(self.mask)) == u16::from(self.compare)
    }
}

/// A VRC2/VRC4 board of NintendulatorNRS.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NrsVrc24 {
    banks: BankWindows,
    mapper: u16,
    /// The NES 2.0 submapper, 0 on an iNES 1.0 header.
    sub: u8,
    /// `isVRC4`: the VRC4's `misc` register, its four-way mirroring and its IRQ.
    vrc4: bool,
    /// The address lines wired to the chip's A0 and A1 (`VRC24::A0`, `VRC24::A1`).
    a0: u16,
    a1: u16,
    prg: [u8; 2],
    chr: [u16; 8],
    mirroring: u8,
    misc: u8,
    pins: u8,
    irq: VrcIrq,
    own_irq: OwnIrq,
    /// The board's own register.
    reg: u16,
    /// `mapper520.cpp` `currentCHRBank`: the CHR window the PPU last fetched from.
    chr_window: u8,
    /// Whether the image has CHR-ROM, and the work RAM size its header declares (the build gives
    /// every image at least 8 KiB; the reference's `ROM->PRGRAMSize` is the declared size).
    chr_rom: bool,
    prg_ram_len: usize,
    /// Derived by [`NrsVrc24::sync`].
    prg_out: [i32; 4],
    chr_out: [i32; 8],
    chr_ram8: bool,
    /// `mapper448.cpp`: the latch the board's NROM mode reads (`Latch::data`), and the mirroring
    /// that mode imposes.
    latch: u8,
    mirror: Option<NametableMirroring>,
    /// `mapper542.cpp` (JYV610): the console's 2 KiB nametable RAM, held here so that `$0C00-$0FFF`
    /// can show its second page (`SetCHR_NT1(3, 1)`) while `$D800` has set `map_ciram`; the
    /// nametables are served from it too (the `MagicFloor` arrangement, Q-163).
    ciram: Option<Box<[u8; 0x800]>>,
    map_ciram: bool,
    /// Mapper 544's board.
    fs306: Option<Fs306>,
}

impl NrsVrc24 {
    pub(crate) fn new(memory: &CartridgeMemory, mapper: i32) -> Self {
        let header = memory.rom().header();
        let mapper = u16::try_from(mapper).unwrap_or(0);
        let (vrc4, a0, a1) = match mapper {
            273 => (false, 0x04, 0x08),
            565 => (false, 0x08, 0x04),
            450 | 563 => (false, 0x01, 0x02),
            448 | 520 | 571 => (true, 0x04, 0x08),
            617 | 635 => (true, 0x05, 0x0A),
            544 => (true, 0x400, 0x800),
            _ => (true, 0x01, 0x02),
        };
        let mut board = Self {
            banks: windows_for(memory),
            mapper,
            sub: if header.is_nes20 {
                u8::try_from(header.submapper & 0x0F).unwrap_or(0)
            } else {
                0
            },
            vrc4,
            a0,
            a1,
            prg: [0, 1],
            chr: [0; 8],
            mirroring: 0,
            misc: 0,
            pins: 0,
            irq: VrcIrq::new(),
            own_irq: OwnIrq::default(),
            reg: 0,
            chr_window: 0,
            chr_rom: !memory.rom().chr_rom().is_empty(),
            // `mapper635.cpp` `sync`: `SetPRG_RAM8(0x6, 0)`, 8 KiB of RAM whatever the header says.
            prg_ram_len: if mapper == 635 {
                declared_prg_ram(header).max(0x2000)
            } else {
                declared_prg_ram(header)
            },
            prg_out: [0; 4],
            chr_out: [0; 8],
            chr_ram8: false,
            latch: 0,
            mirror: None,
            ciram: (mapper == 542).then(|| Box::new([0; 0x800])),
            map_ciram: false,
            fs306: (mapper == 544).then_some(Fs306::POWER_ON),
        };
        board.power_on();
        board.sync();
        board
    }

    /// `VRC24::reset(RESET_HARD)` and each kind's own.
    fn power_on(&mut self) {
        self.mirroring = 0;
        self.misc = 0;
        self.pins = 0;
        self.prg = [0, 1];
        self.chr = std::array::from_fn(|bank| u16::try_from(bank).unwrap_or(0));
        self.irq.reset();
        self.own_irq = OwnIrq::default();
        self.reg = 0;
        self.chr_window = 0;
        self.latch = 0;
        self.map_ciram = false;
        if self.fs306.is_some() {
            self.fs306 = Some(Fs306::POWER_ON);
        }
        if self.mapper == 571 {
            self.a0 = 0x04;
            self.a1 = 0x08;
        }
    }

    /// `VRC24::getPRGBank`.
    pub(crate) fn chip_prg(&self, bank: usize) -> i32 {
        let bank = if bank & 1 == 0 && self.misc & 2 != 0 {
            bank ^ 2
        } else {
            bank
        };
        if bank & 2 != 0 {
            0xFE | i32::from(bank & 1 != 0)
        } else {
            i32::from(self.prg[bank & 1])
        }
    }

    /// `VRC24::getCHRBank`: CHR register `bank`.
    pub(crate) fn chip_chr(&self, bank: usize) -> i32 {
        i32::from(self.chr[bank & 7])
    }

    /// The address lines wired to the chip's A0 and A1, for a board that moves them
    /// (`mapper445.cpp` `applyMode`).
    /// Makes the chip a VRC4 or a VRC2 (mapper 468 switches it).
    #[cfg(feature = "board-468")]
    pub(crate) fn set_vrc4(&mut self, vrc4: bool) {
        self.vrc4 = vrc4;
    }

    pub(crate) fn set_lines(&mut self, a0: u16, a1: u16) {
        self.a0 = a0;
        self.a1 = a1;
    }

    /// `VRC24::syncPRG(AND, OR)`.
    fn sync_prg(&mut self, and: i32, or: i32) {
        for slot in 0..4 {
            self.prg_out[slot] = (self.chip_prg(slot) & and) | or;
        }
    }

    /// `VRC24::syncCHR(AND, OR)`.
    fn sync_chr(&mut self, and: i32, or: i32) {
        for slot in 0..8 {
            self.chr_out[slot] = (i32::from(self.chr[slot]) & and) | or;
        }
    }

    fn prg16(&mut self, slot: usize, bank: i32) {
        self.prg_out[slot] = bank << 1;
        self.prg_out[slot + 1] = (bank << 1) | 1;
    }

    fn prg32(&mut self, bank: i32) {
        for slot in 0..4 {
            self.prg_out[slot] = (bank << 2) | i32::try_from(slot).unwrap_or(0);
        }
    }

    /// Each kind's `sync`.
    #[allow(clippy::too_many_lines)] // One arm per kind, as the reference has one file each.
    fn sync(&mut self) {
        self.chr_ram8 = false;
        self.mirror = None;
        let r = i32::from(self.reg);
        let sub = self.sub;
        match self.mapper {
            // `mapper450.cpp`: the microwire pins are the outer bank.
            450 => {
                let pins = i32::from(self.pins);
                self.sync_prg(0x0F, pins << 4);
                self.sync_chr(0x7F, pins << 7);
            }
            // `mapper520.cpp`: PRG A17 from D3 of the CHR register of the window last fetched.
            520 => {
                let window = usize::from(self.chr_window & 7);
                self.sync_prg(0x1F, (i32::from(self.chr[window]) << 2) & 0x20);
                self.sync_chr(0x07, 0);
            }
            // `mapper563.cpp`.
            563 => {
                let wide = sub == 0 || r & 0x02 != 0;
                let (pa, ca) = if wide { (0x1F, 0xFF) } else { (0x0F, 0x7F) };
                self.sync_prg(pa, (r << 4) & !pa);
                self.sync_chr(ca, (r << 7) & !ca);
            }
            // `mapper448.cpp`: D3 an NROM-256 mode on the latch, else UNROM-like modes on the
            // chip's first PRG register; CHR-RAM.
            448 => {
                if r & 0x08 != 0 {
                    self.prg32((i32::from(self.latch) & 0x07) | ((r << 2) & !0x07));
                    self.mirror = Some(if self.latch & 0x10 != 0 {
                        NametableMirroring::SingleScreenB
                    } else {
                        NametableMirroring::SingleScreenA
                    });
                } else if r & 0x04 != 0 {
                    self.prg16(0, (i32::from(self.prg[0]) & 0x0F) | ((r << 3) & !0x0F));
                    self.prg16(2, 0x0F | ((r << 3) & !0x0F));
                } else {
                    self.prg16(0, (i32::from(self.prg[0]) & 0x07) | (r << 3));
                    self.prg16(2, 0x07 | (r << 3));
                }
                self.chr_ram8 = true;
            }
            // `mapper570.cpp`: the CHR-RAM's one 8 KiB bank over the chip's CHR.
            570 => {
                self.sync_prg(0x0F, r << 4);
                self.sync_chr(0xFF, 0);
                self.chr_ram8 = true;
            }
            // `mapper571.cpp`: A0/A1 swap with the 256 KiB mode.
            571 => {
                let (pa, ca) = if r & 0x10 != 0 {
                    (0x1F, 0xFF)
                } else {
                    (0x0F, 0x7F)
                };
                if r & 0x20 != 0 {
                    self.sync_prg(pa, (r << 1) & !pa);
                } else if (sub == 0 && r & 0x06 != 0)
                    || (sub == 1 && r & 0x02 != 0 && r & 0x04 != 0)
                    || sub == 2
                {
                    self.prg32(r >> 1);
                } else {
                    self.prg16(0, r);
                    self.prg16(2, r);
                }
                self.sync_chr(ca, (r << 4) & !ca);
                (self.a0, self.a1) = if r & 0x10 != 0 { (8, 4) } else { (4, 8) };
            }
            // Lot MAPPERS-U (owner request, 2026-12-19): no known dump, written from
            // NintendulatorNRS and flagged untested (`registry::is_untested`).
            // `mapper635.cpp` (19-in-1): 128 KiB games, game slot 7 the second half of the one
            // 256 KiB game; the chip's PRG and CHR banks moved by `getPRGBank` / `getCHRBank`, and
            // D5-D4 swap the chip's A0 and A1.
            635 => {
                let pa = if r & 0x0E == 0x04 { 0x07F } else { 0x00F };
                let ca = if r & 0x0E == 0x00 { 0x3FF } else { 0x07F };
                let po = (r << 3) & !pa;
                let co = (r << 6) & !ca;
                for slot in 0..4 {
                    let result = self.chip_prg(slot);
                    let bank = (result & 0x0F) | if result & 0x10 != 0 { 0x70 } else { 0x20 };
                    self.prg_out[slot] = (bank & pa) | po;
                }
                for slot in 0..8 {
                    let result = i32::from(self.chr[slot]);
                    let bank = (result & 0x07F) | if result & 0x080 != 0 { 0x380 } else { 0 };
                    self.chr_out[slot] = (bank & ca) | co;
                }
                (self.a0, self.a1) = if r & 0x20 != 0 && r & 0x10 == 0 {
                    (0x0A, 0x05)
                } else {
                    (0x05, 0x0A)
                };
            }
            // `mapper617.cpp`: `sync1` on submapper 1, `sync0` otherwise.
            617 => {
                let (pa, ca, co) = if sub == 1 {
                    (
                        if r & 0x02 != 0 { 0x1F } else { 0x0F },
                        if r & 0x01 != 0 { 0x7F } else { 0xFF },
                        ((r << 8) & 0x100) | ((r << 6) & 0x080),
                    )
                } else {
                    (
                        if r & 0x04 != 0 { 0x1F } else { 0x0F },
                        if r & 0x02 != 0 { 0x7F } else { 0xFF },
                        r << 7,
                    )
                };
                self.sync_prg(pa, (r << 4) & !pa);
                self.sync_chr(ca, co & !ca);
            }
            // `mapper273.cpp`, `mapper565.cpp`: the chip alone (`syncCHR_ROM(0xFF, 0)`).
            // `mapper544.cpp`: `$C000` the board's bank, the CHR pages as the chip holds them
            // (RAM or ROM in `ppu_peek`).
            544 => {
                self.sync_prg(0x1F, 0);
                if let Some(board) = self.fs306 {
                    self.prg_out[2] = i32::from(board.cpu_c) & 0x1F;
                }
                self.sync_chr(0x1FF, 0);
            }
            // `mapper542.cpp`: nine-bit CHR banks.
            542 => {
                self.sync_prg(0x1F, 0);
                self.sync_chr(0x1FF, 0);
            }
            _ => {
                self.sync_prg(0x1F, 0);
                self.sync_chr(0xFF, 0);
            }
        }
        for (slot, bank) in self.prg_out.iter().enumerate() {
            self.banks.map_prg_8k(slot, *bank);
        }
        if self.chr_ram8 {
            self.banks.map_chr_8k(0);
        } else {
            for (slot, bank) in self.chr_out.iter().enumerate() {
                self.banks.map_chr_1k(slot, *bank);
            }
        }
    }

    /// `VRC24::syncMirror`.
    pub(crate) fn mirroring(&self) -> NametableMirroring {
        match self.mirroring & if self.vrc4 { 3 } else { 1 } {
            0 => NametableMirroring::Vertical,
            1 => NametableMirroring::Horizontal,
            2 => NametableMirroring::SingleScreenA,
            _ => NametableMirroring::SingleScreenB,
        }
    }

    fn apply(&mut self, memory: &mut CartridgeMemory) {
        self.sync();
        memory.set_mirroring(self.mirror.unwrap_or_else(|| self.mirroring()));
    }

    /// `VRC24::write`, `$8000-$FFFF`.
    pub(crate) fn write_chip(&mut self, address: u16, value: u8) {
        let offset = address & 0xFFF;
        let index = usize::from(offset & self.a0 != 0) | (usize::from(offset & self.a1 != 0) << 1);
        match address >> 12 {
            0x8 | 0xA => self.prg[usize::from((address >> 13) & 1)] = value,
            0x9 => {
                if !self.vrc4 || index == 0 {
                    self.mirroring = value;
                } else if index == 2 {
                    self.misc = value;
                }
            }
            0xF => {
                if self.vrc4 {
                    match index {
                        0 => self.irq.write_latch_nibble(value, false),
                        1 => self.irq.write_latch_nibble(value, true),
                        2 => self.irq.write_control(value),
                        _ => self.irq.acknowledge(),
                    }
                }
            }
            bank => {
                let register = (usize::from(bank - 0xB) << 1) | (index >> 1);
                let old = self.chr[register];
                self.chr[register] = if index & 1 != 0 {
                    (old & 0x00F) | (u16::from(value) << 4)
                } else {
                    (old & 0xFF0) | u16::from(value & 0x0F)
                };
            }
        }
    }

    /// The `$F000-$FFFF` IRQ a kind has instead of the chip's. Returns whether it took the write.
    fn write_own_irq(&mut self, address: u16, value: u8) -> bool {
        if address < 0xF000 {
            return false;
        }
        let irq = &mut self.own_irq;
        match self.mapper {
            // `mapper273.cpp` `writeIRQ`: A3 clear the counter, set the enable.
            273 => {
                if address & 8 == 0 {
                    irq.counter = u16::from(value);
                    irq.line = false;
                } else {
                    irq.enabled = value;
                    if value & 1 == 0 {
                        irq.prescaler = 0;
                        irq.mask = 0x7F;
                        irq.line = false;
                    }
                }
            }
            // `mapper563.cpp` `writeReg`: every write acknowledges.
            563 => {
                irq.line = false;
                match address & 0x1C {
                    0x0C => irq.enabled = 0,
                    0x08 => {
                        irq.enabled = 1;
                        irq.counter = 0;
                    }
                    0x18 => self.reg = u16::from(value),
                    0x1C => irq.counter = 0,
                    _ => {}
                }
            }
            // `mapper565.cpp` `writeIRQ`.
            565 => match address & 0x0C {
                0 => {
                    irq.counter = u16::from(value);
                    irq.prescaler = 0;
                    irq.line = false;
                }
                4 => irq.enabled = value,
                _ => {}
            },
            _ => return false,
        }
        true
    }

    /// The board's register below `$8000`.
    fn write_low(&mut self, address: u16) -> bool {
        let low = address & 0xFF;
        match self.mapper {
            // `mapper570.cpp`: `$5000-$5FFF`, the address.
            570 if (0x5000..=0x5FFF).contains(&address) => self.reg = low,
            // `mapper571.cpp` submapper 2: `$7000-$7FFF`, the address.
            571 if self.sub == 2 && (0x7000..=0x7FFF).contains(&address) => self.reg = low,
            _ => return false,
        }
        true
    }

    /// `VRC24::writeWRAM`'s board callback (`cbWrite6`).
    fn write_wram_callback(&mut self, address: u16) {
        let low = address & 0xFF;
        match self.mapper {
            571 if self.sub != 2 && self.reg & 1 == 0 => self.reg = low,
            617 if self.reg & 0x08 == 0 => self.reg = low,
            // `mapper635.cpp` `writeReg`: locked once D0 is set.
            635 if self.reg & 0x01 == 0 => self.reg = low,
            448 => self.reg = low,
            _ => {}
        }
    }

    /// Whether `$6000-$7FFF` holds the 8 KiB work RAM (`ROM->PRGRAMSize >= 8192`).
    const fn full_wram(&self) -> bool {
        self.prg_ram_len >= 0x2000
    }

    /// `$6000-$7FFF` reads in the reference's terms.
    #[allow(clippy::option_option)]
    fn read_6000(&self, memory: &CartridgeMemory, address: u16) -> Option<Option<u8>> {
        if !(0x6000..=0x7FFF).contains(&address) {
            return None;
        }
        // `mapper544.cpp`: the chip's RAM interface disconnected, 8 KiB of plain RAM.
        if self.mapper == 544 {
            let ram = memory.prg_ram();
            return Some((!ram.is_empty()).then(|| ram[usize::from(address & 0x1FFF) % ram.len()]));
        }
        // `mapper542.cpp`: `SetPRG_ROM8(6, 0x0F)`.
        if self.mapper == 542 {
            let rom = memory.rom().prg_rom();
            let banks = (rom.len() / 0x2000).max(1);
            return Some(
                rom.get((0x0F % banks) * 0x2000 + usize::from(address & 0x1FFF))
                    .copied(),
            );
        }
        let ram = memory.prg_ram();
        if self.full_wram() {
            return Some(Some(ram[usize::from(address & 0x1FFF) % ram.len()]));
        }
        if address >= 0x7000 {
            return Some(None);
        }
        if self.vrc4 {
            // `readWRAM`: `misc` D0 enables the small RAM.
            return Some(
                (self.misc & 1 != 0 && !ram.is_empty())
                    .then(|| ram[usize::from(address & 0xFFF) % ram.len()]),
            );
        }
        // `readMicrowire`: the pins.
        Some(Some(self.pins))
    }

    /// `mapper542.cpp`: the CIRAM byte a nametable address lands on through the chip's
    /// mirroring.
    fn ciram_offset(&self, address: u16) -> usize {
        let page = match self.mirroring() {
            NametableMirroring::Vertical => (address >> 10) & 1,
            NametableMirroring::Horizontal => (address >> 11) & 1,
            NametableMirroring::SingleScreenA => 0,
            _ => 1,
        };
        usize::from(page << 10 | (address & 0x3FF))
    }

    /// Mapper 544's CHR byte: the chip's page in CHR-RAM when the board's pattern matches it,
    /// else in CHR-ROM.
    fn read_fs306(&self, memory: &CartridgeMemory, board: Fs306, address: u16) -> u8 {
        let page = self.chr[usize::from(address >> 10) & 7];
        let offset = usize::from(address & 0x3FF);
        let chr = if board.is_ram(page) {
            memory.chr_ram()
        } else {
            memory.rom().chr_rom()
        };
        if chr.is_empty() {
            return 0;
        }
        let pages = (chr.len() / 0x400).max(1);
        chr[(usize::from(page) % pages) * 0x400 + offset]
    }

    /// Whether a pattern address is in the CIRAM window of mapper 542.
    const fn in_ciram_window(&self, address: u16) -> bool {
        self.map_ciram && address >= 0x0C00 && address < 0x1000
    }

    /// Whether `$8000-$FFFF` moves with the PPU's fetches.
    const fn prg_follows_ppu(&self) -> bool {
        self.mapper == 520
    }
}

impl Mapper for NrsVrc24 {
    banked!();

    fn mapper_number(&self) -> i32 {
        i32::from(self.mapper)
    }

    fn save_registers(&self, writer: &mut StateWriter) {
        writer.write_raw(&self.prg);
        for value in self.chr {
            writer.write_u16(value);
        }
        writer.write_u8(self.mirroring);
        writer.write_u8(self.misc);
        writer.write_u8(self.pins);
        self.irq.save_state(writer);
        let irq = self.own_irq;
        writer.write_u8(irq.enabled);
        writer.write_u16(irq.counter);
        writer.write_u8(irq.prescaler);
        writer.write_u8(irq.mask);
        writer.write_bool(irq.line);
        writer.write_u16(irq.prev_address);
        writer.write_u16(self.reg);
        writer.write_u8(self.chr_window);
        writer.write_u8(self.latch);
        if let Some(ciram) = self.ciram.as_deref() {
            writer.write_bool(self.map_ciram);
            writer.write_raw(ciram);
        }
        if let Some(board) = self.fs306 {
            writer.write_raw(&[board.mask, board.compare, board.cpu_c]);
            writer.write_raw(&board.nt);
        }
    }

    fn load_registers(&mut self, reader: &mut StateReader) -> Result<(), InvalidState> {
        reader.read_into(&mut self.prg)?;
        for value in &mut self.chr {
            *value = reader.read_u16()?;
        }
        self.mirroring = reader.read_u8()?;
        self.misc = reader.read_u8()?;
        self.pins = reader.read_u8()?;
        self.irq.load_state(reader)?;
        self.own_irq = OwnIrq {
            enabled: reader.read_u8()?,
            counter: reader.read_u16()?,
            prescaler: reader.read_u8()?,
            mask: reader.read_u8()?,
            line: reader.read_bool()?,
            prev_address: reader.read_u16()?,
        };
        self.reg = reader.read_u16()?;
        self.chr_window = reader.read_u8()?;
        self.latch = reader.read_u8()?;
        if let Some(ciram) = self.ciram.as_deref_mut() {
            self.map_ciram = reader.read_bool()?;
            reader.read_into(ciram)?;
        }
        if let Some(board) = self.fs306.as_mut() {
            let mut raw = [0; 3];
            reader.read_into(&mut raw)?;
            [board.mask, board.compare, board.cpu_c] = raw;
            reader.read_into(&mut board.nt)?;
        }
        self.sync();
        Ok(())
    }

    fn reset(&mut self, _memory: &mut CartridgeMemory) {
        self.power_on();
        self.sync();
    }

    fn irq_asserted(&self) -> bool {
        match self.mapper {
            273 | 563 | 565 => self.own_irq.line,
            _ => self.vrc4 && self.irq.asserted(),
        }
    }

    fn on_cpu_cycle(&mut self, _memory: &mut CartridgeMemory) {
        let irq = &mut self.own_irq;
        match self.mapper {
            // `mapper273.cpp` `cpuCycle`.
            273 => {
                if irq.enabled & 1 != 0 {
                    irq.prescaler = irq.prescaler.wrapping_add(1);
                    if irq.prescaler & irq.mask == 0 {
                        irq.mask = 0xFF;
                        irq.counter = (irq.counter + 1) & 0xFF;
                        irq.line = irq.counter == 0;
                    }
                }
            }
            // `mapper565.cpp` `cpuCycle`: a step every 112 cycles, on its 64th.
            565 => {
                if irq.enabled & 1 != 0 {
                    irq.prescaler = irq.prescaler.wrapping_add(1);
                    if irq.prescaler == 64 {
                        irq.counter = (irq.counter + 1) & 0xFF;
                        irq.line = irq.counter == 0;
                    }
                    if irq.prescaler == 112 {
                        irq.prescaler = 0;
                    }
                } else {
                    irq.prescaler = 0;
                    irq.line = false;
                }
            }
            563 => {}
            _ => {
                if self.vrc4 {
                    self.irq.step_cpu_cycle();
                }
            }
        }
    }

    /// `mapper563.cpp` `ppuCycle`: every sixteenth fall of A12; `mapper520.cpp` `trapCHRRead`.
    fn on_ppu_address_bus(&mut self, _memory: &mut CartridgeMemory, address: u16, _clock: i64) {
        match self.mapper {
            563 => {
                let irq = &mut self.own_irq;
                if irq.prev_address & 0x1000 != 0 && address & 0x1000 == 0 {
                    irq.counter = irq.counter.wrapping_add(1);
                    if irq.counter.trailing_zeros() >= 4 && irq.enabled != 0 {
                        irq.line = true;
                    }
                }
                irq.prev_address = address;
            }
            520 if address < 0x2000 => {
                let window = address.to_be_bytes()[0] >> 2;
                if window != self.chr_window {
                    self.chr_window = window;
                    self.sync();
                }
            }
            _ => {}
        }
    }

    fn ppu_irq_horizon(&self) -> Option<i64> {
        if self.mapper == 563 {
            None
        } else {
            Some(i64::MAX)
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
        if self.write_low(address) {
            self.apply(memory);
            return true;
        }
        if !(0x6000..=0x7FFF).contains(&address) {
            return false;
        }
        if self.mapper == 542 {
            return true;
        }
        if self.mapper == 544 {
            let ram = memory.prg_ram_mut();
            if !ram.is_empty() {
                let len = ram.len();
                ram[usize::from(address & 0x1FFF) % len] = value;
            }
            return true;
        }
        if self.full_wram() || (self.vrc4 && address < 0x7000 && self.misc & 1 != 0) {
            self.write_wram_callback(address);
            let ram = memory.prg_ram_mut();
            if !ram.is_empty() {
                let len = ram.len();
                ram[usize::from(address & 0x1FFF) % len] = value;
            }
        } else if !self.vrc4 && address < 0x7000 {
            // `writeMicrowire`.
            self.pins = value;
        }
        self.apply(memory);
        true
    }

    fn write_register(&mut self, memory: &mut CartridgeMemory, address: u16, value: u8) {
        if address < 0x8000 {
            return;
        }
        // `mapper448.cpp` `writeASIC`: the latch and the chip both.
        if self.mapper == 448 {
            self.latch = value;
        }
        // `mapper542.cpp` `writeCIRAMSwitch`: `$D800-$DFFF` maps the CIRAM page, `$E800-$EFFF`
        // the CHR-ROM back.
        if self.mapper == 542 && matches!(address >> 12, 0xD | 0xE) && address & 0x800 != 0 {
            self.map_ciram = address >> 12 == 0xD;
        } else if let Some(board) = self
            .fs306
            .as_mut()
            .filter(|_| address >> 12 == 0x9 && address & 0xC00 == 0xC00)
        {
            // `mapper544.cpp` `writeExtra`, the chip's external select (`$9C00`): A2 a nametable
            // page, else the `$C000` bank.
            if address & 4 != 0 {
                board.nt[usize::from(address & 3)] = value;
            } else {
                board.cpu_c = value;
            }
        } else if !self.write_own_irq(address, value) {
            self.write_chip(address, value);
        }
        self.apply(memory);
    }

    fn ppu_write(&mut self, memory: &mut CartridgeMemory, address: u16, value: u8) {
        // `mapper544.cpp` `interceptCHRWrite`: a write to a page with D7 set sets the pattern.
        if let Some(mut board) = self.fs306 {
            let page = self.chr[usize::from(address >> 10) & 7];
            if page & 0x80 != 0 {
                board.mask = if page & 0x10 != 0 {
                    0x00
                } else if page & 0x40 != 0 {
                    0xFE
                } else {
                    0xFC
                };
                board.compare = if page & 0x10 != 0 {
                    0xFF
                } else {
                    let index = ((page >> 1) & 1) | ((page >> 2) & 2) | ((page >> 4) & 4);
                    Fs306::COMPARE[usize::from(index)]
                };
                self.fs306 = Some(board);
            }
            if board.is_ram(page) {
                let ram = memory.chr_ram_mut();
                if !ram.is_empty() {
                    let pages = (ram.len() / 0x400).max(1);
                    let offset = (usize::from(page) % pages) * 0x400 + usize::from(address & 0x3FF);
                    ram[offset] = value;
                }
            }
            return;
        }
        if self.in_ciram_window(address) {
            if let Some(ciram) = self.ciram.as_deref_mut() {
                ciram[0x400 | usize::from(address & 0x3FF)] = value;
            }
            return;
        }
        if !self.chr_rom {
            self.banks.write_chr(address, value, memory.chr_ram_mut());
        }
    }

    fn ppu_peek(&self, memory: &CartridgeMemory, address: u16, _fetch: ChrFetch) -> u8 {
        if let Some(board) = self.fs306 {
            return self.read_fs306(memory, board, address);
        }
        if self.in_ciram_window(address) {
            if let Some(ciram) = self.ciram.as_deref() {
                return ciram[0x400 | usize::from(address & 0x3FF)];
            }
        }
        let chr_rom = memory.rom().chr_rom();
        self.banks.read_chr(
            address,
            if chr_rom.is_empty() {
                memory.chr_ram()
            } else {
                chr_rom
            },
        )
    }

    /// `None` on mapper 542, whose patterns can come from its CIRAM.
    fn chr_view<'m>(&self, memory: &'m CartridgeMemory) -> Option<ChrView<'m>> {
        if self.ciram.is_some() || self.fs306.is_some() {
            return None;
        }
        let chr_rom = memory.rom().chr_rom();
        let chr = if chr_rom.is_empty() {
            memory.chr_ram()
        } else {
            chr_rom
        };
        Some(ChrView::new(chr, &self.banks))
    }

    fn nametable_page(&self, table: i32) -> i32 {
        if self.ciram.is_some() {
            return crate::cartridges::Cartridge::SERVED_BY_CARTRIDGE;
        }
        // `mapper544.cpp`: `Mirror_Custom`, a VRAM page per table.
        if let Some(board) = self.fs306 {
            return i32::from(board.nt[usize::try_from(table).unwrap_or(0) & 3] & 3);
        }
        crate::cartridges::Cartridge::FOLLOW_MIRRORING
    }

    fn read_nametable(&self, _memory: &CartridgeMemory, address: u16) -> u8 {
        self.ciram
            .as_deref()
            .map_or(0, |ciram| ciram[self.ciram_offset(address)])
    }

    fn write_nametable(&mut self, _memory: &mut CartridgeMemory, address: u16, value: u8) {
        let offset = self.ciram_offset(address);
        if let Some(ciram) = self.ciram.as_deref_mut() {
            ciram[offset] = value;
        }
    }

    fn rom_windows(&self, memory: &CartridgeMemory) -> [usize; 4] {
        if self.prg_follows_ppu() {
            return [NO_ROM_WINDOW; 4];
        }
        self.banks.rom_windows(memory.rom().prg_rom().len())
    }

    fn cpu_read_override(&mut self, memory: &CartridgeMemory, address: u16) -> Option<Option<u8>> {
        self.cpu_peek_override(memory, address)
    }

    fn cpu_peek_override(&self, memory: &CartridgeMemory, address: u16) -> Option<Option<u8>> {
        self.read_6000(memory, address)
    }

    fn try_read_prg(&self, memory: &CartridgeMemory, address: u16) -> Option<u8> {
        if let Some(value) = self.read_6000(memory, address) {
            return value;
        }
        self.banks
            .read_prg(address, memory.rom().prg_rom(), memory.prg_ram())
    }
}
