//! Gargoyle's Quest II (USA): the margins of a map, from the game's own screen layouts.
//!
//! The fixed bank's drawers (`$C9A7` a row, `$CACA` a column; helpers `$CEF5`, `$CFA2`,
//! `$D0A6`) read, for the world tile under a row or column:
//!
//! - the screen: 256 pixels across, 240 down (30 rows), its number the byte at the word `$5E`
//!   plus `screen_y x $27 + screen_x` (`$27` the map's screens across, `$DA63`);
//! - a screen's layout: 64 bytes at the word `$50` plus 64 x the screen, a 32x32 block per byte,
//!   8 to a row (the last row's lower half unused), in the 8 KiB banks `$41` and `$41 + 1` (2, or
//!   4 for a layout past `$C000`, then less `$4000`: `$D0CD`);
//! - a block: 4 metatile numbers (top left, top right, bottom left, bottom right) at the word
//!   `$52` plus 4 x the block, in the map's tile banks (`$D0ED` by the map `$40`, and the next);
//! - a metatile: its 4 tiles in the tables at the words `$54`, `$56`, `$58`, `$5A` and its
//!   palette in the low 2 bits of the table at `$5C`; in a side map (`$40` 3 and up) a metatile of
//!   kind `$A0` or `$B0` (the high nibble) is looked up in the map's list of changeable places at
//!   the word `$6C` (3 bytes each: screen, block, quadrant; a byte with bit 7 ends it), and shows
//!   as tile 0 when the place's bit (its rank in the list) is set in `$0680` (`$CF58`): a block
//!   broken or an item taken.
//!
//! The camera across is `$F9:$FC` (screens of 256), down `$FB` screens of 240 and `$FA` (0-239).
//! Its rows are in the nametables at the world row modulo 30; its columns at the world column
//! modulo 32 in a side map (horizontal mirroring, the same columns in both nametables, `$D003`),
//! modulo 64 on the top-down maps (`$40` 0-2: the screen's parity picks the nametable, `$D081`).
//! The decoder reads the layout for the world tile under each margin column and keeps a row only
//! when its visible columns are the map's (the self-check against the centre, blank tiles not
//! counted: the title, the menus, the dialogs and the status bar keep empty margins).

