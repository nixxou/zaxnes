//! River City Ransom (USA): the margins of a street, from the game's own screen layouts.
//!
//! The fixed bank's column drawer (`$C163`-`$C474`, called from `$C125` each frame) keeps the
//! nametables of the two screens ahead of and behind the camera (`$DD:$DC`, world pixels): it
//! draws one 8-pixel column a frame toward `camera + $160` on the right (`$058D:$058C`) and
//! `camera - $60` on the left (`$058B:$058A`), and one attribute column toward `camera >> 5`
//! (`$0587:$0586`, `$0589:$0588`). For a column at world x it reads:
//!
//! - the section's record list: the word at `$C599 + 3 x section` (`$42`; `$C59B` bit 7 set for
//!   the sections that scroll), 7 bytes a screen of 256 pixels (`$C0F8` multiplies by 7), the
//!   screen being `x >> 8`;
//! - a record: `+0/+1` the word of a table of 24 row pointers, `+2/+3` the word of the screen's
//!   64 attribute bytes, `+6 & 3` the 16 KiB PRG bank holding both (`$C2A8`, `$FED1` maps it at
//!   `$8000`-`$BFFF`);
//! - the tile of row `r`: byte `(x >> 3) & 31` of the row pointed to by entry `r` (`$C2C3`-`$C2D2`,
//!   rows 4-23; the section's first draw writes rows 0-3 and 24-29 from the same rows);
//! - the attribute byte: `(x >> 5) & 7` plus 8 x the attribute row (`$C41C`-`$C44E`).
//!
//! The section's camera bounds are the 4 bytes at `$B9EC + 4 x section` of 8 KiB bank 1 (min,
//! max, read by bank 1 `$B9B0`): the margins show the street from `min` to `max + 256` and
//! nothing past its ends (the game never shows those columns). A row is kept only when most of
//! its visible columns are the street's (the self-check against the centre: the title, the menus,
//! the shops' text and the status row keep empty margins).

use super::{resolve_ring, BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// The decoder.
pub struct RiverCityRansom {
    /// The camera bounds' table in the PRG image (8 KiB bank 1, at `$A000`).
    bounds: usize,
}

/// The USA and European builds: the bounds at `$B9EC`.
pub const USA: RiverCityRansom = RiverCityRansom { bounds: 0x2000 + 0x19EC };

/// Downtown Nekketsu Monogatari (Japan) and its Virtual Console dump: the same records' format and
/// section table, the bounds at `$B942`.
pub const JAPAN: RiverCityRansom = RiverCityRansom { bounds: 0x2000 + 0x1942 };

/// CRC-32 of the USA build's data (iNES header excluded).
pub const SOURCE_CRC: u32 = 0xE9C3_87EC;

/// The European build (Street Gangs) and its Virtual Console dump: the same tables at the same
/// places.
pub const SOURCE_CRC_EUROPE: u32 = 0xF5A1_B8FB;
pub const SOURCE_CRC_EUROPE_VC: u32 = 0x3CEE_FAD6;
pub const SOURCE_CRC_JAPAN: u32 = 0x2A3C_A509;
pub const SOURCE_CRC_JAPAN_VC: u32 = 0x39A1_8397;

const CAMERA_X: u16 = 0x00DC;
const CAMERA_X_HIGH: u16 = 0x00DD;
const SECTION: u16 = 0x0042;
/// The section table in the fixed bank (`$C599`), 3 bytes a section.
const SECTIONS: usize = 0x1C000 + 0x0599;
/// How many sections the table holds (`$C599`-`$C5FF`, then the records from `$C602`).
const SECTION_COUNT: u8 = 0x23;
/// How many of a row's 32 visible columns must show the street's tiles in its palettes.
const CENTRE_MATCHES: usize = 20;

impl MarginDecoder for RiverCityRansom {
    fn decode_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        if row.coarse_y() >= 30 {
            return true;
        }
        let Some(street) = Street::of(memory, self.bounds) else {
            return true;
        };
        let camera = i32::from(memory.ram(CAMERA_X)) | (i32::from(memory.ram(CAMERA_X_HIGH)) << 8);
        let ring_left = i32::from(row.nametable_x()) * 32 + i32::from(row.coarse_x());
        let left = resolve_ring(ring_left, 64, camera >> 3);
        let y = i32::from(row.coarse_y());
        // A column matches when its tile and its palette (the nametable's attribute) are the
        // street's; a row of blank tiles only outside the street's playfield rows 4-23 (the streets'
        // rows 0-3 and 24-29, all blank) proves nothing and keeps empty margins. Inside them a blank
        // centre row is kept (section 6's row 10 has pillars and shop tops past the screen).
        let (mut matching, mut any_tile) = (0, false);
        for column in 0..32 {
            let address = nametable_address(*row, column);
            let shown = (memory.nametable)(address);
            any_tile |= shown != 0;
            if let Some((tile, palette)) = street.tile(memory, left + column, y) {
                any_tile |= tile != 0;
                if tile == shown && palette == shown_palette(memory, address) {
                    matching += 1;
                }
            }
        }
        if (!any_tile && !(4..24).contains(&y)) || matching < CENTRE_MATCHES {
            return true;
        }
        for column in columns {
            if let Some((tile, palette)) = street.tile(memory, left + column, y) {
                out.push(DecodedTile {
                    column,
                    tile,
                    palette,
                });
            }
        }
        true
    }

    fn decodes_masked_column(&self) -> bool {
        true
    }
}

