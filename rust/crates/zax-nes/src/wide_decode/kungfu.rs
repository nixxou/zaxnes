//! Kung Fu (Japan, USA): the margins of the status bar left empty.
//!
//! The floors are one pattern the camera runs through in a ring of two nametables side by side
//! (vertical mirroring, 512 pixels), so the margins of the playfield are the ring itself, as the
//! nametables hold it (the pack asks for 128 pixels a side, what the ring holds). The status bar
//! is the top nine tile rows of the left nametable, drawn with no scroll: the right nametable's
//! rows there are blanks and leftovers of other screens, so those rows show nothing beside the
//! bar (the backdrop). The rows under it (the ceiling's waves and lanterns, still in the bar's
//! band of no scroll, then the playfield past the sprite 0 split) are the ring's.

use super::{BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// The decoder.
pub struct KungFu;

/// CRC-32 of the ROM's data, iNES header excluded.
pub const SOURCE_CRC: u32 = 0xD5C6_4257;

/// The status bar's tile rows (0 to 8) of the left nametable.
const STATUS_ROWS: u8 = 9;

impl MarginDecoder for KungFu {
    fn decode_row(
        &self,
        _memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        _columns: &mut dyn Iterator<Item = i32>,
        _out: &mut Vec<DecodedTile>,
    ) -> bool {
        // Handled (nothing drawn: the backdrop) for the bar's rows, the nametables' elsewhere.
        row.coarse_y() < STATUS_ROWS && row.nametable_y() == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_status_bar_rows_are_left_empty() {
        let memory = DecoderMemory {
            ram: &[],
            prg_ram: &[],
            prg_rom: &[],
            nametable: &|_| 0,
            nametable_written: &|_| 0,
        };
        let mut out = Vec::new();
        let row = |coarse_y: u16| BackgroundRow { line: 0, v: coarse_y << 5, fine_x: 0 };
        assert!(KungFu.decode_row(&memory, &row(0), &mut (-16..0), &mut out));
        assert!(KungFu.decode_row(&memory, &row(8), &mut (-16..0), &mut out));
        assert!(!KungFu.decode_row(&memory, &row(9), &mut (-16..0), &mut out));
        assert!(!KungFu.decode_row(&memory, &row(20), &mut (-16..0), &mut out));
        assert!(out.is_empty());
    }
}
