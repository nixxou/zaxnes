//! The Controls window as data (lot CONTROLLER, P5): its sections, what each one shows of the
//! bindings, the players, the ports of the game in play and the devices, and the edits its
//! buttons make. Nothing here draws: `zax_ui/controls.rs` does, from these views.
//!
//! One window holds everything that is a control (owner, 2026-11-30): this game's ports, the
//! players and their pads, the keys of each pad type, the accessories and the shortcuts.

pub mod accessories;
pub mod capture;
pub mod shortcuts;
pub mod signatures;

use zax_platform::input::raw_mouse::{RawMouseInfo, BUTTON_LEFT, BUTTON_MIDDLE, BUTTON_RIGHT};
use zax_platform::input::{labels, GamepadDevice, GamepadHub, Key, PadType, PhysicalControl};

use self::accessories::{AimTest, CalibrationFlow};
use self::capture::{CaptureDialog, CaptureTarget, DialogEvent, DialogState};
use self::shortcuts::Column;

use super::assignment_view::Source;
use super::strings;
use crate::emulation::game_ports::{
    ConsoleKind, GamePorts, PortDevice, PortNote, PortPlan, PortSource, RobSet,
};
use crate::emulation::game_ports::{FourPlayers, Multitap};
use crate::input::control_capture::{
    CaptureDevice, CaptureInputs, CaptureSources, Captured, DeviceCapture, DeviceStep,
};
use crate::input::gamepad_assignment::GamepadAssignment;
use crate::input::input_action::{InputAction, PLAYER_COUNT};
use crate::input::pad_model::{FaceLayout, PlayerSource};
use crate::input::zapper_aim::AimDevice;
use crate::input::zapper_config::{
    AimMode, AxisDetection, DetectionStep, PadRef, TriggerDevice, ZapperConfig, ZapperSlot,
};
use crate::input::InputBindings;

fn text(key: &str) -> String {
    strings::get(key)
}

fn text_with(key: &str, args: &[&str]) -> String {
    strings::format(&strings::get(key), args)
}

// ------------------------------------------------------------------ sections

/// The sections of the window, in the order of its navigation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ControlsSection {
    /// The five sections in one line each, and the three rules.
    #[default]
    Overview,
    /// The ports of the game in play.
    Game,
    /// Who plays with which pad, and the devices found.
    Players,
    /// The NES buttons of each pad type and of the keyboard.
    Pads,
    /// The Zappers.
    Accessories,
    /// The shortcuts of the keyboard and of the pads.
    Shortcuts,
    /// What each control of each real device does now (owner request, 2026-12-09).
    Assignments,
    /// The reverse: each device of the console, with the real controls that drive it now.
    Console,
}

impl ControlsSection {
    /// Every section, in the order of the navigation.
    pub const ALL: [Self; 8] = [
        Self::Overview,
        Self::Game,
        Self::Players,
        Self::Pads,
        Self::Accessories,
        Self::Shortcuts,
        Self::Assignments,
        Self::Console,
    ];

    /// The sections the overview describes: all but itself.
    pub const DESCRIBED: [Self; 5] = [
        Self::Game,
        Self::Players,
        Self::Pads,
        Self::Accessories,
        Self::Shortcuts,
    ];

    /// The stable name of the section.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Overview => "overview",
            Self::Game => "game",
            Self::Players => "players",
            Self::Pads => "pads",
            Self::Accessories => "accessories",
            Self::Shortcuts => "shortcuts",
            Self::Assignments => "assignments",
            Self::Console => "console",
        }
    }

    /// The title of the section, in the language in force.
    #[must_use]
    pub fn title(self) -> String {
        text(&format!("controls.section.{}", self.key()))
    }

    /// What the section holds, in one line.
    #[must_use]
    pub fn summary(self) -> String {
        text(&format!("controls.summary.{}", self.key()))
    }

    /// What a setting of the section applies to: this game, every game, a pad type... Nothing
    /// for the overview, which has no setting.
    #[must_use]
    pub fn scope(self) -> String {
        if self == Self::Overview {
            return String::new();
        }
        text(&format!("controls.scope.{}", self.key()))
    }
}

/// The three rules the overview states.
pub const RULES: [&str; 3] = [
    "controls.rule.pads",
    "controls.rule.accessories",
    "controls.rule.shortcuts",
];

// ---------------------------------------------------------------- pad tabs

/// A tab of the "pad keys" section: a pad type, or the keyboard.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PadTab {
    /// The pads of this type.
    Type(PadType),
    /// The keyboard, with its set for each player.
    Keyboard,
}

impl PadTab {
    /// Every tab, in the order of the window.
    pub const ALL: [Self; 8] = [
        Self::Type(PadType::Xbox),
        Self::Type(PadType::Nintendo),
        Self::Type(PadType::WiiRemote),
        Self::Type(PadType::PlayStation),
        Self::Type(PadType::Generic),
        Self::Type(PadType::Unmapped),
        Self::Type(PadType::Handheld),
        Self::Keyboard,
    ];

    /// The title of the tab.
    #[must_use]
    pub fn title(self) -> String {
        match self {
            Self::Type(pad_type) => pad_type_name(pad_type),
            Self::Keyboard => text("controls.type.keyboard"),
        }
    }

    /// The pad type of the tab, none for the keyboard.
    #[must_use]
    pub const fn pad_type(self) -> Option<PadType> {
        match self {
            Self::Type(pad_type) => Some(pad_type),
            Self::Keyboard => None,
        }
    }
}

/// The name of a pad type, in the language in force.
#[must_use]
pub fn pad_type_name(pad_type: PadType) -> String {
    text(&format!("controls.type.{}", pad_type.key()))
}

/// What the settings of a pad tab apply to.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum PadScope {
    /// Every pad of the type.
    #[default]
    EveryPad,
    /// This pad only, by its identity: what is changed there is an exception of the pad.
    Pad(String),
}

/// The NES buttons, in the order of the table, and A and B together (issue #4, bound to nothing
/// by default).
pub const NES_BUTTONS: [InputAction; 9] = [
    InputAction::UP,
    InputAction::DOWN,
    InputAction::LEFT,
    InputAction::RIGHT,
    InputAction::A,
    InputAction::B,
    InputAction::SELECT,
    InputAction::START,
    crate::input::input_action::AB,
];

/// One line of the NES buttons table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NesRow {
    /// The NES button.
    pub action: InputAction,
    /// Its name.
    pub name: String,
    /// The control bound to it.
    pub control: PhysicalControl,
    /// The control as text ("—" when the button has none).
    pub label: String,
    /// Whether this pad binds the button differently from its type.
    pub exception: bool,
}

/// The name of a NES button.
#[must_use]
pub fn nes_button_name(action: InputAction) -> String {
    text(&format!(
        "controls.nes.{}",
        crate::input::input_action::name_of(action)
    ))
}

