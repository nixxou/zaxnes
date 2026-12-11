//! Mapper 800, the FlameCyclone homebrew multicart board (NES20DB lot 8).
//!
//! NintendulatorNRS `iNES/multicart multiple regs/mapper800.cpp` (read, not copied) is the
//! reference. Ninety-six registers at `$4020-$407F`; 2 MiB of board RAM seen through six windows
//! (`$4080-$40FF`, `$4100-$41FF`, `$4200-$43FF`, `$4400-$47FF`, `$4800-$4FFF`, `$5000-$5FFF`, each
//! with its own bank register); five 8 KiB PRG banks and eight 1 KiB CHR banks of sixteen bits,
//! D15 picking RAM, under an AND/OR pair; nametables from CIRAM or the board RAM in eight
//! arrangements; a DMA between the CPU and PPU spaces, a 16x16 multiplier, a BCD converter and an
//! IRQ counting CPU cycles, CPU-timed lines, rendered lines MMC3-style or lines MMC5-style.
//!
//! Where this differs from the reference (FIDELITY-LEADS NS17): the rendered lines are found by
//! the MMC5's three-identical-nametable-reads rule rather than from the PPU's own line and dot
//! (the reference counts at dot 260, this a few dots into the next line), and the DMA reaches
//! only what the cartridge sees: the console's RAM and registers below `$4020`, and CIRAM in the
//! CIRAM arrangement, read as 0 and are not written.
use crate::state::{InvalidState, StateReader, StateWriter};

/// The board RAM.
pub(crate) const EXRAM_SIZE: usize = 0x20_0000;

/// `mirroring`: the CIRAM or board-RAM page of each nametable, by `$404E` D0-D2.
const ARRANGEMENTS: [[u8; 4]; 8] = [
    [0, 1, 0, 1],
    [0, 0, 1, 1],
    [0, 0, 0, 0],
    [1, 1, 1, 1],
    [2, 2, 2, 2],
    [3, 3, 3, 3],
    [0, 1, 2, 3],
    [0, 1, 0, 1],
];

/// PPU reads with no new one between them before the board takes the frame as over.
const PPU_IDLE_CYCLES: u8 = 3;

/// Where a bank lands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Bank {
    Rom(usize),
    Ram(usize),
}

/// The board.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Flame800 {
    reg: [u8; 0x60],
    exram: Vec<u8>,
    counter: u8,
    enable_irq: u8,
    cycles: i16,
    irq: bool,
    /// The rendered-line detection (`Mmc5`'s rule).
    last_ppu_read: u16,
    nt_reads: u8,
    in_frame: bool,
    line: i32,
    idle: u8,
}

impl Default for Flame800 {
    fn default() -> Self {
        let mut board = Self {
            reg: [0; 0x60],
            exram: vec![0; EXRAM_SIZE],
            counter: 0,
            enable_irq: 0,
            cycles: 0,
            irq: false,
            last_ppu_read: 0,
            nt_reads: 0,
            in_frame: false,
            line: 0,
            idle: 0,
        };
        board.reset();
        board
    }
}

impl Flame800 {
    /// `reset`: the registers back, the board RAM kept.
    pub(crate) fn reset(&mut self) {
        self.reg = [0; 0x60];
        self.reg[0x04] = 0xFE;
        self.reg[0x05] = 0x7F;
        self.reg[0x06] = 0xFF;
        self.reg[0x07] = 0x7F;
        for bank in 0..8 {
            self.reg[0x10 + bank * 2] = u8::try_from(bank).unwrap_or(0);
        }
        self.reg[0x52] = 0xFF;
        self.reg[0x53] = 0xFF;
        self.reg[0x56] = 0xFF;
        self.reg[0x57] = 0xFF;
        self.counter = 0;
        self.enable_irq = 0;
        self.cycles = 0;
        self.irq = false;
        self.in_frame = false;
        self.nt_reads = 0;
    }

    fn word(&self, index: usize) -> usize {
        usize::from(self.reg[index | 1]) << 8 | usize::from(self.reg[index])
    }

