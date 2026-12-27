//! Life Force (USA) and Salamander (Japan): the margins of the horizontal stages, decoded from
//! the stage's map.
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
//! Salamander (VRC3) has the same engine, moved (`$DD1F`-`$DD3D`, `$DD4F`-`$DE3F`, `$E01B`):
//! the column `$4A`, the page's index `$4B`, the nametable `$54`, the held page `$010D`; the
//! lists of pages `$C035`, the pages `$C041` packed (`$DDB5`-`$DDF9`, unpacked into `$0600`
//! when the page changes: a byte under `$D0` itself, `$Dn` n bytes as the row above, `$En` n
//! times the next byte, `$Fn` n zeros), the blocks' tiles in PRG-RAM at `$6800` (copied there at
//! the stage's start), their attributes `$C059`; the map's bank `$E590` by stage (`$E57A`, the
//! VRC3's `$F000`); the last block row drawn to row 29 in every stage (`$DE0A`).
//!
//! The decoder reads the same tables: the world column of the screen's left edge is the drawn
//! column's (`$4A x 8 + $49`, at nametable column `$52 x 32 + $49 x 4`) less its distance in
//! the ring, and each margin tile is the block's at that world column. A row is decoded only when
//! the columns at the screen's edges are what the nametables show (the title, the intros, the
//! score lines keep empty margins); the rows the column routine does not draw (above row 5:
//! the score lines' split, a sliver at the top) keep empty margins. The vertical stages (2, 4 and
//! 6: `$30` odd) scroll up, one nametable wide (`$E0F1`-`$E0F5`: `$FF` held to nametable 0; a
//! page is drawn as rows of the same 8 blocks across, `$E16B`-`$E185`, `$E19E`-`$E1A7`), and
//! keep empty margins, as does everything outside the gameplay state (`$18` = 5) and the
//! continue screen (`$2C` 6 and up).

use super::history::History;
use super::{BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// The engine's places, by build.
pub struct LifeForce {
    draw_column: u16,
    draw_page: u16,
    draw_nametable: u16,
    page_held: u16,
    page_lists: u16,
    pages: u16,
    attributes: u16,
    map_banks: u16,
    /// The blocks' tiles: a table in the map's bank by stage (Life Force), or PRG-RAM.
    tiles: Tiles,
    /// The pages packed (Salamander).
    packed: bool,
    /// Whether stage 1 draws its last block row to row 28 only.
    stage1_short: bool,
    /// What the screen showed (the left margin).
    history: History,
}

enum Tiles {
    Table(u16),
    PrgRam(u16),
}

/// The decoder of Life Force (USA) and its USA and European builds.
pub static LIFE_FORCE: LifeForce = LifeForce {
    draw_column: 0x0049,
    draw_page: 0x004A,
    draw_nametable: 0x0052,
    page_held: 0x006D,
    page_lists: 0xC27D,
    pages: 0xC289,
    attributes: 0xC2A1,
    map_banks: 0xE681,
    tiles: Tiles::Table(0xC295),
    packed: false,
    stage1_short: true,
    history: History::new(),
};

/// The decoder of Salamander (Japan).
pub static SALAMANDER: LifeForce = LifeForce {
    draw_column: 0x004A,
    draw_page: 0x004B,
    draw_nametable: 0x0054,
    page_held: 0x010D,
    page_lists: 0xC035,
    pages: 0xC041,
    attributes: 0xC059,
    map_banks: 0xE590,
    tiles: Tiles::PrgRam(0x6800),
    packed: true,
    stage1_short: false,
    history: History::new(),
};

/// CRC-32 of the ROM's data, iNES header excluded.
pub const SOURCE_CRC: u32 = 0xC4BC_85A2;

/// The other builds with the same engine, RAM and map tables (at the same places): Rev 1,
/// Europe's Virtual Console build, Europe.
pub const OTHER_CRCS: [u32; 3] = [0x4061_D767, 0xD1DF_88C6, 0x7002_FE8D];

/// Salamander (Japan).
pub const SALAMANDER_CRC: u32 = 0xAC65_2B47;

const STATE: u16 = 0x0018;
const GAMEPLAY: u8 = 5;
/// The play's own state ($FC94, $FCDC): 3 a stage played, 4 its end, 5 every ship lost (the
/// stage still shown), 6 and more the continue screen and after (another picture).
const PLAY_STATE: u16 = 0x002C;
const CONTINUE_SCREEN: u8 = 6;
const STAGE: u16 = 0x0030;
/// The playfield's y scroll.
const FINE_Y: u16 = 0x00FC;
/// The nametable rows the column routine draws: 5 to 28 or 29.
const FIRST_ROW: u8 = 5;
/// How many of the screen's 32 columns must be the map's for a row to be decoded.
const SCREEN_MATCHES: usize = 16;

/// The map of the stage being played, read from the PRG-ROM (and PRG-RAM).
struct Map<'a> {
    engine: &'a LifeForce,
    prg: &'a [u8],
    prg_ram: &'a [u8],
    ram: &'a [u8],
    bank: usize,
    stage: usize,
    /// Unpacked pages (Salamander): index, 64 blocks.
    unpacked: Vec<(u16, [u8; 64])>,
}

