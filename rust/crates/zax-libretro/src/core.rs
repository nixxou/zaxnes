//! The game in play, in safe Rust: the NES core of `zax-nes` driven one frame at a time, its
//! picture turned into pixels, its sound into 16-bit stereo, its states and memories handed out
//! as the libretro API asks for them. The C side ([`crate::ffi`]) only moves data in and out.

use crate::overscan::Overscan;
use zax_nes::builtin_patches::HackOption;
use zax_nes::input::{ControllerPortType, ZapperPosition};
use zax_nes::ppu::SpriteLimit;
use zax_nes::{NesCore, NesRegion, RegionTiming};
use zax_ports::{GamePorts, PortDevice, PortInputs, PortPlan};

/// The sample rate the core makes its sound at.
pub const SAMPLE_RATE: i32 = 48_000;
/// The bytes at the end of a state for the 120 Hz scrolling: whether the picture between two
/// frames is owed, and its shift.
const HALF_BYTES: usize = 5;

/// How many pixels the picture has for each NES pixel across with the 120 Hz scrolling on, so
/// that the playfield slides by quarters of a pixel.
pub const SMOOTH_SCALE: u32 = 4;
/// The widest picture: the NES's 256 pixels and the widest margins on each side, at the scale
/// of the 120 Hz scrolling.
pub const MAX_WIDTH: u32 = (256 + 2 * zax_nes::wide::MAX_MARGIN.unsigned_abs()) * SMOOTH_SCALE;
/// The widest the 3D is drawn at (the frontend's `MAX_3D`): a wider shape loses height.
pub const MAX_3D_WIDTH: u32 = 3840;
/// The tallest picture: 240 lines and the tallest margins above and below.
pub const MAX_HEIGHT: u32 = 240 + 2 * zax_nes::wide::MAX_VERTICAL_MARGIN.unsigned_abs();

/// The region the game runs in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RegionChoice {
    /// The one the ROM's header says.
    #[default]
    Auto,
    /// A region forced.
    Forced(NesRegion),
}

/// What the core options of the frontend set.
#[derive(Debug, Clone, PartialEq)]
#[allow(clippy::struct_excessive_bools)] // One per core option.
pub struct Options {
    /// The widescreen hack of the game, when it has one: its patch runs and the picture widens.
    pub widescreen: bool,
    /// The shape of the widened picture, width over height (16:9 = 1.777...).
    pub ratio: f32,
    /// The advanced mode of a patch that has one.
    pub advanced: bool,
    /// The region.
    pub region: RegionChoice,
    /// The eight sprites a line.
    pub sprite_limit: SpriteLimit,
    /// The palette of the NES colours, by its index (`zax_engine3d::palette`).
    pub palette: u8,
    /// The options of the game's hack the player turned on or off, by key; the others keep
    /// their default.
    pub hacks: Vec<(String, bool)>,
    /// The 3D of a game that has a profile, drawn with the frontend's OpenGL (at the next load).
    pub three_d: bool,
    /// The size the 3D is drawn at (at the next load).
    pub resolution: (u32, u32),
    /// The shape of the 3D picture (its width follows from the resolution's height).
    pub three_d_aspect: ThreeDAspect,
    /// Lot SBS (LIBRETRO-MORE): the 3D seen by two eyes, 0 off, 1 Half SBS, 2 Full SBS.
    pub sbs_3d: u8,
    /// How far apart the eyes are, 1 about 2 degrees each side of the camera.
    pub sbs_strength: f32,
    /// A Famicom 3D System game's two pictures in 2D, 0 the left one alone, 1 Half, 2 Full.
    pub sbs_famicom: u8,
    /// The game's Mesen HD pack, in 2D (lot LIBRETRO-MORE).
    pub hd_pack: bool,
    /// The render settings of the 3D (at once).
    pub render: crate::three_d::RenderOptions,
    /// The console's settings: core variant and hardware (most at the next load).
    pub machine: crate::machine::Machine,
    /// The picture's settings: television, composite signal, emphasis in 3D.
    pub picture: crate::picture::Picture,
    /// A crosshair where a Zapper is aimed (2D).
    pub zapper_crosshair: bool,
    /// `emu.mxm_flicker_fix` as its frame blend: the 2D frames of the games on the boards that
    /// alternate two pictures (MXM) mixed with the one before.
    pub mxm_flicker_fix: bool,
    /// The adapter for players three and four (the application's "Four players"): Auto for the
    /// games the game database names one for.
    pub four_players: zax_ports::FourPlayers,
    /// LIBRETRO-PORTABLE L1: what aims the Zapper of each port.
    pub zapper_aim: [crate::ports::ZapperAim; 2],
    /// The heights of the picture a relative stick's sight crosses in a second, held all the way.
    pub stick_speed: f32,
    /// The stick's dead zone, 0 to 0.5.
    pub stick_dead_zone: f32,
    /// LIBRETRO-PORTABLE L3: the Famicom expansion port's accessories of the games made for
    /// them (`crate::expansion`), plugged; off, those games have their pads.
    pub expansion_accessories: bool,
    /// LIBRETRO-PORTABLE L4: R.O.B. in front of the screen for the games made for it (Gyromite,
    /// Stack-Up), drawn on the right of the 2D picture.
    pub rob: bool,
    /// The robot's room (floor, walls, television); off, a plain dark floor.
    pub rob_room: bool,
    /// The robot's arm turns left for right (the application's `video.rob_invert_turn`).
    pub rob_invert: bool,
    /// LIBRETRO-PORTABLE L2: the sight of each port's Zapper, a file of the `crosshairs` folder
    /// (`crate::sights`); empty for the cross.
    pub zapper_sight: [String; 2],
    /// The application's optimised Lua paths, `unsafe` code (at the next load).
    pub optimized_lua: bool,
    /// `video.widescreen_extra`: the share of the width, in percent, the margins grow by beyond
    /// the ratio, and the height as much, so that the 3D objects at the edges are whole.
    pub extra_percent: u16,
    /// `video.widescreen_strict_edges`: a band of the wider picture the game stopped drawing
    /// leaves its shapes unfinished in 3D.
    pub strict_edges: bool,
    /// The sides a television did not show, left out: top, bottom, left, right, in pixels. The
    /// left and right ones only without a widescreen margin.
    pub overscan: [u8; 4],
    /// Lot SCALING (`zaxnes_pixel_aspect`): the shape of a console pixel, 0 the console's for
    /// the region (as the application's Auto), 1 8:7, 2 square.
    pub pixel_aspect: u8,
    /// The widescreen hack of another version of the game forced on a ROM it is not made for
    /// (at the next load).
    pub force_patch: bool,
    /// The 2D at twice the game's frame rate, for a display at 120 Hz: between two frames the
    /// playfield is drawn half way along the camera's motion (the application's experimental
    /// smooth scrolling: the camera a game's hack reports, its `smooth_scroll` aid).
    pub smooth_120: bool,
    /// With `smooth_120`, the motion of any game found by running a frame ahead
    /// (`emu.smooth_scroll_ahead`), when its hack does not report its camera.
    pub smooth_ahead: bool,
    /// With `smooth_120`, the 3D scene slides as well (`emu.smooth_scroll_3d`).
    pub smooth_3d: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            // Off by default, as the option's declaration (owner, 2026-12-31).
            widescreen: false,
            ratio: 16.0 / 9.0,
            advanced: true,
            region: RegionChoice::Auto,
            sprite_limit: SpriteLimit::Kept,
            palette: 0,
            hacks: Vec::new(),
            three_d: true,
            resolution: (1280, 720),
            three_d_aspect: ThreeDAspect::Wide,
            sbs_3d: 0,
            sbs_strength: 1.0,
            sbs_famicom: 1,
            hd_pack: false,
            render: crate::three_d::RenderOptions::default(),
            machine: crate::machine::Machine::default(),
            picture: crate::picture::Picture::default(),
            zapper_crosshair: true,
            mxm_flicker_fix: true,
            four_players: zax_ports::FourPlayers::Auto,
            zapper_aim: [crate::ports::ZapperAim::LightGun; 2],
            stick_speed: 1.0,
            stick_dead_zone: 0.15,
            zapper_sight: [String::new(), String::new()],
            expansion_accessories: true,
            rob: true,
            rob_room: true,
            rob_invert: false,
            optimized_lua: false,
            extra_percent: 0,
            strict_edges: false,
            overscan: [0; 4],
            pixel_aspect: 2,
            force_patch: false,
            smooth_120: false,
            smooth_ahead: true,
            smooth_3d: false,
        }
    }
}

/// What a change of options did that the frontend must be told.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Changed {
    /// The picture's size or shape changed.
    pub geometry: bool,
    /// The frame rate changed (another region).
    pub timing: bool,
    /// The game's hack options changed (the widescreen switched): declare them again.
    pub hack_options: bool,
}

/// The shape of the 3D picture.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThreeDAspect {
    /// 16:9, as the core has always drawn it.
    #[default]
    Wide,
    /// 4:3, for bezels made for it and CRTs.
    FourThree,
    /// The widescreen ratio for a game it widens, 4:3 for the others.
    Widescreen,
}

/// The game in play.
#[allow(clippy::struct_excessive_bools)] // States of the frame, each its own switch.
pub struct Core {
    nes: NesCore,
    detected_region: NesRegion,
    options: Options,
    indices: Vec<u8>,
    /// The colour emphasis of every pixel of `indices` (PPUMASK bits 5-7 as 0-7), empty for a
    /// frame without any (lot FIDPLUS-D2b).
    emphasis: Vec<u8>,
    frame: Vec<u32>,
    width: u32,
    height: u32,
    mono: Vec<f32>,
    audio: Vec<i16>,
    /// Whether a frame has run since the options last changed the picture: its size is then
    /// the picture's, which a game may make narrower than the options ask (its hack's widest).
    framed: bool,
    /// The size the frontend was last told.
    announced: (u32, u32),
    /// The 3D of the game, when it has a profile and the frontend draws it.
    three_d: Option<crate::three_d::ThreeD>,
    /// The sprites that move with the camera, not shifted with the playfield (120 Hz).
    overlay: Vec<u8>,
    /// With the 120 Hz scrolling, the second picture of the frame is due: its shift, and the
    /// sound the first left for it.
    half: Option<f32>,
    second_sound: Vec<i16>,
    /// The smooth scrolling's camera motion of the frame just run, in pixels.
    smooth_motion: f32,
    /// Lot SBS: which eye a Famicom 3D System game's frames are for.
    stereo: zax_engine3d::stereo::StereoTracker,
    /// The picture of each eye (0RGB) and its size, kept while such a game alternates them.
    eyes: [Vec<u32>; 2],
    eye_sizes: [(u32, u32); 2],
    /// Both eyes side by side, twice as wide.
    sbs_frame: Vec<u32>,
    /// The game's HD pack, and what it is looked for by: the ROM's name, data CRC, CHR ROM.
    hd: crate::hd_pack::HdPacks,
    rom_name: String,
    data_crc: u32,
    chr_rom: Vec<u8>,
    hd_looked: bool,
    /// The colour indexes (still sprites left out) of the frame before and of the frame just
    /// run, 256 wide, for the smooth scrolling's edge (owner rule, 2026-11-28, as the app).
    edge_frames: [Vec<u8>; 2],
    /// The rows of the picture of the frame just run (120 Hz).
    rows: u32,
    /// The composite signal's decoder, and the picture it decodes (RGB).
    composite: zax_nes::composite::RowDecoder,
    rgb: Vec<u8>,
    /// The device the frontend plugged into each port, `None` for its "Auto" (lot CONTROLLER,
    /// phase P7): the player's choice of `zax_ports::resolve`.
    chosen: [Option<PortDevice>; 2],
    /// Where each Zapper's pointer is on the 3D picture, 0 to 1 across and down.
    pointers: [Option<(f32, f32)>; 2],
    /// Where each Zapper is aimed, which the console asks once a frame.
    aim: std::sync::Arc<std::sync::Mutex<[ZapperPosition; 2]>>,
    /// The last 2D picture shown: its left and top in the full picture, its size, and the full
    /// picture's width and height (the aim of a Zapper is read on it).
    shown_area: (u32, u32, u32, u32, u32, u32),
    /// The frontend's cheats (lot CHEATS, `retro_cheat_set`): its index, on or off, its codes.
    cheats: std::collections::BTreeMap<u32, zax_cheats::Cheat>,
    /// The RAM writes of the cheats that are on, before every frame.
    ram_cheats: Vec<zax_cheats::RamWrite>,
    /// Lot FNS-MODEM: the Famicom Network System modem's connection.
    fns: crate::fns::FnsLink,
    /// The flicker fix (`Options::mxm_flicker_fix`): whether the board alternates two pictures,
    /// read at the load, and the 2D frame before, unmixed.
    dithering_board: bool,
    previous_frame: Vec<u32>,
    /// Where the Arkanoid paddle's knob is, 0 to 1 (release audit, 2026-12-19).
    knob: f32,
    /// LIBRETRO-PORTABLE L1: where each port's stick sight is, 0 to 1 across and down.
    stick_sights: [[f32; 2]; 2],
    /// LIBRETRO-PORTABLE L4: R.O.B. and its set, while the game stands it in front of the
    /// screen; its view (camera, hand); the picture shown with it (the game's on the left, the
    /// robot's on the right) and its size; where the pointer went down, for a drag.
    rob: Option<(zax_ports::RobSet, zax_nes::rob::Rob)>,
    rob_view: zax_rob_view::view::RobotView,
    rob_frame: Vec<u32>,
    /// LIBRETRO-PORTABLE L8: the cards known for the game, built in then the player's.
    barcode_cards: Vec<zax_gamedb::barcodes::KnownCode>,
    rob_size: (u32, u32),
    rob_pointer: Option<([f32; 2], bool)>,
    rob_view_pressed: bool,
    rob_drag: Option<[f32; 2]>,
    /// LIBRETRO-PORTABLE L5: the game's keyboard, tape player and computer mice
    /// (`zax_ports::keyboards::devices_of`, as the application chooses them).
    keyboard: zax_ports::keyboards::KeyboardDevices,
}

