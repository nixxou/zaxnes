//! Dragon Warrior III (USA) and Dragon Quest III (Japan, both revisions): the margins of every
//! map, from the game's own map data. The Japanese builds run the same map code at other places
//! of their fixed bank (`$ECB9` is their `$E200`, Rev 1 `$E20F`); their overworld row tables are
//! 4 bytes on (`$801C`, `$811C`, `$9A99`), the rest as here.
//!
//! The game draws its maps in cells of 16 x 16 pixels (2 x 2 tiles) on a plane of two
//! nametables side by side (64 x 30 tiles), the player's cell at the screen's column 8 and row 7.
//! A cell's metatile is what the fixed bank's `$ECB9` (towns `$EF3E`) gives:
//!
//! * the overworlds (`$2F` = 0 the upper world, 2 Alefgard), the player at `$2A`, `$2B`: a row of
//!   runs per map row, its address at bank 5 `$8018` + 2 y (`$8118` from y 128; Alefgard
//!   `$9A95`), each byte a kind (top 3 bits, 0-6) and a count less one (low 5 bits), `$E0`-`$E7`
//!   a run of kind 7, `$E8`-`$FF` one cell of the kind in the low 5 bits (`$EE19`); then the
//!   story's changes (`$EFDF`, `$F07A`, `$F0A0`, `$F0D0`: snow north and south, the rainbow
//!   drop's bridge, the risen shrine, the drained water, from the flags `$60B6` and `$60C5`);
//!   outside, water (the upper world) or the frame of Alefgard (`$F01E`); a water cell takes
//!   its shore from its four neighbours (`$DBB5`: left, down, right, up, metatile `$1F` + the
//!   bits);
//! * a town, castle or dungeon (`$2F` bit 0, the player at `$30`, `$31`): one byte per cell in
//!   PRG-RAM from `$7400`, `$88` cells a row, `$89` rows (`$EFB2`), outside the map's border
//!   metatile `$8A` or its checks (`$EF6D`); the top 3 bits of a cell are its area: a cell of
//!   another area than the player's (`$8C`) shows the roof `$20` (outside) or `$21` (inside),
//!   but in the areas from `$19` a cell whose kind is 7 (`$DB72`).
//!
//! A metatile's four tiles are the bytes at PRG-RAM `$7200` + 4 x the metatile (top left, top
//! right, bottom left, bottom right) and its palette the low two bits of the byte at `$7300` +
//! the metatile, as the game loads them for the map.
//!
//! The camera: the player's cell is set at the start of a step and the scroll (`$06D0` with
//! `$06D3` bit 0, `$06D1` of 240 lines) follows it, `$87` pixels behind it in the direction
//! `$0644`; the map's pixel at a plane pixel is that pixel less the scroll, plus the screen's top
//! left cell (the player's less 8 across and 7 down) less that lag.
//!
//! The decoder checks itself against the PPU: a row of which too few columns show the map (the
//! title, the menus over the whole row, the battle) keeps empty margins. The game's windows sit
//! over the map in the centre; the margins show the map under them.

use std::sync::Mutex;

