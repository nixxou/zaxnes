//! Ninja Gaiden II - The Dark Sword of Chaos (USA): the margins of an area, decoded from its
//! layout in PRG-ROM.
//!
//! The game draws its areas through `nametable_updates` (`$DB26`, in the fixed bank), each 16
//! pixels the camera moves, with banks 0 and 1 at `$8000`/`$A000` for the layout and banks 2 and 3
//! for the blocks:
//!
//! * area `a` (`current_level` `$7E`) starts at the address `$A700 + a` / `$A730 + a` of bank 1
//!   gives (in banks 0 and 1 seen at `$8000-$BFFF`, `load_level` `$CED2`); its last camera screen is
//!   the low nibble of `$8180 + a` of bank 4 (`lvl_width_in_screens` `$7F`);
//! * an area is a list of columns of 32 pixels, 6 bytes each, one block of 32 x 32 pixels per byte
//!   from the top of the playfield (nametable rows 0-23) down;
//! * block `b` is 4 sub-blocks of 16 x 16 pixels at `($69) + 4 b` (top left, top right, bottom
//!   left, bottom right: `handle_metatile` `$DBCF` reads quarter `2 + half` for the bottom, then
//!   `half` for the top), its attribute byte at `($6D) + b`; sub-block `s` is 4 tiles at
//!   `($6B) + 4 s`, in the same order. Those three pointers are set by `load_level` and point into
//!   banks 2 and 3, seen at `$8000-$BFFF`.
//!
//! The camera is `$3B:$3A`; the playfield is drawn by the IRQ (`$D2B2`, `$D328`) with the scroll
//! `$3A` and the nametable bit `$3F`, under vertical mirroring (the status bar, rows 24-29, under
//! horizontal mirroring above it). A row whose centre shows the layout is decoded; a margin column
//! the nametables still hold for that place is taken from them. A row the layout does not explain
//! (a band the IRQ scrolls on its own) takes its margins from the ring of nametables. Past the ends
//! of the area the margins show the backdrop. Rows 24 and past (the status bar) are left to the
//! nametables.

use super::{resolve_ring, BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// The decoder.
pub struct NinjaGaiden2;

/// CRC-32 of the ROM's data, iNES header excluded.
pub const SOURCE_CRC: u32 = 0xB780_521C;
/// The Virtual Console's, the January 1990 sample's, the European one's (Shadow Warriors II) and
/// the Japanese one's (Ninja Ryuuken Den II): their layouts, area tables and RAM are the USA's.
pub const OTHER_CRCS: [u32; 4] = [0x75CE_6EE2, 0x7D5F_149B, 0xBC25_A18B, 0x7BF8_A890];

const AREA: u16 = 0x007E;
const CAMERA_LOW: u16 = 0x003A;
const CAMERA_HIGH: u16 = 0x003B;
/// The nametable bit the IRQ writes with the playfield's scroll.
const NAMETABLE_BIT: u16 = 0x003F;
const BLOCKS: u16 = 0x0069;
const SUB_BLOCKS: u16 = 0x006B;
const ATTRIBUTES: u16 = 0x006D;

/// Area start addresses, low and high bytes (bank 1 at `$A000`).
const AREA_START_LOW: usize = 0x2000 + 0x0700;
const AREA_START_HIGH: usize = 0x2000 + 0x0730;
/// The area's last camera screen in the low nibble (bank 4 at `$8000`).
const AREA_SCREENS: usize = 0x8000 + 0x0180;
const AREAS: u8 = 48;
/// Banks 0-1 (the layouts) and 2-3 (the blocks) in PRG-ROM, each pair seen at `$8000-$BFFF`.
const LAYOUT_BANKS: usize = 0x0000;
const GRAPHICS_BANKS: usize = 0x4000;
const BANK_PAIR: usize = 0x4000;

/// Tile rows of the playfield: 6 blocks of 4.
const ROWS: i32 = 24;
/// Columns of the centre (of 32) that must show the layout's tile for a row to be decoded (the
/// game animates some tiles by CHR banks, which keeps the tile numbers, and draws over a few: a
/// cut scene, a transition or another stretch of the area differ nearly everywhere).
const MATCHING: usize = 20;

/// The area being played, as read from PRG-ROM and RAM.
struct Area<'a> {
    layout: &'a [u8],
    graphics: &'a [u8],
    /// Offset of the area's first column in `layout`.
    start: usize,
    /// Tile columns in the area.
    columns: i32,
    blocks: usize,
    attributes: usize,
    sub_blocks: usize,
}

