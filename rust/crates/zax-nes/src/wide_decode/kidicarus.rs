//! Kid Icarus (USA, Europe): the margins of the stages and the fortresses.
//!
//! Three kinds of screens, told apart by the PRG bank the game's code runs from at `$8000`
//! (`$BE`) and the world (`$012F`):
//!
//! - **The vertical stages** (world 1: bank 2, `$012F` 0; world 3: bank 3, `$012F` 2) are one screen
//!   wide and close on themselves across: Pit walks off one side and comes in at the other, and
//!   so do the enemies. The game scrolls them up only (horizontal mirroring) and draws each row of
//!   the stage whole, 32 tiles, as it comes in (`$946A`, `$956D` of bank 2). The world left of the
//!   screen is the stage's right side and the world right of it its left side: the margins are
//!   that row of the stage, read from the row the game drew, around.
//! - **The horizontal stages** (world 2, bank 2, `$012F` 1) scroll right only. A stage is a list
//!   of screens (bank 2 `$BB04`: a pointer per stage `$0130` to its screens' pointers, `$FF` past
//!   the last); the game decodes a screen into one of two buffers of 16 x 15 metatiles (`$AE60`:
//!   its first byte the attribute fill, then structures placed at a cell, `$FD` the end; each
//!   structure from bank 2 `$BBE2`, rows of tiles until `$FF`; the attribute bits of the cells it
//!   covers) and draws its columns ahead of the screen (`$AC7B`): a metatile is 4 tiles at bank 2
//!   `$B930` + 4 x the metatile. The screen on display at the left edge is `$1B` - 1, the scroll
//!   `$FE`; world screen `s` is drawn on nametable `(s + 1) & 1`. The decoder decodes the screens
//!   around from the ROM the way the game does. The sky world (bank 3, `$012F` 3) is drawn by the
//!   same code with its own tables (`$BE7C`, `$BEC6`, `$BCA8`; 5 bytes earlier in Rev 1); its
//!   screens loop, 1 to 12, until 50 enemies are down (`$B618`, `$C9`).
//! - **The fortresses** (bank 5: `$BE` = 5) are rooms of one screen on an 8 x 8 map (`$70AF` +
//!   2 x room, the room `$46` = row x 8 + column): a room's byte its screen (`& $3F`, the pointers
//!   at `$7027`), its other byte its openings (bit 0 up, 1 right, 2 down, 3 left). The game builds
//!   a room (bank 5 `$916F`) with the same decoder as the stages (`$8DB5`; structures at `$707B`,
//!   tiles at bank 5 `$A30E`), opens its walls (`$955F`, the table at bank 5 `$95C3`), puts the
//!   room's changed cells back (`$960E`, the list at `$71BD`) and clears attribute row 6
//!   (`$9603`). The margins are the rooms left and right of the screen's on the map, built the
//!   same way; a side with no room on the map stays empty.
//!
//! Every row is checked against the centre: a row whose visible tiles are not what the decoder
//! makes of the stage or the room keeps empty margins (the title, the menus, the status lines,
//! the transitions, a room being changed).

