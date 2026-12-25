//! Felix the Cat (USA) and (Europe): the margins of a stage, read from the column ring the game
//! keeps in PRG-RAM, and past it decoded from the stage's columns in PRG-ROM as the game decodes
//! them. Both builds keep the same RAM and stage format (the European fixed bank's code moved).
//!
//! What the game keeps (`felixthecatwide/disasm`, fixed bank):
//!
//! * a stage is 384 pixels high (24 metatiles of 16 x 16 pixels) and as long as its column list;
//!   the game decodes it one column of 16 pixels at a time (`$EFB8`) into a ring of 32 columns at
//!   `$6000` (32 bytes a column, the 24 metatiles from the top; world column `c` at
//!   `$6000 + 32 (c & 31)`), as the camera goes (`$ED7B` right, `$EDD7` left): the ring holds
//!   the screen and some 100 pixels past each edge, the right cursor `$0301:$0300` and the left
//!   one `$0303:$0302` (in 8-pixel units) decoding 14 units past them;
//! * metatile `m` (below `$80`) is the CHR tiles `$6800 + m` (top left), `$6880 + m` (top right),
//!   `$6900 + m` (bottom left), `$6980 + m` (bottom right), in sub-palette `$6A00[m] >> 6` (the
//!   game's NMI writer `$C6F1` and attribute packer `$EEF1`);
//! * a stage column (`$EFB8`): the pointer at `($0304) + 2 c'`, `c'` the column in 8-pixel units
//!   (even) clamped to `0..($C4:$C5)` (past the end, `$C2:$C3`), its high byte's bit 6 cleared and
//!   bit 7 set (bit 7 clear: the column has an overlay too); the bytes there, in the stage's two
//!   banks (`$3A` at `$8000`, the next one at `$A000`), are metatiles (below `$80`), pairs
//!   `count, metatile` at `($CE) + 2 (b & $7F)` (`$80`-`$FB`), or runs of the table at `$A617`
//!   (`$FC`-`$FF`, from `$F061 + (b & 3)`, the next byte their length), until 24 are written; an
//!   overlay (`$F088`) puts the entries `$6C00 + i` (row in the low five bits, bit 7 the last) /
//!   `$6D00 + i` (metatile) from `i = ($7000 + ($E3:$E2 + c') / 2)` over the column;
//! * the screen: the nametables are mirrored horizontally (one 256-pixel ring across, two
//!   stacked), stage line `y` on line `y + 96` of the plane of the two nametables (`$2180` is
//!   stage row 0, the status bar is on the rows above); the PPU's x scroll is the camera
//!   `$B7:$B9` minus 8, so nametable x `n` holds world x `n` modulo 256.
//!
//! A row whose centre shows the ring (three of four columns checked) is decoded; the title, the
//! map, the status bar and the transitions are left to the nametables. Past the stage's ends
//! (left of x 0, right of the farthest camera `$BB:$BD`'s screen) the margins repeat its first or
//! last column, as the game decodes a column left of 0 as column 0: no hole beside a stage that
//! goes on, a closed room (the bonus rooms) framed by its walls. Without a vertical margin the
//! screen's first row also gets its margins when the PPU kept none of it
//! ([`MarginDecoder::fills_first_row_margins`]: the game scrolls vertically, no status bar on
//! top).

use super::{
    resolve_ring, BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder, MaskingSprites,
};

/// The decoder.
pub struct Felix;

/// CRC-32 of the ROM's data, iNES header excluded: (USA).
pub const SOURCE_CRC: u32 = 0x2CAA_E01C;
/// The same of (Europe): the same RAM and stage format, its fixed bank's code moved (by 3 bytes
/// from `$C9xx`, then by 11).
pub const SOURCE_CRC_EUROPE: u32 = 0xFBD4_8274;

