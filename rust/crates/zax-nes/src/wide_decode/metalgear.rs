//! Metal Gear (USA): the margins show the rooms left and right of the one in play, decoded from
//! the game's own room data.
//!
//! The game is a map of rooms of one screen each (room `$30`), entered by walking off an edge,
//! through a door or a lift; the screen never scrolls (the PPU scroll is x 0, y `$F8`: nametable
//! row 31 on the first 8 lines, then rows 0-23 the playfield, 24-29 the status bar). At a room's
//! entry the game builds it into a tile map in RAM (`$D930`, fixed bank), then copies that map to
//! the nametable at `$2000`:
//!
//! * the room's 48 metatiles of 32 x 32 pixels, 8 a row and 6 rows: bank 5, at the address of
//!   word `$8001 + 2 r` (`$8101 + 2 (r - $80)` for a room from `$80`, `$DA25`);
//! * a metatile's 16 tiles, 4 a row, at bank 4 word `$8003 + 2 s` + 16 m, `s` the room's metatile
//!   set (bits 4-6 of `$FE00 + r`, fixed bank); its attribute byte at bank 4 word `$800F + 2 s`
//!   + m, the byte of its 32 x 32 cell of the attribute table;
//! * the background's tiles (CHR-RAM `$0000`, `$C97D`) and its palette (`$C961`) come from bits
//!   0-1 of `$FE00 + r` and bits 6-7 of `$FD00 + r`.
//!
//! Walking off the left or right edge the game takes the next room from the room's exits (bank 4
//! `$81F7`: the bytes at the address of word `$8B30 + 2 r`, `$8C30 + (2 r & $FF)` from `$80`;
//! byte 2 left, byte 3 right, `$FF` none; rooms `$80`-`$CF` have no walking exits). The margins
//! show those rooms, each drawn only when its background tiles and palette are the room in
//! play's (the CHR-RAM holds one set: another set would show the wrong graphics), nothing past a
//! room with no exit that way. A row of the playfield whose centre does not show the room in play
//! (a room being drawn, the title, the menus, the radio, the status bar) keeps empty margins,
//! unless most of the screen shows it (a message box over a few rows).

use super::{BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// The decoder of Metal Gear.
pub struct MetalGear;

/// The decoder.
pub static METALGEAR: MetalGear = MetalGear;

/// CRC-32 of the USA build's data (PRG-ROM, iNES header excluded).
pub const SOURCE_CRC: u32 = 0x8174_31EC;
/// The European build: the same room data at the same places (its fixed bank's code moved).
pub const SOURCE_CRC_EUROPE: u32 = 0x84C4_A12E;

const ROOM: u16 = 0x0030;
const BANK_SIZE: usize = 0x4000;
const FIXED_BANK: usize = 7;
const ROOM_BANK: usize = 5;
const TILE_BANK: usize = 4;
const ROOM_FLAGS: u16 = 0xFE00;
const ROOM_SETS: u16 = 0xFD00;
const ROOMS: u16 = 0x8001;
const ROOMS_HIGH: u16 = 0x8101;
const METATILE_TILES: u16 = 0x8003;
const METATILE_ATTRS: u16 = 0x800F;
const EXITS: u16 = 0x8B30;
const EXITS_HIGH: u16 = 0x8C30;
const EXIT_LEFT: u16 = 2;
const EXIT_RIGHT: u16 = 3;
const NO_ROOM: u8 = 0xFF;

/// The playfield's nametable rows.
const ROWS: usize = 24;
const COLUMNS: usize = 32;
/// How many of a row's 32 columns must show the room for the row to be placed.
const ROW_MATCHES: usize = 28;
/// Or how many of the playfield's 768 tiles (a message box over some rows).
const SCREEN_MATCHES: usize = 640;

impl MarginDecoder for MetalGear {
    fn decode_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        let rom = Rom { memory };
        let tile_row = usize::from(row.coarse_y());
        if tile_row >= ROWS || row.nametable_x() != 0 || row.coarse_x() != 0 || row.fine_x != 0 {
            return true;
        }
        let room = memory.ram(ROOM);
        let matches = |tile_row: usize| {
            (0..COLUMNS)
                .filter(|&column| {
                    rom.tile(room, column, tile_row).is_some_and(|(tile, _)| {
                        (memory.nametable)(0x2000 + (tile_row * COLUMNS + column) as u16) == tile
                    })
                })
                .count()
        };
        if matches(tile_row) < ROW_MATCHES && (0..ROWS).map(matches).sum::<usize>() < SCREEN_MATCHES
        {
            return true;
        }
        let sides = [rom.neighbour(room, EXIT_LEFT), rom.neighbour(room, EXIT_RIGHT)];
        for column in columns {
            let (side, room_column) = if column < 0 {
                (sides[0], column + 32)
            } else if column >= 32 {
                (sides[1], column - 32)
            } else {
                continue;
            };
            let Some(neighbour) = side else {
                continue;
            };
            let Ok(room_column) = usize::try_from(room_column) else {
                continue;
            };
            if let Some((tile, palette)) = rom.tile(neighbour, room_column, tile_row) {
                out.push(DecodedTile {
                    column,
                    tile,
                    palette,
                });
            }
        }
        true
    }
}

