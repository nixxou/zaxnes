//! Ice Hockey (USA): the margins of the rink, which the game draws whole.
//!
//! The rink is 512 pixels wide: the game draws all of it in the two nametables side by side
//! (vertical mirroring) when a game starts, and scrolls across it (`$C606`: the camera `$FD`, 0 to
//! 255, follows the puck; never past either end). Its two ends are the rink's boards: there is
//! nothing past them. So the margins are the rink's columns the screen does not show, read from
//! the nametables where the game drew them (world column 0-63 is plane column 0-63), and nothing
//! past the boards. Only with the rink on screen (`$08` from 2: face-offs, play, goals, the periods'
//! ends): the title, the menus and the line-ups (`$08` 0) keep empty margins.

use super::{resolve_ring, BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// The decoder.
pub struct IceHockey;

/// CRC-32 of the ROM's data, iNES header excluded.
pub const SOURCE_CRC: u32 = 0xAE64_CA77;

const STATE: u16 = 0x0008;
/// The title, the menus and the line-ups are state 0 (and 1); the rink from 2 on (the attract
/// game is 3).
const FIRST_PLAY_STATE: u8 = 0x02;
const CAMERA: u16 = 0x00FD;
/// The rink across, in tile columns: the ring of two nametables.
const RINK: i32 = 64;

impl MarginDecoder for IceHockey {
    fn decode_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        if memory.ram(STATE) < FIRST_PLAY_STATE || row.coarse_y() >= 30 {
            return true;
        }
        let camera = i32::from(memory.ram(CAMERA));
        let ring_left = i32::from(row.nametable_x()) * 32 + i32::from(row.coarse_x());
        let left = resolve_ring(ring_left, RINK, camera >> 3);
        let base = 0x2000 | (u16::from(row.nametable_y()) << 11);
        let coarse_y = u16::from(row.coarse_y());
        for column in columns {
            let x = left + column;
            if !(0..RINK).contains(&x) {
                continue;
            }
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // 0..64.
            let x = x as u16;
            let table = base | ((x >> 5) << 10);
            let tile = (memory.nametable)(table | (coarse_y << 5) | (x & 31));
            let attribute = (memory.nametable)(table | 0x3C0 | ((coarse_y >> 2) << 3) | ((x & 31) >> 2));
            let shift = ((coarse_y >> 1) & 1) * 4 + ((x >> 1) & 1) * 2;
            out.push(DecodedTile {
                column,
                tile,
                palette: (attribute >> shift) & 3,
            });
        }
        true
    }
}