impl Core {
    /// Loads `image` (an iNES file) named `name`, its hack as `options` say.
    ///
    /// # Errors
    ///
    /// The reason the ROM is refused.
    pub fn load(image: &[u8], name: &str, options: Options) -> Result<Self, String> {
        let mut nes = NesCore::new();
        options.machine.apply_before_load(&mut nes);
        nes.set_builtin_patches(options.widescreen);
        nes.set_advanced_patches(options.advanced);
        if options.force_patch {
            let stem = std::path::Path::new(name)
                .file_stem()
                .map_or_else(String::new, |stem| stem.to_string_lossy().into_owned());
            nes.set_forced_patch(zax_nes::builtin_patches::for_game_name(&stem));
        }
        let result = nes.load_rom(image, name);
        if !result.success {
            return Err(result
                .error
                .unwrap_or_else(|| "the ROM is not supported".to_owned()));
        }
        nes.set_sample_rate(SAMPLE_RATE)
            .map_err(|error| format!("{error:?}"))?;
        // A battery RAM the frontend writes into stays when the game resets.
        let battery = nes.export_battery_ram().to_vec();
        if !battery.is_empty() {
            nes.import_battery_ram(&battery);
        }
        let mut core = Self {
            nes,
            detected_region: result.region,
            options: Options::default(),
            indices: Vec::new(),
            emphasis: Vec::new(),
            frame: Vec::new(),
            width: 256,
            height: 240,
            mono: Vec::new(),
            audio: Vec::new(),
            framed: false,
            announced: (256, 240),
            three_d: None,
            overlay: Vec::new(),
            half: None,
            second_sound: Vec::new(),
            smooth_motion: 0.0,
            stereo: zax_engine3d::stereo::StereoTracker::default(),
            eyes: [Vec::new(), Vec::new()],
            eye_sizes: [(0, 0); 2],
            sbs_frame: Vec::new(),
            hd: crate::hd_pack::HdPacks::default(),
            rom_name: name.to_owned(),
            data_crc: zax_nes::builtin_patches::data_crc(image),
            chr_rom: crate::hd_pack::chr_rom(image).to_vec(),
            hd_looked: false,
            edge_frames: [Vec::new(), Vec::new()],
            rows: 240,
            composite: zax_nes::composite::RowDecoder::default(),
            rgb: Vec::new(),
            chosen: [None; 2],
            pointers: [None; 2],
            aim: std::sync::Arc::new(std::sync::Mutex::new([ZapperPosition::OFF_SCREEN; 2])),
            shown_area: (0, 0, 256, 240, 256, 240),
            cheats: std::collections::BTreeMap::new(),
            ram_cheats: Vec::new(),
            fns: crate::fns::FnsLink::default(),
            dithering_board: false,
            previous_frame: Vec::new(),
            knob: 0.5,
            stick_sights: [[0.5, 0.5]; 2],
            rob: None,
            rob_view: zax_rob_view::view::RobotView::default(),
            rob_frame: Vec::new(),
            barcode_cards: zax_gamedb::barcodes::known(zax_nes::builtin_patches::data_crc(image)),
            rob_size: (0, 0),
            rob_pointer: None,
            rob_view_pressed: false,
            rob_drag: None,
            keyboard: zax_ports::keyboards::KeyboardDevices::default(),
        };
        core.keyboard =
            zax_ports::keyboards::devices_of(Some(&core.nes), Some(core.data_crc));
        core.dithering_board = core.nes.cartridge().is_some_and(|cartridge| {
            board_dithers(cartridge.mapper_number(), cartridge.rom().header().submapper)
        });
        let aim = std::sync::Arc::clone(&core.aim);
        core.nes
            .set_zapper_position_source(Some(Box::new(move |port| {
                aim.lock()
                    .ok()
                    .and_then(|aims| aims.get(port).copied())
                    .unwrap_or(ZapperPosition::OFF_SCREEN)
            })));
        core.options.widescreen = options.widescreen;
        core.options.advanced = options.advanced;
        core.set_options(options);
        core.announced = core.picture_size();
        core.apply_ports();
        Ok(core)
    }

    /// Plays the game in 3D with `profile` (its tiles resolved by `tiles` for a "3dh" one): its
    /// scripts start and the machine resets. `log` receives what the scripts print.
    ///
    /// # Errors
    ///
    /// Why the scripts or the profile were refused; the game then stays in 2D.
    pub fn start_three_d(
        &mut self,
        profile: &zax_profiles::profile::GameProfile,
        tiles: Option<zax_profiles::hash::tiles::TileResolver>,
        log: fn(&str),
    ) -> Result<(), String> {
        self.three_d = Some(crate::three_d::ThreeD::start(
            &mut self.nes,
            profile,
            tiles,
            &self.options.render,
            self.options.optimized_lua,
            log,
        )?);
        // The profile's Start hook may have asked for its devices (`Setting:SetInputType`):
        // they hold where no stronger source speaks.
        self.apply_ports();
        self.frame_three_d();
        Ok(())
    }

    /// Back to 2D (the frontend cannot draw the 3D).
    pub fn stop_three_d(&mut self) {
        self.three_d = None;
        self.apply_ports();
    }

    /// The 3D of the game, while it plays in 3D.
    pub fn three_d_mut(&mut self) -> Option<&mut crate::three_d::ThreeD> {
        self.three_d.as_mut()
    }

    /// Whether the game plays in 3D.
    #[must_use]
    pub const fn is_three_d(&self) -> bool {
        self.three_d.is_some()
    }

    /// The options in force.
    #[must_use]
    pub const fn options(&self) -> &Options {
        &self.options
    }

    /// Puts `options` in force; says what the frontend must be told.
    pub fn set_options(&mut self, options: Options) -> Changed {
        let mut changed = Changed::default();
        let region = self.region_of(options.region);
        if region != self.nes.region() {
            self.nes.set_region(region);
            changed.timing = true;
        }
        if options.smooth_120 != self.options.smooth_120
            || (self.three_d.is_some() && options.smooth_3d != self.options.smooth_3d)
        {
            changed.timing = true;
            changed.geometry = true;
            self.half = None;
        }
        if self.three_d.is_some() && options.sbs_3d != self.options.sbs_3d {
            changed.timing = true;
            changed.geometry = true;
        }
        self.nes
            .set_smooth_scroll_ahead(options.smooth_120 && options.smooth_ahead);
        if (options.widescreen, options.advanced)
            != (self.options.widescreen, self.options.advanced)
        {
            changed.hack_options = self.switch_patch(options.widescreen, options.advanced);
        }
        if options.machine != self.options.machine {
            options.machine.apply_live(&mut self.nes);
        }
        zax_engine3d::palette::select_nes_palette(options.palette);
        zax_engine3d::palette::set_tv_look(options.picture.tv_look());
        if let Some((decoder, _)) = options.picture.composite() {
            if self.composite.options() != &decoder {
                self.composite.set_options(decoder);
            }
        }
        self.nes.set_sprite_limit(options.sprite_limit);
        if options.render != self.options.render {
            if let Some(three_d) = self.three_d.as_mut() {
                three_d.set_render(&mut self.nes, &options.render);
            }
        }
        let before = (self.margin(), self.options.overscan);
        let replug = options.four_players != self.options.four_players
            || options.expansion_accessories != self.options.expansion_accessories
            || options.rob != self.options.rob;
        self.options = options;
        if replug {
            self.apply_ports();
        }
        let margin = self.margin();
        changed.geometry |= (margin, self.options.overscan) != before;
        if changed.geometry || changed.hack_options {
            self.framed = false;
        }
        self.nes
            .set_widescreen_margin(i32::try_from(margin.0).unwrap_or(0));
        self.nes
            .set_widescreen_vertical_margin(i32::try_from(margin.1).unwrap_or(0));
        self.nes.set_hack_options(self.hack_bits());
        self.frame_three_d();
        changed
    }

    /// Tells the 3D the framing the options ask for.
    fn frame_three_d(&mut self) {
        let overscan = self.overscan();
        let strict = self.options.strict_edges;
        if let Some(three_d) = self.three_d.as_mut() {
            three_d.overscan = overscan;
            three_d.strict_edges = strict;
        }
    }

    /// The sides the options leave out, all four (`Overscan::in_force` drops the left and right
    /// ones with a margin).
    fn overscan(&self) -> Overscan {
        let [top, bottom, left, right] = self.options.overscan.map(i32::from);
        Overscan {
            top,
            bottom,
            left,
            right,
            resize: false,
        }
    }

    /// The part of a picture `width` by `height` (its margins around the screen's 256 by 240)
    /// that is shown: first column, first row, width and height.
    fn shown(&self, width: u32, height: u32) -> (u32, u32, u32, u32) {
        let margin = width.saturating_sub(256) / 2;
        let margin_y = height.saturating_sub(240) / 2;
        let cut = self.overscan().in_force(i32::try_from(margin).unwrap_or(0));
        let side = |pixels: i32| u32::try_from(pixels.clamp(0, 64)).unwrap_or(0);
        // As `Overscan::leave_out`: a side cut takes the vertical margin past it along.
        let top = if cut.top > 0 {
            margin_y + side(cut.top)
        } else {
            0
        };
        let bottom = if cut.bottom > 0 {
            margin_y + side(cut.bottom)
        } else {
            0
        };
        let (left, right) = (side(cut.left), side(cut.right));
        (
            left,
            top,
            width.saturating_sub(left + right).max(1),
            height.saturating_sub(top + bottom).max(1),
        )
    }

    fn region_of(&self, choice: RegionChoice) -> NesRegion {
        match choice {
            RegionChoice::Auto => self.detected_region,
            RegionChoice::Forced(region) => region,
        }
    }

    /// Turns the game's patch on or off while it plays, when its hack pack carries its states
    /// across (the `to_on` and `to_off` of its states section); otherwise the change waits for
    /// the next load. Returns whether the game now runs the other way.
    fn switch_patch(&mut self, on: bool, advanced: bool) -> bool {
        let Ok(state) = self.nes.save_state(true) else {
            return false;
        };
        let before = self.nes.patch_switches();
        self.nes.set_builtin_patches(on);
        self.nes.set_advanced_patches(advanced);
        if self.nes.state_fits_builtin_patches(&state, 0) != Some(false) {
            return false;
        }
        let to_off = NesCore::state_uses_widescreen(&state, 0) == Some(true);
        let carried = NesCore::state_builtin_patch(&state, 0).is_some_and(|patch| {
            let states = patch.states();
            if to_off {
                states.to_off
            } else {
                states.to_on
            }
        });
        if !carried {
            self.nes.set_builtin_patches(before.0);
            self.nes.set_advanced_patches(before.1);
            return false;
        }
        let region = self.nes.region();
        if self.nes.try_load_state(&state, 0).is_err() {
            return false;
        }
        self.nes.set_region(region);
        true
    }

