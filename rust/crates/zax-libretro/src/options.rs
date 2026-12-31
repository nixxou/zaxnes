//! The core options `RetroArch` shows (the libretro "variables"): their keys, their choices, and
//! how their values make [`Options`]. The first choice of each is its default.

use zax_nes::builtin_patches::{HackOption, COMMON_OPTIONS};
use zax_nes::ppu::SpriteLimit;
use zax_nes::NesRegion;
use zax_settings::catalogue::SettingId;
use zax_settings::core_options::{self, LibretroCoreOption};
use zax_settings::meta::{SettingEffect, SettingKind};
use zax_settings::presets::{PRESETS, V};

use crate::machine::{self, Machine, Variant};
use crate::picture::{self, Picture};

use crate::core::{Options, RegionChoice, ThreeDAspect};
use crate::three_d::RenderOptions;

/// The value of the choice named `text` among `choices`, `default` for none.
fn choice(choices: &[(&str, i32)], text: Option<String>, default: i32) -> i32 {
    text.and_then(|text| choices.iter().find(|(name, _)| *name == text))
        .map_or(default, |(_, value)| *value)
}

const WIDESCREEN: &str = "zaxnes_widescreen";
const RATIO: &str = "zaxnes_widescreen_ratio";
const ADVANCED: &str = "zaxnes_widescreen_advanced";
const REGION: &str = "zaxnes_region";
const SPRITE_LIMIT: &str = "zaxnes_sprite_limit";
/// Lot SCALING: the shape of a console pixel, as the application's `video.pixel_aspect`.
const PIXEL_ASPECT: &str = "zaxnes_pixel_aspect";
/// Its choices, the default first.
const PIXEL_ASPECTS: [(&str, u8); 3] = [
    ("Square pixels", 2),
    ("Auto (console)", 0),
    ("8:7 (NTSC)", 1),
];
const PALETTE: &str = "zaxnes_palette";
const RENDERER: &str = "zaxnes_renderer";
const RESOLUTION: &str = "zaxnes_3d_resolution";
const ANTI_ALIAS: &str = "zaxnes_3d_anti_alias";
const SHADOWS: &str = "zaxnes_3d_shadows";
const STYLE: &str = "zaxnes_3d_style";
const REFLECTIONS: &str = "zaxnes_3d_reflections";
const SKY: &str = "zaxnes_3d_sky";
const FAST_LUA: &str = "zaxnes_3d_fast_lua";
const EXTRA: &str = "zaxnes_widescreen_extra";
const SMOOTH: &str = "zaxnes_smooth_120";
const SMOOTH_AHEAD: &str = "zaxnes_smooth_ahead";
/// The 120 Hz scrolling in 3D as well.
const SMOOTH_3D: &str = "zaxnes_smooth_3d";
const STRICT: &str = "zaxnes_widescreen_strict_edges";
const FORCE: &str = "zaxnes_widescreen_other_versions";
const OVERSCAN: [&str; 4] = [
    "zaxnes_overscan_top",
    "zaxnes_overscan_bottom",
    "zaxnes_overscan_left",
    "zaxnes_overscan_right",
];
const OVERSCAN_NAMES: [&str; 4] = ["top", "bottom", "left", "right"];
/// The pixels a side of the overscan may leave out.
const OVERSCAN_PIXELS: [u8; 9] = [0, 4, 8, 12, 16, 20, 24, 28, 32];
/// The application's `WIDESCREEN_EXTRA_PERCENT`.
const EXTRA_PERCENT: [u16; 14] = [0, 5, 10, 15, 20, 25, 30, 40, 50, 75, 100, 150, 200, 300];

/// The anti-aliasing levels of `video.anti_alias`, by their value, the default first.
const ANTI_ALIASES: [(&str, i32); 4] = [("MSAA 4x", 1), ("Off", 0), ("MSAA 8x", 2), ("SMAA", 3)];
/// The skies of `scene.skybox`, by their value, the default first.
const SKIES: [(&str, i32); 4] = [
    ("Default", -1),
    ("Colour", 0),
    ("Gradient", 1),
    ("Fantasy", 2),
];

/// The 3D resolutions, by their stored value: the 16:9 size the option has always stored, of
/// which the height counts (the width follows the 3D's shape, `zaxnes_3d_aspect`).
const RESOLUTIONS: [(u32, u32); 8] = [
    (426, 240),
    (640, 360),
    (854, 480),
    (960, 540),
    (1280, 720),
    (1920, 1080),
    (2560, 1440),
    (3840, 2160),
];
/// The resolution without a choice.
const DEFAULT_RESOLUTION: (u32, u32) = (1280, 720);
/// The shape of the 3D picture.
const ASPECT: &str = "zaxnes_3d_aspect";
/// Lot SBS in the core (LIBRETRO-MORE): the 3D seen by two eyes, side by side.
const SBS_3D: &str = "zaxnes_sbs_3d";
const SBS_STRENGTH: &str = "zaxnes_sbs_3d_strength";
/// Lot LIBRETRO-MORE: the Mesen HD pack of the game, in 2D.
const HD_PACK: &str = "zaxnes_hd_pack";
/// The two pictures a Famicom 3D System game draws for its glasses, side by side (2D).
const SBS_FAMICOM: &str = "zaxnes_sbs_famicom_3d";
/// Off, Half SBS (each eye squeezed into half the width), Full SBS (each eye at full size).
const SBS_LAYOUTS: [&str; 3] = ["Off", "Half SBS", "Full SBS"];
const SBS_STRENGTHS: [&str; 8] = [
    "0.25", "0.50", "0.75", "1.00", "1.50", "2.00", "2.50", "3.00",
];
const ASPECTS: [&str; 3] = ["16:9", "4:3", "Widescreen ratio"];
/// The prefix of the options of the game's hack: the option's own key follows.
const HACK: &str = "zaxnes_hack_";
/// The performance / fidelity preset (`zax_settings::presets`).
const PRESET: &str = "zaxnes_preset";
/// The presets' names, in the order of `PRESETS`.
const PRESET_NAMES: [&str; 5] = ["Fastest", "Fast", "Balanced", "Faithful", "Most faithful"];
/// The preset in force without a choice: Balanced, as in the application.
const DEFAULT_PRESET: usize = 2;
/// The value of an option a preset sets that leaves it to the preset.
const FOLLOW: &str = "preset";
/// The settings a preset writes that the core options carry through the catalogue.
const PRESET_CATALOGUE: [SettingId; 3] = [
    SettingId::VideoCompositeSignal,
    SettingId::EmuOamDecay,
    SettingId::EmuOamaddrWriteCorruption,
];
/// The settings a preset writes that no core option shows: the quality of the Enhanced style.
const PRESET_HIDDEN: [SettingId; 4] = [
    SettingId::RenderStyleSsrQuality,
    SettingId::RenderStyleAo,
    SettingId::RenderStyleAoQuality,
    SettingId::RenderStylePixelShadow,
];

/// The value preset `preset` writes for `id`, as the catalogue's number.
fn preset_value(preset: usize, id: SettingId) -> Option<i32> {
    PRESETS[preset.min(PRESETS.len() - 1)]
        .values
        .iter()
        .find(|(setting, ..)| *setting == id)
        .map(|(_, value, _)| match *value {
            V::B(on) => i32::from(on),
            V::I(number) | V::E(number) => number,
        })
}

/// A crosshair where a Zapper is aimed.
const CROSSHAIR: &str = "zaxnes_zapper_crosshair";

/// Release audit (2026-12-19): the flicker fix of the MXM boards' games, the application's
/// `emu.mxm_flicker_fix` as its frame blend.
const MXM_FLICKER: &str = "zaxnes_mxm_flicker_fix";

/// Release audit (2026-12-19): the adapter for players three and four (the application's
/// "Four players"), its values in `zax_ports::FourPlayers`'s order.
const FOUR_PLAYERS: &str = "zaxnes_four_players";
const FOUR_PLAYER_CHOICES: [&str; 3] = ["Auto", "Off", "On"];

/// LIBRETRO-PORTABLE L1: what aims the Zapper of port 1 and of port 2
/// (`ports::ZapperAim::ALL`), the speed of a relative stick's sight and the stick's dead zone.
const ZAPPER_AIM: [&str; 2] = ["zaxnes_zapper_aim_1", "zaxnes_zapper_aim_2"];
const STICK_SPEED: &str = "zaxnes_zapper_stick_speed";
const STICK_SPEEDS: [&str; 8] = ["1", "0.25", "0.5", "0.75", "1.5", "2", "3", "4"];
const STICK_DEAD_ZONE: &str = "zaxnes_zapper_stick_dead_zone";
const STICK_DEAD_ZONES: [&str; 7] = ["15%", "0%", "5%", "10%", "20%", "30%", "40%"];

