//! The Battle of Olympus (USA): the margins of a room, from the room's map the game keeps in RAM.
//!
//! On entering a room the game decodes all of it, three screens wide, into RAM: 11 rows of 48
//! metatiles (16 x 16 pixels) at `$0500`, a row every `$30` bytes. Its column drawer (`$D0C8`, the
//! world tile column in `$10`) reads, for each metatile of the column:
//!
//! - the byte at `$0500 + row x $30 + column / 2`;
//! - its four tiles at the word `$34` plus 4 x the byte (an 8-bit index, so the byte's top two
//!   bits drop out): top left, top right, bottom left, bottom right, in the bank of `$33` (MMC1,
//!   16 KiB at `$8000`, mapped by `$E709`) or the fixed bank;
//! - its palette, the low two bits of `$04C0 + (byte & $3F)` (`$D0F5`).
//!
//! The playfield is nametable rows 6-27 (`$D0C8`: the column starts at `$20C0`); the status bar
//! above uses its own scroll, rows 28-29 are blank. The playfield's scroll is the world tile column
//! `$28` and the fine x `$25` (`$D3F5`, after the sprite 0 split), the camera following the player
//! ($63:$64) between the room's columns `$26` and `$27` (`$CE31`): the room shows tile columns
//! `$26 - 16` to `$27 + 15` (all three screens but in a few rooms of Olympus' temple, `$D613`). The
//! decoder reads the map for the world column under each margin column and keeps a row only when
//! its visible columns are the room's (the self-check against the centre: the title, the name
//! entry, the dialogs, the maps and the menus keep empty margins).

use super::{resolve_ring, BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// The decoder.
pub struct BattleOfOlympus;

/// CRC-32 of the USA build's data (iNES header excluded).
pub const SOURCE_CRC: u32 = 0x6B53_006A;

/// CRC-32 of the European build's data: the same RAM and tables (its fixed bank moved).
pub const EUROPE_CRC: u32 = 0xA975_67A4;

/// CRC-32 of the Japanese build's data (Olympus no Tatakai): the room's map, its pointers and
/// the scroll at the same RAM (its code moved).
pub const JAPAN_CRC: u32 = 0x03D5_6CF7;

const MAP: u16 = 0x0500;
const MAP_STRIDE: i32 = 0x30;
const MAP_ROWS: i32 = 11;
const PALETTES: u16 = 0x04C0;
const TILES: u16 = 0x0034;
const BANK: u16 = 0x0033;
const SCROLL_COLUMN: u16 = 0x0028;
const ROOM_FIRST: u16 = 0x0026;
const ROOM_LAST: u16 = 0x0027;
/// The playfield's first nametable row.
const FIRST_ROW: i32 = 6;
/// How many of a row's 32 visible columns must show the room.
const CENTRE_MATCHES: usize = 28;
/// How many of the playfield's 22 x 32 visible tiles must show the room, and how many of those
/// must be other than its most common tile (the sky or a wall's fill): a text screen or a dialog
/// drawn on a cleared nametable whose blank tile happens to be the room's sky matches most rows,
/// but not the room's ground, trees and walls.
const PLAYFIELD_MATCHES: usize = 600;
const PLAYFIELD_SHAPES: usize = 64;

impl MarginDecoder for BattleOfOlympus {
    fn decode_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        let y = i32::from(row.coarse_y()) - FIRST_ROW;
        if !(0..MAP_ROWS * 2).contains(&y) {
            // The status bar above and the blank rows below: no margins.
            return true;
        }
        let room = Room::of(memory);
        let ring_left = i32::from(row.nametable_x()) * 32 + i32::from(row.coarse_x());
        let left = resolve_ring(ring_left, 64, i32::from(memory.ram(SCROLL_COLUMN)));
        let matching = (0..32)
            .filter(|&column| {
                room.tile(memory, left + column, y).is_some_and(|(tile, _)| {
                    (memory.nametable)(nametable_address(*row, column)) == tile
                })
            })
            .count();
        if matching < CENTRE_MATCHES || !room.on_screen(memory, *row, left) {
            return true;
        }
        for column in columns {
            if let Some((tile, palette)) = room.tile(memory, left + column, y) {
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

/// The room on screen, from its pointers in RAM.
struct Room {
    tiles: u16,
    bank: usize,
    first: i32,
    last: i32,
}

impl Room {
    fn of(memory: &DecoderMemory<'_>) -> Self {
        Self {
            tiles: u16::from(memory.ram(TILES)) | (u16::from(memory.ram(TILES + 1)) << 8),
            bank: usize::from(memory.ram(BANK) & 0x0F),
            first: i32::from(memory.ram(ROOM_FIRST)) - 16,
            last: i32::from(memory.ram(ROOM_LAST)) + 15,
        }
    }

    /// A byte of the CPU's `$8000`-`$FFFF` while the drawer runs: the bank of `$33` at `$8000`,
    /// the last 16 KiB at `$C000`.
    fn data(&self, memory: &DecoderMemory<'_>, address: u16) -> Option<u8> {
        let offset = usize::from(address.checked_sub(0x8000)?);
        let banks = (memory.prg_rom.len() / 0x4000).max(1);
        let bank = if offset >= 0x4000 { banks - 1 } else { self.bank % banks };
        memory.prg_rom.get(bank * 0x4000 + (offset & 0x3FFF)).copied()
    }

    /// Whether the whole playfield on display (the rows of `row`'s nametable, its left edge at
    /// world tile column `left`) is the room: [`PLAYFIELD_MATCHES`] tiles equal, of which
    /// [`PLAYFIELD_SHAPES`] are not the most common one.
    fn on_screen(&self, memory: &DecoderMemory<'_>, row: BackgroundRow, left: i32) -> bool {
        let mut counts = [0usize; 256];
        let mut matching = 0;
        for y in 0..MAP_ROWS * 2 {
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // 6..28.
            let coarse_y = (y + FIRST_ROW) as u16;
            for column in 0..32 {
                let Some((tile, _)) = self.tile(memory, left + column, y) else {
                    continue;
                };
                let address = (nametable_address(row, column) & !0x03E0) | (coarse_y << 5);
                if (memory.nametable)(address) == tile {
                    matching += 1;
                    counts[usize::from(tile)] += 1;
                }
            }
        }
        let common = counts.iter().copied().max().unwrap_or(0);
        matching >= PLAYFIELD_MATCHES && matching - common >= PLAYFIELD_SHAPES
    }

    /// The tile and palette at world tile column `x`, playfield tile row `y`.
    fn tile(&self, memory: &DecoderMemory<'_>, x: i32, y: i32) -> Option<(u8, u8)> {
        if x < self.first.max(0) || x > self.last.min(MAP_STRIDE * 2 - 1) {
            return None;
        }
        let cell = u16::try_from((y >> 1) * MAP_STRIDE + (x >> 1)).ok()?;
        let metatile = memory.ram(MAP + cell);
        let corner = u16::try_from((y & 1) * 2 + (x & 1)).ok()?;
        let tile = self.data(memory, self.tiles.checked_add(u16::from(metatile << 2) + corner)?)?;
        let palette = memory.ram(PALETTES + u16::from(metatile & 0x3F)) & 3;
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
