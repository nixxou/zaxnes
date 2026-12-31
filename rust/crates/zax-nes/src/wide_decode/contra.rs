//! Contra (USA) and Probotector (Europe): the margins of a horizontal level, decoded from its
//! screens in PRG-ROM, past the 128 pixels each side the game's two nametables hold.
//!
//! The game draws its background as its scroll routine (`$DC4B`, fixed bank) and its screen
//! loader (`$E15B`) read the level, the pointers of the level in play kept in RAM by its header
//! (copied to `$40`-`$5F` from bank 2 `$B319 + 32 level`):
//!
//! * `$42`/`$43` point at the level's table of screens in PRG bank 2: screen `s` at the word
//!   `+ 2 s`, the screens one after another across;
//! * a screen is 8 x 7 super-tiles of 32 x 32 pixels, row first, packed: a byte under `$80` is a
//!   super-tile, `$80 + n` (under `$F0`) repeats the next byte `n` times, `$F0 + r` copies the
//!   screen's row `r` (8 super-tiles) already unpacked;
//! * `$44`/`$45` point at the super-tiles in PRG bank 3, 16 CHR tiles each, row first;
//!   `$46`/`$47` at their attribute bytes, one each (the super-tile rows are the nametable's
//!   attribute rows 0-6: its tile rows 0-27);
//! * the camera is `$64` (screen) and `$65` (pixel); the scroll stops one screen past `$58`
//!   (the header's last screen, `$FF` once it has stopped);
//! * `$40` non-zero: a base level (corridors, one screen at a time), `$41` non-zero: the
//!   waterfall (vertical): neither is decoded.
//!
//! The decoder checks itself against the PPU (a quarter of the centre must show the level: the
//! first level's bridges blow up into the background) and keeps the columns the nametables still
//! hold for their place as the game drew them (a bridge blown up), as for the Mega Man games. A
//! bridge blown up further behind than the nametables hold shows whole again.

use super::{megaman, resolve_ring, BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// The decoder.
pub struct Contra;

/// CRC-32 of Contra (USA)'s data, iNES header excluded.
pub const SOURCE_CRC: u32 = 0xF603_5030;
/// CRC-32 of Probotector (Europe)'s data: the same RAM and banks.
pub const SOURCE_CRC_EUROPE: u32 = 0xB13F_00D4;

const INDOOR: u16 = 0x0040;
const VERTICAL: u16 = 0x0041;
const SCREENS: u16 = 0x0042;
const SUPER_TILES: u16 = 0x0044;
const ATTRIBUTES: u16 = 0x0046;
const STOP_SCREEN: u16 = 0x0058;
const SCREEN: u16 = 0x0064;
const SCREEN_X: u16 = 0x0065;

const BANK_SIZE: usize = 0x4000;
const SCREEN_BANK: usize = 2;
const TILE_BANK: usize = 3;
/// A screen's super-tiles across and down.
const ACROSS: usize = 8;
const DOWN: usize = 7;
/// The screens unpacked around the camera: one behind it, its own and two ahead (a margin of
/// 248 pixels each side at most).
const BEHIND: i32 = 1;
const AHEAD: i32 = 2;

/// A screen unpacked: its 56 super-tiles, row first.
type Screen = [u8; ACROSS * DOWN];

/// Unpacks the screen at `start` of `bank` (an address in `$8000-$BFFF`) as `$E15B` does.
fn unpack(bank: &[u8], start: usize) -> Option<Screen> {
    let mut screen = [0u8; ACROSS * DOWN];
    let mut at = start.checked_sub(0x8000)?;
    let mut filled = 0;
    let mut next = || {
        let byte = *bank.get(at)?;
        at += 1;
        Some(byte)
    };
    while filled < screen.len() {
        let byte = next()?;
        if byte < 0x80 {
            screen[filled] = byte;
            filled += 1;
        } else if byte < 0xF0 {
            let value = next()?;
            for _ in 0..(byte & 0x7F) {
                if filled < screen.len() {
                    screen[filled] = value;
                    filled += 1;
                }
            }
        } else {
            let row = usize::from(byte & 0x0F) * ACROSS;
            for offset in 0..ACROSS {
                if filled < screen.len() {
                    screen[filled] = *screen.get(row + offset)?;
                    filled += 1;
                }
            }
        }
    }
    Some(screen)
}

/// What one row's decoding reads: the screens around the camera, unpacked.
struct Level<'a> {
    tiles: &'a [u8],
    super_tiles: usize,
    attributes: usize,
    /// The first unpacked screen's number, and the screens from it.
    first: i32,
    screens: Vec<Option<Screen>>,
    /// The level's screens, `0..end`.
    end: i32,
    /// The first level, whose bridges blow up.
    bridges: bool,
}

