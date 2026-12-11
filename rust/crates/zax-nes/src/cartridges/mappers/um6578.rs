//! NES 2.0 mapper 405, UMC's UM6578 (lot UM6578, `docs/progress/UM6578.md`): the cartridge side
//! of a Famicom on one chip. The chip's own PPU, CPU RAM and DMA live in the PPU and the bus,
//! behind [`BoardKind::UM6578`](crate::cartridges::BoardKind::UM6578); this board holds what
//! NintendulatorNRS puts in its mapper (`src-mappers/src/Hardware/h_UM6578.cpp`, GPL-2, read,
//! not copied):
//!
//! * `$4040-$4047`: eight 4 KiB PRG-ROM banks for `$8000-$FFFF`, readable back, bank `n` at
//!   power-on;
//! * `$4027`: the PCM DAC, readable back;
//! * `$4032` the IRQ mask (a write also clears the masked status bits), `$4033` the status,
//!   `$4034` the timer control (D7 enable, D6 repeat, D5 clock by scanline, D0-D3 prescaler),
//!   `$4035` the timer latch, `$4036` the timer value; the timer counts CPU cycles, or lines at
//!   dot 330 when D5 is set;
//! * `$4023` and `$4026`, two latches the input devices of step 4 read;
//! * `$5000-$57FF`: 2 KiB of extra RAM (`$5800-$5FFF` reads `$FF`), the chip's and not the
//!   cartridge's, kept here because it decodes like a board register;
//! * 32 KiB of CHR-RAM, seen by the chip's PPU at `$8000-$FFFF` of its 16-bit space.
//!
//! Mapper 602 is Subor's SB-2000 computer (lot SB2000, `mapper602.cpp`): the same chip with 512
//! KiB of DRAM behind the ROM (a PRG bank with D7 set, read and written), a CHR bank register at
//! `$4300` (the PPU's 32 KiB window moves by 32 KiB), a floppy controller at `$4200-$4207`
//! (`fdc.rs`, IRQ `$4033` D3) and an LPC10 speech chip at `$4302`.
//!
//! Mappers 600 and 601 are the same chip with one more PRG line, A20 (`mapper600.cpp`,
//! `mapper601.cpp`): 600 takes it from `$4016` D1, 601 from `$4026` D7; the DMA's ROM page
//! follows the same line (`APU_UM6578::IntWrite`, page bit 5).
use super::fdc::Fdc;
use super::um6578_ps2::{Ps2Port, Um6578Ps2};
use super::{Eeprom24C0X, EepromKind, Mapper};
use crate::cartridges::CartridgeMemory;
use crate::state::{InvalidState, StateReader, StateWriter};

/// The timer's bit of the IRQ status (`UM6578_IRQ_TIMER`).
const IRQ_TIMER: u8 = 0x80;

/// The board's CHR-RAM, the PPU's `$8000-$FFFF`.
pub const CHR_RAM_SIZE: usize = 0x8000;

/// Size of the chip's extra RAM at `$5000-$57FF`.
const EXTRA_RAM_SIZE: usize = 0x0800;

/// Mapper 405.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Um6578 {
    /// 405, 600 or 601.
    mapper: u16,
    prg: [u8; 8],
    pcm: u8,
    irq_mask: u8,
    irq_status: u8,
    timer_control: u8,
    timer_latch: u8,
    timer_value: u8,
    prescaler: u8,
    reg4016: u8,
    reg4023: u8,
    reg4026: u8,
    extra_ram: Box<[u8; EXTRA_RAM_SIZE]>,
    /// City Patrolman's gun is plugged: `$4026` reads D4 low (`mapper405.cpp`). The host's
    /// choice, outside the savestate.
    city_patrolman: bool,
    /// The 24C02 of the Bandai pad game (`mapper405.cpp`: 256 bytes of NVRAM in the header),
    /// its bytes in the PRG-RAM, which is then no work RAM at `$6000`.
    eeprom: Option<Eeprom24C0X>,
    /// The frame's pad, for the Bandai pad's remap on `$4026` (with the EEPROM's game).
    pad: u8,
    /// The PS/2 mouse, or the PS/2 keyboard and serial mouse (`um6578_ps2`), when plugged.
    ps2: Option<Box<Ps2Port>>,
    /// The SB-2000's machine (mapper 602): its DRAM, CHR bank and floppy controller.
    sb2000: Option<Box<Sb2000>>,
}

/// The SB-2000's own hardware beside the chip (lot SB2000).
#[derive(Debug, Clone, PartialEq, Eq)]
struct Sb2000 {
    dram: Vec<u8>,
    chr: u8,
    fdc: Fdc,
    /// The LPC-10 speech chip at `$4302` (`lpcSubor`, NES20DB lot 8).
    lpc: super::lpc10::Lpc10,
}

