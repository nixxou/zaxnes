//! The Goonies II (USA, and its Europe and Japan builds): the margins of the side view, the ring of two nametables limited to the
//! area, and nothing beside the status bar nor in the other views.
//!
//! The side view (`$00` = 5, `$1C` = 3) scrolls across an area of whole screens: the camera
//! `$30:$2F` stays within the pages `[$6A, $6B - 1]` the table `$F564` gives for the world `$20`
//! and the area `$3D` (bank 6 `$8710`, `$872B`, through `$F548`). The game keeps the area in a ring
//! of two nametables side by side (vertical mirroring, 512 pixels): on entering an area it draws
//! the whole ring, and while it scrolls it draws the next block of four columns 96 to 128 pixels
//! past the right edge (scrolling right) or 128 to 160 past the left one (scrolling left). The
//! ring so holds at least 96 pixels on each side of the screen, drawn by the game with the doors,
//! locks and items as they are: the margins are those columns, as far as the area goes.
//!
//! The status bar is the top of the left nametable, drawn with no scroll until the sprite 0
//! split (sprite 0 at y `$27`, `$C10E`); its rows (captured on lines below 44) show nothing
//! beside the bar. The title, the maps, the first-person rooms and the other views show nothing
//! in the margins either.

use super::{BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// The decoder, with the build's place of the area bounds' table.
pub struct Goonies2 {
    /// The area bounds' table of pointers, per world `$20` (USA `$F564`, read at `$F548`).
    area_table: u16,
}

/// The USA build.
pub const USA: Goonies2 = Goonies2 { area_table: 0xF564 };

/// The Europe build: its fixed bank 7 bytes later from `$C0BD` on.
pub const EUROPE: Goonies2 = Goonies2 { area_table: 0xF56B };

/// The Japan build (Goonies 2: Fratelli Saigo no Chousen): its fixed bank `$BE` bytes earlier
/// there.
pub const JAPAN: Goonies2 = Goonies2 { area_table: 0xF4A6 };

/// CRC-32 of the ROM's data, iNES header excluded.
pub const SOURCE_CRC: u32 = 0x9995_77B6;

/// CRC-32 of the Europe build's data (PAL).
pub const SOURCE_CRC_EUROPE: u32 = 0x8897_A8F1;

/// CRC-32 of the Japan build's data.
pub const SOURCE_CRC_JAPAN: u32 = 0x92F0_4530;

/// The columns of the ring the game keeps drawn on each side of the screen, in pixels.
pub const RING_MARGIN: i32 = 96;

/// Rows captured above this line are the status bar's (the split under it is near line 44).
const STATUS_LINES: i32 = 44;

/// The fixed bank's place in the PRG-ROM image (UNROM: the last of eight 16 KiB banks).
const FIXED_BANK: usize = 7 * 0x4000;

/// A byte of the fixed bank at CPU address `address` (`$C000-$FFFF`).
fn fixed(memory: &DecoderMemory<'_>, address: u16) -> Option<u8> {
    let offset = FIXED_BANK + usize::from(address.checked_sub(0xC000)?);
    memory.prg_rom.get(offset).copied()
}

/// The pages `[first, end)` of the area the camera is in, as `$F548` reads them.
fn area_pages(memory: &DecoderMemory<'_>, area_table: u16) -> Option<(i32, i32)> {
    let world = memory.ram(0x20);
    if world > 3 {
        return None;
    }
    let entry = area_table + u16::from(world) * 2;
    let pointer = u16::from(fixed(memory, entry)?) | (u16::from(fixed(memory, entry + 1)?) << 8);
    let area = pointer.checked_add(u16::from(memory.ram(0x3D)) * 2)?;
    let first = i32::from(fixed(memory, area)?);
    let end = i32::from(fixed(memory, area + 1)?);
    (first < end).then_some((first, end))
}

/// The world x of the camera row `row` was drawn at: the ring's x of its left edge, taken on the
/// 512-pixel period nearest the camera `$30:$2F` (the logic may have moved it since the picture).
fn row_camera(memory: &DecoderMemory<'_>, row: &BackgroundRow) -> i32 {
    let camera = i32::from(memory.ram(0x2F)) | (i32::from(memory.ram(0x30)) << 8);
    let ring = row.ring_x();
    let delta = (ring - camera).rem_euclid(512);
    camera + if delta >= 256 { delta - 512 } else { delta }
}

impl MarginDecoder for Goonies2 {
    fn decode_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        // Handled whole: nothing outside the side view's playfield.
        if memory.ram(0x00) != 5 || memory.ram(0x1C) != 3 || row.line < STATUS_LINES {
            return true;
        }
        let Some((first, end)) = area_pages(memory, self.area_table) else {
            return true;
        };
        let camera = row_camera(memory, row);
        let fine = i32::from(row.fine_x);
        for column in columns {
            let x = 8 * column - fine;
            if x + 8 <= -RING_MARGIN || x >= 256 + RING_MARGIN {
                continue;
            }
            let world = camera + x;
            if world < first * 256 || world + 8 > end * 256 {
                continue;
            }
            let (tile, palette) = nametable_tile(memory, *row, column);
            out.push(DecodedTile { column, tile, palette });
        }
        true
    }
}