impl Level<'_> {
    fn at(&self, address: usize) -> Option<u8> {
        self.tiles.get(address.checked_sub(0x8000)?).copied()
    }

    /// CHR tile and sub-palette of world tile column `world`, nametable row `tile_row`.
    fn tile_at(&self, world: i32, tile_row: i32) -> Option<(u8, u8)> {
        let screen = world.div_euclid(32);
        if !(0..self.end).contains(&screen) || !(0..28).contains(&tile_row) {
            return None;
        }
        let unpacked = self
            .screens
            .get(usize::try_from(screen - self.first).ok()?)?
            .as_ref()?;
        let column = usize::try_from(world.rem_euclid(32)).ok()?;
        let row = usize::try_from(tile_row).ok()?;
        let super_tile = usize::from(unpacked[(row >> 2) * ACROSS + (column >> 2)]);
        let tile = self.at(self.super_tiles + 16 * super_tile + (row & 3) * 4 + (column & 3))?;
        let attribute = self.at(self.attributes + super_tile)?;
        let palette = (attribute >> (((row & 2) << 1) | (column & 2))) & 3;
        Some((tile, palette))
    }

    /// The tile of world tile column `world`, row `tile_row` once its bridge has blown up, as
    /// the game redraws it: nothing but the bank's edges (its first column, its last); `None`
    /// where there is no bridge.
    fn blown_bridge(&self, world: i32, tile_row: i32) -> Option<u8> {
        if !self.bridges {
            return None;
        }
        let screen = world.div_euclid(32);
        let unpacked = self
            .screens
            .get(usize::try_from(screen - self.first).ok()?)?
            .as_ref()?;
        let column = usize::try_from(world.rem_euclid(32)).ok()?;
        let row = usize::try_from(tile_row).ok()?;
        let super_tile = *unpacked.get((row >> 2) * ACROSS + (column >> 2))?;
        match (super_tile, column & 3) {
            (BRIDGE_START, 0) => Some(BRIDGE_START_EDGE[row & 3]),
            (BRIDGE_END, 3) => Some(BRIDGE_END_EDGE[row & 3]),
            (BRIDGE_START | BRIDGE_MIDDLE | BRIDGE_END, _) => Some(0),
            _ => None,
        }
    }
}

/// The first level's bridges: their super-tiles, and the tiles the game leaves of their first
/// and last columns once they have blown up (the island's edges).
const BRIDGE_START: u8 = 0x03;
const BRIDGE_MIDDLE: u8 = 0x29;
const BRIDGE_END: u8 = 0x37;
const BRIDGE_START_EDGE: [u8; 4] = [0xC2, 0xD2, 0x00, 0xD3];
const BRIDGE_END_EDGE: [u8; 4] = [0xC4, 0xD4, 0x00, 0x00];
const LEVEL: u16 = 0x0030;

fn word(memory: &DecoderMemory<'_>, address: u16) -> usize {
    usize::from(memory.ram(address)) | (usize::from(memory.ram(address + 1)) << 8)
}

impl MarginDecoder for Contra {
    fn decode_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        if memory.ram(INDOOR) != 0 || memory.ram(VERTICAL) != 0 {
            return false;
        }
        let bank = |number: usize| {
            memory
                .prg_rom
                .get(number * BANK_SIZE..(number + 1) * BANK_SIZE)
        };
        let (Some(screen_bank), Some(tiles)) = (bank(SCREEN_BANK), bank(TILE_BANK)) else {
            return false;
        };
        let camera = (i32::from(memory.ram(SCREEN)) << 8) | i32::from(memory.ram(SCREEN_X));
        // The scroll stops one screen past `$58`; once it has, `$58` is `$FF` and the camera
        // shows the last screen.
        let stop = memory.ram(STOP_SCREEN);
        let end = if stop == 0xFF {
            ((camera + 255) >> 8) + 1
        } else {
            i32::from(stop) + 2
        };
        let table = word(memory, SCREENS);
        let first = (camera >> 8) - BEHIND;
        let screens = (first..=(camera >> 8) + AHEAD)
            .map(|screen| {
                if !(0..end).contains(&screen) {
                    return None;
                }
                let entry = table.checked_sub(0x8000)? + 2 * usize::try_from(screen).ok()?;
                let start = usize::from(*screen_bank.get(entry)?)
                    | (usize::from(*screen_bank.get(entry + 1)?) << 8);
                unpack(screen_bank, start)
            })
            .collect();
        let level = Level {
            tiles,
            super_tiles: word(memory, SUPER_TILES),
            attributes: word(memory, ATTRIBUTES),
            first,
            screens,
            end,
            bridges: memory.ram(LEVEL) == 0,
        };
        decode(memory, *row, columns, out, camera, end * 32, &level)
    }
}

