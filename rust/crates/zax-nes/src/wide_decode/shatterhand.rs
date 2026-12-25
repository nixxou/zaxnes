//! Shatterhand (USA), Shatterhand (Europe) and Tokkyuu Shirei Solbrain (Japan): the margins of a
//! stage, decoded from its map in PRG-ROM (the same map format and RAM in the three builds, their
//! stage bank table at their own places).
//!
//! The game draws its stages (`$ECF4`, `$EE1E`, fixed bank) from the stage's two PRG banks, mapped
//! at `$8000-$BFFF` (bank `$C4D6 + stage` at `$8000`, the next one at `$A000`; the stage is `$55`).
//! The fixed bank keeps pointers into them in the zero page:
//!
//! * `($1E)`: the map, a screen number for each screen of 256 x 256 pixels, 16 a row
//!   (`(y / 256) * 16 + x / 256`);
//! * `($14)`: the screens, 64 bytes each, a block of 32 x 32 pixels each (8 a row);
//! * `($12)`: the blocks, 4 metatiles of 16 x 16 pixels each, by columns (top left, bottom left,
//!   top right, bottom right);
//! * `($10)`: the metatiles, 4 CHR tiles each, by columns too; `($16)`: each metatile's attribute
//!   byte, its sub-palette in bits 6-7; a metatile with bit 5 there turns into metatile `($18)` once
//!   its flag at `$0540` is set (a block the player broke, a door opened).
//!
//! World coordinates are 12.4 fixed point: the camera is `$31:$30` (x) and `$33:$32` (y), 16 units a
//! pixel. The nametables are a ring of 64 tile columns (vertical mirroring) by 30 rows: world tile
//! column `c` is ring column `c mod 64`, world tile row `r` ring row `r mod 30`, so a row the PPU drew
//! is placed by its ring position next to the camera. A row whose centre shows the map (most of its
//! 32 columns) is decoded; a margin column the nametables still hold for that place is taken from
//! them, with what the game drew over the map since. Rows the map does not explain (the status bar,
//! the title, cut scenes) are left to the nametables. Past the stage's camera bounds (`$38`-`$3B`,
//! the camera's x range) the margins show the backdrop.

use super::{resolve_ring, BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// The decoder of one build: where its fixed bank keeps each stage's first PRG bank.
pub struct Shatterhand {
    stage_banks: usize,
}

/// CRC-32 of the ROM's data, iNES header excluded.
pub const SOURCE_CRC: u32 = 0xAA20_F73D;
/// Shatterhand (Europe) (PAL).
pub const SOURCE_CRC_EUROPE: u32 = 0x348D_3FF1;
/// Tokkyuu Shirei Solbrain (Japan).
pub const SOURCE_CRC_JAPAN: u32 = 0xB701_29F4;

/// Shatterhand (USA): the stage bank table at `$C4D6`.
pub const USA: Shatterhand = Shatterhand {
    stage_banks: 14 * 0x2000 + 0x04D6,
};
/// Shatterhand (Europe): at `$C4D8`.
pub const EUROPE: Shatterhand = Shatterhand {
    stage_banks: 14 * 0x2000 + 0x04D8,
};
/// Tokkyuu Shirei Solbrain (Japan): at `$C965`.
pub const JAPAN: Shatterhand = Shatterhand {
    stage_banks: 14 * 0x2000 + 0x0965,
};

const STAGE: u16 = 0x0055;
const CAMERA_X: u16 = 0x0030;
const CAMERA_Y: u16 = 0x0032;
/// The camera's x range in the stage (12.4): its left bound, then its right one.
const BOUND_LEFT: u16 = 0x0038;
const BOUND_RIGHT: u16 = 0x003A;
const METATILES: u16 = 0x0010;
const BLOCKS: u16 = 0x0012;
const SCREENS: u16 = 0x0014;
const ATTRIBUTES: u16 = 0x0016;
const SWAPS: u16 = 0x0018;
const MAP: u16 = 0x001E;
/// A bit per metatile, the highest bit first (`$CC95`: `$80` for the first metatile of each byte):
/// set, a metatile with bit 5 of its attribute shows its swap; the stage start sets them all
/// (`$E4AF`), a break clears its metatile's.
const SWAP_FLAGS: u16 = 0x0540;
const STAGES: u8 = 20;
const BANK: usize = 0x2000;
/// Tile rows of the nametable ring.
const RING_ROWS: i32 = 30;
/// Columns of the centre (of 32) that must show the map's tile for a row to be decoded.
const MATCHING: usize = 24;

/// The stage being played, as read from PRG-ROM and RAM.
struct Stage<'a> {
    /// The stage's two banks, as seen at `$8000-$BFFF`.
    banks: &'a [u8],
    metatiles: usize,
    blocks: usize,
    screens: usize,
    attributes: usize,
    swaps: usize,
    map: usize,
    flags: [u8; 32],
    /// The world tile columns the camera can show: `[left, right)`.
    left: i32,
    right: i32,
}