const CAMERA_HIGH: u16 = 0x00B7;
const CAMERA_LOW: u16 = 0x00B9;
/// The farthest the camera goes in the stage (`$EC9A`).
const MAX_CAMERA_HIGH: u16 = 0x00BB;
const MAX_CAMERA_LOW: u16 = 0x00BD;
const RIGHT_LOW: u16 = 0x0300;
const RIGHT_HIGH: u16 = 0x0301;
const LEFT_LOW: u16 = 0x0302;
const LEFT_HIGH: u16 = 0x0303;
const COLUMN_POINTERS: u16 = 0x0304;
const PAIRS: u16 = 0x00CE;
const LAST_COLUMN: u16 = 0x00C4;
const REPEATED_COLUMN: u16 = 0x00C2;
const OVERLAY_BASE: u16 = 0x00E2;
const STAGE_BANK: u16 = 0x003A;

/// PRG-RAM offsets (from `$6000`).
const RING: usize = 0x0000;
const TILES: usize = 0x0800;
const ATTRIBUTES: usize = 0x0A00;
const OVERLAY_ROWS: usize = 0x0C00;
const OVERLAY_TILES: usize = 0x0D00;
const OVERLAY_INDEX: usize = 0x1000;

/// The starts of the four runs of the table (`$F061` of the fixed bank, `$F056` in the European
/// build: the same bytes) and the runs (`$A617`, in the stage's second bank, in both builds).
const RUN_STARTS: [u8; 4] = [0x00, 0x18, 0x30, 0x48];
const RUNS: u16 = 0xA617;

/// The sprites hiding the screen's last column: 12 of 8 x 16 down the playfield, at x 248.
const MASKING_SPRITES: u16 = 12;
const MASK_X: u8 = 248;

/// Metatile rows of a column, and its tile rows.
const ROWS: usize = 24;
const STAGE_TILE_ROWS: i32 = 48;
/// Plane tile row of stage tile row 0.
const FIRST_ROW: i32 = 12;
/// How far past the ring's cursors (8-pixel units) the game has decoded: 14 on the far side of
/// the moving edge, 12 safely on both.
const RING_REACH: i32 = 12;

impl Felix {
    fn camera(memory: &DecoderMemory<'_>) -> i32 {
        (i32::from(memory.ram(CAMERA_HIGH)) << 8) | i32::from(memory.ram(CAMERA_LOW))
    }

    fn word(memory: &DecoderMemory<'_>, low: u16, high: u16) -> i32 {
        i32::from(i16::from_le_bytes([memory.ram(low), memory.ram(high)]))
    }

    fn prg_ram(memory: &DecoderMemory<'_>, offset: usize) -> u8 {
        memory.prg_ram.get(offset).copied().unwrap_or(0)
    }

    /// A byte of the stage's banks as the game sees them at `$8000-$BFFF`.
    fn rom(memory: &DecoderMemory<'_>, address: u16) -> Option<u8> {
        let bank = usize::from(memory.ram(STAGE_BANK) & 0x7F);
        let bank = if address >= 0xA000 { bank + 1 } else { bank };
        memory
            .prg_rom
            .get(bank * 0x2000 + usize::from(address & 0x1FFF))
            .copied()
    }

    /// Whether world column `column` (16 pixels) is in the game's ring now.
    fn in_ring(memory: &DecoderMemory<'_>, column: i32) -> bool {
        let right = Self::word(memory, RIGHT_LOW, RIGHT_HIGH);
        let left = Self::word(memory, LEFT_LOW, LEFT_HIGH);
        let first = (left - RING_REACH).max(0) >> 1;
        let last = (right + RING_REACH) >> 1;
        (first..=last).contains(&column) && last - first < 32
    }

