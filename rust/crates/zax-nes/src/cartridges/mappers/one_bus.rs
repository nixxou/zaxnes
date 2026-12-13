//! Lot MAPPERS-P: the V.R. Technology "`OneBus`" famiclones (VT02/VT03) of mappers 256 and 436.
//!
//! Read from puNES 0.111 (`OneBus.c`, `mapper_256.c`, `mapper_436.c`; read, not copied). The
//! chip folds the cartridge's banking into the console: its PRG registers sit at `$4100-$41FF`,
//! its CHR registers among the PPU's at `$2010-$201F`, a PCM channel among the APU's at
//! `$4012`/`$4013`/`$4015` and `$4030`, and an MMC3-style register file at `$8000-$FFFF` is an
//! alias for them. [`super::IrqP`] carries the board (kinds `M256` and `M436`); this module holds
//! the chip's state and its decodes, and the three bus hooks the core gives these two numbers
//! alone (`Mapper::snoop_apu_write`, `Mapper::apu_status`, `Mapper::take_dac_write`) plus the
//! routing of every CPU write to `$2008-$3FFF` to the cartridge.
//!
//! Like puNES this models the VT02/VT03's ordinary 2 bpp rendering: the 4 bpp modes change only
//! which bytes the banks select (the planes puNES de-interleaves), not how the PPU draws them,
//! and the VT09/VT369 extras (GPIO, the `$3000` window, the relative bank) are absent
//! (FIDELITY-LEADS J37).
use super::adpcm3bit::Adpcm3Bit;
use super::vt369_gpio::Vt369Gpio;
use super::vt369_sound::Vt369Sound;
use super::vt32_pcm::Vt32Pcm;
use crate::cartridges::CartridgeMemory;
use crate::state::{InvalidState, StateReader, StateWriter};
use crate::NametableMirroring;

/// `regs[M256_SUBMAPPERS]` of `mapper_256.c`: how each submapper's wiring permutes the
/// `$4107-$410A` PRG registers, the MMC3-alias register numbers and the `$2012-$2017` CHR
/// registers. Submappers 6-15 are wired as 0.
const WIRING_256: [([u8; 4], [u8; 8], [u8; 6]); 6] = [
    ([0, 1, 2, 3], [0, 1, 2, 3, 4, 5, 6, 7], [0, 1, 2, 3, 4, 5]),
    ([0, 1, 2, 3], [5, 4, 3, 2, 1, 0, 6, 7], [1, 0, 5, 4, 3, 2]),
    ([1, 0, 2, 3], [0, 1, 2, 3, 4, 5, 7, 6], [0, 1, 2, 3, 4, 5]),
    ([0, 1, 2, 3], [0, 1, 2, 3, 4, 5, 6, 7], [5, 4, 3, 2, 0, 1]),
    ([0, 1, 2, 3], [0, 1, 2, 3, 4, 5, 6, 7], [2, 5, 0, 4, 3, 1]),
    ([0, 1, 2, 3], [0, 1, 2, 3, 4, 5, 6, 7], [1, 0, 5, 4, 3, 2]),
];

/// NintendulatorNRS `mapper419.cpp` `ppuMangle` and `mmc3Mangle`, by submapper (0-5; the rest
/// as 0): the `$2012-$2017` and MMC3-alias register permutations of the Taikee boards.
const WIRING_419: [([u8; 4], [u8; 8], [u8; 6]); 6] = [
    ([0, 1, 2, 3], [0, 1, 2, 3, 4, 5, 6, 7], [0, 1, 2, 3, 4, 5]),
    ([0, 1, 2, 3], [5, 4, 3, 2, 1, 0, 6, 7], [1, 0, 5, 4, 3, 2]),
    ([0, 1, 2, 3], [0, 1, 2, 3, 4, 5, 7, 6], [0, 1, 2, 3, 4, 5]),
    ([0, 1, 2, 3], [0, 1, 2, 3, 4, 5, 6, 7], [5, 4, 3, 2, 0, 1]),
    ([0, 1, 2, 3], [0, 1, 2, 3, 4, 5, 6, 7], [2, 5, 0, 4, 3, 1]),
    ([0, 1, 2, 3], [0, 1, 2, 3, 4, 5, 6, 7], [1, 0, 5, 4, 3, 2]),
];

/// `chr_mask` of `chr_swap_OneBus_base`, by `$201A` D0-D2.
const CHR_MASK: [u16; 8] = [0xFF, 0x7F, 0x3F, 0x00, 0x1F, 0x0F, 0x07, 0x00];

/// The VT32's and VT369's multiply/divide unit at `$4130-$4137` (`APU_VT32::IntWrite`,
/// `APU_VT369::IntWrite`), always ready (`$4136` reads 0).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Alu {
    /// `$4130-$4133`, `$4134-$4135`, `$4136-$4137`.
    op14: u32,
    op56: u16,
    op67: u16,
}

impl Alu {
    fn write(&mut self, address: u16, value: u8) {
        match address & 0x01FF {
            0x130..=0x133 => {
                let shift = u32::from(address & 0x03) * 8;
                self.op14 = (self.op14 & !(0xFF << shift)) | (u32::from(value) << shift);
            }
            0x134 => self.op56 = (self.op56 & 0xFF00) | u16::from(value),
            0x135 => {
                self.op56 = (self.op56 & 0x00FF) | (u16::from(value) << 8);
                self.op14 = (self.op14 & 0xFFFF).wrapping_mul(u32::from(self.op56));
            }
            0x136 => self.op67 = (self.op67 & 0xFF00) | u16::from(value),
            0x137 => {
                self.op67 = (self.op67 & 0x00FF) | (u16::from(value) << 8);
                if self.op67 != 0 {
                    let divisor = u32::from(self.op67);
                    self.op56 = u16::try_from(self.op14 % divisor).unwrap_or(0);
                    self.op14 /= divisor;
                }
            }
            _ => {}
        }
    }

    fn read(&self, address: u16) -> Option<u8> {
        let byte =
            |value: u32, index: u16| u8::try_from((value >> (8 * index)) & 0xFF).unwrap_or(0);
        Some(match address & 0x0FFF {
            0x136 => 0,
            0x130..=0x133 | 0x138..=0x13B => byte(self.op14, address & 0x03),
            0x134 | 0x13C => byte(u32::from(self.op56), 0),
            0x135 | 0x13D => byte(u32::from(self.op56), 1),
            _ => return None,
        })
    }

    fn save(&self, writer: &mut StateWriter) {
        writer.write_i64(i64::from(self.op14));
        writer.write_u16(self.op56);
        writer.write_u16(self.op67);
    }

    fn load(&mut self, reader: &mut StateReader) -> Result<(), InvalidState> {
        self.op14 = u32::try_from(reader.read_i64()? & 0xFFFF_FFFF).unwrap_or(0);
        self.op56 = reader.read_u16()?;
        self.op67 = reader.read_u16()?;
        Ok(())
    }
}

/// The VT32's own state (NintendulatorNRS `mapper296.cpp`, `OneBus_VT32.cpp`; NES20DB step 7c):
/// the modes `$411D` gives the `$8000-$FFFF` writes (MMC3, MMC1, UNROM, CNROM), the opcode XOR
/// `$411E` arms for the next `JMP`, and the multiply/divide unit at `$4130-$4137`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Vt32 {
    /// MMC1 mode: the shift register, its count, and the four registers.
    shift: u8,
    count: u8,
    mmc1: [u8; 4],
    /// UNROM and CNROM modes: the latch.
    latch: u8,
    /// The opcode XOR in force, the one the next `JMP` takes, and whether one is armed.
    xor: std::cell::Cell<u8>,
    next_xor: u8,
    armed: bool,
    /// The multiply/divide unit.
    alu: Alu,
    /// NES20DB lot 10f: MMC1's write filter (`h_MMC1.cpp` `filter`), the CPU cycles left during
    /// which a serial write is ignored, so that a read-modify-write's two writes count once.
    /// Outside the savestate: it is 0 two cycles after any write.
    mmc1_filter: u8,
}

/// `$411D` D0-D1.
const MODE_MMC3: u8 = 0;
const MODE_MMC1: u8 = 1;
const MODE_UNROM: u8 = 2;

impl Vt32 {
    /// MMC1A's 16 KiB PRG banks (`MMC1::getPRGBank`).
    fn mmc1_prg(&self) -> [u8; 2] {
        let bank = self.mmc1[3] & 0x0F;
        match (self.mmc1[0] >> 2) & 0x03 {
            0 | 1 => [bank & 0x0E, bank | 0x01],
            2 => [0, bank],
            _ => [bank, 0x0F],
        }
    }

    /// MMC1's 4 KiB CHR banks (`MMC1::getCHRBank`).
    fn mmc1_chr(&self) -> [u8; 2] {
        if self.mmc1[0] & 0x10 != 0 {
            [self.mmc1[1], self.mmc1[2]]
        } else {
            [self.mmc1[1] & 0xFE, self.mmc1[1] | 0x01]
        }
    }

    fn save(&self, writer: &mut StateWriter) {
        writer.write_raw(&[self.shift, self.count]);
        writer.write_raw(&self.mmc1);
        writer.write_raw(&[self.latch, self.xor.get(), self.next_xor]);
        writer.write_bool(self.armed);
        self.alu.save(writer);
    }

