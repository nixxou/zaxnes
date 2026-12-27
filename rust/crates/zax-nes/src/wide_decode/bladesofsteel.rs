//! Blades of Steel (USA): the margins of the rink, from the game's own map of the rink.
//!
//! The rink is drawn by bank 1's column routine (`$835C`, called by the camera's scroll at
//! `$81AE`/`$81F7`): a world tile column `c` (the camera's column `$46` plus 34, or less 2) is
//! read from a map of 4 screens across by 2 down. The screen of column `c` and of the vertical
//! half `v` is the word at `$A879 + 2 x ((c >> 5) & 3) + 8 x v` (the USA's addresses: the
//! decoder takes them from the code's operands, the European builds having them elsewhere); a screen is 8 x 8 blocks (a byte
//! each, the block of tile row `r` at `((c >> 2) & 7) + 8 x ((r >> 2) & 7)`), a block 4 x 4 tiles
//! from the word at `$AA09` (16 bytes a block, rows of 4), and its attribute byte is `$B43B` plus
//! the block (`$842D`, `$84B6`). Nametable row `r` (0-29) holds the in-screen row `r` of the
//! vertical half `v = h` for `r` below `$47 & 31` and `h ^ 1` from there, `h` being bit 5 of
//! `$47` inverted (`$8366`, `$83C5`); an attribute half (two rows) takes the half of its first
//! row (`$84E1`: the low nibble kept from the row above the split). The split row itself holds
//! one half or the other by the way the camera came down or up (the row routine `$846E` draws
//! the row it reaches): the decoder takes the one the centre shows.
//!
//! Only in play (`$18` = 5), and each row checked against what the nametable shows of it at the
//! screen: a row that does not match (the intro's panel, the menus over the rink, a row the game
//! is still redrawing after a vertical scroll) keeps empty margins. Nothing past the map's 128
//! columns.

use super::history::nametable_tile;
use super::{resolve_ring, BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// The decoder.
pub struct BladesOfSteel;

/// The decoder of Blades of Steel (USA).
pub static BLADES_OF_STEEL: BladesOfSteel = BladesOfSteel;

/// CRC-32 of the ROM's data, iNES header excluded.
pub const SOURCE_CRC: u32 = 0x8AB5_2A24;

/// The other builds with the same map (USA Virtual Console; Europe and its Virtual Console, whose
/// tables are elsewhere in bank 1: read from the code's operands).
pub const OTHER_CRCS: [u32; 3] = [0x1394_B713, 0xC0ED_EDD0, 0x8110_29EE];

const STATE: u16 = 0x0018;
const GAMEPLAY: u8 = 5;
const CAMERA_LOW: u16 = 0x0040;
const CAMERA_HIGH: u16 = 0x0041;
/// The top row of the view's split between the map's two vertical halves.
const SPLIT: u16 = 0x0047;
/// Bank 1, where the map is read from (`$8000`-`$BFFF`).
const BANK: usize = 1;
/// The operands of the code's reads of the map's tables, which move between builds: the screens'
/// words (`$8527 LDA $A879,Y`), the blocks' word (`$8555 LDA $AA09`), the attributes
/// (`$8430 LDA $B43B,Y`).
const SCREENS_OPERAND: u16 = 0x8528;
const BLOCKS_OPERAND: u16 = 0x8556;
const ATTRIBUTES_OPERAND: u16 = 0x8431;
/// The map's tile columns (4 screens of 32).
const MAP_COLUMNS: i32 = 128;
/// The centre's columns a row may differ by and still be the rink (none seen; one for a tile an
/// object of the background redraws).
const MISMATCHES: usize = 1;

fn rom(memory: &DecoderMemory<'_>, address: u16) -> u8 {
    memory.prg_rom.get(BANK * 0x4000 + usize::from(address & 0x3FFF)).copied().unwrap_or(0)
}

fn word(memory: &DecoderMemory<'_>, address: u16) -> u16 {
    u16::from(rom(memory, address)) | (u16::from(rom(memory, address.wrapping_add(1))) << 8)
}

/// The block of world column `column` (0-127) at nametable row `row`, its vertical half picked
/// by `half_row`; the split row itself of the first half with `boundary`.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // Columns masked to a few bits.
fn block(memory: &DecoderMemory<'_>, column: i32, row: u8, half_row: u8, boundary: bool) -> u8 {
    let split = memory.ram(SPLIT);
    let first = ((split >> 5) & 1) ^ 1;
    let half = if half_row < split & 31 || (boundary && half_row == split & 31) {
        first
    } else {
        first ^ 1
    };
    let screens = word(memory, SCREENS_OPERAND);
    let screen = word(memory, screens + 2 * (((column >> 5) & 3) as u16 + 4 * u16::from(half)));
    let index = ((column >> 2) & 7) as u16 + 8 * u16::from((row >> 2) & 7);
    rom(memory, screen.wrapping_add(index))
}

/// The tile and the sub-palette of world column `column` at nametable row `row` (`boundary`: as
/// for [`block`]).
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // Columns masked to a few bits.
fn tile(memory: &DecoderMemory<'_>, column: i32, row: u8, boundary: bool) -> (u8, u8) {
    let id = block(memory, column, row, row, boundary);
    let tiles = word(memory, word(memory, BLOCKS_OPERAND));
    let at = tiles
        .wrapping_add(u16::from(id) * 16)
        .wrapping_add(u16::from(row & 3) * 4)
        .wrapping_add((column & 3) as u16);
    let attributes = word(memory, ATTRIBUTES_OPERAND);
    let attribute = rom(memory, attributes.wrapping_add(u16::from(block(memory, column, row, row & !1, boundary))));
    let shift = ((row >> 1) & 1) * 4 + (((column >> 1) & 1) as u8) * 2;
    (rom(memory, at), (attribute >> shift) & 3)
}

impl MarginDecoder for BladesOfSteel {
    fn decode_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        if memory.ram(STATE) != GAMEPLAY || row.coarse_y() >= 30 {
            return true;
        }
        let camera = i32::from(memory.ram(CAMERA_LOW)) | (i32::from(memory.ram(CAMERA_HIGH)) << 8);
        let first = (resolve_ring(row.ring_x(), 512, camera) - i32::from(row.fine_x)) >> 3;
        let nametable_row = row.coarse_y();
        // The row checked against the centre (the screen's 32 columns, inside the map).
        let mismatches = |boundary: bool| {
            (0..32)
                .filter(|&column| (0..MAP_COLUMNS).contains(&(first + column)))
                .filter(|&column| {
                    nametable_tile(memory, *row, column).0
                        != tile(memory, first + column, nametable_row, boundary).0
                })
                .count()
        };
        // The split row holds the first half's row or the other's, by the way the camera came
        // (scrolling up the row routine draws it from the first half, `$47` 0 at the top: row 0
        // of the lower half): the one the centre shows.
        let mut boundary = false;
        let mut count = mismatches(false);
        if nametable_row == memory.ram(SPLIT) & 31 && count > 0 {
            let other = mismatches(true);
            if other < count {
                boundary = true;
                count = other;
            }
        }
        if count > MISMATCHES {
            return true;
        }
        for column in columns {
            let x = first + column;
            if !(0..MAP_COLUMNS).contains(&x) {
                continue;
            }
            let (tile, palette) = tile(memory, x, nametable_row, boundary);
            out.push(DecodedTile { column, tile, palette });
        }
        true
    }
}