impl<'a> Map<'a> {
    fn new(engine: &'a LifeForce, memory: &DecoderMemory<'a>, stage: u8) -> Option<Self> {
        let prg = memory.prg_rom;
        if prg.len() < 0x8000 || prg.len() % 0x4000 != 0 {
            return None;
        }
        let mut map = Self {
            engine,
            prg,
            prg_ram: memory.prg_ram,
            ram: memory.ram,
            bank: 0,
            stage: usize::from(stage),
            unpacked: Vec::new(),
        };
        map.bank = usize::from(map.read(engine.map_banks + u16::from(stage))? & 0x0F);
        Some(map)
    }

    /// A CPU byte with the map's bank at `$8000`.
    fn read(&self, address: u16) -> Option<u8> {
        let banks = self.prg.len() / 0x4000;
        let offset = if address >= 0xC000 {
            (banks - 1) * 0x4000 + usize::from(address - 0xC000)
        } else if address >= 0x8000 {
            (self.bank % banks) * 0x4000 + usize::from(address - 0x8000)
        } else if address >= 0x6000 {
            return self.prg_ram.get(usize::from(address - 0x6000)).copied();
        } else {
            return self.ram.get(usize::from(address & 0x07FF)).copied();
        };
        self.prg.get(offset).copied()
    }

    fn word(&self, address: u16) -> Option<u16> {
        Some(u16::from(self.read(address)?) | (u16::from(self.read(address.wrapping_add(1))?) << 8))
    }

    fn table(&self, base: u16) -> Option<u16> {
        self.word(base + 2 * u16::try_from(self.stage).ok()?)
    }

    /// The block at `index` (row x 8 + column) of the page of list index `page`.
    fn block(&mut self, page: u16, index: u16) -> Option<u8> {
        let number = self.read(self.table(self.engine.page_lists)?.wrapping_add(page))?;
        let pointer = self.word(self.table(self.engine.pages)?.wrapping_add(2 * u16::from(number)))?;
        if !self.engine.packed {
            return self.read(pointer.wrapping_add(index));
        }
        if let Some((_, blocks)) = self.unpacked.iter().find(|(p, _)| *p == page) {
            return blocks.get(usize::from(index)).copied();
        }
        let blocks = self.unpack(pointer)?;
        self.unpacked.push((page, blocks));
        blocks.get(usize::from(index)).copied()
    }

    /// A page unpacked as `$DDB5`-`$DDF9` unpacks it (the row above of the first row being the
    /// RAM before `$0600`, as the game reads it).
    fn unpack(&self, pointer: u16) -> Option<[u8; 64]> {
        let mut out = [0u8; 64];
        let mut x = 0usize;
        let mut y = 0u16;
        while x < 64 {
            let byte = self.read(pointer.wrapping_add(y))?;
            let count = usize::from(byte & 0x0F);
            if byte >= 0xD0 {
                let times = if count == 0 { 256 } else { count };
                for _ in 0..times {
                    if x >= 64 {
                        break;
                    }
                    out[x] = if byte >= 0xF0 {
                        0
                    } else if byte >= 0xE0 {
                        self.read(pointer.wrapping_add(y + 1))?
                    } else if x >= 8 {
                        out[x - 8]
                    } else {
                        self.ram.get(0x05F8 + x).copied().unwrap_or(0)
                    };
                    x += 1;
                }
                if (0xE0..0xF0).contains(&byte) {
                    y += 1;
                }
            } else {
                out[x] = byte;
                x += 1;
            }
            y += 1;
        }
        Some(out)
    }

