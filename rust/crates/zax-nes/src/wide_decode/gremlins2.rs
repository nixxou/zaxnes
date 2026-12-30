//! Gremlins 2: The New Batch (USA): the margins of a stage, from the game's own map.
//!
//! The fixed bank's collision read (`$C000`) and bank 2's row and column drawers (`$9A1E`, the
//! screen helper `$9C9F`) read, for a world pixel (x on 16 bits, y in screens of 240 pixels):
//!
//! - the screen: the byte at the word `$ED` plus `screen_x x 16 + screen_y`;
//! - its block, a 32 x 32 metatile: `$A000 + row x 256 + (screen & $1F) x 8 + column`, plus
//!   `$800` for the screens from `$20` on (8 columns, 8 rows, the last a half);
//! - the block's 16 x 16 quarters at the words `$B0` (top left), `$B4` (top right), `$B2`
//!   (bottom left), `$B6` (bottom right) plus the block;
//! - a quarter's tiles at the words `$B8` (top left), `$BC` (top right), `$BA` (bottom left),
//!   `$BE` (bottom right) plus the quarter;
//! - the block's attribute byte at the word `$EB` plus the block;
//! - all of it in the stage's 8 KiB PRG bank at `$A000` (the copy of MMC3 register 7, `$E7`).
//!
//! The game mirrors its nametables horizontally (`$CE` = 1): 32 columns across, the two
//! nametables one above the other, a screen's 30 rows in the nametable of its parity. The
//! decoder reads the map for the world column under each margin column and keeps a row only
//! when its visible columns are the stage's (the self-check against the centre: the title, the
//! menus, the cut scenes and the status bar keep empty margins).

