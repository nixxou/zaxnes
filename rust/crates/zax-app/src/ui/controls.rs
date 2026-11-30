//! The Controls window as data (lot CONTROLLER, P5): its sections, what each one shows of the
//! bindings, the players, the ports of the game in play and the devices, and the edits its
//! buttons make. Nothing here draws: `zax_ui/controls.rs` does, from these views.
//!
//! One window holds everything that is a control (owner, 2026-11-30): this game's ports, the
//! players and their pads, the keys of each pad type, the accessories and the shortcuts.

use zax_platform::input::raw_mouse::{RawMouseInfo, BUTTON_LEFT, BUTTON_MIDDLE, BUTTON_RIGHT};
use zax_platform::input::{labels, GamepadDevice, GamepadHub, PadType, PhysicalControl};

use super::strings;
use crate::emulation::game_ports::{
    ConsoleKind, GamePorts, PortDevice, PortNote, PortPlan, PortSource,
};
use crate::input::control_capture::{self, CaptureDevice, CaptureStep, ControlCapture};
use crate::input::gamepad_assignment::GamepadAssignment;
use crate::input::input_action::{InputAction, PLAYER_COUNT};
use crate::input::pad_model::{FaceLayout, PlayerSource};
use crate::input::zapper_aim::AimDevice;
use crate::input::zapper_config::{AimMode, PadRef, TriggerDevice, ZapperConfig};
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
}

