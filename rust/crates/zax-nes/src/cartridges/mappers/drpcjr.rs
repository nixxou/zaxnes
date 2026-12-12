//! NES20DB lot 10c: Bung's Doctor PC Jr. (学习电脑, Hong Kong, 1993), a computer that plugs between
//! the console and a cartridge, after NintendulatorNRS's `plugThruDevice_DoctorPCJr.cpp` (GPL-2,
//! read, not copied) and the collection's own memory map (`DrPCJrMemMap.txt`).
//!
//! The machine has a 32 KiB BIOS, 512 KiB of DRAM for the CPU, 512 KiB of DRAM for the PPU, 8 KiB
//! of battery RAM, a 3.5" floppy drive ([`Fdc`], drive A) and a PS/2 keyboard whose clock and
//! data lines the BIOS drives bit by bit. Its registers are `$4180-$419F`:
//!
//! * `$4180`: D0-D2 the BIOS's 4 KiB page at `$E000`, D7 the battery RAM at `$6000` (load mode);
//! * `$4181`: D4-D5 the game mode (0 old, 1 new, 2 MMC1, 3 MMC3), D2-D3 the PRG page size
//!   (8, 16, 32 KiB), D0-D1 the CHR page size (1, 2, 4, 8 KiB);
//! * `$4182`: D4-D6 the new game mode's nametable arrangement;
//! * `$4183`: D4-D7 and D0-D3 the PRG and CHR masks;
//! * `$4188`, `$4189`, `$418B`: the floppy controller (status / data rate, data, digital output);
//! * `$418D`: D0-D1 the tile modes (not built, see below);
//! * `$418E`: the keyboard lines, D0 data and D1 clock as the BIOS drives them, read back with
//!   the keyboard's own; `$418F` acknowledges the keyboard's IRQ;
//! * `$4190-$4193`: the PRG pages (`$4190` and `$4191` the 32 KiB pages read and written at
//!   `$6000-$DFFF` in load mode), `$4198-$419F` the CHR pages.
//!
//! At power-on the machine is in **load mode**: the DRAM at `$6000-$DFFF`, the BIOS at
//! `$E000-$FFFF` (`$F000` its last page), the CHR an 8 KiB page of the PPU's DRAM. A write to
//! `$42FC-$42FF` leaves it for the game mode of `$4181` and sets the arrangement of modes 4-7
//! (A0 and D4). Like NintendulatorNRS, this build has the **new** game mode only; the old, MMC1
//! and MMC3 modes leave the machine as it is.
//!
//! In the new game mode, `$418D` D1 turns on a tile mode: each nametable fetch latches a byte of
//! the PPU's DRAM page `$3F` at the same position (`autoSwitchBank`) and a byte of the machine's
//! own 2 KiB beside the nametables (`exramBank`, written with `$4194` at each `$2007` write of a
//! cell). With D0 clear the background half of the pattern tables then reads the 4 KiB page that
//! byte picks; with D0 set, one plane of a 2 KiB 1 bpp page of `exramBank`, shown plain, inverted,
//! or as 0 or 1 per pixel row half.
//!
//! Not built: the speech chip (`$41AC` reads `$40`, as in NintendulatorNRS). The cartridge slot
//! behind the machine is empty.
//!
//! The image is the BIOS under a NES 2.0 header ([`package`]); [`is_bios`] knows it by its code.

use std::collections::VecDeque;

use super::fdc::Fdc;
use super::Mapper;
use crate::cartridges::{CartridgeMemory, ChrFetch, ChrView};
use crate::state::{InvalidState, StateReader, StateWriter};
use crate::NametableMirroring;

/// The BIOS's size.
pub const BIOS_SIZE: usize = 32 * 1024;

/// The known BIOS dumps: v1.5 (the collection's `DrPCJrBIOSv1.5.BIN`, NintendulatorNRS's
/// `DRPCJR.BIN`) and Chris Covell's EPROM dump (`DrPCJrBIOS.BIN`, checksum `$67D9`).
pub const BIOS_CRCS: [u32; 2] = [0x98F2_033B, 0xC8FB_EF89];

const PRG_DRAM: usize = 512 * 1024;
const CHR_DRAM: usize = 512 * 1024;
const SRAM: usize = 8 * 1024;
const EXRAM: usize = 4 * 1024;

