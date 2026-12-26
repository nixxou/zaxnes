//! The Legend of Kage (USA): the margins of the forest and of the castle, from their maps in
//! PRG-ROM.
//!
//! The game has horizontal mirroring: the ring holds one screen across, so the margins are
//! decoded. A horizontal stretch (`$2C & $C0` = 0) is two nametables stacked: `$2000` (the
//! ground, its tile rows 0-23 from the map, 24-29 a ground of four columns repeated) and `$2800`
//! above it (the trees' tops, rows 0-29). The game draws a column at the screen's edge
//! (`$A1C4`) from the map of its screen of 256 pixels (`$2E`, the camera's high byte):
//!
//! * `$D49E + 2 s`: the pointer to the 32 columns of `$2000` of screen `s`, 12 bytes each, and
//!   `$D476 + 2 s` those of `$2800`, 15 bytes each; each byte a pair of tiles one above the
//!   other, `$D278 + b` the upper, `$D377 + b` the lower;
//! * `$F8E7 + 2 s` / `$F8BF + 2 s`: the attribute bytes of `$2000` / `$2800`, 8 columns of 8
//!   (32 pixels each), column by column. Some screens' tree tops point into RAM (`$02C4`): read
//!   there, as the game reads them.
//!
//! The forest has 20 screens; past its ends nothing is drawn. The ground's rows (24-29 of
//! `$2000`) are taken from the nametables up to those ends. The castle (`$2C & $C0` = `$C0`) is
//! five floors of three screens, the same layout from `$E500` / `$FDCE` (`$A0C9`), its tiles
//! `$E3EE` / `$E477`; the floor at the screen's top is `$30`, the other nametable holds the one
//! below. The camera is the world x `$2E:$56` minus `$76` (the scroll `$0109` is its low byte).
//! The other stretches (the wall, the climb: patterns that repeat) are left to the nametables.
//! A row is decoded only when most of its centre shows the map.

