//! Destiny of an Emperor (USA): the margins of every field map, decoded from the game's own map
//! data.
//!
//! The whole world (the world map, the regions, the towns, the castles and their rooms) is one
//! grid of screens, 32 across and 64 down, each screen 16 blocks across and 15 down (a block is
//! 16 x 16 pixels, 2 x 2 tiles). The party's leader stands at row `$60` of screen row `$61`,
//! block `$62` of screen column `$63`; the camera is that block less 8 across and 7 down
//! (`$D87B`), the scroll following a step 2 pixels a frame. The nametables hold the world modulo
//! 512 pixels across (vertical mirroring: a screen column's parity picks the nametable, `$D84F`)
//! and 240 down. What a block is, as the fixed bank's `$D8A4` gives it:
//!
//! * the grid, bank 9 `$A700 + 64 * screen row + 2 * screen column`: the screen's number and its
//!   bank; a screen of bank `$0C` is read from bank `$0D` while PRG-RAM `$6570 + number` is not 0
//!   (a changed screen);
//! * the screen, 72 bytes at `$8000 + 72 * number` of its bank: 64 metatiles of 2 x 2 blocks (8
//!   across, 8 down: row `y / 2`, column `x / 2`), then for each metatile row a byte whose bit
//!   `7 - x / 2` is the metatile number's ninth bit;
//! * the metatile, four block numbers at bank 9 `(256 * $D9B6[tileset]) + 4 * metatile`, the
//!   tileset `$48` (0-2); the block `2 * (y & 1) + (x & 1)` of it;
//! * block 1 is a chest: block 2 once opened, bank `$0C` lists eight places per map (`$8800`,
//!   `$8880` + map `$47`: five bytes each, row, screen row, column, screen column and one the
//!   test skips; `$D97C`, `CPY #$28`), their bits in PRG-RAM `$6600 + map`, the first place's
//!   the top bit (`$D964`).
//!
//! A block's four tiles are at bank 9 `(256 * $F6BA[tileset]) + block + 256 * corner` (top left,
//! top right, bottom left, bottom right), its palette at `(256 * $D9DF[tileset]) + block`
//! (`$F57A`, `$D9B9`).
//!
//! The decoder checks itself against the PPU: a row of which too few columns show the map (the
//! title, the menus, the battles, the history book) keeps empty margins. The game's windows sit
//! over the map in the centre; the margins show the map under them.

