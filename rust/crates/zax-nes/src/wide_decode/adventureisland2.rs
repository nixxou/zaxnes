//! Adventure Island II (USA): the margins of a round, from the game's own screen layouts.
//!
//! The fixed bank's drawers (`$D40C`-`$D509`, helpers `$D70F`-`$D86E`) read, for the world pixel
//! under a column or row (the camera `$B3:$B2` across and `$B5:$B4` down plus an offset):
//!
//! - the screen: 256 x 256 pixels, its number the byte at the word `$B6` plus
//!   `screen_y x ($8E + 1) + screen_x` (the products at `$D7DD`);
//! - a screen's layout: 64 bytes at the word `$92` plus 64 x the screen, a 32x32 metatile per
//!   byte, 8 to a row;
//! - a metatile: 16 tiles, row by row, at the word `$C6` plus 16 x the metatile, and its attribute
//!   byte at the word `$C2` plus the metatile;
//! - all of it in the round's 8 KiB PRG bank `$C8`, which the drawers put at `$8000` (`$F370`;
//!   the `$A000` bank is the one the game keeps at `$07E7`).
//!
//! The camera down counts screens of 240 pixels (`$B5`, and `$B4` 0-239: `$D33C`), the 30 rows of
//! a screen at rows 0-29 of its layout (the last half row of 32x32 metatiles unused); a screen's
//! rows are in the nametable of its parity (the two one above the other), its columns modulo 64. The decoder reads the layout for the world column under
//! each margin column and keeps a row only when its visible columns are the round's (the
//! self-check against the centre: the title, the map, the menus and the status bar keep empty
//! margins).

use super::{resolve_ring, BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// The decoder.
pub struct AdventureIsland2;

/// CRC-32 of the USA build's data (iNES header excluded).
pub const SOURCE_CRC: u32 = 0x771C_8855;

const CAMERA_X: u16 = 0x00B2;
const CAMERA_X_HIGH: u16 = 0x00B3;
const CAMERA_Y_HIGH: u16 = 0x00B5;
const WIDTH: u16 = 0x008E;
const HEIGHT: u16 = 0x008F;
const LAYOUTS: u16 = 0x0092;
const SCREENS: u16 = 0x00B6;
const TILES: u16 = 0x00C6;
const ATTRIBUTES: u16 = 0x00C2;
/// The round's bank (at `$8000` while the drawers run) and the copy of MMC3 register 7.
const BANK_8000: u16 = 0x00C8;
const BANK_A000: u16 = 0x07E7;
/// How many of a row's 32 visible columns must show the round.
const CENTRE_MATCHES: usize = 28;

impl MarginDecoder for AdventureIsland2 {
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
        let round = Round::of(memory);
        let camera_x = word(memory, CAMERA_X, CAMERA_X_HIGH);
        // The screen down on display with the row's nametable parity, the row's in its layout.
        let camera_screen_y = i32::from(memory.ram(CAMERA_Y_HIGH));
        let parity = i32::from(row.nametable_y());
        let screen_y = if camera_screen_y & 1 == parity { camera_screen_y } else { camera_screen_y + 1 };
        let y = screen_y * 32 + i32::from(row.coarse_y());
        let ring_left = i32::from(row.nametable_x()) * 32 + i32::from(row.coarse_x());
        let left = resolve_ring(ring_left, 64, camera_x >> 3);
        let matching = (0..32)
            .filter(|&column| {
                round.tile(memory, left + column, y).is_some_and(|(tile, _)| {
                    (memory.nametable)(nametable_address(*row, column)) == tile
                })
            })
            .count();
        if matching < CENTRE_MATCHES {
            return true;
        }
        for column in columns {
            if let Some((tile, palette)) = round.tile(memory, left + column, y) {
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

fn word(memory: &DecoderMemory<'_>, low: u16, high: u16) -> i32 {
    i32::from(memory.ram(low)) | (i32::from(memory.ram(high)) << 8)
}

/// The round on screen, from its pointers in RAM.
struct Round {
    layouts: u16,
    screens: u16,
    tiles: u16,
    attributes: u16,
    width: i32,
    height: i32,
    banks: [usize; 2],
}

impl Round {
    fn of(memory: &DecoderMemory<'_>) -> Self {
        let pointer = |address: u16| u16::from(memory.ram(address)) | (u16::from(memory.ram(address + 1)) << 8);
        Self {
            layouts: pointer(LAYOUTS),
            screens: pointer(SCREENS),
            tiles: pointer(TILES),
            attributes: pointer(ATTRIBUTES),
            width: i32::from(memory.ram(WIDTH)) + 1,
            height: i32::from(memory.ram(HEIGHT)) + 1,
            banks: [usize::from(memory.ram(BANK_8000)), usize::from(memory.ram(BANK_A000))],
        }
    }

    /// A byte of the banks at `$8000`-`$BFFF`.
    fn data(&self, memory: &DecoderMemory<'_>, address: u16) -> Option<u8> {
        let offset = usize::from(address.checked_sub(0x8000)?);
        let bank = *self.banks.get(offset >> 13)?;
        let banks = (memory.prg_rom.len() / 0x2000).max(1);
        memory.prg_rom.get((bank % banks) * 0x2000 + (offset & 0x1FFF)).copied()
    }

    /// The tile and palette at world tile column `x`, row `y`.
    fn tile(&self, memory: &DecoderMemory<'_>, x: i32, y: i32) -> Option<(u8, u8)> {
        if x < 0 || y < 0 {
            return None;
        }
        let (screen_x, screen_y) = (x >> 5, y >> 5);
        if screen_x >= self.width || screen_y >= self.height {
            return None;
        }
        let index = u16::try_from(screen_y * self.width + screen_x).ok()?;
        let screen = u16::from(self.data(memory, self.screens.checked_add(index)?)?);
        let cell = u16::try_from(((y >> 2) & 7) * 8 + ((x >> 2) & 7)).ok()?;
        let metatile = u16::from(self.data(memory, self.layouts.checked_add(screen * 64 + cell)?)?);
        let within = u16::try_from((y & 3) * 4 + (x & 3)).ok()?;
        let tile = self.data(memory, self.tiles.checked_add(metatile * 16 + within)?)?;
        let attribute = self.data(memory, self.attributes.checked_add(metatile)?)?;
        let shift = ((y >> 1) & 1) * 4 + ((x >> 1) & 1) * 2;
        Some((tile, (attribute >> shift) & 3))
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
