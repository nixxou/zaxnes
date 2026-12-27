//! IronSword: Wizards & Warriors II (USA): the margins of a room, from the game's own map.
//!
//! AxROM: one nametable page (single screen) holds the playfield, a ring of 32 x 30 tiles the
//! game scrolls across and down; the status bar is the other page, shown after a sprite-0 split
//! (bank 1 `$8BFF`). The room's map is in the level's bank (`$C4`), read by the room's drawers
//! (that bank's entries `$8000`/`$8003` for a row, `$8006`/`$8009` for a column, `$8750` the
//! whole screen at a room's start; in the Wind level's bank 5 at `$85D8`, `$85E8`, `$8698`,
//! `$868C`) for the world pixel `(x, y)`:
//!
//! - the screen: its id at `($31)[$038B[y >> 8] + (x >> 8)]` (an 8-bit index: `$038B` holds each
//!   row of screens' first one, the room `$40 + 1` screens across and `$41 + 1` down);
//! - a screen of 256 x 256 pixels: 8 x 8 blocks of 32, the block at the word `($33)[2 id]` plus
//!   `(y >> 5 & 7) << 3 | (x >> 5 & 7)`;
//! - a block: 4 x 4 tiles, at the word `($35)[2 block]` plus `(y >> 3 & 3) << 2 | (x >> 3 & 3)`.
//!
//! The playfield's attributes are all 0 (one sub-palette, the status bar's are the other page's):
//! a margin tile is in sub-palette 0.
//!
//! The ring is not aligned on the world: a room's first screen is drawn with the scroll at 0
//! from the camera's place (`$8750`), and the scroll (`$02` across, `$03` down, modulo 240) moves
//! with the camera (`$54:$53`, `$56:$55`, bank 0 `$EEEF`) from there; the drawers sample the map
//! at the camera plus the edge. So a ring column `c` holds the map at `x = 8c + (camera - $02)`
//! modulo 256, a ring row `r` at `y = 8r + (camera - $03)` modulo 240, the instance nearest the
//! camera. A row keeps its margins only when its visible columns at both edges are the room's
//! (the self-check against the centre: the title, the maps, the shops and the status bar keep
//! empty margins).

use super::{BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// The decoder.
pub struct IronSword;

/// CRC-32 of the USA build's data (iNES header excluded).
pub const SOURCE_CRC: u32 = 0x2328_046E;

/// CRC-32 of the European (PAL) build's data: banks 2-6, the map, and the RAM the same.
pub const SOURCE_CRC_EUROPE: u32 = 0x694C_801F;

/// The decoder of every build with the USA's map and RAM.
pub static IRONSWORD: IronSword = IronSword;

const CAMERA_X: u16 = 0x0053;
const CAMERA_Y: u16 = 0x0055;
const SCROLL_X: u16 = 0x0002;
const SCROLL_Y: u16 = 0x0003;
const WIDTH: u16 = 0x0040;
const HEIGHT: u16 = 0x0041;
const MAP: u16 = 0x0031;
const SCREENS: u16 = 0x0033;
const BLOCKS: u16 = 0x0035;
const ROW_STARTS: u16 = 0x038B;
const LEVEL_BANK: u16 = 0x00C4;
/// The columns of each edge checked against the nametable, and how many must match.
const EDGE_COLUMNS: [i32; 10] = [1, 2, 3, 4, 5, 26, 27, 28, 29, 30];
const EDGE_MATCHES: usize = 9;
/// How many edge columns must hold a tile other than the blank one to judge a row.
const BLANK_TILE: u8 = 0;
const EDGE_DRAWN: usize = 4;
/// The status bar's split (sprite 0, bank 1 `$8BFF`): the first line of the status bar.
const SPLIT_LINE: i32 = 176;

impl MarginDecoder for IronSword {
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
        let room = Room::of(memory);
        let camera_x = word(memory, CAMERA_X);
        let camera_y = word(memory, CAMERA_Y);
        // The map's x under the row's first ring column (the screen's first), the instance nearest the camera.
        let ring_x = i32::from(row.coarse_x()) * 8 + (camera_x - i32::from(memory.ram(SCROLL_X))).rem_euclid(256);
        let x0 = nearest(ring_x, 256, camera_x);
        let ring_y = ring_row * 8 + (camera_y - i32::from(memory.ram(SCROLL_Y))).rem_euclid(240);
        let y = nearest(ring_y, 240, camera_y + 96);
        let mut counted = 0;
        let mut differing = 0;
        for &column in &EDGE_COLUMNS {
            let shown = (memory.nametable)(nametable_address(i32::from(row.coarse_x()) + column, ring_row));
            let map = room.tile(memory, x0 + column * 8, y);
            if shown == BLANK_TILE && map.is_none_or(|tile| tile == BLANK_TILE) {
                continue;
            }
            counted += 1;
            if map != Some(shown) {
                differing += 1;
            }
        }
        // A row that runs across the status bar's split (line 176: the row is kept on its line
        // with fine Y 1, so it covers that line - 1 to line + 6) would show its last lines in the
        // margins under the split, beside the status bar: it keeps empty margins.
        let straddles = row.line - 1 < SPLIT_LINE && row.line + 6 >= SPLIT_LINE;
        if straddles || counted < EDGE_DRAWN || differing > EDGE_COLUMNS.len() - EDGE_MATCHES {
            // Not the room: the margins stay empty, and the centre's first columns, which the
            // decoder redraws for every row, are the nametable's own, in the row's own colours;
            // column 0 is left out, as the game hides it (`$01` = `$18`): with a fine x scroll it
            // reaches into the left margin (the status bar's first icon).
            for column in columns.filter(|&column| (1..self.redrawn_left_columns()).contains(&column)) {
                let ring_column = i32::from(row.coarse_x()) + column;
                let tile = (memory.nametable)(nametable_address(ring_column, ring_row));
                let attribute = (memory.nametable)(attribute_address(ring_column, ring_row));
                let shift = ((ring_row & 2) << 1) | (ring_column.rem_euclid(32) & 2);
                out.push(DecodedTile {
                    column,
                    tile,
                    palette: (attribute >> shift) & 3,
                });
            }
            return true;
        }
        for column in columns {
            if let Some(tile) = room.tile(memory, x0 + column * 8, y) {
                out.push(DecodedTile { column, tile, palette: 0 });
            }
        }
        true
    }

    /// The game hides the background's leftmost 8 pixels (`$01` = `$18`), where the column
    /// coming in scrolling right is drawn (the ring column of the camera's x).
    fn decodes_masked_column(&self) -> bool {
        true
    }

    /// The hidden 8 pixels span two columns with a fine x scroll: both are redrawn from the map.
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
        if row.line >= 0 {
            return false;
        }
        self.decode_row(memory, row, columns, out);
        !out.is_empty()
    }

    fn fills_first_row_margins(&self) -> bool {
        true
    }
}

