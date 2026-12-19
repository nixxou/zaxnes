//! Lot NES20DB step 8: the NintendulatorNRS boards built on no shared helper (`iNES/mapperNNN.cpp`
//! and `iNES/multicart multiple regs/`, read, not copied) — discrete multicarts and a few
//! bootlegs with registers, nametable pages or a CHR latch of their own. One `sync` arm per number,
//! in the reference's terms.
//!
//! The DIP switches are the cartridge's switch word (lot 10i), or the reference's defaults when
//! the switch table does not list the game (`mapper463.cpp` sets `0x010` when none is set).

#[cfg(feature = "board-bbk")]
use super::bbk171::Bbk;
#[cfg(feature = "board-800")]
use super::flame800::{Bank, Flame800};
#[cfg(feature = "board-lpc10")]
use super::lpc10::{Lpc10, Variant};
#[cfg(feature = "board-518")]
use super::subor518::Subor518;
use super::{windows_for, Mapper};
use crate::cartridges::{BankWindows, CartridgeMemory, ChrFetch, ChrView};
use crate::state::{InvalidState, StateReader, StateWriter};
use crate::NametableMirroring;

/// `mapper469.cpp`'s BlazePro FDS multicart: an FPGA that runs one FDS game at a time, the
/// disk sides read from the PRG-ROM at `$5103`, the RAM adapter's timer and data IRQs, and a
/// disk swap the reference fakes from the `$5032` reads.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Blaze469 {
    mode: u8,
    bank: u8,
    disk: u8,
    control: u8,
    pointer: u32,
    data_counter: u32,
    pending_data: bool,
    inserted: bool,
    change_count: u32,
    eject_count: u32,
    change_state: u8,
    timer_counter: u16,
    timer_latch: u16,
    timer_enabled: bool,
    timer_repeat: bool,
    pending_timer: bool,
}

impl Blaze469 {
    /// `reset`.
    fn power_on() -> Self {
        Self {
            bank: 0xFF,
            inserted: true,
            ..Self::default()
        }
    }

    /// Whether the FPGA runs the FDS (mode 4): 32 KiB of RAM over `$6000-$DFFF`.
    const fn fds(&self) -> bool {
        self.mode >> 4 == 4
    }

    /// `readReg`; `None` is the open bus.
    fn read(&mut self, prg: &[u8], address: u16) -> Option<u8> {
        match address & 0x0FFF {
            0x030 => {
                let value = u8::from(self.pending_timer)
                    | (u8::from(!self.pending_timer && self.pending_data) << 1);
                self.pending_data = false;
                self.pending_timer = false;
                Some(value)
            }
            0x032 => {
                if self.eject_count == 0 {
                    match self.change_state {
                        0 if self.change_count >= 1_789_772 * 3 => {
                            self.change_state = 1;
                            self.eject_count = 50_000;
                            self.inserted = true;
                        }
                        0 => {}
                        1 => {
                            self.change_state = 2;
                            self.eject_count = 50_000;
                            self.inserted = false;
                        }
                        _ => {
                            self.change_state = 0;
                            self.inserted = true;
                            self.disk ^= 1;
                        }
                    }
                }
                self.change_count = 0;
                Some(if self.inserted { 0x00 } else { 0x05 })
            }
            0x103 => Some(self.disk_byte(prg)),
            _ => None,
        }
    }

    /// The side-effect-free read.
    fn peek(&self, prg: &[u8], address: u16) -> Option<u8> {
        match address & 0x0FFF {
            0x030 => Some(
                u8::from(self.pending_timer)
                    | (u8::from(!self.pending_timer && self.pending_data) << 1),
            ),
            0x032 => Some(if self.inserted { 0x00 } else { 0x05 }),
            0x103 => Some(self.disk_byte(prg)),
            _ => None,
        }
    }

    /// The disk byte under the pointer: side `disk - 2`'s 32 KiB halves at `$38000` of its
    /// 256 KiB.
    fn disk_byte(&self, prg: &[u8]) -> u8 {
        if prg.is_empty() {
            return 0;
        }
        let side = (i64::from(self.disk) - 2) * 2 + i64::from((self.pointer >> 15) & 1);
        let offset = (side << 18) | 0x3_8000 | i64::from(self.pointer & 0x7FFF);
        let len = i64::try_from(prg.len()).unwrap_or(1);
        prg[usize::try_from(offset.rem_euclid(len)).unwrap_or(0)]
    }

    /// `writeReg`. Returns whether the banks change.
    fn write(&mut self, address: u16, value: u8) -> bool {
        match address & 0x0FFF {
            0x020 => self.timer_latch = (self.timer_latch & 0xFF00) | u16::from(value),
            0x021 => self.timer_latch = (self.timer_latch & 0x00FF) | (u16::from(value) << 8),
            0x022 => {
                self.timer_repeat = value & 1 != 0;
                self.timer_enabled = value & 2 != 0;
                if self.timer_enabled {
                    self.timer_counter = self.timer_latch;
                } else {
                    self.pending_timer = false;
                }
            }
            0x025 => {
                self.control = value;
                self.data_counter = 0;
                return true;
            }
            0x100 => {
                self.pointer = 0xFFFB;
                self.change_count = 0;
            }
            0x102 => {
                self.pointer = self.pointer.wrapping_add(1);
                self.pending_data = false;
            }
            0x110 => {
                self.disk = value;
                self.change_count = 0;
                return true;
            }
            0x700 => {
                self.mode = value;
                return true;
            }
            0x701 => {
                self.bank = value;
                return true;
            }
            _ => {}
        }
        false
    }

    /// `cpuCycle`; returns the IRQ line.
    fn cpu_cycle(&mut self) -> bool {
        if self.timer_enabled {
            if self.timer_counter == 0 {
                self.pending_timer = true;
                if self.timer_repeat {
                    self.timer_counter = self.timer_latch;
                } else {
                    self.timer_enabled = false;
                }
            } else {
                self.timer_counter -= 1;
            }
        }
        self.data_counter += 3;
        while self.data_counter >= 448 {
            self.data_counter -= 448;
            self.pending_data = true;
        }
        self.change_count = self.change_count.saturating_add(1);
        self.eject_count = self.eject_count.saturating_sub(1);
        (self.control & 0x80 != 0 && self.pending_data) || self.pending_timer
    }

    fn save(&self, writer: &mut StateWriter) {
        writer.write_raw(&[
            self.mode,
            self.bank,
            self.disk,
            self.control,
            self.change_state,
        ]);
        for value in [
            self.pointer,
            self.data_counter,
            self.change_count,
            self.eject_count,
        ] {
            writer.write_u32(value);
        }
        writer.write_u16(self.timer_counter);
        writer.write_u16(self.timer_latch);
        for flag in [
            self.pending_data,
            self.inserted,
            self.timer_enabled,
            self.timer_repeat,
            self.pending_timer,
        ] {
            writer.write_bool(flag);
        }
    }

    fn load(&mut self, reader: &mut StateReader) -> Result<(), InvalidState> {
        let mut raw = [0; 5];
        reader.read_into(&mut raw)?;
        [
            self.mode,
            self.bank,
            self.disk,
            self.control,
            self.change_state,
        ] = raw;
        self.pointer = reader.read_u32()?;
        self.data_counter = reader.read_u32()?;
        self.change_count = reader.read_u32()?;
        self.eject_count = reader.read_u32()?;
        self.timer_counter = reader.read_u16()?;
        self.timer_latch = reader.read_u16()?;
        self.pending_data = reader.read_bool()?;
        self.inserted = reader.read_bool()?;
        self.timer_enabled = reader.read_bool()?;
        self.timer_repeat = reader.read_bool()?;
        self.pending_timer = reader.read_bool()?;
        Ok(())
    }
}

/// `mapper257-Small.h` `BankLUT`: the two 16 KiB banks of each mode (`$5000` D0-D6), high
/// nibble `$8000`, low `$C000`. Columns 0-15 put 0-3 at `$8000` and bank 3 (bank 2 in the second
/// half, bank 0 from column 12 of the last row) at `$C000`; columns 16-31 alternate `$45`/`$67`
/// (`$47`/`$67` on the odd rows).
const fn dongda_small_banks(mode: u8) -> u8 {
    let row = (mode >> 5) & 3;
    let column = mode & 31;
    if column < 16 {
        let low = match (row, column) {
            (0 | 1, _) => 3,
            (3, 12..) => 0,
            _ => 2,
        };
        ((column & 3) << 4) | low
    } else if column & 1 != 0 {
        0x67
    } else if row & 1 != 0 {
        0x47
    } else {
        0x45
    }
}

/// A board of NintendulatorNRS with no shared helper.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NrsSimple {
    banks: BankWindows,
    mapper: u16,
    /// Registers, by kind (`PRG[]`, `CHR[]`, `reg[]`, `Mirror[]` of the reference's files).
    reg: [u8; 20],
    /// 463's register-select address bits (`mapper463.cpp`, `addr & ROM->dipValue`): the
    /// cartridge's switch word (lot 10i), `$010` when the switch table does not list the game.
    /// Refreshed at reset.
    dip_select: u16,
    /// 257's DIP switches (`mapper257-Large.h`'s protection read, the branding): the low byte of
    /// the cartridge's switch word (lot 10i), 0 for a game the switch table does not list.
    dip: u8,
    /// `mapper127.cpp`'s IRQ, `mapper495.cpp`'s two CHR latches, `mapper497.cpp`'s table.
    irq_enabled: bool,
    irq_counter: u8,
    irq_line: bool,
    /// `mapper535.cpp` and `mapper548.cpp`'s 16-bit CPU-cycle counters.
    counter: u16,
    /// `mapper595.cpp`'s SST39SF040 (`h_FlashROM.cpp`): the command state (`reg[1]`) and the
    /// busy count its status reads run down.
    flash_busy: u32,
    latch: [u8; 2],
    nt: u8,
    /// Whether the image has CHR-ROM.
    chr_rom: bool,
    /// Derived: the mirroring, the CIRAM page of each table, CHR-RAM write protection, the
    /// `$6000` ROM bank.
    mirroring: Option<NametableMirroring>,
    pages: Option<[i32; 4]>,
    chr_protect: bool,
    rom_6000: Option<i32>,
    /// Mapper 469's FPGA.
    blaze: Option<Box<Blaze469>>,
    /// Mapper 257's large board (`mapper257-Large.h`): the first 32 KiB unshuffled from 1 KiB
    /// pieces of the PRG-ROM; `None` on the small board and the other kinds.
    unshuffled: Option<Box<[u8; 0x8000]>>,
    /// The NES 2.0 submapper (177, 178 and 241 pick their voice boards with it).
    sub: u8,
    /// Mapper 163.1's 3-bit ADPCM chip, and whether its PRG-ROM reaches 2 MiB.
    #[cfg(feature = "board-163")]
    adpcm: Option<Box<super::adpcm3bit::Adpcm3Bit>>,
    big_prg: bool,
    /// The LPC-10 chip of 177.1 (`lpcABM`), 178.2 and 241.1-2 (`lpcGeneric`).
    #[cfg(feature = "board-lpc10")]
    lpc: Option<Box<Lpc10>>,
    /// Mapper 800's board.
    #[cfg(feature = "board-800")]
    flame: Option<Box<Flame800>>,
    /// Mapper 518's Subor learning cards (`mapper518.cpp`).
    #[cfg(feature = "board-518")]
    subor: Option<Box<Subor518>>,
    /// The BBK computers (`mapper171.cpp`).
    #[cfg(feature = "board-bbk")]
    bbk: Option<Box<Bbk>>,
}

