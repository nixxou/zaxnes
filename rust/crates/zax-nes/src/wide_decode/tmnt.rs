//! Teenage Mutant Ninja Turtles (USA): the margins of the overworld and of the side views,
//! drawn by the game's own column routines.
//!
//! The game keeps its nametables mirrored horizontally (MMC1 control `$1F`): one 256-pixel ring
//! across, two screens down for its vertical scrolling. Each time its camera (`$50:$4F` across,
//! `$52:$51` down) crosses an 8-pixel column it draws one column of the level into the queue
//! `$0300` (`$22` its end) that the NMI sends (`$C26C`):
//!
//! - in a side view (`$5C` not 0), fixed bank `$D82A`-`$D8CC`: the column's 6 blocks of 32
//!   pixels below the camera's y. The area's map (`$49`: its width in screens at `+0`, the grid
//!   of screen ids from `+2`, `$54` screens down) gives the screen, `$60` + 48 x its id its 8 x 6
//!   blocks, bank 3's `$4D` table a block's colours and `$4B` its 16 tiles (`$D8CF`-`$D97D`);
//! - on the overworld (`$5C` 0), `$DB1F`-`$DB6E`: 15 blocks of 16 pixels, screens of 8 x 8
//!   blocks at `$60` + 64 x id, bank 4's tables (`$DB71`-`$DC17`).
//!
//! The colours of a 32-pixel column are merged into the RAM copy `$05C0` of the attribute bytes
//! as each 16-pixel half is drawn, and written with the half at a 16-pixel boundary.
//!
//! The decoder runs those routines in a sandbox (a copy of the console RAM and the PRG-ROM,
//! MMC1-banked) for each 32-pixel group of margin columns, its four 8-pixel columns one after
//! the other as the game calls them for a column at that x with the camera's y, and reads the PPU
//! writes queued: the tiles and the attribute bytes the game would put in the nametables. A row
//! keeps its margins only when the decoded columns at the screen's two edges are what the
//! nametables show (title, map, information screen, status bar and transitions keep empty
//! margins), and nothing is drawn past the area's first or last screen.
use std::collections::HashMap;
use std::sync::Mutex;

use super::{
    resolve_ring, BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder, MaskingSprites,
};
use crate::cpu::{Cpu6502, CpuBus};

/// The decoder of one build: the places of its two column routines.
pub struct Tmnt {
    side: u16,
    overworld: u16,
}

/// The USA build.
pub const USA: Tmnt = Tmnt {
    side: 0xD82A,
    overworld: 0xDB1F,
};
/// The European builds (Europe, its Virtual Console, Italy): the same routines and tables, the
/// fixed bank's code from `$C460` moved by 29 bytes.
pub const EUROPE: Tmnt = Tmnt {
    side: 0xD847,
    overworld: 0xDB3C,
};

/// Gekikame Ninja Den (Japan, and its Virtual Console): the same routines and tables, the fixed
/// bank's code from `$CA40` moved by 31 bytes.
pub const JAPAN: Tmnt = Tmnt {
    side: 0xD849,
    overworld: 0xDB3E,
};

/// CRC-32 of the USA build's data (iNES header excluded).
pub const SOURCE_CRC: u32 = 0xEE92_1D8E;
/// The same of the European builds: Europe, Europe (Virtual Console), Italy.
pub const EUROPE_CRCS: [u32; 3] = [0x00AD_1189, 0x8010_7F84, 0x6F27_300B];
/// The same of the Japanese builds: Gekikame Ninja Den, its Virtual Console.
pub const JAPAN_CRCS: [u32; 2] = [0x64A0_2715, 0xAAE9_E72F];

const CAMERA_X: u16 = 0x004F;
const CAMERA_X_PAGE: u16 = 0x0050;
const CAMERA_Y: u16 = 0x0051;
const CAMERA_Y_PAGE: u16 = 0x0052;
const LEVEL_MAP: u16 = 0x0049;
const SIDE_VIEW: u16 = 0x005C;
const COLUMN_X: u16 = 0x0008;
const COLUMN_PAGE: u16 = 0x0009;
const QUEUE: u16 = 0x0300;
const QUEUE_END: u16 = 0x0022;
const SECOND_QUEUE: u16 = 0x0360;
const SECOND_QUEUE_END: u16 = 0x0023;
const TILE_COUNT: u16 = 0x0071;