/// The NES buttons of `tab` as `scope` sees them (`player`: whose keyboard set).
#[must_use]
pub fn nes_rows(
    bindings: &InputBindings,
    tab: PadTab,
    scope: &PadScope,
    player: usize,
) -> Vec<NesRow> {
    NES_BUTTONS
        .into_iter()
        .map(|action| {
            let (control, exception) = match (tab, scope) {
                (PadTab::Keyboard, _) => (bindings.keyboard(player).get_action(action), false),
                (PadTab::Type(pad_type), PadScope::EveryPad) => {
                    (bindings.type_set(pad_type).get_action(action), false)
                }
                (PadTab::Type(pad_type), PadScope::Pad(identity)) => {
                    let of_type = bindings.type_set(pad_type).get_action(action);
                    let own = bindings
                        .find_gamepad(identity)
                        .map_or(of_type, |set| set.get_action(action));
                    (own, own != of_type)
                }
            };
            NesRow {
                action,
                name: nes_button_name(action),
                control,
                label: labels::of(control),
                exception,
            }
        })
        .collect()
}

/// Binds `control` to the NES button `action` where `tab` and `scope` say: the keyboard set of
/// `player`, the set of every pad of the type, or this pad's own (an exception). Returns
/// whether the set took the control.
pub fn bind_nes_button(
    bindings: &mut InputBindings,
    tab: PadTab,
    scope: &PadScope,
    player: usize,
    action: InputAction,
    control: PhysicalControl,
) -> bool {
    match (tab, scope) {
        (PadTab::Keyboard, _) => bindings.keyboard_mut(player).set_action(action, control),
        (PadTab::Type(pad_type), PadScope::EveryPad) => {
            bindings.edit_type_set(pad_type, |set| set.set_action(action, control.plain()))
        }
        (PadTab::Type(pad_type), PadScope::Pad(identity)) => bindings
            .gamepad_of_type_mut(identity, pad_type)
            .set_action(action, control.plain()),
    }
}

/// "Zaxnes defaults": the keyboard set of `player`, the pad type (bindings, face layout, left
/// stick), or this pad back on its type's set.
pub fn reset_tab(bindings: &mut InputBindings, tab: PadTab, scope: &PadScope, player: usize) {
    match (tab, scope) {
        (PadTab::Keyboard, _) => bindings.reset_keyboard(player),
        (PadTab::Type(pad_type), PadScope::EveryPad) => bindings.reset_type(pad_type),
        (PadTab::Type(_), PadScope::Pad(identity)) => bindings.clear_exceptions(identity),
    }
}

/// The types `pad_type` can copy its NES buttons from: the other types that number their
/// controls the same way (a pad without a mapping has raw indices nothing else shares).
#[must_use]
pub fn copy_sources(pad_type: PadType) -> Vec<PadType> {
    PadTab::ALL
        .into_iter()
        .filter_map(PadTab::pad_type)
        .filter(|other| *other != pad_type && other.is_standard() && pad_type.is_standard())
        .collect()
}

/// "Copy from another type": the eight NES buttons of `to` become those of `from`, and its
/// left stick plays the d-pad as `from`'s does. The shortcuts of `to` stay.
pub fn copy_type(bindings: &mut InputBindings, to: PadType, from: PadType) {
    if !copy_sources(to).contains(&from) {
        return;
    }
    let controls = NES_BUTTONS.map(|action| bindings.type_set(from).get_action(action));
    bindings.edit_type_set(to, |set| {
        for (action, control) in NES_BUTTONS.into_iter().zip(controls) {
            set.set_action(action, control);
        }
    });
    let left_stick = bindings.left_stick_dpad(from);
    bindings.set_left_stick_dpad(to, left_stick);
}

/// The name of a face layout.
#[must_use]
pub fn face_layout_name(layout: FaceLayout) -> String {
    text(match layout {
        FaceLayout::ByPosition => "controls.layout.position",
        FaceLayout::ByLabel => "controls.layout.label",
    })
}

/// The type a connected pad is filed under in the editors: the one its bindings keep for it,
/// fixed when it was first seen, whose set it follows and against which its exceptions are
/// measured (owner request, 2026-12-09: it may no longer be the type it is detected as);
/// the detected one for a pad the bindings do not know yet.
#[must_use]
pub fn kept_type(bindings: &InputBindings, device: &dyn GamepadDevice) -> PadType {
    bindings
        .pad_type_of(device.identity())
        .unwrap_or_else(|| device.pad_type())
}

/// The connected pads of `pad_type` ([`kept_type`]): identity and name, for the "settings for"
/// choice.
#[must_use]
pub fn pads_of_type(
    hub: &dyn GamepadHub,
    bindings: &InputBindings,
    pad_type: PadType,
) -> Vec<(String, String)> {
    let mut pads: Vec<(String, String)> = Vec::new();
    for device in hub.devices() {
        if kept_type(bindings, device.as_ref()) == pad_type
            && !pads
                .iter()
                .any(|(identity, _)| identity.eq_ignore_ascii_case(device.identity()))
        {
            pads.push((
                device.identity().to_owned(),
                device.display_name().to_owned(),
            ));
        }
    }
    pads
}

/// What a capture for every pad of `pad_type` listens to: the pads detected as that type, or,
/// when the pads filed under it ([`kept_type`]) are not exactly those, those pads by their
/// identities; none without a pad of the type.
pub fn type_capture<T>(
    hub: &dyn GamepadHub,
    bindings: &InputBindings,
    pad_type: PadType,
    by_type: impl FnOnce(PadType) -> T,
    by_pads: impl FnOnce(PadType, Vec<String>) -> T,
) -> Option<T> {
    let pads = pads_of_type(hub, bindings, pad_type);
    if pads.is_empty() {
        return None;
    }
    let filed = |identity: &str| {
        pads.iter()
            .any(|(own, _)| own.eq_ignore_ascii_case(identity))
    };
    let same = hub
        .devices()
        .iter()
        .all(|device| (device.pad_type() == pad_type) == filed(device.identity()));
    Some(if same {
        by_type(pad_type)
    } else {
        by_pads(
            pad_type,
            pads.into_iter().map(|(identity, _)| identity).collect(),
        )
    })
}

// ------------------------------------------------------------------ this game

/// The name of a port device.
#[must_use]
pub fn device_name(device: PortDevice) -> String {
    text(match device {
        PortDevice::Controller => "controls.device.controller",
        PortDevice::Zapper => "controls.device.zapper",
        PortDevice::Nothing => "controls.device.nothing",
        PortDevice::Paddle => "controls.device.paddle",
        PortDevice::Mouse => "controls.device.mouse",
        PortDevice::Mat => "controls.device.mat",
    })
}

/// The devices a port can hold, in the order of the combo.
pub const PORT_DEVICES: [PortDevice; 6] = PortDevice::ALL;

/// The consoles of the combo, after "Auto".
pub const CONSOLES: [ConsoleKind; 3] = [ConsoleKind::Nes, ConsoleKind::Famicom, ConsoleKind::Vs];

/// The name of a console.
#[must_use]
pub fn console_name(console: ConsoleKind) -> String {
    text(match console {
        ConsoleKind::Nes => "controls.console.nes",
        ConsoleKind::Famicom => "controls.console.famicom",
        ConsoleKind::Vs => "controls.console.vs",
    })
}