    /// The margins of the picture, on each side and above and below: none without the hack,
    /// or for a game whose picture the hack does not widen.
    fn margin(&self) -> (u32, u32) {
        if !self.options.widescreen || !self.widens() {
            return (0, 0);
        }
        // The ratio shown: wider pixels fill it with fewer columns (lot SCALING).
        let ratio = self.options.ratio.clamp(4.0 / 3.0, 32.0 / 9.0) / self.pixel_aspect();
        // As the application's `widescreen_margin`: whole tiles, the bonus on both axes.
        let bonus = 1.0 + f32::from(self.options.extra_percent) / 100.0;
        let whole_tiles = |pixels: f32, max: i32| {
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // Clamped.
            let tiles = (pixels.max(0.0) / 8.0).ceil() as u32;
            (tiles * 8).min(max.unsigned_abs())
        };
        (
            whole_tiles(
                (240.0 * ratio * bonus - 256.0) / 2.0,
                zax_nes::wide::MAX_MARGIN,
            ),
            whole_tiles(
                240.0 * (bonus - 1.0) / 2.0,
                zax_nes::wide::MAX_VERTICAL_MARGIN,
            ),
        )
    }

    /// Whether the game's picture widens: a built-in patch runs, or a margin decoder is made
    /// for it.
    fn widens(&self) -> bool {
        self.nes.options_patch().is_some() || self.nes.original_image().is_some()
    }

    /// LIBRETRO-PORTABLE L8: whether the game reads barcodes: a Datach game (the reader is in
    /// its base unit) or Barcode World (Epoch's Barcode Battler II on the expansion port).
    #[must_use]
    pub fn reads_barcodes(&self) -> bool {
        self.nes.reads_barcodes() || self.expects_barcode_battler()
    }

    /// LIBRETRO-PORTABLE L9: the machine whose media the disk menu lists (a computer's floppy
    /// drive, a Data Recorder's tapes), none for another game.
    #[must_use]
    pub fn media_machine(&self) -> Option<(&'static str, crate::media::Kind)> {
        crate::media::machine_of(&self.nes, self.keyboard_devices().recorder)
    }

    /// LIBRETRO-PORTABLE L9: puts the floppy image `bytes` in the computer's drive; the disk
    /// that came out, with the machine's writes. `Err` for no drive or no floppy image.
    ///
    /// # Errors
    /// The game has no floppy drive, or `bytes` are not a floppy image.
    pub fn insert_floppy(
        &mut self,
        bytes: Vec<u8>,
    ) -> Result<Option<zax_nes::cartridges::mappers::FloppyDisk>, String> {
        self.nes
            .insert_floppy(bytes, false)
            .map_err(|_| "no floppy drive, or not a floppy image".to_owned())
    }

    /// LIBRETRO-PORTABLE L9: takes the floppy out of the drive, with the machine's writes.
    pub fn eject_floppy(&mut self) -> Option<zax_nes::cartridges::mappers::FloppyDisk> {
        self.nes.eject_floppy()
    }

    /// LIBRETRO-PORTABLE L9: plays the tape `samples` in the Data Recorder; `false` without one.
    pub fn play_tape(&mut self, samples: &[u8]) -> bool {
        self.nes.play_tape(samples)
    }

    /// LIBRETRO-PORTABLE L9: records a new tape; `false` without a Data Recorder.
    pub fn record_tape(&mut self) -> bool {
        self.nes.record_tape()
    }

    /// LIBRETRO-PORTABLE L9: stops the Data Recorder; a recording's samples.
    pub fn stop_tape(&mut self) -> Option<Vec<u8>> {
        self.nes.stop_tape()
    }

    /// The sprite memory of the last frame (the aim probe).
    #[must_use]
    pub fn oam(&self) -> &[u8] {
        self.nes.ppu().oam()
    }

    /// The data CRC of the game's image, the game database's key.
    #[must_use]
    pub const fn data_crc(&self) -> u32 {
        self.data_crc
    }

    fn expects_barcode_battler(&self) -> bool {
        zax_gamedb::expansion(self.data_crc) == zax_gamedb::Expansion::BarcodeBattler
    }

    /// LIBRETRO-PORTABLE L8: the cards of a game that reads barcodes, none for another game.
    #[must_use]
    pub fn barcode_cards(&self) -> Option<&[zax_gamedb::barcodes::KnownCode]> {
        self.reads_barcodes().then_some(self.barcode_cards.as_slice())
    }

    /// LIBRETRO-PORTABLE L8: the player's own cards for the game, after the known ones (a code
    /// already there is left out).
    pub fn add_barcode_cards(&mut self, cards: Vec<zax_gamedb::barcodes::KnownCode>) {
        for card in cards {
            if !self.barcode_cards.iter().any(|known| known.code == card.code) {
                self.barcode_cards.push(card);
            }
        }
    }

    /// LIBRETRO-PORTABLE L8: swipes the card of `code` (8 or 13 digits, 7 or 12 with the check
    /// digit added) through the game's reader, the Barcode Battler II plugged for Barcode World
    /// as the application does; `false` for no code or no reader.
    pub fn swipe_barcode(&mut self, code: &str) -> bool {
        let Some(digits) = zax_nes::barcode::parse(code) else {
            return false;
        };
        if self.expects_barcode_battler() {
            self.nes.input_ports_mut().set_barcode_battler(true);
        }
        self.nes.swipe_barcode(&digits)
    }

