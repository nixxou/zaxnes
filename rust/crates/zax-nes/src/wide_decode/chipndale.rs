//! Chip 'n Dale Rescue Rangers (USA): the margins of a zone, decoded from its map in PRG-ROM.
//!
//! A zone is a grid of screens of 256 x 240 pixels, `W` screens wide (`$2E`), as the game's own
//! column and row drawers (`$DBEC`, `$DD53`, fixed bank) read it:
//!
//! * the grid's bytes start at the pointer `$32` (the fixed bank): screen `S` of cell
//!   `row * W + column`, 0 for none; the pointer `$34` gives each cell's flags, bit 6 "the camera
//!   may scroll right into this cell", bit 5 "it may scroll left out of it" (bit 7 is the vertical
//!   join);
//! * screen `S` is laid out as 64 bytes at `$8000 + 64 (S - 1)` of PRG bank 0 (bank 1 when the
//!   zone's tile bank `$36` is 6 or more): 8 rows of 8 blocks of 32 x 32 pixels, row first (the
//!   eighth row only half shown);
//! * block `b` is four metatiles of 16 x 16 pixels at `$B6E0 + 4 b` of bank `$36` (top left, top
//!   right, bottom left, bottom right); metatile `m` is CHR tiles `$BAE0 + m` (top left), `$BBE0
//!   + m` (top right), `$BCE0 + m` (bottom left), `$BDE0 + m` (bottom right), its sub-palette the
//!   low two bits of `$BEE0 + m`.
//!
//! The camera is `$FD:$FC` across (screen column and pixel) and `$FB:$FA` down (screen row and
//! line, 0-239); the PPU's plane is two nametables side by side, the vertical scroll the line
//! itself. A margin shows the cells the camera's own row of cells joins across (flags), so the
//! screen of another passage, which the camera never shows from there, stays empty. A margin's
//! column the nametables still hold for that very place (the ring of two screens) shows what the
//! game drew there, a crate taken away included. Where the map has no screen at all (a cell of
//! screen 0, or off the grid) the margin goes on with the block that fills most of that row of
//! blocks on the screen the camera shows: the game's backdrop colour is black, its sky a block
//! (zone A's shaft, alone on its row of the map, had black squares beside it). Those fillers
//! follow the pack's `margin_fill` option.

use super::megaman::{nametable_address, nametable_tile};
use super::{
    resolve_ring, BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder, FILLER_TILE,
};

/// The decoder.
pub struct ChipNDale;

/// CRC-32 of the ROM's data, iNES header excluded.
pub const SOURCE_CRC: u32 = 0x8BF2_9CB6;
/// CRC-32 of Chip 'n Dale Rescue Rangers (Europe)'s data: the same code and map format.
pub const SOURCE_CRC_EUROPE: u32 = 0x84F7_FC31;
/// CRC-32 of Chip to Dale no Daisakusen (Japan)'s data: the same code and map format.
pub const SOURCE_CRC_JAPAN: u32 = 0xD923_EB5B;
/// CRC-32 of the Disney Afternoon Collection's ROM (World): the USA's, 31 bytes apart.
pub const SOURCE_CRC_WORLD: u32 = 0x9E8A_45B7;

const ZONE: u16 = 0x0031;
const GRID: u16 = 0x0032;
const FLAGS: u16 = 0x0034;
const TILE_BANK: u16 = 0x0036;
const WIDTH: u16 = 0x002E;
const CAMERA_X: u16 = 0x00FC;
const CAMERA_SCREEN_X: u16 = 0x00FD;
const CAMERA_Y: u16 = 0x00FA;
const CAMERA_SCREEN_Y: u16 = 0x00FB;

const BANK_SIZE: usize = 0x4000;
const FIXED_BANK: usize = 7;
const BLOCKS: usize = 0x36E0;
const TILES: [usize; 4] = [0x3AE0, 0x3BE0, 0x3CE0, 0x3DE0];
const PALETTES: usize = 0x3EE0;
/// The zones' maps (`$E287` and up hold 15 entries; the last ones are the ending's).
const ZONES: u8 = 15;

