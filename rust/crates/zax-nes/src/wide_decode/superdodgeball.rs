//! Super Dodge Ball (USA): the margins of the court, which the game draws whole.
//!
//! A match's court is drawn in the two nametables side by side (vertical mirroring) and the
//! camera (`$C4:$C3`, given to the PPU as `$FD` and `$FF` bit 0) scrolls across it between its
//! clamps (`$E500`), never past the ring. So the margins are the court's columns the screen does
//! not show, read from the nametables where the game drew them (world column 0-63 is plane column
//! 0-63), and nothing past the ring's ends. Only during a match (`$C5` bit 7) and on the rows that
//! scroll with the camera: the team names above the court (a split at scroll 0) and the menus keep
//! empty margins.

use super::history::nametable_tile;
use super::{resolve_ring, BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// The decoder.
pub struct SuperDodgeBall;

/// CRC-32 of the ROM's data, iNES header excluded.
pub const SOURCE_CRC: u32 = 0x6899_71F9;
/// The Virtual Console build's: nine bytes differ (the flashes), none the decoder reads.
pub const SOURCE_CRC_VC: u32 = 0xBEBB_4E01;
/// Nekketsu Koukou Dodgeball-bu (Japan), and its Virtual Console build: the same RAM and court.
pub const SOURCE_CRC_JAPAN: u32 = 0x62C6_7984;
/// See [SOURCE_CRC_JAPAN].
pub const SOURCE_CRC_JAPAN_VC: u32 = 0xAED3_8D5A;

const STATE: u16 = 0x00C5;
const MATCH: u8 = 0x80;
const SCROLL_X: u16 = 0x00FD;
const PPU_CTRL: u16 = 0x00FF;
/// The court across, in tile columns: the ring of two nametables.
const COURT: i32 = 64;

impl MarginDecoder for SuperDodgeBall {
    fn decode_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        if memory.ram(STATE) & MATCH == 0 || row.coarse_y() >= 30 {
            return true;
        }
        let camera = i32::from(memory.ram(SCROLL_X)) | (i32::from(memory.ram(PPU_CTRL) & 1) << 8);
        // A row that does not scroll with the camera (the names' split) is not the court.
        let offset = (row.ring_x() - camera).rem_euclid(512);
        if offset > 8 && offset < 504 {
            return true;
        }
        let first = (resolve_ring(row.ring_x(), 512, camera) - i32::from(row.fine_x)) >> 3;
        for column in columns {
            if !(0..COURT).contains(&(first + column)) {
                continue;
            }
            let (tile, palette) = nametable_tile(memory, *row, column);
            out.push(DecodedTile { column, tile, palette });
        }
        true
    }
}