use super::{BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// The decoder: the two overworlds' kinds, decoded once, and where the build has their rows.
pub struct DragonWarrior3 {
    worlds: Mutex<Option<[Vec<u8>; 2]>>,
    /// Bytes from the USA's row tables to this build's.
    rows_shift: u16,
}

/// The decoder of Dragon Warrior III (USA).
pub static DRAGON_WARRIOR_3: DragonWarrior3 = DragonWarrior3 {
    worlds: Mutex::new(None),
    rows_shift: 0,
};

/// The decoder of Dragon Quest III (Japan).
pub static DRAGON_QUEST_3_JAPAN: DragonWarrior3 = DragonWarrior3 {
    worlds: Mutex::new(None),
    rows_shift: 4,
};

/// The decoder of Dragon Quest III (Japan) (Rev 1).
pub static DRAGON_QUEST_3_JAPAN_REV1: DragonWarrior3 = DragonWarrior3 {
    worlds: Mutex::new(None),
    rows_shift: 4,
};

/// CRC-32 of the USA build's data (PRG-ROM, iNES header excluded).
pub const SOURCE_CRC: u32 = 0xA86A_5318;
/// CRC-32 of Dragon Quest III (Japan)'s data.
pub const JAPAN_CRC: u32 = 0xA49B_48B8;
/// CRC-32 of Dragon Quest III (Japan) (Rev 1)'s data.
pub const JAPAN_REV1_CRC: u32 = 0x8695_01CA;

const MAP_KIND: u16 = 0x002F;
const WORLD_X: u16 = 0x002A;
const WORLD_Y: u16 = 0x002B;
const TOWN_X: u16 = 0x0030;
const TOWN_Y: u16 = 0x0031;
const STEP: u16 = 0x0087;
const TOWN_WIDTH: u16 = 0x0088;
const TOWN_HEIGHT: u16 = 0x0089;
const BORDER: u16 = 0x008A;
const MAP_NUMBER: u16 = 0x008B;
const AREA: u16 = 0x008C;
const TOWN_KIND: u16 = 0x009A;
const FACING: u16 = 0x0644;
const SCROLL_X: u16 = 0x06D0;
const SCROLL_Y: u16 = 0x06D1;
const PPU_CTRL: u16 = 0x06D3;
const STORY: u16 = 0x60B6;
const STORY_WATER: u16 = 0x60C5;
const PROPERTIES: u16 = 0x6DE0;
const TILES: u16 = 0x7200;
const PALETTES: u16 = 0x7300;
const TOWN_MAP: u16 = 0x7400;

/// The overworlds' bank and their row tables.
const WORLD_BANK: usize = 5;
const UPPER_ROWS: u16 = 0x8018;
const UPPER_ROWS_SOUTH: u16 = 0x8118;
const ALEFGARD_ROWS: u16 = 0x9A95;

const WATER: u8 = 0;
const SHORE: u8 = 0x1F;
const ROOF_OUTSIDE: u8 = 0x20;
const ROOF_INSIDE: u8 = 0x21;
/// The areas from which a kind-7 cell shows through another area.
const SEE_THROUGH_TOWNS: u8 = 0x19;

/// The plane of two nametables: 512 pixels across, 240 down.
const PLANE_WIDTH: i32 = 512;
const PLANE_HEIGHT: i32 = 240;
/// How many of a row's 32 centre columns must show the map (the rest may be a window).
const CENTRE_MATCHES: usize = 6;

impl MarginDecoder for DragonWarrior3 {
    fn decode_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        if row.coarse_y() >= 30 || memory.prg_ram.len() < 0x2000 {
            return true;
        }
        let Ok(mut worlds) = self.worlds.lock() else {
            return true;
        };
        if worlds.is_none() {
            *worlds = decode_worlds(memory, self.rows_shift);
        }
        let map = Map {
            memory,
            worlds: worlds.as_ref(),
            town: memory.ram(MAP_KIND) & 1 != 0,
            alefgard: memory.ram(MAP_KIND) & 2 != 0,
        };
        let lag = i32::from(memory.ram(STEP));
        let lag = if lag < 16 { lag } else { 0 };
        let Some((mut x0, mut y)) = map.anchor(row, lag) else {
            return true;
        };
        let matches = |x0: i32, y: i32| {
            (0..32)
                .filter(|&column| {
                    (memory.nametable)(nametable_address(*row, column)) == map.tile(x0 + column, y).0
                })
                .count()
        };
        let mut matching = matches(x0, y);
        // A step moves the player's cell first (Rev 1 `$D633`), the step's lag still 0, then tests
        // the cell ahead (`$D75C`): an event there (a guard's message, some 40 frames, owner's movie
        // of 2026-12-30) runs with the picture still at the old cell, 16 pixels behind. The better
        // of the two anchors (a tie keeps the game's).
        if lag == 0 {
            if let Some((bx, by)) = map.anchor(row, 16) {
                let behind = matches(bx, by);
                if behind > matching {
                    (x0, y, matching) = (bx, by, behind);
                }
            }
        }
        if matching < CENTRE_MATCHES {
            return true;
        }
        for column in columns {
            let (tile, palette) = map.tile(x0 + column, y);
            out.push(DecodedTile {
                column,
                tile,
                palette,
            });
        }
        true
    }

    fn decodes_masked_column(&self) -> bool {
        true
    }
}

/// The overworlds' kinds as the run-length rows give them, 256 x 256 each (rows past a world's
/// table read as the game's index wraps them).
fn decode_worlds(memory: &DecoderMemory<'_>, shift: u16) -> Option<[Vec<u8>; 2]> {
    let upper = (0..256u16)
        .map(|y| {
            let table = if y >= 128 { UPPER_ROWS_SOUTH } else { UPPER_ROWS };
            table + shift + ((y * 2) & 0xFF)
        })
        .collect::<Vec<_>>();
    let alefgard = (0..256u16)
        .map(|y| ALEFGARD_ROWS + shift + ((y * 2) & 0xFF))
        .collect::<Vec<_>>();
    Some([decode_world(memory, &upper)?, decode_world(memory, &alefgard)?])
}