/// The screen's columns, checked against the nametables: a row is the map's when three quarters
/// of them show it. A few may not: a crate or an apple taken away is drawn over with what lies
/// behind it, the map keeping it (at the start of zone A, Chip had taken three: two of four
/// checked columns differed, the row was refused and its margins left to the stale ring).
const CHECKED_COLUMNS: i32 = 32;

/// What the decoder reads of a frame: the zone's map and camera.
struct Zone<'a> {
    rom: &'a [u8],
    grid: usize,
    flags: usize,
    width: i32,
    layouts: &'a [u8],
    tiles: &'a [u8],
    camera_x: i32,
    camera_y: i32,
}

impl<'a> Zone<'a> {
    fn read(memory: &DecoderMemory<'a>) -> Option<Self> {
        if memory.ram(ZONE) >= ZONES {
            return None;
        }
        let pointer = |at: u16| u16::from(memory.ram(at)) | (u16::from(memory.ram(at + 1)) << 8);
        let fixed = |address: u16| -> Option<usize> {
            let offset = usize::from(address.checked_sub(0xC000)?);
            Some((FIXED_BANK * BANK_SIZE) + offset)
        };
        let rom = memory.prg_rom;
        let grid = fixed(pointer(GRID))?;
        let flags = fixed(pointer(FLAGS))?;
        let bank = usize::from(memory.ram(TILE_BANK));
        let layout_bank = usize::from(bank >= 6);
        let layouts = rom.get(layout_bank * BANK_SIZE..(layout_bank + 1) * BANK_SIZE)?;
        let tiles = rom.get(bank * BANK_SIZE..(bank + 1) * BANK_SIZE)?;
        let width = i32::from(memory.ram(WIDTH));
        if width == 0 {
            return None;
        }
        let camera_x =
            (i32::from(memory.ram(CAMERA_SCREEN_X)) << 8) | i32::from(memory.ram(CAMERA_X));
        let camera_y =
            (i32::from(memory.ram(CAMERA_SCREEN_Y)) * 240) + i32::from(memory.ram(CAMERA_Y));
        Some(Self {
            rom,
            grid,
            flags,
            width,
            layouts,
            tiles,
            camera_x,
            camera_y,
        })
    }

    /// The cell at grid column `column`, grid row `row`, if on the map.
    fn cell(&self, column: i32, row: i32) -> Option<usize> {
        if column < 0 || column >= self.width || row < 0 {
            return None;
        }
        usize::try_from((row * self.width) + column).ok()
    }

    fn screen(&self, cell: usize) -> u8 {
        self.rom.get(self.grid + cell).copied().unwrap_or(0)
    }

    fn flags(&self, cell: usize) -> u8 {
        self.rom.get(self.flags + cell).copied().unwrap_or(0)
    }

    /// Whether the cells of columns `column` and `column + 1` of grid row `row` are one passage
    /// (the camera may scroll between them).
    fn joined(&self, column: i32, row: i32) -> bool {
        match (self.cell(column, row), self.cell(column + 1, row)) {
            (Some(left), Some(right)) => {
                self.screen(left) != 0 && self.screen(right) != 0 && self.flags(right) & 0x60 != 0
            }
            _ => false,
        }
    }

    /// Whether grid column `column` of grid row `row` belongs to the passage the camera shows on
    /// that row (screen columns `first..=last` of the camera).
    fn shown(&self, column: i32, row: i32, first: i32, last: i32) -> bool {
        if (first..=last).contains(&column) {
            return true;
        }
        if column < first {
            (column..first).all(|c| self.joined(c, row))
        } else {
            (last..column).all(|c| self.joined(c, row))
        }
    }

    /// Whether the map holds a screen at world tile column `column`, world tile row `tile_row`:
    /// a cell off the grid or of screen 0 has nothing, the game never draws there.
    fn has_screen(&self, column: i32, tile_row: i32) -> bool {
        if column < 0 || tile_row < 0 {
            return false;
        }
        self.cell(column >> 5, tile_row / 30)
            .is_some_and(|cell| self.screen(cell) != 0)
    }