/// LIBRETRO-PORTABLE L2: the sight of the Zapper of port 1 and of port 2: the cross, or a PNG
/// file of `<system folder>/Zaxnes/crosshairs` (`crate::sights`).
const ZAPPER_SIGHT: [&str; 2] = ["zaxnes_zapper_sight_1", "zaxnes_zapper_sight_2"];
const CROSS: &str = "Cross";
/// The default sight: the player's colour (red, blue), the files `player1.png` / `player2.png`.
const PLAYER_COLOUR: &str = "Player colour";

/// LIBRETRO-PORTABLE L3: the Famicom expansion port's accessories of the games made for them.
const EXPANSION: &str = "zaxnes_expansion_accessories";

/// LIBRETRO-PORTABLE L4: R.O.B., its room, its arm turned left for right.
const ROB: &str = "zaxnes_rob";
const ROB_ROOM: &str = "zaxnes_rob_room";
const ROB_INVERT: &str = "zaxnes_rob_invert";

/// Which loop runs the console.
const CORE_VARIANT: &str = "zaxnes_core_variant";
const VARIANTS: [&str; 3] = ["Standard", "Fidelity+", "Fast"];

/// A line of explanation for each console setting (the application's tooltips, shortened).
const MACHINE_INFO: [(SettingId, &str); 24] = [
    (
        SettingId::EmuCartridgeDb,
        "Completes what an old iNES header cannot say (chip revision, save RAM, region) from a \
         database of about 21 000 dumps. Never changes the mapper, but for a few proven dumps.",
    ),
    (
        SettingId::EmuNes20Header,
        "When a NES 2.0 header and the database disagree. Smart: a field that copies the 2021 \
         database takes today's value, a field chosen by hand stays. A battery is never removed.",
    ),
    (
        SettingId::EmuPowerOnRam,
        "What the work RAM holds at power-on. The FCEUX pattern is what a few games need; \
         Zeros is Mesen's; Random changes at every power-on.",
    ),
    (
        SettingId::EmuPowerOnPpuRam,
        "What the video chip's memories hold at power-on.",
    ),
    (
        SettingId::EmuCpuPpuAlignment,
        "How the processor's and the video chip's clocks line up at power-on (0 to 3, as \
         AccuracyCoin numbers them); a few defects depend on it.",
    ),
    (
        SettingId::EmuCpuApuParity,
        "Where the processor's and the sound unit's two-cycle rhythm starts at power-on.",
    ),
    (
        SettingId::EmuPpuRevision,
        "The video chip's revision. Before the 2C02G, the palette cannot be read back.",
    ),
    (
        SettingId::EmuCpuRevision,
        "The processor's revision; the letterless RP2A03 of the first Famicoms has a simpler \
         noise channel.",
    ),
    (
        SettingId::EmuMmc3Revision,
        "The MMC3 revision of a cartridge that has one; the cartridge's follows the header and \
         the database.",
    ),
    (
        SettingId::EmuOamCorruption,
        "Switching the picture off in the middle of a line damages a row of sprite memory, as \
         on the console.",
    ),
    (
        SettingId::EmuPpuBusConflicts,
        "A game reading video memory while the picture is drawn collides with the video \
         chip's own reads, as on the console.",
    ),
    (
        SettingId::EmuOamaddrBug,
        "A sprite memory address left at 8 or more copies eight bytes over the first eight \
         (2C02G and later, NTSC).",
    ),
    (
        SettingId::EmuOamaddrWriteCorruption,
        "A defect reported for the 2C02G; most consoles do not show it.",
    ),
    (
        SettingId::EmuOamDecay,
        "Sprite memory fades when the picture is off for long; sprites shown again unsent come \
         back scrambled.",
    ),
    (
        SettingId::EmuPowerOnTop,
        "The video chip starts at the top of the picture, as the console does.",
    ),
    (
        SettingId::EmuPpu2006Delay,
        "A new video address takes effect three dots later, as on the console.",
    ),
    (
        SettingId::EmuPpu2006Glitch,
        "A new video address landing on the tile step mixes the scroll, as on the console.",
    ),
    (
        SettingId::EmuPpu2000Glitch,
        "Control and scroll writes on precise dots glitch a line, on some consoles.",
    ),
    (
        SettingId::EmuPaletteCorruption,
        "Switching the picture off mid-line can change palette colours (alignment 2).",
    ),
    (
        SettingId::EmuPpuResetLine,
        "The front-loading NES: the video chip ignores the game's writes for half a frame after \
         power-on or Reset.",
    ),
    (
        SettingId::AudioConsoleProfile,
        "The sound through the filters of one real console (measured by BeesNES); None keeps \
         the usual sound.",
    ),
    (
        SettingId::EmuMxmFast,
        "The fast paths of Something Nerdy's MXM-1 board (Former Dawn, Hover Boots): the same \
         pictures and sounds, much less work for the processor.",
    ),
    (
        SettingId::EmuRainbowNetwork,
        "Lets the Rainbow board's ESP chip (mapper 682) use the network of this machine, for \
         the games that play online.",
    ),
    (
        SettingId::EmuEverDrive,
        "The EverDrive N8 Pro around the game: its SD card is the folder \
         Zaxnes/systems/everdrive/sd of the system folder, as in the application. Auto for the \
         games that ask for it.",
    ),
];

/// A line of explanation for each picture setting.
const PICTURE_INFO: [(SettingId, &str); 13] = [
    (
        SettingId::VideoTvModel,
        "The television the colours go through: a modern screen, or the tube of a NTSC, \
         Japanese or PAL set.",
    ),
    (SettingId::VideoTvHue, "The television's tint knob."),
    (
        SettingId::VideoTvSaturation,
        "The television's colour knob.",
    ),
    (
        SettingId::VideoTvContrast,
        "The television's contrast knob.",
    ),
    (
        SettingId::VideoTvBrightness,
        "The television's brightness knob.",
    ),
    (
        SettingId::VideoCompositeSignal,
        "Decodes the picture from the console's composite signal, as a television did: colour \
         bleeding, dot crawl. 2D only.",
    ),
    (
        SettingId::VideoSignalKind,
        "The cable: composite, S-Video (sharper) or RF (the aerial plug, with snow and ghost).",
    ),
    (
        SettingId::VideoDecoderSharpness,
        "How sharp the television's decoder is.",
    ),
    (
        SettingId::VideoCombFilter,
        "A comb filter, as better televisions had: less colour bleeding on edges.",
    ),
    (
        SettingId::VideoFrozenDotCrawl,
        "Every frame at the same signal phase: no dot crawl.",
    ),
    (
        SettingId::VideoRfNoise,
        "The snow of the RF signal, in percent.",
    ),
    (
        SettingId::VideoRfGhost,
        "The ghost of the RF signal, in percent.",
    ),
    (
        SettingId::VideoEmphasis3d,
        "The 3D scene takes the picture's most common colour emphasis (some games tint the \
         screen with it).",
    ),
];

/// The prefix of the options common to every game's hack (`COMMON_OPTIONS`).
const AID: &str = "zaxnes_aid_";
/// A common option's value that leaves each pack its own default.
const PACK_DEFAULT: &str = "pack default";
/// A game's hack option's value that follows the common option of the same key.
const COMMON_SETTING: &str = "common setting";

const RATIOS: [(&str, f32); 4] = [
    ("16:9", 16.0 / 9.0),
    ("16:10", 16.0 / 10.0),
    ("3:2", 3.0 / 2.0),
    ("21:9", 21.0 / 9.0),
];

/// The palettes, by their index in `zax_engine3d::palette`.
const PALETTES: [&str; 11] = [
    "Zaxnes",
    "Mesen",
    "FCEUX",
    "Nestopia YUV",
    "Nestopia RGB",
    "Smooth FBX",
    "NES Classic FBX",
    "Composite Direct FBX",
    "PVM Style FBX",
    "Sony CXA2025AS",
    "Wavebeam",
];

/// A submenu of the core options (libretro's option categories, v2): its key, its name and its
/// line of explanation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Category {
    pub key: &'static str,
    pub label: &'static str,
    pub info: &'static str,
}

/// The submenus, in the order the frontend lists them: the application's pages (owner request,
/// 2026-11-29). The options keep their keys whatever submenu they are in.
pub const CATEGORIES: [Category; 6] = [
    Category {
        key: "image",
        label: "2D picture",
        info: "The shape of the console's pixels and the overscan.",
    },
    Category {
        key: "signal",
        label: "Signal and colours",
        info: "The palette, the television, the console's video signal, the sprites per line.",
    },
    Category {
        key: "three_d",
        label: "3D",
        info: "The 3D of the games that have a profile.",
    },
    Category {
        key: "widescreen",
        label: "Widescreen and hacks",
        info: "The widescreen of the games with a widescreen hack, and the options of their hacks.",
    },
    Category {
        key: "emulation",
        label: "Emulation",
        info: "The console itself, and the 120 Hz scrolling.",
    },
    Category {
        key: "audio",
        label: "Audio",
        info: "The console's sound.",
    },
];

