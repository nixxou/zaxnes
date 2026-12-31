//! Crystalis (USA): the margins of every area, decoded from the game's own map data.
//!
//! An area (`$6C`) is a grid of screens: its header at the address of the area table (PRG
//! `$14300`, the addresses in the bank pair at PRG `$14000`), whose first word leads to the
//! layout (music, width less one, height less one, animation, extended screens, then the screens
//! row by row) and the second to the graphics (three palettes, the tileset, its effects). The
//! game keeps the area's screens at `$6300`, 8 a row. A screen is 16 x 15 metatiles at PRG
//! `screen * $100`; a metatile's four tiles are in the tileset's four tables of `$100` (PRG
//! `$10000 + tileset * $400`, top left, top right, bottom left, bottom right), its palette two
//! bits of the tileset's attribute table (PRG `$13000 + tileset * $40`). The game swaps a
//! metatile whose effects byte (PRG bank 9 at `$A000`, the effects byte the page) has bit 3 for
//! the tileset's alternate (PRG `$13E00 + tileset * $20`) on a screen whose bit is set at
//! `$62F0` (a byte a row, a bit a column: the area's flags of `$64C0` that are set, bank `$0D`
//! `$9AA1`).
//!
//! The camera the NMI shows is at `$07D8`-`$07DB`: x in pixels, y in screens of 240 lines and the
//! line in the screen. The game scrolls one nametable 32 tiles wide (horizontal mirroring) that
//! holds the area's tile row `r` at row `r` mod 30 and its column `c` at `c` mod 32; the margins
//! would repeat the screen. The decoder places each row by its nametable row against the
//! camera's and checks itself against the centre: a row of which too few columns show the map
//! (the title, a change of area) keeps empty margins. The status bar, in the other nametable,
//! keeps them empty; a dialog drawn over the map's top leaves the map in the margins when the
//! rows below it show the map. Past the area's edges the margins are empty, as there is nothing
//! there; the houses' single screens (extended screens) have no margins.

