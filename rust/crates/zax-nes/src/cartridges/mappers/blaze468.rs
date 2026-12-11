//! Mapper 468, the BlazePro FPGA multicarts (NES20DB lot 8).
//!
//! NintendulatorNRS `iNES/multi-ASIC/mapper468.cpp` (read, not copied) is the reference. Eight
//! sixteen-bit registers at `$5000-$57FF` (odd addresses the high byte) and an extra byte at
//! `$5702`; register 7's high nibble and the submapper pick one of about twenty boards the FPGA
//! becomes: MMC1, SUROM, MMC2, MMC3 (two mirrorings), MMC4, VRC1, VRC2/4 (four wirings), VRC3,
//! VRC6, VRC7, FME7, UNROM, Holy Diver, AxROM, BxROM, CNROM, GNROM, Color Dreams, Nanjing and
//! the SMB2J conversion. Registers 6 and 7 hold the outer PRG bank, ANDed and ORed over the
//! board's own; the CHR is the board's 256 KiB of RAM, the work RAM 8 KiB at `$6000`. A serial
//! scratch device at `$5300`/`$5600` keeps sixteen bytes and, on *Legendary Games of NES*,
//! answers from a lookup table.
//!
//! The chips are this build's own boards, all held for the board's lifetime as the reference
//! holds them: the one in force is hard-reset whenever register 7's low byte or the extra byte
//! is written (the MMC3 keeping its mirroring), and its banks are taken and remapped after each
//! event that can move them.
//!
//! Where this differs from the reference (FIDELITY-LEADS NS17): the VRC6, VRC7 and FME7 sound
//! is not mixed (the reference mixes it only behind its "bootleg expansion audio" option, off by
//! default); `$6000-$7FFF` stays work RAM in every mode, the FME7's ROM mapping there included;
//! the MMC2/MMC4 latches move when the fetch address is driven rather than after the byte, and
//! the one-screen MMC3 mode's A17 arrangement is approximated by one screen from CHR bank bit 7.
use super::{Fme7, Mapper, Mmc2, Vrc1, Vrc6, Vrc7};
use crate::cartridges::{BankWindows, CartridgeMemory, ChrFetch, ChrView};
use crate::state::{InvalidState, StateReader, StateWriter};
use crate::NametableMirroring;

use super::mmc3::Mmc3;
use super::nrs_mmc1::NrsMmc1;
use super::nrs_vrc24::NrsVrc24;

/// `lut509`, as its runs: the answer of the scratch device's write command on *Legendary Games
/// of NES 509-in-1*.
const LUT_RUNS: [(u16, u16); 15] = [
    (7, 72),
    (0, 1),
    (73, 90),
    (4, 4),
    (91, 129),
    (2, 3),
    (130, 139),
    (5, 5),
    (140, 236),
    (238, 254),
    (256, 256),
    (6, 6),
    (257, 347),
    (349, 508),
    (512, 517),
];

fn lut509(index: usize) -> u16 {
    let mut at = 0;
    for (first, last) in LUT_RUNS {
        let len = usize::from(last - first) + 1;
        if index < at + len {
            return first + u16::try_from(index - at).unwrap_or(0);
        }
        at += len;
    }
    0
}

/// The board the FPGA is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    Mmc1,
    Surom,
    Mmc2,
    Mmc3,
    Mmc3OneScreen,
    Mmc4,
    Vrc1,
    Vrc24,
    Vrc3,
    Vrc6,
    Vrc7,
    Fme7,
    Unrom,
    HolyDiver,
    Anrom,
    Bnrom,
    Cnrom,
    Gnrom,
    ColorDreams,
    Nanjing,
    Smb2j,
}

/// The chips, all of them, as the reference's globals.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Chips {
    mmc1: NrsMmc1,
    mmc2: Mmc2,
    mmc3: Mmc3,
    mmc4: Mmc2,
    vrc1: Vrc1,
    vrc24: NrsVrc24,
    vrc6: Vrc6,
    vrc7: Vrc7,
    fme7: Fme7,
}

