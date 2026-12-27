//! Double Dragon (USA): the margins of every stage, from the game's own screen data.
//!
//! A stage is mission `$3D`, area `$3E`: the index `$3D` x 8 + `$3E` x 2 into three tables of
//! the fixed bank (`sub_C991`): `$C000` the address of the stage's grid of screens (8 a row),
//! `$C01E` the 16 KiB PRG bank of its screens, `$C03C` the address of its CHR-bank table, which
//! follows the grid (so the grid's size is the distance between the two). A screen's byte of the
//! grid is an offset into the bank's table at `$8000`: the address of its 30 rows' addresses
//! (`$8000` + the byte), then the address of its 64 attribute bytes (`$8002`), a nametable's
//! layout (`sub_CA03`). The rows are kept from the bottom up: row 0 is the screen's lowest, at
//! nametable row 29, and the world's y counts up from the stage's bottom (`sub_C9D1` divides it
//! by 240: the screen, the row).
//!
//! The camera is at `$DB`-`$DE` (x, then y); the PPU's scroll is the camera less `$39`
//! (`sub_EC5E`). The game scrolls a plane of two nametables one above the other (horizontal
//! mirroring), the world's row y at the ring row y mod 60: ring row 0 at `$2BA0`, 29 at `$2800`,
//! 30 at `$23A0`, 59 at `$2000` (`tbl_C127`, `tbl_C163`): the margins would repeat the screen.
//! The decoder places each row by its nametable row against the camera's and checks itself
//! against the centre: a row of which too few columns show the screen (the status bar under the
//! raster split, the title, the "Mission" cards, the menus) keeps empty margins. Past the stage's
//! screens the margins are empty.

use super::{BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// The decoder (the USA build).
pub struct DoubleDragon;

/// The decoder of Double Dragon (USA).
pub static DOUBLE_DRAGON: DoubleDragon = DoubleDragon;

/// CRC-32 of the USA build's data (PRG-ROM and CHR-ROM, iNES header excluded).
pub const SOURCE_CRC: u32 = 0x0F1C_C048;
/// CRC-32 of the Japanese build's data (Double Dragon - Sou Setsu Ryuu): the same code and tables
/// (its title screen's row table and CHR differ, which the decoder reads from the ROM as it is).
pub const SOURCE_CRC_JAPAN: u32 = 0x6DCE_4B23;
/// CRC-32 of the European build's data (PAL) and of its Virtual Console release: the same stage and
/// screen tables (the code that reads them moved).
pub const SOURCE_CRC_EUROPE: u32 = 0xA1A0_C13F;
pub const SOURCE_CRC_EUROPE_VC: u32 = 0x6F76_49BD;

const MISSION: u16 = 0x003D;
const AREA: u16 = 0x003E;
const CAMERA_X: u16 = 0x00DB;
const CAMERA_Y: u16 = 0x00DD;
/// The PPU's scroll is the camera less this byte (`$FD` = `$DB` - `$39`).
const SCROLL_SHIFT: u16 = 0x0039;

/// In the fixed bank (`$C000`): the stages' grids, banks and CHR tables, 15 words or bytes each.
const GRIDS: u16 = 0xC000;
const BANKS: u16 = 0xC01E;
const CHR_TABLES: u16 = 0xC03C;
const STAGES: u16 = 0x1E;
const GRID_WIDTH: usize = 8;
const SCREEN_ROWS: usize = 30;

/// How many of a row's 32 centre columns must show the screen.
const CENTRE_MATCHES: usize = 6;

impl MarginDecoder for DoubleDragon {
    fn decode_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        let Some(stage) = Stage::of(memory) else {
            return true;
        };
        if row.coarse_y() >= 30 {
            return true;
        }
        let camera_x = i32::from(memory.ram(CAMERA_X)) | (i32::from(memory.ram(CAMERA_X + 1)) << 8);
        let camera_y = i32::from(memory.ram(CAMERA_Y)) | (i32::from(memory.ram(CAMERA_Y + 1)) << 8);
        let scroll_x = camera_x - i32::from(memory.ram(SCROLL_SHIFT));
        // The ring row of this nametable row; the picture's top shows the world's row
        // camera_y / 8 + 29, a row lower each 8 lines.
        let ring = (1 - i32::from(row.nametable_y())) * 30 + 29 - i32::from(row.coarse_y());
        let expected = ((camera_y + 239 - row.line) >> 3).max(0);
        let tile_row = expected + (ring - expected + 30).rem_euclid(60) - 30;
        let camera_column = scroll_x >> 3;
        let left = camera_column
            + (i32::from(row.coarse_x()) - camera_column + 16).rem_euclid(32)
            - 16;
        let matching = (0..32)
            .filter(|&column| {
                stage
                    .tile(memory, left + column, tile_row)
                    .is_some_and(|(tile, _)| (memory.nametable)(nametable_address(*row, column)) == tile)
            })
            .count();
        if matching < CENTRE_MATCHES {
            return true;
        }
        for column in columns {
            if let Some((tile, palette)) = stage.tile(memory, left + column, tile_row) {
                out.push(DecodedTile {
                    column,
                    tile,
                    palette,
                });
            }
        }
        true
    }

    /// The game hides the leftmost 8 pixels (`$FE` = `$18`) and keeps there the column it draws
    /// next when scrolling right.
    fn decodes_masked_column(&self) -> bool {
        true
    }
}