    /// Lot NES20DB 10i: the switch settings of the game in play, `None` for a game the switch
    /// table does not list.
    #[must_use]
    pub fn switch_game(&self) -> Option<&'static zax_nes::cartridge_switches::SwitchGame> {
        self.nes.cartridge_switch_definition()
    }

    /// Lot NES20DB 10i: puts the switch word `word` on the cartridge; with `reset_now`, a
    /// changed word is read from a reset at once (the load), else at the player's next reset.
    pub fn set_switches(&mut self, word: u32, reset_now: bool) {
        if self.nes.cartridge_switches() != Some(word) {
            self.nes.set_cartridge_switches(Some(word));
            if reset_now {
                self.nes.reset();
            }
        }
    }

    /// The options of the game's hack, each with whether it is on.
    #[must_use]
    pub fn hack_options(&self) -> Vec<(HackOption, bool)> {
        self.nes
            .hack_options()
            .into_iter()
            .map(|option| {
                let on = self
                    .options
                    .hacks
                    .iter()
                    .find(|(key, _)| key == option.key)
                    .map_or(option.default, |(_, on)| *on);
                (option, on)
            })
            .collect()
    }

    fn hack_bits(&self) -> u16 {
        self.hack_options()
            .iter()
            .filter(|(_, on)| *on)
            .fold(0, |bits, (option, _)| bits | (1 << (option.bit & 15)))
    }

    /// The disk sides of a Famicom Disk System image (two a disk), 0 for a cartridge.
    #[must_use]
    pub fn disk_sides(&self) -> usize {
        self.nes.disk_sides()
    }

    /// The side in the drive, `None` when it is empty.
    #[must_use]
    pub fn disk_side(&self) -> Option<usize> {
        self.nes.disk_side()
    }

    /// Puts `side` in the drive (the disk in it comes out first, the new one goes in about two
    /// seconds later, as a player would do it).
    pub fn insert_disk(&mut self, side: usize) {
        self.nes.insert_disk(side);
    }

    /// Takes the disk out of the drive.
    pub fn eject_disk(&mut self) {
        self.nes.eject_disk();
    }

    /// Whether the HD pack is asked for and was not looked for yet.
    #[must_use]
    pub fn hd_pack_wanted(&self) -> bool {
        self.options.hd_pack && !self.hd_looked
    }

    /// Looks for the game's HD pack in `system`'s pack folder and starts reading it; what
    /// happened, for the log.
    pub fn start_hd_pack(&mut self, system: &std::path::Path) -> Option<String> {
        self.hd_looked = true;
        let chr = std::mem::take(&mut self.chr_rom);
        self.hd.start(system, &self.rom_name, self.data_crc, chr)
    }

    /// Takes the HD pack once it is read; what happened, for the log.
    pub fn poll_hd_pack(&mut self) -> Option<Result<String, String>> {
        self.hd.poll()
    }

    /// Whether the game is a VS. System's: it then has coin slots and a service button.
    #[must_use]
    pub fn is_vs_system(&self) -> bool {
        self.nes.is_vs_system()
    }

    /// Whether the game has a coin slot: a VS. System, or mapper 124's arcade cartridge
    /// (NES20DB lot 10h).
    #[must_use]
    pub fn has_coin_slot(&self) -> bool {
        self.nes.has_coin_slot()
    }

    /// The VS. System cabinet's coin lines 1 and 2 and its service button, held or not this
    /// frame (lot LIBRETRO-MORE: the keyboard's 5, 6 and 9, as MAME and the application).
    pub fn set_cabinet(&mut self, coins: [bool; 2], service: bool) {
        self.nes.vs_set_coin(1, coins[0]);
        self.nes.vs_set_coin(2, coins[1]);
        self.nes.vs_set_service(service);
    }

    /// Lot FNS-MODEM: whether the game is a Famicom Network System cartridge, whose network
    /// controller's keypad [`Self::set_fns_keypad`] gives.
    #[must_use]
    pub fn is_fns(&self) -> bool {
        self.nes.is_fns()
    }

    /// The network controller's keypad keys held (bit 0 `0` ... bit 9 `9`, `*`, `#`, `.`, `C`,
    /// bit 15 end of communication).
    pub fn set_fns_keypad(&mut self, keys: u16) {
        self.nes.input_ports_mut().set_fns_keypad(Some(keys));
    }

    /// Whether the game is ABL Pinball, made for its own controller (NES 2.0 expansion device
    /// `$33`): its buttons are pad 1's, its plunger [`Self::set_abl_plunger`].
    #[must_use]
    pub fn has_abl_pinball(&self) -> bool {
        zax_gamedb::expansion(self.data_crc) == zax_gamedb::Expansion::AblPinball
    }

    /// Plugs ABL Pinball's controller with its plunger drawn `pull` (0 to 1).
    pub fn set_abl_plunger(&mut self, pull: f32) {
        let plunger = zax_nes::input::abl_plunger_of(pull);
        self.nes.input_ports_mut().set_abl_pinball(Some(plunger));
    }

    /// The name of the built-in patch whose options apply to the game: the one running, or the
    /// one whose hack pack gives the game its aids.
    #[must_use]
    pub fn patch_name(&self) -> Option<&'static str> {
        self.nes.options_patch()
    }

    /// Runs one frame with the two pads' buttons (A, B, Select, Start, Up, Down, Left, Right in
    /// bits 0 to 7 of each byte, port 1 in the low byte), then makes its picture and sound.
    ///
    /// With the 120 Hz scrolling on, it takes two calls a frame: the first runs it and shows its
    /// picture, the second shows the playfield half way to the next (in 3D, its tiles).
    /// A byte of the game's memory as the CPU reads it (the Game Genie's patches applied).
    #[must_use]
    pub fn read_memory(&self, address: u16) -> u8 {
        self.nes.read_memory(address)
    }

    /// Drops every cheat (`retro_cheat_reset`).
    pub fn reset_cheats(&mut self) {
        self.cheats.clear();
        self.apply_cheats();
    }

    /// The frontend's cheat `index`, on or off, made of `code` (`retro_cheat_set`): Game Genie,
    /// Pro Action Replay or `AAAA:VV` codes, several joined by `+`. `false` when a code does not
    /// read, the cheat then dropped.
    pub fn set_cheat(&mut self, index: u32, enabled: bool, code: &str) -> bool {
        let read = zax_cheats::CheatCode::parse_list(code).ok();
        let known = read.is_some();
        if let Some(codes) = read {
            let description = String::new();
            self.cheats.insert(
                index,
                zax_cheats::Cheat {
                    description,
                    codes,
                    enabled,
                },
            );
        } else {
            self.cheats.remove(&index);
        }
        self.apply_cheats();
        known
    }

    /// Writes a byte of the game's memory (tests: a value to see a cheat write over).
    #[doc(hidden)]
    pub fn write_memory_for_test(&mut self, address: u16, value: u8) {
        self.nes.write_memory(address, value);
    }

    fn apply_cheats(&mut self) {
        let list = zax_cheats::CheatList {
            cheats: self.cheats.values().cloned().collect(),
        };
        self.ram_cheats = list.ram_writes();
        let patches: Vec<zax_core_api::CpuReadPatch> = list
            .rom_patches()
            .into_iter()
            .map(|patch| zax_core_api::CpuReadPatch {
                address: patch.address,
                value: patch.value,
                compare: patch.compare,
            })
            .collect();
        self.nes.set_cpu_read_patches(&patches);
    }

    pub fn run(&mut self, input: u16) {
        // LIBRETRO-PORTABLE L4: what R.O.B.'s trays press on pad 2, then the frame it sees.
        let input = input | self.rob.as_ref().map_or(0, |(_, rob)| rob.pad_two_bits());
        self.run_frames(input);
        self.after_rob_frame();
    }

    fn run_frames(&mut self, input: u16) {
        self.fns.advance(&mut self.nes);
        // Lot CHEATS: the RAM codes before the frame, as every frame.
        for write in &self.ram_cheats {
            if write
                .compare
                .is_none_or(|compare| self.nes.read_memory(write.address) == compare)
            {
                self.nes.write_memory(write.address, write.value);
            }
        }
        if self.doubled() {
            // The eyes of a Famicom 3D System game are kept at one frame a call only.
            self.forget_eyes();
        }
        if self.smooth() {
            self.run_smooth(input);
            return;
        }
        if self.doubled() {
            self.run_smooth_three_d(input);
            return;
        }
        self.nes.run_frame(input);
        // Lot SCALING, as the application: the scene is drawn and aimed at with the console's
        // pixel shape (`Scene::pixel_aspect`), in 3D and in 2D head on.
        let pixel_aspect = self.pixel_aspect();
        if let Some(three_d) = self.three_d.as_mut() {
            three_d.set_pixel_aspect(pixel_aspect);
            let emphasis = if self.options.picture.emphasis_in_three_d() {
                self.nes.wide_emphasis_into(&mut self.emphasis);
                crate::picture::common_emphasis(&self.emphasis)
            } else {
                0
            };
            zax_engine3d::palette::set_scene_emphasis(emphasis);
            three_d.convert(&mut self.nes);
            three_d.set_smooth_band(None);
            self.forget_eyes();
        } else {
            self.make_picture();
            self.keep_eye();
            self.blend_flicker();
        }
        self.make_sound();
    }

    /// The flicker fix of the MXM boards' games (`Options::mxm_flicker_fix`): the 2D frame mixed
    /// half and half with the one before, as the application's frame blend and `MesenMXM`. Not
    /// a Famicom 3D System picture (its alternation is the two eyes), nor a frame whose size
    /// changed.
    fn blend_flicker(&mut self) {
        if !self.options.mxm_flicker_fix || !self.dithering_board || self.eyes_shown() {
            self.previous_frame.clear();
            return;
        }
        if self.previous_frame.len() == self.frame.len() {
            for (shown, before) in self.frame.iter_mut().zip(self.previous_frame.iter_mut()) {
                let now = *shown;
                *shown = mix_pixels(now, *before);
                *before = now;
            }
        } else {
            self.previous_frame.clone_from(&self.frame);
        }
    }

    /// Lot SBS: notes which eye the frame just run is for, and keeps a Famicom 3D System game's
    /// picture for it; with both, the side by side picture of the option.
    fn keep_eye(&mut self) {
        self.stereo.note_eye(Some(self.nes.expansion_output()));
        let Some(right) = self.stereo.newest_eye() else {
            self.forget_eyes();
            return;
        };
        let eye = usize::from(right);
        self.eyes[eye].clone_from(&self.frame);
        self.eye_sizes[eye] = (self.width, self.height);
        if self.eyes_shown() && self.options.sbs_famicom != 0 {
            let width = self.width as usize;
            self.sbs_frame.clear();
            for (left, right) in self.eyes[0]
                .chunks_exact(width)
                .zip(self.eyes[1].chunks_exact(width))
            {
                self.sbs_frame.extend_from_slice(left);
                self.sbs_frame.extend_from_slice(right);
            }
        }
    }

    fn forget_eyes(&mut self) {
        if !self.eyes[0].is_empty() || !self.eyes[1].is_empty() {
            self.stereo.clear();
            self.eyes = [Vec::new(), Vec::new()];
            self.sbs_frame.clear();
        }
    }

    /// Whether a Famicom 3D System game shows its two pictures: both kept, of the frame's size.
    fn eyes_shown(&self) -> bool {
        self.stereo.active()
            && self
                .eye_sizes
                .iter()
                .zip(&self.eyes)
                .all(|(size, eye)| !eye.is_empty() && *size == (self.width, self.height))
    }

    /// Whether the 120 Hz scrolling is in force in 2D: asked for, and the game in 2D.
    fn smooth(&self) -> bool {
        self.options.smooth_120 && self.three_d.is_none()
    }

    /// Whether the 120 Hz scrolling is in force, in 2D or (asked for) in 3D: two calls a frame.
    fn doubled(&self) -> bool {
        self.options.smooth_120 && (self.three_d.is_none() || self.options.smooth_3d)
    }

    /// [`Core::run_smooth`] in 3D: the first call runs the frame and converts it, its tiles where
    /// the frame put them; the second slides the playfield's tiles half way to the next frame,
    /// as the application does between two frames.
    fn run_smooth_three_d(&mut self, input: u16) {
        if let Some(amount) = self.half.take() {
            if let Some(three_d) = self.three_d.as_mut() {
                three_d.slide(amount);
            }
            self.audio = std::mem::take(&mut self.second_sound);
            return;
        }
        self.nes
            .run_frame_ahead(input, u8::from(self.options.smooth_ahead));
        let shift = self.nes.picture_shift();
        let motion = self.nes.picture_motion().unwrap_or(0.0);
        let steady = self.nes.steady_sprites().to_vec();
        let pixel_aspect = self.pixel_aspect();
        if let Some(three_d) = self.three_d.as_mut() {
            three_d.set_pixel_aspect(pixel_aspect);
            let emphasis = if self.options.picture.emphasis_in_three_d() {
                self.nes.wide_emphasis_into(&mut self.emphasis);
                crate::picture::common_emphasis(&self.emphasis)
            } else {
                0
            };
            zax_engine3d::palette::set_scene_emphasis(emphasis);
            three_d.convert(&mut self.nes);
            three_d.set_smooth_band(shift.map(|(first, start, end)| {
                zax_render::scene::ThreeDShift {
                    amount: first,
                    start,
                    end,
                    steady,
                }
            }));
        }
        self.make_sound();
        self.nes.restore_real_frame();
        self.half = shift.map(|(first, _, _)| first + motion / 2.0);
        // The frame's sound in two halves, whole stereo frames each.
        let middle = (self.audio.len() / 4) * 2;
        self.second_sound.clear();
        self.second_sound.extend_from_slice(&self.audio[middle..]);
        self.audio.truncate(middle);
    }

    fn run_smooth(&mut self, input: u16) {
        if let Some(shift) = self.half.take() {
            self.make_shifted_picture(shift);
            self.audio = std::mem::take(&mut self.second_sound);
            return;
        }
        self.nes
            .run_frame_ahead(input, u8::from(self.options.smooth_ahead));
        let rows = self.nes.wide_picture_into(&mut self.indices);
        self.nes.wide_emphasis_into(&mut self.emphasis);
        self.rows = u32::try_from(rows).unwrap_or(240).max(1);
        self.nes
            .split_steady_sprites(&mut self.indices, &mut self.overlay);
        let shift = self.nes.picture_shift();
        let motion = self.nes.picture_motion().unwrap_or(0.0);
        self.smooth_motion = motion;
        if self.indices.len() == self.rows as usize * 256 {
            self.edge_frames.swap(0, 1);
            self.edge_frames[1].clone_from(&self.indices);
        } else {
            self.edge_frames[0].clear();
            self.edge_frames[1].clear();
        }
        self.make_sound();
        self.nes.restore_real_frame();
        let first = shift.map_or(0.0, |(shift, _, _)| shift);
        self.make_shifted_picture(first);
        self.half = Some(first + motion / 2.0);
        // The frame's sound in two halves, whole stereo frames each.
        let middle = (self.audio.len() / 4) * 2;
        self.second_sound.clear();
        self.second_sound.extend_from_slice(&self.audio[middle..]);
        self.audio.truncate(middle);
    }

    /// The picture of the frame just run at [`SMOOTH_SCALE`] times its width, its playfield
    /// moved left by `shift` pixels (quarters of one), the sprites that move with the camera
    /// left where they are.
    fn make_shifted_picture(&mut self, shift: f32) {
        let pixels = u32::try_from(self.indices.len()).unwrap_or(0);
        let full_height = self.rows;
        let full_width = (pixels / full_height).max(1);
        let (x0, y0, width, height) = self.shown(full_width, full_height);
        let margin_y = full_height.saturating_sub(240) / 2;
        let band = self.nes.picture_shift().map_or(0..0, |(_, start, end)| {
            let start = u32::try_from(start).unwrap_or(0) + margin_y;
            let end = u32::try_from(end).unwrap_or(0) + margin_y;
            start..end
        });
        #[allow(clippy::cast_possible_truncation, clippy::cast_precision_loss)] // A few pixels.
        let quarters = (shift * SMOOTH_SCALE as f32).round() as i64;
        let colours = Colours::of(&self.emphasis, self.indices.len());
        let scale = SMOOTH_SCALE as usize;
        let (full_width, x0, width) = (full_width as usize, x0 as usize, width as usize);
        // The strip the shift uncovers on the side the camera leaves, filled from the frame
        // before when the two frames match next to it (the app's `fill_bare_edge`): only a
        // picture shifted back toward the frame before (the run-ahead's smoothing), 256 wide.
        let edge = self.bare_edge(shift, &band, full_width);
        let previous = &self.edge_frames[0];
        self.width = u32::try_from(width * scale).unwrap_or(1);
        self.height = height;
        self.framed = true;
        self.frame.clear();
        for y in y0..y0 + height {
            let start = y as usize * full_width;
            let Some(row) = self.indices.get(start..start + full_width) else {
                break;
            };
            let overlay = self.overlay.get(start..start + full_width);
            let moved = band.contains(&y);
            for out in 0..width * scale {
                let place = i64::try_from(x0 * scale + out).unwrap_or(0);
                let source = if moved { place + quarters } else { place };
                let wanted = source.div_euclid(i64::from(SMOOTH_SCALE));
                let column = usize::try_from(wanted.max(0))
                    .unwrap_or(0)
                    .min(full_width - 1);
                let filled = edge
                    .filter(|_| {
                        moved
                            && (wanted < 0
                                || usize::try_from(wanted).is_ok_and(|at| at >= full_width))
                    })
                    .and_then(|(left, strip)| {
                        let at = if left { wanted + strip } else { wanted - strip };
                        usize::try_from(at)
                            .ok()
                            .filter(|at| *at < full_width)
                            .and_then(|at| previous.get(start + at).copied())
                    });
                let still = overlay
                    .and_then(|overlay| overlay.get(x0 + out / scale))
                    .copied()
                    .filter(|index| *index != 0xFF);
                let pixel = start
                    + if still.is_some() {
                        x0 + out / scale
                    } else {
                        column
                    };
                let index = still.or(filled).unwrap_or(row[column]);
                self.frame.push(colours.get(index, &self.emphasis, pixel));
            }
        }
    }

    /// The side (`true` for the left) and the width of the strip [`Core::make_shifted_picture`]
    /// fills from the frame before, when it may: the picture 256 wide, shifted back toward the
    /// frame before, both frames kept, and they match next to that edge on the rows that move.
    fn bare_edge(
        &self,
        shift: f32,
        band: &std::ops::Range<u32>,
        full_width: usize,
    ) -> Option<(bool, i64)> {
        const STRIP: i64 = 8;
        let motion = self.smooth_motion;
        let [previous, current] = &self.edge_frames;
        if full_width != 256
            || shift * motion >= 0.0
            || band.is_empty()
            || previous.len() != current.len()
            || current.len() != self.indices.len()
        {
            return None;
        }
        #[allow(clippy::cast_possible_truncation)] // -8..=8.
        let strip = i64::from((motion.round() as i32).unsigned_abs()).min(STRIP);
        let left = motion > 0.0;
        let rows = (band.start as usize)..(band.end as usize).min(current.len() / 256);
        let width = usize::try_from(strip).unwrap_or(0);
        (strip > 0 && frames_match(previous, current, rows, width, left)).then_some((left, strip))
    }

    fn make_picture(&mut self) {
        let rows = self.nes.wide_picture_into(&mut self.indices);
        self.nes.wide_emphasis_into(&mut self.emphasis);
        let rows = u32::try_from(rows).unwrap_or(240).max(1);
        let pixels = u32::try_from(self.indices.len()).unwrap_or(0);
        let full_width = (pixels / rows).max(1);
        let (x, y, width, height) = self.shown(full_width, rows);
        self.height = height;
        self.width = width;
        self.framed = true;
        self.shown_area = (x, y, width, height, full_width, rows);
        self.frame.clear();
        let (x, width, full_width) = (x as usize, width as usize, full_width as usize);
        if self.options.hd_pack && !self.smooth() {
            let mut rgb = [[0u8; 3]; 64];
            for (index, colour) in rgb.iter_mut().enumerate() {
                let nes = zax_engine3d::palette::nes_color(index);
                *colour = [nes.r, nes.g, nes.b];
            }
            let size = (full_width, rows as usize);
            if let Some(scale) = self.hd.compose(&self.nes, &self.indices, size, &rgb) {
                let area = (x, y as usize, width, height as usize);
                self.frame_from_hd(scale as usize, area, full_width);
                return;
            }
        }
        if let Some((_, frozen)) = self.options.picture.composite() {
            let phase = self.nes.video_phase();
            // Frozen: every frame at the same phase (the 2C07's does not crawl anyway).
            let phase = if frozen {
                phase & zax_nes::composite::PAL_VIDEO
            } else {
                phase
            };
            crate::picture::decode_composite(
                &mut self.composite,
                &self.indices,
                &self.emphasis,
                (full_width, rows as usize),
                phase,
                &mut self.rgb,
            );
            for row in (y as usize..).take(height as usize) {
                let end = (x + width).min(full_width);
                let start = (row * full_width + x) * 3;
                let stop = (row * full_width + end) * 3;
                if let Some(pixels) = self.rgb.get(start..stop) {
                    self.frame.extend(pixels.chunks_exact(3).map(|rgb| {
                        (u32::from(rgb[0]) << 16) | (u32::from(rgb[1]) << 8) | u32::from(rgb[2])
                    }));
                }
            }
            self.draw_crosshairs();
            return;
        }
        let colours = Colours::of(&self.emphasis, self.indices.len());
        // NES20DB step 7b: a VT game's 12-bit colours, from the chip's colour frame (256 x 240,
        // centred in the widened picture).
        let vt = self.nes.ppu().vt_frame();
        let (margin, margin_y) = (
            full_width.saturating_sub(256) / 2,
            (rows as usize).saturating_sub(240) / 2,
        );
        for (number, row) in self
            .indices
            .chunks(full_width)
            .enumerate()
            .skip(y as usize)
            .take(height as usize)
        {
            let start = number * full_width;
            let end = (x + width).min(row.len());
            let emphasis = &self.emphasis;
            self.frame
                .extend(row[x..end].iter().zip(x..end).map(|(&index, column)| {
                    vt_colour(vt, column.checked_sub(margin), number.checked_sub(margin_y))
                        .unwrap_or_else(|| colours.get(index, emphasis, start + column))
                }));
        }
        self.draw_crosshairs();
    }

    /// The frame from the HD picture just drawn, the shown `area` (left, top, width, height in
    /// NES pixels of the `full_width` picture) at `scale`; no crosshair (the aim is read in NES
    /// pixels, a Zapper game rarely has a pack).
    fn frame_from_hd(&mut self, scale: usize, (x, y, width, height): Areas, full_width: usize) {
        let row_pixels = full_width * scale;
        for row in (y * scale..).take(height * scale) {
            let start = (row * row_pixels + x * scale) * 4;
            let end = start + width * scale * 4;
            if let Some(pixels) = self.hd.rgba.get(start..end) {
                self.frame.extend(pixels.chunks_exact(4).map(|rgba| {
                    (u32::from(rgba[0]) << 16) | (u32::from(rgba[1]) << 8) | u32::from(rgba[2])
                }));
            }
        }
        self.width = u32::try_from(width * scale).unwrap_or(self.width);
        self.height = u32::try_from(height * scale).unwrap_or(self.height);
    }

    fn make_sound(&mut self) {
        let available = self.nes.apu().available_samples();
        self.mono.resize(available, 0.0);
        let read = self.nes.read_audio(&mut self.mono, false).unwrap_or(0);
        self.audio.clear();
        for sample in &self.mono[..read] {
            #[allow(clippy::cast_possible_truncation)] // Clamped to the i16 range.
            let value = (sample.clamp(-1.0, 1.0) * 32767.0) as i16;
            self.audio.push(value);
            self.audio.push(value);
        }
    }

    /// The last frame's picture, 0RGB a pixel, row after row, and its width and height.
    #[must_use]
    pub fn picture(&self) -> (&[u32], u32, u32) {
        // LIBRETRO-PORTABLE L4: the game with R.O.B. on its right.
        if self.rob_shown() && !self.rob_frame.is_empty() {
            return (&self.rob_frame, self.rob_size.0, self.rob_size.1);
        }
        if self.eyes_shown() {
            if self.options.sbs_famicom == 0 {
                return (&self.eyes[0], self.width, self.height);
            }
            if self.sbs_frame.len() == self.frame.len() * 2 {
                return (&self.sbs_frame, self.width * 2, self.height);
            }
        }
        (&self.frame, self.width, self.height)
    }

    /// Whether the picture is a Famicom 3D System game's two eyes side by side.
    fn famicom_side_by_side(&self) -> bool {
        self.eyes_shown()
            && self.options.sbs_famicom != 0
            && self.sbs_frame.len() == self.frame.len() * 2
    }

    /// The width and height of the picture: the last frame's, or before a frame has run with
    /// the options in force, the one they ask for.
    #[must_use]
    pub fn picture_size(&self) -> (u32, u32) {
        if self.rob_shown() && !self.rob_frame.is_empty() {
            return self.rob_size;
        }
        if self.famicom_side_by_side() {
            return (self.width * 2, self.height);
        }
        if self.framed {
            return (self.width, self.height);
        }
        let margin = self.margin();
        let (_, _, width, height) = self.shown(256 + 2 * margin.0, 240 + 2 * margin.1);
        if self.smooth() {
            (width * SMOOTH_SCALE, height)
        } else {
            (width, height)
        }
    }

    /// Whether the picture's size differs from the one the frontend was last told; it counts as
    /// told from now on.
    pub fn take_new_size(&mut self) -> bool {
        let size = self.picture_size();
        let new = size != self.announced;
        self.announced = size;
        new
    }

    /// Lot SBS: the side by side layout of the 3D (0 off, 1 Half SBS, 2 Full SBS).
    #[must_use]
    pub fn sbs_3d(&self) -> u8 {
        if self.three_d.is_some() {
            self.options.sbs_3d.min(2)
        } else {
            0
        }
    }

    /// Lot SBS: how far each eye is from the camera, a fraction of its distance to the point it
    /// looks at (the application's `sbs_strength`).
    #[must_use]
    pub fn eye_fraction(&self) -> f32 {
        0.035 * self.options.sbs_strength.clamp(0.0, 4.0)
    }

    /// The size the frontend gets: one eye's, or with side by side both eyes' next to each
    /// other.
    #[must_use]
    pub fn three_d_size(&self) -> (u32, u32) {
        let (width, height) = self.three_d_eye_size();
        if self.rob_shown_3d() {
            // LIBRETRO-PORTABLE L7: the robot's panel on the right.
            (width + Self::rob_panel_width(height), height)
        } else if self.sbs_3d() == 0 {
            (width, height)
        } else {
            (width * 2, height)
        }
    }

    /// The width over the height the frontend shows the 3D at: one eye's shape, twice as wide
    /// in Full SBS (Half SBS lets the television squeeze each eye).
    #[must_use]
    pub fn three_d_aspect(&self) -> f32 {
        let (width, height) = if self.rob_shown_3d() {
            self.three_d_size()
        } else {
            self.three_d_eye_size()
        };
        #[allow(clippy::cast_precision_loss)] // Screen sizes.
        let ratio = width as f32 / height as f32;
        if self.sbs_3d() == 2 {
            ratio * 2.0
        } else {
            ratio
        }
    }

    /// The size one eye of the 3D is drawn at (the whole 3D without side by side): the
    /// resolution's height, the width its shape gives.
    #[must_use]
    pub fn three_d_eye_size(&self) -> (u32, u32) {
        let widest = if self.sbs_3d() == 0 {
            MAX_3D_WIDTH
        } else {
            MAX_3D_WIDTH / 2
        };
        let height = self.options.resolution.1.max(1);
        let ratio = match self.options.three_d_aspect {
            ThreeDAspect::Wide => 16.0 / 9.0,
            ThreeDAspect::Widescreen if self.margin().0 > 0 => {
                self.options.ratio.clamp(4.0 / 3.0, 32.0 / 9.0)
            }
            // 4:3, and the widescreen ratio of a game it does not widen.
            ThreeDAspect::FourThree | ThreeDAspect::Widescreen => 4.0 / 3.0,
        };
        // An even width, as video sizes are.
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            clippy::cast_precision_loss
        )] // Screen sizes.
        let width = ((height as f32 * ratio / 2.0).round() as u32 * 2).max(2);
        // Within the widest the frontend was told (3840, both eyes with side by side): a wider
        // shape loses height.
        if width > widest {
            #[allow(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                clippy::cast_precision_loss
            )] // Screen sizes.
            let height = ((widest as f32 / ratio / 2.0).round() as u32 * 2).max(2);
            return (widest, height);
        }
        (width, height)
    }

    /// The width over the height of the picture as shown: square pixels, as the application
    /// draws its 2D picture (`Scene::picture_aspect`), which is what the widescreen ratios are
    /// computed for (16:9 is 427 x 240, 432 in whole tiles).
    #[must_use]
    pub fn aspect_ratio(&self) -> f32 {
        let (width, height) = self.picture_size();
        let width = if self.smooth() {
            width / SMOOTH_SCALE
        } else {
            width
        };
        // Half SBS keeps one eye's shape (the television squeezes each eye), Full SBS is twice
        // as wide.
        let width = if self.famicom_side_by_side() && self.options.sbs_famicom == 1 {
            width / 2
        } else {
            width
        };
        #[allow(clippy::cast_precision_loss)] // Small sizes.
        let ratio = width as f32 / height as f32;
        ratio * self.pixel_aspect()
    }

    /// The width of a console pixel over its height (lot SCALING, `zaxnes_pixel_aspect`): the
    /// application's `pixel_aspect`, 8:7 in NTSC and BeesNES's PAL ratio (9440000 / 6384411 for
    /// the 256 x 240 picture) in PAL and on a Dendy by default.
    #[must_use]
    pub fn pixel_aspect(&self) -> f32 {
        const NTSC: f32 = 8.0 / 7.0;
        #[allow(clippy::cast_possible_truncation)] // A constant, rounded once.
        const PAL: f32 = (9_440_000.0_f64 * 240.0 / (6_384_411.0 * 256.0)) as f32;
        match self.options.pixel_aspect {
            1 => NTSC,
            2 => 1.0,
            _ if self.is_pal() => PAL,
            _ => NTSC,
        }
    }

    /// The last frame's sound, 16-bit stereo interleaved.
    #[must_use]
    pub fn sound(&self) -> &[i16] {
        &self.audio
    }

    /// The frames a second of the region in force.
    #[must_use]
    pub fn frames_per_second(&self) -> f64 {
        let timing = RegionTiming::for_region(self.nes.region());
        let dots_per_second = f64::from(timing.cpu_clock_hz)
            * f64::from(timing.dots_per_cycle_numerator)
            / f64::from(timing.dots_per_cycle_denominator);
        let mut dots_per_frame =
            f64::from(RegionTiming::DOTS_PER_SCANLINE) * f64::from(timing.scanlines_per_frame);
        if timing.skips_dot_on_odd_frames {
            dots_per_frame -= 0.5;
        }
        let rate = dots_per_second / dots_per_frame;
        if self.doubled() {
            rate * 2.0
        } else {
            rate
        }
    }

    /// The frontend plugs `device` into `port` (0 or 1), or leaves the port to the game
    /// (`None`, its "Auto"). In force at once, during play too.
    pub fn set_port_device(&mut self, port: usize, device: Option<PortDevice>) {
        if let Some(slot) = self.chosen.get_mut(port) {
            *slot = device;
            self.apply_ports();
        }
    }

    /// What the frontend plugged into each port, `None` for its "Auto".
    #[must_use]
    pub const fn chosen_devices(&self) -> [Option<PortDevice>; 2] {
        self.chosen
    }

    /// The ports of the game: each port's device and the source it comes from, in the
    /// application's order (`zax_ports::resolve`): the frontend's device, the VS. System
    /// cabinet, the game database, the 3dSen profile, two controllers.
    #[must_use]
    pub fn port_plan(&self) -> PortPlan {
        zax_ports::resolve(&self.port_inputs())
    }

    /// The accessory port 2 holds (release audit, 2026-12-19): the paddle, the mouse or a mat
    /// in the model the game database names, as the application's `zax_ports::accessory`.
    #[must_use]
    pub fn accessory(&self) -> zax_ports::Accessory {
        zax_ports::accessory(&self.port_inputs(), &self.port_plan())
    }

    /// The adapter for players three and four of the game, as the option "Four players" and
    /// the game database have it (`zax_ports::multitap`).
    #[must_use]
    pub fn multitap(&self) -> zax_ports::Multitap {
        zax_ports::multitap(
            self.options.four_players,
            &self.port_inputs(),
            &self.port_plan(),
        )
    }

    /// Lot MAPPERS-U: the game's mapper, when its board was written from `NintendulatorNRS`
    /// alone and never ran a dump (the application says so when the game starts).
    #[must_use]
    pub fn untested_mapper(&self) -> Option<i32> {
        self.nes
            .cartridge()
            .map(zax_nes::cartridges::Cartridge::mapper_number)
            .filter(|&mapper| zax_nes::cartridges::Cartridge::is_untested(mapper))
    }

    /// LIBRETRO-PORTABLE L6: the `EverDrive` N8 Pro of the option `emu.everdrive`, its SD card
    /// the folder `sd`, the game `rom_name` on it.
    pub fn attach_everdrive(&mut self, sd: Option<&std::path::Path>, rom_name: &str) {
        let machine = self.options.machine.clone();
        machine.attach_everdrive(&mut self.nes, sd, rom_name);
    }

    /// Whether the game is a BBK computer (its PS/2 mouse).
    #[must_use]
    pub fn is_bbk(&self) -> bool {
        self.nes.is_bbk()
    }

    /// LIBRETRO-PORTABLE L5: the game's keyboard devices.
    #[must_use]
    pub const fn keyboard_devices(&self) -> &zax_ports::keyboards::KeyboardDevices {
        &self.keyboard
    }

    /// Plugs the game's keyboard devices and gives its keyboard the keys `keys` held (its own
    /// numbering, `zax_ports::keyboards::keys_down_of`); nothing for a game without one.
    pub fn feed_keyboard(&mut self, keys: u128) {
        if crate::keyboard::any(&self.keyboard) {
            zax_ports::keyboards::plug(&mut self.nes, &self.keyboard, keys);
        }
    }

    /// The computers' mice moved by `dx`, `dy` with their buttons (bit 0 the left one): Subor's,
    /// the BBK's PS/2 and the UM6578's, as the application moves them.
    pub fn feed_computer_mouse(&mut self, dx: i32, dy: i32, buttons: u8) {
        if self.keyboard.subor_mouse.is_some() {
            self.nes.input_ports_mut().move_subor_mouse(dx, dy, buttons);
        }
        if self.nes.is_bbk() {
            self.nes.input_ports_mut().move_ps2_mouse(dx, dy, buttons);
        }
        if self.keyboard.ps2.is_some() {
            self.nes.move_um6578_mouse(dx, dy, buttons);
        }
    }

    /// LIBRETRO-PORTABLE L4: whether R.O.B. stands in front of the screen.
    #[must_use]
    pub fn has_rob(&self) -> bool {
        self.rob.is_some()
    }

    /// Whether the picture shows the robot on the right of the game: R.O.B. there, the game in
    /// 2D (not the 120 Hz smooth scrolling, nor a Famicom 3D System picture).
    fn rob_shown(&self) -> bool {
        self.rob.is_some() && self.three_d.is_none() && !self.smooth() && !self.eyes_shown()
    }

    /// The robot's frame: it sees the picture the console has just shown, and the frame's time
    /// goes by for it; then the picture with the robot on the right is made.
    fn after_rob_frame(&mut self) {
        #[allow(clippy::cast_possible_truncation)] // A frame's length.
        let seconds = 1.0 / self.frames_per_second();
        if let Some((_, rob)) = self.rob.as_mut() {
            rob.end_frame(self.nes.ppu(), seconds);
        }
        #[allow(clippy::cast_possible_truncation)] // A frame's length.
        if self.rob_shown() {
            self.compose_rob(seconds as f32, false);
        } else if self.rob_shown_3d() {
            self.compose_rob(seconds as f32, true);
        }
    }

    /// LIBRETRO-PORTABLE L7: whether the 3D picture has the robot's panel on its right (R.O.B.
    /// there, the 3D drawn, one picture rather than two eyes side by side).
    fn rob_shown_3d(&self) -> bool {
        self.rob.is_some() && self.three_d.is_some() && self.options.sbs_3d == 0
    }

    /// The width of the robot's panel beside a game picture `rows` tall, a little wider than
    /// half of it, in square pixels.
    fn rob_panel_width(rows: u32) -> u32 {
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_precision_loss)]
        ((rows as f32 * 0.65 / 2.0).round() as u32 * 2).max(16)
    }

    /// LIBRETRO-PORTABLE L7: the robot's panel drawn beside the 3D, 0RGB a pixel row after row
    /// from the top, and its width and height; none without it.
    #[must_use]
    pub fn rob_panel_3d(&self) -> Option<(&[u32], u32, u32)> {
        (self.rob_shown_3d() && !self.rob_frame.is_empty())
            .then_some((self.rob_frame.as_slice(), self.rob_size.0, self.rob_size.1))
    }

    /// The game's picture `ROB_SCALE` times its size on the left, the robot drawn on the right
    /// (`zax_rob_view`), a panel as tall as the game and a little wider than half of it, in
    /// square pixels whatever the console's pixel shape. Beside the 3D (`beside_3d`), the panel
    /// alone, as tall as the 3D, the 3D being drawn on the left by OpenGL.
    fn compose_rob(&mut self, seconds: f32, beside_3d: bool) {
        const ROB_SCALE: u32 = 3;
        let (width, height) = (self.width.max(1), self.height.max(1));
        let (game_w, rows, panel_w) = if beside_3d {
            let (eye_w, eye_h) = self.three_d_eye_size();
            (eye_w, eye_h, Self::rob_panel_width(eye_h))
        } else {
            let rows = height * ROB_SCALE;
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_precision_loss)]
            let panel_w = ((rows as f32 * 0.65 / self.pixel_aspect()).round() as u32).max(16);
            (width * ROB_SCALE, rows, panel_w)
        };
        let total = game_w + panel_w;
        self.rob_view.set_options(zax_rob_view::view::RoomOptions {
            room: self.options.rob_room,
            tv: self.options.rob_room,
            invert_turn: self.options.rob_invert,
            ..zax_rob_view::view::RoomOptions::default()
        });
        let palette = self.nes.palette_ram();
        let records = self.nes.tile_records().to_vec();
        #[allow(clippy::cast_precision_loss)] // Picture sizes.
        let panel = zax_rob_view::view::Panel {
            min: [0.0, 0.0],
            max: [panel_w as f32, rows as f32],
        };
        let Some((_, rob)) = self.rob.as_mut() else {
            return;
        };
        let drawn = self.rob_view.render(
            rob,
            zax_rob_view::view::Screen {
                records: &records,
                palette: &palette,
            },
            panel,
            1.0,
            seconds,
        );
        // The hand: the frontend's pointer over the robot's panel picks a fallen gyro or block
        // up and puts it back; a drag turns the view.
        let hand = self.rob_pointer.and_then(|(at, down)| {
            #[allow(clippy::cast_precision_loss)] // Picture sizes.
            let point = [at[0] * total as f32 - game_w as f32, at[1] * rows as f32];
            let was_down = self.rob_view_pressed;
            self.rob_view_pressed = down;
            let input = zax_rob_view::view::HandInput {
                pointer: point,
                inside: point[0] >= 0.0,
                pressed: down && !was_down,
                released: !down && was_down,
            };
            if down && was_down && point[0] >= 0.0 {
                if let Some(last) = self.rob_drag {
                    self.rob_view.orbit(point[0] - last[0], point[1] - last[1]);
                }
                self.rob_drag = Some(point);
            } else {
                self.rob_drag = down.then_some(point);
            }
            self.rob_view.hand(rob, &drawn.hand, input)
        });
        // Beside the 3D the picture is the panel alone: its x 0 is the panel's left edge.
        let (left_of_panel, stride) = if beside_3d { (0, panel_w) } else { (game_w, total) };
        let mut frame = vec![0_u32; (stride * rows) as usize];
        if !beside_3d {
            for y in 0..rows {
                let source = &self.frame[((y / ROB_SCALE) * width) as usize..][..width as usize];
                let row = &mut frame[(y * total) as usize..][..total as usize];
                for x in 0..game_w {
                    row[x as usize] = source[(x / ROB_SCALE) as usize];
                }
            }
        }
        for (shown, at, picture) in &drawn.pictures {
            if *shown != zax_rob_view::view::Shown::Scene || !picture.is_whole() {
                continue;
            }
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // Panel corners.
            let (left, top) = (at.min[0] as u32, at.min[1] as u32);
            for y in 0..picture.height.min(rows.saturating_sub(top)) {
                for x in 0..picture.width.min(panel_w.saturating_sub(left)) {
                    let at = ((y * picture.width + x) * 4) as usize;
                    let [r, g, b, a] = [0, 1, 2, 3].map(|k| picture.rgba[at + k]);
                    let out = &mut frame[((top + y) * stride + left_of_panel + left + x) as usize];
                    *out = crate::sights::blend(0, [r, g, b, a]);
                }
            }
        }
        if let Some(hand) = hand {
            #[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)] // A point of the picture.
            let at = (hand.at[0] as i32 + left_of_panel as i32, hand.at[1] as i32);
            draw_hand(&mut frame, (stride, rows), at, hand.holding);
        }
        self.rob_frame = frame;
        self.rob_size = (stride, rows);
    }

    /// LIBRETRO-PORTABLE L4: where the frontend's pointer is on the picture (0 to 1 across and
    /// down) and whether its button is held, for R.O.B.'s hand; none away from the picture.
    pub fn set_rob_pointer(&mut self, pointer: Option<(f32, f32)>, down: bool) {
        self.rob_pointer = pointer.map(|(x, y)| ([x, y], down));
    }

    /// LIBRETRO-PORTABLE L3: the controller ports, to plug an accessory and give it what the
    /// player does.
    pub fn ports_mut(&mut self) -> &mut zax_nes::input::InputPorts {
        self.nes.input_ports_mut()
    }

    /// LIBRETRO-PORTABLE L3: the expansion port's accessory of the game, as the game database
    /// names it, while the option plugs them; none otherwise. The ones read elsewhere (the
    /// Zappers, the paddle, the mats, the keypad, ABL Pinball, the keyboards) are none here.
    #[must_use]
    pub fn expansion_accessory(&self) -> Option<zax_gamedb::Expansion> {
        use zax_gamedb::Expansion;
        let expansion = zax_gamedb::expansion(self.data_crc);
        (self.options.expansion_accessories
            && matches!(
                expansion,
                Expansion::KonamiHyperShot
                    | Expansion::Pachinko
                    | Expansion::PartyTap
                    | Expansion::ExcitingBoxing
                    | Expansion::JissenMahjong
                    | Expansion::OekaKids
            ))
        .then_some(expansion)
    }

    /// The console pixel under `point` of the picture shown (0 to 1 across and down), none
    /// away from the picture.
    #[must_use]
    pub fn pixel_at(&self, point: Option<(f32, f32)>) -> Option<(i32, i32)> {
        let position = self.position_of(point);
        position
            .is_on_screen()
            .then_some((position.x, position.y))
    }

    /// LIBRETRO-PORTABLE L3: the game's Turbo File or Battle Box, which keep their content
    /// between plays: whichever the game database names, none otherwise.
    #[must_use]
    pub fn storage_accessory(&self) -> Option<zax_gamedb::Expansion> {
        use zax_gamedb::Expansion;
        let expansion = zax_gamedb::expansion(self.data_crc);
        matches!(expansion, Expansion::TurboFile | Expansion::BattleBox).then_some(expansion)
    }

    /// Plugs the game's Turbo File or Battle Box with `saved` (its file's content, empty for a
    /// new one).
    pub fn plug_storage(&mut self, saved: &[u8]) {
        match self.storage_accessory() {
            Some(zax_gamedb::Expansion::TurboFile) => self.ports_mut().set_turbo_file(Some(saved)),
            Some(zax_gamedb::Expansion::BattleBox) => self.ports_mut().set_battle_box(Some(saved)),
            _ => {}
        }
    }

    /// The content of the game's Turbo File or Battle Box, to keep.
    #[must_use]
    pub fn storage_content(&self) -> Option<Vec<u8>> {
        let ports = self.nes.bus().input();
        match self.storage_accessory()? {
            zax_gamedb::Expansion::TurboFile => ports.turbo_file().map(<[u8]>::to_vec),
            zax_gamedb::Expansion::BattleBox => ports.battle_box(),
            _ => None,
        }
    }

    /// LIBRETRO-PORTABLE L1: the sight of port `port`'s Zapper aimed with a stick, from the
    /// stick's axes this frame (-1 to 1, down positive), with the options' speed and dead zone:
    /// where it points, 0 to 1 across and down the picture shown.
    pub fn stick_aim(
        &mut self,
        port: usize,
        aim: zax_ports::aim::StickAim,
        stick: [f32; 2],
    ) -> (f32, f32) {
        let stick = zax_ports::aim::dead_zone(stick, self.options.stick_dead_zone);
        let (width, height) = self.picture_size();
        #[allow(clippy::cast_precision_loss)] // A picture's size.
        let aspect = height as f32 / width.max(1) as f32;
        #[allow(clippy::cast_possible_truncation)] // A frame's length.
        let seconds = (1.0 / self.frames_per_second()) as f32;
        let Some(sight) = self.stick_sights.get_mut(port) else {
            return (0.5, 0.5);
        };
        *sight = zax_ports::aim::stick_sight(
            aim,
            *sight,
            stick,
            self.options.stick_speed,
            seconds,
            aspect,
        );
        (sight[0], sight[1])
    }

    /// The paddle's knob turned and its button, as the frontend reports them this frame.
    pub fn feed_paddle(&mut self, input: crate::ports::PaddleInput) {
        self.knob = crate::ports::turn_knob(self.knob, input);
        self.nes
            .input_ports_mut()
            .set_paddle(self.knob, input.button);
    }

    /// The Super NES mouse moved by `dx`, `dy` and its buttons (bit 0 the left one).
    pub fn feed_mouse(&mut self, dx: i32, dy: i32, buttons: u8) {
        self.nes.input_ports_mut().move_mouse(dx, dy, buttons);
    }

    /// The mat's buttons held, button 1 in bit 0.
    pub fn feed_mat(&mut self, buttons: u16) {
        self.nes.input_ports_mut().set_mat(buttons);
    }

    /// The pads of players three (low byte) and four (high byte), in the NES pad's bit order.
    pub fn feed_extra_pads(&mut self, word: u16) {
        self.nes.input_ports_mut().set_extra_pads(word);
    }

    /// What the host gives the ports to resolve: the frontend's devices, the cabinet, the game
    /// database, the profile.
    fn port_inputs(&self) -> PortInputs {
        PortInputs {
            player: GamePorts {
                console: None,
                ports: self.chosen,
                four_players: None,
                rob: None,
            },
            vs: self.nes.vs_system().map(zax_nes::vs::VsSystem::wiring),
            expansion: zax_gamedb::expansion(self.data_crc),
            profile: self
                .three_d
                .as_ref()
                .and_then(crate::three_d::ThreeD::ports_asked),
            japanese: false,
            suggested: zax_gamedb::suggested_expansion(self.data_crc)
                .and_then(zax_ports::port_two_device),
        }
    }

    /// Plugs the devices of [`Core::port_plan`] into the console, and holds against the
    /// profile's scripts those a stronger source chose.
    fn apply_ports(&mut self) {
        let plan = self.port_plan();
        for (port, device) in plan.devices().into_iter().enumerate() {
            // Both ports exist: this cannot fail.
            let _ = self.nes.set_port_type(port, zax_ports::core_type(device));
        }
        // Release audit (2026-12-19): the accessory of port 2 and the adapter for players three
        // and four, as the application plugs them (`application.rs`, `engine_handle.rs`).
        let accessory = self.accessory();
        self.nes.input_ports_mut().set_accessory(accessory);
        let multitap = self.multitap();
        self.nes.set_multitap(multitap);
        // LIBRETRO-PORTABLE L1: the Bandai Hyper Shot of the games made for it, its Zapper on
        // port 2; its buttons are pad 1's, as the application reads them with player one's.
        let expansion = zax_gamedb::expansion(self.data_crc);
        self.nes.set_hyper_shot(
            expansion == zax_gamedb::Expansion::HyperShot
                && plan.devices()[1] == zax_ports::PortDevice::Zapper,
        );
        // LIBRETRO-PORTABLE L4: R.O.B. with the set the game database names for the game, as
        // the application's `zax_ports::rob` (the robot is in no port).
        let set = zax_ports::rob(self.options.rob, &self.port_inputs());
        if self.rob.as_ref().map(|(had, _)| *had) != set {
            self.rob = set.map(|set| {
                let accessory = match set {
                    zax_ports::RobSet::Gyro => zax_nes::rob::Accessory::gyromite(),
                    zax_ports::RobSet::Blocks => zax_nes::rob::Accessory::stack_up(),
                };
                (set, zax_nes::rob::Rob::new(accessory))
            });
            self.rob_frame.clear();
            self.framed = false;
        }
        // LIBRETRO-PORTABLE L3: the expansion port's accessories other than this game's are
        // unplugged (`crate::expansion::feed` plugs its own every frame).
        let own = self.expansion_accessory();
        let ports = self.nes.input_ports_mut();
        if own != Some(zax_gamedb::Expansion::KonamiHyperShot) {
            ports.set_konami_hyper_shot(None);
        }
        if own != Some(zax_gamedb::Expansion::Pachinko) {
            ports.set_pachinko(None);
        }
        if !matches!(
            own,
            Some(
                zax_gamedb::Expansion::PartyTap
                    | zax_gamedb::Expansion::ExcitingBoxing
                    | zax_gamedb::Expansion::JissenMahjong
            )
        ) {
            ports.set_button_box(None);
        }
        if own != Some(zax_gamedb::Expansion::OekaKids) {
            ports.set_tablet(None);
        }
        // Lot UM6578: City Patrolman's gun takes the light gun of port 2's aim and trigger.
        self.nes.set_city_patrolman(
            zax_gamedb::expansion(self.data_crc) == zax_gamedb::Expansion::CityPatrolman
                && plan.devices()[1] == zax_ports::PortDevice::Zapper,
        );
        if let Some(three_d) = self.three_d.as_mut() {
            three_d.set_port_locks(plan.locks());
        }
    }

    /// The device the console has in each port.
    #[must_use]
    pub fn port_types(&self) -> [ControllerPortType; 2] {
        [0, 1].map(|port| {
            self.nes
                .port_type(port)
                .unwrap_or(ControllerPortType::Controller)
        })
    }

    /// Plugs a Zapper into `port` (0 or 1), or a pad when `on` is false, as the frontend's
    /// device of that port.
    pub fn set_zapper(&mut self, port: usize, on: bool) {
        let device = if on {
            PortDevice::Zapper
        } else {
            PortDevice::Controller
        };
        self.set_port_device(port, Some(device));
    }

    /// Which ports have a Zapper plugged in.
    #[must_use]
    pub fn zappers(&self) -> [bool; 2] {
        self.port_types()
            .map(|kind| kind == ControllerPortType::Zapper)
    }

    /// The NES pixel the Zapper of `port` is aimed at, `None` away from the screen.
    #[must_use]
    pub fn zapper_aim(&self, port: usize) -> Option<(i32, i32)> {
        let aim = self.aim.lock().ok()?.get(port).copied()?;
        aim.is_on_screen().then_some((aim.x, aim.y))
    }

    /// Aims the Zapper of `port` at `point` of the picture shown, 0 to 1 across and down, or
    /// away from the screen. In 3D the aim goes through the camera to the picture's plane, as
    /// in the application.
    pub fn aim_zapper(&mut self, port: usize, point: Option<(f32, f32)>) {
        if let Some(pointer) = self.pointers.get_mut(port) {
            *pointer = point;
        }
        let position = self.position_of(point);
        if let Ok(mut aims) = self.aim.lock() {
            if let Some(aim) = aims.get_mut(port) {
                *aim = position;
            }
        }
    }

    /// The console pixel `point` of the picture shown is, 0 to 1 across and down (through the
    /// camera in 3D), or off the screen.
    fn position_of(&self, point: Option<(f32, f32)>) -> ZapperPosition {
        let (left, top, width, height, full_width, rows) = self.shown_area;
        let size = self.three_d_eye_size();
        let sbs = self.sbs_3d() != 0;
        let position = match point.map(|point| if sbs { in_eye(point) } else { point }) {
            Some(point) if self.three_d.is_some() => self
                .three_d
                .as_ref()
                .and_then(|three_d| three_d.aim(point, size))
                .unwrap_or(ZapperPosition::OFF_SCREEN),
            Some((x, y)) => {
                let margin = full_width.saturating_sub(256) / 2;
                let margin_y = rows.saturating_sub(240) / 2;
                #[allow(
                    clippy::cast_possible_truncation,
                    clippy::cast_precision_loss,
                    clippy::cast_possible_wrap
                )] // Screen pixels.
                let to_pixel = |along: f32, size: u32, start: u32, origin: u32| {
                    // The far edge (1.0) is the last pixel shown, not the one past it.
                    let within = ((along.clamp(0.0, 1.0) * size as f32).floor() as i32)
                        .min(size as i32 - 1)
                        .max(0);
                    within + start as i32 - origin as i32
                };
                ZapperPosition::new(
                    to_pixel(x, width, left, margin),
                    to_pixel(y, height, top, margin_y),
                )
            }
            _ => ZapperPosition::OFF_SCREEN,
        };
        position
    }

    /// Where to draw a crosshair on the 3D picture: each Zapper's pointer, 0 to 1 across and
    /// down; none without the option or outside 3D.
    #[must_use]
    pub fn three_d_crosshairs(&self) -> Vec<(f32, f32)> {
        self.three_d_sights()
            .into_iter()
            .map(|(x, y, _)| (x, y))
            .collect()
    }

    /// [`Core::three_d_crosshairs`] with the sight of each (LIBRETRO-PORTABLE L2): the picture
    /// of its port's Zapper, none for the cross.
    #[must_use]
    pub fn three_d_sights(&self) -> Vec<(f32, f32, Option<std::sync::Arc<zax_hdpacks::image::Rgba>>)> {
        if !self.options.zapper_crosshair || self.three_d.is_none() {
            return Vec::new();
        }
        let zappers = self.zappers();
        let points = (0..2)
            .filter(|&port| zappers[port])
            .filter_map(|port| {
                self.pointers[port].map(|point| (point, self.sight_of(port, zappers)))
            });
        if self.sbs_3d() == 0 {
            return points.map(|((x, y), sight)| (x, y, sight)).collect();
        }
        // Side by side: the crosshair in each eye, where the aim falls in it.
        points
            .flat_map(|(point, sight)| {
                let (x, y) = in_eye(point);
                [(x / 2.0, y, sight.clone()), (0.5 + x / 2.0, y, sight)]
            })
            .collect()
    }

    /// The sight of the Zapper of `port`: its option's picture, the player's colour by default
    /// (player one's for a lone Zapper, as the application's first Zapper), none for the cross.
    fn sight_of(&self, port: usize, zappers: [bool; 2]) -> Option<std::sync::Arc<zax_hdpacks::image::Rgba>> {
        let player = if zappers == [true; 2] { port } else { 0 };
        crate::sights::picture_for(&self.options.zapper_sight[port], player)
    }

    /// Draws a crosshair where each Zapper is aimed, on the 2D picture just made.
    fn draw_crosshairs(&mut self) {
        let zappers = self.zappers();
        if !self.options.zapper_crosshair || zappers == [false; 2] {
            return;
        }
        let (left, top, width, height, full_width, rows) = self.shown_area;
        let margin = i32::try_from(full_width.saturating_sub(256) / 2).unwrap_or(0);
        let margin_y = i32::try_from(rows.saturating_sub(240) / 2).unwrap_or(0);
        let aims = self
            .aim
            .lock()
            .map_or([ZapperPosition::OFF_SCREEN; 2], |aims| *aims);
        let (w, h) = (
            i32::try_from(width).unwrap_or(0),
            i32::try_from(height).unwrap_or(0),
        );
        for (port, aim) in aims.iter().enumerate() {
            if !zappers[port] || !aim.is_on_screen() {
                continue;
            }
            let x = aim.x + margin - i32::try_from(left).unwrap_or(0);
            let y = aim.y + margin_y - i32::try_from(top).unwrap_or(0);
            // LIBRETRO-PORTABLE L2: the player's sight, a picture of the `crosshairs` folder.
            if let Some(sight) = self.sight_of(port, zappers) {
                crate::sights::draw(&mut self.frame, (w, h), &sight, (x, y));
                continue;
            }
            // A white cross with a black edge, 4 pixels each way, the centre left clear.
            for (dx, dy) in (-5_i32..=5).flat_map(|d| [(d, 0), (0, d)]) {
                if dx.abs() + dy.abs() < 2 {
                    continue;
                }
                for (ex, ey, colour) in [
                    (1_i32, 0_i32, 0x0000_0000_u32),
                    (-1, 0, 0x0000_0000),
                    (0, 1, 0x0000_0000),
                    (0, -1, 0x0000_0000),
                    (0, 0, 0x00FF_FFFF),
                ] {
                    let edge = (ex, ey) != (0, 0);
                    if edge && (dx.abs() == 5 || dy.abs() == 5) {
                        continue;
                    }
                    let (px, py) = (x + dx + ex, y + dy + ey);
                    if px < 0 || py < 0 || px >= w || py >= h {
                        continue;
                    }
                    let index = usize::try_from(py * w + px).unwrap_or(usize::MAX);
                    if let Some(pixel) = self.frame.get_mut(index) {
                        if !edge || *pixel != 0x00FF_FFFF {
                            *pixel = colour;
                        }
                    }
                }
            }
        }
    }

    /// Whether the region in force is PAL's frame rate.
    #[must_use]
    pub fn is_pal(&self) -> bool {
        matches!(self.nes.region(), NesRegion::Pal | NesRegion::Dendy)
    }

    /// The size every state of this game fits in: the machine's (the image is not in it: the
    /// frontend keeps the ROM, and the bound with it covers the state without it), then in 3D
    /// the scripts' `PData` block, then [`HALF_BYTES`] for the picture between two frames the
    /// 120 Hz scrolling owes (so that the frontend's run-ahead and rewind keep its pace).
    #[must_use]
    pub fn state_size(&self) -> usize {
        let scripts = if self.three_d.is_some() {
            zax_scripting::persistent::BLOCK_SIZE
        } else {
            0
        };
        self.nes.max_state_size() + scripts + HALF_BYTES
    }

    /// Writes the state into `out`, which is [`Core::state_size`] long; false when it does not
    /// fit.
    pub fn save_state(&self, out: &mut [u8]) -> bool {
        let Ok(state) = self.nes.save_state(false) else {
            return false;
        };
        let machine = self.nes.max_state_size();
        if state.len() > machine || out.len() < machine {
            return false;
        }
        let (head, tail) = out.split_at_mut(machine);
        head[..state.len()].copy_from_slice(&state);
        head[state.len()..].fill(0);
        tail.fill(0);
        if let Some(block) = self
            .three_d
            .as_ref()
            .and_then(crate::three_d::ThreeD::persistent_data)
        {
            if let Some(room) = tail.get_mut(..block.len()) {
                room.copy_from_slice(&block);
            }
        }
        if let (Some(shift), Some(room)) = (self.half, tail.len().checked_sub(HALF_BYTES)) {
            tail[room] = 1;
            tail[room + 1..room + HALF_BYTES].copy_from_slice(&shift.to_le_bytes());
        }
        true
    }

    /// Restores a state [`Core::save_state`] wrote.
    pub fn load_state(&mut self, data: &[u8]) -> bool {
        self.half = data
            .len()
            .checked_sub(HALF_BYTES)
            .and_then(|at| data.get(at..))
            .filter(|half| half[0] == 1)
            .and_then(|half| half[1..].try_into().ok())
            .map(f32::from_le_bytes)
            .filter(|_| self.doubled());
        let region = self.nes.region();
        let loaded = self.nes.try_load_state(data, 0).is_ok();
        self.nes.set_region(region);
        // A state carries the devices of when it was made: the ports stay the game's.
        self.apply_ports();
        let machine = self.nes.max_state_size();
        if let (true, Some(three_d), Some(block)) = (
            loaded,
            self.three_d.as_ref(),
            data.get(machine..machine + zax_scripting::persistent::BLOCK_SIZE),
        ) {
            three_d.restore_persistent_data(block);
        }
        loaded
    }

    /// The console's 2 KiB of work RAM.
    pub fn system_ram(&mut self) -> &mut [u8] {
        self.nes.bus_mut().ram_mut()
    }

    /// The cartridge's work RAM at `$6000` (8 KiB unless the board or the header asks for more;
    /// the Disk System's 32 KiB at `$6000-$DFFF`), battery-backed or not.
    pub fn work_ram(&mut self) -> &mut [u8] {
        match self.nes.cartridge_mut() {
            Some(cartridge) => cartridge.work_ram_mut(),
            None => &mut [],
        }
    }

    /// The cartridge's battery-backed RAM (none for most games).
    pub fn save_ram(&mut self) -> &mut [u8] {
        match self.nes.cartridge_mut() {
            Some(cartridge) => cartridge.battery_ram_mut(),
            None => &mut [],
        }
    }

    /// The reset button.
    pub fn reset(&mut self) {
        self.half = None;
        self.nes.soft_reset();
    }
}

