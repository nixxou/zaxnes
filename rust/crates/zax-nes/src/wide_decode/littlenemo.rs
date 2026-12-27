//! Little Nemo: The Dream Master (USA): the margins of a dream, from the game's own level map.
//!
//! The play loop (fixed bank `$D0AB`) puts bank 0 at `$A000` (`LDX #$00 / JSR $FCB0`) and calls
//! its strip drawer `$B6B2`: a row of 32 tiles when the camera moves down or up (`$B6B7`-`$B8B9`,
//! the camera down `$58:$59` against the row tracker `$61:$62`), a column when it moves across
//! (`$B8BC`-, the camera across `$55:$56` against `$5F:$60`). Both read, for the world pixel
//! (x across, y down, 16 bits each), from the dream's 8 KiB bank at `$8000` (`$4A`, MMC3 R6):
//!
//! - the screen (256 x 256 pixels): the byte at the word `$6D` plus
//!   `((x_high >> 1) & 8 | y_high) << 4 | (x_high & 15)`; `$FF` is no screen (tile 0, `$B784`);
//! - its 32x32 block: the byte at `$8900 + 64 x screen + (y & $E0) / 4 + (x & $FF) / 32`;
//! - the block's 16x16 metatile: the page `$85` + 2 (y bit 4) + 1 (x bit 4), at the block;
//! - the metatile's tile: the page `$80` + 2 (y bit 3) + 1 (x bit 3), at the metatile (`$B861`);
//!   its colours: bits 6-7 of `$8400` + the metatile (`$BADF`);
//! - a metatile of kind 6 (`$8400` low nibble) whose place (`(y & $F0) | (x & $FF) >> 4`, and
//!   the screen's index in the map) is in the list at `$06A2` (`$9D` bytes, two an entry) shows
//!   the four tiles at `$9E`-`$A1` instead (a lock opened: `$B7F7`-`$B83F`).
//!
//! The nametable row of a world pixel down is `(table[y >> 4] | (y & 15)) >> 3`, the table at the
//! word `$67` (rows modulo 240); the game writes every row and column into the nametable at
//! `$2000` and the same into rows 0-23 of `$2800` (the NMI, `$F51A`/`$F594`), whose rows 24-29 hold
//! the status bar under the IRQ split; the mirroring is horizontal, the columns modulo 32.
//!
//! Only the area's screens are drawn: across `$69`-`$6A`, down `$6B`-`$6C` (the bounds of the
//! camera and of the spawn scan, `$D36C`-`$D392`); the map past them is another area.
//!
//! The decoder reads the map for each margin column of a row, at the world row whose nametable row
//! is the row's nearest the camera down, and keeps a row only when its visible columns are the
//! dream's (the self-check against the centre: the title, the maps, the dialogues and the status
//! bar keep empty margins).