use super::{resolve_ring, BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// The decoder, with the sky world's tables of its build.
pub struct KidIcarus {
    sky: &'static HorizontalWorld,
}

/// The first build's.
pub const FIRST: KidIcarus = KidIcarus { sky: &SKY_WORLD };
/// Rev 1's and its Virtual Console release's: bank 3's sky world tables 5 bytes earlier.
pub const REV1: KidIcarus = KidIcarus { sky: &SKY_WORLD_REV1 };

/// CRC-32 of the ROM's data (iNES header excluded; CHR-RAM).
pub const SOURCE_CRC: u32 = 0xD9F0_749F;
/// The same of Rev 1 and of its Virtual Console release: the same RAM, stage code and tables.
pub const OTHER_CRCS: [u32; 2] = [0xD67F_D6A6, 0x654E_C7C0];

/// The PRG bank the game's code runs from at `$8000`: 2 in a stage, 5 in a fortress.
const CODE_BANK: u16 = 0x00BE;
const STAGE_BANK: u8 = 2;
/// The bank of world 3 (vertical) and of the sky world (horizontal).
const SKY_BANK: u8 = 3;
const FORTRESS_BANK: u8 = 5;
/// The world (0-3): 0 and 2 are vertical, 1 horizontal, 3 the sky.
const WORLD: u16 = 0x012F;
const STAGE: u16 = 0x0130;
/// The horizontal stages' camera: the screen right of the left one, and the scroll.
const SCREEN_X: u16 = 0x001B;
const SCROLL_X: u16 = 0x00FE;
/// The fortress room on display.
const ROOM: u16 = 0x0046;
/// The game's state: its low nibble the step of a fortress room's change.
const GAME_STATE: u16 = 0x003A;

/// How many of a row's 32 visible tiles must be the decoded ones.
const CENTRE_MATCHES: usize = 30;

impl MarginDecoder for KidIcarus {
    fn decode_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        if row.coarse_y() >= 30 {
            return true;
        }
        let world = memory.ram(WORLD);
        match memory.ram(CODE_BANK) {
            STAGE_BANK if world == 0 => vertical(memory, row, columns, out),
            SKY_BANK if world == 2 => vertical(memory, row, columns, out),
            STAGE_BANK if world == 1 => horizontal(memory, &WORLD_2, row, columns, out),
            SKY_BANK if world == 3 => horizontal(memory, self.sky, row, columns, out),
            FORTRESS_BANK => fortress(memory, row, columns, out),
            _ => {}
        }
        true
    }
}

/// A vertical stage: the row the game drew, around.
fn vertical(memory: &DecoderMemory<'_>, row: &BackgroundRow, columns: &mut dyn Iterator<Item = i32>, out: &mut Vec<DecodedTile>) {
    let base = 0x2000 | (u16::from(row.nametable_y()) << 11) | (u16::from(row.nametable_x()) << 10);
    let coarse_y = u16::from(row.coarse_y());
    for column in columns {
        let x = (i32::from(row.coarse_x()) + column).rem_euclid(32);
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // 0..32.
        let x = x as u16;
        let tile = (memory.nametable)(base | (coarse_y << 5) | x);
        let attribute = (memory.nametable)(base | 0x3C0 | ((coarse_y >> 2) << 3) | (x >> 2));
        let shift = ((coarse_y >> 1) & 1) * 4 + ((x >> 1) & 1) * 2;
        out.push(DecodedTile {
            column,
            tile,
            palette: (attribute >> shift) & 3,
        });
    }
}

/// A screen as the game decodes it: 16 x 15 metatiles and 64 attribute bytes.
struct Screen {
    cells: [u8; 240],
    attributes: [u8; 64],
}

impl Screen {
    /// The tile and palette at tile column `x` (0-31), row `y` (0-29), with the metatile tiles at
    /// `tiles` (`read` reads the bank).
    fn tile(&self, read: &dyn Fn(u16) -> u8, tiles: u16, x: usize, y: usize) -> (u8, u8) {
        let metatile = self.cells[(y >> 1) * 16 + (x >> 1)];
        #[allow(clippy::cast_possible_truncation)] // 0..4.
        let within = ((y & 1) * 2 + (x & 1)) as u16;
        let tile = read(tiles.wrapping_add(u16::from(metatile) << 2).wrapping_add(within));
        let attribute = self.attributes[(y >> 2) * 8 + (x >> 2)];
        let shift = ((y >> 1) & 1) * 4 + ((x >> 1) & 1) * 2;
        (tile, (attribute >> shift) & 3)
    }
}