impl<'a> Stage<'a> {
    fn of(memory: &DecoderMemory<'a>, stage_banks: usize) -> Option<Self> {
        let stage = memory.ram(STAGE);
        if stage >= STAGES {
            return None;
        }
        let bank = usize::from(*memory.prg_rom.get(stage_banks + usize::from(stage))?);
        let banks = memory.prg_rom.get(bank * BANK..(bank + 2) * BANK)?;
        let pointer = |at: u16| {
            let address = u16::from(memory.ram(at)) | (u16::from(memory.ram(at + 1)) << 8);
            address.checked_sub(0x8000).map(usize::from)
        };
        let word = |at: u16| i32::from(memory.ram(at)) | (i32::from(memory.ram(at + 1)) << 8);
        let mut flags = [0u8; 32];
        for (index, flag) in (0u16..).zip(flags.iter_mut()) {
            *flag = memory.ram(SWAP_FLAGS + index);
        }
        Some(Self {
            banks,
            metatiles: pointer(METATILES)?,
            blocks: pointer(BLOCKS)?,
            screens: pointer(SCREENS)?,
            attributes: pointer(ATTRIBUTES)?,
            swaps: pointer(SWAPS)?,
            map: pointer(MAP)?,
            flags,
            // 12.4 camera bounds to tile columns; the right bound is the screen's left edge.
            left: word(BOUND_LEFT) >> 7,
            right: (word(BOUND_RIGHT) >> 7) + 32,
        })
    }

    fn byte(&self, offset: usize) -> Option<u8> {
        self.banks.get(offset).copied()
    }

    /// CHR tile and sub-palette of world tile column `column`, tile row `row`; `None` outside the
    /// map.
    fn tile_at(&self, column: i32, row: i32) -> Option<(u8, u8)> {
        if !(0..512).contains(&column) || !(0..512).contains(&row) {
            return None;
        }
        let column = usize::try_from(column).ok()?;
        let row = usize::try_from(row).ok()?;
        // Metatile coordinates (16 pixels).
        let (mx, my) = (column >> 1, row >> 1);
        let screen = self.byte(self.map + (my & 0xF0) + (mx >> 4))?;
        let block = self.byte(self.screens + usize::from(screen) * 64 + (my & 0x0E) * 4 + (mx & 0x0E) / 2)?;
        let mut metatile = self.byte(self.blocks + usize::from(block) * 4 + (mx & 1) * 2 + (my & 1))?;
        let mut attribute = self.byte(self.attributes + usize::from(metatile))?;
        if attribute & 0x20 != 0
            && self.flags[usize::from(metatile >> 3)] & (0x80 >> (metatile & 7)) != 0
        {
            metatile = self.byte(self.swaps + usize::from(metatile))?;
            attribute = self.byte(self.attributes + usize::from(metatile))?;
        }
        let tile = self.byte(self.metatiles + usize::from(metatile) * 4 + (column & 1) * 2 + (row & 1))?;
        Some((tile, attribute >> 6))
    }
}

