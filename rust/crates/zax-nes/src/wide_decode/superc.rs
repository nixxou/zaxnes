//! Super C (USA): the margins, decoded from the level's screens in PRG-ROM as the game's own
//! draw routines read them (`write_supertile_to_buffer`, fixed bank `$EB60`, and the vertical
//! draw `y_scroll_update_bg`).
//!
//! The level in play is kept in RAM by `load_level_header` (`$F19B`):
//!
//! * `$30`/`$31` point at the level's screen layout, a grid of `$89` (`LEVEL_WIDTH`) by `$88`
//!   (`LEVEL_HEIGHT`) screen numbers, row first; screen 0 is the level's empty screen;
//! * `$32`/`$33` point at the table of screens: screen `s` at the word `+ 2 s`, each screen 8 x 8
//!   super-tiles of 32 x 32 pixels, row first (one byte each);
//! * `$34`/`$35` point at the super-tiles, 16 CHR tiles each, row first; `$36`/`$37` at their
//!   palettes, one attribute byte each;
//! * all of them in the two PRG banks `level_graphic_bank_tbl` (`$FF07 + level`, low nibble `n`:
//!   banks `n` at `$8000` and `n + 1` at `$A000`) gives the level (`$50`).
//!
//! A screen is 32 tile rows of data, of which the game shows the first 30: nametable row `r`
//! holds row `r` of a screen (the game never scrolls through rows 30 and 31). The camera is
//! `$63` (`X_SCREEN`) and `$FD` (`X_SCROLL`) across; down, `$82` (`Y_SCREEN`) is the screen
//! whose rows are shown from `$FC` (`Y_SCROLL`) down, the rows above it in the nametable being
//! the next screen down's. The row the scroll's line falls in is the one the game is drawing
//! (the screen above or below as the scroll goes): both are tried against the centre.
//!
//! The decoder checks itself against the PPU (half of the centre must show the level: title,
//! menus, the screens between levels and, on a boss's screen, the boss drawn in the nametables
//! keep their margins empty) and keeps the columns the nametables still hold for their place as
//! the game drew them (a turret destroyed into its rubble).

use super::{megaman, resolve_ring, BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// The decoder: where the build keeps `level_graphic_bank_tbl` (its offset in the PRG-ROM).
pub struct SuperC {
    graphic_banks: usize,
}

/// Super C (USA) and the two World builds: the table at `$FF07`.
pub static USA: SuperC = SuperC { graphic_banks: 0x1E000 + (0xFF07 - 0xE000) };
/// Probotector II (Europe) and (World): the same tables, the fixed bank's at `$FF55`.
pub static PROBOTECTOR: SuperC = SuperC { graphic_banks: 0x1E000 + (0xFF55 - 0xE000) };
/// Super Contra (Japan): at `$FECB`.
pub static JAPAN: SuperC = SuperC { graphic_banks: 0x1E000 + (0xFECB - 0xE000) };

/// CRC-32 of Super C (USA)'s data, iNES header excluded.
pub const SOURCE_CRC: u32 = 0x305B_4E62;
/// The same tables: Super C (World) (Contra Anniversary Collection) and (Konami Collector's
/// Series), their bank 0 title graphics aside.
pub const SOURCE_CRC_WORLD: u32 = 0x6CA0_B45C;
pub const SOURCE_CRC_WORLD_KCS: u32 = 0x6960_3DB7;
/// Probotector II: Return of the Evil Forces (Europe) and (World) (its title's bytes differ).
pub const SOURCE_CRC_PROBOTECTOR: u32 = 0x37A5_EB52;
pub const SOURCE_CRC_PROBOTECTOR_WORLD: u32 = 0x54BC_F00C;
/// Super Contra (Japan).
pub const SOURCE_CRC_JAPAN: u32 = 0xB125_0D0C;

const LAYOUT: u16 = 0x0030;
const SCREENS: u16 = 0x0032;
const SUPER_TILES: u16 = 0x0034;
const PALETTES: u16 = 0x0036;
const LEVEL: u16 = 0x0050;
/// `$18`: 4 in a game; `$38`: 3 in play.
const GAME_ROUTINE: u16 = 0x0018;
const LEVEL_ROUTINE: u16 = 0x0038;
/// `$27`: the scanline IRQ's handlers, one set per split screen (`irq_handler_ptr_tbl`).
const IRQ_TYPE: u16 = 0x0027;
/// Its bosses' screens: level 1's helicopter, level 4's laser chandelier, level 3's fortress wall,
/// level 7's Temple of Terror, level 5's Krypto-Crustacean, level 2's boss, level 8's final boss,
/// level 6's miniboss and boss.
const BOSS_IRQS: [u8; 11] = [
    0x01, 0x04, 0x05, 0x07, 0x08, 0x09, 0x0A, 0x0B, 0x0C, 0x0D, 0x0F,
];
/// `$26`: the nametables' mirroring the game writes to the MMC3 (0 vertical, 1 horizontal).
const NT_MIRRORING: u16 = 0x0026;
/// `$45`: the scanline of the first IRQ of the split screen (`SCANLINE_IRQ_1`).
const SCANLINE_IRQ_1: u16 = 0x0045;
/// Level 1's helicopter's IRQ handlers (`irq_handler_01_ptr_tbl`).
const HELICOPTER_IRQ: u8 = 0x01;
/// `$61`: `SCREEN_SCROLL_TYPE`, 0 while the level scrolls across.
const SCROLL_TYPE: u16 = 0x0061;
/// `$8C`: `X_TILE_ROUTINE`, the next of the level's tile routines run at set camera places.
const X_TILE_ROUTINE: u16 = 0x008C;
/// Level 3's: 3 once its routine 2 has set the fortress wall's CHR banks, until routine 3 gives
/// the level's back.
const LEVEL_3_FIGHT_TILES: u8 = 3;
const X_SCREEN: u16 = 0x0063;
const Y_SCREEN: u16 = 0x0082;
const HEIGHT: u16 = 0x0088;
const WIDTH: u16 = 0x0089;
const Y_SCROLL: u16 = 0x00FC;
const X_SCROLL: u16 = 0x00FD;

const BANK_SIZE: usize = 0x2000;
const LEVELS: u8 = 8;

/// How many of the centre's 32 columns must show the level for a row to be decoded.
const CENTRE_MATCHES: usize = 16;

fn word(memory: &DecoderMemory<'_>, address: u16) -> usize {
    usize::from(memory.ram(address)) | (usize::from(memory.ram(address + 1)) << 8)
}

/// The level's tables as the game reads them.
struct Level<'a> {
    /// The two banks mapped at `$8000-$BFFF` while the game draws the level.
    mapped: &'a [u8],
    layout: usize,
    screens: usize,
    super_tiles: usize,
    palettes: usize,
    width: i32,
    height: i32,
}