impl<'a> Area<'a> {
    fn of(memory: &DecoderMemory<'a>) -> Option<Self> {
        let area = memory.ram(AREA);
        if area >= AREAS {
            return None;
        }
        let rom = memory.prg_rom;
        let index = usize::from(area);
        let address = u16::from(*rom.get(AREA_START_LOW + index)?)
            | (u16::from(*rom.get(AREA_START_HIGH + index)?) << 8);
        let start = usize::from(address.checked_sub(0x8000)?);
        let screens = i32::from(rom.get(AREA_SCREENS + index)? & 0x0F) + 1;
        let pointer = |at: u16| {
            let address = u16::from(memory.ram(at)) | (u16::from(memory.ram(at + 1)) << 8);
            address.checked_sub(0x8000).map(usize::from)
        };
        Some(Self {
            layout: rom.get(LAYOUT_BANKS..LAYOUT_BANKS + BANK_PAIR)?,
            graphics: rom.get(GRAPHICS_BANKS..GRAPHICS_BANKS + BANK_PAIR)?,
            start,
            columns: screens * 32,
            blocks: pointer(BLOCKS)?,
            attributes: pointer(ATTRIBUTES)?,
            sub_blocks: pointer(SUB_BLOCKS)?,
        })
    }

    /// CHR tile and sub-palette of world tile column `world`, tile row `tile_row` (0-23); `None`
    /// outside the area.
    fn tile_at(&self, world: i32, tile_row: i32) -> Option<(u8, u8)> {
        if !(0..self.columns).contains(&world) || !(0..ROWS).contains(&tile_row) {
            return None;
        }
        let world = usize::try_from(world).ok()?;
        let tile_row = usize::try_from(tile_row).ok()?;
        let block = *self
            .layout
            .get(self.start + ((world >> 2) * 6) + (tile_row >> 2))?;
        let quarter = (((tile_row >> 1) & 1) * 2) + ((world >> 1) & 1);
        let sub_block = *self
            .graphics
            .get(self.blocks + (usize::from(block) * 4) + quarter)?;
        let tile = *self.graphics.get(
            self.sub_blocks + (usize::from(sub_block) * 4) + ((tile_row & 1) * 2) + (world & 1),
        )?;
        let attribute = *self.graphics.get(self.attributes + usize::from(block))?;
        let shift = ((tile_row & 2) << 1) | (world & 2);
        Some((tile, (attribute >> shift) & 3))
    }
}

/// The camera across in world pixels, and the same as a place on the 512-pixel plane of the two
/// nametables the IRQ scrolls the playfield on (`$3F` bit 0, `$3A`).
fn camera(memory: &DecoderMemory<'_>) -> (i32, i32) {
    let world = (i32::from(memory.ram(CAMERA_HIGH)) << 8) | i32::from(memory.ram(CAMERA_LOW));
    let ring =
        (i32::from(memory.ram(NAMETABLE_BIT) & 1) << 8) | i32::from(memory.ram(CAMERA_LOW));
    (world, ring)
}

