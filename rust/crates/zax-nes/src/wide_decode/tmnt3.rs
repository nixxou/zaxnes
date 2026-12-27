//! Teenage Mutant Ninja Turtles III: The Manhattan Project (USA): the margins of every stage,
//! from the game's own screen layouts.
//!
//! The drawers of the bank at `$8000` (`$8C5F`-`$8D7C`, helpers `$8DA9`-`$8E45`) read, for the
//! stage loaded at `$C9E7` from the word at `$8F99 + 2 x $58`:
//!
//! - the screen table at the word `$86`: a word per screen, the screens row by row, `$8E + 1`
//!   to a row (`$8DA9`: the index is `screen_y x ($8E + 1) + screen_x`);
//! - a screen: 64 bytes, a 32x32 block per byte, 8 to a row, 8 rows (the last one half shown,
//!   a screen being 240 pixels high);
//! - a block: 16 tiles, row by row, at the word `$88` plus 16 x the block, and its attribute
//!   byte at the word `$8A` plus the block;
//! - all of it in the stage's 8 KiB PRG banks `$59` and `$59 + 1` at `$A000`/`$C000` (`$8705`,
//!   PRG mode 1).
//!
//! The camera is `$7C:$7B` (screen, pixels) across and `$7E:$7D` down. The nametables are
//! stacked (horizontal mirroring): a ring of 32 columns across, and the screen row's parity
//! picks the nametable (`$CBB4`). The decoder reads the layout for the world column under each
//! margin column and keeps a row only when its visible columns are the stage's (the self-check
//! against the centre: the title, the menus, the cut scenes and the status bar keep empty
//! margins).

use super::{BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// The decoder.
pub struct Tmnt3;

/// CRC-32 of the USA build's data (iNES header excluded).
pub const SOURCE_CRC: u32 = 0xBB6D_7949;

const CAMERA_X_HIGH: u16 = 0x007C;
const CAMERA_X: u16 = 0x007B;
const CAMERA_Y_HIGH: u16 = 0x007E;
const CAMERA_Y: u16 = 0x007D;
const SCREENS: u16 = 0x0086;
const BLOCKS: u16 = 0x0088;
const ATTRIBUTES: u16 = 0x008A;
const WIDTH: u16 = 0x008E;
const HEIGHT: u16 = 0x008F;
const BANK: u16 = 0x0059;
/// The ring of the nametable across, in tile columns.
const RING: i32 = 32;
/// How many of a row's 32 visible columns must show the stage.
const CENTRE_MATCHES: usize = 28;

impl MarginDecoder for Tmnt3 {
    fn decode_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        let coarse_y = i32::from(row.coarse_y());
        if coarse_y >= 30 {
            return true;
        }
        let stage = Stage::of(memory);
        let camera_x = (i32::from(memory.ram(CAMERA_X_HIGH)) << 8) | i32::from(memory.ram(CAMERA_X));
        // The world screen row on display with the row's nametable parity.
        let camera_screen_y = i32::from(memory.ram(CAMERA_Y_HIGH));
        let camera_row = camera_screen_y * 30 + i32::from(memory.ram(CAMERA_Y) >> 3);
        let parity = i32::from(row.nametable_y());
        let screen_y = if camera_screen_y & 1 == parity { camera_screen_y } else { camera_screen_y + 1 };
        let world_y = screen_y * 30 + coarse_y;
        if !(camera_row - 2..camera_row + 32).contains(&world_y) {
            return true;
        }
        let left = super::resolve_ring(i32::from(row.coarse_x()), RING, camera_x >> 3);
        let matching = (0..32)
            .filter(|&column| {
                stage.tile(memory, left + column, screen_y, coarse_y).is_some_and(|(tile, _)| {
                    (memory.nametable)(nametable_address(*row, column)) == tile
                })
            })
            .count();
        if matching < CENTRE_MATCHES {
            return true;
        }
        for column in columns {
            if let Some((tile, palette)) = stage.tile(memory, left + column, screen_y, coarse_y) {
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
    blocks: u16,
    attributes: u16,
    width: i32,
    height: i32,
    bank: usize,
}

fn ram_word(memory: &DecoderMemory<'_>, address: u16) -> u16 {
    u16::from(memory.ram(address)) | (u16::from(memory.ram(address + 1)) << 8)
}

impl Stage {
    fn of(memory: &DecoderMemory<'_>) -> Self {
        Self {
            screens: ram_word(memory, SCREENS),
            blocks: ram_word(memory, BLOCKS),
            attributes: ram_word(memory, ATTRIBUTES),
            width: i32::from(memory.ram(WIDTH)) + 1,
            height: i32::from(memory.ram(HEIGHT)) + 1,
            bank: usize::from(memory.ram(BANK)),
        }
    }

    /// A byte of the stage's data banks at CPU `address` (`$A000`-`$DFFF`).
    fn data(&self, memory: &DecoderMemory<'_>, address: u16) -> Option<u8> {
        let offset = usize::from(address.checked_sub(0xA000)?);
        if offset >= 0x4000 {
            return None;
        }
        let banks = (memory.prg_rom.len() / 0x2000).max(1);
        memory.prg_rom.get((self.bank % banks) * 0x2000 + offset).copied()
    }

    fn word(&self, memory: &DecoderMemory<'_>, address: u16) -> Option<u16> {
        Some(u16::from(self.data(memory, address)?) | (u16::from(self.data(memory, address.checked_add(1)?)?) << 8))
    }

    /// The tile and palette at world tile column `x`, row `y` (0-29) of world screen row
    /// `screen_y`.
    fn tile(&self, memory: &DecoderMemory<'_>, x: i32, screen_y: i32, y: i32) -> Option<(u8, u8)> {
        let screen_x = x >> 5;
        if !(0..self.width).contains(&screen_x) || !(0..self.height).contains(&screen_y) {
            return None;
        }
        let index = u16::try_from(screen_y * self.width + screen_x).ok()?;
        let screen = self.word(memory, self.screens.checked_add(index.checked_mul(2)?)?)?;
        let column = x & 31;
        let cell = u16::try_from((y >> 2) * 8 + (column >> 2)).ok()?;
        let block = u16::from(self.data(memory, screen.checked_add(cell)?)?);
        let within = u16::try_from((y & 3) * 4 + (column & 3)).ok()?;
        let tile = self.data(memory, self.blocks.checked_add(block * 16 + within)?)?;
        let attribute = self.data(memory, self.attributes.checked_add(block)?)?;
        let shift = ((y >> 1) & 1) * 4 + ((column >> 1) & 1) * 2;
        Some((tile, (attribute >> shift) & 3))
    }
}

/// The nametable address of screen column `column` (0 = the left edge) of `row`.
fn nametable_address(row: BackgroundRow, column: i32) -> u16 {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // 0..32.
    let plane = (i32::from(row.coarse_x()) + column).rem_euclid(32) as u16;
    0x2000 | (u16::from(row.nametable_y()) << 11) | (u16::from(row.coarse_y()) << 5) | plane
}
