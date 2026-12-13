//! UMC's UM6578 on the CPU bus (lot UM6578, `docs/progress/UM6578.md`): the chip's 8 KiB of RAM,
//! its PPU's `$2008` and palette window, and its DMA at `$4048-$404F`. Reached through
//! `BoardKind::UM6578` alone, so no other game's bus holds any of it.
//!
//! NintendulatorNRS 2026-11-06 (`src-main/src/UM6578.cpp`, `APU_UM6578`, GPL-2, read, not
//! copied): the DMA copies `$404E-$404F` + 1 bytes at once from ROM (`$4049` page, source D15
//! set) or the CPU bus to the CPU bus (`$4048` D5) or the PPU's space, when a write leaves
//! `$4048` D7 set; the registers keep their values, and `$4048` reads D7 while the transfer would
//! still run (one or two cycles a byte, D6).
use super::NesBus;
use crate::cartridges::BoardKind;
use crate::state::{InvalidState, StateReader, StateWriter};

/// The RAM above the console's 2 KiB: `$0800-$1FFF`.
const HIGH_RAM: usize = 0x1800;

/// The chip's state on the bus.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Um6578Bus {
    high_ram: Box<[u8; HIGH_RAM]>,
    dma_control: u8,
    dma_page: u8,
    dma_source: u16,
    dma_target: u16,
    dma_length: u16,
    dma_busy_until: i64,
}

impl Um6578Bus {
    pub(crate) fn new() -> Self {
        Self {
            high_ram: Box::new([0; HIGH_RAM]),
            dma_control: 0,
            dma_page: 0,
            dma_source: 0,
            dma_target: 0,
            dma_length: 0,
            dma_busy_until: 0,
        }
    }

    fn reset(&mut self) {
        self.high_ram.fill(0);
        self.dma_control = 0;
        self.dma_page = 0;
        self.dma_source = 0;
        self.dma_target = 0;
        self.dma_length = 0;
        self.dma_busy_until = 0;
    }
}

impl NesBus {
    /// Whether the attached game runs on the UM6578.
    #[must_use]
    pub fn is_um6578(&self) -> bool {
        self.um6578.is_some()
    }

    /// Whether the game's machine has a path of its own that the frame takes whatever its other
    /// choices (the generic path, the Game Genie): the UM6578, the Bit-79 (NES20DB lot 10b).
    #[must_use]
    pub fn has_own_path(&self) -> bool {
        self.is_um6578() || self.is_bit79() || self.answers_cpu_ram()
    }

    /// Whether the cartridge answers the console's RAM addresses now (NES20DB lot 10h), whose
    /// frames then take `CartRamKind`'s path. Never on a VS. System image: VS. *Dr. Mario* is a
    /// mapper-1 game the switch table lists (its cabinet DIPs), and it keeps the generic path,
    /// the one that carries the VS quirks.
    #[must_use]
    pub fn answers_cpu_ram(&self) -> bool {
        #[cfg(feature = "board-cpu-ram")]
        {
            !self.is_vs_image()
                && self
                    .cartridge
                    .as_ref()
                    .is_some_and(crate::cartridges::Cartridge::answers_cpu_ram)
        }
        #[cfg(not(feature = "board-cpu-ram"))]
        false
    }

    /// Whether the cartridge is the Bit-79 computer (NES20DB lot 10b).
    #[must_use]
    pub fn is_bit79(&self) -> bool {
        #[cfg(feature = "board-bit79")]
        {
            self.cartridge
                .as_ref()
                .is_some_and(crate::cartridges::Cartridge::is_bit79)
        }
        #[cfg(not(feature = "board-bit79"))]
        false
    }

    /// The bytes the Bit-79's printer received since the last call; `None` on another game.
    pub fn take_bit79_printer(&mut self) -> Option<Vec<u8>> {
        #[cfg(feature = "board-bit79")]
        {
            self.cartridge.as_mut()?.take_bit79_printer()
        }
        #[cfg(not(feature = "board-bit79"))]
        None
    }

    /// Settles the chip at attach: on for mapper 405, off for every other.
    pub(super) fn attach_um6578(&mut self, on: bool) {
        self.um6578 = on.then(|| Box::new(Um6578Bus::new()));
        self.ppu.set_um6578(on);
    }

    pub(super) fn reset_um6578(&mut self) {
        if let Some(chip) = self.um6578.as_deref_mut() {
            chip.reset();
        }
    }

    /// A CPU read the chip answers; `None` for the addresses it leaves to the console's decode.
    #[inline(never)]
    pub(super) fn read_um6578(&self, address: u16) -> Option<u8> {
        let chip = self.um6578.as_deref()?;
        match address {
            0x0800..=0x1FFF => Some(chip.high_ram[usize::from(address) - 0x0800]),
            0x2008 | 0x2040..=0x207F => self.ppu.um6578_read_register(address),
            0x4048 => Some(
                chip.dma_control
                    | if self.cycles < chip.dma_busy_until {
                        0x80
                    } else {
                        0
                    },
            ),
            0x4049 => Some(chip.dma_page),
            0x404A => Some(chip.dma_source.to_le_bytes()[0]),
            0x404B => Some(chip.dma_source.to_le_bytes()[1]),
            0x404C => Some(chip.dma_target.to_le_bytes()[0]),
            0x404D => Some(chip.dma_target.to_le_bytes()[1]),
            0x404E => Some(chip.dma_length.to_le_bytes()[0]),
            0x404F => Some(chip.dma_length.to_le_bytes()[1]),
            _ => None,
        }
    }