use super::{BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// The decoder (the USA build).
pub struct Crystalis;

/// The decoder of Crystalis (USA).
pub static CRYSTALIS: Crystalis = Crystalis;

/// CRC-32 of the USA build's data (PRG-ROM and CHR-ROM, iNES header excluded).
pub const SOURCE_CRC: u32 = 0x1335_CB05;
/// CRC-32 of the USA and Europe build of the SNK 40th Anniversary Collection: one byte differs, in
/// bank $17, nowhere the decoder reads.
pub const SOURCE_CRC_USA_EUROPE: u32 = 0xBBE3_93DB;

const AREA: u16 = 0x006C;
const CAMERA_X: u16 = 0x07D8;
const CAMERA_Y: u16 = 0x07DA;
/// The area's screens as the game keeps them (`$6300`, 8 a row) and its swapped screens (`$62F0`,
/// a byte a row, a bit a column): PRG-RAM offsets.
const SCREEN_GRID: usize = 0x0300;
const SWAPPED_SCREENS: usize = 0x02F0;
const GRID_WIDTH: i32 = 8;

const AREA_TABLE: usize = 0x14300;
const AREA_BANK: usize = 0x14000;
const TILESETS: usize = 0x10000;
const ATTRIBUTES: usize = 0x13000;
const ALTERNATES: usize = 0x13E00;
/// The metatiles' effects tables: PRG bank 9 at `$A000`, the graphics' effects byte the page.
const EFFECTS_BANK: usize = 0x12000;

/// How many of a row's 32 centre columns must show the map.
const CENTRE_MATCHES: usize = 6;
/// A row under a dialog: the map in that many of its columns and in a row 8 or 12 below or above.
const DIALOG_MATCHES: usize = 1;
const NEIGHBOUR_MATCHES: usize = 24;

impl MarginDecoder for Crystalis {
    fn decode_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        let Some(area) = Area::of(memory) else {
            return true;
        };
        // Signed too: the camera stops at x -1 ($FFFF) at an area's left edge (Leaf walked left,
        // 2026-12-31). Read unsigned, every column was past the area's right edge: no margins
        // at all until the camera left the edge.
        let camera_x =
            i32::from(i16::from_le_bytes([memory.ram(CAMERA_X), memory.ram(CAMERA_X + 1)]));
        let camera_y =
            // Its screen is signed: $FF above the area's first (a short area shown lower).
            i32::from(memory.ram(CAMERA_Y)) + i32::from(i8::from_le_bytes([memory.ram(CAMERA_Y + 1)])) * 240;
        // The row's tile row in the area, the nearest to the camera's with its nametable row.
        let expected = (camera_y + row.line) >> 3;
        let tile_row = expected
            + (i32::from(row.coarse_y()) - expected + 15).rem_euclid(30)
            - 15;
        let camera_column = camera_x >> 3;
        let left = camera_column
            + (i32::from(row.coarse_x()) - camera_column + 16).rem_euclid(32)
            - 16;
        let matches = |r: &BackgroundRow, tile_row: i32| {
            (0..32)
                .filter(|&column| {
                    area.tile(memory, left + column, tile_row)
                        .is_some_and(|(tile, _)| (memory.nametable)(nametable_address(*r, column)) == tile)
                })
                .count()
        };
        let matching = matches(row, tile_row);
        let shown = matching >= CENTRE_MATCHES
            || (matching >= DIALOG_MATCHES
                && [8, 12, -8, -12].iter().any(|&delta| {
                    let mut other = *row;
                    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // 0..30.
                    let coarse = (i32::from(row.coarse_y()) + delta).rem_euclid(30) as u16;
                    other.v = (other.v & !0x03E0) | (coarse << 5);
                    matches(&other, tile_row + delta) >= NEIGHBOUR_MATCHES
                }));
        for column in columns {
            // Column 0, which the game hides, is the map's alone (it holds the column coming in).
            let centre = (1..32).contains(&column);
            let map = if shown {
                area.tile(memory, left + column, tile_row)
            } else {
                None
            };
            if centre {
                // A redrawn centre column: the map's colours where the game shows the map's tile,
                // else the game's own tile in its own colours (a dialog, the area's edge).
                let address = nametable_address(*row, column);
                let shown_tile = (memory.nametable)(address);
                // The nametable is 32 columns wide: the metatile the game draws next past one
                // edge lands in the ring's columns at the other edge, which show it (a stripe of
                // the path and the tree beside Leaf's right edge down column 1 at the left, the
                // owner's movie of 2026-12-31, mv5, frames 676-708). Where columns 1-2 show the
                // map's tile of columns 33-34, or columns 30-31 that of columns -2 to -1, the
                // map's own tile.
                let ring = match column {
                    1..=2 => Some(32),
                    30..=31 => Some(-32),
                    _ => None,
                };
                let incoming = ring.is_some_and(|ring| {
                    area.tile(memory, left + column + ring, tile_row)
                        .is_some_and(|(tile, _)| tile == shown_tile)
                });
                let (tile, palette) = match map {
                    Some((tile, palette)) if tile == shown_tile || incoming => (tile, palette),
                    _ => (shown_tile, nametable_palette(memory, address)),
                };
                out.push(DecodedTile {
                    column,
                    tile,
                    palette,
                });
            } else if let Some((tile, palette)) = map {
                out.push(DecodedTile {
                    column,
                    tile,
                    palette,
                });
            }
        }
        true
    }

    /// The game hides the leftmost 8 pixels, where it keeps the column it draws next: the
    /// decoder gives the map there too, the status bar's backdrop.
    fn decodes_masked_column(&self) -> bool {
        true
    }

    /// The metatile the game draws next (16 pixels: screen columns 0-1, or -1-0, at the left;
    /// 31-32 or 32-33 past the right edge, column 32 being column 0's nametable column) shares
    /// its attribute byte with the metatile beside it, and the game writes the whole byte for the
    /// incoming one: the other metatile shows its own tiles in the incoming one's colours (a red
    /// band down a yellow path in Leaf, the owner's movies of 2026-12-30 and 2026-12-31). That
    /// metatile is screen columns 1-2 or 2-3 at the left, 29-30 or 30-31 at the right, as the
    /// camera's column modulo 4 has it (column 2 with the camera at x 239, movie of 2026-12-31,
    /// frame 1481). Redrawn: the map's colours where the game shows the map's tile.
    fn redrawn_left_columns(&self) -> i32 {
        4
    }

    fn redrawn_right_columns(&self) -> i32 {
        3
    }

    /// The status bar's split comes 1 to 7 lines under the playfield's last row the PPU kept,
    /// as the camera's height has it: those lines had no margins, a band beside the status bar
    /// that filled and emptied as the camera went down (movie of 2026-12-31, frame 2120).
    fn decodes_split_strips(&self) -> bool {
        true
    }

    /// The status bar's split (`$F55B`, `$2006` = `$2B00` from the IRQ on line 191) starts its
    /// first row at fine Y 2, which the PPU keeps no row of: the playfield's last row and its
    /// strip went on down to the status bar's second row, six lines of map over the box's top
    /// frame, and the redrawn columns 1-3 and 29-31 of that band showed the map there instead of
    /// the box's corners and sides (movie of 2026-12-31, frames 304, 1481, 2120). The rows end at
    /// the split; its six lines keep the PPU's centre and empty margins.
    fn ends_rows_at_splits(&self) -> bool {
        true
    }
}

