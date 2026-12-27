//! Ninja Gaiden (USA): the margins of every room, from the game's own room layouts.
//!
//! A room (`room`, `$6E`) is a strip of columns of 32 pixels: `load_room` (`$E902`, fixed bank)
//! takes its layout's address from the word at `$AC30` + 2 x the room in PRG bank 0, its width
//! in screens less one from `$AD20` (`scroll_pages`, `$53`, low 7 bits). A column is 6 big
//! blocks from the top (`ground_ptr`, `$40`, steps 6 bytes a column). `queue_column` (`$F47E`)
//! draws one half (16 pixels) of a column at a time, from bank 1, through the area's pointers in
//! RAM (`prepare_area`): a big block is four quarters (`$42`/`$43`: top left, bottom left, top
//! right, bottom right), a quarter four tiles (`$44`/`$45`, the same order) and a big block's
//! attribute byte (`$46`/`$47`). The column goes to nametable rows 8-29 (the status bar is rows
//! 0-7, above the sprite 0 split), the room's two nametables side by side (vertical mirroring),
//! at nametable column `(x >> 3) & 63`.
//!
//! The camera is `stage_x` (`$51`/`$52`): the room's x at the screen's left edge. The decoder reads
//! the layout for the room column under each margin column, the row's left edge placed on the
//! ring of 64 columns near the camera. A row is decoded only when its visible columns are the
//! room's (the self-check against the centre: the status bar, the cut scenes, the title and the
//! act cards keep empty margins). Past the room's ends the margins show the backdrop.

use super::{BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// The decoder.
pub struct NinjaGaiden;

/// CRC-32 of the USA build's data (PRG-ROM and CHR-ROM, iNES header excluded).
pub const SOURCE_CRC: u32 = 0x7C4A_72D8;
/// The other builds: the USA beta, the Japanese ones (Ninja Ryuuken Den, its Wii and Wii U
/// Virtual Console), the European one (Shadow Warriors) and its Virtual Console: the rooms'
/// layouts and the area's pointers at the same places.
pub const OTHER_CRCS: [u32; 6] = [
    0x6EEA_1B10,
    0xD7CB_398F,
    0x00EB_EB79,
    0x7FBF_D559,
    0x709C_9399,
    0x2FE4_B645,
];

const ROOM: u16 = 0x006E;
const STAGE_X: u16 = 0x0051;
const FROM_RIGHT: u16 = 0x003D;
const ROOM_BACK: u16 = 0x006F;
/// The area's tables in bank 1: a big block's quarters, a quarter's tiles, a big block's
/// attribute byte.
const QUARTERS: u16 = 0x0042;
const TILES: u16 = 0x0044;
const ATTRIBUTES: u16 = 0x0046;
/// In PRG bank 0: the rooms' layouts' addresses and their widths.
const ROOM_LAYOUTS: u16 = 0xAC30;
const ROOM_WIDTHS: u16 = 0xAD20;
const ROOMS: u8 = 0x30; // ($AC90 - $AC30) / 2
/// The playfield's nametable rows.
const FIRST_ROW: i32 = 8;
const LAST_ROW: i32 = 29;
/// The ring of two nametables side by side, in tile columns.
const RING: i32 = 64;
/// How many of a row's 32 visible columns must show the room.
const CENTRE_MATCHES: usize = 26;

impl MarginDecoder for NinjaGaiden {
    fn decode_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        let coarse_y = i32::from(row.coarse_y());
        if !(FIRST_ROW..=LAST_ROW).contains(&coarse_y) {
            return true;
        }
        let Some(room) = Room::of(memory) else {
            return true;
        };
        let camera = i32::from(memory.ram(STAGE_X)) | (i32::from(memory.ram(STAGE_X + 1)) << 8);
        // A room loaded from its right end (`load_room`'s `$17` = `from_right` `$3D` xor
        // `room_back` `$6F`, bit 7) draws its last column at nametable column 30 of `$2000`
        // (`$6B`/`$6C` = 0/`$25`, less 2 by `scroll_on_left`), so its tile column t is at
        // nametable column `t + 32 x pages` (mod 64) instead of t.
        let from_right = (memory.ram(FROM_RIGHT) ^ memory.ram(ROOM_BACK)) & 0x80 != 0;
        let shift = if from_right { (room.columns / 8 - 1) * 32 } else { 0 };
        let ring_left = (i32::from(row.nametable_x()) * 32 + i32::from(row.coarse_x()) - shift)
            .rem_euclid(RING);
        let left = super::resolve_ring(ring_left, RING, camera >> 3);
        let matching = (0..32)
            .filter(|&column| {
                room.tile(memory, left + column, coarse_y).is_some_and(|(tile, _)| {
                    (memory.nametable)(nametable_address(*row, column)) == tile
                })
            })
            .count();
        if matching < CENTRE_MATCHES {
            return true;
        }
        for column in columns {
            if let Some((tile, palette)) = room.tile(memory, left + column, coarse_y) {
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

/// A byte of PRG bank `bank` (16 KiB) at CPU `address` (`$8000`-`$BFFF`).
fn banked(memory: &DecoderMemory<'_>, bank: usize, address: u16) -> Option<u8> {
    let offset = usize::from(address.checked_sub(0x8000)?);
    if offset >= 0x4000 {
        return None;
    }
    memory.prg_rom.get(bank * 0x4000 + offset).copied()
}

fn ram_word(memory: &DecoderMemory<'_>, address: u16) -> u16 {
    u16::from(memory.ram(address)) | (u16::from(memory.ram(address + 1)) << 8)
}

/// The room on screen: its layout's address and its width in columns of 32 pixels.
struct Room {
    layout: u16,
    columns: i32,
}

impl Room {
    fn of(memory: &DecoderMemory<'_>) -> Option<Self> {
        let room = memory.ram(ROOM);
        if room >= ROOMS {
            return None;
        }
        let at = ROOM_LAYOUTS + u16::from(room) * 2;
        let layout = u16::from(banked(memory, 0, at)?) | (u16::from(banked(memory, 0, at + 1)?) << 8);
        let pages = banked(memory, 0, ROOM_WIDTHS + u16::from(room))? & 0x7F;
        Some(Self {
            layout,
            columns: (i32::from(pages) + 1) * 8,
        })
    }

    /// The tile and palette at the room's tile column `x`, nametable row `y` (8-29).
    fn tile(&self, memory: &DecoderMemory<'_>, x: i32, y: i32) -> Option<(u8, u8)> {
        let column = x >> 2;
        if !(0..self.columns).contains(&column) {
            return None;
        }
        let line = y - FIRST_ROW;
        let block_at = self
            .layout
            .checked_add(u16::try_from(column * 6 + line / 4).ok()?)?;
        let block = banked(memory, 0, block_at)?;
        let quarter_index = ((x >> 1) & 1) * 2 + ((line >> 1) & 1);
        let quarters = ram_word(memory, QUARTERS);
        let quarter = banked(
            memory,
            1,
            quarters.checked_add(u16::from(block) * 4 + u16::try_from(quarter_index).ok()?)?,
        )?;
        let tiles = ram_word(memory, TILES);
        let tile_index = (x & 1) * 2 + (line & 1);
        let tile = banked(
            memory,
            1,
            tiles.checked_add(u16::from(quarter) * 4 + u16::try_from(tile_index).ok()?)?,
        )?;
        let attribute = banked(
            memory,
            1,
            ram_word(memory, ATTRIBUTES).checked_add(u16::from(block))?,
        )?;
        let shift = ((y >> 1) & 1) * 4 + ((x >> 1) & 1) * 2;
        Some((tile, (attribute >> shift) & 3))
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
