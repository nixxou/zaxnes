//! The widescreen extension: a small register window a ROM unlocks to have the core capture
//! tiles beyond the 256-pixel picture (see `docs/WIDESCREEN-EXTENSION.md`).
//!
//! Real hardware has no such thing: a ROM that uses it is made for this emulator. Nothing
//! changes for a ROM that never writes the unlock sequence: the window stays transparent (the
//! bus keeps reaching the cartridge and the open bus) and every capture is the standard one.
//!
//! Registers, once unlocked (`$5000`-`$5007` read back what was written unless noted):
//!
//! | Address | Access | Meaning |
//! |---|---|---|
//! | `$5000` | W | unlock sequence `W I D E` (`$57 $49 $44 $45`); R `$57` once unlocked |
//! | `$5001` | R | version, 1 |
//! | `$5002` | R | the margin the host offers on each side, in pixels (0 = widescreen off) |
//! | `$5003` | R/W | the margin the game asks for on each side, in pixels |
//! | `$5004` | R/W | how far left of x = 0 the picture may show, in pixels |
//! | `$5005` | R/W | how far right of x = 255 the picture may show, in pixels |
//! | `$5006` | R/W | overclock: extra CPU time each frame, in scanlines, before the vblank |
//! | `$5007` | R/W | bit 0: four separate nametables (2 x 2), whatever the cartridge's mirroring; bit 5: sprite high bytes and flags kept per sprite page (`$500C`), an OAM DMA taking those of its source page; bit 4: the PRG window goes on over `$6000`-`$7FFF` (8 KiB more, for a game with nothing there); bit 6: the execution zone's code runs with the machine held (no PPU or APU time, as the overclock), until the CPU fetches an instruction outside the zone; a `$501E` write from the zone then runs the machine that many CPU cycles (the time of the game's code a hook stands in for), `$5020` adds cycles the machine stays held once the zone is left (a hook's time over the code it stands in for), and `$501F` bit 0 keeps the hold through the game's code until cleared |
//! | `$5100`-`$51FF` | W | high byte of the x of sprite `(address & $FF) / 4`, taken at the next OAM DMA; `$5101 + 4n` instead: sprite *n*'s flags (bit 0: drawn in the "asleep" tint, grey), taken the same way |
//! | `$5008` | R/W | PRG window: bit 7 on, bits 0-6 the 16 KiB PRG-ROM bank shown at `$5800`-`$5FFF` |
//! | `$5009` | R/W | PRG window: first 256-byte page of that bank it shows |
//! | `$500C` | R/W | with `$5007` bit 5: the sprite page the ROM builds (its CPU page, `$02` for `$0200`); a write clears that page's high bytes and flags, which `$5100`-`$51FF` then write |
//! | `$500B` | R/W | execution zone: bit 7 on, bit 6 its data at `$3000`-`$3FFF` (below), bits 0-5 the page of the pack's code shown at `$2800`-`$3FFF` (`$2FFF` with bit 6) |
//! | `$5200`-`$5FFF` | R/W | 3.5 KiB of RAM for the ROM's own variables and code (the CPU runs code from it); `$5800`-`$5FFF` shows PRG-ROM instead while the window is on |
//! | `$57F0`-`$57F7` | R/W | in that RAM: the camera report of a hack's smooth scrolling ([`CameraReport`]), which the core reads and clears after each frame |
//!
//! The margin in use is `min($5003, $5002)` rounded down to a multiple of 8. `$5004` and
//! `$5005` are read each time a band of tiles is captured, so a game can hide the sides behind
//! a status bar or past the end of a level by writing them mid-frame.
//!
//! The execution zone (`$500B`) shows a hack pack's code to the CPU's instruction fetches only
//! in `$2000`-`$3FFF` (the PPU's register mirrors, where no game runs code): `$2000`-`$27FF` its
//! first 2 KiB, always, `$2800`-`$3FFF` the 6 KiB of page `n` (`$800 + n * $1800` on). Every data
//! read and write there still reaches the PPU, those of the hack's own code too, unless the zone
//! holds its data (`$500B` bit 6): then the data accesses at `$3000`-`$3FFF` made by an
//! instruction fetched from the zone reach the extension's registers and RAM (`$3xxx` standing for
//! `$5xxx`), the page's code stops at `$2FFF`, and `$5000`-`$5FFF` is left to the cartridge (MMC5,
//! Namco 163). The game's own accesses, from its ROM, still reach the PPU: it sees no change.
//!
//! The overclock (`$5006`) holds the PPU and the APU still for that many
//! scanlines' worth of CPU cycles when the picture is done (line 240), so the game's frame
//! logic gets more time before the NMI while the picture and the sound stay as they were.

use crate::state::{InvalidState, StateReader, StateWriter};

/// The unlock sequence written to `$5000`.
const UNLOCK: [u8; 4] = *b"WIDE";

/// First address of the register window.
pub const FIRST_REGISTER: u16 = 0x5000;

/// Last address of the register window.
pub const LAST_REGISTER: u16 = 0x5FFF;

/// `$5007` bit 5: sprite high bytes and flags kept per sprite page (`$500C`).
const PAGED_SPRITES: u8 = 0x20;

/// The sprite high bytes and flags of each of the eight CPU pages a ROM may build sprites in
/// (`$5007` bit 5 with `$500C`). Boxed and allocated on first use: see
/// Lot WIDE-PARITY: the terrain port of [`WideExtension::terrain`]. A ROM writes a world
/// column to `$500D` (low byte) then `$500E` (high byte, which asks); the bus answers at once
/// from the margin decoder ([`WideExtension::terrain_request`], [`WideExtension::answer_terrain`]):
/// `$500F` reads 1 when the terrain is known, `$5010`-`$501C` its 13 metatiles.
#[derive(Clone)]
pub struct TerrainPort {
    decoder: &'static dyn crate::wide_decode::MarginDecoder,
    column_low: u8,
    column: u16,
    asked: bool,
    known: bool,
    metatiles: [u8; 13],
}

impl TerrainPort {
    fn new(decoder: &'static dyn crate::wide_decode::MarginDecoder) -> Self {
        Self {
            decoder,
            column_low: 0,
            column: 0,
            asked: false,
            known: false,
            metatiles: [0; 13],
        }
    }
}

impl std::fmt::Debug for TerrainPort {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("TerrainPort")
            .field("column", &self.column)
            .field("known", &self.known)
            .field("metatiles", &self.metatiles)
            .finish_non_exhaustive()
    }
}

impl PartialEq for TerrainPort {
    fn eq(&self, other: &Self) -> bool {
        self.column == other.column
            && self.known == other.known
            && self.metatiles == other.metatiles
    }
}

impl Eq for TerrainPort {}

/// [`WideExtension::paged`].
#[derive(Debug, Clone, PartialEq, Eq)]
struct PagedSprites {
    high: [[u8; 64]; 8],
    flags: [[u8; 64]; 8],
}

impl PagedSprites {
    fn new() -> Box<Self> {
        Box::new(Self {
            high: [[0; 64]; 8],
            flags: [[0; 64]; 8],
        })
    }
}

/// First address of the RAM of the window.
const FIRST_RAM: u16 = 0x5200;

/// Bytes of RAM in the window.
pub(crate) const RAM_SIZE: usize = 0x0E00;

/// CPU cycles one overclock scanline stands for: 341 dots at three dots per cycle, rounded up.
const CYCLES_PER_SCANLINE: u32 = 114;

/// `$5007` bit 6: the code of the execution zone runs with the machine held, as the overclock
/// holds it: a hack's hooks take none of the game's frame time (lot WIDE-AG, TMNT).
const ZONE_TIMELESS: u8 = 0x40;
/// `$5021` (read by the zone's instructions): the machine's CPU cycle count, low byte, the held
/// cycles not counted; its high byte is latched for `$5022`. A pack measures with it the game
/// code it runs for objects the original does not have, and owes that time back (`$5020`).
pub const CLOCK_LOW: u16 = 0x5021;
const CLOCK_HIGH: u16 = 0x5022;

/// [`WideExtension::stall`] while a zone instruction runs held (`$5007` bit 6): no count, the
/// first instruction fetched outside the zone gives the overclock left back.
const HOLD: u32 = u32::MAX;

/// What one CPU cycle is to the machine, as [`WideExtension::take_stall`] tells it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StallCycle {
    /// The machine runs.
    Run,
    /// An overclock cycle: the PPU and the APU still, the board's clocks running (MMC1 tells
    /// consecutive writes apart by their cycle, an IRQ counter of CPU cycles counts on).
    Overclock,
    /// A cycle of a zone hold (`$5007` bit 6, `$501F`) or of the debt it left (`$5020`): no time
    /// for the machine at all, the board's own clocks included.
    Timeless,
}

/// The execution zone: `$2000`-`$27FF` shows the code's first bytes, always; `$2800`-`$3FFF` a
/// page of it.
const ZONE_FIRST: u16 = 0x2000;
const ZONE_PAGED: u16 = 0x2800;
const ZONE_LAST: u16 = 0x3FFF;
/// `$500B`: the zone on (bit 7), its data at `$3000`-`$3FFF` (bit 6), the page (bits 0-5).
const ZONE_ON: u8 = 0x80;
const ZONE_DATA: u8 = 0x40;
const ZONE_PAGE: u8 = 0x3F;
/// Where the zone's data starts, when it holds its data.
const ZONE_DATA_FIRST: u16 = 0x3000;
/// Bytes of the code a page of the zone shows.
const ZONE_PAGE_SIZE: usize = 0x1800;

/// Version the ROM reads at `$5001`.
const VERSION: u8 = 1;

/// The widest margin, in pixels on each side, the core will ever capture: 64 tile columns, a
/// 1280 x 240 picture. Past 128 pixels only a margin decoder ([`crate::wide_decode`]) has
/// anything to show: the nametables wrap there.
pub const MAX_MARGIN: i32 = 512;

/// The widest margin the nametables can show: past it they wrap.
const NAMETABLE_MARGIN: i32 = 128;

