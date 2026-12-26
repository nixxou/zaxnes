//! City Connection (USA): the four highways of the margins, from the stage the game keeps in RAM.
//!
//! The city is a ring of two nametables side by side (vertical mirroring, 64 tile columns), drawn
//! once when the stage starts and scrolled by `$25:$24`. The four highways are nametable rows 9,
//! 15, 21 and 27 (`$9F41`). They are not part of that picture: the stage is 4 rows of 128 cells
//! in RAM (`$0300`, `$0380`, `$0400`, `$0480`, laid out by `$A160` from the stage's runs of road
//! `$3D` and gap), a cell being road (`$3D`, painted `$3E`) or a gap, and each frame the game
//! writes the 33 cells from `$64` on into the highway rows of the screen's columns (`$9E95`, two
//! highways a frame, from the column `$24 / 8` rounded, `$9F11`). `$64` steps one cell every 4
//! pixels of scroll when the car is fast (`$9D0A`), so the highways run twice as fast as the city
//! behind them; the ring's columns off the screen keep what was written when they were on it, a
//! highway 128 pixels behind and nothing ahead. Before writing, `$9FAB` puts into each gap cell
//! the city's tile under it (the highway row of the ring as the stage started, kept at
//! `$0500 + 64 h`).
//!
//! So a highway row of the margins is the stage's row at the cells the game would write there:
//! a road cell as it is (painted or not), a gap the city's tile of that ring column. The cell of
//! a screen column is the one the centre shows: the offset between the ring's columns and the
//! stage's cells is the one, near `$64` against `$24`, that the row's centre matches (RAM is read
//! after the frame and the game writes each highway every other frame). A row whose centre
//! matches no offset (the title, the stage's map) is left to the nametables. The other rows are
//! the city, the nametables' ring.

use super::{BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// The decoder.
pub struct CityConnection;

/// CRC-32 of the ROM's data, iNES header excluded.
pub const SOURCE_CRC: u32 = 0xAE86_66B4;

/// The highways' nametable rows (`$9F41`).
const HIGHWAY_ROWS: [u8; 4] = [9, 15, 21, 27];
/// The stage: 4 highways of 128 cells (`$A01C`).
const STAGE: u16 = 0x0300;
const CELLS: i32 = 128;
/// The city's tiles under each highway, 64 columns of the ring (`$9F51`).
const CITY: u16 = 0x0500;
/// A road cell, and one the car painted.
const ROAD: u8 = 0x3D;
const PAINTED: u8 = 0x3E;
/// The ring of two nametables, in tile columns.
const RING: i32 = 64;
/// The scroll (`$25` bit 0 the nametable) and the stage's cell at the column it starts from.
const SCROLL: u16 = 0x0024;
const SCROLL_TABLE: u16 = 0x0025;
const CELL: u16 = 0x0064;
/// The NMI's mode: bit 6 runs the short NMI (no stage, `$83E2`).
const NMI_MODE: u16 = 0x005F;
/// Offsets tried around the RAM's, and the centre's columns checked (the screen's 32 but the
/// first, under the fine scroll).
const SEARCH: i32 = 4;
const CHECKED: std::ops::Range<i32> = 1..31;
/// Columns of the centre that may differ from the stage: a cell the car paints is written to
/// the screen at once (`$3D` to `$3E`), a frame before or after RAM shows it.
const MISMATCHES_ALLOWED: usize = 2;

impl MarginDecoder for CityConnection {
    fn decode_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        let Some(highway) = HIGHWAY_ROWS.iter().position(|&r| r == row.coarse_y()) else {
            return false;
        };
        if memory.ram(NMI_MODE) & 0x40 != 0 {
            return false;
        }
        let left = (i32::from(row.nametable_x()) * 32) + i32::from(row.coarse_x());
        let Some(offset) = centre_offset(memory, *row, highway, left) else {
            return false;
        };
        for column in columns {
            let (shown, palette) = nametable_tile(memory, *row, column);
            let tile = stage_tile(memory, highway, left + column, offset).unwrap_or(shown);
            out.push(DecodedTile {
                column,
                tile,
                palette,
            });
        }
        true
    }
}

/// The game's offset from ring columns to stage cells now: `$64` at the column the scroll starts
/// from (`$9F11`: `$24 / 8`, rounded up from 4).
fn ram_offset(memory: &DecoderMemory<'_>) -> i32 {
    let scroll = memory.ram(SCROLL);
    let column = ((i32::from(scroll >> 3) + i32::from((scroll >> 2) & 1)) & 31)
        + (32 * i32::from(memory.ram(SCROLL_TABLE) & 1));
    i32::from(memory.ram(CELL) & 0x7F) - column
}