impl Chips {
    fn new(memory: &CartridgeMemory) -> Self {
        Self {
            mmc1: NrsMmc1::new(memory, 468),
            mmc2: Mmc2::new(memory, 9),
            mmc3: Mmc3::new(memory, 468),
            mmc4: Mmc2::new(memory, 10),
            vrc1: Vrc1::new(memory, 75),
            vrc24: NrsVrc24::new(memory, 468),
            vrc6: Vrc6::new(memory, 24),
            vrc7: Vrc7::new(memory),
            fme7: Fme7::new(memory),
        }
    }

    fn all(&self) -> [&dyn Mapper; 9] {
        [
            &self.mmc1,
            &self.mmc2,
            &self.mmc3,
            &self.mmc4,
            &self.vrc1,
            &self.vrc24,
            &self.vrc6,
            &self.vrc7,
            &self.fme7,
        ]
    }

    fn all_mut(&mut self) -> [&mut dyn Mapper; 9] {
        [
            &mut self.mmc1,
            &mut self.mmc2,
            &mut self.mmc3,
            &mut self.mmc4,
            &mut self.vrc1,
            &mut self.vrc24,
            &mut self.vrc6,
            &mut self.vrc7,
            &mut self.fme7,
        ]
    }

    /// The chip a mode runs, `None` for the discrete ones.
    fn of(&self, mode: Mode) -> Option<&dyn Mapper> {
        Some(match mode {
            Mode::Mmc1 | Mode::Surom => &self.mmc1,
            Mode::Mmc2 => &self.mmc2,
            Mode::Mmc3 | Mode::Mmc3OneScreen => &self.mmc3,
            Mode::Mmc4 => &self.mmc4,
            Mode::Vrc1 => &self.vrc1,
            Mode::Vrc24 => &self.vrc24,
            Mode::Vrc6 => &self.vrc6,
            Mode::Vrc7 => &self.vrc7,
            Mode::Fme7 => &self.fme7,
            _ => return None,
        })
    }

    fn of_mut(&mut self, mode: Mode) -> Option<&mut dyn Mapper> {
        Some(match mode {
            Mode::Mmc1 | Mode::Surom => &mut self.mmc1,
            Mode::Mmc2 => &mut self.mmc2,
            Mode::Mmc3 | Mode::Mmc3OneScreen => &mut self.mmc3,
            Mode::Mmc4 => &mut self.mmc4,
            Mode::Vrc1 => &mut self.vrc1,
            Mode::Vrc24 => &mut self.vrc24,
            Mode::Vrc6 => &mut self.vrc6,
            Mode::Vrc7 => &mut self.vrc7,
            Mode::Fme7 => &mut self.fme7,
            _ => return None,
        })
    }
}

/// `SerialLatch`, the scratch device.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Scratch {
    data: [u8; 16],
    command: u8,
    state: u8,
    clock: bool,
    output: bool,
}

impl Scratch {
    fn set_pins(&mut self, select: bool, clock: bool, data: bool) {
        if select {
            self.state = 0;
        } else if !self.clock && clock {
            if self.state < 8 {
                self.command = (self.command << 1) | u8::from(data);
                self.state += 1;
                if self.state == 8 && !matches!(self.command & 0xF0, 0x50 | 0xA0) {
                    self.state = 0;
                }
            } else {
                let mask = 1_u16 << (15 - self.state);
                let address = usize::from(self.command & 0x0F);
                let lut_address = usize::from(self.data[0] | self.data[1])
                    | usize::from(self.data[2]) << 8;
                if self.command & 0xF0 == 0xA0 {
                    #[allow(clippy::cast_possible_truncation)] // An 8-bit mask here.
                    let byte_mask = mask as u8;
                    self.data[address] =
                        (self.data[address] & !byte_mask) | if data { byte_mask } else { 0 };
                    let shift = if address & 1 != 0 { 0 } else { 8 };
                    self.output = (lut509(lut_address & 0x1FF) >> shift) & mask != 0;
                } else if self.command & 0xF0 == 0x50 {
                    self.output = u16::from(self.data[address]) & mask != 0;
                }
                self.state += 1;
                if self.state == 16 {
                    self.state = 0;
                }
            }
        }
        self.clock = clock;
    }
}