    fn load(&mut self, reader: &mut StateReader) -> Result<(), InvalidState> {
        let mut raw = [0; 2];
        reader.read_into(&mut raw)?;
        [self.shift, self.count] = raw;
        reader.read_into(&mut self.mmc1)?;
        let mut raw = [0; 3];
        reader.read_into(&mut raw)?;
        self.latch = raw[0];
        self.xor.set(raw[1]);
        self.next_xor = raw[2];
        self.armed = reader.read_bool()?;
        self.alu.load(reader)
    }
}

/// Mapper 408's VT4FFx board (NintendulatorNRS `mapper408.cpp`, NES20DB step 7e): `$410B` D5
/// sends the `$8000-$FFFF` writes to an MMC1 serial port (D4 clear) or a UNROM latch (D4 set)
/// instead of the MMC3 aliases; an optional serial ROM on the GPIO pins `$4138`/`$4139` (the
/// last 256 bytes of the misc ROM).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Vt4ffx {
    /// MMC1 mode: the shift register, its count, and the four registers.
    shift: u8,
    count: u8,
    mmc1: [u8; 4],
    /// The serial ROM: its 256 bytes (none without a misc ROM), the clock, the state (0-7 the
    /// command's bits, 8 the data), the command, the bit read out and the output line.
    serial: Vec<u8>,
    clock: bool,
    state: u8,
    command: u8,
    bit: u16,
    output: bool,
}

impl Vt4ffx {
    /// `setPins`: select resets it; on the clock's rise, eight bits of command, then the data
    /// of command `$20`, MSB first.
    fn set_pins(&mut self, select: bool, clock: bool, data: bool) {
        if select {
            self.state = 0;
        } else if !self.clock && clock {
            if self.state < 8 {
                self.command = (self.command << 1) | u8::from(data);
                self.state += 1;
                if self.state == 8 && self.command != 0x20 {
                    self.state = 0;
                } else {
                    self.bit = 0;
                }
            } else {
                let byte = self
                    .serial
                    .get(usize::from(self.bit >> 3))
                    .copied()
                    .unwrap_or(0);
                self.output = (byte >> (7 - (self.bit & 7))) & 1 != 0;
                self.bit += 1;
                if self.bit >= 256 * 8 {
                    self.state = 0;
                }
            }
        }
        self.clock = clock;
    }

    fn save(&self, writer: &mut StateWriter) {
        writer.write_raw(&[self.shift, self.count]);
        writer.write_raw(&self.mmc1);
        writer.write_raw(&[self.state, self.command]);
        writer.write_u16(self.bit);
        writer.write_bool(self.clock);
        writer.write_bool(self.output);
    }

    fn load(&mut self, reader: &mut StateReader) -> Result<(), InvalidState> {
        let mut raw = [0; 2];
        reader.read_into(&mut raw)?;
        [self.shift, self.count] = raw;
        self.count = self.count.min(4);
        reader.read_into(&mut self.mmc1)?;
        reader.read_into(&mut raw)?;
        [self.state, self.command] = raw;
        self.state = self.state.min(8);
        self.bit = reader.read_u16()?.min(256 * 8);
        self.clock = reader.read_bool()?;
        self.output = reader.read_bool()?;
        Ok(())
    }
}

/// The `OneBus` chip's state (`_onebus`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct OneBus {
    /// `$4100-$41FF`.
    cpu: [u8; 0x100],
    /// `$2000-$20FF` as the chip decodes them (`$2008` and up).
    ppu: [u8; 0x100],
    /// `$4000-$403F`.
    apu: [u8; 0x40],
    /// The PCM channel: address, remaining bytes, cycle countdown, its period, whether it runs,
    /// and its IRQ flag (`$80` while asserted).
    pcm_address: i16,
    pcm_size: i16,
    pcm_latch: i16,
    pcm_clock: i16,
    pcm_enable: bool,
    pcm_irq: u8,
    /// The byte the PCM channel last fetched for the APU's `$4011`, until the bus takes it.
    dac: Option<u8>,
    /// The IRQ counter (`irqA12.counter`), its enable, and the line.
    pub(crate) irq_counter: u8,
    pub(crate) irq_enabled: bool,
    pub(crate) irq_pending: bool,
    /// 256 or 436, and the submapper (256's from the PRG-ROM's CRC on an iNES 1.0 image).
    mapper: u16,
    submapper: u8,
    /// A VT09 or VT369 console (NES 2.0 extended console type 8 or 10): V16BEN's byte-interleaved
    /// pattern layout exists there alone (NintendulatorNRS `chrLow16`, `chrHigh16`).
    byte_planes: bool,
    /// Mapper 296, the VT32 (NES20DB step 7c): its own state, `None` on 256 and 436.
    vt32: Option<Box<Vt32>>,
    /// NES20DB lot 10f: the VT32's PCM/ADPCM channels (mapper 296).
    vt32_pcm: Option<Box<Vt32Pcm>>,
    /// A VT369 console (extended console type 10): its sound processor, at a high level
    /// (NES20DB step 7d).
    vt369: Option<Box<Vt369Sound>>,
    /// The VT369's multiply/divide unit (the VT32's is in [`Vt32`]).
    alu369: Option<Box<Alu>>,
    /// The VT369's GPIO ports and the board's devices on them (NES20DB step 7d).
    gpio: Option<Box<Vt369Gpio>>,
    /// CPU cycles since the VT369 sound processor's last step under the clock divider.
    vt369_phase: u8,
    /// Whether the PPU rendered at its last line (`Mapper::vt_scanline`), for the A12 IRQ.
    ppu_rendering: bool,
    /// Mapper 419's 3-bit ADPCM chip (NES20DB step 7).
    adpcm: Option<Box<Adpcm3Bit>>,
    /// Mapper 270's `$4242`: D0 maps the 8 KiB of CHR-RAM over the `$2007`, background and
    /// sprite pattern sets (`mapper270.cpp`).
    reg_4242: u8,
    /// Mapper 408's board (NES20DB step 7e).
    vt4ffx: Option<Box<Vt4ffx>>,
    /// Mapper 407's 2 MiB of PRG (NintendulatorNRS `mapper407.cpp`, NES20DB step 7e): the
    /// image's 512 KiB, zeros, then the 512 KiB again; the banks `$80-$87` (its second MiB's
    /// first 64 KiB) are RAM the game writes through `$8000-$BFFF`, and the patterns are read
    /// from it too.
    prg_407: Option<Vec<u8>>,
    /// The 8 KiB of CHR-RAM of 270 and 408 (`SetCHR_RAM8` over the pattern sets 0, `$20` and
    /// `$28`), `None` on the other boards.
    chr_ram: Option<Box<[u8; 0x2000]>>,
    /// The CHR windows and plane mode [`OneBus::chr_windows`] gives, derived after every write.
    pub(crate) windows: [usize; 8],
    pub(crate) planes: Option<u8>,
    /// Whether the CPU's opcode fetches are unscrambled now (NintendulatorNRS
    /// `CPU_OneBus::EncryptionStatus`, 256 submappers 10-15).
    scramble: bool,
    /// The CHR data's length: the CHR-ROM's, or the PRG-ROM's on an image without one
    /// (`init_OneBus`: the chip fetches its patterns from the one ROM).
    data_len: usize,
    /// The console's DIP switches (`mapper270.cpp` `$412C`, `mapper296.cpp` `$412D`): the
    /// cartridge's switch word (lot 10i), `None` for a game the switch table does not list.
    switches: Option<u32>,
}

impl OneBus {
    pub(crate) fn new(memory: &CartridgeMemory, mapper: u16) -> Self {
        let header = memory.rom().header();
        let mut submapper = if header.is_nes20 {
            u8::try_from(header.submapper & 0x0F).unwrap_or(0)
        } else {
            0
        };
        // `map_init_256`: the iNES 1.0 images puNES recognises by their PRG-ROM.
        if mapper == 256 && !header.is_nes20 {
            match crate::builtin_patches::crc32(memory.rom().prg_rom()) {
                0x947A_C898 | 0x1AB4_5228 => submapper = 2,
                0x1242_DA7F => submapper = 4,
                _ => {}
            }
        }
        let mut chip = Self {
            cpu: [0; 0x100],
            ppu: [0; 0x100],
            apu: [0; 0x40],
            pcm_address: 0,
            pcm_size: 0,
            pcm_latch: 0,
            pcm_clock: 0xE1,
            pcm_enable: false,
            pcm_irq: 0,
            dac: None,
            irq_counter: 0,
            irq_enabled: false,
            irq_pending: false,
            mapper,
            submapper,
            byte_planes: header.console_type == 3 && matches!(header.byte13 & 0x0F, 8 | 10),
            vt32: (mapper == 296).then(Box::default),
            vt32_pcm: (mapper == 296).then(Box::default),
            vt369: (header.console_type == 3 && header.byte13 & 0x0F == 10).then(Box::default),
            alu369: (header.console_type == 3 && header.byte13 & 0x0F == 10).then(Box::default),
            gpio: ((header.console_type == 3 && header.byte13 & 0x0F == 10) || mapper == 496).then(
                || {
                    let rom = memory.rom();
                    let misc = rom.raw().get(header.announced_size()..).unwrap_or(&[]);
                    Box::new(Vt369Gpio::new(
                        mapper,
                        submapper,
                        misc,
                        memory.prg_ram().len() == 0x200,
                    ))
                },
            ),
            scramble: false,
            vt369_phase: 0,
            // Until the VT PPU reports its first line.
            ppu_rendering: true,
            adpcm: (mapper == 419).then(Box::default),
            reg_4242: 0,
            vt4ffx: (mapper == 408).then(|| {
                // `load`: a serial ROM when the misc ROM's size has bit 8 (its last 256 bytes).
                let rom = memory.rom();
                let misc = rom.raw().get(header.announced_size()..).unwrap_or(&[]);
                let serial = if misc.len() & 0x100 != 0 {
                    misc[misc.len() - 0x100..].to_vec()
                } else {
                    Vec::new()
                };
                Box::new(Vt4ffx {
                    serial,
                    ..Vt4ffx::default()
                })
            }),
            chr_ram: matches!(mapper, 270 | 296 | 408).then(|| Box::new([0; 0x2000])),
            prg_407: (mapper == 407).then(|| {
                // `load` and the hard `reset`: a 2 MiB space, the first 512 KiB copied to the
                // last, the two between zero.
                let rom = memory.rom().prg_rom();
                let mut prg = vec![0; 0x20_0000];
                let first = rom.len().min(0x8_0000);
                prg[..first].copy_from_slice(&rom[..first]);
                prg[0x18_0000..0x18_0000 + first].copy_from_slice(&rom[..first]);
                prg
            }),
            windows: [0; 8],
            planes: None,
            data_len: {
                let rom = memory.rom();
                if mapper == 407 {
                    0x20_0000
                } else if rom.chr_rom().is_empty() {
                    rom.prg_rom().len()
                } else {
                    rom.chr_rom().len()
                }
            },
            switches: memory.switches(),
        };
        chip.reset_registers();
        chip.refresh_chr();
        chip
    }

