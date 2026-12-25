//! DuckTales 2 (USA): the margins of a level, decoded from its layout in PRG-ROM.
//!
//! The game reads its level straight from the ROM (`$C925` and the column drawer `$CA57`, fixed
//! bank), with PRG bank 4 at `$8000`; the level's pointers are copied into RAM when it starts
//! (`$C1B6`: 20 bytes at `$4B`):
//!
//! * the level is a grid of 8 screens across (256 pixels each) and 6 down (240 lines each): world
//!   x = screen × 256 + pixel, world y = row × 240 + line (`$F106`: a line past `$EF` carries into
//!   the row); screen `s` of row `r` is room `($4B)[8 r + s]`, 0 for none;
//! * room `n` is 64 bytes at `$8000:$8001 + 64 n`, an offset into banks 4 and 5 laid end to end
//!   (bit 14: bank 5): 8 rows of 8 structures (32 × 32 pixels), row first;
//! * structure `b`'s four 16 × 16 metatiles are `($4D)[b]` (top left), `($4F)[b]` (top right),
//!   `($51)[b]` (bottom left) and `($53)[b]` (bottom right);
//! * metatile `m` is CHR tiles `($55)[m]`, `($57)[m]`, `($59)[m]`, `($5B)[m]` (top left, top
//!   right, bottom left, bottom right), its sub-palette bits `2 (m & 3)` of `($5D)[m >> 2]`.
//!
//! "DuckTales 2 Deluxe" (a hack, its PRG grown to 256 KiB, `F825B2A3`) takes the USA pack by its
//! signatures and changes the format (its code at `$C925` and `$CA57`): 12 rows of screens down;
//! room `8 r + s + 1` for screen `s` of row `r` (no room table); the room's bytes in bank
//! `7 + ($C8)` (`$D39C`), the offset within that one bank. The rest is the USA's: the offsets'
//! base at `$8000` and the metatile and tile tables in bank 4, the pointers at `$4B`.
//!
//! The nametables hold a room's line `y` at tile row `y / 8` (30 rows), the screens side by side
//! (vertical mirroring). The status bar covers the picture's top 48 lines (rows 0-5 of the left
//! nametable): the playfield at line `l` shows world line camera + `l`. A row whose columns do
//! not show the layout (the status bar, the map screen, a cut scene) keeps the nametables'.

use super::{resolve_ring, BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// The decoder.
pub struct DuckTales2;

/// CRC-32 of the ROM's data, iNES header excluded.
pub const SOURCE_CRC: u32 = 0x73C7_FCF4;

/// The builds the decoder reads (the same level format and pointers in RAM): (USA), (Europe),
/// (France), (Germany), (Japan), and the Disney Afternoon Collection's (World).
pub const CRCS: [u32; 6] = [
    SOURCE_CRC,
    0x096D_8364,
    0x30C5_E6CF,
    0x0D14_285A,
    0xEDDC_C468,
    0x5708_5979,
];

const CAMERA_X: u16 = 0x0017;
const CAMERA_X_HIGH: u16 = 0x0018;
const CAMERA_Y: u16 = 0x001A;
const CAMERA_Y_HIGH: u16 = 0x001B;
/// The level's pointers: rooms, the structures' four metatile tables, the metatiles' four tile
/// tables and their attributes (bank 4 addresses).
const POINTERS: u16 = 0x004B;

const BANK_SIZE: usize = 0x4000;
const LEVEL_BANK: usize = 4;
const SCREENS_ACROSS: i32 = 8;
const SCREENS_DOWN: i32 = 6;
/// DuckTales 2 Deluxe: its screens down, and the RAM byte its level's bank is 7 plus.
const DELUXE_SCREENS_DOWN: i32 = 12;
const DELUXE_BANK: u16 = 0x00C8;
const DELUXE_PRG: usize = 0x4_0000;
const SCREEN_HEIGHT: i32 = 240;
/// Tile rows of a screen.
const SCREEN_ROWS: i32 = 30;

/// The columns of a row [`DuckTales2::decode_row`] lets differ from the layout (of the 28 it
/// compares: the column the game draws next, the blocks and chests the game draws into the
/// background over the layout, four blocks taking 8); past that the row is not the level's.
const MISSES: u32 = 12;

impl MarginDecoder for DuckTales2 {
    fn decode_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        let Some(level) = Level::new(memory) else {
            return false;
        };
        let camera_x =
            (i32::from(memory.ram(CAMERA_X_HIGH)) << 8) | i32::from(memory.ram(CAMERA_X));
        let camera_y = i32::from(memory.ram(CAMERA_Y_HIGH)) * SCREEN_HEIGHT
            + i32::from(memory.ram(CAMERA_Y));
        let ring_row = i32::from(row.coarse_y());
        if ring_row >= SCREEN_ROWS {
            return false;
        }
        // The row's place across: the instance of its pixel on the plane of two nametables
        // nearest the camera.
        let first = resolve_ring(row.ring_x(), 512, camera_x) >> 3;
        // Down: the line the camera puts there, its tile row repeating every screen.
        let fine_y = i32::from(row.v >> 12);
        let near = (camera_y + row.line - fine_y) >> 3;
        let tile_row = resolve_ring(ring_row, SCREEN_ROWS, near);
        if tile_row < 0 {
            return false;
        }
        let mut misses = 0;
        for column in 2..=29 {
            let shown = (memory.nametable)(nametable_address(*row, column));
            if level.tile(first + column, tile_row).map(|(tile, _)| tile) != Some(shown) {
                misses += 1;
                if misses > MISSES {
                    return false;
                }
            }
        }
        for column in columns {
            if let Some((tile, palette)) = level.tile(first + column, tile_row) {
                out.push(DecodedTile {
                    column,
                    tile,
                    palette,
                });
            }
        }
        true
    }

    /// A screen that is not a level (the map, a cut scene) can have a blank row that happens to
    /// match the last level's layout; a level shown places most of its 24 playfield rows.
    fn minimum_rows(&self) -> usize {
        8
    }

    /// The camera: whole pixels (the game moves it with Scrooge's whole pixels, or one at a
    /// time).
    fn camera_position(&self, memory: &DecoderMemory<'_>) -> Option<(i32, u8)> {
        let camera_x =
            (i32::from(memory.ram(CAMERA_X_HIGH)) << 8) | i32::from(memory.ram(CAMERA_X));
        Some((camera_x, 0))
    }
}