    /// A CPU write the chip takes; `false` for the addresses it leaves to the console's decode
    /// (`$4016` is both: the board latches it for its input devices, then the ports take it).
    #[inline(never)]
    pub(super) fn write_um6578_as<K: BoardKind>(&mut self, address: u16, value: u8) -> bool {
        match address {
            0x2008..=0x3FFF => {
                self.sync_ppu_as::<K>();
                self.ppu.um6578_write_register(address, value);
                return true;
            }
            0x4016 => {
                #[cfg(feature = "board-405")]
                if let Some(cartridge) = self.cartridge.as_mut() {
                    if let Some(board) = K::um6578(cartridge.board_mut()) {
                        board.snoop_4016(value);
                    }
                }
                return false;
            }
            _ => {}
        }
        let Some(chip) = self.um6578.as_deref_mut() else {
            return false;
        };
        match address {
            0x0800..=0x1FFF => chip.high_ram[usize::from(address) - 0x0800] = value,
            0x4048 => chip.dma_control = value,
            0x4049 => chip.dma_page = (chip.dma_page & !0x1F) | (value & 0x1F),
            0x404A => chip.dma_source = (chip.dma_source & 0xFF00) | u16::from(value),
            0x404B => chip.dma_source = (chip.dma_source & 0x00FF) | (u16::from(value) << 8),
            0x404C => chip.dma_target = (chip.dma_target & 0xFF00) | u16::from(value),
            0x404D => chip.dma_target = (chip.dma_target & 0x00FF) | (u16::from(value) << 8),
            0x404E => chip.dma_length = (chip.dma_length & 0xFF00) | u16::from(value),
            0x404F => {
                chip.dma_length = (chip.dma_length & 0x00FF) | ((u16::from(value) << 8) & 0x7F00);
            }
            _ => return false,
        }
        if (0x4048..=0x404F).contains(&address) && chip.dma_control & 0x80 != 0 {
            // Cleared first: a transfer that writes the chip's own registers does not start
            // another (`APU_UM6578::IntWrite`, NT6578V7).
            chip.dma_control &= !0x80;
            self.run_um6578_dma::<K>();
        }
        true
    }

    fn run_um6578_dma<K: BoardKind>(&mut self) {
        #[cfg(feature = "board-405")]
        let high = self
            .cartridge
            .as_mut()
            .and_then(|cartridge| K::um6578(cartridge.board_mut()))
            .map_or(0, |board| board.dma_page_high());
        #[cfg(not(feature = "board-405"))]
        let high = 0;
        let Some(chip) = self.um6578.as_deref() else {
            return;
        };
        let (control, page, mut source, mut target, length) = (
            chip.dma_control,
            (chip.dma_page & 0x1F) | high,
            chip.dma_source,
            chip.dma_target,
            chip.dma_length,
        );
        let per_byte: i64 = if control & 0x40 != 0 { 1 } else { 2 };
        for _ in 0..=length {
            let byte = if source & 0x8000 != 0 {
                let offset = usize::from(source & 0x7FFF) | (usize::from(page) << 15);
                self.cartridge
                    .as_ref()
                    .map_or(0, |cartridge| cartridge.um6578_dma_prg_byte(offset))
            } else {
                self.read_internal_body_as::<K>(source)
            };
            if control & 0x20 != 0 {
                self.write_internal_as::<K>(target, byte);
            } else {
                self.sync_ppu_as::<K>();
                self.ppu
                    .um6578_write_memory(target, byte, self.cartridge.as_mut());
            }
            source = source.wrapping_add(1);
            target = target.wrapping_add(1);
        }
        let busy = (i64::from(length) + 1) * per_byte;
        let cycles = self.cycles;
        if let Some(chip) = self.um6578.as_deref_mut() {
            chip.dma_busy_until = cycles + busy;
        }
    }

    pub(super) fn save_um6578(&self, writer: &mut StateWriter) {
        if let Some(chip) = self.um6578.as_deref() {
            writer.write_raw(&chip.high_ram[..]);
            writer.write_u8(chip.dma_control);
            writer.write_u8(chip.dma_page);
            writer.write_u16(chip.dma_source);
            writer.write_u16(chip.dma_target);
            writer.write_u16(chip.dma_length);
            writer.write_i64((chip.dma_busy_until - self.cycles).max(0));
        }
    }

    pub(super) fn load_um6578(&mut self, reader: &mut StateReader) -> Result<(), InvalidState> {
        let cycles = self.cycles;
        if let Some(chip) = self.um6578.as_deref_mut() {
            reader.read_into(&mut chip.high_ram[..])?;
            chip.dma_control = reader.read_u8()?;
            chip.dma_page = reader.read_u8()?;
            chip.dma_source = reader.read_u16()?;
            chip.dma_target = reader.read_u16()?;
            chip.dma_length = reader.read_u16()?;
            chip.dma_busy_until = cycles + reader.read_i64()?;
        }
        Ok(())
    }
}
