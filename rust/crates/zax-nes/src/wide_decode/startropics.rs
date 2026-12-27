//! StarTropics (USA): the margins of the overworld, from its map screens.
//!
//! The overworld (and the villages, `GameMode` `$00` 0 or 1) is a grid of screens, 16 a row, its
//! screen numbers at `MapScreens` (`$0400`, `DecodeMapScreens`). A screen is 16 x 15 metatiles of
//! 16 x 16 pixels, in the map bank `MapBank` (`$0132`, an 8 KiB bank at `$C000`), the map set
//! `MapSet` (`$0133`) a byte offset in its header: `$C002 + set` the screen table (a word a
//! screen), `$C004 + set` the metatiles (6 bytes: +1 the attribute, its bits 0-1 the palette;
//! +2-+5 the top-left, top-right, bottom-left and bottom-right tiles). A screen's data is its 15
//! row pointers, run-length coded (`MapDecodeScreen`, bank 30): `$0n`/`$1n` a high byte then n
//! steps added to the pointer, `$2n` a pointer n times, `$3n` and up n literal pointers, `$00`
//! the end. A row is 16 metatile numbers (`MapUnpackRow`): `$80`-`$FF` (b & 7, 0 for 8) copies of
//! (b >> 3) & 15, `$2n` n literal numbers (0 for 16), any other `$xn` the next number n times
//! (0 for 16), `$00` the end. (The format as the disassembly's `docs/DATA.md` gives it, checked
//! against the nametables: 939 of 960 tiles on the first screen of chapter 1, the others the
//! tile patches and the second layer of some metatiles.)
//!
//! A nametable row is that row of a screen (15 metatiles = the 30 rows of a nametable); the
//! decoder takes, for each row, the screen row of the grid (Mike's, or the one above or below it
//! while the camera scrolls between two) whose tiles the row's centre shows, and the margin
//! columns from the screens left and right of it (the ring of 64 columns near the camera, Mike's
//! position less 128 pixels). A row whose centre shows no screen row of the map (the status bar,
//! a building, the dungeons, the menus) keeps empty margins.

