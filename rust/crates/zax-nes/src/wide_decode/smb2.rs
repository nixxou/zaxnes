//! Super Mario Bros. 2 (USA) and its Rev 1: the margins of an area, decoded from its tile map in
//! PRG-RAM.
//!
//! The game lays a whole area out in PRG-RAM before it starts (`DecodedLevelData`, `$6000`) and
//! keeps it up to date as things are pulled up or bombed; the nametables only show the screen
//! around the camera. An area is up to 10 pages of `$F0` bytes, 15 rows of 16 metatiles of
//! 16 x 16 pixels, row first: page `p` at `$6000 + $F0 p` (`DecodedLevelPageStart`). A horizontal
//! area puts its pages side by side (`IsHorizontalLevel`, `$EC`, non-zero), `CurrentLevelPages`
//! (`$053F`) the last one; the camera's x is `ScreenBoundaryLeftHi:Lo` (`$04BE`:`$04C0`).
//!
//! A metatile `t` is four CHR tiles, `TileQuads[t >> 6] + 4 (t & $3F)` (top left, top right,
//! bottom left, bottom right), the four tables' pointers at `TileQuadPointersLo`/`Hi` of the fixed
//! bank (`$F7E9`, the same in both builds), and its sub-palette is `t >> 6`.
//!
//! A vertical area is one page wide and the game wraps it there: what is past the screen's right
//! edge is its left edge. The margins show the screen's own columns, from the nametables, on the
//! same row.
//!
//! The decoder checks itself against the PPU: a row whose centre does not show what the tile map
//! gives (the title, the character select, a jar or subspace, the bonus chance, a transition)
//! is left to the nametables.

use super::{resolve_ring, BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// The decoder of Super Mario Bros. 2 (USA) and its Rev 1.
pub struct SuperMarioBros2;

/// CRC-32 of the ROM's data, iNES header excluded: Super Mario Bros. 2 (USA) (PRG0).
pub const SOURCE_CRC: u32 = 0x57AC_67AF;
/// The same of Super Mario Bros. 2 (USA) (Rev 1): the same RAM and tables.
pub const SOURCE_CRC_REV1: u32 = 0xCA59_4ACE;

const SCREEN_LEFT_HI: u16 = 0x04BE;
const SCREEN_LEFT_LO: u16 = 0x04C0;
const IS_HORIZONTAL: u16 = 0x00EC;
const LEVEL_PAGES: u16 = 0x053F;

/// `TileQuadPointersLo` (then `Hi`) in the fixed bank, the last 16 KiB of the PRG-ROM.
const TILE_QUAD_POINTERS: usize = 0x37E9;
const FIXED_BANK: usize = 0x4000;

const PAGE_BYTES: usize = 0xF0;
const PAGES: i32 = 10;
/// Tile rows of an area (15 rows of 16 x 16).
const AREA_ROWS: i32 = 30;

/// Screen columns whose tiles are checked against the nametables.
const CHECKED: [i32; 4] = [3, 11, 19, 27];

/// One horizontal area as the decoder reads it this frame.
struct Area<'a> {
    tiles: &'a [u8],
    /// The four quad tables, as slices of the PRG-ROM.
    quads: [&'a [u8]; 4],
    /// Its last page.
    last_page: i32,
}

impl Area<'_> {
    fn of<'a>(memory: &DecoderMemory<'a>) -> Option<Area<'a>> {
        if memory.ram(IS_HORIZONTAL) == 0 {
            return None;
        }
        let rom = memory.prg_rom;
        let fixed = rom.len().checked_sub(FIXED_BANK)?;
        let pointers = fixed + TILE_QUAD_POINTERS;
        let mut quads: [&[u8]; 4] = [&[]; 4];
        for (table, quad) in quads.iter_mut().enumerate() {
            let pointer =
                u16::from_le_bytes([*rom.get(pointers + table)?, *rom.get(pointers + 4 + table)?]);
            let at = fixed + usize::from(pointer.checked_sub(0xC000)?);
            *quad = rom.get(at..at + 0x100)?;
        }
        let tiles = memory.prg_ram.get(..PAGES as usize * PAGE_BYTES)?;
        let last_page = i32::from(memory.ram(LEVEL_PAGES)).min(PAGES - 1);
        Some(Area {
            tiles,
            quads,
            last_page,
        })
    }

    /// CHR tile and sub-palette of area tile column `column`, tile row `row` (0-29); `None`
    /// outside the area.
    fn tile_at(&self, column: i32, row: i32) -> Option<(u8, u8)> {
        if column < 0 || !(0..AREA_ROWS).contains(&row) {
            return None;
        }
        let page = column >> 5;
        if page > self.last_page {
            return None;
        }
        let at = (usize::try_from(page).ok()? * PAGE_BYTES)
            + (usize::try_from(row >> 1).ok()? * 16)
            + usize::try_from((column >> 1) & 15).ok()?;
        let tile = *self.tiles.get(at)?;
        let quarter = usize::try_from(((row & 1) << 1) | (column & 1)).ok()?;
        let pattern =
            *self.quads[usize::from(tile >> 6)].get((usize::from(tile & 0x3F) * 4) + quarter)?;
        Some((pattern, tile >> 6))
    }

    /// Whether the PPU shows the tile map at `row` (area tile column `first` at its left edge),
    /// checked at a few columns of the centre; one may lag behind a tile the game just changed.
    fn shows(&self, memory: &DecoderMemory<'_>, row: BackgroundRow, first: i32) -> bool {
        let tile_row = i32::from(row.coarse_y());
        let differing = CHECKED
            .iter()
            .filter(|&&column| {
                self.tile_at(first + column, tile_row).map(|(tile, _)| tile)
                    != Some((memory.nametable)(nametable_address(row, column)))
            })
            .count();
        differing <= 1
    }
}

