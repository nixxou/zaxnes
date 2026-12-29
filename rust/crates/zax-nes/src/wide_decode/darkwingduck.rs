//! Darkwing Duck (USA): the margins of every stage, from the game's own screen layouts.
//!
//! A stage is a grid of screens `$2E` wide, the camera's screen at grid index `$22` (world screen
//! `$FD` across, `$FB` down; the camera `$FD:$FC` across, `$FB:$FA` down, lines 0-239). The fixed
//! bank's column and row drawers (`$E63C`, `$E7C6`) read, with `$EB27` and `$EA36`:
//!
//! - the screen at grid index `i`: `($32),i`, its flags `($34),i` (bit 6: the camera may scroll
//!   between it and the screen on its left, `$DBCE` / `$DC19`), both in the fixed bank;
//! - its 64-byte layout: `$7FC0 + 64 x` the screen in PRG bank 0 (bank 1 when `$36` is 6 or more,
//!   `$EAD7`), a byte per 32x32 block, 8 to a row;
//! - a block: 4 metatile bytes at `$B6E0 + 4 x` the block in PRG bank `$36` (bank 4 in stage 6
//!   while `$6D` is `$0E`, `$EA3E`), row first (top left, top right, bottom left, bottom right);
//! - a metatile `m`: CHR tiles `$BAE0[m]` (top left), `$BBE0[m]` (top right), `$BCE0[m]` (bottom
//!   left), `$BDE0[m]` (bottom right), in sub-palette `$BEE0[m] & 3`.
//!
//! The model checked against the nametables in play: 1170 of 1170 tiles and their sub-palettes.
//! A neighbouring screen is drawn only when the camera could scroll to it along the row (the flags'
//! bit 6, a non-empty screen): past a section's edge the margins stay empty, as the game keeps
//! nothing there. A row is kept only when at least 28 of its 32 visible columns show the layout,
//! tile and sub-palette both (the title, the maps, the intro's pictures and the pause screen keep
//! empty margins).

use super::{BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// The decoder: the fixed bank's table of the stages' screen lists ($DF50 in the USA's code).
pub struct DarkwingDuck {
    stage_screens: u16,
}

/// The USA, Europe and Afternoon builds.
pub const USA: DarkwingDuck = DarkwingDuck { stage_screens: 0xDF50 };
/// Germany: its fixed bank moved by $0C from $C5F8 on (the table at $DF5C).
pub const GERMANY: DarkwingDuck = DarkwingDuck { stage_screens: 0xDF5C };

/// CRC-32 of the USA build's data (iNES header excluded).
pub const SOURCE_CRC: u32 = 0x5DCE_2EEA;
/// Darkwing Duck (Europe): the same stage data and tables (its differences are code and sound).
pub const SOURCE_CRC_EUROPE: u32 = 0x66F6_A39E;
/// Darkwing Duck (World) (The Disney Afternoon Collection): only bank 2's title text differs.
pub const SOURCE_CRC_AFTERNOON: u32 = 0xEDC7_E8C6;
/// Darkwing Duck (Germany): its own text, CHR and metatiles, the fixed bank moved.
pub const SOURCE_CRC_GERMANY: u32 = 0x443F_C6CD;

const CAMERA_X_HIGH: u16 = 0x00FD;
const CAMERA_X: u16 = 0x00FC;
const CAMERA_Y_HIGH: u16 = 0x00FB;
const CAMERA_Y: u16 = 0x00FA;
const GRID_INDEX: u16 = 0x0022;
const GRID_WIDTH: u16 = 0x002E;
const SCREENS: u16 = 0x0032;
const FLAGS: u16 = 0x0034;
const TILE_BANK: u16 = 0x0036;
const STAGE: u16 = 0x0031;
const SPECIAL: u16 = 0x006D;
/// The fixed bank's table of the stages' screen lists (low bytes; high bytes 16 further on).
const STAGES: u16 = 15;
/// The ring of two nametables side by side, in tile columns.
const RING: i32 = 64;
/// How many of a row's 32 visible columns must show the layout.
const CENTRE_MATCHES: usize = 28;

impl MarginDecoder for DarkwingDuck {
    fn decode_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        let coarse_y = i32::from(row.coarse_y());
        if coarse_y >= 30 {
            return true;
        }
        let Some(stage) = Stage::of(memory, self.stage_screens) else {
            return true;
        };
        let fine_y = i32::from((row.v >> 12) & 7);
        let world_y = stage.world_line(coarse_y, row.line - fine_y);
        let left = stage.left_column(row);
        let matching = (0..32)
            .filter(|&column| {
                stage.tile(memory, left + column, world_y).is_some_and(|decoded| {
                    super::megaman::nametable_tile(memory, *row, column) == decoded
                })
            })
            .count();
        if matching < CENTRE_MATCHES {
            return true;
        }
        for column in columns {
            if let Some((tile, palette)) = stage.tile(memory, left + column, world_y) {
                out.push(DecodedTile {
                    column,
                    tile,
                    palette,
                });
            }
        }
        true
    }

    /// The screen's first row when the fine Y scroll is past 1: the PPU keeps no row of it, and
    /// the margins of the lines it covers at the top would stay empty while the stage scrolls down
    /// or up (the game has no status bar in the background: its gauges are sprites).
    fn fills_first_row_margins(&self) -> bool {
        true
    }

    /// That first row, from the camera alone (no nametable row to check it against): in a stage
    /// (its screen list set up and the camera's screen not empty).
    fn decode_extra_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        let coarse_y = i32::from(row.coarse_y());
        let Some(stage) = Stage::of(memory, self.stage_screens) else {
            return false;
        };
        if coarse_y >= 30 || stage.screen_id(memory, 0, 0).is_none() {
            return false;
        }
        let fine_y = i32::from((row.v >> 12) & 7);
        let world_y = stage.world_line(coarse_y, row.line - fine_y);
        let left = stage.left_column(row);
        for column in columns {
            if let Some((tile, palette)) = stage.tile(memory, left + column, world_y) {
                out.push(DecodedTile {
                    column,
                    tile,
                    palette,
                });
            }
        }
        !out.is_empty()
    }
}