/// The SB-2000's DRAM.
const SB2000_DRAM: usize = 0x8_0000;

/// The floppy controller's IRQ bit of `$4033`.
const IRQ_FDC: u8 = 0x08;

impl Um6578 {
    pub(crate) fn new(memory: &CartridgeMemory, mapper: i32) -> Self {
        let mut board = Self {
            mapper: u16::try_from(mapper).unwrap_or(405),
            prg: [0; 8],
            pcm: 0,
            irq_mask: 0,
            irq_status: 0,
            timer_control: 0,
            timer_latch: 0,
            timer_value: 0,
            prescaler: 0,
            reg4016: 0,
            reg4023: 0,
            reg4026: 0,
            extra_ram: Box::new([0; EXTRA_RAM_SIZE]),
            city_patrolman: false,
            eeprom: (memory.prg_ram().len() == EepromKind::X24C02.size())
                .then(|| Eeprom24C0X::new_driving_on_fall(EepromKind::X24C02)),
            pad: 0,
            ps2: None,
            sb2000: (mapper == 602).then(|| {
                Box::new(Sb2000 {
                    dram: vec![0; SB2000_DRAM],
                    chr: 0,
                    fdc: Fdc::new(),
                    lpc: super::lpc10::Lpc10::new(super::lpc10::Variant::Subor, 800_000, 1_789_773),
                })
            }),
        };
        board.power_registers();
        board
    }

    /// `reset` in `h_UM6578.cpp`.
    fn power_registers(&mut self) {
        for (bank, slot) in (0u8..).zip(self.prg.iter_mut()) {
            *slot = bank;
        }
        self.pcm = 0;
        self.irq_mask = 0xFF;
        self.irq_status = 0;
        self.timer_control = 0;
        self.timer_latch = 0;
        self.timer_value = 0;
        self.prescaler = 0;
        self.reg4016 = 0;
        self.reg4023 = 0;
        self.reg4026 = 0x80;
    }

    /// One clock of the timer (`clockTimer`): the prescaler divides by `control & $0F` + 1,
    /// then the value counts to the latch and wraps, raising the IRQ when enabled; without D6
    /// (repeat) the enable drops at the first wrap.
    fn clock_timer(&mut self) {
        self.prescaler = self.prescaler.wrapping_add(1);
        if self.prescaler < (self.timer_control & 0x0F) + 1 {
            return;
        }
        self.prescaler = 0;
        self.timer_value = self.timer_value.wrapping_add(1);
        if u16::from(self.timer_value) < u16::from(self.timer_latch) + 1 {
            return;
        }
        self.timer_value = 0;
        if self.timer_control & 0x80 != 0 {
            self.irq_status |= IRQ_TIMER;
        }
        if self.timer_control & 0x40 == 0 {
            self.timer_control &= !0x80;
        }
    }

    /// The line clock of the timer, at dot 330 of every line (`ppuCycle`), when `$4034` D5
    /// asks for it. The chip's PPU calls this; the 2C02 path never does.
    pub(crate) fn clock_line(&mut self) {
        if self.timer_control & 0x20 != 0 {
            self.clock_timer();
        }
    }

    /// Takes the CPU's write of `$4016`, which also goes to the console's ports.
    pub(crate) fn snoop_4016(&mut self, value: u8) {
        self.reg4016 = value;
    }

    /// PRG line A20 of mappers 600 and 601, as a 4 KiB bank's bit 8.
    const fn outer_bank(&self) -> usize {
        match self.mapper {
            600 => ((self.reg4016 as usize) & 0x02) << 7,
            601 => ((self.reg4026 as usize) & 0x80) << 1,
            _ => 0,
        }
    }

    /// The DMA's ROM page bit 5, which mappers 600 and 601 drive with A20.
    pub(crate) const fn dma_page_high(&self) -> u8 {
        if self.outer_bank() != 0 {
            0x20
        } else {
            0
        }
    }

    /// The DMA's byte at `offset` of the PRG space: the ROM, or on the SB-2000 the DRAM above
    /// 512 KiB (`mapper602.cpp` makes the PRG-ROM 1 MiB, DRAM in its second half, and the DMA
    /// reads `PRGROMData`).
    pub(crate) fn dma_prg_byte(&self, rom: &[u8], offset: usize) -> u8 {
        if let Some(machine) = self.sb2000.as_deref() {
            let space = SB2000_DRAM * 2;
            let offset = offset % space;
            if offset >= SB2000_DRAM {
                return machine.dram[offset - SB2000_DRAM];
            }
        }
        if rom.is_empty() {
            0
        } else {
            rom[offset % rom.len()]
        }
    }

