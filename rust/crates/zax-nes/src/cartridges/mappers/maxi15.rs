//! iNES mapper 234, the AVE "Maxi 15" multicart (lot MAPPERS-N): its two registers latch on a CPU
//! **read** as well as a write of their addresses, inside the PRG-ROM's own last page.
//!
//! Read from Mesen2 `Unlicensed/Mapper234.h` and puNES `mapper_234.c` (read, not copied):
//!
//! * register 0 at `$FF80-$FF9F` (outer bank, mode, mirroring) takes the byte only while its low
//!   six bits are zero — once a game is chosen it locks;
//! * register 1 at `$FFE8-$FFF7` (inner banks) always takes it, as puNES decodes it
//!   (`$FFE8`/`$FFF0` under `$FFF8`); Mesen2 extends the range to `$FFF8` (FIDELITY-LEADS J18);
//! * a read latches the byte the ROM returns (`ReadRegister`, `extcl_cpu_rd_mem_234`), so a game
//!   can select a bank with `LDA $FF80,X` from a table in that page;
//! * bit 6 of register 0 picks NINA-03 mode (PRG A15 from register 1, CHR A13-A15 from it) or
//!   CNROM mode (PRG from register 0 alone, CHR A13-A14 from register 1).
//!
//! A read can switch the 32 KiB bank, and the cartridge refreshes its cached windows only after a
//! write, so no window is cacheable ([`super::NO_ROM_WINDOW`]): every read of `$8000-$FFFF` comes
//! through [`Mapper::cpu_read_override`].
use super::{windows_for, Mapper, NO_ROM_WINDOW};
use crate::cartridges::{BankWindows, CartridgeMemory};
use crate::state::{InvalidState, StateReader, StateWriter};
use crate::NametableMirroring;

/// The board.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Maxi15 {
    banks: BankWindows,
    regs: [u8; 2],
    /// Set by a latch that happened during a read; consumed by the next write path's refresh.
    mirroring: NametableMirroring,
    /// Submapper 1, the prototype (lot NES20DB step 6, NintendulatorNRS `mapper234.cpp`
    /// `readRegPrototype`): a read of `$41xx` arms register `index & $C0` for five CPU cycles,
    /// and every PRG-ROM read meanwhile latches its byte there. `proto` holds registers 0-2,
    /// the index (`$FF` disarmed) and the count.
    prototype: bool,
    proto: [u8; 5],
    prg_size: usize,
    chr_size: usize,
}

impl Maxi15 {
    pub(crate) fn new(memory: &CartridgeMemory) -> Self {
        let header = memory.rom().header();
        let mut board = Self {
            banks: windows_for(memory),
            regs: [0; 2],
            mirroring: NametableMirroring::Vertical,
            prototype: header.is_nes20 && header.submapper == 1,
            proto: [0, 0, 0, 0xFF, 0],
            prg_size: memory.rom().prg_rom().len(),
            chr_size: memory.rom().chr_rom().len(),
        };
        if board.prototype {
            board.power_on_prototype(header.mirroring == NametableMirroring::Vertical);
        }
        board.update();
        board
    }

    /// `mapper234.cpp` `reset`: an extract of 64 KiB or less sets its own mode and mirroring
    /// from the header, as the menu would have.
    fn power_on_prototype(&mut self, vertical: bool) {
        self.proto = [0, 0, 0, 0xFF, 0];
        if self.prg_size <= 0x1_0000 {
            self.proto[0] = 0x3F;
            if !vertical {
                self.proto[0] |= 0x80;
            }
            if self.prg_size >= 0x1_0000 || self.chr_size >= 0x1_0000 {
                self.proto[0] |= 0x40;
            }
        }
    }

    /// `mapper234.cpp` `sync`: the outer bits XORed so that a large cartridge starts in its
    /// last 512 KiB / 128 KiB of CHR.
    fn update_prototype(&mut self) {
        let [r0, _, r2, _, _] = self.proto.map(i32::from);
        let (mut prg, mut chr) = if r0 & 0x40 != 0 {
            ((r0 & 0x0E) | (r2 & 0x01), ((r0 << 2) & 0x38) | ((r2 >> 4) & 0x07))
        } else {
            (r0 & 0x0F, ((r0 << 2) & 0x3C) | ((r2 >> 4) & 0x03))
        };
        if r0 & 0x10 == 0 {
            prg |= (r0 >> 1) & 0x10;
            chr |= (r0 << 1) & 0x40;
        }
        prg ^= 0x10;
        chr ^= 0x40;
        if prg & 0x10 != 0 {
            prg &= i32::try_from(self.prg_size.saturating_sub(1) >> 15).unwrap_or(0);
        }
        if chr & 0x40 != 0 {
            chr &= i32::try_from(self.chr_size.saturating_sub(1) >> 13).unwrap_or(0);
        }
        self.banks.map_prg_32k(prg);
        self.banks.map_chr_8k(chr);
        self.mirroring = if r0 & 0x80 != 0 {
            NametableMirroring::Horizontal
        } else {
            NametableMirroring::Vertical
        };
    }

