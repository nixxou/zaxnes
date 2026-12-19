//! Lot NES20DB step 8: the discrete-logic multicarts NintendulatorNRS builds on its `Latch`
//! helper (`Hardware/h_Latch.cpp`, read, not copied): a latch of the last `$8000-$FFFF` write's
//! address and data, sometimes a register or two below `$8000`, and a `sync` that turns them into
//! banks. Each kind's `sync` is that of the NintendulatorNRS file it names, written against the
//! small vocabulary of [`Sync`], which keeps the reference's own calls (`SetPRG_ROM16`,
//! `SetCHR_RAM8`, `Mirror_H`, `SetPRG_OB4`, `protectCHRRAM`...) one for one.
//!
//! The DIP switches the reference reads (`ROM->dipValue`) are the cartridge's switch word
//! (lot 10i, [`crate::cartridge_switches`]), all off for a game the switch table does not list.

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
    /// The DIP switches on D0-D2 over open bus (`mapper482.cpp` `readPad`).
    Dip3,
}

/// A C `bool` as the reference does arithmetic with it.
const fn b(cond: bool) -> i32 {
    if cond {
        1
    } else {
        0
    }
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
    /// The DIP switches (`ROM->dipValue`): the cartridge's switch word (lot 10i), all off
    /// for a game the switch table does not list.
    dip: u32,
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
            dip: memory.switches().unwrap_or(0),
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
    /// The low byte of the switch word, what a read of the switches answers.
    const fn dip_byte(&self) -> u8 {
        self.dip.to_le_bytes()[0]
    }

    fn power_on_registers(&mut self) {
        self.addr = 0;
        self.data = 0;
        self.reg = [0; 4];
        // `mapper277.cpp` `reset`.
        if self.mapper == 277 {
            self.data = 0x08;
        }
        // `mapper634.cpp` `reset`.
        if self.mapper == 634 {
            self.data = 0x80;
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

    /// Every `$8000-$FFFF` slot open bus (`SetPRG_OB4(0x8…0xF)`).
    fn open_all(&mut self) {
        for slot in 0x8..=0xF {
            self.ob4(slot);
        }
    }

    fn chr8(&mut self, bank: i32) {
        self.banks.map_chr_8k(bank);
    }

    fn ob4(&mut self, slot: u16) {
        self.state.open |= 1 << slot;
        if (6..8).contains(&slot) {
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

    /// The four mirrorings of D6-D7 (`mapper485.cpp`, `mapper489.cpp`).
    fn mirror_four(&mut self, mode: i32) {
        self.mirror(match mode & 3 {
            0 => NametableMirroring::SingleScreenA,
            1 => NametableMirroring::Vertical,
            2 => NametableMirroring::Horizontal,
            _ => NametableMirroring::SingleScreenB,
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
            // `mapper549.cpp` (KS-7016B, an FDS conversion, played here without the FDS sound the
            // reference adds behind its bootleg option): the latched address picks the `$6000`
            // ROM bank.
            549 => {
                self.prg8(0x6, (a >> 2) | if a & 0x20 != 0 { 0x04 } else { 0 });
                self.prg32(2);
                self.chr8(0);
            }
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
            // Lot MAPPERS-U (owner request, 2026-12-19): boards with no known dump, written from
            // NintendulatorNRS and flagged untested (`registry::is_untested`).
            // `mapper632.cpp` (FC-71).
            632 => {
                self.prg16(0x8, ((a >> 1) & !7) | (d & 7));
                self.prg16(0xC, ((a >> 1) & !7) | 7);
                self.chr8(0);
                self.mirror(self.header_mirroring);
            }
            // `mapper633.cpp` (P012IN1).
            633 => {
                if d & 0x30 == 0x30 && d & 0x04 == 0 && d & 0x02 != 0 {
                    self.prg16(0x8, ((d >> 1) & !7) | (d & 3));
                    self.prg16(0xC, ((d >> 1) & !7) | 3);
                } else {
                    self.prg16(0x8, ((d >> 1) & !7) | (d & 7));
                    self.prg16(0xC, ((d >> 1) & !7) | 7);
                }
                self.chr8(0);
                self.mirror_hv(d & 0x20 != 0);
            }
            // `mapper634.cpp` (125): its `sync` sets H/V from D0, then the header's mirroring,
            // which is the one that stays.
            634 => {
                if d & 0x80 != 0 {
                    self.prg32(d >> 4);
                } else {
                    self.prg16(0x8, d >> 4);
                    self.prg16(0xC, d >> 4);
                }
                self.chr8(d);
                self.mirror(self.header_mirroring);
            }
            // `mapper639.cpp` (3933).
            639 => {
                self.prg32((a << 2) | ((d >> 4) & 0x03));
                self.chr8((a << 2) | (d & 0x03));
                self.mirror_hv(a & 0x04 != 0);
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
            // `mapper454.cpp`.
            454 => {
                let (a14, nrom, unrom) = (b(a & 0x001 != 0), b(a & 0x080 != 0), b(a & 0x100 != 0));
                let prg = ((a >> 2) & 0x1F) | ((a >> 3) & 0x20);
                self.prg16(0x8, (prg & !a14 & !(unrom * 7)) | (unrom * d));
                self.prg16(
                    0xC,
                    ((prg | a14) & !(0x1F * (1 - nrom) * (1 - unrom))) | (7 * unrom),
                );
                self.chr8(0);
                self.state.protect = nrom != 0;
                self.mirror_hv(a & 0x002 != 0);
            }
            // `mapper459.cpp`.
            459 => {
                let prg = a >> 5;
                let chr = (a & 0x03) | ((a >> 2) & 0x04) | ((a >> 4) & 0x08);
                if a & 0x04 != 0 {
                    self.prg32(prg);
                } else {
                    self.prg16(0x8, prg << 1);
                    self.prg16(0xC, (prg << 1) | 7);
                }
                self.chr8(chr);
                self.mirror_hv(a & 0x100 != 0);
            }
            // `mapper462.cpp`: `reg[0]` the outer bank.
            462 => {
                if r[0] & 0x40 != 0 {
                    self.prg32((d & 7) | ((r[0] >> 3) & !7));
                    self.mirror_s(d & 0x10 != 0);
                } else {
                    self.prg16(0x8, (d & 7) | ((r[0] >> 2) & !7));
                    self.prg16(0xC, 7 | ((r[0] >> 2) & !7));
                    self.mirror_hv(r[0] & 0x10 == 0);
                }
                self.chr8(0);
            }
            // `mapper464.cpp`.
            464 => {
                let nrom256 = b(a & 0x40 != 0);
                self.prg16(0x8, (a >> 7) & !nrom256);
                self.prg16(0xC, (a >> 7) | nrom256);
                self.chr8(a & 0x1F);
                self.mirror_hv(a & 0x20 != 0);
            }
            // `mapper465.cpp`.
            465 => {
                let prg = ((a >> 2) & 0x1F) | ((a >> 5) & 0x20);
                let (a14, unrom) = (b(a & 0x001 != 0), b(a & 0x200 != 0));
                self.prg16(0x8, (prg & !a14) | (d * unrom));
                self.prg16(0xC, (prg | a14) | (7 * unrom));
                self.chr8(0);
                self.mirror_hv(a & 0x002 != 0);
            }
            // `mapper466.cpp`: `reg[0]`, `reg[1]` the `$5000`/`$5800` address registers.
            466 => {
                let prg = (r[1] << 5) | ((r[0] << 1) & 0x1E) | ((r[0] >> 5) & 1);
                let prg = prg & 0xFF;
                let nrom = r[0] & 0x40 != 0;
                let not128 = b(r[0] & 0x10 == 0);
                if prg & 0x20 != 0 && self.prg_len < 1024 * 1024 {
                    for slot in 0x8..=0xF {
                        self.ob4(slot);
                    }
                } else if nrom {
                    self.prg16(0x8, prg & !not128);
                    self.prg16(0xC, prg | not128);
                } else {
                    self.prg16(0x8, (prg & !7) | (d & 7));
                    self.prg16(0xC, (prg & !7) | 7);
                }
                self.chr8(0);
                self.mirror_hv(r[0] & 0x80 != 0);
            }
            // `mapper470.cpp`.
            470 => {
                self.prg32((d & 7) | (r[0] << 3));
                self.chr8(0);
                self.mirror_s(d & 0x10 != 0);
            }
            // `mapper477.cpp`.
            477 => {
                if d & 0x0E != 0 {
                    self.prg16(0x8, 0xFF);
                    self.prg16(0xC, d);
                } else {
                    self.prg32(d >> 1);
                }
                self.chr8(d);
                self.mirror(self.header_mirroring);
            }
            // `mapper482.cpp`.
            482 => {
                if d & 0x80 != 0 {
                    self.prg16(0x8, d);
                    self.prg16(0xC, d);
                } else {
                    self.prg32(d >> 1);
                }
                self.chr8(0);
                self.mirror_hv(d & 0x40 != 0);
                if a & 3 == 3 {
                    self.state.pad = Pad::Dip3;
                }
            }
            // `mapper485.cpp`: `reg[0]` the outer bank (`<< 5`).
            485 => {
                let outer = r[0] << 5;
                if d & 0x20 != 0 {
                    self.prg16(0x8, (d & 0x1F) | outer);
                    self.prg16(0xC, (d & 0x1F) | outer);
                } else {
                    self.prg32(((d & 0x1F) | outer) >> 1);
                }
                self.chr8(0);
                self.mirror_four(d >> 6);
            }
            // `mapper488.cpp`.
            488 => {
                if a & 0x4 != 0 {
                    self.prg32(a);
                } else {
                    self.prg16(0x8, (a << 1) | ((a >> 4) & 0x1));
                    self.prg16(0xC, (a << 1) | ((a >> 4) & 0x1));
                }
                self.chr8(a);
                self.mirror(self.header_mirroring);
                if a & 0x100 != 0 {
                    self.state.pad = Pad::LowNibble;
                }
            }
            // `mapper489.cpp`: its mode 0 is `Mirror_Custom(0, 0, 0, 1)`, taken here as one
            // screen (FIDELITY-LEADS NS17).
            489 => {
                if d & 0x1F == 2 {
                    self.prg32(d >> 1);
                } else {
                    self.prg16(0x8, d);
                    self.prg16(0xC, d);
                }
                self.chr8(d);
                self.mirror_four(d >> 6);
            }
            // `mapper491.cpp`.
            491 => {
                if a & 0x08 != 0 {
                    self.prg16(0x8, a);
                    self.prg16(0xC, a);
                } else {
                    self.prg32(a >> 1);
                }
                self.chr8(d);
                self.mirror_hv(a & 0x10 != 0);
            }
            // `mapper492.cpp`.
            492 => {
                let prg = (a >> 3) & 0x07;
                if a & 0x20 != 0 {
                    self.prg32(prg >> 1);
                } else {
                    self.prg16(0x8, prg);
                    self.prg16(0xC, prg);
                }
                self.chr8(((a >> 1) & 0x03) | ((a >> 2) & 0x0C));
                self.mirror_hv(a & 0x01 != 0);
            }
            // `mapper493.cpp`: `reg[0]` the outer bank at `$6000-$7FFF`.
            493 => {
                self.prg32((r[0] << 1) | (d & 1));
                self.chr8((r[0] << 3) | ((d >> 4) & 7));
                self.mirror(self.header_mirroring);
            }
            // `mapper494.cpp`.
            494 => {
                if a & 0x100 != 0 {
                    if a & 1 != 0 {
                        self.prg16(0x8, a >> 2);
                        self.prg16(0xC, a >> 2);
                    } else {
                        self.prg32(a >> 3);
                    }
                } else if a & 1 != 0 && self.dip & 1 != 0 {
                    self.open_all();
                } else {
                    self.prg16(0x8, a >> 2);
                    self.prg16(0xC, (a >> 2) | 7);
                }
                self.chr8(((a >> 5) & 7) | ((a >> 1) & 8));
                self.mirror_hv(a & 2 != 0);
            }
            // `mapper500.cpp`: `reg` at `$6000`/`$6001`, locked by `reg[1]` D7.
            500 => {
                self.prg16(0x8, (r[0] << 3) | (d & 7));
                self.prg16(0xC, (r[0] << 3) | 7);
                self.chr8(0);
                self.mirror_hv(r[1] & 1 == 0);
            }
            // `mapper501.cpp`.
            501 => {
                self.prg32((r[0] << 2) + (d & 7));
                self.chr8(0);
                self.mirror_s(d & 0x10 != 0);
            }
            // `mapper502.cpp`.
            502 => {
                let mask = (8 << ((r[1] >> 4) & 3)) - 1;
                if r[1] & 6 != 0 {
                    self.prg32((r[0] << 2) + (d & (mask >> 1)));
                } else {
                    self.prg16(0x8, (r[0] << 3) + (d & mask));
                    self.prg16(0xC, (r[0] << 3) + mask);
                }
                self.chr8(0);
                if r[1] & 2 != 0 {
                    self.mirror_s(d & 0x10 != 0);
                } else {
                    self.mirror_hv(r[1] & 1 == 0);
                }
            }
            // `mapper573.cpp`.
            573 => {
                if a & 0x10 != 0 && self.prg_len > 128 * 1024 {
                    self.open_all();
                } else if a & 0x02 != 0 {
                    self.prg16(0x8, (d & 0x0F) | ((a << 3) & !0x0F));
                    self.prg16(0xC, 0x0F | ((a << 3) & !0x0F));
                } else {
                    self.prg16(0x8, (d & 0x07) | ((a << 3) & !0x07));
                    self.prg16(0xC, 0x07 | ((a << 3) & !0x07));
                }
                self.chr8(0);
                self.mirror(self.header_mirroring);
            }
            // `mapper574.cpp`.
            574 => {
                if a & 0x40 != 0 {
                    self.prg32(((a >> 2) & !0x07) | (d & 0x07));
                } else if a & 0x20 != 0 {
                    self.prg32(((a >> 2) & !0x03) | (d & 0x03));
                } else {
                    self.prg32(((a >> 2) & !0x03) | (a & 0x03));
                }
                if a & 0x60 != 0 {
                    self.mirror_s(d & 0x10 != 0);
                } else {
                    self.mirror_hv(d & 0x10 != 0);
                }
                self.chr8(0);
            }
            // `mapper575.cpp`.
            575 => {
                if a & 0x6 == 0x6 {
                    self.prg32(a >> 1);
                } else {
                    self.prg16(0x8, a);
                    self.prg16(0xC, a);
                }
                self.chr8(a);
                self.mirror_hv(a & 0x08 != 0);
            }
            // `mapper576.cpp`.
            576 => {
                if a & 0x100 != 0 {
                    self.prg16(0x8, a >> 4);
                    self.prg16(0xC, a >> 4);
                } else {
                    self.prg32(a >> 5);
                }
                self.chr8(a);
                self.mirror_hv(a & 0x200 != 0);
            }
            // `mapper577.cpp`.
            577 => {
                if i64::from(a) & i64::from(self.dip) != 0 {
                    self.open_all();
                } else {
                    self.prg16(0x8, a);
                    self.prg16(0xC, a);
                }
                self.chr8(a >> 1);
                self.mirror(self.header_mirroring);
            }
            // `mapper579.cpp`.
            579 => {
                let prg = (a >> 2) & 0x1F;
                self.chr8(0);
                if a & 0x200 != 0 {
                    self.prg16(0x8, prg);
                    self.prg16(0xC, prg | 7);
                } else if a & 0x001 != 0 {
                    self.prg32(prg >> 1);
                } else {
                    self.prg16(0x8, prg);
                    self.prg16(0xC, prg);
                }
                self.state.protect = a & 0x080 != 0;
                self.mirror_hv(a & 0x002 != 0);
            }
            // `mapper580.cpp`.
            580 => {
                if a & 0x01 != 0 {
                    self.prg32(a >> 5);
                    self.chr8(((a >> 3) & !3) | ((a >> 2) & 3));
                } else {
                    self.prg16(0x8, a >> 4);
                    self.prg16(0xC, a >> 4);
                    self.chr8(((a >> 3) & !1) | ((a >> 2) & 1));
                }
                self.mirror_hv(a & 0x02 != 0);
            }
            // `mapper581.cpp`.
            581 => {
                self.chr8(0);
                let prg = ((a >> 1) & 0x20) | (a & 0x1F);
                if a & 0x20 != 0 {
                    self.prg32(prg >> 1);
                    self.state.protect = true;
                } else {
                    self.prg16(0x8, prg);
                    self.prg16(0xC, prg | 7);
                }
                self.mirror_hv(a & 0x80 != 0);
            }
            // `mapper583.cpp`.
            583 => {
                let prg = (a & !0xF) | ((a << 3) & 0x08);
                if a & 0x20 != 0 {
                    self.prg32(((prg >> 1) & !7) | (d & 7));
                    self.mirror_s(d & 0x10 != 0);
                } else if a & 0x10 != 0 && a & 0x08 != 0 {
                    self.prg16(0x8, (prg & !3) | (d & 3));
                    self.prg16(0xC, prg | 3);
                    self.mirror_hv(true);
                } else {
                    self.prg16(0x8, (prg & !7) | (d & 7));
                    self.prg16(0xC, prg | 7);
                    self.mirror_hv(false);
                }
                self.chr8(0);
            }
            // `mapper585.cpp`.
            585 => {
                let prg = a >> 1;
                if i64::from(a) & i64::from(self.dip) != 0 {
                    self.open_all();
                } else if a & 1 != 0 {
                    self.prg32(prg >> 1);
                } else {
                    self.prg16(0x8, prg);
                    self.prg16(0xC, prg);
                }
                self.chr8(prg);
                self.mirror_hv(a & 0x10 == 0);
            }
            // `mapper586.cpp`.
            586 => {
                if a & 0x08 != 0 {
                    self.prg16(0x8, a);
                    self.prg16(0xC, a);
                } else {
                    self.prg32(a >> 1);
                }
                self.chr8(a);
                self.mirror_hv(a & 0x08 == 0);
            }
            // `mapper587.cpp`: `reg[0]` the first register, the latch once its D7 is set.
            587 => {
                let reg = r[0];
                self.chr8(0);
                if reg & 0x02 != 0 {
                    self.prg16(0x8, (reg & !7) | (d & 7));
                    self.prg16(0xC, reg | 7);
                } else if reg & 0x80 != 0 {
                    self.prg32(((reg >> 1) & !3) | (d & 3));
                } else {
                    self.prg16(0x8, (reg & !7) | (d & 7));
                    self.prg16(0xC, (reg & !7) | (d & 7));
                }
                if reg & 0x04 != 0 {
                    self.mirror_s(d & 0x10 != 0);
                } else {
                    self.mirror_hv(reg & 0x01 != 0);
                }
            }
            // `mapper589.cpp`.
            589 => {
                if a & 0x20 != 0 {
                    self.prg16(0x8, ((a >> 1) & 0x08) | (d & 0x07));
                    self.prg16(0xC, ((a >> 1) & 0x08) | 0x07);
                } else {
                    self.prg16(0x8, 0x10 | ((a >> 1) & 0x07));
                    self.prg16(0xC, 0x10 | ((a >> 1) & 0x07));
                }
                self.chr8(0);
                self.mirror_hv(a & 1 != 0);
            }
            // `mapper590.cpp`.
            590 => {
                if d & 0x08 != 0 {
                    self.prg32(d >> 1);
                } else {
                    self.prg16(0x8, d);
                    self.prg16(0xC, d);
                }
                self.chr8(d);
                self.mirror(self.header_mirroring);
            }
            // `mapper591.cpp`.
            591 => {
                if a & 0xC == 0xC {
                    self.prg32(a >> 2);
                } else {
                    self.prg16(0x8, a >> 1);
                    self.prg16(0xC, a >> 1);
                }
                self.chr8(a);
                self.mirror_hv(a & 0x08 == 0);
            }
            // `mapper592.cpp`: J-2035 (submapper 1) 32 KiB banks, J-2054 16 KiB ones.
            592 => {
                if sub == 1 {
                    self.prg32(d);
                } else {
                    self.prg16(0x8, d);
                    self.prg16(0xC, d);
                }
                self.chr8(d);
                self.mirror_hv(d & 0x08 != 0);
            }
            // `mapper599.cpp`.
            599 => {
                let big = self.prg_len >= 512 * 1024;
                let (and, or) = match (a & 0x400 != 0, big) {
                    (true, true) => (0x07, 0x20),
                    (false, true) => (0x1F, 0x00),
                    (true, false) => (0x07, 0x10),
                    (false, false) => (0x0F, 0x00),
                };
                let bank = or | ((a >> 2) & and);
                if a & 0x080 != 0 {
                    if a & 0x001 != 0 {
                        self.prg32(bank >> 1);
                    } else {
                        self.prg16(0x8, bank);
                        self.prg16(0xC, bank);
                    }
                } else {
                    self.prg16(0x8, bank);
                    self.prg16(0xC, or);
                }
                if a & 0x600 == 0x200 && self.dip & 1 != 0 {
                    self.open_all();
                }
                if a & 0x400 != 0 {
                    self.chr8(((a >> 6) & !0x03) | (d & 0x03));
                } else {
                    self.chr8(0);
                }
                self.mirror_hv(a & 0x02 != 0);
            }
            // `mapper603.cpp`.
            603 => {
                self.prg16(0x8, a >> 2);
                self.prg16(0xC, a >> 2);
                self.chr8(a);
                self.mirror(self.header_mirroring);
            }
            // `mapper606.cpp`: `reg[0]` at `$6000-$7FFF`, locked by its D4.
            606 => {
                let reg = r[0];
                self.chr8(0);
                if reg & 0x80 != 0 {
                    self.prg32((d & 0x03) | ((reg >> 4) & 0x04) | ((reg >> 2) & 0x8));
                    self.mirror_s(d & 0x10 != 0);
                } else {
                    let outer = ((reg >> 3) & 0x08) | ((reg >> 1) & 0x10);
                    self.prg16(0x8, (d & 0x07) | outer);
                    self.prg16(0xC, 0x07 | outer);
                    self.mirror_hv(d & 0x10 != 0);
                }
            }
            // `mapper607.cpp`: `reg[0]` at `$6000-$7FFF`.
            607 => {
                let reg = r[0];
                self.chr8(0);
                if reg & 0x0C != 0 {
                    self.open_all();
                } else if reg & 0x10 != 0 {
                    self.prg16(0x8, ((reg << 3) & !0x07) | (d & 0x07));
                    self.prg16(0xC, ((reg << 3) & !0x07) | 0x07);
                } else {
                    self.prg32(((reg << 3) & 0x04) | ((d >> 1) & 0x03));
                }
                self.mirror_hv(reg & 0x20 != 0);
            }
            // `mapper608.cpp`.
            608 => {
                self.prg16(0x8, (a << 3) | (d & 0x07));
                self.prg16(0xC, (a << 3) | 0x07);
                self.chr8(0);
                self.mirror_hv(a & 0x04 == 0);
            }
            // `mapper610.cpp`: `reg[0]` at `$5000-$5FFF`, locked by its D5.
            610 => {
                let reg = r[0];
                if reg & 0x10 != 0 {
                    self.prg16(0x8, reg << 1);
                    self.prg16(0xC, reg << 1);
                } else {
                    self.prg32(reg);
                }
                self.chr8((reg << 2) | (d & 0x03));
                self.mirror_hv(reg & 0x08 != 0);
            }
            // `mapper611.cpp`.
            611 => {
                if a & 0xC == 0xC {
                    self.prg32(a >> 3);
                } else {
                    self.prg16(0x8, a >> 2);
                    self.prg16(0xC, a >> 2);
                }
                self.chr8(((a >> 1) & 4) | (a & 3));
                self.mirror(self.header_mirroring);
            }
            // `mapper612.cpp`: `reg[0]` counts the resets.
            612 => {
                self.prg16(0x8, (r[0] << 3) | (d & 0x07));
                self.prg16(0xC, (r[0] << 3) | 0x07);
                self.chr8(0);
                self.mirror(self.header_mirroring);
            }
            // `mapper619.cpp`.
            619 => {
                if a & 0x1000 != 0 {
                    self.prg16(0x8, a >> 6);
                    self.prg16(0xC, a >> 6);
                } else {
                    self.prg32(a >> 7);
                }
                self.chr8(a);
                self.mirror_hv(a & 0x2000 != 0);
            }
            // `mapper622.cpp`.
            622 => {
                let game = ((a >> 2) & 0x08) | (a & 0x07);
                if a & 0x10 != 0 {
                    self.prg32(game >> 1);
                } else {
                    self.prg16(0x8, game);
                    self.prg16(0xC, game);
                }
                self.chr8(game);
                self.mirror_hv(a & 0x08 != 0);
            }
            // `mapper623.cpp`: `reg[0]` at `$5000-$5FFF`.
            623 => {
                if r[0] & 0x08 != 0 {
                    self.prg16(0x8, d & 0x0F);
                    self.prg16(0xC, 0x08 | 0x07);
                } else {
                    self.prg32(d >> 1);
                }
                self.chr8(0);
                self.mirror(self.header_mirroring);
            }
            // `mapper624.cpp`.
            624 => {
                if a & 0x01 != 0 {
                    self.prg16(0x8, a >> 1);
                    self.prg16(0xC, a >> 1);
                } else {
                    self.prg32(a >> 2);
                }
                self.chr8(a >> 1);
                self.mirror_hv(a & 0x10 == 0);
                if a & 0x020 != 0 {
                    self.state.pad = Pad::LowNibble;
                }
            }
            // `mapper625.cpp`: the UNROM game is put at the end.
            625 => {
                let mut prg = ((d >> 1) & 0x40) | ((a << 5) & 0x20) | (d & 0x1F);
                if prg & 0x40 != 0 {
                    prg ^= 0x20;
                }
                if a & 0x08 != 0 {
                    self.prg16(0x8, prg);
                    self.prg16(0xC, prg | 7);
                } else if d & 0x20 != 0 {
                    self.prg16(0x8, prg);
                    self.prg16(0xC, prg);
                } else {
                    self.prg32(prg >> 1);
                }
                self.chr8(0);
                self.mirror_hv(d & 0x40 == 0);
            }
            // `mapper626.cpp`.
            626 => {
                if a & 0x200 != 0 {
                    self.prg32(a);
                } else {
                    self.prg16(0x8, (a << 1) | ((a >> 8) & 1));
                    self.prg16(0xC, (a << 1) | ((a >> 8) & 1));
                }
                self.chr8(0);
                self.mirror_hv(a & 0x80 != 0);
            }
            // `mapper627.cpp`.
            627 => {
                if a & 0x40 != 0 {
                    self.prg32(a >> 3);
                } else {
                    self.prg16(0x8, a >> 2);
                    self.prg16(0xC, a >> 2);
                }
                self.chr8(((a >> 1) & 0x1C) | (a & 0x03));
                self.mirror_hv(a & 0x80 != 0);
            }
            // `mapper628.cpp`.
            628 => {
                if a & 0x200 != 0 {
                    if a & 0x001 != 0 {
                        self.prg16(0x8, a >> 2);
                        self.prg16(0xC, a >> 2);
                    } else {
                        self.prg32(a >> 3);
                    }
                } else {
                    self.prg16(0x8, a >> 2);
                    self.prg16(0xC, (a >> 2) | 7);
                }
                self.chr8(((a >> 5) & 0x03) | ((a >> 6) & 0x04));
                self.mirror_hv(a & 0x02 != 0);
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
            // `mapper632.cpp` `trapLatchWrite`: the address on a rising edge of A6 only.
            632 if !(self.addr & 0x40 == 0 && address & 0x40 != 0) => address = self.addr,
            // `mapper639.cpp` `trapLatchWrite`: the address on a rising edge of A5 only.
            639 if !(self.addr & 0x20 == 0 && address & 0x20 != 0) => address = self.addr,
            // `mapper363.cpp` `trapLatchWrite`: the address on a rising edge of A4 only.
            363 if !(self.addr & 0x10 == 0 && address & 0x10 != 0) => address = self.addr,
            // `mapper454.cpp` `writeLatch`: the UNROM mode takes D0-D2 alone.
            454 if self.addr & 0x100 != 0 => {
                self.data = value & 7;
                return;
            }
            // `mapper462.cpp` `writeOuterBank`: `$A000-$BFFF`.
            462 if (0xA000..=0xBFFF).contains(&address) => {
                self.reg[0] = value;
                return;
            }
            // `mapper465.cpp` `writeLatch`: the data in the UNROM mode, else the address.
            465 => {
                if self.addr & 0x200 != 0 {
                    self.data = value;
                } else {
                    self.addr = address;
                }
                return;
            }
            // `mapper477.cpp` `busConflict`: resistors on the first chip make ROM win D0-D3.
            477 => {
                let rom = self.rom_at(memory, address);
                value = if self.data & 8 != 0 {
                    (value & rom & !15) | (rom & 15)
                } else {
                    value & rom
                };
            }
            // `mapper573.cpp` `trapLatchWrite`.
            573 if self.addr & 0x20 != 0 => address = (self.addr & 0x33) | (address & !0x33),
            // `mapper574.cpp` `trapLatchWrite`.
            574 if self.addr & 0x80 != 0 => address = (self.addr & !0x03) | (address & 0x03),
            // `mapper579.cpp` `trapLatchWrite`.
            579 if self.addr & 0x200 != 0 => address = (address & 0x01C) | (self.addr & !0x01C),
            // `mapper581.cpp` `trapLatchWrite`.
            581 if !(self.addr & 0x20 != 0 && address & 0x20 == 0) => {
                address = (address & !0xC0) | (self.addr & 0xC0);
            }
            // `mapper583.cpp` `trapLatchWrite`: the address on a rising edge of A7 only.
            583 if !(self.addr & 0x80 == 0 && address & 0x80 != 0) => address = self.addr,
            // `mapper587.cpp` `writeReg`: the register until its D7 hands writes to the latch.
            587 if self.reg[0] & 0x80 == 0 => {
                self.reg[0] = value;
                return;
            }
            // `mapper589.cpp` `trapLatchWrite`: the address on a falling edge of D3 only.
            589 => {
                if self.data & 0x08 != 0 && value & 0x08 == 0 {
                    self.addr = address & 0x0FFF;
                }
                self.data = value;
                return;
            }
            // `mapper599.cpp` `trapLatchWrite`: the address until it has A14 set.
            599 => {
                if self.addr & 0x4000 == 0 {
                    self.addr = address;
                }
                self.data = value;
                return;
            }
            // `mapper608.cpp` `trapLatchWrite`: the address from `$FF08-$FF0F` only.
            608 => {
                if (0xFF08..=0xFF0F).contains(&address) {
                    self.addr = address & 0x0FFF;
                }
                self.data = value;
                return;
            }
            // `mapper625.cpp` `trapLatchWrite`: the UNROM mode keeps the address, ROM wins D0-D2.
            625 if self.addr & 0x08 != 0 => {
                address = self.addr;
                value = (self.data & !0x07) | (self.rom_at(memory, address) & 0x07);
            }
            // `Latch::busConflictAND`.
            378 | 493 | 549 | 590 | 592 | 633 => {
                value &= self.rom_at(memory, address);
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

    /// The ROM's byte at `address`, for a bus conflict.
    fn rom_at(&self, memory: &CartridgeMemory, address: u16) -> u8 {
        self.banks
            .read_prg(address, memory.rom().prg_rom(), memory.prg_ram())
            .unwrap_or(0xFF)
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
            // `mapper466.cpp` `writeReg`: the address's low byte, A11 the register.
            466 if (0x5000..=0x5FFF).contains(&address) => {
                self.reg[usize::from((address >> 11) & 1)] = address.to_le_bytes()[0];
                true
            }
            // `mapper470.cpp` and `mapper485.cpp` `writeOuterBank`, `mapper623.cpp` `writeReg`:
            // `$5000-$5FFF`.
            470 | 485 | 623 if (0x5000..=0x5FFF).contains(&address) => {
                self.reg[0] = value;
                true
            }
            // `mapper500.cpp`-`mapper502.cpp` `writeReg`: `$6000-$6FFF`, until `reg[1]` D7.
            500..=502 if (0x6000..=0x6FFF).contains(&address) => {
                if self.reg[1] & 0x80 == 0 {
                    self.reg[usize::from(address & 1)] = value;
                }
                true
            }
            // `mapper606.cpp` `writeReg`: `$6000-$7FFF`, locked by its D4.
            606 if (0x6000..=0x7FFF).contains(&address) => {
                if self.reg[0] & 0x10 == 0 {
                    self.reg[0] = value;
                }
                true
            }
            // `mapper610.cpp` `writeReg`: `$5000-$5FFF`, locked by its D5.
            610 if (0x5000..=0x5FFF).contains(&address) => {
                if self.reg[0] & 0x20 == 0 {
                    self.reg[0] = value;
                }
                true
            }
            // `mapper493.cpp` and `mapper607.cpp`: `$6000-$7FFF`.
            493 | 607 if (0x6000..=0x7FFF).contains(&address) => {
                self.reg[0] = value;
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
            439 if (0x6000..=0x7FFF).contains(&address) => Some(self.dip_byte()),
            // `mapper449.cpp` `readPad5`, submapper 1.
            449 if self.sub == 1 && (0x5000..=0x5FFF).contains(&address) => Some(self.dip_byte()),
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
        self.dip = memory.switches().unwrap_or(0);
        self.power_on_registers();
        self.apply(memory);
    }

    /// `mapper280.cpp` `reset`: past 512 KiB, RESET flips PRG A19's latch bit and keeps the rest.
    fn soft_reset(&mut self, memory: &mut CartridgeMemory) {
        self.dip = memory.switches().unwrap_or(0);
        // `mapper612.cpp` `reset`: RESET moves to the next game.
        if self.mapper == 612 {
            self.reg[0] = self.reg[0].wrapping_add(1);
            self.apply(memory);
        }
        // `mapper466.cpp` `reset`: the registers cleared, the latch kept.
        if self.mapper == 466 {
            self.reg = [0; 4];
            self.apply(memory);
        }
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
        if address >= 0x8000 && self.state.pad == Pad::Dip3 {
            return Some((address.to_be_bytes()[0] & !7) | (self.dip_byte() & 7));
        }
        let address = if address >= 0x8000 && self.state.pad == Pad::LowNibble {
            (address & !0x0F) | u16::from(self.dip_byte() & 0x0F)
        } else {
            address
        };
        self.banks.read_prg(address, rom, memory.prg_ram())
    }
}

impl NrsLatch {
    /// Whether `$6000-$7FFF` is one of the kind's read handlers rather than work RAM.
    fn reads_low_6000(&self) -> bool {
        matches!(self.mapper, 439 | 493 | 606 | 607)
    }
}