    /// Where the PPU's `$8000-$FFFF` starts in the CHR-RAM: 0, or the SB-2000's bank.
    pub(crate) fn chr_base(&self) -> usize {
        self.sb2000
            .as_deref()
            .map_or(0, |machine| usize::from(machine.chr) * 0x8000)
    }

    /// The SB-2000's floppy controller (lot SB2000), for the host's disks.
    pub(crate) fn fdc_mut(&mut self) -> Option<&mut Fdc> {
        self.sb2000.as_deref_mut().map(|machine| &mut machine.fdc)
    }

    /// The SB-2000's floppy controller.
    pub(crate) fn fdc(&self) -> Option<&Fdc> {
        self.sb2000.as_deref().map(|machine| &machine.fdc)
    }

    /// Plugs the PS/2 devices, or takes them away (lot UM6578).
    pub(crate) fn set_ps2(&mut self, kind: Option<Um6578Ps2>) {
        if kind != self.ps2.as_deref().map(Ps2Port::kind) {
            self.ps2 = kind.map(|kind| Box::new(Ps2Port::new(kind)));
        }
    }

    /// The host's keys for the PS/2 keyboard, set-1 scan codes.
    pub(crate) fn set_ps2_keys(&mut self, keys: [u8; 32]) {
        if let Some(port) = self.ps2.as_deref_mut() {
            port.set_keys(keys);
        }
    }

    /// The host's mouse for the PS/2 or serial mouse: a move and the buttons (D0 left, D1 right).
    pub(crate) fn move_ps2_mouse(&mut self, dx: i32, dy: i32, buttons: u8) {
        if let Some(port) = self.ps2.as_deref_mut() {
            port.move_mouse(dx, dy, buttons);
        }
    }

    /// Plugs City Patrolman's gun (see [`Self::city_patrolman`]).
    pub(crate) fn set_city_patrolman(&mut self, plugged: bool) {
        self.city_patrolman = plugged;
    }

    /// The Bandai Multi Game Player's pad, read through `$4026` when the game sets `$4026` to
    /// `$FF` and `$4016` to `$F9` (Start) or `$FE` (the rest), as NintendulatorNRS remaps the
    /// standard pad (`mapper405.cpp`, `INPUT_BANDAI_GAMEPAD`; FIDELITY-LEADS UM6).
    fn bandai_pad(&self) -> Option<u8> {
        if self.eeprom.is_none() || self.reg4026 != 0xFF {
            return None;
        }
        let pad = self.pad;
        let held = |bit: u8, out: u8| if pad & bit != 0 { out } else { 0 };
        match self.reg4016 {
            0xF9 => Some(held(0x08, 0x04) ^ 0xFF),
            0xFE => Some(
                (held(0x02, 0x04)
                    | held(0x01, 0x08)
                    | held(0x80, 0x10)
                    | held(0x20, 0x20)
                    | held(0x40, 0x40)
                    | held(0x10, 0x80))
                    ^ 0xFF,
            ),
            _ => None,
        }
    }

    fn register(&self, address: u16) -> Option<u8> {
        if let (Some(port), 0x4020 | 0x4022 | 0x4024) = (self.ps2.as_deref(), address) {
            return port.read(address);
        }
        Some(match address {
            0x4023 => self.reg4023,
            0x4026 => {
                if let (Some(eeprom), true) = (&self.eeprom, self.reg4026 & 0x80 == 0) {
                    eeprom.output() & 0x01
                } else if let Some(value) = self.bandai_pad() {
                    value
                } else if let Some(port) = self.ps2.as_deref() {
                    port.read_4026(self.reg4026)
                } else if self.city_patrolman {
                    self.reg4026 & !0x10
                } else {
                    self.reg4026
                }
            }
            0x4027 => self.pcm,
            0x4032 => self.irq_mask,
            0x4033 => self.irq_status,
            0x4034 => self.timer_control,
            0x4035 => self.timer_latch,
            0x4036 => self.timer_value,
            0x4040..=0x4047 => self.prg[usize::from(address & 7)],
            0x5000..=0x57FF => self.extra_ram[usize::from(address & 0x07FF)],
            0x5800..=0x5FFF => 0xFF,
            _ => return None,
        })
    }
}

impl Mapper for Um6578 {
    fn mapper_number(&self) -> i32 {
        i32::from(self.mapper)
    }