impl NrsSimple {
    /// The floppy drive of the computer this board is (a BBK, or a Subor card's SB-97).
    #[cfg(any(feature = "board-518", feature = "board-bbk"))]
    pub(crate) fn machine_fdc_mut(&mut self) -> Option<&mut super::fdc::Fdc> {
        #[cfg(feature = "board-bbk")]
        if let Some(bbk) = self.bbk.as_deref_mut() {
            return Some(bbk.fdc_mut());
        }
        #[cfg(feature = "board-518")]
        if let Some(subor) = self.subor.as_deref_mut() {
            return Some(subor.fdc_mut());
        }
        None
    }

    #[cfg(any(feature = "board-518", feature = "board-bbk"))]
    pub(crate) fn machine_fdc(&self) -> Option<&super::fdc::Fdc> {
        #[cfg(feature = "board-bbk")]
        if let Some(bbk) = self.bbk.as_deref() {
            return Some(bbk.fdc());
        }
        #[cfg(feature = "board-518")]
        if let Some(subor) = self.subor.as_deref() {
            return Some(subor.fdc());
        }
        None
    }

    /// The register-select bits of the switch word, `$010` without one (`mapper463.cpp`).
    fn dip_select(memory: &CartridgeMemory) -> u16 {
        u16::try_from(memory.switches().unwrap_or(0x010) & 0x0FFF).unwrap_or(0x010)
    }

    pub(crate) fn new(memory: &CartridgeMemory, mapper: i32) -> Self {
        let mut board = Self {
            banks: windows_for(memory),
            mapper: u16::try_from(mapper).unwrap_or(0),
            reg: [0; 20],
            dip_select: Self::dip_select(memory),
            dip: memory.switches().unwrap_or(0).to_le_bytes()[0],
            irq_enabled: false,
            irq_counter: 0,
            irq_line: false,
            counter: 0,
            flash_busy: 0,
            latch: [0; 2],
            nt: 0,
            chr_rom: !memory.rom().chr_rom().is_empty(),
            mirroring: None,
            pages: None,
            chr_protect: false,
            rom_6000: None,
            blaze: (mapper == 469).then(|| Box::new(Blaze469::power_on())),
            sub: {
                let header = memory.rom().header();
                if header.is_nes20 {
                    u8::try_from(header.submapper & 0x0F).unwrap_or(0)
                } else {
                    0
                }
            },
            #[cfg(feature = "board-163")]
            adpcm: (mapper == 163).then(Box::default),
            big_prg: memory.rom().prg_rom().len() >= 0x20_0000,
            #[cfg(feature = "board-lpc10")]
            lpc: match mapper {
                177 => Some(Box::new(Lpc10::new(Variant::Abm, 640_000, 1_789_773))),
                241 => Some(Box::new(Lpc10::new(Variant::Generic, 768_000, 1_789_773))),
                178 => Some(Box::new(Lpc10::new(Variant::Generic, 800_000, 1_789_773))),
                _ => None,
            },
            unshuffled: (mapper == 257 && Self::dongda_large(memory)).then(|| {
                let rom = memory.rom().prg_rom();
                let mut data: Box<[u8; 0x8000]> = vec![0; 0x8000]
                    .into_boxed_slice()
                    .try_into()
                    .unwrap_or_else(|_| unreachable!());
                for bank in 0..32 {
                    for offset in 0..0x400 {
                        let from = 0x4_1C00 | bank << 13 | offset;
                        data[bank << 10 | offset] =
                            rom.get(from % rom.len().max(1)).copied().unwrap_or(0);
                    }
                }
                data
            }),
            #[cfg(feature = "board-800")]
            flame: (mapper == 800).then(Box::default),
            #[cfg(feature = "board-518")]
            subor: (mapper == 518).then(Box::default),
            #[cfg(feature = "board-bbk")]
            bbk: (mapper == 171).then(Box::default),
        };
        board.power_on();
        board.sync();
        board
    }

    /// `mapper257.cpp` `Load`: submapper 2, or a submapper-0 image of 512 KiB or more, is the
    /// large board.
    fn dongda_large(memory: &CartridgeMemory) -> bool {
        let header = memory.rom().header();
        match (header.is_nes20, header.submapper) {
            (true, 1) => false,
            (true, 2) => true,
            _ => memory.rom().prg_rom().len() >= 0x8_0000,
        }
    }

    /// Each kind's `reset(RESET_HARD)`.
    fn power_on(&mut self) {
        self.reg = [0; 20];
        self.irq_enabled = false;
        self.irq_counter = 0;
        self.irq_line = false;
        self.counter = 0;
        self.flash_busy = 0;
        self.latch = [0; 2];
        self.nt = 0;
        if let Some(blaze) = self.blaze.as_deref_mut() {
            *blaze = Blaze469::power_on();
        }
        #[cfg(feature = "board-lpc10")]
        if let Some(lpc) = self.lpc.as_deref_mut() {
            lpc.reset();
        }
        #[cfg(feature = "board-163")]
        if let Some(adpcm) = self.adpcm.as_deref_mut() {
            adpcm.reset();
        }
        #[cfg(feature = "board-800")]
        if let Some(flame) = self.flame.as_deref_mut() {
            flame.reset();
        }
        #[cfg(feature = "board-518")]
        if let Some(subor) = self.subor.as_deref_mut() {
            subor.reset();
        }
        #[cfg(feature = "board-bbk")]
        if let Some(bbk) = self.bbk.as_deref_mut() {
            bbk.reset();
        }
        match self.mapper {
            // `h_N118.cpp` `reset`: R0-R7 = 0, 2, 4, 5, 6, 7, 0, 1.
            486 => self.reg[..8].copy_from_slice(&[0, 2, 4, 5, 6, 7, 0, 1]),
            // `mapper548.cpp`: `latch = 7`, `reg = latch ^ 5`.
            548 => {
                self.reg[0] = 7;
                self.reg[1] = 2;
            }
            // `mapper127.cpp`: `PRG[i] = 0xF`.
            127 => self.reg[..4].fill(0x0F),
            // `mapper326.cpp`: `CHR[i] = i` in `reg[0-15]`, `PRG[i] = 0xFC | i` in `reg[16-19]`.
            326 => {
                for (index, value) in self.reg.iter_mut().enumerate() {
                    *value = u8::try_from(index).unwrap_or(0);
                }
                self.reg[16..20].copy_from_slice(&[0xFC, 0xFD, 0xFE, 0xFF]);
            }
            582 => self.reg[..4].fill(0xFF),
            // `mapper365.cpp`: `prg[i] = i | 0xFC`.
            365 => self.reg[..4].copy_from_slice(&[0xFC, 0xFD, 0xFE, 0xFF]),
            // `mapper257-Small.h`: `Mode = 0x0E`.
            257 if self.unshuffled.is_none() => self.reg[0] = 0x0E,
            // `mapper440.cpp` `Reset`: `Mode = 0x0E`, `Index = 0`.
            440 => self.reg[0] = 0x0E,
            605 => self.reg[1] = 1,
            _ => {}
        }
    }

    fn prg16(&mut self, slot: usize, bank: i32) {
        self.banks.map_prg_16k(slot, bank);
    }

    fn nrom(&mut self, bank: i32) {
        self.banks.map_prg_16k(0, bank);
        self.banks.map_prg_16k(2, bank);
    }

    const fn h_or_v(horizontal: bool) -> NametableMirroring {
        if horizontal {
            NametableMirroring::Horizontal
        } else {
            NametableMirroring::Vertical
        }
    }

