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
const CENTRE_MATCHES: usize = 28;

impl MarginDecoder for Gremlins2 {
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
        let matching = (0..32)
            .filter(|&column| {
                stage.tile(memory, left + column, y).is_some_and(|(tile, _)| {
                    (memory.nametable)(nametable_address(*row, column)) == tile
                })
            })
            .count();
        if matching < CENTRE_MATCHES {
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
