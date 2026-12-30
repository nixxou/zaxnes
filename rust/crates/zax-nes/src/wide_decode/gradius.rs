//! Gradius (USA): the margins of a stage, the left one from what the screen showed.
//!
//! A stage scrolls right by itself (`$98EE`: half a pixel a frame, the camera `$3F:$3E` and its
//! fraction `$3D`) across the ring of two nametables (vertical mirroring). The game draws each
//! column about 144 pixels past the screen's right edge, a few tiles a frame: the 128 pixels right
//! of the screen are in the nametables, but the ring's other columns, left of the screen, already
//! hold columns ahead. So the left margin is drawn from what the screen showed
//! ([`super::history`]), the right one from the nametables. The status bar (nametable rows 27 to
//! 29, drawn after a sprite 0 split) shows nothing beside it, and outside the gameplay state
//! (`$00` = 5) the nametables are left as they are.

use super::history::History;
use super::{resolve_ring, BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// The decoder.
pub struct Gradius {
    history: History,
}

/// The decoder of Gradius (USA).
pub static GRADIUS: Gradius = Gradius { history: History::new() };

/// CRC-32 of the ROM's data, iNES header excluded.
pub const SOURCE_CRC: u32 = 0x350D_835E;
/// Gradius (Europe) and Gradius (Japan): the same RAM (the state, the stage, the camera), the code
/// moved by a few bytes.
pub const EUROPE_CRC: u32 = 0x51C5_1C35;
pub const JAPAN_CRC: u32 = 0xD8EF_F0DF;

const STATE: u16 = 0x0000;
const GAMEPLAY: u8 = 5;
const STAGE: u16 = 0x0019;
const CAMERA_LOW: u16 = 0x003E;
const CAMERA_HIGH: u16 = 0x003F;
/// The status bar's first nametable row.
const STATUS_ROW: u8 = 27;

impl MarginDecoder for Gradius {
    fn decode_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        if memory.ram(STATE) != GAMEPLAY {
            return false;
        }
        if row.coarse_y() >= STATUS_ROW {
            return true;
        }
        let camera = i32::from(memory.ram(CAMERA_LOW)) | (i32::from(memory.ram(CAMERA_HIGH)) << 8);
        let left = resolve_ring(row.ring_x(), 512, camera) - i32::from(row.fine_x);
        let key = u32::from(memory.ram(STAGE));
        self.history.decode(memory, row, key, left >> 3, columns, out);
        true
    }
}
