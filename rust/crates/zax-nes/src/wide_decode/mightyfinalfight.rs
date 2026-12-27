//! Mighty Final Fight (USA): the margins of a stage section, from the game's own map.
//!
//! The fixed bank's column drawer (`StageScrollUpdate`, `$E521`-`$E5FD`, called from the play
//! loop's `UpdateHorizScroll` `$E2A3`) draws one 8-pixel column of the playfield a frame, the one
//! 256 pixels ahead of the camera (`$F9:$FC`, world pixels; the nametables mirror horizontally, a
//! ring of one screen). For world tile column `x` and playfield row `r` (nametable rows 4-23) it
//! reads, in the stage's 8 KiB bank at `$A000` (`stageBankTable` `$C1F8` indexed by `$22`):
//!
//! - the screen id: byte `x >> 5` of the section's screen list (`StageScreenPtr` `$E66E`:
//!   `$AE60 + $30 x section`, the section `$60`);
//! - the screen's map: 64 bytes at `$AF00 + 64 x id`, 8 x 8 metatiles of 32 x 32 pixels, the
//!   metatile `((r - 4) >> 2) x 8 + ((x & 31) >> 2)` (`StageScrollUpdate`, `$E551`, `$E5C6`);
//! - the metatile's four 16 x 16 blocks at `$B700 + 4 x metatile` (`StageMetaPtr` `$E653`), in
//!   the order top-left, top-right, bottom-left, bottom-right (`StageLoadMetaTiles` `$E60F`);
//! - the block's four tiles at `$BB00`/`$BC00`/`$BD00`/`$BE00 + block` and its palette in bits 0-1
//!   of `$BF00 + block` (`$E622`-`$E63D`).
//!
//! The section ends at the page in `$2C` (the camera stops there, `$E451`): the margins show the
//! section from world x 0 to the end of that page and nothing past it. A row is kept only when
//! most of its visible columns are the map's tile in the map's palette (the self-check against
//! the centre: the title, the menus, the status bars above and below the playfield and the rows a
//! raster split holds still keep empty margins).

use super::{resolve_ring, BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// The decoder.
pub struct MightyFinalFight;

/// CRC-32 of the USA build's data (iNES header excluded).
pub const SOURCE_CRC: u32 = 0x3F78_037C;
/// CRC-32 of the European build's data: the USA's code, tables and maps (it differs only in
/// unused filler bytes and in the sound banks).
pub const SOURCE_CRC_EUROPE: u32 = 0x7653_103A;
/// CRC-32 of the Japanese build's data: the same stage banks' maps and tables, the same RAM (its
/// fixed-bank code partly moved, which the decoder does not read).
pub const SOURCE_CRC_JAPAN: u32 = 0x2B16_0BF0;

const CAMERA_X: u16 = 0x00FC;
const CAMERA_PAGE: u16 = 0x00F9;
const STAGE_DATA: u16 = 0x0022;
const SECTION: u16 = 0x0060;
const LAST_PAGE: u16 = 0x002C;
/// `stageBankTable` in the fixed bank at `$C000` (8 KiB bank 14): the stage's bank at `$A000`.
const STAGE_BANKS: usize = 14 * 0x2000 + 0x01F8;
/// The first and last nametable rows the map draws (`$2080` + column, 20 rows down).
const FIRST_ROW: i32 = 4;
const END_ROW: i32 = 24;
/// How many of a row's 32 visible columns must show the map's tile in the map's palette.
const CENTRE_MATCHES: usize = 20;

impl MarginDecoder for MightyFinalFight {
    fn decode_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        let y = i32::from(row.coarse_y());
        if !(FIRST_ROW..END_ROW).contains(&y) {
            return true;
        }
        let Some(section) = Section::of(memory) else {
            return true;
        };
        let camera =
            i32::from(memory.ram(CAMERA_X)) | (i32::from(memory.ram(CAMERA_PAGE)) << 8);
        let ring_left = i32::from(row.nametable_x()) * 32 + i32::from(row.coarse_x());
        let left = resolve_ring(ring_left, 32, camera >> 3);
        let mut matching = 0;
        for column in 0..32 {
            let address = nametable_address(*row, column);
            let shown = (memory.nametable)(address);
            if let Some((tile, palette)) = section.tile(memory, left + column, y) {
                if tile == shown && palette == shown_palette(memory, address) {
                    matching += 1;
                }
            }
        }
        if matching < CENTRE_MATCHES {
            return true;
        }
        for column in columns {
            if let Some((tile, palette)) = section.tile(memory, left + column, y) {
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
}

/// The section on screen.
struct Section {
    /// The stage bank's offset in the PRG image (mapped at `$A000`).
    bank: usize,
    /// The section's screen list (`$AE60 + $30 x section`), as an offset in the image.
    screens: usize,
    /// World tile columns `[0, end)` of the section.
    end: i32,
}

impl Section {
    fn of(memory: &DecoderMemory<'_>) -> Option<Self> {
        let section = memory.ram(SECTION);
        if section > 2 {
            return None;
        }
        let stage = memory.ram(STAGE_DATA);
        if stage > 4 {
            return None;
        }
        let bank = usize::from(*memory.prg_rom.get(STAGE_BANKS + usize::from(stage))?) * 0x2000;
        let last = i32::from(memory.ram(LAST_PAGE)).min(15);
        Some(Self {
            bank,
            screens: bank + 0x0E60 + 0x30 * usize::from(section),
            end: (last + 1) * 32,
        })
    }

    /// The tile and palette at world tile column `x`, nametable row `y` (4-23).
    fn tile(&self, memory: &DecoderMemory<'_>, x: i32, y: i32) -> Option<(u8, u8)> {
        if x < 0 || x >= self.end || !(FIRST_ROW..END_ROW).contains(&y) {
            return None;
        }
        let rom = memory.prg_rom;
        let at = |address: usize| -> Option<u8> { rom.get(self.bank + address - 0xA000).copied() };
        let x = usize::try_from(x).ok()?;
        let r = usize::try_from(y - FIRST_ROW).ok()?;
        let id = usize::from(*rom.get(self.screens + (x >> 5))?);
        let metatile = at(0xAF00 + 64 * id + (r >> 2) * 8 + ((x & 31) >> 2))?;
        let quadrant = ((r >> 1) & 1) * 2 + ((x >> 1) & 1);
        let block = usize::from(at(0xB700 + 4 * usize::from(metatile) + quadrant)?);
        let corner = (r & 1) * 2 + (x & 1);
        let tile = at(0xBB00 + 0x100 * corner + block)?;
        let palette = at(0xBF00 + block)? & 3;
        Some((tile, palette))
    }
}

/// The sub-palette the nametable's attribute byte gives the tile at `address`.
fn shown_palette(memory: &DecoderMemory<'_>, address: u16) -> u8 {
    let attribute = (address & 0x2C00) | 0x03C0 | ((address >> 4) & 0x38) | ((address >> 2) & 0x07);
    let shift = ((address >> 4) & 4) | (address & 2);
    ((memory.nametable)(attribute) >> shift) & 3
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