    /// The block that fills most of row `block_row` (0-7) of screen `screen`'s blocks (the
    /// lowest of the most frequent ones).
    fn filler_block(&self, screen: u8, block_row: usize) -> Option<u8> {
        let layout = 64 * usize::from(screen.checked_sub(1)?) + (8 * block_row);
        let blocks = self.layouts.get(layout..layout + 8)?;
        let mut counts = [0u8; 256];
        for &block in blocks {
            counts[usize::from(block)] += 1;
        }
        let best = blocks.iter().max_by_key(|&&block| {
            (counts[usize::from(block)], std::cmp::Reverse(block))
        })?;
        Some(*best)
    }

    /// CHR tile and sub-palette of block `block` at tile `x`, `y` of its screen (0-31, 0-29).
    fn block_tile(&self, block: u8, x: i32, y: i32) -> Option<(u8, u8)> {
        #[allow(clippy::cast_sign_loss)] // One bit each.
        let quarter = (((y >> 1) & 1) * 2 + ((x >> 1) & 1)) as usize;
        let metatile = usize::from(*self.tiles.get(BLOCKS + (4 * usize::from(block)) + quarter)?);
        #[allow(clippy::cast_sign_loss)] // One bit each.
        let corner = ((y & 1) * 2 + (x & 1)) as usize;
        let tile = *self.tiles.get(TILES[corner] + metatile)?;
        let palette = *self.tiles.get(PALETTES + metatile)? & 3;
        Some((tile, palette))
    }

    /// The block at world tile column `column`, world tile row `tile_row` (30 to a screen row)
    /// and the tile's place in its screen, `None` off the map.
    fn block_at(&self, column: i32, tile_row: i32) -> Option<(u8, i32, i32)> {
        if column < 0 || tile_row < 0 {
            return None;
        }
        let cell = self.cell(column >> 5, tile_row / 30)?;
        let screen = usize::from(self.screen(cell));
        if screen == 0 {
            return None;
        }
        let x = column & 31;
        let y = tile_row % 30;
        let layout = 64 * (screen - 1);
        #[allow(clippy::cast_sign_loss)] // 0..8 each.
        let block_at = layout + (((y >> 2) * 8) + (x >> 2)) as usize;
        Some((*self.layouts.get(block_at)?, x, y))
    }

    /// CHR tile and sub-palette at world tile column `column`, world tile row `tile_row` (30 to a
    /// screen row), `None` off the map.
    fn tile_at(&self, column: i32, tile_row: i32) -> Option<(u8, u8)> {
        let (block, x, y) = self.block_at(column, tile_row)?;
        self.block_tile(block, x, y)
    }

    /// Whether the map puts a thing Chip can take away at world tile column `column`, world tile
    /// row `tile_row`: a metatile of terrain type 1 (a crate), $E (a flower box) or $F (the lab's
    /// crates), the high nibble of `$BEE0 + m` the game's terrain ring keeps (`$DFBF`).
    fn takeable_at(&self, column: i32, tile_row: i32) -> bool {
        self.block_at(column, tile_row)
            .and_then(|(block, x, y)| {
                #[allow(clippy::cast_sign_loss)] // One bit each.
                let quarter = (((y >> 1) & 1) * 2 + ((x >> 1) & 1)) as usize;
                let metatile = self.tiles.get(BLOCKS + (4 * usize::from(block)) + quarter)?;
                self.tiles.get(PALETTES + usize::from(*metatile)).copied()
            })
            .is_some_and(|byte| matches!(byte >> 4, 0x1 | 0xE | 0xF))
    }
}