    /// The 24 metatiles of world column `column` (16 pixels), decoded from the stage as the game
    /// does (`$EFB8`, `$F088`); `None` when the data cannot be read.
    fn decode_column(memory: &DecoderMemory<'_>, column: i32) -> Option<[u8; ROWS]> {
        // The column in 8-pixel units, as the game passes it (even).
        let mut unit = (column * 2).max(0);
        // The game's own test (`$F071`): the high byte, then the low one alone.
        let [low_unit, high_unit] = u16::try_from(unit).ok()?.to_le_bytes();
        if high_unit >= memory.ram(LAST_COLUMN) && low_unit >= memory.ram(LAST_COLUMN + 1) {
            unit = i32::from(u16::from_le_bytes([
                memory.ram(REPEATED_COLUMN + 1),
                memory.ram(REPEATED_COLUMN),
            ]));
        }
        let base =
            u16::from_le_bytes([memory.ram(COLUMN_POINTERS), memory.ram(COLUMN_POINTERS + 1)]);
        let entry = base.wrapping_add(u16::try_from(unit).ok()?);
        if entry < 0x8000 {
            return None;
        }
        let low = Self::rom(memory, entry)?;
        let high = Self::rom(memory, entry.wrapping_add(1))?;
        let overlay = high & 0x80 == 0;
        let mut data = u16::from_le_bytes([low, (high | 0x80) & 0xBF]);
        let pairs = u16::from_le_bytes([memory.ram(PAIRS), memory.ram(PAIRS + 1)]);
        let mut out = [0u8; ROWS];
        let mut n = 0;
        let mut guard = 0;
        while n < ROWS {
            guard += 1;
            if guard > 64 {
                return None;
            }
            let byte = Self::rom(memory, data)?;
            data = data.wrapping_add(1);
            // Only a column's first byte can be a run of the table: the loop's next bytes take
            // `$FC`-`$FF` as pairs (`$F00D`).
            if byte < 0x80 {
                out[n] = byte;
                n += 1;
            } else if byte < 0xFC || guard > 1 {
                let pair = pairs.wrapping_add(u16::from(byte & 0x7F) * 2);
                let count = Self::rom(memory, pair)?;
                let tile = Self::rom(memory, pair.wrapping_add(1))?;
                // The game's loop writes at least once (DEY / BNE).
                let count = if count == 0 { 256 } else { usize::from(count) };
                for _ in 0..count {
                    if n < ROWS {
                        out[n] = tile;
                    }
                    n += 1;
                }
            } else {
                let start = RUN_STARTS[usize::from(byte & 3)];
                let length = Self::rom(memory, data)?;
                data = data.wrapping_add(1);
                let end = start.wrapping_add(length);
                let mut i = start;
                while i < end {
                    if n < ROWS {
                        out[n] = Self::rom(memory, RUNS.wrapping_add(u16::from(i)))?;
                    }
                    n += 1;
                    i += 1;
                }
                if length == 0 {
                    // The game writes one byte before it tests the end.
                    if n < ROWS {
                        out[n] = Self::rom(memory, RUNS.wrapping_add(u16::from(start)))?;
                    }
                    n += 1;
                }
            }
        }
        if overlay {
            let map = i32::from(u16::from_le_bytes([
                memory.ram(OVERLAY_BASE),
                memory.ram(OVERLAY_BASE + 1),
            ]));
            let offset = usize::try_from((map + unit) >> 1).ok()? & 0x7FF;
            let mut index = usize::from(Self::prg_ram(memory, OVERLAY_INDEX + offset));
            for _ in 0..256 {
                let row = Self::prg_ram(memory, OVERLAY_ROWS + index);
                let slot = usize::from(row & 0x1F);
                if slot < ROWS {
                    out[slot] = Self::prg_ram(memory, OVERLAY_TILES + index);
                }
                if row & 0x80 != 0 {
                    break;
                }
                index = (index + 1) & 0xFF;
            }
        }
        Some(out)
    }