/// The name of a source of the ports.
#[must_use]
pub fn source_name(source: PortSource) -> String {
    text(match source {
        PortSource::Player => "controls.source.player",
        PortSource::VsCabinet => "controls.source.vs",
        PortSource::Database => "controls.source.database",
        PortSource::Profile => "controls.source.profile",
        PortSource::ConsoleDefault => "controls.source.default",
    })
}

/// One port of the game in play, as its card shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PortCard {
    /// The port, 0 or 1.
    pub port: usize,
    /// The device plugged.
    pub device: PortDevice,
    /// Whether the player did not choose it: the AUTO badge.
    pub automatic: bool,
    /// Where the device comes from.
    pub source: PortSource,
    /// The same, as a line ("Source: game database").
    pub source_line: String,
    /// Who drives it ("Player 1: Xbox pad + keyboard", "stick of ...").
    pub driver: String,
    /// The section where what drives it is set.
    pub link: ControlsSection,
}

/// One source of "why this choice".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceRow {
    /// The source.
    pub source: PortSource,
    /// Its name.
    pub name: String,
    /// What it says of each port, none where it says nothing.
    pub ports: [Option<PortDevice>; 2],
    /// Whether each port's device is this source's.
    pub retained: [bool; 2],
    /// Why it does not say what one would expect.
    pub note: Option<String>,
}

/// The "This game" section.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameView {
    /// The console the game is played on.
    pub console: ConsoleKind,
    /// The console the player chose, none on Auto.
    pub console_choice: Option<ConsoleKind>,
    /// The two ports.
    pub cards: [PortCard; 2],
    /// Why the Four Score cannot be plugged.
    pub four_score_reason: String,
    /// The five sources, strongest first.
    pub sources: Vec<SourceRow>,
    /// Whether the player chose anything for this game: "back to automatic" does something.
    pub has_choice: bool,
}

/// The section of the game in play: `plan` and `choice` from the host, `drivers` who drives
/// each port ([`port_driver`]).
#[must_use]
pub fn game_view(
    plan: &PortPlan,
    choice: GamePorts,
    drivers: [(String, ControlsSection); 2],
) -> GameView {
    let mut drivers = drivers.into_iter();
    let cards = [0, 1].map(|port| {
        let sourced = plan.ports[port];
        let (driver, link) = drivers.next().unwrap_or_default();
        PortCard {
            port,
            device: sourced.value,
            automatic: sourced.source != PortSource::Player,
            source: sourced.source,
            source_line: text_with("controls.game.source", &[&source_name(sourced.source)]),
            driver,
            link,
        }
    });
    let sources = plan
        .sources
        .iter()
        .map(|line| SourceRow {
            source: line.source,
            name: source_name(line.source),
            ports: line.ports,
            retained: [0, 1].map(|port| plan.ports[port].source == line.source),
            note: line.note.map(|note| match note {
                PortNote::VsZapperNotEmulated => text("controls.note.vs_zapper"),
                PortNote::Suggested(device) => {
                    text_with("controls.note.suggested", &[&device_name(device)])
                }
            }),
        })
        .collect();
    let zapper = plan.zappers().contains(&true);
    GameView {
        console: plan.console.value,
        console_choice: choice.console,
        cards,
        four_score_reason: text(if zapper {
            "controls.four_score.zapper"
        } else {
            "controls.four_score.later"
        }),
        sources,
        has_choice: choice != GamePorts::default(),
    }
}

/// Who drives `port` holding `device`, and the section where that is set. `aim`: the device
/// that aims the port's Zapper now.
#[must_use]
pub fn port_driver(
    port: usize,
    device: PortDevice,
    bindings: &InputBindings,
    pads: &GamepadAssignment,
    hub: &dyn GamepadHub,
    aim: Option<&AimDevice>,
) -> (String, ControlsSection) {
    match device {
        PortDevice::Nothing => (text("controls.driver.nothing"), ControlsSection::Game),
        PortDevice::Controller => {
            let pad = pads.device(hub, port).map(GamepadDevice::display_name);
            let keyboard = keyboard_plays(bindings, port, pad.is_some());
            let who = match (pad, keyboard) {
                (Some(pad), true) => format!("{pad} + {}", text("controls.driver.keyboard")),
                (Some(pad), false) => pad.to_owned(),
                (None, true) => text("controls.driver.keyboard"),
                (None, false) => text("controls.driver.nobody"),
            };
            (
                text_with("controls.driver.player", &[&(port + 1).to_string(), &who]),
                ControlsSection::Players,
            )
        }
        PortDevice::Zapper => {
            let who = match aim {
                None | Some(AimDevice::Pointer) => text("controls.driver.pointer"),
                Some(AimDevice::Missing) => text("controls.driver.missing"),
                Some(AimDevice::Raw(Some(name))) if !name.is_empty() => {
                    text_with("notice.aim.raw", &[name])
                }
                Some(AimDevice::Raw(_)) => text("notice.aim.raw_any"),
                Some(AimDevice::Stick(name)) => text_with("notice.aim.stick", &[name]),
                Some(AimDevice::Remote(name)) => text_with("notice.aim.remote", &[name]),
            };
            (who, ControlsSection::Accessories)
        }
        PortDevice::Paddle | PortDevice::Mouse | PortDevice::Mat => (
            text("controls.driver.accessory"),
            ControlsSection::Accessories,
        ),
    }
}

/// Whether the keyboard plays the NES buttons of `player`: its set binds some, and for player
/// one, the keyboard plays beside the pad or no pad plays.
fn keyboard_plays(bindings: &InputBindings, player: usize, has_pad: bool) -> bool {
    let binds = NES_BUTTONS
        .into_iter()
        .any(|action| bindings.keyboard(player).get_action(action).is_bound());
    binds && (player != 0 || !has_pad || bindings.keyboard_plays_player_one())
}

// ------------------------------------------------------- players and devices

/// The name of a choice of the adapter for players three and four.
#[must_use]
pub fn four_players_name(wish: FourPlayers) -> String {
    text(match wish {
        FourPlayers::Auto => "controls.four_players.auto",
        FourPlayers::Off => "controls.four_players.off",
        FourPlayers::On => "controls.four_players.on",
    })
}

/// R.O.B. as the interface names it: not there, or the set it stands with.
#[must_use]
pub fn rob_name(set: Option<RobSet>) -> String {
    text(match set {
        None => "controls.rob.none",
        Some(RobSet::Gyro) => "controls.rob.gyro",
        Some(RobSet::Blocks) => "controls.rob.blocks",
    })
}

/// What the game in play has of an adapter for four players, in one line.
#[must_use]
pub fn multitap_line(multitap: Multitap) -> String {
    text(match multitap {
        Multitap::None => "controls.four_players.now.none",
        Multitap::FourScore => "controls.four_players.now.four_score",
        Multitap::Famicom => "controls.four_players.now.famicom",
    })
}

/// One choice of a player's combo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerChoice {
    /// What choosing it sets.
    pub source: PlayerSource,
    /// The line shown.
    pub label: String,
}

