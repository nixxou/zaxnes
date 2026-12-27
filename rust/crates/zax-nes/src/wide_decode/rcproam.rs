//! R.C. Pro-Am (USA): the margins of a race, from the track's own map.
//!
//! The track drawers of bank 0, `$9A4E` (a row) and `$9BD6` (a column), read for a plane point
//! (px, py), px the camera across `$33:$32` plus an offset and py the camera down `$37:$36`
//! (the PPU scroll is `$32` across and `$0401` = `$37:$36` modulo 240 down, `$AFFE`):
//!
//! - its cell of 256 x 128 pixels: the byte of the track's map in RAM at `$064C` +
//!   `$9BC8[py >> 7]` + (px >> 8), 13 cells to a row, 14 rows;
//! - the cell's two halves of 128 pixels: the word `$E6FA[cell]` (high byte `$E729`), then the
//!   byte at + ((px >> 7) & 1);
//! - that half's 4 x 4 blocks of 32 pixels: the word `$E7B6[half]` (high byte `$E7F8`), then the
//!   byte at + ((py >> 5) & 3) x 4 + ((px >> 5) & 3);
//! - the tile: the word at `$9B1D` + ((py >> 3) & 3) x 8 + ((px >> 3) & 3) x 2 points to a table
//!   that the block's byte indexes.
//!
//! The track is in the first of the cartridge's two nametable pages (AxROM, one screen at a
//! time), its rows modulo 240; the status bar under the sprite 0 split is in the other page. The
//! track's attribute bytes are all 0: one sub-palette. The decoder places each row from the
//! PPU's own scroll (the row's address and fine scroll, resolved against the camera in RAM) and
//! keeps it only when its visible columns are the track's (the self-check: the title, the menus,
//! the status bar and the results keep empty margins).

use super::{resolve_ring, BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// Where a cell's two halves are.
enum Halves {
    /// A pointer per cell, its low and high bytes in two tables (the first builds).
    Tables { low: u16, high: u16 },
    /// Two bytes per cell from a base (Rev 1: `$064C`'s byte x 2 + the base, `$968D`).
    Inline(u16),
}

/// The decoder of one build: where its track tables are (the RAM is the same in every build).
pub struct RcProAm {
    map_rows: u16,
    halves: Halves,
    blocks_low: u16,
    blocks_high: u16,
    tile_tables: u16,
    /// The status bar's first line (the sprite 0 split under the track).
    play_bottom: i32,
}

/// CRC-32 of the USA build's data (iNES header excluded).
pub const SOURCE_CRC: u32 = 0xDD06_2F9C;
/// The European build (PAL, AxROM): the cells' tables 5 bytes further.
pub const EUROPE_CRC: u32 = 0xE5A9_72BE;
/// The USA's Rev 1 (MMC1, 32 KiB of PRG, CHR-ROM): the track code rewritten a little lower.
pub const REV1_CRC: u32 = 0xAAED_295C;
/// The European Rev 1 (PAL, MMC1).
pub const EUROPE_REV1_CRC: u32 = 0x4693_1EA0;

/// The USA build.
pub const USA: RcProAm = RcProAm {
    map_rows: 0x9BC8,
    halves: Halves::Tables {
        low: 0xE6FA,
        high: 0xE729,
    },
    blocks_low: 0xE7B6,
    blocks_high: 0xE7F8,
    tile_tables: 0x9B1D,
    play_bottom: 168,
};

/// The European build.
pub const EUROPE: RcProAm = RcProAm {
    map_rows: 0x9BC8,
    halves: Halves::Tables {
        low: 0xE6FF,
        high: 0xE72E,
    },
    blocks_low: 0xE7BB,
    blocks_high: 0xE7FD,
    tile_tables: 0x9B1D,
    play_bottom: 168,
};

/// The USA's Rev 1.
pub const REV1: RcProAm = RcProAm {
    map_rows: 0x9717,
    halves: Halves::Inline(0xDC7D),
    blocks_low: 0xDCDB,
    blocks_high: 0xDD1D,
    tile_tables: 0x966B,
    play_bottom: 179,
};

/// The European Rev 1.
pub const EUROPE_REV1: RcProAm = RcProAm {
    map_rows: 0x9717,
    halves: Halves::Inline(0xDC82),
    blocks_low: 0xDCE0,
    blocks_high: 0xDD22,
    tile_tables: 0x966B,
    play_bottom: 182,
};

const GAME_MODE: u16 = 0x000D;
const MODE_RACE: u8 = 2;
const CAMERA_X: u16 = 0x0032;
const CAMERA_Y: u16 = 0x0036;
const MAP: u16 = 0x064C;
/// Cells across and down.
const CELLS_ACROSS: i32 = 13;
const CELLS_DOWN: i32 = 14;
/// How many of a row's 32 visible columns must show the track.
const CENTRE_MATCHES: usize = 28;
/// How many of them must be other tiles than $00 out of a race.
const DRAWN_MATCHES: usize = 4;
/// The pause's modes (the race's picture kept).
const PAUSE_MODES: core::ops::RangeInclusive<u8> = 0x12..=0x1C;

/// Whether the game is in a race or its pause.
fn racing(memory: &DecoderMemory<'_>) -> bool {
    let mode = memory.ram(GAME_MODE);
    mode == MODE_RACE || PAUSE_MODES.contains(&mode)
}

impl MarginDecoder for RcProAm {
    fn decode_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        if row.coarse_y() >= 30 {
            return true;
        }
        let Some(py) = row_line(memory, row) else {
            return true;
        };
        let camera_x = word(memory, CAMERA_X);
        let left = resolve_ring(i32::from(row.coarse_x()), 32, camera_x >> 3);
        let mut matching = 0;
        let mut drawn = 0;
        for column in 0..32 {
            let shown = (memory.nametable)(nametable_address(*row, column));
            if self.tile(memory, (left + column) * 8, py) == Some(shown) {
                matching += 1;
                drawn += usize::from(shown != 0);
            }
        }
        // Tile $00 is the grass and every menu's blank alike: a row of it proves nothing but in
        // a race (or its pause), the map's other tiles otherwise.
        if matching < CENTRE_MATCHES || (drawn < DRAWN_MATCHES && !racing(memory)) {
            return true;
        }
        for column in columns {
            if let Some(tile) = self.tile(memory, (left + column) * 8, py) {
                out.push(DecodedTile {
                    column,
                    tile,
                    palette: 0,
                });
            }
        }
        true
    }

    /// The game hides the leftmost 8 pixels and draws the column coming in there.
    fn decodes_masked_column(&self) -> bool {
        true
    }

    /// The rows the PPU kept none of: the screen's first, under a fine scroll past 1, and the
    /// rows above it in a vertical margin, from the same map (the self-check on the nametable's
    /// row as for the others). Not under the status bar's split (line 168), whose page is not
    /// the track's.
    fn decode_extra_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        // Such a row's nametable reads take the page the frame ended on (the status bar's): no
        // self-check, the race's mode instead (2: the race frame, the track on the screen).
        if row.line >= self.play_bottom || row.coarse_y() >= 30 || memory.ram(GAME_MODE) != MODE_RACE {
            return false;
        }
        let Some(py) = row_line(memory, row) else {
            return false;
        };
        let left = resolve_ring(i32::from(row.coarse_x()), 32, word(memory, CAMERA_X) >> 3);
        for column in columns {
            if let Some(tile) = self.tile(memory, (left + column) * 8, py) {
                out.push(DecodedTile {
                    column,
                    tile,
                    palette: 0,
                });
            }
        }
        true
    }

    fn fills_first_row_margins(&self) -> bool {
        true
    }
}