fn decode_world(memory: &DecoderMemory<'_>, rows: &[u16]) -> Option<Vec<u8>> {
    let mut kinds = Vec::with_capacity(65_536);
    for &entry in rows {
        let at = u16::from(bank_byte(memory, entry)?) | (u16::from(bank_byte(memory, entry + 1)?) << 8);
        let mut filled = 0usize;
        let mut offset = 0u16;
        while filled < 256 && offset < 0x400 {
            let run = bank_byte(memory, at.wrapping_add(offset))?;
            let (count, kind) = if run & 0xE0 != 0xE0 {
                (usize::from(run & 0x1F) + 1, run >> 5)
            } else if run & 0x1F < 8 {
                (usize::from(run & 0x1F) + 1, 7)
            } else {
                (1, run & 0x1F)
            };
            for _ in 0..count {
                if filled < 256 {
                    kinds.push(kind);
                    filled += 1;
                }
            }
            offset += 1;
        }
        kinds.resize(kinds.len() + (256 - filled), WATER);
    }
    Some(kinds)
}

/// A byte of the overworlds' bank at `$8000`-`$BFFF`.
fn bank_byte(memory: &DecoderMemory<'_>, address: u16) -> Option<u8> {
    let offset = WORLD_BANK * 0x4000 + usize::from(address & 0x3FFF);
    memory.prg_rom.get(offset).copied()
}

/// The map in play.
struct Map<'a, 'b> {
    memory: &'a DecoderMemory<'b>,
    worlds: Option<&'a [Vec<u8>; 2]>,
    town: bool,
    alefgard: bool,
}

impl Map<'_, '_> {
    fn ram(&self, address: u16) -> u8 {
        self.memory.ram(address)
    }

    fn prg(&self, address: u16) -> u8 {
        self.memory
            .prg_ram
            .get(usize::from(address.wrapping_sub(0x6000)))
            .copied()
            .unwrap_or(0)
    }

    /// The map tile column under the row's screen column 0 and the map tile row of the row,
    /// from the player's cell, the step's lag `lag` (pixels, `$87` below 16) and the scroll.
    fn anchor(&self, row: &BackgroundRow, lag: i32) -> Option<(i32, i32)> {
        let (cell_x, cell_y) = if self.town {
            (self.ram(TOWN_X), self.ram(TOWN_Y))
        } else {
            (self.ram(WORLD_X), self.ram(WORLD_Y))
        };
        let (dx, dy) = match self.ram(FACING) & 3 {
            0 => (0, -1),
            1 => (1, 0),
            2 => (0, 1),
            _ => (-1, 0),
        };
        // The map pixel at the screen's top left, as the RAM has it, and the scroll there.
        let base_x = 16 * (i32::from(cell_x) - 8) - dx * lag;
        let base_y = 16 * (i32::from(cell_y) - 7) - dy * lag;
        let scroll_x = i32::from(self.ram(SCROLL_X)) | (i32::from(self.ram(PPU_CTRL) & 1) << 8);
        let scroll_y = i32::from(self.ram(SCROLL_Y));
        // The row's screen column 0 on the plane, relative to that scroll.
        let plane_x = (i32::from(row.nametable_x()) << 8) | (i32::from(row.coarse_x()) << 3);
        let rel_x = (plane_x - scroll_x + PLANE_WIDTH / 2).rem_euclid(PLANE_WIDTH) - PLANE_WIDTH / 2;
        // The row's line on the plane, relative to the scroll, taken nearest to its screen line.
        let plane_y = i32::from(row.coarse_y()) << 3;
        let mut rel_y = (plane_y - scroll_y).rem_euclid(PLANE_HEIGHT);
        if rel_y - row.line > PLANE_HEIGHT / 2 {
            rel_y -= PLANE_HEIGHT;
        } else if row.line - rel_y > PLANE_HEIGHT / 2 {
            rel_y += PLANE_HEIGHT;
        }
        let x = base_x + rel_x;
        let y = base_y + rel_y;
        if x & 7 != 0 || y & 7 != 0 {
            return None;
        }
        Some((x >> 3, y >> 3))
    }

    /// The tile and palette at map tile `x`, `y`.
    fn tile(&self, x: i32, y: i32) -> (u8, u8) {
        let metatile = self.metatile(x >> 1, y >> 1);
        let corner = u8::from(x & 1 != 0) | (u8::from(y & 1 != 0) << 1);
        let tile = self.prg(TILES + u16::from((metatile << 2).wrapping_add(corner)));
        let palette = self.prg(PALETTES + u16::from(metatile)) & 3;
        (tile, palette)
    }

    /// The metatile drawn at cell `x`, `y` (`$DB72`).
    fn metatile(&self, x: i32, y: i32) -> u8 {
        if self.town {
            let cell = self.town_cell(x, y);
            let (area, kind) = (cell & 0xE0, cell & 0x1F);
            if area == self.ram(AREA) {
                return kind;
            }
            if self.ram(TOWN_KIND) >= SEE_THROUGH_TOWNS && self.prg(PROPERTIES + u16::from(kind)) & 0x0F == 7 {
                return kind;
            }
            return if self.ram(AREA) == 0 { ROOF_OUTSIDE } else { ROOF_INSIDE };
        }
        let cell = self.world_cell(x, y);
        if cell != WATER {
            return cell;
        }
        let mut shore = 0;
        for (nx, ny) in [(x - 1, y), (x, y + 1), (x + 1, y), (x, y - 1)] {
            let next = self.world_cell(nx, ny);
            let land = !(next == WATER || matches!(next, 0x1B | 0x1F | 0x17) || next >= 0x2F);
            shore = (shore << 1) | u8::from(land);
        }
        if shore == 0 {
            WATER
        } else {
            SHORE + shore
        }
    }

