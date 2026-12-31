//! Margin decoders: widescreen scenery read from a game's own level data instead of the PPU.
//!
//! The PPU holds two screens of background at most, and most games only keep a few columns
//! past the screen drawn there. A game that keeps its whole area in RAM can do better: a decoder
//! made for it turns that RAM into the tiles of the margins, as wide as the host asks.
//!
//! Decoders are optional and per game. For each background row of a widescreen frame the core
//! asks the game's decoder, if it has one, for the tiles of the margins; a row the decoder does
//! not handle (status bar, title screen, a mode it does not know) keeps the columns captured
//! from the nametables, as for any game without a decoder. The centre 256 pixels always come
//! from the PPU.
//!
//! A decoder applies to the ROMs a built-in patch is made for, while the built-in patches are
//! on (see [`crate::builtin_patches`]).

mod adventure_island;
mod batman;
mod bioniccommando;
mod buckyohare;
mod adventureisland2;
mod powerblade;
mod gremlins2;
mod superdodgeball;
mod battleofolympus;
mod bladesofsteel;
mod tmnt3;
mod littlenemo;
mod icehockey;
mod gauntlet;
mod maniacmansion;
mod lifeforce;
mod startropics;
mod kidicarus;
mod tmnt;
mod tmnt2;
mod rivercityransom;
mod blastermaster;
mod castlevania;
mod castlevania3;
mod dragonwarrior;
mod dragonwarrior2;
mod dragonwarrior3;
mod dragonwarrior4;
mod ducktales2;
mod ducktales;
mod chipndale;
mod cityconnection;
mod contra;
mod crystalis;
mod dd2;
mod destinyemperor;
mod doubledragon;
mod clashatdemonhead;
mod excitebike;
mod faxanadu;
mod felix;
mod ff1;
mod journeytosilius;
mod former_dawn;
mod gargoylesquest2;
mod ghostsngoblins;
mod gijoe;
mod gradius;
pub mod guest;
mod history;
mod kage;
mod lotw;
mod jackiechan;
mod kirby;
mod goonies2;
mod kungfu;
mod megaman;
mod megaman1;
mod megaman2;
mod megaman3;
mod megaman4;
mod megaman5;
mod megaman6;
mod metalforce;
mod metalgear;
mod littlesamson;
mod metalstorm;
mod metroid;
mod ng3;
mod ninjagaiden;
mod rygar;
mod ninjagaiden2;
mod shatterhand;
mod shadow_of_the_ninja;
mod smb1;
mod smb2;
mod smb3;
mod superc;
mod tecmosuperbowl;
mod vice;
mod willow;
mod wizardsandwarriors;
mod zelda1;
mod zelda2;
mod rcproam;
mod mightyfinalfight;
mod darkwingduck;
mod ironsword;

/// What a decoder may read once the frame has run.
#[derive(Clone, Copy)]
pub struct DecoderMemory<'a> {
    /// CPU RAM, `$0000-$07FF`.
    pub ram: &'a [u8],
    /// PRG-RAM, `$6000-$7FFF`.
    pub prg_ram: &'a [u8],
    /// The whole PRG-ROM image, as the cartridge runs it (built-in patch applied).
    pub prg_rom: &'a [u8],
    /// A nametable byte (`$2000-$2FFF`) as the PPU reads it now, layout applied with the
    /// mirroring the row being decoded was drawn with (a game may switch it during the frame):
    /// a decoder can check what it decodes against what the PPU shows.
    pub nametable: &'a dyn Fn(u16) -> u8,
    /// When a nametable byte was last written, in rendered frames (0: not since power-on or a
    /// state load): what the game drew together shares a frame, what an object drew over it later
    /// is newer.
    pub nametable_written: &'a dyn Fn(u16) -> u32,
}

impl std::fmt::Debug for DecoderMemory<'_> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("DecoderMemory")
            .field("ram", &self.ram.len())
            .field("prg_ram", &self.prg_ram.len())
            .field("prg_rom", &self.prg_rom.len())
            .finish_non_exhaustive()
    }
}

impl DecoderMemory<'_> {
    /// CPU RAM byte at `address` (0 past the end).
    #[must_use]
    pub fn ram(&self, address: u16) -> u8 {
        self.ram.get(usize::from(address)).copied().unwrap_or(0)
    }
}

/// One captured background row: where the PPU was reading when it drew it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BackgroundRow {
    /// Line the row was captured on.
    pub line: i32,
    /// The PPU address register (`v`) at the start of that line.
    pub v: u16,
    /// Fine X scroll.
    pub fine_x: u8,
}

impl BackgroundRow {
    /// Tile column of the left edge, 0-31.
    #[must_use]
    pub const fn coarse_x(&self) -> u8 {
        (self.v & 0x1F) as u8
    }

    /// Tile row, 0-29 (30-31 for rows past a nametable).
    #[must_use]
    pub const fn coarse_y(&self) -> u8 {
        ((self.v >> 5) & 0x1F) as u8
    }

    /// Horizontal nametable bit.
    #[must_use]
    pub const fn nametable_x(&self) -> u8 {
        ((self.v >> 10) & 1) as u8
    }

    /// Vertical nametable bit.
    #[must_use]
    pub const fn nametable_y(&self) -> u8 {
        ((self.v >> 11) & 1) as u8
    }

    /// The pixel of the 512-pixel horizontal plane of two nametables at the left edge.
    #[must_use]
    pub fn ring_x(&self) -> i32 {
        (i32::from(self.nametable_x()) << 8)
            | (i32::from(self.coarse_x()) << 3)
            | i32::from(self.fine_x)
    }
}

/// One tile a decoder hands back: screen column `column` (x = 8 × column − fine X, 0 being the
/// leftmost column of the 256-pixel picture), CHR tile `tile` of the row's background pattern
/// table, in sub-palette `palette`: 0-3 the frame's background sub-palettes, 4-7 those of the
/// decoder's margin palette ([`MarginDecoder::margin_palette`]; without one, 4-7 read as 0-3).
/// A palette with [`FILLER_TILE`] set is a filler ([`DecodedTile::kept`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DecodedTile {
    pub column: i32,
    pub tile: u8,
    pub palette: u8,
}