/// The colours of a picture: the palette's 64, or with a colour emphasis plane its 512 (lot
/// FIDPLUS-D2b), each pixel taking the emphasis it was drawn with, as the app's 2D picture.
struct Colours(Vec<u32>);

impl Colours {
    /// The table for a picture of `pixels` pixels with the emphasis plane `emphasis` (empty, or
    /// not of the picture's size, for none).
    fn of(emphasis: &[u8], pixels: usize) -> Self {
        if emphasis.is_empty() || emphasis.len() != pixels {
            return Self(palette_colours().to_vec());
        }
        Self(
            (0..512_usize)
                .map(|entry| {
                    #[allow(clippy::cast_possible_truncation)] // 0-7
                    let bits = (entry >> 6) as u8;
                    pack(zax_engine3d::palette::nes_color_emphasized(
                        entry & 0x3F,
                        bits,
                    ))
                })
                .collect(),
        )
    }

    /// Whether the table carries the emphasis.
    fn emphasized(&self) -> bool {
        self.0.len() == 512
    }

    /// The colour of NES colour `index` at picture pixel `pixel`.
    fn get(&self, index: u8, emphasis: &[u8], pixel: usize) -> u32 {
        let index = usize::from(index & 0x3F);
        let bits = if self.emphasized() {
            usize::from(emphasis.get(pixel).copied().unwrap_or(0) & 7)
        } else {
            0
        };
        self.0[(bits << 6) | index]
    }
}