/// The second sprite page in the extension's RAM (`$5007` bit 2), and the high bytes of its
/// sprites' x (sprite n at `EXTRA_HIGH + 4n`; its flags at `EXTRA_HIGH + 4n + 1`, bit 0 the "asleep"
/// tint, as `$5101 + 4n` for the console's page, bit 1 its own CHR bank; that bank, a number of
/// 1 KiB of the cartridge's CHR, at `EXTRA_HIGH + 4n + 2` (low) and `+ 3` (high)).
const EXTRA_OAM: u16 = 0x5300;

/// Bit 1 of a second-page sprite's flags: its patterns come from its own 1 KiB CHR bank
/// (`EXTRA_HIGH + 4n + 2`, `+ 3`), read straight from the cartridge's CHR-ROM (its CHR-RAM on a
/// board without ROM), whatever banks the game's mapper shows (lot WAG-CORECHR).
const EXTRA_OWN_BANK: u8 = 0x02;

/// Bytes of the second page's block in a state ([`WideExtension::save_state`]): the 64 sprites,
/// their high bytes, their flags and their own banks (two bytes each).
pub(crate) const EXTRA_PAGE_STATE_SIZE: usize = 256 + 64 + 64 + 128;

/// The camera report of a hack's smooth scrolling, in the window's RAM: a status byte the code
/// writes last, then the camera across, down and the playfield's bottom ([`CameraReport`]).
const CAMERA_REPORT: u16 = 0x57F0;
const REPORT_X: u8 = 0x01;
const REPORT_X_FRACTION: u8 = 0x02;
const REPORT_Y: u8 = 0x04;
const REPORT_Y_FRACTION: u8 = 0x08;
const REPORT_END: u8 = 0x10;
const REPORT_X_WHOLE: u8 = 0x20;

/// What a hack's code reported of the game's camera in the frame just run, for the smooth
/// scrolling: how the game keeps it is the hack's business (one variable, several modes, a
/// camera worked out), the core only reads what it was told. Each part is optional; a frame
/// without a report (status 0) has no smooth scrolling, but a frame or two the game runs late.
///
/// | Address | Contents |
/// |---|---|
/// | `$57F0` | status, written last: bit 0 the camera across, bit 1 its fraction, bit 2 the camera down, bit 3 its fraction, bit 4 the playfield's bottom, bit 5 the camera across is where the picture is to be seen, whole pixels included (below) |
/// | `$57F1`-`$57F2` | the camera across, in pixels (low, high) |
/// | `$57F3` | its fraction of a pixel, in 256ths |
/// | `$57F4`-`$57F5` | the camera down, in pixels (low, high) |
/// | `$57F6` | its fraction of a pixel, in 256ths |
/// | `$57F7` | the first screen line under the scrolled playfield (a status bar's top); without it, the core finds it from the rows the PPU drew |
///
/// The camera is the one of the picture the next frame shows (written during the game's logic,
/// after it moved the camera and before the frame is drawn).
///
/// With bit 5 the camera across is the place the hack wants the picture seen at, which may be a
/// few whole pixels from the scroll the PPU draws it with: a game that scrolls in steps of several
/// pixels a few frames apart (Ghosts'n Goblins, 3 pixels every third frame) reports a camera
/// moving a little every frame, and the picture is shifted by the whole difference (held to 8
/// pixels), not by the fraction alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CameraReport {
    /// The camera across, in pixels, and its fraction (0 when not reported).
    pub x: Option<(i32, u8)>,
    /// The camera down, in pixels, and its fraction.
    pub y: Option<(i32, u8)>,
    /// The first screen line under the scrolled playfield.
    pub end: Option<i16>,
    /// The camera across is where the picture is to be seen, whole pixels included (bit 5).
    pub x_whole: bool,
}
const EXTRA_HIGH: u16 = 0x5400;

/// The widest margin a ROM can ask for or be told of through its 8-bit registers.
const MAX_ROM_MARGIN: i32 = 248;

/// The tallest margin, in pixels above and below, the core will ever capture: 30 tile rows. Only
/// a margin decoder fills it, from rows past the ones the PPU drew.
pub const MAX_VERTICAL_MARGIN: i32 = 240;

/// Extra background rows above and below at the tallest margin.
pub const MAX_EXTRA_ROWS: i32 = MAX_VERTICAL_MARGIN / 8;

/// Extra background columns on each side at the widest margin.
pub const MAX_EXTRA_COLUMNS: i32 = MAX_MARGIN / 8;

/// State of the widescreen extension.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WideExtension {
    /// Margin the host offers on each side, in pixels, a multiple of 8 (0 = off).
    host_margin: i32,
    /// Margin the host offers above and below, in pixels, a multiple of 8 (0 = off).
    host_vertical_margin: i32,
    /// The options of the ROM's built-in patch the player turned on (`$500A`).
    host_options: u16,
    /// How many bytes of [`UNLOCK`] have been written in a row.
    unlock_progress: u8,
    unlocked: bool,
    requested_margin: u8,
    left_extent: u8,
    right_extent: u8,
    /// Sprite x high bytes written since the last OAM DMA.
    pending_high: [u8; 64],
    /// Sprite x high bytes of the sprites now in OAM.
    active_high: [u8; 64],
    /// Sprite flags (`$5101 + 4n`) written since the last OAM DMA, and those of the sprites now
    /// in OAM. Not saved: a display aid the ROM writes again each frame.
    pending_flags: [u8; 64],
    active_flags: [u8; 64],
    /// With `$5007` bit 5: the high bytes and flags of each sprite page (CPU page & 7), which an
    /// OAM DMA takes from its source page. Not saved: the ROM writes them again as it builds
    /// each page.
    ///
    /// **Behind a `Box`, and allocated only by a ROM that asks for paged sprites** (lot
    /// KIRBY-MERGE step 4). The two tables are 1 KiB together, and `WideExtension` lives *inside*
    /// `Ppu2C02`, which is the struct the hottest loop of the program works on: a kilobyte of
    /// state that only Kirby's pack ever touches has no business sitting in it for every game.
    /// `None` reads as all zeros, which is what the tables hold until a `$500C` write.
    paged: Option<Box<PagedSprites>>,
    /// Lot WIDE-PARITY: the terrain port (`$500D`-`$501C`), set up only for a game whose margin
    /// decoder knows its terrain ([`WideExtension::set_terrain_decoder`]); behind a `Box` for the
    /// same reason as `paged`. Not saved: a ROM reads the answer right after its request, within
    /// the frame.
    terrain: Option<Box<TerrainPort>>,
    /// The page the ROM is building (`$500C`).
    built_page: u8,
    /// The second sprite page (`$5007` bit 2) latched at the last OAM DMA: 64 sprites in OAM
    /// format, then the high bytes of their x. Not saved: the next DMA latches it again.
    extra_oam: [u8; 256],
    extra_high: [u8; 64],
    extra_flags: [u8; 64],
    /// The second page's sprites whose flags had [`EXTRA_OWN_BANK`] at the last OAM DMA, one bit
    /// each (bit n sprite n): 0 for every pack that does not ask, and the capture's only test.
    extra_own: u64,
    /// Their 1 KiB CHR banks, latched with them (0 for the other sprites), and how far the
    /// PPU's pass has given them their patterns. **Behind a `Box`, and allocated only once a pack
    /// asks for an own bank**: `WideExtension` lives inside the PPU, as `paged` says. `None`
    /// reads as all zeros.
    extra_banks: Option<Box<OwnBanks>>,
    /// RAM at `$5200`-`$5FFF`.
    scratch: Vec<u8>,
    /// Overclock register: extra scanlines of CPU time per frame.
    overclock: u8,
    /// Layout register: bit 0 asks for four separate nametables.
    layout: u8,
    /// Whether a margin decoder fills the margins: the host's margin then applies whatever
    /// the ROM asked. Set by the core, not saved.
    decoded: bool,
    /// PRG window: bit 7 on, bits 0-6 the 16 KiB bank.
    window_bank: u8,
    /// PRG window: first page of the bank.
    window_page: u8,
    /// Execution zone: bit 7 on, bits 0-6 the page shown at `$2800`-`$3FFF`.
    zone: u8,
    /// The code of the hack pack that runs, which the PRG window shows instead of PRG-ROM
    /// (empty: PRG-ROM). Not part of a state: the pack gives it again on a load or a restore.
    code: Vec<u8>,
    /// CPU cycles of the current overclock still to run with the machine held; [`HOLD`] while
    /// the zone's code runs held.
    stall: u32,
    /// The overclock left when the zone's code took the machine (`HOLD`): given back after it.
    /// Not part of a state (a state is made between frames, never in a hold).
    held_stall: u32,
    /// `$501F` bit 0: the hold goes on through the game's code too, until cleared (a hack running
    /// the game's routines for objects the original game does not have).
    explicit_hold: bool,
    /// `$5022` as the last `$5021` read latched it (saved with the hold's block when not 0).
    clock_high: u8,
    /// `$5020`: CPU cycles the machine stays held for once the zone's code is left (the game's
    /// time a hook took over and above the code it stands in for).
    debt: u32,
    /// The debt's cycles still to run, the first ones of the stall after the hold: zone time, no
    /// time for the board's clocks either ([`StallCycle::Timeless`]). Saved with the hold's block.
    debt_run: u32,
    /// Where the timeless zone lets the CPU take an interrupt ([`ZonePoll`] bits): the charges
    /// stand for the game's instructions, so an NMI or an IRQ is polled where those would poll
    /// it. Saved with the hold's block when not 0.
    zone_poll: u8,
}

/// The second page's own CHR banks (lot WAG-CORECHR), see [`WideExtension::extra_sprite_bank`].
#[derive(Debug, Clone, PartialEq, Eq)]
struct OwnBanks {
    /// Each sprite's bank, 0 for a sprite without its own.
    banks: [u16; 64],
    /// The PPU's frame (its `vram_clock`) and the number of its records the own-bank pass has
    /// done (`Ppu2C02::apply_own_banks`). Not saved: a state is made between frames.
    done: (u32, usize),
}

impl OwnBanks {
    const fn new() -> Self {
        Self {
            banks: [0; 64],
            done: (0, 0),
        }
    }
}

/// Bits of [`WideExtension::zone_poll`].
struct ZonePoll;

