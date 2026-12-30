//! Power Blade (USA): the margins of a sector, from the game's own screen data.
//!
//! A sector (`$2A`, 0-6) is a grid of screens: rows of screen numbers, one row per height (`$2B`),
//! read at the camera's page (`$69`, the high byte of the camera `$69:$6A` in pixels). The fixed
//! bank's column writer (`$ECCC`, `$ECBD`, `$ED9A`, `$EE30`) reads, with the sector's banks at
//! `$8000`-`$BFFF` (`$EB51`: MMC3 R6/R7 from the table `$EB5A`):
//!
//! - the rows: the word at the word `$EFF4 + 2 x sector`, then the word at that plus 2 x row: the
//!   row's screens, one byte each by page (`$ECBD`). The rows of a sector follow one another, so a
//!   row's width is the distance to the next row's start;
//! - a screen's data: the word at the word `$F002 + 2 x sector`, plus 2 x the screen: 48 bytes,
//!   8 metatiles of 32 x 32 pixels to a row, 6 rows (`$ED9A`, `$74`);
//! - a metatile's tiles: 16 bytes, row by row, at the word at the word `$EFE6 + 2 x sector` plus
//!   16 x the metatile (`$EB85`, `$70`), and its attribute byte at the word at the word
//!   `$EFD8 + 2 x sector` plus the metatile (`$EE30`, `$79`).
//!
//! The playfield is nametable rows 0-23 (6 metatiles down), the two nametables side by side
//! (vertical mirroring), a world column at its plane column plus 32, modulo 64 (the game keeps
//! the nametable bit `$87` opposite to the page's parity, `$CCD7`); rows 24-29 hold the status bar,
//! which the IRQ split shows on top. The decoder keeps a row only when its visible columns are the
//! sector's: the tiles that are not blank must match, with their attributes (the self-check
//! against the centre: the title, the map of the sectors, the cut scenes, the transitions and the
//! status bar keep empty margins). Past a row's first or last screen there is nothing.