/// The bank at `$8000` while the camera code runs (it switches back to it).
const PLAY_BANK: usize = 1;
/// How many of the edge columns checked must match the nametables (of 6 each side).
const EDGE_COLUMNS: i32 = 6;
const EDGE_MATCHES: usize = 5;
/// Edge columns that are not the row's blank tile for its check to rest on them.
const SOLID_MIN: usize = 3;
/// The tile of the sprites hiding the right edge's column.
const MASK_TILE: u8 = 0x0F;
/// The centre's first columns redrawn (`Tmnt::redrawn_left_columns`): the masked one and the
/// three beside it, a 32-pixel cell of attribute bytes.
const REDRAWN_LEFT: i32 = 4;

/// One group of four drawn columns: their tiles on the 60 rows of the two screens down, and the
/// group's attribute bytes on the 16 rows of 32-pixel cells.
#[derive(Clone, Copy)]
struct Group {
    tiles: [[Option<u8>; 60]; 4],
    attributes: [Option<u8>; 16],
}

/// The groups drawn for one area and camera row.
struct Groups {
    key: [u8; 12],
    groups: HashMap<i32, Option<Group>>,
}

static GROUPS: Mutex<Option<Groups>> = Mutex::new(None);

impl MarginDecoder for Tmnt {
    fn decode_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        let coarse_y = usize::from(row.coarse_y());
        if coarse_y >= 30 {
            return true;
        }
        let plane_row = usize::from(row.nametable_y()) * 30 + coarse_y;
        let camera_x =
            (i32::from(memory.ram(CAMERA_X_PAGE)) << 8) | i32::from(memory.ram(CAMERA_X));
        let left = resolve_ring(i32::from(row.coarse_x()), 32, camera_x >> 3);
        let Ok(mut cache) = GROUPS.lock() else {
            return true;
        };
        let key = [
            memory.ram(LEVEL_MAP),
            memory.ram(LEVEL_MAP + 1),
            memory.ram(0x004B),
            memory.ram(0x004C),
            memory.ram(0x004D),
            memory.ram(0x004E),
            memory.ram(0x0060),
            memory.ram(0x0061),
            memory.ram(SIDE_VIEW),
            memory.ram(CAMERA_Y) & 0xF8,
            memory.ram(CAMERA_Y_PAGE),
            memory.ram(0x0606),
        ];
        if cache.as_ref().is_none_or(|c| c.key != key) {
            *cache = Some(Groups {
                key,
                groups: HashMap::new(),
            });
        }
        let Some(cache) = cache.as_mut() else {
            return true;
        };
        let mut tile_at = |world: i32| -> Option<(u8, u8)> {
            let group = *cache
                .groups
                .entry(world >> 2)
                .or_insert_with(|| draw_group(memory, world >> 2, self.entry(memory)));
            let group = group?;
            let column = usize::try_from(world & 3).ok()?;
            let tile = group.tiles[column][plane_row]?;
            let attribute = group.attributes[usize::from(row.nametable_y()) * 8 + coarse_y / 4]?;
            let shift = ((coarse_y & 2) << 1) | (column & 2);
            Some((tile, (attribute >> shift) & 3))
        };
        // The self-check: the columns at the screen's two edges as the nametables show them, tile
        // and palette both (the attribute's two bits of the column's quarter).
        let edges: Vec<i32> = (1..=EDGE_COLUMNS).chain(31 - EDGE_COLUMNS..31).collect();
        let decoded: Vec<Option<(u8, u8)>> = edges.iter().map(|&c| tile_at(left + c)).collect();
        let shown = |column: i32| -> (u8, u8) {
            let tile = (memory.nametable)(nametable_address(*row, column));
            let attribute = (memory.nametable)(attribute_address(*row, column));
            let plane = (i32::from(row.coarse_x()) + column).rem_euclid(32);
            let shift = ((coarse_y & 2) << 1) | (usize::from(plane & 2 != 0) * 2);
            (tile, (attribute >> shift) & 3)
        };
        // The row's most common decoded tile stands for its blank (the sky, a wall's fill): a
        // match of it proves little, as an old nametable or a cleared one shows it as well.
        let mut counts: HashMap<u8, usize> = HashMap::new();
        for (tile, _) in decoded.iter().flatten() {
            *counts.entry(*tile).or_insert(0) += 1;
        }
        let blank = counts
            .iter()
            .max_by_key(|(tile, n)| (**n, **tile))
            .map(|(tile, _)| *tile);
        let mut matching = 0;
        let mut solid = 0;
        let mut solid_matching = 0;
        for (&column, decoded) in edges.iter().zip(&decoded) {
            let Some(decoded) = *decoded else { continue };
            let hit = shown(column) == decoded;
            matching += usize::from(hit);
            if Some(decoded.0) != blank {
                solid += 1;
                solid_matching += usize::from(hit);
            }
        }
        // Enough of the edges, and of their tiles that are not the blank: all but one (the
        // column the game draws next) when there are some; a row of blank only must match in
        // every edge column, palette included.
        let accepted = if solid >= SOLID_MIN {
            matching >= EDGE_MATCHES * 2 && solid_matching + 1 >= solid
        } else {
            matching == edges.len()
        };
        // A row kept out (title, status bar, information screen) has empty margins. The centre's
        // redrawn columns keep the nametable's tiles: the map's colours only where the map has
        // the tile the nametable shows (not in a row kept out, nor on a transition's frame, the
        // nametables half rewritten).
        for column in columns {
            let decoded = accepted.then(|| tile_at(left + column)).flatten();
            let tile = if (1..REDRAWN_LEFT).contains(&column) {
                let own = shown(column);
                Some(decoded.filter(|decoded| decoded.0 == own.0).unwrap_or(own))
            } else {
                decoded
            };
            if let Some((tile, palette)) = tile {
                out.push(DecodedTile {
                    column,
                    tile,
                    palette,
                });
            }
        }
        true
    }

    /// The game hides its leftmost 8 pixels, where its ring keeps the column it draws next.
    fn decodes_masked_column(&self) -> bool {
        true
    }

    /// On the overworld the colours of a 16-pixel block go into the RAM copy `$05C0` of the
    /// attribute bytes as each of its two columns is drawn, and the attribute bytes are sent
    /// only with a column at a 16-pixel boundary (`$DB4A`): scrolling left, the column coming in
    /// at the left edge shares its 32-pixel cell with the columns beside it, which show their
    /// own tiles in the colours of the cell's byte as it stands, for a few frames (a grey wall in
    /// the water's blue on the overworld of area 1, owner's movie mv5 of 2026-12-31, frames 861
    /// to 866, the column at x 40 with the camera from x 36 down to x 30; the sewers show the
    /// like, frames 1917 and 2394). The original shows it too, at the screen's left edge; in a
    /// wide picture it stands between the left margin and the centre. Screen columns 0 to 3
    /// (the cell) are redrawn: the map's colours where the map has the nametable's tile.
    fn redrawn_left_columns(&self) -> i32 {
        REDRAWN_LEFT
    }

    /// The game hides the column it draws at the screen's right edge under 15 sprites of tile
    /// `$0F` at x 248 (OAM 0-14, 8x16 each, the whole height): the wide picture drops them and
    /// the decoder redraws that column.
    fn masking_sprites(&self, memory: &DecoderMemory<'_>) -> Option<MaskingSprites> {
        let masked = (0..15u16)
            .all(|n| memory.ram(0x0201 + 4 * n) == MASK_TILE && memory.ram(0x0203 + 4 * n) == 248);
        masked.then_some(MaskingSprites {
            x: 248,
            first: 0,
            last: 14,
        })
    }

    fn provides_terrain(&self) -> bool {
        true
    }

    /// The terrain of world column `column` (16 pixels) as the game's collision ring `$0700`
    /// would hold it once it has drawn that column (the column routine writes it, `$DE46`): 8
    /// bytes a ring row (32 rows of 16 pixels on the two screens down, the row `y mod 480 / 16`
    /// of the world's y), a nibble a column (`$C7C7`: byte `column / 2 & 7`, the high nibble
    /// for an odd column). Handed back as 26 rows from the camera's top row (`$52:$51`), two a
    /// byte (the first in the low nibble).
    fn margin_terrain(&self, memory: &DecoderMemory<'_>, column: u16) -> Option<[u8; 13]> {
        let column = i32::from(column);
        let mut sandbox = Sandbox::new(memory.ram, memory.prg_rom);
        let map =
            u16::from_le_bytes([sandbox.peek_ram(LEVEL_MAP), sandbox.peek_ram(LEVEL_MAP + 1)]);
        let width = i32::from(sandbox.peek(map));
        if column >= width * 16 {
            return None;
        }
        let x = column * 16;
        sandbox.poke_ram(COLUMN_X, u8::try_from(x & 0xF0).ok()?);
        sandbox.poke_ram(COLUMN_PAGE, u8::try_from(x >> 8).ok()?);
        sandbox.poke_ram(QUEUE_END, 0);
        sandbox.poke_ram(QUEUE, 0);
        sandbox.poke_ram(SECOND_QUEUE_END, 0);
        sandbox.poke_ram(TILE_COUNT, 0);
        sandbox.bank = PLAY_BANK;
        if !sandbox.call(self.entry(memory), 40_000) {
            return None;
        }
        let camera_y =
            (u16::from(memory.ram(CAMERA_Y_PAGE)) << 8) | u16::from(memory.ram(CAMERA_Y));
        let top = usize::from((camera_y % 480) >> 4);
        let byte = u16::try_from((column >> 1) & 7).ok()?;
        let high = column & 1 != 0;
        let nibble = |row: usize| -> u8 {
            let value = sandbox.peek_ram(0x0700 + u16::try_from(row % 30).unwrap_or(0) * 8 + byte);
            if high {
                value >> 4
            } else {
                value & 0x0F
            }
        };
        let mut out = [0u8; 13];
        for (k, slot) in out.iter_mut().enumerate() {
            *slot = nibble(top + 2 * k) | (nibble(top + 2 * k + 1) << 4);
        }
        Some(out)
    }
}