    /// A town's cell (`$EF56`): the map in PRG-RAM, the border outside.
    fn town_cell(&self, x: i32, y: i32) -> u8 {
        let width = i32::from(self.ram(TOWN_WIDTH));
        let height = i32::from(self.ram(TOWN_HEIGHT));
        if (0..width).contains(&x) && (0..height).contains(&y) {
            #[allow(clippy::cast_sign_loss, clippy::cast_possible_truncation)] // In the map.
            let offset = (width * y + x) as u16;
            return self.prg(TOWN_MAP.wrapping_add(offset));
        }
        // `$EF6D`: the game's x and y are bytes.
        let (bx, by) = (x & 0xFF, y & 0xFF);
        if self.ram(TOWN_KIND) < 9 {
            if self.ram(BORDER) == 0x19 {
                const CHECKS: [u8; 8] = [0x44, 0xEE, 0xEE, 0x44, 0x11, 0xBB, 0xBB, 0x11];
                #[allow(clippy::cast_sign_loss)] // Masked.
                if (1u8 << (bx & 7)) & CHECKS[(by & 7) as usize] == 0 {
                    return 0x1A;
                }
            } else if self.ram(MAP_NUMBER) == 0x0A && (0x15..0x80).contains(&by) {
                return 0x1C;
            }
        }
        self.ram(BORDER)
    }

    /// An overworld's cell (`$ECB9` for the cell as the centre of its three): its kind and the
    /// story's changes, or what lies outside.
    fn world_cell(&self, x: i32, y: i32) -> u8 {
        if self.alefgard {
            if !((3..0x8D).contains(&x) && (3..0x83).contains(&y)) {
                return alefgard_edge(x & 0xFF, y & 0xFF);
            }
        } else if !((4..0xFC).contains(&x) && (4..0xFC).contains(&y)) {
            return WATER;
        }
        let Some(worlds) = self.worlds else {
            return WATER;
        };
        let world = &worlds[usize::from(self.alefgard)];
        #[allow(clippy::cast_sign_loss)] // In the world.
        let kind = world.get((y * 256 + x) as usize).copied().unwrap_or(WATER);
        self.story(kind, x, y)
    }

    /// `$EFDF`, `$F07A`, `$F0A0`, `$F0D0`: the kinds the story changes.
    fn story(&self, kind: u8, x: i32, y: i32) -> u8 {
        let flags = self.prg(STORY);
        let mut kind = kind;
        if kind == 1 {
            if !self.alefgard && !(0x64..0xE6).contains(&y) {
                kind = 0x1E;
            }
        } else if self.alefgard
            && flags & 0x80 != 0
            && y == 0x3A
            && kind == WATER
            // The game tests the x after its three cells' decoding: the centre's + 1.
            && (0x52..0x55).contains(&(x + 1))
        {
            kind = 0x1B;
        }
        if flags & 0x08 != 0 && kind == WATER && (0x46..0x49).contains(&x) && (0x91..0x95).contains(&y) {
            kind = 1;
        }
        if flags & 0x04 != 0 && kind == 0x17 {
            kind = match y {
                0x39 => 6,
                0x3B => 0,
                0x3A if x == 0xA2 => 0x15,
                0x3A => 6,
                _ => kind,
            };
        }
        if self.prg(STORY_WATER) & 0x80 != 0 && matches!(kind, 0x08 | 0x09 | 0x0C | 0x0D) {
            kind = 1;
        }
        kind
    }
}

/// `$F01E`: Alefgard's frame and what lies past it.
fn alefgard_edge(x: i32, y: i32) -> u8 {
    const RIGHT: i32 = 0x9D;
    const BOTTOM: i32 = 0x85;
    if x == RIGHT {
        return match y {
            0 => 0x31,
            BOTTOM => 0x36,
            _ if y > BOTTOM => 0x1D,
            _ => 0x33,
        };
    }
    if x > RIGHT {
        return 0x1D;
    }
    if y == BOTTOM {
        return if x == 0 { 0x34 } else { 0x35 };
    }
    if y > BOTTOM {
        return 0x1D;
    }
    if x == 0 {
        return if y == 0 { 0x2F } else { 0x32 };
    }
    if y == 0 {
        return 0x30;
    }
    WATER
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