/// The choices of the combo of `player`, and the rank of the one in force: Auto with the pad
/// it gives now, each connected pad, the pinned pad when it is unplugged, nobody.
#[must_use]
pub fn player_choices(
    bindings: &InputBindings,
    pads: &GamepadAssignment,
    hub: &dyn GamepadHub,
    player: usize,
) -> (usize, Vec<PlayerChoice>) {
    let current = bindings.player_source(player).clone();
    let auto_label = match (&current, pads.device(hub, player)) {
        (PlayerSource::Auto, Some(device)) => {
            text_with("controls.player.auto", &[device.display_name()])
        }
        (PlayerSource::Auto, None) => text("controls.player.auto_none"),
        _ => text("controls.player.auto_plain"),
    };
    let mut choices = vec![PlayerChoice {
        source: PlayerSource::Auto,
        label: auto_label,
    }];
    for device in hub.devices() {
        let source = PlayerSource::Pad(device.identity().to_owned());
        if !choices
            .iter()
            .any(|choice| same_source(&choice.source, &source))
        {
            choices.push(PlayerChoice {
                source,
                label: device.display_name().to_owned(),
            });
        }
    }
    if let PlayerSource::Pad(identity) = &current {
        if !choices
            .iter()
            .any(|choice| same_source(&choice.source, &current))
        {
            choices.push(PlayerChoice {
                source: current.clone(),
                label: text_with("controls.player.unplugged", &[identity]),
            });
        }
    }
    choices.push(PlayerChoice {
        source: PlayerSource::Nobody,
        label: text("controls.player.nobody"),
    });
    let selected = choices
        .iter()
        .position(|choice| same_source(&choice.source, &current))
        .unwrap_or(0);
    (selected, choices)
}

fn same_source(left: &PlayerSource, right: &PlayerSource) -> bool {
    match (left, right) {
        (PlayerSource::Pad(left), PlayerSource::Pad(right)) => left.eq_ignore_ascii_case(right),
        _ => left == right,
    }
}

/// The player takes its pad from `source`. A pad pinned to a player leaves the other player
/// that was pinned to it, who goes back to Auto.
pub fn set_player(bindings: &mut InputBindings, player: usize, source: PlayerSource) {
    if let PlayerSource::Pad(identity) = &source {
        for other in (0..PLAYER_COUNT).filter(|other| *other != player) {
            if same_source(
                bindings.player_source(other),
                &PlayerSource::Pad(identity.clone()),
            ) {
                bindings.set_player_source(other, PlayerSource::Auto);
            }
        }
    }
    bindings.set_player_source(player, source);
}

/// The pad types of the priority list, strongest first; the whole list, with its signatures,
/// is [`signatures::priority_rows`].
#[must_use]
pub fn priority(bindings: &InputBindings) -> Vec<PadType> {
    bindings.auto_priority()
}

/// The types that are not in the priority list: a pad of one of them only takes an Auto player
/// when it is used.
#[must_use]
pub fn outside_priority(bindings: &InputBindings) -> Vec<PadType> {
    PadTab::ALL
        .into_iter()
        .filter_map(PadTab::pad_type)
        .filter(|pad_type| !bindings.auto_priority().contains(pad_type))
        .collect()
}

/// Moves the entry (pad type or signature) at `index` of the priority list one place up (`up`)
/// or down. Nothing at the ends of the list.
pub fn move_priority(bindings: &mut InputBindings, index: usize, up: bool) {
    signatures::move_entry(bindings, index, up);
}

/// The kind of a device of the table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DeviceKind {
    /// The keyboard.
    Keyboard,
    /// A gamepad.
    Pad,
    /// A mouse or a gun read through `RawInput`.
    RawMouse,
}

/// One device of the table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceRow {
    /// What it is.
    pub kind: DeviceKind,
    /// What tells it apart: a pad's identity, a `RawInput` path; empty for the keyboard.
    pub id: String,
    /// Its name.
    pub name: String,
    /// Its type: the pad type, "keyboard", "mouse or gun".
    pub type_name: String,
    /// What it does now: the player it plays, the Zapper it aims or fires.
    pub roles: Vec<String>,
}

impl DeviceRow {
    /// The roles in one line, a dash for a device that does nothing.
    #[must_use]
    pub fn role_line(&self) -> String {
        if self.roles.is_empty() {
            text("controls.role.none")
        } else {
            self.roles.join(" \u{b7} ")
        }
    }
}

/// What the device table reads beside the bindings.
pub struct DeviceInputs<'a> {
    /// Who plays with which pad.
    pub pads: &'a GamepadAssignment,
    /// The connected pads.
    pub hub: &'a dyn GamepadHub,
    /// The `RawInput` mice and guns.
    pub raw: &'a [RawMouseInfo],
    /// Which ports of the game in play hold a Zapper.
    pub zapper_ports: [bool; 2],
}

/// The devices found: the keyboard, the pads, the `RawInput` mice and guns, each with its type
/// and what it does now.
#[must_use]
pub fn device_rows(bindings: &InputBindings, inputs: &DeviceInputs<'_>) -> Vec<DeviceRow> {
    let DeviceInputs {
        pads,
        hub,
        raw,
        zapper_ports,
    } = *inputs;
    let mut keyboard_roles: Vec<String> = (0..PLAYER_COUNT)
        .filter(|player| keyboard_plays(bindings, *player, pads.device(hub, *player).is_some()))
        .map(player_role)
        .collect();
    keyboard_roles.push(text("controls.role.shortcuts"));
    let mut rows = vec![DeviceRow {
        kind: DeviceKind::Keyboard,
        id: String::new(),
        name: text("controls.type.keyboard"),
        type_name: text("controls.type.keyboard"),
        roles: keyboard_roles,
    }];
    for device in hub.devices() {
        if rows.iter().any(|row| {
            row.kind == DeviceKind::Pad && row.id.eq_ignore_ascii_case(device.identity())
        }) {
            continue;
        }
        rows.push(DeviceRow {
            kind: DeviceKind::Pad,
            id: device.identity().to_owned(),
            name: device.display_name().to_owned(),
            type_name: {
                // The type it is detected as, and the one its settings are filed under when
                // that is another.
                let kept = kept_type(bindings, device.as_ref());
                if kept == device.pad_type() {
                    pad_type_name(kept)
                } else {
                    text_with(
                        "controls.devices.kept_type",
                        &[&pad_type_name(device.pad_type()), &pad_type_name(kept)],
                    )
                }
            },
            roles: pads
                .player_of(hub, device.identity())
                .map(player_role)
                .into_iter()
                .collect(),
        });
    }
    for device in raw {
        rows.push(DeviceRow {
            kind: DeviceKind::RawMouse,
            id: device.id.clone(),
            // Never its path: a device without a name of its own is shown as what it is.
            name: crate::input::raw_names::of(&device.id, raw),
            type_name: text("controls.type.mouse"),
            roles: Vec::new(),
        });
    }
    for port in (0..2).filter(|port| zapper_ports[*port]) {
        let config = bindings.zapper_of_port(port, zapper_ports);
        let number = (port + 1).to_string();
        for row in &mut rows {
            if aims(config, row, pads) {
                row.roles
                    .push(text_with("controls.role.aim", &[number.as_str()]));
            }
            if fires(config, row, pads) {
                row.roles
                    .push(text_with("controls.role.trigger", &[number.as_str()]));
            }
        }
    }
    rows
}