impl Tmnt {
    /// The column routine of the view in play (`$5C`), entered past its choice of the column.
    fn entry(&self, memory: &DecoderMemory<'_>) -> u16 {
        if memory.ram(SIDE_VIEW) != 0 {
            self.side
        } else {
            self.overworld
        }
    }
}

/// The game's four columns of world group `group` (32 pixels), drawn in the sandbox by the
/// column routine `entry`.
fn draw_group(memory: &DecoderMemory<'_>, group: i32, entry: u16) -> Option<Group> {
    let mut sandbox = Sandbox::new(memory.ram, memory.prg_rom);
    // The area's width in screens: the first byte of its map (fixed bank).
    let map = u16::from_le_bytes([sandbox.peek_ram(LEVEL_MAP), sandbox.peek_ram(LEVEL_MAP + 1)]);
    let width = i32::from(sandbox.peek(map));
    if group < 0 || group >= width * 8 {
        return None;
    }
    let mut result = Group {
        tiles: [[None; 60]; 4],
        attributes: [None; 16],
    };
    for column in 0..4 {
        let x = group * 32 + column * 8;
        sandbox.poke_ram(COLUMN_X, u8::try_from(x & 0xF8).ok()?);
        sandbox.poke_ram(COLUMN_PAGE, u8::try_from(x >> 8).ok()?);
        sandbox.poke_ram(QUEUE_END, 0);
        sandbox.poke_ram(QUEUE, 0);
        sandbox.poke_ram(SECOND_QUEUE_END, 0);
        sandbox.poke_ram(TILE_COUNT, 0);
        sandbox.bank = PLAY_BANK;
        if !sandbox.call(entry, 40_000) {
            return None;
        }
        let tiles = &mut result.tiles[usize::try_from(column).ok()?];
        let attributes = &mut result.attributes;
        let tile_column = u16::try_from((x >> 3) & 31).ok()?;
        let cell_column = tile_column >> 2;
        sandbox.read_queue(|address, value| {
            let address = address & 0x0FFF;
            let screen = usize::from(address >> 11);
            let within = address & 0x03FF;
            if within >= 0x03C0 {
                // Only this column's byte of a row of attribute bytes.
                let cell = within - 0x03C0;
                if cell & 7 == cell_column {
                    if let Some(slot) = attributes.get_mut(screen * 8 + usize::from(cell >> 3)) {
                        *slot = Some(value);
                    }
                }
            } else if within & 31 == tile_column {
                let row = usize::from(within >> 5);
                if row < 30 {
                    tiles[screen * 30 + row] = Some(value);
                }
            }
        });
    }
    Some(result)
}

