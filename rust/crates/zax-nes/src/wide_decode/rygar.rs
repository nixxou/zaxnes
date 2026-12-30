//! Rygar (USA): the margins of an area, drawn by the game's own strip routine.
//!
//! The game draws its background one strip at a time: a column of 30 tiles when the camera
//! moves across, a row of 33 when it moves down (bank 6 `$91AE`-`$9234`, once a frame from the
//! area's task). It pushes the strip's place on its own stack at `$0100,X` (`$FF` the top): the
//! camera's x pixel `$17`, its screen `$15 & $0F` (one more for a column on the right), the
//! y pixel `$16` and the y screen `$14 & $0F`, sets bit 0 of `$20` for a row (and bit 2 to bit 1
//! of `$20` xor the axis), and calls the fixed bank's `$C1D4`. That routine:
//!
//! - fills the strip's 16x16 blocks (`$0378`) from the area's map of 128-pixel cells (bank 4,
//!   the word at `$8000 + ($1C & $FE)`, each cell 8 blocks through the table `$A000`; `$C651`
//!   for a column, `$C6FD` for a row);
//! - puts over them the area's single blocks (the lists at the word `$C922 + 4 x ($1C / 2)`,
//!   +2 for a row: a count, then three lists sorted on the strip's coordinate, `$C2D2`-`$C348`);
//! - turns each block into its two 8x8 tiles across the strip through the block table at the
//!   word `$B000 + $08` of bank 6 and its quarter pages (`$C34A`-`$C3CB`), its colours through
//!   bank 4's `$803C + $08` (`$C49E`-`$C531`, merged into a RAM copy of the attributes);
//! - queues them for the NMI as the PPU writes `$0320` (commands) and `$0330` (bytes), sent by
//!   bank 6's `$8CA9`; a write that crosses the nametable's last row is split (`$C5C6`).
//!
//! The decoder runs that routine in a sandbox (a copy of the console RAM and the PRG-ROM, UNROM
//! banks), for each margin column, as the game would call it for a column at that x with the
//! camera's y, and reads the PPU writes it queues: the tiles and the attribute bytes the game
//! would put in the nametable. The same for the side views and the views from above (they share
//! the routine; bit 1 of `$20` picks the area's kind). Columns of an area kept until the area or
//! the camera's 8-pixel row changes. A row keeps its margins only when the decoded columns at the
//! screen's two edges are what the nametables show (the title, the menus, the status screen, the
//! transitions keep empty margins), and past the area's last screen ($15's screens are 16 at
//! most) nothing is drawn.
//!
//! The terrain port (`$500D`-`$501C`): once the strip routine has queued a column it calls bank 6's
//! `$9235` (from `$C531`), which sets the column's bits in the collision rings the objects read
//! (bank 5 `$9273`); the decoder runs the same column and gives the pack those bytes, for its
//! objects active in the margins (`rygarwide`, `margin_run`).

use std::collections::HashMap;
use std::sync::Mutex;

use super::{resolve_ring, BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};
use crate::cpu::{Cpu6502, CpuBus};

/// The decoder, with its build's strip routine.
pub struct Rygar {
    strip: u16,
}

/// The USA builds (and Japan's): the strip routine at $C1D4.
pub static USA: Rygar = Rygar { strip: 0xC1D4 };
/// Europe: its fixed bank moved by six bytes from $C15B on, the strip routine at $C1DA (called by bank 6
/// $9210 and $922A).
pub static EUROPE: Rygar = Rygar { strip: 0xC1DA };

/// CRC-32 of the USA build's data (iNES header excluded).
pub const SOURCE_CRC: u32 = 0xB378_3F2A;
/// The same of Rev 1: its strip routine and tables are the USA's (two bytes differ elsewhere).
pub const SOURCE_CRC_REV1: u32 = 0x37C4_74D5;
/// Rygar (Europe), PAL.
pub const SOURCE_CRC_EUROPE: u32 = 0x8F19_7B0A;
/// Argos no Senshi (Japan): its strip routine at the USA's place (seven bytes differ in it).
pub const SOURCE_CRC_JAPAN: u32 = 0xE1B2_60DA;