use super::{resolve_ring, BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// The decoder of one build: where its fixed bank keeps the tilesets' tables (high bytes of the
/// metatiles, the tiles and the palettes, a byte per tileset).
pub struct DestinyEmperor {
    metatiles: u16,
    tiles: u16,
    palettes: u16,
}

/// The decoder of Destiny of an Emperor (USA).
pub static USA: DestinyEmperor = DestinyEmperor {
    metatiles: 0xD9B6,
    tiles: 0xF6BA,
    palettes: 0xD9DF,
};

/// The decoder of Tenchi o Kurau (Japan), both revisions: the same map code, the fixed bank's
/// tables moved (`$D950`, `$F6C9`, `$D979`), the grid and the screens read from its own banks.
pub static JAPAN: DestinyEmperor = DestinyEmperor {
    metatiles: 0xD950,
    tiles: 0xF6C9,
    palettes: 0xD979,
};

/// CRC-32 of the USA build's data (PRG-ROM, iNES header excluded).
pub const SOURCE_CRC: u32 = 0xA558_FB52;
/// Tenchi o Kurau (Japan).
pub const SOURCE_CRC_JAPAN: u32 = 0x1AC7_01B5;
/// Its Rev 1.
pub const SOURCE_CRC_JAPAN_REV1: u32 = 0x637A_7ACB;

const MAP_BANK: usize = 0x09;
const CHEST_BANK: usize = 0x0C;
const FIXED_BANK: usize = 0x0F;

const ROW: u16 = 0x0060;
const SCREEN_ROW: u16 = 0x0061;
const COLUMN: u16 = 0x0062;
const SCREEN_COLUMN: u16 = 0x0063;
const MAP: u16 = 0x0047;
const TILESET: u16 = 0x0048;

const GRID: u16 = 0xA700;
const SCREENS_ACROSS: i32 = 32;
const SCREENS_DOWN: i32 = 64;
const CHANGED_SCREENS: usize = 0x0570;
const CHESTS_OPENED: usize = 0x0600;
const CHEST_LOW: u16 = 0x8800;
const CHEST_HIGH: u16 = 0x8880;
const CHESTS: usize = 8;
/// The bytes of a place in the list: the test reads four and steps over five (`$D99A`).
const CHEST_STRIDE: u16 = 5;

/// A block, in pixels.
const BLOCK: i32 = 16;
/// How many of a row's 32 centre columns must show the map (the rest may be a window).
const CENTRE_MATCHES: usize = 6;

impl MarginDecoder for DestinyEmperor {
    fn decode_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        if memory.prg_ram.len() < 0x2000 || memory.prg_rom.len() < 0x40000 {
            return true;
        }
        let tileset = memory.ram(TILESET);
        if tileset > 2 {
            return true;
        }
        let map = Map {
            memory,
            tileset,
            tables: self,
        };
        // The camera: the leader's block less (8, 7), snapped to the picture's own scroll.
        let block_x = i32::from(memory.ram(SCREEN_COLUMN)) * 16 + i32::from(memory.ram(COLUMN));
        let block_y = i32::from(memory.ram(SCREEN_ROW)) * 15 + i32::from(memory.ram(ROW));
        let camera_x = resolve_ring(row.ring_x(), 512, (block_x - 8) * BLOCK);
        let fine_y = i32::from((row.v >> 12) & 7);
        let ring_top = i32::from(row.coarse_y()) * 8 + fine_y - row.line;
        let camera_y = resolve_ring(ring_top.rem_euclid(240), 240, (block_y - 7) * BLOCK);
        let first = (camera_x - i32::from(row.fine_x)).div_euclid(8);
        let tile_y = (camera_y + row.line - fine_y).div_euclid(8);
        // A column counts when both its tile and its palette (the attribute table's) are the
        // map's: a window's blank tiles alone do not make a row the map's.
        let matching = (0..32)
            .filter(|&column| {
                let address = nametable_address(*row, column);
                map.tile(first + column, tile_y)
                    .is_some_and(|(tile, palette)| {
                        (memory.nametable)(address) == tile
                            && attribute_palette(memory, address) == palette
                    })
            })
            .count();
        if matching < CENTRE_MATCHES {
            return true;
        }
        for column in columns {
            if let Some((tile, palette)) = map.tile(first + column, tile_y) {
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

/// A byte of 16 KiB PRG bank `bank` at CPU address `address`.
fn rom(memory: &DecoderMemory<'_>, bank: usize, address: u16) -> u8 {
    memory
        .prg_rom
        .get(bank * 0x4000 + usize::from(address & 0x3FFF))
        .copied()
        .unwrap_or(0)
}

/// The world in play.
struct Map<'a, 'b> {
    memory: &'a DecoderMemory<'b>,
    tileset: u8,
    tables: &'a DestinyEmperor,
}

impl Map<'_, '_> {
    fn prg_ram(&self, offset: usize) -> u8 {
        self.memory.prg_ram.get(offset).copied().unwrap_or(0)
    }

    fn fixed(&self, table: u16) -> u16 {
        u16::from(rom(
            self.memory,
            FIXED_BANK,
            table + u16::from(self.tileset),
        )) << 8
    }

    /// The CHR tile and palette at world tile `x`, `y` (the blocks' own coordinates, doubled).
    fn tile(&self, x: i32, y: i32) -> Option<(u8, u8)> {
        let block = self.block(x >> 1, y >> 1)?;
        let corner = u16::from(x & 1 != 0) | (u16::from(y & 1 != 0) << 1);
        let tile = rom(
            self.memory,
            MAP_BANK,
            self.fixed(self.tables.tiles) + u16::from(block) + 256 * corner,
        );
        let palette = rom(
            self.memory,
            MAP_BANK,
            self.fixed(self.tables.palettes) + u16::from(block),
        ) & 3;
        Some((tile, palette))
    }

    /// `$D8A4`: the block at world block `x`, `y`.
    fn block(&self, x: i32, y: i32) -> Option<u8> {
        let (screen_y, row) = (y.div_euclid(15), y.rem_euclid(15));
        let (screen_x, column) = (x.div_euclid(16), x.rem_euclid(16));
        if !(0..SCREENS_DOWN).contains(&screen_y) || !(0..SCREENS_ACROSS).contains(&screen_x) {
            return None;
        }
        #[allow(clippy::cast_sign_loss, clippy::cast_possible_truncation)] // Checked above.
        let (screen_y, screen_x, row, column) =
            (screen_y as u16, screen_x as u16, row as u16, column as u16);
        let cell = GRID + screen_y * 64 + screen_x * 2;
        let number = rom(self.memory, MAP_BANK, cell);
        let mut bank = rom(self.memory, MAP_BANK, cell + 1);
        if bank == 0x0C && self.prg_ram(CHANGED_SCREENS + usize::from(number)) != 0 {
            bank = 0x0D;
        }
        let screen = 0x8000 + u16::from(number) * 72;
        let bank = usize::from(bank);
        let mut metatile = u16::from(rom(
            self.memory,
            bank,
            screen + (row >> 1) * 8 + (column >> 1),
        ));
        if (rom(self.memory, bank, screen + 64 + (row >> 1)) << (column >> 1)) & 0x80 != 0 {
            metatile += 256;
        }
        let corner = (row & 1) * 2 + (column & 1);
        let block = rom(
            self.memory,
            MAP_BANK,
            self.fixed(self.tables.metatiles) + metatile * 4 + corner,
        );
        if block == 1 && self.chest_opened(row, screen_y, column, screen_x) {
            return Some(2);
        }
        Some(block)
    }

    /// `$D964`: whether the chest at this place of the map in play was opened.
    fn chest_opened(&self, row: u16, screen_y: u16, column: u16, screen_x: u16) -> bool {
        let map = self.memory.ram(MAP);
        let mut bits = self.prg_ram(CHESTS_OPENED + usize::from(map));
        let list = u16::from(rom(self.memory, CHEST_BANK, CHEST_LOW + u16::from(map)))
            | (u16::from(rom(self.memory, CHEST_BANK, CHEST_HIGH + u16::from(map))) << 8);
        for chest in 0..CHESTS {
            #[allow(clippy::cast_possible_truncation)] // 0..8.
            let at = list.wrapping_add(chest as u16 * CHEST_STRIDE);
            let place = [0u16, 1, 2, 3]
                .map(|k| u16::from(rom(self.memory, CHEST_BANK, at.wrapping_add(k))));
            if place == [row, screen_y, column, screen_x] {
                return bits & 0x80 != 0;
            }
            bits <<= 1;
        }
        false
    }
}

/// The palette the attribute table gives the tile at nametable address `address`.
fn attribute_palette(memory: &DecoderMemory<'_>, address: u16) -> u8 {
    let coarse_y = (address >> 5) & 31;
    let x = address & 31;
    let attribute =
        (memory.nametable)((address & 0x2C00) | 0x3C0 | ((coarse_y >> 2) << 3) | (x >> 2));
    let shift = ((coarse_y & 2) << 1) | (x & 2);
    (attribute >> shift) & 0x03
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