/// The game's screen decoder (bank 2 `$AE60`, bank 5 `$8DD2`): `screen` the screen's data,
/// `structure` a structure's pointer, `read` a byte of the bank.
fn decode_screen(read: &dyn Fn(u16) -> u8, screen: u16, structure: &dyn Fn(u8) -> u16) -> Screen {
    let mut cells = [0u8; 240];
    let fill = [0x00, 0x55, 0xAA, 0xFF][usize::from(read(screen) & 3)];
    let mut attributes = [fill; 64];
    let mut entry = screen.wrapping_add(1);
    // A screen has a few dozen structures; the bound keeps garbage data from looping.
    for _ in 0..256 {
        let place = read(entry);
        if place == 0xFD {
            break;
        }
        let kind = read(entry.wrapping_add(1));
        let colour = read(entry.wrapping_add(2));
        entry = entry.wrapping_add(3);
        let mut data = structure(kind);
        for line in 0u8..16 {
            if (line << 4).wrapping_add(place & 0xF0) >= 0xF0 {
                break;
            }
            let head = read(data);
            if head == 0xFF {
                break;
            }
            let count = head & 0x0F;
            let tiles: Vec<u8> = (1..=u16::from(count)).map(|i| read(data.wrapping_add(i))).collect();
            // The attribute bits of the cells from the structure's column on ($AF4A, $8EC7).
            let column = place & 0x0F;
            let mut end = (head >> 4) + count;
            if column + end >= 0x10 {
                end = 0x10 - column;
            }
            for i in 0..end {
                let cell = (line << 4).wrapping_add(place).wrapping_add(i);
                let index = usize::from(((cell & 0xE0) >> 2) + ((cell & 0x0F) >> 1));
                let quadrant = ((cell & 0x10) >> 3) | (cell & 1);
                let mask = 3u8 << (quadrant * 2);
                let mut value = attributes[index] & !mask;
                if colour & 2 != 0 {
                    value |= 0xAA & mask;
                }
                if colour & 1 != 0 {
                    value |= 0x55 & mask;
                }
                attributes[index] = value;
            }
            data = data.wrapping_add(u16::from(count) + 1);
            // The tiles ($AEEA, $8E68), cut at the screen's right edge.
            let start = (line << 4).wrapping_add(head >> 4).wrapping_add(place);
            for (i, &tile) in tiles.iter().enumerate() {
                #[allow(clippy::cast_possible_truncation)] // under 16.
                let cell = start.wrapping_add(i as u8);
                if let Some(slot) = cells.get_mut(usize::from(cell)) {
                    *slot = tile;
                }
                if cell & 0x0F == 0x0F {
                    break;
                }
            }
        }
    }
    Screen { cells, attributes }
}

/// A byte of PRG bank `bank` at `$8000-$BFFF`, or of the fixed bank above.
fn bank_reader<'a>(memory: &'a DecoderMemory<'a>, bank: usize) -> impl Fn(u16) -> u8 + 'a {
    move |address: u16| {
        let offset = if address >= 0xC000 {
            memory.prg_rom.len().saturating_sub(0x4000) + usize::from(address - 0xC000)
        } else {
            bank * 0x4000 + usize::from(address.wrapping_sub(0x8000) & 0x3FFF)
        };
        memory.prg_rom.get(offset).copied().unwrap_or(0)
    }
}

fn prg_ram(memory: &DecoderMemory<'_>, address: u16) -> u8 {
    memory.prg_ram.get(usize::from(address.wrapping_sub(0x6000))).copied().unwrap_or(0)
}

fn prg_ram_word(memory: &DecoderMemory<'_>, address: u16) -> u16 {
    u16::from(prg_ram(memory, address)) | (u16::from(prg_ram(memory, address.wrapping_add(1))) << 8)
}

/// The nametable address of screen column `column` (0 = the left edge) of `row`, on the plane
/// of two nametables side by side.
fn nametable_address(row: &BackgroundRow, column: i32) -> u16 {
    let plane = i32::from(row.nametable_x()) * 32 + i32::from(row.coarse_x()) + column;
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // 0..64.
    let plane = plane.rem_euclid(64) as u16;
    0x2000 | (u16::from(row.nametable_y()) << 11) | ((plane >> 5) << 10) | (u16::from(row.coarse_y()) << 5) | (plane & 31)
}

/// A horizontal world's tables: its bank, the stages' screen lists, the structures, the metatiles'
/// tiles, its last stage, and whether its screens loop (the sky world: `$B618` puts `$1B` back to
/// 1 past screen 12 until `$C9` reaches `$32`).
struct HorizontalWorld {
    bank: u8,
    stages: u16,
    structures: u16,
    tiles: u16,
    last_stage: u16,
    looping: bool,
}

