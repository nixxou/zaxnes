//! The Legend of Zelda (its USA, European and Japanese builds): the margins of the overworld, its neighbour screens decoded from the
//! game's own room data.
//!
//! The overworld is a grid of 16 x 8 screens (room `$EB` = 16 y + x, level `$10` = 0). The game
//! builds the screen it shows into a tile map in PRG-RAM (`$6530`), as `LayoutRoomOW` (PRG bank 5
//! `$A9F7`) reads it:
//!
//! * the room's attribute D (`$69FE` + room, PRG-RAM, the level's block copied there) holds in
//!   its low 6 bits the room's layout: 16 column descriptors at `RoomLayoutsOW` (the address at
//!   bank 5 `$9F9C`) + 16 layout;
//! * a descriptor's high nibble picks a column table (the directory at `$6827`, PRG-RAM: CPU
//!   addresses in bank 5), its low nibble the column: the n-th byte from the table's start with
//!   bit 7 set begins it; a column is 11 squares, top first, each a descriptor (`& $3F` the
//!   square; bit 6: the same square twice);
//! * a square from `$10` is 4 consecutive tiles from its primary (`$A97C` + square): top left,
//!   bottom left, top right, bottom right; one below `$10` takes its 4 tiles from the secondary
//!   table (`$A9B4` + 4 square). A room whose secret was found (bit 7 of its world flag, the
//!   flags' address at `$6BAF`) shows stairs for its trees and its armos `$EA`, a cave for its
//!   rock wall `$E6`; a tile object's primary (`$E5`-`$EA`) is replaced (`$A976`);
//! * the playfield is nametable rows 8-29 (the status bar above it); its attributes are the
//!   outer palette (attribute A & 3) but for the inner cells (columns 4-27, rows 12-23, and the
//!   top half of rows 24-27), the inner palette (attribute B & 3).
//!
//! As the camera goes from one screen to the next, the ring of two nametables holds both, either
//! way round, and the screen up or down is drawn row by row: so for each row the decoder tries
//! the room in play and those around it at the row's place on the ring, and keeps the one whose
//! tiles the centre shows. The margins show the screens left and right of that one in the same row
//! of the grid, nothing past the grid's edges; a row nothing matches (the status bar, the title, a
//! dungeon, a cave, the menu) keeps empty margins: the other nametable holds another screen or a
//! copy of the status bar there.

use std::sync::Mutex;