    /// `init_OneBus`'s registers, set on every reset (`$2012-$2017` the identity layout, the PRG
    /// banks 0, 1, `$FE`, `$FF`).
    pub(crate) fn reset_registers(&mut self) {
        for (index, value) in [
            (0x10, 0x00),
            (0x12, 0x04),
            (0x13, 0x05),
            (0x14, 0x06),
            (0x15, 0x07),
            (0x16, 0x00),
            (0x17, 0x02),
            (0x18, 0x00),
            (0x1A, 0x00),
        ] {
            self.ppu[index] = value;
        }
        for (index, value) in [
            (0x00, 0x00),
            (0x05, 0x00),
            (0x07, 0x00),
            (0x08, 0x01),
            (0x09, 0xFE),
            (0x0A, 0x00),
            (0x0B, 0x00),
            (0x0F, 0xFF),
            (0x60, 0x00),
            (0x61, 0x00),
        ] {
            self.cpu[index] = value;
        }
        // `mapper296.cpp`'s `reset`, `MMC1::reset` and `CPU_VT32::Reset`: MMC3 mode, the outer
        // banks 0, the opcodes plain.
        if let Some(sound) = self.vt369.as_deref_mut() {
            sound.reset();
        }
        if let Some(pcm) = self.vt32_pcm.as_deref_mut() {
            pcm.reset();
        }
        if let Some(gpio) = self.gpio.as_deref_mut() {
            gpio.reset();
        }
        if let Some(adpcm) = self.adpcm.as_deref_mut() {
            adpcm.reset();
        }
        self.reg_4242 = 0;
        if let Some(board) = self.vt4ffx.as_deref_mut() {
            // `mapper408.cpp` `reset`; the MMC1 as `$410B` leaves it.
            board.shift = 0;
            board.count = 0;
            board.mmc1 = [0x0C, 0, 0, 0];
            board.state = 0;
            self.cpu[0x0F] = 0xFF;
            self.cpu[0x38] = 0;
            self.cpu[0x39] = 0;
        }
        // The outer registers of 423, 424 and 425 start at 0, 270's `$412C` too.
        match self.mapper {
            270 => self.cpu[0x2C] = 0,
            423 => self.cpu[0x50] = 0,
            424 => self.cpu[0x1E] = 0,
            425 => self.cpu[0xE6] = 0,
            496 => self.cpu[0x42] = 0,
            _ => {}
        }
        if let Some(vt32) = self.vt32.as_deref_mut() {
            *vt32 = Vt32 {
                mmc1: [0x0C, 0, 0, 0],
                ..Vt32::default()
            };
            self.cpu[0x1D] = 0;
            self.cpu[0x2C] = 0;
            self.cpu[0x2E] = 0;
        }
        // NintendulatorNRS `CPU_OneBus::Reset`: encrypted from reset on submappers 10-15,
        // submapper 11 with `$411C` = 2.
        self.scramble = self.encrypts();
        if self.encrypts() && self.submapper == 11 {
            self.cpu[0x1C] = 0x02;
        }
    }

    /// Whether this chip's CPU fetches its opcodes encrypted: submappers 10-15 of every `OneBus`
    /// board but the VT32's (NintendulatorNRS keys it on the submapper alone, `CPU_OneBus`; 407
    /// and 408 have such dumps since NES20DB step 7e).
    const fn encrypts(&self) -> bool {
        self.mapper != 296 && self.submapper >= 10
    }

    /// A chip register: `$2000`-page below `$100`, `$4100`-page from `$100`.
    pub(crate) fn vt_register(&self, index: usize) -> u8 {
        match index {
            0..=0xFF => self.ppu[index],
            0x200..=0x2FF => self.apu[index & 0x3F],
            _ => self.cpu[index & 0xFF],
        }
    }

    /// NintendulatorNRS `h_OneBus.cpp` `setCHR` (lot NES20DB step 7b): a byte of the PPU's 64 KiB
    /// pattern space. Each 8 KiB set has its own source — the CHR data, or its 4 bpp halves
    /// (`chrLow`/`chrHigh`: the first and last 16 bytes of each 32; `chrLow16`/`chrHigh16`: the
    /// even and odd bytes) — and its own extended-address rule; `eva` is the fetch's own EVA.
    pub(crate) fn vt_chr(&self, data: &[u8], address: u16, eva: u32) -> u8 {
        const VB0S: [u32; 8] = [0, 1, 2, 0, 3, 4, 5, 1];
        if data.is_empty() {
            return 0;
        }
        let (p, c) = (&self.ppu, &self.cpu);
        let mode = p[0x10];
        let colcomp = mode & 0x80 != 0;
        let bk16 = mode & 0x02 != 0;
        let sp16 = mode & 0x04 != 0;
        let spext = mode & 0x08 != 0;
        let bkext = mode & 0x10 != 0;
        let v16 =
            ((mode & 0x40 != 0 && self.submapper != 6) || self.submapper == 7) && self.byte_planes;
        let vrwb = u32::from(p[0x18] & 0x07);
        let bkpage = if p[0x18] & 0x08 != 0 { 4 } else { 0 };
        let (high, four_bpp, extended, set_eva) = match address >> 13 {
            0 | 1 => (false, colcomp || bk16 || sp16, bkext || spext, vrwb),
            2 | 3 => (true, colcomp || bk16 || sp16, bkext || spext, vrwb),
            4 => (false, colcomp || bk16, bkext, bkpage),
            6 => (true, colcomp || bk16, bkext, bkpage),
            5 => (false, sp16, spext, 0),
            _ => (true, sp16, spext, 0),
        };
        let chr_and = 0xFFu32 >> VB0S[usize::from(p[0x1A] & 0x07)];
        let mut chr_or = u32::from(p[0x1A] & 0xF8) & !chr_and;
        let (_, _, outer_mask, outer_block) = self.outer();
        let (mut and, mut or) = (outer_mask, outer_block);
        let size = data.len().next_power_of_two();
        let mut chr_mask = size - 1;
        if four_bpp {
            chr_mask >>= 1;
            and >>= 1;
            or >>= 1;
        }
        let flip = if c[0x05] & 0x80 != 0 { 4 } else { 0 };
        let window = usize::from((address >> 10) & 0x07) ^ flip;
        let reg = u32::from(match window {
            0 => p[0x16] & !1,
            1 => p[0x16] | 1,
            2 => p[0x17] & !1,
            3 => p[0x17] | 1,
            4 => p[0x12],
            5 => p[0x13],
            6 => p[0x14],
            _ => p[0x15],
        });
        let va21 = u32::from(c[0x00] & 0x0F) << 11;
        let page = if extended {
            ((((reg & chr_and) | chr_or) << 3 | set_eva | va21) & and) | or
        } else {
            chr_or |= u32::from((p[0x18] >> 4) & 0x07) << 8;
            (((reg & chr_and) | chr_or | va21) & and) | or
        };
        let relative = u32::from(self.relative_8k()) << 3;
        let relative = if four_bpp { relative >> 1 } else { relative };
        let pointer = (usize::try_from(page.wrapping_add(relative)).unwrap_or(0) << 10) & chr_mask;
        let offset = usize::try_from(u32::from(address & 0x03FF) | eva).unwrap_or(0);
        let index = (pointer + offset) & chr_mask;
        let at = if !four_bpp {
            index
        } else if v16 {
            index * 2 + usize::from(high)
        } else {
            ((index >> 4) << 5) + (index & 0x0F) + if high { 16 } else { 0 }
        };
        let value = data[at % data.len()];
        if self.vt32.is_some() && self.cpu[0x1E] & 0xC0 != 0 {
            // `mapper296.cpp`'s `descrambleCHR`.
            ((value << 4) & 0x90)
                | ((value >> 4) & 0x09)
                | ((value << 1) & 0x44)
                | ((value >> 1) & 0x22)
        } else {
            value
        }
    }