/// `value` plus a multiple of `ring`, the one nearest `around`.
fn nearest(value: i32, ring: i32, around: i32) -> i32 {
    value + (around - value + ring / 2).div_euclid(ring) * ring
}

/// The room's map, as the drawers read it.
struct Room {
    width: i32,
    height: i32,
    bank: usize,
}

impl Room {
    fn of(memory: &DecoderMemory<'_>) -> Self {
        Self {
            width: (i32::from(memory.ram(WIDTH)) + 1) * 256,
            height: (i32::from(memory.ram(HEIGHT)) + 1) * 256,
            bank: usize::from(memory.ram(LEVEL_BANK) & 7),
        }
    }

    /// The tile at world pixel `(x, y)`.
    fn tile(&self, memory: &DecoderMemory<'_>, x: i32, y: i32) -> Option<u8> {
        if x < 0 || y < 0 || x >= self.width || y >= self.height {
            return None;
        }
        let index = (i32::from(memory.ram(ROW_STARTS + u16::try_from(y >> 8).ok()?)) + (x >> 8)) & 0xFF;
        let id = i32::from(self.read(memory, word(memory, MAP) + index)?);
        let screen = self.word_at(memory, word(memory, SCREENS) + ((id * 2) & 0xFF))?;
        let block = i32::from(self.read(memory, screen + ((((y & 0xFF) >> 2) & 0xF8) | ((x & 0xFF) >> 5)))?);
        let tiles = self.word_at(memory, word(memory, BLOCKS) + ((block * 2) & 0xFF))?;
        self.read(memory, tiles + (((y >> 1) & 0x0C) | ((x & 0x1F) >> 3)))
    }

    fn word_at(&self, memory: &DecoderMemory<'_>, address: i32) -> Option<i32> {
        Some(i32::from(self.read(memory, address)?) | (i32::from(self.read(memory, address + 1)?) << 8))
    }

    /// A byte at CPU address `address` with the level's bank at `$8000` (the RAM below `$0800`).
    fn read(&self, memory: &DecoderMemory<'_>, address: i32) -> Option<u8> {
        let address = address & 0xFFFF;
        match address {
            0x0000..=0x1FFF => Some(memory.ram(u16::try_from(address & 0x07FF).ok()?)),
            0x8000..=0xFFFF => memory
                .prg_rom
                .get(self.bank * 0x8000 + usize::try_from(address - 0x8000).ok()?)
                .copied(),
            _ => None,
        }
    }
}

fn word(memory: &DecoderMemory<'_>, low: u16) -> i32 {
    i32::from(memory.ram(low)) | (i32::from(memory.ram(low + 1)) << 8)
}

/// The attribute byte of ring tile column `column` on ring row `ring_row`.
fn attribute_address(column: i32, ring_row: i32) -> u16 {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // 0..32 and 0..30.
    let (column, row) = (column.rem_euclid(32) as u16, ring_row as u16);
    0x23C0 | ((row >> 2) << 3) | (column >> 2)
}

/// The nametable address of ring tile column `column` on ring row `ring_row`.
fn nametable_address(column: i32, ring_row: i32) -> u16 {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // 0..32 and 0..30.
    let (column, row) = (column.rem_euclid(32) as u16, ring_row as u16);
    0x2000 | (row << 5) | column
}
