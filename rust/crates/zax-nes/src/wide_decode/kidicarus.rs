//! Kid Icarus (USA, Europe): the margins of the vertical stages.
//!
//! The vertical stages (worlds 1 and 3, bank 2's code: `$BE` = 2) are one screen wide and close on
//! themselves across: Pit walks off one side and comes in at the other, and so do the enemies.
//! The game scrolls them up only (horizontal mirroring, no horizontal scroll) and draws each row
//! of the stage whole, 32 tiles, as it comes in (`$946A`, `$956D` of bank 2). The world left of
//! the screen is the stage's right side and the world right of it its left side: the margins are
//! that row of the stage, read from the row the game drew, around (its tiles and their attribute
//! bits). No other screen of the game is decoded: the title, the menus, the horizontal stages and
//! the fortresses (bank 3's code) keep empty margins.

use super::{BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// The decoder.
pub struct KidIcarus;

/// CRC-32 of the ROM's data (iNES header excluded; CHR-RAM).
pub const SOURCE_CRC: u32 = 0xD9F0_749F;
/// The same of Rev 1 and of its Virtual Console release: the same RAM and stage code.
pub const OTHER_CRCS: [u32; 2] = [0xD67F_D6A6, 0x654E_C7C0];

/// The PRG bank the game's code runs from at `$8000`: 2 in a vertical stage.
const CODE_BANK: u16 = 0x00BE;
const VERTICAL_STAGE_BANK: u8 = 2;
/// The world (0-3): 0 and 2 are vertical, 1 horizontal, 3 the sky.
const WORLD: u16 = 0x012F;

impl MarginDecoder for KidIcarus {
    fn decode_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        let world = memory.ram(WORLD);
        if memory.ram(CODE_BANK) != VERTICAL_STAGE_BANK || (world != 0 && world != 2) || row.coarse_y() >= 30 {
            return true;
        }
        let base = 0x2000 | (u16::from(row.nametable_y()) << 11) | (u16::from(row.nametable_x()) << 10);
        let coarse_y = u16::from(row.coarse_y());
        for column in columns {
            let x = (i32::from(row.coarse_x()) + column).rem_euclid(32);
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // 0..32.
            let x = x as u16;
            let tile = (memory.nametable)(base | (coarse_y << 5) | x);
            let attribute = (memory.nametable)(base | 0x3C0 | ((coarse_y >> 2) << 3) | (x >> 2));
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