/// The board.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Blaze468 {
    banks: BankWindows,
    sub: u8,
    reg: [u16; 8],
    extra: u8,
    scratch: Scratch,
    mode: Mode,
    prg_and: i32,
    chips: Box<Chips>,
    /// The MMC3's last `$A000`, for the one-screen mode's mirroring.
    a000: u8,
    /// `Latch::data` and `Latch::addr` of the discrete modes.
    latch: u8,
    latch_address: u16,
    /// Nanjing's CHR split: PPU A9 latched on A13's rise.
    pa09: bool,
    pa13: bool,
    irq: bool,
}

impl Blaze468 {
    pub(crate) fn new(memory: &CartridgeMemory) -> Self {
        let header = memory.rom().header();
        let mut board = Self {
            banks: super::windows_for(memory),
            sub: if header.is_nes20 {
                u8::try_from(header.submapper & 0x0F).unwrap_or(0)
            } else {
                0
            },
            reg: [0; 8],
            extra: 0,
            scratch: Scratch {
                data: [0; 16],
                command: 0,
                state: 0,
                clock: true,
                output: true,
            },
            mode: Mode::Mmc1,
            prg_and: 0,
            chips: Box::new(Chips::new(memory)),
            a000: 0,
            latch: 0,
            latch_address: 0,
            pa09: false,
            pa13: false,
            irq: false,
        };
        // `reset`'s registers; the chips are fresh already.
        board.reg[6] = 0;
        board.reg[7] = 0xFF0F;
        board.extra = 0x10;
        let _ = board.select_mode();
        let _ = board.sync_banks();
        board
    }

    /// `reset`.
    fn power_on(&mut self, memory: &mut CartridgeMemory) {
        self.reg[6] = 0;
        self.reg[7] = 0xFF0F;
        self.extra = 0x10;
        self.apply_mapper(memory);
        self.sync(memory);
    }

    /// `applyMapper`: the board register 7 and the submapper select, its chip hard-reset.
    #[allow(clippy::too_many_lines)] // One arm per board, as the reference has.
    fn apply_mapper(&mut self, memory: &mut CartridgeMemory) {
        let mirroring = memory.mirroring;
        let hard = self.select_mode();
        if let Some(chip) = self.chips.of_mut(self.mode) {
            chip.reset(memory);
        }
        if !hard {
            memory.set_mirroring(mirroring);
        }
    }

