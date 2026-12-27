//! Little Samson (USA): the margins of a stage, from the game's own world map and screen layouts.
//!
//! The fixed bank's column drawer (`$EE2E`, `$EEE6`, `$EF63`, helpers `$F15F`-`$F33A`, `$F6FB`)
//! reads, for the world pixel under a column (the camera `$2F:$2E` across, `$33` the row of screens
//! down):
//!
//! - the world map: one grid of 32 x 31 screen numbers at `$FA50` (fixed bank), `$FA50 + 32 x row +
//!   column`; the stages are runs of screens in it, closed by walls (values `$FB`-`$FF`: the
//!   camera's stops, `$ED19`), the rest of the grid filler the game never shows;
//! - a screen's layout: 64 bytes, 8 rows of 8 blocks of 32 x 32 pixels, at `$8000 + 64 x (screen &
//!   $7F)` of 8 KiB PRG bank 0 (screens below `$80`) or 1 (`$F15F`, `$F16B`);
//! - the screen's set, the byte at `$F818 + screen` (`$0114`): a block is 4 bytes (its 16 x 16
//!   metatiles, top left, top right, bottom left, bottom right) at `$8000 + $400 x (set & 7) + 4 x
//!   block` of bank `2 + (set >> 3 & 3)` (`$F193`, `$F308`), and its attribute byte at `$A000 + $100
//!   x set + block` of bank 5 (`$F1A1`, `$EFB1`);
//! - a metatile byte `m` is the tiles `t = (m & $38) << 2 | (m & 7) << 1`, `t + 1` above, `t + $10`,
//!   `t + $11` below (`$EF63`).
//!
//! A stage scrolling across (`$0103` bit 0 clear) keeps the screens of its row in the two
//! nametables side by side, rows 0-29 of a layout at rows 0-29 (the last half row unused), the
//! camera down at 0. The decoder reads the map for the world column under each margin column, up
//! to the first wall on each side, and keeps a row only when its visible columns are the stage's
//! (the self-check against the centre). The story's screens, the map between the prologues, the
//! title and the menus (`$3F` from `$23` up) keep empty margins: their screens sit in the map
//! beside others they never scroll to. A stage scrolling down (`$0103` bit 0 set: the towers and
//! shafts) has nothing beside its column of screens in the map (the cells there are the grid's
//! filler): its margins stay empty.

use super::{resolve_ring, BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// The decoder, with where its build keeps the world map and the screens' sets.
pub struct LittleSamson {
    world_map: usize,
    screen_sets: usize,
}

/// CRC-32 of the USA build's data (iNES header excluded).
pub const SOURCE_CRC: u32 = 0xB5E3_92E2;
/// CRC-32 of the Europe build's data: the fixed bank's tables 20 bytes further.
pub const EUROPE_CRC: u32 = 0x5B5A_B1F8;
/// CRC-32 of the Japanese build (Seirei Densetsu Lickle): the fixed bank's tables 6 bytes further.
pub const JAPAN_CRC: u32 = 0x0D34_82D7;

/// The USA build.
pub static USA: LittleSamson = LittleSamson { world_map: 0xFA50, screen_sets: 0xF818 };
/// The Europe build.
pub static EUROPE: LittleSamson = LittleSamson { world_map: 0xFA64, screen_sets: 0xF82C };
/// The Japanese build.
pub static JAPAN: LittleSamson = LittleSamson { world_map: 0xFA56, screen_sets: 0xF81E };

const CAMERA_X: u16 = 0x002E;
const CAMERA_X_HIGH: u16 = 0x002F;
const SCREEN_ROW: u16 = 0x0033;
const SCROLL_MODE: u16 = 0x0103;
/// The stage in play: 0-$22 the stages; from $23 up the story's screens, the map between the
/// prologues, the title and the menus, laid out in the same world map beside other screens.
const STAGE: u16 = 0x003F;
const STAGES: u8 = 0x23;
const MAP_WIDTH: i32 = 32;
const MAP_ROWS: i32 = 31;
/// Grid values from this one up are walls or the game's special cells, never a screen.
const WALL: u8 = 0xFA;
/// How many of a row's 32 visible columns must show the stage's attributes.
const CENTRE_MATCHES: usize = 28;
/// The row's tiles other than its most common metatile's: at least this many are compared...
const MIN_TILES: usize = 4;
/// ... and all of them but this many must match.
const TILE_SLACK: usize = 2;

impl MarginDecoder for LittleSamson {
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
        if memory.ram(STAGE) >= STAGES {
            return true;
        }
        if memory.ram(SCROLL_MODE) & 1 != 0 {
            // A stage scrolling down: nothing beside its screens in the map.
            return true;
        }
        let world = World { prg: memory.prg_rom, world_map: self.world_map, screen_sets: self.screen_sets };
        let camera_x = i32::from(memory.ram(CAMERA_X)) | (i32::from(memory.ram(CAMERA_X_HIGH) & 0x1F) << 8);
        let screen_row = i32::from(memory.ram(SCREEN_ROW) & 0x1F);
        let y = i32::from(row.coarse_y());
        let ring_left = i32::from(row.nametable_x()) * 32 + i32::from(row.coarse_x());
        let left = resolve_ring(ring_left, 64, camera_x >> 3);
        let camera_screen = camera_x >> 8;
        // The visible columns decoded, checked against what the PPU shows: the tile, and the
        // sub-palette its attribute byte gives. The row's most common metatile (a blank sky, a
        // plain wall) proves nothing by its tiles and is left out of their count; its attributes
        // still count.
        let decoded: Vec<Option<(u8, u8)>> = (0..32)
            .map(|column| world.tile(screen_row, camera_screen, left + column, y))
            .collect();
        let blank = most_common_metatile(&decoded);
        let mut tiles = 0;
        let mut tiles_matching = 0;
        let mut all_matching = 0;
        let mut palettes_matching = 0;
        for (column, cell) in (0..32).zip(&decoded) {
            let Some((tile, palette)) = *cell else { continue };
            let shown = ((memory.nametable)(attribute_address(*row, column)) >> attribute_shift(*row, column)) & 3;
            if shown == palette {
                palettes_matching += 1;
            }
            let same = (memory.nametable)(nametable_address(*row, column)) == tile;
            all_matching += usize::from(same);
            if Some(tile & !0x11) == blank {
                continue;
            }
            tiles += 1;
            tiles_matching += usize::from(same);
        }
        // A row of the common metatile alone (a sky) is kept when all its 32 columns match.
        let tiles_shown = if tiles < MIN_TILES { all_matching == 32 } else { tiles_matching + TILE_SLACK >= tiles };
        if palettes_matching < CENTRE_MATCHES || !tiles_shown {
            return true;
        }
        for column in columns {
            if let Some((tile, palette)) = world.tile(screen_row, camera_screen, left + column, y) {
                out.push(DecodedTile { column, tile, palette });
            }
        }
        true
    }
}

