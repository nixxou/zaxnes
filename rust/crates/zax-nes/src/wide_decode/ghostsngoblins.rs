//! Ghosts'n Goblins (USA), Ghost'n Goblins (Europe) and Makaimura (Japan): the margins of a
//! stage, decoded from its map in PRG-ROM (the three builds share the lookups, the RAM and the
//! width table at the same places).
//!
//! The game draws its background from the stage's map as its own column and row drawers
//! (`$E76F`, `$E849`, fixed bank) and its terrain lookups (`$E945`) read it, in PRG bank `$C8`:
//!
//! * the stage is a grid of screens of 256 x 240 pixels, `W` wide (`W` = the fixed bank's
//!   `$EB30 + 2 $CF`, `$CF` the map in play); the screen at grid column `X`, row `Y` is screen
//!   number `($95)[W Y + X]`, `$95`/`$96` a pointer into the bank;
//! * screen `s` is 240 bytes at the bank's word `$800E` + 240 `s`: 15 rows of 16 metatiles of
//!   16 x 16 pixels, row first (byte `(y & $F0) | x >> 4`);
//! * metatile `m` is four CHR tiles at the word `$8010` + 4 `m` (top left, top right, bottom
//!   left, bottom right), its sub-palette the low two bits of byte `m` at the word `$8012`.
//!
//! The camera is `$65:$64` across and `$68:$67` down (`$67` 0-239 within the screen row `$68`):
//! the screens' 240 lines are the nametables' 30 rows, so a nametable row is a world row modulo
//! 30. The decoder checks itself against the PPU: a row whose centre does not show what the map
//! gives (the title, the map of the stages, the status lines at the top) is left to the
//! nametables; a margin column the nametables still hold for its place, as the game drew it, is
//! taken from them, as for the Mega Man games (what the game draws over the map: the doors,
//! the bridges).

use super::{megaman, resolve_ring, BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// The decoder.
pub struct GhostsNGoblins;

/// CRC-32 of the ROM's data, iNES header excluded.
pub const SOURCE_CRC: u32 = 0xB4E4_879E;
/// CRC-32 of Ghost'n Goblins (Europe)'s data: the same lookups, RAM and width table.
pub const SOURCE_CRC_EUROPE: u32 = 0x9369_A2F8;
/// CRC-32 of Makaimura (Japan)'s data: the same lookups, RAM and width table.
pub const SOURCE_CRC_JAPAN: u32 = 0xBF36_35CF;

const BANK: u16 = 0x00C8;
const MAP: u16 = 0x00CF;
const GRID_LOW: u16 = 0x0095;
const GRID_HIGH: u16 = 0x0096;
const CAMERA_X_LOW: u16 = 0x0064;
const CAMERA_X_HIGH: u16 = 0x0065;
const CAMERA_Y_LOW: u16 = 0x0067;
const CAMERA_Y_HIGH: u16 = 0x0068;

/// The fixed bank's table of the maps' widths, in screens (two bytes a map).
const WIDTHS: usize = 0x2B30;
const BANK_SIZE: usize = 0x4000;
const FIXED_BANK: usize = 7;
const SCREENS: usize = 0x000E;
const METATILES: usize = 0x0010;
const PALETTES: usize = 0x0012;
/// The banks the stages' maps live in.
const MAP_BANKS: u8 = 7;

/// What one frame's decoding reads.
struct Stage<'a> {
    bank: &'a [u8],
    grid: usize,
    width: i32,
    /// The camera's tile row (world row), to place a nametable row in the world.
    camera_row: i32,
}