/// Whether `memory` holds a Doctor PC Jr. BIOS as [`package`] builds it.
pub(crate) fn is_bios(memory: &CartridgeMemory) -> bool {
    let prg = memory.rom().prg_rom();
    prg.len() == BIOS_SIZE
        && memory.rom().chr_rom().is_empty()
        && BIOS_CRCS.contains(&crate::builtin_patches::crc32(prg))
}

/// Whether the PRG of a mapper 0 image is a Doctor PC Jr. BIOS (the cartridge's clock list).
pub(crate) fn is_bios_prg(prg: &[u8], chr: &[u8]) -> bool {
    prg.len() == BIOS_SIZE && chr.is_empty() && BIOS_CRCS.contains(&crate::builtin_patches::crc32(prg))
}

/// A bare BIOS as a NES 2.0 image: mapper 0, the 32 KiB as PRG, no CHR (the machine has its
/// own DRAM).
///
/// # Errors
///
/// A message when `bios` is not a known BIOS.
pub fn package(bios: &[u8]) -> Result<Vec<u8>, String> {
    if bios.len() != BIOS_SIZE || !BIOS_CRCS.contains(&crate::builtin_patches::crc32(bios)) {
        return Err("Not a Doctor PC Jr. BIOS (32 KiB, CRC 98F2033B or C8FBEF89).".to_owned());
    }
    let mut image = Vec::with_capacity(16 + BIOS_SIZE);
    image.extend_from_slice(&[b'N', b'E', b'S', 0x1A, 2, 0, 0x01, 0x08, 0, 0, 0, 0, 0, 0, 0, 0]);
    image.extend_from_slice(bios);
    Ok(image)
}

/// The keyboard's PS/2 states (`KBD_STATE_*`).
mod kbd {
    pub const IDLE: u8 = 0;
    pub const RECV_REQUEST: u8 = 1;
    pub const RECV_START_BIT: u8 = 2;
    pub const RECV_DATA_FIRST: u8 = 3;
    pub const RECV_DATA_LAST: u8 = 10;
    pub const RECV_PARITY_BIT: u8 = 11;
    pub const RECV_STOP_BIT: u8 = 12;
    pub const RECV_ACK: u8 = 13;
    pub const SEND_START_BIT: u8 = 14;
    pub const SEND_DATA_FIRST: u8 = 15;
    pub const SEND_DATA_LAST: u8 = 22;
    pub const SEND_PARITY_BIT: u8 = 23;
    pub const SEND_STOP_BIT: u8 = 24;
}

/// The set-2 code of each PC set-1 code the host gives (`scancodeTranslation`, which lists the
/// set-1 code of each set-2 code; the first set-2 code wins), 0 for none.
const SET1_TO_SET2: [u8; 128] = {
    const SET2_TO_SET1: [u8; 0x80] = [
        0xff, 0x43, 0x41, 0x3f, 0x3d, 0x3b, 0x3c, 0x58, 0x64, 0x44, 0x42, 0x40, 0x3e, 0x0f, 0x29,
        0x59, 0x65, 0x38, 0x2a, 0x70, 0x1d, 0x10, 0x02, 0x5a, 0x66, 0x71, 0x2c, 0x1f, 0x1e, 0x11,
        0x03, 0x5b, 0x67, 0x2e, 0x2d, 0x20, 0x12, 0x05, 0x04, 0x5c, 0x68, 0x39, 0x2f, 0x21, 0x14,
        0x13, 0x06, 0x5d, 0x69, 0x31, 0x30, 0x23, 0x22, 0x15, 0x07, 0x5e, 0x6a, 0x72, 0x32, 0x24,
        0x16, 0x08, 0x09, 0x5f, 0x6b, 0x33, 0x25, 0x17, 0x18, 0x0b, 0x0a, 0x60, 0x6c, 0x34, 0x35,
        0x26, 0x27, 0x19, 0x0c, 0x61, 0x6d, 0x73, 0x28, 0x74, 0x1a, 0x0d, 0x62, 0x6e, 0x3a, 0x36,
        0x1c, 0x1b, 0x75, 0x2b, 0x63, 0x76, 0x55, 0x56, 0x77, 0x78, 0x79, 0x7a, 0x0e, 0x7b, 0x7c,
        0x4f, 0x7d, 0x4b, 0x47, 0x7e, 0x7f, 0x6f, 0x52, 0x53, 0x50, 0x4c, 0x4d, 0x48, 0x01, 0x45,
        0x57, 0x4e, 0x51, 0x4a, 0x37, 0x49, 0x46, 0x54,
    ];
    let mut table = [0u8; 128];
    let mut set2 = 0x7F;
    // Backwards, so that the first set-2 code of a set-1 code is the one left.
    loop {
        let set1 = SET2_TO_SET1[set2];
        if set1 < 0x80 {
            table[set1 as usize] = set2 as u8;
        }
        if set2 == 1 {
            break;
        }
        set2 -= 1;
    }
    table
};