    /// NintendulatorNRS `CPU_OneBus::Unscramble`: the data lines each submapper swaps.
    pub(crate) fn unscramble_opcode(&self, opcode: u8) -> u8 {
        const fn swap(value: u8, a: u8, b: u8) -> u8 {
            let mask = (1 << a) | (1 << b);
            let low = (value >> a) & 1;
            let high = (value >> b) & 1;
            (value & !mask) | (low << b) | (high << a)
        }
        if let Some(vt32) = self.vt32.as_deref() {
            // `CPU_VT32::GetOpcode`: XORed; a `JMP` takes the armed value for the fetches after.
            let decoded = opcode ^ vt32.xor.get();
            if vt32.armed && matches!(decoded, 0x4C | 0x6C) {
                vt32.xor.set(vt32.next_xor);
            }
            return decoded;
        }
        if !self.scramble {
            return opcode;
        }
        match self.submapper {
            10 => swap(swap(opcode, 1, 2), 4, 5),
            11 => {
                let mut result = opcode;
                if self.cpu[0x1C] & 0x02 != 0 {
                    result = swap(result, 4, 5);
                }
                if self.cpu[0x1C] & 0x40 != 0 {
                    result = swap(swap(result, 6, 7), 1, 2);
                }
                result
            }
            12 => swap(swap(opcode, 6, 7), 1, 2),
            13 => swap(opcode, 1, 4),
            14 => swap(opcode, 6, 7),
            _ => swap(opcode, 5, 6),
        }
    }

    /// The submapper's wiring (256 only; 436 and unknown submappers are straight).
    fn wiring(&self) -> ([u8; 4], [u8; 8], [u8; 6]) {
        if self.mapper == 419 {
            WIRING_419
                .get(usize::from(self.submapper))
                .copied()
                .unwrap_or(WIRING_419[0])
        } else if self.mapper == 256 {
            WIRING_256
                .get(usize::from(self.submapper))
                .copied()
                .unwrap_or(WIRING_256[0])
        } else {
            WIRING_256[0]
        }
    }

    /// A CPU write the chip decodes, through the board's wiring (`extcl_cpu_wr_mem_256`,
    /// `extcl_wr_ppu_reg_256`): `$2008-$3FFF`, `$4020-$41FF` and `$8000-$FFFF`. Returns whether
    /// the chip took it.
    pub(crate) fn write(&mut self, address: u16, value: u8) -> bool {
        let (cpu_wiring, mmc3_wiring, ppu_wiring) = self.wiring();
        match address {
            0x2008..=0x3FFF => {
                let address = if (0x2012..=0x2017).contains(&address) {
                    0x2012 + u16::from(ppu_wiring[usize::from(address - 0x2012)])
                } else {
                    address
                };
                self.write_ppu(address, value);
                true
            }
            0x4020..=0x403F => {
                self.apu[usize::from(address & 0x3F)] = value;
                if let Some(pcm) = self.vt32_pcm.as_deref_mut() {
                    pcm.write(address & 0x3F, value);
                }
                true
            }
            0x4800..=0x4FFF if self.vt369.is_some() => {
                if let Some(sound) = self.vt369.as_deref_mut() {
                    sound.write(address, value);
                }
                true
            }
            0x4242 if self.mapper == 270 => {
                self.reg_4242 = value;
                true
            }
            0x410F if self.adpcm.is_some() => {
                // `writeADPCM`: the chip's data nibble, not the register.
                if let Some(adpcm) = self.adpcm.as_deref_mut() {
                    adpcm.set_data(value & 0x0F);
                }
                true
            }
            0x4100..=0x41FF => {
                let address = if (0x4107..=0x410A).contains(&address) {
                    0x4107 + u16::from(cpu_wiring[usize::from(address - 0x4107)])
                } else {
                    address
                };
                self.write_cpu(address, value);
                true
            }
            0x8000..=0xFFFF if self.vt32.is_some() && self.vt32_mode() != MODE_MMC3 => {
                self.write_vt32_rom(address, value);
                true
            }
            0x8000..=0xFFFF if self.vt4ffx.is_some() && self.mode_408() != MODE_MMC3 => {
                self.write_408_rom(address, value);
                true
            }
            0x8000..=0xFFFF => {
                // `mapper407.cpp` `writeRAM`: a bank `$80-$87` in `$8000-$BFFF` is RAM.
                if let Some(prg) = self.prg_407.as_deref_mut() {
                    if address < 0xC000 {
                        let register = self.cpu[if address < 0xA000 { 0x07 } else { 0x08 }];
                        if register & 0xF8 == 0x80 {
                            let offset =
                                (usize::from(register) << 13) | usize::from(address & 0x1FFF);
                            prg[offset & 0x1F_FFFF] = value;
                        }
                    }
                }
                let value = if address & 0xE001 == 0x8000 {
                    (value & 0xF8) | mmc3_wiring[usize::from(value & 0x07)]
                } else {
                    value
                };
                self.write_mmc3(address, value);
                true
            }
            _ => false,
        }
    }

    /// `extcl_wr_ppu_reg_OneBus`: `$2008` and up, A6 ignored up to the VT09; the VT32 and VT369
    /// decode it (NintendulatorNRS `writePPU`: `ConsoleType <= CONSOLE_VT09`; `reg2000[0x50]`).
    fn write_ppu(&mut self, address: u16, value: u8) {
        let address = if self.vt369.is_some() || self.vt32.is_some() {
            address
        } else {
            address & !0x40
        };
        self.ppu[usize::from(address) & 0xFF] = value;
    }

    /// The VT369's relative 8 KiB bank (`$4160`, `$4161` D0-D3; NintendulatorNRS
    /// `relative8K`), 0 on the other chips.
    fn relative_8k(&self) -> u16 {
        if self.vt369.is_some() {
            u16::from(self.cpu[0x60]) | ((u16::from(self.cpu[0x61]) << 8) & 0x0F00)
        } else {
            0
        }
    }

    /// A CPU cycle of the VT369's sound processor (`APU_VT369::Run`'s high-level part); its
    /// output goes to the DAC, 7 bits.
    /// NES20DB lot 10f: the VT32's PCM/ADPCM channels, one CPU cycle.
    pub(crate) fn step_vt32_pcm(&mut self, prg: &[u8]) {
        if let Some(vt32) = self.vt32.as_deref_mut() {
            vt32.mmc1_filter = vt32.mmc1_filter.saturating_sub(1);
        }
        if let Some(pcm) = self.vt32_pcm.as_deref_mut() {
            pcm.step(prg);
        }
    }

    /// The VT32 channels' level, `None` on every other chip (the bus asks at attach whether the
    /// board has expansion audio at all).
    pub(crate) fn vt32_pcm_level(&self) -> Option<i32> {
        self.vt32_pcm.as_deref().map(Vt32Pcm::level)
    }

    pub(crate) fn step_vt369(&mut self, prg: &[u8]) {
        // `APU_VT369::Run` runs every CPU cycle, or every third with `$411C` D7, doubled by
        // `$411F` D0 (`CPU_VT369::RunCycle`).
        let divider = if self.cpu[0x1C] & 0x80 != 0 { 3 } else { 1 }
            * if self.cpu[0x1F] & 0x01 != 0 { 2 } else { 1 };
        if divider > 1 {
            self.vt369_phase += 1;
            if self.vt369_phase < divider {
                return;
            }
            self.vt369_phase = 0;
        }
        let started = self.cpu[0x62] == 0x0D;
        let (mask, block, _, _) = self.outer();
        let relative = usize::from((self.relative_8k() & 0x0FFF & mask) | block) << 13;
        let Some(sound) = self.vt369.as_deref_mut() else {
            return;
        };
        if let Some(value) = sound.step(started, prg, relative) {
            let level = ((i32::from(value) >> 9) + 64).clamp(0, 127);
            self.dac = u8::try_from(level).ok();
        }
    }

    /// NintendulatorNRS `h_OneBus.cpp`'s `vt369relative`, `vt369bgData` and `vt369sprData`
    /// (lot NES20DB step 7d): a byte of the PRG ROM, `offset` past one of the three bases.
    pub(crate) fn vt_rom(&self, prg: &[u8], source: u8, offset: u32) -> u8 {
        if prg.is_empty() {
            return 0;
        }
        let (prg_mask, prg_block, chr_mask, chr_block) = self.outer();
        let relative = self.relative_8k();
        let data_base = |low: usize| {
            let register = u32::from(self.ppu[low]) | (u32::from(self.ppu[low + 1]) << 8);
            ((register.wrapping_add(u32::from(relative)) & 0x0FFF & (chr_mask >> 3))
                | (chr_block >> 3))
                << 13
        };
        let base = match source {
            1 => data_base(0x20),
            2 => data_base(0x22),
            _ => u32::from((relative & 0x0FFF & prg_mask) | prg_block) << 13,
        };
        let size = prg.len().next_power_of_two();
        let at = usize::try_from(base.wrapping_add(offset)).unwrap_or(0) & (size - 1);
        prg[at % prg.len()]
    }