    /// Each kind's `sync`.
    #[allow(clippy::too_many_lines)] // One arm per kind, as the reference has one file each.
    fn sync(&mut self) {
        self.mirroring = None;
        self.pages = None;
        self.chr_protect = false;
        self.rom_6000 = None;
        let r = self.reg.map(i32::from);
        match self.mapper {
            // `mapper127.cpp`: `reg[0-3]` PRG, `reg[4-11]` CHR, `reg[12-15]` the table pages.
            127 => {
                for (slot, bank) in r[..4].iter().enumerate() {
                    self.banks.map_prg_8k(slot, *bank);
                }
                for (slot, bank) in r[4..12].iter().enumerate() {
                    self.banks.map_chr_1k(slot, *bank);
                }
                self.pages = Some([r[12], r[13], r[14], r[15]]);
            }
            // `mapper293.cpp`: `reg[0]` Reg1, `reg[1]` Reg2.
            293 => {
                let (reg1, reg2) = (r[0], r[1]);
                let mode = (if reg1 & 0x08 != 0 { 2 } else { 0 }) | i32::from(reg2 & 0x40 != 0);
                let outer = (if reg2 & 0x01 != 0 { 0x20 } else { 0 })
                    | (if reg2 & 0x20 != 0 { 0x10 } else { 0 })
                    | (if reg2 & 0x10 != 0 { 0x08 } else { 0 });
                let inner = reg1 & 7;
                match mode {
                    0 => {
                        self.prg16(0, outer | inner);
                        self.prg16(2, outer | 7);
                    }
                    1 => {
                        self.prg16(0, outer | (inner & !1));
                        self.prg16(2, outer | 7);
                    }
                    2 => self.nrom(outer | inner),
                    _ => self.banks.map_prg_32k((outer | inner) >> 1),
                }
                self.banks.map_chr_8k(0);
                self.mirroring = Some(Self::h_or_v(reg2 & 0x80 != 0));
            }
            // `mapper310.cpp`.
            310 => {
                self.banks.map_chr_8k(r[2]);
                let prg = (r[0] & 0x3F) | ((r[1] << 4) & !0x3F);
                match r[1] & 3 {
                    0 => {
                        self.banks.map_prg_32k(prg >> 1);
                        self.chr_protect = true;
                    }
                    1 => {
                        self.prg16(0, prg);
                        self.prg16(2, prg | 7);
                    }
                    2 => {
                        for slot in 0..4 {
                            self.banks.map_prg_8k(slot, (prg << 1) | (r[0] >> 7));
                        }
                    }
                    _ => {
                        self.nrom(prg);
                        self.chr_protect = true;
                    }
                }
                self.mirroring = Some(Self::h_or_v(r[0] & 0x40 != 0));
            }
            // `mapper326.cpp`: `reg[0-7]` CHR, `reg[8-15]` the tables' D0 (`$2000-$3FFF`), `reg[16-19]`
            // PRG.
            326 => {
                for (slot, bank) in r[16..20].iter().enumerate() {
                    self.banks.map_prg_8k(slot, *bank);
                }
                for (slot, bank) in r[..8].iter().enumerate() {
                    self.banks.map_chr_1k(slot, *bank);
                }
                self.pages = Some([r[8] & 1, r[9] & 1, r[10] & 1, r[11] & 1]);
            }
            // `mapper463.cpp`: `reg[1]` PRG, `reg[2]` CHR.
            463 => {
                let nrom256 = i32::from(r[0] & 0x04 == 0);
                self.prg16(0, r[1] & !nrom256);
                self.prg16(2, r[1] | nrom256);
                self.banks.map_chr_8k(r[2]);
                self.mirroring = Some(Self::h_or_v(r[0] & 0x01 != 0));
            }
            // `mapper476.cpp`.
            476 => {
                if r[2] & 4 != 0 {
                    self.banks.map_prg_32k(r[0]);
                } else {
                    self.nrom(r[0]);
                }
                self.banks.map_chr_8k(0);
                self.mirroring = Some(Self::h_or_v(r[2] & 1 != 0));
            }
            // `mapper495.cpp`: `reg[0-2]` PRG, `reg[4-7]` CHR, an MMC2-style latch per half.
            495 => {
                for (slot, bank) in r[..3].iter().enumerate() {
                    self.banks.map_prg_8k(slot, *bank);
                }
                self.banks.map_prg_8k(3, 0xFF);
                let low = r[4 + usize::from(self.latch[0])];
                let high = r[4 + usize::from(self.latch[1]) + 2];
                self.banks.map_chr_4k(0, low);
                self.banks.map_chr_4k(4, high);
                match low >> 6 {
                    0 => self.pages = Some([0, 0, 0, 1]),
                    1 => self.pages = Some([0, 0, 1, 1]),
                    2 => self.pages = Some([0, 1, 0, 1]),
                    _ => self.pages = Some([1, 1, 1, 1]),
                }
            }
            // `mapper497.cpp`: the second pattern table follows the table last fetched.
            497 => {
                self.banks.map_prg_32k(0);
                self.banks.map_chr_4k(0, 0);
                let nt = i32::from(self.nt);
                let high = if r[0] & 2 != 0 && !(r[0] & 1 != 0 && nt == 3) {
                    nt + 2
                } else {
                    1
                };
                self.banks.map_chr_4k(4, high);
            }
            // `mapper535.cpp` (LH53, an FDS conversion): ROM at `$6000`, 32 KiB bank 3, work RAM over
            // `$B800-$D7FF` (in `try_read_prg`).
            535 => {
                self.rom_6000 = Some(r[0]);
                self.banks.map_prg_32k(3);
                self.banks.map_chr_8k(0);
            }
            // `mapper469.cpp` `sync`: mode 4 is the FDS (RAM to `$DFFF`, its BIOS bank at
            // `$E000`, the RAM adapter's mirroring bit); the others a 32 KiB ROM bank.
            469 => {
                if let Some(blaze) = self.blaze.as_deref() {
                    if blaze.fds() {
                        self.banks.map_prg_8k(3, (i32::from(blaze.bank) << 5) | 7);
                        self.mirroring = Some(Self::h_or_v(blaze.control & 8 != 0));
                    } else {
                        self.banks.map_prg_32k(i32::from(blaze.bank));
                        self.mirroring = Some(NametableMirroring::Horizontal);
                    }
                }
                self.banks.map_chr_8k(0);
            }
            // `mapper257-Large.h`: D4 a 32 KiB bank, else `$8000` the unshuffled data or (D6) an
            // 8 KiB bank, the rest the unshuffled data (in `try_read_prg`).
            257 if self.unshuffled.is_some() => {
                if r[0] & 0x10 != 0 {
                    self.banks.map_prg_32k(((r[1] << 1) & 0x10) | (r[0] & 7));
                } else if r[0] & 0x40 != 0 {
                    self.banks
                        .map_prg_8k(0, 0x20 | ((r[0] >> 1) & 0x10) | (r[0] & 0x0F));
                }
                self.banks.map_chr_8k(0);
                self.mirroring = Some(Self::h_or_v(r[0] & 0x78 == 0x58));
            }
            // `mapper257-Small.h`: the mode's two banks; `prgSW` never changes (the reference
            // stores it only when it is written its own value), so the mirroring stays
            // horizontal.
            257 => {
                let banks = i32::from(dongda_small_banks(self.reg[0] & 0x7F));
                self.prg16(0, banks >> 4);
                self.prg16(2, banks & 0x0F);
                self.banks.map_chr_8k(0);
                self.mirroring = Some(NametableMirroring::Horizontal);
            }
            // `mapper440.cpp` `Sync` (Sonic REC-9388): 32 KiB from `$5000` D5-D6 and D0, 8 KiB of
            // CHR-RAM, `$5100` D1 the mirroring; the 1 bpp mode (`$5000` D7) is in `ppu_peek`.
            440 => {
                self.banks.map_prg_32k(((r[0] >> 5) & 3) | (r[0] & 1));
                self.banks.map_chr_8k(0);
                self.mirroring = Some(Self::h_or_v(r[1] & 2 != 0));
            }
            // `mapper163.cpp` `sync` (submapper 1): 32 KiB, A15-A16 fixed unless `reg[3]` D2.
            163 => {
                let fixed = if r[3] & 4 != 0 { 0 } else { 3 };
                self.banks.map_prg_32k((r[2] << 4) | (r[0] & 0x0F) | fixed);
                self.banks.map_chr_8k(0);
            }
            // `mapper177.cpp` `sync1` (Hengge Dianzi with the LPC chip) and `mapper241.cpp`
            // `sync2`: 32 KiB banks, a work RAM bank from D6-D7, and (D5 on 177, D4 on 241) the
            // lower 4 KiB of CHR-RAM following the PPU's A8-A9 at A13's rise.
            177 | 241 if self.mapper == 177 || self.sub == 2 => {
                self.banks.map_prg_32k(r[0] & 0x1F);
                let split = if self.mapper == 177 { 0x20 } else { 0x10 };
                if r[0] & split != 0 {
                    self.banks.map_chr_4k(0, i32::from(self.latch[0]));
                    self.banks.map_chr_4k(4, 3);
                } else {
                    self.banks.map_chr_8k(0);
                }
            }
            // `mapper241.cpp` `sync01`: the latch's 32 KiB bank (the 1 bpp modes in `ppu_peek`).
            241 => {
                self.banks.map_prg_32k(r[0]);
                self.banks.map_chr_8k(0);
            }
            // `mapper178.cpp` `sync`, submapper 2.
            178 => {
                let prg = (r[2] << 3) | (r[1] & 7);
                match (r[0] >> 1) & 3 {
                    0 => self.banks.map_prg_32k(prg >> 1),
                    1 => {
                        self.prg16(0, prg);
                        self.prg16(2, prg | 7);
                    }
                    2 => self.nrom(prg),
                    _ => {
                        self.prg16(0, prg);
                        self.prg16(2, prg | 6);
                    }
                }
                self.banks.map_chr_8k(0);
                self.mirroring = Some(Self::h_or_v(r[0] & 1 != 0));
            }
            // `mapper365.cpp` (Asder PC-95): four 8 KiB banks (the last's D0 forced) and eight
            // 1 KiB CHR-RAM pages.
            365 => {
                self.reg[3] |= 1;
                for slot in 0..4 {
                    self.banks.map_prg_8k(slot, i32::from(self.reg[slot]));
                }
                for slot in 0..8 {
                    self.banks.map_chr_1k(slot, i32::from(self.reg[4 + slot]));
                }
            }
            // `mapper371.cpp` (Spanish PEC-586): `$5000` D0-D3 the 16 KiB bank, `$5100` D0 its
            // D4 (and the tape), `$5000` D4-D6 = 5 a 512 KiB mode mirroring it, `$5100` D1 the
            // mirroring; the 1 bpp mode (`$5000` D7) is in `ppu_peek`.
            // `mapper518.cpp` `sync`: `$5000` the bank (16 KiB, the last fixed at bank 0, or 32
            // KiB with `$5200` D2; the second RAM answers instead with `$5000` D7, in
            // `try_read_prg`), CHR-RAM's first 4 KiB the page the nametables picked.
            // `mapper171.cpp` `sync`: the mirroring, the eight 1 KiB CHR banks outside the split
            // mode (the PRG is read through `Bbk::read`).
            #[cfg(feature = "board-bbk")]
            171 => {
                if let Some((mirror, chr)) =
                    self.bbk.as_deref().map(|b| (b.mirroring(), b.chr_banks()))
                {
                    if let Some(chr) = chr {
                        for (slot, bank) in chr.into_iter().enumerate() {
                            self.banks.map_chr_1k(slot, i32::from(bank));
                        }
                    }
                    self.mirroring = Some(match mirror {
                        0 => NametableMirroring::Vertical,
                        1 => NametableMirroring::Horizontal,
                        2 => NametableMirroring::SingleScreenA,
                        _ => NametableMirroring::SingleScreenB,
                    });
                }
            }
            #[cfg(feature = "board-518")]
            518 => {
                if let Some((reg, mapped)) = self.subor.as_deref().map(|s| (s.reg, s.mapped)) {
                    if reg[1] & 4 != 0 {
                        self.banks.map_prg_32k(i32::from(reg[0]));
                    } else {
                        self.prg16(0, i32::from(reg[0]));
                        self.prg16(2, 0);
                    }
                    self.banks.map_chr_4k(0, i32::from(mapped));
                    self.banks.map_chr_4k(4, 1);
                    self.mirroring = Some(Self::h_or_v(reg[1] & 1 != 0));
                }
            }
            // `mapper767.cpp` (LingTong): 32 KiB of ROM, or with `$5000` = `$50` a 32 KiB page of
            // RAM (`try_read_prg`); 8 KiB of CHR-RAM by `$5388`, or with `$5300` D7 the page the
            // last nametable read picked.
            767 => {
                self.banks.map_prg_32k(0);
                let page = if r[3] & 0x80 != 0 {
                    i32::from(self.latch[0])
                } else {
                    r[4]
                };
                self.banks.map_chr_8k(page);
            }
            371 => {
                if r[1] & 1 != 0 {
                    self.prg16(0, r[0] + 4);
                    self.prg16(2, r[0] + 4);
                } else {
                    self.prg16(0, r[0] & 3);
                    self.prg16(2, 3);
                }
                self.banks.map_chr_8k(0);
                self.mirroring = Some(Self::h_or_v(r[1] & 4 == 0));
            }
            // `mapper548.cpp` (CTC-15, an FDS conversion).
            548 => {
                self.prg16(0, r[1]);
                self.prg16(2, 3);
                self.banks.map_chr_8k(0);
            }
            // `mapper486.cpp` (KS-7009): the Namco 118's banks, `syncPRG(0x0F)`, `syncCHR(0x3F)`
            // with the reference's precedence (the odd 2 KiB halves are not masked).
            486 => {
                self.banks.map_prg_8k(0, r[6] & 0x0F);
                self.banks.map_prg_8k(1, r[7] & 0x0F);
                self.banks.map_prg_8k(2, 0x0E);
                self.banks.map_prg_8k(3, 0x0F);
                let chr = [
                    r[0] & !1 & 0x3F,
                    r[0] | 1,
                    r[1] & !1 & 0x3F,
                    r[1] | 1,
                    r[2] & 0x3F,
                    r[3] & 0x3F,
                    r[4] & 0x3F,
                    r[5] & 0x3F,
                ];
                for (slot, bank) in chr.into_iter().enumerate() {
                    self.banks.map_chr_1k(slot, bank);
                }
            }
            // `mapper604.cpp` (*Dancing Expert*): `reg[4]` the last `$4016` write.
            604 => {
                self.prg16(0, r[0]);
                self.prg16(2, 0xFF);
                self.banks.map_chr_8k((r[1] & 0x03) | (r[4] << 2));
            }
            // `mapper595.cpp` (*Malasombra*): `$8000-$BFFF` the flash chip in 16 KiB banks of a
            // five-bit shift register, `$C000` the last bank, the nametables in CHR-RAM's second
            // 8 KiB (`nametable_page`).
            595 => {
                self.prg16(0, r[0] & 0x1F);
                self.prg16(2, 0xFF);
                self.banks.map_chr_8k(0);
            }
            // `mapper582.cpp`.
            582 => {
                self.prg16(0, (r[0] & 7) | (r[1] << 3));
                self.prg16(2, (r[2] & 7) | (r[3] << 3));
                self.banks.map_chr_8k(0);
            }
            // `mapper584.cpp`.
            584 => {
                if r[0] & 0x20 != 0 {
                    self.banks.map_prg_32k(r[0] >> 1);
                } else {
                    self.nrom(r[0] & 0x1F);
                }
                self.banks.map_chr_8k(r[1] & 0x1F);
                self.mirroring = Some(Self::h_or_v(r[1] & 0x20 == 0));
            }
            // `mapper588.cpp`: ROM at `$6000`.
            588 => {
                self.rom_6000 = Some((r[1] & 0x07) | 0x08);
                self.banks.map_prg_32k((r[0] >> 4) & 0x07);
                self.banks.map_chr_8k(r[0] & 0x0F);
                self.mirroring = Some(Self::h_or_v(r[0] & 0x80 != 0));
            }
            // `mapper598.cpp`.
            598 => {
                self.prg16(0, (r[1] & 0x18) | (r[0] & 0x07));
                self.prg16(2, (r[1] & 0x18) | 0x07);
                self.banks.map_chr_8k(0);
                self.mirroring = Some(match r[1] & 3 {
                    0 => NametableMirroring::SingleScreenA,
                    1 => NametableMirroring::Vertical,
                    2 => NametableMirroring::Horizontal,
                    _ => NametableMirroring::SingleScreenB,
                });
            }
            // `mapper605.cpp`.
            605 => {
                let outer = r[2] >> 3;
                if r[3] & 0x01 != 0 {
                    if r[2] & 0x20 != 0 {
                        self.prg16(0, (outer & !7) | (r[1] & 7));
                        self.prg16(2, (outer & !7) | 7);
                    } else {
                        self.prg16(0, (outer & !3) | (r[1] & 7));
                        self.prg16(2, (outer & !3) | (r[1] & 4) | 3);
                    }
                } else {
                    self.prg16(0, (outer & !7) | (r[1] & !1));
                    self.prg16(2, (outer & !7) | r[1] | 1);
                }
                self.banks.map_chr_8k(0);
                self.mirroring = Some(Self::h_or_v(r[0] & 0x01 != 0));
            }
            // `mapper609.cpp`.
            609 => {
                for slot in 0..4 {
                    let s = i32::try_from(slot).unwrap_or(0);
                    let mut value = r[0];
                    if r[0] & 0x20 != 0 {
                        value = (value & !1) | (s & 1);
                    }
                    if r[0] & 0x40 != 0 {
                        value = (value & !2) | (s & 2);
                    }
                    self.banks.map_prg_8k(slot, value);
                }
                self.banks.map_chr_8k(0);
                self.mirroring = Some(Self::h_or_v(r[0] & 0x80 != 0));
            }
            // `mapper614.cpp`.
            614 => {
                let prg = (r[0] & 0x30) | ((r[1] << 3) & 0x08);
                if r[0] & 0x08 != 0 && r[0] & 0x40 != 0 {
                    self.banks
                        .map_prg_32k(((prg >> 1) & 0x1C) | ((r[0] >> 1) & 0x03));
                } else if r[0] & 0x08 != 0 {
                    self.nrom((prg & 0x38) | (r[2] & 0x07));
                } else {
                    self.prg16(0, (prg & 0x38) | (r[2] & 0x07));
                    self.prg16(2, (prg & 0x38) | 0x07);
                }
                self.banks.map_chr_8k(0);
                self.mirroring = Some(Self::h_or_v(r[0] & 0x80 != 0));
            }
            // Lot MAPPERS-U (owner request, 2026-12-19): no known dump, written from
            // NintendulatorNRS and flagged untested (`registry::is_untested`).
            // `mapper640.cpp` (N6-H/D+RAM): `reg[0]` the PRG bank, `reg[1]` the mode and the
            // mirroring, `reg[2-5]` four bytes of RAM at `$5000-$5FFF`.
            640 => {
                if r[1] & 0x08 != 0 {
                    if r[1] & 0x04 != 0 {
                        self.nrom(r[0]);
                    } else {
                        self.banks.map_prg_32k(r[0] >> 1);
                    }
                } else {
                    self.prg16(0, r[0]);
                    self.prg16(2, r[0] | 7);
                }
                self.banks.map_chr_8k(0);
                self.mirroring = Some(Self::h_or_v(r[1] & 0x01 != 0));
            }
            // `mapper615.cpp`.
            615 => {
                let prg = (r[0] & 0x34) | ((r[1] << 3) & 0x08);
                self.banks.map_chr_8k(0);
                if r[0] & 0x08 != 0 {
                    if r[0] & 0x20 != 0 && r[1] & 0x01 != 0 {
                        self.prg16(0, (prg & 0x3C) | (r[2] & 0x03));
                        self.prg16(2, (prg & 0x3C) | 0x03);
                    } else {
                        self.prg16(0, (prg & 0x38) | (r[2] & 0x07));
                        self.prg16(2, (prg & 0x38) | 0x07);
                    }
                } else {
                    self.banks
                        .map_prg_32k(((prg >> 1) & 0x1C) | ((r[0] >> 1) & 0x03));
                }
                self.mirroring = Some(Self::h_or_v(r[0] & 0x80 != 0));
            }
            _ => {}
        }
    }