impl MarginDecoder for NinjaGaiden2 {
    fn decode_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        let tile_row = i32::from(row.coarse_y());
        if tile_row >= ROWS {
            return false;
        }
        let Some(area) = Area::of(memory) else {
            return false;
        };
        let (camera, ring_camera) = camera(memory);
        // The row's left edge on the plane, near the camera's place there: the world pixel is the
        // camera's plus that distance (the game's nametable bit follows the camera's screen, but
        // the distance alone does not depend on it).
        let offset = resolve_ring(row.ring_x(), 512, ring_camera) - ring_camera;
        let first = (camera + offset) >> 3;
        let placements = [
            Placement {
                first,
                ring_near: None,
            },
            Placement {
                first: row.ring_x() >> 3,
                // A band the IRQ scrolls on its own: the ring around the camera.
                ring_near: Some(((camera >> 3) + 16).clamp(32, (area.columns - 32).max(32))),
            },
        ];
        let shown = |column: i32| (0..area.columns).contains(&(first + column));
        let matching = placements.map(|placement| centre_matches(memory, &area, *row, &placement));
        let Some(placement) = placements
            .into_iter()
            .zip(matching)
            .find_map(|(placement, matching)| (matching >= MATCHING).then_some(placement))
        else {
            if !playing(memory, &area, first, row.ring_x() >> 3) {
                return true;
            }
            for column in columns.filter(|column| (-16..=48).contains(column) && shown(*column)) {
                let (tile, palette) = nametable_tile(memory, *row, column);
                out.push(DecodedTile {
                    column,
                    tile,
                    palette,
                });
            }
            return true;
        };

        for column in columns.filter(|column| shown(*column)) {
            let world = placement.world(column).clamp(0, area.columns - 1);
            let decoded = if column_is_current(memory, &area, *row, column, world) {
                Some(nametable_tile(memory, *row, column))
            } else {
                area.tile_at(world, tile_row)
            };
            if let Some((tile, palette)) = decoded {
                out.push(DecodedTile {
                    column,
                    tile,
                    palette,
                });
            }
        }
        true
    }

    fn camera_position(&self, memory: &DecoderMemory<'_>) -> Option<(i32, u8)> {
        Area::of(memory)?;
        Some((camera(memory).0, memory.ram(0x0039)))
    }
}

/// Where the screen columns of a row are in the area.
#[derive(Clone, Copy)]
struct Placement {
    /// World tile column of screen column 0.
    first: i32,
    /// For a band scrolled on its own: the world tile column the ring of 64 is taken around.
    ring_near: Option<i32>,
}

impl Placement {
    fn world(self, column: i32) -> i32 {
        let world = self.first + column;
        self.ring_near
            .map_or(world, |near| resolve_ring(world.rem_euclid(64), 64, near))
    }
}

/// Rows at the camera's scroll that show the area's layout, at least, for the screen to be the area
/// played (a cut scene's or a transition's matches none).
const PLAYED_ROWS: usize = 4;

/// Whether the screen is the area being played: enough of its rows, from world tile column
/// `first` at the left edge (tile column `ring` of the plane of two nametables), show the
/// layout's tiles with their sub-palettes.
fn playing(memory: &DecoderMemory<'_>, area: &Area<'_>, first: i32, ring: i32) -> bool {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // 0..64, 0..24.
    let rows = (0..ROWS).filter(|&tile_row| {
        let v = (((ring >> 5) & 1) << 10) as u16 | ((tile_row as u16) << 5) | (ring & 31) as u16;
        let row = BackgroundRow {
            line: 0,
            v,
            fine_x: 0,
        };
        let matching = (0..32)
            .filter(|&column| {
                area.tile_at(first + column, tile_row)
                    .is_some_and(|expected| nametable_tile(memory, row, column) == expected)
            })
            .count();
        matching >= MATCHING
    });
    rows.take(PLAYED_ROWS).count() == PLAYED_ROWS
}

