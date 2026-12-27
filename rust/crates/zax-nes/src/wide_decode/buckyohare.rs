//! Bucky O'Hare (USA): the margins of a horizontal area, from the game's own screen layouts.
//!
//! The fixed bank's column drawer `UpdateLevelScroll_Horiz` (`$D623`) reads, for the world column
//! it draws (the camera `CurScreen` `$2B` and `TempMirror_PPUSCROLL_X` `$FD`, plus an offset):
//!
//! - the screen's layout: the word at `LevelBGPointer` (`$7E`) plus twice the screen number, a
//!   pointer to 48 bytes, 8 metatiles of 32 x 32 pixels a row, 6 rows (the playfield's 192 lines,
//!   nametable rows 0-23; the status bar under it is drawn by its own split, rows 25-26);
//! - a metatile: 16 tiles, row by row, at the word `LevelTilePointer` (`$82`) plus 16 x the
//!   metatile (`GetMetatilePointer`, `$C0F3`), and its attribute byte at the word
//!   `LevelAttrPointer` (`$80`) plus the metatile (`$D73F`);
//! - all of it in the level's 16 KiB PRG bank `LevelBank` (`$79`, an MMC3 8 KiB bank number whose
//!   pair `$79`, `$79 + 1` the drawer maps at `$8000` and `$A000`: `LoadPRGBank`, `$FD06`).
//!
//! The game keeps the columns from 128 pixels behind the camera to 128 pixels past its right
//! edge in its two nametables (it draws the column at the scroll `^ $80`), so the ring alone
//! cannot give both margins once the camera has moved one way. The decoder reads the layout for
//! the world column under each margin column and keeps a row only when its visible columns are
//! the area's (the self-check against the centre: the title, the stage select, the dialogs, the
//! status bar and the vertical areas, whose screens stack down, keep empty margins).

use super::{resolve_ring, BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// The decoder.
pub struct BuckyOHare;

/// CRC-32 of the USA build's data (iNES header excluded).
pub const SOURCE_CRC: u32 = 0xE19E_E99C;

const CUR_SCREEN: u16 = 0x002B;
const SCROLL_X: u16 = 0x00FD;
const LEVEL_BG: u16 = 0x007E;
const LEVEL_ATTR: u16 = 0x0080;
const LEVEL_TILES: u16 = 0x0082;
const LEVEL_BANK: u16 = 0x0079;
/// The playfield's nametable rows: 6 rows of 32 x 32 metatiles.
const PLAYFIELD_ROWS: u8 = 24;
/// How many of a row's 32 visible columns must show the area.
const CENTRE_MATCHES: usize = 28;

impl MarginDecoder for BuckyOHare {
    fn decode_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        if row.coarse_y() >= PLAYFIELD_ROWS {
            return true;
        }
        let area = Area::of(memory);
        let camera_x = (i32::from(memory.ram(CUR_SCREEN)) << 8) | i32::from(memory.ram(SCROLL_X));
        let y = i32::from(row.coarse_y());
        let ring_left = i32::from(row.nametable_x()) * 32 + i32::from(row.coarse_x());
        let left = resolve_ring(ring_left, 64, camera_x >> 3);
        // Blank sky tiles pass any check: besides most columns matching, most of the columns
        // whose decoded tile is not the area's blank one must match too (REVIEW point 3).
        let blank = area.blank(memory);
        let mut matching = 0;
        let mut solid = 0;
        let mut solid_matching = 0;
        for column in 0..32 {
            let shown = (memory.nametable)(nametable_address(*row, column));
            if let Some((tile, _)) = area.tile(memory, left + column, y) {
                let hit = tile == shown;
                matching += usize::from(hit);
                if Some(tile) != blank {
                    solid += 1;
                    solid_matching += usize::from(hit);
                }
            }
        }
        if matching < CENTRE_MATCHES || solid_matching * 4 < solid * 3 {
            return true;
        }
        for column in columns {
            if let Some((tile, palette)) = area.tile(memory, left + column, y) {
                out.push(DecodedTile {
                    column,
                    tile,
                    palette,
                });
            }
        }
        true
    }

    fn minimum_rows(&self) -> usize {
        // A dialog or the stage select can have a row that happens to match the last area.
        12
    }
}

/// The area on screen, from its pointers in RAM.
struct Area {
    layouts: u16,
    tiles: u16,
    attributes: u16,
    bank: usize,
}

impl Area {
    fn of(memory: &DecoderMemory<'_>) -> Self {
        let pointer = |address: u16| u16::from(memory.ram(address)) | (u16::from(memory.ram(address + 1)) << 8);
        Self {
            layouts: pointer(LEVEL_BG),
            tiles: pointer(LEVEL_TILES),
            attributes: pointer(LEVEL_ATTR),
            bank: usize::from(memory.ram(LEVEL_BANK) & 0x3E),
        }
    }

    /// A byte of the level's 16 KiB at `$8000`-`$BFFF`.
    fn data(&self, memory: &DecoderMemory<'_>, address: u16) -> Option<u8> {
        let offset = usize::from(address.checked_sub(0x8000)?);
        if offset >= 0x4000 {
            return None;
        }
        let banks = (memory.prg_rom.len() / 0x2000).max(1);
        let bank = (self.bank + (offset >> 13)) % banks;
        memory.prg_rom.get(bank * 0x2000 + (offset & 0x1FFF)).copied()
    }

    /// The tile and palette at world tile column `x`, playfield row `y` (0-23).
    fn tile(&self, memory: &DecoderMemory<'_>, x: i32, y: i32) -> Option<(u8, u8)> {
        if x < 0 || !(0..i32::from(PLAYFIELD_ROWS)).contains(&y) {
            return None;
        }
        // `UpdateLevelScroll_Horiz`: a screen number past $7F is not drawn (its ASL sets carry).
        let screen = x >> 5;
        if screen >= 0x80 {
            return None;
        }
        let index = u16::try_from(screen * 2).ok()?;
        let low = self.data(memory, self.layouts.checked_add(index)?)?;
        let high = self.data(memory, self.layouts.checked_add(index + 1)?)?;
        let layout = u16::from(low) | (u16::from(high) << 8);
        let cell = u16::try_from((y >> 2) * 8 + ((x >> 2) & 7)).ok()?;
        let metatile = u16::from(self.data(memory, layout.checked_add(cell)?)?);
        let within = u16::try_from((y & 3) * 4 + (x & 3)).ok()?;
        let tile = self.data(memory, self.tiles.checked_add(metatile * 16 + within)?)?;
        let attribute = self.data(memory, self.attributes.checked_add(metatile)?)?;
        let shift = ((y >> 1) & 1) * 4 + ((x >> 1) & 1) * 2;
        Some((tile, (attribute >> shift) & 3))
    }

    /// The level's empty tile (metatile 0's first tile, the sky or the wall of most areas).
    fn blank(&self, memory: &DecoderMemory<'_>) -> Option<u8> {
        self.data(memory, self.tiles)
    }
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