    /// One CPU cycle for the GPIO devices (mapper 496's coprocessor counts down to its answer).
    pub(crate) fn step_gpio(&mut self) {
        if let Some(gpio) = self.gpio.as_deref_mut() {
            gpio.cpu_cycle();
        }
    }

    /// Controller 1's buttons for mapper 496's coprocessor, in the input word's order.
    #[cfg(feature = "board-496")]
    pub(crate) fn set_pad(&mut self, pad: u8) {
        if let Some(gpio) = self.gpio.as_deref_mut() {
            gpio.set_pad(pad);
        }
    }

    /// NES20DB step 7d: a CPU read of the VT369's GPIO block (`$4140-$415B`, `$41E0-$41EB`),
    /// which clocks the devices on it; `None` elsewhere or without the ports.
    pub(crate) fn read_gpio(&mut self, address: u16, eeprom: &mut [u8]) -> Option<u8> {
        self.gpio.as_deref_mut()?.read(address, eeprom)
    }

    /// NES20DB step 7d: a CPU write to the VT369's GPIO block.
    pub(crate) fn write_gpio(&mut self, address: u16, value: u8, eeprom: &mut [u8]) {
        if let Some(gpio) = self.gpio.as_deref_mut() {
            gpio.write(address, value, eeprom);
        }
    }

    /// A CPU cycle of mapper 419's ADPCM chip; its output goes to the DAC, 7 bits.
    pub(crate) fn step_adpcm(&mut self) {
        if let Some(level) = self.adpcm.as_deref_mut().and_then(Adpcm3Bit::run) {
            self.dac = u8::try_from((i16::from(level) >> 1) + 64).ok();
        }
    }

    /// The `$4016` write as mapper 419's ADPCM chip sees it (D2 its clock); `$4017` D4 READY and
    /// D3 ACK (`mapper419.cpp`).
    pub(crate) fn input_write(&mut self, value: u8) {
        if let Some(adpcm) = self.adpcm.as_deref_mut() {
            adpcm.set_clock(value & 0x04 != 0);
        }
    }

    pub(crate) fn input_read(&self, port: u8, value: u8) -> u8 {
        // NintendulatorNRS `APU_OneBus::IntRead`: with `$410B` at `$14` (Super Joy III), `$4017`
        // D2 is the switch word's D2 — for a game the switch table lists (lot NES20DB 10i).
        let value = match self.switches {
            Some(word) if port == 1 && self.cpu[0x0B] == 0x14 => {
                (value & !0x04) | (word.to_le_bytes()[0] & 0x04)
            }
            _ => value,
        };
        match self.adpcm.as_deref() {
            Some(adpcm) if port == 1 => {
                (value & !0x18)
                    | if adpcm.ready() { 0x10 } else { 0 }
                    | if adpcm.ack() { 0x08 } else { 0 }
            }
            _ => value,
        }
    }

    /// `$410B` D5-D4, mapper 408's `$8000-$FFFF` mode (`setMode`).
    fn mode_408(&self) -> u8 {
        match self.cpu[0x0B] & 0x30 {
            0x20 => MODE_MMC1,
            0x30 => MODE_UNROM,
            _ => MODE_MMC3,
        }
    }

    /// Mapper 408's `writeMMC1` and `writeUNROM`: MMC1's registers go to the chip's CHR
    /// registers, UNROM's latch to its first two PRG registers.
    fn write_408_rom(&mut self, address: u16, value: u8) {
        let mode = self.mode_408();
        let Some(board) = self.vt4ffx.as_deref_mut() else {
            return;
        };
        if mode == MODE_UNROM {
            self.cpu[0x07] = value << 1;
            self.cpu[0x08] = (value << 1) | 1;
            return;
        }
        if value & 0x80 != 0 {
            board.mmc1[0] |= 0x0C;
            board.shift = 0;
            board.count = 0;
        } else {
            board.shift |= (value & 0x01) << board.count;
            board.count += 1;
            if board.count == 5 {
                board.mmc1[usize::from((address >> 13) & 0x03)] = board.shift;
                board.shift = 0;
                board.count = 0;
            }
        }
        let [_, low, high, _] = board.mmc1.map(|value| value << 2);
        let pages = if board.mmc1[0] & 0x10 != 0 {
            [low, low | 2, high, high | 1, high | 2, high | 3]
        } else {
            let low = low & !7;
            [low, low | 2, low | 4, low | 5, low | 6, low | 7]
        };
        let [r16, r17, r12, r13, r14, r15] = pages;
        self.ppu[0x16] = r16;
        self.ppu[0x17] = r17;
        self.ppu[0x12] = r12;
        self.ppu[0x13] = r13;
        self.ppu[0x14] = r14;
        self.ppu[0x15] = r15;
    }

    /// Mapper 408's bank select (`sync`): `$410F` D5-D7 with a serial ROM, else GPIO bits of
    /// `$4139` (D3 and D2 on submappers 12 and 14, D1 otherwise).
    fn bank_select_408(&self) -> u8 {
        let c = &self.cpu;
        if self
            .vt4ffx
            .as_deref()
            .is_some_and(|board| !board.serial.is_empty())
        {
            c[0x0F] >> 5
        } else if matches!(self.submapper, 12 | 14) {
            u8::from(c[0x39] & 0x08 != 0) | (u8::from(c[0x39] & 0x04 != 0) << 1)
        } else {
            u8::from(c[0x39] & 0x02 != 0)
        }
    }

    /// Mapper 407's 2 MiB of PRG, which its patterns come from too.
    pub(crate) fn prg_407(&self) -> Option<&[u8]> {
        self.prg_407.as_deref()
    }

    /// A CPU read of mapper 407: `$6000-$7FFF` open bus (`SetPRG_OB4`), `$8000-$FFFF` its
    /// 2 MiB through the chip's banks; `None` elsewhere and on the other boards.
    #[allow(clippy::option_option)] // `cpu_read_override`'s own answer: open bus is `Some(None)`.
    pub(crate) fn read_407(&self, address: u16) -> Option<Option<u8>> {
        let prg = self.prg_407.as_deref()?;
        match address {
            0x6000..=0x7FFF => Some(None),
            0x8000..=0xFFFF => {
                let bank = usize::from(self.prg_banks()[usize::from((address >> 13) & 0x03)]);
                let offset = (bank << 13) | usize::from(address & 0x1FFF);
                Some(Some(prg[offset % prg.len()]))
            }
            _ => None,
        }
    }

    /// Whether 8 KiB of CHR-RAM replace the pattern sets 0, `$20` and `$28` (270's `$4242` D0,
    /// 296's `$411D` D2 (lot 10f, `mapper296.cpp` `chrram`), 408's `$4100` D3).
    fn chr_ram_on(&self) -> bool {
        self.chr_ram.is_some()
            && match self.mapper {
                270 => self.reg_4242 & 0x01 != 0,
                296 => self.cpu[0x1D] & 0x04 != 0,
                _ => self.cpu[0x00] & 0x08 != 0,
            }
    }

    /// A pattern byte from the CHR-RAM, when it is mapped at `address` of the VT PPU's 64 KiB
    /// pattern space (sets 0, 4 and 5 of 8 KiB).
    pub(crate) fn chr_ram_byte(&self, address: u16) -> Option<u8> {
        if !self.chr_ram_on() || !matches!(address >> 13, 0 | 4 | 5) {
            return None;
        }
        self.chr_ram
            .as_deref()
            .map(|ram| ram[usize::from(address & 0x1FFF)])
    }

    /// A `$2007` write to the patterns: into the CHR-RAM when it is mapped; whether it took it.
    pub(crate) fn write_chr_ram(&mut self, address: u16, value: u8) -> bool {
        if !self.chr_ram_on() {
            return false;
        }
        if let Some(ram) = self.chr_ram.as_deref_mut() {
            ram[usize::from(address & 0x1FFF)] = value;
        }
        true
    }

    /// `$411D` D0-D1, the VT32's `$8000-$FFFF` mode.
    fn vt32_mode(&self) -> u8 {
        self.cpu[0x1D] & 0x03
    }

    /// A VT32 write to `$8000-$FFFF` outside its MMC3 mode: MMC1's serial port or the latch;
    /// the chosen banks then go to the chip's CHR registers as `mapper296.cpp`'s `sync` does.
    fn write_vt32_rom(&mut self, address: u16, value: u8) {
        let mode = self.vt32_mode();
        let Some(vt32) = self.vt32.as_deref_mut() else {
            return;
        };
        if mode == MODE_MMC1 {
            if value & 0x80 != 0 {
                vt32.shift = 0;
                vt32.count = 0;
                vt32.mmc1[0] |= 0x0C;
            } else if vt32.mmc1_filter == 0 {
                vt32.shift |= (value & 0x01) << vt32.count;
                vt32.count += 1;
                if vt32.count == 5 {
                    vt32.mmc1[usize::from((address >> 13) & 0x03)] = vt32.shift;
                    vt32.shift = 0;
                    vt32.count = 0;
                }
            }
            vt32.mmc1_filter = 2;
        } else {
            vt32.latch = value;
        }
        self.sync_vt32_chr();
    }