    fn apply(&mut self, memory: &mut CartridgeMemory) {
        self.sync();
        if let Some(mirroring) = self.mirroring {
            memory.set_mirroring(mirroring);
        }
    }

    /// `$8000-$FFFF`. Returns whether the kind has a handler there.
    #[allow(clippy::match_same_arms)] // One arm per kind, as the reference has one file each.
    fn write_rom(&mut self, address: u16, value: u8) -> bool {
        let low = address.to_le_bytes()[0];
        let bank = address >> 12;
        match self.mapper {
            // `Latch`: the data of any `$8000-$FFFF` write (`mapper178.cpp` `writeLatch`: `reg[1]`).
            177 | 241 => self.reg[0] = value,
            178 => self.reg[1] = value,
            // `mapper365.cpp`: `$8000-$9FFF` the PRG banks (A0-A1), `$A000-$BFFF` the CHR (A0-A2).
            365 if address < 0xA000 => self.reg[usize::from(address & 3)] = value,
            365 if address < 0xC000 => self.reg[4 + usize::from(address & 7)] = value,
            // `mapper127.cpp` `Write`: A0-A1, A4-A6.
            127 => match address & 0x73 {
                0x00..=0x02 => self.reg[usize::from(address & 3)] = value & 0x0F,
                0x03 => self.reg[3] = (value & 3) | 0x0C,
                0x10..=0x13 => self.reg[4 + usize::from(address & 3)] = value & 0x7F,
                0x20..=0x23 => self.reg[8 + usize::from(address & 3)] = value & 0x7F,
                0x30..=0x33 => self.irq_enabled = true,
                0x40..=0x43 => {
                    self.irq_enabled = false;
                    self.irq_counter = 0;
                    self.irq_line = false;
                }
                0x50..=0x53 => self.reg[12 + usize::from(address & 3)] = value & 1,
                _ => {}
            },
            // `mapper293.cpp` `Write`: A13 clear Reg1, A14 clear Reg2.
            293 => {
                if bank & 2 == 0 {
                    self.reg[0] = value;
                }
                if bank & 4 == 0 {
                    self.reg[1] = value;
                }
            }
            310 | 614 if address < 0xC000 => {
                self.reg[0] = value;
                if self.mapper == 614 {
                    self.reg[1] = low;
                }
            }
            310 => {
                self.reg[1] = low;
                self.reg[2] = value;
            }
            614 | 615 => self.reg[2] = value,
            // `mapper640.cpp` `writeReg`: `$C000-$FFFF` D0-D2 of the PRG bank, else A8 picks the
            // register.
            640 if bank & 4 != 0 => self.reg[0] = (self.reg[0] & !0x07) | (value & 0x07),
            640 => self.reg[usize::from((address >> 8) & 1)] = value,
            // `mapper326.cpp` `Write`: PRG at `$8000`/`$A000`/`$C000` with A4 clear, CHR on A4.
            326 => {
                match address & 0xE010 {
                    0x8000 => self.reg[16] = value,
                    0xA000 => self.reg[17] = value,
                    0xC000 => self.reg[18] = value,
                    _ => {}
                }
                if address & 0x8010 == 0x8010 {
                    self.reg[usize::from(address & 0xF)] = value;
                }
            }
            // `mapper495.cpp`: `$8000-$DFFF` PRG, `$E000-$FFFF` CHR (A10-A11).
            495 if bank <= 0xD => self.reg[usize::from((bank >> 1) & 3)] = value,
            495 => self.reg[4 + usize::from((address >> 10) & 3)] = value,
            497 => self.reg[0] = value,
            // `mapper595.cpp` `writeReg`: a bit at a time, D0 into bit 4.
            595 if bank >= 0xC => self.reg[0] = (self.reg[0] >> 1) | ((value << 4) & 0x10),
            // `mapper486.cpp` `writeReg`: `$8000-$9FFF`, A0-A2 the register directly.
            486 if bank <= 0x9 => self.reg[usize::from(address & 7)] = value,
            // `mapper535.cpp` `writeIRQ` and `writePRG`.
            535 if bank == 0xE => {
                self.irq_enabled = value & 2 != 0;
                self.counter = 0;
                self.irq_line = false;
            }
            535 if bank == 0xF => self.reg[0] = value,
            582 => self.reg[usize::from((bank >> 1) & 3)] = value,
            588 if bank >= 0xE => self.reg[usize::from(bank & 1)] = value,
            598 => self.reg[usize::from(value >> 7)] = value,
            // `mapper605.cpp` `writeReg`: A14 picks the register; `$8000-$BFFF` also latches
            // the address.
            605 => {
                self.reg[usize::from((bank >> 2) & 1)] = value;
                if bank & 4 == 0 {
                    self.reg[2] = low;
                    self.reg[3] = u8::try_from((address & 0xFFF) >> 8).unwrap_or(0);
                }
            }
            _ => return false,
        }
        true
    }