/// The Doctor PC Jr. in front of an empty slot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DrPcJr {
    prg: Box<[u8]>,
    chr: Box<[u8]>,
    sram: Box<[u8]>,
    exram: Box<[u8]>,
    regs: [u8; 0x20],
    load_mode: bool,
    /// `$42FC-$42FF`: D1 A0, D0 the written D4.
    mirroring: u8,
    fdc: Fdc,
    kbd_clock_count: u32,
    kbd_clock: bool,
    kbd_data: bool,
    kbd_latch: u8,
    kbd_state: u8,
    kbd_parity: u8,
    kbd_irq: bool,
    from_host: VecDeque<u8>,
    to_host: VecDeque<u8>,
    /// The host's keys, set-1 codes; outside the savestate.
    keys: u128,
    /// The PPU's `$2000`, for the tile modes' pattern half.
    ppu_control: u8,
    /// The tile modes' latches, from the last nametable fetch (`autoSwitchBank`, `exramBank`).
    tile_page: u8,
    exram_page: u8,
}

impl DrPcJr {
    pub(crate) fn new(_memory: &CartridgeMemory) -> Self {
        Self::power_on()
    }

    fn power_on() -> Self {
        let mut machine = Self {
            prg: vec![0; PRG_DRAM].into_boxed_slice(),
            chr: vec![0; CHR_DRAM].into_boxed_slice(),
            sram: vec![0; SRAM].into_boxed_slice(),
            exram: vec![0; EXRAM].into_boxed_slice(),
            regs: [0; 0x20],
            load_mode: true,
            mirroring: 0,
            fdc: Fdc::new(),
            kbd_clock_count: 0,
            kbd_clock: true,
            kbd_data: true,
            kbd_latch: 0,
            kbd_state: kbd::IDLE,
            kbd_parity: 0,
            kbd_irq: false,
            from_host: VecDeque::new(),
            to_host: VecDeque::new(),
            keys: 0,
            ppu_control: 0,
            tile_page: 0,
            exram_page: 0,
        };
        machine.regs[0x0E] = 0x03;
        machine
    }

    /// The floppy controller.
    pub(crate) fn fdc_mut(&mut self) -> &mut Fdc {
        &mut self.fdc
    }

    /// The floppy controller, read-only.
    pub(crate) const fn fdc(&self) -> &Fdc {
        &self.fdc
    }

    /// The host's keys, bit `n` the PC set-1 code `n`: each key that changed goes to the machine
    /// as its set-2 code, a release after `$F0`, and raises the keyboard's IRQ
    /// (`windowsMessage`).
    pub(crate) fn set_keys(&mut self, keys: u128) {
        let changed = keys ^ self.keys;
        if changed == 0 {
            return;
        }
        for set1 in 0..128u32 {
            if changed >> set1 & 1 == 0 {
                continue;
            }
            let set2 = SET1_TO_SET2[set1 as usize];
            if set2 == 0 {
                continue;
            }
            if keys >> set1 & 1 == 0 {
                self.to_host.push_back(0xF0);
            }
            self.to_host.push_back(set2);
            self.kbd_irq = true;
        }
        self.keys = keys;
    }

    const fn machine_mode(&self) -> u8 {
        self.regs[1] >> 4 & 3
    }

    const fn prg_size(&self) -> u8 {
        self.regs[1] >> 2 & 3
    }

    const fn chr_size(&self) -> u8 {
        self.regs[1] & 3
    }

    const fn prg_mask(&self) -> usize {
        (self.regs[3] >> 4) as usize
    }

    const fn chr_mask(&self) -> usize {
        (self.regs[3] & 15) as usize
    }

