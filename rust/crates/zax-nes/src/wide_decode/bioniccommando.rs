//! Bionic Commando (USA): the margins of every area, from the game's own screen layouts.
//!
//! An area is a grid of screens `$45` wide. The fixed bank's row and column drawers (`$CF63`,
//! `$CFB8`) read, through pointers the area's set-up leaves in zero page:
//!
//! - the screen at grid index `s` (screen row x `$45` + screen column): `($F0),s` in PRG bank 2;
//! - its 64-byte layout: the word at `($F2) + 2 x` that screen in PRG bank 0, bit 14 the 16 KiB
//!   bank (0 or 1) of the layout, the rest its address; a byte per 32x32 block, 8 to a row;
//! - a block: 7 bytes at `($F4) + 7 x` the block in PRG bank `$F6`: the first tile of its four
//!   16x16 quarters, column by column (top left, bottom left, top right, bottom right; a quarter
//!   is that tile and the next three, also column by column), then its attribute bits
//!   (`$CFE9`-`$D020`; the order checked against the nametables: 960 of 960 tiles).
//!
//! The camera is `$B6:$B7` across (screens, pixels) and `$B9:$BA` down (screens, lines 0-239). A
//! screen is 240 lines: nametable row `r` is the screen the camera's top is in, or the next one
//! below when `r` is above the camera's line. The decoder reads the layout for the world column
//! under each margin column (the row's left edge on the ring of 64 columns near the camera), and
//! keeps a row only when its visible columns are the area's (the self-check against the centre:
//! the title, the maps, the menus and the messages keep empty margins).

use super::{BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// The decoder.
pub struct BionicCommando;

/// CRC-32 of the USA build's data (iNES header excluded; CHR-RAM).
pub const SOURCE_CRC: u32 = 0xD257_4720;
/// The same of the European build: the same fixed bank and screen tables.
pub const SOURCE_CRC_EUROPE: u32 = 0xFA7E_E642;

const CAMERA_X_HIGH: u16 = 0x00B6;
const CAMERA_X: u16 = 0x00B7;
const CAMERA_Y_HIGH: u16 = 0x00B9;
const CAMERA_Y: u16 = 0x00BA;
const GRID_WIDTH: u16 = 0x0045;
const SCREENS: u16 = 0x00F0;
const LAYOUTS: u16 = 0x00F2;
const BLOCKS: u16 = 0x00F4;
const BLOCK_BANK: u16 = 0x00F6;
/// The ring of two nametables side by side, in tile columns.
const RING: i32 = 64;
/// How many of a row's 32 visible columns must show the area.
const CENTRE_MATCHES: usize = 26;

impl MarginDecoder for BionicCommando {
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
        let width = i32::from(memory.ram(GRID_WIDTH));
        if width == 0 {
            return true;
        }
        let camera_x = (i32::from(memory.ram(CAMERA_X_HIGH)) << 8) | i32::from(memory.ram(CAMERA_X));
        let camera_y = i32::from(memory.ram(CAMERA_Y));
        let mut screen_y = i32::from(memory.ram(CAMERA_Y_HIGH));
        if coarse_y * 8 < (camera_y & !7) {
            screen_y += 1;
        }
        let ring_left = i32::from(row.nametable_x()) * 32 + i32::from(row.coarse_x());
        let left = super::resolve_ring(ring_left, RING, camera_x >> 3);
        let area = Area { width, screen_y };
        let matching = (0..32)
            .filter(|&column| {
                area.tile(memory, left + column, coarse_y).is_some_and(|(tile, _)| {
                    (memory.nametable)(nametable_address(*row, column)) == tile
                })
            })
            .count();
        if matching < CENTRE_MATCHES {
            return true;
        }
        for column in columns {
            if let Some((tile, palette)) = area.tile(memory, left + column, coarse_y) {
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

/// A byte of PRG bank `bank` (16 KiB) at CPU `address` (`$8000`-`$BFFF`).
fn banked(memory: &DecoderMemory<'_>, bank: usize, address: u16) -> Option<u8> {
    let offset = usize::from(address.checked_sub(0x8000)?);
    if offset >= 0x4000 {
        return None;
    }
    memory.prg_rom.get(bank * 0x4000 + offset).copied()
}

fn ram_word(memory: &DecoderMemory<'_>, address: u16) -> u16 {
    u16::from(memory.ram(address)) | (u16::from(memory.ram(address + 1)) << 8)
}

/// The area on screen: its grid's width in screens, and the screen row a nametable row is of.
struct Area {
    width: i32,
    screen_y: i32,
}

impl Area {
    /// The tile and palette at world tile column `x`, nametable row `y` (0-29).
    fn tile(&self, memory: &DecoderMemory<'_>, x: i32, y: i32) -> Option<(u8, u8)> {
        let screen_x = x >> 5;
        if !(0..self.width).contains(&screen_x) || self.screen_y < 0 {
            return None;
        }
        let index = u16::try_from(self.screen_y * self.width + screen_x).ok()?;
        let screen = banked(memory, 2, ram_word(memory, SCREENS).checked_add(index)?)?;
        let at = ram_word(memory, LAYOUTS).checked_add(u16::from(screen) * 2)?;
        let word = u16::from(banked(memory, 0, at)?) | (u16::from(banked(memory, 0, at + 1)?) << 8);
        let layout_bank = usize::from((word >> 14) & 1);
        let layout = word & 0xBFFF;
        let (column, line) = (x & 31, y);
        let cell = u16::try_from((line >> 2) * 8 + (column >> 2)).ok()?;
        let block = banked(memory, layout_bank, layout.checked_add(cell)?)?;
        let entry = ram_word(memory, BLOCKS).checked_add(u16::from(block) * 7)?;
        let bank = usize::from(memory.ram(BLOCK_BANK) & 0x0F);
        let quarter = u16::try_from(((column >> 1) & 1) * 2 + ((line >> 1) & 1)).ok()?;
        let first = banked(memory, bank, entry.checked_add(quarter)?)?;
        let tile = first.wrapping_add(u8::try_from((column & 1) * 2 + (line & 1)).ok()?);
        let attribute = banked(memory, bank, entry.checked_add(4)?)?;
        let shift = ((line >> 1) & 1) * 4 + ((column >> 1) & 1) * 2;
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
