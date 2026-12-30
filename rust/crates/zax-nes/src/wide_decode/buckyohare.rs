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
/// CRC-32 of the Europe build's data: the same RAM and level layouts (the disassembly's VER_EUR).
pub const SOURCE_CRC_EUROPE: u32 = 0x6720_ABAC;
/// CRC-32 of the Japan build's data (VER_JPN).
pub const SOURCE_CRC_JAPAN: u32 = 0x26E8_2008;

const CUR_SCREEN: u16 = 0x002B;
const SCROLL_X: u16 = 0x00FD;
const LEVEL_BG: u16 = 0x007E;
const LEVEL_ATTR: u16 = 0x0080;
const LEVEL_TILES: u16 = 0x0082;
const LEVEL_BANK: u16 = 0x0079;
const AREA_INFO: u16 = 0x0039;
const AREA_SCROLL: u16 = 0x0033;
const CUR_AREA: u16 = 0x0037;
/// `TempIRQBufferHeight`: the IRQ split bands' heights (`ClearCollisionBuffer_IRQ`, bank 0).
const IRQ_HEIGHTS: u16 = 0x0090;
/// `GameMode`: 5 play, 6 death.
const GAME_MODE: u16 = 0x001C;
/// A line of the playfield's last row (nametable row 23): its band is the camera's.
const PLAYFIELD_LAST_LINE: i32 = 184;
/// `TempIRQBufferScrollX` and `TempIRQBufferScrollHi`: the scroll each split loads.
const IRQ_SCROLL_X: u16 = 0x00A0;
const IRQ_SCROLL_HI: u16 = 0x00B8;
/// `TempMirror_PPUCTRL`: its nametable bits, the first band's.
const PPU_CTRL: u16 = 0x00FF;
/// The playfield's nametable rows: 6 rows of 32 x 32 metatiles.
const PLAYFIELD_ROWS: u8 = 24;
/// How many of a row's 32 visible columns must show the area.
const CENTRE_MATCHES: usize = 28;
/// How many a row an object redrew in places must still show, in a frame of the area.
const LOOSE_MATCHES: usize = 12;
/// How many of the playfield's 24 rows must be the area's for its redrawn rows to count.
const AREA_ROWS: usize = 10;

impl MarginDecoder for BuckyOHare {
    fn decode_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        // Only an area scrolling across (`AreaScrollFlags` $33 bit 0 clear): an area scrolling
        // down stacks its screens, 256 pixels wide, with nothing of the level beside them.
        if row.coarse_y() >= PLAYFIELD_ROWS || memory.ram(AREA_SCROLL) & 1 != 0 {
            return true;
        }
        // A row of a band the IRQ splits scroll on their own (`UpdateScrollAnim`: level 1's
        // ships and stars, level 3's water, level 4's ships): its tiles are not the layout under
        // the camera. The core keeps the nametables' ring there (level 1's ships are drawn the
        // same in both nametables, so the ring goes on as the band does).
        let y = i32::from(row.coarse_y());
        let own = band(memory, row.line);
        let playfield = band(memory, PLAYFIELD_LAST_LINE);
        // In play only (`GameMode` $1C 5, death 6): the title, the dialogs and the stage select
        // keep their empty margins.
        let other_band = own != playfield && matches!(memory.ram(GAME_MODE), 5 | 6);
        if other_band && band_scroll(memory, own) != band_scroll(memory, playfield) {
            return false;
        }
        let area = Area::of(memory);
        let camera_x = (i32::from(memory.ram(CUR_SCREEN)) << 8) | i32::from(memory.ram(SCROLL_X));
        let ring_left = i32::from(row.nametable_x()) * 32 + i32::from(row.coarse_x());
        let left = resolve_ring(ring_left, 64, camera_x >> 3);
        // A row is the area's when most of its columns match; a row whose metatiles an object
        // of the area redrew (Level 6's sliding walls, a broken block) when most of the
        // playfield's rows are the area's (a title, a dialog or the stage select has none).
        let matching = area.matching(memory, *row, left, y);
        if matching < CENTRE_MATCHES {
            // A band of its own, scrolled as the playfield this frame (level 1's ships passing
            // its scroll): the loose rule is for the playfield's redrawn rows, not for it.
            if other_band {
                return false;
            }
            if matching < LOOSE_MATCHES {
                return true;
            }
            let rows = (0..i32::from(PLAYFIELD_ROWS))
                .filter(|&other| {
                    let mut moved = *row;
                    moved.v = (row.v & !0x03E0) | ((u16::try_from(other).unwrap_or(0) & 0x1F) << 5);
                    area.matching(memory, moved, left, other) >= CENTRE_MATCHES
                })
                .count();
            if rows < AREA_ROWS {
                return true;
            }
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
        6
    }
}