/// The area tile column at the left edge of `row`, the camera's x picking the instance.
fn first_column(memory: &DecoderMemory<'_>, row: BackgroundRow) -> i32 {
    let camera =
        (i32::from(memory.ram(SCREEN_LEFT_HI)) << 8) | i32::from(memory.ram(SCREEN_LEFT_LO));
    resolve_ring(row.ring_x() & 0xFF, 256, camera) >> 3
}

impl MarginDecoder for SuperMarioBros2 {
    fn decode_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        if memory.ram(IS_HORIZONTAL) == 0 {
            // A vertical area wraps: the margins are the screen's own columns.
            if row.fine_x != 0 || row.coarse_x() != 0 {
                return false;
            }
            for column in columns {
                let (tile, palette) = nametable_tile(memory, *row, column.rem_euclid(32));
                out.push(DecodedTile {
                    column,
                    tile,
                    palette,
                });
            }
            return true;
        }
        let Some(area) = Area::of(memory) else {
            return false;
        };
        let tile_row = i32::from(row.coarse_y());
        if !(0..AREA_ROWS).contains(&tile_row) {
            return false;
        }
        let first = first_column(memory, *row);
        if !area.shows(memory, *row, first) {
            return false;
        }
        for column in columns {
            if let Some((tile, palette)) = area.tile_at(first + column, tile_row) {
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

/// The tile and sub-palette the nametables hold at screen column `column` of `row`.
fn nametable_tile(memory: &DecoderMemory<'_>, row: BackgroundRow, column: i32) -> (u8, u8) {
    let address = nametable_address(row, column);
    let tile = (memory.nametable)(address);
    let table = address & 0x2C00;
    let tile_column = address & 0x1F;
    let tile_row = (address >> 5) & 0x1F;
    let attribute =
        (memory.nametable)(table | 0x03C0 | ((tile_row >> 2) << 3) | (tile_column >> 2));
    let shift = ((tile_row & 2) << 1) | (tile_column & 2);
    (tile, (attribute >> shift) & 3)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tiles_come_from_the_pages_and_the_quads() {
        let mut tiles = vec![0u8; PAGES as usize * PAGE_BYTES];
        // Page 1, row 7, column 5: metatile $45 (table 1, entry 5, sub-palette 1).
        tiles[PAGE_BYTES + (7 * 16) + 5] = 0x45;
        let mut table = vec![0u8; 0x100];
        table[5 * 4..5 * 4 + 4].copy_from_slice(&[0x10, 0x11, 0x12, 0x13]);
        let empty = vec![0u8; 0x100];
        let area = Area {
            tiles: &tiles,
            quads: [&empty, &table, &empty, &empty],
            last_page: 1,
        };
        // Tile column 32 + 10 = 42 is the left half of column 5 of page 1; tile row 14 the top
        // half of row 7.
        assert_eq!(area.tile_at(42, 14), Some((0x10, 1)), "top left");
        assert_eq!(area.tile_at(43, 14), Some((0x11, 1)), "top right");
        assert_eq!(area.tile_at(42, 15), Some((0x12, 1)), "bottom left");
        assert_eq!(area.tile_at(43, 15), Some((0x13, 1)), "bottom right");
        assert_eq!(area.tile_at(-1, 0), None, "left of the area");
        assert_eq!(area.tile_at(64, 0), None, "past its last page");
        assert_eq!(area.tile_at(0, 30), None, "below it");
    }
}