use super::{resolve_ring, BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// The decoder of one build: where its zero page keeps the opened locks.
pub struct LittleNemo {
    changed_count: u16,
    changed_tiles: u16,
}

/// The USA build.
pub const USA: LittleNemo = LittleNemo {
    changed_count: 0x009D,
    changed_tiles: 0x009E,
};

/// The European and Japanese builds (*Pajama Hero Nemo*): the same map and drawer, their zero
/// page one byte lower than the USA's from `$7B` up (the count `$9C`, the tiles `$9D`-`$A0`).
pub const EUROPE_JAPAN: LittleNemo = LittleNemo {
    changed_count: 0x009C,
    changed_tiles: 0x009D,
};

/// CRC-32 of the USA build's data (iNES header excluded).
pub const SOURCE_CRC: u32 = 0x5B4B_6056;
/// The same of the European build (PAL).
pub const SOURCE_CRC_EUROPE: u32 = 0xE0FF_FBD2;
/// The same of *Pajama Hero Nemo* (Japan).
pub const SOURCE_CRC_JAPAN: u32 = 0x3BE9_1A23;

const CAMERA_X_HIGH: u16 = 0x0055;
const CAMERA_X: u16 = 0x0056;
const CAMERA_Y_HIGH: u16 = 0x0058;
const CAMERA_Y: u16 = 0x0059;
/// The dream's data bank, at `$8000` (the copy of MMC3 R6, `$FCA3`).
const BANK_8000: u16 = 0x004A;
/// The bank the play loop puts at `$A000` before its drawer (`$D0BA`).
const BANK_A000: usize = 0;
const ROW_TABLE: u16 = 0x0067;
const MAP: u16 = 0x006D;
const CHANGED_LIST: u16 = 0x06A2;
/// The area's screens: across `$69`-`$6A`, down `$6B`-`$6C` (the spawn scan's bounds,
/// `$D36C`-`$D392`, and the camera's): the map past them is another area, never shown.
const SCREEN_X_MIN: u16 = 0x0069;
const SCREEN_X_MAX: u16 = 0x006A;
const SCREEN_Y_MIN: u16 = 0x006B;
const SCREEN_Y_MAX: u16 = 0x006C;
/// The status bar's split is on (the IRQ, `$F826`): off on the title and the story screens.
const SPLIT_ON: u16 = 0x0015;
/// How many of a row's 32 visible columns must show the dream.
const CENTRE_MATCHES: usize = 26;

impl MarginDecoder for LittleNemo {
    fn decode_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        let coarse_y = i32::from(row.coarse_y());
        // The status bar (rows 24-29 of $2800) and the rows past a nametable.
        if coarse_y >= 30 || (row.nametable_y() == 1 && coarse_y >= 24) {
            return true;
        }
        if memory.ram(SPLIT_ON) == 0 {
            return true;
        }
        let dream = Dream::of(memory, self);
        let camera_x = word(memory, CAMERA_X, CAMERA_X_HIGH);
        let camera_y = word(memory, CAMERA_Y, CAMERA_Y_HIGH);
        // The world row down whose nametable row is this one, the nearest the line's.
        let estimate = (camera_y + row.line.max(0)) >> 3;
        let Some(y) = (0..8)
            .flat_map(|d| [estimate - d, estimate + d])
            .find(|&r| r >= 0 && dream.nametable_row(memory, r * 8) == Some(coarse_y))
        else {
            return true;
        };
        let y = y * 8;
        let left = resolve_ring(i32::from(row.coarse_x()), 32, camera_x >> 3) * 8;
        let matching = (0..32)
            .filter(|&column| {
                dream.tile(memory, left + column * 8, y).is_some_and(|(tile, _)| {
                    (memory.nametable)(nametable_address(*row, column)) == tile
                })
            })
            .count();
        if matching < CENTRE_MATCHES {
            return true;
        }
        for column in columns {
            if let Some((tile, palette)) = dream.tile(memory, left + column * 8, y) {
                out.push(DecodedTile {
                    column,
                    tile,
                    palette,
                });
            }
        }
        true
    }

    fn decodes_masked_column(&self) -> bool {
        // The game hides the left 8 pixels ($19 = $18) and draws the column coming in there.
        true
    }
}

fn word(memory: &DecoderMemory<'_>, low: u16, high: u16) -> i32 {
    i32::from(memory.ram(low)) | (i32::from(memory.ram(high)) << 8)
}

/// The dream on screen, from its pointers in RAM.
struct Dream {
    map: u16,
    rows: u16,
    bank: usize,
    across: (u16, u16),
    down: (u16, u16),
    changed_count: u16,
    changed_tiles: u16,
}

impl Dream {
    fn of(memory: &DecoderMemory<'_>, build: &LittleNemo) -> Self {
        let pointer =
            |address: u16| u16::from(memory.ram(address)) | (u16::from(memory.ram(address + 1)) << 8);
        Self {
            map: pointer(MAP),
            rows: pointer(ROW_TABLE),
            bank: usize::from(memory.ram(BANK_8000)),
            changed_count: build.changed_count,
            changed_tiles: build.changed_tiles,
            across: (u16::from(memory.ram(SCREEN_X_MIN)), u16::from(memory.ram(SCREEN_X_MAX))),
            down: (u16::from(memory.ram(SCREEN_Y_MIN)), u16::from(memory.ram(SCREEN_Y_MAX))),
        }
    }

