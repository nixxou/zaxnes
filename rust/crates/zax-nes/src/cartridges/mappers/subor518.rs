//! Mapper 518's learning cards of the Subor computers (小霸王 中英文电脑学习卡, the SB-96 and SB-97,
//! NES20DB step 8), after NintendulatorNRS `mapper518.cpp`: `$5000` the PRG bank and, with D7, a
//! window on the card's 128 KiB of second RAM; `$5200` D2 the 32 KiB mode, D1 the nametable-picked
//! CHR page, D0 the mirroring; an LPC-10 speech chip (`lpcSubor`) at `$5300`; and the SB-97's
//! floppy controller at `$5500`/`$5600`.
//!
//! The reference turns the drive on with its DIP switch 97; this build has no DIP switch for a
//! cartridge, so the drive answers once a disk has been put in it (FIDELITY-LEADS NS17). The 256
//! KiB *Dance 2000* images keep their own board (`misc_n.rs`).

use super::fdc::Fdc;
use super::lpc10::{Lpc10, Variant};
use crate::state::{InvalidState, StateReader, StateWriter};

/// The card's state beside the `NrsSimple` banks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Subor518 {
    /// `reg[0]` (`$5000`) and `reg[1]` (`$5200`).
    pub(super) reg: [u8; 2],
    /// `chr`: the CHR page the last nametable read picked.
    chr: u8,
    /// The page at `$0000-$0FFF` now: a write there puts page 0 back without touching `chr`
    /// (`trapCHRWrite`'s `SetCHR_RAM8(0x0, 0)`).
    pub(super) mapped: u8,
    lpc: Lpc10,
    fdc: Fdc,
    /// Whether a disk has gone into the drive since the power-on: the SB-97 (`isSB97`).
    sb97: bool,
    /// `secondaryRAM`.
    ram: Box<[u8]>,
}

impl Default for Subor518 {
    fn default() -> Self {
        Self {
            reg: [0; 2],
            chr: 0,
            mapped: 0,
            lpc: Lpc10::new(Variant::Subor, 800_000, 1_789_773),
            fdc: Fdc::new(),
            sb97: false,
            ram: vec![0; 0x2_0000].into_boxed_slice(),
        }
    }
}

impl Subor518 {
    /// `reset`: the registers and the chips; the CHR page and the second RAM stay.
    pub(super) fn reset(&mut self) {
        self.reg = [0; 2];
        self.mapped = 0;
        if self.sb97 {
            self.fdc.reset();
        }
        self.lpc.reset();
    }

    /// The page `$0000-$0FFF` shows after a register write (`sync`).
    pub(super) fn sync(&mut self) {
        self.mapped = if self.reg[1] & 2 != 0 { self.chr } else { 0 };
    }

    /// Whether `$8000-$BFFF` (or all of `$8000-$FFFF`) is the second RAM.
    pub(super) const fn ram_mapped(&self) -> bool {
        self.reg[0] & 0x80 != 0
    }

    /// The second RAM's offset of a CPU address, when the RAM answers it.
    fn ram_offset(&self, address: u16) -> Option<usize> {
        if !self.ram_mapped() || address < 0x8000 {
            return None;
        }
        let bank = usize::from(self.reg[0]);
        if self.reg[1] & 4 != 0 {
            Some(((bank << 15) & 0x1_8000) | usize::from(address & 0x7FFF))
        } else if address < 0xC000 {
            Some(((bank << 14) & 0x1_C000) | usize::from(address & 0x3FFF))
        } else {
            None
        }
    }

    pub(super) fn read_ram(&self, address: u16) -> Option<u8> {
        self.ram_offset(address).map(|offset| self.ram[offset])
    }

    /// A write to the second RAM; `false` where it is not mapped.
    pub(super) fn write_ram(&mut self, address: u16, value: u8) -> bool {
        self.ram_offset(address).is_some_and(|offset| {
            self.ram[offset] = value;
            true
        })
    }

