//! Lot NES20DB step 8: the MMC3 multicarts NintendulatorNRS builds on its `MMC3` helper
//! (`Hardware/h_MMC3.cpp`, read, not copied). The chip is this build's [`Mmc3`], unchanged; each
//! kind's `sync` turns its bank registers and the board's own into windows, in the reference's
//! vocabulary ([`NrsMmc3::sync_prg`] is `MMC3::syncPRG(AND, OR)`, [`NrsMmc3::prg_bank`] its
//! `getPRGBank` with the kind's override).
//!
//! Every kind here is the reference's `MMC3Type::AX5202P` unless it says otherwise: its work RAM
//! ignores `$A001` and is always readable and writable, and a write to `$6000-$7FFF` reaches both
//! the RAM and the board (`wramWrite_MMC3`'s callback). The DIP switches are the cartridge's
//! switch word (lot 10i).

#[cfg(feature = "board-613")]
use super::NrsMmc1;
#[cfg(feature = "board-445")]
use super::NrsVrc24;
use super::{Mapper, Mmc3};
use crate::cartridges::{BankWindows, CartridgeMemory, ChrFetch, ChrView};
use crate::state::{InvalidState, StateReader, StateWriter};
use crate::NametableMirroring;

/// What `$8000-$FFFF` reads answer besides ROM.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Pad {
    #[default]
    None,
    /// The DIP switches over the whole window (`trapCartRead`).
    Dip,
    /// The ROM read with the low address lines under the mask replaced by the DIP switches
    /// (`readPad` / `readDIP`), from the cartridge's switch word.
    Mask(u16),
}

