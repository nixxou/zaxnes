//! Wizards & Warriors (USA): the margins of a level, from the game's own map.
//!
//! AxROM: one nametable (single screen), a ring of 32 x 30 tiles the game scrolls across and
//! down; its status bar is the other nametable page, shown after a sprite-0 split. The game's
//! background drawers (bank 2, called once a frame through `$8003`: `$80D7`) build the column
//! that comes in at an edge (`$84A2`, into `$DE`-`$FB`) and the row (`$81F1`, into `$0633`) from
//! the level's map, for the world pixel under them (`$4E:$4D` across, `$50:$4F` down; `$8587`):
//!
//! - the screen: 256 x 256 pixels, its id the byte at the word `$9D` plus `$05C6[y >> 8]` (the
//!   row's first screen: y x the width, `$3E + 1` screens) plus `x >> 8`;
//! - a screen: 4 x 4 blocks of 64 pixels, the block at the word `($22)[id] | ($24)[id] << 8`
//!   plus `(x >> 6 & 3) | (y >> 6 & 3) << 2`;
//! - a 64-pixel block: 2 x 2 blocks of 32 pixels, at `$AAA9[b] | $ABA9[b] << 8` plus the word
//!   `$1E`, plus `(x >> 5 & 1) | (y >> 5 & 1) << 1`;
//! - a 32-pixel block: 4 x 4 tiles, at `$8F69[b] | $9011[b] << 8` plus the word `$20`, plus
//!   `(x >> 3 & 3) | (y >> 3 & 3) << 2`;
//! - all of it in bank 2, which the drawers run in.
//!
//! The ring holds world y modulo 240 (the scroll `$61`, `$D42F`-`$D45D`) and x modulo 256. The
//! colours are a row's: the game writes a row's attribute bytes with one value across its six
//! middle bytes (`$6D`, bank 0 `$8540`-`$8551`, worked out by bank 2 `$8102`-`$818C` from the
//! row's y alone), so a margin tile takes the attribute of its own row, the middle byte.
//!
//! The camera (`$4A:$49` across, `$4C:$4B` down) stays within the level, `$3E` screens across
//! past the first (`$D392`); past the level's sides nothing is drawn. A row keeps its margins
//! only when its visible columns at both edges are the level's (the self-check against the
//! centre: the title, the menus, the status bar and the transitions keep empty margins).

use super::{resolve_ring, BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// The decoder.
pub struct WizardsAndWarriors;

/// CRC-32 of the USA build's data (iNES header excluded).
pub const SOURCE_CRC: u32 = 0x505F_9715;

/// CRC-32 of Rev 1's data: bank 3 alone differs (its sprite builder), the map is the same.
pub const SOURCE_CRC_REV1: u32 = 0x2653_5EF5;

/// CRC-32 of the European (PAL) build's data: bank 2, the map and its tables, is the same.
pub const SOURCE_CRC_EUROPE: u32 = 0x5E6D_9975;

const CAMERA_X: u16 = 0x0049;
const CAMERA_X_HIGH: u16 = 0x004A;
const CAMERA_Y: u16 = 0x004B;
const CAMERA_Y_HIGH: u16 = 0x004C;
const WIDTH: u16 = 0x003E;
const HEIGHT: u16 = 0x003F;
const SCREENS: u16 = 0x009D;
const BLOCKS_LOW: u16 = 0x0022;
const BLOCKS_HIGH: u16 = 0x0024;
const QUARTERS: u16 = 0x001E;
const TILES: u16 = 0x0020;
const ROW_STARTS: u16 = 0x05C6;
/// The playfield's background colours, `$3F01` the byte below this one.
const PALETTE_END: u16 = 0x05C6;
/// Bank 2's tables of the 64- and 32-pixel blocks.
const QUARTER_LOW: u16 = 0xAAA9;
const QUARTER_HIGH: u16 = 0xABA9;
const TILE_LOW: u16 = 0x8F69;
const TILE_HIGH: u16 = 0x9011;
const MAP_BANK: usize = 2;
/// The columns of each edge checked against the nametable, and how many must match.
const EDGE_COLUMNS: [i32; 10] = [1, 2, 3, 4, 5, 26, 27, 28, 29, 30];
const EDGE_MATCHES: usize = 9;

impl MarginDecoder for WizardsAndWarriors {
    fn decode_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        let ring_row = i32::from(row.coarse_y());
        if ring_row >= 30 {
            return true;
        }
        let level = Level::of(memory);
        let camera_x = word(memory, CAMERA_X, CAMERA_X_HIGH);
        let camera_y = word(memory, CAMERA_Y, CAMERA_Y_HIGH);
        let left = resolve_ring(i32::from(row.coarse_x()), 32, camera_x >> 3);
        let y = resolve_ring(ring_row, 30, (camera_y >> 3) + 12);
        let matching = EDGE_COLUMNS
            .iter()
            .filter(|&&column| {
                level.tile(memory, left + column, y).is_some_and(|tile| {
                    (memory.nametable)(nametable_address(left + column, ring_row)) == tile
                })
            })
            .count();
        if matching < EDGE_MATCHES {
            return true;
        }
        // The row's colours: its middle attribute byte (one value across, see above), in the
        // margin palette (sub-palettes 4-7).
        let attribute = (memory.nametable)(0x23C0 + u16::try_from((ring_row >> 2) * 8 + 3).unwrap_or(0));
        for column in columns {
            let world = left + column;
            if let Some(tile) = level.tile(memory, world, y) {
                let shift = ((ring_row & 2) << 1) | (world & 2);
                out.push(DecodedTile {
                    column,
                    tile,
                    palette: 4 + ((attribute >> shift) & 3),
                });
            }
        }
        true
    }

    /// The game hides the background's leftmost 8 pixels, where it draws the column coming in
    /// at the right edge (`$80FA`: the ring's column of the camera's x, scrolling right).
    fn decodes_masked_column(&self) -> bool {
        true
    }

    /// The hidden 8 pixels span two columns with a fine x scroll; the wide picture composes them
    /// from records, which take the frame's last palette (the status bar's): both are redrawn
    /// from the map in the playfield's colours.
    fn redrawn_left_columns(&self) -> i32 {
        2
    }

    /// The screen's first row, above the picture's top with a fine y scroll: decoded as the
    /// others (the playfield has no status bar on top).
    fn decode_extra_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        // Above the screen only: under it is the status bar.
        if row.line >= 0 {
            return false;
        }
        self.decode_row(memory, row, columns, out);
        !out.is_empty()
    }

    fn fills_first_row_margins(&self) -> bool {
        true
    }

    /// The playfield's colours: the status bar under the split puts its own in the background
    /// sub-palettes (bank 0 $809C-$815E), which the frame ends with; the NMI writes the
    /// playfield's back at the frame's start from $05B7-$05C5, last first ($8626-$863D:
    /// $3F01 = $05C5, $3F0F = $05B7).
    fn margin_palette(&self, memory: &DecoderMemory<'_>) -> Option<[u8; 16]> {
        let mut palette = [0x0F; 16];
        for (index, entry) in palette.iter_mut().enumerate().skip(1) {
            *entry = memory.ram(PALETTE_END - u16::try_from(index).unwrap_or(0)) & 0x3F;
        }
        Some(palette)
    }
}