/// The tile and sub-palette the nametables hold at screen column `column` of `row`.
fn nametable_tile(memory: &DecoderMemory<'_>, row: BackgroundRow, column: i32) -> (u8, u8) {
    let address = nametable_address(row, column);
    let tile = (memory.nametable)(address);
    let table = address & 0x2C00;
    let tile_column = address & 0x1F;
    let tile_row = (address >> 5) & 0x1F;
    let attribute =
        (memory.nametable)(table | 0x03C0 | ((tile_row >> 2) << 3) | (tile_column >> 2));
    let shift = ((tile_row & 2) << 1) | (tile_column & 2);
    (tile, (attribute >> shift) & 3)
}

/// The nametable address of screen column `column` (0 = the left edge) of `row`, on the plane
/// of two nametables side by side.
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

#[cfg(test)]
mod tests {
    use super::*;

    /// A PRG-ROM image whose area table gives the world 0, area 1 the pages [1, 4).
    fn rom() -> Vec<u8> {
        let mut rom = vec![0u8; 8 * 0x4000];
        let at = FIXED_BANK + usize::from(USA.area_table - 0xC000);
        rom[at] = 0x6C;
        rom[at + 1] = 0xF5;
        let pairs = FIXED_BANK + 0x356C;
        rom[pairs..pairs + 4].copy_from_slice(&[0, 3, 1, 4]);
        rom
    }

    fn ram(camera: u16, area: u8) -> Vec<u8> {
        let mut ram = vec![0u8; 0x800];
        ram[0x00] = 5;
        ram[0x1C] = 3;
        ram[0x3D] = area;
        ram[0x2F] = (camera & 0xFF) as u8;
        ram[0x30] = (camera >> 8) as u8;
        ram
    }

    fn decode(ram: &[u8], rom: &[u8], line: i32, v: u16) -> (bool, Vec<DecodedTile>) {
        let memory = DecoderMemory {
            ram,
            prg_ram: &[],
            prg_rom: rom,
            nametable: &|_| 7,
            nametable_written: &|_| 0,
        };
        let mut out = Vec::new();
        let row = BackgroundRow { line, v, fine_x: 0 };
        let handled = USA.decode_row(&memory, &row, &mut (-16..0).chain(32..48), &mut out);
        (handled, out)
    }

    #[test]
    fn the_margins_are_the_ring_within_the_area() {
        let rom = rom();
        // Area 1: pages [1, 4); the camera at 256 (its left stop): no left margin, the right one
        // the ring's 96 pixels (12 columns).
        let (handled, out) = decode(&ram(0x100, 1), &rom, 100, 0x0400 | (12 << 5));
        assert!(handled);
        assert!(out.iter().all(|t| t.column >= 32));
        assert_eq!(out.len(), 12);
        // The camera at 512: both margins, 12 columns each.
        let (_, out) = decode(&ram(0x200, 1), &rom, 100, 12 << 5);
        assert_eq!(out.len(), 24);
        // At its right stop (768): no right margin.
        let (_, out) = decode(&ram(0x300, 1), &rom, 100, 0x0400 | (12 << 5));
        assert!(out.iter().all(|t| t.column < 0));
        assert_eq!(out.len(), 12);
    }

    #[test]
    fn the_status_bar_and_the_other_views_show_nothing() {
        let rom = rom();
        let (handled, out) = decode(&ram(0x200, 1), &rom, 33, 4 << 5);
        assert!(handled && out.is_empty());
        let mut other = ram(0x200, 1);
        other[0x1C] = 5;
        let (handled, out) = decode(&other, &rom, 100, 12 << 5);
        assert!(handled && out.is_empty());
    }
}
