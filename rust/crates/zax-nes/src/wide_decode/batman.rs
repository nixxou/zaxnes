//! Batman - The Video Game (USA), and (Europe): the margins of a stage, decoded from its map in PRG-ROM.
//!
//! The game draws its stages through bank 4 (`$8009`, a column of 30 tiles; `$8533`, the
//! attributes), from the data its fixed bank's tables give for the stage `$E8` (an even index):
//!
//! * the map: 8 screens across, up to 16 down, one byte each (a screen number), row by row, at
//!   the pointer `$B0`/`$B1` (the fixed bank, or the stage's bank `$B2` at `$A000`);
//! * screen `s` is 15 rows of 8 blocks (32 x 16 pixels each), 120 bytes at
//!   `$C422/$C423[$E8] + 120 s`, in the stage's bank `$B2` at `$A000`;
//! * block `b` is 8 tiles at `$C404/$C405[$E8] + 8 b` (same bank): the top row's four tiles,
//!   then the bottom row's;
//! * the attribute bytes of screen `s`, 8 by 8 as in a nametable, at `$C208/$C209[$E8] + 64 s`
//!   in bank `$B3` at `$A000`.
//!
//! A screen is 256 x 240 pixels, the nametables' own size: world tile row `r` is row `r mod 30`
//! of the nametables, which the game scrolls with vertical mirroring (two side by side). The
//! camera is `$DA:$DB` across (screen, pixel) and `$D8:$D9` down (screen, pixel of 240).
//!
//! The area played is the run of screens of the camera's map row the game scrolls through: the
//! scroll flags of each screen (`$C02A/$C02B[$E8]`, laid out as the map; bit 1, no scroll left of
//! that screen, bit 0, none right of it) stop it, as the game's scroll stops (bank 4 `$8BE0`).
//! The areas with a boss (`$E103[$88 / 2]` bit 7; Batman (Japan), the same code on Sunsoft's
//! FME-7: `$E0F3`) keep their camera's screen.
//!
//! A row whose centre shows the map (see [`MATCHING`]) is decoded; a margin column the nametables
//! still hold for that place is taken from them. Past the area's sides the margins show the
//! backdrop. Any other row (title, cut scenes, the screens between stages) is left to the
//! nametables, which the hack keeps narrow there.

use super::{resolve_ring, BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// The decoder, by build: where its fixed bank keeps the areas' flags.
pub struct Batman {
    area_flags: u16,
}

/// The decoder of the USA and European builds.
pub const USA: Batman = Batman { area_flags: 0xE103 };
/// The decoder of Batman (Japan) (Sunsoft FME-7): the same stage tables and RAM, its main loop's
/// area flags 16 bytes earlier.
pub const JAPAN: Batman = Batman { area_flags: 0xE0F3 };

/// CRC-32 of the ROM's data, iNES header excluded.
pub const SOURCE_CRC: u32 = 0x13C6_617E;
/// The same of Batman - The Video Game (Europe): the USA's stage tables and RAM (the two builds
/// differ in bank 15 and a few tables of banks 3, 12 and 13, none of them the decoder's).
pub const SOURCE_CRC_EUROPE: u32 = 0xD0F7_0E36;
/// The same of Batman (Japan).
pub const SOURCE_CRC_JAPAN: u32 = 0x4D78_59A9;

const STAGE: u16 = 0x00E8;
const MAP_LOW: u16 = 0x00B0;
const MAP_HIGH: u16 = 0x00B1;
const STAGE_BANK: u16 = 0x00B2;
const ATTRIBUTE_BANK: u16 = 0x00B3;
const CAMERA_X_SCREEN: u16 = 0x00DA;
const CAMERA_X: u16 = 0x00DB;
const CAMERA_Y_SCREEN: u16 = 0x00D8;
const CAMERA_Y: u16 = 0x00D9;
/// The game mode: 0 while a stage is played (the NMI's own path).
const MODE: u16 = 0x003D;
/// The area played, an even index (`$E8` = `$DF1C[$88 / 2]`).
const AREA: u16 = 0x0088;
/// Areas the table holds.
const AREAS: u8 = 18;

/// The fixed bank's tables, by stage (two bytes each): the block definitions, the screens'
/// blocks, their attributes.
const BLOCK_DEFINITIONS: u16 = 0xC404;
const SCREEN_BLOCKS: u16 = 0xC422;
const SCREEN_ATTRIBUTES: u16 = 0xC208;
const SCROLL_FLAGS: u16 = 0xC02A;
/// The last stage index the tables hold (an even index, 0 to 28).
const LAST_STAGE: u8 = 28;
/// PRG banks of 8 KiB, the fixed ones last.
const BANK: usize = 0x2000;
const FIXED: usize = 14 * BANK;

/// Map screens across.
const SCREENS_ACROSS: i32 = 8;
/// Map screens down, at most.
const SCREENS_DOWN: i32 = 16;
/// Tile rows of a screen.
const ROWS: i32 = 30;
/// Columns of the centre (of 32) that must show the map's tile for a row to be decoded: the game
/// draws a few things into the background (doors, a boss's room), another screen matches next to
/// none.
const MATCHING: usize = 24;

/// The stage being played, as read from PRG-ROM and RAM.
struct Stage<'a> {
    rom: &'a [u8],
    map: u16,
    stage_bank: usize,
    attribute_bank: usize,
    definitions: u16,
    blocks: u16,
    attributes: u16,
    flags: u16,
    /// A boss's area: the camera's screen only.
    boss: bool,
}

