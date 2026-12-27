//! Life Force (USA): the margins of the horizontal stages, decoded from the stage's map.
//!
//! A horizontal stage scrolls right by itself (`$DF8E`: the camera `$44:$43`, its fraction `$42`)
//! across the ring of two nametables (vertical mirroring), the engine of Gradius's. Every 32
//! pixels of scrolling (`$45` past 32) the game draws one column of 32-pixel blocks ahead of the
//! screen (`$DFDE`-`$DFFA`, then over the next frames `$E00C`-`$E0B8`):
//!
//! - `$49` the block column in its page of 8 (256 pixels), `$4A` the page's index in the stage's
//!   list of pages (`$C27D + 2 x stage`, a byte per page: the page's number), `$52` the
//!   nametable it goes in; `$6D` (from `$6C` at a page's end) non-zero holds `$4A`: the page
//!   repeats (a boss);
//! - a page is 7 rows of 8 blocks (the page's number through `$C289 + 2 x stage`, 56 bytes, row
//!   by row); block row `R` covers nametable rows `4 + 4R` to `7 + 4R`, the first one drawn from
//!   row 5 (`$6E`), the last one to row 28 in stage 1, 29 in the others (`$E07E`);
//! - a block is 4 x 4 tiles (`$C295 + 2 x stage`, 16 bytes, row by row, `$E292`) and its
//!   attribute byte (`$C2A1 + 2 x stage`), the block being one attribute cell;
//! - all of it in the stage's map bank (`$E681` by stage, switched in at `$E66B`).
//!
//! The decoder reads the same tables: the world column of the screen's left edge is the drawn
//! column's (`$4A x 8 + $49`, at nametable column `$52 x 32 + $49 x 4`) less its distance in
//! the ring, and each margin tile is the block's at that world column. A row is decoded only when
//! the columns at the screen's edges are what the nametables show (the title, the intros, the
//! score lines keep empty margins); the rows the column routine does not draw (above row 5:
//! the score lines' split, a sliver at the top) keep empty margins. The vertical stages (2, 4 and
//! 6: `$30` odd) scroll up, one nametable wide (`$E0B9`: `$FF` held to nametable 0, the other
//! holding the score bar), and keep empty margins, as does everything outside the gameplay state
//! (`$18` = 5) and the continue screen (`$2C` 6 and up).

use super::{BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// The decoder.
pub struct LifeForce;

/// The decoder of Life Force (USA).
pub static LIFE_FORCE: LifeForce = LifeForce;

/// CRC-32 of the ROM's data, iNES header excluded.
pub const SOURCE_CRC: u32 = 0xC4BC_85A2;

/// The other builds with the same engine, RAM and map tables (at the same places): Rev 1,
/// Europe's Virtual Console build, Europe.
pub const OTHER_CRCS: [u32; 3] = [0x4061_D767, 0xD1DF_88C6, 0x7002_FE8D];

const STATE: u16 = 0x0018;
const GAMEPLAY: u8 = 5;
/// The play's own state ($FC94, $FCDC): 3 a stage played, 4 its end, 5 every ship lost (the
/// stage still shown), 6 and more the continue screen and after (another picture).
const PLAY_STATE: u16 = 0x002C;
const CONTINUE_SCREEN: u8 = 6;
const STAGE: u16 = 0x0030;

/// The drawn column: its block column in the page, the page's index, its nametable; the page
/// held (a boss).
const DRAW_COLUMN: u16 = 0x0049;
const DRAW_PAGE: u16 = 0x004A;
const DRAW_NAMETABLE: u16 = 0x0052;
const PAGE_HELD: u16 = 0x006D;
/// The fixed bank's tables, by stage: the list of pages, the pages, the blocks' tiles, the
/// blocks' attributes (words), the map's bank (bytes).
const PAGE_LISTS: u16 = 0xC27D;
const PAGES: u16 = 0xC289;
const BLOCK_TILES: u16 = 0xC295;
const BLOCK_ATTRIBUTES: u16 = 0xC2A1;
const MAP_BANKS: u16 = 0xE681;
/// The nametable rows the column routine draws: 5 to 28 (29 past stage 1).
const FIRST_ROW: u8 = 5;
/// The edge columns checked against the nametables (6 each side), and how many must match.
const EDGE_COLUMNS: i32 = 6;
const EDGE_MATCHES: usize = 9;

/// The map of the stage being played, read from the PRG-ROM.
struct Map<'a> {
    prg: &'a [u8],
    bank: usize,
    stage: usize,
}

impl<'a> Map<'a> {
    fn new(memory: &DecoderMemory<'a>, stage: u8) -> Option<Self> {
        let prg = memory.prg_rom;
        if prg.len() < 0x8000 || prg.len() % 0x4000 != 0 {
            return None;
        }
        let mut map = Self {
            prg,
            bank: 0,
            stage: usize::from(stage),
        };
        map.bank = usize::from(map.read(MAP_BANKS + u16::from(stage))?);
        Some(map)
    }