const CAMERA_Y_SCREEN: u16 = 0x0014;
const CAMERA_X_SCREEN: u16 = 0x0015;
const CAMERA_Y: u16 = 0x0016;
const CAMERA_X: u16 = 0x0017;
const AREA: u16 = 0x001C;
const AREA_VARIANT: u16 = 0x001D;
const STRIP_FLAGS: u16 = 0x0020;
const STACK_TOP: u16 = 0x00FF;
const QUEUE_COMMANDS: u16 = 0x0320;
const QUEUE_BYTES: u16 = 0x0330;
const QUEUE_COMMAND_END: u16 = 0x000E;
const QUEUE_BYTE_END: u16 = 0x000F;
/// How many of the edge columns checked must match the nametables (of 8 each side, 30 rows).
const EDGE_COLUMNS: i32 = 6;
const EDGE_MATCHES: usize = 5;
/// The world is 16 screens across at most (`$15 & $0F`).
const WORLD_COLUMNS: i32 = 16 * 32;
/// The collision rings bank 6 `$9235` fills and the objects read (`$9273`), and their slots.
const TERRAIN_SOLID: u16 = 0x038A;
const TERRAIN_SECOND: u16 = 0x040E;
const TERRAIN_SLOTS: i32 = 33;

/// One drawn column: its 30 tiles by nametable row, and the 8 attribute bytes of its column of
/// 32-pixel cells.
#[derive(Clone, Copy)]
struct Strip {
    tiles: [Option<u8>; 30],
    attributes: [Option<u8>; 8],
}

/// The columns drawn for one area and camera row, and their terrain ([`column_terrain`]).
struct Columns {
    key: [u8; 6],
    strips: HashMap<i32, Option<Strip>>,
    terrain: HashMap<i32, Option<[u8; 8]>>,
}

/// What the columns drawn depend on: the area, its kind, the camera's 8-pixel row.
fn columns_key(memory: &DecoderMemory<'_>) -> [u8; 6] {
    [
        memory.ram(AREA),
        memory.ram(AREA_VARIANT),
        memory.ram(STRIP_FLAGS) & 0x02,
        memory.ram(CAMERA_Y) & 0xF8,
        memory.ram(CAMERA_Y_SCREEN) & 0x0F,
        memory.ram(0x0301),
    ]
}

/// The cache of `memory`'s area and camera row (emptied when they change).
fn columns_for<'a>(cache: &'a mut Option<Columns>, memory: &DecoderMemory<'_>) -> &'a mut Columns {
    let key = columns_key(memory);
    if cache.as_ref().is_none_or(|c| c.key != key) {
        *cache = None;
    }
    cache.get_or_insert_with(|| Columns {
        key,
        strips: HashMap::new(),
        terrain: HashMap::new(),
    })
}

static COLUMNS: Mutex<Option<Columns>> = Mutex::new(None);