fn word(memory: &DecoderMemory<'_>, low: u16) -> i32 {
    i32::from(memory.ram(low)) | (i32::from(memory.ram(low + 1)) << 8)
}

/// The world line of the top of `row`: its line on the 240-line ring (the PPU's address and fine
/// scroll), resolved against the camera down.
fn row_line(memory: &DecoderMemory<'_>, row: &BackgroundRow) -> Option<i32> {
    let fine = i32::from((row.v >> 12) & 7);
    let ring = i32::from(row.coarse_y()) * 8 + fine;
    let camera_y = word(memory, CAMERA_Y);
    let at_line = resolve_ring(ring, 240, camera_y + row.line);
    Some(at_line - fine)
}

/// A byte of bank 0 (`$8000`-`$FFFF`), the one the game maps while it draws the track.
fn rom(memory: &DecoderMemory<'_>, address: u16) -> Option<u8> {
    memory.prg_rom.get(usize::from(address.checked_sub(0x8000)?)).copied()
}

fn rom_word(memory: &DecoderMemory<'_>, low: u16, high: u16) -> Option<u16> {
    Some(u16::from(rom(memory, low)?) | (u16::from(rom(memory, high)?) << 8))
}

impl RcProAm {
    /// The tile at plane point (`px`, `py`), as the drawers read it.
    fn tile(&self, memory: &DecoderMemory<'_>, px: i32, py: i32) -> Option<u8> {
        if px < 0 || py < 0 || (px >> 8) >= CELLS_ACROSS || (py >> 7) >= CELLS_DOWN {
            return None;
        }
        let row_start = rom(memory, self.map_rows + u16::try_from(py >> 7).ok()?)?;
        let cell = row_start.wrapping_add(u8::try_from(px >> 8).ok()?);
        let cell = u16::from(memory.ram(MAP + u16::from(cell)));
        let halves = match self.halves {
            Halves::Tables { low, high } => rom_word(memory, low + cell, high + cell)?,
            Halves::Inline(base) => base.wrapping_add((cell * 2) & 0xFF),
        };
        let half = u16::from(rom(memory, halves.wrapping_add(u16::try_from((px >> 7) & 1).ok()?))?);
        let blocks = rom_word(memory, self.blocks_low + half, self.blocks_high + half)?;
        let within = u16::try_from(((py >> 5) & 3) * 4 + ((px >> 5) & 3)).ok()?;
        let block = rom(memory, blocks.wrapping_add(within))?;
        let table_at =
            self.tile_tables + u16::try_from(((py >> 3) & 3) * 8 + ((px >> 3) & 3) * 2).ok()?;
        let table = rom_word(memory, table_at, table_at + 1)?;
        rom(memory, table.wrapping_add(u16::from(block)))
    }
}

/// The nametable address of screen column `column` (0 = the left edge) of `row` (one screen).
fn nametable_address(row: BackgroundRow, column: i32) -> u16 {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // 0..32.
    let plane = (i32::from(row.coarse_x()) + column).rem_euclid(32) as u16;
    0x2000 | (u16::from(row.coarse_y()) << 5) | plane
}