/// The bit of [`DecodedTile::palette`] of a filler: a tile a decoder puts where the map has
/// nothing (no screen there), so that the margin goes on instead of showing a black hole. Kept
/// only while the pack's option on [`MARGIN_FILL_BIT`] is on.
pub const FILLER_TILE: u8 = 0x80;

/// The host option bit of a pack's `margin_fill` option (a pack that has fillers offers it on
/// this bit; the ROM does not read it).
pub const MARGIN_FILL_BIT: u8 = 11;

impl DecodedTile {
    /// Whether the tile goes into the picture under the host options `host_options`: a filler
    /// only with `margin_fill` on.
    #[must_use]
    pub const fn kept(&self, host_options: u16) -> bool {
        self.palette & FILLER_TILE == 0 || host_options & (1 << MARGIN_FILL_BIT) != 0
    }
}

/// Sprites a game puts at one place only to hide the background under them, which the wide
/// picture would show in its middle (see [`MarginDecoder::masking_sprites`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MaskingSprites {
    /// Their screen x: the left edge of the 8-pixel column of the centre they cover.
    pub x: i16,
    /// The first and last of their sprite numbers (OAM order, 0-63).
    pub first: i32,
    pub last: i32,
}

/// A margin decoder for one game.
pub trait MarginDecoder: Sync {
    /// Decodes the tiles of `row` at screen columns `columns` (the margins of the frame) into
    /// `out`. Returns `false` when the decoder does not handle this row: the core then keeps
    /// what it captured from the nametables. A column left out shows nothing (backdrop).
    fn decode_row(
        &self,
        memory: &DecoderMemory<'_>,
        row: &BackgroundRow,
        columns: &mut dyn Iterator<Item = i32>,
        out: &mut Vec<DecodedTile>,
    ) -> bool;

    /// Whether the decoder also draws screen column 0 of the rows it decodes while the game
    /// hides the leftmost 8 pixels of the background (PPUMASK bit 1 clear): such a game keeps
    /// there the column it is drawing next (Super Mario Bros. 3), and the wide picture, which
    /// shows those pixels, would show it. `false` by default: column 0 stays the nametables'.
    fn decodes_masked_column(&self) -> bool {
        false
    }

    /// Whether a row the decoder handles with nothing in its margins shows nothing past the
    /// screen's edges at all (`false` by default). With a fine X the centre's first column starts
    /// left of the screen and the 33rd one fetched ends right of it: on such a row their pixels
    /// past the edges are cleared (the 33rd column kept for its pixels on the screen), so that a
    /// boss the game draws in the nametables and moves with its own scroll does not show a sliver
    /// of itself, or of its wrapped copy, in a margin it leaves empty (Super C, the owner's movies
    /// mv9 and mv11).
    fn clips_empty_rows(&self) -> bool {
        false
    }

    /// How many of the centre's rightmost columns the decoder redraws on the rows it decodes
    /// (0 by default): a game that shows there colours of the column it is drawing next (Super
    /// Mario Bros. 3: the attributes it writes ahead of the right edge also cover the visible
    /// columns next to it). Their nametable records are replaced, and the wide picture composes
    /// those columns of the decoded rows from the records instead of the PPU's pixels.
    fn redrawn_right_columns(&self) -> i32 {
        0
    }

    /// How many of the centre's leftmost columns the decoder redraws on the rows it decodes (0
    /// by default), as [`MarginDecoder::redrawn_right_columns`] does on the right: a game that
    /// draws the column coming in at the left edge with attribute bytes that also colour the
    /// visible column next to it (Metroid scrolling left, 2). Their nametable records are
    /// replaced, and the wide picture composes those columns of the decoded rows from the
    /// records instead of the PPU's pixels.
    fn redrawn_left_columns(&self) -> i32 {
        0
    }

    /// Decodes the whole of `row`, a row the PPU did not draw: above or below the screen, in
    /// the vertical margin (its `line` is then negative or past 239, and its PPU address is the
    /// one it would have on the plane of two stacked nametables). Returns `false`, as by
    /// default, when the decoder cannot: the vertical margin then stays empty.
    fn decode_extra_row(
        &self,
        _memory: &DecoderMemory<'_>,
        _row: &BackgroundRow,
        _columns: &mut dyn Iterator<Item = i32>,
        _out: &mut Vec<DecodedTile>,
    ) -> bool {
        false
    }

    /// Whether `decode_extra_row` also covers the screen's overscan: the rows asked for then
    /// fill the vertical margin whole whatever the fine Y scroll, the screen's first and last
    /// rows (across its top or bottom edge, or ending on it) are decoded whole width (their
    /// centre too), and the 2D picture composes the screen's lines such rows cover from the
    /// records rather than the PPU's pixels. For a game that shows another row of its nametable
    /// ring there (Adventure Island scrolling vertically). Off by default: `margin_y / 8` rows
    /// each side, the screen the PPU's.
    fn covers_overscan(&self) -> bool {
        false
    }

    /// Whether, without a vertical margin, `decode_extra_row` is also asked for the side margins
    /// of the screen's first row when the PPU kept none of it (a fine Y scroll past 1, the row's
    /// line with fine Y 1 above the screen): a game that scrolls vertically with no status bar on
    /// top (Felix the Cat), whose top lines had empty margins. The row's centre stays the PPU's.
    /// Off by default.
    fn fills_first_row_margins(&self) -> bool {
        false
    }

    /// Whether the screen's top and bottom 8 lines stay hidden with a vertical margin when the
    /// host hides them without one (`video.overscan_*`): for a game whose vertical margin the
    /// decoder leaves empty, and which draws rows there a piece at a time (Mega Man, scrolling
    /// to another section). Off by default: a vertical margin shows those lines, going on past
    /// them.
    fn hides_overscan(&self) -> bool {
        false
    }

    /// With `covers_overscan`, the lines from the screen's top and bottom edges within which a
    /// captured row (starting within them at the top, ending within them at the bottom) is
    /// decoded whole width too, and composed from its records in the 2D picture: for a game whose
    /// attribute bytes for the row coming in at one edge also colour the next row, on the screen
    /// (Blaster Master, 8: a television's overscan hid it). 0 by default: the edge rows only.
    fn overscan_lines(&self) -> i32 {
        0
    }

