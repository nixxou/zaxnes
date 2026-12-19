//! Lot CONTROLLER ("This game", phases P3 and P7): what the two ports of the console hold for
//! the game in play, and where each choice comes from. The application and the libretro core
//! both resolve their ports here.
//!
//! Five sources say what a port holds, the strongest first ([`PortSource::ALL`]):
//!
//! 1. the **player's choice** for this game: in the application, kept in `games.json` by the
//!    data CRC of the ROM image ([`zax_settings::games::GamePorts`]); in the libretro core, the
//!    device the frontend plugs into the port (its "Auto" device chooses nothing);
//! 2. the **VS. System cabinet**'s wiring (`zax_nes::vs::VsWiring`): its two sticks. A cabinet
//!    with a gun keeps two controllers too, and says why ([`PortNote::VsZapperNotEmulated`]),
//!    until the core emulates the VS. Zapper;
//! 3. the **game database** ([`zax_gamedb::expansion`]): a Zapper on port 2, or two Zappers;
//! 4. the **3dSen profile**, whose scripts ask through `Setting:SetInputType` (read only: the
//!    profile is never changed, a stronger source simply wins);
//! 5. the **console's default**: two controllers.
//!
//! Each port takes the first source that says something of it. Nothing here touches a core or
//! a file: [`resolve`] is a function of [`PortInputs`], which the host fills.

pub mod aim;
pub mod keyboards;
pub mod keys;
pub mod sights;

use zax_core_api::ControllerPortType;
use zax_gamedb::Expansion;
pub use zax_nes::input::{Accessory, Multitap};
use zax_nes::vs::VsWiring;

pub use zax_settings::games::{ConsoleKind, GamePorts, PortDevice, RobChoice, RobSet};

/// Where the device of a port, or the console, comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PortSource {
    /// The player chose it for this game.
    Player,
    /// The wiring of the VS. System cabinet.
    VsCabinet,
    /// The game database (the NES 2.0 header database's expansion device).
    Database,
    /// The 3dSen profile's scripts (`Setting:SetInputType`).
    Profile,
    /// The console's default: two controllers.
    ConsoleDefault,
}

impl PortSource {
    /// Every source, the strongest first.
    pub const ALL: [Self; 5] = [
        Self::Player,
        Self::VsCabinet,
        Self::Database,
        Self::Profile,
        Self::ConsoleDefault,
    ];

    /// Whether the source wins over the profile's scripts: its device is held whatever they
    /// ask.
    #[must_use]
    pub const fn beats_the_profile(self) -> bool {
        matches!(self, Self::Player | Self::VsCabinet | Self::Database)
    }
}

/// A value and the source it comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sourced<T> {
    /// The value in force.
    pub value: T,
    /// Where it comes from.
    pub source: PortSource,
}

/// Why a source does not say what one would expect of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PortNote {
    /// The cabinet is wired for the VS. Zapper, whose serial protocol on `$4016` the core does
    /// not emulate (`zax_nes::vs`): a NES Zapper plugged in its place would take player one's
    /// stick away without making the gun work, so the cabinet keeps its two controllers until
    /// the core has the VS. Zapper.
    VsZapperNotEmulated,
    /// The game database knows a game of this multicart made for this device on port 2, and
    /// leaves the controllers plugged for the others (lot NES20DB step 5).
    Suggested(PortDevice),
}

/// What one source says of the two ports (port 1 first): `None` where it says nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SourceLine {
    /// The source.
    pub source: PortSource,
    /// What it says of each port.
    pub ports: [Option<PortDevice>; 2],
    /// Why it says so, when that is not what the source alone would give.
    pub note: Option<PortNote>,
}

