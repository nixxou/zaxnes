//! Clash at Demonhead (USA): the margins of the side-scrolling areas, from the game's own map.
//!
//! An area scrolls across (`$39` bit 7 clear) or up and down (set). Across, its screens are a
//! row, the camera's left edge at data screen `$033D` - 1, pixel `$29` (bank 1 `$8041`: scrolling
//! right the game builds data screen `$033D`'s column at the nametable column of `$29`, which
//! shows at the right edge; scrolling left, screen `$033D` - 1's, at the left edge). The column
//! builder (bank 1 `$8041`, `$83C0`, `$8220`) reads, for data screen s and 16-pixel column c
//! (0-15):
//!
//! * the screen's id: `($3A)` + s (bank 1);
//! * its record: bank 1 `$95DF` + 4 x id, bytes 0-1 for columns 0-7, 2-3 for 8-15: an upper and
//!   a lower strip;
//! * a strip's block of column c: `($40)` + 8 x strip + (c & 7) (bank 1);
//! * a block's 8 metatiles: `($4A)` + 8 x block (bank 0, `sub_8025`); the upper block's rows 1-7
//!   are the screen's tile rows 0-13, the lower block's rows 0-7 tile rows 14-29;
//! * a metatile byte: bits 0-5 its index into `($42)` (bank 1, four tiles: top left, top right,
//!   bottom left, bottom right), bits 6-7 its sub-palette.
//!
//! Then `$8F1D` covers columns of nine rooms with a tile once their event happened (a wall gone,
//! `$057A` bit n or `$0591`), which the decoder does the same way. The zero-page pointers are the
//! area's, set when it is loaded. A screen is 30 tile rows in nametable 0 (horizontal mirroring),
//! its rows at nametable rows 0-29; the camera moves up to 32 lines down the screen under the
//! status bar (a split at line 208 to nametable 2's rows 26-29), which keeps empty margins.
//!
//! The up-and-down areas are one screen wide: their margins are empty, as past an area's first
//! and last screens. The decoder checks each row against the centre (tile and sub-palette, all
//! 31 columns but the one the game draws next): the map, the talk screens and the menus keep empty
//! margins.
//!
//! The game hides that column under 13 sprites (`$C2FC`: sprites 0-12, tile `$FE`, x 248) which
//! the wide picture would show as a band down its middle: they are dropped, and the decoder
//! redraws it.

use super::{BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder, MaskingSprites};

/// The decoder, with the places of a build's bank 1 tables.
pub struct ClashAtDemonhead {
    tables: Tables,
}

/// In bank 1: the screens' records; `$8F1D`'s tables, the rooms with a column covered after an
/// event, their data screen, and per entry the first and end column (16 pixels), the tile, the
/// count and the first tile row.
struct Tables {
    records: u16,
    patch_rooms: u16,
    patch_screens: u16,
    patch_first: u16,
    patch_end: u16,
    patch_tile: u16,
    patch_count: u16,
    patch_row: u16,
}

/// The decoder of Clash at Demonhead (USA) and Dengeki - Big Bang! (Japan).
pub static CLASH_AT_DEMONHEAD: ClashAtDemonhead = ClashAtDemonhead {
    tables: Tables {
        records: 0x95DF,
        patch_rooms: 0x8FB2,
        patch_screens: 0x8FBB,
        patch_first: 0x8FC4,
        patch_end: 0x8FCC,
        patch_tile: 0x8FD4,
        patch_count: 0x8FDC,
        patch_row: 0x8FE4,
    },
};

/// The decoder of Dengeki - Big Bang! (Japan) (Beta): the same map code and RAM, its bank 1
/// shifted (the records at `$95BB`, `$8F1D`'s code at `$8EF9` and its tables `$24` bytes lower).
pub static CLASH_AT_DEMONHEAD_BETA: ClashAtDemonhead = ClashAtDemonhead {
    tables: Tables {
        records: 0x95BB,
        patch_rooms: 0x8F8E,
        patch_screens: 0x8F97,
        patch_first: 0x8FA0,
        patch_end: 0x8FA8,
        patch_tile: 0x8FB0,
        patch_count: 0x8FB8,
        patch_row: 0x8FC0,
    },
};

