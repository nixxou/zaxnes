//! `StarTropics` (USA): the margins of the overworld, from its map screens, and of the dungeons,
//! from their rooms.
//!
//! **The overworld** (and the villages, `GameMode` `$00` 0 or 1) is a grid of screens, 16 a row,
//! its screen numbers at `MapScreens` (`$0400`, `DecodeMapScreens`); the game indexes its screen
//! table with the number shifted left once in a byte (`MapGetScreenPtr`, bank 30: `ASL` / `TAY`),
//! so bit 7 (an exit class, `PlayerTileFlags`) is not part of it. A screen is 16 x 15 metatiles of
//! 16 x 16 pixels, in the map bank `MapBank` (`$0132`, an 8 KiB bank at `$C000`), the map set
//! `MapSet` (`$0133`) a byte offset in its header: `$C002 + set` the screen table (a word a
//! screen), `$C004 + set` the metatiles (6 bytes: +1 the attribute, its bits 0-1 the palette, bits
//! 2-4 an alternative, bits 5-7 a layer; +2-+5 the top-left, top-right, bottom-left and
//! bottom-right tiles), `$C006 + set` the alternatives: a metatile whose layer is not the one Mike
//! stands on (`TerrainHeight`, `$5D`) is drawn as the alternative its bits 2-4 pick, as
//! `QueueMetatileColumn` (bank 30) draws a column. A screen's data is its 15 row pointers,
//! run-length coded (`MapDecodeScreen`, bank 30): `$0n`/`$1n` a high byte then n steps added to the
//! pointer, `$2n` a pointer n times, `$3n` and up n literal pointers, `$00` the end. A row is 16
//! metatile numbers (`MapUnpackRow`): `$80`-`$FF` (b & 7, 0 for 8) copies of (b >> 3) & 15, `$2n`
//! n literal numbers (0 for 16), any other `$xn` the next number n times (0 for 16), `$00` the end.
//!
//! A nametable row is that row of a screen (15 metatiles = the 30 rows of a nametable); the
//! decoder takes, for each row, the screen row of the grid (Mike's, or the one above or below it
//! while the camera scrolls between two) whose tiles the row's centre shows, and the margin
//! columns from the screens left and right of it (the ring of 64 columns near the camera, Mike's
//! position less 128 pixels). A row whose centre shows no screen row of the map (the status bar,
//! a building, the menus) keeps empty margins.
//!
//! **A dungeon** (`GameMode` 3) is a grid of rooms 8 screens wide, the room numbers its places
//! (left and right are the number less and plus 1, up and down less and plus 8: `RoomTransition`,
//! bank 27). A room is one screen or two side by side (a wide room). Its record is found in the
//! dungeon's lists in bank 16 (`Room_FindRecord`, bank 27): the dungeon's header at `$0132:$0131`
//! (`DungeonDirPtr`) points with its words at +1, +3 and +5 to list A (9-byte records: the right
//! screen, the left screen, a flag slot, the right half's layout, the layout, ...; sorted by the
//! right screen, the search taking a record when its right screen is the one asked for, or when
//! it passes it and its left screen is), list B (7 bytes: the screen, a flag slot, the layout ...)
//! and list C (one record). A layout (bank `$0133` at `$C000`, map set `$0138`: the layout table
//! `$C004 + set`, a word a layout, its low 13 bits the address of its row groups, `RoomDrawScreenMain`)
//! is 12 rows of 16 metatiles in groups (a word: 13 address bits and the number of rows in the top
//! 3, 0 for 8), each row compressed (`RoomDraw_DecodeRow`): `$00-$0F` three metatiles of
//! `RoomDrawOpData` (bank 27 `$AF35`), `$10-$1F` the next byte n times, `$20-$2F` n literal bytes,
//! `$30`/`$38` n pairs of the next two bytes (`$38` the second first, once more), `$40-$6F` n pairs
//! of the fixed metatiles (5, 6), (6, 5), (5, 11), (11, 5), (6, 11), (11, 6), `$80-$FF` (b & 7, 0
//! for 8) copies of (b >> 3) & 15. A metatile is 5 bytes at `$C002 + set` (the attribute, its bits
//! 0-1 the palette, then the four tiles). A room screen is drawn in nametable `$2000` when its
//! number & 9 is 0 or 9, `$2400` otherwise (`RoomDrawScreenMain`), rows 0-23.
//!
//! The margins show the room in play (its two screens when wide: the nametables hold the other
//! half, read with its attributes, door and pickup changes included) and the rooms beside it
//! decoded from their layouts (in the room's palettes and patterns: a room's own are loaded when
//! Mike enters it). A place with no room keeps an empty margin. A row whose centre does not show
//! the rooms there (a transition up or down, the status bar, the menus) keeps empty margins too.