impl ZonePoll {
    /// A charge that ends a game instruction (`$501E`, `$5023`) ran since the hold began, and no
    /// charge of an instruction with more to come (`$5024`) since: the CPU is at that
    /// instruction's end, an interrupt may be taken.
    const BOUNDARY: u8 = 0x01;
    /// With [`Self::BOUNDARY`]: /IRQ was asserted at that instruction's second-to-last cycle,
    /// the cycle the 6502 polls on.
    const IRQ: u8 = 0x02;
    /// /IRQ asserted after the game cycle before the last one the zone has seen (charged, or the
    /// last of the game's code before the hold), and after the last one.
    const PREVIOUS: u8 = 0x04;
    const CURRENT: u8 = 0x08;
    /// The game's instruction that entered the zone (the patch's `JMP`/`JSR`) had its IRQ poll
    /// set at its end: kept, deferred, for a charge of 0 cycles (an instruction that ended with
    /// the entry's own cycles).
    const ENTRY_IRQ: u8 = 0x10;
    /// The game's code came back into the zone by an `RTS` or an `RTI`: that boundary is the
    /// original game's, its poll stands.
    const RETURN: u8 = 0x20;
}

impl Default for WideExtension {
    fn default() -> Self {
        Self::new()
    }
}

impl WideExtension {
    /// The extension of a core with widescreen off.
    #[must_use]
    pub fn new() -> Self {
        Self {
            host_margin: 0,
            host_vertical_margin: 0,
            host_options: 0,
            unlock_progress: 0,
            unlocked: false,
            requested_margin: 0,
            left_extent: 0xFF,
            right_extent: 0xFF,
            pending_high: [0; 64],
            active_high: [0; 64],
            pending_flags: [0; 64],
            active_flags: [0; 64],
            paged: None,
            terrain: None,
            built_page: 0,
            extra_oam: [0xFF; 256],
            extra_high: [0; 64],
            extra_flags: [0; 64],
            extra_own: 0,
            extra_banks: None,
            scratch: vec![0; RAM_SIZE],
            overclock: 0,
            layout: 0,
            decoded: false,
            window_bank: 0,
            window_page: 0,
            zone: 0,
            code: Vec::new(),
            stall: 0,
            held_stall: 0,
            explicit_hold: false,
            clock_high: 0,
            debt: 0,
            debt_run: 0,
            zone_poll: 0,
        }
    }

    /// Sets the margin the host offers on each side, in pixels; rounded down to a multiple of 8
    /// and capped at [`MAX_MARGIN`]. It survives resets and state loads: it is a host setting.
    pub fn set_host_margin(&mut self, pixels: i32) {
        self.host_margin = (pixels.clamp(0, MAX_MARGIN) / 8) * 8;
    }

    /// Sets the margin the host offers above and below, in pixels: rounded down to a multiple of
    /// 8 and capped at [`MAX_VERTICAL_MARGIN`]. Only a margin decoder fills it.
    pub fn set_host_vertical_margin(&mut self, pixels: i32) {
        self.host_vertical_margin = (pixels.clamp(0, MAX_VERTICAL_MARGIN) / 8) * 8;
    }

    /// The margin captured above and below, in pixels: the host's when a margin decoder fills
    /// the margins, otherwise 0.
    #[must_use]
    pub const fn vertical_margin(&self) -> i32 {
        if self.decoded {
            self.host_vertical_margin
        } else {
            0
        }
    }

    /// Sets the options of the ROM's built-in patch the player turned on, which the ROM reads at
    /// `$500A` (bits 0-7) and `$501D` (bits 8-15), one bit each (see `builtin_patches::HackOption`).
    pub fn set_host_options(&mut self, options: u16) {
        self.host_options = options;
    }

    /// The host options the pack was given ([`Self::set_host_options`]).
    #[must_use]
    pub const fn host_options(&self) -> u16 {
        self.host_options
    }

    /// Tells the extension a margin decoder fills the margins of this game.
    pub fn set_decoded(&mut self, decoded: bool) {
        self.decoded = decoded;
    }

    /// The margin the host offers on each side, in pixels.
    #[must_use]
    pub const fn host_margin(&self) -> i32 {
        self.host_margin
    }

    /// Whether the ROM wrote the unlock sequence since the last reset.
    #[must_use]
    pub const fn unlocked(&self) -> bool {
        self.unlocked
    }

    /// The margin the ROM asked for at `$5003`, 0 until it asks.
    #[must_use]
    pub const fn requested_margin(&self) -> u8 {
        self.requested_margin
    }

    /// Asks for `pixels` of margin as a `$5003` write of the ROM would, once unlocked: the
    /// host's ask for a hack that asks only at reset, restored from a state made before it did.
    pub fn request_margin(&mut self, pixels: u8) {
        if self.unlocked {
            self.requested_margin = pixels;
        }
    }

    /// The margin captured on each side, in pixels: the host's when a margin decoder fills the
    /// margins, otherwise [`WideExtension::rom_margin`].
    #[must_use]
    pub fn margin(&self) -> i32 {
        if self.decoded {
            return self.host_margin.max(self.rom_margin());
        }
        self.rom_margin()
    }

    /// The margin the nametables and sprites may show on each side, in pixels: 0 unless the
    /// ROM unlocked the window and asked for one and the host offers one, at most the 128 the
    /// nametables hold.
    #[must_use]
    pub fn rom_margin(&self) -> i32 {
        if !self.unlocked {
            return 0;
        }

        (i32::from(self.requested_margin)
            .min(self.host_margin)
            .min(NAMETABLE_MARGIN)
            / 8)
            * 8
    }

    /// The range of screen x a tile may start at and still show: `[low, high)`, `low` being the
    /// leftmost pixel and `high` one past the rightmost, both in the standard frame of
    /// reference (0 = left edge of the 256-pixel picture).
    #[must_use]
    pub fn visible_range(&self) -> (i32, i32) {
        let margin = self.rom_margin();
        (
            -margin.min(i32::from(self.left_extent)),
            256 + margin.min(i32::from(self.right_extent)),
        )
    }

    /// The range of screen x a sprite may start at and still show: [`WideExtension::visible_range`],
    /// or, when the ROM asked for sprites free of the background extents (`$5007` bit 1: a margin
    /// decoder draws the background), the margin the ROM asked for, up to 248.
    #[must_use]
    pub fn sprite_range(&self) -> (i32, i32) {
        if self.unlocked && self.layout & 2 != 0 {
            // Sprites are not read from the nametables: up to what the ROM can ask for.
            let margin = (i32::from(self.requested_margin)
                .min(self.host_margin)
                .min(MAX_ROM_MARGIN)
                / 8)
                * 8;
            return (-margin, 256 + margin);
        }
        self.visible_range()
    }

    /// Whether OAM sprite `sprite` (0..64) is drawn in the "asleep" tint (`$5101 + 4n` bit 0):
    /// an enemy a hack keeps waiting in a margin, shown apart from the ones that play.
    #[must_use]
    pub fn sprite_tinted(&self, sprite: usize) -> bool {
        self.rom_margin() > 0
            && self
                .active_flags
                .get(sprite)
                .is_some_and(|flags| flags & 1 != 0)
    }

    /// The screen x of OAM sprite `sprite` (0..64) whose OAM x byte is `low`.
    #[must_use]
    pub fn sprite_x(&self, sprite: usize, low: u8) -> i32 {
        let high = if self.rom_margin() > 0 {
            self.active_high.get(sprite).copied().unwrap_or(0)
        } else {
            0
        };
        i32::from(i16::from_le_bytes([low, high]))
    }

    /// Unlocked with the execution zone on, page 0, as a built-in patch whose code runs there
    /// asks at power-on and reset; with its data at `$3000`-`$3FFF` too when `data` (bit 6).
    pub fn boot_zone(&mut self, data: bool) {
        self.unlocked = true;
        self.zone = ZONE_ON | if data { ZONE_DATA } else { 0 };
    }

    /// Whether the execution zone holds the extension's registers and RAM at `$3000`-`$3FFF`
    /// for the zone's own instructions (`$500B` bit 6): `$5000`-`$5FFF` is then the cartridge's
    /// alone (MMC5, Namco 163), and the zone's code stops at `$2FFF`.
    #[must_use]
    pub const fn zone_data(&self) -> bool {
        self.unlocked && self.zone & (ZONE_ON | ZONE_DATA) == ZONE_ON | ZONE_DATA
    }

    /// The offset in the hack pack's code an instruction fetch of `address` reads in the
    /// execution zone, or `None` when the zone is off, there is no code, or `address` is
    /// outside it. The offset may be past the end of the code: the caller reads `$FF` there.
    ///
    /// **`#[inline(always)]`, and it has to stay.** `NesBus::read_code` calls this on **every
    /// instruction fetch**, before anything can tell whether the zone is on, so a `callq` here
    /// is a `callq` per fetch for every game whether or not it runs a pack's code. Lot MF-5b
    /// folded `Cpu6502::execute_without_operand` into `Cpu6502::step` and the cost model then
    /// stopped pasting this function at **fifteen** of its sites: out of line it costs Zelda II
    /// with its 3D pack **+16 642 696 instructions over 600 frames** against the 5 M of it that
    /// left `step`, `ppu_vbl_nmi` 9 922 675 over 300 with no pack at all, and Super Mario Bros.
    /// 40 M once `execute_without_operand` is pinned as well.
    ///
    /// Two cheaper-looking shapes were measured and are worse, so that nobody builds them again
    /// (`docs/progress/MF-5b-fix.md`, step 3): a `zone_on()` guard inlined in front of an
    /// out-of-line `zone_offset` (variant 11, +0.14 % to +0.32 % on five ROMs of PR-1's set, the
    /// guard's three loads landing on every fetch), and the same guard in front of the pinned
    /// form (variant 9, worse still). Splitting the guard chain into three early returns
    /// (variant 12) is a wash: within 0.01 % of this on every ROM of both sets.
    #[must_use]
    #[allow(clippy::inline_always)] // Measured: MF-5b-fix step 3, +16.6 M on Zelda II's pack.
    #[inline(always)]
    pub fn zone_offset(&self, address: u16) -> Option<usize> {
        if !(ZONE_FIRST..=ZONE_LAST).contains(&address)
            || !self.unlocked
            || self.zone & ZONE_ON == 0
            || self.code.is_empty()
            || (self.zone_data() && address >= ZONE_DATA_FIRST)
        {
            return None;
        }
        if address < ZONE_PAGED {
            return Some(usize::from(address - ZONE_FIRST));
        }
        Some(
            usize::from(ZONE_PAGED - ZONE_FIRST)
                + (usize::from(self.zone & ZONE_PAGE) * ZONE_PAGE_SIZE)
                + usize::from(address - ZONE_PAGED),
        )
    }