    /// A byte as the drawer reads it: the dream's bank at `$8000`, bank 0 at `$A000`, the fixed
    /// banks at `$C000`.
    fn data(&self, memory: &DecoderMemory<'_>, address: u16) -> Option<u8> {
        let banks = (memory.prg_rom.len() / 0x2000).max(2);
        let bank = match address {
            0x8000..=0x9FFF => self.bank % banks,
            0xA000..=0xBFFF => BANK_A000,
            0xC000..=0xDFFF => banks - 2,
            0xE000..=0xFFFF => banks - 1,
            _ => return None,
        };
        memory.prg_rom.get(bank * 0x2000 + usize::from(address & 0x1FFF)).copied()
    }

    /// The nametable row of world pixel `y` down (`$B72E`-`$B738`).
    fn nametable_row(&self, memory: &DecoderMemory<'_>, y: i32) -> Option<i32> {
        let y = u16::try_from(y).ok()?;
        let start = self.data(memory, self.rows.wrapping_add((y >> 4) & 0xFF))?;
        let fine = u8::try_from(y & 0x0F).ok()?;
        Some(i32::from((start | fine) >> 3))
    }

    /// The tile and palette at world pixel (`x`, `y`) (`$B766`-`$B88B`).
    fn tile(&self, memory: &DecoderMemory<'_>, x: i32, y: i32) -> Option<(u8, u8)> {
        let x = u16::try_from(x).ok()?;
        let y = u16::try_from(y).ok()?;
        let (x_high, y_high) = (x >> 8, y >> 8);
        if x_high > 31 || y_high > 15 {
            return None;
        }
        if !(self.across.0..=self.across.1).contains(&x_high)
            || !(self.down.0..=self.down.1).contains(&y_high)
        {
            return None;
        }
        let index = ((((x_high >> 1) & 8) | y_high) << 4 | (x_high & 15)) & 0xFF;
        let screen = self.data(memory, self.map.wrapping_add(index))?;
        if screen == 0xFF {
            return Some((0, 0));
        }
        let block_at = 0x8900 + u16::from(screen) * 64 + ((y & 0xE0) >> 2) + ((x & 0xFF) >> 5);
        let block = self.data(memory, block_at)?;
        let quarter = (if y & 0x10 != 0 { 2 } else { 0 }) + u16::from(x & 0x10 != 0);
        let metatile = self.data(memory, 0x8500 + quarter * 0x100 + u16::from(block))?;
        let kind = self.data(memory, 0x8400 + u16::from(metatile))?;
        let corner = (if y & 8 != 0 { 2 } else { 0 }) + u16::from(x & 8 != 0);
        if kind & 0x0F == 6 {
            #[allow(clippy::cast_possible_truncation)] // Low bytes, as the game keeps them.
            let place = ((y & 0xF0) as u8) | (((x & 0xFF) >> 4) as u8);
            let count = u16::from(memory.ram(self.changed_count)).min(0x5E);
            #[allow(clippy::cast_possible_truncation)] // 0..256.
            let index = index as u8;
            let changed = (0..count / 2).any(|k| {
                memory.ram(CHANGED_LIST + 2 * k) == place
                    && memory.ram(CHANGED_LIST + 2 * k + 1) == index
            });
            if changed {
                return Some((memory.ram(self.changed_tiles + corner), kind >> 6));
            }
        }
        let tile = self.data(memory, 0x8000 + corner * 0x100 + u16::from(metatile))?;
        Some((tile, kind >> 6))
    }
}

/// The nametable address of screen column `column` (0 = the left edge) of `row`: the columns
/// modulo 32 (horizontal mirroring).
fn nametable_address(row: BackgroundRow, column: i32) -> u16 {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // 0..32.
    let plane = (i32::from(row.coarse_x()) + column).rem_euclid(32) as u16;
    0x2000 | (u16::from(row.nametable_y()) << 11) | (u16::from(row.coarse_y()) << 5) | plane
}