use super::{resolve_ring, BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// The decoder.
pub struct Gremlins2;

/// CRC-32 of the USA build's data (iNES header excluded).
pub const SOURCE_CRC: u32 = 0x0ED9_6F42;

/// The Europe build's (PAL): the same map tables, read through the same RAM.
pub const SOURCE_CRC_EUROPE: u32 = 0x2B20_B022;

/// The Europe beta's (PAL): the Europe build's tables.
pub const SOURCE_CRC_EUROPE_BETA: u32 = 0x8BDD_3D93;

/// The Japanese build's (Gremlin 2: Shinshu Tanjou, FME-7): the collision read at `$C000` and
/// bank 2's drawers at the USA's places, byte for byte, the same RAM (`$E7` the FME-7's
/// `$A000` bank, written by the same code).
pub const SOURCE_CRC_JAPAN: u32 = 0x0897_021B;

/// The USA beta's: its collision read at `$C000` the USA's byte for byte, the same map format
/// and RAM (its row and column drawers reworked).
pub const SOURCE_CRC_USA_BETA: u32 = 0xDCEC_4A59;

/// The USA build's French (Lex, 1.0) and Spanish (Wave) translations: the USA's code and map,
/// text only changed (the USA pack takes them by its signatures).
pub const SOURCE_CRC_USA_FRENCH: u32 = 0xA7B2_90D4;
/// See [`SOURCE_CRC_USA_FRENCH`].
pub const SOURCE_CRC_USA_SPANISH: u32 = 0xDCEB_3E40;

/// The scroll the NMI writes across (`$FD`) and its screen (`$C6`), the render camera down
/// (`$C9` screens of 240, `$CA` pixels in the screen).
const SCROLL_X: u16 = 0x00FD;
const SCROLL_X_SCREEN: u16 = 0x00C6;
const SCROLL_Y_SCREEN: u16 = 0x00C9;
const SCREENS: u16 = 0x00ED;
const QUARTERS: [u16; 4] = [0x00B0, 0x00B4, 0x00B2, 0x00B6];
const TILES: [u16; 4] = [0x00B8, 0x00BC, 0x00BA, 0x00BE];
const ATTRIBUTES: u16 = 0x00EB;
const BANK_A000: u16 = 0x00E7;
/// How many of a row's 32 visible columns must show the stage.
/// The row's check against the screen: its 32 columns decoded and read from the nametable, the
/// tile and its palette (the attribute's quarter) both compared. A row's blank (its most
/// frequent tile, when it fills 8 columns or more) proves nothing and is left out of the count:
/// of the others, all but one in eight must match; a row of under 4 others must match everywhere.
fn centre_matches(
    memory: &DecoderMemory<'_>,
    stage: &Stage,
    row: BackgroundRow,
    left: i32,
    y: (i32, i32),
) -> bool {
    let mut decoded = [None; 32];
    let mut counts = [0usize; 256];
    for (column, slot) in (0i32..).zip(decoded.iter_mut()) {
        *slot = stage.tile(memory, left + column, y);
        if let Some((tile, _)) = *slot {
            counts[usize::from(tile)] += 1;
        }
    }
    let (blank, blank_count) = counts
        .iter()
        .enumerate()
        .max_by_key(|&(_, &count)| count)
        .map_or((0, 0), |(tile, &count)| (tile, count));
    let (mut compared, mut matching, mut all) = (0usize, 0usize, 0usize);
    for (column, slot) in (0i32..).zip(decoded.iter()) {
        let Some((tile, palette)) = *slot else { continue };
        if column == 0 {
            // The masked column holds the next one to draw: never the stage's while scrolling.
            all += 1;
            continue;
        }
        let address = nametable_address(row, column);
        let same = (memory.nametable)(address) == tile
            && ((memory.nametable)(attribute_address(address)) >> attribute_shift(address)) & 3 == palette;
        all += usize::from(same);
        if blank_count >= 8 && usize::from(tile) == blank {
            continue;
        }
        compared += 1;
        matching += usize::from(same);
    }
    if compared < 4 {
        return all == 32;
    }
    matching * 8 >= compared * 7
}

/// The attribute byte of a nametable tile's address.
fn attribute_address(address: u16) -> u16 {
    (address & 0x2C00) | 0x03C0 | ((address >> 4) & 0x38) | ((address >> 2) & 0x07)
}

/// The shift of the tile's quarter in its attribute byte.
fn attribute_shift(address: u16) -> u8 {
    #[allow(clippy::cast_possible_truncation)] // 0..8.
    let shift = (((address >> 4) & 0x04) | (address & 0x02)) as u8;
    shift
}

impl MarginDecoder for Gremlins2 {
    /// The game hides the leftmost 8 pixels (the NMI copies `$FE`, `$18` in play, to PPUMASK at
    /// `$E2F7`) and keeps under screen column 0 the column it draws next: the decoder draws it
    /// (owner's movie of 2026-12-30, frames 1200-1223, the corridor scrolling left).
    fn decodes_masked_column(&self) -> bool {
        true
    }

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
        let stage = Stage::of(memory);
        let scroll_x = (i32::from(memory.ram(SCROLL_X_SCREEN)) << 8) | i32::from(memory.ram(SCROLL_X));
        // The screen down on display with the row's nametable parity.
        let camera_screen_y = i32::from(memory.ram(SCROLL_Y_SCREEN));
        let parity = i32::from(row.nametable_y());
        let screen_y = if camera_screen_y & 1 == parity { camera_screen_y } else { camera_screen_y + 1 };
        let y = (screen_y, i32::from(row.coarse_y()));
        let left = resolve_ring(i32::from(row.coarse_x()), 32, scroll_x >> 3);
        if !centre_matches(memory, &stage, *row, left, y) {
            return true;
        }
        for column in columns {
            if let Some((tile, palette)) = stage.tile(memory, left + column, y) {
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

/// The stage on screen, from its pointers in RAM.
struct Stage {
    screens: u16,
    quarters: [u16; 4],
    tiles: [u16; 4],
    attributes: u16,
    bank: usize,
}

impl Stage {
    fn of(memory: &DecoderMemory<'_>) -> Self {
        let pointer = |address: u16| u16::from(memory.ram(address)) | (u16::from(memory.ram(address + 1)) << 8);
        Self {
            screens: pointer(SCREENS),
            quarters: QUARTERS.map(pointer),
            tiles: TILES.map(pointer),
            attributes: pointer(ATTRIBUTES),
            bank: usize::from(memory.ram(BANK_A000)),
        }
    }

    /// A byte of the bank at `$A000`-`$BFFF`.
    fn data(&self, memory: &DecoderMemory<'_>, address: u16) -> Option<u8> {
        if !(0xA000..0xC000).contains(&address) {
            return None;
        }
        let banks = (memory.prg_rom.len() / 0x2000).max(1);
        memory.prg_rom.get((self.bank % banks) * 0x2000 + usize::from(address & 0x1FFF)).copied()
    }

    /// The tile and palette at world tile column `x`, row `row` of screen `screen` down.
    fn tile(&self, memory: &DecoderMemory<'_>, x: i32, (screen_y, row): (i32, i32)) -> Option<(u8, u8)> {
        if x < 0 || !(0..16).contains(&screen_y) || !(0..30).contains(&row) {
            return None;
        }
        let screen_x = x >> 5;
        if screen_x >= 16 {
            return None;
        }
        let index = u16::try_from(screen_x * 16 + screen_y).ok()?;
        let screen = u16::from(self.data(memory, self.screens.checked_add(index)?)?);
        let base = 0xA000 + u16::try_from(row >> 2).ok()? * 0x100 + (screen & 0x1F) * 8
            + if screen >= 0x20 { 0x800 } else { 0 };
        let block = u16::from(self.data(memory, base + u16::try_from((x >> 2) & 7).ok()?)?);
        let corner = usize::try_from(((row >> 1) & 1) * 2 + ((x >> 1) & 1)).ok()?;
        let quarter = u16::from(self.data(memory, self.quarters[corner].checked_add(block)?)?);
        let within = usize::try_from((row & 1) * 2 + (x & 1)).ok()?;
        let tile = self.data(memory, self.tiles[within].checked_add(quarter)?)?;
        let attribute = self.data(memory, self.attributes.checked_add(block)?)?;
        let shift = ((row >> 1) & 1) * 4 + ((x >> 1) & 1) * 2;
        Some((tile, (attribute >> shift) & 3))
    }
}

/// The nametable address of screen column `column` (0 = the left edge) of `row`.
fn nametable_address(row: BackgroundRow, column: i32) -> u16 {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // 0..32.
    let plane = (i32::from(row.coarse_x()) + column).rem_euclid(32) as u16;
    0x2000 | (u16::from(row.nametable_y()) << 11) | (u16::from(row.coarse_y()) << 5) | plane
}