    fn save_registers(&self, writer: &mut StateWriter) {
        writer.write_raw(&self.prg);
        writer.write_u8(self.pcm);
        writer.write_u8(self.irq_mask);
        writer.write_u8(self.irq_status);
        writer.write_u8(self.timer_control);
        writer.write_u8(self.timer_latch);
        writer.write_u8(self.timer_value);
        writer.write_u8(self.prescaler);
        writer.write_u8(self.reg4016);
        writer.write_u8(self.reg4023);
        writer.write_u8(self.reg4026);
        writer.write_raw(&self.extra_ram[..]);
        if let Some(eeprom) = &self.eeprom {
            eeprom.save_state(writer);
        }
        match self.ps2.as_deref() {
            None => writer.write_u8(0),
            Some(port) => {
                writer.write_u8(match port.kind() {
                    Um6578Ps2::Mouse => 1,
                    Um6578Ps2::KeyboardAndMouse => 2,
                });
                port.save(writer);
            }
        }
        // The SB-2000's DRAM, CHR bank and controller; the disks are the host's.
        if let Some(machine) = self.sb2000.as_deref() {
            writer.write_raw(&machine.dram);
            writer.write_u8(machine.chr);
            machine.fdc.save(writer);
            machine.lpc.save(writer);
        }
    }

    fn load_registers(&mut self, reader: &mut StateReader) -> Result<(), InvalidState> {
        reader.read_into(&mut self.prg)?;
        self.pcm = reader.read_u8()?;
        self.irq_mask = reader.read_u8()?;
        self.irq_status = reader.read_u8()?;
        self.timer_control = reader.read_u8()?;
        self.timer_latch = reader.read_u8()?;
        self.timer_value = reader.read_u8()?;
        self.prescaler = reader.read_u8()?;
        self.reg4016 = reader.read_u8()?;
        self.reg4023 = reader.read_u8()?;
        self.reg4026 = reader.read_u8()?;
        reader.read_into(&mut self.extra_ram[..])?;
        if let Some(eeprom) = self.eeprom.as_mut() {
            eeprom.load_state(reader)?;
        }
        let kind = match reader.read_u8()? {
            0 => None,
            1 => Some(Um6578Ps2::Mouse),
            2 => Some(Um6578Ps2::KeyboardAndMouse),
            other => {
                return Err(InvalidState::corrupt(format!(
                    "Corrupt savestate: unknown UM6578 PS/2 device {other}."
                )))
            }
        };
        if let Some(kind) = kind {
            let mut port = Ps2Port::new(kind);
            port.load(reader)?;
            // The host's devices stay as they are plugged now.
            if self.ps2.as_deref().map(Ps2Port::kind) == Some(kind) {
                self.ps2 = Some(Box::new(port));
            }
        }
        if let Some(machine) = self.sb2000.as_deref_mut() {
            reader.read_into(&mut machine.dram)?;
            machine.chr = reader.read_u8()?;
            machine.fdc.load(reader)?;
            machine.lpc.load(reader)?;
        }
        Ok(())
    }

    fn reset(&mut self, _memory: &mut CartridgeMemory) {
        self.power_registers();
        if let Some(eeprom) = self.eeprom.as_mut() {
            eeprom.reset();
        }
        if let Some(port) = self.ps2.as_deref_mut() {
            port.reset();
        }
        if let Some(machine) = self.sb2000.as_deref_mut() {
            machine.chr = 0;
            machine.fdc.reset();
            machine.lpc.reset();
        }
    }

    /// The EEPROM's bytes are no work RAM.
    fn prg_ram_enabled(&self) -> bool {
        self.eeprom.is_none()
    }

    fn set_input_word(&mut self, word: u16) {
        self.pad = word.to_le_bytes()[0];
    }

    fn irq_asserted(&self) -> bool {
        self.irq_status & !self.irq_mask != 0
    }

    fn try_read_prg(&self, memory: &CartridgeMemory, address: u16) -> Option<u8> {
        if address < 0x8000 {
            return None;
        }
        let rom = memory.rom().prg_rom();
        if rom.is_empty() {
            return None;
        }
        let bank = usize::from(self.prg[usize::from((address >> 12) & 7)]) | self.outer_bank();
        if let Some(machine) = self.sb2000.as_deref() {
            if bank & 0x80 != 0 {
                let at = (bank & 0x7F) * 0x1000 + usize::from(address & 0x0FFF);
                return machine.dram.get(at).copied();
            }
        }
        rom.get((bank * 0x1000 + usize::from(address & 0x0FFF)) % rom.len())
            .copied()
    }