/// What the sources know of the game in play.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PortInputs {
    /// What the player chose for this game.
    pub player: GamePorts,
    /// The wiring of the cabinet, for a VS. System image.
    pub vs: Option<VsWiring>,
    /// What the game database says of the image.
    pub expansion: Expansion,
    /// What the profile's scripts asked, none while they asked nothing.
    pub profile: Option<[PortDevice; 2]>,
    /// Whether the image is a Japanese one (the game database's region): a Famicom game.
    pub japanese: bool,
    /// The device the game database **offers** for port 2 of a multicart one of whose games
    /// needs it (lot NES20DB step 5): never plugged, only said, since the other games would
    /// lose their second player ([`PortNote::Suggested`]).
    pub suggested: Option<PortDevice>,
}

/// The ports of the game in play: the console, the device of each port with its source, and
/// what each of the five sources says ("why this choice").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PortPlan {
    /// The console the game is played on.
    pub console: Sourced<ConsoleKind>,
    /// The device of port 1 and of port 2.
    pub ports: [Sourced<PortDevice>; 2],
    /// What each source says, the strongest first ([`PortSource::ALL`]).
    pub sources: [SourceLine; 5],
}

impl PortPlan {
    /// The device of each port.
    #[must_use]
    pub fn devices(&self) -> [PortDevice; 2] {
        self.ports.map(|port| port.value)
    }

    /// Whether each port holds a Zapper.
    #[must_use]
    pub fn zappers(&self) -> [bool; 2] {
        self.ports.map(|port| port.value == PortDevice::Zapper)
    }

    /// The device each port holds whatever the profile's scripts ask: the one of a source
    /// stronger than the profile, `None` for a port left to the scripts.
    #[must_use]
    pub fn locks(&self) -> [Option<ControllerPortType>; 2] {
        self.ports.map(|port| {
            port.source
                .beats_the_profile()
                .then(|| core_type(port.value))
        })
    }

    /// What `source` says of the two ports.
    #[must_use]
    pub fn line(&self, source: PortSource) -> [Option<PortDevice>; 2] {
        self.sources
            .iter()
            .find(|line| line.source == source)
            .map_or([None, None], |line| line.ports)
    }

    /// The reason `source` gives for what it says, when it has one to give.
    #[must_use]
    pub fn note(&self, source: PortSource) -> Option<PortNote> {
        self.sources
            .iter()
            .find(|line| line.source == source)
            .and_then(|line| line.note)
    }
}

/// The core's port type of `device`.
#[must_use]
pub const fn core_type(device: PortDevice) -> ControllerPortType {
    match device {
        // An accessory is the core's own business ([`accessory`]): its port reads as a
        // controller's, which the Famicom's hard-wired pad still is.
        PortDevice::Controller | PortDevice::Paddle | PortDevice::Mouse | PortDevice::Mat => {
            ControllerPortType::Controller
        }
        PortDevice::Zapper => ControllerPortType::Zapper,
        PortDevice::Nothing => ControllerPortType::Empty,
    }
}

/// The device of the core's port type `kind`.
#[must_use]
pub const fn device_of(kind: ControllerPortType) -> PortDevice {
    match kind {
        ControllerPortType::Controller => PortDevice::Controller,
        ControllerPortType::Zapper => PortDevice::Zapper,
        ControllerPortType::Empty => PortDevice::Nothing,
    }
}

/// The accessory of the game `inputs` describe, whose ports are `plan`: what port 2 holds,
/// in the model the game database names for the image; for an image it names none for, the
/// Famicom's on a Famicom and the NES's otherwise, a mat with its side B up. An accessory on
/// port 1 is not played.
#[must_use]
pub fn accessory(inputs: &PortInputs, plan: &PortPlan) -> Accessory {
    let famicom = plan.console.value == ConsoleKind::Famicom;
    match plan.ports[1].value {
        PortDevice::Paddle => match inputs.expansion {
            Expansion::VausNes => Accessory::VausNes,
            Expansion::VausFamicom => Accessory::VausFamicom,
            _ if famicom => Accessory::VausFamicom,
            _ => Accessory::VausNes,
        },
        PortDevice::Mouse => Accessory::SnesMouse,
        PortDevice::Mat => match inputs.expansion {
            Expansion::PowerPadA => Accessory::PowerPad { side_b: false },
            Expansion::PowerPadB => Accessory::PowerPad { side_b: true },
            Expansion::FamilyTrainerA | Expansion::PokkunMoguraa => {
                Accessory::FamilyTrainer { side_b: false }
            }
            Expansion::FamilyTrainerB => Accessory::FamilyTrainer { side_b: true },
            _ if famicom => Accessory::FamilyTrainer { side_b: true },
            _ => Accessory::PowerPad { side_b: true },
        },
        PortDevice::Controller | PortDevice::Zapper | PortDevice::Nothing => Accessory::None,
    }
}