/// NES20DB step 7b: the 0RGB of a pixel of the VT colour frame `vt` at screen `x`, `y`, when it
/// holds a colour of the chip's own.
fn vt_colour(vt: Option<&[u32]>, x: Option<usize>, y: Option<usize>) -> Option<u32> {
    let (x, y) = (x?, y?);
    if x >= 256 || y >= 240 {
        return None;
    }
    let entry = *vt?.get(y * 256 + x)?;
    (entry & zax_nes::ppu::VT_COLOR != 0).then_some(entry & 0x00FF_FFFF)
}

/// An RGB colour as 0RGB.
fn pack(rgb: zax_engine3d::palette::Rgb24) -> u32 {
    (u32::from(rgb.r) << 16) | (u32::from(rgb.g) << 8) | u32::from(rgb.b)
}

/// The NES colours of the palette in force, 0RGB.
fn palette_colours() -> [u32; 64] {
    let mut colours = [0_u32; 64];
    for (index, colour) in colours.iter_mut().enumerate() {
        *colour = pack(zax_engine3d::palette::nes_color(index));
    }
    colours
}

/// A part of a picture: left, top, width, height.
type Areas = (usize, usize, usize, usize);

/// Lot SBS: a point of the whole side by side picture (0 to 1 across and down) as the point of
/// the eye it falls in.
fn in_eye((x, y): (f32, f32)) -> (f32, f32) {
    let across = x.clamp(0.0, 1.0) * 2.0;
    (if across < 1.0 { across } else { across - 1.0 }, y)
}