    /// The board of register 7 and the submapper, and its masks. Returns whether its chip is
    /// hard-reset (every chip but the MMC3, which the reference soft-resets to keep the
    /// mirroring; its registers go back all the same).
    #[allow(clippy::too_many_lines)] // One arm per board of the fusemap.
    fn select_mode(&mut self) -> bool {
        let fusemap = (self.sub << 4) | (self.reg[7] >> 4).to_le_bytes()[0] & 0x0F;
        let flags = i32::from(self.reg[7] & 0x0F);
        let extra2 = self.extra & 2 != 0;
        self.irq = false;
        let pick = |b: bool, yes: i32, no: i32| if b { yes } else { no };
        match fusemap {
            0x50 => {
                self.prg_and = pick(flags & 2 != 0, pick(extra2, 0x07, 0x0F), 0x1F);
                self.mode = Mode::Fme7;
            }
            0x00 | 0x01 | 0x32 => {
                self.prg_and = pick(flags & 2 != 0, pick(flags & 8 != 0, 0x03, 0x07), 0x0F);
                self.mode = if fusemap & 1 != 0 {
                    Mode::Surom
                } else {
                    Mode::Mmc1
                };
            }
            0x0A => {
                self.prg_and = 0x0F;
                self.mode = Mode::Mmc2;
            }
            0x08 => {
                self.prg_and = pick(flags & 2 != 0, 0x07, 0x0F);
                self.mode = Mode::Mmc4;
            }
            0x09 | 0x0B | 0x17 | 0x37 => {
                self.prg_and = if fusemap == 0x0B || (fusemap == 0x17 && self.reg[7] & 2 == 0) {
                    0x1F
                } else {
                    pick(self.reg[7] & 2 != 0, 0x07, 0x0F)
                };
                if flags & 8 != 0 {
                    self.mode = Mode::Unrom;
                    self.latch = 0;
                    self.latch_address = 0;
                } else {
                    self.mode = Mode::HolyDiver;
                }
            }
            0x04 | 0x06 | 0x14 | 0x16 => {
                self.prg_and = if fusemap == 0x06 || fusemap == 0x16 {
                    0x0F
                } else {
                    pick(flags & 2 != 0, 0x03, 0x07)
                };
                self.mode = if flags & 8 != 0 {
                    Mode::Bnrom
                } else {
                    Mode::Anrom
                };
                self.latch = 0;
                self.latch_address = 0;
            }
            0x05 | 0x15 => {
                self.mode = Mode::Cnrom;
                self.reg[0] = 0;
                self.reg[1] = 0;
                self.reg[2] = 0;
            }
            0x0C | 0x0D | 0x1C | 0x1D => {
                self.prg_and = pick(flags & 8 != 0, 1, 3);
                self.mode = if self.reg[6] & 0x1000 != 0 {
                    Mode::Gnrom
                } else {
                    Mode::ColorDreams
                };
                self.latch = 0;
                self.latch_address = 0;
            }
            0x20..=0x23 => {
                self.prg_and = pick(flags & 2 != 0, 0x0F, 0x1F);
                self.mode = Mode::Vrc24;
                let chip = &mut self.chips.vrc24;
                if fusemap & 2 != 0 {
                    chip.set_lines(2, 1);
                } else {
                    chip.set_lines(1, 2);
                }
                chip.set_vrc4(fusemap & 1 != 0);
            }
            0x30 | 0x31 => {
                self.prg_and = pick(flags & 2 != 0, 0x0F, 0x1F);
                self.mode = Mode::Vrc6;
            }
            0x40 | 0x41 => {
                self.prg_and = pick(
                    flags & 8 != 0,
                    pick(flags & 4 != 0, pick(flags & 2 != 0, 0x0F, 0x1F), 0x3F),
                    0x7F,
                );
                if fusemap == 0x40 {
                    self.mode = Mode::Vrc1;
                } else {
                    self.mode = Mode::Vrc7;
                }
            }
            0x44 => {
                self.prg_and = 0x07;
                self.mode = Mode::Vrc3;
            }
            0x0E | 0x1E => {
                self.reg[..4].fill(0);
                self.mode = Mode::Nanjing;
            }
            0x07 => {
                self.reg[0] = 0;
                self.reg[1] = 0;
                self.reg[2] = 0;
                self.mode = Mode::Smb2j;
            }
            // `0x10`-`0x12` and anything unknown: the MMC3.
            _ => {
                self.prg_and = pick(
                    flags & 8 != 0,
                    pick(
                        flags & 4 != 0,
                        pick(flags & 2 != 0, pick(extra2, 0x07, 0x0F), 0x1F),
                        0x3F,
                    ),
                    0x7F,
                );
                self.mode = if fusemap == 0x12 {
                    Mode::Mmc3OneScreen
                } else {
                    Mode::Mmc3
                };
                return false;
            }
        }
        true
    }

    /// `sync`: the outer bank, then the board's own.
    fn sync(&mut self, memory: &mut CartridgeMemory) {
        if let Some(mirroring) = self.sync_banks() {
            memory.set_mirroring(mirroring);
        }
    }