    fn cpu_read_override(&mut self, memory: &CartridgeMemory, address: u16) -> Option<Option<u8>> {
        if let (Some(machine), 0x4200..=0x4207) = (self.sb2000.as_deref_mut(), address) {
            return Some(Some(machine.fdc.read(address)));
        }
        self.cpu_peek_override(memory, address)
    }

    fn cpu_peek_override(&self, _memory: &CartridgeMemory, address: u16) -> Option<Option<u8>> {
        if let (Some(machine), 0x4200..=0x4207) = (self.sb2000.as_deref(), address) {
            return Some(Some(machine.fdc.peek(address)));
        }
        // `mapper602.cpp` `read4` `$4302`: the LPC chip's finished and ready bits.
        if let (Some(machine), 0x4302) = (self.sb2000.as_deref(), address) {
            let lpc = &machine.lpc;
            return Some(Some(if lpc.finished() {
                0x8F
            } else if lpc.ready() {
                0x80
            } else {
                0
            }));
        }
        (address < 0x6000).then(|| self.register(address))
    }

    fn write_register(&mut self, memory: &mut CartridgeMemory, address: u16, value: u8) {
        match address {
            0x4023 => self.reg4023 = value,
            0x4021 | 0x4022 => {
                if let Some(port) = self.ps2.as_deref_mut() {
                    port.write(address, value);
                }
            }
            0x4026 => {
                if let Some(port) = self.ps2.as_deref_mut() {
                    port.write_4026(self.reg4026, value);
                }
                self.reg4026 = value;
                if let (Some(eeprom), true) = (self.eeprom.as_mut(), value & 0x80 == 0) {
                    eeprom.write(memory.prg_ram_mut(), (value >> 1) & 1, value & 1);
                }
            }
            0x4027 => self.pcm = value,
            0x4032 => {
                self.irq_mask = value;
                self.irq_status &= !self.irq_mask;
            }
            0x4034 => {
                self.timer_control = value;
                if value & 0x80 == 0 {
                    self.irq_status &= !IRQ_TIMER;
                }
            }
            0x4035 => {
                self.timer_latch = value;
                self.timer_value = 0;
                self.irq_status &= !IRQ_TIMER;
            }
            0x4040..=0x4047 => self.prg[usize::from(address & 7)] = value,
            0x5000..=0x57FF => self.extra_ram[usize::from(address & 0x07FF)] = value,
            0x4200..=0x4207 => {
                if let Some(machine) = self.sb2000.as_deref_mut() {
                    machine.fdc.write(address, value);
                }
            }
            0x4300 => {
                if let Some(machine) = self.sb2000.as_deref_mut() {
                    machine.chr = value;
                }
            }
            0x4302 => {
                if let Some(machine) = self.sb2000.as_deref_mut() {
                    machine.lpc.write_bits_lsb(8, value);
                }
            }
            0x8000..=0xFFFF => {
                let bank = usize::from(self.prg[usize::from((address >> 12) & 7)]);
                if let (Some(machine), true) = (self.sb2000.as_deref_mut(), bank & 0x80 != 0) {
                    let at = (bank & 0x7F) * 0x1000 + usize::from(address & 0x0FFF);
                    if let Some(byte) = machine.dram.get_mut(at) {
                        *byte = value;
                    }
                }
            }
            _ => {}
        }
    }

    fn on_cpu_cycle(&mut self, _memory: &mut CartridgeMemory) {
        if let Some(machine) = self.sb2000.as_deref_mut() {
            machine.lpc.run();
            machine.fdc.cycle();
            if machine.fdc.irq() {
                self.irq_status |= IRQ_FDC;
            } else {
                self.irq_status &= !IRQ_FDC;
            }
        }
        if let Some(port) = self.ps2.as_deref_mut() {
            self.irq_status |= port.cycle();
        }
        if self.timer_control & 0x20 == 0 {
            self.clock_timer();
        }
    }

    fn expansion_audio_output(&self) -> Option<i32> {
        // `mapperSound`: `pcm << 7`, an 8-bit DAC; the MMC5's PCM table is the same kind of
        // DAC on the same mixer input (FIDELITY-LEADS UM2: the UM6578's own level is unmeasured).
        let pcm = crate::apu::mixer::MMC5_PCM_TABLE[usize::from(self.pcm)];
        // The SB-2000's voice: the reference's `getAudio * 2` beside `pcm << 7`, kept in that
        // ratio to the DAC's table.
        let voice = self.sb2000.as_deref().map_or(0, |machine| {
            machine.lpc.audio() * 2 * crate::apu::mixer::MMC5_PCM_TABLE[255] / (255 << 7)
        });
        Some(pcm + voice)
    }
}
