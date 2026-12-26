//! Dragon Warrior (USA): the margins of every map, decoded from the game's own map data.
//!
//! The game draws the screen block by block (16 x 16 pixels, 2 x 2 tiles) around the player, the
//! player's block at nametable block `NTBlockX`, `NTBlockY` (`$4A`, `$4B`) of a plane of two
//! nametables side by side (32 x 15 blocks), the player at map block `CharXPos`, `CharYPos`
//! (`$3A`, `$3B`). A block's kind is what `GetBlockID` (PRG bank 0 `$AC17`) gives:
//!
//! * the overworld (map 1, 120 x 120): a row of runs, each byte a kind (high nibble) and a count
//!   less one (low nibble), the rows' addresses at `WrldMapPtrTbl` (`$A653`); a kind becomes a
//!   block through `WrldBlkConvTbl` (`$99E3`); water takes its shore from its four neighbours
//!   (`DoWtrConv`, `GenBlkConvTbl` `$99F0`); the rainbow bridge once made (`$CF` bit 3);
//! * the other maps: two blocks a byte (the even one high), the rows `(width + 1) / 2` bytes, the
//!   map's data at `$11`-`$12` in bank 0, 16 kinds in towns and 8 in dungeons through
//!   `GenBlkConvTbl` + the map type (`$16`); a chest taken or a door opened (`$601C`, `$600C`)
//!   becomes bricks, Gwaelin saved bricks, the hidden stairs a force field until found;
//! * outside the map, the map's boundary block (`$15`), the overworld's water with its shore.
//!
//! A block's 4 tiles and palette are its 5 bytes at `GFXTilesTbl` (the address at `$F5B3` of the
//! fixed bank). As the game draws it: in a dungeon (`$16` = `$20`) a block outside the light
//! (`$D0` blocks from the player) is black; in a town with covered areas (`$17`-`$18`) a covered
//! block shows small tiles while the player is outside (`$19` = 0), an uncovered one black while
//! the player is under cover.
//!
//! The decoder checks itself against the PPU: a row of which too few columns show the map
//! (the title, the name screen) keeps empty margins. The game's windows (menus, dialogs, the
//! battle) sit over the map in the centre; the margins show the map under them.

use std::sync::Mutex;