    /// Below `$8000`. Returns whether the kind takes the write.
    #[allow(clippy::too_many_lines)] // One arm per kind, as the reference has one file each.
    fn write_low(&mut self, address: u16, value: u8) -> bool {
        let low = address.to_le_bytes()[0];
        match self.mapper {
            // `mapper463.cpp`: `$5000-$5FFF` with an address bit the DIP switches name set (A4
            // by default).
            463 if (0x5000..=0x5FFF).contains(&address)
                && address & 0x0FFF & self.dip_select != 0 =>
            {
                self.reg[usize::from(address & 3)] = value;
            }
            // `mapper640.cpp` `writeScratch`: four bytes of RAM over `$5000-$5FFF`.
            640 if (0x5000..=0x5FFF).contains(&address) => {
                self.reg[2 + usize::from(address & 3)] = value;
            }
            // `mapper604.cpp`: `$4016` (relayed by the bus) and `$5000-$57FF`.
            604 if address == 0x4016 => self.reg[4] = value,
            604 if (0x5000..=0x57FF).contains(&address) => {
                self.reg[usize::from((address >> 8) & 3)] = value;
            }
            // `mapper257-Small.h` `Write5` and `mapper257-Large.h` `writeReg`: A8-A10 0 the mode,
            // 1 the high bits (and the tape), 4 the protection index.
            257 if (0x5000..=0x5FFF).contains(&address) => match (address >> 8) & 7 {
                0 => self.reg[0] = value,
                1 => self.reg[1] = value,
                4 => self.reg[2] = value,
                _ => {}
            },
            // `mapper440.cpp` `Write5`: A8-A10 0 the mode, 1 `prgSW` (the mirroring), 4 the
            // protection index.
            440 if (0x5000..=0x5FFF).contains(&address) => match (address >> 8) & 7 {
                0 => self.reg[0] = value,
                1 => self.reg[1] = value,
                4 => self.reg[2] = value,
                _ => {}
            },
            // `mapper178.cpp` `writeReg`: `$4800-$4FFF`.
            178 if (0x4800..=0x4FFF).contains(&address) => {
                self.reg[usize::from(address & 3)] = value;
            }
            // `mapper163.cpp` `writeASIC` (submapper 1): `$5000-$57FF`, A8-A9 the register, its
            // D0-D1 swapped while `reg[3]` D0 says so; A0 set flips the feedback bit instead; the
            // ADPCM chip's data on register 0, its clock on register 2's D2.
            163 if (0x5000..=0x57FF).contains(&address) => {
                let index = usize::from((address >> 8) & 3);
                let last = if self.big_prg { 2 } else { 1 };
                let value = if self.reg[3] & 1 != 0 && index <= last {
                    (value & !3) | ((value << 1) & 2) | ((value >> 1) & 1)
                } else {
                    value
                };
                if address & 1 != 0 {
                    if value & 1 != 0 {
                        self.reg[1] ^= 0x04;
                    }
                } else {
                    self.reg[index] = value;
                }
                #[cfg(feature = "board-163")]
                if let Some(adpcm) = self.adpcm.as_deref_mut() {
                    match index {
                        0 => adpcm.set_data(value & 0x0F),
                        2 => adpcm.set_clock(value & 4 != 0),
                        _ => {}
                    }
                }
            }
            // The LPC chip at `$5000-$5FFF`: 177 takes a byte at `$5002`; 178 and 241 take the low
            // nibble of a `$5x` byte, any other byte resetting the chip.
            #[cfg(feature = "board-lpc10")]
            177 | 178 | 241 if (0x5000..=0x5FFF).contains(&address) => {
                if let Some(lpc) = self.lpc.as_deref_mut() {
                    if self.mapper == 177 {
                        if address & 0xFFF == 2 {
                            lpc.write_bits_lsb(8, value);
                        }
                    } else if value & 0xF0 == 0x50 {
                        lpc.write_bits_lsb(4, value);
                    } else {
                        lpc.reset();
                    }
                }
            }
            // `mapper365.cpp` `writeKeyboard`: `$4904` the row (`$4905` ignored).
            365 if address == 0x4904 => self.reg[12] = value,
            365 if address == 0x4905 => {}
            // `mapper767.cpp` `writeReg`: six registers at exact addresses.
            767 if (0x5000..=0x5FFF).contains(&address) => {
                if let Some(index) = Self::lingtong_register(address) {
                    self.reg[index] = value;
                }
            }
            // `mapper371.cpp` `writeReg`: `$5000` and `$5100` (`$5200` the printer's data).
            371 if (0x5000..=0x50FF).contains(&address) => {
                self.reg[0] = (self.reg[0] & 0x10) | (value & 0x0F);
                self.reg[1] = (self.reg[1] & !3)
                    | u8::from(value & 0x70 == 0x50)
                    | (u8::from(value & 0x80 != 0) << 1);
            }
            371 if (0x5100..=0x51FF).contains(&address) => {
                self.reg[0] = (self.reg[0] & 0x0F) | if value & 1 != 0 { 0x10 } else { 0 };
                self.reg[1] = (self.reg[1] & !4) | (value & 2) << 1;
            }
            371 if (0x5000..=0x5FFF).contains(&address) => {}
            // `mapper548.cpp` `writeLatch`: `$4800-$4FFF`, A2-A3 and A5 the latch, A2 the counter.
            548 if (0x4800..=0x4FFF).contains(&address) => {
                self.reg[0] =
                    u8::try_from(((address >> 2) & 3) | ((address >> 3) & 4)).unwrap_or(0);
                if address & 4 != 0 {
                    self.irq_enabled = false;
                    self.counter = 0;
                    self.irq_line = false;
                } else {
                    self.irq_enabled = true;
                }
            }
            // `applyLatch`: `$5000-$57FF`.
            548 if (0x5000..=0x57FF).contains(&address) => self.reg[1] = self.reg[0] ^ 5,
            476 if (0x5000..=0x5FFF).contains(&address) => {
                self.reg[usize::from((address >> 8) & 3)] = value;
            }
            // `mapper584.cpp`: `$4000-$7FFF` with A8 set, A13 the register.
            584 if (0x4020..=0x7FFF).contains(&address) && address & 0x100 != 0 => {
                self.reg[usize::from((address >> 13) & 1)] = value;
            }
            609 if (0x4020..=0x5FFF).contains(&address) && address & 0x100 != 0 => {
                self.reg[0] = value;
            }
            615 if (0x6000..=0x7FFF).contains(&address) => {
                self.reg[0] = value;
                self.reg[1] = low;
            }
            _ => return false,
        }
        true
    }
}

#[cfg(feature = "board-800")]
impl NrsSimple {
    /// Mapper 800's PRG byte at `$6000-$FFFF`.
    fn read_flame_prg(flame: &Flame800, memory: &CartridgeMemory, address: u16) -> Option<u8> {
        let within = usize::from(address & 0x1FFF);
        let (chip, bank) = match flame.prg_bank(address) {
            Bank::Rom(bank) => (memory.rom().prg_rom(), bank),
            Bank::Ram(bank) => (memory.prg_ram(), bank),
        };
        (!chip.is_empty()).then(|| {
            let banks = (chip.len() / 0x2000).max(1);
            chip[((bank % banks) * 0x2000 + within) % chip.len()]
        })
    }

    /// Mapper 800's CHR byte.
    fn read_flame_chr(flame: &Flame800, memory: &CartridgeMemory, address: u16) -> u8 {
        let (chip, bank) = match flame.chr_bank(address) {
            Bank::Rom(bank) => (memory.rom().chr_rom(), bank),
            Bank::Ram(bank) => (memory.chr_ram(), bank),
        };
        if chip.is_empty() {
            return 0;
        }
        let banks = (chip.len() / 0x400).max(1);
        chip[((bank % banks) * 0x400 + usize::from(address & 0x3FF)) % chip.len()]
    }

    fn write_flame_chr(flame: &Flame800, memory: &mut CartridgeMemory, address: u16, value: u8) {
        if let Bank::Ram(bank) = flame.chr_bank(address) {
            let ram = memory.chr_ram_mut();
            if !ram.is_empty() {
                let banks = (ram.len() / 0x400).max(1);
                let len = ram.len();
                ram[((bank % banks) * 0x400 + usize::from(address & 0x3FF)) % len] = value;
            }
        }
    }

    /// A CPU-space read for the DMA: the cartridge's side of the bus only.
    fn flame_cpu_read(flame: &Flame800, memory: &CartridgeMemory, address: u16) -> u8 {
        if address >= 0x6000 {
            Self::read_flame_prg(flame, memory, address).unwrap_or(0)
        } else {
            flame.read_low(address).unwrap_or(0)
        }
    }

    fn flame_cpu_write(
        flame: &mut Flame800,
        memory: &mut CartridgeMemory,
        address: u16,
        value: u8,
    ) {
        if address >= 0x6000 {
            if let Bank::Ram(bank) = flame.prg_bank(address) {
                let ram = memory.prg_ram_mut();
                if !ram.is_empty() {
                    let banks = (ram.len() / 0x2000).max(1);
                    let len = ram.len();
                    ram[((bank % banks) * 0x2000 + usize::from(address & 0x1FFF)) % len] = value;
                }
            }
        } else if address >= 0x4020 {
            // A DMA started by the DMA is not run.
            let _ = flame.write_low(address, value);
        }
    }

    fn flame_ppu_read(flame: &Flame800, memory: &CartridgeMemory, address: u16) -> u8 {
        let address = address & 0x3FFF;
        if address < 0x2000 {
            Self::read_flame_chr(flame, memory, address)
        } else {
            flame
                .nametable_offset(address)
                .map_or(0, |offset| flame.exram(offset))
        }
    }

    fn flame_ppu_write(
        flame: &mut Flame800,
        memory: &mut CartridgeMemory,
        address: u16,
        value: u8,
    ) {
        let address = address & 0x3FFF;
        if address < 0x2000 {
            Self::write_flame_chr(flame, memory, address, value);
        } else if let Some(offset) = flame.nametable_offset(address) {
            flame.set_exram(offset, value);
        }
    }

    /// `$4056`'s DMA: 0 CPU to CPU, 1 CPU to PPU, 2 PPU to CPU, 3 PPU to PPU, 4 the source's
    /// low byte to the CPU, 5 to the PPU.
    fn run_flame_dma(flame: &mut Flame800, memory: &mut CartridgeMemory, kind: u8) {
        let (mut source, mut target, length) = flame.dma_request();
        let mut byte = source.to_le_bytes()[0];
        for _ in 0..length {
            if kind & 2 != 0 {
                byte = Self::flame_ppu_read(flame, memory, source);
            } else if kind < 2 {
                byte = Self::flame_cpu_read(flame, memory, source);
            }
            if kind & 1 != 0 {
                Self::flame_ppu_write(flame, memory, target, byte);
            } else {
                Self::flame_cpu_write(flame, memory, target, byte);
            }
            source = source.wrapping_add(1);
            target = target.wrapping_add(1);
        }
    }
}

impl NrsSimple {
    /// `mapper257-Large.h` `readReg` A8-A10 = 5: the protection, `protectionLUT[index >> 4]` with
    /// the DIP switches ORed in; the tape is the bus's.
    #[allow(clippy::option_option)]
    fn read_dongda(&self, address: u16) -> Option<Option<u8>> {
        const PROTECTION: [u8; 16] = [0, 9, 0, 0, 0, 0, 0, 0x20, 4, 0, 0, 0, 0, 0, 0, 2];
        (self.unshuffled.is_some() && address & 0xF700 == 0x5500)
            .then(|| Some(PROTECTION[usize::from(self.reg[2] >> 4)] | self.dip))
    }

    /// `mapper440.cpp` `Read5`: A8-A10 = 3 a bit that toggles on each read (D2, `latch[1]`), 5
    /// the protection (`ProtLUT[Index >> 4]` under the open bus's D3/D4/D6/D7, here the address's
    /// high byte), the rest the open bus.
    #[allow(clippy::option_option)]
    fn read_440(&self, address: u16) -> Option<Option<u8>> {
        const PROTECTION: [u8; 16] = [0, 9, 0, 0, 0, 0, 0, 0x20, 4, 0, 0, 0, 0, 0, 0, 2];
        if self.mapper != 440 || !(0x5000..0x6000).contains(&address) {
            return None;
        }
        Some(match address & 0x700 {
            0x300 => Some(self.latch[1]),
            0x500 => {
                Some((address.to_be_bytes()[0] & 0xD8) | PROTECTION[usize::from(self.reg[2] >> 4)])
            }
            _ => None,
        })
    }

