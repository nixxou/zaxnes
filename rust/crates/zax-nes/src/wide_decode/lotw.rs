//! Legacy of the Wizard (USA): the margins from the room's map, which the game keeps in RAM.
//!
//! A room is 64 metatiles of 16 pixels across and 12 down, the map at `$0500 + 12 c + r` (column
//! `c`, row `r`, `$CA54`): bits 0-5 the metatile, bits 6-7 its sub-palette. The game draws a
//! metatile column at the edge it scrolls toward, 16 pixels ahead (`$C7FE`, `$C871`), from the
//! map and the metatile table at `$79` (four tiles: upper left, lower left, upper right, lower
//! right; PRG bank 9 mapped at `$A000` while it draws, `$C833`) into nametable rows 0-23 of the
//! ring of two nametables. The camera is `$7C` × 16 + `$7B`. The margins are decoded from the map
//! for rows 0-23 (past the room's ends nothing); the status bar (rows 24-29, the band above the
//! playfield, `$D388`) keeps empty margins. A row is decoded only when most of its centre shows
//! the map; otherwise the margins stay empty.

use super::{resolve_ring, BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// The decoder.
pub struct Lotw;

/// CRC-32 of the ROM's data, iNES header excluded.
pub const SOURCE_CRC: u32 = 0xF181_C021;

const MAP: u16 = 0x0500;
const MAP_ROWS: u16 = 12;
/// The room's tile columns (64 metatiles).
const ROOM_COLUMNS: i32 = 128;
const CAMERA_METATILE: u16 = 0x007C;
const CAMERA_PIXEL: u16 = 0x007B;
const METATILES: u16 = 0x0079;
/// The PRG-ROM offset of the 8 KiB bank 9, mapped at `$A000` while the game draws.
const BANK_9: usize = 9 * 0x2000;
/// The nametable rows the map gives.
const PLAYFIELD_ROWS: u8 = 24;

/// A byte of the metatile table at CPU address `address` (bank 9 at `$A000`, the fixed bank).
fn table_byte(memory: &DecoderMemory<'_>, address: u16) -> Option<u8> {
    let offset = match address {
        0xA000..=0xBFFF => BANK_9 + usize::from(address - 0xA000),
        0xC000..=0xFFFF => {
            memory.prg_rom.len().checked_sub(0x4000)? + usize::from(address - 0xC000)
        }
        _ => return None,
    };
    memory.prg_rom.get(offset).copied()
}

/// Tile and sub-palette of room tile column `column`, nametable row `row` (0-23).
fn tile_at(memory: &DecoderMemory<'_>, column: i32, row: u8) -> Option<(u8, u8)> {
    if !(0..ROOM_COLUMNS).contains(&column) {
        return None;
    }
    let metatile_column = u16::try_from(column >> 1).ok()?;
    let byte = memory.ram(MAP + metatile_column * MAP_ROWS + u16::from(row >> 1));
    let table = u16::from(memory.ram(METATILES)) | (u16::from(memory.ram(METATILES + 1)) << 8);
    let index =
        u16::from(byte & 0x3F) * 4 + u16::try_from((column & 1) * 2).ok()? + u16::from(row & 1);
    Some((table_byte(memory, table.wrapping_add(index))?, byte >> 6))
}

impl MarginDecoder for Lotw {
    fn decode_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        let nametable_row = row.coarse_y();
        if nametable_row >= PLAYFIELD_ROWS {
            // The status bar (rows 24-29, shown above the playfield): its margins stay empty.
            return true;
        }
        let camera =
            i32::from(memory.ram(CAMERA_METATILE)) * 16 + i32::from(memory.ram(CAMERA_PIXEL));
        let left = resolve_ring(row.ring_x(), 512, camera) - i32::from(row.fine_x);
        let first = left >> 3;
        // The row must be the map's: most of its centre shows it.
        let matching = (0..32)
            .filter(|&column| {
                tile_at(memory, first + column, nametable_row).is_some_and(|(tile, _)| {
                    (memory.nametable)(super::history::nametable_address(*row, column)) == tile
                })
            })
            .count();
        if matching < 20 {
            // Not the room (the house, the menus, a room being drawn): the ring holds only 16
            // pixels past the edges, so the margins stay empty.
            return true;
        }
        for column in columns {
            if let Some((tile, palette)) = tile_at(memory, first + column, nametable_row) {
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
