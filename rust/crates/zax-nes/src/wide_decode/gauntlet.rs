//! Gauntlet (USA, Tengen): the margins of the room, which the game keeps whole in its four
//! nametables.
//!
//! A room is 32 x 30 cells of 16 pixels, 512 x 480 pixels: exactly the cartridge's four
//! nametables (four-screen VRAM, mapper 206), and the game draws all of it there when the room
//! starts, then changes single cells through its tile queue (`$0120`-`$017F`, drained by the room's
//! NMI `$8053`): walls shot, doors opened, items taken, and the monsters, which are background
//! metatiles moved cell by cell (`$A820`). World column 0-63 is plane column 0-63, so the margins
//! are the room's columns the screen does not show, read from the nametables where the game drew
//! them. The camera (`$5F` in 2-pixel units, `$60` its fraction) stays within the room (`$8E8C`:
//! 0 to `$88`) unless the room wraps across (`RoomRules` `$C4` bit 5, the test `BIT $B3C0` at
//! `$8E90`): a room that does not wrap shows nothing past its edges, a room that wraps shows the
//! columns of its other side, as the game itself scrolls onto them. Only while a room runs (the
//! NMI state `$C2` of the room, 1, 2 or `$12`: play and the two demo kinds); the title, the menus,
//! the hero select and the password panels keep empty margins.

use super::{resolve_ring, BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// The decoder.
pub struct Gauntlet;

/// CRC-32 of the ROM's data, iNES header excluded: the licensed build (Tengen, "Licensed by
/// Nintendo"), the one the disassembly is of.
pub const SOURCE_CRC: u32 = 0xEC96_8C51;
/// The unlicensed Tengen build: the same code, other title data and graphics.
pub const UNLICENSED_CRC: u32 = 0xCD50_A092;

const NMI_STATE: u16 = 0x00C2;
const ROOM_RULES: u16 = 0x00C4;
/// `RoomRules` bit 5: the room wraps across.
const WRAPS: u8 = 0x20;
const CAMERA_X: u16 = 0x005F;
const CAMERA_X_FRACTION: u16 = 0x0060;
/// The room across, in tile columns: the plane of two nametables side by side.
const ROOM: i32 = 64;

/// Whether the NMI state is a room's (`NMIStateHandlers` `$C1AE`: 1, 2 and `$12` are
/// `RoomNMIHandler`).
const fn in_room(state: u8) -> bool {
    matches!(state, 0x01 | 0x02 | 0x12)
}

impl MarginDecoder for Gauntlet {
    fn decode_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        if !in_room(memory.ram(NMI_STATE)) || row.coarse_y() >= 30 {
            return true;
        }
        let wraps = memory.ram(ROOM_RULES) & WRAPS != 0;
        // The camera in pixels: two per unit, the fraction's top bit the odd pixel.
        let camera = i32::from(memory.ram(CAMERA_X)) * 2 + i32::from(memory.ram(CAMERA_X_FRACTION) >> 7);
        let ring_left = i32::from(row.nametable_x()) * 32 + i32::from(row.coarse_x());
        let left = resolve_ring(ring_left, ROOM, camera >> 3);
        let base = 0x2000 | (u16::from(row.nametable_y()) << 11);
        let coarse_y = u16::from(row.coarse_y());
        for column in columns {
            let x = left + column;
            if !wraps && !(0..ROOM).contains(&x) {
                continue;
            }
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // 0..64.
            let x = x.rem_euclid(ROOM) as u16;
            let table = base | ((x >> 5) << 10);
            let tile = (memory.nametable)(table | (coarse_y << 5) | (x & 31));
            let attribute = (memory.nametable)(table | 0x3C0 | ((coarse_y >> 2) << 3) | ((x & 31) >> 2));
            let shift = ((coarse_y >> 1) & 1) * 4 + ((x >> 1) & 1) * 2;
            out.push(DecodedTile {
                column,
                tile,
                palette: (attribute >> shift) & 3,
            });
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn memory_with<'a>(ram: &'a [u8], nametable: &'a dyn Fn(u16) -> u8) -> DecoderMemory<'a> {
        DecoderMemory { ram, prg_ram: &[], prg_rom: &[], nametable, nametable_written: &|_| 0 }
    }

    #[test]
    fn a_room_that_does_not_wrap_shows_nothing_past_its_edges() {
        let mut ram = vec![0u8; 0x800];
        ram[usize::from(NMI_STATE)] = 1;
        let nametable = |address: u16| (address & 0xFF) as u8;
        let memory = memory_with(&ram, &nametable);
        let row = BackgroundRow { line: 8, v: 0x0020, fine_x: 0 };
        let mut out = Vec::new();
        assert!(Gauntlet.decode_row(&memory, &row, &mut (-4..0).chain(32..36), &mut out));
        assert_eq!(out.iter().map(|t| t.column).collect::<Vec<_>>(), vec![32, 33, 34, 35]);
        ram[usize::from(ROOM_RULES)] = WRAPS;
        let memory = memory_with(&ram, &nametable);
        out.clear();
        assert!(Gauntlet.decode_row(&memory, &row, &mut (-4..0).chain(32..36), &mut out));
        assert_eq!(out.len(), 8);
        // Column -1 of a wrapping room is the room's last column, in the right nametable.
        assert_eq!(out[3].tile, nametable(0x2400 | 0x20 | 31));
    }

    #[test]
    fn the_menus_keep_empty_margins() {
        let ram = vec![0u8; 0x800];
        let nametable = |_| 1;
        let memory = memory_with(&ram, &nametable);
        let row = BackgroundRow { line: 8, v: 0x0020, fine_x: 0 };
        let mut out = Vec::new();
        assert!(Gauntlet.decode_row(&memory, &row, &mut (-4..0), &mut out));
        assert!(out.is_empty());
    }
}