/// Whether screen column `column` of the nametables holds world tile column `world`, not an older
/// column of the ring: `megaman::column_is_current`, but for two things of this game.
///
/// * Only the layout's 28 rows are compared: the two rows under the super-tiles (`tile_at` gives
///   none there) are not the level's, and counted as differences they made every column look
///   older than itself.
/// * A column the game drew before a state was loaded has its matching rows written "never"
///   (0): it is still this place's when every row that differs was written since. A weapon box
///   shot to pieces after the load, its rows of rock newer than the rest, came back whole in the
///   left margin from the layout (the owner's movie mv2 of 2026-12-31, started from a state).
///   An older column of the ring has rows that differ written with the ones that match.
fn column_is_current(
    memory: &DecoderMemory<'_>,
    row: BackgroundRow,
    column: i32,
    world: i32,
    tile_at: &dyn Fn(i32, i32) -> Option<(u8, u8)>,
) -> bool {
    let mut newest_match = 0u32;
    let mut oldest_difference = u32::MAX;
    let mut matching = 0;
    for tile_row in 0i32..28 {
        let Some((tile, _)) = tile_at(world, tile_row) else {
            continue;
        };
        #[allow(clippy::cast_sign_loss, clippy::cast_possible_truncation)] // 0..28.
        let v = (row.v & !0x03E0) | ((tile_row as u16) << 5);
        let address = megaman::nametable_address(BackgroundRow { v, ..row }, column);
        let written = (memory.nametable_written)(address);
        if (memory.nametable)(address) == tile {
            matching += 1;
            newest_match = newest_match.max(written);
        } else {
            oldest_difference = oldest_difference.min(written);
        }
    }
    matching >= 4 && oldest_difference > newest_match
}

/// Whether the colours of screen column `column` of `row` (a column the nametables hold for
/// world tile column `world`) are the nametables' own: the column was redrawn in this super-tile
/// row (a tile of its 4 rows differs from the level) and the attribute byte was not written since.
///
/// An enemy that writes the background (`$C536`) writes the attribute byte of its super-tile with
/// its tiles, before them in the same buffer. A weapon box shot to pieces is redrawn as rock with
/// the rock's colours: taken with the level's (the box's grey, white and red), its rock showed as
/// debris in the left margin (the owner's movie mv2 of 2026-12-31, frames 892-1071). Columns
/// as the level has them keep the level's colours: at the ring's oldest edge the game writes the
/// next place's attribute byte (every 16 pixels, `$DF48`) before the last columns of the old
/// place's super-tile are overwritten. Such an attribute is written after the redraw, so a redrawn
/// column there keeps the level's colours too.
fn redrawn_colours(
    memory: &DecoderMemory<'_>,
    row: BackgroundRow,
    column: i32,
    world: i32,
    tile_at: &dyn Fn(i32, i32) -> Option<(u8, u8)>,
) -> bool {
    let top = i32::from(row.coarse_y()) & !3;
    let mut redrawn = None;
    let mut attribute = None;
    for tile_row in top..top + 4 {
        let Some((tile, _)) = tile_at(world, tile_row) else {
            continue;
        };
        #[allow(clippy::cast_sign_loss, clippy::cast_possible_truncation)] // 0..28.
        let v = (row.v & !0x03E0) | ((tile_row as u16) << 5);
        let address = megaman::nametable_address(BackgroundRow { v, ..row }, column);
        attribute = Some(
            (address & 0x2C00) | 0x03C0 | (((address >> 7) & 7) << 3) | ((address & 0x1F) >> 2),
        );
        if (memory.nametable)(address) != tile {
            let written = (memory.nametable_written)(address);
            redrawn = Some(redrawn.map_or(written, |newest: u32| newest.max(written)));
        }
    }
    match (redrawn, attribute) {
        (Some(redrawn), Some(attribute)) => (memory.nametable_written)(attribute) <= redrawn,
        _ => false,
    }
}