use super::{BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// The decoder of a build: where its `RoomDrawOpData` is.
pub struct StarTropics {
    room_ops: u16,
}

/// The USA releases' decoder.
pub const USA: StarTropics = StarTropics { room_ops: 0xAF35 };

/// The European release's decoder: its bank 27 has 9 more bytes before `RoomDrawOpData`; the
/// RAM, the maps, the room lists (bank 16) and the rest of the decoder's tables are the USA's.
pub const EUROPE: StarTropics = StarTropics { room_ops: 0xAF3E };

/// CRC-32 of the ROM's data (iNES header excluded).
pub const SOURCE_CRC: u32 = 0x8891_29CB;

/// The USA Virtual Console release: the same code (29 bytes of banks 3 and 5 differ); the
/// decoder reads the maps from the ROM in play.
pub const SOURCE_CRC_VC: u32 = 0xE7B3_4C02;

/// The European release (PAL).
pub const SOURCE_CRC_EUROPE: u32 = 0x9984_22FC;

/// The European Virtual Console release: the European data but the same 29 bytes of banks 3 and 5
/// as the USA one.
pub const SOURCE_CRC_EUROPE_VC: u32 = 0xF6A6_4735;

const GAME_MODE: u16 = 0x0000;
const PLAYER_X: u16 = 0x0032;
const PLAYER_X_SCREEN: u16 = 0x0033;
const PLAYER_Y_SCREEN: u16 = 0x0035;
const TERRAIN_HEIGHT: u16 = 0x005D;
const MAP_BANK: u16 = 0x0132;
const MAP_SET: u16 = 0x0133;
const MAP_SCREENS: u16 = 0x0400;
const PALETTE_BUFFER: u16 = 0x01A0;
/// The ring of two nametables side by side, in tile columns.
const RING: i32 = 64;
/// How many of a row's 32 visible columns must show the map.
const CENTRE_MATCHES: usize = 26;

const DUNGEON_ROOM: u16 = 0x0008;
const DUNGEON_DIRECTORY: u16 = 0x0131;
const DUNGEON_MAP_BANK: u16 = 0x0133;
const DUNGEON_MAP_SET: u16 = 0x0138;
const ROOM_RIGHT: u16 = 0x0150;
const ROOM_LEFT: u16 = 0x0151;
const ROOM_LAYOUT_RIGHT: u16 = 0x0153;
const ROOM_LAYOUT: u16 = 0x0154;
const DIRECTORY_BANK: usize = 16;
const ROOM_OPS_BANK: usize = 27;
/// The bank of the room features (`RoomDataBank`, 19 or 20), its feature table's pointer.
const ROOM_DATA_BANK: u16 = 0x0134;
const FEATURE_TABLE: u16 = 0xC002;
/// The rooms' flags (`RoomFlagsTable`): bits 0 and 1 the doors of tile class `$A8` and `$A9`
/// opened.
const ROOM_FLAGS_TABLE: u16 = 0x0740;
/// The tile records' table set (`RoomTileSet`, 0 or 2) and their tables (bank 20,
/// `RoomTileMetatilePtrs`).
const ROOM_TILE_SET: u16 = 0x0139;
const TILE_RECORDS_BANK: usize = 20;
const TILE_RECORD_TABLES: u16 = 0xD810;
/// The seven exits (bank 28 at `$A000`): their room tile map address (`ExitTileLo/Hi`) and
/// VRAM address (`ExitTileVram`, `ExitTileAttr`).
const EXITS_BANK: usize = 28;
const EXIT_LO: u16 = 0xADC5;
const EXIT_HI: u16 = 0xADCC;
const EXIT_VRAM: u16 = 0xADD3;
const EXIT_VRAM_LO: u16 = 0xADDA;
const FIXED_PAIRS: [(u8, u8); 6] = [(5, 6), (6, 5), (5, 11), (11, 5), (6, 11), (11, 6)];
/// The room rows of the nametables (12 metatile rows).
const ROOM_ROWS: i32 = 24;
/// How many of a dungeon row's 32 visible columns must show the rooms.
const ROOM_MATCHES: usize = 24;

impl MarginDecoder for StarTropics {
    fn decode_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        match memory.ram(GAME_MODE) & 0x7F {
            0 | 1 => overworld_row(memory, *row, columns, out),
            3 => dungeon_row(memory, self.room_ops, *row, columns, out),
            _ => {}
        }
        true
    }

    /// The playfield's background palette, `PaletteBuffer` (`$01A0`, uploaded at each vblank): the
    /// status bar's split rewrites palette 3 in the middle of the frame (`Irq_PaletteSplit`, bank
    /// 30),
    /// so the palette at the frame's end is not the playfield's.
    fn margin_palette(&self, memory: &DecoderMemory<'_>) -> Option<[u8; 16]> {
        if !matches!(memory.ram(GAME_MODE) & 0x7F, 0 | 1 | 3) {
            return None;
        }
        let mut palette = [0u8; 16];
        for (index, colour) in (0u16..).zip(palette.iter_mut()) {
            *colour = memory.ram(PALETTE_BUFFER + index) & 0x3F;
        }
        Some(palette)
    }
}