/// The eyes' distance `text` gives, `default` for none.
fn strength(text: Option<String>, default: f32) -> f32 {
    text.and_then(|text| text.parse::<f32>().ok())
        .unwrap_or(default)
}

/// The side by side layout `text` names (0 off, 1 Half SBS, 2 Full SBS), `default` for none.
fn layout(text: Option<String>, default: u8) -> u8 {
    text.and_then(|text| SBS_LAYOUTS.iter().position(|name| *name == text))
        .and_then(|index| u8::try_from(index).ok())
        .unwrap_or(default)
}

/// The submenu of the option `key` (owner request, 2026-11-29: the application's pages), and its
/// place in it: the region, the core variant, the Zapper and the smooth scrolling first in
/// Emulation, the console's hardware after them.
fn placed(key: &str, category: &'static str) -> (&'static str, u8) {
    match key {
        PALETTE | SPRITE_LIMIT => ("signal", 0),
        "zaxnes_video_emphasis_3d" => ("three_d", 0),
        _ if key.starts_with("zaxnes_video_") => ("signal", 0),
        REGION => ("emulation", 0),
        CORE_VARIANT => ("emulation", 1),
        // The Zapper's options together, in the order they are declared.
        CROSSHAIR
        | "zaxnes_zapper_aim_1"
        | "zaxnes_zapper_aim_2"
        | STICK_SPEED
        | STICK_DEAD_ZONE
        | "zaxnes_zapper_sight_1"
        | "zaxnes_zapper_sight_2" => ("emulation", 2),
        MXM_FLICKER => ("emulation", 6),
        FOUR_PLAYERS | EXPANSION | ROB | ROB_ROOM | ROB_INVERT | BARCODE => ("emulation", 7),
        SMOOTH => ("emulation", 3),
        SMOOTH_AHEAD => ("emulation", 4),
        SMOOTH_3D => ("emulation", 5),
        "zaxnes_audio_console_profile" => ("audio", 0),
        _ if key.starts_with(AID) || key.starts_with(HACK) => ("widescreen", 1),
        _ if category == "emulation" => ("emulation", 9),
        _ => (category, 0),
    }
}

/// One core option: its key (never renamed, the frontend keeps its value under it), its name in
/// the flat list and in its submenu, its line of explanation, its submenu, and its values, each
/// with the label shown (none: the value itself). The first value is the default.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Declaration {
    pub key: String,
    pub label: String,
    pub label_in_category: String,
    pub info: String,
    pub category: &'static str,
    pub values: Vec<(String, Option<String>)>,
    pub default: String,
}

impl Declaration {
    fn new(key: &str, label: &str, in_category: &str, category: &'static str, info: &str) -> Self {
        Self {
            key: key.to_owned(),
            label: label.to_owned(),
            label_in_category: in_category.to_owned(),
            info: info.to_owned(),
            category,
            values: Vec::new(),
            default: String::new(),
        }
    }

    /// With these values, shown as they are.
    fn values<S: AsRef<str>>(mut self, values: impl IntoIterator<Item = S>) -> Self {
        self.values = values
            .into_iter()
            .map(|value| (value.as_ref().to_owned(), None))
            .collect();
        self.default = self
            .values
            .first()
            .map(|(value, _)| value.clone())
            .unwrap_or_default();
        self
    }

    /// With a first value, its default, that leaves the option to the preset.
    fn following_preset(mut self) -> Self {
        self.values
            .insert(0, (FOLLOW.to_owned(), Some("Preset".to_owned())));
        FOLLOW.clone_into(&mut self.default);
        self
    }

    /// A switch, on by default when `on`.
    fn switch(self, on: bool) -> Self {
        self.values(if on {
            ["enabled", "disabled"]
        } else {
            ["disabled", "enabled"]
        })
    }

    /// The default value.
    #[must_use]
    pub fn default_value(&self) -> &str {
        &self.default
    }

    /// The declaration of the libretro API before categories (`SET_VARIABLES`):
    /// `"Name; value|value"`, the default first.
    #[must_use]
    pub fn legacy(&self) -> String {
        let values: Vec<&str> = std::iter::once(self.default.as_str())
            .chain(
                self.values
                    .iter()
                    .map(|(value, _)| value.as_str())
                    .filter(|value| *value != self.default),
            )
            .collect();
        format!("{}; {}", self.label, values.join("|"))
    }
}

/// The settings of the application the core exposes with the catalogue's own libretro values
/// (`zax_settings::core_options`, keys `zaxnes_<setting>`), so that their steps are the
/// application's: the setting, its name in the flat list and in its submenu, its submenu, and its
/// line of explanation.
const CATALOGUE: [(SettingId, &str, &str, &str, &str); 7] = [
    (
        SettingId::CameraFov,
        "3D field of view",
        "Field of view",
        "three_d",
        "The camera's angle of view, in degrees; a profile may set its own.",
    ),
    (
        SettingId::LightIntensity,
        "3D light",
        "Light",
        "three_d",
        "The strength of the scene's light.",
    ),
    (
        SettingId::SceneBendLr,
        "3D bend left-right",
        "Bend left-right",
        "three_d",
        "Curves the scene from left to right, in degrees.",
    ),
    (
        SettingId::SceneBendTb,
        "3D bend top-bottom",
        "Bend top-bottom",
        "three_d",
        "Curves the scene from top to bottom, in degrees.",
    ),
    (
        SettingId::SceneArcH,
        "3D arc horizontal",
        "Arc horizontal",
        "three_d",
        "Rolls the scene round a horizontal arc, in degrees.",
    ),
    (
        SettingId::SceneArcCenter,
        "3D arc centre",
        "Arc centre",
        "three_d",
        "Where the arc's pivot is, from the screen's centre to its edge.",
    ),
    (
        SettingId::SceneBend2dMode,
        "3D bend the 2D picture too",
        "Bend the 2D picture too",
        "three_d",
        "The 2D picture shown in the 3D view bends like the scene; off keeps it flat.",
    ),
];

/// The catalogue's core option of `setting`.
fn catalogue_option(setting: SettingId) -> Option<&'static LibretroCoreOption> {
    core_options::all()
        .iter()
        .find(|option| option.setting == setting)
}

