//! Blades of Steel (USA): the margins of the rink, from what the screen showed of it.
//!
//! The rink is 832 pixels wide, more than the ring of two nametables side by side (vertical
//! mirroring): the camera `$41:$40` (`$FD`, `$FF` bit 0) goes from 16 to 568, and the game redraws
//! the ring's columns as it scrolls. Each frame the decoder records the tiles of the playfield's
//! rows by world column and nametable row; a margin column is drawn from that record, and stays
//! empty until the screen has shown it (the ring's columns beside the screen can hold columns
//! from elsewhere on the rink), nothing past the rink. Only in play (`$18` = 5; the record is emptied out of play) and on the rows that scroll
//! with the camera: the score bar and the menus keep empty margins. The rink's own drawing data is
//! not read yet (to do: it would fill the margins ahead before the camera has been there).

use std::collections::HashMap;
use std::sync::Mutex;

use super::history::nametable_tile;
use super::{resolve_ring, BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// The decoder.
pub struct BladesOfSteel {
    record: Mutex<Option<HashMap<(i32, u8), (u8, u8)>>>,
}

/// The decoder of Blades of Steel (USA).
pub static BLADES_OF_STEEL: BladesOfSteel = BladesOfSteel { record: Mutex::new(None) };

/// CRC-32 of the ROM's data, iNES header excluded.
pub const SOURCE_CRC: u32 = 0x8AB5_2A24;

const STATE: u16 = 0x0018;
const GAMEPLAY: u8 = 5;
const CAMERA_LOW: u16 = 0x0040;
const CAMERA_HIGH: u16 = 0x0041;
/// The world columns of the rink (the camera's range, 16 to 568, plus a screen).
const RINK_COLUMNS: i32 = 104;

impl MarginDecoder for BladesOfSteel {
    fn decode_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        if memory.ram(STATE) != GAMEPLAY {
            // Out of play (the menus, between games, after a reset): the record is emptied, so a
            // new game or a loaded state starts from what its own screen shows.
            if let Ok(mut guard) = self.record.lock() {
                *guard = None;
            }
            return true;
        }
        if row.coarse_y() >= 30 {
            return true;
        }
        let camera = i32::from(memory.ram(CAMERA_LOW)) | (i32::from(memory.ram(CAMERA_HIGH)) << 8);
        // A row that does not scroll with the camera (the score bar's split) is not the rink.
        let offset = (row.ring_x() - camera).rem_euclid(512);
        if offset > 8 && offset < 504 {
            return true;
        }
        let first = (resolve_ring(row.ring_x(), 512, camera) - i32::from(row.fine_x)) >> 3;
        let Ok(mut guard) = self.record.lock() else {
            return true;
        };
        let record = guard.get_or_insert_with(HashMap::new);
        let nametable_row = row.coarse_y();
        for column in 0..32 {
            let x = first + column;
            if (0..RINK_COLUMNS).contains(&x) {
                record.insert((x, nametable_row), nametable_tile(memory, *row, column));
            }
        }
        for column in columns {
            let x = first + column;
            if !(0..RINK_COLUMNS).contains(&x) {
                continue;
            }
            let Some(&tile) = record.get(&(x, nametable_row)) else {
                continue;
            };
            out.push(DecodedTile {
                column,
                tile: tile.0,
                palette: tile.1,
            });
        }
        true
    }
}