    /// Whether the new game mode maps the cartridge space (the other game modes are not built:
    /// the machine stays as the load mode left it).
    const fn new_mode(&self) -> bool {
        !self.load_mode && self.machine_mode() == 1
    }

    /// The DRAM offset of a CPU address of `$8000-$FFFF` in the new game mode.
    fn new_prg_offset(&self, address: u16) -> usize {
        let a = usize::from(address);
        let bank = a >> 12;
        let mask = self.prg_mask();
        let offset = match self.prg_size() {
            0 => {
                let page = usize::from(self.regs[0x10 | (bank >> 1 & 3)]) & (mask << 2 | 3);
                page * 0x2000 + (a & 0x1FFF)
            }
            1 => {
                let page = usize::from(self.regs[0x10 | (bank >> 1 & 2)]) & (mask << 1 | 1);
                page * 0x4000 + (a & 0x3FFF)
            }
            _ => (usize::from(self.regs[0x10]) & mask) * 0x8000 + (a & 0x7FFF),
        };
        offset % PRG_DRAM
    }

    /// Whether the new game mode's tile modes are on (`$418D` D1).
    const fn tile_mode(&self) -> bool {
        self.new_mode() && self.regs[0x0D] & 0x02 != 0
    }

    /// A pattern read: the tile modes' for the background half, the banks' otherwise
    /// (`ppuAutoSwitchCHR`, `ppuAutoSwitchCHR2`).
    fn read_chr(&self, address: u16) -> u8 {
        let address = address & 0x1FFF;
        let sprite_half = u16::from(self.ppu_control & 0x08) << 9;
        if !self.tile_mode() || address & 0x1000 == sprite_half {
            return self.chr[self.chr_offset(address)];
        }
        if self.regs[0x0D] & 1 == 0 {
            let page = ((usize::from(self.regs[0x18]) << 1) | usize::from(self.tile_page))
                & (self.chr_mask() << 3 | 7);
            return self.chr[(page * 0x1000 + usize::from(address & 0x0FFF)) % CHR_DRAM];
        }
        let tile = usize::from(address >> 5 & 0x7F);
        let row = usize::from((address & 7) | (address >> 1 & 8));
        let byte = self.chr[usize::from(self.exram_page) * 0x800
            + (tile >> 6) * 0x400
            + ((tile << 4 & 0x3FF) | row)];
        let shift = if address & 8 != 0 { 2 } else { 0 };
        match self.tile_page >> shift & 3 {
            0 => 0x00,
            1 => 0xFF,
            2 => byte,
            _ => !byte,
        }
    }

    /// The DRAM offset of a PPU address of `$0000-$1FFF`.
    fn chr_offset(&self, address: u16) -> usize {
        let a = usize::from(address & 0x1FFF);
        let bank = a >> 10;
        let mask = self.chr_mask();
        let offset = if self.new_mode() {
            match self.chr_size() {
                0 => {
                    (usize::from(self.regs[0x18 | bank]) & (mask << 5 | 31)) * 0x400 + (a & 0x3FF)
                }
                1 => {
                    (usize::from(self.regs[0x18 | (bank & 6)]) & (mask << 4 | 15)) * 0x800
                        + (a & 0x7FF)
                }
                2 => {
                    (usize::from(self.regs[0x18 | (bank & 4)]) & (mask << 3 | 7)) * 0x1000
                        + (a & 0xFFF)
                }
                _ => (usize::from(self.regs[0x18]) & (mask << 2 | 3)) * 0x2000 + a,
            }
        } else {
            (usize::from(self.regs[0x18]) & 0x3F) * 0x2000 + a
        };
        offset % CHR_DRAM
    }

