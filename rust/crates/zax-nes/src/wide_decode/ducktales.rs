//! `DuckTales` (USA), (Europe), and Wanpaku Duck Yume Bouken (Japan): the margins of a level,
//! decoded from its layout in PRG-ROM.
//!
//! A level is a grid of screens (`$CE57,X` rows, `$CE61,X` screens a row, the grid at the
//! pointer `$CF7F/$CF89,X` of the fixed bank, `X` the level `$F6`; `$FF` no screen). Screen `s`
//! is 72 bytes at `$8000 + 72 s` of PRG bank 4, as the game's column drawer (`$CCBD`, fixed bank)
//! reads it:
//!
//! * 64 bytes of 32 x 32 metatiles, row first (8 rows of 8; the screen's last row is half
//!   shown, 240 pixels);
//! * 8 bytes, one a metatile row, whose bit `$80 >> column` takes that metatile's definition from
//!   the second page.
//!
//! A metatile `m` is 4 bytes at `$B300 + $400 page + 4 m` of the level's tileset bank (`$F7`):
//! its four 16 x 16 tiles, row first. A 16 x 16 tile `t` is CHR tiles `$BB00 + t` (top left),
//! `$BC00 + t` (top right), `$BD00 + t` (bottom left), `$BE00 + t` (bottom right) of that bank, in
//! sub-palette `$BF00 + t` bits 0-1.
//!
//! The camera is `$F3:$F2` (the screen of the grid row, the pixel), the grid row `$F1`: the
//! margins show the screens either side within the row, nothing past it. The status bar is the
//! top six rows of the first nametable, shown unscrolled above the playfield's split: its margins
//! go on with its blank tile. During a vertical transition (`$E9` set: the game scrolls to the row
//! above or below in a loop of its own, the nametables holding rows of both screens) each row
//! takes the grid row (the one played, `$F1`, or a neighbour) whose layout it shows. On the screens
//! that are not a level's (the title, the land select, the shop) the margins are left to the
//! nametables.

use super::{megaman, BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// The decoder of a build: where its fixed bank keeps the levels' grid tables.
pub struct DuckTales {
    /// The grid's rows, screens a row, and the pointer's low and high bytes, by level.
    grid_rows: u16,
    grid_width: u16,
    grid_low: u16,
    grid_high: u16,
}

/// `DuckTales` (USA), and (Europe).
pub const USA: DuckTales = DuckTales {
    grid_rows: 0xCE57,
    grid_width: 0xCE61,
    grid_low: 0xCF7F,
    grid_high: 0xCF89,
};

/// Wanpaku Duck Yume Bouken (Japan): the same layout, the tables moved (`$C7EE` reads them).
pub const JAPAN: DuckTales = DuckTales {
    grid_rows: 0xCE95,
    grid_width: 0xCE9F,
    grid_low: 0xCFBD,
    grid_high: 0xCFC7,
};

/// CRC-32 of the ROM's data, iNES header excluded.
pub const SOURCE_CRC: u32 = 0xEFB0_9075;
/// CRC-32 of `DuckTales` (Europe)'s data: the same levels, grid and tables.
pub const SOURCE_CRC_EUROPE: u32 = 0xD029_F841;
/// CRC-32 of Wanpaku Duck Yume Bouken (Japan)'s data.
pub const SOURCE_CRC_JAPAN: u32 = 0xDCB7_C0A1;

const LEVEL: u16 = 0x00F6;
const TILESET: u16 = 0x00F7;
const ROW: u16 = 0x00F1;
const CAMERA_LOW: u16 = 0x00F2;
const CAMERA_HIGH: u16 = 0x00F3;
/// Non-zero while the game scrolls to another grid row.
const TRANSITION: u16 = 0x00E9;
/// Non-zero while the playfield is split under the status bar (gameplay).
const SPLIT: u16 = 0x00EA;

const BANK_SIZE: usize = 0x4000;
const SCREENS_BANK: usize = 4;
const FIXED_BANK: usize = 7;
const LEVELS: u8 = 10;
const SCREEN_SIZE: usize = 72;
const METATILES: usize = 0x3300;
const TILES: [usize; 4] = [0x3B00, 0x3C00, 0x3D00, 0x3E00];
const PALETTES: usize = 0x3F00;
/// The status bar: its rows of the first nametable, and the blank tile they go on with.
const STATUS_ROWS: u8 = 6;
const STATUS_LINES: i32 = 48;
const STATUS_BLANK: u8 = 0x24;

impl MarginDecoder for DuckTales {
    fn decode_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        if memory.ram(SPLIT) == 0 {
            return false;
        }
        if row.line < STATUS_LINES {
            // The status bar, drawn unscrolled from the first nametable: its blank on both sides.
            if row.coarse_y() >= STATUS_ROWS || row.ring_x() != 0 || row.nametable_y() != 0 {
                return false;
            }
            out.extend(columns.map(|column| DecodedTile {
                column,
                tile: STATUS_BLANK,
                palette: 0,
            }));
            return true;
        }
        let camera = (i32::from(memory.ram(CAMERA_HIGH)) << 8) | i32::from(memory.ram(CAMERA_LOW));
        let row_played = memory.ram(ROW);
        let decode =
            |grid_row: u8, columns: &mut dyn Iterator<Item = i32>, out: &mut Vec<DecodedTile>| {
                Level::read(self, memory, grid_row).is_some_and(|level| {
                    megaman::decode_row(
                        memory,
                        *row,
                        columns,
                        out,
                        camera,
                        0..level.width * 32,
                        &|world, tile_row| level.tile_at(memory.prg_rom, world, tile_row),
                    )
                })
            };
        if memory.ram(TRANSITION) == 0 {
            return decode(row_played, columns, out);
        }
        // During a vertical transition the nametables hold rows of both screens, the one left
        // and the one coming: each row takes the grid row whose layout it shows.
        let columns: Vec<i32> = columns.collect();
        [
            row_played,
            row_played.wrapping_sub(1),
            row_played.wrapping_add(1),
        ]
        .into_iter()
        .any(|grid_row| decode(grid_row, &mut columns.iter().copied(), out))
    }
}

