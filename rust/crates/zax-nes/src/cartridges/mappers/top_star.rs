use super::{windows_for, Eeprom24C0X, EepromKind, Mapper};
use crate::cartridges::{BankWindows, CartridgeMemory};
use crate::state::{InvalidState, StateReader, StateWriter};

/// NES 2.0 mapper 636, "Top_Star" (lot NES20DB 10b-bis; NintendulatorNRS `mapper636.cpp`, read,
/// not copied): a data latch over `$8000-$FFFF` selecting a 32 KiB PRG bank, 8 KiB of CHR-RAM,
/// the header's mirroring, and a 24C02 serial EEPROM (256 bytes, the save) at `$6000-$6FFF`:
///
/// ```text
/// $8000-$FFFF write: PRG bank = (D >> 1) & $0F | (D >> 3) & $10
/// $6000-$6FFF write: D2 = SCL, D0 = SDA        read: D0 = the chip's data line
/// ```
///
/// The EEPROM's bytes are the cartridge's battery-backed PRG-RAM, so the save goes where every
/// other board's does; the window itself is not RAM (`prg_ram_enabled` is `false`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TopStar {
    banks: BankWindows,
    latch: u8,
    eeprom: Eeprom24C0X,
}

impl TopStar {
    pub(crate) fn new(memory: &CartridgeMemory) -> Self {
        let mut board = Self {
            banks: windows_for(memory),
            latch: 0,
            eeprom: Eeprom24C0X::new(EepromKind::X24C02),
        };
        board.update_banks();
        board
    }

    fn update_banks(&mut self) {
        let bank = ((self.latch >> 1) & 0x0F) | ((self.latch >> 3) & 0x10);
        self.banks.map_prg_32k(i32::from(bank));
        self.banks.map_chr_8k(0);
    }
}

impl Mapper for TopStar {
    banked!();

    fn mapper_number(&self) -> i32 {
        636
    }

    fn save_registers(&self, writer: &mut StateWriter) {
        writer.write_u8(self.latch);
        self.eeprom.save_state(writer);
    }

    fn load_registers(&mut self, reader: &mut StateReader) -> Result<(), InvalidState> {
        self.latch = reader.read_u8()?;
        self.eeprom.load_state(reader)?;
        self.update_banks();
        Ok(())
    }

    /// `Latch::reset`: the latch back to 0.
    fn reset(&mut self, _memory: &mut CartridgeMemory) {
        self.latch = 0;
        self.eeprom.reset();
        self.update_banks();
    }

    /// The EEPROM's data line on D0 (`readEEPROM`: `getData() * 1`), the ROM elsewhere.
    fn try_read_prg(&self, memory: &CartridgeMemory, address: u16) -> Option<u8> {
        if (0x6000..0x7000).contains(&address) {
            return Some(self.eeprom.output());
        }
        self.banks
            .read_prg(address, memory.rom().prg_rom(), memory.prg_ram())
    }

    fn prg_ram_enabled(&self) -> bool {
        false
    }

    /// `writeEEPROM`: SCL from D2, SDA from D0.
    fn intercept_cpu_write(&mut self, memory: &mut CartridgeMemory, address: u16, value: u8) -> bool {
        if (0x6000..0x7000).contains(&address) {
            self.eeprom
                .write(memory.prg_ram_mut(), (value >> 2) & 1, value & 1);
            return true;
        }
        false
    }

    fn write_register(&mut self, _memory: &mut CartridgeMemory, address: u16, value: u8) {
        if address >= 0x8000 {
            self.latch = value;
            self.update_banks();
        }
    }
}