use super::{BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// The decoder (the USA build, PRG0): the rooms it decoded kept.
pub struct Zelda1 {
    cache: Mutex<Vec<Room>>,
}

/// The decoder of The Legend of Zelda.
pub static ZELDA1: Zelda1 = Zelda1 {
    cache: Mutex::new(Vec::new()),
};

/// CRC-32 of the USA build's data (PRG-ROM, iNES header excluded), PRG0.
pub const SOURCE_CRC: u32 = 0x3FE2_72FB;
/// The other builds, the same room data at the same places: USA Rev 1, Collector's Edition,
/// GameCube Edition, Europe, Europe Rev 1, Japan (Zelda no Densetsu 1, the 1994 cartridge).
pub const SOURCE_CRC_REV1: u32 = 0xEAF7_ED72;
pub const SOURCE_CRC_COLLECTORS: u32 = 0x3454_0318;
pub const SOURCE_CRC_GAMECUBE: u32 = 0x46E0_D37D;
pub const SOURCE_CRC_EUROPE: u32 = 0xED7F_5555;
pub const SOURCE_CRC_EUROPE_REV1: u32 = 0xD44B_412E;
pub const SOURCE_CRC_JAPAN: u32 = 0x7AE0_BF3C;

const LEVEL: u16 = 0x0010;
const ROOM: u16 = 0x00EB;
const GAME_MODE: u16 = 0x0012;

const BANK_SIZE: usize = 0x4000;
const LAYOUT_BANK: usize = 5;
const ROOM_LAYOUTS: u16 = 0x9F9C;
const PRIMARY_SQUARES: u16 = 0xA97C;
const SECONDARY_SQUARES: u16 = 0xA9B4;
const TILE_OBJECT_PRIMARIES: u16 = 0xA976;
const COLUMN_DIRECTORY: u16 = 0x6827;
const ATTRS_A: u16 = 0x687E;
const ATTRS_B: u16 = 0x68FE;
const ATTRS_D: u16 = 0x69FE;
const WORLD_FLAGS: u16 = 0x6BAF;

/// The playfield's nametable rows, and its size in tiles.
const PLAYFIELD_TOP: i32 = 8;
const ROWS: usize = 22;
const COLUMNS: usize = 32;
/// How many of the centre's 32 columns must show the room for a row to be placed.
const CENTRE_MATCHES: usize = 28;

impl MarginDecoder for Zelda1 {
    fn decode_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        // Outside the overworld's play (a dungeon, a cave, the menus, the title, a screen being
        // cleared) the margins stay empty: modes 3-7, the curtain, the entry, the play, the leaving
        // and the scroll.
        if memory.ram(LEVEL) != 0 || !(3..=7).contains(&memory.ram(GAME_MODE)) {
            return true;
        }
        let Ok(mut cache) = self.cache.lock() else {
            return true;
        };
        let world = World { memory };
        let room = memory.ram(ROOM);
        let (room_x, room_y) = (i32::from(room & 0x0F), i32::from(room >> 4));
        let left = (i32::from(row.coarse_x()) * 8 + i32::from(row.fine_x)) & 0xFF;
        let place = |grid_y: i32, edge: i32, tile_row: usize, cache: &mut Vec<Room>| {
            (0..32)
                .filter(|&column| {
                    world
                        .tile(cache, grid_y, (edge >> 3) + column, tile_row)
                        .is_some_and(|(tile, _)| {
                            (memory.nametable)(nametable_address(*row, column)) == tile
                        })
                })
                .count()
        };
        // The row's left edge, in pixels across the grid, its row of screens and its tile row: the
        // room in play's or a neighbour's, whichever the centre shows.
        let mut best: Option<(usize, i32, i32, usize)> = None;
        let nametable_row = usize::try_from(i32::from(row.coarse_y()) - PLAYFIELD_TOP)
            .ok()
            .filter(|&tile_row| tile_row < ROWS);
        for dy in [0, -1, 1] {
            let grid_y = room_y + dy;
            if !(0..8).contains(&grid_y) {
                continue;
            }
            if let Some(tile_row) = nametable_row {
                for dx in [0, -1, 1, -2] {
                    let edge = (room_x + dx) * 256 + left;
                    keep(
                        &mut best,
                        (
                            place(grid_y, edge, tile_row, &mut cache),
                            edge,
                            grid_y,
                            tile_row,
                        ),
                    );
                }
            }
        }
        // Scrolling up or down, the game draws the next screen a row at a time over the ring: a
        // row not across may be any row of the screens above and below.
        if left == 0 && best.is_none_or(|(count, _, _, _)| count < CENTRE_MATCHES) {
            for dy in [0, -1, 1] {
                let grid_y = room_y + dy;
                if !(0..8).contains(&grid_y) {
                    continue;
                }
                let edge = room_x * 256;
                for tile_row in 0..ROWS {
                    keep(
                        &mut best,
                        (
                            place(grid_y, edge, tile_row, &mut cache),
                            edge,
                            grid_y,
                            tile_row,
                        ),
                    );
                }
            }
        }
        let Some((matching, edge, grid_y, tile_row)) = best else {
            return true;
        };
        if matching < CENTRE_MATCHES {
            return true;
        }
        for column in columns {
            if let Some((tile, palette)) =
                world.tile(&mut cache, grid_y, (edge >> 3) + column, tile_row)
            {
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

/// Keeps candidate in est when more of its columns match.
fn keep(best: &mut Option<(usize, i32, i32, usize)>, candidate: (usize, i32, i32, usize)) {
    if best.is_none_or(|(count, _, _, _)| candidate.0 > count) {
        *best = Some(candidate);
    }
}

/// A room decoded, kept while what it was decoded from stays the same.
struct Room {
    id: u8,
    /// Its attributes A, B, D and its world flag.
    key: [u8; 4],
    /// Column first, 22 a column.
    tiles: [u8; COLUMNS * ROWS],
    palettes: [u8; COLUMNS * ROWS],
}

/// The most rooms kept.
const CACHED: usize = 32;
/// The overworld's data, as the game reads it.
struct World<'a, 'b> {
    memory: &'a DecoderMemory<'b>,
}

impl World<'_, '_> {
    /// A byte of the CPU's view while the game lays a room out (bank 5 at `$8000`).
    fn byte(&self, address: u16) -> Option<u8> {
        match address {
            0x0000..=0x07FF => Some(self.memory.ram(address)),
            0x6000..=0x7FFF => self
                .memory
                .prg_ram
                .get(usize::from(address - 0x6000))
                .copied(),
            0x8000..=0xBFFF => self
                .memory
                .prg_rom
                .get(LAYOUT_BANK * BANK_SIZE + usize::from(address - 0x8000))
                .copied(),
            _ => None,
        }
    }

    fn word(&self, address: u16) -> Option<u16> {
        Some(u16::from(self.byte(address)?) | (u16::from(self.byte(address.wrapping_add(1))?) << 8))
    }

    /// The tile and sub-palette of grid row `grid_y`, tile column `world` across the grid (32 a
    /// screen), playfield tile row `tile_row`; `None` past the grid.
    fn tile(
        &self,
        cache: &mut Vec<Room>,
        grid_y: i32,
        world: i32,
        tile_row: usize,
    ) -> Option<(u8, u8)> {
        if !(0..16 * 32).contains(&world) || tile_row >= ROWS {
            return None;
        }
        let room = u8::try_from(grid_y * 16 + (world >> 5)).ok()?;
        let column = usize::try_from(world & 31).ok()?;
        let key = self.key(room)?;
        let index = match cache.iter().position(|kept| kept.id == room) {
            Some(index) if cache[index].key == key => index,
            found => {
                let decoded = self.decode(room, key)?;
                if let Some(index) = found {
                    cache[index] = decoded;
                    index
                } else {
                    if cache.len() >= CACHED {
                        cache.clear();
                    }
                    cache.push(decoded);
                    cache.len() - 1
                }
            }
        };
        let at = column * ROWS + tile_row;
        Some((cache[index].tiles[at], cache[index].palettes[at]))
    }

    /// What a room's decoding depends on: its attributes A, B, D and its world flag.
    fn key(&self, room: u8) -> Option<[u8; 4]> {
        let flags = self.word(WORLD_FLAGS)?;
        Some([
            self.byte(ATTRS_A + u16::from(room))?,
            self.byte(ATTRS_B + u16::from(room))?,
            self.byte(ATTRS_D + u16::from(room))?,
            self.byte(flags.wrapping_add(u16::from(room)))?,
        ])
    }

    /// Room `room` whole: its tiles and their sub-palettes.
    fn decode(&self, room: u8, key: [u8; 4]) -> Option<Room> {
        let mut decoded = Room {
            id: room,
            key,
            tiles: [0; COLUMNS * ROWS],
            palettes: [0; COLUMNS * ROWS],
        };
        for column in 0..COLUMNS {
            for tile_row in 0..ROWS {
                let at = column * ROWS + tile_row;
                decoded.tiles[at] = self.room_tile(room, column, tile_row)?;
                // The attributes: the outer palette, the inner one for the inner cells.
                let cell_x = column / 4;
                let nametable_row = tile_row + 8;
                let top = nametable_row & 2 == 0;
                let cell_y = nametable_row / 4 - 2;
                let inner = (1..=6).contains(&cell_x)
                    && ((1..=3).contains(&cell_y) || (cell_y == 4 && top));
                decoded.palettes[at] = if inner { key[1] } else { key[0] } & 3;
            }
        }
        Some(decoded)
    }
    /// The tile at `column`, `tile_row` of room `room` as `LayoutRoomOW` builds it.
    fn room_tile(&self, room: u8, column: usize, tile_row: usize) -> Option<u8> {
        let layout = self.byte(ATTRS_D + u16::from(room))? & 0x7F;
        let layouts = self.word(ROOM_LAYOUTS)?;
        let descriptor = self
            .byte(layouts.wrapping_add(u16::from(layout) * 16 + u16::try_from(column / 2).ok()?))?;
        let table = self.word(COLUMN_DIRECTORY + u16::from(descriptor >> 4) * 2)?;
        // The column: the (index + 1)-th byte with bit 7 set.
        let mut at = table;
        let mut index = i32::from(descriptor & 0x0F);
        let mut steps = 0;
        loop {
            if self.byte(at)? & 0x80 != 0 {
                if index == 0 {
                    break;
                }
                index -= 1;
            }
            at = at.wrapping_add(1);
            steps += 1;
            if steps > 0x800 {
                return None;
            }
        }
        // The square of the tile's row: repeated descriptors take two rows.
        let square_row = tile_row / 2;
        let mut repeat = false;
        let mut descriptor = 0;
        for row in 0..=square_row {
            descriptor = self.byte(at)?;
            if row == square_row {
                break;
            }
            if descriptor & 0x40 != 0 {
                repeat = !repeat;
                if repeat {
                    continue;
                }
            }
            at = at.wrapping_add(1);
        }
        let mut square = descriptor & 0x3F;
        let mut primary = self.byte(PRIMARY_SQUARES + u16::from(square))?;
        let flags = self.word(WORLD_FLAGS)?;
        if self.byte(flags.wrapping_add(u16::from(room)))? & 0x80 != 0 {
            match primary {
                0xE7 | 0xEA => {
                    square = 0x10;
                    primary = 0x70;
                }
                0xE6 => square = 0x0C,
                _ => {}
            }
        }
        if (0xE5..=0xEA).contains(&primary) {
            primary = self.byte(TILE_OBJECT_PRIMARIES + u16::from(primary - 0xE5))?;
        }
        // Tile k of the square: 0 top left, 1 bottom left, 2 top right, 3 bottom right.
        let k = u8::try_from((tile_row & 1) | ((column & 1) << 1)).ok()?;
        if square >= 0x10 {
            Some(primary.wrapping_add(k))
        } else {
            self.byte(SECONDARY_SQUARES + u16::from(square) * 4 + u16::from(k))
        }
    }
}

/// The nametable address of screen column `column` (0 = the left edge) of `row`, on the plane
/// of two nametables side by side.
fn nametable_address(row: BackgroundRow, column: i32) -> u16 {
    let plane = (i32::from(row.nametable_x()) * 32) + i32::from(row.coarse_x()) + column;
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // 0..64.
    let plane = plane.rem_euclid(64) as u16;
    0x2000
        | (u16::from(row.nametable_y()) << 11)
        | ((plane >> 5) << 10)
        | (u16::from(row.coarse_y()) << 5)
        | (plane & 31)
}