impl<'a> Stage<'a> {
    /// `area_flags`: the fixed bank's flags by area (`$88 / 2`): bit 7, no enemy list (a boss's
    /// area).
    fn of(memory: &DecoderMemory<'a>, area_flags: u16) -> Option<Self> {
        if memory.ram(MODE) != 0 {
            return None;
        }
        let stage = memory.ram(STAGE);
        if stage > LAST_STAGE || stage & 1 != 0 {
            return None;
        }
        let rom = memory.prg_rom;
        if rom.len() < FIXED + 2 * BANK {
            return None;
        }
        let banks = rom.len() / BANK;
        let fixed_word = |table: u16| {
            let at = FIXED + usize::from(table - 0xC000) + usize::from(stage);
            Some(u16::from(*rom.get(at)?) | (u16::from(*rom.get(at + 1)?) << 8))
        };
        Some(Self {
            rom,
            map: u16::from(memory.ram(MAP_LOW)) | (u16::from(memory.ram(MAP_HIGH)) << 8),
            stage_bank: usize::from(memory.ram(STAGE_BANK)) % banks,
            attribute_bank: usize::from(memory.ram(ATTRIBUTE_BANK)) % banks,
            definitions: fixed_word(BLOCK_DEFINITIONS)?,
            blocks: fixed_word(SCREEN_BLOCKS)?,
            attributes: fixed_word(SCREEN_ATTRIBUTES)?,
            flags: fixed_word(SCROLL_FLAGS)?,
            boss: {
                let area = memory.ram(AREA) >> 1;
                area >= AREAS
                    || rom.get(
                        FIXED + usize::from(area_flags.checked_sub(0xC000)?) + usize::from(area),
                    )? & 0x80
                        != 0
            },
        })
    }

    /// The byte the CPU reads at `address` with bank `bank` at `$A000` (the fixed banks at
    /// `$C000`); `None` at `$8000-$9FFF`, where the game has code then.
    fn read(&self, address: u16, bank: usize) -> Option<u8> {
        let at = match address {
            0xC000..=0xFFFF => FIXED + usize::from(address - 0xC000),
            0xA000..=0xBFFF => bank * BANK + usize::from(address - 0xA000),
            _ => return None,
        };
        self.rom.get(at).copied()
    }