use super::{BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// The decoder.
pub struct StarTropics;

/// CRC-32 of the ROM's data (iNES header excluded).
pub const SOURCE_CRC: u32 = 0x8891_29CB;

const GAME_MODE: u16 = 0x0000;
const PLAYER_X: u16 = 0x0032;
const PLAYER_X_SCREEN: u16 = 0x0033;
const PLAYER_Y_SCREEN: u16 = 0x0035;
const MAP_BANK: u16 = 0x0132;
const MAP_SET: u16 = 0x0133;
const MAP_SCREENS: u16 = 0x0400;
/// The ring of two nametables side by side, in tile columns.
const RING: i32 = 64;
/// How many of a row's 32 visible columns must show the map.
const CENTRE_MATCHES: usize = 26;

impl MarginDecoder for StarTropics {
    fn decode_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        let coarse_y = i32::from(row.coarse_y());
        if memory.ram(GAME_MODE) & 0x7F > 1 || coarse_y >= 30 {
            return true;
        }
        let Some(map) = Map::of(memory) else {
            return true;
        };
        let player = (i32::from(memory.ram(PLAYER_X_SCREEN)) << 8) | i32::from(memory.ram(PLAYER_X));
        let ring_left = i32::from(row.nametable_x()) * 32 + i32::from(row.coarse_x());
        let left = super::resolve_ring(ring_left, RING, (player - 128) >> 3);
        let player_row = i32::from(memory.ram(PLAYER_Y_SCREEN));
        let mut best: Option<(usize, i32)> = None;
        for screen_row in [player_row, player_row - 1, player_row + 1] {
            if !(0..16).contains(&screen_row) {
                continue;
            }
            let matching = (0..32)
                .filter(|&column| {
                    map.tile(memory, left + column, screen_row, coarse_y).is_some_and(|(tile, _)| {
                        (memory.nametable)(nametable_address(*row, column)) == tile
                    })
                })
                .count();
            if best.is_none_or(|(most, _)| matching > most) {
                best = Some((matching, screen_row));
            }
        }
        let Some((matching, screen_row)) = best else {
            return true;
        };
        if matching < CENTRE_MATCHES {
            return true;
        }
        for column in columns {
            if let Some((tile, palette)) = map.tile(memory, left + column, screen_row, coarse_y) {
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

/// The map in play: its bank, screen table and metatiles.
struct Map {
    bank: usize,
    screens: u16,
    metatiles: u16,
}

impl Map {
    fn of(memory: &DecoderMemory<'_>) -> Option<Self> {
        let bank = usize::from(memory.ram(MAP_BANK));
        let set = u16::from(memory.ram(MAP_SET));
        let mut map = Self {
            bank,
            screens: 0,
            metatiles: 0,
        };
        map.screens = map.word(memory, 0xC002 + set)?;
        map.metatiles = map.word(memory, 0xC004 + set)?;
        Some(map)
    }

    /// A byte of the map bank at CPU `address` (`$C000`-`$DFFF`).
    fn byte(&self, memory: &DecoderMemory<'_>, address: u16) -> Option<u8> {
        let offset = usize::from(address.checked_sub(0xC000)?);
        if offset >= 0x2000 {
            return None;
        }
        memory.prg_rom.get(self.bank * 0x2000 + offset).copied()
    }

    fn word(&self, memory: &DecoderMemory<'_>, address: u16) -> Option<u16> {
        Some(u16::from(self.byte(memory, address)?) | (u16::from(self.byte(memory, address.checked_add(1)?)?) << 8))
    }

    /// The pointer of row `wanted` (0-14) of screen `screen` (`MapDecodeScreen`).
    fn row_pointer(&self, memory: &DecoderMemory<'_>, screen: u8, wanted: usize) -> Option<u16> {
        let mut at = self.word(memory, self.screens.checked_add(u16::from(screen) * 2)?)?;
        let mut rows = 0usize;
        let mut value = 0u16;
        while rows < 15 {
            let op = self.byte(memory, at)?;
            at = at.checked_add(1)?;
            if op == 0 {
                return None;
            }
            let count = usize::from(op & 0x0F);
            match op >> 4 {
                0 | 1 => {
                    value = u16::from(self.byte(memory, at)?) << 8;
                    at = at.checked_add(1)?;
                    for _ in 0..count {
                        value = value.wrapping_add(u16::from(self.byte(memory, at)?));
                        at = at.checked_add(1)?;
                        if rows == wanted {
                            return Some(value);
                        }
                        rows += 1;
                    }
                }
                2 => {
                    value = self.word(memory, at)?;
                    at = at.checked_add(2)?;
                    if (rows..rows + count).contains(&wanted) {
                        return Some(value);
                    }
                    rows += count;
                }
                _ => {
                    for _ in 0..count {
                        let pointer = self.word(memory, at)?;
                        at = at.checked_add(2)?;
                        if rows == wanted {
                            return Some(pointer);
                        }
                        rows += 1;
                    }
                }
            }
        }
        None
    }

    /// Metatile `wanted` (0-15) of the row at `pointer` (`MapUnpackRow`).
    fn row_metatile(&self, memory: &DecoderMemory<'_>, pointer: u16, wanted: usize) -> Option<u8> {
        let mut at = pointer;
        let mut filled = 0usize;
        while filled < 16 {
            let op = self.byte(memory, at)?;
            if op == 0 {
                return None;
            }
            at = at.checked_add(1)?;
            if op & 0x80 != 0 {
                let count = match usize::from(op & 7) {
                    0 => 8,
                    n => n,
                };
                if (filled..filled + count).contains(&wanted) {
                    return Some((op >> 3) & 15);
                }
                filled += count;
                continue;
            }
            let count = match usize::from(op & 0x0F) {
                0 => 16,
                n => n,
            };
            if op >> 4 == 2 {
                if (filled..filled + count).contains(&wanted) {
                    return self.byte(memory, at.checked_add(u16::try_from(wanted - filled).ok()?)?);
                }
                at = at.checked_add(u16::try_from(count).ok()?)?;
            } else {
                let value = self.byte(memory, at)?;
                at = at.checked_add(1)?;
                if (filled..filled + count).contains(&wanted) {
                    return Some(value);
                }
            }
            filled += count;
        }
        None
    }

    /// The tile and palette at world tile column `x` of screen row `screen_row`, line `y` (0-29).
    fn tile(&self, memory: &DecoderMemory<'_>, x: i32, screen_row: i32, y: i32) -> Option<(u8, u8)> {
        let screen_x = x >> 5;
        if !(0..16).contains(&screen_x) {
            return None;
        }
        let index = u16::try_from(screen_row * 16 + screen_x).ok()?;
        let screen = memory.ram(MAP_SCREENS + index);
        let column = x & 31;
        let pointer = self.row_pointer(memory, screen, usize::try_from(y >> 1).ok()?)?;
        let metatile = self.row_metatile(memory, pointer, usize::try_from(column >> 1).ok()?)?;
        let entry = self.metatiles.checked_add(u16::from(metatile) * 6)?;
        let corner = u16::try_from((y & 1) * 2 + (column & 1)).ok()?;
        let tile = self.byte(memory, entry.checked_add(2 + corner)?)?;
        let palette = self.byte(memory, entry.checked_add(1)?)? & 3;
        Some((tile, palette))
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