/// Whether screen column `column` of the nametables holds world tile column `world`, not an
/// older column of the ring (Mega Man 2's rule, `megaman::column_is_current`, made stricter):
/// most of its 30 rows show the map ([`MATCHING_ROWS`]) and no row that differs is older than the
/// newest that matches (a crate taken away, a block drawn over). With 4 matching rows
/// enough, a ring's column the game never drew for this place (its other instance off the map,
/// the lab's right end) passed: blank rows left from an old clear matched the map's blank wall,
/// junk written later below them passed for a change, and the margin showed it (owner's movie
/// mv5).
fn column_is_current(
    memory: &DecoderMemory<'_>,
    row: BackgroundRow,
    column: i32,
    world: i32,
    tile_at: &dyn Fn(i32, i32) -> Option<(u8, u8)>,
    takeable_at: &dyn Fn(i32, i32) -> bool,
) -> bool {
    let mut newest_match = 0u32;
    let mut oldest_difference = u32::MAX;
    let mut matching = 0;
    let mut taken = 0;
    let mut other_differences = 0;
    for tile_row in 0i32..30 {
        #[allow(clippy::cast_sign_loss, clippy::cast_possible_truncation)] // 0..30.
        let v = (row.v & !0x03E0) | ((tile_row as u16) << 5);
        let address = nametable_address(BackgroundRow { v, ..row }, column);
        let written = (memory.nametable_written)(address);
        let same =
            tile_at(world, tile_row).is_some_and(|(tile, _)| (memory.nametable)(address) == tile);
        if same {
            matching += 1;
            newest_match = newest_match.max(written);
        } else if takeable_at(world, tile_row) {
            taken += 1;
        } else {
            other_differences += 1;
            oldest_difference = oldest_difference.min(written);
        }
    }
    // A thing taken away (a crate, a box) is no difference: the game draws the column without
    // the ones already taken, or clears them later. The other rows that differ were written
    // after the newest that matches (a block drawn over), or with it; not before it, a few rows
    // of the map drawn over an older column. Since a state load the times are 0, unknown until
    // the game draws the column again: then only taken things may differ (after a roll back in
    // the diner, rows that had lost five crates were refused, black bars in the margins, and a
    // count alone let a wall column of another place through, owner's movie mv6).
    let times_known = newest_match > 0;
    matching + taken >= MATCHING_ROWS
        && matching > 0
        && (other_differences == 0
            || (times_known && oldest_difference.saturating_add(1) >= newest_match))
}

/// The rows of 30 a current column shows as the map has them, at least: a crate taken away
/// changes two of them.
const MATCHING_ROWS: usize = 24;