    /// The first and last screen across of the area of map row `screen_y` the camera's screen
    /// `screen_x` is in.
    fn extent(&self, screen_x: i32, screen_y: i32) -> (i32, i32) {
        let screen_x = screen_x.clamp(0, SCREENS_ACROSS - 1);
        if self.boss {
            return (screen_x, screen_x);
        }
        let flags = |x: i32| {
            u16::try_from(screen_y * SCREENS_ACROSS + x)
                .ok()
                .and_then(|offset| self.read(self.flags.wrapping_add(offset), self.stage_bank))
                .unwrap_or(3)
        };
        let mut first = screen_x;
        while first > 0 && flags(first) & 2 == 0 && flags(first - 1) & 1 == 0 {
            first -= 1;
        }
        let mut last = screen_x;
        while last < SCREENS_ACROSS - 1 && flags(last) & 1 == 0 && flags(last + 1) & 2 == 0 {
            last += 1;
        }
        (first, last)
    }

    /// CHR tile and sub-palette of world tile column `column`, world tile row `row`; `None`
    /// outside the map.
    fn tile_at(&self, column: i32, row: i32) -> Option<(u8, u8)> {
        let (screen_x, tile_x) = (column.div_euclid(32), column.rem_euclid(32));
        let (screen_y, tile_y) = (row.div_euclid(ROWS), row.rem_euclid(ROWS));
        if !(0..SCREENS_ACROSS).contains(&screen_x) || !(0..SCREENS_DOWN).contains(&screen_y) {
            return None;
        }
        let offset = |value: i32| u16::try_from(value).ok();
        let screen = self.read(
            self.map
                .wrapping_add(offset(screen_y * SCREENS_ACROSS + screen_x)?),
            self.stage_bank,
        )?;
        let screen = u16::from(screen);
        let block = self.read(
            self.blocks
                .wrapping_add(screen * 120)
                .wrapping_add(offset((tile_y >> 1) * 8 + (tile_x >> 2))?),
            self.stage_bank,
        )?;
        let tile = self.read(
            self.definitions
                .wrapping_add(u16::from(block) * 8)
                .wrapping_add(offset((tile_y & 1) * 4 + (tile_x & 3))?),
            self.stage_bank,
        )?;
        let attribute = self.read(
            self.attributes
                .wrapping_add(screen * 64)
                .wrapping_add(offset((tile_y >> 2) * 8 + (tile_x >> 2))?),
            self.attribute_bank,
        )?;
        let shift = ((tile_y & 2) << 1) | (tile_x & 2);
        Some((tile, (attribute >> shift) & 3))
    }
}