    /// Unlocked with the PRG window open on `window_bank` (bit 7 set), `window_page`, as a
    /// built-in patch with a boot window asks at power-on and reset.
    pub fn boot(&mut self, window_bank: u8, window_page: u8, over_prg_ram: bool) {
        self.unlocked = true;
        self.window_bank = window_bank;
        self.window_page = window_page;
        // The whole window, $6000-$7FFF included, for a ROM with no room for anything there;
        // up to $5FFF only for one with PRG-RAM there.
        if over_prg_ram {
            self.layout |= 0x10;
        }
    }

    /// Puts the registers back to their power-on values; the host margin is kept.
    pub fn reset(&mut self) {
        *self = Self {
            host_margin: self.host_margin,
            host_vertical_margin: self.host_vertical_margin,
            host_options: self.host_options,
            decoded: self.decoded,
            code: std::mem::take(&mut self.code),
            terrain: self
                .terrain
                .take()
                .map(|port| Box::new(TerrainPort::new(port.decoder))),
            ..Self::new()
        };
    }

    /// Lot WIDE-PARITY: sets up the terrain port for `decoder` when it knows its game's terrain
    /// ([`crate::wide_decode::MarginDecoder::provides_terrain`]), takes it away otherwise.
    pub fn set_terrain_decoder(
        &mut self,
        decoder: Option<&'static dyn crate::wide_decode::MarginDecoder>,
    ) {
        self.terrain = decoder
            .filter(|decoder| decoder.provides_terrain())
            .map(|decoder| Box::new(TerrainPort::new(decoder)));
    }

    /// The decoder and world column of a terrain request the ROM just made (a `$500E` write),
    /// once: the bus answers it with [`WideExtension::answer_terrain`].
    pub fn terrain_request(
        &mut self,
    ) -> Option<(&'static dyn crate::wide_decode::MarginDecoder, u16)> {
        let port = self.terrain.as_mut()?;
        if !std::mem::take(&mut port.asked) {
            return None;
        }
        Some((port.decoder, port.column))
    }

    /// The answer to the last terrain request: the column's metatiles, `None` when unknown.
    pub fn answer_terrain(&mut self, metatiles: Option<[u8; 13]>) {
        if let Some(port) = self.terrain.as_mut() {
            port.known = metatiles.is_some();
            port.metatiles = metatiles.unwrap_or([0; 13]);
        }
    }

    /// Whether `address` is in the register window.
    #[must_use]
    pub const fn claims(address: u16) -> bool {
        address >= FIRST_REGISTER && address <= LAST_REGISTER
    }

    /// The value a CPU read of `address` returns, or `None` when the window does not drive the
    /// bus there (still locked, or an address without a readable register).
    #[must_use]
    pub fn read(&self, address: u16) -> Option<u8> {
        if !self.unlocked {
            return None;
        }

        match address {
            0x5000 => Some(UNLOCK[0]),
            0x5001 => Some(VERSION),
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // 0..=128.
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            // 0..=248.
            0x5002 => Some(self.host_margin.min(MAX_ROM_MARGIN) as u8),
            0x5003 => Some(self.requested_margin),
            0x5004 => Some(self.left_extent),
            0x5005 => Some(self.right_extent),
            0x5006 => Some(self.overclock),
            0x5007 => Some(self.layout),
            0x5008 => Some(self.window_bank),
            0x5009 => Some(self.window_page),
            0x500A => Some(self.host_options.to_le_bytes()[0]),
            0x500B => Some(self.zone),
            0x500C => Some(self.built_page),
            0x500F => self.terrain.as_ref().map(|port| u8::from(port.known)),
            0x5010..=0x501C => self
                .terrain
                .as_ref()
                .map(|port| port.metatiles[usize::from(address - 0x5010)]),
            0x501D => Some(self.host_options.to_le_bytes()[1]),
            CLOCK_HIGH => Some(self.clock_high),
            FIRST_RAM..=LAST_REGISTER => {
                self.scratch.get(usize::from(address - FIRST_RAM)).copied()
            }
            _ => None,
        }
    }

    /// Takes a CPU write of `address`. The write still reaches the cartridge: the window only
    /// listens.
    pub fn write(&mut self, address: u16, value: u8) {
        if address == 0x5000 {
            self.advance_unlock(value);
            return;
        }

        if !self.unlocked {
            return;
        }

        match address {
            0x5003 => self.requested_margin = value,
            0x5004 => self.left_extent = value,
            0x5005 => self.right_extent = value,
            0x5006 => self.overclock = value,
            0x5007 => self.layout = value,
            0x5008 => self.window_bank = value,
            0x5009 => self.window_page = value,
            0x500B => self.zone = value,
            0x501F => {
                self.explicit_hold = value & 1 != 0;
                if self.explicit_hold {
                    self.hold_for_zone();
                }
            }
            // Owed only by the zone's code under its hold (the machine still): with no hold on,
            // nothing would pay it back, so it is ignored.
            0x5020 if self.stall == HOLD && !self.explicit_hold => {
                self.debt = self.debt.saturating_add(u32::from(value));
            }
            0x500D => {
                if let Some(port) = self.terrain.as_mut() {
                    port.column_low = value;
                }
            }
            0x500E => {
                if let Some(port) = self.terrain.as_mut() {
                    port.column = u16::from_le_bytes([port.column_low, value]);
                    port.asked = true;
                }
            }
            0x500C => {
                self.built_page = value;
                let page = usize::from(value & 7);
                let paged = self.paged.get_or_insert_with(PagedSprites::new);
                paged.high[page] = [0; 64];
                paged.flags[page] = [0; 64];
            }
            0x5100..=0x51FF if self.layout & PAGED_SPRITES != 0 => {
                let page = usize::from(self.built_page & 7);
                let sprite = usize::from(address & 0xFF) / 4;
                let paged = self.paged.get_or_insert_with(PagedSprites::new);
                if address & 3 == 1 {
                    paged.flags[page][sprite] = value;
                } else {
                    paged.high[page][sprite] = value;
                }
            }
            0x5100..=0x51FF if address & 3 == 1 => {
                self.pending_flags[usize::from(address & 0xFF) / 4] = value;
            }
            0x5100..=0x51FF => {
                self.pending_high[usize::from(address & 0xFF) / 4] = value;
            }
            FIRST_RAM..=LAST_REGISTER => {
                if let Some(byte) = self.scratch.get_mut(usize::from(address - FIRST_RAM)) {
                    *byte = value;
                }
            }
            _ => {}
        }
    }

    fn advance_unlock(&mut self, value: u8) {
        let progress = usize::from(self.unlock_progress);
        if value == UNLOCK[progress] {
            self.unlock_progress += 1;
            if usize::from(self.unlock_progress) == UNLOCK.len() {
                self.unlocked = true;
                self.unlock_progress = 0;
            }
        } else {
            self.unlock_progress = u8::from(value == UNLOCK[0]);
        }
    }

    /// The camera report of the frame just run, if a hack's code wrote one: read and cleared,
    /// so that a frame without a report has none.
    pub fn take_camera_report(&mut self) -> Option<CameraReport> {
        let base = usize::from(CAMERA_REPORT - FIRST_RAM);
        let report = self.scratch.get_mut(base..base + 8)?;
        let status = report[0];
        if status == 0 {
            return None;
        }
        report[0] = 0;
        let coordinate = |given: u8, fraction: u8, low: usize| {
            (status & given != 0).then(|| {
                let pixels = i32::from(u16::from_le_bytes([report[low], report[low + 1]]));
                let part = if status & fraction != 0 {
                    report[low + 2]
                } else {
                    0
                };
                (pixels, part)
            })
        };
        Some(CameraReport {
            x: coordinate(REPORT_X, REPORT_X_FRACTION, 1),
            y: coordinate(REPORT_Y, REPORT_Y_FRACTION, 4),
            end: (status & REPORT_END != 0).then(|| i16::from(report[7])),
            x_whole: status & REPORT_X_WHOLE != 0,
        })
    }

    /// An OAM DMA just copied a new sprite page, from CPU page `page`: the high bytes written
    /// for it become the ones in use.
    pub fn latch_sprites(&mut self, page: u8) {
        if !self.unlocked {
            return;
        }

        if self.layout & PAGED_SPRITES != 0 {
            // Each page keeps its own, whatever page the game builds meanwhile. No table yet
            // means the ROM has written none of it, which reads as zeros.
            let page = usize::from(page & 7);
            (self.active_high, self.active_flags) =
                self.paged.as_ref().map_or(([0; 64], [0; 64]), |paged| {
                    (paged.high[page], paged.flags[page])
                });
        } else {
            self.latch_pending();
        }
        self.latch_extra_page();
    }

    /// Without `$5007` bit 5: the high bytes written since the last DMA become the ones in use,
    /// and the next page starts from zero.
    fn latch_pending(&mut self) {
        self.active_high = self.pending_high;
        self.active_flags = self.pending_flags;
        // Bit 3: the ROM writes the high byte of every sprite it places, so they stay with the
        // sprite page as it is, finished or not (a frame the game runs late); otherwise each page
        // starts from 0.
        if self.layout & 8 == 0 {
            self.pending_high = [0; 64];
            self.pending_flags = [0; 64];
        }
    }