/// The stage being played, as the RAM gives it.
struct Stage {
    camera_x: i32,
    camera_y: i32,
    screen_x: i32,
    screen_y: i32,
    index: i32,
    width: i32,
    screens: u16,
    flags: u16,
    /// The length of the stage's screen list.
    length: i32,
    layout_bank: usize,
    tile_bank: usize,
}

impl Stage {
    fn of(memory: &DecoderMemory<'_>, stage_screens: u16) -> Option<Self> {
        let width = i32::from(memory.ram(GRID_WIDTH));
        if width == 0 {
            return None;
        }
        let screens = ram_word(memory, SCREENS);
        let flags = ram_word(memory, FLAGS);
        if screens < 0xC000 || flags < 0xC000 {
            return None;
        }
        // The list ends where the next stage's begins (the fixed bank's table, in order).
        let length = (0..STAGES)
            .filter_map(|stage| {
                let low = fixed(memory, stage_screens + stage)?;
                let high = fixed(memory, stage_screens + 0x10 + stage)?;
                Some((u16::from(high) << 8) | u16::from(low))
            })
            .filter(|&start| start > screens)
            .min()
            .map_or(0x100, |next| i32::from(next - screens));
        let bank = memory.ram(TILE_BANK);
        let tile_bank = if memory.ram(STAGE) == 6 && memory.ram(SPECIAL) == 0x0E { 4 } else { bank };
        Some(Self {
            camera_x: (i32::from(memory.ram(CAMERA_X_HIGH)) << 8) | i32::from(memory.ram(CAMERA_X)),
            camera_y: i32::from(memory.ram(CAMERA_Y_HIGH)) * 240 + i32::from(memory.ram(CAMERA_Y)),
            screen_x: i32::from(memory.ram(CAMERA_X_HIGH)),
            screen_y: i32::from(memory.ram(CAMERA_Y_HIGH)),
            index: i32::from(memory.ram(GRID_INDEX)),
            width,
            screens,
            flags,
            length,
            layout_bank: usize::from(bank >= 6),
            tile_bank: usize::from(tile_bank & 7),
        })
    }

    /// The world tile column of `row`'s left edge, its instance on the ring nearest the camera.
    fn left_column(&self, row: &BackgroundRow) -> i32 {
        let ring_left = i32::from(row.nametable_x()) * 32 + i32::from(row.coarse_x());
        super::resolve_ring(ring_left, RING, self.camera_x >> 3)
    }