    /// The machine's bytes at `$6000-$FFFF`.
    fn read_space(&self, memory: &CartridgeMemory, address: u16) -> Option<u8> {
        if self.load_mode {
            return Some(match address {
                0x6000..=0x7FFF if self.regs[0] & 0x80 != 0 => {
                    self.sram[usize::from(address & 0x1FFF)]
                }
                0x6000..=0xDFFF => {
                    self.prg[usize::from(self.regs[0x10] & 0x0F) * 0x8000
                        + usize::from(address & 0x7FFF)]
                }
                0xE000..=0xEFFF => {
                    memory.rom().prg_rom()
                        [usize::from(self.regs[0] & 7) * 0x1000 + usize::from(address & 0x0FFF)]
                }
                0xF000..=0xFFFF => {
                    memory.rom().prg_rom()[0x7000 + usize::from(address & 0x0FFF)]
                }
                _ => return None,
            });
        }
        if self.new_mode() {
            return match address {
                0x6000..=0x7FFF => Some(self.sram[usize::from(address & 0x1FFF)]),
                0x8000..=0xFFFF => Some(self.prg[self.new_prg_offset(address)]),
                _ => None,
            };
        }
        None
    }

    fn sync(&self, memory: &mut CartridgeMemory) {
        if self.load_mode {
            memory.set_mirroring(NametableMirroring::Vertical);
            return;
        }
        if !self.new_mode() {
            return;
        }
        let pick = |code: u8| match code & 3 {
            0 => NametableMirroring::SingleScreenA,
            1 => NametableMirroring::SingleScreenB,
            2 => NametableMirroring::Vertical,
            _ => NametableMirroring::Horizontal,
        };
        let arrangement = match self.regs[2] >> 4 & 7 {
            4 => pick(self.mirroring & 1),
            5 => pick(2 | (self.mirroring & 1)),
            6 | 7 => pick(self.mirroring),
            code => pick(code),
        };
        memory.set_mirroring(arrangement);
    }

    /// `$418E`.
    fn keyboard_port(&self) -> u8 {
        (self.regs[0x0E] & !0xC3)
            | 0xC0
            | if self.kbd_clock { 0x02 } else { 0 }
            | u8::from(self.kbd_data)
    }

    /// The keyboard's lines, one CPU cycle (`cpuCycle`).
    fn keyboard_cycle(&mut self) {
        let host_data = self.regs[0x0E] & 0x01 != 0;
        let host_clock = self.regs[0x0E] & 0x02 != 0;
        if host_data && !host_clock {
            self.kbd_state = kbd::IDLE;
        }
        match self.kbd_state {
            kbd::IDLE => {
                if !self.kbd_clock {
                    let count = self.kbd_clock_count;
                    self.kbd_clock_count = self.kbd_clock_count.wrapping_add(1);
                    if count & 0x3F == 0 {
                        self.kbd_clock = true;
                    }
                }
                if host_data && !host_clock {
                    self.kbd_state = kbd::RECV_REQUEST;
                }
                if host_data && host_clock && !self.to_host.is_empty() {
                    self.start_sending();
                }
            }
            kbd::RECV_REQUEST => {
                self.kbd_clock = true;
                if !host_data && host_clock {
                    self.kbd_state = kbd::RECV_START_BIT;
                    self.kbd_clock_count = 0;
                    self.kbd_clock = false;
                }
                if host_data && host_clock && !self.to_host.is_empty() {
                    self.start_sending();
                }
            }
            _ => {}
        }
        if self.kbd_state >= kbd::RECV_START_BIT {
            let count = self.kbd_clock_count;
            self.kbd_clock_count = self.kbd_clock_count.wrapping_add(1);
            if count & 0x3F == 0 {
                self.kbd_clock = !self.kbd_clock;
                if self.kbd_clock {
                    self.rising_edge(host_data);
                } else {
                    self.falling_edge();
                }
            }
        }
        if let Some(&command) = self.from_host.front() {
            match command {
                0xFF => {
                    self.from_host.pop_front();
                    self.to_host.clear();
                    self.to_host.extend([0xFA, 0xAA]);
                }
                0xEE => {
                    self.from_host.pop_front();
                    self.to_host.push_back(0xEE);
                }
                0xF3 => {
                    if self.from_host.len() >= 2 {
                        self.from_host.pop_front();
                        self.from_host.pop_front();
                        self.to_host.push_back(0xFA);
                    }
                }
                _ => {
                    self.from_host.pop_front();
                }
            }
        }
    }

    fn start_sending(&mut self) {
        self.kbd_state = kbd::SEND_START_BIT;
        self.kbd_clock_count = 0;
        self.kbd_clock = false;
    }

