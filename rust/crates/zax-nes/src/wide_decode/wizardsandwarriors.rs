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

/// The decoder, for one layout of the game's RAM and map tables.
pub struct WizardsAndWarriors {
    layout: Layout,
}

/// CRC-32 of the USA build's data (iNES header excluded).
pub const SOURCE_CRC: u32 = 0x505F_9715;

/// CRC-32 of Rev 1's data: bank 3 alone differs (its sprite builder), the map is the same.
pub const SOURCE_CRC_REV1: u32 = 0x2653_5EF5;

/// CRC-32 of the European (PAL) build's data: bank 2, the map and its tables, is the same.
pub const SOURCE_CRC_EUROPE: u32 = 0x5E6D_9975;

/// CRC-32 of *Densetsu no Kishi Elrond* (Japan): the same drawers, its RAM and tables moved
/// (bank 2 `$8280`/`$8516`, `$85BF`).
pub const SOURCE_CRC_JAPAN: u32 = 0xA72F_DE03;

/// CRC-32 of *Tale-EnE* (Japan, beta): the USA build's RAM, the tables moved in bank 2.
pub const SOURCE_CRC_BETA: u32 = 0xA8B1_D1D1;

/// Where a build keeps what the decoder reads.
struct Layout {
    camera_x: u16,
    camera_y: u16,
    width: u16,
    height: u16,
    screens: u16,
    blocks_low: u16,
    blocks_high: u16,
    quarters: u16,
    tiles: u16,
    row_starts: u16,
    /// The playfield's background colours, `$3F01` the byte below this one.
    palette_end: u16,
    /// Bank 2's tables of the 64- and 32-pixel blocks.
    quarter_low: u16,
    quarter_high: u16,
    tile_low: u16,
    tile_high: u16,
}

/// The USA builds (Rev 0 and 1) and the European one.
pub static WIZARDSANDWARRIORS: WizardsAndWarriors = WizardsAndWarriors {
    layout: Layout {
        camera_x: 0x0049,
        camera_y: 0x004B,
        width: 0x003E,
        height: 0x003F,
        screens: 0x009D,
        blocks_low: 0x0022,
        blocks_high: 0x0024,
        quarters: 0x001E,
        tiles: 0x0020,
        row_starts: 0x05C6,
        palette_end: 0x05C6,
        quarter_low: 0xAAA9,
        quarter_high: 0xABA9,
        tile_low: 0x8F69,
        tile_high: 0x9011,
    },
};

/// *Densetsu no Kishi Elrond*: most of the zero page one byte on, the objects' and the level's
/// RAM `$14` on, the tables moved in bank 2.
pub static ELROND: WizardsAndWarriors = WizardsAndWarriors {
    layout: Layout {
        camera_x: 0x004A,
        camera_y: 0x004C,
        width: 0x003F,
        height: 0x0040,
        screens: 0x009E,
        blocks_low: 0x0023,
        blocks_high: 0x0025,
        quarters: 0x001F,
        tiles: 0x0021,
        row_starts: 0x05DA,
        palette_end: 0x05DA,
        quarter_low: 0xAB83,
        quarter_high: 0xAC83,
        tile_low: 0x9043,
        tile_high: 0x90EB,
    },
};

/// *Tale-EnE*: the USA build's RAM, the block tables moved.
pub static TALE_ENE: WizardsAndWarriors = WizardsAndWarriors {
    layout: Layout {
        camera_x: 0x0049,
        camera_y: 0x004B,
        width: 0x003E,
        height: 0x003F,
        screens: 0x009D,
        blocks_low: 0x0022,
        blocks_high: 0x0024,
        quarters: 0x001E,
        tiles: 0x0020,
        row_starts: 0x05C6,
        palette_end: 0x05C6,
        quarter_low: 0xAB63,
        quarter_high: 0xAC63,
        tile_low: 0x9023,
        tile_high: 0x90CB,
    },
};