/// Whether the frame before, `width` pixels behind on the side `left` (the camera moved right),
/// shows what the frame just run does next to that edge: nine pixels in ten the same over the
/// 16 columns there, on `rows` (the app's `frames_match`).
fn frames_match(
    previous: &[u8],
    current: &[u8],
    rows: std::ops::Range<usize>,
    width: usize,
    left: bool,
) -> bool {
    const COLUMNS: usize = 16;
    let (mut same, mut total) = (0usize, 0usize);
    for row in rows {
        let base = row * 256;
        for column in 0..COLUMNS {
            let (shown, before) = if left {
                (column, column + width)
            } else {
                (255 - column, 255 - column - width)
            };
            total += 1;
            same += usize::from(current[base + shown] == previous[base + before]);
        }
    }
    total > 0 && same * 10 >= total * 9
}

/// LIBRETRO-PORTABLE L4: the player's hand over R.O.B.'s panel, a white glove pointing up, its
/// fingertip at `at` of the 0RGB picture `frame` (`width` by `height`), and what it holds (the
/// application's glove, `zax-app/src/rob/view.rs`, in pixels).
fn draw_hand(frame: &mut [u32], (width, height): (u32, u32), at: (i32, i32), holding: Option<[f32; 4]>) {
    let mut fill = |x0: i32, y0: i32, x1: i32, y1: i32, colour: u32| {
        for y in (at.1 + y0).max(0)..(at.1 + y1).min(i32::try_from(height).unwrap_or(0)) {
            for x in (at.0 + x0).max(0)..(at.0 + x1).min(i32::try_from(width).unwrap_or(0)) {
                let index = usize::try_from(y).unwrap_or(0) * width as usize
                    + usize::try_from(x).unwrap_or(0);
                if let Some(pixel) = frame.get_mut(index) {
                    *pixel = colour;
                }
            }
        }
    };
    let (ink, white) = (0x000D_0D0D_u32, 0x00FA_FAF5_u32);
    if let Some([r, g, b, _]) = holding {
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // 0 to 1, as bytes.
        let byte = |value: f32| u32::from((value.clamp(0.0, 1.0) * 255.0).round() as u8);
        fill(6, 11, 23, 29, ink);
        fill(7, 12, 22, 28, (byte(r) << 16) | (byte(g) << 8) | byte(b));
    }
    // The finger, the palm and the cuff, each with its edge.
    for (x0, y0, x1, y1) in [(-3, 0, 4, 14), (-4, 9, 15, 25), (-3, 24, 14, 30)] {
        fill(x0 - 1, y0 - 1, x1 + 1, y1 + 1, ink);
    }
    for (x0, y0, x1, y1) in [(-3, 0, 4, 14), (-4, 9, 15, 25), (-3, 24, 14, 30)] {
        fill(x0, y0, x1, y1, white);
    }
    fill(-3, 24, 14, 25, ink);
}

