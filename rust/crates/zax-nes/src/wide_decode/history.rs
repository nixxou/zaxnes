//! What the screen showed, by world column: the margins a game's nametables no longer hold.
//!
//! A game that scrolls one way and draws the columns ahead far past the screen's edge (Gradius:
//! about 144 pixels, into the ring of two nametables) overwrites the columns behind the screen
//! before they leave the 128 pixels a margin shows. Each frame the decoder records the tiles
//! the screen shows, by world column and nametable row; a margin column the screen showed earlier
//! is drawn from the record, one it has not shown (ahead) from the nametables, which hold it.
//! The record is kept for one key (a stage), emptied when the key changes.

use std::collections::HashMap;
use std::sync::Mutex;

use super::{BackgroundRow, DecodedTile, DecoderMemory};

/// The record of one game.
pub struct History {
    inner: Mutex<Option<Record>>,
}

struct Record {
    key: u32,
    tiles: HashMap<(i32, u8), (u8, u8)>,
}

/// More columns than this in the record empties it (a stage far longer than any game's).
const MAX_ENTRIES: usize = 1 << 18;

impl History {
    /// An empty record.
    pub const fn new() -> Self {
        Self { inner: Mutex::new(None) }
    }

    /// Records the 32 columns of the screen of `row`, the first at world column `first` (as
    /// [`History::decode`] does), without writing any margin.
    pub fn record(&self, memory: &DecoderMemory<'_>, row: &BackgroundRow, key: u32, first: i32) {
        let Ok(mut guard) = self.inner.lock() else {
            return;
        };
        let record = guard.get_or_insert_with(|| Record { key, tiles: HashMap::new() });
        if record.key != key || record.tiles.len() > MAX_ENTRIES {
            record.key = key;
            record.tiles.clear();
        }
        let nametable_row = row.coarse_y();
        for column in 0..32 {
            record
                .tiles
                .insert((first + column, nametable_row), nametable_tile(memory, *row, column));
        }
    }

    /// The tile and sub-palette the screen showed at world column `world` of nametable row
    /// `row` of the stage `key`, if it showed it.
    pub fn recorded(&self, key: u32, world: i32, row: u8) -> Option<(u8, u8)> {
        let guard = self.inner.lock().ok()?;
        let record = guard.as_ref().filter(|record| record.key == key)?;
        record.tiles.get(&(world, row)).copied()
    }

    /// Records the 32 columns of the screen of `row`, the first at world column `first`, then
    /// writes the margin columns of `columns`: those left of the screen from the record (else the
    /// nametables), those right of it from the nametables. `key` names the stage.
    pub fn decode(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        key: u32,
        first: i32,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) {
        let Ok(mut guard) = self.inner.lock() else {
            return;
        };
        let record = guard.get_or_insert_with(|| Record { key, tiles: HashMap::new() });
        if record.key != key || record.tiles.len() > MAX_ENTRIES {
            record.key = key;
            record.tiles.clear();
        }
        let nametable_row = row.coarse_y();
        for column in 0..32 {
            record
                .tiles
                .insert((first + column, nametable_row), nametable_tile(memory, *row, column));
        }
        for column in columns {
            let (tile, palette) = if column < 0 {
                record
                    .tiles
                    .get(&(first + column, nametable_row))
                    .copied()
                    .unwrap_or_else(|| nametable_tile(memory, *row, column))
            } else {
                nametable_tile(memory, *row, column)
            };
            out.push(DecodedTile { column, tile, palette });
        }
    }
}

/// The tile and sub-palette the nametables hold at screen column `column` of `row`.
pub(super) fn nametable_tile(memory: &DecoderMemory<'_>, row: BackgroundRow, column: i32) -> (u8, u8) {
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
pub(super) fn nametable_address(row: BackgroundRow, column: i32) -> u16 {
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
    fn a_column_left_behind_comes_from_the_record() {
        let history = History::new();
        // The nametables: tile = plane column, so the record of the first frame is visible.
        let first_frame = |address: u16| (address & 0x1F) as u8 | ((address >> 5) & 0x20) as u8;
        let memory = DecoderMemory {
            ram: &[],
            prg_ram: &[],
            prg_rom: &[],
            nametable: &first_frame,
            nametable_written: &|_| 0,
        };
        let row = BackgroundRow { line: 0, v: 0, fine_x: 0 };
        let mut out = Vec::new();
        history.decode(&memory, &row, 1, 100, &mut (0..0), &mut out);
        // Next frame: 8 columns further, the nametables overwritten with 0xFF.
        let overwritten = DecoderMemory { nametable: &|_| 0xFF, ..memory };
        let row = BackgroundRow { line: 0, v: 8, fine_x: 0 };
        history.decode(&overwritten, &row, 1, 108, &mut (-4..0).chain(32..33), &mut out);
        // World columns 104-107 were the first frame's screen columns 4-7.
        let tiles: Vec<u8> = out.iter().map(|t| t.tile).collect();
        assert_eq!(tiles, vec![4, 5, 6, 7, 0xFF]);
        // Another stage: the record is emptied.
        out.clear();
        history.decode(&overwritten, &row, 2, 108, &mut (-1..0), &mut out);
        assert_eq!(out[0].tile, 0xFF);
    }
}