/// The options to declare, the game's hack options (`hacks`, each with its default) after the
/// others.
#[must_use]
#[allow(clippy::too_many_lines)] // One entry per option.
pub fn declarations(hacks: &[HackOption]) -> Vec<Declaration> {
    let resolutions = RESOLUTIONS.map(|(width, height)| format!("{width}x{height}"));
    let mut preset = Declaration::new(
        PRESET,
        "Preset",
        "Preset",
        "",
        "Performance or fidelity, as the application's presets: Fastest and Fast for handhelds \
         (fast core, lighter 3D), Balanced, Faithful and Most faithful (Fidelity+, the console's \
         defects). Each option set to Preset follows it; another value wins. What a core has no \
         use for (run-ahead, catch-up, automatic resolution) is left to the frontend.",
    )
    .values(PRESET_NAMES);
    PRESET_NAMES[DEFAULT_PRESET].clone_into(&mut preset.default);
    let mut list = vec![
        preset,
        // Image.
        Declaration::new(
            PALETTE,
            "Palette",
            "Palette",
            "image",
            "The colours of the console's picture.",
        )
        .values(PALETTES),
        Declaration::new(
            SPRITE_LIMIT,
            "Sprite limit",
            "Sprite limit",
            "image",
            "8 per line is the console's (sprites flicker); Removed draws them all; Smart removes \
             it only where the game does not rely on it.",
        )
        .values(["8 per line", "Removed", "Smart"]),
        Declaration::new(
            PIXEL_ASPECT,
            "Pixel aspect",
            "Pixel aspect",
            "image",
            "The shape of a console pixel in 2D: Auto is the one the console's signal gave it on \n             a television for the game's region (8:7 in NTSC, about 1.386 in PAL); Square pixels \n             is the picture as the console draws it. A widescreen game fills the same width \n             with fewer columns when its pixels are wider.",
        )
        .values(PIXEL_ASPECTS.map(|(name, _)| name)),
        Declaration::new(
            HD_PACK,
            "HD pack",
            "HD pack",
            "image",
            "The game's Mesen HD pack in 2D: a folder holding its hires.txt in the system \
             folder's Zaxnes/hdpacks, named like the ROM. The picture grows by the pack's scale. \
             Not during the 120 Hz smooth scrolling.",
        )
        .switch(false),
        {
            let mut famicom = Declaration::new(
                SBS_FAMICOM,
                "Side by side Famicom 3D System",
                "Side by side Famicom 3D System",
                "image",
                "The two pictures a Famicom 3D System game draws for its shutter glasses (once \
                 the game's own 3D mode is on), side by side as the glasses showed them; off, \
                 the left one alone, without the flicker between the eyes.",
            )
            .values(SBS_LAYOUTS);
            "Half SBS".clone_into(&mut famicom.default);
            famicom
        },
    ];
    for (key, name) in OVERSCAN.iter().zip(OVERSCAN_NAMES) {
        list.push(
            Declaration::new(
                key,
                &format!("Overscan {name}"),
                &format!("Overscan {name}"),
                "image",
                "The pixels left out on that side, as a TV hid them. Left and right only \
                 without widescreen.",
            )
            .values(OVERSCAN_PIXELS.map(|pixels| format!("{pixels} px"))),
        );
    }
    list.extend([
        // 3D.
        Declaration::new(
            RENDERER,
            "Renderer (restart)",
            "Renderer (restart)",
            "three_d",
            "3D for the games that have a 3D profile (in RetroArch's system folder, \
             Zaxnes/profiles, or carried by the core), or 2D only. Needs the glcore or gl video \
             driver.",
        )
        .values(["3D for games with a profile", "2D only"]),
        {
            let mut resolution = Declaration::new(
                RESOLUTION,
                "3D resolution (restart)",
                "Resolution (restart)",
                "three_d",
                "The height the 3D is drawn at; 240p to 480p give the look of the 3D consoles of \
                 the 1990s and suit a CRT. The width follows the 3D aspect ratio.",
            )
            .values(resolutions);
            for (value, label) in &mut resolution.values {
                *label = value
                    .split_once('x')
                    .map(|(_, height)| format!("{height}p"));
            }
            resolution.default = format!("{}x{}", DEFAULT_RESOLUTION.0, DEFAULT_RESOLUTION.1);
            resolution
        },
        Declaration::new(
            ASPECT,
            "3D aspect ratio (restart)",
            "Aspect ratio (restart)",
            "three_d",
            "The shape of the 3D picture: 16:9; 4:3 (bezels made for 4:3, a CRT); or the \
             widescreen ratio for a widened game, 4:3 for the others.",
        )
        .values(ASPECTS),
        Declaration::new(
            SBS_3D,
            "Side by side 3D",
            "Side by side 3D",
            "three_d",
            "The 3D seen by two eyes, side by side, for a 3D television (Half SBS, each eye \
             squeezed into half the width) or video glasses and headsets (Full SBS, each eye at \
             full size, the picture twice as wide). As the application's.",
        )
        .values(SBS_LAYOUTS),
        {
            let mut strength = Declaration::new(
                SBS_STRENGTH,
                "Side by side 3D strength",
                "Side by side strength",
                "three_d",
                "How far apart the two eyes are: 1 is about 2 degrees each side of the camera.",
            )
            .values(SBS_STRENGTHS);
            "1.00".clone_into(&mut strength.default);
            strength
        },
        Declaration::new(
            ANTI_ALIAS,
            "3D anti-aliasing",
            "Anti-aliasing",
            "three_d",
            "Smooths the edges of the 3D.",
        )
        .values(ANTI_ALIASES.map(|(name, _)| name)),
        Declaration::new(
            SHADOWS,
            "3D shadows",
            "Shadows",
            "three_d",
            "The shadows the blocks cast.",
        )
        .switch(true)
        .following_preset(),
        Declaration::new(
            STYLE,
            "3D visual style",
            "Visual style",
            "three_d",
            "Classic is 3dSen's look; Enhanced adds the application's lighting and occlusion.",
        )
        .values(["Classic", "Enhanced"])
        .following_preset(),
        Declaration::new(
            REFLECTIONS,
            "3D reflections (Enhanced style)",
            "Reflections (Enhanced style)",
            "three_d",
            "Reflections on the floor, with the Enhanced style only.",
        )
        .switch(false)
        .following_preset(),
        Declaration::new(
            SKY,
            "3D sky",
            "Sky",
            "three_d",
            "The sky behind the scene; Default is the profile's.",
        )
        .values(SKIES.map(|(name, _)| name)),
        Declaration::new(
            FAST_LUA,
            "3D optimised Lua (restart, unsafe code)",
            "Optimised Lua (restart, unsafe code)",
            "three_d",
            "Faster paths for the profiles' Lua scripts, written with unsafe code.",
        )
        .switch(false)
        .following_preset(),
        // Widescreen and scrolling.
        Declaration::new(
            WIDESCREEN,
            "Widescreen (games with a widescreen hack)",
            "Widescreen",
            "widescreen",
            "Widens the games Zaxnes has a widescreen hack for; the others keep their 4:3 \
             picture.",
        )
        // Off by default (owner, 2026-12-31: too many packs still have problems to start wide).
        .switch(false),
        Declaration::new(
            RATIO,
            "Widescreen ratio",
            "Ratio",
            "widescreen",
            "The shape of the widened picture. Keep RetroArch's aspect ratio on Core provided.",
        )
        .values(RATIOS.map(|(name, _)| name)),
        Declaration::new(
            ADVANCED,
            "Widescreen advanced mode",
            "Advanced mode",
            "widescreen",
            "Applies the games' advanced hacks too (more of the game widened, objects in the \
             margins).",
        )
        .switch(true),
        Declaration::new(
            EXTRA,
            "Widescreen extra margin",
            "Extra margin",
            "widescreen",
            "The margins and the height that much larger, so that the 3D objects at the edges \
             are whole.",
        )
        .values(EXTRA_PERCENT.map(|percent| format!("{percent}%"))),
        Declaration::new(
            STRICT,
            "Widescreen strict edges (3D)",
            "Strict edges (3D)",
            "widescreen",
            "In 3D, cuts what lies past the widescreen margins.",
        )
        .switch(false),
        Declaration::new(
            FORCE,
            "Widescreen on other versions of a game (restart)",
            "Other versions of a game (restart)",
            "widescreen",
            "Forces the hack of another version of the game on this ROM (ROM hacks, \
             translations). May fail.",
        )
        .switch(false),
        Declaration::new(
            SMOOTH,
            "Smooth scrolling 120 Hz",
            "Smooth scrolling 120 Hz",
            "widescreen",
            "In 2D, a picture between two frames along the camera's motion (in 3D too with the \
             option below). Needs a display at 120 Hz with RetroArch's refresh rate set to it (at 60 Hz the game runs at half \
             speed). Leave RetroArch's run-ahead off.",
        )
        .switch(false),
        Declaration::new(
            SMOOTH_AHEAD,
            "Smooth scrolling of every game",
            "Smooth scrolling of every game",
            "widescreen",
            "For the games whose hack does not report its camera: the motion found by running a \
             frame ahead.",
        )
        .switch(true),
        Declaration::new(
            SMOOTH_3D,
            "Smooth scrolling in 3D too",
            "Smooth scrolling in 3D too",
            "widescreen",
            "The 120 Hz scrolling slides the 3D scene's playfield as well, the 3D drawn twice a \
             frame.",
        )
        .switch(false),
        // Emulation.
        Declaration::new(
            REGION,
            "Region",
            "Region",
            "emulation",
            "The console the game runs on; Auto follows the ROM.",
        )
        .values(["Auto", "NTSC", "PAL", "Dendy"]),
    ]);
    for (setting, label, in_category, category, info) in CATALOGUE {
        let Some(option) = catalogue_option(setting) else {
            continue;
        };
        let mut declaration = Declaration::new(&option.key, label, in_category, category, info)
            .values(&option.values);
        declaration.default.clone_from(&option.default_value);
        list.push(declaration);
    }
    for (key, _) in COMMON_OPTIONS {
        let label = common_label(key);
        list.push(
            Declaration::new(
                &format!("{AID}{key}"),
                &format!("All games: {label}"),
                &format!("All games: {label}"),
                "hacks",
                "The default of this aid in every game whose hack has it; a game's own option \
                 below, when not on Common setting, wins.",
            )
            .values([PACK_DEFAULT, "enabled", "disabled"]),
        );
    }
    list.push(
        Declaration::new(
            CORE_VARIANT,
            "Core variant",
            "Core variant",
            "emulation",
            "Standard; Fidelity+ (the accesses on the clock edges of the chips' transistor-level \
             model: closest to the console, slower, NTSC only so far); Fast (several times \
             faster on the common boards, the same pictures and sounds).",
        )
        .values(VARIANTS)
        .following_preset(),
    );
    list.push(
        Declaration::new(
            CROSSHAIR,
            "Zapper crosshair",
            "Zapper crosshair",
            "emulation",
            "A crosshair where the Zapper is aimed, in 2D and in 3D. Plug \
             the Zapper into a port in RetroArch's Controls (device type Zapper) and aim with a \
             light gun or the mouse; in 3D it aims through the camera, as in the application.",
        )
        .switch(true),
    );
    list.push(
        Declaration::new(
            MXM_FLICKER,
            "MXM flicker fix",
            "MXM flicker fix",
            "emulation",
            "The games of Something Nerdy's MXM boards (Former Dawn, Hover Boots) draw two \
             pictures on alternate frames, which a CRT blended: shown on a panel they flicker. \
             On, the last two frames of those games are mixed (in 2D); the other games are \
             left as they are.",
        )
        .switch(true),
    );
    list.push(
        Declaration::new(
            FOUR_PLAYERS,
            "Four players",
            "Four players",
            "emulation",
            "The adapter for players three and four, whose pads are those of ports 3 and 4: \
             Auto plugs it for the games the game database names one for (the NES Four Score, \
             the Famicom's adapter), On for every game, Off never. Not while port 1 or 2 holds \
             anything but a pad.",
        )
        .values(FOUR_PLAYER_CHOICES),
    );
    list.push(
        Declaration::new(
            EXPANSION,
            "Expansion port accessories",
            "Expansion port accessories",
            "emulation",
            "The Famicom accessories of the games made for them, as the game database names \
             them: the Konami Hyper Shot (pads 1 and 2's B and A), the pachinko controller \
             (pad 1's R2), the Party Tap (keys 1 to 6 or pad 2), Exciting Boxing (pad 1), \
             Jissen Mahjong (keys A to N, right Shift, Enter, 1 to 5), the Oeka Kids tablet \
             (the pointer). Off, those games have their pads.",
        )
        .switch(true),
    );
    list.push(
        Declaration::new(
            ROB,
            "R.O.B.",
            "R.O.B.",
            "emulation",
            "The robot in front of the screen for the games made for it (Gyromite, Stack-Up), \
             as the application's: it sees the screen's flashes and its trays press pad 2's A \
             and B. It is drawn on the right of the picture (in 2D); the pointer (mouse or \
             touch) is your hand there: click a fallen gyro or block, then the place to put it; \
             drag to turn the view.",
        )
        .switch(true),
    );
    list.push(
        Declaration::new(
            ROB_ROOM,
            "R.O.B. room",
            "R.O.B. room",
            "emulation",
            "The robot's room: the floor, the walls and the television showing the game. Off, \
             a plain dark floor (lighter to draw).",
        )
        .switch(true),
    );
    list.push(
        Declaration::new(
            ROB_INVERT,
            "R.O.B. arm left for right",
            "R.O.B. arm left for right",
            "emulation",
            "The robot's arm turns the other way for the same command, its table reflected with \
             it, for a game or a habit that expects it so.",
        )
        .switch(false),
    );
    for (port, key) in ZAPPER_AIM.iter().enumerate() {
        let label = format!("Zapper aim, port {}", port + 1);
        list.push(
            Declaration::new(
                key,
                &label,
                &label,
                "emulation",
                "What aims the Zapper of this port: the frontend's light gun (in RetroArch the \
                 mouse, left button the trigger, right button the shot off the screen; or a gun, \
                 a touch screen), or the left stick of a pad, absolute (the stick's place is the \
                 aim) or relative (the stick moves a sight that stays where it is left). With \
                 a stick, R2 is the trigger and L2 the shot off the screen. A lone Zapper reads \
                 player 1's light gun whatever its port; two Zappers read each their port's (in \
                 RetroArch, two mice: the raw input driver and a Mouse Index per port).",
            )
            .values(crate::ports::ZapperAim::ALL.map(|(name, _)| name)),
        );
    }
    list.push(
        Declaration::new(
            STICK_SPEED,
            "Zapper stick speed",
            "Zapper stick speed",
            "emulation",
            "How fast a relative stick moves the Zapper's sight: the heights of the picture it \
             crosses in a second, the stick held all the way.",
        )
        .values(STICK_SPEEDS),
    );
    list.push(
        Declaration::new(
            STICK_DEAD_ZONE,
            "Zapper stick dead zone",
            "Zapper stick dead zone",
            "emulation",
            "The middle of the stick that aims nothing, for a stick that does not come back to \
             the centre.",
        )
        .values(STICK_DEAD_ZONES),
    );
    let sights: Vec<String> = [PLAYER_COLOUR.to_owned(), CROSS.to_owned()]
        .into_iter()
        .chain(crate::sights::names())
        .collect();
    for (port, key) in ZAPPER_SIGHT.iter().enumerate() {
        let label = format!("Zapper sight, port {}", port + 1);
        list.push(
            Declaration::new(
                key,
                &label,
                &label,
                "emulation",
                "What the Zapper crosshair of this port looks like: the player's colour (the files \
                 player1.png and player2.png, red and blue, which can be changed), the cross, or one of the \
                 PNG pictures of the folder Zaxnes/crosshairs of the system folder (as the \
                 application's crosshairs folder; up to 512 pixels a side), drawn the size it \
                 has on a screen 720 lines high. Pictures added there show at the next start.",
            )
            .values(sights.iter().map(String::as_str)),
        );
    }
    for id in machine::SETTINGS {
        if let Some(declaration) = catalogue_declaration(id, "emulation") {
            list.push(declaration);
        }
    }
    for id in picture::SETTINGS {
        let category = if id == SettingId::VideoEmphasis3d {
            "three_d"
        } else {
            "image"
        };
        if let Some(declaration) = catalogue_declaration(id, category) {
            list.push(declaration);
        }
    }
    for option in hacks {
        let common = COMMON_OPTIONS.iter().any(|(key, _)| *key == option.key);
        let declaration = Declaration::new(
            &format!("{HACK}{}", option.key),
            &format!("Hack: {}", option.label),
            option.label,
            "hacks",
            if common {
                "An option of this game's hack. Common setting follows the All games option of \
                 the same name."
            } else {
                "An option of this game's hack."
            },
        );
        list.push(if common {
            declaration.values([COMMON_SETTING, "enabled", "disabled"])
        } else {
            declaration.switch(option.default)
        });
    }
    // Each option in its submenu, the submenus in their order, the options' own order kept.
    for declaration in &mut list {
        declaration.category = placed(&declaration.key, declaration.category).0;
    }
    let rank = |declaration: &Declaration| {
        let category = CATEGORIES
            .iter()
            .position(|category| category.key == declaration.category)
            .map_or(0, |index| index + 1);
        (category, placed(&declaration.key, declaration.category).1)
    };
    list.sort_by_key(rank);
    list
}