impl ControlsSection {
    /// Every section, in the order of the navigation.
    pub const ALL: [Self; 6] = [
        Self::Overview,
        Self::Game,
        Self::Players,
        Self::Pads,
        Self::Accessories,
        Self::Shortcuts,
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
    pub const ALL: [Self; 7] = [
        Self::Type(PadType::Xbox),
        Self::Type(PadType::Nintendo),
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

/// The eight NES buttons, in the order of the table.
pub const NES_BUTTONS: [InputAction; 8] = [
    InputAction::UP,
    InputAction::DOWN,
    InputAction::LEFT,
    InputAction::RIGHT,
    InputAction::A,
    InputAction::B,
    InputAction::SELECT,
    InputAction::START,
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

/// The connected pads of `pad_type`: identity and name, for the "settings for" choice.
#[must_use]
pub fn pads_of_type(hub: &dyn GamepadHub, pad_type: PadType) -> Vec<(String, String)> {
    let mut pads: Vec<(String, String)> = Vec::new();
    for device in hub.devices() {
        if device.pad_type() == pad_type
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

// ------------------------------------------------------------------ this game

/// The name of a port device.
#[must_use]
pub fn device_name(device: PortDevice) -> String {
    text(match device {
        PortDevice::Controller => "controls.device.controller",
        PortDevice::Zapper => "controls.device.zapper",
        PortDevice::Nothing => "controls.device.nothing",
    })
}

/// The devices a port can hold, in the order of the combo.
pub const PORT_DEVICES: [PortDevice; 3] = [
    PortDevice::Controller,
    PortDevice::Zapper,
    PortDevice::Nothing,
];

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
            };
            (who, ControlsSection::Accessories)
        }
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

/// The priority list as the window shows it: the types an Auto player takes its pad from,
/// strongest first.
#[must_use]
pub fn priority(bindings: &InputBindings) -> Vec<PadType> {
    bindings.auto_priority().to_vec()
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

/// Moves the type at `index` of the priority list one place up (`up`) or down. Nothing at the
/// ends of the list.
pub fn move_priority(bindings: &mut InputBindings, index: usize, up: bool) {
    let mut list = priority(bindings);
    let other = if up {
        index.checked_sub(1)
    } else {
        index.checked_add(1)
    };
    let Some(other) = other.filter(|other| *other < list.len() && index < list.len()) else {
        return;
    };
    list.swap(index, other);
    bindings.set_auto_priority(Some(&list));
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
            type_name: pad_type_name(device.pad_type()),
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
            name: device.name.clone(),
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
        (AimMode::StickAbsolute | AimMode::StickRelative, DeviceKind::Pad) => {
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

/// The capture of a NES button's control in progress.
#[derive(Debug, Clone, PartialEq)]
pub struct NesCapture {
    /// The NES button being bound.
    pub action: InputAction,
    /// The tab, the scope and the keyboard player it is bound in.
    pub tab: PadTab,
    /// See `tab`.
    pub scope: PadScope,
    /// See `tab`.
    pub player: usize,
    capture: ControlCapture,
}

impl NesCapture {
    /// The whole seconds left before the capture gives up, rounded up.
    #[must_use]
    pub fn seconds_left(&self) -> u32 {
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // 0 to 5 seconds
        let seconds = self.capture.seconds_left().max(0.0).ceil() as u32;
        seconds
    }
}

/// What the window remembers from one frame to the next.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ControlsModel {
    /// The section shown.
    pub section: ControlsSection,
    /// The tab of the "pad keys" section.
    pub pad_tab: Option<PadTab>,
    /// What the settings of that tab apply to.
    pub scope: PadScope,
    /// Whose keyboard set the keyboard tab edits, 0 or 1.
    pub keyboard_player: usize,
    /// The device under test in the device table: its kind and what tells it apart.
    pub tested: Option<(DeviceKind, String)>,
    capture: Option<NesCapture>,
    /// The control that ended the last capture, while it is still held: it must not act as a
    /// shortcut or in the game before it is released.
    tail: Option<(CaptureDevice, PhysicalControl)>,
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
    }

    /// Shows `section`. A capture or a device test of the section left stops.
    pub fn go_to(&mut self, section: ControlsSection) {
        if self.section != section {
            self.capture = None;
            self.tested = None;
        }
        self.section = section;
    }

    /// The window closed: nothing listens any more.
    pub fn close(&mut self) {
        self.capture = None;
        self.tested = None;
        self.tail = None;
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
            self.capture = None;
        }
        self.pad_tab = Some(tab);
    }

    /// The settings of the tab apply to `scope`.
    pub fn select_scope(&mut self, scope: PadScope) {
        if self.scope != scope {
            self.capture = None;
        }
        self.scope = scope;
    }

    /// The scope in force: a pad that is no longer connected, or not of the tab's type any
    /// more, gives the settings back to every pad of the type.
    pub fn follow_pads(&mut self, hub: &dyn GamepadHub) {
        let PadScope::Pad(identity) = &self.scope else {
            return;
        };
        let still_there = self.tab().pad_type().is_some_and(|pad_type| {
            pads_of_type(hub, pad_type)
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
    pub fn capture_device(&self, hub: &dyn GamepadHub) -> Option<CaptureDevice> {
        match (self.tab(), &self.scope) {
            (PadTab::Keyboard, _) => Some(CaptureDevice::Keyboard),
            (PadTab::Type(_), PadScope::Pad(identity)) => {
                Some(CaptureDevice::Pad(identity.clone()))
            }
            (PadTab::Type(pad_type), PadScope::EveryPad) => (!pads_of_type(hub, pad_type)
                .is_empty())
            .then_some(CaptureDevice::PadType(pad_type)),
        }
    }

    /// "Change" on the NES button `action`: the next control of the tab's device is its new
    /// one. Returns whether a capture started.
    pub fn begin_capture(&mut self, action: InputAction, hub: &dyn GamepadHub) -> bool {
        let Some(device) = self.capture_device(hub) else {
            return false;
        };
        self.capture = Some(NesCapture {
            action,
            tab: self.tab(),
            scope: self.scope.clone(),
            player: self.keyboard_player,
            capture: ControlCapture::new(device),
        });
        true
    }

    /// The capture in progress.
    #[must_use]
    pub const fn capture(&self) -> Option<&NesCapture> {
        self.capture.as_ref()
    }

    /// Gives up the capture in progress.
    pub fn cancel_capture(&mut self) {
        self.capture = None;
    }

    /// One frame of the capture in progress, `seconds` after the previous one: the control
    /// pressed is bound where the capture started, Escape or the end of the wait changes
    /// nothing. Returns the step, [`CaptureStep::Cancelled`] included, or none without a
    /// capture.
    pub fn update_capture(
        &mut self,
        bindings: &mut InputBindings,
        seconds: f32,
        keyboard: Option<&dyn zax_platform::input::KeyboardDevice>,
        hub: &dyn GamepadHub,
    ) -> Option<CaptureStep> {
        let pending = self.capture.as_mut()?;
        let step = pending.capture.update(seconds, keyboard, hub);
        match step {
            CaptureStep::Listening => {}
            CaptureStep::Cancelled => {
                self.capture = None;
                // Escape gave up: it closes nothing else while it is held.
                let escape = PhysicalControl::key(zax_platform::input::Key::Escape.code());
                self.tail = Some((CaptureDevice::Keyboard, escape));
            }
            CaptureStep::Captured(control) => {
                let done = self.capture.take()?;
                self.tail = Some((done.capture.device().clone(), control));
                bind_nes_button(
                    bindings,
                    done.tab,
                    &done.scope,
                    done.player,
                    done.action,
                    control,
                );
            }
        }
        Some(step)
    }

    /// Whether the window has the devices this frame: a capture listens, or the control that
    /// ended one is still held. The input layer keeps the game and the shortcuts silent
    /// meanwhile ([`crate::input::DesktopInputSource::hold_for_capture`]).
    pub fn holds_devices(
        &mut self,
        keyboard: Option<&dyn zax_platform::input::KeyboardDevice>,
        hub: &dyn GamepadHub,
    ) -> bool {
        if let Some((device, control)) = &self.tail {
            if !control_capture::held_controls(device, keyboard, hub).contains(control) {
                self.tail = None;
            }
        }
        self.capture.is_some() || self.tail.is_some()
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