/// The game's data, as it reads it.
struct Rom<'a, 'b> {
    memory: &'a DecoderMemory<'b>,
}

impl Rom<'_, '_> {
    /// A byte of bank `bank` at CPU address `address` (`$8000-$BFFF`, or the fixed bank's
    /// `$C000-$FFFF`).
    fn byte(&self, bank: usize, address: u16) -> Option<u8> {
        let (bank, offset) = if address >= 0xC000 {
            (FIXED_BANK, usize::from(address - 0xC000))
        } else {
            (bank, usize::from(address.checked_sub(0x8000)?))
        };
        self.memory.prg_rom.get(bank * BANK_SIZE + offset).copied()
    }

    fn word(&self, bank: usize, address: u16) -> Option<u16> {
        Some(
            u16::from(self.byte(bank, address)?)
                | (u16::from(self.byte(bank, address.wrapping_add(1))?) << 8),
        )
    }

    /// The background's tile and palette set of room `room` (`$FE00` bits 0-1, `$FD00` bits 6-7).
    fn background_set(&self, room: u8) -> Option<(u8, u8)> {
        Some((
            self.byte(FIXED_BANK, ROOM_FLAGS + u16::from(room))? & 3,
            self.byte(FIXED_BANK, ROOM_SETS + u16::from(room))? >> 6,
        ))
    }

    /// The room `room` leads to walking off its edge `exit` (2 left, 3 right), when the game has
    /// one there and it shows with the room in play's background set.
    fn neighbour(&self, room: u8, exit: u16) -> Option<u8> {
        if (0x80..0xD0).contains(&room) {
            return None;
        }
        let table = if room < 0x80 { EXITS } else { EXITS_HIGH };
        let exits = self.word(TILE_BANK, table + (u16::from(room) * 2 & 0xFF))?;
        let next = self.byte(TILE_BANK, exits.wrapping_add(exit))?;
        if next == NO_ROOM || self.background_set(next)? != self.background_set(room)? {
            return None;
        }
        Some(next)
    }

    /// The tile and sub-palette at `column`, playfield row `tile_row` of room `room`.
    fn tile(&self, room: u8, column: usize, tile_row: usize) -> Option<(u8, u8)> {
        if column >= COLUMNS || tile_row >= ROWS {
            return None;
        }
        let set = u16::from((self.byte(FIXED_BANK, ROOM_FLAGS + u16::from(room))? >> 4) & 7);
        let screen = if room < 0x80 {
            self.word(ROOM_BANK, ROOMS + u16::from(room) * 2)?
        } else {
            self.word(ROOM_BANK, ROOMS_HIGH + u16::from(room - 0x80) * 2)?
        };
        let cell = u16::try_from((tile_row / 4) * 8 + column / 4).ok()?;
        let metatile = u16::from(self.byte(ROOM_BANK, screen.wrapping_add(cell))?);
        let tiles = self.word(TILE_BANK, METATILE_TILES + set * 2)?;
        let k = u16::try_from((tile_row % 4) * 4 + column % 4).ok()?;
        let tile = self.byte(TILE_BANK, tiles.wrapping_add(metatile * 16 + k))?;
        let attrs = self.word(TILE_BANK, METATILE_ATTRS + set * 2)?;
        let attr = self.byte(TILE_BANK, attrs.wrapping_add(metatile))?;
        let shift = ((tile_row >> 1) & 1) * 4 + ((column >> 1) & 1) * 2;
        Some((tile, (attr >> shift) & 3))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rooms_outside_the_walking_map_have_no_neighbours() {
        let rom = vec![0u8; 8 * BANK_SIZE];
        let memory = DecoderMemory {
            ram: &[],
            prg_ram: &[],
            prg_rom: &rom,
            nametable: &|_| 0,
            nametable_written: &|_| 0,
        };
        let data = Rom { memory: &memory };
        assert_eq!(data.neighbour(0x90, EXIT_LEFT), None);
    }
}
