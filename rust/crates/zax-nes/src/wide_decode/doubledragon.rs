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

/// The decoder: the bank-1 tables of the animated places sit `anim_shift` bytes past the USA's.
pub struct DoubleDragon {
    anim_shift: u16,
}

/// The decoder of Double Dragon (USA, Japan, Europe).
pub static DOUBLE_DRAGON: DoubleDragon = DoubleDragon { anim_shift: 0 };
/// The decoder of the Japanese prototype (Sou Setsu Ryuu, Beta): the same stage tables at
/// `$C000`, its animated places' tables `$2B6` further in bank 1 (`$B9BC`, read at `$CECD`).
pub static DOUBLE_DRAGON_BETA: DoubleDragon = DoubleDragon { anim_shift: 0x02B6 };

/// CRC-32 of the USA build's data (PRG-ROM and CHR-ROM, iNES header excluded).
pub const SOURCE_CRC: u32 = 0x0F1C_C048;
/// CRC-32 of the Japanese build's data (Double Dragon - Sou Setsu Ryuu): the same code and tables
/// (its title screen's row table and CHR differ, which the decoder reads from the ROM as it is).
pub const SOURCE_CRC_JAPAN: u32 = 0x6DCE_4B23;
/// CRC-32 of the European build's data (PAL) and of its Virtual Console release: the same stage and
/// screen tables (the code that reads them moved).
pub const SOURCE_CRC_EUROPE: u32 = 0xA1A0_C13F;
pub const SOURCE_CRC_EUROPE_VC: u32 = 0x6F76_49BD;
/// CRC-32 of the Japanese prototype's data (Sou Setsu Ryuu, Beta): an earlier program.
pub const SOURCE_CRC_BETA: u32 = 0x4146_2D21;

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

/// How many of a row's 32 centre columns must show the screen, blank tiles not counted.
const CENTRE_MATCHES: usize = 6;
/// The blank tile, of the status bar, the cards and the stages alike: a match of it proves
/// nothing.
const BLANK_TILE: u8 = 0x00;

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
                    .tile(memory, self.anim_shift, left + column, tile_row)
                    .is_some_and(|(tile, _)| {
                        tile != BLANK_TILE && (memory.nametable)(nametable_address(*row, column)) == tile
                    })
            })
            .count();
        if matching < CENTRE_MATCHES {
            return true;
        }
        for column in columns {
            if let Some((tile, palette)) = stage.tile(memory, self.anim_shift, left + column, tile_row) {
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

    /// At fine x 6 the masked column covers pixels -6 to 1; pixels 2-7, hidden too, are the
    /// screen's column 1, coloured by the incoming column's attribute byte (16 pixels wide):
    /// the decoder draws both (owner's movie of 2026-12-30, frame 251).
    fn redrawn_left_columns(&self) -> i32 {
        2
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
    fn tile(&self, memory: &DecoderMemory<'_>, anim_shift: u16, x: i32, y: i32) -> Option<(u8, u8)> {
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
        let tile = animated_tile(memory, anim_shift, x, y).unwrap_or(tile);
        Some((tile, (value >> shift) & 3))
    }
}

/// In bank 1: the animated places of a stage (`sub_CEBB`): `$B706` + `$3D` x 4 + `$3E` the first
/// of its list at `$B715` (ended by bit 7); per place e, at `$B661` + 4e its width (columns),
/// height (tiles), timer and last frame, at `$B69D` + 4e the address of its frames' table (a
/// frame: a word a column, the column's tiles from the top), at `$B69F` + 4e the address of its
/// columns' nametable addresses, at `$B6D9` + 2e its first column in the stage.
const ANIM_STAGES: u16 = 0xB706;
const ANIM_LISTS: u16 = 0xB715;
const ANIM_SIZES: u16 = 0xB661;
const ANIM_FRAMES: u16 = 0xB69D;
const ANIM_ADDRESSES: u16 = 0xB69F;
const ANIM_COLUMNS: u16 = 0xB6D9;
const ANIM_BANK: u8 = 1;
/// The places' states, a pair of bytes each (`$0446` + 2e): bit 7 animating, bit 6 opening (the
/// frame going up), bits 0-3 the frame; `$CD29` draws the frame then steps it, so while it
/// animates the frame on the screen is the one before.
const ANIM_STATES: u16 = 0x0446;

/// The tile an animated place shows at the stage's tile column `x`, row `y` (from the bottom),
/// its frame as the game last drew it (`$CD29`, bank 1 `$BD81`); none where no place is.
fn animated_tile(memory: &DecoderMemory<'_>, shift: u16, x: i32, y: i32) -> Option<u8> {
    let stage_index = u16::from(memory.ram(MISSION)) * 4 + u16::from(memory.ram(AREA));
    let first_entry = u16::from(banked(memory, ANIM_BANK, (ANIM_STAGES + shift).checked_add(stage_index)?)?);
    if first_entry & 0x80 != 0 {
        return None;
    }
    // The nametable address the game writes this tile at (`tbl_C127`, `tbl_C163`).
    let ring = y.rem_euclid(60);
    let address = if ring < 30 {
        0x2800 + (29 - ring) * 32
    } else {
        0x2000 + (59 - ring) * 32
    } + (x & 31);
    for list in (first_entry..).take(16) {
        let place = banked(memory, ANIM_BANK, (ANIM_LISTS + shift).checked_add(list)?)?;
        if place & 0x80 != 0 {
            return None;
        }
        let entry = u16::from(place) * 4;
        let width = i32::from(banked(memory, ANIM_BANK, (ANIM_SIZES + shift) + entry)?);
        let height = i32::from(banked(memory, ANIM_BANK, (ANIM_SIZES + shift) + entry + 1)?);
        let last_frame = banked(memory, ANIM_BANK, (ANIM_SIZES + shift) + entry + 3)?;
        let first = i32::from(banked(memory, ANIM_BANK, (ANIM_COLUMNS + shift) + u16::from(place) * 2)?);
        let column = x - first;
        if !(0..width).contains(&column) {
            continue;
        }
        let addresses = banked_word(memory, ANIM_BANK, (ANIM_ADDRESSES + shift) + entry)?;
        let top = i32::from(banked_word(memory, ANIM_BANK, addresses.checked_add(u16::try_from(column * 2).ok()?)?)?);
        let below = address - top;
        if below < 0 || below % 32 != 0 || below / 32 >= height {
            continue;
        }
        let record = memory.ram(ANIM_STATES + u16::from(place) * 2);
        let frame = record & 0x0F;
        let shown = if record & 0x80 == 0 {
            frame
        } else if record & 0x40 != 0 {
            frame.saturating_sub(1)
        } else {
            (frame + 1).min(last_frame)
        };
        let frames = banked_word(memory, ANIM_BANK, (ANIM_FRAMES + shift) + entry)?;
        let columns = banked_word(memory, ANIM_BANK, frames.checked_add(u16::from(shown) * 2)?)?;
        let tiles = banked_word(memory, ANIM_BANK, columns.checked_add(u16::try_from(column * 2).ok()?)?)?;
        return banked(memory, ANIM_BANK, tiles.checked_add(u16::try_from(below / 32).ok()?)?);
    }
    None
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