    /// `$5007` bit 2: the second sprite page, latched at each OAM DMA.
    fn latch_extra_page(&mut self) {
        if self.layout & 4 != 0 {
            let page = usize::from(EXTRA_OAM - FIRST_RAM);
            let high = usize::from(EXTRA_HIGH - FIRST_RAM);
            if let Some(sprites) = self.scratch.get(page..page + 256) {
                self.extra_oam.copy_from_slice(sprites);
            }
            // An entry of four zero bytes is the hack RAM's power-on content, never written:
            // shown, it would be tile 0 at the 4:3 picture's top-left corner. A pack that turns
            // the page on before filling all of it would draw 64 such copies there.
            for entry in self.extra_oam.chunks_exact_mut(4) {
                if entry == [0, 0, 0, 0] {
                    entry[0] = 0xFF;
                }
            }
            for (n, byte) in self.extra_high.iter_mut().enumerate() {
                *byte = self.scratch.get(high + (4 * n)).copied().unwrap_or(0);
            }
            let mut own = 0u64;
            for (n, byte) in self.extra_flags.iter_mut().enumerate() {
                *byte = self.scratch.get(high + (4 * n) + 1).copied().unwrap_or(0);
                if *byte & EXTRA_OWN_BANK != 0 {
                    own |= 1 << n;
                }
            }
            self.extra_own = own;
            if own != 0 {
                let scratch = &self.scratch;
                let own_banks = self
                    .extra_banks
                    .get_or_insert_with(|| Box::new(OwnBanks::new()));
                for (n, bank) in own_banks.banks.iter_mut().enumerate() {
                    let at = high + (4 * n) + 2;
                    *bank = if own & (1 << n) == 0 {
                        0
                    } else {
                        u16::from_le_bytes([
                            scratch.get(at).copied().unwrap_or(0),
                            scratch.get(at + 1).copied().unwrap_or(0),
                        ])
                    };
                }
            } else if let Some(own_banks) = self.extra_banks.as_deref_mut() {
                own_banks.banks = [0; 64];
            }
        } else {
            self.extra_oam = [0xFF; 256];
            self.extra_flags = [0; 64];
            self.extra_own = 0;
            if let Some(own_banks) = self.extra_banks.as_deref_mut() {
                own_banks.banks = [0; 64];
            }
        }
    }

    /// The first record of frame `frame` the PPU's own-bank pass has not done, and from now on
    /// `records` (lot WAG-CORECHR, `Ppu2C02::apply_own_banks`): 0 in a new frame. Without an own
    /// bank latched, nothing is kept (there is nothing to do).
    pub(crate) fn take_own_bank_cursor(&mut self, frame: u32, records: usize) -> usize {
        let Some(own_banks) = self.extra_banks.as_deref_mut() else {
            return records;
        };
        let (done_frame, done) = own_banks.done;
        own_banks.done = (frame, records);
        if done_frame == frame {
            done.min(records)
        } else {
            0
        }
    }

    /// Whether any sprite of the second page asked for its own CHR bank at the last OAM DMA.
    #[must_use]
    #[inline]
    pub const fn has_own_banks(&self) -> bool {
        self.extra_own != 0
    }

    /// The own CHR bank of sprite `sprite` (0..64) of the second page, a number of 1 KiB of the
    /// cartridge's CHR (`EXTRA_HIGH + 4n + 2`, `+ 3`), when its flags asked for one
    /// ([`EXTRA_OWN_BANK`]) at the last OAM DMA; `None` otherwise: the game's banks then.
    #[must_use]
    #[inline]
    pub fn extra_sprite_bank(&self, sprite: usize) -> Option<u16> {
        if (self.extra_own >> (sprite & 63)) & 1 == 0 || sprite >= 64 {
            return None;
        }
        Some(self.extra_bank_of(sprite))
    }

    /// The latched own bank of second-page sprite `sprite` (0 when none was latched): the table
    /// read, out of line, past [`Self::extra_sprite_bank`]'s bit test.
    #[cold]
    #[inline(never)]
    fn extra_bank_of(&self, sprite: usize) -> u16 {
        self.extra_banks
            .as_deref()
            .and_then(|own_banks| own_banks.banks.get(sprite).copied())
            .unwrap_or(0)
    }

    /// Empties the latched second page: what a power-on or a state without its block leaves.
    fn clear_extra_page(&mut self) {
        self.extra_oam = [0xFF; 256];
        self.extra_high = [0; 64];
        self.extra_flags = [0; 64];
        self.extra_own = 0;
        self.extra_banks = None;
    }

    /// Appends the second page as the last OAM DMA latched it ([`EXTRA_PAGE_STATE_SIZE`] bytes):
    /// its sprites, high bytes, flags and own banks (lot WAG-CORECHR).
    fn save_extra_page(&self, writer: &mut StateWriter) {
        writer.write_raw(&self.extra_oam);
        writer.write_raw(&self.extra_high);
        writer.write_raw(&self.extra_flags);
        let banks = self
            .extra_banks
            .as_deref()
            .map_or([0; 64], |own_banks| own_banks.banks);
        for bank in banks {
            writer.write_raw(&bank.to_le_bytes());
        }
    }

    /// Restores the block [`Self::save_extra_page`] wrote; the own-bank sprites follow from the
    /// flags, as at a DMA.
    fn load_extra_page(&mut self, reader: &mut StateReader) -> Result<(), InvalidState> {
        reader.read_into(&mut self.extra_oam)?;
        reader.read_into(&mut self.extra_high)?;
        reader.read_into(&mut self.extra_flags)?;
        let mut banks = [0u16; 64];
        for bank in &mut banks {
            let mut bytes = [0u8; 2];
            reader.read_into(&mut bytes)?;
            *bank = u16::from_le_bytes(bytes);
        }
        let mut own = 0u64;
        for (n, flags) in self.extra_flags.iter().enumerate() {
            if flags & EXTRA_OWN_BANK != 0 {
                own |= 1 << n;
            } else {
                banks[n] = 0;
            }
        }
        self.extra_own = own;
        self.extra_banks = (own != 0).then(|| {
            let mut own_banks = Box::new(OwnBanks::new());
            own_banks.banks = banks;
            own_banks
        });
        Ok(())
    }

    /// The second sprite page latched at the last OAM DMA (`$5007` bit 2), in OAM format.
    #[must_use]
    pub const fn extra_oam(&self) -> &[u8; 256] {
        &self.extra_oam
    }

    /// Whether sprite `sprite` (0..64) of the second page is drawn in the "asleep" tint
    /// (`EXTRA_HIGH + 4n + 1` bit 0), as [`WideExtension::sprite_tinted`] for the console's page.
    #[must_use]
    pub fn extra_sprite_tinted(&self, sprite: usize) -> bool {
        self.rom_margin() > 0
            && self
                .extra_flags
                .get(sprite)
                .is_some_and(|flags| flags & 1 != 0)
    }

    /// The screen x of sprite `sprite` (0..64) of the second page, whose x byte is `low`.
    #[must_use]
    pub fn extra_sprite_x(&self, sprite: usize, low: u8) -> i32 {
        let high = self.extra_high.get(sprite).copied().unwrap_or(0);
        i32::from(i16::from_le_bytes([low, high]))
    }

    /// The code of the hack pack that runs (see [`crate::hack_pack`]), shown by the PRG window
    /// instead of PRG-ROM; empty for none. A reset keeps it.
    pub fn set_code(&mut self, code: &[u8]) {
        code.clone_into(&mut self.code);
    }

    /// The code [`WideExtension::set_code`] gave, empty for none.
    #[must_use]
    pub fn code(&self) -> &[u8] {
        &self.code
    }

    /// The offset in PRG-ROM a CPU read of `address` sees through the PRG window, or `None`
    /// when the window is off or `address` is outside it. The offset may be past the end of
    /// a small PRG-ROM: the caller wraps it.
    #[must_use]
    pub fn prg_window(&self, address: u16) -> Option<usize> {
        // Bit 4 of $5007: the window goes on over $6000-$7FFF (a game with nothing there).
        let end = if self.layout & 0x10 == 0 {
            0x5FFF
        } else {
            0x7FFF
        };
        if !self.unlocked || self.window_bank & 0x80 == 0 || !(0x5800..=end).contains(&address) {
            return None;
        }

        Some(
            (usize::from(self.window_bank & 0x7F) * 0x4000)
                + (usize::from(self.window_page) * 0x100)
                + usize::from(address - 0x5800),
        )
    }

    /// Whether the ROM asked for four separate nametables (2 x 2): the 4 KiB of console VRAM
    /// are all used, whatever the mirroring the cartridge selects.
    #[must_use]
    pub const fn four_screen(&self) -> bool {
        self.unlocked && (self.layout & 1) != 0
    }

    /// The PPU just finished the picture (start of line 240): the overclock, if any, starts.
    pub fn arm_overclock(&mut self) {
        if self.unlocked && self.overclock > 0 {
            let cycles = u32::from(self.overclock) * CYCLES_PER_SCANLINE;
            // Line 240 reached in a hold (a `$501E` charge, a DMA's stolen cycles): the overclock
            // waits for the hold's end, the hold kept.
            if self.stall == HOLD {
                self.held_stall = cycles;
            } else {
                self.stall = cycles;
            }
        }
    }

    /// Whether the overclock is running (the PPU and the APU still).
    #[must_use]
    pub const fn stalling(&self) -> bool {
        self.stall > 0
    }

    /// The overclock register (`$5006`), locked or not.
    #[must_use]
    pub const fn overclock(&self) -> u8 {
        self.overclock
    }

    /// The layout register (`$5007`), locked or not.
    #[must_use]
    pub const fn layout(&self) -> u8 {
        self.layout
    }

    /// Clears the overclock register (`$5006`): no extra CPU time from the next frame on.
    pub fn clear_overclock(&mut self) {
        self.overclock = 0;
    }

    /// Drops the second sprite page and the per-page sprite high bytes (`$5007` bits 2 and 5):
    /// the margin objects' code that set them is gone, so nothing would clear them, and the
    /// last margin sprites would stay on screen. The next OAM DMA latches an empty page.
    pub fn clear_margin_sprites(&mut self) {
        self.layout &= !(4 | PAGED_SPRITES);
    }

    /// Ends the overclock now: the game is waiting for the next frame (see
    /// `BuiltinPatch::idle_loop`), the cycles left would only run its wait loop.
    pub fn end_stall(&mut self) {
        self.stall = 0;
        self.held_stall = 0;
        self.debt = 0;
        self.debt_run = 0;
        self.explicit_hold = false;
        self.zone_poll = 0;
    }