use super::{resolve_ring, BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// The decoder.
pub struct PowerBlade;

/// CRC-32 of the USA build's data (iNES header excluded).
pub const SOURCE_CRC: u32 = 0x5CF5_36F4;

/// The European build's (PAL): the same tables at the same places.
pub const SOURCE_CRC_EUROPE: u32 = 0xD0DF_525E;

const SECTOR: u16 = 0x002A;
const ROW: u16 = 0x002B;
const CAMERA_X: u16 = 0x006A;
const CAMERA_X_HIGH: u16 = 0x0069;
/// The sectors' bank pairs (MMC3 R6, R7 = R6 + 1) and the tables, in the fixed bank.
const BANK_TABLE: u16 = 0xEB5A;
const ROWS_TABLE: u16 = 0xEFF4;
const SCREENS_TABLE: u16 = 0xF002;
const TILES_TABLE: u16 = 0xEFE6;
const ATTRIBUTES_TABLE: u16 = 0xEFD8;
const SECTORS: u8 = 7;
/// The playfield's nametable rows.
const PLAYFIELD_ROWS: u8 = 24;
/// Of the visible columns that are not blank, how many in a hundred must match.
const CENTRE_PERCENT: usize = 90;
/// The fewest tiles that are not blank for a row to be judged (a row all blank says nothing).
const CENTRE_SOLID: usize = 4;

impl MarginDecoder for PowerBlade {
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
        let Some(sector) = Sector::of(memory) else {
            return true;
        };
        let camera_x = i32::from(memory.ram(CAMERA_X)) | (i32::from(memory.ram(CAMERA_X_HIGH)) << 8);
        // The game keeps the nametable bit ($87 bit 0) opposite to the page's parity ($CCD7): a
        // world column is at its plane column plus 32, modulo 64.
        let ring_left = (i32::from(row.nametable_x()) * 32 + i32::from(row.coarse_x()) + 32) & 63;
        let left = resolve_ring(ring_left, 64, camera_x >> 3);
        let y = i32::from(row.coarse_y());
        let (mut solid, mut matching) = (0, 0);
        for column in 0..32 {
            let shown = (memory.nametable)(nametable_address(*row, column));
            let decoded = sector.tile(memory, left + column, y);
            if shown == 0 && decoded.is_none_or(|(tile, _)| tile == 0) {
                continue;
            }
            solid += 1;
            if let Some((tile, palette)) = decoded {
                let attribute = (memory.nametable)(attribute_address(*row, column));
                let shift = ((y >> 1) & 1) * 4 + (((left + column) >> 1) & 1) * 2;
                if tile == shown && (attribute >> shift) & 3 == palette {
                    matching += 1;
                }
            }
        }
        if solid < CENTRE_SOLID || matching * 100 < solid * CENTRE_PERCENT {
            return true;
        }
        for column in columns {
            if let Some((tile, palette)) = sector.tile(memory, left + column, y) {
                out.push(DecodedTile {
                    column,
                    tile,
                    palette,
                });
            }
        }
        true
    }

    fn provides_terrain(&self) -> bool {
        true
    }

    /// The collision classes of world column `column` (16 pixels) of the sector's row, as the
    /// column writer (`$ED9A`-`$EE30`, `$EE6B`) puts them in the map `$0680`: a 16 x 16 cell's
    /// class from the tile at its top left (the metatile's tile rows 0 and 2, its even tile
    /// columns) against the sector's limits `$82`, `$83`, `$84` (below `$82` 0, below `$83` 1,
    /// below `$84` 2, else 3). Answers 0-11 are the map's rows 0-11 (the playfield's 12 cells
    /// down, 2 tile rows each), the 13th 0. `None` past the row's screens.
    fn margin_terrain(&self, memory: &DecoderMemory<'_>, column: u16) -> Option<[u8; 13]> {
        let sector = Sector::of(memory)?;
        let limits = [memory.ram(0x0082), memory.ram(0x0083), memory.ram(0x0084)];
        let x = i32::from(column) * 2;
        let mut answer = [0; 13];
        for (row, class) in answer.iter_mut().take(12).enumerate() {
            #[allow(clippy::cast_possible_wrap, clippy::cast_possible_truncation)] // 0..12.
            let (tile, _) = sector.tile(memory, x, row as i32 * 2)?;
            *class = u8::try_from(limits.iter().take_while(|&&limit| tile >= limit).count()).unwrap_or(3);
        }
        Some(answer)
    }
}

/// The sector in play, its row's screens and its tables.
struct Sector {
    bank: usize,
    row: u16,
    width: i32,
    screens: u16,
    tiles: u16,
    attributes: u16,
}

impl Sector {
    fn of(memory: &DecoderMemory<'_>) -> Option<Self> {
        let sector = memory.ram(SECTOR);
        if sector >= SECTORS {
            return None;
        }
        let index = u16::from(sector) * 2;
        let bank = usize::from(fixed(memory, BANK_TABLE + u16::from(sector))? & 0x0F);
        let mut sector = Self {
            bank,
            row: 0,
            width: 0,
            screens: 0,
            tiles: 0,
            attributes: 0,
        };
        let rows = sector.word(memory, fixed_word(memory, ROWS_TABLE + index)?)?;
        let row = u16::from(memory.ram(ROW)) * 2;
        sector.row = sector.word(memory, rows.checked_add(row)?)?;
        // The row's width: up to the next row's start (the last row: the one before it's).
        let next = sector.word(memory, rows.checked_add(row + 2)?)?;
        let width = if next > sector.row && next - sector.row <= 32 {
            next - sector.row
        } else if row >= 2 {
            sector.row.checked_sub(sector.word(memory, rows + row - 2)?)?
        } else {
            return None;
        };
        if width == 0 || width > 32 {
            return None;
        }
        sector.width = i32::from(width);
        sector.screens = sector.word(memory, fixed_word(memory, SCREENS_TABLE + index)?)?;
        sector.tiles = sector.word(memory, fixed_word(memory, TILES_TABLE + index)?)?;
        sector.attributes = sector.word(memory, fixed_word(memory, ATTRIBUTES_TABLE + index)?)?;
        Some(sector)
    }