    /// `mapper296.cpp`'s `sync`: MMC1's and CNROM's CHR banks in `$2012-$2017`.
    fn sync_vt32_chr(&mut self) {
        let mode = self.vt32_mode();
        let Some(vt32) = self.vt32.as_deref() else {
            return;
        };
        let pages = match mode {
            MODE_MMC1 => {
                let [low, high] = vt32.mmc1_chr();
                let (low, high) = (low << 2, high << 2);
                [low, low | 2, high, high | 1, high | 2, high | 3]
            }
            MODE_UNROM => return,
            _ if mode == MODE_MMC3 => return,
            _ => {
                let base = vt32.latch << 3;
                [base, base | 2, base | 4, base | 5, base | 6, base | 7]
            }
        };
        let [r16, r17, r12, r13, r14, r15] = pages;
        self.ppu[0x16] = r16;
        self.ppu[0x17] = r17;
        self.ppu[0x12] = r12;
        self.ppu[0x13] = r13;
        self.ppu[0x14] = r14;
        self.ppu[0x15] = r15;
    }

    /// The VT32's `$411E` and ALU writes (`APU_VT32::IntWrite`).
    fn write_vt32_register(&mut self, address: u16, value: u8) {
        let Some(vt32) = self.vt32.as_deref_mut() else {
            return;
        };
        match address & 0x01FF {
            0x11E => {
                vt32.armed = true;
                vt32.next_xor = match value & 0x07 {
                    5 => 0xA1,
                    7 => 0x7E,
                    _ => 0x00,
                };
            }
            0x130..=0x137 => vt32.alu.write(address, value),
            0x11D => {}
            _ => return,
        }
        if address & 0x01FF == 0x11D {
            self.sync_vt32_chr();
        }
    }

    /// The VT32's own reads (`APU_VT32::IntRead`, `mapper296.cpp`'s `read4`); `None` for the
    /// others.
    fn read_vt32(&self, address: u16) -> Option<u8> {
        let vt32 = self.vt32.as_deref()?;
        Some(match address & 0x0FFF {
            // `mapper296.cpp` `read4`: the switches, 3 when the table does not list the game.
            0x12D => self.switches.map_or(3, |word| word.to_le_bytes()[0]),
            0x119 => 0,
            _ => return vt32.alu.read(address),
        })
    }

    /// `extcl_cpu_wr_mem_OneBus`'s `$4100-$41FF`.
    fn write_cpu(&mut self, address: u16, value: u8) {
        self.cpu[usize::from(address & 0xFF)] = value;
        if let Some(board) = self.vt4ffx.as_deref_mut() {
            match address & 0x01FF {
                0x10B => {
                    board.shift = 0;
                    board.count = 0;
                    board.mmc1[0] = 0x0C;
                }
                0x139 if !board.serial.is_empty() => {
                    board.set_pins(value & 0x04 != 0, value & 0x02 != 0, value & 0x08 != 0);
                }
                _ => {}
            }
        }
        if self.vt32.is_some() {
            self.write_vt32_register(address, value);
        }
        if let Some(alu) = self.alu369.as_deref_mut() {
            alu.write(address, value);
        }
        // NintendulatorNRS `h_OneBus.cpp` `writeAPU`: `$4101` only sets the reload value (stored
        // above); puNES reloaded the counter too (NES20DB 7d).
        match address & 0x01FF {
            0x102 => self.irq_counter = 0,
            0x103 => {
                self.irq_enabled = false;
                self.irq_pending = false;
            }
            0x104 => self.irq_enabled = true,
            // NintendulatorNRS `APU_OneBus::IntWrite`: the encryption switches.
            // The VT369's own (`APU_VT369::IntWrite`): D6 on 10/12/14, D1 on 11.
            0x11C if self.encrypts() && self.vt369.is_some() => match self.submapper {
                10 | 12 | 14 => self.scramble = value & 0x40 != 0,
                11 => self.scramble = value & 0x02 != 0,
                _ => {}
            },
            0x11C if self.encrypts() => match self.submapper {
                12 | 14 => self.scramble = value & 0x40 != 0,
                10 => self.scramble = value & 0x02 != 0,
                _ => {}
            },
            0x169 if self.encrypts() && matches!(self.submapper, 13 | 15) => {
                self.scramble = value & 0x01 == 0;
            }
            _ => {}
        }
    }

    /// `extcl_cpu_wr_mem_OneBus`'s `$8000-$FFFF`: the MMC3 aliases, unless `$410B` D3 turns them
    /// off.
    fn write_mmc3(&mut self, address: u16, value: u8) {
        if self.cpu[0x0B] & 0x08 != 0 {
            return;
        }
        match address & 0xE001 {
            0x8000 => self.write_cpu(0x4105, value & !0x20),
            0x8001 => match self.cpu[0x05] & 0x07 {
                reg @ (0 | 1) => self.write_ppu(0x2016 + u16::from(reg), value),
                reg @ 2..=5 => self.write_ppu(0x2010 + u16::from(reg), value),
                reg => self.write_cpu(0x4101 + u16::from(reg), value),
            },
            0xA000 => self.write_cpu(0x4106, value & 0x01),
            0xC000 => self.write_cpu(0x4101, value),
            0xC001 => self.write_cpu(0x4102, value),
            0xE000 => self.write_cpu(0x4103, value),
            // Lot 10j: NintendulatorNRS `h_OneBus.cpp` `writeMMC3` has no case 3: `$A001`
            // (the MMC3's WRAM enable) reaches nothing. Falling into `$E001` here armed the line
            // counter with a reload of 0 in every VT03 game that enables its WRAM, an IRQ a
            // line before the game had set its handler up (Pa-Pa Zuma, Experiment).
            0xA001 => {}
            _ => self.write_cpu(0x4104, value),
        }
    }

    /// `extcl_wr_apu_OneBus`: the PCM channel's registers while `$4030` D4 is set; the `$4015`
    /// value the APU sees loses D4 then, so its own DMC stays off.
    pub(crate) fn snoop_apu_write(&mut self, address: u16, value: u8) -> u8 {
        if address > 0x403F {
            return value;
        }
        if let Some(pcm) = self.vt32_pcm.as_deref_mut() {
            pcm.write(address & 0x3F, value);
        }
        self.apu[usize::from(address & 0x3F)] = value;
        if self.apu[0x30] & 0x10 == 0 {
            return value;
        }
        match address & 0x3F {
            0x12 => self.pcm_address = i16::from(value) << 6,
            0x13 => self.pcm_size = (i16::from(value) << 4) + 1,
            0x15 => {
                self.pcm_enable = value & 0x10 != 0;
                self.pcm_irq = 0;
                if self.pcm_enable {
                    self.pcm_latch = self.pcm_clock;
                }
                return value & 0xEF;
            }
            _ => {}
        }
        value
    }

    /// `extcl_rd_apu_OneBus`: `$4015` D7 is the PCM IRQ while `$4030` D4 is set.
    pub(crate) const fn apu_status(&self, status: u8) -> u8 {
        if self.apu[0x30] & 0x10 != 0 {
            (status & 0x7F) | self.pcm_irq
        } else {
            status
        }
    }

    /// `extcl_cpu_rd_mem_OneBus`: `$4100-$4FFF`, `None` for the open bus puNES reads there.
    pub(crate) fn read(&self, address: u16) -> Option<u8> {
        if let Some(value) = self.read_vt32(address) {
            return Some(value);
        }
        if let Some(value) = self.alu369.as_deref().and_then(|alu| alu.read(address)) {
            return Some(value);
        }
        if (0x4800..=0x4FFF).contains(&address) {
            if let Some(sound) = self.vt369.as_deref() {
                return Some(sound.read(address));
            }
        }
        // `mapper270.cpp`: `$412C` reads the DIP switches (all off for an unlisted game).
        if self.mapper == 270 && address & 0x0FFF == 0x12C {
            return Some(self.switches.unwrap_or(0).to_le_bytes()[0]);
        }
        // `mapper419.cpp` `readADPCM`: `$410F` D5 not READY, D4 not ACK; D0-D3 the expansion
        // port's IOP2 when `$410D` makes it an input (nothing is plugged there, so 0), else `$0F`
        // (`OneBus.cpp`).
        if let Some(adpcm) = self.adpcm.as_deref() {
            if address & 0x0FFF == 0x10F {
                let iop2 = if self.cpu[0x0D] & 0x30 == 0x20 { 0 } else { 0x0F };
                return Some(
                    iop2 | if adpcm.ready() { 0 } else { 0x20 } | if adpcm.ack() { 0 } else { 0x10 },
                );
            }
        }
        // `mapper408.cpp` `read4`: `$4139` the GPIO data, D3 the serial ROM's output while
        // `$4138` makes it an input.
        if let Some(board) = self.vt4ffx.as_deref() {
            if !board.serial.is_empty() && address & 0x0FFF == 0x139 {
                let value = self.cpu[0x39] & !0x01;
                return Some(if self.cpu[0x38] & 0x08 == 0 {
                    (value & !0x08) | if board.output { 0x08 } else { 0 }
                } else {
                    value
                });
            }
        }
        // `mapper423.cpp`'s `interceptGPIORead`, for the DGUN-2561.
        if self.mapper == 423 && address & 0x0FFF == 0x153 {
            return Some(0x80);
        }
        match address & 0x0FFF {
            0x140..=0x15B | 0x15D..=0x15F => Some(0xFF),
            0x15C => Some(0x10),
            0x18A | 0x1B7 => Some(0x04),
            0x1B9 => Some(0x80),
            _ if address <= 0x410D || (0x4160..0x4800).contains(&address) => {
                Some(self.cpu[usize::from(address & 0xFF)])
            }
            _ => None,
        }
    }