    /// A background palette of the decoder's own for this frame (16 NES colour indices, laid out
    /// as `$3F00-$3F0F`), for the margin tiles it hands back with sub-palettes 4-7: a game that
    /// shows a neighbour of the screen in other colours than the screen's (Metroid, a room past
    /// one where the game changes the palette). `None`, as by default, when it has none.
    fn margin_palette(&self, _memory: &DecoderMemory<'_>) -> Option<[u8; 16]> {
        None
    }

    /// Sprites the game puts in a column of the centre this frame only to hide the background
    /// there (Zelda II's world map: 15 sprites at x 248 over the column it draws as it goes),
    /// which the wide picture would show as a band across its middle. Their sprite records are
    /// dropped, and the decoder redraws the centre from that column to its right edge on the rows
    /// it decodes, as with [`MarginDecoder::redrawn_right_columns`]. `None`, as by default, when
    /// there are none.
    fn masking_sprites(&self, _memory: &DecoderMemory<'_>) -> Option<MaskingSprites> {
        None
    }

    /// The game's camera across, in pixels and the fraction of a pixel past them in 256ths (read
    /// after the frame: the next picture's), for the experimental smooth scrolling
    /// (`smooth_scroll`): a camera that moves 1.3 pixels a frame shows steps of 1, 1 and 2, and
    /// the host shifts the playfield by the fraction to make them even. `None`, as by default,
    /// when the decoder does not know it.
    fn camera_position(&self, _memory: &DecoderMemory<'_>) -> Option<(i32, u8)> {
        None
    }

    /// [`MarginDecoder::camera_position`] for a game that keeps no fraction of its camera and
    /// moves it on a beat (Former Dawn: two pixels every three frames), which the decoder works
    /// out from the camera's pixels at the two reads before this one (`previous`, the last
    /// first), `None` where there was none. The camera's own reading by default.
    fn camera_position_seen(
        &self,
        memory: &DecoderMemory<'_>,
        _previous: [Option<i32>; 2],
    ) -> Option<(i32, u8)> {
        self.camera_position(memory)
    }

    /// Whether the decoder also reads the strip of a few lines between the playfield's last
    /// row the PPU kept and a split under it (a status bar), which the PPU keeps no row of (it
    /// keeps a row on the line its fine Y scroll is 1): read on one tile row down with the row
    /// above's scroll. Off by default (Super Mario Bros. 3's title screen has such a strip that
    /// is not the playfield's).
    fn decodes_split_strips(&self) -> bool {
        false
    }

    /// Whether the rows end at the raster splits the PPU saw (a second `$2006` write of a visible
    /// line changing the scroll down) and not only where the next row it kept begins: a split to
    /// a fine Y past 1 leaves its first row uncaptured (the PPU keeps a row on its fine Y 1
    /// line), which the row above, and the strip under it, would otherwise cover. The lines from
    /// such a split to the next row kept keep the PPU's centre (no redrawn columns) and empty
    /// margins. Off by default: no other decoder was checked with it.
    fn ends_rows_at_splits(&self) -> bool {
        false
    }

    /// Whether the decoder, which also reads the split strips
    /// ([`MarginDecoder::decodes_split_strips`]), reads the screen's top row when it shows from a
    /// fine Y past 1, a few lines above the first row the PPU kept: read on one tile row up with
    /// that row's scroll. Without it those lines keep empty margins. Off by default: no other
    /// decoder was checked with it.
    fn decodes_top_strip(&self) -> bool {
        false
    }

    /// The fewest rows of a frame the decoder must place for any of them to get margins: a
    /// screen that is not the game's (an intro, with the last room played still in the battery
    /// RAM) can have a blank row or two that happen to match that room, while a room shown has
    /// most of its rows placed. 0 by default: every row placed gets its margins.
    fn minimum_rows(&self) -> usize {
        0
    }

    /// Lot WIDE-PARITY: whether the decoder answers [`MarginDecoder::margin_terrain`], so that
    /// the extension's terrain port is set up for its game only. `false` by default.
    fn provides_terrain(&self) -> bool {
        false
    }

    /// Lot WIDE-PARITY: the game's own terrain of world column `column` of the area in play, as
    /// the game would hold it in its collision memory once it has built that column (for Super
    /// Mario Bros., the 13 metatiles of a 16-pixel column), for a hack whose objects live in the
    /// margins past what the game has built (the extension's terrain port, `$500D`-`$501C`).
    /// Read from `memory` at the moment of the request, mid-frame. `None`, as by default, when
    /// the decoder does not know it.
    fn margin_terrain(&self, _memory: &DecoderMemory<'_>, _column: u16) -> Option<[u8; 13]> {
        None
    }
}

/// Lot FD-SMOOTH: the camera reader of an unpatched ROM whose data (iNES header excluded) has
/// CRC-32 `crc`, for the smooth scrolling alone (`emu.smooth_scroll_ahead` takes the game's
/// camera from it instead of guessing from the scroll): no margins, no widescreen, apart from
/// [`for_rom`] so that a widened game's path stays as it was.
#[must_use]
pub fn camera_for_rom(crc: u32) -> Option<&'static dyn MarginDecoder> {
    match crc {
        former_dawn::SOURCE_CRC => Some(&former_dawn::FormerDawn),
        _ => None,
    }
}

