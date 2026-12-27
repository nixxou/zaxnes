//! Willow (USA): the margins of the map, the screens left and right of the one in play, decoded
//! from the game's own map data.
//!
//! The world is a grid of 32 x 32 screens, one shown at a time (`$42` the screen across, `$43`
//! the screen down; the disassembly's `ram.inc` swaps the two names). As Willow walks off an edge
//! the game scrolls to the next screen, 4 pixels a frame (`$DBBB`, `$DC06` up and down, `$DC55`,
//! `$DC81` right and left): across, the next screen is drawn whole into the other nametable of the
//! pair (vertical mirroring, screen x even in `$2000`, odd in `$2400`) before the scroll; up or
//! down, it is drawn a metatile row at a time into the same nametable, the ring of 30 rows. A
//! screen is 16 x 15 metatiles of 16 x 16 pixels, as the game's `$DA52` / `$DAA4` read it:
//!
//! * bank 3 `$B800` + 64 y + 2 x holds two bytes: the first, times 4, is the page offset of the
//!   screen's blocks, the second its descriptor (`$8000` + 64 n, in bank 2 for y < `$1D`, bank 3
//!   from `$1D`);
//! * the descriptor is 8 x 8 blocks of 32 x 32 pixels, a row of 8 per block row; a block n is the
//!   four metatiles at bank 3 (`$90` + n >> 6 + the page offset) << 8 | (n << 2) & `$FF`: top left,
//!   top right, bottom left, bottom right;
//! * a metatile m is the tiles 4 (m & `$3F`) + k: k = 0 top left, 1 bottom left, 2 top right, 3
//!   bottom right (`$D93A`), in the sub-palette m >> 6 (`$D95D`).
//!
//! The background's CHR bank (`$53`) and palette (`$2F`) change as Willow enters some screens: the
//! table at bank 6 `$9E66` (screen y, x; then `$9EBD` an index into `$9EE9`, three bytes a row: the
//! CHR bank, the palette, the music) and the one at `$9F74` (screen y, x; `$9F85` a palette),
//! looked up by `$9DC9` at each change of screen. A neighbour whose entry would change either is
//! drawn by the game in other tiles or colours than the screen in play: the margins leave it empty,
//! as past the grid's edges. So does a neighbour the game never scrolls to: the screens of the grid
//! are not all one land (caves, houses and towns sit beside unrelated screens), and Willow leaves a
//! screen across only by walking off its edge, so the margin shows the screen beside only when a
//! metatile row is open on both sides of their common edge (collision type 0, the byte `$18` pages
//! past the metatile's, as `$C439` reads it; `$832D` lets Willow walk on 0 only).
//!
//! A nametable row is that row of a screen; the decoder takes, for each row, the screen of the
//! grid it shows (the one in play, or the one above or below it while the camera scrolls between
//! two) whose tiles the row's centre matches. A row the centre does not match (the menus, the map,
//! the title's pictures, a text box) keeps empty margins. The box of experience, magic and life in
//! the top left (nametable rows 2-7, columns 2-9) is the game's overlay: those rows still match by
//! their other columns.