    /// The banked work RAM at `$6000`: `Latch::data >> 6` on 177 and 241.2, `reg[3]` on 178.2.
    fn ram_bank_6000(&self) -> Option<usize> {
        match self.mapper {
            177 => Some(usize::from(self.reg[0] >> 6)),
            241 if self.sub == 2 => Some(usize::from(self.reg[0] >> 6)),
            178 => Some(usize::from(self.reg[3])),
            _ => None,
        }
    }

    /// `mapper767.cpp`'s register at `address`, by index in `reg`.
    const fn lingtong_register(address: u16) -> Option<usize> {
        match address & 0xFFF {
            0x000 => Some(0),
            0x080 => Some(1),
            0x180 => Some(2),
            0x300 => Some(3),
            0x388 => Some(4),
            0x400 => Some(5),
            _ => None,
        }
    }

    /// `mapper767.cpp` `readReg`: the registers read back, `$50C0` 0, `$FF` elsewhere; in
    /// [`Mapper::cpu_peek_override`]'s terms.
    #[allow(clippy::option_option)]
    fn lingtong_read(&self, address: u16) -> Option<Option<u8>> {
        (self.mapper == 767 && (0x5000..0x6000).contains(&address)).then(|| {
            Some(if address & 0xFFF == 0x0C0 {
                0
            } else {
                Self::lingtong_register(address).map_or(0xFF, |index| self.reg[index])
            })
        })
    }

    /// LingTong's RAM page over `$8000-$FFFF` (`$5000` = `$50`): the RAM offset of `address`.
    fn lingtong_ram(&self, address: u16) -> Option<usize> {
        (self.mapper == 767 && self.reg[0] == 0x50 && address >= 0x8000)
            .then(|| usize::from(self.reg[5]) * 0x8000 + usize::from(address & 0x7FFF))
    }

    /// The LPC chip's status at `$5000-$5FFF`: 177's finished/ready bits, 178's and 241's ready
    /// bit.
    #[cfg(feature = "board-lpc10")]
    fn lpc_status(&self, address: u16) -> Option<u8> {
        let lpc = self.lpc.as_deref()?;
        if !(0x5000..0x6000).contains(&address) {
            return None;
        }
        Some(if self.mapper == 177 {
            if lpc.finished() {
                0x8F
            } else if lpc.ready() {
                0x80
            } else {
                0
            }
        } else if lpc.ready() {
            0x40
        } else {
            0
        })
    }

    /// `h_FlashROM.cpp` `read` while busy: DQ6 toggling, DQ7 low, DQ3 high over the ROM byte.
    fn flash_status(&self, memory: &CartridgeMemory, address: u16) -> u8 {
        let rom = memory.rom().prg_rom();
        let byte = self
            .banks
            .prg_rom_offset(address)
            .and_then(|offset| rom.get(offset % rom.len().max(1)))
            .copied()
            .unwrap_or(0);
        let toggle = if self.flash_busy & 1 != 0 { 0x40 } else { 0 };
        ((byte ^ toggle) & !0x80) | 0x08
    }

    /// `h_FlashROM.cpp` `write`, on the chip address `mapper595.cpp` `writeFlash` forms (CPU A0-A13,
    /// the register's D0 as A14); the byte lands where the CPU address maps. Programming clears
    /// bits, as the chip does (the reference stores the byte).
    #[cfg(feature = "board-595")]
    fn write_flash_595(&mut self, memory: &mut CartridgeMemory, address: u16, value: u8) {
        let chip = (address & 0x3FFF) | (u16::from(self.reg[0] & 1) << 14);
        let offset = self.banks.prg_rom_offset(address);
        let state = self.reg[1];
        match state {
            0x01 => {
                if chip == 0x2AAA && value == 0x55 {
                    self.reg[1] = 2;
                }
            }
            0x02 => {
                if chip == 0x5555 {
                    self.reg[1] = value;
                }
            }
            0x80 => {
                if chip == 0x5555 && value == 0xAA {
                    self.reg[1] = 0x81;
                }
            }
            0x81 => {
                if chip == 0x2AAA && value == 0x55 {
                    self.reg[1] = 0x82;
                }
            }
            0x82 => {
                if value == 0x30 {
                    if let Some(offset) = offset {
                        memory.flash_erase_sector(offset);
                        self.flash_busy = 4096;
                    }
                } else if value == 0x10 && chip == 0x5555 {
                    let size = memory.rom().prg_rom().len();
                    for sector in (0..size).step_by(4096) {
                        memory.flash_erase_sector(sector);
                    }
                    self.flash_busy = u32::try_from(size).unwrap_or(u32::MAX);
                } else if value == 0xF0 {
                    self.reg[1] = 0;
                }
            }
            0x90 => {
                if value == 0xF0 {
                    self.reg[1] = 0;
                }
            }
            0xA0 => {
                if let Some(offset) = offset {
                    memory.flash_program(offset, value);
                }
                self.reg[1] = 0;
            }
            _ => {
                if chip == 0x5555 && value == 0xAA {
                    self.reg[1] = state.wrapping_add(1);
                }
            }
        }
    }

    #[cfg(not(feature = "board-595"))]
    fn write_flash_595(&mut self, _memory: &mut CartridgeMemory, _address: u16, _value: u8) {}
}

impl Mapper for NrsSimple {
    banked!();

    #[cfg(feature = "board-365")]
    fn keyboard_row(&self) -> Option<u8> {
        (self.mapper == 365).then_some(self.reg[12])
    }

    /// The LPC chip's voice, at half the reference's level, in `M`'s polarity; mapper 163.1's
    /// ADPCM level, its 8 bits at a quarter of the APU's scale.
    #[cfg(any(feature = "board-lpc10", feature = "board-163"))]
    fn expansion_audio_output(&self) -> Option<i32> {
        #[cfg(feature = "board-bbk")]
        if let Some(bbk) = self.bbk.as_deref() {
            return Some(bbk.audio());
        }
        #[cfg(feature = "board-518")]
        if let Some(subor) = self.subor.as_deref() {
            return Some(subor.audio());
        }
        #[cfg(feature = "board-163")]
        if let Some(adpcm) = self.adpcm.as_deref() {
            return Some(-i32::from(adpcm.output()) * 64);
        }
        #[cfg(feature = "board-lpc10")]
        if let Some(lpc) = self.lpc.as_deref() {
            return Some(-lpc.audio() / 2);
        }
        None
    }

    fn mapper_number(&self) -> i32 {
        i32::from(self.mapper)
    }

    fn save_registers(&self, writer: &mut StateWriter) {
        writer.write_raw(&self.reg);
        writer.write_bool(self.irq_enabled);
        writer.write_u8(self.irq_counter);
        writer.write_bool(self.irq_line);
        writer.write_raw(&self.latch);
        writer.write_u8(self.nt);
        writer.write_u16(self.counter);
        writer.write_u32(self.flash_busy);
        if let Some(blaze) = self.blaze.as_deref() {
            blaze.save(writer);
        }
        #[cfg(feature = "board-800")]
        if let Some(flame) = self.flame.as_deref() {
            flame.save(writer);
        }
        #[cfg(feature = "board-518")]
        if let Some(subor) = self.subor.as_deref() {
            subor.save(writer);
        }
        #[cfg(feature = "board-bbk")]
        if let Some(bbk) = self.bbk.as_deref() {
            bbk.save(writer);
        }
        #[cfg(feature = "board-lpc10")]
        if let Some(lpc) = self.lpc.as_deref() {
            lpc.save(writer);
        }
        #[cfg(feature = "board-163")]
        if let Some(adpcm) = self.adpcm.as_deref() {
            adpcm.save(writer);
        }
    }

    fn load_registers(&mut self, reader: &mut StateReader) -> Result<(), InvalidState> {
        reader.read_into(&mut self.reg)?;
        self.irq_enabled = reader.read_bool()?;
        self.irq_counter = reader.read_u8()?;
        self.irq_line = reader.read_bool()?;
        reader.read_into(&mut self.latch)?;
        self.nt = reader.read_u8()?;
        self.counter = reader.read_u16()?;
        self.flash_busy = reader.read_u32()?;
        if let Some(blaze) = self.blaze.as_deref_mut() {
            blaze.load(reader)?;
        }
        #[cfg(feature = "board-800")]
        if let Some(flame) = self.flame.as_deref_mut() {
            flame.load(reader)?;
        }
        #[cfg(feature = "board-518")]
        if let Some(subor) = self.subor.as_deref_mut() {
            subor.load(reader)?;
        }
        #[cfg(feature = "board-bbk")]
        if let Some(bbk) = self.bbk.as_deref_mut() {
            bbk.load(reader)?;
        }
        #[cfg(feature = "board-lpc10")]
        if let Some(lpc) = self.lpc.as_deref_mut() {
            lpc.load(reader)?;
        }
        #[cfg(feature = "board-163")]
        if let Some(adpcm) = self.adpcm.as_deref_mut() {
            adpcm.load(reader)?;
        }
        self.sync();
        Ok(())
    }

    fn reset(&mut self, memory: &mut CartridgeMemory) {
        self.dip_select = Self::dip_select(memory);
        self.dip = memory.switches().unwrap_or(0).to_le_bytes()[0];
        // `mapper518.cpp` `isSB97`: the switch table's "Machine Variant" 97.
        #[cfg(feature = "board-518")]
        if memory.switches() == Some(97) {
            if let Some(subor) = self.subor.as_deref_mut() {
                subor.set_sb97();
            }
        }
        self.power_on();
        self.sync();
    }

    fn irq_asserted(&self) -> bool {
        #[cfg(feature = "board-bbk")]
        if let Some(bbk) = self.bbk.as_deref() {
            return bbk.irq();
        }
        self.irq_line
    }

    /// `mapper127.cpp` `CPUCycle`: the counter counts down from where it is.
    fn on_cpu_cycle(&mut self, _memory: &mut CartridgeMemory) {
        #[cfg(feature = "board-bbk")]
        if let Some(bbk) = self.bbk.as_deref_mut() {
            if let Some((low, high)) = bbk.cpu_cycle() {
                self.banks.map_chr_2k(0, i32::from(low));
                self.banks.map_chr_2k(1, i32::from(high));
            }
            return;
        }
        #[cfg(feature = "board-518")]
        if let Some(subor) = self.subor.as_deref_mut() {
            self.irq_line = subor.cpu_cycle();
            return;
        }
        #[cfg(feature = "board-lpc10")]
        if let Some(lpc) = self.lpc.as_deref_mut() {
            lpc.run();
            return;
        }
        #[cfg(feature = "board-163")]
        if let Some(adpcm) = self.adpcm.as_deref_mut() {
            let _ = adpcm.run();
            return;
        }
        if let Some(blaze) = self.blaze.as_deref_mut() {
            self.irq_line = blaze.cpu_cycle();
            return;
        }
        #[cfg(feature = "board-800")]
        if let Some(flame) = self.flame.as_deref_mut() {
            flame.cpu_cycle();
            self.irq_line = flame.irq();
            return;
        }
        match self.mapper {
            127 if self.irq_enabled => {
                self.irq_counter = self.irq_counter.wrapping_sub(1);
                if self.irq_counter == 0 {
                    self.irq_line = true;
                }
            }
            // `mapper535.cpp` `cpuCycle`: the line at the 7 560th cycle.
            535 if self.irq_enabled => {
                self.counter = self.counter.wrapping_add(1);
                if self.counter == 7560 {
                    self.irq_line = true;
                }
            }
            // `mapper548.cpp` `cpuCycle`: a pulse from cycle 23 680 to 24 320.
            548 if self.irq_enabled => {
                if self.counter == 23_680 {
                    self.irq_line = true;
                } else if self.counter == 24_320 {
                    self.irq_line = false;
                }
                self.counter = self.counter.wrapping_add(1);
            }
            _ => {}
        }
    }

