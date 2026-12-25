//! Journey to Silius (USA), (Europe) and Raf World (Japan): the margins of a level, decoded from
//! its map in PRG-ROM (the three builds have the same RAM and level data).
//!
//! A level is a grid of screens of 256 x 240 pixels, 16 across and 16 down at most, laid out in
//! four levels as the game's column and row drawer (`$D363`) reads them through the pointers its
//! level start leaves in RAM, all in the PRG bank `$D8` (switched in around the drawer, `$C120`):
//!
//! * the screen map (`$3B:$3A`): one byte per screen, screen `(x, y)` at `16 y + x`;
//! * screen `s` is 8 x 8 blocks of 32 x 32 pixels at `($DA:$D9) + 64 s`, row first (the last row
//!   half shown: a screen is 7.5 blocks high);
//! * block `b` is 4 metatiles of 16 x 16 at `($3F:$3E) + 4 b` (top left, top right, bottom left,
//!   bottom right), each of them 4 CHR tiles at `($41:$40) + 4 m`, in the same order;
//! * metatile `m`'s sub-palette is the low two bits of `($43:$42) + m` (`$D636`).
//!
//! The camera is `$30:$31` across (sixteenths of a pixel, high byte first: `$30` is the world's
//! column of 16 pixels) and `$32:$33` down (`$32`: the screen row in its high nibble, the row of
//! 16 pixels within the screen, 0-14, in its low one). The game shows two nametables side by side:
//! a ring of 512 x 240 pixels, the world's x modulo 512 and its y within its screen (`$D4AB`).
//!
//! The camera stays within a room: each screen has a nibble of the table `($55:$54)` (screen `s`
//! at byte `s / 2`, the high nibble for an even `s`), its bits the ways the camera may leave it
//! (`$DFB5`, the camera's follow in bank 6 `$8226`): bit 0 right, 1 left, 2 down, 3 up, 15 a
//! transition. The margins show the screens the camera's screens reach through those ways only.
//!
//! The decoder checks itself against the PPU: a row whose centre does not show what the map gives
//! (the title, the story, a transition, the pause screen) is left to the nametables.

use super::{resolve_ring, BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// The decoder.
pub struct JourneyToSilius;

/// CRC-32 of the ROM's data, iNES header excluded.
pub const SOURCE_CRC: u32 = 0xE2C4_EDCE;
/// The same of Journey to Silius (Europe) and of Raf World (Japan).
pub const SOURCE_CRC_EUROPE: u32 = 0xAB67_1224;
pub const SOURCE_CRC_JAPAN: u32 = 0x9EFF_96D2;

const BANK: u16 = 0x00D8;
const SCREENS: u16 = 0x003A;
const GRIDS: u16 = 0x00D9;
const BLOCKS: u16 = 0x003E;
const METATILES: u16 = 0x0040;
const ATTRIBUTES: u16 = 0x0042;
const WAYS: u16 = 0x0054;
const CAMERA_X: u16 = 0x0030;
const CAMERA_Y: u16 = 0x0032;

const BANK_SIZE: usize = 0x4000;
const PLANE_WIDTH: i32 = 512;
const SCREEN_WIDTH: i32 = 256;
const SCREEN_HEIGHT: i32 = 240;
/// Screens across and down the map can name.
const MAP_SIZE: i32 = 16;
/// The last capture line of a row whose 8 lines end before the screen's last.
const LAST_INNER_LINE: i32 = 232;
/// Of the screen's 32 columns, how many must show the map's tile for a row to be the map's.
const MATCHING_COLUMNS: usize = 28;

/// The pixels of a screen the camera may show of its neighbour while it scrolls the other way.
const ALIGNMENT: i32 = 7;

const WAY_RIGHT: u8 = 0x01;
const WAY_LEFT: u8 = 0x02;
const TRANSITION: u8 = 0x0F;

/// The level in play.
struct Level<'a> {
    bank: &'a [u8],
    screens: usize,
    grids: usize,
    blocks: usize,
    metatiles: usize,
    attributes: usize,
    ways: usize,
    /// The camera's world pixel across and down.
    camera_x: i32,
    camera_y: i32,
}

impl<'a> Level<'a> {
    fn of(memory: &DecoderMemory<'a>) -> Option<Self> {
        let index = usize::from(memory.ram(BANK));
        let bank = memory
            .prg_rom
            .get(index * BANK_SIZE..(index + 1) * BANK_SIZE)?;
        let pointer = |address: u16| -> Option<usize> {
            usize::from(word(memory, address))
                .checked_sub(0x8000)
                .filter(|offset| *offset < BANK_SIZE)
        };
        let camera_x =
            i32::from(memory.ram(CAMERA_X)) << 4 | i32::from(memory.ram(CAMERA_X + 1)) >> 4;
        let row = i32::from(memory.ram(CAMERA_Y));
        let camera_y = (row >> 4) * SCREEN_HEIGHT
            + (row & 15) * 16
            + (i32::from(memory.ram(CAMERA_Y + 1)) >> 4);
        Some(Self {
            bank,
            screens: pointer(SCREENS)?,
            grids: pointer(GRIDS)?,
            blocks: pointer(BLOCKS)?,
            metatiles: pointer(METATILES)?,
            attributes: pointer(ATTRIBUTES)?,
            ways: pointer(WAYS)?,
            camera_x,
            camera_y,
        })
    }

