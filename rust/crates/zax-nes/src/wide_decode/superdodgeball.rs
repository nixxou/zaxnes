//! Super Dodge Ball (USA, Japan): the margins of the court, which the game draws whole.
//!
//! A match's court is drawn in the two nametables side by side (vertical mirroring) and the
//! camera (`$C4:$C3`, given to the PPU as `$FD` and `$FF` bit 0) scrolls across it between its
//! clamps (`$E500`), never past the ring. So the margins are the court's columns the screen does
//! not show, read from the nametables where the game drew them (world column 0-63 is plane column
//! 0-63), only the columns the camera's clamps let the game show (4-59). Only during a match and
//! on the rows that scroll with the camera: the team names above the court (a split at scroll 0)
//! and the menus keep empty margins.
//!
//! A match: `$C5` bit 7, or the match's main loop (`$0100` = `$C0`, the match NMI `$EFD9`) with
//! the match begun and not over (`$78` bits 3 and 2: `08`). `$C5` alone is not enough: bit 7 is
//! its state's "begun" flag, not a match's, and the game writes each new state of play without it
//! (bank 3 `$807A`, `$8278`, `$9157`, `$9395`, the fixed bank's `$CE44`, `$CEAE`...), its first
//! frame then setting it: the margins went black for those one or two frames (a throw-in, a
//! player out, the owner's movie mv3).

use super::history::nametable_tile;
use super::{resolve_ring, BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// The decoder.
pub struct SuperDodgeBall;

/// CRC-32 of the ROM's data, iNES header excluded.
pub const SOURCE_CRC: u32 = 0x6899_71F9;
/// The Virtual Console build's: nine bytes differ (the flashes), none the decoder reads.
pub const SOURCE_CRC_VC: u32 = 0xBEBB_4E01;
/// Nekketsu Koukou Dodgeball-bu (Japan), and its Virtual Console build: the same RAM and court.
pub const SOURCE_CRC_JAPAN: u32 = 0x62C6_7984;
/// See [SOURCE_CRC_JAPAN].
pub const SOURCE_CRC_JAPAN_VC: u32 = 0xAED3_8D5A;

const STATE: u16 = 0x00C5;
const MATCH: u8 = 0x80;
/// `$C0` while the match's main loop runs (`$F0C3`), its NMI the match's (`$FF3A`).
const NMI_MODE: u16 = 0x0100;
const MATCH_LOOP: u8 = 0xC0;
/// Bit 3: the match begun (`$CDB9`), bit 2: over (`$C1A9`); cleared off the match (`$F591`).
const MATCH_FLAGS: u16 = 0x0078;
const BEGUN_NOT_OVER: u8 = 0x08;
const SCROLL_X: u16 = 0x00FD;
const PPU_CTRL: u16 = 0x00FF;
/// The court's columns the camera can show, its clamps $20-$E0 ($E550-$E57F): world 32-479,
/// tile columns 4-59 of the ring. The columns past them are never shown by the game and hold its
/// leftovers (the Japanese build's bars).
const COURT: core::ops::Range<i32> = 4..60;

impl MarginDecoder for SuperDodgeBall {
    fn decode_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        let in_match = memory.ram(STATE) & MATCH != 0
            || (memory.ram(NMI_MODE) == MATCH_LOOP
                && memory.ram(MATCH_FLAGS) & 0x0C == BEGUN_NOT_OVER);
        if !in_match || row.coarse_y() >= 30 {
            return true;
        }
        let camera = i32::from(memory.ram(SCROLL_X)) | (i32::from(memory.ram(PPU_CTRL) & 1) << 8);
        // A row that does not scroll with the camera (the names' split) is not the court.
        let offset = (row.ring_x() - camera).rem_euclid(512);
        if offset > 8 && offset < 504 {
            return true;
        }
        let first = (resolve_ring(row.ring_x(), 512, camera) - i32::from(row.fine_x)) >> 3;
        for column in columns {
            if !COURT.contains(&(first + column)) {
                continue;
            }
            let (tile, palette) = nametable_tile(memory, *row, column);
            out.push(DecodedTile { column, tile, palette });
        }
        true
    }
}