/// Whether the board numbered `mapper` (submapper `submapper`) is one whose games alternate two
/// pictures, Something Nerdy's MXM boards: the application's `frame_blend::board_dithers`
/// (the application crate is out of a core's reach), keep them the same.
#[must_use]
pub const fn board_dithers(mapper: i32, submapper: i32) -> bool {
    matches!((mapper, submapper), (800 | 801, _) | (128, 0) | (220, 1))
}

/// The half and half mix of two 0RGB pixels, each channel rounded down.
#[must_use]
pub const fn mix_pixels(a: u32, b: u32) -> u32 {
    (a & b) + (((a ^ b) & 0x00FE_FEFE) >> 1)
}

#[cfg(test)]
mod tests {
    use super::Colours;

    #[test]
    fn a_picture_without_emphasis_takes_the_palette() {
        let colours = Colours::of(&[], 4);
        assert!(!colours.emphasized());
        let plain = super::palette_colours();
        assert_eq!(colours.get(0x16, &[], 2), plain[0x16]);
    }

    #[test]
    fn each_pixel_takes_its_own_emphasis() {
        let emphasis = [0, 7, 1];
        let colours = Colours::of(&emphasis, 3);
        let plain = super::palette_colours();
        assert_eq!(colours.get(0x30, &emphasis, 0), plain[0x30]);
        let dark = super::pack(zax_engine3d::palette::nes_color_emphasized(0x30, 7));
        assert_eq!(colours.get(0x30, &emphasis, 1), dark);
        assert_ne!(dark, plain[0x30]);
        // A plane not of the picture's size is no plane.
        assert!(!Colours::of(&emphasis, 4).emphasized());
    }

    /// The flicker fix mixes each channel half and half, and only the MXM boards ask for it.
    #[test]
    fn the_flicker_fix_mixes_the_mxm_boards_frames() {
        assert_eq!(super::mix_pixels(0x00FF_0000, 0x0000_00FF), 0x007F_007F);
        assert_eq!(super::mix_pixels(0x0012_3456, 0x0012_3456), 0x0012_3456);
        assert_eq!(super::mix_pixels(0x00FF_FFFF, 0x00FF_FFFF), 0x00FF_FFFF);
        assert!(super::board_dithers(800, 0));
        assert!(super::board_dithers(801, 3));
        assert!(super::board_dithers(128, 0));
        assert!(!super::board_dithers(128, 1));
        assert!(super::board_dithers(220, 1));
        assert!(!super::board_dithers(4, 0));
    }
}
