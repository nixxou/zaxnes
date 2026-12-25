//! Shadow of the Ninja (USA): the margins of a stage, decoded from its map in PRG-ROM.
//!
//! The game draws a stage's columns and rows (`$A0C3`, `$A118`, bank 4 at `$A000`) from its tables
//! in the stage's bank (seen at `$C000`: `$F44A` maps the byte of `$F470 + stage`, `$40`), through
//! four pointers the stage's descriptor sets (bank 8 `$A0A3`):
//!
//! * the map `($5C)`: one byte per screen of 256 x 256 pixels, 16 screens a row, the
//!   world y / 256 its row and the world x / 256 its column;
//! * screen `s` is 64 bytes at `($34) + 64 s`, 8 rows of 8 blocks of 32 x 32 pixels, row first;
//! * block `m` is 4 bytes at `($32) + 4 m`, its 16 x 16 pieces column first (top left, bottom
//!   left, top right, bottom right), each a byte: its sub-palette in bits 6-7, the piece in bits
//!   0-5;
//! * piece `b` is CHR tiles `($30) + 4 b` to `+ 3`, column first too.
//!
//! The camera is `$37:$36` across and `$39:$38` down, in 16ths of a pixel; the nametables hold
//! the world y modulo 240 (one nametable down: the game never uses the vertical nametable bit).
//! A row whose centre shows what the map gives (20 of 32 columns) is decoded within the part of
//! the stage the camera may show (its limits `$27:$26`-`$29:$28`, the right one the screen's left
//! edge, which the stage's scripts move): past it the map holds another part of the stage (the end
//! of the first part left of the second), so the margins show the backdrop there. Any other row
//! (the stage's intro, a cut scene) keeps the nametables.

use super::{resolve_ring, BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// The decoder of one build: where its table of the stages' banks is.
pub struct ShadowOfTheNinja {
    /// Offset in PRG-ROM of the byte per stage `$F44A` maps at `$C000`.
    stage_banks: usize,
}

/// Shadow of the Ninja (USA), and its Virtual Console dump (the same code).
pub static USA: ShadowOfTheNinja = ShadowOfTheNinja {
    stage_banks: 15 * 0x2000 + 0x1470,
};
/// Yami no Shigotonin Kage (Japan): the same tables and RAM, the stages' banks at `$F691`.
pub static JAPAN: ShadowOfTheNinja = ShadowOfTheNinja {
    stage_banks: 15 * 0x2000 + 0x1691,
};
/// Blue Shadow (Europe): the same, the stages' banks at `$F47F`.
pub static EUROPE: ShadowOfTheNinja = ShadowOfTheNinja {
    stage_banks: 15 * 0x2000 + 0x147F,
};

/// CRC-32 of the ROM's data, iNES header excluded.
pub const SOURCE_CRC: u32 = 0xDDD9_0C39;
/// The same of the USA and Europe Virtual Console dump: the USA's code but for one byte.
pub const SOURCE_CRC_VC: u32 = 0x29A1_2BEA;
/// Yami no Shigotonin Kage (Japan).
pub const SOURCE_CRC_JAPAN: u32 = 0x9897_7591;
/// Blue Shadow (Europe).
pub const SOURCE_CRC_EUROPE: u32 = 0xC92B_814B;

const GAME_STATE: u16 = 0x0002;
const CAMERA_X: u16 = 0x0036;
const CAMERA_Y: u16 = 0x0038;
const PIECES: u16 = 0x0030;
const BLOCKS: u16 = 0x0032;
const SCREENS: u16 = 0x0034;
const MAP: u16 = 0x005C;
const CAMERA_X_MIN: u16 = 0x0026;
const CAMERA_X_MAX: u16 = 0x0028;

const STAGE: u16 = 0x0040;
const STAGES: u8 = 16;
const TABLE_WINDOW: u16 = 0xC000;
const BANK_SIZE: usize = 0x2000;

/// Columns of the centre (of 32) that must show the map's tile for a row to be decoded.
const MATCHING: usize = 20;

/// The stage being played, as read from PRG-ROM and RAM.
struct Stage<'a> {
    tables: &'a [u8],
    map: usize,
    screens: usize,
    blocks: usize,
    pieces: usize,
}

fn word(memory: &DecoderMemory<'_>, at: u16) -> u16 {
    u16::from(memory.ram(at)) | (u16::from(memory.ram(at + 1)) << 8)
}

impl<'a> Stage<'a> {
    fn of(memory: &DecoderMemory<'a>, stage_banks: usize) -> Option<Self> {
        let rom = memory.prg_rom;
        let stage = memory.ram(STAGE);
        if stage >= STAGES {
            return None;
        }
        let bank = usize::from(*rom.get(stage_banks + usize::from(stage))?) * BANK_SIZE;
        let table = |at: u16| {
            let address = word(memory, at);
            (TABLE_WINDOW..TABLE_WINDOW + 0x2000)
                .contains(&address)
                .then(|| usize::from(address - TABLE_WINDOW))
        };
        Some(Self {
            tables: rom.get(bank..bank + BANK_SIZE)?,
            map: table(MAP)?,
            screens: table(SCREENS)?,
            blocks: table(BLOCKS)?,
            pieces: table(PIECES)?,
        })
    }