    /// `SetPRG8K`/`SetCHR1K`: `(val & AND) + OR`, D15 picking RAM.
    fn bank(&self, base: usize, and: usize, or: usize) -> Bank {
        let value = self.word(base);
        let bank = ((value & self.word(and)) + self.word(or)) & 0xFFFF;
        if value & 0x8000 != 0 {
            Bank::Ram(bank)
        } else {
            Bank::Rom(bank)
        }
    }

    /// The 8 KiB PRG bank at `address` (`$6000-$FFFF`).
    pub(crate) fn prg_bank(&self, address: u16) -> Bank {
        let base = if address < 0x8000 {
            0x08
        } else {
            usize::from((address - 0x8000) >> 13) * 2
        };
        self.bank(base, 0x52, 0x50)
    }

    /// The 1 KiB CHR bank at `address` (`$0000-$1FFF`).
    pub(crate) fn chr_bank(&self, address: u16) -> Bank {
        self.bank(0x10 | (usize::from(address >> 10) & 7) << 1, 0x56, 0x54)
    }

    /// The board-RAM offset of a `$4080-$5FFF` address, `None` below `$4080`.
    fn window(&self, address: u16) -> Option<usize> {
        let a = usize::from(address & 0xFFF);
        let r = |index: usize| usize::from(self.reg[index]);
        if address >= 0x5000 {
            return Some(r(0x3D) << 12 | a);
        }
        if a & 0x800 != 0 {
            Some((r(0x3C) << 11 | 0x10_0000) + (a & 0x7FF))
        } else if a & 0x400 != 0 {
            Some((r(0x3B) << 10 | 0x18_0000) + (a & 0x3FF))
        } else if a & 0x200 != 0 {
            Some((r(0x3A) << 9 | 0x1C_0000) + (a & 0x1FF))
        } else if a & 0x100 != 0 {
            Some((r(0x39) << 8 | 0x1E_0000) + (a & 0x0FF))
        } else if a & 0x080 != 0 {
            Some((r(0x38) << 7 | 0x1F_0000) + (a & 0x07F))
        } else {
            None
        }
    }

    /// A `$4020-$5FFF` read; `None` for the APU's own registers.
    pub(crate) fn read_low(&self, address: u16) -> Option<u8> {
        if (0x4020..0x4080).contains(&address) {
            return Some(self.reg[usize::from(address - 0x4020)]);
        }
        self.window(address)
            .map(|offset| self.exram[offset % EXRAM_SIZE])
    }

    /// A `$4020-$5FFF` write. Returns whether the board took it and whether the banks moved,
    /// and the DMA request it makes (`$4056`).
    pub(crate) fn write_low(&mut self, address: u16, value: u8) -> (bool, Option<u8>) {
        if !(0x4020..0x4080).contains(&address) {
            if let Some(offset) = self.window(address) {
                self.exram[offset % EXRAM_SIZE] = value;
                return (true, None);
            }
            return (false, None);
        }
        let index = usize::from(address - 0x4020);
        self.reg[index] = value;
        let mut dma = None;
        match index {
            0x0A | 0x0B => self.coarse(1, 0x0A, 0x00),
            0x0D => self.counter = value,
            0x0E | 0x0F => {
                self.enable_irq = u8::from(address & 1 != 0);
                self.irq = false;
            }
            0x20 | 0x21 => self.coarse(1, 0x20, 0x10),
            0x22 | 0x23 => self.coarse(1, 0x22, 0x14),
            0x24 | 0x25 => self.coarse(1, 0x24, 0x18),
            0x26 | 0x27 => self.coarse(1, 0x26, 0x1C),
            0x28 | 0x29 => self.coarse(2, 0x28, 0x10),
            0x2A | 0x2B => self.coarse(2, 0x2A, 0x18),
            0x2C | 0x2D => self.coarse(3, 0x2C, 0x10),
            0x36 if value <= 5 => dma = Some(value),
            0x40..=0x43 => {
                let product = u32::from(u16::from_le_bytes([self.reg[0x40], self.reg[0x41]]))
                    * u32::from(u16::from_le_bytes([self.reg[0x42], self.reg[0x43]]));
                self.reg[0x44..0x48].copy_from_slice(&product.to_le_bytes());
            }
            0x48 | 0x49 => {
                let mut number = u32::from(self.reg[0x48]) << 8 | u32::from(self.reg[0x49]);
                for digit in &mut self.reg[0x4A..0x4F] {
                    *digit = u8::try_from(number % 10).unwrap_or(0);
                    number /= 10;
                }
            }
            _ => {}
        }
        (true, dma)
    }

