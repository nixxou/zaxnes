//! Vice: Project Doom (USA): the margins of a side-scrolling stage (the platform stages and the
//! shooting gallery), from the game's own map.
//!
//! The fixed bank draws a column of 16-pixel metatiles as the camera (`$0C:$0B`, pixels) moves:
//! one metatile a pixel of scroll ($EB37 right, $EB5F left), the column the camera's plus 17
//! (`$EEE3`) or less 1 (`$EEF0`). For world metatile column `$1D` and row `$1E` it reads
//! (`$F0CC`, `$EEBE`):
//!
//! - the map: the byte at the word `$9E` plus `$1D x H` plus (`$1E` less the mode's first map
//!   row, `$EED9`), `H` the mode's column height (`$F0C2`: 12, 24, 3, 12, 12, 12, 8, 4, 4, 12
//!   for the modes 0-9, `$90`), its rows the mode's band `[$EDF6, $EE00)`;
//! - the metatile's four tiles at the word `$9C` plus 4 x the metatile (`$DF0E`: top left, top
//!   right, bottom left, bottom right, `$EFC3`), its sub-palette the low two bits of the byte at
//!   the word `$9A` plus the metatile (`$DF64`);
//! - all of it in the stage's 16 KiB bank `$A2`, mapped at `$8000` for the draw (`$EB3D`).
//!
//! A metatile row `$1E` is drawn at the nametable row pair `2 x ($1E mod 15)` of the nametable
//! of its parity (`$DF26`: rows 0-14 at `$2000`, 15-29 at `$2800`), the column's at `$1D mod 32`
//! across the two nametables. The rows above the map's band (the stages with a scenery scrolled
//! by the IRQ's splits, modes 2, 7 and 8) and the status bar are not the map's: the decoder keeps
//! only rows whose visible columns are the map's (the self-check against the centre), and leaves
//! the others to the nametables. The driving stages (mode `$0A`) are a road exactly the screen's
//! width (`$D3F7` draws columns 0-15): nothing lies past it, their margins stay empty.
//!
//! The game rewrites a column from the map each time it draws it again: a tile an object changed
//! (`$D279`, metatile `$50`) is drawn from the map again as soon as its column leaves the screen
//! and comes back, so the margins, never shown by the game before it draws them, are the map's.

use super::{resolve_ring, BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// The decoder.
pub struct Vice;

/// CRC-32 of the USA build's data (iNES header excluded).
pub const SOURCE_CRC: u32 = 0x7537_68A6;

/// CRC-32 of Gun-Dec (Japan)'s data: the same RAM, maps and tables as the USA build.
pub const SOURCE_CRC_JAPAN: u32 = 0x619B_EA12;

const CAMERA_X: u16 = 0x000B;
const CAMERA_X_HIGH: u16 = 0x000C;
const MODE: u16 = 0x0090;
const PALETTES: u16 = 0x009A;
const METATILES: u16 = 0x009C;
const MAP: u16 = 0x009E;
const BANK: u16 = 0x00A2;
const LAST_SCREEN: u16 = 0x00AC;
/// How many of a row's 32 visible columns must show the map.
const CENTRE_MATCHES: usize = 26;

/// Per mode 0-9: the map's column height (`$F0C2` decoded by `$F0CC`), its first row (`$EDF6`,
/// `$EED9`) and its end (`$EE00`).
const HEIGHT: [i32; 10] = [12, 24, 3, 12, 12, 12, 8, 4, 4, 12];
const FIRST_ROW: [i32; 10] = [0, 0, 9, 0, 0, 0, 0, 8, 8, 0];
const END_ROW: [i32; 10] = [12, 24, 12, 12, 12, 12, 8, 12, 12, 12];

impl MarginDecoder for Vice {
    fn decode_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        let Some(map) = Map::of(memory) else {
            return true;
        };
        // Mode 1 (the climbing stages, 24 rows) is a single screen across in a ring of 256 pixels
        // (the nametables one above the other): nothing lies beside it, and the nametables beside
        // the screen are the screen itself, so its rows that are not the map's keep empty margins.
        let climbing = map.height == 24;
        if row.coarse_y() >= 30 {
            return climbing;
        }
        let tile_row = i32::from(row.nametable_y()) * 30 + i32::from(row.coarse_y());
        let metatile_row = (tile_row >> 1).rem_euclid(30);
        if metatile_row < map.first_row || metatile_row >= map.end_row {
            return climbing;
        }
        let camera_x = i32::from(memory.ram(CAMERA_X)) | (i32::from(memory.ram(CAMERA_X_HIGH)) << 8);
        let (ring_left, ring) = if !climbing {
            (i32::from(row.nametable_x()) * 32 + i32::from(row.coarse_x()), 64)
        } else {
            (i32::from(row.coarse_x()), 32)
        };
        let left = resolve_ring(ring_left, ring, camera_x >> 3);
        let half_y = tile_row & 1;
        // The check that the nametable row shows the map: tile and palette equal on 26 of the 32
        // columns, and the map's tiles other than the row's most common one (the sky, a blank)
        // matching as well (most of them), so that a row of blanks does not pass for any row.
        let expected: Vec<Option<(u8, u8)>> =
            (0..32).map(|column| map.tile(memory, left + column, metatile_row, half_y)).collect();
        let mut counts = [0u8; 256];
        for &(tile, _) in expected.iter().flatten() {
            counts[usize::from(tile)] += 1;
        }
        let blank = (0..=255u8).max_by_key(|&tile| counts[usize::from(tile)]).unwrap_or(0);
        let (mut matching, mut others, mut others_matching) = (0, 0, 0);
        for (column, wanted) in (0..32).zip(&expected) {
            let Some((tile, palette)) = *wanted else { continue };
            let shown = (memory.nametable)(nametable_address(*row, column)) == tile
                && (memory.nametable)(attribute_address(*row, column)) >> attribute_shift(*row, column) & 3
                    == palette;
            matching += usize::from(shown);
            if tile != blank {
                others += 1;
                others_matching += usize::from(shown);
            }
        }
        if matching < CENTRE_MATCHES || others_matching * 4 < others * 3 {
            return climbing;
        }
        for column in columns {
            if let Some((tile, palette)) = map.tile(memory, left + column, metatile_row, half_y) {
                out.push(DecodedTile { column, tile, palette });
            }
        }
        true
    }
}