    fn rising_edge(&mut self, host_data: bool) {
        match self.kbd_state {
            kbd::RECV_START_BIT => {
                if host_data {
                    self.kbd_state = kbd::IDLE;
                } else {
                    self.kbd_state += 1;
                    self.kbd_parity = 0;
                }
            }
            kbd::RECV_DATA_FIRST..=kbd::RECV_DATA_LAST => {
                self.kbd_latch >>= 1;
                if host_data {
                    self.kbd_latch |= 0x80;
                }
                self.kbd_parity = self.kbd_parity.wrapping_add(u8::from(host_data));
                self.kbd_state += 1;
            }
            kbd::RECV_PARITY_BIT => {
                self.kbd_parity = self.kbd_parity.wrapping_add(u8::from(host_data));
                self.kbd_state += 1;
            }
            kbd::RECV_STOP_BIT => {
                if !host_data || self.kbd_parity & 1 == 0 {
                    self.kbd_state = kbd::IDLE;
                } else {
                    self.from_host.push_back(self.kbd_latch);
                    self.kbd_state += 1;
                }
            }
            kbd::RECV_ACK => {
                self.kbd_data = false;
                self.kbd_state = if self.to_host.is_empty() {
                    kbd::IDLE
                } else {
                    kbd::SEND_START_BIT
                };
            }
            _ => {}
        }
    }

    fn falling_edge(&mut self) {
        match self.kbd_state {
            kbd::SEND_START_BIT => {
                self.kbd_data = false;
                self.kbd_latch = self.to_host.pop_front().unwrap_or(0);
                self.kbd_parity = 0;
                self.kbd_state += 1;
            }
            kbd::SEND_DATA_FIRST..=kbd::SEND_DATA_LAST => {
                self.kbd_data = self.kbd_latch & 1 != 0;
                self.kbd_parity = self.kbd_parity.wrapping_add(self.kbd_latch & 1);
                self.kbd_latch >>= 1;
                self.kbd_state += 1;
            }
            kbd::SEND_PARITY_BIT => {
                self.kbd_data = self.kbd_parity & 1 == 0;
                self.kbd_state += 1;
            }
            kbd::SEND_STOP_BIT => {
                self.kbd_data = true;
                self.kbd_state = if self.to_host.is_empty() {
                    kbd::IDLE
                } else {
                    kbd::SEND_START_BIT
                };
            }
            _ => {}
        }
    }

    /// The register reads without their side effects.
    fn register_peek(&self, address: u16) -> Option<u8> {
        match address {
            0x4188 => Some(self.fdc.peek(4)),
            0x4189 => Some(self.fdc.peek(5)),
            0x418B => Some(self.fdc.peek(2)),
            0x418E => Some(self.keyboard_port()),
            0x418F => Some(0),
            0x41AC => Some(0x40),
            _ => None,
        }
    }

    fn reset_keyboard(&mut self) {
        self.regs[0x0E] = 0x03;
        self.kbd_clock = true;
        self.kbd_clock_count = 0;
        self.kbd_latch = 0;
        self.kbd_state = kbd::IDLE;
        self.kbd_irq = false;
    }
}

impl Mapper for DrPcJr {
    fn mapper_number(&self) -> i32 {
        0
    }

    fn rom_windows(&self, _memory: &CartridgeMemory) -> [usize; 4] {
        [super::NO_ROM_WINDOW; 4]
    }

    fn prg_ram_enabled(&self) -> bool {
        false
    }

    fn try_read_prg(&self, memory: &CartridgeMemory, address: u16) -> Option<u8> {
        self.read_space(memory, address)
    }

    fn cpu_read_override(&mut self, memory: &CartridgeMemory, address: u16) -> Option<Option<u8>> {
        match address {
            0x4188 => Some(Some(self.fdc.read(4))),
            0x4189 => Some(Some(self.fdc.read(5))),
            0x418B => Some(Some(self.fdc.read(2))),
            0x418E | 0x418F => {
                let value = self.register_peek(address);
                self.kbd_irq = false;
                Some(value)
            }
            _ => self.cpu_peek_override(memory, address),
        }
    }

    fn cpu_peek_override(&self, _memory: &CartridgeMemory, address: u16) -> Option<Option<u8>> {
        self.register_peek(address).map(Some)
    }