impl MarginDecoder for Rygar {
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
        let camera_x = (i32::from(memory.ram(CAMERA_X_SCREEN) & 0x0F) << 8)
            | i32::from(memory.ram(CAMERA_X));
        let ring_left = i32::from(row.nametable_x()) * 32 + i32::from(row.coarse_x());
        let left = resolve_ring(ring_left, 64, camera_x >> 3);
        let Ok(mut cache) = COLUMNS.lock() else {
            return true;
        };
        let cache = columns_for(&mut cache, memory);
        let mut tile_at = |world: i32| -> Option<(u8, u8)> {
            let strip = *cache
                .strips
                .entry(world)
                .or_insert_with(|| draw_column(memory, world, self.strip));
            let strip = strip?;
            let tile = strip.tiles[coarse_y]?;
            let attribute = strip.attributes[coarse_y / 4]?;
            let shift = ((coarse_y & 2) << 1) | (usize::try_from(world & 2).unwrap_or(0));
            Some((tile, (attribute >> shift) & 3))
        };
        // The self-check: the columns at the screen's two edges as the nametables show them, tile
        // and colour (a screen of blank tiles, the status screen, would match by its tiles alone).
        let edges = (0..EDGE_COLUMNS).chain(32 - EDGE_COLUMNS..32);
        let matching = edges
            .filter(|&column| {
                tile_at(left + column).is_some_and(|(tile, palette)| {
                    (memory.nametable)(nametable_address(*row, column)) == tile
                        && attribute_of(memory, *row, column) == palette
                })
            })
            .count();
        if matching < EDGE_MATCHES * 2 {
            return true;
        }
        for column in columns {
            if let Some((tile, palette)) = tile_at(left + column) {
                out.push(DecodedTile {
                    column,
                    tile,
                    palette,
                });
            }
        }
        true
    }

    fn provides_terrain(&self) -> bool {
        true
    }

    /// The collision bits of world tile column `column` (8 pixels wide, from the area's first
    /// screen) for the rows the camera's y shows, as the game sets them when it draws the column
    /// ([`column_terrain`]): bytes 0-3 its `$038A` slot, 4-7 its `$040E` slot, the rest 0. `None`
    /// off the area's 16 screens or when the routine did not return. Kept with the columns drawn,
    /// until the area or the camera's 8-pixel row changes.
    fn margin_terrain(&self, memory: &DecoderMemory<'_>, column: u16) -> Option<[u8; 13]> {
        let world = i32::from(column);
        let mut cache = COLUMNS.lock().ok()?;
        let known = *columns_for(&mut cache, memory)
            .terrain
            .entry(world)
            .or_insert_with(|| column_terrain(memory, world, self.strip));
        let terrain = known?;
        let mut answer = [0; 13];
        answer[..8].copy_from_slice(&terrain);
        Some(answer)
    }
}

/// The game's column at world tile column `world`, drawn in the sandbox.
fn draw_column(memory: &DecoderMemory<'_>, world: i32, draw_strip: u16) -> Option<Strip> {
    let sandbox = run_column(memory, world, draw_strip, |_| {})?;
    let mut strip = Strip {
        tiles: [None; 30],
        attributes: [None; 8],
    };
    sandbox.read_queue(|address, value| {
        let address = address & 0x0FFF;
        let within = address & 0x03FF;
        if within >= 0x03C0 {
            let row = usize::from((within - 0x03C0) >> 3);
            if let Some(slot) = strip.attributes.get_mut(row) {
                *slot = Some(value);
            }
        } else if let Some(slot) = strip.tiles.get_mut(usize::from(within >> 5)) {
            *slot = Some(value);
        }
    });
    Some(strip)
}

/// The sandbox once the game's strip routine has drawn world tile column `world` with the
/// camera's y, as bank 6 `$91EB`-`$9234` calls it for a column.
fn run_column<'a>(
    memory: &DecoderMemory<'a>,
    world: i32,
    draw_strip: u16,
    prepare: impl FnOnce(&mut Sandbox<'a>),
) -> Option<Sandbox<'a>> {
    if !(0..WORLD_COLUMNS).contains(&world) {
        return None;
    }
    let pixel = u8::try_from((world * 8) & 0xFF).ok()?;
    let screen = u8::try_from((world >> 5) & 0x0F).ok()?;
    let mut sandbox = Sandbox::new(memory.ram, memory.prg_rom);
    // The strip's place pushed as bank 6 $91EB-$9223 pushes it for a column (the camera's y
    // as it is when it does not move down).
    let top = sandbox.peek_ram(STACK_TOP);
    let values = [
        pixel,
        screen,
        sandbox.peek_ram(CAMERA_Y),
        sandbox.peek_ram(CAMERA_Y_SCREEN) & 0x0F,
    ];
    let mut place = top;
    for value in values {
        place = place.wrapping_add(1);
        sandbox.poke_ram(0x0100 + u16::from(place), value);
    }
    sandbox.poke_ram(STACK_TOP, place);
    // A column: bit 0 clear, bit 2 = bit 1 of $20 xor the axis ($91D5-$91E9).
    let flags = sandbox.peek_ram(STRIP_FLAGS);
    sandbox.poke_ram(STRIP_FLAGS, (flags & 0xFA) | (((flags ^ 0x02) & 0x02) << 1));
    sandbox.poke_ram(QUEUE_COMMAND_END, 0);
    sandbox.poke_ram(QUEUE_BYTE_END, 0);
    prepare(&mut sandbox);
    if !sandbox.call(draw_strip, 60_000) {
        return None;
    }
    Some(sandbox)
}