    /// The windows of the board in force; the mirroring the board imposes, `None` when its
    /// chip keeps its own.
    #[allow(clippy::too_many_lines)] // One arm per board, as the reference has.
    fn sync_banks(&mut self) -> Option<NametableMirroring> {
        let r = self.reg.map(i32::from);
        let mut prg_or = if self.sub == 1 {
            ((i32::from(self.extra) << 9) & 0x2000) | ((r[7] >> 3) & 0x1FE0) | ((r[7] << 4) & 0x10)
        } else {
            ((r[6] << 1) & 0x2000) | ((r[7] >> 3) & 0x1FE0) | ((r[7] << 4) & 0x10)
        };
        let and = self.prg_and;
        let h_or_v = |horizontal: bool| {
            if horizontal {
                NametableMirroring::Horizontal
            } else {
                NametableMirroring::Vertical
            }
        };
        // The chip's banks, remapped as `syncPRG(AND, OR)` / `syncCHR(AND, 0)` would.
        let chip_mode = matches!(
            self.mode,
            Mode::Mmc1
                | Mode::Surom
                | Mode::Mmc2
                | Mode::Mmc3
                | Mode::Mmc3OneScreen
                | Mode::Mmc4
                | Mode::Vrc1
                | Mode::Vrc24
                | Mode::Vrc6
                | Mode::Vrc7
                | Mode::Fme7
        );
        if chip_mode {
            if let Some(banks) = self.chips.of(self.mode).and_then(Mapper::banks) {
                self.banks = banks.clone();
            }
            let (and8, or8, chr_and) = match self.mode {
                Mode::Mmc1 => {
                    prg_or = (prg_or >> 1) | (r[7] & 6);
                    ((and << 1) | 1, (prg_or & !and) << 1, 0x7F)
                }
                Mode::Surom => {
                    prg_or >>= 1;
                    let a18 = self.chips.mmc1.chr_bank(0) & 0x10;
                    ((0x0F << 1) | 1, (a18 | (prg_or & !0x1F)) << 1, 0x07)
                }
                Mode::Mmc4 => {
                    prg_or >>= 1;
                    ((and << 1) | 1, (prg_or & !and) << 1, 0x7F)
                }
                Mode::Mmc3 | Mode::Mmc3OneScreen => {
                    if self.extra & 1 != 0 {
                        prg_or |= 0x0C;
                    }
                    let chr = if self.mode == Mode::Mmc3 && r[7] & 0x10 != 0 {
                        0xFF
                    } else {
                        0x7F
                    };
                    (and, prg_or & !and, chr)
                }
                Mode::Fme7 => (and, prg_or & !and, if r[7] & 8 != 0 { 0xFF } else { 0x7F }),
                Mode::Mmc2 | Mode::Vrc1 => (and, prg_or & !and, 0x7F),
                _ => (and, prg_or & !and, 0xFF),
            };
            self.banks.remap_prg_banks(and8, or8);
            self.banks.remap_chr_banks(chr_and, 0);
            if self.mode == Mode::Mmc3OneScreen {
                return Some(match self.a000 & 3 {
                    0 => NametableMirroring::Vertical,
                    1 => NametableMirroring::Horizontal,
                    2 if self.chips.mmc3.bank_register(0) & 0x80 != 0 => {
                        NametableMirroring::SingleScreenB
                    }
                    2 => NametableMirroring::SingleScreenA,
                    _ => NametableMirroring::SingleScreenB,
                });
            }
            return None;
        }
        let latch = i32::from(self.latch);
        let mut mirror = None;
        match self.mode {
            Mode::Vrc3 => {
                prg_or >>= 1;
                self.banks.map_prg_16k(0, (r[3] & and) | (prg_or & !and));
                self.banks.map_prg_16k(2, and | (prg_or & !and));
                self.banks.map_chr_8k(0);
                mirror = Some(h_or_v(r[7] & 4 != 0));
            }
            Mode::Unrom => {
                // The reference's patch for *Portopia Serial Murder Case* (#282).
                if self.latch_address == 0xA000 && self.latch == 0 && r[7] & 0xFF == 0x9E {
                    self.latch = 6;
                }
                let latch = i32::from(self.latch);
                prg_or >>= 1;
                self.banks.map_prg_16k(0, (latch & and) | (prg_or & !and));
                self.banks.map_prg_16k(2, and | (prg_or & !and));
                self.banks.map_chr_8k(0);
                mirror = Some(h_or_v(r[7] & 4 != 0));
            }
            Mode::HolyDiver => {
                prg_or >>= 1;
                self.banks.map_prg_16k(0, (r[2] & and) | (prg_or & !and));
                self.banks.map_prg_16k(2, and | (prg_or & !and));
                self.banks.map_chr_8k((r[0] >> 1) & 0x0F);
                mirror = Some(h_or_v(r[0] & 1 != 0));
            }
            Mode::Anrom => {
                prg_or >>= 2;
                self.banks.map_prg_32k((latch & and) | (prg_or & !and));
                self.banks.map_chr_8k(0);
                mirror = Some(if latch & 0x10 != 0 {
                    NametableMirroring::SingleScreenB
                } else {
                    NametableMirroring::SingleScreenA
                });
            }
            Mode::Bnrom => {
                prg_or >>= 2;
                self.banks.map_prg_32k((latch & and) | (prg_or & !and));
                self.banks.map_chr_8k(0);
                mirror = Some(h_or_v(r[7] & 4 != 0));
            }
            Mode::Cnrom => {
                if r[7] & 2 != 0 {
                    prg_or &= !0x0F;
                    let bank = ((r[2] << 1) & 0x0E) | (r[7] & 1) | ((prg_or >> 1) & !0x0F);
                    self.banks.map_prg_16k(0, bank);
                    self.banks.map_prg_16k(2, bank);
                    self.banks.map_chr_8k(r[0] & 3);
                } else {
                    self.banks.map_prg_32k((r[2] & 7) | (prg_or >> 2));
                    self.banks.map_chr_8k(r[0] & 15);
                }
                mirror = Some(if r[7] & 8 != 0 {
                    h_or_v(r[7] & 4 != 0)
                } else if r[1] & 0x10 != 0 {
                    NametableMirroring::SingleScreenB
                } else {
                    NametableMirroring::SingleScreenA
                });
            }
            Mode::Gnrom | Mode::ColorDreams => {
                prg_or = (prg_or >> 2) | if r[7] & 4 != 0 { 2 } else { 0 };
                let (prg, chr) = if self.mode == Mode::Gnrom {
                    (latch >> 4, latch & 15)
                } else {
                    (latch, (latch >> 4) & 15)
                };
                self.banks.map_prg_32k((prg & and) | (prg_or & !and));
                self.banks.map_chr_8k(chr);
                mirror = Some(h_or_v(r[7] & 0x10 != 0));
            }
            Mode::Nanjing => {
                let bank = ((r[2] << 4) & 0x30)
                    | (r[0] & 0x0F)
                    | if r[3] & 4 != 0 { 0 } else { 3 }
                    | (prg_or >> 2);
                self.banks.map_prg_32k(bank);
                self.banks.map_chr_8k(0);
                mirror = Some(h_or_v(r[7] & 4 != 0));
            }
            Mode::Smb2j => {
                prg_or |= r[7] & 8;
                self.banks.map_prg_8k(0, 4 | prg_or);
                self.banks.map_prg_8k(1, 5 | prg_or);
                self.banks.map_prg_8k(2, (r[2] & 7) | prg_or);
                self.banks.map_prg_8k(3, 7 | prg_or);
                self.banks.map_chr_8k(0);
                mirror = Some(h_or_v(r[7] & 4 != 0));
            }
            _ => {}
        }
        mirror
    }