/// The decoder made for an unpatched ROM whose data (iNES header excluded) has CRC-32 `crc`, if
/// any: a game a decoder alone widens.
#[must_use]
pub fn for_rom(crc: u32) -> Option<&'static dyn MarginDecoder> {
    match crc {
        megaman2::SOURCE_CRC | megaman2::SOURCE_CRC_EUROPE | megaman2::SOURCE_CRC_JAPAN => {
            Some(&megaman2::MegaMan2)
        }
        crc if ducktales2::CRCS.contains(&crc) => Some(&ducktales2::DuckTales2),
        smb1::SOURCE_CRC | smb1::SOURCE_CRC_EUROPE => Some(&smb1::SuperMarioBros),
        adventure_island::SOURCE_CRC | adventure_island::SOURCE_CRC_EUROPE => {
            Some(&adventure_island::USA)
        }
        adventure_island::SOURCE_CRC_JAPAN | adventure_island::SOURCE_CRC_KIDDY_SUN => {
            Some(&adventure_island::JAPAN)
        }
        ng3::SOURCE_CRC | ng3::SOURCE_CRC_JAPAN => Some(&ng3::NinjaGaiden3),
        ninjagaiden::SOURCE_CRC => Some(&ninjagaiden::NinjaGaiden),
        ninjagaiden2::SOURCE_CRC => Some(&ninjagaiden2::NinjaGaiden2),
        bioniccommando::SOURCE_CRC | bioniccommando::SOURCE_CRC_EUROPE => Some(&bioniccommando::USA),
        bioniccommando::SOURCE_CRC_JAPAN => Some(&bioniccommando::JAPAN),
        adventureisland2::SOURCE_CRC => Some(&adventureisland2::AdventureIsland2),
        powerblade::SOURCE_CRC | powerblade::SOURCE_CRC_EUROPE => Some(&powerblade::PowerBlade),
        gremlins2::SOURCE_CRC
        | gremlins2::SOURCE_CRC_EUROPE
        | gremlins2::SOURCE_CRC_EUROPE_BETA
        | gremlins2::SOURCE_CRC_JAPAN
        | gremlins2::SOURCE_CRC_USA_BETA
        | gremlins2::SOURCE_CRC_USA_FRENCH
        | gremlins2::SOURCE_CRC_USA_SPANISH => Some(&gremlins2::Gremlins2),
        buckyohare::SOURCE_CRC | buckyohare::SOURCE_CRC_EUROPE | buckyohare::SOURCE_CRC_JAPAN => {
            Some(&buckyohare::BuckyOHare)
        }
        rygar::SOURCE_CRC | rygar::SOURCE_CRC_REV1 | rygar::SOURCE_CRC_JAPAN => Some(&rygar::USA),
        rygar::SOURCE_CRC_EUROPE => Some(&rygar::EUROPE),
        battleofolympus::SOURCE_CRC => Some(&battleofolympus::BattleOfOlympus),
        battleofolympus::EUROPE_CRC => Some(&battleofolympus::BattleOfOlympus),
        battleofolympus::JAPAN_CRC => Some(&battleofolympus::BattleOfOlympus),
        dragonwarrior3::SOURCE_CRC => Some(&dragonwarrior3::DRAGON_WARRIOR_3),
        dragonwarrior3::JAPAN_CRC => Some(&dragonwarrior3::DRAGON_QUEST_3_JAPAN),
        dragonwarrior3::JAPAN_REV1_CRC => Some(&dragonwarrior3::DRAGON_QUEST_3_JAPAN_REV1),
        gijoe::SOURCE_CRC => Some(&gijoe::GIJOE),
        crc if gijoe::OTHER_CRCS.contains(&crc) => Some(&gijoe::GIJOE),
        gargoylesquest2::SOURCE_CRC
        | gargoylesquest2::SOURCE_CRC_EUROPE
        | gargoylesquest2::SOURCE_CRC_JAPAN => Some(&gargoylesquest2::GargoylesQuest2),
        superdodgeball::SOURCE_CRC
        | superdodgeball::SOURCE_CRC_VC
        | superdodgeball::SOURCE_CRC_JAPAN
        | superdodgeball::SOURCE_CRC_JAPAN_VC => {
            Some(&superdodgeball::SuperDodgeBall)
        }
        bladesofsteel::SOURCE_CRC => Some(&bladesofsteel::BLADES_OF_STEEL),
        littlenemo::SOURCE_CRC => Some(&littlenemo::USA),
        littlenemo::SOURCE_CRC_EUROPE | littlenemo::SOURCE_CRC_JAPAN => {
            Some(&littlenemo::EUROPE_JAPAN)
        }
        crc if bladesofsteel::OTHER_CRCS.contains(&crc) => Some(&bladesofsteel::BLADES_OF_STEEL),
        vice::SOURCE_CRC | vice::SOURCE_CRC_JAPAN => Some(&vice::Vice),
        metalgear::SOURCE_CRC | metalgear::SOURCE_CRC_EUROPE => Some(&metalgear::METALGEAR),
        metalgear::SOURCE_CRC_JAPAN => Some(&metalgear::METALGEAR_JAPAN),
        littlesamson::SOURCE_CRC => Some(&littlesamson::USA),
        littlesamson::EUROPE_CRC => Some(&littlesamson::EUROPE),
        littlesamson::JAPAN_CRC => Some(&littlesamson::JAPAN),
        tmnt3::SOURCE_CRC | tmnt3::SOURCE_CRC_JAPAN => Some(&tmnt3::Tmnt3),
        icehockey::SOURCE_CRC => Some(&icehockey::IceHockey),
        gauntlet::SOURCE_CRC | gauntlet::UNLICENSED_CRC => Some(&gauntlet::Gauntlet),
        maniacmansion::SOURCE_CRC
        | maniacmansion::BETA_CRC
        | maniacmansion::EUROPE_CRC
        | maniacmansion::FRANCE_CRC
        | maniacmansion::GERMANY_CRC
        | maniacmansion::ITALY_CRC
        | maniacmansion::SPAIN_CRC
        | maniacmansion::SWEDEN_CRC => Some(&maniacmansion::ManiacMansion),
        lifeforce::SOURCE_CRC => Some(&lifeforce::LIFE_FORCE),
        crc if lifeforce::OTHER_CRCS.contains(&crc) => Some(&lifeforce::LIFE_FORCE),
        lifeforce::SALAMANDER_CRC => Some(&lifeforce::SALAMANDER),
        startropics::SOURCE_CRC | startropics::SOURCE_CRC_VC => Some(&startropics::USA),
        startropics::SOURCE_CRC_EUROPE | startropics::SOURCE_CRC_EUROPE_VC => {
            Some(&startropics::EUROPE)
        }
        willow::SOURCE_CRC | willow::SOURCE_CRC_EUROPE | willow::SOURCE_CRC_JAPAN => {
            Some(&willow::Willow)
        }
        crc if kidicarus::OTHER_CRCS.contains(&crc) => Some(&kidicarus::REV1),
        kidicarus::SOURCE_CRC => Some(&kidicarus::FIRST),
        tmnt2::SOURCE_CRC => Some(&tmnt2::USA),
        tmnt2::SOURCE_CRC_EUROPE | tmnt2::SOURCE_CRC_AUSTRALIA => Some(&tmnt2::EUROPE),
        tmnt2::SOURCE_CRC_JAPAN => Some(&tmnt2::JAPAN),
        rivercityransom::SOURCE_CRC
        | rivercityransom::SOURCE_CRC_EUROPE
        | rivercityransom::SOURCE_CRC_EUROPE_VC => Some(&rivercityransom::USA),
        rivercityransom::SOURCE_CRC_JAPAN | rivercityransom::SOURCE_CRC_JAPAN_VC => {
            Some(&rivercityransom::JAPAN)
        }
        tmnt::SOURCE_CRC => Some(&tmnt::USA),
        crc if tmnt::EUROPE_CRCS.contains(&crc) => Some(&tmnt::EUROPE),
        crc if tmnt::JAPAN_CRCS.contains(&crc) => Some(&tmnt::JAPAN),
        crc if ninjagaiden::OTHER_CRCS.contains(&crc) => Some(&ninjagaiden::NinjaGaiden),
        crc if ninjagaiden2::OTHER_CRCS.contains(&crc) => Some(&ninjagaiden2::NinjaGaiden2),
        batman::SOURCE_CRC | batman::SOURCE_CRC_EUROPE => Some(&batman::USA),
        batman::SOURCE_CRC_JAPAN => Some(&batman::JAPAN),
        shatterhand::SOURCE_CRC => Some(&shatterhand::USA),
        shatterhand::SOURCE_CRC_EUROPE => Some(&shatterhand::EUROPE),
        shatterhand::SOURCE_CRC_JAPAN => Some(&shatterhand::JAPAN),
        smb2::SOURCE_CRC | smb2::SOURCE_CRC_REV1 => Some(&smb2::SuperMarioBros2),
        smb3::SOURCE_CRC => Some(&smb3::USA),
        smb3::SOURCE_CRC_JAPAN | smb3::SOURCE_CRC_JAPAN_REV1 => Some(&smb3::JAPAN),
        smb3::SOURCE_CRC_EUROPE => Some(&smb3::EUROPE),
        smb3::SOURCE_CRC_MIX => Some(&smb3::MIX),
        cityconnection::SOURCE_CRC => Some(&cityconnection::CityConnection),
        castlevania::SOURCE_CRC => Some(&castlevania::USA),
        castlevania::SOURCE_CRC_REV1 => Some(&castlevania::USA_REV1),
        castlevania::SOURCE_CRC_EUROPE => Some(&castlevania::EUROPE),
        castlevania::SOURCE_CRC_JAPAN => Some(&castlevania::JAPAN),
        castlevania::SOURCE_CRC_PC10 => Some(&castlevania::PC10),
        castlevania3::SOURCE_CRC
        | castlevania3::SOURCE_CRC_WORLD
        | castlevania3::SOURCE_CRC_USA_VC
        | castlevania3::SOURCE_CRC_EUROPE
        | castlevania3::SOURCE_CRC_EUROPE_VC => Some(&castlevania3::USA),
        castlevania3::SOURCE_CRC_JAPAN => Some(&castlevania3::JAPAN),
        dragonwarrior::SOURCE_CRC | dragonwarrior::SOURCE_CRC_REV1 => {
            Some(&dragonwarrior::DRAGON_WARRIOR)
        }
        dragonwarrior2::SOURCE_CRC => Some(&dragonwarrior2::DRAGON_WARRIOR_2),
        dragonwarrior2::SOURCE_CRC_JAPAN => Some(&dragonwarrior2::DRAGON_QUEST_2_JAPAN),
        dragonwarrior4::SOURCE_CRC => Some(&dragonwarrior4::DRAGON_WARRIOR_4),
        destinyemperor::SOURCE_CRC => Some(&destinyemperor::USA),
        destinyemperor::SOURCE_CRC_JAPAN | destinyemperor::SOURCE_CRC_JAPAN_REV1 => {
            Some(&destinyemperor::JAPAN)
        }
        dragonwarrior4::SOURCE_CRC_JAPAN | dragonwarrior4::SOURCE_CRC_JAPAN_REV1 => {
            Some(&dragonwarrior4::DRAGON_QUEST_4_JAPAN)
        }
        crystalis::SOURCE_CRC | crystalis::SOURCE_CRC_USA_EUROPE => Some(&crystalis::CRYSTALIS),
        dd2::SOURCE_CRC | dd2::SOURCE_CRC_REV1 | dd2::SOURCE_CRC_EUROPE | dd2::SOURCE_CRC_JAPAN => {
            Some(&dd2::DOUBLE_DRAGON_2)
        }
        doubledragon::SOURCE_CRC
        | doubledragon::SOURCE_CRC_JAPAN
        | doubledragon::SOURCE_CRC_EUROPE
        | doubledragon::SOURCE_CRC_EUROPE_VC => Some(&doubledragon::DOUBLE_DRAGON),
        doubledragon::SOURCE_CRC_BETA => Some(&doubledragon::DOUBLE_DRAGON_BETA),
        clashatdemonhead::SOURCE_CRC | clashatdemonhead::SOURCE_CRC_JAPAN => {
            Some(&clashatdemonhead::CLASH_AT_DEMONHEAD)
        }
        clashatdemonhead::SOURCE_CRC_JAPAN_BETA => Some(&clashatdemonhead::CLASH_AT_DEMONHEAD_BETA),
        zelda1::SOURCE_CRC
        | zelda1::SOURCE_CRC_REV1
        | zelda1::SOURCE_CRC_COLLECTORS
        | zelda1::SOURCE_CRC_GAMECUBE
        | zelda1::SOURCE_CRC_EUROPE
        | zelda1::SOURCE_CRC_EUROPE_REV1
        | zelda1::SOURCE_CRC_JAPAN => Some(&zelda1::ZELDA1),
        excitebike::SOURCE_CRC | excitebike::SOURCE_CRC_EUROPE => Some(&excitebike::Excitebike),
        tecmosuperbowl::SOURCE_CRC | tecmosuperbowl::SOURCE_CRC_JAPAN => {
            Some(&tecmosuperbowl::RELEASE)
        }
        wizardsandwarriors::SOURCE_CRC
        | wizardsandwarriors::SOURCE_CRC_REV1
        | wizardsandwarriors::SOURCE_CRC_EUROPE => {
            Some(&wizardsandwarriors::WIZARDSANDWARRIORS)
        }
        wizardsandwarriors::SOURCE_CRC_JAPAN => Some(&wizardsandwarriors::ELROND),
        wizardsandwarriors::SOURCE_CRC_BETA => Some(&wizardsandwarriors::TALE_ENE),
        tecmosuperbowl::SOURCE_CRC_BETA => {
            Some(&tecmosuperbowl::BETA)
        }
        ff1::SOURCE_CRC | ff1::SOURCE_CRC_JAPAN | ff1::SOURCE_CRC_JAPAN_REV1 => {
            Some(&ff1::FinalFantasy)
        }
        metalforce::SOURCE_CRC => Some(&metalforce::MetalForce),
        metalstorm::SOURCE_CRC | metalstorm::SOURCE_CRC_JAPAN => Some(&metalstorm::MetalStorm),
        felix::SOURCE_CRC | felix::SOURCE_CRC_EUROPE => Some(&felix::Felix),
        blastermaster::SOURCE_CRC => Some(&blastermaster::USA),
        blastermaster::SOURCE_CRC_JAPAN => Some(&blastermaster::JAPAN),
        blastermaster::SOURCE_CRC_EUROPE => Some(&blastermaster::EUROPE),
        megaman1::SOURCE_CRC | megaman1::SOURCE_CRC_EUROPE | megaman1::SOURCE_CRC_JAPAN => {
            Some(&megaman1::MegaMan1)
        }
        megaman3::SOURCE_CRC => Some(&megaman3::MEGAMAN3),
        crc if megaman3::OTHER_CRCS.contains(&crc) => Some(&megaman3::MEGAMAN3),
        megaman3::SOURCE_CRC_EUROPE_REV1 => Some(&megaman3::MEGAMAN3_EUROPE_REV1),
        megaman4::SOURCE_CRC | megaman4::SOURCE_CRC_REV1 => Some(&megaman4::MEGAMAN4),
        crc if megaman4::OTHER_CRCS.contains(&crc) => Some(&megaman4::MEGAMAN4),
        megaman5::SOURCE_CRC | megaman5::SOURCE_CRC_JAPAN => Some(&megaman5::MEGAMAN5),
        megaman5::SOURCE_CRC_EUROPE => Some(&megaman5::MEGAMAN5_EUROPE),
        megaman6::SOURCE_CRC | megaman6::SOURCE_CRC_JAPAN => Some(&megaman6::MegaMan6),
        metroid::SOURCE_CRC | metroid::SOURCE_CRC_EUROPE => Some(&metroid::Metroid),
        chipndale::SOURCE_CRC
        | chipndale::SOURCE_CRC_EUROPE
        | chipndale::SOURCE_CRC_JAPAN
        | chipndale::SOURCE_CRC_WORLD => Some(&chipndale::ChipNDale),
        journeytosilius::SOURCE_CRC
        | journeytosilius::SOURCE_CRC_EUROPE
        | journeytosilius::SOURCE_CRC_JAPAN => Some(&journeytosilius::JourneyToSilius),
        goonies2::SOURCE_CRC => Some(&goonies2::USA),
        goonies2::SOURCE_CRC_EUROPE => Some(&goonies2::EUROPE),
        goonies2::SOURCE_CRC_JAPAN => Some(&goonies2::JAPAN),
        kungfu::SOURCE_CRC => Some(&kungfu::KungFu),
        gradius::SOURCE_CRC | gradius::EUROPE_CRC | gradius::JAPAN_CRC => Some(&gradius::GRADIUS),
        kage::SOURCE_CRC => Some(&kage::Kage),
        lotw::SOURCE_CRC => Some(&lotw::Lotw),
        kirby::SOURCE_CRC => Some(&kirby::Kirby),
        crc if kirby::OTHER_CRCS.contains(&crc) => Some(&kirby::Kirby),
        ducktales::SOURCE_CRC | ducktales::SOURCE_CRC_EUROPE => Some(&ducktales::USA),
        ducktales::SOURCE_CRC_JAPAN => Some(&ducktales::JAPAN),
        shadow_of_the_ninja::SOURCE_CRC | shadow_of_the_ninja::SOURCE_CRC_VC => {
            Some(&shadow_of_the_ninja::USA)
        }
        shadow_of_the_ninja::SOURCE_CRC_JAPAN => Some(&shadow_of_the_ninja::JAPAN),
        shadow_of_the_ninja::SOURCE_CRC_EUROPE => Some(&shadow_of_the_ninja::EUROPE),
        faxanadu::SOURCE_CRC
        | faxanadu::SOURCE_CRC_REV1
        | faxanadu::SOURCE_CRC_EUROPE
        | faxanadu::SOURCE_CRC_JAPAN => Some(&faxanadu::Faxanadu),
        jackiechan::SOURCE_CRC | jackiechan::SOURCE_CRC_EUROPE | jackiechan::SOURCE_CRC_JAPAN => {
            Some(&jackiechan::JackieChan)
        }
        contra::SOURCE_CRC | contra::SOURCE_CRC_EUROPE => Some(&contra::Contra),
        superc::SOURCE_CRC | superc::SOURCE_CRC_WORLD | superc::SOURCE_CRC_WORLD_KCS => {
            Some(&superc::USA)
        }
        superc::SOURCE_CRC_PROBOTECTOR | superc::SOURCE_CRC_PROBOTECTOR_WORLD => {
            Some(&superc::PROBOTECTOR)
        }
        superc::SOURCE_CRC_JAPAN => Some(&superc::JAPAN),
        rcproam::SOURCE_CRC => Some(&rcproam::USA),
        rcproam::EUROPE_CRC => Some(&rcproam::EUROPE),
        rcproam::REV1_CRC => Some(&rcproam::REV1),
        rcproam::EUROPE_REV1_CRC => Some(&rcproam::EUROPE_REV1),
        mightyfinalfight::SOURCE_CRC
        | mightyfinalfight::SOURCE_CRC_EUROPE
        | mightyfinalfight::SOURCE_CRC_JAPAN => {
            Some(&mightyfinalfight::MightyFinalFight)
        }
        darkwingduck::SOURCE_CRC
        | darkwingduck::SOURCE_CRC_EUROPE
        | darkwingduck::SOURCE_CRC_AFTERNOON => Some(&darkwingduck::USA),
        darkwingduck::SOURCE_CRC_GERMANY => Some(&darkwingduck::GERMANY),
        ironsword::SOURCE_CRC | ironsword::SOURCE_CRC_EUROPE => Some(&ironsword::IRONSWORD),
        ghostsngoblins::SOURCE_CRC
        | ghostsngoblins::SOURCE_CRC_EUROPE
        | ghostsngoblins::SOURCE_CRC_JAPAN => Some(&ghostsngoblins::GhostsNGoblins),
        _ => None,
    }
}

