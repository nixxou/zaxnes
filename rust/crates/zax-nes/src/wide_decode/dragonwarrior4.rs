//! Dragon Warrior IV (USA): the margins of every map, decoded from the game's own map data.
//!
//! The game draws the screen block by block (16 x 16 pixels, 2 x 2 tiles) around the player, on
//! a plane of two nametables side by side (vertical mirroring: 64 tiles across, 30 down). The
//! player is shown at the screen's block 8 across and 7 down; the camera is the player's block
//! (`$42`/`$43` on the overworld, `$44`/`$45` in a town) less those, plus the pixels of the step
//! still to go (`$3E`) against its direction (`$3D`: 0 up, 1 right, 2 down, 3 left). What a block
//! is, as the fixed bank's `$F147` gives it (`$41` bit 7: a town):
//!
//! * a town, a castle, a cave: the map is decoded in PRG-RAM at `$7800`, `$3F` blocks across and
//!   `$40` down, a byte a block (`$D3E6`): its tile number (bits 0-4) and its roof (bits 5-7).
//!   Outside, the map's border tile `$0520`, or `$058C` on a checker pattern when `$0550` bit 7 is
//!   set (`$D459`). A block under another roof than the player's (`$46`) shows the roof (tile
//!   `$20`) when the player is outside, black (`$21`) when the player is under a roof (`$D4F3`);
//!   a block of the border tile is shown as such while `$07BA` is 4.
//! * the overworld (`$D251`, bank `$0B`; the Japanese builds' map code is the same, $0D bytes
//!   back): world `$65`'s rows are runs, a byte the kind (bits 5-7)
//!   and the run less one (bits 0-4); `$E0`-`$E7` a run of kind 7, `$E8`-`$FF` one block of tile
//!   `$08`-`$1F`. The rows' pointers at bank `$0B` `$8000 + 2 * world`, 4 bytes a row. A block 3
//!   or more past the world's width or height (`$D2E3`, `$D2E6`, the fixed bank) is water (0).
//!   Water takes its shore from its four neighbours (`$D4B5`: tile `$20` + a bit each for the
//!   left, lower, right and upper neighbour that is not water, `$16` nor `$0A`); a story block
//!   (`$D523`: block `$C2`, `$2E` is kind 2 once `$62A1` bit 7 is set). Kind 1 of world 3 is drawn
//!   at random as tile `$18` or, one time in 40, `$19` (`$D490`, the game's random numbers): the
//!   decoder draws `$18`.
//!
//! A tile's four CHR tiles are at `$7600 + 4 * tile` in PRG-RAM, its palette at `$76C0 + tile`.
//!
//! The decoder checks itself against the PPU: a row of which too few columns show the map
//! (the title, the menus, the battles, the name screen) keeps empty margins. The game's windows
//! sit over the map in the centre; the margins show the map under them.

use std::sync::Mutex;

use super::{BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder, resolve_ring};

/// The decoder of one build: the overworlds' blocks, decoded once each.
pub struct DragonWarrior4 {
    worlds: Mutex<[Option<Vec<u8>>; WORLDS]>,
    /// The fixed bank's table of the worlds' widths (`$D2E3` in the USA build); their heights
    /// follow it, 3 bytes on.
    widths: u16,
}

/// The decoder of Dragon Warrior IV (USA).
pub static DRAGON_WARRIOR_4: DragonWarrior4 = DragonWarrior4 {
    worlds: Mutex::new([None, None, None, None]),
    widths: 0xD2E3,
};

/// The decoder of Dragon Quest IV (Japan), both revisions: the same map code, $0D bytes back.
pub static DRAGON_QUEST_4_JAPAN: DragonWarrior4 = DragonWarrior4 {
    worlds: Mutex::new([None, None, None, None]),
    widths: 0xD2D6,
};

/// CRC-32 of the USA build's data (PRG-ROM, iNES header excluded).
pub const SOURCE_CRC: u32 = 0x506E_259D;
/// Dragon Quest IV - Michibikareshi Monotachi (Japan).
pub const SOURCE_CRC_JAPAN: u32 = 0x2DD7_1ACB;
/// Its Rev 1.
pub const SOURCE_CRC_JAPAN_REV1: u32 = 0x0794_F2A5;

const WORLDS: usize = 4;
const MAP_BANK: usize = 0x0B;
const FIXED_BANK: usize = 0x0F;