    /// `mapper495.cpp` `trapCHRRead` (`$0FD8`, `$1FD8-$1FDF` one way, `$0FE8`, `$1FE8-$1FEF`
    /// the other) and `mapper497.cpp` `trapNTRead`. The reference moves the latch after the byte
    /// is read; this hook sees the address as it is driven (FIDELITY-LEADS NS17).
    fn on_ppu_address_bus(&mut self, _memory: &mut CartridgeMemory, address: u16, _clock: i64) {
        #[cfg(feature = "board-800")]
        if let Some(flame) = self.flame.as_deref_mut() {
            flame.see_ppu_read(address);
            self.irq_line = flame.irq();
            return;
        }
        #[cfg(feature = "board-518")]
        if let Some(subor) = self.subor.as_deref_mut() {
            if subor.see_nametable_read(address) {
                self.sync();
            }
            return;
        }

        match self.mapper {
            495 if address < 0x2000 => {
                let half = usize::from(address & 0x1000 != 0);
                let mask = if half == 1 { 0x3F8 } else { 0x3FF };
                let state = match (address & 0xC00 == 0xC00, address & mask) {
                    (true, 0x3D8) => 1,
                    (true, 0x3E8) => 0,
                    _ => return,
                };
                if self.latch[half] != state {
                    self.latch[half] = state;
                    self.sync();
                }
            }
            // `mapper177.cpp` / `mapper241.cpp` `ppuCycle` (177, 241.2): with the split on, the
            // lower 4 KiB follow A8-A9 at A13's rise.
            177 | 241 if self.mapper == 177 || self.sub == 2 => {
                let split = if self.mapper == 177 { 0x20 } else { 0x10 };
                if self.reg[0] & split != 0 && self.counter & 0x2000 == 0 && address & 0x2000 != 0 {
                    let page = u8::try_from((address >> 8) & 3).unwrap_or(0);
                    if self.latch[0] != page {
                        self.latch[0] = page;
                        self.sync();
                    }
                }
                self.counter = address;
            }
            // `mapper257-Large.h` `latchBits`: A0 and A9 latched as A13 rises (and
            // `mapper241.cpp` `checkMode1bpp`, submapper 1).
            163 | 241 | 257 if self.mapper != 257 || self.unshuffled.is_some() => {
                let a13 = address & 0x2000 != 0;
                if self.nt & 4 == 0 && a13 {
                    self.nt = u8::from(address & 1 != 0) | (u8::from(address & 0x200 != 0) << 1);
                }
                self.nt = (self.nt & 3) | (u8::from(a13) << 2);
            }
            // `mapper371.cpp` `interceptNTRead` (and `mapper257-Small.h` `ReadNT`): the last
            // nametable byte's address.
            257 | 371 | 440 if (0x2000..0x3000).contains(&address) && address & 0x3FF < 0x3C0 => {
                self.counter = address & 0x3FF;
            }
            // `mapper767.cpp` `ppuReadNTSplit`: a nametable read at a page boundary picks the CHR
            // page from its A8-A9.
            767 if self.reg[3] & 0x80 != 0
                && (0x2000..0x3000).contains(&address)
                && address.trailing_zeros() >= 8 =>
            {
                let page = u8::try_from((address >> 8) & 3).unwrap_or(0);
                if self.latch[0] != page {
                    self.latch[0] = page;
                    self.sync();
                }
            }
            497 if (0x2000..0x3000).contains(&address) && address.trailing_zeros() >= 8 => {
                let nt = u8::try_from((address >> 8) & 3).unwrap_or(0);
                if self.nt != nt {
                    self.nt = nt;
                    self.sync();
                }
            }
            _ => {}
        }
    }

    fn ppu_irq_horizon(&self) -> Option<i64> {
        if matches!(
            self.mapper,
            163 | 171 | 177 | 241 | 257 | 371 | 440 | 495 | 497 | 518 | 767 | 800
        ) {
            None
        } else {
            Some(i64::MAX)
        }
    }

    /// `mapper595.cpp` `readFlash`: the chip's ID in its software-ID mode, its toggling status
    /// while an erase runs, else the ROM.
    fn cpu_read_override(&mut self, memory: &CartridgeMemory, address: u16) -> Option<Option<u8>> {
        #[cfg(feature = "board-800")]
        if let Some(flame) = self.flame.as_deref() {
            return (0x4020..0x6000)
                .contains(&address)
                .then(|| flame.read_low(address))
                .filter(Option::is_some);
        }
        if let Some(blaze) = self.blaze.as_deref_mut() {
            return (0x5000..0x6000)
                .contains(&address)
                .then(|| blaze.read(memory.rom().prg_rom(), address));
        }
        #[cfg(feature = "board-bbk")]
        if let Some(bbk) = self.bbk.as_deref_mut() {
            return (address >= 0x4020).then(|| bbk.read(memory, address));
        }
        if let Some(value) = self.lingtong_read(address) {
            return Some(value);
        }
        if self.mapper == 257 {
            return self.read_dongda(address);
        }
        if self.mapper == 440 && address & 0xF700 == 0x5300 {
            self.latch[1] ^= 4;
        }
        if let Some(value) = self.read_440(address) {
            return Some(value);
        }
        #[cfg(feature = "board-518")]
        if let Some(subor) = self.subor.as_deref_mut() {
            return (0x5000..0x6000)
                .contains(&address)
                .then(|| subor.read_low(address));
        }
        #[cfg(feature = "board-lpc10")]
        if let Some(status) = self.lpc_status(address) {
            return Some(Some(status));
        }
        // `mapper163.cpp` `readASIC` (submapper 1): `$5000-$57FF` D2 the ADPCM chip's
        // acknowledge, inverted; the rest of the byte 0.
        #[cfg(feature = "board-163")]
        if let (Some(adpcm), 0x5000..=0x57FF) = (self.adpcm.as_deref(), address) {
            return Some(Some(u8::from(!adpcm.ack()) << 2));
        }
        // `mapper640.cpp` `readScratch`.
        if self.mapper == 640 && (0x5000..0x6000).contains(&address) {
            return Some(Some(self.reg[2 + usize::from(address & 3)]));
        }
        if self.mapper != 595 || !(0x8000..0xC000).contains(&address) {
            return None;
        }
        if self.reg[1] == 0x90 {
            return Some(Some(if address & 1 != 0 { 0xB7 } else { 0xBF }));
        }
        if self.flash_busy > 0 {
            self.flash_busy -= 1;
            if self.flash_busy == 0 {
                self.reg[1] = 0;
            }
            return Some(Some(self.flash_status(memory, address)));
        }
        None
    }

    fn cpu_peek_override(&self, memory: &CartridgeMemory, address: u16) -> Option<Option<u8>> {
        #[cfg(feature = "board-800")]
        if let Some(flame) = self.flame.as_deref() {
            return (0x4020..0x6000)
                .contains(&address)
                .then(|| flame.read_low(address))
                .filter(Option::is_some);
        }
        if let Some(blaze) = self.blaze.as_deref() {
            return (0x5000..0x6000)
                .contains(&address)
                .then(|| blaze.peek(memory.rom().prg_rom(), address));
        }
        #[cfg(feature = "board-bbk")]
        if let Some(bbk) = self.bbk.as_deref() {
            return (address >= 0x4020).then(|| bbk.peek(memory, address));
        }
        if let Some(value) = self.lingtong_read(address) {
            return Some(value);
        }
        if self.mapper == 257 {
            return self.read_dongda(address);
        }
        if let Some(value) = self.read_440(address) {
            return Some(value);
        }
        #[cfg(feature = "board-518")]
        if let Some(subor) = self.subor.as_deref() {
            return (0x5000..0x6000)
                .contains(&address)
                .then(|| subor.peek_low(address));
        }
        #[cfg(feature = "board-lpc10")]
        if let Some(status) = self.lpc_status(address) {
            return Some(Some(status));
        }
        // `mapper163.cpp` `readASIC` (submapper 1): `$5000-$57FF` D2 the ADPCM chip's
        // acknowledge, inverted; the rest of the byte 0.
        #[cfg(feature = "board-163")]
        if let (Some(adpcm), 0x5000..=0x57FF) = (self.adpcm.as_deref(), address) {
            return Some(Some(u8::from(!adpcm.ack()) << 2));
        }
        // `mapper640.cpp` `readScratch`.
        if self.mapper == 640 && (0x5000..0x6000).contains(&address) {
            return Some(Some(self.reg[2 + usize::from(address & 3)]));
        }
        if self.mapper != 595 || !(0x8000..0xC000).contains(&address) {
            return None;
        }
        if self.reg[1] == 0x90 {
            return Some(Some(if address & 1 != 0 { 0xB7 } else { 0xBF }));
        }
        (self.flash_busy > 0).then(|| Some(self.flash_status(memory, address)))
    }

    /// `mapper595.cpp`: the four tables in the CHR-RAM's second 8 KiB (`SetCHR_RAM8(0x8, 1)`).
    fn read_nametable(&self, memory: &CartridgeMemory, address: u16) -> u8 {
        #[cfg(feature = "board-800")]
        if let Some(flame) = self.flame.as_deref() {
            return flame
                .nametable_offset(address)
                .map_or(0, |offset| flame.exram(offset));
        }
        memory.read_chr_direct(0x2000 | usize::from(address & 0x1FFF))
    }

    fn write_nametable(&mut self, memory: &mut CartridgeMemory, address: u16, value: u8) {
        #[cfg(feature = "board-800")]
        if let Some(flame) = self.flame.as_deref_mut() {
            if let Some(offset) = flame.nametable_offset(address) {
                flame.set_exram(offset, value);
            }
            return;
        }
        let ram = memory.chr_ram_mut();
        if !ram.is_empty() {
            let len = ram.len();
            ram[(0x2000 | usize::from(address & 0x1FFF)) % len] = value;
        }
    }

    fn nametable_page(&self, table: i32) -> i32 {
        #[cfg(feature = "board-800")]
        if let Some(flame) = self.flame.as_deref() {
            return flame
                .ciram_page(table)
                .unwrap_or(crate::cartridges::Cartridge::SERVED_BY_CARTRIDGE);
        }
        if self.mapper == 595 {
            return crate::cartridges::Cartridge::SERVED_BY_CARTRIDGE;
        }
        self.pages
            .map_or(crate::cartridges::Cartridge::FOLLOW_MIRRORING, |pages| {
                pages[usize::try_from(table).unwrap_or(0) & 3]
            })
    }