impl Stage<'_> {
    fn word(&self, offset: usize) -> Option<usize> {
        Some(usize::from(*self.bank.get(offset)?) | (usize::from(*self.bank.get(offset + 1)?) << 8))
    }

    fn at(&self, address: usize) -> Option<u8> {
        self.bank.get(address.checked_sub(0x8000)?).copied()
    }

    /// CHR tile and sub-palette of world tile column `world`, nametable row `tile_row` (0-29).
    fn tile_at(&self, world: i32, tile_row: i32) -> Option<(u8, u8)> {
        let row = resolve_ring(tile_row, 30, self.camera_row + 15);
        let (grid_x, column) = (world.div_euclid(32), world.rem_euclid(32));
        let (grid_y, line) = (row.div_euclid(30), row.rem_euclid(30));
        if !(0..self.width).contains(&grid_x) || grid_y < 0 {
            return None;
        }
        let cell = usize::try_from((grid_y * self.width) + grid_x).ok()?;
        let screen = usize::from(self.at(self.grid + cell)?);
        let base = self.word(SCREENS)? + (240 * screen);
        let column = usize::try_from(column).ok()?;
        let line = usize::try_from(line).ok()?;
        let metatile = usize::from(self.at(base + ((line >> 1) << 4) + (column >> 1))?);
        let quarter = ((line & 1) << 1) | (column & 1);
        let tile = self.at(self.word(METATILES)? + (4 * metatile) + quarter)?;
        let palette = self.at(self.word(PALETTES)? + metatile)? & 3;
        Some((tile, palette))
    }
}

impl MarginDecoder for GhostsNGoblins {
    fn decode_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        let bank_number = memory.ram(BANK);
        if bank_number >= MAP_BANKS {
            return false;
        }
        let bank = usize::from(bank_number);
        let Some(bank) = memory.prg_rom.get(bank * BANK_SIZE..(bank + 1) * BANK_SIZE) else {
            return false;
        };
        let Some(&width) = memory
            .prg_rom
            .get(FIXED_BANK * BANK_SIZE + WIDTHS + 2 * usize::from(memory.ram(MAP)))
        else {
            return false;
        };
        if width == 0 || width > 0x20 {
            return false;
        }
        let camera_x =
            (i32::from(memory.ram(CAMERA_X_HIGH)) << 8) | i32::from(memory.ram(CAMERA_X_LOW));
        let camera_y =
            (i32::from(memory.ram(CAMERA_Y_HIGH)) * 240) + i32::from(memory.ram(CAMERA_Y_LOW));
        let stage = Stage {
            bank,
            grid: (usize::from(memory.ram(GRID_HIGH)) << 8) | usize::from(memory.ram(GRID_LOW)),
            width: i32::from(width),
            camera_row: camera_y >> 3,
        };
        megaman::decode_row(
            memory,
            *row,
            columns,
            out,
            camera_x,
            0..stage.width * 32,
            &|world, tile_row| stage.tile_at(world, tile_row),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn screens_go_through_the_grid() {
        let mut bank = vec![0u8; BANK_SIZE];
        // Screens from $9000, metatiles at $A000, palettes at $A400; the grid at $8100, 3 wide.
        bank[SCREENS..SCREENS + 6].copy_from_slice(&[0x00, 0x90, 0x00, 0xA0, 0x00, 0xA4]);
        // Grid column 1, row 1: screen 2.
        bank[0x0100 + 4] = 2;
        // Screen 2, metatile row 3, column 5: metatile 7.
        bank[0x1000 + 480 + (3 << 4) + 5] = 7;
        bank[0x2000 + 28..0x2000 + 32].copy_from_slice(&[0x11, 0x12, 0x13, 0x14]);
        bank[0x2400 + 7] = 0xFE;
        let stage = Stage {
            bank: &bank,
            grid: 0x8100,
            width: 3,
            camera_row: 30,
        };
        // World column 32 + 10, row 30 + 6 (nametable row 6): top left.
        assert_eq!(stage.tile_at(42, 6), Some((0x11, 2)));
        assert_eq!(stage.tile_at(43, 7), Some((0x14, 2)));
        assert_eq!(stage.tile_at(-1, 6), None);
        assert_eq!(stage.tile_at(96, 6), None);
    }
}
