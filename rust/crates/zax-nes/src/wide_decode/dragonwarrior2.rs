//! Dragon Warrior II (USA): the margins of every map, decoded from the game's own map data.
//!
//! The game draws the screen block by block (16 x 16 pixels, 2 x 2 tiles) around the player, on
//! a plane of two nametables side by side (64 tiles across, 30 down): the player's map block
//! (`$16`, `$17`) at the plane's block `$14`, `$15`, the player's place in pixels at `$2A:$2B`,
//! `$2C:$2D` (the screen's left edge 128 pixels before it, its top 112). Both block numbers move
//! together at a step's end, so a map pixel's place on the plane is the player's pixel less
//! 16 x (`$16` - `$14`) across and 16 x (`$17` - `$15`) down. A block, as the fixed bank's
//! `$DF89` gives it (`$1F`: 0 the overworld, 1 the towns and castles, 2 and 3 the caves and
//! towers; `$FF` the menus' screen):
//!
//! * the overworld (`$DFC9`): 256 x 256 blocks, each row a list of runs in bank 3 (the rows'
//!   pointers at the address `$DF81` holds), a byte a block (`$00`-`$1F`) or a kind (bits 5-7)
//!   and a count less one (bits 0-4) (`$E0C0`); the special places (Malroth's `$D0` at
//!   `$5E`-`$5F`, `$A4`-`$A5`; the watergate's `$CE` at `$44`, `$86`-`$88`; the cave to Rhone
//!   `$05F9` at `$73`, `$C5`; the sea cave's shoals `$05F8`); water (4) takes its shore from its
//!   four neighbours and a diagonal (`$E01F`, the tables at `$E08C`-`$E0BF`);
//! * a town or a dungeon (`$E169`): the map decoded in PRG-RAM at `$7800`, `$21` + 1 bytes a row,
//!   the block in bits 0-4 and its roof in bits 5-7 (`$E222`); a dungeon's byte is four blocks
//!   (2 x 2, the map's coordinates halved); a chest taken or a door opened (the lists at
//!   `$051A`, `$052A`) is block 0; Tuhn's watergate opened; Malroth's countdown (`$D0`);
//! * past a map's width `$21` or height `$22`: its border block `$20`.
//!
//! As the game draws a block (`$EAFC`): under another roof than the player's (`$1D`), it shows
//! dark (`$24`) while the player is under a roof, the roof (`$20`) while the player is outside
//! (but a dungeon's blocks 8-11). Its four tiles and palette are 5 bytes at bank 2's table of the
//! map type (`$DEBD`), with the game's 8-bit index (`$DF4A`).
//!
//! Dragon Quest II (Japan), UNROM: the same engine, moved (the fixed bank 7), without PRG-RAM: a
//! town's or a dungeon's map is read from bank 2 at the pointer `$23:$24` (`$DFC8`), a dungeon's
//! block in bits 5-7 (times 4); its roofs are runs at `$25:$26` (`$E046`): a row's runs end with
//! bit 7 set, each covers `(byte & mask) + 1` blocks (mask `$3F` in a town, `$0F` in a dungeon),
//! the roof the bits above the mask (bits 6 or 4-6).
//!
//! The decoder checks itself against the PPU: a row of which too few columns show the map
//! (the title, the menus' screen, the battles, the name screen) keeps empty margins. The game's
//! windows sit over the map in the centre; the margins show the map under them.

use std::sync::Mutex;