const MAP_BANK: usize = 2;
/// The columns of each edge checked against the nametable, and how many must match.
const EDGE_COLUMNS: [i32; 10] = [1, 2, 3, 4, 5, 26, 27, 28, 29, 30];
const EDGE_MATCHES: usize = 9;
/// The blank tile, and how many edge columns must hold a drawn tile to judge a row.
const BLANK_TILE: u8 = 0;
const EDGE_DRAWN: usize = 4;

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
        let l = &self.layout;
        let level = Level::of(memory, l);
        let camera_x = word(memory, l.camera_x, l.camera_x + 1);
        let camera_y = word(memory, l.camera_y, l.camera_y + 1);
        let left = resolve_ring(i32::from(row.coarse_x()), 32, camera_x >> 3);
        let y = resolve_ring(ring_row, 30, (camera_y >> 3) + 12);
        // The edge columns where the nametable or the map has a drawn tile (the blank tile 0 on
        // both proves nothing: the status bar's and the screens' empty rows would match an empty
        // part of the map): at most one of them may differ, and enough of them must be there.
        let mut counted = 0;
        let mut differing = 0;
        for &column in &EDGE_COLUMNS {
            let shown = (memory.nametable)(nametable_address(left + column, ring_row));
            let map = level.tile(memory, left + column, y);
            if shown == BLANK_TILE && map.is_none_or(|tile| tile == BLANK_TILE) {
                continue;
            }
            counted += 1;
            if map != Some(shown) {
                differing += 1;
            }
        }
        if counted < EDGE_DRAWN || differing > EDGE_COLUMNS.len() - EDGE_MATCHES {
            // Not the level: the margins stay empty, and the centre's first columns, which the
            // decoder redraws for every row, are the nametable's own (the status bar's, a
            // screen's), in the row's own colours.
            for column in columns.filter(|&column| (0..self.redrawn_left_columns()).contains(&column)) {
                let ring_column = left + column;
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
            *entry = memory.ram(self.layout.palette_end - u16::try_from(index).unwrap_or(0)) & 0x3F;
        }
        Some(palette)
    }
}

/// The level's map, as the drawers read it.
struct Level<'a> {
    width: i32,
    height: i32,
    layout: &'a Layout,
}

impl<'a> Level<'a> {
    fn of(memory: &DecoderMemory<'_>, layout: &'a Layout) -> Self {
        Self {
            width: i32::from(memory.ram(layout.width)) + 1,
            height: i32::from(memory.ram(layout.height)) + 1,
            layout,
        }
    }

    /// The tile of world tile column `column`, world tile row `row`.
    fn tile(&self, memory: &DecoderMemory<'_>, column: i32, row: i32) -> Option<u8> {
        if column < 0 || row < 0 || column >= self.width * 32 || row >= self.height * 32 {
            return None;
        }
        let l = self.layout;
        let x = column * 8;
        let y = row * 8;
        let screen = i32::from(memory.ram(l.row_starts + u16::try_from(y >> 8).ok()?)) + (x >> 8);
        let id = read(memory, word(memory, l.screens, l.screens + 1) + screen)?;
        let id = i32::from(id);
        let blocks = i32::from(read(memory, word(memory, l.blocks_low, l.blocks_low + 1) + id)?)
            | (i32::from(read(memory, word(memory, l.blocks_high, l.blocks_high + 1) + id)?) << 8);
        let block = i32::from(read(memory, blocks + ((x >> 6) & 3) + (((y >> 6) & 3) << 2))?);
        let quarters = (i32::from(read(memory, i32::from(l.quarter_low) + block)?)
            | (i32::from(read(memory, i32::from(l.quarter_high) + block)?) << 8))
            + word(memory, l.quarters, l.quarters + 1);
        let quarter = i32::from(read(memory, quarters + ((x >> 5) & 1) + (((y >> 5) & 1) << 1))?);
        let tiles = (i32::from(read(memory, i32::from(l.tile_low) + quarter)?)
            | (i32::from(read(memory, i32::from(l.tile_high) + quarter)?) << 8))
            + word(memory, l.tiles, l.tiles + 1);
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

/// The attribute byte of world tile column `world` on ring row `ring_row` (one screen).
fn attribute_address(world: i32, ring_row: i32) -> u16 {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // 0..32 and 0..30.
    let (column, row) = (world.rem_euclid(32) as u16, ring_row as u16);
    0x23C0 | ((row >> 2) << 3) | (column >> 2)
}

/// The nametable address of world tile column `world` on ring row `ring_row` (one screen).
fn nametable_address(world: i32, ring_row: i32) -> u16 {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // 0..32 and 0..30.
    let (column, row) = (world.rem_euclid(32) as u16, ring_row as u16);
    0x2000 | (row << 5) | column
}