    /// World tile column of the row's screen column 0.
    fn first_column(&self, row: BackgroundRow) -> i32 {
        let ring = (row.ring_x() - i32::from(row.fine_x)).rem_euclid(PLANE_WIDTH);
        resolve_ring(ring, PLANE_WIDTH, self.camera_x - i32::from(row.fine_x)) >> 3
    }

    /// World pixel row of the top of the row, `line` being where it shows on the screen.
    fn pixel_row(&self, row: BackgroundRow, line: i32) -> i32 {
        let plane = i32::from(row.coarse_y()) * 8;
        resolve_ring(plane, SCREEN_HEIGHT, self.camera_y + line - (line & 7))
    }

    /// The ways out of screen `(x, y)`; `None` off the map.
    fn ways(&self, x: i32, y: i32) -> Option<u8> {
        if !(0..MAP_SIZE).contains(&x) || !(0..MAP_SIZE).contains(&y) {
            return None;
        }
        #[allow(clippy::cast_sign_loss)] // 0..256.
        let index = (y * MAP_SIZE + x) as usize;
        let byte = *self.bank.get(self.ways + index / 2)?;
        Some(if index % 2 == 0 { byte >> 4 } else { byte & 15 })
    }

    /// The first and last screen across of world pixel row `y` the margins may show: the
    /// camera's screens and those they reach through the ways out.
    fn room(&self, y: i32) -> (i32, i32) {
        let sy = y.div_euclid(SCREEN_HEIGHT);
        // A screen counts as shown from 8 of its pixels on: scrolling down or up, the camera
        // stands up to 7 pixels into a screen (bank 6 `$8251`, the camera's x within a tile).
        let first = (self.camera_x + ALIGNMENT).div_euclid(SCREEN_WIDTH);
        let last = (self.camera_x + SCREEN_WIDTH - 1 - ALIGNMENT).div_euclid(SCREEN_WIDTH);
        let open = |x: i32, way: u8| {
            self.ways(x, sy)
                .is_some_and(|ways| ways != TRANSITION && ways & way != 0)
        };
        let mut left = first;
        while left > 0 && first - left < 2 && open(left, WAY_LEFT) {
            left -= 1;
        }
        let mut right = last;
        while right + 1 < MAP_SIZE && right - last < 2 && open(right, WAY_RIGHT) {
            right += 1;
        }
        (left, right)
    }

    /// CHR tile and sub-palette of world tile column `x` at world pixel row `y`; `None` off the
    /// map.
    fn tile_at(&self, x: i32, y: i32) -> Option<(u8, u8)> {
        if x < 0 || y < 0 {
            return None;
        }
        let (sx, sy) = (x / 32, y / SCREEN_HEIGHT);
        if sx >= MAP_SIZE || sy >= MAP_SIZE {
            return None;
        }
        let inside = y % SCREEN_HEIGHT;
        #[allow(clippy::cast_sign_loss)] // All within 0..256.
        let (column, row, x_half, y_half, screen_index) = (
            ((x >> 1) & 15) as usize,
            (inside >> 4) as usize,
            (x & 1) as usize,
            ((inside >> 3) & 1) as usize,
            (sy * MAP_SIZE + sx) as usize,
        );
        let screen = usize::from(*self.bank.get(self.screens + screen_index)?);
        let block = usize::from(
            *self
                .bank
                .get(self.grids + screen * 64 + (row >> 1) * 8 + (column >> 1))?,
        );
        let metatile = usize::from(
            *self
                .bank
                .get(self.blocks + block * 4 + ((row & 1) << 1 | (column & 1)))?,
        );
        let tile = *self
            .bank
            .get(self.metatiles + metatile * 4 + (y_half << 1 | x_half))?;
        let palette = self.bank.get(self.attributes + metatile)? & 3;
        Some((tile, palette))
    }

    fn centre_matches(
        &self,
        memory: &DecoderMemory<'_>,
        row: BackgroundRow,
        first_column: i32,
        y: i32,
    ) -> bool {
        (0..32)
            .filter(|&column| {
                self.tile_at(first_column + column, y)
                    .is_some_and(|(tile, _)| {
                        (memory.nametable)(nametable_address(row, column)) == tile
                    })
            })
            .count()
            >= MATCHING_COLUMNS
    }

    fn decode(
        &self,
        first_column: i32,
        y: i32,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) {
        let (left, right) = self.room(y);
        for column in columns {
            let x = first_column + column;
            if !(left..=right).contains(&(x * 8).div_euclid(SCREEN_WIDTH)) {
                continue;
            }
            if let Some((tile, palette)) = self.tile_at(x, y) {
                out.push(DecodedTile {
                    column,
                    tile,
                    palette,
                });
            }
        }
    }
}