fn player_role(player: usize) -> String {
    text_with("controls.role.player", &[&(player + 1).to_string()])
}

/// The identity of the pad `reference` names now.
fn pad_of<'a>(reference: &'a PadRef, pads: &'a GamepadAssignment) -> Option<&'a str> {
    match reference {
        PadRef::Player(player) => pads.assigned_identity(*player),
        PadRef::Pad(identity) => Some(identity),
    }
}

/// Whether the device of `row` aims the Zapper `config`.
fn aims(config: &ZapperConfig, row: &DeviceRow, pads: &GamepadAssignment) -> bool {
    match (config.mode, row.kind) {
        (AimMode::Raw, DeviceKind::RawMouse) => {
            config.raw_device.is_empty() || config.raw_device == row.id
        }
        (AimMode::StickAbsolute | AimMode::StickRelative | AimMode::WiiRemote, DeviceKind::Pad) => {
            pad_of(&config.pad, pads).is_some_and(|identity| identity.eq_ignore_ascii_case(&row.id))
        }
        _ => false,
    }
}

/// Whether a trigger of the Zapper `config` is on the device of `row`.
fn fires(config: &ZapperConfig, row: &DeviceRow, pads: &GamepadAssignment) -> bool {
    config
        .actions()
        .trigger
        .iter()
        .any(|trigger| match (&trigger.device, row.kind) {
            (TriggerDevice::AimDevice, _) => aims(config, row, pads),
            (TriggerDevice::Keyboard, DeviceKind::Keyboard) => true,
            (TriggerDevice::PlayerPad(player), DeviceKind::Pad) => pads
                .assigned_identity(*player)
                .is_some_and(|identity| identity.eq_ignore_ascii_case(&row.id)),
            (TriggerDevice::Pad(identity), DeviceKind::Pad) => {
                identity.eq_ignore_ascii_case(&row.id)
            }
            (TriggerDevice::Raw(path), DeviceKind::RawMouse) => path.is_empty() || *path == row.id,
            _ => false,
        })
}

/// The buttons of a `RawInput` device that are held, by name, for its test.
#[must_use]
pub fn raw_button_names(buttons: u8) -> Vec<String> {
    [
        (BUTTON_LEFT, "controls.mouse.left"),
        (BUTTON_RIGHT, "controls.mouse.right"),
        (BUTTON_MIDDLE, "controls.mouse.middle"),
    ]
    .into_iter()
    .filter(|(bit, _)| buttons & bit != 0)
    .map(|(_, key)| text(key))
    .collect()
}

// ------------------------------------------------------------------ the model

/// One picture of the Visualiser drawn alone, for `--ui-shots` (the owner's review).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GalleryItem {
    /// A pad of this type.
    Pad(PadType),
    /// The keyboard, ISO or ANSI.
    Keyboard {
        /// ISO (the European keyboards) rather than ANSI.
        iso: bool,
    },
    /// The system pointer.
    Mouse,
    /// The console's side: player one's NES pad.
    NesPad,
    /// The console's side: a device of a game, by its rank in the gallery's list.
    ConsoleDevice(u8),
}

/// How many frames the place the "Visualiser" section sent the player to stays highlighted.
const REVEAL_FRAMES: u32 = 150;

/// The place the "Visualiser" section sent the player to (owner request, 2026-12-09): its
/// section is shown, its tab chosen, its row highlighted a moment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reveal {
    /// Where the line was set.
    pub source: Source,
    /// The tab still to choose (it takes a frame for the tab bar to follow).
    pub tab_pending: bool,
    /// The row still to scroll to.
    pub scroll_pending: bool,
    /// Frames the place stays highlighted.
    pub frames: u32,
    /// The box of buttons' sub-tab of the game still to choose.
    pub box_pending: bool,
}

impl Reveal {
    /// Whether the row of the shortcut `id` is the one shown.
    #[must_use]
    pub fn is_shortcut(&self, id: &str) -> bool {
        matches!(&self.source, Source::Shortcut { row, .. } if row == id)
    }

    /// Whether the NES button `action` of the pad keys is the one shown.
    #[must_use]
    pub fn is_nes_button(&self, wanted: InputAction) -> bool {
        matches!(
            &self.source,
            Source::Keyboard { action, .. } | Source::Pad { action, .. } if *action == wanted
        )
    }

    /// The tab of the pad keys it is on, if it is on one.
    #[must_use]
    pub fn pad_tab(&self) -> Option<PadTab> {
        match &self.source {
            Source::Keyboard { .. } => Some(PadTab::Keyboard),
            Source::Pad { pad_type, .. } | Source::LeftStick { pad_type } => {
                Some(PadTab::Type(*pad_type))
            }
            _ => None,
        }
    }

    /// Whether it shows the left stick option of a pad type.
    #[must_use]
    pub const fn is_left_stick(&self) -> bool {
        matches!(self.source, Source::LeftStick { .. })
    }

    /// Whether it is on the accessories' tab of `slot`; `None` stands for the microphone's.
    #[must_use]
    pub fn is_accessory(&self, slot: Option<ZapperSlot>) -> bool {
        match (&self.source, slot) {
            (Source::Accessory(own), Some(slot)) => *own == slot,
            (Source::Microphone { .. }, None) => true,
            _ => false,
        }
    }

    /// Whether it is on the accessories' tab of the Famicom Network System's modem.
    #[must_use]
    pub const fn is_modem(&self) -> bool {
        matches!(self.source, Source::Modem)
    }
}