/// The decoder made for the ROM a built-in patch named `patch` applies to, if any.
#[must_use]
pub fn for_patch(patch: &str) -> Option<&'static dyn MarginDecoder> {
    match patch {
        crate::builtin_patches::ZELDA2_USA
        | crate::builtin_patches::ZELDA2_EUROPE
        | crate::builtin_patches::ZELDA2_EUROPE_REV1
        | crate::builtin_patches::ZELDA2_EUROPE_REV2
        | crate::builtin_patches::ZELDA2_USA_MMC5 => Some(&zelda2::Zelda2),
        crate::builtin_patches::MEGAMAN2_USA
        | crate::builtin_patches::MEGAMAN2_EUROPE
        | crate::builtin_patches::ROCKMAN2_JAPAN => Some(&megaman2::MegaMan2),
        crate::builtin_patches::SMB1_WORLD
        | crate::builtin_patches::SMB1_EUROPE
        | crate::builtin_patches::SMB1_EUROPE_NTSC => Some(&smb1::SuperMarioBros),
        crate::builtin_patches::ADVENTURE_ISLAND_USA
        | crate::builtin_patches::ADVENTURE_ISLAND_EUROPE => Some(&adventure_island::USA),
        crate::builtin_patches::ADVENTURE_ISLAND_JAPAN
        | crate::builtin_patches::ADVENTURE_ISLAND_KIDDY_SUN => Some(&adventure_island::JAPAN),
        crate::builtin_patches::EXCITEBIKE | crate::builtin_patches::EXCITEBIKE_EUROPE => {
            Some(&excitebike::Excitebike)
        }
        crate::builtin_patches::NG3_USA | crate::builtin_patches::NG3_JAPAN => {
            Some(&ng3::NinjaGaiden3)
        }
        crate::builtin_patches::NINJAGAIDEN2_USA
        | crate::builtin_patches::NINJAGAIDEN2_VC
        | crate::builtin_patches::NINJAGAIDEN2_SAMPLE
        | crate::builtin_patches::NINJAGAIDEN2_EUROPE
        | crate::builtin_patches::NINJAGAIDEN2_JAPAN => {
            Some(&ninjagaiden2::NinjaGaiden2)
        }
        crate::builtin_patches::BATMAN_USA | crate::builtin_patches::BATMAN_EUROPE => {
            Some(&batman::USA)
        }
        crate::builtin_patches::BATMAN_JAPAN => Some(&batman::JAPAN),
        crate::builtin_patches::FELIX_USA | crate::builtin_patches::FELIX_EUROPE => {
            Some(&felix::Felix)
        }
        crate::builtin_patches::CONTRA_USA
        | crate::builtin_patches::PROBOTECTOR_EUROPE
        | crate::builtin_patches::PROBOTECTOR_EUROPE_NTSC => Some(&contra::Contra),
        crate::builtin_patches::SHATTERHAND_USA => Some(&shatterhand::USA),
        crate::builtin_patches::SHATTERHAND_EUROPE => Some(&shatterhand::EUROPE),
        crate::builtin_patches::SOLBRAIN_JAPAN => Some(&shatterhand::JAPAN),
        crate::builtin_patches::SHADOW_OF_THE_NINJA_USA => Some(&shadow_of_the_ninja::USA),
        crate::builtin_patches::YAMI_NO_SHIGOTONIN_KAGE_JAPAN => Some(&shadow_of_the_ninja::JAPAN),
        crate::builtin_patches::BLUE_SHADOW_EUROPE => Some(&shadow_of_the_ninja::EUROPE),
        crate::builtin_patches::SMB2_USA | crate::builtin_patches::SMB2_USA_REV1 => {
            Some(&smb2::SuperMarioBros2)
        }
        crate::builtin_patches::SMB3_USA => Some(&smb3::USA),
        crate::builtin_patches::SMB3MIX => Some(&smb3::MIX),
        crate::builtin_patches::KIRBY_USA_REV1
        | crate::builtin_patches::KIRBY_USA
        | crate::builtin_patches::KIRBY_CANADA
        | crate::builtin_patches::KIRBY_JAPAN
        | crate::builtin_patches::KIRBY_EUROPE
        | crate::builtin_patches::KIRBY_EUROPE_NTSC
        | crate::builtin_patches::KIRBY_GERMANY => Some(&kirby::Kirby),
        crate::builtin_patches::SMB3_JAPAN | crate::builtin_patches::SMB3_JAPAN_REV1 => {
            Some(&smb3::JAPAN)
        }
        crate::builtin_patches::SMB3_EUROPE | crate::builtin_patches::SMB3_EUROPE_NTSC => {
            Some(&smb3::EUROPE)
        }
        crate::builtin_patches::CITYCONNECTION_USA => Some(&cityconnection::CityConnection),
        crate::builtin_patches::CASTLEVANIA_USA => Some(&castlevania::USA),
        crate::builtin_patches::CASTLEVANIA_USA_REV1 => Some(&castlevania::USA_REV1),
        crate::builtin_patches::CASTLEVANIA_EUROPE
        | crate::builtin_patches::CASTLEVANIA_EUROPE_NTSC => Some(&castlevania::EUROPE),
        crate::builtin_patches::AKUMAJOU_DRACULA_JAPAN => Some(&castlevania::JAPAN),
        crate::builtin_patches::CASTLEVANIA_PC10 => Some(&castlevania::PC10),
        crate::builtin_patches::FINAL_FANTASY_USA | crate::builtin_patches::FINAL_FANTASY_JAPAN => {
            Some(&ff1::FinalFantasy)
        }
        crate::builtin_patches::METALFORCE_KOREA => Some(&metalforce::MetalForce),
        crate::builtin_patches::DUCKTALES_USA
        | crate::builtin_patches::DUCKTALES_EUROPE
        | crate::builtin_patches::DUCKTALES_EUROPE_NTSC => Some(&ducktales::USA),
        crate::builtin_patches::DUCKTALES_JAPAN => Some(&ducktales::JAPAN),
        crate::builtin_patches::FAXANADU_USA
        | crate::builtin_patches::FAXANADU_EUROPE
        | crate::builtin_patches::FAXANADU_EUROPE_NTSC
        | crate::builtin_patches::FAXANADU_JAPAN => Some(&faxanadu::Faxanadu),
        crate::builtin_patches::JOURNEYTOSILIUS_USA
        | crate::builtin_patches::JOURNEYTOSILIUS_EUROPE
        | crate::builtin_patches::RAFWORLD_JAPAN => Some(&journeytosilius::JourneyToSilius),
        crate::builtin_patches::BLASTERMASTER_USA => Some(&blastermaster::USA),
        crate::builtin_patches::DUCKTALES2_USA
        | crate::builtin_patches::DUCKTALES2_EUROPE
        | crate::builtin_patches::DUCKTALES2_FRANCE
        | crate::builtin_patches::DUCKTALES2_GERMANY
        | crate::builtin_patches::DUCKTALES2_JAPAN => Some(&ducktales2::DuckTales2),
        crate::builtin_patches::BLASTERMASTER_JAPAN => Some(&blastermaster::JAPAN),
        crate::builtin_patches::BLASTERMASTER_EUROPE
        | crate::builtin_patches::BLASTERMASTER_EUROPE_NTSC => Some(&blastermaster::EUROPE),
        crate::builtin_patches::CHIPNDALE_USA | crate::builtin_patches::CHIPNDALE_EUROPE => {
            Some(&chipndale::ChipNDale)
        }
        crate::builtin_patches::MEGAMAN1_USA
        | crate::builtin_patches::MEGAMAN1_EUROPE
        | crate::builtin_patches::MEGAMAN1_EUROPE_NTSC => Some(&megaman1::MegaMan1),
        crate::builtin_patches::MEGAMAN3_USA
        | crate::builtin_patches::ROCKMAN3_JAPAN
        | crate::builtin_patches::MEGAMAN3_EUROPE
        | crate::builtin_patches::MEGAMAN3_EUROPE_NTSC => Some(&megaman3::MEGAMAN3),
        crate::builtin_patches::MEGAMAN3_EUROPE_REV1
        | crate::builtin_patches::MEGAMAN3_EUROPE_REV1_NTSC => {
            Some(&megaman3::MEGAMAN3_EUROPE_REV1)
        }
        crate::builtin_patches::MEGAMAN4_USA
        | crate::builtin_patches::MEGAMAN4_USA_REV1
        | crate::builtin_patches::MEGAMAN4_EUROPE => Some(&megaman4::MEGAMAN4),
        crate::builtin_patches::MEGAMAN5_USA => Some(&megaman5::MEGAMAN5),
        crate::builtin_patches::MEGAMAN5_EUROPE => Some(&megaman5::MEGAMAN5_EUROPE),
        crate::builtin_patches::MEGAMAN6_USA | crate::builtin_patches::ROCKMAN6_JAPAN => {
            Some(&megaman6::MegaMan6)
        }
        crate::builtin_patches::METROID_USA | crate::builtin_patches::METROID_EUROPE => {
            Some(&metroid::Metroid)
        }
        crate::builtin_patches::JACKIECHAN_USA
        | crate::builtin_patches::JACKIECHAN_EUROPE
        | crate::builtin_patches::JACKIECHAN_JAPAN => Some(&jackiechan::JackieChan),
        crate::builtin_patches::GHOSTSNGOBLINS_USA
        | crate::builtin_patches::GHOSTSNGOBLINS_EUROPE
        | crate::builtin_patches::GHOSTSNGOBLINS_EUROPE_NTSC
        | crate::builtin_patches::MAKAIMURA_JAPAN => Some(&ghostsngoblins::GhostsNGoblins),
        _ => None,
    }
}