/// The steps the core offers for the catalogue settings that are a numeric range: the setting,
/// its lowest and highest values and the step (the defaults fall on a step).
const RANGES: [(SettingId, i32, i32, i32); 6] = [
    (SettingId::VideoTvHue, -30, 30, 5),
    (SettingId::VideoTvSaturation, 0, 200, 10),
    (SettingId::VideoTvContrast, 50, 150, 5),
    (SettingId::VideoTvBrightness, -50, 50, 5),
    (SettingId::VideoRfNoise, 0, 100, 10),
    (SettingId::VideoRfGhost, 0, 100, 5),
];

/// The values of the range setting `id`, from [`RANGES`].
fn range_values(id: SettingId) -> Option<Vec<i32>> {
    RANGES
        .iter()
        .find(|(setting, ..)| *setting == id)
        .map(|&(_, low, high, step)| {
            (0..=(high - low) / step)
                .map(|index| low + index * step)
                .collect()
        })
}

/// The explanation of the console or picture setting `id`.
fn catalogue_info(id: SettingId) -> &'static str {
    if matches!(
        id,
        SettingId::EmuVsDip1
            | SettingId::EmuVsDip2
            | SettingId::EmuVsDip3
            | SettingId::EmuVsDip4
            | SettingId::EmuVsDip5
            | SettingId::EmuVsDip6
            | SettingId::EmuVsDip7
            | SettingId::EmuVsDip8
    ) {
        return "A DIP switch of a VS. System cabinet; each game gives them its own meaning \
                (difficulty, lives, coins). VS. System games only.";
    }
    MACHINE_INFO
        .iter()
        .chain(PICTURE_INFO.iter())
        .find(|(setting, _)| *setting == id)
        .map_or("", |(_, info)| info)
}