    /// `writeReg`, `$5000-$5FFF`.
    fn write_reg(&mut self, memory: &mut CartridgeMemory, address: u16, value: u8) {
        let low = address & 0xFFF;
        if self.reg[6] & 0x8000 != 0 && low >= 0x600 {
            return;
        }
        if low >= 0x700 && low & 2 != 0 {
            self.extra = value;
            self.apply_mapper(memory);
            self.sync(memory);
            return;
        }
        let index = usize::from((low >> 8) & 7);
        self.reg[index] = if low & 1 != 0 {
            (self.reg[index] & 0x00FF) | (u16::from(value) << 8)
        } else {
            (self.reg[index] & 0xFF00) | u16::from(value)
        };
        if index == 7 && low & 1 == 0 {
            self.apply_mapper(memory);
        }
        let pins = |r: u16, select: u16| (r & select != 0, r & 0x0200 != 0, r & 0x0100 != 0);
        if index == 3 && self.sub == 0 {
            let (select, clock, data) = pins(self.reg[3], 0x0400);
            self.scratch.set_pins(select, clock, data);
        }
        if index == 6 && self.sub == 1 {
            let (select, clock, data) = pins(self.reg[6], 0x1000);
            self.scratch.set_pins(select, clock, data);
        }
        self.sync(memory);
    }

    /// `readReg`; `None` the open bus, else the byte with the open bus's other bits to merge.
    fn read_reg(&self, address: u16) -> Option<(u8, u8)> {
        match address & 0xFFF {
            0x030 => Some((0x02, 0xFF)),
            0x301 | 0x601 => Some((u8::from(self.scratch.output) << 7, 0x7F)),
            _ => None,
        }
    }

