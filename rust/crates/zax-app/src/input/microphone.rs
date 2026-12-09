//! Lot MIC: the microphone of the Famicom's second controller (nesdev, "Standard controller":
//! D2 of `$4016`). What it hears comes from several sources (owner request): a held action
//! (L3, the M key), a breath asked for in the in-game menu, a shake of the pad, a real
//! microphone; the application gives their sum to the core each displayed frame.

/// The games that read the microphone, by the game database's name of the game, normalised
/// ([`zax_gamedb::normalise`]): the list of nesdev's "Microphone games" page
/// (`User:TakuikaNinja/Microphone_games`, read 2026-12-09) found in the database. A Western
/// release is kept with its Japanese one: the database names both one game, and the bit is the
/// same on a NES whose game still reads it.
const DATABASE_GAMES: [&str; 30] = [
    "atlantisnonazo",
    "bakushoujinseigekijou",
    "bakushoujinseigekijou2",
    "battlestadiumsenbatsuproyakyuu",
    "bokosukawars",
    "doraemon",
    "dragonball3gokuuden",
    "familybasic",
    "familybasicv3",
    "galaxian",
    "gamblerjikochuushinha2",
    "ganbaregoemon2",
    "golgo13topsecretepisode",
    "hokutonoken",
    "kamenriderclub",
    "kidnikiradicalninja",
    "legendofzeldathe",
    "littleninjabrothers",
    "nagagutsuohaitanekosekaiisshuu80nichidaibouken",
    "nangokushireispyvsspy",
    "pussnbootsperosgreatadventure",
    "raidonbungelingbay",
    "sdgundamgaidenknightgundammonogatari",
    "starluster",
    "starsoldier",
    "superdodgeball",
    "tagteamwrestling",
    "takeshinochousenjou",
    "tashiromasashinoprincessgaippai",
    "zombiehunter",
];

/// The games of that page the database does not hold (disk images among them), by the start
/// of their file's name, normalised.
const NAMED_GAMES: [&str; 7] = [
    "zeldanodensetsu",
    "hikarishinwa",
    "palutenanokagami",
    "appletownmonogatari",
    "hanjukueiyuu",
    "kietaprincess",
    "risanoyouseidensetsu",
];

/// Whether the game of `image`, a file named `name`, reads the microphone: its database game
/// is one of the page's, or its file's name starts as one of the others does.
#[must_use]
pub fn uses_microphone(image: &[u8], name: &str) -> bool {
    // Bandai's Karaoke Studio (mapper 188) has a microphone of its own on the cartridge, which
    // the same sources drive.
    if karaoke(image) {
        return true;
    }
    let crc = zax_nes::builtin_patches::data_crc(image);
    if let Some(rom) = zax_gamedb::rom(crc) {
        return DATABASE_GAMES.contains(&zax_gamedb::normalise(rom.game).as_str());
    }
    named(name)
}

/// Whether `image` is an iNES image of mapper 188, Bandai's Karaoke Studio.
fn karaoke(image: &[u8]) -> bool {
    image.len() >= 16
        && image.starts_with(b"NES")
        && ((image[6] >> 4) | (image[7] & 0xF0)) == 188
}

/// Whether a file named `name` (its folder and its tags left out) is one of [`NAMED_GAMES`].
fn named(name: &str) -> bool {
    let file = name.rsplit(['/', '\\']).next().unwrap_or(name);
    let title = file.split(['(', '[']).next().unwrap_or(file);
    let title = zax_gamedb::normalise(title);
    NAMED_GAMES.iter().any(|start| title.starts_with(start))
}

/// The pad control (alone) the microphone's held action takes on a pad that plays with `set`,
/// in a game that reads the microphone: as a Zapper's trigger does (owner request), a shortcut
/// of the pad on it is moved to Hotkey + control in that game ([`super::hotkey::PadLayer`]).
/// None when the action is unbound, or bound with the Hotkey.
#[must_use]
pub fn taken_controls(
    set: Option<&super::BindingSet>,
) -> Vec<zax_platform::input::PhysicalControl> {
    set.map(|set| set.get_action(super::InputAction::MICROPHONE))
        .filter(|control| control.is_bound() && !control.hotkey && control.is_gamepad())
        .into_iter()
        .collect()
}

/// How long a breath asked for in the in-game menu lasts, in seconds: long enough for the games
/// that want a sustained one (a pinwheel to spin, a karaoke line).
pub const BREATH_SECONDS: f32 = 1.5;

/// How long a shake or a sound keeps the microphone hearing, in seconds: a game reads the bit
/// once a frame or so, and a shake is a few spikes.
pub const HEARD_SECONDS: f32 = 0.25;