    /// Whether overclock cycles are owed (lot FAST-1: the fast bus then ticks every cycle).
    #[must_use]
    pub const fn has_stall_cycles(&self) -> bool {
        self.stall != 0
    }

    /// Takes one CPU cycle of the overclock: true when the machine must stay still for it (the
    /// CPU alone runs it). `zone_instruction`: the cycle belongs to an instruction fetched from
    /// the execution zone, which a hold (`$5007` bit 6) keeps; any other ends it.
    #[inline]
    pub fn take_stall_cycle(&mut self, zone_instruction: bool) -> bool {
        if self.stall == 0 {
            return false;
        }
        self.take_stall(zone_instruction) != StallCycle::Run
    }

    /// [`WideExtension::take_stall_cycle`], telling a cycle of the overclock (the board's time)
    /// from one of a hold or of the debt a hook left (no time for the machine at all, the board's
    /// own clocks included).
    pub fn take_stall(&mut self, zone_instruction: bool) -> StallCycle {
        if self.stall == 0 {
            return StallCycle::Run;
        }

        if self.stall == HOLD {
            if zone_instruction || self.explicit_hold {
                return StallCycle::Timeless;
            }
            // Back in the game's code: the cycles the hooks owe first, then the overclock left,
            // if any.
            self.stall = self.held_stall.saturating_add(self.debt);
            // A debt still running when this hold began kept its rest in `debt_run`: the new
            // debt adds to it, so neither runs the board's clocks.
            self.debt_run = self.debt_run.saturating_add(self.debt);
            self.held_stall = 0;
            self.debt = 0;
            // The game's code runs: it polls the interrupts itself again.
            self.zone_poll = 0;
            if self.stall == 0 {
                return StallCycle::Run;
            }
        }

        self.stall -= 1;
        if self.debt_run > 0 {
            self.debt_run -= 1;
            return StallCycle::Timeless;
        }
        StallCycle::Overclock
    }

    /// An instruction fetch in the execution zone: with `$5007` bit 6, the machine is held
    /// (the PPU and the APU still) until the CPU fetches an instruction outside the zone again.
    /// True when the hold begins with this fetch (it was not on).
    #[inline]
    pub fn hold_for_zone(&mut self) -> bool {
        if self.layout & ZONE_TIMELESS != 0 && self.stall != HOLD {
            self.held_stall = self.stall;
            self.stall = HOLD;
            return true;
        }
        false
    }

    /// The hold began with an instruction fetch from the zone, the game's code having run up to
    /// it; `irq` is /IRQ as the game's last cycle left it. The zone polls the interrupts from
    /// here on as the game's instructions its charges stand for would: no boundary yet, the IRQ
    /// level before that last cycle the one the entry's own poll saw.
    #[cold]
    pub fn begin_zone_poll(&mut self, irq: bool) {
        let previous = self.zone_poll & ZonePoll::ENTRY_IRQ != 0;
        self.zone_poll = if previous { ZonePoll::PREVIOUS } else { 0 }
            | if irq { ZonePoll::CURRENT } else { 0 };
    }

    /// Whether the zone decides where interrupts are taken: unlocked, the timeless zone on
    /// (`$5007` bit 6). Off, the CPU polls them as everywhere else.
    #[must_use]
    #[inline]
    pub const fn gates_interrupts(&self) -> bool {
        self.unlocked && self.layout & ZONE_TIMELESS != 0
    }

    /// One game cycle of a charge has run, /IRQ `irq` after it (the 6502 samples the line on
    /// every cycle; it polls the sample of an instruction's second-to-last one).
    #[inline]
    pub fn note_charged_cycle(&mut self, irq: bool) {
        let current = self.zone_poll & ZonePoll::CURRENT != 0;
        self.zone_poll = (self.zone_poll & !(ZonePoll::PREVIOUS | ZonePoll::CURRENT))
            | if current { ZonePoll::PREVIOUS } else { 0 }
            | if irq { ZonePoll::CURRENT } else { 0 };
    }

    /// A charge is over: with `ends_instruction` (`$501E`, `$5023`) the game's instruction it
    /// stands for ends here, and an interrupt may be taken, an IRQ when /IRQ was asserted at its
    /// second-to-last cycle; without (`$5024`), the instruction goes on and none may.
    pub fn end_charge(&mut self, ends_instruction: bool) {
        let irq = self.zone_poll & ZonePoll::PREVIOUS != 0;
        self.zone_poll &= !(ZonePoll::BOUNDARY | ZonePoll::IRQ);
        if ends_instruction {
            self.zone_poll |= ZonePoll::BOUNDARY | if irq { ZonePoll::IRQ } else { 0 };
        }
    }

    /// The game's `RTS` or `RTI` came back to `pc` in the zone: the boundary after it is the
    /// original game's own.
    pub fn note_return_into_zone(&mut self) {
        self.zone_poll |= ZonePoll::RETURN;
    }

    /// Whether the CPU may take the interrupt its poll set at an instruction boundary, with the
    /// program counter `pc_in_zone` or not; `irq` for an IRQ (then with its decision `enabled`,
    /// the `I` flag clear), an NMI otherwise. Only asked with [`Self::gates_interrupts`].
    ///
    /// * Held (the zone's code ran, or a `$501F` hold): only at a charge's instruction end, with
    ///   the IRQ that instruction's poll saw, never through a `$501F` hold (time the original
    ///   does not spend).
    /// * The game's code just entered the zone: by an `RTS` or an `RTI`, the original's own
    ///   boundary, the CPU's poll stands; by the patch's `JMP`/`JSR`, which stands for part of
    ///   the code it replaced, the poll waits for the charges, an IRQ kept for a charge of 0.
    /// * Elsewhere, the CPU's poll stands.
    pub fn allows_interrupt(&mut self, pc_in_zone: bool, irq: bool, enabled: bool) -> bool {
        if self.stall == HOLD {
            if self.explicit_hold || self.zone_poll & ZonePoll::BOUNDARY == 0 {
                return false;
            }
            return !irq || (enabled && self.zone_poll & ZonePoll::IRQ != 0);
        }
        if !pc_in_zone {
            return true;
        }
        if irq {
            self.zone_poll |= ZonePoll::ENTRY_IRQ;
        }
        self.zone_poll & ZonePoll::RETURN != 0
    }

    /// `$5021` read with the machine's cycle count `cycles`: its low byte, the high one latched
    /// for `$5022`; `None` while the window is locked (the read is then the cartridge's).
    pub fn read_clock(&mut self, cycles: i64) -> Option<u8> {
        if !self.unlocked {
            return None;
        }
        let [low, high, ..] = cycles.to_le_bytes();
        self.clock_high = high;
        Some(low)
    }

    /// Whether the zone's code holds the machine (`$5007` bit 6) at this moment.
    #[must_use]
    pub const fn holding(&self) -> bool {
        self.stall == HOLD
    }

    /// Lets the machine run while the zone's code is held, for a `$501E` charge of `cycles`:
    /// false (no charge) when no hold is on or the hold is kept through the game's code (`$501F`:
    /// time the original game does not spend). During an overclock the charge's cycles come off
    /// the overclock left instead (the machine stands still through those anyway): false too.
    pub fn suspend_hold(&mut self, cycles: u8) -> bool {
        if self.stall != HOLD || self.explicit_hold {
            return false;
        }
        if self.held_stall != 0 {
            self.held_stall = self.held_stall.saturating_sub(u32::from(cycles)).max(1);
            return false;
        }
        self.stall = 0;
        true
    }

    /// A charge [`Self::suspend_hold`] took off the overclock instead (the machine still, /IRQ
    /// `irq` throughout): still the end of an instruction or not, as [`Self::end_charge`].
    pub fn charge_during_overclock(&mut self, cycles: u8, irq: bool, ends_instruction: bool) {
        if self.stall != HOLD || self.explicit_hold {
            return;
        }
        for _ in 0..cycles.min(2) {
            self.note_charged_cycle(irq);
        }
        self.end_charge(ends_instruction);
    }

    /// Ends a `$501F` hold left on (the frame's end, the game's wait loop): the game's own code
    /// must never wait on the PPU with the machine held.
    pub fn drop_explicit_hold(&mut self) {
        self.explicit_hold = false;
    }

    /// Whether a hold or what it owes is in progress, or a `$5022` latch is set, for the state's
    /// extended block.
    #[must_use]
    pub const fn has_hold_state(&self) -> bool {
        self.stall == HOLD
            || self.explicit_hold
            || self.debt != 0
            || self.held_stall != 0
            || self.clock_high != 0
            || self.debt_run != 0
            || self.zone_poll != 0
    }

    /// Appends the hold in progress ([`WideExtension::has_hold_state`]): a frame may end inside
    /// a `$501E` charge or a DMA stolen in a hold. The first byte is a set of flags: bit 0 the
    /// hold (the only one an earlier block has, as a `bool`), bit 1 the `$5022` latch after the
    /// four fields, bit 2 the debt's cycles still to run after it, bit 3 the zone's interrupt
    /// poll (one byte, [`ZonePoll`]) after those.
    pub fn save_hold_state(&self, writer: &mut StateWriter) {
        let clock = self.clock_high != 0;
        let debt_run = self.debt_run != 0;
        let poll = self.zone_poll != 0;
        writer.write_u8(
            u8::from(self.stall == HOLD)
                | (u8::from(clock) << 1)
                | (u8::from(debt_run) << 2)
                | (u8::from(poll) << 3),
        );
        writer.write_u32(self.held_stall);
        writer.write_u32(self.debt);
        writer.write_bool(self.explicit_hold);
        if clock {
            writer.write_u8(self.clock_high);
        }
        if debt_run {
            writer.write_u32(self.debt_run);
        }
        if poll {
            writer.write_u8(self.zone_poll);
        }
    }