/// An `MMC3` multicart of NintendulatorNRS.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NrsMmc3 {
    mmc3: Mmc3,
    mapper: u16,
    /// The NES 2.0 submapper, 0 on an iNES 1.0 header.
    sub: u8,
    /// The DIP switches (`ROM->dipValue`): the cartridge's switch word (lot 10i), all off
    /// for a game the switch table does not list.
    dip: u32,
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
    /// The last `$A000` value (`MMC3::mirroring`), for the kinds that read it themselves.
    a000: u8,
    /// The last `$A001` value, for the Sharp chip's work RAM gate (`mapper460.cpp`); this build's
    /// chip starts with its RAM on, the reference's with it off.
    a001: u8,
    /// Derived: the mirroring a kind imposes over the chip's, the 8 KiB work RAM bank, whether
    /// the CHR-RAM is write-protected.
    mirror: Option<NametableMirroring>,
    wram_bank: usize,
    chr_protect: bool,
    /// Derived: a CIRAM page per nametable (`syncMirrorA17`), over the chip's mirroring.
    nt: Option<[i32; 4]>,
    /// `mapper445.cpp`'s second chip, a VRC4 its `$5003` D4 selects (`NrsVrc24`'s chip, its own
    /// windows unused).
    #[cfg(feature = "board-445")]
    vrc: Option<Box<NrsVrc24>>,
    /// `mapper613.cpp`'s other chip, an MMC1A that runs while `reg[0]` D0 is clear.
    #[cfg(feature = "board-613")]
    mmc1: Option<Box<NrsMmc1>>,
    /// `mapper594.cpp`'s MSM6585 and its FIFO at `$5000-$5FFF`.
    #[cfg(feature = "board-594")]
    adpcm: Option<Box<super::msm6585::Msm6585>>,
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
            dip: memory.switches().unwrap_or(0),
            reg: [0; 8],
            index: 0,
            chr_rom: !memory.rom().chr_rom().is_empty(),
            prg: [0; 4],
            rom_6000: None,
            chr: [0; 8],
            pad: Pad::None,
            a000: 0,
            a001: 0,
            mirror: None,
            wram_bank: 0,
            chr_protect: false,
            nt: None,
            #[cfg(feature = "board-445")]
            vrc: (mapper == 445).then(|| Box::new(NrsVrc24::new(memory, mapper))),
            #[cfg(feature = "board-613")]
            mmc1: (mapper == 613).then(|| Box::new(NrsMmc1::new(memory, mapper))),
            #[cfg(feature = "board-594")]
            adpcm: (mapper == 594).then(Box::default),
        };
        board.power_on_registers(true);
        #[cfg(feature = "board-445")]
        if board.mapper == 445 {
            board.apply_mode_445();
        }
        board.refresh();
        board
    }

    /// Each kind's `reset`, `hard` for `RESET_HARD`.
    /// The low byte of the switch word, what a read of the switches answers.
    const fn dip_byte(&self) -> u8 {
        self.dip.to_le_bytes()[0]
    }

    fn power_on_registers(&mut self, hard: bool) {
        let kept = self.reg;
        self.reg = [0; 8];
        self.index = 0;
        match self.mapper {
            // `mapper475.cpp`: `resetState` flips on each soft reset.
            475 => self.reg[7] = if hard { 0 } else { (kept[7] ^ 1) & 1 },
            // `mapper478.cpp`: `mode`.
            478 => self.reg[1] = 0xF0,
            // `mapper479.cpp`: extracts (submapper) open the outer window, multicarts start small.
            479 => {
                if self.sub != 0 {
                    self.reg[4] = 0x1F
                        | if self.sub & 1 != 0 { 0x40 } else { 0 }
                        | if self.sub & 2 != 0 { 0x80 } else { 0 };
                    self.reg[5] = 0x1F;
                } else {
                    self.reg[5] = 0x03;
                }
            }
            // `mapper480.cpp`: `inner`.
            480 => self.reg[1] = 3,
            505 => self.reg[0] = 0xFE,
            508 => self.reg[0] = 0x0F,
            // `mapper531.cpp`: the two PRG high-bit registers, the fixed two, the keyboard row.
            531 => self.reg[..4].fill(0xE0),
            618 => {
                self.reg[0] = match self.sub {
                    2 => 0x00,
                    1 => 0xC3,
                    _ => 0xC2,
                };
                self.reg[1] = 0x01;
            }
            620 => self.reg[0] = 0x40,
            // `mapper373.cpp`.
            373 => self.reg[2] = 0x0F,
            // `mapper219.cpp`: `reg[1] = 0x20`, `extMode` (`reg[2]`) off.
            219 => self.reg[1] = 0x20,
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
            (i32::from(self.mmc3.bank_register(bank >> 1)) & !1)
                | i32::try_from(bank & 1).unwrap_or(0)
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
            // Lot MAPPERS-U: `mapper630.cpp` `getPRGBank`, D3 the 32 KiB mode, D2 the 16 KiB one
            // with D0 its half.
            630 if r[0] & 0x08 != 0 => gnrom(3),
            630 if r[0] & 0x04 != 0 => {
                (self.mmc3_prg(bank & 1) & !3) | ((r[0] << 1) & 2) | (b & 1)
            }
            441 if r[0] & 0x04 != 0 => {
                let mask = if r[0] & 0x20 != 0 || self.sub != 3 {
                    3
                } else {
                    1
                };
                let from = if self.sub == 2 { 0 } else { bank & 1 };
                (self.mmc3_prg(from) & !mask) | (b & mask)
            }
            443 | 444 if r[0] & 0x04 != 0 => gnrom(if r[0] & 0x08 != 0 { 1 } else { 3 }),
            460 if r[0] & 0x08 != 0 => gnrom(if r[0] & 0x10 != 0 { 3 } else { 1 }),
            504 if r[0] & 3 == 3 && r[0] & 8 == 0 => gnrom(1),
            511 if r[0] & 0x04 != 0 => gnrom(if r[0] & 0x02 != 0 { 1 } else { 3 }),
            531 => (self.mmc3_prg(bank) & 0x1F) | (r[bank & 3] & 0xE0),
            545 => {
                let result = self.mmc3_prg(bank);
                if r[0] & 0x08 != 0 && result & 0x10 == 0 {
                    0x40 | (result & 0x0F)
                } else {
                    ((r[0] << 4) & 0x30) | (result & 0x0F)
                }
            }
            567 if r[0] == 0x08 => gnrom(3),
            // These take the chip's first bank, not the window's pair, under the mask.
            568 if r[0] & 0x02 != 0 => {
                let mask = if r[0] & 0x01 != 0 { 3 } else { 1 };
                (self.mmc3_prg(0) & !mask) | (b & mask)
            }
            569 if r[0] & 0x08 != 0 => (self.mmc3_prg(0) & !3) | (b & 3),
            597 if r[0] & 0x04 != 0 => {
                let mask = if r[0] & 0x10 != 0 { 1 } else { 3 };
                (self.mmc3_prg(0) & !mask) | (b & mask)
            }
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

    /// `SetCHR_ROM2(slot, bank)`: a 2 KiB bank at `slot` (0-3).
    fn chr2(&mut self, slot: usize, bank: i32) {
        self.chr[slot * 2] = bank << 1;
        self.chr[slot * 2 + 1] = (bank << 1) | 1;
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
        self.mirror = None;
        self.wram_bank = 0;
        self.chr_protect = false;
        self.nt = None;
        let r = self.reg.map(i32::from);
        let sub = self.sub;
        match self.mapper {
            // `mapper594.cpp` (Rinco FSG2): `$B000` D6-D7 the outer 512/768 KiB of PRG and CHR,
            // `$9000` the ROM bank at `$6000`; the chip's CHR banks 4-7 add `$100`.
            594 => {
                let outer = r[2] & 0xC0;
                let prg_or = (if outer & 0x40 != 0 { 0x0C0 } else { 0 })
                    | (if outer & 0x80 != 0 { 0x100 } else { 0 });
                let chr_or = (if outer & 0x40 != 0 { 0x200 } else { 0 })
                    | (if outer & 0x80 != 0 { 0x300 } else { 0 });
                let chr_and = if outer != 0 { 0x0FF } else { 0x1FF };
                self.rom_6000 = Some(r[0] | prg_or);
                self.sync_prg(0x3F, prg_or & !0x3F);
                for slot in 0..8 {
                    let bank =
                        self.mmc3_chr(slot) | ((i32::try_from(slot).unwrap_or(0) << 6) & 0x100);
                    self.chr[slot] = (bank & chr_and) | (chr_or & !chr_and);
                }
            }
            // `mapper205.cpp` (JC-016-2): D1 halves the 256 KiB block to 128 KiB.
            205 => {
                let pa = if r[0] & 0x02 != 0 { 0x0F } else { 0x1F };
                let ca = if r[0] & 0x02 != 0 { 0x7F } else { 0xFF };
                self.sync_prg(pa, (r[0] << 4) & !pa);
                self.sync_chr(ca, (r[0] << 7) & !ca);
            }
            // `mapper219.cpp` (卡聖 A9746): `$5000`/`$5001` the outer bank and its size.
            219 => {
                let pa = if r[0] & 0x40 != 0 { 0x0F } else { 0x1F };
                let ca = if r[0] & 0x80 != 0 { 0x7F } else { 0xFF };
                let po = ((r[0] << 4) & 0x10) | (r[1] & 0x20);
                let co = ((r[0] << 4) & 0x80) | ((r[1] << 3) & 0x100);
                self.sync_prg(pa, po & !pa);
                self.sync_chr(ca, co & !ca);
            }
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
                let (pa, ca) = if r[0] & 0x20 != 0 {
                    (0x0F, 0x7F)
                } else {
                    (0x1F, 0xFF)
                };
                let po = if r[0] & 0x40 != 0 { 0x020 } else { 0 };
                let co = if r[0] & 0x10 != 0 { 0x100 } else { 0 };
                self.sync_prg(pa, po & !pa);
                self.sync_chr(ca, co & !ca);
            }
            // `mapper367.cpp`, and `mapper504.cpp` (367 with an NROM mode, in `prg_bank`).
            367 | 504 => {
                let (pa, ca) = if r[0] & 2 != 0 {
                    (0x0F, 0x7F)
                } else {
                    (0x1F, 0xFF)
                };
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
                        let or = if r[0] == 0x17 {
                            0x80
                        } else {
                            (r[0] << 4) & 0x70
                        };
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
            // Lot MAPPERS-U (owner request, 2026-12-19): boards with no known dump, written from
            // NintendulatorNRS and flagged untested (`registry::is_untested`).
            // `mapper630.cpp` (200-in-1): the register is the `$6000-$7FFF` write's address.
            630 => {
                self.sync_prg(0x0F, (r[0] << 3) & !0x0F);
                self.sync_chr(0x7F, (r[0] << 6) & !0x7F);
            }
            // `mapper631.cpp` (YS4IN1).
            631 => {
                let ca = if r[0] & 0x10 != 0 {
                    0xFF
                } else if r[0] & 0x20 != 0 {
                    0x3F
                } else {
                    0x7F
                };
                self.sync_prg(0x0F, ((r[0] >> 2) & 0x30) & !0x0F);
                self.sync_chr(ca, (((r[0] << 7) & 0x180) | ((r[0] << 1) & 0x40)) & !ca);
            }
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
                let pa = if sub & 4 != 0 && r[0] & 0x02 != 0 {
                    0x1F
                } else {
                    0x0F
                };
                let ca = if a17_mmc3 { 0xFF } else { 0x7F };
                let co = ((r[0] << 7) & if a17_mmc3 { 0 } else { 0x080 })
                    | ((r[0] << if a18_d4 { 4 } else { 7 }) & 0x100);
                self.sync_prg(pa, (r[0] << 4) & !pa);
                self.sync_chr(ca, co);
                if r[0] & 0x04 == 0 && r[0] & 0x08 != 0 {
                    self.pad = Pad::Dip;
                }
            }
            // `mapper458.cpp`.
            458 => {
                let (dip, nrom256) = if sub == 1 {
                    (r[0] & 0x80 != 0, i32::from(r[0] & 0x08 != 0))
                } else {
                    (r[0] & 0x20 != 0, i32::from(r[0] & 0x10 != 0))
                };
                let prg = r[0] & 0x0F;
                self.prg16(0, prg & !nrom256);
                self.prg16(2, prg | nrom256);
                self.sync_chr(0x7F, (prg << 4) & !0x7F);
                if dip {
                    self.pad = Pad::Mask(0x1F);
                }
            }
            // `mapper460.cpp`.
            460 => {
                self.sync_prg(0x0F, r[0] << 4);
                if r[0] & 0x04 != 0 {
                    for (slot, bank) in [0, 3, 4, 7].into_iter().enumerate() {
                        let value = self.mmc3_chr(bank);
                        self.chr2(slot, value);
                    }
                } else {
                    self.chr_ram8(0);
                }
                if (sub == 0 && r[0] & 0x80 != 0) || (sub == 1 && r[0] & 0x20 != 0) {
                    self.pad = Pad::Mask(3);
                }
            }
            // `mapper467.cpp`: the board clears the chip's PRG and CHR modes on every sync.
            467 => {
                let select = self.mmc3.select() & 0x3F;
                self.mmc3.set_select(select);
                if r[0] & 0x20 != 0 {
                    let and = if r[0] & 0x40 != 0 { 0x0F } else { 0x03 };
                    self.sync_prg(and, (r[0] << 1) & !and);
                } else {
                    self.prg16(0, r[0] & 0x1F);
                    self.prg16(2, r[0] & 0x1F);
                }
                let high = (r[0] << 2) & 0x100;
                for (slot, bank) in [0, 1, 4, 5].into_iter().enumerate() {
                    let value = self.mmc3_chr(bank);
                    let value = if r[0] & 0x40 != 0 {
                        value
                    } else {
                        (value & !3) | i32::try_from(slot).unwrap_or(0)
                    };
                    self.chr2(slot, value | high);
                }
                self.mirror = Some(if r[0] & 0x80 != 0 {
                    NametableMirroring::Horizontal
                } else {
                    NametableMirroring::Vertical
                });
            }
            // `mapper472.cpp`.
            472 => {
                self.sync_prg(0x0F, r[0] & 0xF0);
                if r[0] & 0x20 != 0 {
                    self.sync_chr(0x7F, (r[0] << 3) & 0x780);
                } else {
                    self.sync_chr(0xFF, (r[0] << 3) & 0x700);
                }
            }
            // `mapper473.cpp`.
            473 => {
                let (and, or) = if r[0] & 0x20 != 0 {
                    (0xFF >> (7 - (r[0] & 7)), r[1] | (r[2] << 8))
                } else {
                    (0, 0x3F)
                };
                self.sync_prg(and, or & !and);
                if r[0] & 0x80 == 0 {
                    self.chr_ram8(r[3]);
                } else {
                    self.sync_chr(0xFF, 0);
                }
            }
            // `mapper474.cpp`.
            474 => {
                if r[0] & 4 != 0 {
                    let bank = ((r[0] >> 3) & 0x1F) | ((r[0] << 5) & 0x20);
                    self.prg16(0, bank);
                    self.prg16(2, bank);
                } else {
                    self.prg32(((r[0] >> 4) & 0x0F) | ((r[0] << 4) & 0x10));
                }
                self.sync_chr(0xFF, (r[0] << 7) & 0x100);
            }
            // `mapper475.cpp`: `reg[7]` is `resetState`.
            475 => {
                if r[7] != 0 {
                    if r[0] & 3 == 3 {
                        self.prg32(((r[0] << 2) & 0x0C) | ((r[0] >> 2) & 3));
                    } else {
                        self.sync_prg(0x0F, (r[0] << 4) & 0xF0);
                    }
                    self.sync_chr(0x7F, (r[0] << 7) & 0x180);
                } else {
                    self.prg32(((r[0] >> 4) & 3) | 0x10);
                    self.sync_chr(0x7F, 0x200);
                }
            }
            // `mapper478.cpp`: `sync1` on submapper 1, `sync` otherwise.
            478 => {
                if sub == 1 {
                    self.sync_prg(0x0F, (r[0] << 3) & !0x0F);
                    self.sync_chr(0x7F, (r[0] << 6) & !0x7F);
                } else {
                    let small = r[0] & 8 != 0 && r[0] & 4 != 0;
                    let (pa, ca) = if small { (0x03, 0x1F) } else { (0x0F, 0x7F) };
                    self.sync_prg(pa, (r[0] << 2) & !pa);
                    self.sync_chr(ca, (r[0] << 5) & !ca);
                }
            }
            // `mapper479.cpp`.
            479 => {
                let pa = ((r[5] << 1) & 0x3E) | 1;
                let po = ((r[1] << 1) & 0x3E) | (r[2] << 6);
                let ca = ((r[4] << 3) & 0xF8) | 7;
                let r6 = i32::from(self.mmc3.bank_register(6));
                if r[3] & 0x0C == 0x04 || r[4] & 0x80 != 0 {
                    self.prg32((r6 & (pa >> 2)) | (po >> 2));
                } else if r[3] & 0x08 != 0 {
                    self.prg16(0, (r6 & (pa >> 1)) | (po >> 1));
                    self.prg16(2, (0xFF & (pa >> 1)) | (po >> 1));
                } else {
                    self.sync_prg(pa, po);
                }
                self.sync_chr(ca, 0);
                self.chr_protect = !self.chr_rom && r[3] & 1 != 0;
                let a000 = self.a000;
                self.mirror = Some(if r[3] & 0x0C == 0x04 {
                    if r6 & 0x10 != 0 {
                        NametableMirroring::SingleScreenB
                    } else {
                        NametableMirroring::SingleScreenA
                    }
                } else if r[4] & 0x40 == 0 || a000 & 0x02 != 0 {
                    if a000 & 1 != 0 {
                        NametableMirroring::Horizontal
                    } else {
                        NametableMirroring::Vertical
                    }
                } else if a000 & 1 != 0 {
                    NametableMirroring::SingleScreenB
                } else {
                    NametableMirroring::SingleScreenA
                });
                self.wram_bank = usize::try_from(r[3] >> 6).unwrap_or(0);
            }
            // `mapper480.cpp`: `sync0`, `sync1`, `sync2` by submapper; `reg[1]` is `inner`.
            480 => {
                let reg = r[0];
                let (pa, ca) = match sub {
                    1 => (
                        if reg & 0x1F == 0x1F { 0x1F } else { 0x0F },
                        if reg & 0x1F == 0x19 { 0xFF } else { 0x7F },
                    ),
                    2 => (
                        if reg & 0x0E == 0x0E { 0x1F } else { 0x0F },
                        if reg & 0x0F == 0x03 || reg & 0x0F == 0x0F {
                            0xFF
                        } else {
                            0x7F
                        },
                    ),
                    _ => {
                        if reg & 0x20 != 0 {
                            (0x1F, 0xFF)
                        } else {
                            (0x0F, 0x7F)
                        }
                    }
                };
                let (po, co) = (reg << 4, reg << 7);
                if sub == 2 && reg & 0x20 != 0 {
                    self.prg32((r[1] & 3) | ((reg << 2) & !3));
                } else {
                    self.sync_prg(pa, po & !pa);
                }
                if sub == 1 && reg & 0x20 != 0 {
                    self.chr_ram8(0);
                } else if sub == 2 && reg & 0x10 != 0 {
                    for (slot, bank) in [0, 3, 4, 7].into_iter().enumerate() {
                        let value = self.mmc3_chr(bank);
                        self.chr2(slot, value | 0x400);
                    }
                } else {
                    self.sync_chr(ca, co & !ca);
                }
            }
            // `mapper484.cpp`.
            484 => {
                self.sync_prg(0x1F, r[0] << 5);
                self.sync_chr(0xFF, 0);
            }
            // `mapper490.cpp`.
            490 => {
                if r[0] & 0x20 != 0 {
                    self.prg32(r[0] >> 1);
                } else {
                    self.prg16(0, r[0]);
                    self.prg16(2, r[0]);
                }
                self.sync_chr(0xFF, (r[0] << 4) & 0x100);
                if r[0] & 0x80 != 0 {
                    self.pad = Pad::Mask(0x0F);
                }
            }
            // `mapper503.cpp`.
            503 => {
                if r[0] & 0x10 != 0 {
                    self.prg32(r[0] >> 1);
                } else {
                    self.prg16(0, r[0]);
                    self.prg16(2, r[0]);
                }
                self.sync_chr(0x7F, (r[0] << 4) & !0x7F);
                if r[0] & 0x20 != 0 {
                    self.pad = Pad::Mask(3);
                }
            }
            // `mapper505.cpp`: the register is the address, A2-A4 inverted.
            505 => {
                if r[0] & 0x01 != 0 {
                    self.sync_prg(0x1F, r[0] & 0x60);
                } else {
                    self.prg32(r[0] >> 2);
                }
                let ca = if r[0] & 0x100 != 0 { 0x7F } else { 0xFF };
                self.sync_chr(ca, ((r[0] >> 1) & 0x100) | (r[0] & 0x080));
            }
            // `mapper506.cpp`.
            506 => {
                let pa = if !r[0] & 3 != 0 { 0x0F } else { 0x1F };
                let ca = if r[0] & 3 != 0 { 0x7F } else { 0xFF };
                let po = ((r[0] << 5) & 0x20) | ((r[0] << 3) & 0x10);
                let co = ((r[0] << 7) & 0x100) | ((!r[0] << 7) & 0x80);
                self.sync_prg(pa, po & !pa);
                self.sync_chr(ca, co & !ca);
            }
            // `mapper507.cpp`.
            507 => {
                let (pa, ca) = if r[0] & 0x20 != 0 {
                    (0x0F, 0x7F)
                } else {
                    (0x1F, 0xFF)
                };
                self.sync_prg(pa, r[0] & !pa);
                self.sync_chr(ca, (r[0] << 3) & !ca);
            }
            // `mapper508.cpp`.
            508 => {
                let bank = (r[0] & 0x0F) | ((r[0] >> 2) & 0x10);
                if r[0] & 0x80 != 0 {
                    self.sync_prg(0x1F, (r[0] >> 1) & 0x20);
                } else if r[0] & 0x20 != 0 {
                    self.prg32(bank >> 1);
                } else {
                    self.prg16(0, bank);
                    self.prg16(2, bank);
                }
                self.chr_ram8(0);
            }
            // `mapper509.cpp`.
            509 => {
                let (pa, ca) = if r[0] & 0x10 != 0 {
                    (0x1F, 0xFF)
                } else {
                    (0x0F, 0x7F)
                };
                if r[0] & 0x20 != 0 {
                    self.sync_prg(pa, (r[0] << 1) & !pa);
                } else if r[0] & 0x06 != 0 {
                    self.prg32(r[0] >> 1);
                } else {
                    self.prg16(0, r[0]);
                    self.prg16(2, r[0]);
                }
                self.sync_chr(ca, (r[0] << 4) & !ca);
            }
            // `mapper510.cpp`.
            510 => {
                let pa = if r[0] & 0x20 != 0 { 0x0F } else { 0x1F };
                let ca = if r[0] & 0x01 != 0 { 0xFF } else { 0x7F };
                let po = (if r[0] & 0x08 != 0 { 0x020 } else { 0 })
                    | (if r[0] & 0x40 != 0 { 0x010 } else { 0 });
                let co = (if r[0] & 0x04 != 0 { 0x100 } else { 0 })
                    | (if r[0] & 0x02 != 0 { 0x080 } else { 0 });
                self.sync_prg(pa, po & !pa);
                self.sync_chr(ca, co & !ca);
            }
            // `mapper511.cpp`.
            511 => {
                let ca = if sub == 1 { 0x7F } else { 0xFF };
                self.sync_prg(0x0F, (r[0] << 4) & !0x0F);
                self.sync_chr(ca, (r[0] << 7) & !ca);
                if r[0] & 0x08 != 0 {
                    self.pad = Pad::Mask(3);
                }
            }
            // `mapper537.cpp`.
            537 => {
                let po = ((r[0] >> 1) & 0x20) | ((r[1] << 4) & 0x10);
                if r[0] & 0x80 != 0 {
                    self.sync_prg(0x0F, po & !0x0F);
                } else {
                    self.prg16(0, r[0]);
                    self.prg16(2, r[0] | 7);
                }
                self.sync_chr(0xFF, (r[0] << 2) & 0x100 & !0xFF);
            }
            // `mapper545.cpp`: the outer bank is in `prg_bank`.
            545 => {
                self.sync_prg(0x7F, 0);
                self.sync_chr(0x7F, (r[0] << 7) | ((!r[0] << 4) & 0x40));
            }
            // `mapper566.cpp`: D7 the TxSROM-style mirroring from the CHR banks' D7.
            566 => {
                let pa = if r[0] & 0x04 != 0 { 0x0F } else { 0x1F };
                let ca = if r[0] & 0x02 != 0 { 0x7F } else { 0xFF };
                let po = ((r[0] << 4) & 0x10) | ((r[0] << 2) & 0x20) | ((r[0] << 1) & 0xC0);
                let co = ((r[0] << 7) & 0x80) | ((r[0] << 4) & 0x700);
                self.sync_prg(pa, po & !pa);
                self.sync_chr(ca, co & !ca);
                if r[0] & 0x80 != 0 {
                    self.nt = Some(std::array::from_fn(|table| self.mmc3_chr(table) >> 7));
                }
            }
            // `mapper567.cpp`: a Sharp chip.
            567 => {
                self.sync_prg(0x0F, r[0] << 4);
                if r[0] == 0x0F {
                    for (slot, bank) in [0, 1, 4, 7].into_iter().enumerate() {
                        let value = self.mmc3_chr(bank);
                        self.chr2(slot, value | 0x200);
                    }
                } else {
                    self.sync_chr(0x7F, (r[0] << 7) & 0x380);
                }
            }
            #[cfg(feature = "board-445")]
            445 => self.sync_445(),
            #[cfg(feature = "board-613")]
            613 => self.sync_613(),
            // `mapper568.cpp`: `sync1` on submapper 1, `sync0` otherwise.
            568 => {
                if sub == 1 {
                    self.sync_prg(0x0F, ((r[0] & 0x20) | ((r[0] << 1) & 0x10)) & !0x0F);
                    self.sync_chr(0x7F, ((r[0] << 3) & 0x180) & !0x7F);
                } else {
                    let (pa, ca) = if r[0] & 0x20 != 0 {
                        (0x1F, 0xFF)
                    } else {
                        (0x0F, 0x7F)
                    };
                    self.sync_prg(pa, (r[0] << 1) & !pa);
                    self.sync_chr(ca, (r[0] << 4) & !ca);
                    if r[0] & 0x40 != 0 {
                        self.pad = Pad::Mask(0x0F);
                    }
                }
            }
            // `mapper569.cpp`: a Sharp chip.
            569 => {
                self.sync_prg(0x0F, r[0] << 4);
                let ca = if r[0] & 0x02 != 0 { 0xFF } else { 0x7F };
                let co = (r[0] << 7) & !ca;
                if r[0] & 0x04 != 0 {
                    for (slot, bank) in [0, 3, 4, 7].into_iter().enumerate() {
                        let value = (self.mmc3_chr(bank) & ca) | co;
                        self.chr2(slot, value);
                    }
                } else {
                    self.sync_chr(ca, co);
                }
            }
            // `mapper572.cpp`.
            572 => {
                self.sync_prg(0x1F, r[0] << 5);
                self.sync_chr(0x7F, r[0] << 7);
            }
            // `mapper578.cpp`.
            578 => {
                let big = r[0] & 2 != 0 && r[0] & 4 != 0;
                let (pa, ca) = if big { (0x1F, 0xFF) } else { (0x0F, 0x7F) };
                self.sync_prg(pa, (r[0] << 4) & !pa);
                self.sync_chr(ca, (r[0] << 7) & !ca);
            }
            // `mapper593.cpp`, the PMMC3 music player: eight plain registers at `$8000-$F000`.
            593 => {
                let reg = |index: usize| i32::from(self.mmc3.bank_register(index));
                let (c0, c1) = (reg(0), reg(1));
                self.prg = [reg(2), reg(3), 0xFE, 0xFF];
                for slot in 0..4 {
                    let s = i32::try_from(slot).unwrap_or(0);
                    self.chr[slot] = (c0 << 2) | s;
                    self.chr[slot + 4] = (c1 << 2) | s;
                }
                self.mirror = Some(if reg(7) & 1 != 0 {
                    NametableMirroring::Horizontal
                } else {
                    NametableMirroring::Vertical
                });
            }
            // `mapper596.cpp`.
            596 => {
                let pa = if r[0] & 0x04 != 0 { 0x1F } else { 0x0F };
                self.sync_prg(pa, (r[0] << 4) & !pa);
                self.sync_chr(0x7F, r[0] << 7);
            }
            // `mapper597.cpp`: a Sharp chip.
            597 => {
                let ca = if r[0] & 0x01 != 0 { 0xFF } else { 0x7F };
                let co = (if r[0] & 0x02 != 0 { 0x080 } else { 0 })
                    | (if r[0] & 0x01 != 0 && r[0] & 0x02 == 0 {
                        0x100
                    } else {
                        0
                    });
                self.sync_prg(0x0F, (r[0] << 4) & !0x0F);
                self.sync_chr(ca, co & !ca);
                if r[0] & 0x20 != 0 {
                    self.pad = Pad::Mask(0x0F);
                }
            }
            // `mapper616.cpp`.
            616 => {
                self.sync_prg(0x0F, r[0] << 4);
                if r[0] & 0x04 != 0 {
                    self.chr_ram8(0);
                } else {
                    self.sync_chr(0x7F, r[0] << 7);
                }
            }
            // `mapper618.cpp`: a Sharp chip; `sync0`, `sync1`, `sync2` by submapper.
            618 => {
                let (r0, r1) = (r[0], r[1]);
                if sub == 2 {
                    let ca = if r1 & 0x04 != 0 {
                        0xFF
                    } else if r0 & 0x80 != 0 {
                        0x3F
                    } else {
                        0x7F
                    };
                    let co = ((r0 << 5) & 0x100) | ((r0 << 1) & 0x80) | ((r0 >> 1) & 0x40);
                    let po = (r0 << 3) & 0x30;
                    if r1 & 0x04 != 0 {
                        self.prg32((po >> 2) | ((r0 >> 4) & 1) | ((r0 << 1) & 2));
                    } else {
                        self.sync_prg(0x0F, po);
                    }
                    self.sync_chr(ca, co & !ca);
                    if r1 & 0x08 != 0 {
                        self.nt = Some(std::array::from_fn(|table| self.mmc3_chr(table) >> 7));
                    }
                } else {
                    if sub == 1 {
                        self.sync_prg(0x0F, r0 << 4);
                    } else if r0 & 0x02 != 0 {
                        self.sync_prg(0x0F, ((r0 >> 1) & 0x20) | ((r0 << 2) & 0x10));
                    } else {
                        self.prg32(
                            ((r0 >> 3) & 0x08)
                                | (r0 & 0x04)
                                | ((r0 >> 4) & 0x01)
                                | ((r0 << 1) & 0x02),
                        );
                    }
                    if r0 & 0x80 != 0 {
                        for (slot, bank) in [0, 1, 4, 5].into_iter().enumerate() {
                            let value = self.mmc3_chr(bank);
                            self.chr2(slot, 0x100 | value);
                        }
                    } else {
                        let shift = if sub == 1 { 7 } else { 6 };
                        self.sync_chr(0xFF, (r0 << shift) & 0x100);
                    }
                }
            }
            // `mapper620.cpp`.
            620 => {
                if r[0] & 0x40 != 0 {
                    let bank = ((r[0] >> 3) & 0x0E) | ((r[0] >> 7) & 0x01);
                    self.prg16(0, bank);
                    self.prg16(2, bank);
                } else {
                    self.prg32((r[0] >> 4) & 0x07);
                }
                self.sync_chr(0x7F, (r[0] << 1) & 0x80);
            }
            _ => {
                self.sync_prg(0xFF, 0);
                self.sync_chr(0xFF, 0);
            }
        }
    }

    /// `mapper445.cpp` `sync`: `reg[2]` D0-D2 the PRG size (MMC3 or VRC4 from 32 KiB of inner
    /// bank up, NROM below), D3-D5 the CHR size (the same from 256 KiB, CNROM-style below with
    /// `reg[4]` the latch), `reg[3]` D4 the VRC4.
    #[cfg(feature = "board-445")]
    fn sync_445(&mut self) {
        let r = self.reg.map(i32::from);
        let vrc_mode = r[3] & 0x10 != 0;
        let Some(vrc) = self.vrc.as_deref() else {
            return;
        };
        let pa = (0x7F >> (r[2] & 7)) & 0x1F;
        for slot in 0..4 {
            let s = i32::try_from(slot).unwrap_or(0);
            self.prg[slot] = if pa & 0x04 == 0 {
                (s & pa) | (r[0] & !pa)
            } else if vrc_mode {
                (vrc.chip_prg(slot) & pa) | (r[0] & !pa)
            } else {
                (self.prg_bank(slot) & pa) | (r[0] & !pa)
            };
        }
        let ca = (0x3FF >> ((r[2] >> 3) & 7)) & 0xFF;
        for slot in 0..8 {
            let s = i32::try_from(slot).unwrap_or(0);
            self.chr[slot] = if ca & 0x20 == 0 {
                let ca = ca >> 3;
                (((r[4] & ca) | (r[1] & !ca)) << 3) | s
            } else if vrc_mode {
                (vrc.chip_chr(slot) & ca) | ((r[1] << 3) & !ca)
            } else {
                (self.mmc3_chr(slot) & ca) | ((r[1] << 3) & !ca)
            };
        }
        self.mirror = Some(if vrc_mode {
            vrc.mirroring()
        } else if self.a000 & 1 != 0 {
            NametableMirroring::Horizontal
        } else {
            NametableMirroring::Vertical
        });
    }

    /// `mapper445.cpp` `applyMode`, on a write of `reg[3]` and at reset: the CNROM latch from 64 KiB
    /// of CHR down, the VRC4's A0/A1 from `reg[3]` D0.
    #[cfg(feature = "board-445")]
    fn apply_mode_445(&mut self) {
        self.reg[5] = u16::from((self.reg[2] >> 3) & 7 >= 5);
        let swapped = self.reg[3] & 1 != 0;
        if let Some(vrc) = self.vrc.as_deref_mut() {
            if swapped {
                vrc.set_lines(0xA, 0x5);
            } else {
                vrc.set_lines(0x5, 0xA);
            }
        }
    }

    /// `mapper613.cpp` `sync`: `reg[0]` (stepped by RESET) D0 the MMC3, else the MMC1, each in
    /// its 128 KiB / 256 KiB outer bank.
    #[cfg(feature = "board-613")]
    fn sync_613(&mut self) {
        let r0 = i32::from(self.reg[0]);
        if r0 & 1 != 0 {
            self.sync_prg(0x0F, r0 << 4);
            self.sync_chr(0x7F, r0 << 7);
            self.mirror = Some(if self.a000 & 1 != 0 {
                NametableMirroring::Horizontal
            } else {
                NametableMirroring::Vertical
            });
            return;
        }
        let Some(mmc1) = self.mmc1.as_deref() else {
            return;
        };
        for half in 0..2 {
            let bank = (mmc1.prg_bank(i32::try_from(half).unwrap_or(0)) & 0x07) | (r0 << 3);
            self.prg[half * 2] = bank << 1;
            self.prg[half * 2 + 1] = (bank << 1) | 1;
            let chr = (mmc1.chr_bank(half) & 0x1F) | (r0 << 5);
            for slot in 0..4 {
                self.chr[half * 4 + slot] = (chr << 2) | i32::try_from(slot).unwrap_or(0);
            }
        }
        self.mirror = Some(mmc1.mirroring());
    }

    /// Whether 445 runs its VRC4.
    const fn vrc_mode(&self) -> bool {
        self.mapper == 445 && self.reg[3] & 0x10 != 0
    }

    /// Whether the MMC3 is idle: 445's VRC4 or 613's MMC1 runs instead.
    const fn mmc3_idle(&self) -> bool {
        self.vrc_mode() || (self.mapper == 613 && self.reg[0] & 1 == 0)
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
            321 | 364 | 472 | 507 | 508 | 620 | 631 => self.reg[0] = v,
            630 => self.reg[0] = low,
            // `mapper205.cpp` `writeReg`: with the solder pad closed, block 1 is block 3.
            205 => {
                self.reg[0] = v;
                if v & 0x01 != 0 && self.dip != 0 {
                    self.reg[0] |= 0x02;
                }
            }
            568 => self.reg[0] = address & 0xFFF,
            572 if self.reg[0] & 8 == 0 => self.reg[0] = low,
            596 if self.reg[0] & 8 == 0 => self.reg[0] = v,
            618 => {
                self.reg[0] = v;
                self.reg[1] = low;
            }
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
            // `mapper480.cpp` submapper 2: `inner` while an NROM or CHR mode is on.
            480 if self.sub == 2 && self.reg[0] & 0x30 != 0 => {
                self.reg[1] = if address & 0x100 != 0 {
                    (address & 0xFFF) >> 4
                } else {
                    ((v << 1) & 2) | ((v >> 4) & 1)
                };
            }
            367 | 430 | 443 | 444 | 458 | 460 | 480 | 490 | 503 | 504 | 511 | 566 | 569 | 597
            | 616 => {
                self.reg[0] = low;
            }
            505 => self.reg[0] = (address & 0xFFF) ^ 0x1C,
            506 => self.reg[0] = address & 3,
            509 if self.reg[0] & 0x20 == 0 => self.reg[0] = low,
            510 if self.reg[0] & 0x80 == 0 => self.reg[0] = v | 0x80,
            537 => self.reg[usize::from(address & 1)] = v,
            567 => self.reg[0] = address & 0x0F,
            475 => self.reg[0] = if self.reg[7] != 0 { low } else { v },
            478 => {
                if self.reg[1] & 0x60 != 0 {
                    self.reg[0] = low;
                    self.reg[1] = v;
                }
            }
            441 if self.reg[0] & 0x80 == 0 => {
                self.reg[0] = if self.sub == 1 || self.sub == 3 {
                    (v & !4) | (address & 4)
                } else {
                    v
                };
            }
            _ => {}
        }
    }

    /// The `$6000-$7FFF` reads a kind answers itself (`readWRAM` handed to `MMC3::load`), in
    /// [`Mapper::cpu_peek_override`]'s terms.
    #[allow(clippy::option_option)]
    fn read_wram(&self, memory: &CartridgeMemory, address: u16) -> Option<Option<u8>> {
        match self.mapper {
            // `mapper376.cpp` `readPad`: A1 set the DIP switches, else open bus.
            376 => Some((address & 2 == 2).then_some(self.dip_byte())),
            // `mapper472.cpp` `readPad`: the DIP switches over the whole window.
            472 | 505 | 507 | 508 => Some(Some(self.dip_byte())),
            // `mapper479.cpp`: `SetPRG_RAM8(0x6, reg[3] >> 6)`.
            479 => {
                let ram = memory.prg_ram();
                (!ram.is_empty()).then(|| Some(ram[self.wram_offset(address) % ram.len()]))
            }
            // `MMC3Type::Sharp_revBC` (`mapper460.cpp`): `$A001` bit 7 gates the reads.
            _ if self.sharp() && self.a001 & 0x80 == 0 => Some(None),
            _ => None,
        }
    }

    /// The work RAM offset of `address` in the kind's 8 KiB bank.
    const fn wram_offset(&self, address: u16) -> usize {
        self.wram_bank * 0x2000 + (address as usize & 0x1FFF)
    }

    /// The board's own registers below `$6000` (handlers on `$4xxx`/`$5xxx`). Returns whether
    /// the write is the board's alone.
    fn write_low(&mut self, address: u16, value: u8) -> bool {
        let v = u16::from(value);
        match self.mapper {
            // `mapper473.cpp`: `$4800-$4FFF`, the APU still seeing `$4000-$401F`.
            473 if (0x4800..=0x4FFF).contains(&address) => self.reg[usize::from(address & 3)] = v,
            // `mapper474.cpp`, and `mapper620.cpp` `write45`: `$4000-$5FFF` with A8 set.
            474 | 620 if (0x4020..=0x5FFF).contains(&address) && address & 0x100 != 0 => {
                self.reg[0] = v;
            }
            // `mapper479.cpp`: `$4FF0-$4FF5` until `reg[3]` bit 1 locks them.
            479 if (0x4FF0..=0x4FF5).contains(&address) && self.reg[3] & 0x02 == 0 => {
                self.reg[usize::from(address & 7)] = v;
            }
            // `mapper445.cpp` `writeReg`: `$5000-$5FFF`, until `reg[3]` D5 locks them.
            #[cfg(feature = "board-445")]
            445 if (0x5000..=0x5FFF).contains(&address) => {
                if self.reg[3] & 0x20 == 0 {
                    self.reg[usize::from(address & 3)] = v;
                    if address & 3 == 3 {
                        self.apply_mode_445();
                    }
                }
            }
            // `mapper531.cpp`: `$4904` the keyboard row, `$4C00-$4C01` the PRG high bits.
            531 if address == 0x4904 => self.reg[4] = v,
            531 if address == 0x4C00 || address == 0x4C01 => {
                self.reg[usize::from(address & 3)] = v & 0xE0;
            }
            // `mapper594.cpp` `writeFIFO`.
            #[cfg(feature = "board-594")]
            594 if (0x5000..=0x5FFF).contains(&address) => {
                if let Some(adpcm) = self.adpcm.as_deref_mut() {
                    adpcm.write(address, value);
                }
            }
            // `mapper219.cpp` `writeReg`: `$5000-$5FFF`, A0 picks the register.
            219 if (0x5000..=0x5FFF).contains(&address) => self.reg[usize::from(address & 1)] = v,
            // `mapper484.cpp`: `$5000-$5FFF` until bit 7 locks it.
            484 if (0x5000..=0x5FFF).contains(&address) => {
                if self.reg[0] & 0x80 == 0 {
                    self.reg[0] = v;
                }
            }
            _ => return false,
        }
        true
    }

    /// A write to `$8000-$FFFF` a kind takes away from the chip. Returns whether it did.
    fn write_rom_window(&mut self, address: u16, value: u8) -> bool {
        match self.mapper {
            // `mapper594.cpp` `writeReg`: `$9000-$9FFF` and `$B000-$BFFF`, A0 and A13.
            594 if matches!(address & 0xF000, 0x9000 | 0xB000) => {
                let index = usize::from((address >> 12) & 2) | usize::from(address & 1);
                self.reg[index] = u16::from(value);
            }
            // `mapper467.cpp`: `$9000`, `$B000`, `$D000`, `$F000` are the board's.
            467 if address & 0x1000 != 0 => self.reg[0] = u16::from(value),
            // `mapper473.cpp`: its loop only ever installs the `$8000-$8FFF` handler, which
            // writes the ROM while `reg[0]` bit 6 is set.
            473 if self.reg[0] & 0x40 != 0 && address < 0x9000 => {}
            // `mapper478.cpp` `writeASIC` on submapper 0: with `mode` bit 7 clear, D3-D4 of every
            // 2/1 KiB register.
            478 if self.sub == 0 && self.reg[1] & 0x80 == 0 => {
                for index in 0..6 {
                    let bank = self.mmc3.bank_register(index);
                    self.mmc3
                        .set_bank_register(index, (bank & !0x18) | ((value << 3) & 0x18));
                }
            }
            // `mapper445.cpp` `writeLatch` in its CNROM modes, then the chip in force.
            #[cfg(feature = "board-445")]
            445 => {
                if self.reg[5] != 0 {
                    self.reg[4] = u16::from(value);
                }
                if self.reg[3] & 0x10 == 0 {
                    return false;
                }
                if let Some(vrc) = self.vrc.as_deref_mut() {
                    vrc.write_chip(address, value);
                }
            }
            // `mapper545.cpp`: `$F000-$FFFF` with A5 and A8 set is the board's, the rest the
            // chip's IRQ enable.
            545 if address >= 0xF000 && address & 0x120 == 0x120 => self.reg[0] = u16::from(value),
            // `mapper578.cpp`: A1 set the board's, the rest the chip's.
            578 if address & 2 != 0 => self.reg[0] = u16::from(value),
            // `mapper219.cpp` `writeASIC`: `$8002` D5 the extended mode, whose odd `$8000-$9FFF`
            // writes reach the chip's registers by nybbles (indices `$08-$1F`) or bit-reversed
            // (`$25-$26`, the PRG banks).
            219 if address < 0xA000 => {
                if address & 1 == 0 {
                    if address & 2 != 0 {
                        self.reg[2] = u16::from(value & 0x20 != 0);
                    }
                    return false;
                }
                if self.reg[2] == 0 {
                    return false;
                }
                let index = self.mmc3.select();
                if (0x08..0x20).contains(&index) {
                    let register = usize::from((index - 8) >> 2);
                    let bank = self.mmc3.bank_register(register);
                    let bank = if index & 1 != 0 {
                        (bank & !0x0F) | ((value >> 1) & 0x0F)
                    } else {
                        (bank & !0xF0) | ((value << 4) & 0xF0)
                    };
                    self.mmc3.set_bank_register(register, bank);
                } else if index == 0x25 || index == 0x26 {
                    let bank = ((value >> 5) & 1)
                        | ((value >> 3) & 2)
                        | ((value >> 1) & 4)
                        | ((value << 1) & 8);
                    self.mmc3
                        .set_bank_register(6 | usize::from(index & 1), bank);
                }
            }
            // `mapper479.cpp` `writeLatch`: `MMC3::reg[6]` in the NROM/UNROM modes.
            479 if self.reg[3] & 0x0C != 0 => self.mmc3.set_bank_register(6, value),
            _ => return false,
        }
        true
    }

    /// `mapper593.cpp` `writeReg`: `$8000-$FFFF` A12-A14 pick one of the chip's eight registers;
    /// the seventh also programs the chip's counter (latch `val - 1`, reload, IRQ on unless 0).
    fn write_593(&mut self, memory: &mut CartridgeMemory, address: u16, value: u8) {
        let index = usize::from((address >> 12) & 7);
        self.mmc3.set_bank_register(index, value);
        if index == 6 {
            self.mmc3
                .write_register(memory, 0xC000, value.wrapping_sub(1));
            self.mmc3.write_register(memory, 0xC001, value);
            self.mmc3.write_register(memory, 0xE000, value);
            self.mmc3
                .write_register(memory, if value != 0 { 0xE001 } else { 0xE000 }, value);
        }
    }

    /// Lays the kind's mirroring over the chip's.
    fn apply_mirror(&self, memory: &mut CartridgeMemory) {
        if let Some(mirroring) = self.mirror {
            memory.set_mirroring(mirroring);
        }
    }

    /// `mapper383.cpp` `readLatch`: in its first mode a read of `$8000-$BFFF` latches A16 from the
    /// chip's bank of the window read.
    fn read_latch_383(&mut self, address: u16) {
        if self.mapper == 383 && self.reg[2] == 0 && (0x8000..=0xBFFF).contains(&address) {
            let window = usize::from(address & 0x2000 != 0);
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
        writer.write_u8(self.a000);
        writer.write_u8(self.a001);
        #[cfg(feature = "board-445")]
        if let Some(vrc) = self.vrc.as_deref() {
            vrc.save_registers(writer);
        }
        #[cfg(feature = "board-613")]
        if let Some(mmc1) = self.mmc1.as_deref() {
            mmc1.save_registers(writer);
        }
        #[cfg(feature = "board-594")]
        if let Some(adpcm) = self.adpcm.as_deref() {
            adpcm.save(writer);
        }
    }

    fn load_registers(&mut self, reader: &mut StateReader) -> Result<(), InvalidState> {
        self.mmc3.load_registers(reader)?;
        for value in &mut self.reg {
            *value = reader.read_u16()?;
        }
        self.index = reader.read_u8()?;
        self.a000 = reader.read_u8()?;
        self.a001 = reader.read_u8()?;
        #[cfg(feature = "board-445")]
        if let Some(vrc) = self.vrc.as_deref_mut() {
            vrc.load_registers(reader)?;
        }
        #[cfg(feature = "board-613")]
        if let Some(mmc1) = self.mmc1.as_deref_mut() {
            mmc1.load_registers(reader)?;
        }
        #[cfg(feature = "board-594")]
        if let Some(adpcm) = self.adpcm.as_deref_mut() {
            adpcm.load(reader)?;
        }
        self.refresh();
        Ok(())
    }

    fn reset(&mut self, memory: &mut CartridgeMemory) {
        self.dip = memory.switches().unwrap_or(0);
        self.mmc3.reset(memory);
        self.power_on_registers(true);
        self.a001 = 0;
        #[cfg(feature = "board-445")]
        if let Some(vrc) = self.vrc.as_deref_mut() {
            vrc.reset(memory);
        }
        #[cfg(feature = "board-613")]
        if let Some(mmc1) = self.mmc1.as_deref_mut() {
            mmc1.reset(memory);
        }
        #[cfg(feature = "board-594")]
        if let Some(adpcm) = self.adpcm.as_deref_mut() {
            adpcm.reset();
        }
        #[cfg(feature = "board-445")]
        if self.mapper == 445 {
            self.apply_mode_445();
        }
        self.refresh();
    }

    /// `mapper475.cpp`: the board watches the reset line (`resetState` flips, the outer bank
    /// clears), which is how its menu hands over to the games. The other kinds are left alone,
    /// as the connector has no `/RESET` pin.
    fn soft_reset(&mut self, memory: &mut CartridgeMemory) {
        self.dip = memory.switches().unwrap_or(0);
        if self.mapper == 475 {
            self.power_on_registers(false);
            self.refresh();
            self.apply_mirror(memory);
        }
        // `mapper613.cpp` `reset`: RESET steps the game register, the chips keep theirs.
        if self.mapper == 613 {
            self.reg[0] = self.reg[0].wrapping_add(1) & 0xFF;
            self.refresh();
            self.apply_mirror(memory);
        }
    }

    fn irq_asserted(&self) -> bool {
        if self.mapper == 613 && self.reg[0] & 1 == 0 {
            return false;
        }
        #[cfg(feature = "board-445")]
        if self.vrc_mode() {
            return self.vrc.as_deref().is_some_and(Mapper::irq_asserted);
        }
        self.mmc3.irq_asserted()
    }

    /// `mapper445.cpp` `cpuCycle`: the VRC4's counter while it runs.
    fn on_cpu_cycle(&mut self, memory: &mut CartridgeMemory) {
        #[cfg(feature = "board-445")]
        if self.vrc_mode() {
            if let Some(vrc) = self.vrc.as_deref_mut() {
                vrc.on_cpu_cycle(memory);
            }
        }
        #[cfg(feature = "board-594")]
        if let Some(adpcm) = self.adpcm.as_deref_mut() {
            adpcm.run();
        }
        let _ = memory;
    }

    /// `mapper594.cpp` `mapperSound`.
    #[cfg(feature = "board-594")]
    fn expansion_audio_output(&self) -> Option<i32> {
        self.adpcm.as_deref().map(super::msm6585::Msm6585::output)
    }

    /// `MMC3Type::AX5202P`: the work RAM is always on.
    fn prg_ram_enabled(&self) -> bool {
        self.rom_6000.is_none()
            && self.read_wram_is_plain()
            && (!self.sharp() || self.a001 & 0x80 != 0)
    }

    fn prg_ram_writable(&self) -> bool {
        !self.sharp() || self.a001 & 0xC0 == 0x80
    }

    /// `wramWrite_MMC3`: the RAM, then the board's callback.
    fn intercept_cpu_write(
        &mut self,
        memory: &mut CartridgeMemory,
        address: u16,
        value: u8,
    ) -> bool {
        if address < 0x6000 {
            let taken = self.write_low(address, value);
            if taken {
                self.refresh();
                self.apply_mirror(memory);
            }
            return taken;
        }
        if address >= 0x8000 {
            return false;
        }
        // `MMC3Type::Sharp_revBC` (`mapper460.cpp`): the RAM and the board's callback both wait
        // for `$A001` = 1 0.
        if self.sharp() && self.a001 & 0xC0 != 0x80 {
            return true;
        }
        let offset = self.wram_offset(address);
        let ram = memory.prg_ram_mut();
        if !ram.is_empty() {
            let len = ram.len();
            ram[offset % len] = value;
        }
        self.write_wram_register(address, value);
        self.refresh();
        self.apply_mirror(memory);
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
        match address & 0xE001 {
            0xA000 => self.a000 = value,
            0xA001 => self.a001 = value,
            _ => {}
        }
        #[cfg(feature = "board-613")]
        if self.mapper == 613 && self.reg[0] & 1 == 0 {
            let cycle = memory.cpu_cycle();
            if let Some(mmc1) = self.mmc1.as_deref_mut() {
                mmc1.write_chip(cycle, address, value);
            }
            self.refresh();
            self.apply_mirror(memory);
            return;
        }
        if self.mapper == 593 {
            self.write_593(memory, address, value);
        } else if !self.write_rom_window(address, value) {
            self.mmc3.write_register(memory, address, value);
        }
        self.refresh();
        self.apply_mirror(memory);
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

    fn cpu_peek_override(&self, memory: &CartridgeMemory, address: u16) -> Option<Option<u8>> {
        if (0x6000..=0x7FFF).contains(&address) && self.rom_6000.is_none() {
            return self.read_wram(memory, address);
        }
        match self.mapper {
            // `mapper531.cpp` `readReg`: the keyboard's columns (no key: the keyboard is not
            // connected here, FIDELITY-LEADS NS17) and the LPC chip's status.
            531 if address == 0x4906 => Some(Some(0xFF)),
            531 if address == 0x4C03 => Some(Some(0)),
            // `mapper594.cpp` `readFIFO`.
            #[cfg(feature = "board-594")]
            594 if (0x5000..=0x5FFF).contains(&address) => {
                Some(self.adpcm.as_deref().map(super::msm6585::Msm6585::status))
            }
            _ => None,
        }
    }

    fn try_read_prg(&self, memory: &CartridgeMemory, address: u16) -> Option<u8> {
        if address >= 0x8000 {
            match self.pad {
                Pad::Dip => return Some(self.dip_byte()),
                Pad::Mask(mask) => {
                    let pad = u16::try_from(self.dip & u32::from(mask)).unwrap_or(0);
                    return self.mmc3.try_read_prg(memory, (address & !mask) | pad);
                }
                Pad::None => {}
            }
        }
        if (0x6000..=0x7FFF).contains(&address) {
            if let Some(bank) = self.rom_6000 {
                let rom = memory.rom().prg_rom();
                let count = i32::try_from(rom.len() / 0x2000).unwrap_or(1).max(1);
                let offset = usize::try_from(bank.rem_euclid(count)).unwrap_or(0) * 0x2000;
                return rom.get(offset + usize::from(address & 0x1FFF)).copied();
            }
            if let Some(value) = self.read_wram(memory, address) {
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
        if !self.chr_rom && !self.chr_protect {
            self.mmc3.ppu_write(memory, address, value);
        }
    }

    fn on_ppu_address_bus(&mut self, memory: &mut CartridgeMemory, address: u16, clock: i64) {
        if !self.mmc3_idle() {
            self.mmc3.on_ppu_address_bus(memory, address, clock);
        }
    }

    fn nametable_page(&self, table: i32) -> i32 {
        match self.nt {
            Some(pages) => pages[usize::try_from(table).unwrap_or(0) & 3],
            None => self.mmc3.nametable_page(table),
        }
    }

    fn ppu_irq_horizon(&self) -> Option<i64> {
        self.mmc3.ppu_irq_horizon()
    }
}

impl NrsMmc3 {
    /// Whether `$6000-$7FFF` reads the work RAM plainly.
    const fn read_wram_is_plain(&self) -> bool {
        !matches!(self.mapper, 376 | 472 | 479 | 505 | 507 | 508)
    }

    /// `MMC3Type::Sharp_revBC`: the work RAM and the board's `$6000` register wait for `$A001`.
    const fn sharp(&self) -> bool {
        matches!(self.mapper, 460 | 567 | 569 | 597 | 618)
    }
}
