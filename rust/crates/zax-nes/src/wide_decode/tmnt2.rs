//! Teenage Mutant Ninja Turtles II: The Arcade Game (USA): the margins of every stage, from the
//! game's own screen layouts.
//!
//! The fixed bank's column drawer (`$DE39`-`$DF46`) reads, for the stage in `$42`:
//!
//! - the stage's screen list: the word at `$ECE8 + 2 x stage`, a 3-byte header (its last byte the
//!   number of screens) then a screen number per 256 pixels;
//! - a screen's layout: the word at `$EDD6 + 2 x screen`, 48 bytes, a 32x32 block per byte, 8 to
//!   a row, 6 rows from nametable row 6 down (the rows above are the status bar's);
//! - a block: 16 tiles, row by row, at the tile-set word `$EEBC + 4 x set` plus 16 x the block, and
//!   its attribute byte at the word `$EEBE + 4 x set` plus the block, its four 16x16 quarters
//!   as an aligned attribute byte (`$DF57`: the stage's rows are half an attribute block down, the
//!   game splits each byte across two), the set `$EEB0 + stage`;
//! - layouts and blocks in the 8 KiB PRG banks `n` and `n + 1` at `$8000`/`$A000`, `n` the low
//!   five bits of `$E1E3 + stage` (`$E1DB`).
//!
//! The camera is `$B4:$B1` (screen, pixels). The decoder reads the layout for the world column
//! under each margin column (the row's left edge on the ring of 64 columns near the camera), and
//! keeps a row only when its visible columns are the stage's (the self-check against the centre:
//! the title, the menus, the cut scenes and the bonus screens keep empty margins).

