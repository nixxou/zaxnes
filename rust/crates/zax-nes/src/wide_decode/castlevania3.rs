//! Castlevania III: Dracula's Curse and Akumajou Densetsu: the margins of a room, decoded from its
//! map in PRG-ROM. The addresses below are the USA build's; the Japanese one (VRC6) keeps the same
//! data at the same places of its PRG, its zero page moved (`JAPAN`).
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
//! transition) is left to the nametables. In a room (`$18` 4 or 5) the status bar and a room
//! that scrolls down have empty margins: there is nothing past their edges, and the nametables
//! would repeat them.

use super::{resolve_ring, BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// The decoder: where its build keeps the room in RAM, and how its group table names a bank.
pub struct Castlevania3 {
    ram: Ram,
    /// The 8 KiB bank of a group table's value.
    bank_8k: fn(u8) -> usize,
}

/// The zero page the decoder reads: the room group, section and room, the map, the camera, the
/// blocks' tiles and attributes, the room's kind.
struct Ram {
    group: u16,
    section: u16,
    room: u16,
    room_map: u16,
    camera_low: u16,
    camera_high: u16,
    tiles: u16,
    palettes: u16,
    room_kind: u16,
    script: u16,
}

/// The MMC5 builds (USA, World, Europe, Virtual Console): the table holds a `$5115` value.
pub static USA: Castlevania3 = Castlevania3 {
    ram: Ram {
        group: 0x0032,
        section: 0x0033,
        room: 0x0034,
        room_map: 0x0050,
        camera_low: 0x0056,
        camera_high: 0x0057,
        tiles: 0x005D,
        palettes: 0x005F,
        room_kind: 0x0068,
        script: 0x0018,
    },
    bank_8k: |value| usize::from(value & 0x7E),
};

/// *Akumajou Densetsu* (Japan, VRC6): the same rooms at the same places of the same banks, its
/// zero page moved (the group 2 on, the map, camera and kind 3 back), the table holding the
/// VRC6 16 KiB bank.
pub static JAPAN: Castlevania3 = Castlevania3 {
    ram: Ram {
        group: 0x0034,
        section: 0x0035,
        room: 0x0036,
        room_map: 0x004D,
        camera_low: 0x0053,
        camera_high: 0x0054,
        tiles: 0x005A,
        palettes: 0x005C,
        room_kind: 0x0065,
        script: 0x0018,
    },
    bank_8k: |value| usize::from(value & 0x3F) * 2,
};

/// CRC-32 of the USA build's data (PRG-ROM and CHR-ROM, iNES header excluded).
pub const SOURCE_CRC: u32 = 0xED24_65BE;
/// The other builds of MMC5, their rooms at the same places: World, the USA's Virtual Console
/// release, Europe and its Virtual Console release.
pub const SOURCE_CRC_WORLD: u32 = 0x3095_A71C;
pub const SOURCE_CRC_USA_VC: u32 = 0xE701_5A29;
pub const SOURCE_CRC_EUROPE: u32 = 0x671F_23A8;
pub const SOURCE_CRC_EUROPE_VC: u32 = 0x04C2_DC72;
/// *Akumajou Densetsu* (Japan), VRC6.
pub const SOURCE_CRC_JAPAN: u32 = 0xE349_AF38;
/// `$68` bit 7: the room scrolls down.
const VERTICAL: u8 = 0x80;
/// The main script `$18` (both builds): 4 the game in a room, 5 Trevor's death (the room still
/// shown). Elsewhere (title, name entry, map, credits) the decoder leaves the rows it does not
/// decode to the nametables.
const SCRIPT_GAMEPLAY: u8 = 4;
const SCRIPT_DEATH: u8 = 5;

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
        let in_room = matches!(memory.ram(self.ram.script), SCRIPT_GAMEPLAY | SCRIPT_DEATH);
        if in_room && memory.ram(self.ram.room_kind) & VERTICAL != 0 {
            // A room that scrolls down is a screen wide: nothing in its margins, on any of the
            // nametable rows it scrolls through, nor beside its status bar (the nametables
            // would repeat the screen).
            return true;
        }
        if coarse_y < PLAYFIELD_TOP {
            // The status bar: nothing past its edges (the nametables would repeat it).
            return in_room;
        }
        if coarse_y >= MAP_TOP + 4 * BLOCK_ROWS {
            return false;
        }
        let Some(room) = Room::of(self, memory) else {
            return false;
        };
        // The PPU's x on the plane of two nametables is the camera plus a multiple of 256 (a room
        // may start on either nametable: camera + 256 there, a tie on a ring of 512), so the
        // ring is the screen's.
        let first_column = resolve_ring(row.ring_x(), 256, room.camera) >> 3;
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

/// How many of a column's 22 playfield rows must show the map for the nametables to hold it:
/// all but two blocks' worth (a broken wall, a crumbling floor the game redrew). A column the
/// game has not drawn yet still holds the one 256 pixels away, whose rows of plain sky match the
/// map's: with 8 such rows it was taken as drawn, and its old trees showed under the new sky as
/// the game scrolled left (owner's movie mv11, Castlevania III, 2026-12-29).
const CURRENT_ROWS: i32 = 16;

/// The screen columns the nametables hold whole: the game keeps the blocks from 64 pixels left
/// of the screen to 16 pixels right of it at least (`$59`, `$5A`), and draws the new ones at
/// those edges, over a few frames: the two columns at each edge are left to the map.
const HELD_COLUMNS: std::ops::Range<i32> = -6..33;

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
    fn of(decoder: &Castlevania3, memory: &DecoderMemory<'a>) -> Option<Self> {
        let ram = &decoder.ram;
        if memory.ram(ram.room_kind) & VERTICAL != 0 {
            return None;
        }
        let group = usize::from(memory.ram(ram.group));
        if group >= GROUPS {
            return None;
        }
        let entry = match (group, memory.ram(ram.section), memory.ram(ram.room)) {
            (0x0D, 0, 0 | 1) => 2,
            (0x0D, 2, 2) | (0x0D, 3, 0) => 5,
            (0x0E, 0, 1) => 1,
            _ => group,
        };
        let bank = (decoder.bank_8k)(*memory.prg_rom.get(GROUP_BANKS + entry)?);
        let window = memory
            .prg_rom
            .get(bank * BANK_8K..bank * BANK_8K + WINDOW)?;
        let pointer = |address: u16| {
            (usize::from(memory.ram(address)) | (usize::from(memory.ram(address + 1)) << 8))
                .checked_sub(0x8000)
                .filter(|&at| at < WINDOW)
        };
        let map = pointer(ram.room_map)?;
        let screens = i32::from(*window.get(map)?) + 1;
        Some(Self {
            window,
            map,
            tiles: pointer(ram.tiles)?,
            palettes: pointer(ram.palettes)?,
            camera: (i32::from(memory.ram(ram.camera_high)) << 8)
                | i32::from(memory.ram(ram.camera_low)),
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