/// The stage's map on screen, from its pointers in RAM.
struct Map {
    map: u16,
    metatiles: u16,
    palettes: u16,
    height: i32,
    first_row: i32,
    end_row: i32,
    columns: i32,
    bank: usize,
}

impl Map {
    /// The map of the mode in play; `None` outside the side-scrolling modes 0-9.
    fn of(memory: &DecoderMemory<'_>) -> Option<Self> {
        let mode = usize::from(memory.ram(MODE));
        let pointer = |address: u16| u16::from(memory.ram(address)) | (u16::from(memory.ram(address + 1)) << 8);
        Some(Self {
            map: pointer(MAP),
            metatiles: pointer(METATILES),
            palettes: pointer(PALETTES),
            height: *HEIGHT.get(mode)?,
            first_row: *FIRST_ROW.get(mode)?,
            end_row: *END_ROW.get(mode)?,
            columns: (i32::from(memory.ram(LAST_SCREEN)) + 1) * 16,
            bank: usize::from(memory.ram(BANK)),
        })
    }

    /// A byte at CPU address `address`: the stage's bank at `$8000`-`$BFFF`, the fixed bank above.
    fn data(&self, memory: &DecoderMemory<'_>, address: u16) -> Option<u8> {
        let banks = (memory.prg_rom.len() / 0x4000).max(1);
        let offset = match address {
            0x8000..=0xBFFF => (self.bank % banks) * 0x4000 + usize::from(address - 0x8000),
            0xC000..=0xFFFF => (banks - 1) * 0x4000 + usize::from(address - 0xC000),
            _ => return None,
        };
        memory.prg_rom.get(offset).copied()
    }

    /// The tile and sub-palette at world tile column `x`, metatile row `row`, its half `half_y`.
    fn tile(&self, memory: &DecoderMemory<'_>, x: i32, row: i32, half_y: i32) -> Option<(u8, u8)> {
        let column = x >> 1;
        if x < 0 || column >= self.columns {
            return None;
        }
        let index = u16::try_from(column * self.height + row - self.first_row).ok()?;
        let metatile = u16::from(self.data(memory, self.map.checked_add(index)?)?);
        let corner = u16::try_from(half_y * 2 + (x & 1)).ok()?;
        let tile = self.data(memory, self.metatiles.checked_add(metatile * 4 + corner)?)?;
        let palette = self.data(memory, self.palettes.checked_add(metatile)?)? & 3;
        Some((tile, palette))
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

/// The attribute byte's address of screen column `column` of `row`.
fn attribute_address(row: BackgroundRow, column: i32) -> u16 {
    let tile = nametable_address(row, column);
    (tile & 0x2C00) | 0x03C0 | ((u16::from(row.coarse_y()) >> 2) << 3) | ((tile & 31) >> 2)
}

/// The shift of that column's sub-palette in its attribute byte.
fn attribute_shift(row: BackgroundRow, column: i32) -> u16 {
    let tile = nametable_address(row, column);
    ((u16::from(row.coarse_y()) & 2) << 1) | (tile & 2)
}