/// A byte of the fixed bank (`$C000`-`$FFFF`).
fn fixed(memory: &DecoderMemory<'_>, address: u16) -> Option<u8> {
    let base = memory.prg_rom.len().checked_sub(0x4000)?;
    memory
        .prg_rom
        .get(base + usize::from(address.checked_sub(0xC000)?))
        .copied()
}

fn fixed_word(memory: &DecoderMemory<'_>, address: u16) -> Option<u16> {
    Some(u16::from(fixed(memory, address)?) | (u16::from(fixed(memory, address.wrapping_add(1))?) << 8))
}

/// A byte of 16 KiB PRG bank `bank` at CPU `address` (`$8000`-`$BFFF`).
fn banked(memory: &DecoderMemory<'_>, bank: u8, address: u16) -> Option<u8> {
    if !(0x8000..0xC000).contains(&address) {
        return None;
    }
    memory
        .prg_rom
        .get(usize::from(bank) * 0x4000 + usize::from(address - 0x8000))
        .copied()
}

fn banked_word(memory: &DecoderMemory<'_>, bank: u8, address: u16) -> Option<u16> {
    Some(u16::from(banked(memory, bank, address)?) | (u16::from(banked(memory, bank, address.wrapping_add(1))?) << 8))
}

/// The stage in play: its grid's address and size, its screens' bank.
struct Stage {
    grid: u16,
    size: u16,
    bank: u8,
}

impl Stage {
    fn of(memory: &DecoderMemory<'_>) -> Option<Self> {
        let index = u16::from(memory.ram(MISSION)) * 8 + u16::from(memory.ram(AREA)) * 2;
        if index >= STAGES {
            return None;
        }
        let grid = fixed_word(memory, GRIDS + index)?;
        let chr = fixed_word(memory, CHR_TABLES + index)?;
        if grid < 0xC000 || chr <= grid {
            return None;
        }
        Some(Self {
            grid,
            size: chr - grid,
            bank: fixed(memory, BANKS + index)?,
        })
    }

    /// The tile and palette at the stage's tile column `x`, row `y` (from the bottom); none past
    /// its screens.
    fn tile(&self, memory: &DecoderMemory<'_>, x: i32, y: i32) -> Option<(u8, u8)> {
        if x < 0 || y < 0 {
            return None;
        }
        let (screen_x, screen_y) = (usize::try_from(x >> 5).ok()?, usize::try_from(y).ok()? / SCREEN_ROWS);
        if screen_x >= GRID_WIDTH {
            return None;
        }
        let index = u16::try_from(screen_y * GRID_WIDTH + screen_x).ok()?;
        if index >= self.size {
            return None;
        }
        let screen = u16::from(fixed(memory, self.grid + index)?);
        let rows = banked_word(memory, self.bank, 0x8000 + screen)?;
        let attributes = banked_word(memory, self.bank, 0x8002 + screen)?;
        let (column, line) = (usize::try_from(x & 31).ok()?, usize::try_from(y).ok()? % SCREEN_ROWS);
        let nametable_row = SCREEN_ROWS - 1 - line;
        let row = banked_word(memory, self.bank, rows.checked_add(u16::try_from(line * 2).ok()?)?)?;
        let tile = banked(memory, self.bank, row.checked_add(u16::try_from(column).ok()?)?)?;
        let attribute = u16::try_from((nametable_row >> 2) * 8 + (column >> 2)).ok()?;
        let value = banked(memory, self.bank, attributes.checked_add(attribute)?)?;
        let shift = ((nametable_row >> 1) & 1) * 4 + ((column >> 1) & 1) * 2;
        Some((tile, (value >> shift) & 3))
    }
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