fn overworld_row(
    memory: &DecoderMemory<'_>,
    row: BackgroundRow,
    columns: &mut dyn Iterator<Item = i32>,
    out: &mut Vec<DecodedTile>,
) {
    let coarse_y = i32::from(row.coarse_y());
    if coarse_y >= 30 {
        return;
    }
    let Some(map) = Map::of(memory) else {
        return;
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
                map.tile(memory, left + column, screen_row, coarse_y)
                    .is_some_and(|(tile, _)| (memory.nametable)(nametable_address(row, column)) == tile)
            })
            .count();
        if best.is_none_or(|(most, _)| matching > most) {
            best = Some((matching, screen_row));
        }
    }
    let Some((matching, screen_row)) = best else {
        return;
    };
    if matching < CENTRE_MATCHES {
        return;
    }
    for column in columns {
        if let Some((tile, palette)) = map.tile(memory, left + column, screen_row, coarse_y) {
            out.push(DecodedTile {
                column,
                tile,
                palette: palette | 4,
            });
        }
    }
}

/// A byte of 8 KiB PRG bank `bank` at CPU address `address` of the window at `base`.
fn bank_byte(memory: &DecoderMemory<'_>, bank: usize, base: u16, address: u16) -> Option<u8> {
    let offset = usize::from(address.checked_sub(base)?);
    if offset >= 0x2000 {
        return None;
    }
    memory.prg_rom.get(bank * 0x2000 + offset).copied()
}

fn bank_word(memory: &DecoderMemory<'_>, bank: usize, base: u16, address: u16) -> Option<u16> {
    Some(
        u16::from(bank_byte(memory, bank, base, address)?)
            | (u16::from(bank_byte(memory, bank, base, address.checked_add(1)?)?) << 8),
    )
}