use super::{BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// The decoder (the USA build): the overworld's kinds, decoded once.
pub struct DragonWarrior {
    world: Mutex<Option<Vec<u8>>>,
}

/// The decoder of Dragon Warrior (USA).
pub static DRAGON_WARRIOR: DragonWarrior = DragonWarrior {
    world: Mutex::new(None),
};

/// CRC-32 of the USA build's data (PRG-ROM and CHR-ROM, iNES header excluded), PRG0.
pub const SOURCE_CRC: u32 = 0x3B3F_88F0;
/// Its Rev 1: the same map data and fixed bank.
pub const SOURCE_CRC_REV1: u32 = 0x2545_214C;

const MAP_DATA: u16 = 0x0011;
const MAP_WIDTH: u16 = 0x0013;
const MAP_HEIGHT: u16 = 0x0014;
const BOUNDARY: u16 = 0x0015;
const MAP_TYPE: u16 = 0x0016;
const COVER_DATA: u16 = 0x0017;
const COVER_STATUS: u16 = 0x0019;
const CHAR_X: u16 = 0x003A;
const CHAR_Y: u16 = 0x003B;
const MAP_NUMBER: u16 = 0x0045;
const NT_BLOCK_X: u16 = 0x004A;
const NT_BLOCK_Y: u16 = 0x004B;
const MOD_SPELLS: u16 = 0x00CF;
const LIGHT: u16 = 0x00D0;
const PLAYER_FLAGS: u16 = 0x00DF;
const DOORS: u16 = 0x600C;
const CHESTS: u16 = 0x601C;

const WORLD_ROWS: u16 = 0xA653;
const WORLD_CONVERT: u16 = 0x99E3;
const GENERAL_CONVERT: u16 = 0x99F0;
const GFX_POINTER: u16 = 0xF5B3;

const OVERWORLD: u8 = 1;
const WORLD_SIZE: i32 = 120;
const DUNGEON: u8 = 0x20;
/// `MAP_TANTCSTL_SL`: the maps from it on are dungeons (8 kinds).
const FIRST_DUNGEON_MAP: u8 = 0x0C;
const DRAGONLORD_CASTLE: u8 = 0x02;

const BLK_BRICK: u8 = 0x04;
const BLK_STAIR_DN: u8 = 0x05;
const BLK_BRIDGE: u8 = 0x0A;
const BLK_CHEST: u8 = 0x0C;
const BLK_FFIELD: u8 = 0x0D;
const BLK_DOOR: u8 = 0x11;
const BLK_SML_TILES: u8 = 0x15;
const BLK_BLANK: u8 = 0x16;
const BLK_PRINCESS: u8 = 0x17;
const KIND_WATER: u8 = 4;
const KIND_BRIDGE: u8 = 0x0B;

/// The plane of two nametables: 64 tiles across, 30 down.
const PLANE_COLUMNS: i32 = 64;
const PLANE_ROWS: i32 = 30;
/// How many of a row's 32 centre columns must show the map (the rest may be a window).
const CENTRE_MATCHES: usize = 6;

impl MarginDecoder for DragonWarrior {
    fn decode_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        let map_number = memory.ram(MAP_NUMBER);
        if map_number == 0 || memory.ram(MAP_WIDTH) == 0 {
            return true;
        }
        let Ok(mut world) = self.world.lock() else {
            return true;
        };
        if world.is_none() {
            *world = decode_world(memory);
        }
        let map = Map {
            memory,
            world: world.as_deref(),
        };
        let char_x = i32::from(memory.ram(CHAR_X));
        let char_y = i32::from(memory.ram(CHAR_Y));
        let block_x = i32::from(memory.ram(NT_BLOCK_X));
        let block_y = i32::from(memory.ram(NT_BLOCK_Y));
        // The row's tile row from the player's, and its left edge's tile column (screen column 0).
        let tile_row = (i32::from(row.coarse_y()) - block_y * 2 + PLANE_ROWS / 2)
            .rem_euclid(PLANE_ROWS)
            - PLANE_ROWS / 2;
        let plane = i32::from(row.nametable_x()) * 32 + i32::from(row.coarse_x());
        let left = (plane - block_x * 2 + PLANE_COLUMNS / 2).rem_euclid(PLANE_COLUMNS)
            - PLANE_COLUMNS / 2;
        // While the player steps, the player's block and the nametables' may be a block apart.
        let mut best = None;
        for (dx, dy) in [(0, 0), (-2, 0), (2, 0), (0, -2), (0, 2)] {
            let y = char_y * 2 + tile_row + dy;
            let x0 = char_x * 2 + left + dx;
            let matching = (0..32)
                .filter(|&column| {
                    (memory.nametable)(nametable_address(*row, column))
                        == map.tile(char_x, char_y, x0 + column, y).0
                })
                .count();
            if best.is_none_or(|(count, _, _)| matching > count) {
                best = Some((matching, x0, y));
            }
        }
        let Some((matching, x0, y)) = best else {
            return true;
        };
        if matching < CENTRE_MATCHES {
            return true;
        }
        for column in columns {
            let (tile, palette) = map.tile(char_x, char_y, x0 + column, y);
            out.push(DecodedTile {
                column,
                tile,
                palette,
            });
        }
        true
    }
}

/// The overworld's kinds, 120 x 120, row first.
fn decode_world(memory: &DecoderMemory<'_>) -> Option<Vec<u8>> {
    let mut kinds = Vec::with_capacity(14_400);
    for row in 0..120 {
        let mut at = word(memory, WORLD_ROWS + row * 2)?;
        let mut filled = 0;
        while filled < 120 {
            let run = byte(memory, at)?;
            for _ in 0..=(run & 0x0F) {
                if filled < 120 {
                    kinds.push(run >> 4);
                    filled += 1;
                }
            }
            at = at.wrapping_add(1);
        }
    }
    Some(kinds)
}

