//! Metal Storm (USA): the margins of a stage, from the game's own map.
//!
//! The fixed bank's column drawer (`$CAF9`, called from bank 1 `$BA71` for a 16-pixel column
//! `$071D`) reads, for the stage `$51` (less `$21` from `$21` on):
//!
//! - the map: the word at `$800C` of bank 8 (pair 4, banks 8 and 9 at `$8000`-`$BFFF`) gives a
//!   table of the stages' maps; a map is one byte per 32x32 metatile, row by row, 8 rows, its
//!   stride `$071F` = `$0700` x 8 metatiles (`$BA7D`);
//! - a metatile's attribute byte: the word at `$800E` of bank 8, a table of the stages'
//!   attribute tables, one byte per metatile (`$CB2A`);
//! - a metatile's 16 tiles, row by row: the word at `$800E` of bank 10 (pair 5, banks 10 and 11),
//!   a table of the stages' tile tables, 16 bytes per metatile (`$CB60`).
//!
//! The nametables are two screens side by side (vertical mirroring) and the playfield is 30
//! rows: a nametable row is the map's tile row (the vertical camera `$0713` wraps at 240 lines,
//! bank 1 `$BC6D`, so the rows do not move). The columns are modulo 64. The decoder reads the map
//! under each margin column and keeps a row only when its visible columns are the stage's, tiles
//! and palettes both (the self-check against the centre: the title, the stage cards, the
//! cut-scenes keep empty margins).

use super::{resolve_ring, BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// The decoder.
pub struct MetalStorm;

/// CRC-32 of the USA build's data (iNES header excluded).
pub const SOURCE_CRC: u32 = 0xBCAC_BBF4;

/// CRC-32 of the Japanese build (Juuryoku Soukou Metal Storm), whose map, attribute and tile
/// tables are read through the same pointers.
pub const SOURCE_CRC_JAPAN: u32 = 0xFDB8_AA9A;

const CAMERA_X: u16 = 0x0710;
const CAMERA_X_HIGH: u16 = 0x0711;
const STAGE: u16 = 0x0051;
const WIDTH_EIGHTS: u16 = 0x0700;
/// How many of a row's 32 visible columns must show the stage (tile and palette).
const CENTRE_MATCHES: usize = 28;

impl MarginDecoder for MetalStorm {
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
        let Some(stage) = Stage::of(memory) else {
            return true;
        };
        let camera_x = i32::from(memory.ram(CAMERA_X)) | (i32::from(memory.ram(CAMERA_X_HIGH)) << 8);
        let y = i32::from(row.coarse_y());
        let ring_left = i32::from(row.nametable_x()) * 32 + i32::from(row.coarse_x());
        let left = resolve_ring(ring_left, 64, camera_x >> 3);
        let matching = (0..32)
            .filter(|&column| {
                stage.tile(memory, left + column, y).is_some_and(|(tile, palette)| {
                    (memory.nametable)(nametable_address(*row, column)) == tile
                        && nametable_palette(memory, *row, column) == palette
                })
            })
            .count();
        if matching < CENTRE_MATCHES {
            return true;
        }
        for column in columns {
            if let Some((tile, palette)) = stage.tile(memory, left + column, y) {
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
        // The game hides the leftmost 8 pixels ($21 = $18).
        true
    }
}

/// The stage on screen: its map, attribute and tile tables, from the ROM's pointers.
struct Stage {
    map: usize,
    attributes: usize,
    tiles: usize,
    width: i32,
}

impl Stage {
    fn of(memory: &DecoderMemory<'_>) -> Option<Self> {
        let rom = memory.prg_rom;
        let byte = |offset: usize| rom.get(offset).copied();
        let word = |offset: usize| Some(usize::from(byte(offset)?) | (usize::from(byte(offset + 1)?) << 8));
        // A CPU address of the pair whose first bank is `bank` (at $8000-$BFFF).
        let place = |bank: usize, address: usize| address.checked_sub(0x8000).map(|a| bank * 0x2000 + a);
        let mut stage = usize::from(memory.ram(STAGE));
        if stage >= 0x21 {
            stage -= 0x21;
        }
        let maps = place(8, word(place(8, 0x800C)?)?)?;
        let attributes = place(8, word(place(8, 0x800E)?)?)?;
        let tiles = place(10, word(place(10, 0x800E)?)?)?;
        let width = i32::from(memory.ram(WIDTH_EIGHTS)) * 8;
        if width == 0 {
            return None;
        }
        Some(Self {
            map: place(8, word(maps + 2 * stage)?)?,
            attributes: place(8, word(attributes + 2 * stage)?)?,
            tiles: place(10, word(tiles + 2 * stage)?)?,
            width,
        })
    }

    /// The tile and palette at world tile column `x`, row `y` (0-29).
    fn tile(&self, memory: &DecoderMemory<'_>, x: i32, y: i32) -> Option<(u8, u8)> {
        if x < 0 || y < 0 || y >= 32 {
            return None;
        }
        let column = x >> 2;
        if column >= self.width {
            return None;
        }
        let cell = usize::try_from((y >> 2) * self.width + column).ok()?;
        let metatile = usize::from(*memory.prg_rom.get(self.map + cell)?);
        let within = usize::try_from((y & 3) * 4 + (x & 3)).ok()?;
        let tile = *memory.prg_rom.get(self.tiles + metatile * 16 + within)?;
        let attribute = *memory.prg_rom.get(self.attributes + metatile)?;
        let shift = ((y >> 1) & 1) * 4 + ((x >> 1) & 1) * 2;
        Some((tile, (attribute >> shift) & 3))
    }
}

/// The nametable address of screen column `column` (0 = the left edge) of `row`.
fn nametable_address(row: BackgroundRow, column: i32) -> u16 {
    let plane = ring_column(row, column);
    0x2000
        | (u16::from(row.nametable_y()) << 11)
        | ((plane >> 5) << 10)
        | (u16::from(row.coarse_y()) << 5)
        | (plane & 31)
}

/// The palette the nametable gives screen column `column` of `row`.
fn nametable_palette(memory: &DecoderMemory<'_>, row: BackgroundRow, column: i32) -> u8 {
    let plane = ring_column(row, column);
    let y = u16::from(row.coarse_y());
    let address = 0x23C0
        | (u16::from(row.nametable_y()) << 11)
        | ((plane >> 5) << 10)
        | ((y >> 2) << 3)
        | ((plane & 31) >> 2);
    let shift = ((y >> 1) & 1) * 4 + ((plane >> 1) & 1) * 2;
    ((memory.nametable)(address) >> shift) & 3
}

fn ring_column(row: BackgroundRow, column: i32) -> u16 {
    let plane = (i32::from(row.nametable_x()) * 32) + i32::from(row.coarse_x()) + column;
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // 0..64.
    let plane = plane.rem_euclid(64) as u16;
    plane
}