/// The map in play: its bank, screen table, metatiles and their alternatives.
struct Map {
    bank: usize,
    screens: u16,
    metatiles: u16,
    alternatives: u16,
    height: u8,
}

impl Map {
    fn of(memory: &DecoderMemory<'_>) -> Option<Self> {
        let bank = usize::from(memory.ram(MAP_BANK));
        let set = u16::from(memory.ram(MAP_SET));
        Some(Self {
            bank,
            screens: bank_word(memory, bank, 0xC000, 0xC002 + set)?,
            metatiles: bank_word(memory, bank, 0xC000, 0xC004 + set)?,
            alternatives: bank_word(memory, bank, 0xC000, 0xC006 + set)?,
            height: memory.ram(TERRAIN_HEIGHT) & 0xE0,
        })
    }

    fn byte(&self, memory: &DecoderMemory<'_>, address: u16) -> Option<u8> {
        bank_byte(memory, self.bank, 0xC000, address)
    }

    fn word(&self, memory: &DecoderMemory<'_>, address: u16) -> Option<u16> {
        bank_word(memory, self.bank, 0xC000, address)
    }

    /// The pointer of row `wanted` (0-14) of screen `screen` (`MapDecodeScreen`).
    fn row_pointer(&self, memory: &DecoderMemory<'_>, screen: u8, wanted: usize) -> Option<u16> {
        let mut at = self.word(memory, self.screens.checked_add(u16::from(screen & 0x7F) * 2)?)?;
        let mut rows = 0usize;
        while rows < 15 {
            let op = self.byte(memory, at)?;
            at = at.checked_add(1)?;
            if op == 0 {
                return None;
            }
            let count = usize::from(op & 0x0F);
            match op >> 4 {
                0 | 1 => {
                    let mut value = u16::from(self.byte(memory, at)?) << 8;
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
                    let value = self.word(memory, at)?;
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
        let mut metatile = self.row_metatile(memory, pointer, usize::try_from(column >> 1).ok()?)?;
        let mut entry = self.metatiles.checked_add(u16::from(metatile) * 6)?;
        let attribute = self.byte(memory, entry.checked_add(1)?)?;
        if attribute & 0xE0 != self.height {
            metatile = self.byte(memory, self.alternatives.checked_add(u16::from((attribute & 0x1C) >> 2))?)?;
            entry = self.metatiles.checked_add(u16::from(metatile) * 6)?;
        }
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

// ------------------------------------------------------------------------------------------------
// The dungeons.

/// A room screen's record in the dungeon's lists.
struct Record {
    layout: u8,
    slot: u8,
    feature: u8,
    /// The right half of a wide room.
    right_half: bool,
}

/// A dungeon's room data: the map bank and set, the lists of rooms.
struct Dungeon {
    map_bank: usize,
    metatiles: u16,
    layouts: u16,
    directory: u16,
    /// `RoomDrawOpData` (bank 27).
    room_ops: u16,
    /// The room in play: its left screen and its right one (a wide room's), as `$0150`/`$0151`.
    left: u8,
    right: Option<u8>,
}

impl Dungeon {
    fn of(memory: &DecoderMemory<'_>, room_ops: u16) -> Option<Self> {
        let map_bank = usize::from(memory.ram(DUNGEON_MAP_BANK));
        let set = u16::from(memory.ram(DUNGEON_MAP_SET));
        let right = memory.ram(ROOM_RIGHT);
        Some(Self {
            map_bank,
            metatiles: bank_word(memory, map_bank, 0xC000, 0xC002 + set)?,
            layouts: bank_word(memory, map_bank, 0xC000, 0xC004 + set)?,
            directory: u16::from_le_bytes([memory.ram(DUNGEON_DIRECTORY), memory.ram(MAP_BANK)]),
            room_ops,
            left: memory.ram(ROOM_LEFT),
            right: (right != 0xFF).then_some(right),
        })
    }

    fn directory_byte(memory: &DecoderMemory<'_>, address: u16) -> Option<u8> {
        bank_byte(memory, DIRECTORY_BANK, 0xC000, address)
    }

    /// The layout of room screen `screen`, as `Room_FindRecord` finds its record: list A (wide
    /// rooms) by its right screen, then list B, then list C. `None` when no room is there.
    fn layout_of(&self, memory: &DecoderMemory<'_>, screen: u8) -> Option<u8> {
        Some(self.record_of(memory, screen)?.layout)
    }

    /// The record of room screen `screen` (`Room_FindRecord`). A wide room's record (list A) is
    /// its right screen, its left one, the flag slot, the right and left layouts, the feature;
    /// list B's and C's are the screen, the flag slot, the layout, the feature.
    fn record_of(&self, memory: &DecoderMemory<'_>, screen: u8) -> Option<Record> {
        let list = |offset: u16| {
            bank_word(memory, DIRECTORY_BANK, 0xC000, self.directory.checked_add(offset)?)
        };
        let byte = |at: u16, k: u16| Self::directory_byte(memory, at.checked_add(k)?);
        let wide = |at: u16, right_half: bool| {
            Some(Record {
                layout: byte(at, if right_half { 3 } else { 4 })?,
                slot: byte(at, 2)?,
                feature: byte(at, 5)?,
                right_half,
            })
        };
        let single = |at: u16| {
            Some(Record { layout: byte(at, 2)?, slot: byte(at, 1)?, feature: byte(at, 3)?, right_half: false })
        };
        let mut at = list(1)?;
        loop {
            let right = Self::directory_byte(memory, at)?;
            if right == 0xFF {
                break;
            }
            if right == screen {
                return wide(at, true);
            }
            if right > screen {
                if byte(at, 1)? == screen {
                    return wide(at, false);
                }
                break;
            }
            at = at.checked_add(9)?;
        }
        let mut at = list(3)?;
        loop {
            let first = Self::directory_byte(memory, at)?;
            if first == 0xFF || first > screen {
                break;
            }
            if first == screen {
                return single(at);
            }
            at = at.checked_add(7)?;
        }
        let at = list(5)?;
        (Self::directory_byte(memory, at)? == screen).then(|| single(at)).flatten()
    }

    /// The tile the game draws over room screen `screen`'s layout at tile column `column`, row
    /// `y`, for an open door, as it draws it when the room is entered (`RoomScroll_03/04`, bank
    /// 27): the doors are tile classes `$A8` and `$A9` that the room's feature record pokes into
    /// the room tile map (`RoomFeatures_Done`); a door whose flag (`RoomFlagsTable` bit 0 or 1)
    /// is set is drawn open, tile record 8 + (exit & 3) at the exit's VRAM address
    /// (`RoomTileReq_ShowStairs2`). The exits looked at are the half's: 3-6 for a room of one
    /// screen or a wide room's left half, 0-2 for its right half (`RoomScroll_DrawColumn`).
    fn door_tile(&self, memory: &DecoderMemory<'_>, screen: u8, column: i32, y: i32) -> Option<u8> {
        let record = self.record_of(memory, screen)?;
        let flags = memory.ram(ROOM_FLAGS_TABLE + u16::from(record.slot & 0x0F)) & 3;
        if flags == 0 {
            return None;
        }
        let bank = usize::from(memory.ram(ROOM_DATA_BANK));
        let table = bank_word(memory, bank, 0xC000, FEATURE_TABLE)?;
        let entry = bank_word(memory, bank, 0xC000, table.checked_add(u16::from(record.feature) * 2)?)?;
        let feature = (entry & 0x1FFF) | 0xC000;
        let half_offset = bank_byte(memory, bank, 0xC000, feature + u16::from(!record.right_half))?;
        let half_bit = if record.right_half { 0x10 } else { 0 };
        let wanted = u16::try_from(y * 32 + column).ok()?;
        let exits = if record.right_half { 0..3u16 } else { 3..7u16 };
        for exit in exits {
            let map = u16::from_le_bytes([
                bank_byte(memory, EXITS_BANK, 0xA000, EXIT_LO + exit)?,
                bank_byte(memory, EXITS_BANK, 0xA000, EXIT_HI + exit)?,
            ]);
            // The class the feature's pokes give the exit's place (the last one there wins).
            let mut class = None;
            let mut at = feature.checked_add(u16::from(half_offset))?;
            loop {
                let address = bank_byte(memory, bank, 0xC000, at)?;
                if address == 0 {
                    break;
                }
                let page = if address & 0x10 != 0 { 0x0700 } else { 0x0600 };
                if page | u16::from((address & 0xEF) | half_bit) == map {
                    class = Some(bank_byte(memory, bank, 0xC000, at + 1)?);
                }
                at = at.checked_add(2)?;
            }
            let open = match class {
                Some(0xA8) => flags & 1 != 0,
                Some(0xA9) => flags & 2 != 0,
                _ => false,
            };
            if !open {
                continue;
            }
            let base = (u16::from(bank_byte(memory, EXITS_BANK, 0xA000, EXIT_VRAM + exit)? & 3) << 8)
                | u16::from(bank_byte(memory, EXITS_BANK, 0xA000, EXIT_VRAM_LO + exit)?);
            if let Some(tile) = Self::record_tile(memory, 8 + (exit & 3), base, wanted) {
                return Some(tile);
            }
        }
        None
    }

    /// The tile tile record `number` (bank 20, `RoomTiles_Draw`) puts at nametable place `wanted`
    /// when drawn from place `base`: a VRAM offset (sign, offset), a row stride, rows (count with
    /// bit 7 for a column, then the tiles) up to a 0.
    fn record_tile(memory: &DecoderMemory<'_>, number: u16, base: u16, wanted: u16) -> Option<u8> {
        let byte = |address: u16| bank_byte(memory, TILE_RECORDS_BANK, 0xC000, address);
        let set = u16::from(memory.ram(ROOM_TILE_SET) & 2);
        let table = bank_word(memory, TILE_RECORDS_BANK, 0xC000, TILE_RECORD_TABLES + set)?;
        let mut at = bank_word(memory, TILE_RECORDS_BANK, 0xC000, table.checked_add(number * 2)?)?;
        let sign = byte(at)?;
        let offset = u16::from(byte(at + 1)?);
        let mut place = if sign == 0 { base.wrapping_add(offset) } else { base.wrapping_sub(offset) };
        let stride = u16::from(byte(at + 2)?);
        at += 3;
        for _ in 0..32 {
            let control = byte(at)?;
            let step = if control & 0x80 != 0 { 32 } else { 1 };
            for k in 0..u16::from(control & 0x7F) {
                if place.wrapping_add(k * step) & 0x3FF == wanted {
                    return byte(at + 1 + k);
                }
            }
            at += 1 + u16::from(control & 0x7F);
            if byte(at)? == 0 {
                break;
            }
            place = place.wrapping_add(stride);
        }
        None
    }

    fn map_byte(&self, memory: &DecoderMemory<'_>, address: u16) -> Option<u8> {
        bank_byte(memory, self.map_bank, 0xC000, address)
    }

    /// A word holding 13 address bits (an address in the map bank) and 3 more bits.
    fn pointer(&self, memory: &DecoderMemory<'_>, address: u16) -> Option<(u16, u8)> {
        let low = self.map_byte(memory, address)?;
        let high = self.map_byte(memory, address.checked_add(1)?)?;
        Some((u16::from_le_bytes([low, (high & 0x1F) | 0xC0]), high >> 5))
    }

    /// Metatile row `wanted` (0-11) of layout `layout`, its 16 numbers.
    fn layout_row(&self, memory: &DecoderMemory<'_>, layout: u8, wanted: usize) -> Option<[u8; 16]> {
        let (mut groups, _) = self.pointer(memory, self.layouts.checked_add(u16::from(layout) * 2)?)?;
        let mut rows = 0usize;
        while rows < 12 {
            let (mut at, count) = self.pointer(memory, groups)?;
            groups = groups.checked_add(2)?;
            for _ in 0..if count == 0 { 8 } else { count } {
                let (decoded, used) = self.decode_row(memory, at)?;
                if rows == wanted {
                    return Some(decoded);
                }
                at = at.checked_add(used)?;
                rows += 1;
                if rows == 12 {
                    break;
                }
            }
        }
        None
    }

    /// One compressed row (`RoomDraw_DecodeRow`): its metatiles and the bytes it used.
    fn decode_row(&self, memory: &DecoderMemory<'_>, pointer: u16) -> Option<([u8; 16], u16)> {
        let mut decoded = [0u8; 16];
        let mut filled = 0usize;
        let mut used = 0u16;
        let mut next = || {
            let byte = self.map_byte(memory, pointer.checked_add(used)?);
            used += 1;
            byte
        };
        let mut put = |value: u8, filled: &mut usize| {
            if let Some(slot) = decoded.get_mut(*filled) {
                *slot = value;
            }
            *filled += 1;
        };
        while filled < 16 {
            let op = next()?;
            if op < 0x10 {
                for k in 0..3 {
                    let value = bank_byte(memory, ROOM_OPS_BANK, 0xA000, self.room_ops + u16::from(op) * 3 + k)?;
                    put(value, &mut filled);
                }
            } else if op < 0x30 {
                let count = match op & 0x0F {
                    0 => 16,
                    n => n,
                };
                if op < 0x20 {
                    let value = next()?;
                    for _ in 0..count {
                        put(value, &mut filled);
                    }
                } else {
                    for _ in 0..count {
                        let value = next()?;
                        put(value, &mut filled);
                    }
                }
            } else {
                let count = match op & 7 {
                    0 => 8,
                    n => n,
                };
                if op >= 0x80 {
                    for _ in 0..count {
                        put((op & 0x78) >> 3, &mut filled);
                    }
                } else if op < 0x70 {
                    let kind = (op >> 3) - 6;
                    let (first, second) = if kind < 2 {
                        let first = next()?;
                        let second = next()?;
                        if kind == 1 {
                            put(second, &mut filled);
                        }
                        (first, second)
                    } else {
                        *FIXED_PAIRS.get(usize::from(kind - 2))?
                    };
                    for _ in 0..count {
                        put(first, &mut filled);
                        put(second, &mut filled);
                    }
                } else {
                    return None;
                }
            }
        }
        Some((decoded, used))
    }

    /// The tile and palette of room screen `screen` at tile column `column` (0-31), row `y`
    /// (0-23), from its layout.
    fn tile(&self, memory: &DecoderMemory<'_>, screen: u8, column: i32, y: i32) -> Option<(u8, u8)> {
        // The room in play's layouts are in its record's copy ($0153 the right half's, $0154).
        let layout = if self.right == Some(screen) {
            memory.ram(ROOM_LAYOUT_RIGHT)
        } else if screen == self.left {
            memory.ram(ROOM_LAYOUT)
        } else {
            self.layout_of(memory, screen)?
        };
        let metatiles = self.layout_row(memory, layout, usize::try_from(y >> 1).ok()?)?;
        let metatile = *metatiles.get(usize::try_from(column >> 1).ok()?)?;
        let entry = self.metatiles.checked_add(u16::from(metatile) * 5)?;
        let corner = u16::try_from((y & 1) * 2 + (column & 1)).ok()?;
        let tile = self.map_byte(memory, entry.checked_add(1 + corner)?)?;
        let palette = self.map_byte(memory, entry)? & 3;
        let tile = self.door_tile(memory, screen, column, y).unwrap_or(tile);
        Some((tile, palette))
    }

    /// Whether room screen `screen` is the room in play.
    fn in_play(&self, screen: u8) -> bool {
        screen == self.left || self.right == Some(screen)
    }
}

/// The nametable ring column of world tile column `x` of the dungeon's grid row `grid_y`.
fn room_ring(x: i32, grid_y: i32) -> i32 {
    (x + 32 * (grid_y & 1)).rem_euclid(RING)
}

/// The tile and palette the nametables hold at ring column `ring` (0-63), row `y`.
fn nametable_tile(memory: &DecoderMemory<'_>, ring: i32, y: i32) -> Option<(u8, u8)> {
    let ring = u16::try_from(ring).ok()?;
    let y = u16::try_from(y).ok()?;
    let table = 0x2000 | ((ring >> 5) << 10);
    let column = ring & 31;
    let tile = (memory.nametable)(table | (y << 5) | column);
    let attribute = (memory.nametable)(table | 0x03C0 | ((y >> 2) << 3) | (column >> 2));
    let shift = ((y & 2) << 1) | (column & 2);
    Some((tile, (attribute >> shift) & 3))
}

fn dungeon_row(
    memory: &DecoderMemory<'_>,
    room_ops: u16,
    row: BackgroundRow,
    columns: &mut dyn Iterator<Item = i32>,
    out: &mut Vec<DecodedTile>,
) {
    let y = i32::from(row.coarse_y());
    if y >= ROOM_ROWS {
        return;
    }
    let Some(dungeon) = Dungeon::of(memory, room_ops) else {
        return;
    };
    let room = i32::from(memory.ram(DUNGEON_ROOM));
    let player = (i32::from(dungeon.left & 7) << 8)
        + (i32::from(memory.ram(PLAYER_X_SCREEN) & 1) << 8)
        + i32::from(memory.ram(PLAYER_X));
    let ring_left = i32::from(row.nametable_x()) * 32 + i32::from(row.coarse_x());
    // The rooms' world column at the row's left edge, for each grid row the row may show (the
    // room's, or the one above or below during a transition), with how much of the centre the
    // rooms there match.
    let mut best: Option<(usize, i32, i32)> = None;
    for grid_y in [room >> 3, (room >> 3) - 1, (room >> 3) + 1] {
        if grid_y < 0 {
            continue;
        }
        let estimate = ((player - 128) >> 3) + 32 * (grid_y & 1);
        let left = super::resolve_ring(ring_left, RING, estimate) - 32 * (grid_y & 1);
        let matching = (0..32)
            .filter(|&column| {
                room_tile(memory, &dungeon, left + column, grid_y, y, false)
                    .is_some_and(|(tile, _)| (memory.nametable)(nametable_address(row, column)) == tile)
            })
            .count();
        if best.is_none_or(|(most, _, _)| matching > most) {
            best = Some((matching, grid_y, left));
        }
    }
    let Some((matching, grid_y, left)) = best else {
        return;
    };
    if matching < ROOM_MATCHES {
        return;
    }
    for column in columns {
        if let Some((tile, palette)) = room_tile(memory, &dungeon, left + column, grid_y, y, true) {
            out.push(DecodedTile {
                column,
                tile,
                palette: palette | 4,
            });
        }
    }
}

/// The tile at world tile column `x` of grid row `grid_y`, row `y`: the room in play's from the
/// nametables when `live`, any other from its layout; `None` past the grid or where no room is.
fn room_tile(
    memory: &DecoderMemory<'_>,
    dungeon: &Dungeon,
    x: i32,
    grid_y: i32,
    y: i32,
    live: bool,
) -> Option<(u8, u8)> {
    let screen_x = x >> 5;
    if !(0..8).contains(&screen_x) {
        return None;
    }
    let screen = u8::try_from(grid_y * 8 + screen_x).ok()?;
    if live && dungeon.in_play(screen) {
        return nametable_tile(memory, room_ring(x, grid_y), y);
    }
    dungeon.tile(memory, screen, x & 31, y)
}