/// The PPU address of screen column `column` of `row`, on the plane of two nametables side by
/// side.
fn nametable_address(row: BackgroundRow, column: i32) -> u16 {
    let ring = ((row.ring_x() >> 3) + column).rem_euclid(64);
    let nametable = u16::try_from(ring / 32).unwrap_or(0);
    let x = u16::try_from(ring % 32).unwrap_or(0);
    0x2000
        | (u16::from(row.nametable_y()) << 11)
        | (nametable << 10)
        | (u16::from(row.coarse_y()) << 5)
        | x
}

/// The level being played: its pointers, read from RAM, into banks 4 and 5 of the ROM.
struct Level<'a> {
    /// Banks 4 and 5, end to end.
    banks: &'a [u8],
    pointers: [u16; 10],
    /// DuckTales 2 Deluxe: the bank its rooms' bytes are in.
    deluxe: Option<&'a [u8]>,
}

/// DuckTales 2 Deluxe's code: its PRG of 256 KiB, and in its fixed bank the room read of
/// `$C92D` (`CMP #$0C`, 12 rows) and `$C935` (`CLC` / `ADC #$01`: the room from the grid).
fn is_deluxe(prg_rom: &[u8]) -> bool {
    let fixed = DELUXE_PRG - BANK_SIZE;
    prg_rom.len() == DELUXE_PRG
        && prg_rom.get(fixed + 0x092C..fixed + 0x0938)
            == Some(&[0xC9, 0x0C, 0xB0, 0x0A, 0x0A, 0x0A, 0x0A, 0x05, 0x0B, 0x18, 0x69, 0x01][..])
}

impl<'a> Level<'a> {
    fn new(memory: &DecoderMemory<'a>) -> Option<Self> {
        let banks = memory
            .prg_rom
            .get(LEVEL_BANK * BANK_SIZE..(LEVEL_BANK + 2) * BANK_SIZE)?;
        let mut pointers = [0u16; 10];
        for (n, pointer) in (0u16..).zip(pointers.iter_mut()) {
            *pointer = u16::from(memory.ram(POINTERS + 2 * n))
                | (u16::from(memory.ram(POINTERS + 2 * n + 1)) << 8);
            if !(0x8000..0xC000).contains(pointer) {
                return None;
            }
        }
        let deluxe = if is_deluxe(memory.prg_rom) {
            let bank = 7 + usize::from(memory.ram(DELUXE_BANK));
            Some(memory.prg_rom.get(bank * BANK_SIZE..(bank + 1) * BANK_SIZE)?)
        } else {
            None
        };
        Some(Self {
            banks,
            pointers,
            deluxe,
        })
    }

    /// A byte of bank 4 at its CPU address `address` plus `index`.
    fn bank4(&self, address: u16, index: usize) -> Option<u8> {
        self.banks
            .get(usize::from(address).checked_sub(0x8000)? + index)
            .copied()
            .filter(|_| usize::from(address) + index < 0xC000)
    }