use super::{BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// The decoder of a build: the places of its tables in the fixed bank (the code that reads them
/// is the same in every build, at its own place).
pub struct Tmnt2 {
    stage_lists: u16,
    screen_layouts: u16,
    stage_sets: u16,
    sets: u16,
    stage_banks: u16,
}

/// The USA build's tables.
pub static USA: Tmnt2 = Tmnt2 {
    stage_lists: 0xECE8,
    screen_layouts: 0xEDD6,
    stage_sets: 0xEEB0,
    sets: 0xEEBC,
    stage_banks: 0xE1E3,
};

/// Europe and Australia (PAL, MMC3): the USA's tables 7 bytes on, read by the same code
/// (`$DDC6`, `$DE4E`, `$DDEA`, `$DDF0`, `$E1E4`).
pub static EUROPE: Tmnt2 = Tmnt2 {
    stage_lists: 0xECEF,
    screen_layouts: 0xEDDD,
    stage_sets: 0xEEB7,
    sets: 0xEEC3,
    stage_banks: 0xE1EA,
};

/// The Japanese original (VRC4): the tables at their own places (`$DDBC`, `$DE44`, `$DDE0`,
/// `$DDE6`, `$E1DA`); its bank numbers carry other high bits, the low five the same.
pub static JAPAN: Tmnt2 = Tmnt2 {
    stage_lists: 0xECEA,
    screen_layouts: 0xEDD8,
    stage_sets: 0xEEB2,
    sets: 0xEEBE,
    stage_banks: 0xE1E0,
};

/// CRC-32 of the USA build's data (iNES header excluded).
pub const SOURCE_CRC: u32 = 0xA921_7EA2;
/// Europe's (PAL).
pub const SOURCE_CRC_EUROPE: u32 = 0xC565_7C12;
/// Australia's (PAL, the European code but for its text).
pub const SOURCE_CRC_AUSTRALIA: u32 = 0x7BCC_AFBB;
/// The Japanese original, Teenage Mutant Ninja Turtles (VRC4).
pub const SOURCE_CRC_JAPAN: u32 = 0x4A60_1A2C;

const STAGE: u16 = 0x0042;
const CAMERA_X_HIGH: u16 = 0x00B4;
const CAMERA_X: u16 = 0x00B1;
/// Stages the tables cover.
const STAGES: u8 = 12;
/// The first nametable row of the stage (the status bar above).
const FIRST_ROW: i32 = 6;
/// The ring of two nametables side by side, in tile columns.
const RING: i32 = 64;
/// How many of a row's 32 visible columns must show the stage.
const CENTRE_MATCHES: usize = 28;

impl MarginDecoder for Tmnt2 {
    fn decode_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        let coarse_y = i32::from(row.coarse_y());
        if !(FIRST_ROW..30).contains(&coarse_y) {
            return true;
        }
        let Some(stage) = Stage::of(self, memory) else {
            return true;
        };
        let camera_x = (i32::from(memory.ram(CAMERA_X_HIGH)) << 8) | i32::from(memory.ram(CAMERA_X));
        let ring_left = i32::from(row.nametable_x()) * 32 + i32::from(row.coarse_x());
        let left = super::resolve_ring(ring_left, RING, camera_x >> 3);
        let matching = (0..32)
            .filter(|&column| {
                stage.tile(memory, left + column, coarse_y).is_some_and(|(tile, _)| {
                    (memory.nametable)(nametable_address(*row, column)) == tile
                })
            })
            .count();
        if matching < CENTRE_MATCHES {
            return true;
        }
        for column in columns {
            if let Some((tile, palette)) = stage.tile(memory, left + column, coarse_y) {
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

/// A byte of the fixed bank (`$C000`-`$FFFF`, the last 16 KiB).
fn fixed(memory: &DecoderMemory<'_>, address: u16) -> Option<u8> {
    let offset = usize::from(address.checked_sub(0xC000)?);
    let base = memory.prg_rom.len().checked_sub(0x4000)?;
    memory.prg_rom.get(base + offset).copied()
}

fn fixed_word(memory: &DecoderMemory<'_>, address: u16) -> Option<u16> {
    Some(u16::from(fixed(memory, address)?) | (u16::from(fixed(memory, address.checked_add(1)?)?) << 8))
}

/// The stage on screen: its screen list, screen count, tile set and data bank.
struct Stage {
    list: u16,
    screens: i32,
    blocks: u16,
    attributes: u16,
    bank: usize,
    layouts: u16,
}

impl Stage {
    fn of(build: &Tmnt2, memory: &DecoderMemory<'_>) -> Option<Self> {
        let stage = memory.ram(STAGE);
        if stage >= STAGES {
            return None;
        }
        let list = fixed_word(memory, build.stage_lists + u16::from(stage) * 2)?;
        let screens = i32::from(fixed(memory, list.checked_add(2)?)?);
        let set = u16::from(fixed(memory, build.stage_sets + u16::from(stage))?);
        let blocks = fixed_word(memory, build.sets + set * 4)?;
        let attributes = fixed_word(memory, build.sets + set * 4 + 2)?;
        let bank = usize::from(fixed(memory, build.stage_banks + u16::from(stage))? & 0x1F);
        Some(Self {
            list,
            screens,
            blocks,
            attributes,
            bank,
            layouts: build.screen_layouts,
        })
    }

    /// A byte of the stage's data banks at CPU `address` (`$8000`-`$BFFF`).
    fn data(&self, memory: &DecoderMemory<'_>, address: u16) -> Option<u8> {
        let offset = usize::from(address.checked_sub(0x8000)?);
        if offset >= 0x4000 {
            return None;
        }
        memory.prg_rom.get(self.bank * 0x2000 + offset).copied()
    }

    /// The tile and palette at world tile column `x`, nametable row `y` (6-29).
    fn tile(&self, memory: &DecoderMemory<'_>, x: i32, y: i32) -> Option<(u8, u8)> {
        let screen_x = x >> 5;
        if !(0..self.screens).contains(&screen_x) {
            return None;
        }
        let screen = fixed(memory, self.list.checked_add(3 + u16::try_from(screen_x).ok()?)?)?;
        let layout = fixed_word(memory, self.layouts.checked_add(u16::from(screen) * 2)?)?;
        let (column, line) = (x & 31, y - FIRST_ROW);
        let cell = u16::try_from((line >> 2) * 8 + (column >> 2)).ok()?;
        let block = u16::from(self.data(memory, layout.checked_add(cell)?)?);
        let within = u16::try_from((line & 3) * 4 + (column & 3)).ok()?;
        let tile = self.data(memory, self.blocks.checked_add(block * 16 + within)?)?;
        let attribute = self.data(memory, self.attributes.checked_add(block)?)?;
        let shift = ((line >> 1) & 1) * 4 + ((column >> 1) & 1) * 2;
        Some((tile, (attribute >> shift) & 3))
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