/// How many of the centre's 32 columns must show the level for a row to be decoded: the bridges
/// of the first level blow up into the background (16 columns of a row at most), and the title
/// and the screens between levels hide the margins anyway (the hack's extents at 0).
const CENTRE_MATCHES: usize = 8;

/// The margins of `row`, as `megaman::decode_row` does them but for the centre's check: a row
/// is the level's when a quarter of the centre shows it.
fn decode(
    memory: &DecoderMemory<'_>,
    row: BackgroundRow,
    columns: &mut dyn Iterator<Item = i32>,
    out: &mut Vec<DecodedTile>,
    camera: i32,
    end: i32,
    level: &Level<'_>,
) -> bool {
    let coarse_y = i32::from(row.coarse_y());
    if !(0..28).contains(&coarse_y) {
        return false;
    }
    let tile_at = |world: i32, tile_row: i32| level.tile_at(world, tile_row);
    let first_column = resolve_ring(row.ring_x() & 255, 256, camera) >> 3;
    let matching = (0..32)
        .filter(|&column| {
            tile_at(first_column + column, coarse_y).is_some_and(|(tile, _)| {
                (memory.nametable)(megaman::nametable_address(row, column)) == tile
            })
        })
        .count();
    if matching < CENTRE_MATCHES {
        return false;
    }
    for column in columns {
        let world = first_column + column;
        if !(0..end).contains(&world) {
            continue;
        }
        // A column the nametables hold for this very place shows what the game drew there (a
        // bridge blown up, a weapon box shot to pieces); its colours are the level's but where
        // the game redrew it with its own.
        let layout = tile_at(world, coarse_y);
        let decoded = if column_is_current(memory, row, column, world, &tile_at) {
            let (tile, palette) = megaman::nametable_tile(memory, row, column);
            let palette = if redrawn_colours(memory, row, column, world, &tile_at) {
                palette
            } else {
                layout.map_or(palette, |(_, palette)| palette)
            };
            Some((tile, palette))
        } else if 8 * world < camera {
            // Behind the screen, past what the nametables hold: a bridge there has blown up (the
            // game does not scroll back).
            layout.map(|(tile, palette)| {
                (level.blown_bridge(world, coarse_y).unwrap_or(tile), palette)
            })
        } else {
            layout
        };
        if let Some((tile, palette)) = decoded {
            out.push(DecodedTile {
                column,
                tile,
                palette,
            });
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn screens_unpack_as_the_game_does() {
        let mut bank = vec![0u8; BANK_SIZE];
        // Two super-tiles, a run of 6 of super-tile 9, then row 0 copied six times.
        bank[0x100..0x10A].copy_from_slice(&[1, 2, 0x86, 9, 0xF0, 0xF0, 0xF0, 0xF0, 0xF0, 0xF0]);
        let screen = unpack(&bank, 0x8100).unwrap();
        assert_eq!(&screen[..8], &[1, 2, 9, 9, 9, 9, 9, 9]);
        assert_eq!(&screen[48..], &[1, 2, 9, 9, 9, 9, 9, 9]);
        // A screen that runs off the bank is none.
        assert_eq!(unpack(&bank, 0xBFFF), None);
    }

    #[test]
    fn a_column_drawn_before_a_state_load_is_current_once_overwritten_since() {
        // The layout: tile 0x40 + row in every row; the nametables hold it but rows 16-19 (a box
        // shot to pieces), with the write frames each case gives.
        let layout = |_: i32, tile_row: i32| {
            (0..28)
                .contains(&tile_row)
                .then(|| (0x40 + u8::try_from(tile_row).unwrap(), 0u8))
        };
        let row = BackgroundRow {
            line: 0,
            v: 0,
            fine_x: 0,
        };
        let check = |differs: &dyn Fn(u16) -> bool, written: &dyn Fn(u16) -> u32| {
            let nametable = |address: u16| {
                let tile_row = u8::try_from((address >> 5) & 0x1F).unwrap();
                if differs(address) {
                    0x08
                } else {
                    0x40 + tile_row
                }
            };
            let memory = DecoderMemory {
                ram: &[],
                prg_ram: &[],
                prg_rom: &[],
                nametable: &nametable,
                nametable_written: written,
            };
            column_is_current(&memory, row, 3, 100, &layout)
        };
        let box_rows = |address: u16| (16..20).contains(&((address >> 5) & 0x1F));
        let after_load = |address: u16| -> u32 {
            if box_rows(address) {
                5
            } else {
                0
            }
        };
        let both_since = |address: u16| -> u32 {
            if box_rows(address) {
                9
            } else {
                4
            }
        };
        let before = |address: u16| -> u32 {
            if box_rows(address) {
                4
            } else {
                9
            }
        };
        let never = |_: u16| 0u32;
        assert!(
            check(&box_rows, &after_load),
            "drawn before the load, shot since"
        );
        assert!(
            check(&box_rows, &both_since),
            "drawn and shot since the load"
        );
        assert!(
            !check(&box_rows, &never),
            "an older column, all before the load"
        );
        assert!(
            !check(&box_rows, &before),
            "an older column, its differences older"
        );
        // The two rows under the super-tiles count for nothing, whenever they were written.
        let under = |address: u16| box_rows(address) || ((address >> 5) & 0x1F) >= 28;
        assert!(check(&under, &both_since));
    }

    #[test]
    fn a_redrawn_column_keeps_the_colours_the_game_wrote() {
        // The layout: tile 0x40 + row in every row; the nametables hold it but rows 16-19 (a box
        // redrawn as rock), its attribute byte written at frame `attribute_at`.
        let layout = |_: i32, tile_row: i32| {
            (0..28)
                .contains(&tile_row)
                .then(|| (0x40 + u8::try_from(tile_row).unwrap(), 0u8))
        };
        let check = |coarse_y: u16, redrawn: bool, attribute_at: u32| {
            let box_rows = |address: u16| (16..20).contains(&((address >> 5) & 0x1F));
            let nametable = |address: u16| {
                let tile_row = u8::try_from((address >> 5) & 0x1F).unwrap();
                if redrawn && address & 0x03C0 != 0x03C0 && box_rows(address) {
                    0x08
                } else {
                    0x40 + tile_row
                }
            };
            let written = |address: u16| -> u32 {
                if address & 0x03C0 == 0x03C0 {
                    attribute_at
                } else if box_rows(address) {
                    5
                } else {
                    0
                }
            };
            let memory = DecoderMemory {
                ram: &[],
                prg_ram: &[],
                prg_rom: &[],
                nametable: &nametable,
                nametable_written: &written,
            };
            let row = BackgroundRow {
                line: 0,
                v: coarse_y << 5,
                fine_x: 0,
            };
            redrawn_colours(&memory, row, 3, 100, &layout)
        };
        assert!(check(17, true, 5), "written with the redraw");
        assert!(check(17, true, 0), "written before a state load");
        assert!(
            !check(17, true, 9),
            "the next place's attribute, written since"
        );
        assert!(!check(12, true, 5), "another super-tile row");
        assert!(!check(17, false, 5), "nothing redrawn");
    }

    #[test]
    fn tiles_come_from_the_super_tiles() {
        let mut tiles = vec![0u8; BANK_SIZE];
        // Super-tile 3 at $8000 + 48: tiles $40 + i; its attribute (at $9000 + 3) TL 0 TR 1 BL 2
        // BR 3.
        for (index, tile) in tiles[48..64].iter_mut().enumerate() {
            *tile = 0x40 + u8::try_from(index).unwrap();
        }
        tiles[0x1003] = 0b11_10_01_00;
        let mut screen = [0u8; ACROSS * DOWN];
        // Row 2, column 5 of the screen.
        screen[2 * ACROSS + 5] = 3;
        let level = Level {
            tiles: &tiles,
            super_tiles: 0x8000,
            attributes: 0x9000,
            first: 1,
            screens: vec![None, Some(screen)],
            end: 3,
            bridges: false,
        };
        // Screen 2, tile column 20 (super-tile column 5), tile row 8 (super-tile row 2).
        assert_eq!(level.tile_at(64 + 20, 8), Some((0x40, 0)));
        assert_eq!(level.tile_at(64 + 23, 8), Some((0x43, 1)));
        assert_eq!(level.tile_at(64 + 21, 11), Some((0x4D, 2)));
        assert_eq!(level.tile_at(64 + 22, 10), Some((0x4A, 3)));
        assert_eq!(level.tile_at(64 + 20, 28), None, "under the super-tiles");
        assert_eq!(level.tile_at(32, 8), None, "a screen not unpacked");
        assert_eq!(level.tile_at(96, 8), None, "past the level");
    }
}
