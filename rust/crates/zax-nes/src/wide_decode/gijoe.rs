//! G.I. Joe: A Real American Hero (USA): the margins decoded from the area's own map, read as the
//! game's column and row draws read it (fixed bank, `$CE5F` and `$D7AF`).
//!
//! While an area is in play the game keeps its map pointers in RAM: `$82` the screen table, `$84`
//! the metatiles' tiles, `$86` their attributes, in the area's bank pair (`$7F` at `$8000`, the
//! next bank at `$A000`, `$D97A`). A screen is 16 metatiles across of 16 x 16 pixels; the screen
//! table's entry of the screen at (x / 256, y / 256) is at `2 x (x / 256) + $8A x (y / 256)`, and
//! the metatile of a place is the screen's byte `(y & $F0) | ((x & $FF) >> 4)`. A metatile has
//! four tiles (top left, top right, bottom left, bottom right) and its attribute byte gives the
//! palette (bits 7-6) and a kind (bits 0-3). The kind 4 is a block the player can break: the game
//! keeps a bit per metatile of the 18 columns from the camera's on (`$0614`, the ring's first
//! column `$A9`, its first row `$AA`, `$D69A`), clear once broken, and draws a broken one as the
//! blank tile 0. A column outside those 18 is set intact again when it comes back (`$D67E`), so
//! the margins show those blocks intact, as the game draws them when they come back.
//!
//! The camera is `$CC:$CB` across and `$CE:$CD` down (world pixels); the PPU scroll the game
//! keeps with it is `$57` and `$5A` with the nametable bits of `$54` (`$CC40`). The game keeps
//! the scroll and the camera together: a nametable place is turned into the world's by their
//! difference. In the scrolling kind 2 (`$C0`, `$C7F7`: the snow fields) the band above the
//! playfield is a second layer of the same map, its camera a quarter of the playfield's
//! (`$D0:$CF`), drawn with the second scroll (`$58`, `$5B`, `$55`): a row is read with whichever
//! of the two matches it. The decoder checks itself against the centre: a row whose centre does
//! not show the map (the status bar below the playfield, the title, the briefings and menus)
//! keeps empty margins.