/// The section on screen.
struct Street {
    records: usize,
    /// World tile columns shown in the section, `[first, end)`.
    first: i32,
    end: i32,
}

impl Street {
    fn of(memory: &DecoderMemory<'_>, bounds_table: usize) -> Option<Self> {
        let section = memory.ram(SECTION);
        if section >= SECTION_COUNT {
            return None;
        }
        let rom = memory.prg_rom;
        let entry = SECTIONS + usize::from(section) * 3;
        let pointer = usize::from(*rom.get(entry)?) | (usize::from(*rom.get(entry + 1)?) << 8);
        let records = 0x1C000 + pointer.checked_sub(0xC000)?;
        let bounds = bounds_table + usize::from(section) * 4;
        let word = |at: usize| -> Option<i32> {
            Some(i32::from(*rom.get(at)?) | (i32::from(*rom.get(at + 1)?) << 8))
        };
        let (min, max) = (word(bounds)?, word(bounds + 2)?);
        Some(Self {
            records,
            first: min >> 3,
            end: (max + 256) >> 3,
        })
    }

    /// The tile and palette at world tile column `x`, row `y` (0-29).
    fn tile(&self, memory: &DecoderMemory<'_>, x: i32, y: i32) -> Option<(u8, u8)> {
        if x < self.first || x >= self.end || !(0..30).contains(&y) {
            return None;
        }
        let rom = memory.prg_rom;
        let screen = usize::try_from(x >> 5).ok()?;
        let record = self.records + screen * 7;
        let word = |at: usize| -> Option<usize> {
            Some(usize::from(*rom.get(at)?) | (usize::from(*rom.get(at + 1)?) << 8))
        };
        let bank = usize::from(*rom.get(record + 6)? & 3) * 0x4000;
        let data = |address: usize| -> Option<usize> { Some(bank + address.checked_sub(0x8000)?) };
        let rows = data(word(record)?)?;
        let attributes = data(word(record + 2)?)?;
        let y = usize::try_from(y).ok()?;
        let x = usize::try_from(x).ok()?;
        let row = data(word(rows + 2 * y)?)?;
        let tile = *rom.get(row + (x & 31))?;
        let attribute = *rom.get(attributes + ((x >> 2) & 7) + 8 * (y >> 2))?;
        let shift = ((y >> 1) & 1) * 4 + ((x >> 1) & 1) * 2;
        Some((tile, (attribute >> shift) & 3))
    }
}

/// The sub-palette the nametable's attribute byte gives the tile at `address`.
fn shown_palette(memory: &DecoderMemory<'_>, address: u16) -> u8 {
    let attribute = (address & 0x2C00) | 0x03C0 | ((address >> 4) & 0x38) | ((address >> 2) & 0x07);
    let shift = ((address >> 4) & 4) | (address & 2);
    ((memory.nametable)(attribute) >> shift) & 3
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