/// The offset the row's centre shows: the nearest to the RAM's for which every checked column is
/// what the game writes for its cell.
fn centre_offset(
    memory: &DecoderMemory<'_>,
    row: BackgroundRow,
    highway: usize,
    left: i32,
) -> Option<i32> {
    let base = ram_offset(memory);
    let mut best: Option<(usize, i32)> = None;
    for step in 0..=(2 * SEARCH) {
        // 0, -1, +1, -2, +2...
        let delta = if step % 2 == 0 { -(step / 2) } else { (step + 1) / 2 };
        let offset = base + delta;
        let mismatches = CHECKED
            .clone()
            .filter(|&column| {
                stage_tile(memory, highway, left + column, offset)
                    != Some(nametable_tile(memory, row, column).0)
            })
            .count();
        if mismatches <= MISMATCHES_ALLOWED && best.is_none_or(|(least, _)| mismatches < least) {
            best = Some((mismatches, offset));
        }
    }
    best.map(|(_, offset)| offset)
}

/// What the game writes at ring column `plane` (any instance) of highway `highway` with that
/// offset: the cell's road, or the city's tile there for a gap.
fn stage_tile(memory: &DecoderMemory<'_>, highway: usize, plane: i32, offset: i32) -> Option<u8> {
    let cell = (plane + offset).rem_euclid(CELLS);
    let highway = u16::try_from(highway).ok()?;
    let value = memory.ram(STAGE + (highway * 128) + u16::try_from(cell).ok()?);
    if value == ROAD || value == PAINTED {
        return Some(value);
    }
    let city = u16::try_from(plane.rem_euclid(RING)).ok()?;
    Some(memory.ram(CITY + (highway * 64) + city))
}

/// The nametable's tile and sub-palette at screen column `column` of the row.
fn nametable_tile(memory: &DecoderMemory<'_>, row: BackgroundRow, column: i32) -> (u8, u8) {
    let plane = (i32::from(row.nametable_x()) * 32) + i32::from(row.coarse_x()) + column;
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // 0..64.
    let plane = plane.rem_euclid(RING) as u16;
    let table = 0x2000 | ((plane >> 5) << 10);
    let tile_row = u16::from(row.coarse_y());
    let tile_column = plane & 31;
    let tile = (memory.nametable)(table | (tile_row << 5) | tile_column);
    let attribute =
        (memory.nametable)(table | 0x03C0 | ((tile_row >> 2) << 3) | (tile_column >> 2));
    let shift = ((tile_row & 2) << 1) | (tile_column & 2);
    (tile, (attribute >> shift) & 3)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A stage whose top highway is road on cells 0-63 and a gap on 64-127, the city's tiles
    /// `$80 + column`, the scroll at 0 with `$64` = 10, and a nametable showing it.
    fn ram() -> Vec<u8> {
        let mut ram = vec![0u8; 0x800];
        for cell in 0..128 {
            ram[0x300 + cell] = if cell < 64 { ROAD } else { 0x40 };
        }
        for column in 0..64u8 {
            ram[0x500 + usize::from(column)] = 0x80 + column;
        }
        ram[0x64] = 10;
        ram
    }

    fn shown(ram: &[u8], address: u16) -> u8 {
        let plane = i32::from((address >> 10) & 1) * 32 + i32::from(address & 31);
        if (address >> 5) & 31 == 9 && address & 0x3FF < 0x3C0 {
            stage_tile(&memory_of(ram, &|_| 0), 0, plane, 10).unwrap_or(0)
        } else {
            0
        }
    }

    fn memory_of<'a>(ram: &'a [u8], nametable: &'a dyn Fn(u16) -> u8) -> DecoderMemory<'a> {
        DecoderMemory {
            ram,
            prg_ram: &[],
            prg_rom: &[],
            nametable,
            nametable_written: &|_| 0,
        }
    }

    #[test]
    fn the_margins_follow_the_stage_from_the_centre() {
        let ram = ram();
        let nametable = |address: u16| shown(&ram, address);
        let memory = memory_of(&ram, &nametable);
        let row = BackgroundRow { line: 72, v: 9 << 5, fine_x: 0 };
        let mut out = Vec::new();
        assert!(CityConnection.decode_row(&memory, &row, &mut (32..=48), &mut out));
        // Column 32: cell 42, road. Column 54 would be cell 64, a gap: the city's tile.
        assert_eq!(out[0].tile, ROAD);
        assert!(out.iter().all(|tile| tile.tile == ROAD));
        let mut out = Vec::new();
        assert!(CityConnection.decode_row(&memory, &row, &mut (-16..0), &mut out));
        // Column -16: cell -6 = 122, a gap: the city's tile of ring column 48.
        assert_eq!(out[0].tile, 0x80 + 48);
        // Column -1: cell 9, road.
        assert_eq!(out[15].tile, ROAD);
    }

    #[test]
    fn a_centre_that_is_not_the_stage_is_left_to_the_nametables() {
        let ram = ram();
        let nametable = |_| 0x24;
        let memory = memory_of(&ram, &nametable);
        let row = BackgroundRow { line: 72, v: 9 << 5, fine_x: 0 };
        assert!(!CityConnection.decode_row(&memory, &row, &mut (32..=48), &mut Vec::new()));
        // Not a highway row.
        let row = BackgroundRow { line: 80, v: 10 << 5, fine_x: 0 };
        assert!(!CityConnection.decode_row(&memory, &row, &mut (32..=48), &mut Vec::new()));
    }
}