impl MarginDecoder for Shatterhand {
    fn decode_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        let Some(stage) = Stage::of(memory, self.stage_banks) else {
            return false;
        };
        let Some(placement) = place(memory, row) else {
            return false;
        };
        if centre_matches(memory, &stage, *row, placement) < MATCHING {
            return false;
        }
        for column in columns {
            let world = placement.column + column;
            if !(stage.left..stage.right).contains(&world) {
                continue;
            }
            let decoded = if column_is_current(memory, &stage, *row, column, world, placement.row) {
                Some(nametable_tile(memory, *row, column))
            } else {
                stage.tile_at(world, placement.row)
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
}

/// Where a row is in the stage: the world tile column of its screen column 0 and its world tile
/// row.
#[derive(Clone, Copy)]
struct Placement {
    column: i32,
    row: i32,
}

/// Places `row` next to the camera: its ring position, the nearest instance to the camera.
fn place(memory: &DecoderMemory<'_>, row: &BackgroundRow) -> Option<Placement> {
    let word = |at: u16| i32::from(memory.ram(at)) | (i32::from(memory.ram(at + 1)) << 8);
    let camera_x = word(CAMERA_X) >> 4;
    let camera_y = word(CAMERA_Y) >> 4;
    let column = resolve_ring(row.ring_x(), 512, camera_x) >> 3;
    let ring_row = i32::from(row.coarse_y());
    if ring_row >= RING_ROWS {
        return None;
    }
    let row = resolve_ring(ring_row, RING_ROWS, (camera_y + row.line) >> 3);
    Some(Placement { column, row })
}

/// How many of the 32 columns of the centre of `row` show what the map gives there.
fn centre_matches(
    memory: &DecoderMemory<'_>,
    stage: &Stage<'_>,
    row: BackgroundRow,
    placement: Placement,
) -> usize {
    (0..32)
        .filter(|&column| {
            stage
                .tile_at(placement.column + column, placement.row)
                .is_some_and(|(tile, _)| (memory.nametable)(nametable_address(row, column)) == tile)
        })
        .count()
}

/// Whether screen column `column` of the nametables holds world tile column `world`, not an older
/// column of the ring: its rows that differ from the map were all written after every row that
/// matches it, and enough rows match (Mega Man 2's rule). The ring rows checked are the 30 of the
/// world rows around `world_row`.
fn column_is_current(
    memory: &DecoderMemory<'_>,
    stage: &Stage<'_>,
    row: BackgroundRow,
    column: i32,
    world: i32,
    world_row: i32,
) -> bool {
    let mut newest_match = 0u32;
    let mut oldest_difference = u32::MAX;
    let mut matching = 0;
    let first = world_row - i32::from(row.coarse_y());
    for ring_row in 0..RING_ROWS {
        #[allow(clippy::cast_sign_loss, clippy::cast_possible_truncation)] // 0..30.
        let v = (row.v & !0x03E0) | ((ring_row as u16) << 5);
        let address = nametable_address(BackgroundRow { v, ..row }, column);
        let written = (memory.nametable_written)(address);
        let same = stage
            .tile_at(world, first + ring_row)
            .is_some_and(|(tile, _)| (memory.nametable)(address) == tile);
        if same {
            matching += 1;
            newest_match = newest_match.max(written);
        } else {
            oldest_difference = oldest_difference.min(written);
        }
    }
    newest_match > 0 && matching >= 8 && oldest_difference > newest_match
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
    fn tiles_come_from_the_map_screens_blocks_and_metatiles() {
        let mut banks = vec![0u8; 2 * BANK];
        // Map at $0100: screen (1, 0) is screen 2.
        banks[0x0100 + 1] = 2;
        // Screens at $0400: screen 2, block row 3, block column 5 is block 7.
        banks[0x0400 + 2 * 64 + 3 * 8 + 5] = 7;
        // Blocks at $0800: block 7 is metatiles 9 (top left), 10 (bottom left), 11, 12.
        banks[0x0800 + 7 * 4..0x0800 + 8 * 4].copy_from_slice(&[9, 10, 11, 12]);
        // Metatiles at $1000: metatile 12 is tiles $40 (top left), $41, $42, $43.
        banks[0x1000 + 12 * 4..0x1000 + 13 * 4].copy_from_slice(&[0x40, 0x41, 0x42, 0x43]);
        // Attributes at $1800: metatile 12 in sub-palette 2; metatile 11 swapped for 12.
        banks[0x1800 + 12] = 0x80;
        banks[0x1800 + 11] = 0x20;
        banks[0x1C00 + 11] = 12;
        let mut stage = Stage {
            banks: &banks,
            metatiles: 0x1000,
            blocks: 0x0800,
            screens: 0x0400,
            attributes: 0x1800,
            swaps: 0x1C00,
            map: 0x0100,
            flags: [0; 32],
            left: 0,
            right: 512,
        };
        // World tile column 32 + 5 * 4 + 2 + 1 (block 7's right metatiles, their right column),
        // row 3 * 4 + 2 + 1 (the bottom metatile, its bottom row): metatile 12's bottom right.
        assert_eq!(stage.tile_at(32 + 23, 15), Some((0x43, 2)));
        assert_eq!(stage.tile_at(32 + 22, 14), Some((0x40, 2)));
        // Metatile 11 (top right) without its flag: its own tiles (0), with it: metatile 12's.
        assert_eq!(stage.tile_at(32 + 22, 12), Some((0, 0)));
        stage.flags[1] = 0x80 >> 3;
        assert_eq!(stage.tile_at(32 + 22, 12), Some((0x40, 2)));
        assert_eq!(stage.tile_at(-1, 0), None);
    }
}