impl MarginDecoder for Batman {
    fn decode_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        let nametable_row = i32::from(row.coarse_y());
        if nametable_row >= ROWS {
            return false;
        }
        let Some(stage) = Stage::of(memory, self.area_flags) else {
            return false;
        };
        let camera_x =
            (i32::from(memory.ram(CAMERA_X_SCREEN)) << 8) | i32::from(memory.ram(CAMERA_X));
        let camera_y =
            i32::from(memory.ram(CAMERA_Y_SCREEN)) * 240 + i32::from(memory.ram(CAMERA_Y));
        let first = resolve_ring(row.ring_x(), 512, camera_x) >> 3;
        // The world row the nametable row stands for: the one within the screen the camera
        // shows (the playfield's 240 lines are the nametable's 30 rows, wrapped).
        let top = camera_y >> 3;
        let world_row = top + (nametable_row - top).rem_euclid(ROWS);
        let (first_screen, last_screen) =
            stage.extent((camera_x + 128) >> 8, world_row.div_euclid(ROWS));
        let area = first_screen * 32..(last_screen + 1) * 32;
        let matching = (0..32)
            .filter(|&column| {
                stage
                    .tile_at(first + column, world_row)
                    .is_some_and(|(tile, _)| {
                        (memory.nametable)(nametable_address(*row, column)) == tile
                    })
            })
            .count();
        if matching < MATCHING {
            return false;
        }
        for column in columns {
            let world = first + column;
            if !area.contains(&world) {
                continue;
            }
            let decoded = if column_is_current(memory, &stage, *row, column, world, world_row) {
                Some(nametable_tile(memory, *row, column))
            } else {
                stage.tile_at(world, world_row)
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

/// Whether screen column `column` of the nametables (on the plane of two) holds world tile column
/// `world`, not an older column of the ring: its rows that differ from the map were all written
/// after every row that matches it, and enough rows match (Mega Man 2's rule).
fn column_is_current(
    memory: &DecoderMemory<'_>,
    stage: &Stage<'_>,
    row: BackgroundRow,
    column: i32,
    world: i32,
    world_row: i32,
) -> bool {
    if stage.tile_at(world, world_row).is_none() {
        return false;
    }
    let nametable_row = i32::from(row.coarse_y());
    let mut newest_match = 0u32;
    let mut oldest_difference = u32::MAX;
    let mut matching = 0;
    for other in 0..ROWS {
        #[allow(clippy::cast_sign_loss, clippy::cast_possible_truncation)] // 0..30.
        let v = (row.v & !0x03E0) | ((other as u16) << 5);
        let address = nametable_address(BackgroundRow { v, ..row }, column);
        let written = (memory.nametable_written)(address);
        let same = stage
            .tile_at(world, world_row + other - nametable_row)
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
    fn tiles_come_from_the_map_the_screens_and_the_blocks() {
        let mut rom = vec![0u8; 16 * BANK];
        // Stage 0's tables in the fixed bank: definitions $A000, blocks $A800, attributes $B000.
        let fixed = |address: u16| FIXED + usize::from(address - 0xC000);
        rom[fixed(BLOCK_DEFINITIONS)..fixed(BLOCK_DEFINITIONS) + 2].copy_from_slice(&[0x00, 0xA0]);
        rom[fixed(SCREEN_BLOCKS)..fixed(SCREEN_BLOCKS) + 2].copy_from_slice(&[0x00, 0xA8]);
        rom[fixed(SCREEN_ATTRIBUTES)..fixed(SCREEN_ATTRIBUTES) + 2].copy_from_slice(&[0x00, 0xB0]);
        // The map at $C300: screen (1, 1) is screen number 2.
        rom[fixed(0xC300) + 9] = 2;
        let bank = 8 * BANK;
        // Screen 2, block row 3, block column 5: block 7.
        rom[bank + 0x0800 + 2 * 120 + 3 * 8 + 5] = 7;
        // Block 7: top tiles $70-$73, bottom $74-$77.
        for (i, byte) in rom[bank + 7 * 8..bank + 8 * 8].iter_mut().enumerate() {
            *byte = 0x70 + u8::try_from(i).unwrap_or(0);
        }
        // Screen 2's attribute byte of row 1 (tile rows 4-7), column 5: BL quadrant 2.
        rom[9 * BANK + 0x1000 + 2 * 64 + 8 + 5] = 0b0010_0000;
        // Map row 1's scroll flags: screens 1-3 an area (no scroll left of 1, right of 3).
        rom[fixed(0xC340) + 9] = 2;
        rom[fixed(0xC340) + 11] = 1;
        let stage = Stage {
            rom: &rom,
            map: 0xC300,
            stage_bank: 8,
            attribute_bank: 9,
            definitions: 0xA000,
            blocks: 0xA800,
            attributes: 0xB000,
            flags: 0xC340,
            boss: false,
        };
        // World tile column 32 + 21 (block column 5, its second tile), row 30 + 7 (block row 3,
        // its bottom row).
        assert_eq!(stage.tile_at(53, 37), Some((0x75, 2)));
        assert_eq!(stage.tile_at(-1, 37), None, "left of the map");
        assert_eq!(stage.tile_at(8 * 32, 37), None, "right of the map");
        assert_eq!(stage.extent(2, 1), (1, 3));
        assert_eq!(
            stage.extent(0, 1),
            (0, 0),
            "screen 0 stops left of itself, and right"
        );
        assert_eq!(stage.extent(5, 1), (4, 7));
        let stage = Stage {
            boss: true,
            ..stage
        };
        assert_eq!(stage.extent(2, 1), (2, 2), "a boss's area: its screen");
    }
}