/// The grid row being played.
struct Level<'a> {
    /// The screens of the row, `$FF` none.
    screens: &'a [u8],
    width: i32,
    tileset: usize,
}

impl<'a> Level<'a> {
    fn read(build: &DuckTales, memory: &DecoderMemory<'a>, row: u8) -> Option<Self> {
        let level = memory.ram(LEVEL);
        if level >= LEVELS {
            return None;
        }
        let fixed = memory
            .prg_rom
            .get(FIXED_BANK * BANK_SIZE..(FIXED_BANK + 1) * BANK_SIZE)?;
        let at = |address: u16| fixed.get(usize::from(address - 0xC000)).copied();
        let rows = at(build.grid_rows + u16::from(level))?;
        let width = at(build.grid_width + u16::from(level))?;
        if row >= rows || width == 0 {
            return None;
        }
        let grid = usize::from(at(build.grid_low + u16::from(level))?)
            | (usize::from(at(build.grid_high + u16::from(level))?) << 8);
        let start = grid.checked_sub(0xC000)? + usize::from(row) * usize::from(width);
        let screens = fixed.get(start..start + usize::from(width))?;
        Some(Self {
            screens,
            width: i32::from(width),
            tileset: usize::from(memory.ram(TILESET)),
        })
    }

    /// CHR tile and sub-palette of world tile column `world` (0 the row's first screen's left
    /// edge), tile row `tile_row` (0-29); `None` where there is no screen.
    fn tile_at(&self, prg_rom: &[u8], world: i32, tile_row: i32) -> Option<(u8, u8)> {
        let screen = *self.screens.get(usize::try_from(world >> 5).ok()?)?;
        if screen == 0xFF {
            return None;
        }
        let column = usize::try_from(world & 31).ok()?;
        let row = usize::try_from(tile_row).ok()?;
        let screens = prg_rom.get(SCREENS_BANK * BANK_SIZE..(SCREENS_BANK + 1) * BANK_SIZE)?;
        let tileset = prg_rom.get(self.tileset * BANK_SIZE..(self.tileset + 1) * BANK_SIZE)?;
        let data = usize::from(screen) * SCREEN_SIZE;
        let (metatile_column, metatile_row) = (column >> 2, row >> 2);
        let metatile = usize::from(*screens.get(data + (metatile_row * 8) + metatile_column)?);
        let page =
            usize::from(*screens.get(data + 64 + metatile_row)? & (0x80 >> metatile_column) != 0);
        let quadrant = (((row >> 1) & 1) * 2) + ((column >> 1) & 1);
        let tile =
            usize::from(*tileset.get(METATILES + (page * 0x400) + (metatile * 4) + quadrant)?);
        let chr = *tileset.get(TILES[((row & 1) * 2) + (column & 1)] + tile)?;
        let palette = *tileset.get(PALETTES + tile)? & 3;
        Some((chr, palette))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn screens_go_through_metatiles_and_tiles() {
        let mut rom = vec![0u8; 8 * BANK_SIZE];
        let bank = |n: usize| n * BANK_SIZE;
        // Screen 2: metatile row 1, column 3 is metatile 5 of the second page.
        rom[bank(4) + (2 * SCREEN_SIZE) + 8 + 3] = 5;
        rom[bank(4) + (2 * SCREEN_SIZE) + 64 + 1] = 0x80 >> 3;
        // Its bottom-right 16 x 16 tile is tile 9, whose bottom-left CHR tile is $42, palette 2.
        rom[bank(1) + METATILES + 0x400 + (5 * 4) + 3] = 9;
        rom[bank(1) + TILES[2] + 9] = 0x42;
        rom[bank(1) + PALETTES + 9] = 0x32;
        let screens = [0xFF, 2];
        let level = Level {
            screens: &screens,
            width: 2,
            tileset: 1,
        };
        // World column 32 + 12 + 2 (right half), tile row 4 + 2 + 1 (bottom half, odd row).
        assert_eq!(level.tile_at(&rom, 32 + 14, 7), Some((0x42, 2)));
        assert_eq!(level.tile_at(&rom, 3, 7), None);
        assert_eq!(level.tile_at(&rom, 64, 7), None);
    }
}