    /// `extcl_cpu_every_cycle_OneBus`: one PCM byte every `clock` cycles, from the CPU address
    /// `address | (($4030 ^ 3) << 14)`, until the size runs out and the IRQ rises. The byte's
    /// upper seven bits go to the APU's `$4011`.
    pub(crate) fn step_pcm(&mut self, memory: &CartridgeMemory, prg: impl Fn(u16) -> u8) {
        if !self.pcm_enable {
            return;
        }
        self.pcm_latch -= 1;
        if self.pcm_latch > 0 {
            return;
        }
        self.pcm_latch += self.pcm_clock;
        self.pcm_size -= 1;
        if self.pcm_size < 0 {
            self.pcm_irq = 0x80;
            self.pcm_enable = false;
            return;
        }
        let address = u16::from_le_bytes(self.pcm_address.to_le_bytes())
            | (u16::from((self.apu[0x30] ^ 0x03) & 0x03) << 14);
        // Below the work RAM the console's own memory would answer, which the board cannot
        // read; that reads 0 here (J37).
        let byte = if address >= 0x8000 {
            prg(address)
        } else if address >= 0x6000 {
            let ram = memory.prg_ram();
            if ram.is_empty() {
                0
            } else {
                ram[usize::from(address & 0x1FFF) % ram.len()]
            }
        } else {
            0
        };
        self.dac = Some(byte >> 1);
        self.pcm_address = (self.pcm_address + 1) & 0x7FFF;
    }

    /// Recomputes [`OneBus::windows`] and [`OneBus::planes`].
    pub(crate) fn refresh_chr(&mut self) {
        let (windows, planes) = self.chr_windows(self.data_len);
        self.windows = windows;
        self.planes = planes;
    }

    pub(crate) fn take_dac(&mut self) -> Option<u8> {
        self.dac.take()
    }

    /// Whether the PCM channel's IRQ is up.
    pub(crate) const fn pcm_irq(&self) -> bool {
        self.pcm_irq != 0
    }

    /// `irq_tick_OneBus`: the MMC3's counter, without its reload flag.
    pub(crate) fn clock_irq(&mut self) {
        self.irq_counter = if self.irq_counter == 0 {
            self.cpu[0x01]
        } else {
            self.irq_counter - 1
        };
        // NintendulatorNRS `clockScanlineCounter`: the line rises only while the PPU renders
        // (an A12 rise from a `$2007` access with rendering off still counts).
        if self.irq_counter == 0 && self.irq_enabled && self.ppu_rendering {
            self.irq_pending = true;
        }
    }

    /// NintendulatorNRS `h_OneBus.cpp` `ppuCycle` (NES20DB step 7b): with `$410B` D7 (TSYNEN,
    /// not on 408) or `$2010` D1 (BK16EN) the counter counts lines at dot 256, not A12's rises.
    pub(crate) const fn counts_lines(&self) -> bool {
        (self.cpu[0x0B] & 0x80 != 0 && self.mapper != 408) || self.ppu[0x10] & 0x02 != 0
    }

    /// `clockScanlineCounter`: a line of the dot-256 mode; the IRQ waits for rendering.
    /// The PPU's rendering state at a line's dot 256 (NES20DB step 7d).
    pub(crate) fn note_rendering(&mut self, rendering: bool) {
        self.ppu_rendering = rendering;
    }

    pub(crate) fn clock_line(&mut self, rendering: bool) {
        self.irq_counter = if self.irq_counter == 0 {
            self.cpu[0x01]
        } else {
            self.irq_counter - 1
        };
        if self.irq_counter == 0 && self.irq_enabled && rendering {
            self.irq_pending = true;
        }
    }

    /// `mirroring_fix_OneBus_base`.
    pub(crate) fn mirroring(&self) -> NametableMirroring {
        let mmc1 = match (self.vt32.as_deref(), self.vt4ffx.as_deref()) {
            (Some(vt32), _) if self.vt32_mode() == MODE_MMC1 => Some(vt32.mmc1[0]),
            (_, Some(board)) if self.mode_408() == MODE_MMC1 => Some(board.mmc1[0]),
            _ => None,
        };
        if let Some(control) = mmc1 {
            // `MMC1::syncMirror`.
            return match control & 0x03 {
                0 => NametableMirroring::SingleScreenA,
                1 => NametableMirroring::SingleScreenB,
                2 => NametableMirroring::Vertical,
                _ => NametableMirroring::Horizontal,
            };
        }
        if self.cpu[0x06] & 0x01 != 0 {
            NametableMirroring::Horizontal
        } else {
            NametableMirroring::Vertical
        }
    }

    /// The `mmask`/`mblock` pair the board applies to the PRG and CHR banks
    /// (`extcl_after_mapper_init_256`/`_436`): `(prg mask, prg block, chr mask, chr block)`.
    fn outer(&self) -> (u16, u16, u32, u32) {
        let c = &self.cpu;
        if matches!(self.mapper, 256 | 419 | 426 | 427) {
            return (0x0FFF, 0, 0x7FFF, 0);
        }
        if self.mapper == 496 {
            // `mapper496.cpp` `sync`: `$4142` picks the 2 MiB of PRG and 16 MiB of CHR.
            let select = u16::from(c[0x42]);
            return (0x07FF, (select << 11) & 0xF800, 0x3FFF, u32::from(c[0x42]) << 14);
        }
        if self.mapper == 408 {
            // `mapper408.cpp` `sync`: the bank select, 2 MiB of PRG and 16 MiB of CHR apart.
            let select = self.bank_select_408();
            return (
                0x07FF,
                (u16::from(select) << 11) & 0xF800,
                0x3FFF,
                (u32::from(select) << 14) & 0x1_C000,
            );
        }
        if self.mapper == 270 {
            // NintendulatorNRS `mapper270.cpp` `sync`: `$412C` picks the 2 MiB half and quarter,
            // by submapper.
            let r = c[0x2C];
            let half = |bit: u8| if r & bit != 0 { 0x0800 } else { 0 };
            let or = match self.submapper {
                1 => half(0x02),
                2 => half(0x02) | if r & 0x01 != 0 { 0x1000 } else { 0 },
                3 => half(0x04),
                _ => half(0x06) | if r & 0x01 != 0 { 0x1000 } else { 0 },
            };
            return (0x07FF, or, 0x3FFF, u32::from(or) << 3);
        }
        // NintendulatorNRS `mapper423.cpp`, `mapper424.cpp`, `mapper425.cpp`: one outer register,
        // `<< 12` for the PRG's 8 KiB banks and `<< 15` for the CHR's 1 KiB pages.
        let outer_register = match self.mapper {
            423 => Some(c[0x50]),
            424 => Some(c[0x1E]),
            425 => Some(c[0xE6]),
            _ => None,
        };
        if let Some(value) = outer_register {
            let value = u32::from(value);
            return (
                0x0FFF,
                u16::try_from((value << 12) & 0xF000).unwrap_or(0),
                0x7FFF,
                value << 15,
            );
        }
        if self.mapper == 296 {
            // NintendulatorNRS `mapper296.cpp` `sync`: `$412C` D0-D1 and `$412E` D0.
            let (a, b) = (u32::from(c[0x2C]), u32::from(c[0x2E]));
            let prg = ((a << 12) & 0x1000) | ((a << 11) & 0x2000) | ((b << 14) & 0x4000);
            let chr = ((a << 14) & 0x8000) | ((a << 13) & 0x1_0000) | ((b << 17) & 0x2_0000);
            return (0x0FFF, u16::try_from(prg).unwrap_or(0), 0x7FFF, chr);
        }
        if self.submapper == 1 {
            // NintendulatorNRS `mapper436.cpp`: the second half with `$411C` D0 set and D2
            // clear (lot NES20DB step 6; puNES tested `$410F` D2 and the other way round).
            let second = c[0x1C] & 0x01 != 0 && c[0x1C] & 0x04 == 0;
            (
                0xF7FF,
                if second { 0x0800 } else { 0 },
                0xBFFF,
                if second { 0x4000 } else { 0 },
            )
        } else {
            (
                0xF3FF,
                (u16::from(c[0x00] & 0x40) << 5) | (u16::from(c[0x0F] & 0x20) << 5),
                0x9FFF,
                (u32::from(c[0x00] & 0x04) << 12) | (u32::from(c[0x0F] & 0x20) << 8),
            )
        }
    }

    /// NintendulatorNRS `h_OneBus.cpp` `syncPRG` (lot NES20DB step 7d): on the VT369 `$411C` D6
    /// puts the PRG ROM's 8 KiB bank `$4112` at `$6000-$7FFF` instead of the work RAM.
    pub(crate) fn rom_bank_6000(&self) -> Option<u16> {
        let c = &self.cpu;
        if self.vt369.is_none() || c[0x1C] & 0x40 == 0 {
            return None;
        }
        let (outer_mask, outer_block, _, _) = self.outer();
        let mode = c[0x0B] & 0x07;
        let inner = u16::from(if mode == 0x07 { 0xFFu8 } else { 0x3F >> mode });
        let block = (u16::from(c[0x00] & 0xF0) << 4) | (u16::from(c[0x0A]) & !inner);
        Some(
            outer_block
                | (((block | (u16::from(c[0x12]) & inner)).wrapping_add(self.relative_8k()))
                    & outer_mask),
        )
    }