    /// The board's own `$8000-$FFFF` writes; `false` when the chip takes them.
    fn write_discrete(&mut self, address: u16, value: u8) -> bool {
        let bank = address >> 12;
        match self.mode {
            Mode::Unrom | Mode::Anrom | Mode::Bnrom | Mode::Gnrom | Mode::ColorDreams => {
                self.latch = value;
                self.latch_address = address;
            }
            Mode::HolyDiver => {
                let index = if bank < 0xC { 0 } else { 2 };
                self.reg[index] = u16::from(value);
            }
            Mode::Cnrom => match bank {
                0x9 if self.reg[7].trailing_zeros() >= 4 => self.reg[1] = u16::from(value),
                0x8..=0xB => self.reg[0] = u16::from(value),
                0xE | 0xF => self.reg[2] = u16::from(value),
                _ => {}
            },
            Mode::Smb2j => match bank {
                0x8..=0xB => self.reg[0] = u16::from(bank & 2 != 0),
                0xE | 0xF => self.reg[2] = u16::from(value),
                _ => {}
            },
            Mode::Vrc3 => match bank {
                0x8..=0xB => {
                    let shift = (bank << 2) & 0xC;
                    self.reg[1] = (self.reg[1] & !(0xF << shift)) | (u16::from(value & 0xF) << shift);
                }
                0xC => {
                    self.reg[2] = u16::from(value);
                    if self.reg[2] & 2 != 0 {
                        self.reg[0] = self.reg[1];
                    }
                    self.irq = false;
                }
                0xD => {
                    self.reg[2] = (self.reg[2] & !2) | ((self.reg[2] << 1) & 1);
                    self.irq = false;
                }
                0xF => self.reg[3] = u16::from(value),
                _ => {}
            },
            Mode::Nanjing => {}
            _ => return false,
        }
        true
    }

    /// The chip's IRQ, or the board's own.
    fn line(&self) -> bool {
        self.irq || self.chips.of(self.mode).is_some_and(Mapper::irq_asserted)
    }

    /// Whether a chip latches its CHR banks on the fetches (MMC2, MMC4).
    const fn latches_chr(&self) -> bool {
        matches!(self.mode, Mode::Mmc2 | Mode::Mmc4)
    }
}

impl Mapper for Blaze468 {
    banked!();

    fn mapper_number(&self) -> i32 {
        468
    }

    fn save_registers(&self, writer: &mut StateWriter) {
        for value in self.reg {
            writer.write_u16(value);
        }
        writer.write_u8(self.extra);
        writer.write_raw(&self.scratch.data);
        writer.write_raw(&[self.scratch.command, self.scratch.state, self.latch]);
        writer.write_bool(self.scratch.clock);
        writer.write_bool(self.scratch.output);
        writer.write_u16(self.latch_address);
        writer.write_bool(self.pa09);
        writer.write_bool(self.pa13);
        writer.write_bool(self.irq);
        writer.write_u8(self.a000);
        for chip in self.chips.all() {
            chip.save_registers(writer);
        }
    }

    fn load_registers(&mut self, reader: &mut StateReader) -> Result<(), InvalidState> {
        for value in &mut self.reg {
            *value = reader.read_u16()?;
        }
        self.extra = reader.read_u8()?;
        reader.read_into(&mut self.scratch.data)?;
        let mut raw = [0; 3];
        reader.read_into(&mut raw)?;
        [self.scratch.command, self.scratch.state, self.latch] = raw;
        self.scratch.clock = reader.read_bool()?;
        self.scratch.output = reader.read_bool()?;
        self.latch_address = reader.read_u16()?;
        self.pa09 = reader.read_bool()?;
        self.pa13 = reader.read_bool()?;
        self.irq = reader.read_bool()?;
        self.a000 = reader.read_u8()?;
        for chip in self.chips.all_mut() {
            chip.load_registers(reader)?;
        }
        // The board register 7 picks, without what a write of it clears.
        let (reg, latch, latch_address, irq) = (self.reg, self.latch, self.latch_address, self.irq);
        let _ = self.select_mode();
        (self.reg, self.latch, self.latch_address, self.irq) = (reg, latch, latch_address, irq);
        let _ = self.sync_banks();
        Ok(())
    }

    fn reset(&mut self, memory: &mut CartridgeMemory) {
        self.power_on(memory);
    }

    fn irq_asserted(&self) -> bool {
        self.line()
    }

