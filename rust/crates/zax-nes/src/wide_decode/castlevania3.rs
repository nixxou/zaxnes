//! Castlevania III: Dracula's Curse (USA): the margins of a room, decoded from its map in PRG-ROM.
//!
//! The game (MMC5, PRG mode 2) keeps what it needs to draw the room in RAM, as its column drawer
//! (`$CFCB` of the fixed bank `$1E`) reads it:
//!
//! * `$50`-`$51`: the room's map, a CPU address in the 16 KiB at `$8000`: one byte, the room's
//!   screens less one, then for each screen 6 rows of 8 block numbers, top first (a block is 32 x
//!   32 pixels);
//! * `$5D`-`$5E`: the blocks' tiles, 16 bytes a block, row first; `$5F`-`$60`: their attribute
//!   bytes, one a block (top left in bits 0-1, top right 2-3, bottom left 4-5, bottom right 6-7);
//! * the 16 KiB they are read in is the room group's (`$32`), from the fixed bank's table at
//!   `$C94B` (an MMC5 `$5115` value), with four rooms of groups `$0D` and `$0E` read in another
//!   group's (`$C900`);
//! * the camera's x in the room is `$57:$56`; `$68` bit 7 marks a room that scrolls down (8
//!   blocks across, a screen wide): no margins of its own there;
//! * the map's first block row is nametable row 4; its top two tile rows are under the status
//!   bar, which the game keeps in nametable rows 0-5 (the playfield shows from row 6).
//!
//! A margin column the nametables still hold for its place, as the game drew it, is taken from
//! them (the game redraws some blocks: broken walls, crumbling floors). The decoder checks itself
//! against the PPU: a row whose centre does not show what the map gives (the title, a
//! transition, the status bar) is left to the nametables.