    /// The tile and sub-palette at world tile column `world` (4 per block) of nametable row
    /// `row`, the page index `page` (in the stage's list).
    fn tile(&mut self, page: i32, world: i32, row: u8) -> Option<(u8, u8)> {
        let block_row = u16::from(row.checked_sub(4)? / 4);
        if block_row >= 7 || page < 0 || page > 0xFF {
            return None;
        }
        let page = u16::try_from(page).ok()?;
        let column = u16::try_from((world >> 2) & 7).ok()?;
        let block = self.block(page, block_row * 8 + column)?;
        let tile_row = u16::from((row - 4) & 3);
        let tile_column = u16::try_from(world & 3).ok()?;
        let tiles = match self.engine.tiles {
            Tiles::Table(table) => self.table(table)?,
            Tiles::PrgRam(base) => base,
        }
        .wrapping_add(u16::from(block) * 16);
        let tile = self.read(tiles.wrapping_add(tile_row * 4 + tile_column))?;
        let attribute = self.read(self.table(self.engine.attributes)?.wrapping_add(u16::from(block)))?;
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
        // A row of the playfield is at the line its y scroll ($FC) puts it; past the score
        // lines' split the PPU reads the other nametable from its top again (Salamander's IRQ,
        // $E72D: the bottom lines show the ring's rows 4 and 5 under a blank background).
        let scrolled = (row.line + i32::from(memory.ram(FINE_Y))).rem_euclid(240) / 8;
        if scrolled != i32::from(coarse_y) {
            // Salamander's bottom lines: the ring's own rows, kept as the nametables hold them.
            return !(self.packed && coarse_y >= 4);
        }
        let last_row = if stage == 0 && self.stage1_short { 28 } else { 29 };
        if (FIRST_ROW..=last_row).contains(&coarse_y) {
            if let Some(mut map) = Map::new(self, memory, stage) {
                self.decode_from_map(memory, &mut map, row, columns, out);
            }
        }
        true
    }
}

impl LifeForce {
    /// The margin tiles of `row` from the stage's map, when the screen's edges agree with it.
    fn decode_from_map(
        &self,
        memory: &DecoderMemory<'_>,
        map: &mut Map<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) {
        let column = i32::from(memory.ram(self.draw_column) & 7);
        let page = i32::from(memory.ram(self.draw_page));
        let held = memory.ram(self.page_held) != 0;
        let drawn_ring = i32::from(memory.ram(self.draw_nametable) & 1) * 32 + column * 4;
        let left_ring = i32::from(row.nametable_x()) * 32 + i32::from(row.coarse_x());
        // The drawn column is ahead of the screen's left edge, at most a ring (64 tiles) ahead.
        let left_world = (page * 8 + column) * 4 - (drawn_ring - left_ring).rem_euclid(64);
        let coarse_y = row.coarse_y();
        let mut tile_at = |screen_column: i32| -> Option<(u8, u8)> {
            let world = left_world + screen_column;
            if world < 0 {
                return None;
            }
            let block = world >> 2;
            // A held page repeats: the screen and its margins are that page's.
            let page_of = if held { page } else { block >> 3 };
            map.tile(page_of, world, coarse_y)
        };
        // The check: the screen's columns as the map has them (most of them: the game's growing
        // walls, Salamander's first stage, are drawn over the map's tiles).
        let matching = (0..32)
            .filter(|&screen_column| {
                tile_at(screen_column).is_some_and(|(tile, _)| {
                    (memory.nametable)(nametable_address(*row, screen_column)) == tile
                })
            })
            .count();
        if matching < SCREEN_MATCHES {
            return;
        }
        // The screen recorded: left of it, a column it showed is the record's (what the game drew
        // there, its walls grown or shot included), else the map's; right of it the columns the
        // game has finished drawing are the nametables' (before the drawn column), the others the
        // map's.
        let key = u32::from(memory.ram(STAGE));
        self.history.record(memory, row, key, left_world);
        let drawn_world = (page * 8 + column) * 4;
        for screen_column in columns {
            let world = left_world + screen_column;
            let decoded = if screen_column < 0 {
                self.history.recorded(key, world, coarse_y).or_else(|| tile_at(screen_column))
            } else if world < drawn_world {
                Some(super::history::nametable_tile(memory, *row, screen_column))
            } else {
                tile_at(screen_column)
            };
            if let Some((tile, palette)) = decoded {
                out.push(DecodedTile {
                    column: screen_column,
                    tile,
                    palette,
                });
            }
        }    }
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