    /// The metatiles of world column `column`: the ring's while it holds it, else decoded.
    fn column(memory: &DecoderMemory<'_>, column: i32) -> Option<[u8; ROWS]> {
        // Past the stage's ends (left of x 0, right of the farthest camera's screen) the
        // margins repeat its first or last column (the game decodes a column left of 0 as
        // column 0): no hole beside a stage that goes on, a closed room framed.
        let farthest = Self::word(memory, MAX_CAMERA_LOW, MAX_CAMERA_HIGH).max(0);
        // (The screen shows the world from the camera's x to 248 pixels on, past the hidden
        // first column.)
        let column = column.clamp(0, ((farthest + 248) >> 4) - 1);
        if Self::in_ring(memory, column) {
            let start = RING + 32 * usize::try_from(column & 31).ok()?;
            let mut out = [0u8; ROWS];
            for (row, byte) in out.iter_mut().enumerate() {
                *byte = Self::prg_ram(memory, start + row);
            }
            Some(out)
        } else {
            Self::decode_column(memory, column)
        }
    }

    /// Tile and sub-palette of stage tile row `row` of world tile column `tile_column`, from the
    /// column's metatiles.
    fn tile(
        memory: &DecoderMemory<'_>,
        metatiles: &[u8; ROWS],
        tile_column: i32,
        row: i32,
    ) -> (u8, u8) {
        let metatile = usize::from(metatiles[usize::try_from(row >> 1).unwrap_or(0)] & 0x7F);
        let quarter = (usize::from(row & 1 != 0) << 8) | (usize::from(tile_column & 1 != 0) << 7);
        let tile = Self::prg_ram(memory, TILES + quarter + metatile);
        let palette = Self::prg_ram(memory, ATTRIBUTES + metatile) >> 6;
        (tile, palette)
    }
}

