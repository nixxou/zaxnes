//! Life Force (USA): the margins of the horizontal stages, the left one from what the screen
//! showed.
//!
//! A horizontal stage scrolls right by itself (`$DF8E`: the camera `$44:$43`, its fraction `$42`)
//! across the ring of two nametables (vertical mirroring), the engine of Gradius's: the game
//! draws each column ahead of the screen's right edge, so the right margin is in the nametables,
//! while the ring's columns left of the screen already hold columns ahead. The left margin is
//! drawn from what the screen showed ([`super::history`]), the right one from the nametables. The
//! vertical stages (2, 4 and 6: `$30` odd) scroll up, one screen wide, and keep empty margins, as
//! does everything outside the gameplay state (`$18` = 5: the title and the intros).

use super::history::History;
use super::{resolve_ring, BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// The decoder.
pub struct LifeForce {
    history: History,
}

/// The decoder of Life Force (USA).
pub static LIFE_FORCE: LifeForce = LifeForce { history: History::new() };

/// CRC-32 of the ROM's data, iNES header excluded.
pub const SOURCE_CRC: u32 = 0xC4BC_85A2;

/// The other builds with the same engine and RAM (the decoder reads only RAM and the nametables):
/// Rev 1, Europe's Virtual Console build, Europe.
pub const OTHER_CRCS: [u32; 3] = [0x4061_D767, 0xD1DF_88C6, 0x7002_FE8D];

const STATE: u16 = 0x0018;
const GAMEPLAY: u8 = 5;
const STAGE: u16 = 0x0030;
const CAMERA_LOW: u16 = 0x0043;
const CAMERA_HIGH: u16 = 0x0044;
/// The status bar's nametable row (the score lines are drawn under the playfield).
const STATUS_ROW: u8 = 29;

impl MarginDecoder for LifeForce {
    fn decode_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        if memory.ram(STATE) != GAMEPLAY {
            return true;
        }
        if memory.ram(STAGE) & 1 != 0 || row.coarse_y() >= STATUS_ROW {
            return true;
        }
        let camera = i32::from(memory.ram(CAMERA_LOW)) | (i32::from(memory.ram(CAMERA_HIGH)) << 8);
        let left = resolve_ring(row.ring_x(), 512, camera) - i32::from(row.fine_x);
        let key = u32::from(memory.ram(STAGE));
        self.history.decode(memory, row, key, left >> 3, columns, out);
        true
    }
}