const WORLD_X: u16 = 0x0042;
const WORLD_Y: u16 = 0x0043;
const TOWN_X: u16 = 0x0044;
const TOWN_Y: u16 = 0x0045;
const STEP_DIRECTION: u16 = 0x003D;
const STEP_LEFT: u16 = 0x003E;
const TOWN_WIDTH: u16 = 0x003F;
const TOWN_HEIGHT: u16 = 0x0040;
const MAP_KIND: u16 = 0x0041;
const ROOF: u16 = 0x0046;
const WORLD: u16 = 0x0065;
const BORDER: u16 = 0x0520;
const BORDER_FLAGS: u16 = 0x0550;
const BORDER_ALT: u16 = 0x058C;
const ROOF_MODE: u16 = 0x07BA;
const STORY_FLAG: u16 = 0x62A1;

const TOWN_MAP: usize = 0x1800;
const TILES: usize = 0x1600;
const PALETTES: usize = 0x16C0;

const TILE_ROOF: u8 = 0x20;
const TILE_DARK: u8 = 0x21;
const TILE_SHORE: u8 = 0x20;

/// A block, in pixels.
const BLOCK: i32 = 16;
/// How many of a row's 32 centre columns must show the map (the rest may be a window).
const CENTRE_MATCHES: usize = 6;