use super::{resolve_ring, BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// The decoder.
pub struct GargoylesQuest2;

/// CRC-32 of the USA build's data (iNES header excluded).
pub const SOURCE_CRC: u32 = 0xF0E9_971B;
/// The European and the Japanese builds: the same map data and RAM.
pub const SOURCE_CRC_EUROPE: u32 = 0x86C4_95C6;
pub const SOURCE_CRC_JAPAN: u32 = 0x530B_CCB4;

const MAP: u16 = 0x0040;
const CAMERA_X: u16 = 0x00FC;
const CAMERA_X_HIGH: u16 = 0x00F9;
const CAMERA_Y: u16 = 0x00FA;
const CAMERA_Y_HIGH: u16 = 0x00FB;
const SCREENS_ACROSS: u16 = 0x0027;
const LAYOUT_BANK: u16 = 0x0041;
const LAYOUTS: u16 = 0x0050;
const BLOCKS: u16 = 0x0052;
const TILES: [u16; 4] = [0x0054, 0x0056, 0x0058, 0x005A];
const PALETTES: u16 = 0x005C;
const SCREENS: u16 = 0x005E;
const CHANGES: u16 = 0x006C;
const CHANGED: u16 = 0x0680;
/// The map's tile banks, by map (`$D0ED`, fixed bank).
const TILE_BANKS: u16 = 0xD0ED;
/// The first side map.
const FIRST_SIDE_MAP: u8 = 3;
/// How many of a row's visible columns, blank tiles left out, must show the map.
const CENTRE_MATCHES: usize = 12;
/// How many of a row's visible columns may differ from the map (sprites never do; a dialog box
/// or the status bar differs on most of the row).
const CENTRE_MISSES: usize = 3;

impl MarginDecoder for GargoylesQuest2 {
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
        let Some(map) = Map::of(memory) else {
            return true;
        };
        let camera_x = word(memory, CAMERA_X, CAMERA_X_HIGH);
        let camera_y = i32::from(memory.ram(CAMERA_Y_HIGH)) * 240 + i32::from(memory.ram(CAMERA_Y));
        let y = resolve_ring(i32::from(row.coarse_y()), 30, (camera_y + row.line.max(0)) >> 3);
        let (ring_left, ring) = if map.side {
            (i32::from(row.coarse_x()), 32)
        } else {
            (i32::from(row.nametable_x()) * 32 + i32::from(row.coarse_x()), 64)
        };
        let left = resolve_ring(ring_left, ring, camera_x >> 3);
        // Column 0 is left out: the game draws there, under the hidden left 8 pixels, the column
        // coming in at the right edge.
        let (mut matching, mut missing) = (0, 0);
        for column in 1..32 {
            let address = nametable_address(*row, column);
            let shown = (memory.nametable)(address);
            let colour = palette_of(memory, address);
            match map.tile(memory, left + column, y) {
                Some((tile, palette)) if tile == shown && palette == colour => {
                    if tile != 0 {
                        matching += 1;
                    }
                }
                _ => missing += 1,
            }
        }
        // A row of the map, or a row of the sky (every tile and every colour the map's).
        if !(missing == 0 || (matching >= CENTRE_MATCHES && missing <= CENTRE_MISSES)) {
            return true;
        }
        for column in columns {
            if let Some((tile, palette)) = map.tile(memory, left + column, y) {
                out.push(DecodedTile {
                    column,
                    tile,
                    palette,
                });
            }
        }
        true
    }

    fn decodes_masked_column(&self) -> bool {
        true
    }

    /// A side map's status bar split (the IRQ `$C15E`: `$2006` = `$2B00`, the second nametable's
    /// row 24 from its fine Y 2, written at the end of line 191) is on line 192, while the
    /// playfield's last row the PPU kept starts on any line from 182 to 189, as the camera's
    /// height has it: a row from 182 or 183 left the lines down to the split without margins, the
    /// margins' ground ending above the status bar by a band that grew and shrank as the camera
    /// moved (owner's movie mv2 of 2026-12-31, frame 145).
    fn decodes_split_strips(&self) -> bool {
        true
    }

    /// The split's first row (row 24 from its fine Y 2, the box's top frame) has no row the PPU
    /// kept: a last row from 185 on and its margins went on over its six lines, down to line 196
    /// (movie mv2, frames 55-180). The rows end at the split, as the centre does; its six lines
    /// keep the PPU's centre and empty margins.
    fn ends_rows_at_splits(&self) -> bool {
        true
    }

    /// The camera's height shows the screen's top row from any fine Y: up to 7 lines above the
    /// first row the PPU kept, with no margins, a band at the top that grew and shrank with the
    /// camera as the one under the playfield did (movie mv2, frames 55-180).
    fn decodes_top_strip(&self) -> bool {
        true
    }
}

fn word(memory: &DecoderMemory<'_>, low: u16, high: u16) -> i32 {
    i32::from(memory.ram(low)) | (i32::from(memory.ram(high)) << 8)
}

fn pointer(memory: &DecoderMemory<'_>, address: u16) -> u16 {
    u16::from(memory.ram(address)) | (u16::from(memory.ram(address + 1)) << 8)
}

/// The map on screen, from its pointers in RAM.
struct Map {
    side: bool,
    across: i32,
    down: i32,
    screens: u16,
    layouts: u16,
    layout_bank: usize,
    blocks: u16,
    tiles: [u16; 4],
    palettes: u16,
    tile_bank: usize,
    changes: Option<u16>,
}

impl Map {
    fn of(memory: &DecoderMemory<'_>) -> Option<Self> {
        let map = memory.ram(MAP);
        if map >= 0x1E {
            return None;
        }
        let across = i32::from(memory.ram(SCREENS_ACROSS));
        if across == 0 {
            return None;
        }
        let side = map >= FIRST_SIDE_MAP;
        let tile_bank = usize::from(fixed(memory, TILE_BANKS + u16::from(map))?);
        Some(Self {
            side,
            across,
            // The map's last screen down is `$29` (`$D581`).
            down: i32::from(memory.ram(0x0029)) + 1,
            screens: pointer(memory, SCREENS),
            layouts: pointer(memory, LAYOUTS),
            layout_bank: usize::from(memory.ram(LAYOUT_BANK)),
            blocks: pointer(memory, BLOCKS),
            tiles: TILES.map(|address| pointer(memory, address)),
            palettes: pointer(memory, PALETTES),
            tile_bank,
            changes: side.then(|| pointer(memory, CHANGES)),
        })
    }