/// The core option of the setting `id`, from the catalogue: its label, its choices (a switch,
/// the catalogue's choices or the steps of [`RANGES`]), its default, and "(restart)" when it
/// waits for the next load.
fn catalogue_declaration(id: SettingId, category: &'static str) -> Option<Declaration> {
    let descriptor = zax_settings::catalogue::descriptor(id);
    let label = descriptor.ui_label()?;
    let later = matches!(
        descriptor.effect(),
        SettingEffect::NextRomLoad | SettingEffect::NextGameLoad | SettingEffect::Restart
    );
    let label = if later {
        format!("{label} (restart)")
    } else {
        label.to_owned()
    };
    let key = core_options::core_option_key(&descriptor.key());
    let default = machine::default_value(id);
    let declaration = Declaration::new(&key, &label, &label, category, catalogue_info(id));
    if descriptor.kind() == SettingKind::Bool {
        let declaration = declaration.switch(default != 0);
        return Some(if PRESET_CATALOGUE.contains(&id) {
            declaration.following_preset()
        } else {
            declaration
        });
    }
    if let Some(steps) = range_values(id) {
        let mut declaration = declaration.values(steps.iter().map(ToString::to_string));
        declaration.default = default.to_string();
        return Some(declaration);
    }
    let choices = descriptor.domain().options()?;
    let mut declaration = declaration.values(choices.iter().map(|choice| choice.label.as_str()));
    if let Some(choice) = choices
        .iter()
        .find(|choice| choice_value(choice.value) == default)
    {
        declaration.default.clone_from(&choice.label);
    }
    Some(declaration)
}

/// The value the option text `text` gives the catalogue setting `id`, none when it is not one
/// of its values.
fn catalogue_value(id: SettingId, text: &str) -> Option<i32> {
    let descriptor = zax_settings::catalogue::descriptor(id);
    if descriptor.kind() == SettingKind::Bool {
        return match text {
            "enabled" => Some(1),
            "disabled" => Some(0),
            _ => None,
        };
    }
    if let Some(steps) = range_values(id) {
        return text.parse().ok().filter(|value| steps.contains(value));
    }
    descriptor
        .domain()
        .options()?
        .iter()
        .find(|choice| choice.label == text)
        .map(|choice| choice_value(choice.value))
}

/// The values the options give the catalogue settings `ids`.
fn read_values(ids: &[SettingId], value: &dyn Fn(&str) -> Option<String>) -> Vec<(SettingId, i32)> {
    ids.iter()
        .filter_map(|&id| {
            let descriptor = zax_settings::catalogue::descriptor(id);
            let text = value(&core_options::core_option_key(&descriptor.key()))?;
            catalogue_value(id, &text).map(|number| (id, number))
        })
        .collect()
}

/// A catalogue choice's value as the integer the setting holds.
fn choice_value(value: f64) -> i32 {
    // The choices are small whole numbers.
    #[allow(clippy::cast_possible_truncation)]
    let value = value.round() as i32;
    value
}

/// The console settings the values give.
fn read_machine(value: &dyn Fn(&str) -> Option<String>) -> Machine {
    let variant = match value(CORE_VARIANT).as_deref() {
        Some("Fidelity+") => Variant::FidelityPlus,
        Some("Fast") => Variant::Fast,
        _ => Variant::Standard,
    };
    let values = read_values(&machine::SETTINGS, value);
    Machine { variant, values }
}

/// Gives `options` what preset `preset` writes wherever its option is on Preset (or has no
/// value): the core variant, the 3D's style, shadows, reflections and optimised Lua, the
/// composite signal, two console defects, and the Enhanced style's quality.
fn follow_preset(options: &mut Options, preset: usize, value: &dyn Fn(&str) -> Option<String>) {
    let follows = |key: &str| value(key).is_none_or(|text| text == FOLLOW);
    let on = |id: SettingId| preset_value(preset, id).map(|number| number != 0);
    if follows(CORE_VARIANT) {
        options.machine.variant = if on(SettingId::EmuFidelityPlus) == Some(true) {
            Variant::FidelityPlus
        } else if on(SettingId::EmuFastCore) == Some(true) {
            Variant::Fast
        } else {
            Variant::Standard
        };
    }
    let render = &mut options.render;
    if follows(SHADOWS) {
        render.shadows = on(SettingId::RenderShadow).unwrap_or(render.shadows);
    }
    if follows(STYLE) {
        render.enhanced = preset_value(preset, SettingId::RenderVisualStyle)
            .map_or(render.enhanced, |style| style != 0);
    }
    if follows(REFLECTIONS) {
        render.reflections = on(SettingId::RenderStyleReflections).unwrap_or(render.reflections);
    }
    if follows(FAST_LUA) {
        options.optimized_lua = on(SettingId::EmuLuaOptimized).unwrap_or(options.optimized_lua);
    }
    render.preset = PRESET_HIDDEN
        .iter()
        .filter_map(|&id| preset_value(preset, id).map(|number| (id, number)))
        .collect();
    for id in PRESET_CATALOGUE {
        let key = core_options::core_option_key(&zax_settings::catalogue::descriptor(id).key());
        if !follows(&key) {
            continue;
        }
        let Some(number) = preset_value(preset, id) else {
            continue;
        };
        let values = if id == SettingId::VideoCompositeSignal {
            &mut options.picture.values
        } else {
            &mut options.machine.values
        };
        values.retain(|(setting, _)| *setting != id);
        values.push((id, number));
    }
}

/// The label of the common option `key`: the one a pack gives it.
fn common_label(key: &str) -> String {
    zax_nes::builtin_patches::patches()
        .iter()
        .flat_map(|patch| patch.options)
        .find(|option| option.key == key)
        .map_or_else(|| key.replace('_', " "), |option| option.label.to_owned())
}

/// The options the values give: `value` answers a key with its value, none when the frontend
/// has none; `hacks` are the game's hack options.
#[must_use]
pub fn read(value: &dyn Fn(&str) -> Option<String>, hacks: &[HackOption]) -> Options {
    let preset = value(PRESET)
        .and_then(|text| PRESET_NAMES.iter().position(|name| *name == text))
        .unwrap_or(DEFAULT_PRESET);
    let mut options = read_explicit(value, hacks);
    follow_preset(&mut options, preset, value);
    options
}

