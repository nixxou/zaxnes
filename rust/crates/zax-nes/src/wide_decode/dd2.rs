//! Double Dragon II: The Revenge (USA): the margins of every mission, from the game's own screen
//! data.
//!
//! A mission (`$0422`) is a grid of screens 4 wide, its screen numbers at the address of the
//! mission table (`$C933` of the fixed bank, a word a mission). A screen's entry is 10 bytes at
//! `$C9D8` + 10 x its number: the address of its 30 rows' addresses, the address of its 64
//! attribute bytes (none for the still screens the game draws whole: the chopper, the undersea
//! base's end, the trap rooms), its palette, its 4 background CHR banks, the 16 KiB PRG bank of its
//! data (bit 7: in CHR-ROM, a still screen). A row is 32 tiles; the attribute bytes are a
//! nametable's (`sub_C1D9`, `sub_C326` of the fixed bank).
//!
//! The camera is at `$D0`-`$D3` (x, then y in pixels, the screens 240 lines apart,
//! `sub_C8FE`; y counts up from the mission's bottom, the grid's first row of screens being the
//! lowest, and is the view's bottom line, `sub_DEDA`). The game scrolls a plane of two nametables one above the other (horizontal
//! mirroring), an even screen row in the lower one: the margins would repeat the screen. The
//! decoder places each row by its nametable row against the camera's and checks itself against
//! the centre: a row of which too few columns show the screen (the status bar, the title, the
//! still screens) keeps empty margins. Past the mission's screens the margins are empty.