impl MarginDecoder for DragonWarrior4 {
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
        let town = memory.ram(MAP_KIND) & 0x80 != 0;
        let world = usize::from(memory.ram(WORLD));
        let Ok(mut worlds) = self.worlds.lock() else {
            return true;
        };
        if !town {
            if world >= WORLDS {
                return true;
            }
            if worlds[world].is_none() {
                worlds[world] = decode_world(memory, world, self.widths);
            }
        }
        let map = Map {
            memory,
            town,
            world: if town { None } else { worlds[world].as_deref() },
            world_number: world,
            widths: self.widths,
        };
        let (block_x, block_y) = if town {
            (memory.ram(TOWN_X), memory.ram(TOWN_Y))
        } else {
            (memory.ram(WORLD_X), memory.ram(WORLD_Y))
        };
        // The camera: the player's block less (8, 7), plus the step still to go.
        let step = i32::from(memory.ram(STEP_LEFT) & 0x0F);
        let (step_x, step_y) = match memory.ram(STEP_DIRECTION) & 0x03 {
            0 => (0, step),
            1 => (-step, 0),
            2 => (0, -step),
            _ => (step, 0),
        };
        let estimate_x = (i32::from(block_x) - 8) * 16 + step_x;
        let estimate_y = (i32::from(block_y) - 7) * 16 + step_y;
        // Snapped to the row's own scroll, within a block (the game draws its blocks anywhere on
        // the plane, a whole block from the map's): the picture's camera.
        let camera_x = resolve_ring(row.ring_x().rem_euclid(BLOCK), BLOCK, estimate_x);
        let fine_y = i32::from((row.v >> 12) & 7);
        let ring_top = i32::from(row.coarse_y()) * 8 + fine_y - row.line;
        let camera_y = resolve_ring(ring_top.rem_euclid(BLOCK), BLOCK, estimate_y);
        let first = (camera_x - i32::from(row.fine_x)).div_euclid(8);
        let tile_y = (camera_y + row.line - fine_y).div_euclid(8);
        // A column counts when both its tile and its palette (the attribute table's) are the
        // map's: a window's blank tiles alone, or a plain sea, do not make a row the map's.
        let matching = (0..32)
            .filter(|&column| {
                let address = nametable_address(*row, column);
                let (tile, palette) = map.tile(first + column, tile_y);
                (memory.nametable)(address) == tile
                    && attribute_palette(memory, address) == palette & 0x03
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

/// World `world`'s blocks, 256 x 256 (row first), as the game's run scan (`$D333`) gives them:
/// the kinds 0-7, or a tile `$08`-`$1F`; 0 (water) past its width and height.
fn decode_world(memory: &DecoderMemory<'_>, world: usize, widths: u16) -> Option<Vec<u8>> {
    let index = u16::try_from(world).ok()?;
    let width = rom(memory, FIXED_BANK, widths + index);
    let height = rom(memory, FIXED_BANK, widths + 3 + index);
    let rows = u16::from(rom(memory, MAP_BANK, 0x8000 + index * 2))
        | (u16::from(rom(memory, MAP_BANK, 0x8001 + index * 2)) << 8);
    let mut blocks = vec![0u8; 0x10000];
    for y in 0..=255u8 {
        if y.wrapping_sub(3) >= height {
            continue;
        }
        let entry = rows.wrapping_add(u16::from(y) * 4);
        let mut at = u16::from(rom(memory, MAP_BANK, entry))
            | (u16::from(rom(memory, MAP_BANK, entry.wrapping_add(1))) << 8);
        let mut x = 0usize;
        let mut guard = 0;
        while x < 256 && guard < 512 {
            let run = rom(memory, MAP_BANK, at);
            at = at.wrapping_add(1);
            guard += 1;
            let (value, count) = if run >= 0xE0 {
                let low = run & 0x1F;
                if low < 8 { (7, usize::from(low) + 1) } else { (low, 1) }
            } else {
                (run >> 5, usize::from(run & 0x1F) + 1)
            };
            for _ in 0..count {
                if x < 256 {
                    let column = u8::try_from(x).unwrap_or(0);
                    if column.wrapping_sub(3) < width {
                        blocks[usize::from(y) * 256 + x] = value;
                    }
                    x += 1;
                }
            }
        }
    }
    Some(blocks)
}

/// The map in play.
struct Map<'a, 'b> {
    memory: &'a DecoderMemory<'b>,
    town: bool,
    world: Option<&'a [u8]>,
    world_number: usize,
    widths: u16,
}

impl Map<'_, '_> {
    fn ram(&self, address: u16) -> u8 {
        self.memory.ram(address)
    }

    fn prg_ram(&self, offset: usize) -> u8 {
        self.memory.prg_ram.get(offset).copied().unwrap_or(0)
    }

    /// The CHR tile and palette at map tile `x`, `y` (the blocks' own coordinates, doubled).
    fn tile(&self, x: i32, y: i32) -> (u8, u8) {
        let block = if self.town {
            self.town_tile(x >> 1, y >> 1)
        } else {
            self.world_tile(x >> 1, y >> 1)
        };
        let corner = usize::from(x & 1 != 0) | (usize::from(y & 1 != 0) << 1);
        let tile = self.prg_ram(TILES + usize::from(block) * 4 + corner);
        let palette = self.prg_ram(PALETTES + usize::from(block)) & 3;
        (tile, palette)
    }

    /// `$D3E6` then `$D4F3`: a town's block, its roofs.
    fn town_tile(&self, x: i32, y: i32) -> u8 {
        #[allow(clippy::cast_sign_loss, clippy::cast_possible_truncation)] // The game's 8 bits.
        let (x, y) = (x as u8, y as u8);
        let width = self.ram(TOWN_WIDTH);
        let value = if x < width && y < self.ram(TOWN_HEIGHT) {
            self.prg_ram(TOWN_MAP + usize::from(y) * usize::from(width) + usize::from(x))
        } else {
            self.border(x, y)
        };
        let roof = self.ram(ROOF);
        if value & 0xE0 != roof
            && !(self.ram(ROOF_MODE) == 4 && value & 0x1F == self.ram(BORDER))
        {
            return if roof == 0 { TILE_ROOF } else { TILE_DARK };
        }
        value & 0x1F
    }

    /// `$D459`: outside a town's map.
    fn border(&self, x: u8, y: u8) -> u8 {
        if self.ram(BORDER_FLAGS) & 0x80 != 0 {
            let column = 1u8 << (x & 7);
            let pattern = [0x44u8, 0xEE, 0xEE, 0x44, 0x11, 0xBB, 0xBB, 0x11][usize::from(y & 7)];
            if column & pattern == 0 {
                return self.ram(BORDER_ALT);
            }
        }
        self.ram(BORDER)
    }

    /// `$D251`: an overworld block's kind, the story block included.
    fn world_kind(&self, x: i32, y: i32) -> u8 {
        #[allow(clippy::cast_sign_loss, clippy::cast_possible_truncation)] // The game's 8 bits.
        let (x, y) = (x as u8, y as u8);
        let Some(world) = self.world else {
            return 0;
        };
        let value = world
            .get(usize::from(y) * 256 + usize::from(x))
            .copied()
            .unwrap_or(0);
        if value == 0 && (x.wrapping_sub(3) >= self.width() || y.wrapping_sub(3) >= self.height())
        {
            return 0;
        }
        if x == 0xC2 && y == 0x2E && self.prg_ram(usize::from(STORY_FLAG - 0x6000)) & 0x80 != 0 {
            return 2;
        }
        value
    }

    fn width(&self) -> u8 {
        #[allow(clippy::cast_possible_truncation)] // 0..4.
        rom(self.memory, FIXED_BANK, self.widths + self.world_number as u16)
    }

    fn height(&self) -> u8 {
        #[allow(clippy::cast_possible_truncation)] // 0..4.
        rom(self.memory, FIXED_BANK, self.widths + 3 + self.world_number as u16)
    }

    /// `$D486`: the tile an overworld block is drawn with.
    fn world_tile(&self, x: i32, y: i32) -> u8 {
        let kind = self.world_kind(x, y);
        match kind {
            0 => {
                let mut shore = 0u8;
                for (dx, dy) in [(-1, 0), (0, 1), (1, 0), (0, -1)] {
                    let near = self.world_kind(x + dx, y + dy);
                    shore = (shore << 1) | u8::from(!matches!(near, 0 | 0x16 | 0x0A));
                }
                TILE_SHORE + shore
            }
            1 if self.world_number == 3 => 0x18,
            _ => kind,
        }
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