use super::{BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// The decoder: the build's places, the overworld's blocks, decoded once.
pub struct DragonWarrior2 {
    layout: Layout,
    world: Mutex<Option<Vec<u8>>>,
}

/// The places of a build.
struct Layout {
    /// The fixed bank at `$C000`.
    fixed_bank: usize,
    /// The PRG-ROM's size.
    prg_size: usize,
    /// The word that holds the address of the overworld rows' pointers (bank 3).
    world_rows: u16,
    /// The block tables' pointers, by map type (bank 2).
    block_tables: u16,
    /// The shore tables: the neighbours' mask to a shore, its diagonal across and down, its block.
    shore_index: u16,
    shore_dx: u16,
    shore_dy: u16,
    shore_tile: u16,
    /// The Japanese map storage: in bank 2 (`$23:$24`, the roofs' runs at `$25:$26`), not
    /// PRG-RAM.
    rom_maps: bool,
}

/// The decoder of Dragon Warrior II (USA).
pub static DRAGON_WARRIOR_2: DragonWarrior2 = DragonWarrior2 {
    layout: Layout {
        fixed_bank: 15,
        prg_size: 0x40000,
        world_rows: 0xDF81,
        block_tables: 0xDEBD,
        shore_index: 0xE08C,
        shore_dx: 0xE09C,
        shore_dy: 0xE0A4,
        shore_tile: 0xE0AC,
        rom_maps: false,
    },
    world: Mutex::new(None),
};

/// The decoder of Dragon Quest II (Japan).
pub static DRAGON_QUEST_2_JAPAN: DragonWarrior2 = DragonWarrior2 {
    layout: Layout {
        fixed_bank: 7,
        prg_size: 0x20000,
        world_rows: 0xDD9B,
        block_tables: 0xDC6F,
        shore_index: 0xDEA0,
        shore_dx: 0xDEB0,
        shore_dy: 0xDEB8,
        shore_tile: 0xDEC0,
        rom_maps: true,
    },
    world: Mutex::new(None),
};

/// CRC-32 of the USA build's data (PRG-ROM, iNES header excluded).
pub const SOURCE_CRC: u32 = 0x8C5A_784E;
/// CRC-32 of the Japanese build's data.
pub const SOURCE_CRC_JAPAN: u32 = 0x4834_9B0B;

const WORLD_BANK: usize = 3;
const BLOCK_BANK: usize = 2;

const MAP_X: u16 = 0x0016;
const MAP_Y: u16 = 0x0017;
const PLANE_X: u16 = 0x0014;
const PLANE_Y: u16 = 0x0015;
const PLAYER_ROOF: u16 = 0x001D;
const MAP_TYPE: u16 = 0x001F;
const BORDER: u16 = 0x0020;
const WIDTH: u16 = 0x0021;
const HEIGHT: u16 = 0x0022;
const ROOFS: u16 = 0x0025;
const ROOFS_HIGH: u16 = 0x0026;
const MAP_POINTER: u16 = 0x0023;
const PIXEL_X: u16 = 0x002A;
const PIXEL_Y: u16 = 0x002C;
const MAP_NUMBER: u16 = 0x0031;
const WATERGATE: u16 = 0x00CE;
const MALROTH: u16 = 0x00D0;
const BATTLE: u16 = 0x008E;
const CHESTS: u16 = 0x051A;
const DOORS: u16 = 0x052A;
const SHOALS: u16 = 0x05F8;
const RHONE_CAVE: u16 = 0x05F9;

const NEAR_DX: [u8; 4] = [0x00, 0x01, 0x00, 0xFF];
const NEAR_DY: [u8; 4] = [0xFF, 0x00, 0x01, 0x00];

const TOWN_MAP: usize = 0x1800;
const TUHN_WATERGATE: u8 = 0x12;
const WATER: u8 = 4;
const CHEST: u8 = 0x14;
const ROOF_TILE: u8 = 0x20;
const DARK_TILE: u8 = 0x24;

/// The screen's left edge and top before the player's pixel.
const SCREEN_X: i32 = 128;
const SCREEN_Y: i32 = 112;
/// The plane: 512 pixels across, 240 down.
const PLANE_WIDTH: i32 = 512;
const PLANE_HEIGHT: i32 = 240;
/// How many of a row's 32 centre columns must show the map (the rest may be a window).
const CENTRE_MATCHES: usize = 6;

impl MarginDecoder for DragonWarrior2 {
    fn decode_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        let layout = &self.layout;
        if (!layout.rom_maps && memory.prg_ram.len() < 0x2000) || memory.prg_rom.len() < layout.prg_size
        {
            return true;
        }
        let map_type = memory.ram(MAP_TYPE);
        if map_type > 3 || memory.ram(MAP_NUMBER) == 0 || memory.ram(BATTLE) != 0 {
            return true;
        }
        let Ok(mut world) = self.world.lock() else {
            return true;
        };
        if map_type == 0 && world.is_none() {
            *world = Some(decode_world(memory, layout));
        }
        let map = Map {
            memory,
            layout,
            world: world.as_deref(),
            map_type,
        };
        // The camera of this row: the player's pixel less the screen's offset, the plane's place
        // of map pixel p being p - 16 x (block - plane block); resolved to the row's own scroll.
        let pixel_x = i32::from(memory.ram(PIXEL_X)) | (i32::from(memory.ram(PIXEL_X + 1)) << 8);
        let pixel_y = i32::from(memory.ram(PIXEL_Y)) | (i32::from(memory.ram(PIXEL_Y + 1)) << 8);
        let offset_x = 16 * (i32::from(memory.ram(MAP_X)) - i32::from(memory.ram(PLANE_X)));
        let offset_y = 16 * (i32::from(memory.ram(MAP_Y)) - i32::from(memory.ram(PLANE_Y)));
        let estimate_x = pixel_x - SCREEN_X;
        let estimate_y = pixel_y - SCREEN_Y;
        let camera_x = estimate_x
            + (row.ring_x() + offset_x - estimate_x + PLANE_WIDTH / 2).rem_euclid(PLANE_WIDTH)
            - PLANE_WIDTH / 2;
        let fine_y = i32::from((row.v >> 12) & 7);
        let ring_top = i32::from(row.coarse_y()) * 8 + fine_y - row.line;
        let camera_y = estimate_y
            + (ring_top + offset_y - estimate_y + PLANE_HEIGHT / 2).rem_euclid(PLANE_HEIGHT)
            - PLANE_HEIGHT / 2;
        let first = (camera_x - i32::from(row.fine_x)).div_euclid(8);
        let tile_y = (camera_y + row.line - fine_y).div_euclid(8);
        // A column counts when both its tile and its palette (the attribute table's) are the
        // map's: a window's blank tiles alone do not make a row the map's.
        let matching = (0..32)
            .filter(|&column| {
                let address = nametable_address(*row, column);
                let (tile, palette) = map.tile(first + column, tile_y);
                (memory.nametable)(address) == tile
                    && attribute_palette(memory, address) == palette
            })
            .count();
        if matching < CENTRE_MATCHES {
            return true;
        }
        for column in columns {
            let (tile, palette) = map.tile(first + column, tile_y);
            out.push(DecodedTile {
                column,
                tile,
                palette,
            });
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

fn fixed(memory: &DecoderMemory<'_>, layout: &Layout, address: u16) -> u8 {
    rom(memory, layout.fixed_bank, address)
}

/// The overworld's blocks, 256 x 256 (row first), as the game's run scan (`$E0C0`) gives them
/// (every row's runs make 256 blocks, so the scan from either end, as the game does for x past
/// `$80`, gives the same).
fn decode_world(memory: &DecoderMemory<'_>, layout: &Layout) -> Vec<u8> {
    let rows = layout.world_rows;
    let table =
        u16::from(fixed(memory, layout, rows)) | (u16::from(fixed(memory, layout, rows + 1)) << 8);
    let mut blocks = vec![0u8; 0x10000];
    for y in 0..256u16 {
        let entry = table.wrapping_add(y * 2);
        let mut at = u16::from(rom(memory, WORLD_BANK, entry))
            | (u16::from(rom(memory, WORLD_BANK, entry.wrapping_add(1))) << 8);
        let mut x = 0usize;
        let mut guard = 0;
        while x < 256 && guard < 256 {
            let run = rom(memory, WORLD_BANK, at);
            at = at.wrapping_add(1);
            guard += 1;
            let (value, count) = if run & 0xE0 == 0 {
                (run & 0x1F, 1)
            } else {
                (run >> 5, usize::from(run & 0x1F) + 1)
            };
            for _ in 0..count {
                if x < 256 {
                    blocks[usize::from(y) * 256 + x] = value;
                    x += 1;
                }
            }
        }
    }
    blocks
}

/// The map in play.
struct Map<'a, 'b> {
    memory: &'a DecoderMemory<'b>,
    layout: &'a Layout,
    world: Option<&'a [u8]>,
    map_type: u8,
}

impl Map<'_, '_> {
    fn ram(&self, address: u16) -> u8 {
        self.memory.ram(address)
    }

    fn prg_ram(&self, offset: usize) -> u8 {
        self.memory.prg_ram.get(offset).copied().unwrap_or(0)
    }

    fn fixed(&self, address: u16) -> u8 {
        fixed(self.memory, self.layout, address)
    }

    /// The Japanese build's map pointer (`$23:$24`, or the roofs' `$25:$26`), a bank 2 address.
    fn pointer(&self, at: u16) -> u16 {
        u16::from(self.ram(at)) | (u16::from(self.ram(at + 1)) << 8)
    }

    /// The CHR tile and palette at map tile `x`, `y` (the blocks' own coordinates, doubled).
    fn tile(&self, x: i32, y: i32) -> (u8, u8) {
        let block = self.drawn(x >> 1, y >> 1);
        let corner = u16::from(x & 1 != 0) | (u16::from(y & 1 != 0) << 1);
        let at = self.block_tiles(block);
        let tile = rom(self.memory, BLOCK_BANK, at.wrapping_add(corner));
        let palette = rom(self.memory, BLOCK_BANK, at.wrapping_add(4)) & 3;
        (tile, palette)
    }

    /// `$DF4A`: a block's 5 bytes in bank 2, the game's 8-bit sums kept.
    fn block_tiles(&self, block: u8) -> u16 {
        let index = u16::from(self.map_type) * 2;
        let low = self.fixed(self.layout.block_tables + index);
        let high = self.fixed(self.layout.block_tables + index + 1);
        let a1 = block << 1;
        let a2 = a1 << 1;
        let carry2 = u16::from(a1 >> 7);
        let sum3 = u16::from(a2) + u16::from(block) + carry2;
        let sum4 = (sum3 & 0xFF) + u16::from(low) + (sum3 >> 8);
        (sum4 & 0xFF) | ((u16::from(high) + (sum4 >> 8)) & 0xFF) << 8
    }

    /// `$EAFC`: the block drawn at map block `x`, `y`, its roof against the player's.
    fn drawn(&self, x: i32, y: i32) -> u8 {
        #[allow(clippy::cast_sign_loss, clippy::cast_possible_truncation)] // The game's 8 bits.
        let (x, y) = (x as u8, y as u8);
        let (mut block, (bx, by)) = self.block(x, y);
        let roof = self.roof(bx, by);
        let player = self.ram(PLAYER_ROOF);
        if player != roof && block < 0x28 {
            if player != 0 {
                block = DARK_TILE;
            } else if self.map_type == 1 || !(0x08..0x0C).contains(&block) {
                block = ROOF_TILE;
            }
        }
        block
    }

    /// `$DF89`: a block, and the coordinates its map byte is at (halved in a dungeon).
    fn block(&self, x: u8, y: u8) -> (u8, (u8, u8)) {
        if self.map_type >= 2 {
            let (bx, by) = (x >> 1, y >> 1);
            let value = self.map_block(bx, by);
            (value | ((y & 1) << 1) | (x & 1), (bx, by))
        } else {
            (self.map_block(x, y), (x, y))
        }
    }

    /// `$DFA7`.
    fn map_block(&self, x: u8, y: u8) -> u8 {
        if self.ram(WIDTH) < x || self.ram(HEIGHT) < y {
            return self.ram(BORDER);
        }
        if self.map_type == 0 {
            self.world_block(x, y)
        } else {
            self.town_block(x, y)
        }
    }

    /// `$E222`: the roof of the map byte at `x`, `y`.
    fn roof(&self, x: u8, y: u8) -> u8 {
        if self.ram(ROOFS) | self.ram(ROOFS_HIGH) == 0
            || self.ram(WIDTH) < x
            || self.ram(HEIGHT) < y
        {
            return 0;
        }
        if self.layout.rom_maps {
            return self.roof_run(x, y);
        }
        self.town_byte(x, y) >> 5
    }

    /// The Japanese build's `$E046`: the roof runs of row `y` (bank 2 at `$25:$26`).
    fn roof_run(&self, x: u8, y: u8) -> u8 {
        let base = self.pointer(ROOFS);
        let byte = |at: u8| rom(self.memory, BLOCK_BANK, base.wrapping_add(u16::from(at)));
        let mask: u8 = if self.map_type < 2 { 0x3F } else { 0x0F };
        let mut at: u8 = 0xFF;
        for _ in 0..y {
            for _ in 0..256 {
                at = at.wrapping_add(1);
                if byte(at) & 0x80 != 0 {
                    break;
                }
            }
        }
        let mut end: u8 = 0xFF;
        let mut value = 0;
        for _ in 0..256 {
            at = at.wrapping_add(1);
            let run = byte(at);
            end = end.wrapping_add((run & mask) + 1);
            if end >= x {
                value = run & 0x7F;
                break;
            }
            if run & 0x80 != 0 {
                break;
            }
        }
        value >> mask.count_ones()
    }

    fn town_byte(&self, x: u8, y: u8) -> u8 {
        let row = usize::from(self.ram(WIDTH)) + 1;
        let offset = (usize::from(y) * row + usize::from(x)) & 0xFFFF;
        if self.layout.rom_maps {
            #[allow(clippy::cast_possible_truncation)] // The game's 16 bits.
            let at = self.pointer(MAP_POINTER).wrapping_add(offset as u16);
            return rom(self.memory, BLOCK_BANK, at);
        }
        self.prg_ram(TOWN_MAP + offset)
    }

    /// `$E169`: a town's or a dungeon's block.
    fn town_block(&self, x: u8, y: u8) -> u8 {
        let malroth = self.ram(MALROTH);
        if malroth != 0 && malroth & 0x80 == 0 {
            return 0x17;
        }
        if self.ram(MAP_NUMBER) == TUHN_WATERGATE
            && self.ram(WATERGATE) != 0
            && y == 5
            && (x == 2 || x == 3)
        {
            return WATER;
        }
        let byte = self.town_byte(x, y);
        let value = match (self.map_type >= 2, self.layout.rom_maps) {
            (false, _) => byte & 0x1F,
            (true, false) => (byte & 0x1F) << 2,
            (true, true) => (byte & 0xE0) >> 3,
        };
        let listed = |list: u16| {
            (0..8u16).any(|entry| {
                self.ram(list + entry * 2) == x && self.ram(list + entry * 2 + 1) == y
            })
        };
        if value == CHEST && listed(CHESTS) {
            return 0;
        }
        if (0x18..=0x1A).contains(&value) && listed(DOORS) {
            return 0;
        }
        value
    }

    /// `$E0C0` without its scan: the overworld's raw block, the shoals' rule for the block at
    /// `cx`, `cy` (the game keeps the asked block's place while it looks at the neighbours).
    fn world_raw(&self, x: u8, y: u8, cx: u8, cy: u8) -> u8 {
        let value = self
            .world
            .and_then(|world| world.get(usize::from(y) * 256 + usize::from(x)).copied())
            .unwrap_or(0);
        if self.ram(SHOALS) != 0
            && (0xB2..0xB9).contains(&cx)
            && (0xA3..0xAC).contains(&cy)
            && value >= 0x13
        {
            return WATER;
        }
        value
    }

    /// `$DFC9`: an overworld block, its special places and the shores.
    fn world_block(&self, x: u8, y: u8) -> u8 {
        if self.ram(MALROTH) != 0 && (0x5E..0x60).contains(&x) && (0xA4..0xA6).contains(&y) {
            return 2;
        }
        if self.ram(WATERGATE) != 0 && x == 0x44 && (0x86..0x89).contains(&y) {
            return WATER;
        }
        if self.ram(RHONE_CAVE) == 0 && x == 0x73 && y == 0xC5 {
            return 5;
        }
        let value = self.world_raw(x, y, x, y);
        if value != WATER {
            return value;
        }
        let mut mask = 0usize;
        for (bit, (&dx, &dy)) in NEAR_DX.iter().zip(NEAR_DY.iter()).enumerate() {
            let near = self.world_raw(x.wrapping_add(dx), y.wrapping_add(dy), x, y);
            if !matches!(near, 4 | 9 | 0x0D) {
                mask |= 1 << bit;
            }
        }
        #[allow(clippy::cast_possible_truncation)] // 0..16.
        let shore = self.fixed(self.layout.shore_index + mask as u16);
        if shore & 0x80 != 0 {
            return WATER;
        }
        if shore >= 0x15 {
            return shore;
        }
        let dx = self.fixed(self.layout.shore_dx + u16::from(shore));
        let dy = self.fixed(self.layout.shore_dy + u16::from(shore));
        if self.world_raw(x.wrapping_add(dx), y.wrapping_add(dy), x, y) != WATER {
            return WATER;
        }
        self.fixed(self.layout.shore_tile + u16::from(shore))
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