/// What the window remembers from one frame to the next.
#[derive(Debug, Default)]
#[allow(clippy::struct_excessive_bools)] // independent states of the window's sections
pub struct ControlsModel {
    /// The section shown.
    pub section: ControlsSection,
    /// The tab of the "pad keys" section.
    pub pad_tab: Option<PadTab>,
    /// What the settings of that tab apply to.
    pub scope: PadScope,
    /// Whose keyboard set the keyboard tab edits, players 1 to 4 (0 to 3).
    pub keyboard_player: usize,
    /// The device under test in the device table: its kind and what tells it apart.
    pub tested: Option<(DeviceKind, String)>,
    /// The Zapper whose tab the accessories show; none: the main one.
    pub zapper_tab: Option<ZapperSlot>,
    /// The detection of the aim's axes in progress, and the Zapper it is for.
    detection: Option<(ZapperSlot, AxisDetection)>,
    /// The calibration of a gun in progress.
    pub calibration: Option<CalibrationFlow>,
    /// The fullscreen aim test in progress.
    pub aim_test: Option<AimTest>,
    /// The Bluetooth adapters listed for the passthrough's page; none: to be listed.
    pub adapters: Option<Vec<zax_platform::input::wiimote::passthrough::AdapterInfo>>,
    /// A driver action ran since the adapters were listed.
    pub adapters_stale: bool,
    /// The fullscreen guide that shows where the IR emitters of a layout go.
    pub emitter_guide: Option<crate::input::zapper_config::IrLayout>,
    /// What the search box of the shortcuts holds.
    pub search: String,
    /// The "Visualiser" section shows the pads' Hotkey layer as if it were held.
    pub assignments_layer: bool,
    /// The key of the "Visualiser" keyboard clicked last, whose lines stay listed.
    pub assignments_key: Option<i32>,
    /// The place the "Visualiser" section sent the player to, still to show.
    pub reveal: Option<Reveal>,
    /// The player came from the "Visualiser" section: the other sections offer the way back.
    pub from_assignments: bool,
    /// Which Visualiser the player came from: the devices' or the console's.
    pub back_section: ControlsSection,
    /// The side of the Visualiser shown last: the console's. Its entry of the navigation goes
    /// back to it.
    pub visualiser_console: bool,
    /// The capture aid of `--ui-shots`: one picture of the Visualiser drawn alone.
    pub gallery: Option<GalleryItem>,
    /// Lot BARCODE: the accessories' tab asked for the reader's window.
    pub barcode_requested: bool,
    /// Lot KEYBOARDS: a folder to open in the file manager (the tapes').
    pub reveal_folder: Option<std::path::PathBuf>,
    /// The pad whose column the shortcuts show; none: the pad of player one.
    pub shortcut_column: Option<Column>,
    /// The pad signature being created or edited in the "Advanced" area.
    pub signature: Option<signatures::SignatureDraft>,
    /// The detected pad a signature would be made from, by its rank among the connected pads.
    pub signature_pad: usize,
    /// "Import from Gunmote" pressed for this Zapper: the window opens the folder dialog once.
    pub gunmote_ask: Option<ZapperSlot>,
    /// The Zapper whose Gunmote folder the dialog is choosing.
    pub gunmote_browse: Option<ZapperSlot>,
    /// The Gunmote folder chosen, for the Zapper that asked, to import on the next frame.
    pub gunmote_folder: Option<(ZapperSlot, String)>,
    /// What the last Gunmote import did, shown under its button.
    pub gunmote_result: Option<String>,
    dialog: Option<CaptureDialog>,
    /// What ended the last capture (none: Escape), with what the capture listened to, while it
    /// is still held: it must not act as a shortcut or in the game before it is released.
    tail: Option<(CaptureSources, Option<Captured>)>,
    /// A fullscreen screen (the aim test, a calibration) was left with Escape or a pad's View
    /// and Menu, still held.
    leaving: bool,
    /// Whether the pointer is on a button of the capture dialog: its click is the button's,
    /// not the control captured.
    pub pointer_on_buttons: bool,
}

impl ControlsModel {
    /// A window on its overview.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The window opens: on "This game" from a game, on the overview otherwise.
    pub fn open(&mut self, in_game: bool) {
        self.go_to(if in_game {
            ControlsSection::Game
        } else {
            ControlsSection::Overview
        });
        // Opened afresh: no way back to a Visualiser left before.
        self.from_assignments = false;
        self.reveal = None;
    }

    /// Shows where `source` sets a line of the "Visualiser" section: its section, its tab, its
    /// row highlighted a moment, and a way back.
    pub fn reveal(&mut self, source: Source) {
        let section = match &source {
            // Set nowhere in the window: nothing to show.
            Source::File | Source::Fixed(_) => return,
            Source::Shortcut { .. } | Source::HotkeyButton => ControlsSection::Shortcuts,
            Source::Keyboard { .. } | Source::Pad { .. } | Source::LeftStick { .. } => {
                ControlsSection::Pads
            }
            Source::Accessory(_) | Source::Microphone { .. } | Source::Modem => {
                ControlsSection::Accessories
            }
        };
        // The way back goes to the Visualiser the line was clicked in.
        if matches!(
            self.section,
            ControlsSection::Assignments | ControlsSection::Console
        ) {
            self.back_section = self.section;
        }
        self.go_to(section);
        match &source {
            // The search would hide the row.
            Source::Shortcut { column, .. } => {
                self.search.clear();
                // The pad column the line was read in: one pad, or its type.
                if let Some(column) = column {
                    self.shortcut_column = Some(column.clone());
                }
            }
            Source::Keyboard { player, .. } => {
                self.select_tab(PadTab::Keyboard);
                self.keyboard_player = *player;
            }
            Source::Pad {
                pad_type,
                exception,
                ..
            } => {
                self.select_tab(PadTab::Type(*pad_type));
                self.select_scope(exception.clone().map_or(PadScope::EveryPad, PadScope::Pad));
            }
            Source::Accessory(slot) => self.select_zapper(*slot),
            // The microphone's row has the shortcuts' pad column: the pad it was read on.
            Source::Microphone { column } => {
                if let Some(column) = column {
                    self.shortcut_column = Some(column.clone());
                }
            }
            // The option is the type's, for every pad of it.
            Source::LeftStick { pad_type } => {
                self.select_tab(PadTab::Type(*pad_type));
                self.select_scope(PadScope::EveryPad);
            }
            Source::HotkeyButton | Source::Modem | Source::File | Source::Fixed(_) => {}
        }
        self.from_assignments = true;
        // Only the pad keys and the accessories have a tab to choose.
        let tab_pending = !matches!(source, Source::Shortcut { .. } | Source::HotkeyButton);
        let source_box = source.clone();
        self.reveal = Some(Reveal {
            source,
            tab_pending,
            box_pending: matches!(source_box, Source::Accessory(ZapperSlot::ButtonBoxes)),
            scroll_pending: true,
            frames: REVEAL_FRAMES,
        });
    }

    /// A frame of the highlight has passed.
    pub fn reveal_tick(&mut self) {
        if let Some(reveal) = &mut self.reveal {
            reveal.frames = reveal.frames.saturating_sub(1);
            if reveal.frames == 0 {
                self.reveal = None;
            }
        }
    }

    /// Whether the tab bar has yet to follow the reveal to its tab.
    #[must_use]
    pub fn reveal_tab_pending(&self) -> bool {
        self.reveal
            .as_ref()
            .is_some_and(|reveal| reveal.tab_pending)
    }

    /// The tab of the reveal is shown.
    pub fn reveal_tab_reached(&mut self) {
        if let Some(reveal) = &mut self.reveal {
            reveal.tab_pending = false;
        }
    }

    /// Whether the row of the reveal still has to be scrolled to; it is, once asked.
    pub fn take_reveal_scroll(&mut self) -> bool {
        self.reveal
            .as_mut()
            .is_some_and(|reveal| std::mem::take(&mut reveal.scroll_pending))
    }

    /// Shows `section`. A capture, a detection or a device test of the section left stops.
    pub fn go_to(&mut self, section: ControlsSection) {
        if self.section != section {
            self.stop_listening();
        }
        self.section = section;
        match section {
            ControlsSection::Assignments => self.visualiser_console = false,
            ControlsSection::Console => self.visualiser_console = true,
            _ => {}
        }
    }

