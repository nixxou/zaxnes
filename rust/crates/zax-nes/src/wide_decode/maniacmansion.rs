//! Maniac Mansion (USA): the margins of a room, which the game keeps whole in its nametables.
//!
//! The game (a SCUMM engine) draws a whole room into the two nametables side by side when it
//! enters it: room column `c` is plane column `c + 2` (`$63B5`, the room's width, 28 to 60
//! columns; the plane's other columns are blank, tile 0), rows 4 to 19 of the plane. The camera
//! scrolls that playfield by whole columns (`$07`, 0 to 248, the first nametable) between a text
//! line above and the verbs below, which the NMI's split keeps at scroll 0 (`$6D41` on while a
//! room is shown). So the margins of a playfield row are the room's columns the screen does not
//! show, read from the nametables where the game drew them, and past the room's ends what the
//! console shows past them: the blank tile, black (its colour 1, black in the rooms' fourth
//! palette, the one their borders take). The text line, the verbs and the rows past them have
//! blank margins too. Without the split (the title, the character choice) nothing is decoded.

use super::{BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// The decoder.
pub struct ManiacMansion;

/// CRC-32 of the ROM's data, iNES header excluded.
pub const SOURCE_CRC: u32 = 0x0D9F_5BD1;
/// The other builds with the same RAM (the room's width, the room, the split; checked in their
/// code): the USA beta, and the European ones (PAL), a later engine whose code moved.
pub const BETA_CRC: u32 = 0xDE0C_29A9;
/// Maniac Mansion (Europe).
pub const EUROPE_CRC: u32 = 0xF59C_FC3D;
/// Maniac Mansion (France).
pub const FRANCE_CRC: u32 = 0xF4B7_0BFE;
/// Maniac Mansion (Germany).
pub const GERMANY_CRC: u32 = 0x60EA_98A0;
/// Maniac Mansion (Italy).
pub const ITALY_CRC: u32 = 0xDC52_9482;
/// Maniac Mansion (Spain).
pub const SPAIN_CRC: u32 = 0xF5B2_AFCA;
/// Maniac Mansion (Sweden).
pub const SWEDEN_CRC: u32 = 0x3F2B_DA65;

/// The NMI's split on: a room is shown (PRG-RAM `$6D41`).
const SPLIT_ON: usize = 0x0D41;
/// The current room (`$63C6`) and its width in columns (`$63B5`).
const ROOM: usize = 0x03C6;
const ROOM_WIDTH: usize = 0x03B5;
/// The playfield's rows in the plane.
const FIRST_ROW: u8 = 4;
const LAST_ROW: u8 = 19;
/// Room column 0 is plane column 2.
const ROOM_OFFSET: i32 = 2;
/// The blank tile and the palette that shows it black.
const BLANK: u8 = 0x00;
const BLANK_PALETTE: u8 = 3;

impl MarginDecoder for ManiacMansion {
    fn decode_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        decode(memory, *row, columns, out)
    }

    /// The rows the PPU kept no margins of: the screen's first one (the split's scroll down
    /// `$EC` puts the plane's last row across the top edge, its line with fine Y 1 above the
    /// screen), and those of a vertical margin. None is of the playfield: black.
    fn decode_extra_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        decode(memory, *row, columns, out)
    }

    fn fills_first_row_margins(&self) -> bool {
        true
    }
}

/// The margins of `row`: the room's columns on the playfield's rows, the blank tile elsewhere.
fn decode(
    memory: &DecoderMemory<'_>,
    row: BackgroundRow,
    columns: &mut dyn Iterator<Item = i32>,
    out: &mut Vec<DecodedTile>,
) -> bool {
    let prg = |at: usize| memory.prg_ram.get(at).copied().unwrap_or(0);
    if prg(SPLIT_ON) == 0 || prg(ROOM) == 0 {
        return false;
    }
    let width = i32::from(prg(ROOM_WIDTH)).min(64 - ROOM_OFFSET);
    let coarse_y = row.coarse_y();
    let playfield = (FIRST_ROW..=LAST_ROW).contains(&coarse_y);
    let ring_left = i32::from(row.nametable_x()) * 32 + i32::from(row.coarse_x());
    for column in columns {
        let room_column = ring_left + column - ROOM_OFFSET;
        if !playfield || !(0..width).contains(&room_column) {
            out.push(DecodedTile {
                column,
                tile: BLANK,
                palette: BLANK_PALETTE,
            });
            continue;
        }
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // 2..62.
        let x = (room_column + ROOM_OFFSET) as u16;
        let table = 0x2000 | ((x >> 5) << 10);
        let y = u16::from(coarse_y);
        let tile = (memory.nametable)(table | (y << 5) | (x & 31));
        let attribute = (memory.nametable)(table | 0x3C0 | ((y >> 2) << 3) | ((x & 31) >> 2));
        let shift = ((y >> 1) & 1) * 4 + ((x >> 1) & 1) * 2;
        out.push(DecodedTile {
            column,
            tile,
            palette: (attribute >> shift) & 3,
        });
    }
    true
}
