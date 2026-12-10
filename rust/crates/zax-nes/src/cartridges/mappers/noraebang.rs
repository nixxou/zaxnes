//! Lot NES20DB step 8: mapper 515, *Family 노래방* (Family Noraebang, Korea), read from
//! NintendulatorNRS `mapper515.cpp` (read, not copied).
//!
//! * a latch over `$8000-$FFFF` but `$C000-$CFFF`: D0-D5 the 16 KiB bank at `$8000`, D7 the
//!   cartridge's own ROM (the image's last 1 MiB) rather than the song cartridge plugged into it
//!   (the image's start); `$C000-$FFFF` the image's last 16 KiB; 8 KiB of CHR-RAM; the header's
//!   mirroring;
//! * a YM2413 (the VRC7's sound) at `$6000` (A0 the select or data port);
//! * the microphone through a serial ADC: a write to `$C002` starts a conversion, `$6003` reads
//!   its bits MSB first in D7. The host's microphone is one bit: heard reads `$40`, as
//!   NintendulatorNRS's `Mic::Read() * 64` of a full-scale level.
use super::{windows_for, Mapper};
use crate::apu::Vrc7Audio;
use crate::cartridges::{BankWindows, CartridgeMemory};
use crate::state::{InvalidState, StateReader, StateWriter};

/// Mapper 515.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Noraebang {
    banks: BankWindows,
    audio: Vrc7Audio,
    latch: u8,
    adc: u8,
    /// The host's microphone this frame. Live input, outside the state.
    heard: bool,
    /// 16 KiB banks of the image, settled at load.
    banks_16k: i32,
}

impl Noraebang {
    pub(crate) fn new(memory: &CartridgeMemory) -> Self {
        let mut board = Self {
            banks: windows_for(memory),
            audio: Vrc7Audio::new(),
            latch: 0,
            adc: 0,
            heard: false,
            banks_16k: i32::try_from(memory.rom().prg_rom().len() / 0x4000).unwrap_or(1),
        };
        board.update();
        board
    }

    /// `Sync`.
    fn update(&mut self) {
        let own = if self.latch & 0x80 != 0 {
            self.banks_16k - 64
        } else {
            0
        };
        self.banks
            .map_prg_16k(0, i32::from(self.latch & 0x3F) + own.max(0));
        self.banks.map_prg_16k(2, self.banks_16k - 1);
        self.banks.map_chr_8k(0);
    }
}

impl Mapper for Noraebang {
    banked!();

    fn mapper_number(&self) -> i32 {
        515
    }

    fn save_registers(&self, writer: &mut StateWriter) {
        writer.write_u8(self.latch);
        writer.write_u8(self.adc);
        self.audio.save_state(writer);
    }

    fn load_registers(&mut self, reader: &mut StateReader) -> Result<(), InvalidState> {
        self.latch = reader.read_u8()?;
        self.adc = reader.read_u8()?;
        self.audio.load_state(reader)?;
        self.update();
        Ok(())
    }

    fn reset(&mut self, _memory: &mut CartridgeMemory) {
        self.latch = 0;
        self.adc = 0;
        self.audio.reset();
        self.update();
    }

    fn prg_ram_enabled(&self) -> bool {
        false
    }

    fn set_microphone(&mut self, heard: bool) {
        self.heard = heard;
    }

    fn cpu_read_override(&mut self, _memory: &CartridgeMemory, address: u16) -> Option<Option<u8>> {
        // `Read6`: `$6003` the ADC's next bit, the rest of `$6000-$6FFF` open bus.
        if (0x6000..=0x6FFF).contains(&address) {
            if address & 0x0FFF == 0x0003 {
                let bit = self.adc & 0x80;
                self.adc <<= 1;
                return Some(Some(bit));
            }
            return Some(None);
        }
        None
    }

    fn cpu_peek_override(&self, _memory: &CartridgeMemory, address: u16) -> Option<Option<u8>> {
        if (0x6000..=0x6FFF).contains(&address) {
            return Some((address & 0x0FFF == 0x0003).then_some(self.adc & 0x80));
        }
        None
    }

    fn intercept_cpu_write(
        &mut self,
        _memory: &mut CartridgeMemory,
        address: u16,
        value: u8,
    ) -> bool {
        // `Write6`: the YM2413's two ports on A0.
        if (0x6000..=0x6FFF).contains(&address) {
            let port = if address & 0x0001 == 0 { 0x9010 } else { 0x9030 };
            self.audio.write(port, value, false);
            return true;
        }
        false
    }

    fn write_register(&mut self, _memory: &mut CartridgeMemory, address: u16, value: u8) {
        match address {
            // `WriteC`: `$C002` starts a conversion, the rest of `$C000-$CFFF` is not the latch.
            0xC000..=0xCFFF => {
                if address & 0x0FFF == 0x0002 {
                    self.adc = if self.heard { 0x40 } else { 0 };
                }
            }
            0x8000..=0xFFFF => {
                self.latch = value;
                self.update();
            }
            _ => {}
        }
    }

    fn on_cpu_cycle(&mut self, _memory: &mut CartridgeMemory) {
        self.audio.step_cpu_cycle();
    }

    fn expansion_audio_output(&self) -> Option<i32> {
        Some(self.audio.output())
    }
}