impl Level<'_> {
    fn at(&self, address: usize) -> Option<u8> {
        self.mapped.get(address.checked_sub(0x8000)?).copied()
    }

    /// CHR tile and sub-palette of world tile column `column`, row `tile_row` of screen row
    /// `screen_y` (`tile_row` 0-29).
    fn tile_at(&self, column: i32, screen_y: i32, tile_row: i32) -> Option<(u8, u8)> {
        let screen_x = column.div_euclid(32);
        if !(0..self.width).contains(&screen_x)
            || !(0..self.height).contains(&screen_y)
            || !(0..30).contains(&tile_row)
        {
            return None;
        }
        let cell = usize::try_from(screen_y * self.width + screen_x).ok()?;
        let screen = usize::from(self.at(self.layout + cell)?);
        let entry = self.screens + 2 * screen;
        let start = usize::from(self.at(entry)?) | (usize::from(self.at(entry + 1)?) << 8);
        let x = usize::try_from(column.rem_euclid(32)).ok()?;
        let y = usize::try_from(tile_row).ok()?;
        let super_tile = usize::from(self.at(start + (y >> 2) * 8 + (x >> 2))?);
        let tile = self.at(self.super_tiles + 16 * super_tile + (y & 3) * 4 + (x & 3))?;
        let attribute = self.at(self.palettes + super_tile)?;
        let palette = (attribute >> (((y & 2) << 1) | (x & 2))) & 3;
        Some((tile, palette))
    }
}

impl MarginDecoder for SuperC {
    /// A boss's rows with empty margins: level 1's helicopter and level 2's tank are drawn in the
    /// nametables and moved by their own fine scroll, which showed a sliver of the helicopter's
    /// wrapped copy and of the tank's platform past the screen's left edge (the owner's movies
    /// mv9 and mv11).
    fn clips_empty_rows(&self) -> bool {
        true
    }

