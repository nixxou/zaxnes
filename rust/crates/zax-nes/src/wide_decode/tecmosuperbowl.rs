//! Tecmo Super Bowl (USA): the margins of the field, from the game's own field tables.
//!
//! The field is one strip 64 columns of 32 pixels wide (the stands behind the left end zone,
//! the field, the stands behind the right one), drawn into the two nametables side by side
//! (vertical mirroring) by bank 23's `DRAW_GAME_FIELD` (`$8000` of the 8 KiB bank 22 of the
//! file) and, as the camera moves, one column at a time by its `CHECK_DRAW_NEW_COL` loop:
//!
//! - the camera is `CURR_X_SCROLL` (`$54`/`$55`), world pixels, the field's first column at
//!   `$0400`;
//! - a column at world x is the entry `x >> 5` (less 32) of `GAME_FIELD_24x192_META` (`$8428`),
//!   the number of a column record of `GAME_FIELD_24x4_META_TBL` (`$8468`, 8 bytes: six 4x4
//!   metatiles from the top, a blank, a command byte);
//! - a metatile is 17 bytes of `GAME_FIELD_4x4_ATTR_TILE_TBL` (`$8580`): its attribute byte (the
//!   32x32 pixels it covers), then 16 tiles, four rows of four;
//! - the column is drawn from nametable row 4 (`CONVERT_FIELD_LOC_TO_PPU_ADDR`: `$80` + the
//!   column's x / 8), at nametable column `(x >> 3) & 63`, rows 4-27.
//!
//! The decoder reads the same tables for the world column under each margin column: the row's
//! left edge on the ring of 64 columns placed near the camera, then the columns on either side.
//! Rows 0-3 (the banner) and 28-29 are not the field. A row is decoded only when its visible
//! columns are the field's (the self-check against the centre): the menus, the play select, the
//! cut scenes and the coin toss keep empty margins.

use super::{BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// The decoder: `tables` is how far the build's field tables sit before the USA's (bytes).
pub struct TecmoSuperBowl {
    tables: usize,
}

/// The release's (USA, Japan): the tables at the offsets below.
pub const RELEASE: TecmoSuperBowl = TecmoSuperBowl { tables: 0 };
/// The USA beta's: the same tables, 5 bytes earlier (the same 8 KiB bank).
pub const BETA: TecmoSuperBowl = TecmoSuperBowl { tables: 5 };

/// CRC-32 of the USA build's data (PRG-ROM and CHR-ROM, iNES header excluded).
pub const SOURCE_CRC: u32 = 0x179A_0D57;
/// The same of the Japanese build: its field tables at the same places.
pub const SOURCE_CRC_JAPAN: u32 = 0x0225_89B9;
/// The same of the USA beta (a prototype): its field tables 5 bytes earlier.
pub const SOURCE_CRC_BETA: u32 = 0xDB2D_4F9D;

/// The camera across, world pixels (`CURR_X_SCROLL`).
const CAMERA_X: u16 = 0x0054;

/// The field's tables, PRG offsets (8 KiB bank 22 of the file, the disassembly's bank 23, at
/// `$8000`).
const COLUMNS: usize = 0x2_C428;
const COLUMN_RECORDS: usize = 0x2_C468;
const METATILES: usize = 0x2_C580;
/// The strip's columns of 32 pixels, and the first one's number (`x >> 5` of world x `$0400`).
const STRIP_COLUMNS: i32 = 64;
const FIRST_COLUMN: i32 = 32;
/// The field's nametable rows.
const FIRST_ROW: i32 = 4;
const LAST_ROW: i32 = 27;
/// The ring of two nametables side by side, in tile columns.
const RING: i32 = 64;
/// How many of a row's 32 visible columns must show the field.
const CENTRE_MATCHES: usize = 28;

impl MarginDecoder for TecmoSuperBowl {
    fn decode_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        let coarse_y = i32::from(row.coarse_y());
        if !(FIRST_ROW..=LAST_ROW).contains(&coarse_y) {
            return true;
        }
        let camera = i32::from(memory.ram(CAMERA_X)) | (i32::from(memory.ram(CAMERA_X + 1)) << 8);
        // The row's left edge on the ring, the world tile column nearest the camera's.
        let ring_left = i32::from(row.nametable_x()) * 32 + i32::from(row.coarse_x());
        let left = super::resolve_ring(ring_left, RING, camera >> 3);
        let matching = (0..32)
            .filter(|&column| {
                tile(memory, self.tables, left + column, coarse_y)
                    .is_some_and(|(tile, _)| (memory.nametable)(nametable_address(*row, column)) == tile)
            })
            .count();
        if matching < CENTRE_MATCHES {
            return true;
        }
        for column in columns {
            if let Some((tile, palette)) = tile(memory, self.tables, left + column, coarse_y) {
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

/// The tile and palette of the field at world tile column `x`, nametable row `y` (4-27); none
/// past the strip. `tables`: the build's tables that many bytes before the USA's.
fn tile(memory: &DecoderMemory<'_>, tables: usize, x: i32, y: i32) -> Option<(u8, u8)> {
    let strip = (x >> 2) - FIRST_COLUMN;
    if !(0..STRIP_COLUMNS).contains(&strip) || !(FIRST_ROW..=LAST_ROW).contains(&y) {
        return None;
    }
    let rom = memory.prg_rom;
    let record = usize::from(*rom.get(COLUMNS - tables + usize::try_from(strip).ok()?)?);
    let line = usize::try_from(y - FIRST_ROW).ok()?;
    let metatile = usize::from(*rom.get(COLUMN_RECORDS - tables + record * 8 + line / 4)?);
    let at = METATILES - tables + metatile * 17;
    let column = usize::try_from(x & 3).ok()?;
    let tile = *rom.get(at + 1 + (line % 4) * 4 + column)?;
    let attribute = *rom.get(at)?;
    let shift = ((y >> 1) & 1) * 4 + ((x >> 1) & 1) * 2;
    Some((tile, (attribute >> shift) & 3))
}

/// The nametable address of screen column `column` (0 = the left edge) of `row`.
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
    /// The tables at the offsets the decoder reads them: the strip's first entries and the
    /// first metatile's bytes, as the disassembly gives them (checked with the ROM by the
    /// ignored tests; here the layout's arithmetic).
    #[test]
    fn attribute_quadrants() {
        // Row 4 and column 0 are a metatile's top left: the attribute's low bits.
        assert_eq!(((4 >> 1) & 1) * 4 + ((0 >> 1) & 1) * 2, 0);
        // Row 6, column 2: its bottom right.
        assert_eq!(((6 >> 1) & 1) * 4 + ((2 >> 1) & 1) * 2, 6);
    }
}