/// The nametable address of screen column `column` (0 = the left edge) of `row`.
fn nametable_address(row: BackgroundRow, column: i32) -> u16 {
    let plane = i32::from(row.coarse_x()) + column;
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // 0..32.
    let plane = plane.rem_euclid(32) as u16;
    0x2000 | (u16::from(row.nametable_y()) << 11) | (u16::from(row.coarse_y()) << 5) | plane
}

/// The attribute byte's address over screen column `column` of `row`.
fn attribute_address(row: BackgroundRow, column: i32) -> u16 {
    let plane = i32::from(row.coarse_x()) + column;
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // 0..32.
    let plane = plane.rem_euclid(32) as u16;
    0x23C0
        | (u16::from(row.nametable_y()) << 11)
        | ((u16::from(row.coarse_y()) >> 2) << 3)
        | (plane >> 2)
}

/// Where a called routine returns to: the sandbox stops there.
const RETURN: u16 = 0x0000;

/// The console RAM and the PRG-ROM, MMC1-banked (16 KiB at `$8000`, the last bank fixed at
/// `$C000`), a routine runs over: writes to the PPU and the APU go nowhere, the MMC1's serial
/// writes to `$E000-$FFFF` select the bank at `$8000`.
struct Sandbox<'a> {
    ram: [u8; 0x800],
    prg_rom: &'a [u8],
    bank: usize,
    shift: u8,
    shift_count: u8,
    cycles: i64,
}