/// R.O.B. in front of the screen (lot ROB), and the set it is played with: what the player
/// chose for this game, else, while `general` (the robot stands with the games made for it),
/// what the game database names. The robot is in no port: the console's two controllers stay.
#[must_use]
pub const fn rob(general: bool, inputs: &PortInputs) -> Option<RobSet> {
    match inputs.player.rob {
        Some(RobChoice::Off) => None,
        Some(RobChoice::With(set)) => Some(set),
        None if !general => None,
        None => match inputs.expansion {
            Expansion::RobGyro => Some(RobSet::Gyro),
            Expansion::RobBlock => Some(RobSet::Blocks),
            _ => None,
        },
    }
}

/// What the player wants of the adapter for players three and four.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum FourPlayers {
    /// Plugged for the games the game database names one for.
    #[default]
    Auto,
    /// Never plugged.
    Off,
    /// Plugged for every game.
    On,
}

impl FourPlayers {
    /// Every choice, in the order the interface lists them.
    pub const ALL: [Self; 3] = [Self::Auto, Self::Off, Self::On];

    /// The persisted name.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Off => "off",
            Self::On => "on",
        }
    }

    /// Reads a persisted name.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|choice| choice.key().eq_ignore_ascii_case(text.trim()))
    }
}

/// The adapter for players three and four of the game `inputs` describe, whose ports are
/// `plan`, as the player's `wish` has it: the one the game database names for the image; for
/// an image it names none for and a player who wants one all the same, the Famicom's on a
/// Famicom and the Four Score on a NES. None while a port holds anything but a controller (the
/// adapters take the two ports, or the expansion port a gun is on), nor on a cabinet.
#[must_use]
pub fn multitap(wish: FourPlayers, inputs: &PortInputs, plan: &PortPlan) -> Multitap {
    if wish == FourPlayers::Off
        || plan.console.value == ConsoleKind::Vs
        || plan.devices() != [PortDevice::Controller; 2]
    {
        return Multitap::None;
    }
    match (inputs.expansion, wish) {
        (Expansion::FourScore, _) => Multitap::FourScore,
        (Expansion::FamicomFourPlayers, _) => Multitap::Famicom,
        (_, FourPlayers::On) if plan.console.value == ConsoleKind::Famicom => Multitap::Famicom,
        (_, FourPlayers::On) => Multitap::FourScore,
        _ => Multitap::None,
    }
}

/// The console of the game: the player's choice, else a VS. System cabinet for a VS image, a
/// Famicom for a Japanese image, a NES otherwise.
#[must_use]
pub fn console_of(inputs: &PortInputs) -> Sourced<ConsoleKind> {
    let (value, source) = match inputs.player.console {
        Some(console) => (console, PortSource::Player),
        None if inputs.vs.is_some() => (ConsoleKind::Vs, PortSource::VsCabinet),
        None if inputs.japanese => (ConsoleKind::Famicom, PortSource::Database),
        None => (ConsoleKind::Nes, PortSource::ConsoleDefault),
    };
    Sourced { value, source }
}