    /// `writeReg`, `$5000-$5FFF`. Returns whether the registers moved.
    pub(super) fn write_low(&mut self, address: u16, value: u8) -> bool {
        match address & 0xF00 {
            0x000 => self.reg[0] = value,
            0x200 => self.reg[1] = value,
            0x300 => {
                self.lpc.write_bits_lsb(8, value);
                return false;
            }
            0x500 => {
                if self.sb97 {
                    let register = match address & 0xFFF {
                        0x501 => 2,
                        0x500 => 7,
                        other => other & 7,
                    };
                    self.fdc.write(register, value);
                }
                return false;
            }
            _ => return false,
        }
        self.sync();
        true
    }

    fn status(&self) -> u8 {
        if self.lpc.finished() {
            0x8F
        } else if self.lpc.ready() {
            0x80
        } else {
            0
        }
    }

    /// `readReg`, `$5000-$5FFF`: `None` the open bus.
    pub(super) fn read_low(&mut self, address: u16) -> Option<u8> {
        match address & 0xF00 {
            0x300 => Some(self.status()),
            0x600 if self.sb97 => Some(self.fdc.read(address & 7)),
            _ => None,
        }
    }

    pub(super) fn peek_low(&self, address: u16) -> Option<u8> {
        match address & 0xF00 {
            0x300 => Some(self.status()),
            0x600 if self.sb97 => Some(self.fdc.peek(address & 7)),
            _ => None,
        }
    }

    /// `trapNTRead`: a nametable byte (not an attribute) picks the page from CIRAM A10.
    /// Returns whether the page at `$0000` changed.
    pub(super) fn see_nametable_read(&mut self, address: u16) -> bool {
        if self.reg[1] & 2 == 0 || !(0x2000..0x3000).contains(&address) || address & 0x3FF >= 0x3C0
        {
            return false;
        }
        let bank = address >> 10;
        let page = u8::try_from((bank >> (self.reg[1] & 1)) & 1).unwrap_or(0);
        if page == self.chr {
            return false;
        }
        self.chr = page;
        self.mapped = page;
        true
    }

    /// `trapCHRWrite`: a write to `$0000-$0FFF` puts page 0 there first. Returns whether the
    /// page changed.
    pub(super) fn see_chr_write(&mut self, address: u16) -> bool {
        if self.reg[1] & 2 == 0 || address >= 0x1000 || self.mapped == 0 {
            return false;
        }
        self.mapped = 0;
        true
    }

    /// `cpuCycle`: the speech chip, and the drive with its IRQ on the SB-97.
    pub(super) fn cpu_cycle(&mut self) -> bool {
        self.lpc.run();
        if self.sb97 {
            self.fdc.cycle();
            self.fdc.irq()
        } else {
            false
        }
    }

    pub(super) fn audio(&self) -> i32 {
        -self.lpc.audio() / 2
    }

    /// The machine the switch table names (lot 10i, `isSB97`: `ROM->dipValue == 97`): an SB-97
    /// from the power-on, its drive there before any disk.
    pub(super) fn set_sb97(&mut self) {
        self.sb97 = true;
    }

    /// The drive, which an inserted disk makes an SB-97's.
    pub(crate) fn fdc_mut(&mut self) -> &mut Fdc {
        self.sb97 = true;
        &mut self.fdc
    }

    pub(crate) const fn fdc(&self) -> &Fdc {
        &self.fdc
    }

    pub(super) fn save(&self, writer: &mut StateWriter) {
        writer.write_raw(&[self.reg[0], self.reg[1], self.chr, self.mapped]);
        writer.write_bool(self.sb97);
        self.lpc.save(writer);
        self.fdc.save(writer);
        writer.write_raw(&self.ram);
    }

    pub(super) fn load(&mut self, reader: &mut StateReader) -> Result<(), InvalidState> {
        let mut raw = [0; 4];
        reader.read_into(&mut raw)?;
        [self.reg[0], self.reg[1], self.chr, self.mapped] = raw;
        self.sb97 = reader.read_bool()?;
        self.lpc.load(reader)?;
        self.fdc.load(reader)?;
        reader.read_into(&mut self.ram)
    }
}