    /// A CPU byte with the map's bank at `$8000`.
    fn read(&self, address: u16) -> Option<u8> {
        let banks = self.prg.len() / 0x4000;
        let offset = if address >= 0xC000 {
            (banks - 1) * 0x4000 + usize::from(address - 0xC000)
        } else if address >= 0x8000 {
            (self.bank % banks) * 0x4000 + usize::from(address - 0x8000)
        } else {
            return None;
        };
        self.prg.get(offset).copied()
    }

    fn word(&self, address: u16) -> Option<u16> {
        Some(u16::from(self.read(address)?) | (u16::from(self.read(address.wrapping_add(1))?) << 8))
    }

    fn table(&self, base: u16) -> Option<u16> {
        self.word(base + 2 * u16::try_from(self.stage).ok()?)
    }

    /// The tile and sub-palette at world tile column `world` (4 per block) of nametable row
    /// `row`, the page index `page` (in the stage's list).
    fn tile(&self, page: i32, world: i32, row: u8) -> Option<(u8, u8)> {
        let block_row = u16::from(row.checked_sub(4)? / 4);
        if block_row >= 7 || page < 0 || page > 0xFF {
            return None;
        }
        let page = u16::try_from(page).ok()?;
        let number = self.read(self.table(PAGE_LISTS)?.wrapping_add(page))?;
        let pointer = self.word(self.table(PAGES)?.wrapping_add(2 * u16::from(number)))?;
        let column = u16::try_from((world >> 2) & 7).ok()?;
        let block = self.read(pointer.wrapping_add(block_row * 8 + column))?;
        let tile_row = u16::from((row - 4) & 3);
        let tile_column = u16::try_from(world & 3).ok()?;
        let tiles = self.table(BLOCK_TILES)?.wrapping_add(u16::from(block) * 16);
        let tile = self.read(tiles.wrapping_add(tile_row * 4 + tile_column))?;
        let attribute = self.read(self.table(BLOCK_ATTRIBUTES)?.wrapping_add(u16::from(block)))?;
        let shift = ((tile_row & 2) << 1) | (tile_column & 2);
        Some((tile, (attribute >> shift) & 3))
    }
}

impl MarginDecoder for LifeForce {
    fn decode_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        if memory.ram(STATE) != GAMEPLAY || memory.ram(PLAY_STATE) >= CONTINUE_SCREEN {
            return true;
        }
        let stage = memory.ram(STAGE);
        if stage & 1 != 0 {
            return true;
        }
        let coarse_y = row.coarse_y();
        let last_row = if stage == 0 { 28 } else { 29 };
        if (FIRST_ROW..=last_row).contains(&coarse_y) {
            if let Some(map) = Map::new(memory, stage) {
                decode_from_map(memory, &map, row, columns, out);
            }
        }
        true
    }
}

/// The margin tiles of `row` from the stage's map, when the screen's edges agree with it.
fn decode_from_map(
    memory: &DecoderMemory<'_>,
    map: &Map<'_>,
    row: &BackgroundRow,
    columns: &mut dyn Iterator<Item = i32>,
    out: &mut Vec<DecodedTile>,
) {
    let column = i32::from(memory.ram(DRAW_COLUMN) & 7);
    let page = i32::from(memory.ram(DRAW_PAGE));
    let held = memory.ram(PAGE_HELD) != 0;
    let drawn_ring = i32::from(memory.ram(DRAW_NAMETABLE) & 1) * 32 + column * 4;
    let left_ring = i32::from(row.nametable_x()) * 32 + i32::from(row.coarse_x());
    // The drawn column is ahead of the screen's left edge, at most a ring (64 tiles) ahead.
    let left_world = (page * 8 + column) * 4 - (drawn_ring - left_ring).rem_euclid(64);
    let coarse_y = row.coarse_y();
    let tile_at = |screen_column: i32| -> Option<(u8, u8)> {
        let world = left_world + screen_column;
        if world < 0 {
            return None;
        }
        let block = world >> 2;
        // A held page repeats: the screen and its margins are that page's.
        let page_of = if held { page } else { block >> 3 };
        map.tile(page_of, world, coarse_y)
    };
    let edges = (0..EDGE_COLUMNS).chain(32 - EDGE_COLUMNS..32);
    let matching = edges
        .filter(|&screen_column| {
            tile_at(screen_column).is_some_and(|(tile, _)| {
                (memory.nametable)(nametable_address(*row, screen_column)) == tile
            })
        })
        .count();
    if matching < EDGE_MATCHES {
        return;
    }
    for screen_column in columns {
        if let Some((tile, palette)) = tile_at(screen_column) {
            out.push(DecodedTile {
                column: screen_column,
                tile,
                palette,
            });
        }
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