/// World 2 (bank 2: `$AE24`, `$AEDB`, `$ACF4`).
const WORLD_2: HorizontalWorld = HorizontalWorld { bank: STAGE_BANK, stages: 0xBB04, structures: 0xBBE2, tiles: 0xB930, last_stage: 2, looping: false };
/// The sky world (bank 3: `$B866`, `$B91D`, `$B736`).
const SKY_WORLD: HorizontalWorld = HorizontalWorld { bank: SKY_BANK, stages: 0xBE7C, structures: 0xBEC6, tiles: 0xBCA8, last_stage: 0, looping: true };
/// The same in Rev 1 (bank 3 $B869, $B918, $B731).
const SKY_WORLD_REV1: HorizontalWorld = HorizontalWorld { bank: SKY_BANK, stages: 0xBE77, structures: 0xBEC1, tiles: 0xBCA3, last_stage: 0, looping: true };
/// The sky world's loop counter (`$B61E`).
const SKY_LOOP: u16 = 0x00C9;

/// A horizontal stage: the screens around, decoded from the ROM.
fn horizontal(memory: &DecoderMemory<'_>, world: &HorizontalWorld, row: &BackgroundRow, columns: &mut dyn Iterator<Item = i32>, out: &mut Vec<DecodedTile>) {
    let read = bank_reader(memory, usize::from(world.bank));
    let stage = u16::from(memory.ram(STAGE));
    if stage > world.last_stage {
        return;
    }
    let looping = world.looping && memory.ram(SKY_LOOP) < 0x32;
    let list = u16::from(read(world.stages + stage * 2)) | (u16::from(read(world.stages + stage * 2 + 1)) << 8);
    let camera = (i32::from(memory.ram(SCREEN_X)) - 1) * 256 + i32::from(memory.ram(SCROLL_X));
    // World screen s is on nametable (s + 1) & 1: world tile column t at plane column t + 32.
    let ring_left = (i32::from(row.nametable_x()) * 32 + i32::from(row.coarse_x()) + 32).rem_euclid(64);
    let left = resolve_ring(ring_left, 64, camera >> 3);
    let y = usize::from(row.coarse_y());
    let structure = |kind: u8| {
        let at = world.structures.wrapping_add(u16::from(kind) << 1);
        u16::from(read(at)) | (u16::from(read(at.wrapping_add(1))) << 8)
    };
    let mut screens: Vec<(i32, Option<Screen>)> = Vec::new();
    let mut tile_at = |x: i32| -> Option<(u8, u8)> {
        let mut index = x >> 5;
        // Looping, screen 13 is screen 1 again (screen 0 shows only at the start).
        if looping && index > 12 {
            index = (index - 1) % 12 + 1;
        }
        if !(0..=0x7F).contains(&index) {
            return None;
        }
        if !screens.iter().any(|(i, _)| *i == index) {
            #[allow(clippy::cast_sign_loss, clippy::cast_possible_truncation)] // 0..128.
            let at = list.wrapping_add((index as u16) << 1);
            let high = read(at.wrapping_add(1));
            let screen = (high != 0xFF).then(|| decode_screen(&read, u16::from(read(at)) | (u16::from(high) << 8), &structure));
            screens.push((index, screen));
        }
        let screen = screens.iter().find(|(i, _)| *i == index)?.1.as_ref()?;
        #[allow(clippy::cast_sign_loss)] // 0..32.
        Some(screen.tile(&read, world.tiles, (x & 31) as usize, y))
    };
    let matching = (0..32)
        .filter(|&column| tile_at(left + column).is_some_and(|(tile, _)| (memory.nametable)(nametable_address(row, column)) == tile))
        .count();
    if matching < CENTRE_MATCHES {
        return;
    }
    for column in columns {
        if let Some((tile, palette)) = tile_at(left + column) {
            out.push(DecodedTile { column, tile, palette });
        }
    }
}

/// The fortresses' tables: in PRG-RAM (copied for the fortress) and in bank 5.
const F_MAP: u16 = 0x70AF;
const F_SCREENS: u16 = 0x7027;
const F_STRUCTURES: u16 = 0x707B;
const F_CHANGES: u16 = 0x71BD;
const F_TILES: u16 = 0xA30E;
const F_OPENINGS: u16 = 0x95C3;