/// A byte as the game reads it while drawing a map: RAM, PRG-RAM, bank 0, the fixed bank 3.
fn byte(memory: &DecoderMemory<'_>, address: u16) -> Option<u8> {
    match address {
        0x0000..=0x07FF => Some(memory.ram(address)),
        0x6000..=0x7FFF => memory.prg_ram.get(usize::from(address - 0x6000)).copied(),
        0x8000..=0xBFFF => memory.prg_rom.get(usize::from(address - 0x8000)).copied(),
        0xC000..=0xFFFF => {
            let fixed = memory.prg_rom.len().checked_sub(0x4000)?;
            memory
                .prg_rom
                .get(fixed + usize::from(address - 0xC000))
                .copied()
        }
        _ => None,
    }
}

fn word(memory: &DecoderMemory<'_>, address: u16) -> Option<u16> {
    Some(u16::from(byte(memory, address)?) | (u16::from(byte(memory, address.wrapping_add(1))?) << 8))
}

/// The map in play.
struct Map<'a, 'b> {
    memory: &'a DecoderMemory<'b>,
    world: Option<&'a [u8]>,
}

impl Map<'_, '_> {
    fn ram(&self, address: u16) -> u8 {
        self.memory.ram(address)
    }

    /// The tile and palette at map tile `x`, `y` as the game draws it with the player at block
    /// `char_x`, `char_y`.
    fn tile(&self, char_x: i32, char_y: i32, x: i32, y: i32) -> (u8, u8) {
        let (block_x, block_y) = (x >> 1, y >> 1);
        let block = self.drawn_block(char_x, char_y, block_x, block_y).unwrap_or(BLK_BLANK);
        let gfx = word(self.memory, GFX_POINTER).unwrap_or(0);
        let at = gfx.wrapping_add(u16::from(block) * 5);
        let corner = u16::from(x & 1 != 0) | (u16::from(y & 1 != 0) << 1);
        let tile = byte(self.memory, at.wrapping_add(corner)).unwrap_or(0);
        let palette = byte(self.memory, at.wrapping_add(4)).unwrap_or(0) & 3;
        (tile, palette)
    }

    /// The block the game draws at map block `x`, `y`: the light of a dungeon, the cover of a
    /// town.
    fn drawn_block(&self, char_x: i32, char_y: i32, x: i32, y: i32) -> Option<u8> {
        let mut block = self.block(x, y)?;
        if self.ram(MAP_TYPE) == DUNGEON {
            let light = i32::from(self.ram(LIGHT));
            // The game measures in tiles from the centre, a block 2 of them.
            if (x - char_x).abs() * 2 > light || (y - char_y).abs() * 2 > light {
                block = BLK_BLANK;
            }
            return Some(block);
        }
        if let Some(covered) = self.covered(x, y) {
            let status = self.ram(COVER_STATUS) & 0x08;
            if (status ^ covered) & 0x08 != 0 {
                block = if status == 0 { BLK_SML_TILES } else { BLK_BLANK };
            }
        }
        Some(block)
    }

    fn width(&self) -> i32 {
        i32::from(self.ram(MAP_WIDTH))
    }

    fn height(&self) -> i32 {
        i32::from(self.ram(MAP_HEIGHT))
    }

    /// The offset of block `x`, `y` in a two-blocks-a-byte map.
    fn offset(&self, x: i32, y: i32) -> u16 {
        let row = (self.width() >> 1) + (self.width() & 1);
        #[allow(clippy::cast_sign_loss, clippy::cast_possible_truncation)] // In the map.
        let offset = (row * y + (x >> 1)) as u16;
        offset
    }

    /// Bit 3 of block `x`, `y`'s cover nibble, if the map has covered areas.
    fn covered(&self, x: i32, y: i32) -> Option<u8> {
        let data = word(self.memory, COVER_DATA)?;
        if data == 0 || x < 0 || y < 0 || x > self.width() || y > self.height() {
            return None;
        }
        let mut value = byte(self.memory, data.wrapping_add(self.offset(x, y)))?;
        if x & 1 == 0 {
            value >>= 4;
        }
        Some(value & 0x08)
    }

    fn world_kind(&self, x: i32, y: i32) -> Option<u8> {
        let world = self.world?;
        if !(0..WORLD_SIZE).contains(&x) || !(0..WORLD_SIZE).contains(&y) {
            return None;
        }
        world.get(usize::try_from(y * WORLD_SIZE + x).ok()?).copied()
    }