/// The level's map, as the drawers read it.
struct Level {
    width: i32,
    height: i32,
}

impl Level {
    fn of(memory: &DecoderMemory<'_>) -> Self {
        Self {
            width: i32::from(memory.ram(WIDTH)) + 1,
            height: i32::from(memory.ram(HEIGHT)) + 1,
        }
    }

    /// The tile of world tile column `column`, world tile row `row`.
    fn tile(&self, memory: &DecoderMemory<'_>, column: i32, row: i32) -> Option<u8> {
        if column < 0 || row < 0 || column >= self.width * 32 || row >= self.height * 32 {
            return None;
        }
        let x = column * 8;
        let y = row * 8;
        let screen = i32::from(memory.ram(ROW_STARTS + u16::try_from(y >> 8).ok()?)) + (x >> 8);
        let id = read(memory, word(memory, SCREENS, SCREENS + 1) + screen)?;
        let id = i32::from(id);
        let blocks = i32::from(read(memory, word(memory, BLOCKS_LOW, BLOCKS_LOW + 1) + id)?)
            | (i32::from(read(memory, word(memory, BLOCKS_HIGH, BLOCKS_HIGH + 1) + id)?) << 8);
        let block = i32::from(read(memory, blocks + ((x >> 6) & 3) + (((y >> 6) & 3) << 2))?);
        let quarters = (i32::from(read(memory, i32::from(QUARTER_LOW) + block)?)
            | (i32::from(read(memory, i32::from(QUARTER_HIGH) + block)?) << 8))
            + word(memory, QUARTERS, QUARTERS + 1);
        let quarter = i32::from(read(memory, quarters + ((x >> 5) & 1) + (((y >> 5) & 1) << 1))?);
        let tiles = (i32::from(read(memory, i32::from(TILE_LOW) + quarter)?)
            | (i32::from(read(memory, i32::from(TILE_HIGH) + quarter)?) << 8))
            + word(memory, TILES, TILES + 1);
        read(memory, tiles + ((x >> 3) & 3) + (((y >> 3) & 3) << 2))
    }
}

/// A byte at CPU address `address` with bank 2 at `$8000` (the RAM below `$0800`).
fn read(memory: &DecoderMemory<'_>, address: i32) -> Option<u8> {
    let address = address & 0xFFFF;
    match address {
        0x0000..=0x1FFF => Some(memory.ram(u16::try_from(address & 0x07FF).ok()?)),
        0x8000..=0xFFFF => memory
            .prg_rom
            .get(MAP_BANK * 0x8000 + usize::try_from(address - 0x8000).ok()?)
            .copied(),
        _ => None,
    }
}

fn word(memory: &DecoderMemory<'_>, low: u16, high: u16) -> i32 {
    i32::from(memory.ram(low)) | (i32::from(memory.ram(high)) << 8)
}

/// The nametable address of world tile column `world` on ring row `ring_row` (one screen).
fn nametable_address(world: i32, ring_row: i32) -> u16 {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // 0..32 and 0..30.
    let (column, row) = (world.rem_euclid(32) as u16, ring_row as u16);
    0x2000 | (row << 5) | column
}