    /// A byte of the sector's banks at `$8000`-`$BFFF`.
    fn data(&self, memory: &DecoderMemory<'_>, address: u16) -> Option<u8> {
        let offset = usize::from(address.checked_sub(0x8000)?);
        if offset >= 0x4000 {
            return None;
        }
        let banks = (memory.prg_rom.len() / 0x2000).max(1);
        let bank = (self.bank + (offset >> 13)) % banks;
        memory.prg_rom.get(bank * 0x2000 + (offset & 0x1FFF)).copied()
    }

    fn word(&self, memory: &DecoderMemory<'_>, address: u16) -> Option<u16> {
        Some(u16::from(self.data(memory, address)?) | (u16::from(self.data(memory, address.checked_add(1)?)?) << 8))
    }

    /// The tile and palette at world tile column `x`, playfield row `y` (0-23).
    fn tile(&self, memory: &DecoderMemory<'_>, x: i32, y: i32) -> Option<(u8, u8)> {
        let page = x >> 5;
        if x < 0 || page >= self.width || !(0..i32::from(PLAYFIELD_ROWS)).contains(&y) {
            return None;
        }
        let screen = u16::from(self.data(memory, self.row.checked_add(u16::try_from(page).ok()?)?)?);
        let layout = self.word(memory, self.screens.checked_add(screen * 2)?)?;
        let cell = u16::try_from((y >> 2) * 8 + ((x >> 2) & 7)).ok()?;
        let metatile = u16::from(self.data(memory, layout.checked_add(cell)?)?);
        let within = u16::try_from((y & 3) * 4 + (x & 3)).ok()?;
        let tile = self.data(memory, self.tiles.checked_add(metatile * 16 + within)?)?;
        let attribute = self.data(memory, self.attributes.checked_add(metatile)?)?;
        let shift = ((y >> 1) & 1) * 4 + ((x >> 1) & 1) * 2;
        Some((tile, (attribute >> shift) & 3))
    }
}

/// A byte of the fixed banks (`$C000`-`$FFFF`: the file's last two 8 KiB banks).
fn fixed(memory: &DecoderMemory<'_>, address: u16) -> Option<u8> {
    let offset = usize::from(address.checked_sub(0xC000)?);
    let start = memory.prg_rom.len().checked_sub(0x4000)?;
    memory.prg_rom.get(start + offset).copied()
}

fn fixed_word(memory: &DecoderMemory<'_>, address: u16) -> Option<u16> {
    Some(u16::from(fixed(memory, address)?) | (u16::from(fixed(memory, address.checked_add(1)?)?) << 8))
}

/// The nametable plane column (0-63) of screen column `column` (0 = the left edge) of `row`.
fn plane(row: BackgroundRow, column: i32) -> u16 {
    let plane = (i32::from(row.nametable_x()) * 32) + i32::from(row.coarse_x()) + column;
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // 0..64.
    let plane = plane.rem_euclid(64) as u16;
    plane
}

/// The nametable address of screen column `column` of `row`.
fn nametable_address(row: BackgroundRow, column: i32) -> u16 {
    let plane = plane(row, column);
    0x2000 | (u16::from(row.nametable_y()) << 11) | ((plane >> 5) << 10) | (u16::from(row.coarse_y()) << 5) | (plane & 31)
}

/// The attribute byte's address over screen column `column` of `row`.
fn attribute_address(row: BackgroundRow, column: i32) -> u16 {
    let plane = plane(row, column);
    0x23C0
        | (u16::from(row.nametable_y()) << 11)
        | ((plane >> 5) << 10)
        | ((u16::from(row.coarse_y()) >> 2) << 3)
        | ((plane & 31) >> 2)
}