/// The terrain of world tile column `world` as the strip routine leaves it: once it has queued
/// a column, the fixed bank's `$C531` calls bank 6's `$9235`, which sets the column's bits in
/// the two collision rings `$038A` and `$040E` (33 columns of 8 pixels, slot = column mod 33
/// through `$C55D`, 4 bytes each: one bit per 8-pixel row, the row's bit `$C555[row & 7]` of byte
/// `(row >> 3) & 3`). The 4 bytes of each ring, `$038A`'s first. The slot is emptied first: the
/// two rows the column leaves (30 of 32) read free, whatever column held the slot.
fn column_terrain(memory: &DecoderMemory<'_>, world: i32, draw_strip: u16) -> Option<[u8; 8]> {
    let slot = u16::try_from(world.rem_euclid(TERRAIN_SLOTS) * 4).ok()?;
    let sandbox = run_column(memory, world, draw_strip, |sandbox| {
        for offset in 0..4 {
            sandbox.poke_ram(TERRAIN_SOLID + slot + offset, 0);
            sandbox.poke_ram(TERRAIN_SECOND + slot + offset, 0);
        }
    })?;
    let mut terrain = [0; 8];
    for (index, byte) in terrain.iter_mut().enumerate() {
        let ring = if index < 4 { TERRAIN_SOLID } else { TERRAIN_SECOND };
        let offset = u16::try_from(index & 3).ok()?;
        *byte = sandbox.peek_ram(ring + slot + offset);
    }
    Some(terrain)
}

/// The nametable address of screen column `column` (0 = the left edge) of `row`.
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

/// The palette the attribute table gives screen column `column` of `row`.
fn attribute_of(memory: &DecoderMemory<'_>, row: BackgroundRow, column: i32) -> u8 {
    let tile = nametable_address(row, column);
    let coarse_y = tile >> 5 & 31;
    let x = tile & 31;
    let address = (tile & 0x2C00) | 0x03C0 | ((coarse_y >> 2) << 3) | (x >> 2);
    let shift = ((coarse_y & 2) << 1) | (x & 2);
    ((memory.nametable)(address) >> shift) & 3
}

/// Where a called routine returns to: the sandbox stops there.
const RETURN: u16 = 0x0000;

/// The console RAM and the PRG-ROM, UNROM-banked, a routine runs over: writes to the PPU, the
/// APU go nowhere, a write to the ROM selects the bank at `$8000` (the last one fixed at
/// `$C000`).
struct Sandbox<'a> {
    ram: [u8; 0x800],
    prg_rom: &'a [u8],
    bank: usize,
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
            bank: 0,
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

    /// The PPU writes the queue holds, as the NMI (bank 6 `$8CA9`) makes them.
    fn read_queue(&self, mut write: impl FnMut(u16, u8)) {
        let mut command = 0u16;
        let mut byte = 0u16;
        while command < 16 {
            let code = self.peek_ram(QUEUE_COMMANDS + command);
            if code == 0 {
                break;
            }
            let mut address = (u16::from(self.peek_ram(QUEUE_COMMANDS + command + 1)) << 8)
                | u16::from(self.peek_ram(QUEUE_COMMANDS + command + 2));
            command += 3;
            let step = if code & 1 != 0 { 32 } else { 1 };
            if code & 0x80 == 0 {
                for _ in 0..code >> 1 {
                    write(address, self.peek_ram(QUEUE_BYTES + byte));
                    byte += 1;
                    address = address.wrapping_add(step);
                }
            } else if code == 0x80 {
                // An attribute column: 8 bytes, 8 apart.
                for _ in 0..8 {
                    write(address, self.peek_ram(QUEUE_BYTES + byte));
                    byte += 1;
                    address = address.wrapping_add(8);
                }
            } else {
                // A fill: one byte, (code >> 1) + 1 times.
                let value = self.peek_ram(QUEUE_BYTES + byte);
                byte += 1;
                for _ in 0..=(code >> 1) {
                    write(address, value);
                    address = address.wrapping_add(step);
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
            self.bank = usize::from(value & 0x07);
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