/// Fortress room `room` (0-63) as the game builds it, or `None` where the map has none.
fn fortress_room(memory: &DecoderMemory<'_>, read: &dyn Fn(u16) -> u8, room: u8) -> Option<Screen> {
    let entry = F_MAP + u16::from(room) * 2;
    let (id, openings) = (prg_ram(memory, entry), prg_ram(memory, entry + 1));
    if id == 0 && openings == 0 {
        return None;
    }
    let screen = prg_ram_word(memory, F_SCREENS + u16::from(id & 0x3F) * 2);
    let structure = |kind: u8| prg_ram_word(memory, F_STRUCTURES.wrapping_add(u16::from(kind) << 1));
    let mut built = decode_screen(read, screen, &structure);
    // The openings ($955F): four tiles and two attribute bytes per side open.
    for side in 0..4u16 {
        let at = F_OPENINGS + side * 0x10;
        if openings & 0x0F & read(at) == 0 {
            continue;
        }
        for pair in 0..4u16 {
            let cell = usize::from(read(at + 2 + pair * 2));
            if let Some(slot) = built.cells.get_mut(cell) {
                *slot = read(at + 3 + pair * 2);
            }
        }
        for pair in 0..2u16 {
            let index = usize::from(read(at + 0x0A + pair * 3) & 0x3F);
            built.attributes[index] = (built.attributes[index] & read(at + 0x0B + pair * 3)) | read(at + 0x0C + pair * 3);
        }
    }
    // The room's changed cells ($960E, $9663).
    let mut change = F_CHANGES;
    for _ in 0..128 {
        let head = prg_ram(memory, change);
        if head == 0xFF {
            break;
        }
        let cell = prg_ram(memory, change + 1);
        if head & 0x3F == room && cell != 0 {
            if let Some(slot) = built.cells.get_mut(usize::from(cell)) {
                *slot = 0x6A + (head >> 6);
            }
            let index = usize::from((((cell >> 2) & 0x38) | ((cell >> 1) & 7)) & 0x3F);
            let quadrant = ((cell & 0x10) >> 3) | (cell & 1);
            built.attributes[index] |= 3 << (quadrant * 2);
        }
        change += 2;
    }
    // Attribute row 6 cleared ($9603).
    for value in &mut built.attributes[0x30..0x38] {
        *value = 0;
    }
    Some(built)
}

/// A fortress: the rooms left and right of the screen's on the map.
fn fortress(memory: &DecoderMemory<'_>, row: &BackgroundRow, columns: &mut dyn Iterator<Item = i32>, out: &mut Vec<DecodedTile>) {
    // A room being changed ($3A's low nibble below 4: `$9531` sets 2, the room shows from 4) keeps
    // the old room on the screen while `$46` is the new one's.
    if row.coarse_x() != 0 || row.fine_x != 0 || memory.ram(GAME_STATE) & 0x0F < 4 {
        return;
    }
    let room = memory.ram(ROOM);
    if room > 0x3F {
        return;
    }
    let read = bank_reader(memory, usize::from(FORTRESS_BANK));
    let y = usize::from(row.coarse_y());
    let Some(centre) = fortress_room(memory, &read, room) else {
        return;
    };
    let matching = (0..32usize)
        .filter(|&x| {
            #[allow(clippy::cast_possible_wrap, clippy::cast_possible_truncation)] // 0..32.
            let column = x as i32;
            (memory.nametable)(nametable_address(row, column)) == centre.tile(&read, F_TILES, x, y).0
        })
        .count();
    if matching < CENTRE_MATCHES {
        return;
    }
    let left = (room & 7 != 0).then(|| fortress_room(memory, &read, room - 1)).flatten();
    let right = (room & 7 != 7).then(|| fortress_room(memory, &read, room + 1)).flatten();
    for column in columns {
        let (screen, x) = match column {
            c if c < 0 => (left.as_ref(), c + 32),
            c if c >= 32 => (right.as_ref(), c - 32),
            _ => (Some(&centre), column),
        };
        let Some(screen) = screen else { continue };
        if !(0..32).contains(&x) {
            continue;
        }
        #[allow(clippy::cast_sign_loss)] // 0..32.
        let (tile, palette) = screen.tile(&read, F_TILES, x as usize, y);
        out.push(DecodedTile { column, tile, palette });
    }
}