use super::{resolve_ring, BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// The decoder (the USA build).
pub struct Castlevania3;

/// CRC-32 of the USA build's data (PRG-ROM and CHR-ROM, iNES header excluded).
pub const SOURCE_CRC: u32 = 0xED24_65BE;
/// The other builds of MMC5, their rooms at the same places: World, the USA's Virtual Console
/// release, Europe and its Virtual Console release.
pub const SOURCE_CRC_WORLD: u32 = 0x3095_A71C;
pub const SOURCE_CRC_USA_VC: u32 = 0xE701_5A29;
pub const SOURCE_CRC_EUROPE: u32 = 0x671F_23A8;
pub const SOURCE_CRC_EUROPE_VC: u32 = 0x04C2_DC72;

const GROUP: u16 = 0x0032;
const SECTION: u16 = 0x0033;
const ROOM: u16 = 0x0034;
const ROOM_MAP: u16 = 0x0050;
const CAMERA_LOW: u16 = 0x0056;
const CAMERA_HIGH: u16 = 0x0057;
const TILES: u16 = 0x005D;
const PALETTES: u16 = 0x005F;
const ROOM_KIND: u16 = 0x0068;
/// `$68` bit 7: the room scrolls down.
const VERTICAL: u8 = 0x80;

/// The fixed bank's table of the room groups' 16 KiB (`$C94B` of 8 KiB bank `$1E`).
const GROUP_BANKS: usize = 0x1E * 0x2000 + 0x094B;
const GROUPS: usize = 15;
const BANK_8K: usize = 0x2000;
const WINDOW: usize = 0x4000;

/// The nametable row of the map's first block row, and the first row of the playfield.
const MAP_TOP: i32 = 4;
const PLAYFIELD_TOP: i32 = 6;
const BLOCK_ROWS: i32 = 6;
/// A screen of map: 6 rows of 8 blocks.
const SCREEN_BYTES: usize = 48;

/// How many of the centre's 32 columns must show the map for a row to be decoded.
const CENTRE_MATCHES: usize = 24;

impl MarginDecoder for Castlevania3 {
    fn decode_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        let coarse_y = i32::from(row.coarse_y());
        if !(PLAYFIELD_TOP..MAP_TOP + 4 * BLOCK_ROWS).contains(&coarse_y) {
            return false;
        }
        let Some(room) = Room::of(memory) else {
            return false;
        };
        let first_column = resolve_ring(row.ring_x(), 512, room.camera) >> 3;
        // What the PPU shows in the centre must be what the map gives, give or take the blocks
        // the game redraws itself (a column it holds for its place).
        let matching = (0..32)
            .filter(|&column| {
                let world = first_column + column;
                room.tile_at(world, coarse_y).is_some_and(|(tile, _)| {
                    (memory.nametable)(nametable_address(*row, column)) == tile
                        || column_is_current(memory, &room, *row, column, world)
                })
            })
            .count();
        if matching < CENTRE_MATCHES {
            return false;
        }
        for column in columns {
            let world = first_column + column;
            if room.tile_at(world, coarse_y).is_none() {
                continue;
            }
            let decoded = if column_is_current(memory, &room, *row, column, world) {
                Some(nametable_tile(memory, *row, column))
            } else {
                room.tile_at(world, coarse_y)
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
}

/// How many of a column's playfield rows must show the map for the nametables to hold it.
const CURRENT_ROWS: i32 = 8;

/// The screen columns the nametables hold whole: the game keeps the blocks from 64 pixels left
/// of the screen to 16 pixels right of it at least (`$59`, `$5A`).
const HELD_COLUMNS: std::ops::Range<i32> = -8..34;

/// Whether screen column `column` of the nametables (on the plane of two) holds room tile column
/// `world` as the game drew it: a column near the screen enough of whose playfield rows show
/// what the map gives there.
fn column_is_current(
    memory: &DecoderMemory<'_>,
    room: &Room<'_>,
    row: BackgroundRow,
    column: i32,
    world: i32,
) -> bool {
    if !HELD_COLUMNS.contains(&column) {
        return false;
    }
    let matching = (PLAYFIELD_TOP..MAP_TOP + 4 * BLOCK_ROWS)
        .filter(|&tile_row| {
            #[allow(clippy::cast_sign_loss, clippy::cast_possible_truncation)] // 6..28.
            let v = (row.v & !0x03E0) | ((tile_row as u16) << 5);
            let address = nametable_address(BackgroundRow { v, ..row }, column);
            room.tile_at(world, tile_row)
                .is_some_and(|(tile, _)| (memory.nametable)(address) == tile)
        })
        .count();
    i32::try_from(matching).unwrap_or(0) >= CURRENT_ROWS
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

/// The room in play: its map, its blocks' tiles and attributes, in its group's 16 KiB.
struct Room<'a> {
    window: &'a [u8],
    map: usize,
    tiles: usize,
    palettes: usize,
    camera: i32,
    /// The room's width, in tile columns.
    end: i32,
}

impl<'a> Room<'a> {
    fn of(memory: &DecoderMemory<'a>) -> Option<Self> {
        if memory.ram(ROOM_KIND) & VERTICAL != 0 {
            return None;
        }
        let group = usize::from(memory.ram(GROUP));
        if group >= GROUPS {
            return None;
        }
        let entry = match (group, memory.ram(SECTION), memory.ram(ROOM)) {
            (0x0D, 0, 0 | 1) => 2,
            (0x0D, 2, 2) | (0x0D, 3, 0) => 5,
            (0x0E, 0, 1) => 1,
            _ => group,
        };
        let bank = usize::from(*memory.prg_rom.get(GROUP_BANKS + entry)? & 0x7E);
        let window = memory
            .prg_rom
            .get(bank * BANK_8K..bank * BANK_8K + WINDOW)?;
        let pointer = |address: u16| {
            (usize::from(memory.ram(address)) | (usize::from(memory.ram(address + 1)) << 8))
                .checked_sub(0x8000)
                .filter(|&at| at < WINDOW)
        };
        let map = pointer(ROOM_MAP)?;
        let screens = i32::from(*window.get(map)?) + 1;
        Some(Self {
            window,
            map,
            tiles: pointer(TILES)?,
            palettes: pointer(PALETTES)?,
            camera: (i32::from(memory.ram(CAMERA_HIGH)) << 8) | i32::from(memory.ram(CAMERA_LOW)),
            end: screens * 32,
        })
    }

    /// CHR tile and sub-palette of room tile column `world`, nametable row `tile_row`; `None`
    /// outside the room or under the playfield.
    fn tile_at(&self, world: i32, tile_row: i32) -> Option<(u8, u8)> {
        if world < 0 || world >= self.end {
            return None;
        }
        let world = usize::try_from(world).ok()?;
        let in_map = usize::try_from(tile_row - MAP_TOP).ok()?;
        let block_row = in_map >> 2;
        if block_row >= 6 {
            return None;
        }
        let block_column = world >> 2;
        let cell =
            self.map + 1 + (block_column >> 3) * SCREEN_BYTES + block_row * 8 + (block_column & 7);
        let block = usize::from(*self.window.get(cell)?);
        let tile = *self
            .window
            .get(self.tiles + block * 16 + (in_map & 3) * 4 + (world & 3))?;
        let attribute = *self.window.get(self.palettes + block)?;
        let palette = (attribute >> (((in_map & 2) << 1) | (world & 2))) & 3;
        Some((tile, palette))
    }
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

    #[test]
    fn tiles_come_from_the_map_and_the_blocks() {
        let mut window = vec![0u8; WINDOW];
        // A map of 2 screens at $8100, tiles at $8400, attributes at $8800.
        let (map, tiles, palettes) = (0x100, 0x400, 0x800);
        window[map] = 1;
        // Screen 1, block row 2, block column 3: block 5.
        window[map + 1 + SCREEN_BYTES + 2 * 8 + 3] = 5;
        for (index, tile) in window[tiles + 5 * 16..tiles + 6 * 16]
            .iter_mut()
            .enumerate()
        {
            *tile = u8::try_from(index).unwrap() + 0x40;
        }
        window[palettes + 5] = 0b11_10_01_00;
        let room = Room {
            window: &window,
            map,
            tiles,
            palettes,
            camera: 0,
            end: 64,
        };
        // Screen 1 block column 3 is tile columns 32 + 12-15; block row 2 nametable rows 12-15.
        assert_eq!(room.tile_at(44, 12), Some((0x40, 0)), "top left");
        assert_eq!(room.tile_at(47, 12), Some((0x43, 1)), "top right");
        assert_eq!(room.tile_at(45, 14), Some((0x49, 2)), "bottom left");
        assert_eq!(room.tile_at(46, 15), Some((0x4E, 3)), "bottom right");
        assert_eq!(room.tile_at(64, 12), None, "past the room");
        assert_eq!(room.tile_at(-1, 12), None, "before the room");
        assert_eq!(room.tile_at(44, 28), None, "under the playfield");
    }
}