/// The 16-bit value at `address` (low byte first).
fn word(memory: &DecoderMemory<'_>, address: u16) -> u16 {
    u16::from(memory.ram(address)) | (u16::from(memory.ram(address + 1)) << 8)
}

/// The nametable address of screen column `column` (0 = the left edge) of `row`, on the plane
/// of two nametables side by side.
fn nametable_address(row: BackgroundRow, column: i32) -> u16 {
    let plane = (i32::from(row.nametable_x()) * 32) + i32::from(row.coarse_x()) + column;
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // 0..64.
    let plane = plane.rem_euclid(64) as u16;
    0x2000 | ((plane >> 5) << 10) | (u16::from(row.coarse_y()) << 5) | (plane & 31)
}

impl JourneyToSilius {
    fn decode_any(
        memory: &DecoderMemory<'_>,
        row: BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        if row.coarse_y() >= 30 {
            return false;
        }
        let Some(level) = Level::of(memory) else {
            return false;
        };
        let first_column = level.first_column(row);
        // A row at or past the screen's edge may be the row the game keeps for the overscan (the
        // one it draws coming in, or a stale one), so the check is made on the screen's nearest
        // row wholly inside it, the same distance away on the ring.
        let checked = Self::inner(row);
        if !level.centre_matches(
            memory,
            checked,
            first_column,
            level.pixel_row(checked, checked.line),
        ) {
            return false;
        }
        level.decode(first_column, level.pixel_row(row, row.line), columns, out);
        true
    }

    /// The screen's row nearest `row` that reaches neither its top edge nor its bottom one, on
    /// the same ring of 30 rows.
    fn inner(row: BackgroundRow) -> BackgroundRow {
        let rows = if row.line < 2 {
            (2 - row.line + 7) / 8
        } else if row.line > LAST_INNER_LINE {
            -((row.line - LAST_INNER_LINE + 7) / 8)
        } else {
            0
        };
        let coarse_y = (i32::from(row.coarse_y()) + rows).rem_euclid(30);
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // 0..30.
        let coarse_y = coarse_y as u16;
        BackgroundRow {
            line: row.line + 8 * rows,
            v: (row.v & !0x03E0) | (coarse_y << 5),
            fine_x: row.fine_x,
        }
    }
}

impl MarginDecoder for JourneyToSilius {
    fn decode_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        Self::decode_any(memory, *row, columns, out)
    }

    fn decode_extra_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        Self::decode_any(memory, *row, columns, out)
    }

    fn covers_overscan(&self) -> bool {
        // The ring is 30 rows, all on the screen: scrolling down or up, the game draws the row
        // coming in over the one at the other edge.
        true
    }

    fn overscan_lines(&self) -> i32 {
        // The attribute bytes written for that row also colour the next one.
        8
    }

    fn camera_position(&self, memory: &DecoderMemory<'_>) -> Option<(i32, u8)> {
        let high = i32::from(memory.ram(CAMERA_X));
        let low = memory.ram(CAMERA_X + 1);
        Some((high << 4 | i32::from(low >> 4), (low & 15) << 4))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn level(bank: &[u8]) -> Level<'_> {
        Level {
            bank,
            screens: 0x0000,
            grids: 0x0100,
            blocks: 0x2000,
            metatiles: 0x2400,
            attributes: 0x2800,
            ways: 0x3000,
            camera_x: 256,
            camera_y: 0,
        }
    }

    #[test]
    fn tiles_come_through_four_levels() {
        let mut bank = vec![0u8; BANK_SIZE];
        // World tile column 77 (screen 2, 16-pixel column 6: block column 3, its left half), pixel
        // row 240 + 56 (screen row 1, 16-pixel row 3: block row 1, its bottom half; tile row 7:
        // the bottom half of the metatile), column 77 odd: the right tile.
        bank[16 + 2] = 5;
        bank[0x100 + 5 * 64 + 8 + 3] = 9;
        bank[0x2000 + 9 * 4 + 2] = 0x21;
        bank[0x2400 + 0x21 * 4 + 3] = 0x77;
        bank[0x2800 + 0x21] = 0xFE;
        assert_eq!(level(&bank).tile_at(77, 240 + 56), Some((0x77, 2)));
        assert_eq!(level(&bank).tile_at(-1, 0), None);
        assert_eq!(level(&bank).tile_at(16 * 32, 0), None, "past the map");
    }

    #[test]
    fn the_room_follows_the_ways_out() {
        let mut bank = vec![0u8; BANK_SIZE];
        // Row 0: screens 0-3 open to the right, 1-4 to the left, screen 4 closed on the right.
        bank[0x3000] = 0x13; // screen 0 right (and left), screen 1 right and left
        bank[0x3001] = 0x33; // screens 2 and 3 both ways
        bank[0x3002] = 0x20; // screen 4 left only
        let level = level(&bank);
        // The camera on screen 1 exactly: screens 0 and 2, 3 shown.
        assert_eq!(level.room(0), (0, 3));
        let level = Level {
            camera_x: 3 * 256 + 8,
            ..level
        };
        // Screens 3 and 4 on the screen; 4 is closed to the right, 2 and 1 to the left.
        assert_eq!(level.room(0), (1, 4));
    }
}