use super::{BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// The decoder (the USA build).
pub struct DoubleDragon2;

/// The decoder of Double Dragon II: The Revenge (USA).
pub static DOUBLE_DRAGON_2: DoubleDragon2 = DoubleDragon2;

/// CRC-32 of the USA build's data (PRG-ROM and CHR-ROM, iNES header excluded).
pub const SOURCE_CRC: u32 = 0x13C7_74DD;
/// CRC-32 of the USA Rev 1's data: the same mission and screen tables.
pub const SOURCE_CRC_REV1: u32 = 0x8A64_0AEF;
/// CRC-32 of the European build's data (PAL): the same mission and screen tables.
pub const SOURCE_CRC_EUROPE: u32 = 0xAEB2_D754;
/// CRC-32 of the Japanese build's data (Sou Setsu Ryuu II): the same mission and screen tables.
pub const SOURCE_CRC_JAPAN: u32 = 0xA665_96D9;

const MISSION: u16 = 0x0422;
const CAMERA_X: u16 = 0x00D0;
const CAMERA_Y: u16 = 0x00D2;

/// In the fixed bank (`$C000`): the missions' grids and the screens' entries.
const MISSION_TABLE: u16 = 0xC933;
const MISSIONS: u8 = 15;
const SCREEN_ENTRIES: u16 = 0xC9D8;
const GRIDS_END: u16 = 0xC997;
const GRID_WIDTH: usize = 4;
const STILL_SCREEN: u8 = 0x80;

/// How many of a row's 32 centre columns must show the screen.
const CENTRE_MATCHES: usize = 6;

impl MarginDecoder for DoubleDragon2 {
    fn redrawn_left_columns(&self) -> i32 {
        // The game scrolls a plane one nametable wide and draws its columns two at a time ahead
        // of the right edge (`sub_C1D9` tiles, `sub_C326` attributes): the nametable under the
        // screen's columns 0-1 holds the view's 32-33, hidden by the game's left clip of 8 pixels
        // (`$E8` = $18), and the wide picture shows them (owner's movie of 2026-12-30, frame 338).
        2
    }

    fn decode_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        let Some(mission) = Mission::of(memory) else {
            return true;
        };
        let camera_x = i32::from(memory.ram(CAMERA_X)) | (i32::from(memory.ram(CAMERA_X + 1)) << 8);
        let camera_y = i32::from(memory.ram(CAMERA_Y)) | (i32::from(memory.ram(CAMERA_Y + 1)) << 8);
        // The camera's y counts up from the mission's bottom: its grid's row 0 is the lowest
        // screen row (`sub_C8FE`), and the scroll (`sub_DEDA`) divides camera y + 239, the
        // height of the view's top line, by 240: the quotient is the screen row (even ones in
        // the lower nametable), 239 less the rest the line in it, counted down from its top.
        // Until 2026-12-31 the decoder took y as growing down from the grid's row 0: right on
        // the bottom screen row only, the rows of the others empty while the camera climbed
        // (owner's movie of 2026-12-31, the ladder of mission 1, frames 178 and 358).
        if row.coarse_y() >= 30 {
            return true;
        }
        let line = i32::from(row.coarse_y());
        // The height of the row's line (the PPU keeps a row on the line its fine Y is 1, the
        // row's top being one line above), and the screen row of that parity it is nearest in.
        let height = camera_y + 239 - row.line;
        let parity = 1 - i32::from(row.nametable_y());
        let screen = |screen_row: i32| (screen_row * 240 + 238 - line * 8 - height).abs();
        let nearest = (height + line * 8 - 238).div_euclid(240);
        let screen_row = (nearest - 1..=nearest + 2)
            .filter(|candidate| candidate.rem_euclid(2) == parity)
            .min_by_key(|&candidate| screen(candidate))
            .unwrap_or(nearest);
        if screen_row < 0 {
            return true;
        }
        let tile_row = screen_row * 30 + line;
        let camera_column = camera_x >> 3;
        let left = camera_column
            + (i32::from(row.coarse_x()) - camera_column + 16).rem_euclid(32)
            - 16;
        let matching = (0..32)
            .filter(|&column| {
                mission
                    .tile(memory, left + column, tile_row)
                    .is_some_and(|(tile, _)| (memory.nametable)(nametable_address(*row, column)) == tile)
            })
            .count();
        if matching < CENTRE_MATCHES {
            return true;
        }
        for column in columns {
            if let Some((tile, palette)) = mission.tile(memory, left + column, tile_row) {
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

/// A word of 16 KiB PRG bank `bank` at CPU `address` (`$8000`-`$BFFF`): the PRG offset.
fn banked(memory: &DecoderMemory<'_>, bank: u8, address: u16) -> Option<usize> {
    (0x8000..0xC000)
        .contains(&address)
        .then(|| usize::from(bank) * 0x4000 + usize::from(address - 0x8000))
        .filter(|&offset| offset < memory.prg_rom.len())
}

/// The mission in play: its grid's address and length.
struct Mission {
    grid: u16,
    length: u16,
}

impl Mission {
    fn of(memory: &DecoderMemory<'_>) -> Option<Self> {
        let mission = memory.ram(MISSION);
        if mission >= MISSIONS {
            return None;
        }
        let grid = fixed_word(memory, MISSION_TABLE + u16::from(mission) * 2)?;
        // The grid ends where the next mission's starts (the last at sub_C997).
        let next = (u16::from(mission) + 1..u16::from(MISSIONS))
            .filter_map(|other| fixed_word(memory, MISSION_TABLE + other * 2))
            .find(|&other| other > grid)
            .unwrap_or(GRIDS_END);
        Some(Self {
            grid,
            length: next.checked_sub(grid)?,
        })
    }

    /// The tile and palette at the mission's tile column `x`, row `y`; none past its screens.
    fn tile(&self, memory: &DecoderMemory<'_>, x: i32, y: i32) -> Option<(u8, u8)> {
        if x < 0 || y < 0 {
            return None;
        }
        let (screen_x, screen_y) = (usize::try_from(x >> 5).ok()?, usize::try_from(y / 30).ok()?);
        if screen_x >= GRID_WIDTH {
            return None;
        }
        let index = u16::try_from(screen_y * GRID_WIDTH + screen_x).ok()?;
        if index >= self.length {
            return None;
        }
        let screen = fixed(memory, self.grid + index)?;
        let entry = SCREEN_ENTRIES + u16::from(screen) * 10;
        let rows = fixed_word(memory, entry)?;
        let attributes = fixed_word(memory, entry + 2)?;
        let bank = fixed(memory, entry + 9)?;
        if attributes == 0 || bank & STILL_SCREEN != 0 {
            return None;
        }
        let (column, line) = (usize::try_from(x & 31).ok()?, usize::try_from(y % 30).ok()?);
        let row_at = banked(memory, bank, rows.checked_add(u16::try_from(line * 2).ok()?)?)?;
        let row = u16::from(*memory.prg_rom.get(row_at)?)
            | (u16::from(*memory.prg_rom.get(row_at + 1)?) << 8);
        let tile_at = banked(memory, bank, row.checked_add(u16::try_from(column).ok()?)?)?;
        let tile = *memory.prg_rom.get(tile_at)?;
        let attribute = u16::try_from((line >> 2) * 8 + (column >> 2)).ok()?;
        let attribute_at = banked(memory, bank, attributes.checked_add(attribute)?)?;
        let value = *memory.prg_rom.get(attribute_at)?;
        let shift = ((line >> 1) & 1) * 4 + ((column >> 1) & 1) * 2;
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