/// The options as the values give them, a preset aside.
#[allow(clippy::too_many_lines)] // One field an option, in the order of `Options`.
fn read_explicit(value: &dyn Fn(&str) -> Option<String>, hacks: &[HackOption]) -> Options {
    let defaults = Options::default();
    let enabled = |key: &str, default: bool| value(key).map_or(default, |text| text == "enabled");
    Options {
        widescreen: enabled(WIDESCREEN, defaults.widescreen),
        ratio: value(RATIO)
            .and_then(|text| RATIOS.iter().find(|(name, _)| *name == text))
            .map_or(defaults.ratio, |(_, ratio)| *ratio),
        advanced: enabled(ADVANCED, defaults.advanced),
        region: match value(REGION).as_deref() {
            Some("NTSC") => RegionChoice::Forced(NesRegion::Ntsc),
            Some("PAL") => RegionChoice::Forced(NesRegion::Pal),
            Some("Dendy") => RegionChoice::Forced(NesRegion::Dendy),
            _ => RegionChoice::Auto,
        },
        sprite_limit: match value(SPRITE_LIMIT).as_deref() {
            Some("Removed") => SpriteLimit::Removed,
            Some("Smart") => SpriteLimit::Smart,
            _ => SpriteLimit::Kept,
        },
        palette: value(PALETTE)
            .and_then(|text| PALETTES.iter().position(|name| *name == text))
            .and_then(|index| u8::try_from(index).ok())
            .unwrap_or(0),
        three_d: value(RENDERER).is_none_or(|text| text != "2D only"),
        resolution: value(RESOLUTION)
            .and_then(|text| {
                RESOLUTIONS
                    .iter()
                    .find(|(width, height)| format!("{width}x{height}") == text)
                    .copied()
            })
            .unwrap_or(defaults.resolution),
        sbs_3d: layout(value(SBS_3D), defaults.sbs_3d),
        sbs_strength: strength(value(SBS_STRENGTH), defaults.sbs_strength),
        sbs_famicom: layout(value(SBS_FAMICOM), defaults.sbs_famicom),
        hd_pack: enabled(HD_PACK, defaults.hd_pack),
        three_d_aspect: match value(ASPECT).as_deref() {
            Some("4:3") => ThreeDAspect::FourThree,
            Some("Widescreen ratio") => ThreeDAspect::Widescreen,
            _ => ThreeDAspect::Wide,
        },
        render: RenderOptions {
            anti_alias: choice(&ANTI_ALIASES, value(ANTI_ALIAS), defaults.render.anti_alias),
            shadows: enabled(SHADOWS, defaults.render.shadows),
            enhanced: value(STYLE).map_or(defaults.render.enhanced, |text| text == "Enhanced"),
            reflections: enabled(REFLECTIONS, defaults.render.reflections),
            skybox: choice(&SKIES, value(SKY), defaults.render.skybox),
            preset: Vec::new(),
            catalogue: CATALOGUE
                .iter()
                .filter_map(|(setting, ..)| catalogue_option(*setting))
                .map(|option| {
                    let chosen = value(&option.key)
                        .filter(|text| option.values.contains(text))
                        .unwrap_or_else(|| option.default_value.clone());
                    (option.key.clone(), chosen)
                })
                .collect(),
        },
        optimized_lua: enabled(FAST_LUA, defaults.optimized_lua),
        extra_percent: value(EXTRA)
            .and_then(|text| text.trim_end_matches('%').parse().ok())
            .filter(|percent| EXTRA_PERCENT.contains(percent))
            .unwrap_or(defaults.extra_percent),
        strict_edges: enabled(STRICT, defaults.strict_edges),
        smooth_120: enabled(SMOOTH, defaults.smooth_120),
        smooth_ahead: enabled(SMOOTH_AHEAD, defaults.smooth_ahead),
        smooth_3d: enabled(SMOOTH_3D, defaults.smooth_3d),
        force_patch: enabled(FORCE, defaults.force_patch),
        pixel_aspect: value(PIXEL_ASPECT)
            .and_then(|text| PIXEL_ASPECTS.iter().find(|(name, _)| *name == text))
            .map_or(defaults.pixel_aspect, |(_, aspect)| *aspect),
        overscan: OVERSCAN.map(|key| {
            value(key)
                .and_then(|text| text.trim_end_matches(" px").parse().ok())
                .filter(|pixels| OVERSCAN_PIXELS.contains(pixels))
                .unwrap_or(0)
        }),
        machine: read_machine(value),
        zapper_crosshair: enabled(CROSSHAIR, defaults.zapper_crosshair),
        mxm_flicker_fix: enabled(MXM_FLICKER, defaults.mxm_flicker_fix),
        four_players: match value(FOUR_PLAYERS).as_deref() {
            Some("Off") => zax_ports::FourPlayers::Off,
            Some("On") => zax_ports::FourPlayers::On,
            _ => defaults.four_players,
        },
        zapper_aim: ZAPPER_AIM.map(|key| {
            value(key)
                .and_then(|text| crate::ports::ZapperAim::parse(&text))
                .unwrap_or_default()
        }),
        expansion_accessories: enabled(EXPANSION, defaults.expansion_accessories),
        rob: enabled(ROB, defaults.rob),
        rob_room: enabled(ROB_ROOM, defaults.rob_room),
        rob_invert: enabled(ROB_INVERT, defaults.rob_invert),
        zapper_sight: ZAPPER_SIGHT.map(|key| {
            value(key).map_or_else(String::new, |name| {
                if name == CROSS {
                    zax_ports::sights::BUILT_IN_CROSS.to_owned()
                } else if crate::sights::names().contains(&name) {
                    name
                } else {
                    String::new()
                }
            })
        }),
        stick_speed: value(STICK_SPEED)
            .and_then(|text| text.parse::<f32>().ok())
            .filter(|speed| (0.2..=4.0).contains(speed))
            .unwrap_or(defaults.stick_speed),
        stick_dead_zone: value(STICK_DEAD_ZONE)
            .and_then(|text| text.trim_end_matches('%').parse::<f32>().ok())
            .map_or(defaults.stick_dead_zone, |percent| (percent / 100.0).clamp(0.0, 0.5)),
        picture: Picture {
            values: read_values(&picture::SETTINGS, value),
        },
        hacks: hacks
            .iter()
            .map(|option| {
                let own = value(&format!("{HACK}{}", option.key));
                let on = match own.as_deref() {
                    Some("enabled") => true,
                    Some("disabled") => false,
                    // Common setting, or none: the common option, else the pack's default.
                    _ => match value(&format!("{AID}{}", option.key)).as_deref() {
                        Some("enabled") => true,
                        Some("disabled") => false,
                        _ => option.default,
                    },
                };
                (option.key.to_owned(), on)
            })
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const OPTION: HackOption = HackOption {
        key: "invincible",
        label: "Invincible",
        label_fr: "Invincible",
        bit: 8,
        default: false,
    };

    /// Lot NES20DB 10i: KY-9006's menu switch as an option named by the table, read back as
    /// the word, its default where the option is absent.
    #[test]
    fn the_cartridge_switches_are_options_named_by_the_table() {
        let game = zax_nes::cartridge_switches::definition(0x8190_7A3B).unwrap();
        let declared = switch_declarations(Some(game));
        assert_eq!(declared.len(), 1);
        assert_eq!(declared[0].key, "zaxnes_switch_0");
        assert_eq!(declared[0].default, "9-in-1 (KY-9006)");
        assert_eq!(read_switches(&|_| None, game), 0x010);
        let four = |key: &str| (key == "zaxnes_switch_0").then(|| "4-in-1".to_owned());
        assert_eq!(read_switches(&four, game), 0x020);
        assert!(switch_declarations(None).is_empty());
    }

    #[test]
    fn the_first_choice_is_the_default_and_values_come_back() {
        let list = declarations(&[OPTION]);
        assert!(list
            .iter()
            .any(|option| option.key == "zaxnes_hack_invincible"
                && option.legacy() == "Hack: Invincible; common setting|enabled|disabled"
                && option.category == "widescreen"));
        let none = read_explicit(&|_| None, &[OPTION]);
        assert_eq!(none.render.catalogue.len(), CATALOGUE.len());
        assert_eq!(
            none,
            Options {
                hacks: vec![("invincible".to_owned(), false)],
                render: RenderOptions {
                    catalogue: none.render.catalogue.clone(),
                    ..RenderOptions::default()
                },
                ..Options::default()
            }
        );
        let set = read_explicit(
            &|key| match key {
                "zaxnes_widescreen" => Some("disabled".to_owned()),
                "zaxnes_widescreen_ratio" => Some("21:9".to_owned()),
                "zaxnes_region" => Some("PAL".to_owned()),
                "zaxnes_palette" => Some("Mesen".to_owned()),
                "zaxnes_hack_invincible" => Some("enabled".to_owned()),
                "zaxnes_3d_anti_alias" => Some("SMAA".to_owned()),
                "zaxnes_3d_style" => Some("Enhanced".to_owned()),
                "zaxnes_3d_sky" => Some("Fantasy".to_owned()),
                "zaxnes_widescreen_extra" => Some("25%".to_owned()),
                "zaxnes_overscan_top" => Some("8 px".to_owned()),
                _ => None,
            },
            &[OPTION],
        );
        assert!(!set.widescreen);
        assert!((set.ratio - 21.0 / 9.0).abs() < 1e-6);
        assert_eq!(set.region, RegionChoice::Forced(NesRegion::Pal));
        assert_eq!(set.palette, 1);
        assert_eq!(set.hacks, vec![("invincible".to_owned(), true)]);
        assert_eq!(set.extra_percent, 25);
        assert_eq!(set.overscan, [8, 0, 0, 0]);
        assert_eq!(
            set.render,
            RenderOptions {
                anti_alias: 3,
                enhanced: true,
                skybox: 2,
                catalogue: none.render.catalogue.clone(),
                ..RenderOptions::default()
            }
        );
    }

    /// The 3D settings of the catalogue keep the application's values and default; a value the
    /// list does not hold falls back to the default.
    #[test]
    fn the_catalogue_settings_come_with_their_values() {
        let list = declarations(&[]);
        let fov = list
            .iter()
            .find(|option| option.key == "zaxnes_camera_fov")
            .expect("the field of view is declared");
        assert_eq!(fov.category, "three_d");
        assert_eq!(fov.default_value(), "70");
        assert!(fov.legacy().starts_with("3D field of view; 70|"));
        let read_back = read(
            &|key| match key {
                "zaxnes_camera_fov" => Some("90".to_owned()),
                "zaxnes_light_intensity" => Some("not a value".to_owned()),
                _ => None,
            },
            &[],
        );
        let chosen = |key: &str| {
            read_back
                .render
                .catalogue
                .iter()
                .find(|(option, _)| option == key)
                .map(|(_, label)| label.clone())
        };
        assert_eq!(chosen("zaxnes_camera_fov").as_deref(), Some("90"));
        assert_eq!(chosen("zaxnes_light_intensity").as_deref(), Some("1.00"));
    }

    /// A game's aid follows its own option, else the All games one, else the pack's default.
    #[test]
    fn a_game_option_wins_over_the_common_one_over_the_pack() {
        let on = |values: &[(&str, &str)]| {
            let options = read(
                &|key| {
                    values
                        .iter()
                        .find(|(name, _)| *name == key)
                        .map(|(_, value)| (*value).to_owned())
                },
                &[OPTION],
            );
            options.hacks[0].1
        };
        assert!(!on(&[]));
        assert!(on(&[("zaxnes_aid_invincible", "enabled")]));
        assert!(on(&[
            ("zaxnes_aid_invincible", "enabled"),
            ("zaxnes_hack_invincible", "common setting"),
        ]));
        assert!(!on(&[
            ("zaxnes_aid_invincible", "enabled"),
            ("zaxnes_hack_invincible", "disabled"),
        ]));
        assert!(on(&[
            ("zaxnes_aid_invincible", "pack default"),
            ("zaxnes_hack_invincible", "enabled"),
        ]));
        let list = declarations(&[]);
        assert!(list
            .iter()
            .any(|option| option.key == "zaxnes_aid_margin_freeze"
                && option.default_value() == "pack default"));
    }

    /// The console settings come from the catalogue: every default is one of the option's
    /// values, and a value read back is the catalogue's.
    #[test]
    fn the_console_settings_come_from_the_catalogue() {
        let list = declarations(&[]);
        let emulation: Vec<&Declaration> = list
            .iter()
            .filter(|option| option.category == "emulation")
            .collect();
        assert!(emulation.len() > machine::SETTINGS.len());
        for option in &emulation {
            assert!(
                option
                    .values
                    .iter()
                    .any(|(value, _)| *value == option.default),
                "{}: default {} not among its values",
                option.key,
                option.default
            );
        }
        let ram = list
            .iter()
            .find(|option| option.key == "zaxnes_emu_power_on_ram")
            .expect("the power-on RAM is declared");
        assert_eq!(ram.default, "FCEUX pattern");
        assert!(ram.label.ends_with("(restart)"));
        let options = read(
            &|key| match key {
                "zaxnes_core_variant" => Some("Fast".to_owned()),
                "zaxnes_emu_power_on_ram" => Some("Zeros".to_owned()),
                "zaxnes_emu_oam_decay" => Some("disabled".to_owned()),
                _ => None,
            },
            &[],
        );
        assert_eq!(options.machine.variant, Variant::Fast);
        assert!(options
            .machine
            .values
            .contains(&(SettingId::EmuPowerOnRam, 0)));
        assert!(options
            .machine
            .values
            .contains(&(SettingId::EmuOamDecay, 0)));
    }

    /// The picture settings: a numeric range comes in steps whose default is one, and a value
    /// read back off the steps falls back to the default.
    #[test]
    fn the_picture_settings_come_in_steps() {
        let list = declarations(&[]);
        let saturation = list
            .iter()
            .find(|option| option.key == "zaxnes_video_tv_saturation")
            .expect("the saturation is declared");
        assert_eq!(saturation.category, "signal");
        assert_eq!(saturation.default, "100");
        assert!(saturation.values.iter().any(|(value, _)| value == "150"));
        let emphasis = list
            .iter()
            .find(|option| option.key == "zaxnes_video_emphasis_3d")
            .expect("the emphasis in 3D is declared");
        assert_eq!(emphasis.category, "three_d");
        let options = read(
            &|key| match key {
                "zaxnes_video_tv_saturation" => Some("150".to_owned()),
                "zaxnes_video_tv_hue" => Some("7".to_owned()),
                "zaxnes_video_composite_signal" => Some("enabled".to_owned()),
                _ => None,
            },
            &[],
        );
        let look = options.picture.tv_look();
        assert_eq!(look.knobs.saturation, 150);
        assert_eq!(look.knobs.hue, 0);
        assert!(options.picture.composite().is_some());
    }

    /// The preset fills the options left on Preset; an option given a value keeps it.
    #[test]
    fn a_preset_fills_what_is_left_to_it() {
        let read_with = |values: &[(&str, &str)]| {
            read(
                &|key| {
                    values
                        .iter()
                        .find(|(name, _)| *name == key)
                        .map(|(_, value)| (*value).to_owned())
                },
                &[],
            )
        };
        // Balanced, without a choice: the standard core, the Enhanced style with shadows.
        let balanced = read_with(&[]);
        assert_eq!(balanced.machine.variant, Variant::Standard);
        assert!(balanced.render.enhanced && balanced.render.shadows);
        // Fastest: the fast core, optimised Lua, Classic style without shadows.
        let fastest = read_with(&[("zaxnes_preset", "Fastest")]);
        assert_eq!(fastest.machine.variant, Variant::Fast);
        assert!(fastest.optimized_lua);
        assert!(!fastest.render.enhanced && !fastest.render.shadows);
        // Most faithful: Fidelity+, the OAMADDR write corruption on.
        let faithful = read_with(&[("zaxnes_preset", "Most faithful")]);
        assert_eq!(faithful.machine.variant, Variant::FidelityPlus);
        assert!(faithful
            .machine
            .values
            .contains(&(SettingId::EmuOamaddrWriteCorruption, 1)));
        // An option given a value wins over the preset.
        let mixed = read_with(&[
            ("zaxnes_preset", "Fastest"),
            ("zaxnes_core_variant", "Standard"),
            ("zaxnes_3d_shadows", "enabled"),
            ("zaxnes_emu_oamaddr_write_corruption", "enabled"),
        ]);
        assert_eq!(mixed.machine.variant, Variant::Standard);
        assert!(mixed.render.shadows);
        assert!(mixed
            .machine
            .values
            .contains(&(SettingId::EmuOamaddrWriteCorruption, 1)));
        let list = declarations(&[]);
        assert_eq!(list[0].key, "zaxnes_preset");
        assert_eq!(list[0].category, "");
        assert_eq!(list[0].default, "Balanced");
        assert!(list
            .iter()
            .any(|option| option.key == "zaxnes_3d_shadows" && option.default == "preset"));
    }
}

/// The prefix of the options of the cartridge's switches (lot NES20DB 10i): the index of the
/// setting in the switch table follows.
const SWITCH: &str = "zaxnes_switch_";

/// Lot NES20DB 10i: one option per setting the switch table names for the game in play, its
/// values the table's choices by name, its default the table's; nothing for a game the table
/// does not list.
#[must_use]
pub fn switch_declarations(
    game: Option<&zax_nes::cartridge_switches::SwitchGame>,
) -> Vec<Declaration> {
    let Some(game) = game else {
        return Vec::new();
    };
    game.settings
        .iter()
        .enumerate()
        .filter(|(_, setting)| !setting.choices.is_empty())
        .map(|(index, setting)| {
            let key = format!("{SWITCH}{index}");
            let label = format!("Cartridge switch: {}", setting.name);
            let mut declaration = Declaration::new(
                &key,
                &label,
                &setting.name,
                "emulation",
                "A DIP switch or solder pad of the cartridge, as NintendulatorNRS's switch table \
                 names it. The board reads most of them at reset.",
            )
            .values(setting.choices.iter().map(|choice| choice.name.clone()));
            let default = setting
                .choices
                .iter()
                .find(|choice| choice.value == setting.default & setting.mask)
                .or_else(|| setting.choices.first())
                .map(|choice| choice.name.clone())
                .unwrap_or_default();
            declaration.default = default;
            declaration
        })
        .collect()
}

/// LIBRETRO-PORTABLE L8: the option of the card swiped through the barcode reader of a game
/// that has one (a Datach game, Barcode World's Barcode Battler II).
pub const BARCODE: &str = "zaxnes_barcode_card";
/// The value of no card.
pub const NO_CARD: &str = "None";

/// LIBRETRO-PORTABLE L8: the card option of a game that reads barcodes, its cards as values
/// (the code, shown with the card's name); none for a game without a reader.
#[must_use]
pub fn barcode_declarations(cards: Option<&[zax_gamedb::barcodes::KnownCode]>) -> Vec<Declaration> {
    let Some(cards) = cards else {
        return Vec::new();
    };
    let mut declaration = Declaration::new(
        BARCODE,
        "Barcode card",
        "Barcode card",
        "emulation",
        "The card swiped through the game's barcode reader: chosen here, it is swiped at once; \
         R3 of pad 1 swipes it again. The game's known cards, then the player's own in \
         Zaxnes/barcodes of the system folder, a file named as the game's file with .tsv for \
         its extension (or the game's CRC, 8 hexadecimal digits): one card a line, its code \
         (13 or 8 digits), a tab, its name.",
    );
    declaration.values = std::iter::once((NO_CARD.to_owned(), None))
        .chain(cards.iter().map(|card| {
            let label = if card.name.is_empty() {
                card.code.clone()
            } else {
                format!("{} ({})", card.name, card.code)
            };
            (card.code.clone(), Some(label))
        }))
        .collect();
    NO_CARD.clone_into(&mut declaration.default);
    vec![declaration]
}

/// Lot NES20DB 10i: the switch word the options set for `game`, from its default where an
/// option is absent or names no choice.
#[must_use]
pub fn read_switches(
    value: &dyn Fn(&str) -> Option<String>,
    game: &zax_nes::cartridge_switches::SwitchGame,
) -> u32 {
    let mut word = game.default_value();
    for (index, setting) in game.settings.iter().enumerate() {
        let Some(name) = value(&format!("{SWITCH}{index}")) else {
            continue;
        };
        if let Some(choice) = setting.choices.iter().find(|choice| choice.name == name) {
            word = (word & !setting.mask) | (choice.value & setting.mask);
        }
    }
    word
}