    /// Restores the block [`WideExtension::save_hold_state`] wrote, after
    /// [`WideExtension::load_state`].
    ///
    /// # Errors
    /// [`InvalidState`] when the block is truncated.
    pub fn load_hold_state(&mut self, reader: &mut StateReader) -> Result<(), InvalidState> {
        let flags = reader.read_u8()?;
        self.held_stall = reader.read_u32()?;
        self.debt = reader.read_u32()?;
        self.explicit_hold = reader.read_bool()?;
        if flags & 2 != 0 {
            self.clock_high = reader.read_u8()?;
        }
        if flags & 4 != 0 {
            self.debt_run = reader.read_u32()?;
        }
        if flags & 8 != 0 {
            self.zone_poll = reader.read_u8()?;
        }
        if flags & 1 != 0 {
            self.stall = HOLD;
        }
        Ok(())
    }

    /// Bytes of the block [`Self::save_state`] writes, the same for every extension: an engine
    /// whose state frames the block with its length (NesHawk's) tells a block of this build from
    /// one written before the second page was saved by it (shorter by
    /// [`EXTRA_PAGE_STATE_SIZE`]).
    #[must_use]
    pub fn state_size() -> usize {
        let mut writer = StateWriter::with_capacity(0);
        Self::new().save_state(&mut writer);
        writer.into_vec().len()
    }

    /// Appends the register state (the host margin excluded) to `writer`.
    pub fn save_state(&self, writer: &mut StateWriter) {
        writer.write_u8(self.unlock_progress);
        writer.write_bool(self.unlocked);
        writer.write_u8(self.requested_margin);
        writer.write_u8(self.left_extent);
        writer.write_u8(self.right_extent);
        writer.write_blob(&self.pending_high);
        writer.write_blob(&self.active_high);
        writer.write_blob(&self.scratch);
        writer.write_u8(self.overclock);
        writer.write_u8(self.layout);
        writer.write_u8(self.window_bank);
        writer.write_u8(self.window_page);
        writer.write_u32(self.stall);
        writer.write_u8(self.zone);
        self.save_extra_page(writer);
    }