use super::{BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// The decoder (the USA build).
pub struct GiJoe;

/// The decoder of G.I. Joe (USA).
pub static GIJOE: GiJoe = GiJoe;

/// CRC-32 of the USA build's data (PRG-ROM and CHR-ROM, iNES header excluded).
pub const SOURCE_CRC: u32 = 0x1D2D_93FF;

/// The fan translations and trainers of the USA build (the game had no other release), whose map
/// banks and code are the USA's: the pack's every hook is found in them.
pub const OTHER_CRCS: [u32; 12] = [
    0x73C9_7015, 0x154E_148F, 0x9E3A_F95E, 0xA496_391B, 0xE273_4FA5, 0x0D9E_0422, 0xA8A1_E210,
    0x2B3E_750A, 0x63FD_77FA, 0x2441_424B, 0x9269_501A, 0x0C4A_AFC3,
];

const CAMERA_X: u16 = 0x00CB;
const CAMERA_Y: u16 = 0x00CD;
const SCROLL_X: u16 = 0x0057;
const SCROLL_Y: u16 = 0x005A;
const CONTROL: u16 = 0x0054;
/// The layer above the playfield in the scrolling kind 2: its camera across and its scroll.
const SKY_CAMERA_X: u16 = 0x00CF;
const SKY_SCROLL_X: u16 = 0x0058;
const SKY_SCROLL_Y: u16 = 0x005B;
const SKY_CONTROL: u16 = 0x0055;
const MAP_BANK: u16 = 0x007F;
const SCREENS: u16 = 0x0082;
const TILES: u16 = 0x0084;
const ATTRIBUTES: u16 = 0x0086;
const ROW_STRIDE: u16 = 0x008A;
/// The breakable blocks' bits (`$0614`, two bytes a ring column) and the ring's first column
/// and row.
const BROKEN: u16 = 0x0614;
const RING_COLUMN: u16 = 0x00A9;
const RING_ROW: u16 = 0x00AA;
const RING_COLUMNS: i32 = 18;
const KIND_BREAKABLE: u8 = 4;

/// How many of a row's 32 centre columns must show the map's tile with its palette.
const CENTRE_MATCHES: usize = 24;

/// The scene the interrupts draw (`$6A`): 7 is the jet flying over the ground at a stage's end
/// (bank `$0C` `$87F8`), a band of its own scroll (`$071A`, from `$0791`, `$F927`) shown from
/// nametable row 7 (`$F95C`) between the sky and the ground.
const IRQ_SCENE: u16 = 0x006A;
const SCENE_JET: u8 = 7;
/// The jet's four tile rows in the band (`$2100`, bank `$0C` `$88E2`).
const JET_FIRST_ROW: i32 = 8;
/// The step of the stage's end (`$ED`, bank `$0C` `$87AC`): from step 4 on (`$897C`) the game
/// blanks the jet's rows, one a frame, and leaves the scene.
const END_STEP: u16 = 0x00ED;
const END_STEP_BLANKED: u8 = 4;
/// The jet's picture (bank `$0C`): for each of its 16 columns, the tile of each of its four rows
/// (`$89D8`, `$89E8`, `$89F8`, `$8A08`, read at `$8919`); column 15 is blank.
const JET_BANK: usize = 0x0C;
const JET_TILES: [u16; 4] = [0x89D8, 0x89E8, 0x89F8, 0x8A08];
const JET_COLUMNS: i32 = 15;
/// The band's plane column `c` (signed, from the band's own scroll's) holds the jet's column
/// `c + 4` (`$88FC`: the column `($0791 + $28) / 8` written at plane column `$0791 / 8 + 1`).
const JET_COLUMN_SHIFT: i32 = 4;
/// The band's height in lines (`$0717`, `$F91B`), 0 until the interrupts show the band.
const BAND_HEIGHT: u16 = 0x0717;
/// The jet's place in the band (`$0791`), which its scroll (`$071A`) follows a frame late; the
/// scroll is the jet's when it is within a few frames' move of it.
const JET_PLACE: u16 = 0x0791;
const JET_PLACE_SLACK: i32 = 8;

impl MarginDecoder for GiJoe {
    fn decode_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        let Some(map) = Map::of(memory) else {
            return true;
        };
        // The jet's four rows of the band are its picture whatever else they match: while few of
        // its columns are on the screen the row's centre shows the map's sky, and the ring's
        // test below took it as the playfield's, its margins the nametable's (owner's movie mv6:
        // the jet's body missing in the left margin between its rear object and its front on
        // the screen, or a copy of its front in the right margin).
        if jet_band(memory, *row, columns, out) {
            return true;
        }
        let word = |a: u16| i32::from(memory.ram(a)) | (i32::from(memory.ram(a + 1)) << 8);
        let (camera_x, camera_y) = (word(CAMERA_X), word(CAMERA_Y));
        // The playfield with the camera; in the scrolling kind 2 (`$C7F7`) the band above it is a
        // layer of the same map at a quarter of the camera across (`$D0:$CF`), its scroll `$58`
        // with `$55`'s nametable bits.
        let layers = [
            (camera_x, SCROLL_X, SCROLL_Y, CONTROL, true),
            (word(SKY_CAMERA_X), SKY_SCROLL_X, SKY_SCROLL_Y, SKY_CONTROL, false),
        ];
        // The row's left edge on the plane, and its tile row's top.
        let plane_x = (i32::from(row.nametable_x()) << 8) | (i32::from(row.coarse_x()) << 3);
        let plane_y = i32::from(row.nametable_y()) * 240 + i32::from(row.coarse_y()) * 8;
        for (layer_x, scroll_x, scroll_y, control, playfield) in layers {
            let control = memory.ram(control);
            // The nametable plane's place of the camera: 512 pixels across, 480 down.
            let scroll_x = i32::from(memory.ram(scroll_x)) + i32::from(control & 1) * 256;
            let scroll_y = i32::from(memory.ram(scroll_y)) + i32::from((control >> 1) & 1) * 240;
            // Into the world, the nearest to the camera.
            let near = layer_x + (plane_x - scroll_x + 256).rem_euclid(512) - 256;
            let top = camera_y + (plane_y - scroll_y + 240).rem_euclid(480) - 240;
            if near & 7 != 0 || top & 7 != 0 {
                continue;
            }
            let ring = playfield.then_some((camera_x, camera_y));
            let tile_row = top >> 3;
            // A column matches when its tile and its palette are the map's: the status bar's and
            // the menus' empty rows show the sky's tile 0 too, but not with its palette.
            let matching = |left_column: i32| {
                (0..32)
                    .filter(|&column| {
                        map.tile(memory, left_column + column, tile_row, ring).is_some_and(
                            |(tile, palette)| {
                                (memory.nametable)(nametable_address(*row, column)) == tile
                                    && attribute_of(memory, *row, column) == palette
                            },
                        )
                    })
                    .count()
            };
            // During the jet's scene the game moves the camera round within one screen (bank
            // `$0C` `$87A6`: `$CB` and `$57` count on, `$CC` stays) and writes no column: the
            // nametables (both the same) keep the 256 pixels of the map they held when it began
            // (the second half of the camera's screen and the first of the next, at stage 1-1's
            // end), shown round and round. A row is the playfield's when each of its centre
            // columns shows the map at its place or a screen to either side, and its margins are
            // that ring again, not the map around the camera.
            if playfield && memory.ram(IRQ_SCENE) == SCENE_JET {
                let left_column = near >> 3;
                let shown = (0..32)
                    .filter(|&column| {
                        [-32, 0, 32].iter().any(|screen| {
                            map.tile(memory, left_column + column + screen, tile_row, ring)
                                .is_some_and(|(tile, palette)| {
                                    (memory.nametable)(nametable_address(*row, column)) == tile
                                        && attribute_of(memory, *row, column) == palette
                                })
                        })
                    })
                    .count();
                if shown < CENTRE_MATCHES {
                    continue;
                }
                for column in &mut *columns {
                    out.push(DecodedTile {
                        column,
                        tile: (memory.nametable)(nametable_address(*row, column)),
                        palette: attribute_of(memory, *row, column),
                    });
                }
                return true;
            }
            // The nametable bit of the scroll the game keeps (`$54`) is not always the one the
            // frame was drawn with as the camera crosses a 256-pixel boundary (the PPU's own
            // across the row, the RAM's a frame apart): the place one screen either side is
            // tried too, the one whose centre shows the map taken.
            let Some(left_column) = [near, near - 256, near + 256]
                .into_iter()
                .map(|left| left >> 3)
                .find(|&left_column| matching(left_column) >= CENTRE_MATCHES)
            else {
                continue;
            };
            for column in &mut *columns {
                if let Some((tile, palette)) = map.tile(memory, left_column + column, tile_row, ring)
                {
                    out.push(DecodedTile {
                        column,
                        tile,
                        palette,
                    });
                }
            }
            return true;
        }
        true
    }

    /// The game writes a new column only as it comes in (scrolling right, the one past the right
    /// edge; scrolling left, the second from the left, `$CCA1`): the columns at both edges of
    /// the screen often show what an earlier screen left there, which the 4:3 picture's
    /// overscan hides but the wide picture shows in its middle. The decoder redraws them: on the
    /// left two, the second column showing a stale tile on the frames where the game's new
    /// metatile column lands there (every 16 pixels of scroll).
    fn redrawn_left_columns(&self) -> i32 {
        2
    }

    fn redrawn_right_columns(&self) -> i32 {
        1
    }
}