/// The ports of the game `inputs` describe.
#[must_use]
pub fn resolve(inputs: &PortInputs) -> PortPlan {
    let console = console_of(inputs);
    // The cabinet only speaks while the game is played on one: a VS image the player put on a
    // NES or a Famicom is left to the other sources.
    let cabinet = inputs.vs.filter(|_| console.value == ConsoleKind::Vs);
    let says = |source| match source {
        PortSource::Player => inputs.player.ports,
        PortSource::VsCabinet => match cabinet {
            // A cabinet with a gun included: the core does not emulate the VS. Zapper yet
            // (`PortNote::VsZapperNotEmulated`), and a NES Zapper on port 1 would only take
            // player one's stick away.
            Some(_) => [Some(PortDevice::Controller); 2],
            None => [None, None],
        },
        PortSource::Database => match inputs.expansion {
            // An adapter for four players leaves the two ports their controllers.
            // And so does R.O.B., which is in no port.
            Expansion::Controllers
            | Expansion::FourScore
            | Expansion::FamicomFourPlayers
            | Expansion::RobGyro
            | Expansion::RobBlock
            | Expansion::KonamiHyperShot
            | Expansion::Pachinko
            // ABL Pinball's controller takes the pads' place on the expansion port; the ports
            // keep their controllers, which it reads.
            | Expansion::AblPinball
            | Expansion::ExcitingBoxing
            | Expansion::JissenMahjong
            | Expansion::PartyTap
            | Expansion::OekaKids
            | Expansion::TurboFile
            | Expansion::BattleBox
            | Expansion::BarcodeBattler
            | Expansion::DataRecorder
            | Expansion::FamilyKeyboard
            | Expansion::Pec586Keyboard
            | Expansion::SuborKeyboard
            | Expansion::SuborMouse3x8
            | Expansion::SuborMouse24
            | Expansion::Um6578Keyboard
            | Expansion::Um6578Mouse => {
                [None, None]
            }
            // A Bandai Hyper Shot is a Zapper as far as the ports go: the host tells the core
            // which gun it is.
            Expansion::ZapperPort2 | Expansion::HyperShot | Expansion::CityPatrolman => {
                [Some(PortDevice::Controller), Some(PortDevice::Zapper)]
            }
            Expansion::TwoZappers => [Some(PortDevice::Zapper); 2],
            Expansion::VausNes | Expansion::VausFamicom => {
                [Some(PortDevice::Controller), Some(PortDevice::Paddle)]
            }
            Expansion::SnesMouse => [Some(PortDevice::Controller), Some(PortDevice::Mouse)],
            Expansion::PowerPadA
            | Expansion::PowerPadB
            | Expansion::FamilyTrainerA
            | Expansion::PokkunMoguraa
            | Expansion::FamilyTrainerB => {
                [Some(PortDevice::Controller), Some(PortDevice::Mat)]
            }
        },
        PortSource::Profile => match inputs.profile {
            Some(ports) => ports.map(Some),
            None => [None, None],
        },
        PortSource::ConsoleDefault => [Some(PortDevice::Controller); 2],
    };
    let sources = PortSource::ALL.map(|source| SourceLine {
        source,
        ports: says(source),
        note: match source {
            PortSource::VsCabinet if cabinet == Some(VsWiring::Zapper) => {
                Some(PortNote::VsZapperNotEmulated)
            }
            PortSource::Database if inputs.expansion == Expansion::Controllers => {
                inputs.suggested.map(PortNote::Suggested)
            }
            _ => None,
        },
    });
    let ports = [0, 1].map(|port| {
        sources
            .iter()
            .find_map(|line| {
                line.ports[port].map(|value| Sourced {
                    value,
                    source: line.source,
                })
            })
            .unwrap_or(Sourced {
                value: PortDevice::Controller,
                source: PortSource::ConsoleDefault,
            })
    });
    PortPlan {
        console,
        ports,
        sources,
    }
}