/// The game's world, from the ROM.
struct World<'a> {
    prg: &'a [u8],
    /// The world map and the screens' sets, in the fixed bank (the file's last 8 KiB bank at `$E000`).
    world_map: usize,
    screen_sets: usize,
}

impl World<'_> {
    /// A byte of 8 KiB bank `bank` at offset `offset`.
    fn bank(&self, bank: usize, offset: usize) -> Option<u8> {
        let banks = (self.prg.len() / 0x2000).max(1);
        self.prg.get((bank % banks) * 0x2000 + (offset & 0x1FFF)).copied()
    }

    /// A byte of the fixed bank at CPU address `address` (`$E000`-`$FFFF`).
    fn fixed(&self, address: usize) -> Option<u8> {
        let last = (self.prg.len() / 0x2000).checked_sub(1)?;
        self.bank(last, address.checked_sub(0xE000)?)
    }

    /// The map cell at `row`, `column`: the screen there, `None` past the grid or at a wall.
    fn cell(&self, row: i32, column: i32) -> Option<u8> {
        if !(0..MAP_ROWS).contains(&row) || !(0..MAP_WIDTH).contains(&column) {
            return None;
        }
        let index = usize::try_from(row * MAP_WIDTH + column).ok()?;
        self.fixed(self.world_map + index).filter(|&cell| cell < WALL)
    }

    /// The tile and palette at world tile column `x`, row `y` of screen row `row`, seen from the
    /// camera's screen `from`: `None` past a wall between them.
    fn tile(&self, row: i32, from: i32, x: i32, y: i32) -> Option<(u8, u8)> {
        if x < 0 || !(0..30).contains(&y) {
            return None;
        }
        let column = x >> 5;
        let step = if column >= from { 1 } else { -1 };
        let mut at = from;
        while at != column {
            self.cell(row, at)?;
            at += step;
        }
        let screen = usize::from(self.cell(row, column)?);
        let set = usize::from(self.fixed(self.screen_sets + screen)?);
        let cell = usize::try_from(((y >> 2) & 7) * 8 + ((x >> 2) & 7)).ok()?;
        let block = usize::from(self.bank(usize::from(screen >= 0x80), (screen & 0x7F) * 64 + cell)?);
        let quarter = usize::try_from(((y >> 1) & 1) * 2 + ((x >> 1) & 1)).ok()?;
        let metatile = self.bank(2 + ((set >> 3) & 3), (set & 7) * 0x400 + block * 4 + quarter)?;
        let base = ((metatile & 0x38) << 2) | ((metatile & 7) << 1);
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // 0..=0x11.
        let tile = base.wrapping_add(((x & 1) + (y & 1) * 16) as u8);
        let attribute = self.bank(5, set * 0x100 + block)?;
        let shift = ((y >> 1) & 1) * 4 + ((x >> 1) & 1) * 2;
        Some((tile, (attribute >> shift) & 3))
    }
}

/// The metatile most of the decoded columns show (its top-left tile, the quarter bits cleared).
fn most_common_metatile(decoded: &[Option<(u8, u8)>]) -> Option<u8> {
    let mut counts = [0u8; 256];
    for &(tile, _) in decoded.iter().flatten() {
        let base = usize::from(tile & !0x11);
        counts[base] = counts[base].saturating_add(1);
    }
    let (best, count) = counts.iter().enumerate().max_by_key(|&(_, &count)| count)?;
    #[allow(clippy::cast_possible_truncation)] // 0..256.
    (*count > 0).then_some(best as u8)
}

/// The attribute byte's address for screen column `column` of `row`.
fn attribute_address(row: BackgroundRow, column: i32) -> u16 {
    let plane = (i32::from(row.nametable_x()) * 32) + i32::from(row.coarse_x()) + column;
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // 0..64.
    let plane = plane.rem_euclid(64) as u16;
    0x23C0
        | (u16::from(row.nametable_y()) << 11)
        | ((plane >> 5) << 10)
        | ((u16::from(row.coarse_y()) >> 2) << 3)
        | ((plane & 31) >> 2)
}

/// The shift of column `column`'s sub-palette in its attribute byte.
fn attribute_shift(row: BackgroundRow, column: i32) -> u8 {
    let plane = (i32::from(row.nametable_x()) * 32) + i32::from(row.coarse_x()) + column;
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // 0..64.
    let x = plane.rem_euclid(64) as u8;
    ((row.coarse_y() >> 1) & 1) * 4 + ((x >> 1) & 1) * 2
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
