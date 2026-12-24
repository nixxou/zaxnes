//! Jackie Chan's Action Kung Fu (USA), (Europe) and Jackie Chan (Japan): the margins of a horizontal section, decoded from its map
//! in PRG-ROM.
//!
//! A section's map lives in the 8 KiB bank `$87` (the level's, which the game maps at `$8000`
//! to draw it; `$07E6` holds the same): a column-first list of 32 x 32 metatiles, `$5A` a column
//! (`$59` = 8 columns, a screen), whose entry under the camera's left edge is `$7D:$7E`. Metatile
//! `n` is 16 CHR tiles at `$7F:$80 + 16 n`, row first (four rows of four), with its attribute byte
//! at `$81:$82 + n`. The camera is `$7A` (its screen in the section, `$78` the last one) and `$62`;
//! the game puts the section's top row at the nametable row `$63 / 8` (the scroll y it shows the
//! section with). Vertical sections (`$AB` bit 7), one screen wide, are left to the nametables.
//! While the game draws no columns (`$EA` bit 6) the margins repeat the two nametables.

use super::{megaman, BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// CRC-32 of the ROM's data, iNES header excluded.
pub const SOURCE_CRC: u32 = 0x45A4_1784;
/// The same for Jackie Chan's Action Kung Fu (Europe) and Jackie Chan (Japan): the same RAM.
pub const SOURCE_CRC_EUROPE: u32 = 0x7AE5_C002;
pub const SOURCE_CRC_JAPAN: u32 = 0x5928_0BEC;

const BANK_SIZE: usize = 0x2000;

/// The decoder.
pub struct JackieChan;

impl MarginDecoder for JackieChan {
    fn decode_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        // The game stops drawing columns (`$EA` bit 6: a bonus stage's endless sky, the end of a
        // section's map): what the two nametables hold repeats, as a wider screen would show it.
        // A section of one screen (a boss's room) draws no columns either: its margins stay
        // empty, past the section's ends.
        if memory.ram(0x00EA) & 0x40 != 0
            && memory.ram(0x00AB) & 0x80 == 0
            && memory.ram(0x0078) != 0
        {
            // The section's rows only (not a status bar under them).
            let tile_row = i32::from(row.coarse_y());
            let rows = i32::from(memory.ram(0x005A)) * 4;
            let top = i32::from(memory.ram(0x0063)) >> 3;
            if tile_row >= 30 || (tile_row - top).rem_euclid(30) >= rows {
                return false;
            }
            megaman::decode_layer(memory, *row, columns, out);
            return true;
        }
        let Some(section) = Section::read(memory) else {
            return false;
        };
        let last = i32::from(memory.ram(0x78));
        megaman::decode_row(
            memory,
            *row,
            columns,
            out,
            section.camera,
            0..(last + 1) * 32,
            &|world, tile_row| section.tile_at(world, tile_row),
        )
    }
}

/// What the decoder reads of the section being played.
struct Section<'a> {
    /// The level's 8 KiB bank, as the CPU sees it at `$8000`.
    bank: &'a [u8],
    /// The camera's left edge, world pixel.
    camera: i32,
    /// The map entry of world metatile column 0 (may lie before the bank: only the columns of
    /// the section are read).
    map: i32,
    /// Metatiles a column.
    rows: i32,
    /// The metatiles' tiles and attribute bytes.
    tiles: i32,
    attributes: i32,
    /// The nametable tile row of the section's top.
    top: i32,
}

impl<'a> Section<'a> {
    fn read(memory: &DecoderMemory<'a>) -> Option<Self> {
        let ram = |address| i32::from(memory.ram(address));
        if ram(0xAB) & 0x80 != 0 {
            return None;
        }
        let rows = ram(0x5A);
        if rows == 0 || rows > 8 || ram(0x59) != rows * 8 {
            return None;
        }
        let bank = usize::from(memory.ram(0x87));
        let bank = memory.prg_rom.get(bank * BANK_SIZE..(bank + 1) * BANK_SIZE)?;
        let camera = (ram(0x7A) << 8) | ram(0x62);
        let pointer = |low| (ram(low + 1) << 8) | ram(low);
        let map = pointer(0x7D) - ((camera >> 5) * rows);
        Some(Self {
            bank,
            camera,
            map,
            rows,
            tiles: pointer(0x7F),
            attributes: pointer(0x81),
            top: ram(0x63) >> 3,
        })
    }

    /// The bank's byte at CPU address `address` (`$8000`-`$9FFF`).
    fn byte(&self, address: i32) -> Option<u8> {
        let offset = usize::try_from(address - 0x8000).ok()?;
        self.bank.get(offset).copied()
    }

    /// CHR tile and sub-palette of world tile column `world`, nametable tile row `tile_row`.
    fn tile_at(&self, world: i32, tile_row: i32) -> Option<(u8, u8)> {
        if world < 0 {
            return None;
        }
        let row = (tile_row - self.top).rem_euclid(30);
        if row >= self.rows * 4 {
            return None;
        }
        let metatile = i32::from(self.byte(self.map + ((world >> 2) * self.rows) + (row >> 2))?);
        let tile = self.byte(self.tiles + (metatile * 16) + ((row & 3) * 4) + (world & 3))?;
        let attribute = self.byte(self.attributes + metatile)?;
        let shift = ((row & 2) << 1) | (world & 2);
        Some((tile, (attribute >> shift) & 3))
    }
}