/// The range of the shake's strength, in g beyond the pad at rest, and of the sound's level,
/// the loudest sample from 0 to 1.
pub const SHAKE_RANGE: (f32, f32) = (0.3, 3.0);
pub const VOICE_RANGE: (f32, f32) = (0.02, 1.0);

/// How the microphone is heard besides its held action and the in-game menu's row (owner
/// request): a shake of a pad with an accelerometer, the machine's own microphone.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MicrophoneConfig {
    /// A shake of a pad (`DualShock` 4, `DualSense`, Switch pads, Wii Remote) blows.
    pub shake: bool,
    /// How hard: g beyond the pad at rest.
    pub shake_strength: f32,
    /// The machine's microphone hears for the console's (off at first: the system asks).
    pub voice: bool,
    /// How loud, the loudest sample from 0 to 1.
    pub voice_level: f32,
}

impl Default for MicrophoneConfig {
    fn default() -> Self {
        Self {
            shake: true,
            shake_strength: 1.2,
            voice: false,
            voice_level: 0.25,
        }
    }
}

impl MicrophoneConfig {
    /// The values brought within their ranges.
    #[must_use]
    pub fn clamped(self) -> Self {
        let within = |value: f32, (low, high): (f32, f32), default: f32| {
            if value.is_finite() {
                value.clamp(low, high)
            } else {
                default
            }
        };
        let defaults = Self::default();
        Self {
            shake_strength: within(self.shake_strength, SHAKE_RANGE, defaults.shake_strength),
            voice_level: within(self.voice_level, VOICE_RANGE, defaults.voice_level),
            ..self
        }
    }
}

/// How hard a pad reading `acceleration` (g, gravity included) is shaken: how far the length of
/// the reading is from the 1 g of a pad at rest, whichever way it is held.
#[must_use]
pub fn shake_of(acceleration: [f32; 3]) -> f32 {
    let length = acceleration
        .iter()
        .map(|axis| axis * axis)
        .sum::<f32>()
        .sqrt();
    if length.is_finite() {
        (length - 1.0).abs()
    } else {
        0.0
    }
}

/// What the microphone's sources read on the last frame, for the Controls window to show.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MicrophoneMeter {
    /// The strongest shake of the pads, in g ([`shake_of`]); none without a pad that has an
    /// accelerometer.
    pub shake: Option<f32>,
    /// The machine's microphone: its loudest sample, while it is open.
    pub voice: Option<f32>,
    /// Why the machine's microphone could not be opened.
    pub voice_error: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pad_at_rest_is_not_shaken_whichever_way_it_is_held() {
        assert!(shake_of([0.0, 1.0, 0.0]) < 1e-6);
        assert!(shake_of([0.0, 0.0, -1.0]) < 1e-6);
        assert!((shake_of([0.0, 3.0, 0.0]) - 2.0).abs() < 1e-6);
        assert!((shake_of([0.0, 0.0, 0.0]) - 1.0).abs() < 1e-6);
        assert!(shake_of([f32::NAN, 0.0, 0.0]).abs() < 1e-6);
    }

    #[test]
    fn the_config_comes_back_within_its_ranges() {
        let config = MicrophoneConfig {
            shake_strength: 9.0,
            voice_level: f32::NAN,
            ..MicrophoneConfig::default()
        }
        .clamped();
        assert!((config.shake_strength - SHAKE_RANGE.1).abs() < 1e-6);
        assert!((config.voice_level - MicrophoneConfig::default().voice_level).abs() < 1e-6);
    }

    #[test]
    fn karaoke_studio_listens_to_the_microphone() {
        let mut image = vec![0_u8; 16 + 0x4000];
        image[..4].copy_from_slice(b"NES");
        image[6] = 0xC0; // 188 = 0xBC: low nibble C
        image[7] = 0xB0;
        assert!(karaoke(&image));
        image[6] = 0x00;
        assert!(!karaoke(&image));
    }

    #[test]
    fn the_disk_images_outside_the_database_are_found_by_their_name() {
        assert!(named(
            "G:/fds/Zelda no Densetsu - The Hyrule Fantasy (Japan).fds"
        ));
        assert!(named("Hikari Shinwa - Palutena no Kagami (Japan) [b].fds"));
        assert!(!named("Super Mario Bros. (World).nes"));
    }

    #[test]
    fn every_listed_game_of_the_database_is_in_it() {
        for name in DATABASE_GAMES {
            assert!(
                zax_gamedb::roms()
                    .iter()
                    .any(|rom| zax_gamedb::normalise(rom.game) == name),
                "{name} is not a game of the database"
            );
        }
    }
}