    /// The tile and palette at world tile column `x`, row `y`.
    fn tile(&self, memory: &DecoderMemory<'_>, x: i32, y: i32) -> Option<(u8, u8)> {
        if x < 0 || y < 0 {
            return None;
        }
        let (screen_x, screen_y) = (x >> 5, y / 30);
        if screen_x >= self.across || screen_y >= self.down {
            return None;
        }
        let index = u16::try_from(screen_y * self.across + screen_x).ok()?;
        let screen = cpu(memory, self.screens.checked_add(index)?, 0)?;
        let row = y % 30;
        let block_index = u8::try_from((row >> 2) * 8 + ((x >> 2) & 7)).ok()?;
        // The layout: past $C000 in banks 4-5, less $4000 ($D0D1).
        let mut layout = u32::from(self.layouts) + u32::from(screen) * 64;
        let mut bank = self.layout_bank;
        if layout >= 0xC000 {
            layout -= 0x4000;
            bank = 4;
        }
        let block = rom(memory, bank, u16::try_from(layout).ok()?.checked_add(u16::from(block_index))?)?;
        let quadrant = u8::try_from(((row >> 1) & 1) * 2 + ((x >> 1) & 1)).ok()?;
        let metatile = rom(memory, self.tile_bank, self.blocks.checked_add(u16::from(block) * 4 + u16::from(quadrant))?)?;
        let within = usize::try_from((row & 1) * 2 + (x & 1)).ok()?;
        let mut tile = rom(memory, self.tile_bank, self.tiles[within].checked_add(u16::from(metatile))?)?;
        let kind = rom(memory, self.tile_bank, self.palettes.checked_add(u16::from(metatile))?)?;
        if let Some(changes) = self.changes {
            if matches!(kind & 0xF0, 0xA0 | 0xB0) && self.changed(memory, changes, screen_index(index), block_index, quadrant) {
                tile = 0;
            }
        }
        Some((tile, kind & 3))
    }

    /// Whether the changeable place (screen, block, quadrant) is changed (`$CF58`).
    fn changed(&self, memory: &DecoderMemory<'_>, list: u16, screen: u8, block: u8, quadrant: u8) -> bool {
        let _ = self;
        for rank in 0u16..=255 {
            let at = list.wrapping_add(rank * 3);
            let Some(first) = cpu(memory, at, 0) else {
                return false;
            };
            if first & 0x80 != 0 {
                return false;
            }
            if first == screen
                && cpu(memory, at.wrapping_add(1), 0) == Some(block)
                && cpu(memory, at.wrapping_add(2), 0) == Some(quadrant)
            {
                let bit = 1u8 << (rank & 7);
                return memory.ram(CHANGED + (rank >> 3)) & bit != 0;
            }
        }
        false
    }
}

/// The screen number the list of changeable places names: the screen's index in the map (`$25`,
/// stored by `$D0A6` before it reads the screen's byte).
fn screen_index(index: u16) -> u8 {
    #[allow(clippy::cast_possible_truncation)] // the game keeps it in a byte
    {
        index as u8
    }
}

/// A byte of the banks pair `bank`, `bank + 1` mapped at `$8000`-`$BFFF`.
fn rom(memory: &DecoderMemory<'_>, bank: usize, address: u16) -> Option<u8> {
    let offset = usize::from(address.checked_sub(0x8000)?);
    if offset >= 0x4000 {
        return None;
    }
    memory.prg_rom.get(bank * 0x2000 + offset).copied()
}

/// A byte of the fixed banks (`$C000`-`$FFFF`: the file's last 16 KiB), or of the banks pair
/// `bank` for an address below.
fn cpu(memory: &DecoderMemory<'_>, address: u16, bank: usize) -> Option<u8> {
    if address >= 0xC000 {
        let base = memory.prg_rom.len().checked_sub(0x4000)?;
        memory.prg_rom.get(base + usize::from(address - 0xC000)).copied()
    } else {
        rom(memory, bank, address)
    }
}

fn fixed(memory: &DecoderMemory<'_>, address: u16) -> Option<u8> {
    cpu(memory, address, 0)
}

/// The sub-palette the nametables give the tile at `address`.
fn palette_of(memory: &DecoderMemory<'_>, address: u16) -> u8 {
    let (row, column) = ((address >> 5) & 31, address & 31);
    let attribute = (memory.nametable)((address & 0x2C00) | 0x03C0 | ((row >> 2) << 3) | (column >> 2));
    (attribute >> (((row & 2) << 1) | (column & 2))) & 3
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