    /// Restores the register state written by [`WideExtension::save_state`]; `with_window`
    /// false reads the earlier block, without the PRG window registers (the window stays off),
    /// `with_zone` false the one before the execution zone (the zone stays off), `with_page`
    /// false the one before the second page's block (the page latched empty: the next OAM DMA
    /// latches it again, as it always did after such a state).
    ///
    /// # Errors
    /// [`InvalidState`] when the block is truncated.
    pub fn load_state(
        &mut self,
        reader: &mut StateReader,
        with_window: bool,
        with_zone: bool,
        with_page: bool,
    ) -> Result<(), InvalidState> {
        self.unlock_progress = reader.read_u8()?.min(3);
        self.unlocked = reader.read_bool()?;
        self.requested_margin = reader.read_u8()?;
        self.left_extent = reader.read_u8()?;
        self.right_extent = reader.read_u8()?;
        reader.read_blob_into(&mut self.pending_high)?;
        reader.read_blob_into(&mut self.active_high)?;
        reader.read_blob_into(&mut self.scratch)?;
        self.overclock = reader.read_u8()?;
        self.layout = reader.read_u8()?;
        if with_window {
            self.window_bank = reader.read_u8()?;
            self.window_page = reader.read_u8()?;
        } else {
            self.window_bank = 0;
            self.window_page = 0;
        }
        self.stall = reader.read_u32()?;
        if self.stall == HOLD {
            // Never saved in a hold (see `held_stall`); a damaged block must not freeze the machine.
            self.stall = 0;
        }
        self.held_stall = 0;
        self.explicit_hold = false;
        self.debt = 0;
        // The hold's block, when the state has one, sets it again.
        self.clock_high = 0;
        self.debt_run = 0;
        self.zone_poll = 0;
        self.zone = if with_zone { reader.read_u8()? } else { 0 };
        if with_page {
            self.load_extra_page(reader)?;
        } else {
            self.clear_extra_page();
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unlocked(host: i32) -> WideExtension {
        let mut wide = WideExtension::new();
        wide.set_host_margin(host);
        for byte in UNLOCK {
            wide.write(0x5000, byte);
        }
        wide
    }

    #[test]
    fn the_host_asks_for_a_margin_only_once_unlocked() {
        let mut locked = WideExtension::new();
        locked.set_host_margin(64);
        locked.request_margin(248);
        assert_eq!(
            locked.requested_margin(),
            0,
            "a locked extension takes no ask"
        );

        let mut wide = unlocked(64);
        assert_eq!(wide.rom_margin(), 0);
        wide.request_margin(248);
        assert_eq!(wide.requested_margin(), 248);
        assert_eq!(wide.rom_margin(), 64, "the host's margin caps it");
    }

    #[test]
    fn the_execution_zone_maps_its_resident_and_paged_parts() {
        let mut wide = unlocked(0);
        wide.set_code(&[0; 0x10]);
        assert_eq!(wide.zone_offset(0x2000), None, "the zone off");
        wide.write(0x500B, 0x80);
        assert_eq!(wide.zone_offset(0x2000), Some(0));
        assert_eq!(wide.zone_offset(0x27FF), Some(0x7FF));
        assert_eq!(wide.zone_offset(0x2800), Some(0x800));
        wide.write(0x500B, 0x82);
        assert_eq!(wide.read(0x500B), Some(0x82));
        assert_eq!(wide.zone_offset(0x2800), Some(0x800 + 2 * 0x1800));
        assert_eq!(wide.zone_offset(0x3FFF), Some(0x800 + 2 * 0x1800 + 0x17FF));
        assert_eq!(wide.zone_offset(0x1FFF), None);
        assert_eq!(wide.zone_offset(0x4000), None);
        wide.set_code(&[]);
        assert_eq!(wide.zone_offset(0x2000), None, "no pack code");
    }

    #[test]
    fn the_execution_zone_is_saved_and_an_earlier_block_leaves_it_off() {
        let mut wide = unlocked(0);
        wide.write(0x500B, 0x83);
        let mut writer = StateWriter::with_capacity(0);
        wide.save_state(&mut writer);
        let block = writer.into_vec();

        let mut restored = WideExtension::new();
        restored
            .load_state(&mut StateReader::new(&block, 0).unwrap(), true, true, true)
            .unwrap();
        assert_eq!(restored.read(0x500B), Some(0x83));

        // The block before the zone: the same bytes without its last one (nor the page's).
        let mut earlier = WideExtension::new();
        earlier
            .load_state(
                &mut StateReader::new(&block[..block.len() - 1 - EXTRA_PAGE_STATE_SIZE], 0)
                    .unwrap(),
                true,
                false,
                false,
            )
            .unwrap();
        assert_eq!(earlier.read(0x500B), Some(0));
    }

    #[test]
    fn stays_transparent_until_unlocked() {
        let mut wide = WideExtension::new();
        wide.set_host_margin(88);
        wide.write(0x5003, 88);
        assert_eq!(wide.read(0x5000), None);
        assert_eq!(wide.margin(), 0);
        assert_eq!(wide.visible_range(), (0, 256));
    }

    #[test]
    fn unlock_tolerates_a_restart() {
        let mut wide = WideExtension::new();
        for byte in *b"WIWIDE" {
            wide.write(0x5000, byte);
        }
        assert!(wide.unlocked());
    }

    #[test]
    fn margin_is_the_smaller_of_both_rounded_to_a_tile() {
        let mut wide = unlocked(88);
        wide.write(0x5003, 100);
        assert_eq!(wide.margin(), 88);
        wide.write(0x5003, 60);
        assert_eq!(wide.margin(), 56);
        assert_eq!(wide.read(0x5002), Some(88));
    }

    #[test]
    fn extents_narrow_each_side() {
        let mut wide = unlocked(88);
        wide.write(0x5003, 88);
        wide.write(0x5004, 0);
        wide.write(0x5005, 40);
        assert_eq!(wide.visible_range(), (0, 296));
    }

    #[test]
    fn sprite_high_bytes_apply_from_the_next_dma_for_one_page() {
        let mut wide = unlocked(88);
        wide.write(0x5003, 88);
        wide.write(0x5100 + 4 * 5 + 3, 0xFF);
        assert_eq!(wide.sprite_x(5, 0xF0), 0xF0);
        wide.latch_sprites(2);
        assert_eq!(wide.sprite_x(5, 0xF0), -16);
        wide.latch_sprites(2);
        assert_eq!(wide.sprite_x(5, 0xF0), 0xF0);
    }

    #[test]
    fn second_page_flags_tint_its_sprites_from_the_next_dma() {
        let mut wide = unlocked(88);
        wide.write(0x5003, 88);
        wide.write(0x5007, 0x04);
        wide.write(EXTRA_HIGH + 4 * 3 + 1, 1);
        assert!(!wide.extra_sprite_tinted(3));
        wide.latch_sprites(2);
        assert!(wide.extra_sprite_tinted(3));
        assert!(!wide.extra_sprite_tinted(2));
        wide.write(EXTRA_HIGH + 4 * 3 + 1, 0);
        wide.latch_sprites(2);
        assert!(!wide.extra_sprite_tinted(3));
    }

    #[test]
    fn second_page_own_banks_are_latched_at_the_dma_and_only_with_bit_1() {
        let mut wide = unlocked(88);
        wide.write(0x5003, 88);
        wide.write(0x5007, 0x04);
        // Sprite 3: its own bank $0123; sprite 4: a bank written, bit 1 clear.
        wide.write(EXTRA_HIGH + 4 * 3 + 1, EXTRA_OWN_BANK | 1);
        wide.write(EXTRA_HIGH + 4 * 3 + 2, 0x23);
        wide.write(EXTRA_HIGH + 4 * 3 + 3, 0x01);
        wide.write(EXTRA_HIGH + 4 * 4 + 2, 0x45);
        assert_eq!(wide.extra_sprite_bank(3), None, "before the DMA");
        wide.latch_sprites(2);
        assert_eq!(wide.extra_sprite_bank(3), Some(0x0123));
        assert!(wide.extra_sprite_tinted(3), "the tint is still bit 0");
        assert_eq!(
            wide.extra_sprite_bank(4),
            None,
            "bit 1 clear: the game's banks"
        );
        assert_eq!(wide.extra_sprite_bank(64), None);
        // The bank changes at the next DMA only.
        wide.write(EXTRA_HIGH + 4 * 3 + 2, 0x07);
        assert_eq!(wide.extra_sprite_bank(3), Some(0x0123));
        wide.latch_sprites(2);
        assert_eq!(wide.extra_sprite_bank(3), Some(0x0107));
        // The page off: no own banks.
        wide.write(0x5007, 0x00);
        wide.latch_sprites(2);
        assert_eq!(wide.extra_sprite_bank(3), None);
    }

    #[test]
    fn the_second_page_and_its_own_banks_are_saved_and_an_earlier_block_clears_it() {
        let mut wide = unlocked(88);
        wide.write(0x5003, 88);
        wide.write(0x5007, 0x04);
        wide.write(EXTRA_OAM + 4 * 5, 0x40);
        wide.write(EXTRA_OAM + 4 * 5 + 1, 0x13);
        wide.write(EXTRA_HIGH + 4 * 5, 0x01);
        wide.write(EXTRA_HIGH + 4 * 5 + 1, EXTRA_OWN_BANK);
        wide.write(EXTRA_HIGH + 4 * 5 + 2, 0x2A);
        wide.latch_sprites(2);
        let mut writer = StateWriter::with_capacity(0);
        wide.save_state(&mut writer);
        let block = writer.into_vec();

        let mut restored = WideExtension::new();
        restored
            .load_state(&mut StateReader::new(&block, 0).unwrap(), true, true, true)
            .unwrap();
        assert_eq!(restored.extra_sprite_bank(5), Some(0x2A));
        assert_eq!(restored.extra_oam()[4 * 5 + 1], 0x13);
        assert_eq!(restored.extra_sprite_x(5, 0x10), 0x110);

        // The block of an earlier build: no page; it loads, the page latched empty.
        let mut earlier = unlocked(88);
        earlier.write(0x5007, 0x04);
        earlier.write(EXTRA_HIGH + 4 * 5 + 1, EXTRA_OWN_BANK);
        earlier.latch_sprites(2);
        earlier
            .load_state(
                &mut StateReader::new(&block[..block.len() - EXTRA_PAGE_STATE_SIZE], 0).unwrap(),
                true,
                true,
                false,
            )
            .unwrap();
        assert_eq!(earlier.extra_sprite_bank(5), None);
        assert_eq!(earlier.extra_oam(), &[0xFF; 256]);
        // Its RAM (the table included) came back: the next DMA latches the bank again.
        earlier.latch_sprites(2);
        assert_eq!(earlier.extra_sprite_bank(5), Some(0x2A));
    }

    #[test]
    fn paged_sprite_high_bytes_follow_the_page_a_dma_sends() {
        let mut wide = unlocked(88);
        wide.write(0x5003, 88);
        wide.write(0x5007, 0x20);
        wide.write(0x500C, 2);
        wide.write(0x5100 + 4 * 5, 0xFF);
        wide.write(0x5100 + 4 * 5 + 1, 1);
        wide.write(0x500C, 3);
        wide.latch_sprites(2);
        assert_eq!(wide.sprite_x(5, 0xF0), -16);
        assert!(wide.sprite_tinted(5));
        wide.latch_sprites(3);
        assert_eq!(wide.sprite_x(5, 0xF0), 0xF0);
        wide.latch_sprites(2);
        assert_eq!(wide.sprite_x(5, 0xF0), -16);
        wide.write(0x500C, 2);
        wide.latch_sprites(2);
        assert_eq!(wide.sprite_x(5, 0xF0), 0xF0);
    }

    #[test]
    fn a_hold_survives_a_state_and_line_240() {
        let mut wide = unlocked(0);
        wide.write(0x5007, 0x40);
        wide.write(0x5006, 1);
        wide.hold_for_zone();
        // Line 240 met in a hold (a charge): the overclock waits for the hold's end.
        wide.arm_overclock();
        assert!(wide.holding());
        // A charge during that overclock comes off it.
        assert!(!wide.suspend_hold(14));
        wide.write(0x5020, 2);
        let mut writer = StateWriter::with_capacity(0);
        wide.save_hold_state(&mut writer);
        let block = writer.into_vec();
        let mut other = unlocked(0);
        other.write(0x5007, 0x40);
        other
            .load_hold_state(&mut StateReader::new(&block, 0).unwrap())
            .unwrap();
        assert!(other.holding());
        let held = std::iter::from_fn(|| other.take_stall_cycle(false).then_some(())).count();
        assert_eq!(held, 114 - 14 + 2);
    }

    #[test]
    fn the_cycle_count_reads_low_then_its_latched_high_byte_and_the_latch_is_saved() {
        let mut locked = WideExtension::new();
        assert_eq!(
            locked.read_clock(0x1234),
            None,
            "locked: the cartridge's read"
        );
        let mut wide = unlocked(0);
        assert_eq!(wide.read_clock(0x0012_3456), Some(0x56));
        assert_eq!(
            wide.read(0x5022),
            Some(0x34),
            "the high byte as $5021 latched it"
        );
        assert!(wide.has_hold_state(), "the latch rides in the hold's block");
        let mut writer = StateWriter::with_capacity(0);
        wide.save_hold_state(&mut writer);
        let block = writer.into_vec();
        let mut other = unlocked(0);
        other
            .load_hold_state(&mut StateReader::new(&block, 0).unwrap())
            .unwrap();
        assert_eq!(other.read(0x5022), Some(0x34));
        assert!(!other.holding());
        // A block of an earlier build: the hold as a `bool`, no latch.
        let mut writer = StateWriter::with_capacity(0);
        writer.write_bool(false);
        writer.write_u32(0);
        writer.write_u32(0);
        writer.write_bool(false);
        let old = writer.into_vec();
        let mut earlier = unlocked(0);
        earlier
            .load_hold_state(&mut StateReader::new(&old, 0).unwrap())
            .unwrap();
        assert_eq!(earlier.read(0x5022), Some(0));
    }

    #[test]
    fn a_hold_and_its_debt_are_timeless_the_overclock_is_not() {
        let mut wide = unlocked(0);
        wide.write(0x5007, 0x40);
        wide.write(0x5006, 1);
        wide.arm_overclock();
        assert_eq!(wide.take_stall(false), StallCycle::Overclock);
        wide.hold_for_zone();
        assert_eq!(wide.take_stall(true), StallCycle::Timeless, "the hold");
        wide.write(0x5020, 2);
        assert_eq!(
            wide.take_stall(false),
            StallCycle::Timeless,
            "the debt's first"
        );
        // A state taken in the middle of the debt keeps what is left of it.
        let mut writer = StateWriter::with_capacity(0);
        wide.save_state(&mut writer);
        assert!(wide.has_hold_state());
        wide.save_hold_state(&mut writer);
        let block = writer.into_vec();
        let mut other = unlocked(0);
        let mut reader = StateReader::new(&block, 0).unwrap();
        other.load_state(&mut reader, true, true, true).unwrap();
        other.load_hold_state(&mut reader).unwrap();
        for wide in [&mut wide, &mut other] {
            assert_eq!(
                wide.take_stall(false),
                StallCycle::Timeless,
                "the debt's last"
            );
            assert_eq!(
                wide.take_stall(false),
                StallCycle::Overclock,
                "the overclock left"
            );
        }
    }
    #[test]
    fn the_zone_holds_the_machine_until_code_outside_it_runs() {
        let mut wide = unlocked(0);
        wide.hold_for_zone();
        assert!(!wide.take_stall_cycle(true), "bit 6 off: no hold");
        wide.write(0x5007, 0x40);
        wide.write(0x5006, 1);
        wide.arm_overclock();
        assert!(wide.take_stall_cycle(false));
        wide.hold_for_zone();
        for _ in 0..1000 {
            assert!(wide.take_stall_cycle(true));
        }
        // Out of the zone: the overclock left (114 - 1) goes on, then the machine runs again.
        let held = std::iter::from_fn(|| wide.take_stall_cycle(false).then_some(())).count();
        assert_eq!(held, 113);
        wide.hold_for_zone();
        assert!(
            !wide.take_stall_cycle(false),
            "no overclock left: the first outside cycle runs"
        );
        // The hold kept through the game's code, then the debt paid once out.
        wide.write(0x501F, 1);
        assert!(wide.take_stall_cycle(false));
        wide.write(0x5020, 9); // ignored: the hold kept through the game's code owes nothing
        wide.write(0x501F, 0);
        wide.write(0x5020, 3);
        let held = std::iter::from_fn(|| wide.take_stall_cycle(false).then_some(())).count();
        assert_eq!(held, 3);
    }
    #[test]
    fn overclock_holds_the_machine_for_whole_scanlines() {
        let mut wide = unlocked(0);
        wide.arm_overclock();
        assert!(!wide.take_stall_cycle(false));
        wide.write(0x5006, 2);
        wide.arm_overclock();
        let held = std::iter::from_fn(|| wide.take_stall_cycle(false).then_some(())).count();
        assert_eq!(held, 228);
    }

    #[test]
    fn the_prg_window_maps_a_bank_page() {
        let mut wide = unlocked(0);
        assert_eq!(wide.prg_window(0x5800), None);
        wide.write(0x5008, 0x80);
        wide.write(0x5009, 0x2B);
        assert_eq!(wide.prg_window(0x5800), Some(0x2B00));
        assert_eq!(wide.prg_window(0x5FFF), Some(0x2B00 + 0x7FF));
        assert_eq!(wide.prg_window(0x57FF), None);
        assert_eq!(
            wide.prg_window(0x6000),
            None,
            "not past $5FFF without bit 4"
        );
        wide.write(0x5007, 0x10);
        assert_eq!(wide.prg_window(0x6000), Some(0x2B00 + 0x800));
        assert_eq!(wide.prg_window(0x7FFF), Some(0x2B00 + 0x27FF));
    }

    #[test]
    fn scratch_ram_answers_once_unlocked() {
        let mut wide = WideExtension::new();
        wide.write(0x5280, 7);
        assert_eq!(wide.read(0x5280), None);
        let mut wide = unlocked(0);
        wide.write(0x5280, 7);
        assert_eq!(wide.read(0x5280), Some(7));
    }
}