    /// CHR tile and sub-palette of world tile column `x`, world tile row `y`.
    fn tile_at(&self, x: i32, y: i32) -> Option<(u8, u8)> {
        let x = usize::try_from(x).ok()?;
        let y = usize::try_from(y).ok()?;
        let (px, py) = (x * 8, y * 8);
        if px >= 0x1000 || py >= 0x1000 {
            return None;
        }
        let screen = *self.tables.get(self.map + ((py >> 8) * 16) + (px >> 8))?;
        let block = *self.tables.get(
            self.screens
                + (usize::from(screen) * 64)
                + (((py & 0xFF) >> 5) * 8)
                + ((px & 0xFF) >> 5),
        )?;
        let piece = *self.tables.get(
            self.blocks + (usize::from(block) * 4) + (((px >> 4) & 1) * 2) + ((py >> 4) & 1),
        )?;
        let tile = *self.tables.get(
            self.pieces + (usize::from(piece & 0x3F) * 4) + (((px >> 3) & 1) * 2) + ((py >> 3) & 1),
        )?;
        Some((tile, piece >> 6))
    }
}

impl MarginDecoder for ShadowOfTheNinja {
    fn decode_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        if memory.ram(GAME_STATE) != 0 || row.coarse_y() >= 30 {
            return false;
        }
        let Some(stage) = Stage::of(memory, self.stage_banks) else {
            return false;
        };
        let camera_x = i32::from(word(memory, CAMERA_X) >> 4);
        let camera_y = i32::from(word(memory, CAMERA_Y) >> 4);
        let first = resolve_ring(row.ring_x(), 512, camera_x) >> 3;
        // The row's world tile row: the nametables hold the world y modulo 240. A row the screen
        // shows past the 30 the game keeps (a partly shown bottom row, its fine y not 0) holds what
        // the game drew for the instance 240 pixels up: the centre says which one it is.
        let estimate =
            resolve_ring(i32::from(row.coarse_y()) * 8, 240, camera_y + row.line - 4) >> 3;
        let matching = |tile_row: i32| {
            (0..32)
                .filter(|&column| {
                    stage
                        .tile_at(first + column, tile_row)
                        .is_some_and(|(tile, _)| {
                            (memory.nametable)(nametable_address(*row, column)) == tile
                        })
                })
                .count()
        };
        let Some(tile_row) = [estimate, estimate - 30, estimate + 30]
            .into_iter()
            .find(|&tile_row| matching(tile_row) >= MATCHING)
        else {
            return false;
        };
        // The stage's part the camera may show: past it the map holds another part of the stage
        // (the end of 1-1 left of 1-2), which the game never shows there.
        let shown_from = i32::from(word(memory, CAMERA_X_MIN) >> 4) >> 3;
        let shown_to = (i32::from(word(memory, CAMERA_X_MAX) >> 4) >> 3) + 32;
        for column in columns {
            let world = first + column;
            if !(shown_from..shown_to).contains(&world) {
                continue;
            }
            if let Some((tile, palette)) = stage.tile_at(world, tile_row) {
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
    fn tiles_come_from_the_map_screens_blocks_and_pieces() {
        let mut tables = vec![0u8; BANK_SIZE];
        let (map, screens, blocks, pieces) = (0x0100, 0x0200, 0x1000, 0x1800);
        // Map row 1 (world y 256-511), column 2 (world x 512-767): screen 3.
        tables[map + 16 + 2] = 3;
        // Screen 3, row 5 (y 160-191 of it), column 6 (x 192-223): block 7.
        tables[screens + (3 * 64) + (5 * 8) + 6] = 7;
        // Block 7: pieces top left 1, bottom left 2, top right $43 (sub-palette 1), bottom
        // right $C4 (sub-palette 3).
        tables[blocks + 28..blocks + 32].copy_from_slice(&[1, 2, 0x43, 0xC4]);
        // Piece 3: tiles $30-$33 (top left, bottom left, top right, bottom right); piece 4:
        // tiles $40-$43.
        tables[pieces + 12..pieces + 16].copy_from_slice(&[0x30, 0x31, 0x32, 0x33]);
        tables[pieces + 16..pieces + 20].copy_from_slice(&[0x40, 0x41, 0x42, 0x43]);
        let stage = Stage {
            tables: &tables,
            map,
            screens,
            blocks,
            pieces,
        };
        // World x 512 + 192 + 16 = 720 (tile column 90), y 256 + 160 = 416 (tile row 52): the
        // block's top right piece, its top left tile.
        assert_eq!(stage.tile_at(90, 52), Some((0x30, 1)));
        assert_eq!(
            stage.tile_at(91, 53),
            Some((0x33, 1)),
            "its bottom right tile"
        );
        assert_eq!(
            stage.tile_at(90, 54),
            Some((0x40, 3)),
            "the bottom right piece"
        );
        assert_eq!(stage.tile_at(-1, 52), None);
        assert_eq!(stage.tile_at(512, 52), None, "past the map's 4096 pixels");
    }
}