    /// The Visualiser, on the side shown last.
    #[must_use]
    pub const fn visualiser(&self) -> ControlsSection {
        if self.visualiser_console {
            ControlsSection::Console
        } else {
            ControlsSection::Assignments
        }
    }

    fn stop_listening(&mut self) {
        self.dialog = None;
        self.tested = None;
        self.detection = None;
        self.calibration = None;
        self.aim_test = None;
        self.emitter_guide = None;
        self.signature = None;
    }

    /// The window closed: nothing listens any more.
    pub fn close(&mut self) {
        self.stop_listening();
        self.tail = None;
        self.leaving = false;
    }

    /// The tab of the "pad keys" section: the one chosen, the first one before any choice.
    #[must_use]
    pub fn tab(&self) -> PadTab {
        self.pad_tab.unwrap_or(PadTab::ALL[0])
    }

    /// Shows the tab `tab`: its settings are those of every pad of the type again.
    pub fn select_tab(&mut self, tab: PadTab) {
        if self.tab() != tab {
            self.scope = PadScope::EveryPad;
            self.dialog = None;
        }
        self.pad_tab = Some(tab);
    }

    /// The settings of the tab apply to `scope`.
    pub fn select_scope(&mut self, scope: PadScope) {
        if self.scope != scope {
            self.dialog = None;
        }
        self.scope = scope;
    }

    /// The scope in force: a pad that is no longer connected, or not of the tab's type any
    /// more, gives the settings back to every pad of the type.
    pub fn follow_pads(&mut self, hub: &dyn GamepadHub, bindings: &InputBindings) {
        let PadScope::Pad(identity) = &self.scope else {
            return;
        };
        let still_there = self.tab().pad_type().is_some_and(|pad_type| {
            pads_of_type(hub, bindings, pad_type)
                .iter()
                .any(|(candidate, _)| candidate.eq_ignore_ascii_case(identity))
        });
        if !still_there {
            self.select_scope(PadScope::EveryPad);
        }
    }

    /// The device a capture of the tab listens to: the keyboard, this pad, or any pad of the
    /// type. None for a pad type no connected pad has: there is nothing to press.
    #[must_use]
    pub fn capture_device(
        &self,
        hub: &dyn GamepadHub,
        bindings: &InputBindings,
    ) -> Option<CaptureDevice> {
        match (self.tab(), &self.scope) {
            (PadTab::Keyboard, _) => Some(CaptureDevice::Keyboard),
            (PadTab::Type(_), PadScope::Pad(identity)) => {
                Some(CaptureDevice::Pad(identity.clone()))
            }
            (PadTab::Type(pad_type), PadScope::EveryPad) => type_capture(
                hub,
                bindings,
                pad_type,
                CaptureDevice::PadType,
                CaptureDevice::Pads,
            ),
        }
    }

    /// Opens the capture dialog for `target`. Returns whether it opened: not for a pad type no
    /// connected pad has.
    pub fn begin(
        &mut self,
        target: CaptureTarget,
        bindings: &InputBindings,
        hub: &dyn GamepadHub,
    ) -> bool {
        let Some(sources) = capture::sources_of(&target, bindings, hub) else {
            return false;
        };
        self.detection = None;
        self.dialog = Some(CaptureDialog::new(target, sources));
        true
    }

    /// "Change" on the NES button `action` of the tab shown: the dialog opens for it.
    pub fn begin_capture(
        &mut self,
        action: InputAction,
        bindings: &InputBindings,
        hub: &dyn GamepadHub,
    ) -> bool {
        let target = CaptureTarget::Nes {
            tab: self.tab(),
            scope: self.scope.clone(),
            player: self.keyboard_player,
            action,
        };
        self.begin(target, bindings, hub)
    }

    /// The capture dialog while it is up.
    #[must_use]
    pub const fn capture(&self) -> Option<&CaptureDialog> {
        self.dialog.as_ref()
    }

    /// Gives up the capture in progress: nothing changes.
    pub fn cancel_capture(&mut self) {
        self.dialog = None;
    }

    /// One frame of the dialog, `seconds` after the previous one. While it listens: the first
    /// control pressed is bound to its target, unless someone else has it, in which case the
    /// dialog asks ([`Self::keep_and_move`], [`Self::retry_capture`],
    /// [`Self::cancel_capture`]). Escape or the end of the wait changes nothing. `shortcuts`
    /// is the text of `ui.shortcuts`. None without a dialog.
    pub fn update_capture(
        &mut self,
        bindings: &mut InputBindings,
        shortcuts: &mut String,
        pads: &GamepadAssignment,
        seconds: f32,
        inputs: &CaptureInputs<'_>,
    ) -> Option<DialogEvent> {
        let dialog = self.dialog.as_mut()?;
        if matches!(dialog.state(), DialogState::Conflict { .. }) {
            let escape = inputs
                .keyboard
                .is_some_and(|keyboard| keyboard.is_down(Key::Escape.code()));
            if escape {
                self.tail = Some((dialog.sources().clone(), None));
                self.dialog = None;
                return Some(DialogEvent::Cancelled);
            }
            return Some(DialogEvent::Open);
        }
        match dialog.step(seconds, inputs) {
            DeviceStep::Listening => Some(DialogEvent::Open),
            DeviceStep::Cancelled => {
                // Escape gave up: it closes nothing else while it is held.
                self.tail = Some((dialog.sources().clone(), None));
                self.dialog = None;
                Some(DialogEvent::Cancelled)
            }
            DeviceStep::Captured(captured) => {
                self.tail = Some((dialog.sources().clone(), Some(captured.clone())));
                let found = capture::conflicts(&dialog.target, &captured, bindings, pads);
                if found.is_empty() {
                    let target = dialog.target.clone();
                    self.dialog = None;
                    capture::apply(&target, &captured, bindings, shortcuts, pads);
                    Some(DialogEvent::Bound(captured))
                } else {
                    dialog.ask(captured, found);
                    Some(DialogEvent::Asked)
                }
            }
        }
    }

    /// "Keep and move": the control the dialog received is bound to its target and taken from
    /// the others that had it. Returns whether a dialog was asking.
    pub fn keep_and_move(
        &mut self,
        bindings: &mut InputBindings,
        shortcuts: &mut String,
        pads: &GamepadAssignment,
    ) -> bool {
        let Some(dialog) = self.dialog.take() else {
            return false;
        };
        let DialogState::Conflict { captured, found } = dialog.state() else {
            self.dialog = Some(dialog);
            return false;
        };
        capture::keep_and_move(&dialog.target, captured, found, bindings, shortcuts, pads);
        true
    }

    /// "Try again": the dialog listens anew, nothing changed.
    pub fn retry_capture(&mut self) {
        if let Some(dialog) = self.dialog.as_mut() {
            dialog.listen_again();
        }
    }