/// The value congruent to `ring_position` modulo `ring` nearest to `estimate` (ties to the
/// lower one): picks which instance of a wrapping coordinate an estimate stands for.
#[must_use]
pub fn resolve_ring(ring_position: i32, ring: i32, estimate: i32) -> i32 {
    let base = estimate - (estimate - ring_position).rem_euclid(ring);
    let up = base + ring;
    if estimate - base <= up - estimate {
        base
    } else {
        up
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rings_resolve_to_the_nearest_instance() {
        assert_eq!(resolve_ring(10, 512, 0), 10);
        assert_eq!(resolve_ring(500, 512, 0), -12);
        assert_eq!(resolve_ring(10, 512, 600), 522);
        assert_eq!(resolve_ring(0, 256, 128), 0);
    }

    #[test]
    fn rows_read_the_ppu_address() {
        let row = BackgroundRow {
            line: 33,
            v: 0x1000 | 0x0800 | 0x0400 | (5 << 5) | 3,
            fine_x: 6,
        };
        assert_eq!(row.coarse_x(), 3);
        assert_eq!(row.coarse_y(), 5);
        assert_eq!(row.nametable_x(), 1);
        assert_eq!(row.nametable_y(), 1);
        assert_eq!(row.ring_x(), 256 + 24 + 6);
    }
}