    fn on_cpu_cycle(&mut self, memory: &mut CartridgeMemory) {
        if let Some(chip) = self.chips.of_mut(self.mode) {
            chip.on_cpu_cycle(memory);
        }
        match self.mode {
            // `cpuCycle_SMB2J`.
            Mode::Smb2j => {
                if self.reg[0] != 0 {
                    self.reg[1] = self.reg[1].wrapping_add(1);
                    self.irq = self.reg[1] & 0x1000 != 0;
                } else {
                    self.irq = false;
                    self.reg[1] = 0;
                }
            }
            // `cpuCycle_VRC3`.
            Mode::Vrc3 if self.reg[2] & 2 != 0 => {
                let mask = if self.reg[2] & 4 != 0 { 0xFF } else { 0xFFFF };
                if self.reg[0] & mask == mask {
                    self.reg[0] = self.reg[1];
                    self.irq = true;
                } else {
                    self.reg[0] = self.reg[0].wrapping_add(1);
                }
            }
            _ => {}
        }
    }

    fn on_ppu_address_bus(&mut self, memory: &mut CartridgeMemory, address: u16, clock: i64) {
        if self.mode == Mode::Nanjing {
            // `checkCHRSplit`: PPU A9 latched on A13's rise.
            let a13 = address & 0x2000 != 0;
            if !self.pa13 && a13 {
                self.pa09 = address & 0x200 != 0;
            }
            self.pa13 = a13;
            return;
        }
        let latches = self.latches_chr();
        let Some(chip) = self.chips.of_mut(self.mode) else {
            return;
        };
        chip.on_ppu_address_bus(memory, address, clock);
        if latches && address < 0x2000 {
            let _ = chip.ppu_read(memory, address, ChrFetch::Background);
            let _ = self.sync_banks();
        }
    }

    fn ppu_irq_horizon(&self) -> Option<i64> {
        None
    }

    fn cpu_read_override(&mut self, memory: &CartridgeMemory, address: u16) -> Option<Option<u8>> {
        self.cpu_peek_override(memory, address)
    }

    fn cpu_peek_override(&self, _memory: &CartridgeMemory, address: u16) -> Option<Option<u8>> {
        if !(0x5000..0x6000).contains(&address) {
            return None;
        }
        // The open bus's bits are the caller's to merge: the bits the board drives are given,
        // the others read as the open bus would (`None` when the board drives none).
        Some(self.read_reg(address).map(|(value, _)| value))
    }

    fn intercept_cpu_write(
        &mut self,
        memory: &mut CartridgeMemory,
        address: u16,
        value: u8,
    ) -> bool {
        if (0x5000..0x6000).contains(&address) {
            self.write_reg(memory, address, value);
            return true;
        }
        false
    }

    fn write_register(&mut self, memory: &mut CartridgeMemory, address: u16, value: u8) {
        if address < 0x8000 {
            return;
        }
        if matches!(self.mode, Mode::Mmc3 | Mode::Mmc3OneScreen) && address & 0xE001 == 0xA000 {
            self.a000 = value;
        }
        if !self.write_discrete(address, value) {
            if let Some(chip) = self.chips.of_mut(self.mode) {
                chip.write_register(memory, address, value);
            }
        }
        self.sync(memory);
    }

    fn prg_ram_enabled(&self) -> bool {
        true
    }

    fn prg_ram_writable(&self) -> bool {
        true
    }

    fn ppu_peek(&self, memory: &CartridgeMemory, address: u16, _fetch: ChrFetch) -> u8 {
        let mut address = address;
        // `interceptPPURead`: Nanjing's 4 KiB split on the latched A9.
        if self.mode == Mode::Nanjing && self.reg[0] & 0x80 != 0 && !self.pa13 {
            let slot = ((address >> 10) & 3) | if self.pa09 { 4 } else { 0 };
            address = (slot << 10) | (address & 0x3FF);
        }
        self.banks.read_chr(address, memory.chr_ram())
    }

    fn ppu_write(&mut self, memory: &mut CartridgeMemory, address: u16, value: u8) {
        self.banks.write_chr(address, value, memory.chr_ram_mut());
    }

    fn chr_view<'m>(&self, _memory: &'m CartridgeMemory) -> Option<ChrView<'m>> {
        None
    }

    fn nametable_page(&self, table: i32) -> i32 {
        if self.mode == Mode::Vrc6 {
            return self.chips.vrc6.nametable_page(table);
        }
        crate::cartridges::Cartridge::FOLLOW_MIRRORING
    }
}