impl MarginDecoder for ChipNDale {
    fn decode_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        let coarse_y = i32::from(row.coarse_y());
        if coarse_y >= 30 {
            return false;
        }
        let Some(zone) = Zone::read(memory) else {
            return false;
        };
        // The row's place: across, the instance of its pixel on the plane of two nametables
        // nearest the camera; down, its tile row among the 30 of a screen row nearest the
        // camera's line plus the row's.
        let left = resolve_ring(row.ring_x(), 512, zone.camera_x);
        let first_column = left >> 3;
        let estimate = zone.camera_y + row.line - 4;
        let world_y = resolve_ring(coarse_y * 8, 240, estimate);
        let tile_row = world_y.div_euclid(8);
        // The world tile row each of the nametables' 30 rows shows on the camera's screen.
        let top = zone.camera_y - (zone.camera_y % 240);
        let line = zone.camera_y % 240;
        let nametable_row = |tile_row: i32| {
            let y = tile_row * 8;
            (top + y + if y + 7 < line { 240 } else { 0 }) >> 3
        };
        let layout_at = |world: i32, tile_row: i32| zone.tile_at(world, nametable_row(tile_row));
        let takeable_at =
            |world: i32, tile_row: i32| zone.takeable_at(world, nametable_row(tile_row));
        // A column of the centre shows the map when its tile is the map's or the map has a thing
        // Chip can take away there (a crate, a box): in the diner, Chip had taken enough of them
        // on one row for the plain count to refuse it, and its margins were black bars (owner's
        // movie mv6).
        let matching = (0..CHECKED_COLUMNS)
            .filter(|&column| {
                let world = first_column + column;
                zone.takeable_at(world, tile_row)
                    || zone.tile_at(world, tile_row).is_some_and(|(tile, _)| {
                        (memory.nametable)(nametable_address(*row, column)) == tile
                    })
            })
            .count();
        if i32::try_from(matching).unwrap_or(0) * 4 < CHECKED_COLUMNS * 3 {
            return false;
        }
        let grid_row = tile_row.div_euclid(30);
        let first = zone.camera_x >> 8;
        let last = (zone.camera_x + 255) >> 8;
        // For the places the map has no screen for, the block that fills most of this row of
        // blocks on the screen the camera shows: sky beside the sky, the fence beside the fence,
        // the pavement beside the pavement.
        #[allow(clippy::cast_sign_loss)] // 0..8.
        let block_row = (tile_row.rem_euclid(30) >> 2) as usize;
        let filler = (first..=last)
            .filter_map(|column| zone.cell(column, grid_row))
            .map(|cell| zone.screen(cell))
            .find(|&screen| screen != 0)
            .and_then(|screen| zone.filler_block(screen, block_row));
        for column in columns {
            let world = first_column + column;
            // No screen there (Chip climbing the shaft of zone A, alone on its row of the map):
            // the camera's screen's filler block goes on, not a black hole.
            if !zone.has_screen(world, tile_row) {
                let (x, y) = (world & 31, tile_row.rem_euclid(30));
                if let Some((tile, palette)) = filler.and_then(|block| zone.block_tile(block, x, y))
                {
                    out.push(DecodedTile {
                        column,
                        tile,
                        palette: palette | FILLER_TILE,
                    });
                }
                continue;
            }
            if !zone.shown(world >> 5, grid_row, first, last) {
                continue;
            }
            // A column the nametables hold for this very place shows what the game drew there
            // (a crate taken away, a block broken); its colours are the map's.
            let layout = zone.tile_at(world, tile_row);
            let decoded = if column_is_current(memory, *row, column, world, &layout_at, &takeable_at)
            {
                // The map's colours where the game drew the map's tile, the nametables' where
                // it drew another: the lab's metatile $E0 (tiles $EE $EF $FE $FF, sub-palette 2)
                // is drawn over with the wall in sub-palette 3, and the wall tile in the map's
                // sub-palette 2 was a brown square in the margins (owner's movie mv5).
                let (tile, palette) = nametable_tile(memory, *row, column);
                Some(match layout {
                    Some((map_tile, map_palette)) if map_tile == tile => (tile, map_palette),
                    _ => (tile, palette),
                })
            } else {
                layout
            };
            if let Some((tile, palette)) = decoded {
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

#[cfg(test)]
mod tests {
    use super::*;

    fn zone<'a>(rom: &'a [u8], layouts: &'a [u8], tiles: &'a [u8]) -> Zone<'a> {
        Zone {
            rom,
            grid: 0,
            flags: 16,
            width: 3,
            layouts,
            tiles,
            camera_x: 256,
            camera_y: 0,
        }
    }

    #[test]
    fn tiles_go_through_screens_blocks_and_metatiles() {
        // Grid: one row of three screens, 0 (none), 1, 2; flags: 2 joins 1.
        let mut rom = vec![0u8; 32];
        rom[1] = 1;
        rom[2] = 2;
        rom[16 + 2] = 0x40;
        let mut layouts = vec![0u8; 128];
        // Screen 2, block row 1, block column 3: block 5.
        layouts[64 + 8 + 3] = 5;
        let mut tiles = vec![0u8; BANK_SIZE];
        // Block 5's bottom right metatile: 9.
        tiles[BLOCKS + 20 + 3] = 9;
        tiles[TILES[3] + 9] = 0x77;
        tiles[TILES[0] + 9] = 0x44;
        tiles[PALETTES + 9] = 0xF2;
        let zone = zone(&rom, &layouts, &tiles);
        // World column 64 + 12 + 3 (screen 2, block column 3, right half, right tile), row 4 + 3.
        assert_eq!(zone.tile_at(64 + 15, 7), Some((0x77, 2)));
        assert_eq!(zone.tile_at(64 + 14, 6), Some((0x44, 2)));
        assert_eq!(zone.tile_at(5, 0), None);
        assert!(zone.joined(1, 0));
        assert!(!zone.joined(0, 0));
        assert!(zone.shown(2, 0, 1, 1));
        assert!(!zone.shown(0, 0, 1, 1));
        // Screen 0 and off the grid: nothing there.
        assert!(!zone.has_screen(5, 0));
        assert!(!zone.has_screen(-1, 0));
        assert!(!zone.has_screen(96, 0));
        assert!(zone.has_screen(64 + 15, 7));
        // Screen 2's block row 1 is all block 0 but one block 5: block 0 fills it.
        assert_eq!(zone.filler_block(2, 1), Some(0));
        assert_eq!(zone.filler_block(0, 1), None);
    }
}