/// The jet's band (scene 7, see [`SCENE_JET`]): the game keeps it in one nametable's width, the
/// jet's columns written one at a time as they pass the screen's left edge (bank `$0C` `$88C3`,
/// one column of four tiles each time the band's scroll `$0791` crosses 8 pixels) and blanked
/// there as the jet goes back (`$890C`, column 15), so that nothing of it comes round on the
/// right. Past the left edge the nametable holds none of the jet, whose rear is an object drawn
/// in the margin: the margin showed the object, then a black bar up to the 4:3 edge (owner's
/// movie mv1, 2026-12-31). The jet's columns are drawn from the game's own picture at the place
/// the game writes them, the band's scroll taken from the row (the game's sine swing, -72 to 88,
/// signed); the band's other columns of the margins are empty (one rock, nothing round the
/// ring), its centre columns the nametable's. False when the row is not one of the jet's.
fn jet_band(
    memory: &DecoderMemory<'_>,
    row: BackgroundRow,
    columns: &mut dyn Iterator<Item = i32>,
    out: &mut Vec<DecodedTile>,
) -> bool {
    let line = i32::from(row.coarse_y()) - JET_FIRST_ROW;
    if memory.ram(IRQ_SCENE) != SCENE_JET
        || memory.ram(END_STEP) >= END_STEP_BLANKED
        || !(0..4).contains(&line)
    {
        return false;
    }
    // The jet is drawn once the interrupts show the band, its height set (`$0717`, `$F91B`), with
    // its scroll the jet's (`$071A`, copied from `$0791` a frame late, `$F927`). On the scene's
    // first frame its rows still have the playfield's scroll, on the next two the band the stale
    // `$FF`, the jet still wholly left of the screen: before, a piece of it showed at the
    // screen's left edge, where the original shows nothing, for those three frames.
    let swing = (row.ring_x() - i32::from(memory.ram(JET_PLACE)) + 0x80).rem_euclid(0x100) - 0x80;
    let shown = memory.ram(BAND_HEIGHT) != 0 && swing.abs() <= JET_PLACE_SLACK;
    let scroll = row.ring_x() & 0xFF;
    let scroll = if scroll >= 0x80 { scroll - 0x100 } else { scroll };
    let first = scroll.div_euclid(8) + JET_COLUMN_SHIFT;
    #[allow(clippy::cast_sign_loss)] // 0..4.
    let table = usize::from(JET_TILES[line as usize] - 0x8000) + JET_BANK * 0x2000;
    for column in columns {
        let jet = first + column;
        let tile = if shown && (0..JET_COLUMNS).contains(&jet) {
            #[allow(clippy::cast_sign_loss)] // 0..15.
            let Some(&tile) = memory.prg_rom.get(table + jet as usize) else {
                continue;
            };
            tile
        } else if (0..32).contains(&column) {
            (memory.nametable)(nametable_address(row, column))
        } else {
            continue;
        };
        out.push(DecodedTile {
            column,
            tile,
            palette: attribute_of(memory, row, column),
        });
    }
    true
}