    fn update(&mut self) {
        if self.prototype {
            self.update_prototype();
            return;
        }
        let [r0, r1] = self.regs.map(i32::from);
        if r0 & 0x40 != 0 {
            self.banks.map_prg_32k((r0 & 0x0E) | (r1 & 0x01));
            self.banks
                .map_chr_8k(((r0 & 0x0E) << 2) | ((r1 >> 4) & 0x07));
        } else {
            self.banks.map_prg_32k(r0 & 0x0F);
            self.banks
                .map_chr_8k(((r0 & 0x0F) << 2) | ((r1 >> 4) & 0x03));
        }
        self.mirroring = if r0 & 0x80 != 0 {
            NametableMirroring::Horizontal
        } else {
            NametableMirroring::Vertical
        };
    }

    /// Latches `value` if `address` is a register; answers whether it was.
    fn latch(&mut self, address: u16, value: u8) -> bool {
        match address {
            0xFF80..=0xFF9F => {
                // Its low six bits clear: no game chosen yet.
                if self.regs[0].trailing_zeros() >= 6 {
                    self.regs[0] = value;
                }
            }
            0xFFE8..=0xFFF7 => self.regs[1] = value,
            _ => return false,
        }
        self.update();
        true
    }
}

impl Maxi15 {
    /// `mapper234.cpp` `readRegPrototype`.
    /// `None`: not the prototype's register; `Some(None)`: open bus.
    #[allow(clippy::option_option)]
    fn read_prototype(&mut self, memory: &CartridgeMemory, address: u16) -> Option<Option<u8>> {
        if (0x4000..=0x4FFF).contains(&address) {
            if address & 0x0100 != 0 {
                self.proto[3] = address.to_le_bytes()[0];
                self.proto[4] = 5;
            }
            return None;
        }
        if address < 0x8000 {
            return None;
        }
        let value = self.banks.read_prg(address, memory.rom().prg_rom(), &[]);
        if let (Some(byte), true) = (value, self.proto[3] != 0xFF) {
            match self.proto[3] & 0xC0 {
                0x00 => self.proto[2] = byte,
                0x40 => self.proto[1] = byte,
                0x80 => self.proto[0] = byte,
                _ => return Some(value),
            }
            self.update();
        }
        Some(value)
    }
}

impl Mapper for Maxi15 {
    banked!();

    fn mapper_number(&self) -> i32 {
        234
    }

    fn save_registers(&self, writer: &mut StateWriter) {
        writer.write_raw(&self.regs);
        if self.prototype {
            writer.write_raw(&self.proto);
        }
    }

    fn load_registers(&mut self, reader: &mut StateReader) -> Result<(), InvalidState> {
        reader.read_into(&mut self.regs)?;
        if self.prototype {
            reader.read_into(&mut self.proto)?;
        }
        self.update();
        Ok(())
    }

    fn reset(&mut self, memory: &mut CartridgeMemory) {
        self.regs = [0; 2];
        if self.prototype {
            self.power_on_prototype(memory.rom().header().mirroring == NametableMirroring::Vertical);
        }
        self.update();
        memory.set_mirroring(self.mirroring);
    }

    /// The prototype's five-cycle window (`mapper234.cpp` `cpuCycle`).
    fn on_cpu_cycle(&mut self, _memory: &mut CartridgeMemory) {
        if self.proto[4] != 0 {
            self.proto[4] -= 1;
            if self.proto[4] == 0 {
                self.proto[3] = 0xFF;
            }
        }
    }

    fn rom_windows(&self, _memory: &CartridgeMemory) -> [usize; 4] {
        [NO_ROM_WINDOW; 4]
    }

    /// A read of a register latches the ROM byte under it (`Mapper234.h` `ReadRegister`). The
    /// mirroring it may change is applied at the next write, the only place a board reaches the
    /// cartridge memory mutably — a game sets it from the menu's write before any picture.
    fn cpu_read_override(&mut self, memory: &CartridgeMemory, address: u16) -> Option<Option<u8>> {
        if self.prototype {
            return self.read_prototype(memory, address);
        }
        if address < 0x8000 {
            return None;
        }
        let value = self.banks.read_prg(address, memory.rom().prg_rom(), &[]);
        if let Some(byte) = value {
            if (0xFF80..=0xFFF7).contains(&address) {
                self.latch(address, byte);
            }
        }
        Some(value)
    }

    fn cpu_peek_override(&self, memory: &CartridgeMemory, address: u16) -> Option<Option<u8>> {
        (address >= 0x8000).then(|| self.banks.read_prg(address, memory.rom().prg_rom(), &[]))
    }

    fn write_register(&mut self, memory: &mut CartridgeMemory, address: u16, value: u8) {
        // The prototype decodes reads only (`mapper234.cpp` sets no write handler).
        if !self.prototype {
            self.latch(address, value);
        }
        memory.set_mirroring(self.mirroring);
    }
}