    /// `applyCoarseReg`: a 16/4/2 KiB register spread over its 8/1 KiB ones.
    fn coarse(&mut self, shift: u8, coarse: usize, fine: usize) {
        let (low, high) = (self.reg[coarse], self.reg[coarse | 1]);
        for bank in 0..(1_u8 << shift) {
            let at = fine + usize::from(bank) * 2;
            self.reg[at] = (low << shift) | bank;
            self.reg[at | 1] = (high & 0x80) | ((high << shift) & 0x7F) | (low >> (8 - shift));
        }
    }

    /// The DMA's source, target and length (`$4050-$4055`).
    pub(crate) fn dma_request(&self) -> (u16, u16, u16) {
        let word = |index: usize| u16::from_le_bytes([self.reg[index], self.reg[index | 1]]);
        (word(0x30), word(0x32), word(0x34))
    }

    /// Where a nametable byte is: `None` in CIRAM (then [`Self::ciram_page`]), else the board
    /// RAM's offset.
    pub(crate) fn nametable_offset(&self, address: u16) -> Option<usize> {
        let table = usize::from((address >> 10) & 3);
        let page = usize::from(ARRANGEMENTS[usize::from(self.reg[0x2E] & 7)][table]);
        let within = usize::from(address & 0x3FF);
        match self.reg[0x2F] & 3 {
            0 => None,
            1 => Some((usize::from(self.reg[0x3C]) << 11 | 0x10_0000) + (page & 1) * 0x400 + within),
            mode => {
                let mask = if mode == 3 { 3 } else { 1 };
                Some((usize::from(self.reg[0x3D]) << 12) + (page & mask) * 0x400 + within)
            }
        }
    }

    /// The CIRAM page of `table` in the CIRAM arrangement.
    pub(crate) fn ciram_page(&self, table: i32) -> Option<i32> {
        (self.reg[0x2F].trailing_zeros() >= 2).then(|| {
            i32::from(ARRANGEMENTS[usize::from(self.reg[0x2E] & 7)][usize::try_from(table).unwrap_or(0) & 3] & 1)
        })
    }

    pub(crate) fn exram(&self, offset: usize) -> u8 {
        self.exram[offset % EXRAM_SIZE]
    }

    pub(crate) fn set_exram(&mut self, offset: usize, value: u8) {
        self.exram[offset % EXRAM_SIZE] = value;
    }

    pub(crate) const fn irq(&self) -> bool {
        self.irq
    }

    /// `cpuCycle`, and the end of the frame the PPU's silence marks.
    pub(crate) fn cpu_cycle(&mut self) {
        let mode = self.reg[0x0C];
        if self.enable_irq & 1 != 0 && mode & 2 != 0 {
            let due = if mode & 1 == 0 {
                true
            } else {
                self.cycles -= 3;
                self.cycles <= 0
            };
            if due {
                if mode & 1 != 0 {
                    self.cycles += 341;
                }
                self.counter = self.counter.wrapping_sub(1);
                if self.counter == 0 {
                    self.counter = self.reg[0x0D];
                    self.irq = true;
                }
            }
        }
        if self.idle > 0 {
            self.idle -= 1;
            if self.idle == 0 {
                self.leave_frame();
            }
        }
    }

    /// The frame is over (`scanline >= 240 || !isRendering`).
    fn leave_frame(&mut self) {
        self.in_frame = false;
        if self.enable_irq & 1 != 0 && self.reg[0x0C] & 3 == 1 {
            self.enable_irq = 0;
            self.reg[0x0D] = 0;
            self.irq = false;
        }
    }