    fn water_or_bridge(&self, x: i32, y: i32) -> bool {
        self.world_kind(x, y)
            .is_some_and(|kind| kind == KIND_WATER || kind == KIND_BRIDGE)
    }

    fn convert(&self, index: u8) -> Option<u8> {
        byte(self.memory, GENERAL_CONVERT + u16::from(index))
    }

    /// `GetBlockID`.
    fn block(&self, x: i32, y: i32) -> Option<u8> {
        let overworld = self.ram(MAP_NUMBER) == OVERWORLD;
        if x < 0 || y < 0 || x > self.width() || y > self.height() {
            return self.out_of_bounds(x, y, overworld);
        }
        if overworld {
            if x == 0x40 && y == 0x31 && self.ram(MOD_SPELLS) & 0x08 != 0 {
                return Some(BLK_BRIDGE);
            }
            let kind = self.world_kind(x, y)?;
            if kind.wrapping_add(self.ram(MAP_TYPE)) == KIND_WATER {
                let mut index = 0;
                if x != WORLD_SIZE - 1 && self.world_kind(x + 1, y) != Some(KIND_WATER) {
                    index += 4;
                }
                if x != 0 && self.world_kind(x - 1, y) != Some(KIND_WATER) {
                    index += 2;
                }
                if y != 0 && !self.water_or_bridge(x, y - 1) {
                    index += 1;
                }
                if y != WORLD_SIZE - 1 && !self.water_or_bridge(x, y + 1) {
                    index += 8;
                }
                return self.convert(index);
            }
            return byte(self.memory, WORLD_CONVERT + u16::from(kind));
        }
        let data = word(self.memory, MAP_DATA)?;
        let mut value = byte(self.memory, data.wrapping_add(self.offset(x, y)))?;
        if x & 1 == 0 {
            value >>= 4;
        }
        let mask = if self.ram(MAP_NUMBER) < FIRST_DUNGEON_MAP { 0x0F } else { 0x07 };
        let block = self.convert((value & mask).wrapping_add(self.ram(MAP_TYPE)))?;
        Some(self.special(block, x, y))
    }

    /// The special blocks: Gwaelin, the hidden stairs, the chests taken, the doors opened.
    fn special(&self, block: u8, x: i32, y: i32) -> u8 {
        let taken = |table: u16| {
            (0..8u16).any(|entry| {
                byte(self.memory, table + entry * 2).is_some_and(|value| i32::from(value) == x)
                    && byte(self.memory, table + entry * 2 + 1)
                        .is_some_and(|value| i32::from(value) == y)
            })
        };
        match block {
            BLK_PRINCESS if self.ram(PLAYER_FLAGS) & 0x03 != 0 => BLK_BRICK,
            BLK_STAIR_DN
                if self.ram(MAP_NUMBER) == DRAGONLORD_CASTLE
                    && x == 0x0A
                    && y == 0x01
                    && self.ram(MOD_SPELLS) & 0x04 == 0 =>
            {
                BLK_FFIELD
            }
            BLK_CHEST if taken(CHESTS) => BLK_BRICK,
            BLK_DOOR if taken(DOORS) => BLK_BRICK,
            _ => block,
        }
    }

    /// `TrgtOutOfBounds`: the boundary block, the overworld's water given its shore.
    fn out_of_bounds(&self, x: i32, y: i32, overworld: bool) -> Option<u8> {
        if overworld {
            if (0..WORLD_SIZE).contains(&y) && (x == -1 || x == WORLD_SIZE) {
                let land = !self.water_or_bridge(if x == -1 { 0 } else { WORLD_SIZE - 1 }, y);
                return self.convert(if land { if x == -1 { 4 } else { 2 } } else { 0 });
            }
            if (0..WORLD_SIZE).contains(&x) && (y == -1 || y == WORLD_SIZE) {
                let land = !self.water_or_bridge(x, if y == -1 { 0 } else { WORLD_SIZE - 1 });
                return self.convert(if land { if y == -1 { 8 } else { 1 } } else { 0 });
            }
        }
        Some(self.ram(BOUNDARY))
    }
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