    /// The world line of nametable row `coarse_y`, drawn from picture line `top`: the line that
    /// row holds (modulo the 240 lines of a nametable) nearest the camera's line there.
    fn world_line(&self, coarse_y: i32, top: i32) -> i32 {
        let target = self.camera_y + top;
        let base = coarse_y * 8;
        base + 240 * (target - base + 120).div_euclid(240)
    }

    /// The id of the screen `dx` across and `dy` down from the camera's, when it is in the grid
    /// and not empty.
    fn screen_id(&self, memory: &DecoderMemory<'_>, dx: i32, dy: i32) -> Option<u8> {
        let column = self.index.rem_euclid(self.width) + dx;
        if !(0..self.width).contains(&column) {
            return None;
        }
        let at = self.index + dx + dy * self.width;
        if !(0..self.length).contains(&at) {
            return None;
        }
        let id = fixed(memory, self.screens.checked_add(u16::try_from(at).ok()?)?)?;
        (id != 0).then_some(id)
    }

    fn screen_flags(&self, memory: &DecoderMemory<'_>, dx: i32, dy: i32) -> u8 {
        let at = self.index + dx + dy * self.width;
        u16::try_from(at)
            .ok()
            .and_then(|at| fixed(memory, self.flags.checked_add(at)?))
            .unwrap_or(0)
    }

    /// The screen `dx` across and `dy` down, when the camera could scroll to it along its row
    /// from the camera's column (each step's flags, bit 6).
    fn reachable(&self, memory: &DecoderMemory<'_>, dx: i32, dy: i32) -> Option<u8> {
        let id = self.screen_id(memory, dx, dy)?;
        let mut step = 0;
        while step != dx {
            let (joint, next) = if dx > 0 { (step + 1, step + 1) } else { (step, step - 1) };
            self.screen_id(memory, next, dy)?;
            if self.screen_flags(memory, joint, dy) & 0x40 == 0 {
                return None;
            }
            step = next;
        }
        Some(id)
    }

    /// The tile and sub-palette at world tile column `x` of the row at world line `y`.
    fn tile(&self, memory: &DecoderMemory<'_>, x: i32, y: i32) -> Option<(u8, u8)> {
        let dx = (x >> 5) - self.screen_x;
        let dy = y.div_euclid(240) - self.screen_y;
        let screen = self.reachable(memory, dx, dy)?;
        let (column, line) = (x & 31, y.rem_euclid(240) >> 3);
        let cell = u16::try_from((line >> 2) * 8 + (column >> 2)).ok()?;
        let layout = 0x7FC0u16.checked_add(u16::from(screen) * 64)?;
        let block = banked(memory, self.layout_bank, layout.checked_add(cell)?)?;
        let quarter = u16::try_from(((line >> 1) & 1) * 2 + ((column >> 1) & 1)).ok()?;
        let metatile = banked(memory, self.tile_bank, 0xB6E0 + u16::from(block) * 4 + quarter)?;
        let corner = u16::try_from((line & 1) * 0x200 + (column & 1) * 0x100).ok()?;
        let tile = banked(memory, self.tile_bank, 0xBAE0 + corner + u16::from(metatile))?;
        let palette = banked(memory, self.tile_bank, 0xBEE0 + u16::from(metatile))? & 3;
        Some((tile, palette))
    }
}

/// A byte of the fixed bank (the last 16 KiB of PRG-ROM) at CPU `address` (`$C000`-`$FFFF`).
fn fixed(memory: &DecoderMemory<'_>, address: u16) -> Option<u8> {
    let offset = usize::from(address.checked_sub(0xC000)?);
    let start = memory.prg_rom.len().checked_sub(0x4000)?;
    memory.prg_rom.get(start + offset).copied()
}

/// A byte of PRG bank `bank` (16 KiB) at CPU `address` (`$8000`-`$BFFF`).
fn banked(memory: &DecoderMemory<'_>, bank: usize, address: u16) -> Option<u8> {
    let offset = usize::from(address.checked_sub(0x8000)?);
    if offset >= 0x4000 {
        return None;
    }
    memory.prg_rom.get(bank * 0x4000 + offset).copied()
}

fn ram_word(memory: &DecoderMemory<'_>, address: u16) -> u16 {
    u16::from(memory.ram(address)) | (u16::from(memory.ram(address + 1)) << 8)
}