impl<'a> Sandbox<'a> {
    fn new(ram: &[u8], prg_rom: &'a [u8]) -> Self {
        let mut copy = [0; 0x800];
        let length = ram.len().min(copy.len());
        copy[..length].copy_from_slice(&ram[..length]);
        Self {
            ram: copy,
            prg_rom,
            bank: PLAY_BANK,
            shift: 0,
            shift_count: 0,
            cycles: 0,
        }
    }

    fn call(&mut self, address: u16, max_cycles: i64) -> bool {
        let mut cpu = Cpu6502::new();
        let [low, high] = RETURN.wrapping_sub(1).to_le_bytes();
        self.ram[0x1FF] = high;
        self.ram[0x1FE] = low;
        cpu.s = 0xFD;
        cpu.pc = address;
        let end = self.cycles + max_cycles;
        while self.cycles < end {
            cpu.step(self);
            if cpu.pc == RETURN {
                return true;
            }
        }
        false
    }

    fn peek_ram(&self, address: u16) -> u8 {
        self.ram[usize::from(address) & 0x7FF]
    }

    fn poke_ram(&mut self, address: u16, value: u8) {
        self.ram[usize::from(address) & 0x7FF] = value;
    }

    /// The PPU writes the two queues hold, as the NMI sends them (`$C2AB`; the second, `$0360`
    /// to `$23`, copied over the first at the next frame by `$C537`).
    fn read_queue(&self, mut write: impl FnMut(u16, u8)) {
        for (queue, end) in [(QUEUE, QUEUE_END), (SECOND_QUEUE, SECOND_QUEUE_END)] {
            self.read_one_queue(queue, u16::from(self.peek_ram(end)), &mut write);
        }
    }

    fn read_one_queue(&self, queue: u16, end: u16, write: &mut impl FnMut(u16, u8)) {
        let mut at = 0u16;
        while at < end {
            let count = self.peek_ram(queue + at);
            if count == 0 {
                break;
            }
            let high = self.peek_ram(queue + at + 1);
            let mut address =
                (u16::from(high & 0x3F) << 8) | u16::from(self.peek_ram(queue + at + 2));
            if count & 0x80 == 0 {
                let step = if high & 0x80 != 0 { 32 } else { 1 };
                at += 3;
                for _ in 0..count {
                    write(address, self.peek_ram(queue + at));
                    at += 1;
                    address = address.wrapping_add(step);
                }
            } else {
                let value = self.peek_ram(queue + at + 3);
                at += 4;
                for _ in 0..count & 0x7F {
                    write(address, value);
                    address = address.wrapping_add(1);
                }
            }
        }
    }
}
impl CpuBus for Sandbox<'_> {
    fn read(&mut self, address: u16) -> u8 {
        self.cycles += 1;
        self.peek(address)
    }

    fn write(&mut self, address: u16, value: u8) {
        self.cycles += 1;
        if address < 0x2000 {
            self.ram[usize::from(address) & 0x7FF] = value;
        } else if address >= 0x8000 {
            if value & 0x80 != 0 {
                self.shift = 0;
                self.shift_count = 0;
                return;
            }
            self.shift |= (value & 1) << self.shift_count;
            self.shift_count += 1;
            if self.shift_count == 5 {
                if address >= 0xE000 {
                    self.bank = usize::from(self.shift & 0x0F);
                }
                self.shift = 0;
                self.shift_count = 0;
            }
        }
    }

    fn peek(&self, address: u16) -> u8 {
        let banks = (self.prg_rom.len() / 0x4000).max(1);
        match address {
            0x0000..=0x1FFF => self.ram[usize::from(address) & 0x7FF],
            0x8000..=0xBFFF => self
                .prg_rom
                .get((self.bank % banks) * 0x4000 + usize::from(address - 0x8000))
                .copied()
                .unwrap_or(0),
            0xC000..=0xFFFF => self
                .prg_rom
                .get((banks - 1) * 0x4000 + usize::from(address - 0xC000))
                .copied()
                .unwrap_or(0),
            _ => 0,
        }
    }

    fn nmi_asserted(&self) -> bool {
        false
    }

    fn irq_asserted(&self) -> bool {
        false
    }

    fn cycle_count(&self) -> i64 {
        self.cycles
    }
}