    fn intercept_cpu_write(
        &mut self,
        memory: &mut CartridgeMemory,
        address: u16,
        value: u8,
    ) -> bool {
        #[cfg(feature = "board-800")]
        if let Some(flame) = self.flame.as_deref_mut() {
            if address >= 0x6000 {
                Self::flame_cpu_write(flame, memory, address, value);
                return true;
            }
            if address < 0x4020 {
                return false;
            }
            let (taken, dma) = flame.write_low(address, value);
            if let Some(kind) = dma {
                Self::run_flame_dma(flame, memory, kind);
            }
            self.irq_line = flame.irq();
            return taken;
        }
        #[cfg(feature = "board-bbk")]
        if let Some(bbk) = self.bbk.as_deref() {
            if (0x4400..0x8000).contains(&address) {
                bbk.write_memory(memory, address, value);
                return true;
            }
            return false;
        }
        #[cfg(feature = "board-518")]
        if let Some(subor) = self.subor.as_deref_mut() {
            if (0x5000..0x6000).contains(&address) {
                if subor.write_low(address, value) {
                    self.sync();
                    self.apply(memory);
                }
                return true;
            }
            return false;
        }
        if let Some(blaze) = self.blaze.as_deref_mut() {
            if (0x5000..0x6000).contains(&address) {
                if blaze.write(address, value) {
                    self.apply(memory);
                }
                return true;
            }
            // Mode 4's 32 KiB of RAM over `$6000-$DFFF`.
            if blaze.fds() && (0x6000..0xE000).contains(&address) {
                let ram = memory.prg_ram_mut();
                if !ram.is_empty() {
                    let len = ram.len();
                    ram[usize::from(address - 0x6000) % len] = value;
                }
                return true;
            }
            return false;
        }
        if let Some(bank) = self
            .ram_bank_6000()
            .filter(|_| (0x6000..0x8000).contains(&address))
        {
            let ram = memory.prg_ram_mut();
            if !ram.is_empty() {
                let len = ram.len();
                ram[(bank * 0x2000 + usize::from(address & 0x1FFF)) % len] = value;
            }
            return true;
        }
        let taken = self.write_low(address, value);
        if taken {
            self.apply(memory);
        }
        taken
    }

    fn write_register(&mut self, memory: &mut CartridgeMemory, address: u16, value: u8) {
        if let Some(offset) = self.lingtong_ram(address) {
            let ram = memory.prg_ram_mut();
            if !ram.is_empty() {
                let len = ram.len();
                ram[offset % len] = value;
            }
            return;
        }
        #[cfg(feature = "board-bbk")]
        if let Some(bbk) = self.bbk.as_deref_mut() {
            if address >= 0xF000 {
                if bbk.write_high(memory, address, value) {
                    self.apply(memory);
                }
            } else {
                bbk.write_memory(memory, address, value);
            }
            return;
        }
        #[cfg(feature = "board-518")]
        if let Some(subor) = self.subor.as_deref_mut() {
            let _ = subor.write_ram(address, value);
            return;
        }
        if self.mapper == 595 && (0x8000..0xC000).contains(&address) {
            self.write_flash_595(memory, address, value);
            return;
        }
        if self.mapper == 535 && (0xB800..0xD800).contains(&address) {
            let ram = memory.prg_ram_mut();
            if !ram.is_empty() {
                let len = ram.len();
                ram[usize::from(address - 0xB800) % len] = value;
            }
            return;
        }
        if address >= 0x8000 && self.write_rom(address, value) {
            self.apply(memory);
        }
    }

    #[cfg(feature = "board-bbk")]
    fn sync_ppu_position(&mut self, line: i32, dot: i32, lines: i32, pal: bool) {
        if let Some(bbk) = self.bbk.as_deref_mut() {
            bbk.sync_ppu_position(line, dot, lines, pal);
        }
    }

    #[cfg(feature = "board-bbk")]
    fn see_ppu_register_write(&mut self, memory: &mut CartridgeMemory, address: u16, value: u8) {
        if let Some(bbk) = self.bbk.as_deref_mut() {
            bbk.see_ppu_register_write(memory, address, value);
        }
    }

    fn ppu_write(&mut self, memory: &mut CartridgeMemory, address: u16, value: u8) {
        #[cfg(feature = "board-800")]
        if let Some(flame) = self.flame.as_deref() {
            Self::write_flame_chr(flame, memory, address, value);
            return;
        }
        #[cfg(feature = "board-518")]
        if self
            .subor
            .as_deref_mut()
            .is_some_and(|subor| subor.see_chr_write(address))
        {
            self.sync();
        }
        // `mapper767.cpp` `ppuWriteCHRSplit`: a write goes to `$5388`'s page, which stays.
        if self.mapper == 767 && self.reg[3] & 0x80 != 0 && address < 0x2000 {
            self.latch[0] = self.reg[4];
            self.sync();
        }
        if !self.chr_rom && !self.chr_protect {
            self.banks.write_chr(address, value, memory.chr_ram_mut());
        }
    }

    fn ppu_peek(&self, memory: &CartridgeMemory, address: u16, _fetch: ChrFetch) -> u8 {
        // `mapper371.cpp` `interceptCHRRead`: in the 1 bpp mode A3 is the tile's column parity
        // and A12 its row's half (the nametable address's A0 and A9).
        let address = if self.mapper == 371 && self.reg[1] & 2 != 0
            || self.mapper == 440 && self.reg[0] & 0x80 != 0
            || self.mapper == 257 && self.unshuffled.is_none() && self.reg[0] & 0x80 != 0
        {
            (address & !0x1008) | ((self.counter & 1) << 3) | ((self.counter & 0x200) << 3)
        } else if self.mapper == 163 && self.reg[0] & 0x80 != 0 && self.nt & 4 == 0 {
            // `mapper163.cpp` `interceptPPURead`: the split takes the page from the latched A9.
            let slot = ((address >> 10) & 3) | (u16::from(self.nt & 2) << 1);
            (slot << 10) | (address & 0x3FF)
        } else if self.mapper == 241 && self.sub == 1 && self.reg[0] & 0xC0 != 0 && self.nt & 4 == 0
        {
            // `mapper241.cpp` `interceptPPURead1bpp`: the split (D6) takes the page from A9, the
            // 1 bpp mode (D7) A3 from A0 as well.
            let slot = ((address >> 10) & 3) | (u16::from(self.nt & 2) << 1);
            let a3 = if self.reg[0] & 0x40 != 0 {
                address & 8
            } else {
                u16::from(self.nt & 1) << 3
            };
            (slot << 10) | (address & 0x3F7) | a3
        } else if self.mapper == 257 && self.reg[0] & 0x80 != 0 && self.nt & 4 == 0 {
            // `trapPPURead`: the 1 KiB page's A2 from the latched A9, A3 from A0.
            let slot = ((address >> 10) & 3) | (u16::from(self.nt & 2) << 1);
            (slot << 10) | (address & 0x3F7) | (u16::from(self.nt & 1) << 3)
        } else {
            address
        };
        #[cfg(feature = "board-800")]
        if let Some(flame) = self.flame.as_deref() {
            return Self::read_flame_chr(flame, memory, address);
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

    /// `None` on mapper 800, whose 1 KiB pages are RAM or ROM one by one.
    fn chr_view<'m>(&self, memory: &'m CartridgeMemory) -> Option<ChrView<'m>> {
        #[cfg(feature = "board-800")]
        if self.flame.is_some() {
            return None;
        }
        if matches!(
            self.mapper,
            163 | 171 | 177 | 241 | 257 | 371 | 440 | 518 | 767
        ) {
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

    fn prg_ram_enabled(&self) -> bool {
        #[cfg(feature = "board-bbk")]
        if self.bbk.is_some() {
            return false;
        }
        if self.ram_bank_6000().is_some() {
            return false;
        }
        #[cfg(feature = "board-800")]
        if self.flame.is_some() {
            return false;
        }
        if let Some(blaze) = self.blaze.as_deref() {
            return blaze.fds();
        }
        self.rom_6000.is_none() && self.mapper != 615
    }

    fn rom_windows(&self, memory: &CartridgeMemory) -> [usize; 4] {
        let mut windows = self.banks.rom_windows(memory.rom().prg_rom().len());
        if self.mapper == 595 && (self.reg[1] == 0x90 || self.flash_busy > 0) {
            windows[0] = super::NO_ROM_WINDOW;
            windows[1] = super::NO_ROM_WINDOW;
        }
        if self.mapper == 535 {
            windows[1] = super::NO_ROM_WINDOW;
            windows[2] = super::NO_ROM_WINDOW;
        }
        if self.blaze.as_deref().is_some_and(Blaze469::fds) {
            windows[..3].fill(super::NO_ROM_WINDOW);
        }
        if matches!(self.mapper, 171 | 800) || (self.mapper == 767 && self.reg[0] == 0x50) {
            windows.fill(super::NO_ROM_WINDOW);
        }
        #[cfg(feature = "board-518")]
        if let Some(subor) = self.subor.as_deref().filter(|subor| subor.ram_mapped()) {
            let count = if subor.reg[1] & 4 != 0 { 4 } else { 2 };
            windows[..count].fill(super::NO_ROM_WINDOW);
        }
        if self.unshuffled.is_some() && self.reg[0] & 0x10 == 0 {
            let first = usize::from(self.reg[0] & 0x40 != 0);
            windows[first..].fill(super::NO_ROM_WINDOW);
        }
        windows
    }

    fn try_read_prg(&self, memory: &CartridgeMemory, address: u16) -> Option<u8> {
        if let Some(offset) = self.lingtong_ram(address) {
            let ram = memory.prg_ram();
            return (!ram.is_empty()).then(|| ram[offset % ram.len()]);
        }
        #[cfg(feature = "board-bbk")]
        if let Some(bbk) = self.bbk.as_deref() {
            return bbk.peek(memory, address);
        }
        if let Some(bank) = self
            .ram_bank_6000()
            .filter(|_| (0x6000..0x8000).contains(&address))
        {
            let ram = memory.prg_ram();
            return (!ram.is_empty())
                .then(|| ram[(bank * 0x2000 + usize::from(address & 0x1FFF)) % ram.len()]);
        }
        #[cfg(feature = "board-518")]
        if let Some(value) = self
            .subor
            .as_deref()
            .and_then(|subor| subor.read_ram(address))
        {
            return Some(value);
        }
        if let Some(data) = self.unshuffled.as_deref() {
            let rom_8000 = self.reg[0] & 0x40 != 0 && address < 0xA000;
            if address >= 0x8000 && self.reg[0] & 0x10 == 0 && !rom_8000 {
                return Some(data[usize::from(address & 0x7FFF)]);
            }
        }
        #[cfg(feature = "board-800")]
        if let Some(flame) = self.flame.as_deref() {
            return if address >= 0x6000 {
                Self::read_flame_prg(flame, memory, address)
            } else {
                None
            };
        }
        if self.blaze.as_deref().is_some_and(Blaze469::fds) && (0x6000..0xE000).contains(&address) {
            let ram = memory.prg_ram();
            return (!ram.is_empty()).then(|| ram[usize::from(address - 0x6000) % ram.len()]);
        }
        // `mapper535.cpp` `readRAM`.
        if self.mapper == 535 && (0xB800..0xD800).contains(&address) {
            let ram = memory.prg_ram();
            return (!ram.is_empty()).then(|| ram[usize::from(address - 0xB800) % ram.len()]);
        }
        if (0x6000..=0x7FFF).contains(&address) {
            if let Some(bank) = self.rom_6000 {
                let rom = memory.rom().prg_rom();
                let count = i32::try_from(rom.len() / 0x2000).unwrap_or(1).max(1);
                let offset = usize::try_from(bank.rem_euclid(count)).unwrap_or(0) * 0x2000;
                return rom.get(offset + usize::from(address & 0x1FFF)).copied();
            }
        }
        self.banks
            .read_prg(address, memory.rom().prg_rom(), memory.prg_ram())
    }
}