    /// The console's 8 KiB of PRG-RAM that mapper 0 gets would take `$6000-$7FFF`: the
    /// machine's own DRAM and battery RAM answer there instead.
    fn intercept_cpu_write(&mut self, memory: &mut CartridgeMemory, address: u16, value: u8) -> bool {
        if (0x6000..=0x7FFF).contains(&address) {
            self.write_register(memory, address, value);
            return true;
        }
        false
    }

    fn write_register(&mut self, memory: &mut CartridgeMemory, address: u16, value: u8) {
        match address {
            0x4180..=0x419F => {
                self.regs[usize::from(address & 0x1F)] = value;
                match address {
                    // `writeIO(4)`, the data rate select register: the rate the configuration
                    // control register sets.
                    0x4188 => self.fdc.write(7, value),
                    0x4189 => self.fdc.write(5, value),
                    0x418B => self.fdc.write(2, value),
                    _ => {}
                }
                self.sync(memory);
            }
            0x42FC..=0x42FF => {
                self.mirroring = (if address & 1 != 0 { 2 } else { 0 })
                    | u8::from(value & 0x10 != 0);
                self.load_mode = false;
                self.sync(memory);
            }
            0x6000..=0xFFFF => {
                if self.load_mode {
                    match address {
                        0x6000..=0x7FFF if self.regs[0] & 0x80 != 0 => {
                            self.sram[usize::from(address & 0x1FFF)] = value;
                        }
                        0x6000..=0xDFFF => {
                            let offset = usize::from(self.regs[0x11] & 0x0F) * 0x8000
                                + usize::from(address & 0x7FFF);
                            self.prg[offset] = value;
                        }
                        _ => {}
                    }
                } else if self.new_mode() {
                    if address < 0x8000 {
                        self.sram[usize::from(address & 0x1FFF)] = value;
                    } else {
                        let offset = self.new_prg_offset(address);
                        self.prg[offset] = value;
                    }
                }
            }
            _ => {}
        }
    }