/// The area's map, as the RAM points to it.
struct Map {
    bank: usize,
    screens: u16,
    tiles: u16,
    attributes: u16,
    stride: i32,
}

impl Map {
    fn of(memory: &DecoderMemory<'_>) -> Option<Self> {
        let word = |a: u16| u16::from(memory.ram(a)) | (u16::from(memory.ram(a + 1)) << 8);
        let stride = i32::from(memory.ram(ROW_STRIDE));
        let map = Self {
            bank: usize::from(memory.ram(MAP_BANK)),
            screens: word(SCREENS),
            tiles: word(TILES),
            attributes: word(ATTRIBUTES),
            stride,
        };
        (stride > 0 && [map.screens, map.tiles, map.attributes].iter().all(|a| (0x8000..0xC000).contains(a)))
            .then_some(map)
    }

    /// A byte at CPU address `address` of the area's bank pair (`$8000`-`$BFFF`).
    fn read(&self, memory: &DecoderMemory<'_>, address: u16) -> Option<u8> {
        if !(0x8000..0xC000).contains(&address) {
            return None;
        }
        let bank = self.bank + usize::from(address >= 0xA000);
        memory.prg_rom.get(bank * 0x2000 + usize::from(address & 0x1FFF)).copied()
    }

    /// The tile and palette at the world's tile column `x`, row `y`; none past the map's edges.
    fn tile(
        &self,
        memory: &DecoderMemory<'_>,
        x: i32,
        y: i32,
        ring: Option<(i32, i32)>,
    ) -> Option<(u8, u8)> {
        if x < 0 || y < 0 {
            return None;
        }
        let (screen_x, screen_y) = (x >> 5, y >> 5);
        if screen_x * 2 >= self.stride {
            return None;
        }
        let entry = u16::try_from(screen_x * 2 + screen_y * self.stride).ok()?;
        let at = self.screens.checked_add(entry)?;
        let screen = u16::from(self.read(memory, at)?) | (u16::from(self.read(memory, at + 1)?) << 8);
        let (px, py) = (x << 3, y << 3);
        let index = u16::try_from((py & 0xF0) | ((px & 0xFF) >> 4)).ok()?;
        let metatile = self.read(memory, screen.checked_add(index)?)?;
        let attribute = self.read(memory, self.attributes.checked_add(u16::from(metatile))?)?;
        let quadrant = u16::from(x & 1 != 0) | (u16::from(y & 1 != 0) << 1);
        let mut tile = self.read(memory, self.tiles.checked_add(u16::from(metatile) * 4 + quadrant)?)?;
        if attribute & 0x0F == KIND_BREAKABLE
            && ring.is_some_and(|(camera_x, camera_y)| {
                broken(memory, px >> 4, py >> 4, camera_x, camera_y)
            })
        {
            tile = 0;
        }
        Some((tile, attribute >> 6))
    }
}

/// Whether the breakable block at the world's metatile column `column`, row `row` is broken: its
/// bit of the game's ring clear (`$D6A4`, `$D69A`). Outside the ring's 18 columns the game makes
/// the column intact again when it comes back.
fn broken(memory: &DecoderMemory<'_>, column: i32, row: i32, camera_x: i32, camera_y: i32) -> bool {
    let relative = column - ((camera_x & !0x0F) >> 4);
    if !(0..RING_COLUMNS).contains(&relative) {
        return false;
    }
    let ring = (i32::from(memory.ram(RING_COLUMN)) + relative).rem_euclid(RING_COLUMNS);
    let line = (i32::from(memory.ram(RING_ROW)) + row - ((camera_y & !0x0F) >> 4)) & 0x0F;
    let (byte, bit) = if line >= 8 { (ring * 2 + 1, line - 8) } else { (ring * 2, line) };
    #[allow(clippy::cast_sign_loss, clippy::cast_possible_truncation)] // 0..36.
    let address = BROKEN + byte as u16;
    memory.ram(address) & (1 << bit) == 0
}

/// The palette the attribute table gives screen column `column` of `row`.
fn attribute_of(memory: &DecoderMemory<'_>, row: BackgroundRow, column: i32) -> u8 {
    let tile = nametable_address(row, column);
    let coarse_y = tile >> 5 & 31;
    let x = tile & 31;
    let address = (tile & 0x2C00) | 0x03C0 | ((coarse_y >> 2) << 3) | (x >> 2);
    let shift = ((coarse_y & 2) << 1) | (x & 2);
    ((memory.nametable)(address) >> shift) & 3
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