    /// `prg_fix_8k_OneBus_base`: the four 8 KiB PRG banks of `$8000-$FFFF`.
    pub(crate) fn prg_banks(&self) -> [u16; 4] {
        let c = &self.cpu;
        let (outer_mask, outer_block, _, _) = self.outer();
        let mode = c[0x0B] & 0x07;
        let inner = u16::from(if mode == 0x07 { 0xFFu8 } else { 0x3F >> mode });
        let block = (u16::from(c[0x00] & 0xF0) << 4) | (u16::from(c[0x0A]) & !inner);
        let relative = self.relative_8k();
        let bank = |value: u8| {
            outer_block
                | (((block | (u16::from(value) & inner)).wrapping_add(relative)) & outer_mask)
        };
        let pair = if let Some(vt32) = self.vt32.as_deref() {
            // `syncPRG16`: MMC1's or UNROM's 16 KiB banks, as two 8 KiB halves each.
            match self.vt32_mode() {
                MODE_MMC1 => Some(vt32.mmc1_prg()),
                MODE_UNROM => Some([vt32.latch, 0xFF]),
                _ => None,
            }
        } else if let Some(board) = self.vt4ffx.as_deref() {
            // `mapper408.cpp`: MMC1's 16 KiB banks, its register 3 whole.
            let bank = board.mmc1[3];
            (self.mode_408() == MODE_MMC1).then(|| match (board.mmc1[0] >> 2) & 0x03 {
                0 | 1 => [bank & !1, bank | 1],
                2 => [0, bank],
                _ => [bank, 0xFF],
            })
        } else {
            None
        };
        if let Some([low, high]) = pair {
            let half = |bank: u8, odd: u8| bank.wrapping_shl(1) | odd;
            return [
                bank(half(low, 0)),
                bank(half(low, 1)),
                bank(half(high, 0)),
                bank(half(high, 1)),
            ];
        }
        let third = if c[0x0B] & 0x40 != 0 { c[0x09] } else { 0xFE };
        let mut banks = [bank(c[0x07]), bank(c[0x08]), bank(third), bank(0xFF)];
        // `$4105` D6 swaps `$8000` and `$C000`.
        if c[0x05] & 0x40 != 0 {
            banks.swap(0, 2);
        }
        banks
    }

    /// `chr_fix_OneBus_base`/`chr_swap_OneBus_base`: the byte offset of each 1 KiB CHR window in
    /// the CHR data, and whether those offsets are in the de-interleaved low planes (`Some(16)`
    /// for `low16`, `Some(4)` for `low`) of the 4 bpp modes, `None` for the data itself.
    fn chr_windows(&self, data_len: usize) -> ([usize; 8], Option<u8>) {
        let (c, p) = (&self.cpu, &self.ppu);
        let (_, _, mut outer_mask, mut outer_block) = self.outer();
        let v16 = p[0x10] & 0x40 != 0 || c[0x2B] == 0x61;
        let four_bpp = p[0x10] & 0x06 != 0;
        let extended = p[0x10] & 0x18 != 0;
        let mask = CHR_MASK[usize::from(p[0x1A] & 0x07)];
        let mut block = u32::from(p[0x1A] & 0xF8) & !u32::from(mask);
        let mut chr_mask = data_len.next_power_of_two().max(1) - 1;
        if four_bpp {
            chr_mask >>= 1;
            outer_mask >>= 1;
            outer_block >>= 1;
        }
        let eva = if extended {
            u32::from(p[0x18] & 0x07)
        } else {
            block |= u32::from(p[0x18] & 0x70) << 4;
            0
        };
        let outer = u32::from(c[0x00] & 0x0F) << 11;
        let point = |input: u8| {
            let bank = outer_block
                | ((block | (u32::from(input) & u32::from(mask)) | eva | outer) & outer_mask);
            (usize::try_from(bank).unwrap_or(0) << 10) & chr_mask
        };
        let swap = usize::from((c[0x05] & 0x80) >> 5);
        let mut windows = [0; 8];
        for (slot, input) in [
            p[0x16] & 0xFE,
            p[0x16] | 0x01,
            p[0x17] & 0xFE,
            p[0x17] | 0x01,
            p[0x12],
            p[0x13],
            p[0x14],
            p[0x15],
        ]
        .into_iter()
        .enumerate()
        {
            windows[slot ^ swap] = point(input);
        }
        let planes = four_bpp.then_some(if v16 { 16 } else { 4 });
        (windows, planes)
    }

    /// A CHR byte: `windows[address >> 10] + (address & $3FF)` in the data, or in its low planes
    /// (`low`: the bytes with A4 clear; `low16`: the even bytes) in the 4 bpp modes.
    pub(crate) fn chr_byte(
        data: &[u8],
        windows: &[usize; 8],
        planes: Option<u8>,
        address: u16,
    ) -> u8 {
        if data.is_empty() {
            return 0;
        }
        let offset = windows[usize::from(address >> 10) & 0x07] + usize::from(address & 0x03FF);
        let offset = match planes {
            Some(16) => offset << 1,
            Some(_) => (offset & 0x0F) | ((offset & !0x0F) << 1),
            None => offset,
        };
        data[offset % data.len()]
    }

    pub(crate) fn save_state(&self, writer: &mut StateWriter) {
        writer.write_raw(&self.cpu);
        writer.write_raw(&self.ppu);
        writer.write_raw(&self.apu);
        for value in [
            self.pcm_address,
            self.pcm_size,
            self.pcm_latch,
            self.pcm_clock,
        ] {
            writer.write_u16(u16::from_le_bytes(value.to_le_bytes()));
        }
        writer.write_bool(self.pcm_enable);
        writer.write_u8(self.pcm_irq);
        writer.write_u8(self.irq_counter);
        writer.write_bool(self.irq_enabled);
        writer.write_bool(self.irq_pending);
        writer.write_bool(self.ppu_rendering);
        if self.encrypts() {
            writer.write_bool(self.scramble);
        }
        if let Some(vt32) = self.vt32.as_deref() {
            vt32.save(writer);
        }
        if let Some(pcm) = self.vt32_pcm.as_deref() {
            pcm.save(writer);
        }
        if let Some(sound) = self.vt369.as_deref() {
            sound.save(writer);
        }
        if let Some(alu) = self.alu369.as_deref() {
            alu.save(writer);
        }
        if let Some(gpio) = self.gpio.as_deref() {
            gpio.save(writer);
        }
        if let Some(adpcm) = self.adpcm.as_deref() {
            adpcm.save(writer);
        }
        if self.mapper == 270 {
            writer.write_u8(self.reg_4242);
        }
        if let Some(board) = self.vt4ffx.as_deref() {
            board.save(writer);
        }
        if let Some(ram) = self.chr_ram.as_deref() {
            writer.write_raw(ram);
        }
        if let Some(prg) = self.prg_407.as_deref() {
            // The banks `$80-$87`: the one part the game writes.
            writer.write_raw(&prg[0x10_0000..0x11_0000]);
        }
    }

    pub(crate) fn load_state(&mut self, reader: &mut StateReader) -> Result<(), InvalidState> {
        reader.read_into(&mut self.cpu)?;
        reader.read_into(&mut self.ppu)?;
        reader.read_into(&mut self.apu)?;
        for value in [
            &mut self.pcm_address,
            &mut self.pcm_size,
            &mut self.pcm_latch,
            &mut self.pcm_clock,
        ] {
            *value = i16::from_le_bytes(reader.read_u16()?.to_le_bytes());
        }
        self.pcm_enable = reader.read_bool()?;
        self.pcm_irq = reader.read_u8()?;
        self.irq_counter = reader.read_u8()?;
        self.irq_enabled = reader.read_bool()?;
        self.irq_pending = reader.read_bool()?;
        self.ppu_rendering = reader.read_bool()?;
        if self.encrypts() {
            self.scramble = reader.read_bool()?;
        }
        if let Some(vt32) = self.vt32.as_deref_mut() {
            vt32.load(reader)?;
        }
        if let Some(pcm) = self.vt32_pcm.as_deref_mut() {
            pcm.load(reader)?;
        }
        if let Some(sound) = self.vt369.as_deref_mut() {
            sound.load(reader)?;
        }
        if let Some(alu) = self.alu369.as_deref_mut() {
            alu.load(reader)?;
        }
        if let Some(gpio) = self.gpio.as_deref_mut() {
            gpio.load(reader)?;
        }
        if let Some(adpcm) = self.adpcm.as_deref_mut() {
            adpcm.load(reader)?;
        }
        if self.mapper == 270 {
            self.reg_4242 = reader.read_u8()?;
        }
        if let Some(board) = self.vt4ffx.as_deref_mut() {
            board.load(reader)?;
        }
        if let Some(ram) = self.chr_ram.as_deref_mut() {
            reader.read_into(ram)?;
        }
        if let Some(prg) = self.prg_407.as_deref_mut() {
            reader.read_into(&mut prg[0x10_0000..0x11_0000])?;
        }
        self.dac = None;
        Ok(())
    }
}