/// The IRQ split band of screen line `line`: the bands' heights in lines at `TempIRQBufferHeight`
/// (`$90`, up to 8, a 0 ends them; none in most areas: one band).
fn band(memory: &DecoderMemory<'_>, line: i32) -> usize {
    let mut end = 0;
    for index in 0..8u16 {
        let height = memory.ram(IRQ_HEIGHTS + index);
        if height == 0 {
            return usize::from(index);
        }
        end += i32::from(height);
        if line < end {
            return usize::from(index);
        }
    }
    8
}

/// The scroll band `band` is shown with: from the second band on, `TempIRQBufferScrollX` (`$A0`)
/// and `TempIRQBufferScrollHi` (`$B8`, the nametable's high address byte) of the band before it
/// in the table (the split loads them for the next band); the first one, the frame's own scroll
/// (`TempMirror_PPUSCROLL_X` `$FD`, the nametable bits of `TempMirror_PPUCTRL` `$FF`).
fn band_scroll(memory: &DecoderMemory<'_>, band: usize) -> (u8, u8) {
    match u16::try_from(band) {
        Ok(index) if index > 0 && index <= 8 => {
            (memory.ram(IRQ_SCROLL_X + index - 1), memory.ram(IRQ_SCROLL_HI + index - 1) & 0x2C)
        }
        _ => (memory.ram(SCROLL_X), 0x20 | ((memory.ram(PPU_CTRL) & 3) << 2)),
    }
}

/// The area on screen, from its pointers in RAM.
struct Area {
    layouts: u16,
    tiles: u16,
    attributes: u16,
    bank: usize,
    /// The area's first and last screens.
    first: i32,
    last: i32,
}

impl Area {
    fn of(memory: &DecoderMemory<'_>) -> Self {
        let pointer = |address: u16| u16::from(memory.ram(address)) | (u16::from(memory.ram(address + 1)) << 8);
        // The area's entry in the level's area table (`LevelAreaInfoPointer` $39, in the fixed
        // bank, 8 bytes an area at `CurArea` $37): its two entrances' screens at +1 and +5
        // (`HandlePlayerMovementX_CheckWarp`, bank 0 `$954A`).
        let info = pointer(AREA_INFO).wrapping_add(u16::from(memory.ram(CUR_AREA)));
        let fixed = |address: u16| {
            let offset = usize::from(address.checked_sub(0xC000)?);
            let base = memory.prg_rom.len().checked_sub(0x4000)?;
            memory.prg_rom.get(base + offset).copied()
        };
        let (a, b) = (fixed(info.wrapping_add(1)), fixed(info.wrapping_add(5)));
        let (first, last) = match (a, b) {
            (Some(a), Some(b)) => (i32::from(a.min(b)), i32::from(a.max(b))),
            _ => (0, -1),
        };
        Self {
            layouts: pointer(LEVEL_BG),
            tiles: pointer(LEVEL_TILES),
            attributes: pointer(LEVEL_ATTR),
            bank: usize::from(memory.ram(LEVEL_BANK) & 0x3E),
            first,
            last,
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
        // `UpdateLevelScroll_Horiz`: a screen number past $7F is not drawn (its ASL sets carry);
        // the area's screens are those between its two entrances.
        let screen = x >> 5;
        if screen >= 0x80 || screen < self.first || screen > self.last {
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

    /// How many of the 32 visible columns of `row` (world tile column `left` at its left edge,
    /// playfield row `y`) show the area's tile. Blank tiles pass any check: when fewer than
    /// three in four of the columns whose decoded tile is not the area's blank one (metatile 0's
    /// first tile, the sky or the wall of most areas) match, the row counts as none (REVIEW
    /// point 3).
    fn matching(&self, memory: &DecoderMemory<'_>, row: BackgroundRow, left: i32, y: i32) -> usize {
        let blank = self.data(memory, self.tiles);
        let mut matching = 0;
        let mut solid = 0;
        let mut solid_matching = 0;
        for column in 0..32 {
            let shown = (memory.nametable)(nametable_address(row, column));
            if let Some((tile, _)) = self.tile(memory, left + column, y) {
                let hit = tile == shown;
                matching += usize::from(hit);
                if Some(tile) != blank {
                    solid += 1;
                    solid_matching += usize::from(hit);
                }
            }
        }
        // A row of blank tiles only (the sky of most rows, the black of a dialog) proves nothing:
        // it counts below the centre's rule, kept only by the area's other rows.
        if solid == 0 {
            matching.min(CENTRE_MATCHES - 1)
        } else if solid_matching * 4 < solid * 3 && matching >= CENTRE_MATCHES {
            0
        } else {
            matching
        }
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