/// CRC-32 of the USA build's data (PRG-ROM and CHR-ROM, iNES header excluded).
pub const SOURCE_CRC: u32 = 0x82AF_A828;
/// Dengeki - Big Bang! (Japan): the same map, its tables and the RAM at the same places.
pub const SOURCE_CRC_JAPAN: u32 = 0x23BF_0507;
/// Dengeki - Big Bang! (Japan) (Beta).
pub const SOURCE_CRC_JAPAN_BETA: u32 = 0x0C46_2638;

const AXIS: u16 = 0x0039;
const SCROLL_X: u16 = 0x0029;
const SCREEN: u16 = 0x033D;
const LAST_SCREEN: u16 = 0x033E;
const ROOM: u16 = 0x0321;
const SCREEN_LIST: u16 = 0x003A;
const STRIPS: u16 = 0x0040;
const METATILES: u16 = 0x0042;
const BLOCKS: u16 = 0x004A;
const EVENTS: u16 = 0x057A;
const EVENT_8: u16 = 0x0591;
const SPRITES: u16 = 0x0200;
const SCREEN_ROWS: i32 = 30;
/// Of the 32 centre columns (the last one, drawn next, not counted), how many must show the
/// screen, its tile and its sub-palette.
const CENTRE_MATCHES: usize = 28;

impl ClashAtDemonhead {
    /// The world tile column at the camera's left edge, in an area across; none otherwise.
    fn camera(memory: &DecoderMemory<'_>) -> Option<i32> {
        if memory.ram(AXIS) & 0x80 != 0 {
            return None;
        }
        let screen = i32::from(memory.ram(SCREEN)) - 1;
        (screen >= 0).then(|| screen * 256 + i32::from(memory.ram(SCROLL_X)))
    }
}

impl MarginDecoder for ClashAtDemonhead {
    fn decode_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        let Some(camera) = Self::camera(memory) else {
            return true;
        };
        if row.nametable_y() != 0 || i32::from(row.coarse_y()) >= SCREEN_ROWS {
            return true;
        }
        let tile_row = i32::from(row.coarse_y());
        let camera_column = camera >> 3;
        let left = camera_column + (i32::from(row.coarse_x()) - camera_column + 16).rem_euclid(32) - 16;
        let matching = (0..31)
            .filter(|&column| {
                tile(&self.tables, memory, left + column, tile_row).is_some_and(|(tile, palette)| {
                    (memory.nametable)(nametable_address(*row, column)) == tile
                        && nametable_palette(memory, *row, column) == palette
                })
            })
            .count();
        if matching < CENTRE_MATCHES {
            return true;
        }
        for column in columns {
            if let Some((tile, palette)) = tile(&self.tables, memory, left + column, tile_row) {
                out.push(DecodedTile { column, tile, palette });
            }
        }
        true
    }

    /// The game hides the leftmost 8 pixels (`$C2FC`: PPUMASK bits 1-2 clear), where it keeps the
    /// column it draws next.
    fn decodes_masked_column(&self) -> bool {
        true
    }

    /// The column the game draws next, under its 13 sprites at x 248 (`$C2FC`).
    fn masking_sprites(&self, memory: &DecoderMemory<'_>) -> Option<MaskingSprites> {
        Self::camera(memory)?;
        (memory.ram(SPRITES + 1) == 0xFE && memory.ram(SPRITES + 3) == 0xF8 && memory.ram(SPRITES) < 0xEF)
            .then_some(MaskingSprites { x: 248, first: 0, last: 12 })
    }
}

/// A byte of 16 KiB PRG bank `bank` at CPU `address` (`$8000`-`$BFFF`).
fn banked(memory: &DecoderMemory<'_>, bank: usize, address: u16) -> Option<u8> {
    if !(0x8000..0xC000).contains(&address) {
        return None;
    }
    memory.prg_rom.get(bank * 0x4000 + usize::from(address - 0x8000)).copied()
}

fn pointer(memory: &DecoderMemory<'_>, address: u16) -> u16 {
    u16::from(memory.ram(address)) | (u16::from(memory.ram(address + 1)) << 8)
}