    /// The tile and sub-palette at world tile column `x`, world tile row `y`; `None` outside
    /// the level or where it has no room.
    fn tile(&self, x: i32, y: i32) -> Option<(u8, u8)> {
        if x < 0 || y < 0 {
            return None;
        }
        let screen = x >> 5;
        let screen_row = y / SCREEN_ROWS;
        let down = if self.deluxe.is_some() {
            DELUXE_SCREENS_DOWN
        } else {
            SCREENS_DOWN
        };
        if screen >= SCREENS_ACROSS || screen_row >= down {
            return None;
        }
        let line = (y % SCREEN_ROWS) << 3;
        let pixel = (x & 31) << 3;
        let index = screen_row * SCREENS_ACROSS + screen;
        let room = match self.deluxe {
            Some(_) => u8::try_from(index + 1).ok()?,
            None => self.bank4(self.pointers[0], usize::try_from(index).ok()?)?,
        };
        if room == 0 {
            return None;
        }
        let base = u16::from(self.bank4(0x8000, 0)?) | (u16::from(self.bank4(0x8001, 0)?) << 8);
        let offset = base.wrapping_add(u16::from(room) << 6);
        let structure = usize::try_from(((line >> 2) & 0x38) | (pixel >> 5)).ok()?;
        let block = match self.deluxe {
            Some(bank) => *bank.get(usize::from(offset & 0x3FFF) + structure)?,
            None => *self
                .banks
                .get(usize::from(offset & 0x7FFF) + structure)?,
        };
        let quarter = usize::try_from(((pixel >> 4) & 1) | ((line >> 3) & 2)).ok()?;
        let metatile = self.bank4(self.pointers[1 + quarter], usize::from(block))?;
        let corner = usize::try_from(((x & 1) | ((y & 1) << 1)) & 3).ok()?;
        let tile = self.bank4(self.pointers[5 + corner], usize::from(metatile))?;
        let attribute = self.bank4(self.pointers[9], usize::from(metatile >> 2))?;
        Some((tile, (attribute >> ((metatile & 3) * 2)) & 3))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tile_goes_through_room_structure_and_metatile() {
        let mut banks = vec![0u8; 2 * BANK_SIZE];
        // Rooms at $8000 + $0100, room 2 of screen 1 of row 1; the room offset base $0200.
        banks[0] = 0x00;
        banks[1] = 0x02;
        banks[0x0100 + 8 + 1] = 2;
        let pointers = [
            0x8100, 0x9000, 0x9100, 0x9200, 0x9300, 0x9400, 0x9500, 0x9600, 0x9700, 0x9800,
        ];
        // Room 2 at $0200 + 128; structure row 1, column 2: structure 7.
        banks[0x0280 + 8 + 2] = 7;
        // Its bottom right quarter: metatile 5.
        banks[0x1300 + 7] = 5;
        // Metatile 5's bottom left tile $42, its sub-palette 3 (bits 2-3 of attribute byte 1).
        banks[0x1600 + 5] = 0x42;
        banks[0x1800 + 1] = 0b0000_1100;
        let level = Level {
            banks: &banks,
            pointers,
            deluxe: None,
        };
        // World tile column 32 + 8 + 2 + 2 (pixel 80 of screen 1: structure 2, right half),
        // world tile row 30 + 4 + 2 + 1 (line 56 of row 1: structure row 1, lower half, its
        // lower tile).
        assert_eq!(level.tile(32 + 10, 30 + 7), Some((0x42, 3)));
        assert_eq!(level.tile(32 + 10, 7), None, "row 0 has no room there");
        assert_eq!(level.tile(-1, 0), None);
    }

    #[test]
    fn deluxe_rooms_come_from_the_grid_and_their_bank() {
        let mut banks = vec![0u8; 2 * BANK_SIZE];
        banks[0] = 0x00;
        banks[1] = 0x02;
        let pointers = [
            0x8100, 0x9000, 0x9100, 0x9200, 0x9300, 0x9400, 0x9500, 0x9600, 0x9700, 0x9800,
        ];
        // Screen 1 of row 8 (past the original's 6 rows): room 8 * 8 + 1 + 1 = 66, its bytes at
        // $0200 + 66 * 64 of the level's own bank; structure 7, as above.
        let mut bank = vec![0u8; BANK_SIZE];
        bank[(0x0200 + 66 * 64 + 8 + 2) & 0x3FFF] = 7;
        banks[0x1300 + 7] = 5;
        banks[0x1600 + 5] = 0x42;
        banks[0x1800 + 1] = 0b0000_1100;
        let level = Level {
            banks: &banks,
            pointers,
            deluxe: Some(&bank),
        };
        assert_eq!(level.tile(32 + 10, 8 * 30 + 7), Some((0x42, 3)));
        assert_eq!(level.tile(32 + 10, 12 * 30), None, "12 rows down");
    }
}