    fn chr_view<'m>(&self, _memory: &'m CartridgeMemory) -> Option<ChrView<'m>> {
        None
    }

    fn chr_peek_view<'m>(&self, _memory: &'m CartridgeMemory) -> Option<ChrView<'m>> {
        None
    }

    fn ppu_peek(&self, _memory: &CartridgeMemory, address: u16, _fetch: ChrFetch) -> u8 {
        self.read_chr(address)
    }

    fn on_ppu_control(&mut self, control: u8) {
        self.ppu_control = control;
    }

    /// A nametable fetch latches the tile modes' bytes (`ppuAutoSwitchNT`).
    fn on_ppu_address_bus(&mut self, _memory: &mut CartridgeMemory, address: u16, _clock: i64) {
        if !self.tile_mode() || !(0x2000..0x3F00).contains(&address) || address & 0x3FF >= 0x3C0
        {
            return;
        }
        let cell = usize::from(address & 0x3FF);
        let quarter = usize::from(address >> 10 & 1) | 4 | (usize::from(self.regs[0x18]) << 1 & 2);
        self.tile_page = self.chr[0x3F * 0x2000 + quarter * 0x400 + cell];
        self.exram_page = self.exram[usize::from(address & 0x7FF)];
    }

    /// A `$2007` write of a cell writes `$4194` beside it (`ppuAutoSwitchNTWrite`).
    fn see_ppu_data_write(&mut self, v: u16, _value: u8) {
        let v = v & 0x3FFF;
        if self.tile_mode() && (0x2000..0x3F00).contains(&v) {
            self.exram[usize::from(v & 0x7FF)] = self.regs[0x14];
        }
    }

    /// A write goes where a read of the same address would come from. NintendulatorNRS's 1 KiB
    /// write handler takes `$4198` for every page (`ppuWriteCHR1k`), unlike its read handler and
    /// the 2 and 4 KiB ones; this build follows the read.
    fn ppu_write(&mut self, _memory: &mut CartridgeMemory, address: u16, value: u8) {
        let offset = self.chr_offset(address);
        self.chr[offset] = value;
    }

    fn reset(&mut self, memory: &mut CartridgeMemory) {
        self.regs = [0; 0x20];
        self.prg.fill(0);
        self.chr.fill(0);
        self.sram.fill(0);
        self.exram.fill(0);
        self.fdc.reset();
        self.load_mode = true;
        self.mirroring = 0;
        self.from_host.clear();
        self.to_host.clear();
        self.kbd_data = true;
        self.kbd_parity = 0;
        self.reset_keyboard();
        self.sync(memory);
    }

    /// The console's reset button: the machine back to load mode, its memories kept.
    fn soft_reset(&mut self, memory: &mut CartridgeMemory) {
        self.load_mode = true;
        self.reset_keyboard();
        self.sync(memory);
    }

    fn irq_asserted(&self) -> bool {
        self.kbd_irq
    }

    fn on_cpu_cycle(&mut self, _memory: &mut CartridgeMemory) {
        self.fdc.cycle();
        self.keyboard_cycle();
    }

    fn save_registers(&self, writer: &mut StateWriter) {
        writer.write_raw(&self.regs);
        writer.write_raw(&self.prg);
        writer.write_raw(&self.chr);
        writer.write_raw(&self.sram);
        writer.write_raw(&self.exram);
        writer.write_bool(self.load_mode);
        writer.write_u8(self.mirroring);
        writer.write_u32(self.kbd_clock_count);
        writer.write_bool(self.kbd_clock);
        writer.write_bool(self.kbd_data);
        writer.write_u8(self.kbd_latch);
        writer.write_u8(self.kbd_state);
        writer.write_u8(self.kbd_parity);
        writer.write_bool(self.kbd_irq);
        writer.write_raw(&[self.ppu_control, self.tile_page, self.exram_page]);
        for queue in [&self.from_host, &self.to_host] {
            writer.write_u8(u8::try_from(queue.len().min(255)).unwrap_or(255));
            for &byte in queue.iter().take(255) {
                writer.write_u8(byte);
            }
        }
        self.fdc.save(writer);
    }

    fn load_registers(&mut self, reader: &mut StateReader) -> Result<(), InvalidState> {
        reader.read_into(&mut self.regs)?;
        reader.read_into(&mut self.prg)?;
        reader.read_into(&mut self.chr)?;
        reader.read_into(&mut self.sram)?;
        reader.read_into(&mut self.exram)?;
        self.load_mode = reader.read_bool()?;
        self.mirroring = reader.read_u8()?;
        self.kbd_clock_count = reader.read_u32()?;
        self.kbd_clock = reader.read_bool()?;
        self.kbd_data = reader.read_bool()?;
        self.kbd_latch = reader.read_u8()?;
        self.kbd_state = reader.read_u8()?;
        self.kbd_parity = reader.read_u8()?;
        self.kbd_irq = reader.read_bool()?;
        let mut tiles = [0u8; 3];
        reader.read_into(&mut tiles)?;
        [self.ppu_control, self.tile_page, self.exram_page] = tiles;
        for queue in [&mut self.from_host, &mut self.to_host] {
            queue.clear();
            for _ in 0..reader.read_u8()? {
                queue.push_back(reader.read_u8()?);
            }
        }
        self.fdc.load(reader)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_letter_key_is_its_set2_code() {
        // Set-1 `$1E` (A) is set-2 `$1C`; set-1 `$1C` (Enter) is set-2 `$5A`.
        assert_eq!(SET1_TO_SET2[0x1E], 0x1C);
        assert_eq!(SET1_TO_SET2[0x1C], 0x5A);
        assert_eq!(SET1_TO_SET2[0x01], 0x76);
    }

    fn machine() -> DrPcJr {
        DrPcJr::power_on()
    }

    #[test]
    fn a_key_goes_out_as_eleven_bits_on_the_falling_edges() {
        let mut machine = machine();
        // A: set-1 `$1E`, set-2 `$1C`.
        machine.set_keys(1 << 0x1E);
        assert!(machine.kbd_irq);
        let mut bits = Vec::new();
        let mut clock = machine.keyboard_port() & 2 != 0;
        for _ in 0..64 * 30 {
            machine.keyboard_cycle();
            let port = machine.keyboard_port();
            let now = port & 2 != 0;
            if clock && !now {
                bits.push(port & 1);
            }
            clock = now;
        }
        // Start bit, `$1C` from D0, odd parity (three ones: 0), stop bit.
        assert_eq!(bits[..11], [0, 0, 0, 1, 1, 1, 0, 0, 0, 0, 1]);
    }

    #[test]
    fn only_a_known_bios_is_packaged() {
        assert!(package(&[0; BIOS_SIZE]).is_err());
    }
}