/// The tile and sub-palette at world tile column `x`, tile row `y` (0-29) of the area across in
/// play; none past its screens.
fn tile(tables: &Tables, memory: &DecoderMemory<'_>, x: i32, y: i32) -> Option<(u8, u8)> {
    if x < 0 || !(0..SCREEN_ROWS).contains(&y) {
        return None;
    }
    let column16 = x >> 1;
    let screen = column16 >> 4;
    // `$033E` is the area's count of screens: data screen `$033E` is the next list's header.
    if screen >= i32::from(memory.ram(LAST_SCREEN)) {
        return None;
    }
    let column = u16::try_from(column16 & 15).ok()?;
    let screen = u16::try_from(screen).ok()?;
    let id = banked(memory, 1, pointer(memory, SCREEN_LIST).checked_add(screen)?)?;
    let record = tables.records + u16::from(id) * 4 + if column >= 8 { 2 } else { 0 };
    let strips = pointer(memory, STRIPS);
    let block_of = |strip: u8| banked(memory, 1, strips.checked_add(u16::from(strip) * 8 + (column & 7))?);
    let metatile_row = y >> 1;
    let (block, index) = if metatile_row < 7 {
        (block_of(banked(memory, 1, record)?)?, metatile_row + 1)
    } else {
        (block_of(banked(memory, 1, record + 1)?)?, metatile_row - 7)
    };
    let metatile = banked(
        memory,
        0,
        pointer(memory, BLOCKS).checked_add(u16::from(block) * 8 + u16::try_from(index).ok()?)?,
    )?;
    let corner = u16::try_from((y & 1) * 2 + (x & 1)).ok()?;
    let mut tile = banked(memory, 1, pointer(memory, METATILES).checked_add(u16::from(metatile & 0x3F) * 4 + corner)?)?;
    if let Some(covered) = event_tile(tables, memory, screen, column, y) {
        tile = covered;
    }
    Some((tile, metatile >> 6))
}

/// The tile `$8F1D` puts at data screen `screen`, 16-pixel column `column`, tile row `y` of the
/// room in play once its event happened; none where it puts nothing.
fn event_tile(tables: &Tables, memory: &DecoderMemory<'_>, screen: u16, column: u16, y: i32) -> Option<u8> {
    let room = memory.ram(ROOM);
    let entry = (0..9u16).rev().find(|&e| banked(memory, 1, tables.patch_rooms + e) == Some(room))?;
    if u16::from(banked(memory, 1, tables.patch_screens + entry)?) != screen {
        return None;
    }
    let entry = if entry == 8 {
        if memory.ram(EVENT_8) == 0 {
            return None;
        }
        7
    } else {
        if memory.ram(EVENTS) >> entry & 1 == 0 {
            return None;
        }
        if entry == 7 {
            // `$8F82`: columns 2-3 blank in rows 0-3, column 3 in rows 18-21 too.
            let covered = (2..4).contains(&column) && (0..4).contains(&y) || column == 3 && (18..22).contains(&y);
            return covered.then_some(0x7C);
        }
        entry
    };
    let first = u16::from(banked(memory, 1, tables.patch_first + entry)?);
    let end = u16::from(banked(memory, 1, tables.patch_end + entry)?);
    let count = i32::from(banked(memory, 1, tables.patch_count + entry)?);
    let row = i32::from(banked(memory, 1, tables.patch_row + entry)?);
    ((first..end).contains(&column) && (row..row + count).contains(&y)).then(|| banked(memory, 1, tables.patch_tile + entry)).flatten()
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

/// The sub-palette the nametable's attributes give screen column `column` of `row`.
fn nametable_palette(memory: &DecoderMemory<'_>, row: BackgroundRow, column: i32) -> u8 {
    let address = nametable_address(row, column);
    let (coarse_x, coarse_y) = (address & 31, (address >> 5) & 31);
    let attribute = (address & 0x2C00) | 0x3C0 | ((coarse_y >> 2) << 3) | (coarse_x >> 2);
    let shift = ((coarse_y >> 1) & 1) * 4 + ((coarse_x >> 1) & 1) * 2;
    ((memory.nametable)(attribute) >> shift) & 3
}