use super::{BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// The decoder.
pub struct Willow;

/// CRC-32 of the ROM's data (iNES header excluded).
pub const SOURCE_CRC: u32 = 0x103E_7E7F;
/// The European and Japanese builds: the same map data, tables and RAM at the same places.
pub const SOURCE_CRC_EUROPE: u32 = 0xD932_3EE6;
pub const SOURCE_CRC_JAPAN: u32 = 0x7527_43EC;

const SCREEN_X: u16 = 0x0042;
const SCREEN_Y: u16 = 0x0043;
const CHR_SET: u16 = 0x0053;
const PALETTE: u16 = 0x002F;
const BANK_SIZE: usize = 0x4000;
const SCREEN_TABLE: u16 = 0xB800;
/// The first screen row whose descriptors are in bank 3.
const BANK3_ROWS: u8 = 0x1D;
const SET_SCREENS: u16 = 0x9E66;
const SET_INDEX: u16 = 0x9EBD;
const SETS: u16 = 0x9EE9;
const PALETTE_SCREENS: u16 = 0x9F74;
const PALETTES: u16 = 0x9F85;
/// How many of a row's 32 visible columns must show the screen (the overlay box covers 8).
const CENTRE_MATCHES: usize = 24;

impl MarginDecoder for Willow {
    fn decode_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        let tile_row = i32::from(row.coarse_y());
        if tile_row >= 30 {
            return true;
        }
        let map = Map { memory };
        let screen_x = i32::from(memory.ram(SCREEN_X));
        let screen_y = i32::from(memory.ram(SCREEN_Y));
        // The screen at the row's left edge: the one in play when the row starts in its
        // nametable, the one before it while the camera scrolls right into it.
        let left_screen = if i32::from(row.nametable_x()) == screen_x & 1 {
            screen_x
        } else {
            screen_x - 1
        };
        let left = left_screen * 32 + i32::from(row.coarse_x());
        let mut best: Option<(usize, i32)> = None;
        for grid_y in [screen_y, screen_y - 1, screen_y + 1] {
            if !(0..32).contains(&grid_y) {
                continue;
            }
            let matching = (0..32)
                .filter(|&column| {
                    map.tile(grid_y, left + column, tile_row).is_some_and(|(tile, _)| {
                        (memory.nametable)(nametable_address(*row, column)) == tile
                    })
                })
                .count();
            if best.is_none_or(|(most, _)| matching > most) {
                best = Some((matching, grid_y));
            }
        }
        let Some((matching, grid_y)) = best else {
            return true;
        };
        if matching < CENTRE_MATCHES {
            return true;
        }
        let shown = (left >> 5, (left + 31) >> 5);
        let mut known: Option<(i32, bool)> = None;
        for column in columns {
            let world = left + column;
            let grid_x = world >> 5;
            let open = match known {
                Some((x, open)) if x == grid_x => open,
                _ => {
                    let open = map.reachable(grid_y, grid_x, shown);
                    known = Some((grid_x, open));
                    open
                }
            };
            if !open {
                continue;
            }
            if let Some((tile, palette)) = map.tile(grid_y, world, tile_row) {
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

/// The map, as the game reads it.
struct Map<'a, 'b> {
    memory: &'a DecoderMemory<'b>,
}

impl Map<'_, '_> {
    /// A byte of PRG bank `bank` at CPU address `address` (`$8000`-`$BFFF`).
    fn byte(&self, bank: usize, address: u16) -> Option<u8> {
        self.memory
            .prg_rom
            .get(bank * BANK_SIZE + usize::from(address.checked_sub(0x8000)?))
            .copied()
    }

    /// The tile and sub-palette of screen row `grid_y`, tile column `world` across the grid (32
    /// a screen), tile row `tile_row` (0-29); `None` past the grid.
    fn tile(&self, grid_y: i32, world: i32, tile_row: i32) -> Option<(u8, u8)> {
        if !(0..32 * 32).contains(&world) || !(0..30).contains(&tile_row) {
            return None;
        }
        let y = u8::try_from(grid_y).ok().filter(|&y| y < 32)?;
        let x = u8::try_from(world >> 5).ok()?;
        let column = u8::try_from(world & 31).ok()?;
        let tile_row = u8::try_from(tile_row).ok()?;
        let metatile = self.byte(3, self.metatile_at(y, x, tile_row >> 1, column >> 1, 0)?)?;
        let k = (column & 1) * 2 + (tile_row & 1);
        Some(((metatile & 0x3F).wrapping_mul(4).wrapping_add(k), metatile >> 6))
    }

    /// The bank 3 address of metatile (`meta_row`, `meta_column`) of screen (`y`, `x`) in the
    /// block tables (`pages` 0), or of its collision type (`pages` `$18`: `$C439` reads it there).
    fn metatile_at(&self, y: u8, x: u8, meta_row: u8, meta_column: u8, pages: u8) -> Option<u16> {
        if y >= 32 || x >= 32 || meta_row >= 15 || meta_column >= 16 {
            return None;
        }
        let entry = SCREEN_TABLE + u16::from(y) * 64 + u16::from(x) * 2;
        let page = self.byte(3, entry)?.wrapping_mul(4);
        let descriptor = self.byte(3, entry + 1)?;
        let bank = if y < BANK3_ROWS { 2 } else { 3 };
        let block = self.byte(
            bank,
            0x8000
                + u16::from(descriptor) * 64
                + u16::from(meta_row >> 1) * 8
                + u16::from(meta_column >> 1),
        )?;
        let high = (block >> 6).wrapping_add(0x90).wrapping_add(page).wrapping_add(pages);
        let quads = (u16::from(high) << 8) | u16::from(block << 2);
        Some(quads + u16::from((meta_row & 1) * 2 + (meta_column & 1)))
    }

    /// Whether Willow can walk from screen (`y`, `left`) into the one right of it, or back: a
    /// metatile row open (collision type 0, `$832D`) on both sides of their common edge. Past a
    /// closed edge the game never scrolls (a cave's wall, a town's fence, a screen of the grid
    /// that belongs to another place).
    fn passable(&self, y: i32, left: i32) -> bool {
        let (Ok(y), Ok(left)) = (u8::try_from(y), u8::try_from(left)) else {
            return false;
        };
        let Some(right) = left.checked_add(1) else {
            return false;
        };
        let metatile = |x: u8, row: u8, column: u8, pages: u8| {
            self.metatile_at(y, x, row, column, pages)
                .and_then(|at| self.byte(3, at))
        };
        if (0..15).any(|row| metatile(left, row, 15, 0x18) == Some(0) && metatile(right, row, 0, 0x18) == Some(0))
        {
            return true;
        }
        // A closed edge whose picture goes on: the two edge columns the same metatiles on at
        // least 8 of their 15 rows, the edge not one kind of tile all along (a wall of trees or
        // rock, which would match any other).
        let mut same = 0;
        let mut kinds: Vec<u8> = Vec::new();
        for row in 0..15 {
            let (Some(a), Some(b)) = (metatile(left, row, 15, 0), metatile(right, row, 0, 0)) else {
                return false;
            };
            same += usize::from(a == b);
            if !kinds.contains(&a) {
                kinds.push(a);
            }
        }
        same >= 8 && kinds.len() >= 3
    }

    /// Whether screen (`y`, `x`) shows in the margins beside the screens `shown` (the left one
    /// and the right one the centre shows): reached from them through open edges only, each
    /// screen on the way keeping the frame's tiles and colours.
    fn reachable(&self, y: i32, x: i32, shown: (i32, i32)) -> bool {
        if x >= shown.0 && x <= shown.1 {
            return true;
        }
        let (mut at, step) = if x < shown.0 { (shown.0, -1) } else { (shown.1, 1) };
        while at != x {
            let next = at + step;
            if !self.passable(y, at.min(next)) || !self.same_look(y, next) {
                return false;
            }
            at = next;
        }
        true
    }

    /// Whether the game, walking into screen (`grid_y`, `grid_x`) from the one in play, keeps
    /// the background's CHR bank and palette (`$9DC9`'s tables), so that the screen shows in the
    /// tiles and colours of the frame.
    fn same_look(&self, grid_y: i32, grid_x: i32) -> bool {
        let (Ok(y), Ok(x)) = (u8::try_from(grid_y), u8::try_from(grid_x)) else {
            return false;
        };
        let mut set = self.memory.ram(CHR_SET);
        let mut palette = self.memory.ram(PALETTE);
        for at in 0..64u16 {
            let Some(entry_y) = self.byte(6, SET_SCREENS + at * 2) else {
                return false;
            };
            if entry_y & 0x80 != 0 {
                break;
            }
            if entry_y == y && self.byte(6, SET_SCREENS + at * 2 + 1) == Some(x) {
                let Some(index) = self.byte(6, SET_INDEX + at) else {
                    return false;
                };
                let row = SETS + u16::from(index) * 3;
                let (Some(new_set), Some(new_palette)) = (self.byte(6, row), self.byte(6, row + 1))
                else {
                    return false;
                };
                set = new_set;
                palette = new_palette;
                break;
            }
        }
        for at in 0..64u16 {
            let Some(entry_y) = self.byte(6, PALETTE_SCREENS + at * 2) else {
                return false;
            };
            if entry_y & 0x80 != 0 {
                break;
            }
            if entry_y == y && self.byte(6, PALETTE_SCREENS + at * 2 + 1) == Some(x) {
                let Some(new_palette) = self.byte(6, PALETTES + at) else {
                    return false;
                };
                palette = new_palette;
                break;
            }
        }
        chr_set(set) == chr_set(self.memory.ram(CHR_SET)) && palette == self.memory.ram(PALETTE)
    }
}

/// The background CHR set `set` as the game keeps it across a change of screen: sets 0-2 are the
/// one set the game cycles through while a wave of enemies is under way (`$55`: 0, 1, 0, 2 every 8
/// frames, `$E117`-`$E137`), back to 0 when it ends (`$E105`), and `$DCF1` makes any of them 0 when
/// Willow leaves the screen.
fn chr_set(set: u8) -> u8 {
    if set < 3 { 0 } else { set }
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