impl Felix {
    /// Decodes `row` at `columns`, once its centre shows the stage (three of four columns
    /// checked against the nametables, which hold the stage's whole height for the screen's 256
    /// pixels).
    fn decode(
        memory: &DecoderMemory<'_>,
        row: BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        let plane_row = i32::from(row.nametable_y()) * 30 + i32::from(row.coarse_y());
        let stage_row = plane_row - FIRST_ROW;
        if !(0..STAGE_TILE_ROWS).contains(&stage_row) {
            return false;
        }
        // The world x of the screen's left edge: the PPU's scroll modulo 256, the camera (the
        // world x 8 pixels in) picking the instance.
        let ring = row.ring_x() & 0xFF;
        let left = resolve_ring(ring, 256, Self::camera(memory) - 8);
        let first = left >> 3;
        let base = 0x2000 | (u16::from(row.nametable_y()) << 11) | (u16::from(row.coarse_y()) << 5);
        let mut matching = 0;
        for k in [2, 10, 20, 29] {
            let world = first + k;
            let Some(metatiles) = Self::column(memory, world >> 1) else {
                continue;
            };
            let (tile, _) = Self::tile(memory, &metatiles, world, stage_row);
            let column = (i32::from(row.coarse_x()) + k).rem_euclid(32);
            let shown = (memory.nametable)(base | u16::try_from(column).unwrap_or(0));
            if shown == tile {
                matching += 1;
            }
        }
        if matching < 3 {
            return false;
        }
        let mut cache: Option<(i32, Option<[u8; ROWS]>)> = None;
        for column in columns {
            let world = first + column;
            let metatile_column = world >> 1;
            let metatiles = match cache {
                Some((c, m)) if c == metatile_column => m,
                _ => {
                    let m = Self::column(memory, metatile_column);
                    cache = Some((metatile_column, m));
                    m
                }
            };
            if let Some(metatiles) = metatiles {
                let (tile, palette) = Self::tile(memory, &metatiles, world, stage_row);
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

impl MarginDecoder for Felix {
    fn decode_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        Self::decode(memory, *row, columns, out)
    }

    /// The stage above the screen (below it is the status bar), and the screen's first row when
    /// the PPU kept none of it (a fine y scroll past 1: its line with fine y 1 is above line 0).
    fn decode_extra_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        Self::decode(memory, *row, columns, out)
    }

    fn fills_first_row_margins(&self) -> bool {
        true
    }

    /// With a vertical margin, the rows above cover it whole whatever the fine Y scroll (below
    /// the screen is the status bar, which the decoder leaves).
    fn covers_overscan(&self) -> bool {
        true
    }

    /// The game hides the screen's last 8 pixels (the column it draws, the nametables being one
    /// screen wide) under 8 x 16 sprites at x 248, the first ones of its sprite page.
    fn masking_sprites(&self, memory: &DecoderMemory<'_>) -> Option<MaskingSprites> {
        let page = |n: u16| memory.ram(0x0200 + 4 * n + 3);
        let count = (0..MASKING_SPRITES)
            .take_while(|&n| page(n) == MASK_X)
            .count();
        (count > 0).then(|| MaskingSprites {
            x: i16::from(MASK_X),
            first: 0,
            last: i32::try_from(count).unwrap_or(1) - 1,
        })
    }

    /// The game hides the screen's first 8 pixels, where it shows the column it draws next
    /// (the nametables are one screen wide).
    fn decodes_masked_column(&self) -> bool {
        true
    }

    /// The screen's last column is the same nametable column as its first (with a fine x, part
    /// of it), the one the game is drawing.
    fn redrawn_right_columns(&self) -> i32 {
        1
    }

    fn camera_position(&self, memory: &DecoderMemory<'_>) -> Option<(i32, u8)> {
        Some((Self::camera(memory), 0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_column_decodes_as_the_game_decodes_it() {
        // Stage banks 0 ($8000) and 1 ($A000): the pointer of column 0 at $8100, its bytes at
        // $8200: a run of the table (start $18, 2 long), a metatile, a pair (20 times $07), a
        // metatile; the pairs at $8300, the runs at $A617.
        let mut rom = vec![0u8; 0x2_0000];
        rom[0x0100..0x0102].copy_from_slice(&[0x00, 0x82]);
        rom[0x0200..0x0205].copy_from_slice(&[0xFD, 0x02, 0x05, 0x81, 0x09]);
        rom[0x0302..0x0304].copy_from_slice(&[20, 0x07]);
        rom[0x2000 + 0x0617 + 0x18..0x2000 + 0x0617 + 0x1A].copy_from_slice(&[0x11, 0x12]);
        let mut ram = vec![0u8; 0x800];
        ram[usize::from(STAGE_BANK)] = 0;
        ram[usize::from(COLUMN_POINTERS)..usize::from(COLUMN_POINTERS) + 2]
            .copy_from_slice(&[0x00, 0x81]);
        ram[usize::from(PAIRS)..usize::from(PAIRS) + 2].copy_from_slice(&[0x00, 0x83]);
        ram[usize::from(LAST_COLUMN)..usize::from(LAST_COLUMN) + 2].copy_from_slice(&[0xFF, 0xFF]);
        // The ring far from column 0, the stage long.
        ram[usize::from(RIGHT_LOW)..usize::from(RIGHT_LOW) + 4]
            .copy_from_slice(&[0x00, 0x02, 0xE0, 0x01]);
        ram[usize::from(MAX_CAMERA_HIGH)] = 0x10;
        let prg_ram = vec![0u8; 0x2000];
        let nametable = |_: u16| 0u8;
        let written = |_: u16| 0u32;
        let memory = DecoderMemory {
            ram: &ram,
            prg_ram: &prg_ram,
            prg_rom: &rom,
            nametable: &nametable,
            nametable_written: &written,
        };
        let mut expected = [0x07u8; ROWS];
        expected[..3].copy_from_slice(&[0x11, 0x12, 0x05]);
        expected[ROWS - 1] = 0x09;
        assert_eq!(Felix::column(&memory, 0), Some(expected));
        // Left of the stage: its first column again.
        assert_eq!(Felix::column(&memory, -3), Some(expected));
    }
}