/// How many of the 32 columns of the centre of `row` show what the layout gives there, placed as
/// `placement` says: the tile and its sub-palette both, so that a row of blank tiles (the sky, a
/// cut scene's black) matches only where the attributes are the area's too.
fn centre_matches(
    memory: &DecoderMemory<'_>,
    area: &Area<'_>,
    row: BackgroundRow,
    placement: &Placement,
) -> usize {
    let tile_row = i32::from(row.coarse_y());
    (0..32)
        .filter(|&column| {
            area.tile_at(placement.world(column), tile_row)
                .is_some_and(|expected| nametable_tile(memory, row, column) == expected)
        })
        .count()
}

/// Whether screen column `column` of the nametables (on the plane of two) holds world tile column
/// `world`, not an older column of the ring: its rows that differ from the layout were all written
/// after every row that matches it, and enough rows match.
fn column_is_current(
    memory: &DecoderMemory<'_>,
    area: &Area<'_>,
    row: BackgroundRow,
    column: i32,
    world: i32,
) -> bool {
    if !(0..area.columns).contains(&world) {
        return false;
    }
    let mut newest_match = 0u32;
    let mut oldest_difference = u32::MAX;
    let mut matching = 0;
    for tile_row in 0..ROWS {
        #[allow(clippy::cast_sign_loss, clippy::cast_possible_truncation)] // 0..24.
        let v = (row.v & !0x03E0) | ((tile_row as u16) << 5);
        let address = nametable_address(BackgroundRow { v, ..row }, column);
        let written = (memory.nametable_written)(address);
        let same = area
            .tile_at(world, tile_row)
            .is_some_and(|(tile, _)| (memory.nametable)(address) == tile);
        if same {
            matching += 1;
            newest_match = newest_match.max(written);
        } else {
            oldest_difference = oldest_difference.min(written);
        }
    }
    newest_match > 0 && matching >= 4 && oldest_difference > newest_match
}

/// The tile and sub-palette the nametables hold at screen column `column` of `row`.
fn nametable_tile(memory: &DecoderMemory<'_>, row: BackgroundRow, column: i32) -> (u8, u8) {
    let address = nametable_address(row, column);
    let tile = (memory.nametable)(address);
    let table = address & 0x2C00;
    let tile_column = address & 0x1F;
    let tile_row = (address >> 5) & 0x1F;
    let attribute =
        (memory.nametable)(table | 0x03C0 | ((tile_row >> 2) << 3) | (tile_column >> 2));
    let shift = ((tile_row & 2) << 1) | (tile_column & 2);
    (tile, (attribute >> shift) & 3)
}

/// The nametable address of screen column `column` (0 = the left edge) of `row`, on the plane
/// of two nametables side by side.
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tiles_come_from_columns_blocks_and_sub_blocks() {
        let mut layout = vec![0u8; BANK_PAIR];
        let mut graphics = vec![0u8; BANK_PAIR];
        layout[0x0100 + (2 * 6) + 3] = 5;
        graphics[0x1C00 + 20..0x1C00 + 24].copy_from_slice(&[1, 2, 3, 4]);
        graphics[0x3A00 + 5] = 0b11_10_01_00;
        graphics[12..16].copy_from_slice(&[0x30, 0x31, 0x32, 0x33]);
        graphics[8..12].copy_from_slice(&[0x20, 0x21, 0x22, 0x23]);
        let area = Area {
            layout: &layout,
            graphics: &graphics,
            start: 0x0100,
            columns: 32,
            blocks: 0x1C00,
            attributes: 0x3A00,
            sub_blocks: 0,
        };
        assert_eq!(area.tile_at(8, 14), Some((0x30, 2)), "bottom left sub-block");
        assert_eq!(area.tile_at(9, 15), Some((0x33, 2)), "its bottom right tile");
        assert_eq!(area.tile_at(10, 12), Some((0x20, 1)), "top right sub-block");
        assert_eq!(area.tile_at(32, 12), None, "past the area");
        assert_eq!(area.tile_at(8, 24), None, "past the playfield");
    }
}