use super::{resolve_ring, BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// The decoder.
pub struct Kage;

/// CRC-32 of the ROM's data, iNES header excluded.
pub const SOURCE_CRC: u32 = 0xBBED_6E6E;

const STRETCH: u16 = 0x002C;
const CAMERA_HIGH: u16 = 0x002E;
const CAMERA_LOW: u16 = 0x0056;
/// The world x of the player's place the camera keeps: the camera is 118 pixels left of it.
const CAMERA_OFFSET: i32 = 0x76;
const LOWER_COLUMNS: u16 = 0xD49E;
const UPPER_COLUMNS: u16 = 0xD476;
const LOWER_ATTRIBUTES: u16 = 0xF8E7;
const UPPER_ATTRIBUTES: u16 = 0xF8BF;
const TILE_TOP: u16 = 0xD278;
const TILE_BOTTOM: u16 = 0xD377;
/// The rows of `$2000` the map gives (the rest is the ground).
const LOWER_ROWS: u8 = 24;
/// The forest's 20 screens (`$D476`'s 20 pointers, `$D49E`'s after them), in tile columns.
const MAP_COLUMNS: i32 = 20 * 32;
/// The screen (`$C2`): 0 in play.
const SCREEN: u16 = 0x00C2;

/// A byte of the map: PRG-ROM, or the RAM some screens' tree tops point into (`$D476`'s
/// `$02C4`, read as the game reads it).
fn rom(memory: &DecoderMemory<'_>, address: u16) -> Option<u8> {
    if address < 0x0800 {
        return Some(memory.ram(address));
    }
    memory
        .prg_rom
        .get(usize::from(address.checked_sub(0x8000)?))
        .copied()
}

fn pointer(memory: &DecoderMemory<'_>, address: u16) -> Option<u16> {
    Some(u16::from(rom(memory, address)?) | (u16::from(rom(memory, address.wrapping_add(1))?) << 8))
}

/// Where a stretch's map is: the pointers to each screen's columns and attributes, the bytes a
/// column takes, the two tile tables of a byte (upper and lower tile), the screens it has.
struct Map {
    columns: u16,
    attributes: u16,
    per_column: u16,
    tile_top: u16,
    tile_bottom: u16,
    screens: i32,
}

const FOREST_LOWER: Map = Map {
    columns: LOWER_COLUMNS,
    attributes: LOWER_ATTRIBUTES,
    per_column: 12,
    tile_top: TILE_TOP,
    tile_bottom: TILE_BOTTOM,
    screens: MAP_COLUMNS / 32,
};
const FOREST_UPPER: Map = Map {
    columns: UPPER_COLUMNS,
    attributes: UPPER_ATTRIBUTES,
    per_column: 15,
    tile_top: TILE_TOP,
    tile_bottom: TILE_BOTTOM,
    screens: MAP_COLUMNS / 32,
};
/// The castle: five floors of three screens, floor `f` screen `s` the entry `3 f + s` of
/// `$E500` (columns, `$A0C9`) and `$FDCE` (attributes), its tiles `$E3EE` / `$E477` (`$A351`).
const CASTLE: Map = Map {
    columns: 0xE500,
    attributes: 0xFDCE,
    per_column: 15,
    tile_top: 0xE3EE,
    tile_bottom: 0xE477,
    screens: 3,
};
const CASTLE_FLOORS: u8 = 5;
/// The castle's floor at the screen's top (`$30`); the other nametable holds the one below.
const FLOOR: u16 = 0x0030;

/// Tile and sub-palette of tile column `column` (from the map's left end), nametable row `row`,
/// of the map's screens from entry `first_screen` on.
fn tile_at(
    memory: &DecoderMemory<'_>,
    map: &Map,
    first_screen: u16,
    column: i32,
    row: u8,
) -> Option<(u8, u8)> {
    if !(0..map.screens * 32).contains(&column) {
        return None;
    }
    let screen = first_screen + u16::try_from(column >> 5).ok()?;
    let x = u16::try_from(column & 31).ok()?;
    let base = pointer(memory, map.columns.wrapping_add(2 * screen))?;
    let pair = rom(
        memory,
        base.wrapping_add(x * map.per_column + u16::from(row >> 1)),
    )?;
    let table = if row & 1 == 0 {
        map.tile_top
    } else {
        map.tile_bottom
    };
    let tile = rom(memory, table.wrapping_add(u16::from(pair)))?;
    let attribute_base = pointer(memory, map.attributes.wrapping_add(2 * screen))?;
    let attribute = rom(
        memory,
        attribute_base.wrapping_add((x >> 2) * 8 + u16::from(row >> 2)),
    )?;
    let shift = ((row & 2) << 1) | (u8::try_from(x & 2).ok()?);
    Some((tile, (attribute >> shift) & 3))
}

impl MarginDecoder for Kage {
    fn decode_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        let stretch = memory.ram(STRETCH) & 0xC0;
        if stretch != 0 && stretch != 0xC0 {
            return false;
        }
        let upper = row.nametable_y() == 1;
        let nametable_row = row.coarse_y();
        if nametable_row >= 30 {
            return false;
        }
        let camera = ((i32::from(memory.ram(CAMERA_HIGH)) << 8)
            | i32::from(memory.ram(CAMERA_LOW)))
            - CAMERA_OFFSET;
        let left = resolve_ring(row.ring_x() & 0xFF, 256, camera) - i32::from(row.fine_x);
        let first = left >> 3;
        let (map, first_screen) = if stretch == 0xC0 {
            let top = memory.ram(FLOOR);
            if top >= CASTLE_FLOORS {
                return false;
            }
            let floor = top + u8::from(row.nametable_y() != top & 1);
            if floor >= CASTLE_FLOORS {
                return false;
            }
            (&CASTLE, u16::from(floor) * 3)
        } else if upper {
            (&FOREST_UPPER, 0)
        } else if nametable_row < LOWER_ROWS {
            (&FOREST_LOWER, 0)
        } else {
            // The ground: its four columns repeated, as the nametables hold them, up to the map's
            // ends (nothing past them), in play only.
            if memory.ram(SCREEN) != 0 {
                return false;
            }
            for column in columns {
                if (0..MAP_COLUMNS).contains(&(first + column)) {
                    let (tile, palette) = super::history::nametable_tile(memory, *row, column);
                    out.push(DecodedTile {
                        column,
                        tile,
                        palette,
                    });
                }
            }
            return true;
        };
        // The row must be the map's: most of its centre shows it.
        let matching = (0..32)
            .filter(|&column| {
                tile_at(memory, map, first_screen, first + column, nametable_row).is_some_and(
                    |(tile, _)| {
                        (memory.nametable)(super::history::nametable_address(*row, column)) == tile
                    },
                )
            })
            .count();
        if matching < 20 {
            return false;
        }
        for column in columns {
            if let Some((tile, palette)) =
                tile_at(memory, map, first_screen, first + column, nametable_row)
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