/// The palette the game's attribute bytes give the nametable tile at `address`.
fn nametable_palette(memory: &DecoderMemory<'_>, address: u16) -> u8 {
    let (column, coarse_y) = (address & 31, (address >> 5) & 31);
    let attribute =
        (memory.nametable)((address & 0x2C00) | 0x03C0 | ((coarse_y >> 2) << 3) | (column >> 2));
    let shift = ((coarse_y & 2) << 1) | (column & 2);
    (attribute >> shift) & 3
}

/// The area in play.
struct Area {
    width: i32,
    height: i32,
    tileset: usize,
    effects: usize,
}

fn rom(memory: &DecoderMemory<'_>, offset: usize) -> Option<u8> {
    memory.prg_rom.get(offset).copied()
}

fn prg_ram(memory: &DecoderMemory<'_>, offset: usize) -> u8 {
    memory.prg_ram.get(offset).copied().unwrap_or(0)
}

/// The PRG offset of an address of the area data's banks (`$8000`-`$BFFF`).
fn area_pointer(memory: &DecoderMemory<'_>, offset: usize) -> Option<usize> {
    let address =
        usize::from(rom(memory, offset)?) | (usize::from(rom(memory, offset + 1)?) << 8);
    (0x8000..0xC000)
        .contains(&address)
        .then(|| AREA_BANK + address - 0x8000)
}

impl Area {
    fn of(memory: &DecoderMemory<'_>) -> Option<Self> {
        let header = area_pointer(memory, AREA_TABLE + 2 * usize::from(memory.ram(AREA)))?;
        let layout = area_pointer(memory, header)?;
        let graphics = area_pointer(memory, header + 2)?;
        if rom(memory, layout + 4)? != 0 {
            return None;
        }
        let tileset = rom(memory, graphics + 3)?;
        let effects = rom(memory, graphics + 4)?;
        let width = i32::from(rom(memory, layout + 1)?) + 1;
        let height = i32::from(rom(memory, layout + 2)?) + 1;
        if width > GRID_WIDTH || height > GRID_WIDTH || !(0xA0..0xC0).contains(&effects) {
            return None;
        }
        Some(Self {
            width,
            height,
            tileset: usize::from((tileset & 0x7F) >> 2),
            effects: EFFECTS_BANK + (usize::from(effects) - 0xA0) * 0x100,
        })
    }

    /// The tile and palette at the area's tile column `x`, row `y`; none past its edges.
    fn tile(&self, memory: &DecoderMemory<'_>, x: i32, y: i32) -> Option<(u8, u8)> {
        if x < 0 || y < 0 || x >= self.width * 32 || y >= self.height * 30 {
            return None;
        }
        let (screen_x, screen_y) = (usize::try_from(x >> 5).ok()?, usize::try_from(y / 30).ok()?);
        let (column, line) = (x & 31, y % 30);
        let screen = usize::from(prg_ram(memory, SCREEN_GRID + screen_y * 8 + screen_x));
        let metatile_at = usize::try_from((line >> 1) * 16 + (column >> 1)).ok()?;
        let mut metatile = rom(memory, screen * 0x100 + metatile_at)?;
        // The game's swap: a metatile of the swapping kind, on a screen whose flag is set.
        let effect = rom(memory, self.effects + usize::from(metatile))?;
        if effect & 0x08 != 0 && prg_ram(memory, SWAPPED_SCREENS + screen_y) & (1 << screen_x) != 0
        {
            metatile = rom(memory, ALTERNATES + self.tileset * 0x20 + usize::from(metatile))?;
        }
        let quadrant = usize::from(column & 1 != 0) | (usize::from(line & 1 != 0) << 1);
        let tile = rom(
            memory,
            TILESETS + self.tileset * 0x400 + quadrant * 0x100 + usize::from(metatile),
        )?;
        let attributes =
            rom(memory, ATTRIBUTES + self.tileset * 0x40 + usize::from(metatile >> 2))?;
        let palette = (attributes >> ((metatile & 3) * 2)) & 3;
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