    /// A PPU read: three identical nametable reads start a line.
    pub(crate) fn see_ppu_read(&mut self, address: u16) {
        if self.nt_reads >= 2 && (0x2000..0x3000).contains(&address) && address == self.last_ppu_read {
            self.nt_reads = 0;
            self.line_start();
        } else if (0x2000..0x3000).contains(&address) && address == self.last_ppu_read {
            self.nt_reads += 1;
        } else {
            self.nt_reads = 0;
        }
        self.last_ppu_read = address;
        self.idle = PPU_IDLE_CYCLES;
    }

    /// A rendered line begins (`ppuCycle`'s two PPU modes).
    fn line_start(&mut self) {
        if self.in_frame {
            self.line += 1;
        } else {
            self.in_frame = true;
            self.line = 0;
        }
        let mode = self.reg[0x0C];
        if self.enable_irq & 1 == 0 || mode & 2 != 0 || self.line >= 240 {
            return;
        }
        if mode & 1 != 0 {
            if self.line == i32::from(self.reg[0x0D]) {
                self.irq = true;
            }
        } else {
            self.counter = if self.counter == 0 {
                self.reg[0x0D]
            } else {
                self.counter - 1
            };
            if self.counter == 0 {
                self.irq = true;
            }
        }
    }

    pub(crate) fn save(&self, writer: &mut StateWriter) {
        writer.write_raw(&self.reg);
        writer.write_raw(&self.exram);
        writer.write_raw(&[self.counter, self.enable_irq, self.nt_reads, self.idle]);
        writer.write_u16(u16::from_le_bytes(self.cycles.to_le_bytes()));
        writer.write_bool(self.irq);
        writer.write_bool(self.in_frame);
        writer.write_u16(self.last_ppu_read);
        writer.write_u32(u32::from_le_bytes(self.line.to_le_bytes()));
    }

    pub(crate) fn load(&mut self, reader: &mut StateReader) -> Result<(), InvalidState> {
        reader.read_into(&mut self.reg)?;
        reader.read_into(&mut self.exram)?;
        let mut raw = [0; 4];
        reader.read_into(&mut raw)?;
        [self.counter, self.enable_irq, self.nt_reads, self.idle] = raw;
        self.cycles = i16::from_le_bytes(reader.read_u16()?.to_le_bytes());
        self.irq = reader.read_bool()?;
        self.in_frame = reader.read_bool()?;
        self.last_ppu_read = reader.read_u16()?;
        self.line = i32::from_le_bytes(reader.read_u32()?.to_le_bytes());
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{Bank, Flame800};

    #[test]
    fn coarse_registers_multiplier_and_bcd() {
        let mut board = Flame800::default();
        // A 16 KiB bank 3 at `$8000`: 8 KiB banks 6 and 7.
        board.write_low(0x402A, 3);
        assert_eq!(Bank::Rom(6), board.prg_bank(0x8000));
        assert_eq!(Bank::Rom(7), board.prg_bank(0xA000));
        // RAM with D15, which stays in the number until the RAM's size wraps it.
        board.write_low(0x402B, 0x80);
        assert_eq!(Bank::Ram(0x8006), board.prg_bank(0x8000));
        for (address, value) in [(0x4060, 0x34), (0x4061, 0x12), (0x4062, 0x10), (0x4063, 0)] {
            board.write_low(address, value);
        }
        assert_eq!(Some(0x40), board.read_low(0x4064));
        assert_eq!(Some(0x23), board.read_low(0x4065));
        assert_eq!(Some(0x01), board.read_low(0x4066));
        board.write_low(0x4068, 0x30);
        board.write_low(0x4069, 0x39);
        // `$3039` = 12345.
        assert_eq!(
            [5, 4, 3, 2, 1],
            [0x406A, 0x406B, 0x406C, 0x406D, 0x406E].map(|a| board.read_low(a).unwrap())
        );
    }

    #[test]
    fn windows_reach_the_board_ram() {
        let mut board = Flame800::default();
        board.write_low(0x405D, 2); // `$5000` window bank 2.
        board.write_low(0x5123, 0x77);
        assert_eq!(0x77, board.exram(0x2123));
        board.write_low(0x4058, 1); // `$4080` window bank 1.
        board.write_low(0x4081, 0x66);
        assert_eq!(0x66, board.exram(0x1F_0081));
    }
}