    /// Whether the window has the devices this frame: the dialog is up, a detection or a
    /// fullscreen screen runs, or the control that ended one of them is still held. The input
    /// layer keeps the game and the shortcuts silent meanwhile
    /// ([`crate::input::DesktopInputSource::hold_for_capture`]).
    pub fn holds_devices(&mut self, inputs: &CaptureInputs<'_>) -> bool {
        if let Some((sources, captured)) = &self.tail {
            let held = match captured {
                Some(captured) => DeviceCapture::new(sources.clone()).still_held(captured, inputs),
                None => inputs
                    .keyboard
                    .is_some_and(|keyboard| keyboard.is_down(Key::Escape.code())),
            };
            if !held {
                self.tail = None;
            }
        }
        if self.leaving && !accessories::leave_asked(inputs.keyboard, inputs.hub) {
            self.leaving = false;
        }
        self.dialog.is_some()
            || self.tail.is_some()
            || self.leaving
            || self.detection.is_some()
            || self.calibration.is_some()
            || self.aim_test.is_some()
            || self.emitter_guide.is_some()
    }

    /// Whether the dialog, or what waits for the control it received to be released, reads the
    /// `RawInput` devices.
    #[must_use]
    pub fn listens_to_raw(&self) -> bool {
        self.dialog
            .as_ref()
            .is_some_and(|dialog| dialog.sources().raw)
            || matches!(self.tail, Some((_, Some(Captured::Raw { .. }))))
    }

    /// The Test button of the device (`kind`, `id`): starts its test, or stops it when it is
    /// the one under test.
    pub fn toggle_test(&mut self, kind: DeviceKind, id: &str) {
        let same = self.is_tested(kind, id);
        self.tested = (!same).then(|| (kind, id.to_owned()));
    }

    /// Whether the device (`kind`, `id`) is under test.
    #[must_use]
    pub fn is_tested(&self, kind: DeviceKind, id: &str) -> bool {
        self.tested
            .as_ref()
            .is_some_and(|(tested, tested_id)| *tested == kind && tested_id == id)
    }

    // -------------------------------------------------------------- accessories

    /// The Zapper whose tab is shown.
    #[must_use]
    pub fn zapper(&self) -> ZapperSlot {
        self.zapper_tab.unwrap_or(ZapperSlot::Main)
    }

    /// Shows the tab of the Zapper `slot`: a detection for the other one stops.
    pub fn select_zapper(&mut self, slot: ZapperSlot) {
        if self.zapper() != slot {
            self.detection = None;
            self.dialog = None;
        }
        self.zapper_tab = Some(slot);
    }

    /// "Detect": the axes of the Zapper `slot` are found from what the player does on `device`,
    /// the aiming pad.
    pub fn begin_detection(&mut self, slot: ZapperSlot, device: &dyn GamepadDevice) {
        self.dialog = None;
        self.detection = Some((slot, AxisDetection::start(device)));
    }

    /// Where the detection for the Zapper `slot` is, none when none runs for it.
    #[must_use]
    pub fn detection(&self, slot: ZapperSlot) -> Option<DetectionStep> {
        self.detection
            .as_ref()
            .filter(|(own, _)| *own == slot)
            .map(|(_, detection)| detection.step())
    }

    /// Gives the detection up.
    pub fn cancel_detection(&mut self) {
        self.detection = None;
    }

    /// One frame of the detection on `device` (the aiming pad, none when it is gone, which
    /// gives the detection up): once both axes are known they are the Zapper's.
    pub fn update_detection(
        &mut self,
        bindings: &mut InputBindings,
        device: Option<&dyn GamepadDevice>,
    ) -> Option<DetectionStep> {
        let (slot, detection) = self.detection.as_mut()?;
        let Some(device) = device else {
            self.detection = None;
            return None;
        };
        let step = detection.update(device);
        if let (DetectionStep::Done, Some(axes)) = (step, detection.axes()) {
            let slot = *slot;
            bindings.edit_zapper(slot, |config| config.axes = axes);
            self.detection = None;
        }
        Some(step)
    }

    /// "Calibrate": the gun `device` of the Zapper `slot` is aimed at the four corners.
    pub fn begin_calibration(&mut self, slot: ZapperSlot, device: &str) {
        self.dialog = None;
        self.detection = None;
        self.calibration = Some(CalibrationFlow::new(slot, device.to_owned()));
    }

    /// As [`Self::begin_calibration`], the four points aimed at standing `margin` of the screen
    /// inside it ([`accessories::inset`]).
    pub fn begin_calibration_within(&mut self, slot: ZapperSlot, device: &str, margin: f32) {
        self.begin_calibration(slot, device);
        if let Some(flow) = &mut self.calibration {
            flow.margin = margin;
        }
    }

    /// One frame of the calibration: what the gun reports (`point`), whether its trigger is
    /// held (`pulled`), and the rectangle of the screen whose corners are aimed at. The
    /// calibration found is kept for the gun and the flow ends. Returns whether it ended.
    pub fn update_calibration(
        &mut self,
        bindings: &mut InputBindings,
        point: Option<[f32; 2]>,
        pulled: bool,
        target: [f32; 4],
    ) -> bool {
        let Some(flow) = self.calibration.as_mut() else {
            return false;
        };
        let Some(calibration) = flow.update(point, pulled, target) else {
            return false;
        };
        let device = flow.device.clone();
        bindings.set_gun_calibration(&device, Some(calibration));
        self.calibration = None;
        true
    }

    /// "Test in full screen" for the Zapper `slot`.
    pub fn begin_aim_test(&mut self, slot: ZapperSlot) {
        self.dialog = None;
        self.detection = None;
        self.aim_test = Some(AimTest::new(slot));
    }

    /// "Where to put the emitters": the marks of `layout` over the whole display.
    pub fn begin_emitter_guide(&mut self, layout: crate::input::zapper_config::IrLayout) {
        self.dialog = None;
        self.detection = None;
        self.emitter_guide = Some(layout);
    }

    /// Leaves the fullscreen screen in progress (the aim test, a calibration): what asked for
    /// it (Escape, View and Menu) does nothing else until released.
    pub fn leave_fullscreen(&mut self) {
        self.aim_test = None;
        self.calibration = None;
        self.emitter_guide = None;
        self.leaving = true;
    }

    /// Whether a fullscreen screen is up instead of the window.
    #[must_use]
    pub const fn fullscreen(&self) -> bool {
        self.aim_test.is_some() || self.calibration.is_some() || self.emitter_guide.is_some()
    }
}

/// The controls pressed now on the pad `identity`, by name.
#[must_use]
pub fn pressed_on_pad(hub: &dyn GamepadHub, identity: &str) -> Vec<String> {
    let mut controls: Vec<PhysicalControl> = Vec::new();
    for device in hub.devices() {
        if device.identity().eq_ignore_ascii_case(identity) {
            device.collect_active_controls(&mut controls);
            break;
        }
    }
    controls.into_iter().map(labels::of).collect()
}

/// The keys held now, by name.
#[must_use]
pub fn pressed_on_keyboard(keyboard: &dyn zax_platform::input::KeyboardDevice) -> Vec<String> {
    let mut keys: Vec<i32> = Vec::new();
    keyboard.collect_held_keys(&mut keys);
    keys.sort_unstable();
    keys.into_iter()
        .map(|key| labels::of(PhysicalControl::key(key)))
        .collect()
}