    fn decode_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool {
        // Out of play (the title, the demo, the continue screen, between levels) the margins are
        // empty: the row decoded with nothing in it, the nametables' columns not shown.
        if memory.ram(GAME_ROUTINE) != 4 || memory.ram(LEVEL_ROUTINE) != 3 {
            return true;
        }
        let level = memory.ram(LEVEL);
        if level >= LEVELS {
            return false;
        }
        let Some(&banks) = memory.prg_rom.get(self.graphic_banks + usize::from(level)) else {
            return false;
        };
        let first = usize::from(banks & 0x0F) * BANK_SIZE;
        let Some(mapped) = memory.prg_rom.get(first..first + 2 * BANK_SIZE) else {
            return false;
        };
        let level = Level {
            mapped,
            layout: word(memory, LAYOUT),
            screens: word(memory, SCREENS),
            super_tiles: word(memory, SUPER_TILES),
            palettes: word(memory, PALETTES),
            width: i32::from(memory.ram(WIDTH)),
            height: i32::from(memory.ram(HEIGHT)),
        };
        // Level 1's boss: above the scanline split the frame's own scroll moves the helicopter
        // (`X_SCROLL`/`Y_SCROLL` are its place), the floor under the split being drawn by the IRQ
        // from `$2240` with no scroll. Those rows are the helicopter's picture whatever they
        // match: its blank sky matched the empty screen above the arena and the arena's own
        // screen alike, and the margins showed the level's screen right of the arena (a block of
        // wrong tiles beside the playfield) or the nametables' pieces of the helicopter (the
        // owner's movie mv9). Their margins are empty, as the original shows nothing past the
        // screen.
        if memory.ram(IRQ_TYPE) == HELICOPTER_IRQ
            && row.line <= i32::from(memory.ram(SCANLINE_IRQ_1))
        {
            return true;
        }
        let tile_row = i32::from(row.coarse_y());
        if !(0..30).contains(&tile_row) {
            return false;
        }
        let camera = (i32::from(memory.ram(X_SCREEN)) << 8) | i32::from(memory.ram(X_SCROLL));
        let first_column = resolve_ring(row.ring_x(), 512, camera) >> 3;
        // The levels one screen across never scroll across: a row scrolled across is a boss's
        // picture moved by its own split scroll (level 2's tank and its platform, between the
        // IRQs of `irq_handler_0c_ptr_tbl`). Its brown platform matched the arena's floor on 27
        // columns once moved 40 pixels, and the floor's columns past the screen filled the right
        // margin as if the platform overflowed (the owner's movie mv11). Margins empty.
        if level.width <= 2 && (row.ring_x() & 0xFF) != (camera & 0xFF) {
            return true;
        }
        // Level 3, the one level one screen high, stops its scroll across only for its fortress
        // wall (bank 6 `level_3_run_tile_routine`, screen `$0E`: `SCREEN_SCROLL_TYPE` 1 and the
        // background's CHR banks `$12`/`$14` and palettes of the fight, the level's own given back
        // at `$0E02`, the first pixel the scroll goes on once the wall falls: `X_TILE_ROUTINE` 3
        // until then) and for its last screen. The level's other screens drawn with the fight's
        // tiles are a checker of wrong tiles (the rocks past the wall, the jungle behind it: the
        // owner's movie mv12): margins empty, as the original shows nothing past the screen.
        if level.height == 1
            && (memory.ram(SCROLL_TYPE) != 0 || memory.ram(X_TILE_ROUTINE) == LEVEL_3_FIGHT_TILES)
        {
            return true;
        }
        // The screen down: `Y_SCREEN` from the scroll's row down, the next one above it; the
        // scroll's own row is tried both ways.
        let y_screen = i32::from(memory.ram(Y_SCREEN));
        let scroll_row = i32::from(memory.ram(Y_SCROLL) >> 3);
        let candidates: &[i32] = match tile_row.cmp(&scroll_row) {
            std::cmp::Ordering::Greater => &[0],
            std::cmp::Ordering::Less => &[1],
            std::cmp::Ordering::Equal => &[0, 1],
        };
        let matching = |screen_y: i32| {
            (0..32)
                .filter(|&column| {
                    level
                        .tile_at(first_column + column, screen_y, tile_row)
                        // The tile and its colours: a blank row of another screen (the continue
                        // screen's) matches the level's empty tiles, not their palette.
                        .is_some_and(|level_tile| {
                            megaman::nametable_tile(memory, *row, column) == level_tile
                        })
                })
                .count()
        };
        let best = |offsets: &[i32]| {
            offsets
                .iter()
                .map(|&offset| (y_screen + offset, matching(y_screen + offset)))
                .filter(|&(_, count)| count >= CENTRE_MATCHES)
                .max_by_key(|&(_, count)| count)
        };
        // Below a split (level 1's boss: the helicopter's rows scrolled by `Y_SCROLL`, the floor
        // under them by the screen's own), a row that is not the expected screen's is tried as
        // the other one.
        let Some((screen_y, _)) = best(candidates).or_else(|| best(&[0, 1])) else {
            // On a boss's screen, a row that is not the level's is the boss the game draws in the
            // nametables (level 1's helicopter, moved by its split scroll): its margins empty, as
            // the original shows nothing past the screen. Handed back, the core showed the
            // captured nametables there, copies of the boss left and right (the owner's movie
            // mv5). Elsewhere (level 4's elevator, level 8's stomping ceiling) handed back.
            return BOSS_IRQS.contains(&memory.ram(IRQ_TYPE));
        };
        let tile_at = |world: i32, nametable_row: i32| {
            // Rows of the same screen as the decoded one, for the ring's check.
            level.tile_at(world, screen_y, nametable_row)
        };
        // With the horizontal mirroring (`NT_MIRRORING` 1: the climbing and overhead parts, and
        // every boss's screen that stops the scroll across) the two nametables across are one: a
        // margin column of the ring is a column of the centre, never the margin's place. Level 3's
        // fortress wall showed its cannon (drawn by the game in the nametables) again 256 pixels
        // to the left, the floor's repeated screen matching that column (the owner's movie mv12),
        // and level 1's helicopter left pieces of itself beside the playfield (mv9).
        let ring_holds_margins = memory.ram(NT_MIRRORING) == 0;
        // The levels one screen across (2, 6 and 7, two screens wide in the layout) keep in their
        // second column no screen of the level: level 2's `$0E` beside its boss is the tank's
        // moving platform, drawn by the game in the other nametable (the owner's movies mv10 and
        // mv11: the platform and the tank's top in the right margin), `$0F` beside its start,
        // level 6's `$0B` beside its boss. The camera never goes there: margins empty.
        let only_screen = (level.width <= 2).then(|| i32::from(memory.ram(X_SCREEN)));
        // A boss's screen is where the level ends, or where the scroll waits for the boss to
        // fall: the screens right of it are never shown while it stands (level 1's `$11` right of
        // the helicopter's arena, level 5's `$11` right of the Krypto-Crustacean's, a checker of
        // the wrong tiles with the fight's CHR banks). Margins empty there; the level the players
        // came through stays on the left.
        let arena_end = BOSS_IRQS
            .contains(&memory.ram(IRQ_TYPE))
            .then(|| (i32::from(memory.ram(X_SCREEN)) + 1) * 32);
        for column in columns {
            let world = first_column + column;
            if only_screen.is_some_and(|screen_x| world.div_euclid(32) != screen_x)
                || arena_end.is_some_and(|end| world >= end)
            {
                continue;
            }
            let Some(layout) = level.tile_at(world, screen_y, tile_row) else {
                continue;
            };
            // A column the nametables hold for this very place shows what the game drew there
            // (a turret destroyed); its colours are the level's.
            let (tile, palette) = if ring_holds_margins
                && megaman::column_is_current(memory, *row, column, world, &tile_at)
            {
                let (tile, _) = megaman::nametable_tile(memory, *row, column);
                (tile, layout.1)
            } else {
                layout
            };
            out.push(DecodedTile {
                column,
                tile,
                palette,
            });
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tiles_come_from_the_layout_screens_and_super_tiles() {
        let mut mapped = vec![0u8; 2 * BANK_SIZE];
        // Layout at $8000: 2 x 1 screens, numbers 0 and 1; screen 1's super-tiles at $8100.
        mapped[0] = 0;
        mapped[1] = 1;
        mapped[0x0012] = 0x00;
        mapped[0x0013] = 0x81;
        // Screen 1: super-tile row 2, column 5 is super-tile 3.
        mapped[0x0100 + 2 * 8 + 5] = 3;
        // Super-tile 3 at $9000 + 48: tiles $40 + i; its palette (at $A000 + 3) TL 0 TR 1 BL 2 BR 3.
        for (index, tile) in mapped[0x1030..0x1040].iter_mut().enumerate() {
            *tile = 0x40 + u8::try_from(index).unwrap();
        }
        mapped[0x2003] = 0b11_10_01_00;
        let level = Level {
            mapped: &mapped,
            layout: 0x8000,
            screens: 0x8010,
            super_tiles: 0x9000,
            palettes: 0xA000,
            width: 2,
            height: 1,
        };
        // Screen 1, tile column 20 (super-tile column 5), tile row 8 (super-tile row 2).
        assert_eq!(level.tile_at(32 + 20, 0, 8), Some((0x40, 0)));
        assert_eq!(level.tile_at(32 + 23, 0, 8), Some((0x43, 1)));
        assert_eq!(level.tile_at(32 + 21, 0, 11), Some((0x4D, 2)));
        assert_eq!(level.tile_at(32 + 22, 0, 10), Some((0x4A, 3)));
        assert_eq!(level.tile_at(32 + 20, 0, 30), None, "rows 30 and 31 are not shown");
        assert_eq!(level.tile_at(64, 0, 8), None, "past the level's width");
        assert_eq!(level.tile_at(-1, 0, 8), None, "left of the level");
        assert_eq!(level.tile_at(20, 1, 8), None, "below the level");
    }
}