/// The device a game database expansion puts on port 2, none when it leaves the port its
/// controller (lot NES20DB step 5, for [`PortInputs::suggested`]).
#[must_use]
pub const fn port_two_device(expansion: Expansion) -> Option<PortDevice> {
    match expansion {
        Expansion::ZapperPort2
        | Expansion::HyperShot
        | Expansion::CityPatrolman
        | Expansion::TwoZappers => Some(PortDevice::Zapper),
        Expansion::VausNes | Expansion::VausFamicom => Some(PortDevice::Paddle),
        Expansion::SnesMouse => Some(PortDevice::Mouse),
        Expansion::PowerPadA
        | Expansion::PowerPadB
        | Expansion::FamilyTrainerA
        | Expansion::PokkunMoguraa
        | Expansion::FamilyTrainerB => Some(PortDevice::Mat),
        _ => None,
    }
}

/// Whether the regions of an image of the game database (`zax_gamedb::Rom::region`,
/// space-separated) make it a Famicom game: Japan among them and no Western one.
#[must_use]
pub fn is_japanese(region: &str) -> bool {
    let mut regions = region.split_whitespace();
    let western = |region: &str| matches!(region, "USA" | "Europe" | "World");
    region.split_whitespace().any(|region| region == "Japan") && !regions.any(western)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_game_nothing_is_known_of_has_two_controllers() {
        let plan = resolve(&PortInputs::default());
        assert_eq!([PortDevice::Controller; 2], plan.devices());
        assert!(plan
            .ports
            .iter()
            .all(|port| port.source == PortSource::ConsoleDefault));
        assert_eq!(ConsoleKind::Nes, plan.console.value);
        assert_eq!([None, None], plan.locks());
    }

    #[test]
    fn a_suggested_device_is_a_note_and_never_plugged() {
        let inputs = PortInputs {
            suggested: port_two_device(Expansion::ZapperPort2),
            ..PortInputs::default()
        };
        let plan = resolve(&inputs);
        assert_eq!([PortDevice::Controller; 2], plan.devices());
        let database = plan
            .sources
            .iter()
            .find(|line| line.source == PortSource::Database)
            .unwrap();
        assert_eq!(Some(PortNote::Suggested(PortDevice::Zapper)), database.note);
        // A database that names the device plugs it and needs no note.
        let named = resolve(&PortInputs {
            expansion: Expansion::ZapperPort2,
            ..inputs
        });
        assert_eq!(PortDevice::Zapper, named.devices()[1]);
        assert!(named.sources.iter().all(|line| line.note.is_none()));
    }

    #[test]
    fn a_japanese_image_is_a_famicom_game() {
        assert!(is_japanese("Japan"));
        assert!(!is_japanese("Japan USA"));
        assert!(!is_japanese("World"));
        assert!(!is_japanese(""));
    }

    #[test]
    fn the_adapter_for_four_players() {
        let of = |wish, expansion, japanese| {
            let inputs = PortInputs {
                expansion,
                japanese,
                ..PortInputs::default()
            };
            multitap(wish, &inputs, &resolve(&inputs))
        };
        // The game database's, unless the player wants none.
        assert_eq!(Multitap::FourScore, of(FourPlayers::Auto, Expansion::FourScore, false));
        assert_eq!(
            Multitap::Famicom,
            of(FourPlayers::Auto, Expansion::FamicomFourPlayers, true)
        );
        assert_eq!(Multitap::None, of(FourPlayers::Off, Expansion::FourScore, false));
        assert_eq!(Multitap::None, of(FourPlayers::Auto, Expansion::Controllers, false));
        // Asked for whatever the game: the console's own.
        assert_eq!(Multitap::FourScore, of(FourPlayers::On, Expansion::Controllers, false));
        assert_eq!(Multitap::Famicom, of(FourPlayers::On, Expansion::Controllers, true));
        // Never beside a gun.
        assert_eq!(Multitap::None, of(FourPlayers::On, Expansion::ZapperPort2, false));
        assert_eq!(Some(FourPlayers::On), FourPlayers::parse(" ON "));
        assert_eq!(None, FourPlayers::parse("force"));
    }
}
