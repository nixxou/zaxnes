//! NES20DB lot 10b: the Bit-79 computer on the CPU bus (`cartridges::mappers::bit79`): its own
//! 8 KiB of RAM at `$0000-$1FFF` (written along with the console's), its `$3000-$3FFF` ports in
//! place of the PPU's mirrors, and its printer's ready bit on `$4017` D2, all while its BIOS has
//! the machine. Reached through `BoardKind::BIT79` alone, so no other game's bus holds any of it.
use super::NesBus;
use crate::cartridges::BoardKind;

impl NesBus {
    /// A CPU read the machine answers: its RAM, or `$4017` with the printer's bit.
    pub(super) fn read_bit79_as<K: BoardKind>(&mut self, address: u16) -> Option<u8> {
        if address >= 0x2000 && address != 0x4017 {
            return None;
        }
        let board = K::bit79(self.cartridge.as_mut()?.board_mut())?;
        if !board.bios_mode() {
            return None;
        }
        if address < 0x2000 {
            return Some(board.read_ram(address));
        }
        let printer = board.printer_status();
        Some(self.read_io_register_as::<K>(address) | printer)
    }

    /// A CPU write the machine takes: `true` when it is its port alone (the PPU's mirrors not
    /// written), `false` when the console's bus goes on (its RAM takes the byte too).
    pub(super) fn write_bit79_as<K: BoardKind>(&mut self, address: u16, value: u8) -> bool {
        if address >= 0x4000 || (0x2000..0x3000).contains(&address) {
            return false;
        }
        let Some(cartridge) = self.cartridge.as_mut() else {
            return false;
        };
        let Some(board) = K::bit79(cartridge.board_mut()) else {
            return false;
        };
        if !board.bios_mode() {
            return false;
        }
        if address < 0x2000 {
            board.write_ram(address, value);
            return false;
        }
        cartridge.bit79_port(address, value);
        true
    }
}
