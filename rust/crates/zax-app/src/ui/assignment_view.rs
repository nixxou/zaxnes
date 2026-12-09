//! The "Visualiser" window as data (owner request, 2026-12-09): for each device, what each of
//! its controls does, layer by layer, as the game in play computes it (or as the global
//! bindings stand outside a game). The pad layer is "Hotkey + control", the keyboard's are the
//! modifiers of the menu shortcuts: the window prints them the way a laptop keyboard prints its
//! Fn functions. Nothing here draws.

use zax_platform::input::{PadType, PhysicalControl};

use super::controls::capture::zapper_action_name;
use super::controls::nes_button_name;
use super::controls::shortcuts::{Column, GameAccessories};
use super::shortcut_table::{self, PadColumn, ShortcutTable};
use super::strings;
use crate::input::hotkey::{self, HotkeyButton};
use crate::input::input_action::{self, InputAction, PLAYER_COUNT};
use crate::input::zapper_config::{
    AimMode, ButtonBox, PadRef, TriggerBinding, TriggerControl, TriggerDevice, ZapperAction,
    ZapperConfig, ZapperSlot, BUTTON_BOXES, MOUSE_LEFT, MOUSE_MIDDLE, MOUSE_RIGHT,
};
use crate::input::{pachinko, paddle, InputBindings};

fn text(key: &str) -> String {
    strings::get(key)
}

fn text_with(key: &str, args: &[&str]) -> String {
    strings::format(&strings::get(key), args)
}

/// Where a line comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Origin {
    /// The game in play: an accessory took the control, or moved its shortcut.
    Game,
    /// The global bindings.
    Global,
    /// Only in other games (an accessory this game does not have).
    Elsewhere,
}

/// One thing a control does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    /// The layer: none for the control alone, else what is held with it ("Guide", "Ctrl+").
    pub layer: Option<String>,
    /// What it does.
    pub text: String,
    /// Where it comes from.
    pub origin: Origin,
}

/// One control of a device and what it does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ControlLines {
    /// The control (alone): a key, a pad control, or a mouse "control" ([`mouse_control`]).
    pub control: PhysicalControl,
    /// What it does, the control alone first.
    pub lines: Vec<Line>,
}

/// Every assigned control of one device.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DeviceLines {
    /// The controls, in the order they were found.
    pub controls: Vec<ControlLines>,
}

impl DeviceLines {
    fn add(&mut self, control: PhysicalControl, line: Line) {
        let control = control.plain();
        if !control.is_bound() {
            return;
        }
        let index = if let Some(index) = self.controls.iter().position(|c| c.control == control) {
            index
        } else {
            self.controls.push(ControlLines {
                control,
                lines: Vec::new(),
            });
            self.controls.len() - 1
        };
        let lines = &mut self.controls[index].lines;
        if !lines.contains(&line) {
            lines.push(line);
        }
    }

    /// What `control` (alone) does, if anything.
    #[must_use]
    pub fn of(&self, control: PhysicalControl) -> Option<&ControlLines> {
        let control = control.plain();
        self.controls.iter().find(|entry| entry.control == control)
    }

    /// Puts each control's lines in order: alone before the layers, this game's first.
    fn sort(&mut self) {
        for entry in &mut self.controls {
            entry
                .lines
                .sort_by_key(|line| (line.layer.is_some(), line.origin));
        }
    }
}

/// What the game in play holds, as far as the controls go.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)] // independent facts of the game
pub struct GameContext {
    /// Whether a game is in play: outside one, the lines of every accessory are "elsewhere".
    pub in_game: bool,
    /// Which ports hold a Zapper.
    pub zapper_ports: [bool; 2],
    /// Microphone, pachinko, paddle.
    pub accessories: GameAccessories,
    /// Whether the game takes the Konami Hyper Shot (and the player plugs it).
    pub konami_hyper_shot: bool,
    /// The box of buttons of the game.
    pub button_box: Option<ButtonBox>,
    /// Whether the game has a mat (Power Pad, Family Trainer).
    pub mat: bool,
    /// Whether the game has the Super NES mouse.
    pub snes_mouse: bool,
}

/// A device a trigger of an accessory belongs to.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Owner {
    Keyboard,
    Mouse,
    PlayerPad(usize),
    Pad(String),
}

/// The "control" of mouse button `button` (left, right, middle) in a [`DeviceLines`].
#[must_use]
pub fn mouse_control(button: u8) -> PhysicalControl {
    PhysicalControl::button(i32::from(button))
}

/// The "control" of the mouse's motion in a [`DeviceLines`].
#[must_use]
pub fn mouse_motion() -> PhysicalControl {
    PhysicalControl::axis_positive(0)
}

/// The mouse buttons the window draws.
pub const MOUSE_BUTTONS: [u8; 3] = [MOUSE_LEFT, MOUSE_MIDDLE, MOUSE_RIGHT];

/// The accessories of the game in play, with the actions to show of each.
fn active_slots(
    bindings: &InputBindings,
    game: &GameContext,
) -> Vec<(ZapperSlot, Vec<ZapperAction>)> {
    let mut slots = Vec::new();
    let gun = vec![ZapperAction::Trigger, ZapperAction::Offscreen];
    for port in 0..2 {
        if game.zapper_ports[port] {
            slots.push((ZapperSlot::of_port(port, game.zapper_ports), gun.clone()));
        }
    }
    if game.accessories.paddle {
        slots.push((ZapperSlot::Paddle, vec![ZapperAction::Trigger]));
    }
    if game.snes_mouse {
        slots.push((ZapperSlot::Mouse, gun.clone()));
    }
    if game.mat {
        slots.push((ZapperSlot::Mat, (0..12).map(ZapperAction::Mat).collect()));
    }
    if game.konami_hyper_shot && bindings.konami_hyper_shot() {
        let runner = crate::input::zapper_config::RunnerButton::ALL
            .into_iter()
            .map(ZapperAction::Runner)
            .collect();
        slots.push((ZapperSlot::KonamiHyperShot, runner));
    }
    if let Some(device) = game.button_box {
        let start = BUTTON_BOXES
            .iter()
            .find(|(entry, _)| *entry == device)
            .map_or(0, |(_, start)| *start);
        let places = (start..start + device.buttons())
            .map(ZapperAction::Box)
            .collect();
        slots.push((ZapperSlot::ButtonBoxes, places));
    }
    slots
}

fn owner_of(trigger: &TriggerBinding, config: &ZapperConfig) -> Owner {
    match &trigger.device {
        TriggerDevice::Keyboard => Owner::Keyboard,
        TriggerDevice::Raw(_) | TriggerDevice::SystemMouse => Owner::Mouse,
        TriggerDevice::PlayerPad(player) => Owner::PlayerPad(*player),
        TriggerDevice::Pad(identity) => Owner::Pad(identity.clone()),
        TriggerDevice::AimDevice => match config.mode {
            AimMode::System | AimMode::Raw => Owner::Mouse,
            AimMode::StickAbsolute | AimMode::StickRelative | AimMode::WiiRemote => {
                match &config.pad {
                    PadRef::Player(player) => Owner::PlayerPad(*player),
                    PadRef::Pad(identity) => Owner::Pad(identity.clone()),
                }
            }
        },
    }
}

/// The name of the accessory of `slot`, for the start of its lines.
fn slot_name(slot: ZapperSlot) -> String {
    text(&format!("assign.slot.{}", slot.key()))
}

/// Where an accessory's button is on its device.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Spot {
    /// A control of the device.
    Control(TriggerControl),
    /// Whatever plays this NES button on the player's pad (a Konami Hyper Shot button left to
    /// nothing).
    NesButton(InputAction),
}

/// Every trigger of the accessories of the game in play: its device, its control, its line.
fn accessory_triggers(bindings: &InputBindings, game: &GameContext) -> Vec<(Owner, Spot, String)> {
    let mut found = Vec::new();
    for (slot, actions) in active_slots(bindings, game) {
        let config = bindings.zapper(slot);
        let all = config.actions();
        for action in actions {
            let name = format!("{} : {}", slot_name(slot), zapper_action_name(action));
            let triggers = all.of(action);
            if triggers.is_empty() {
                // A Konami Hyper Shot button left to nothing takes its player's NES button.
                if let ZapperAction::Runner(button) = action {
                    let (player, nes) = button.default_button();
                    found.push((Owner::PlayerPad(player), Spot::NesButton(nes), name));
                }
                continue;
            }
            for trigger in triggers {
                found.push((
                    owner_of(trigger, config),
                    Spot::Control(trigger.control),
                    name.clone(),
                ));
            }
        }
    }
    found
}

/// A line of an accessory: this game's when it has the accessory, else only in the games that
/// have it.
const fn origin_now(active: bool) -> Origin {
    if active {
        Origin::Game
    } else {
        Origin::Elsewhere
    }
}

/// The name of an action of the bindings that is not a shortcut: the NES buttons of player
/// `player` (or of whoever plays the device), the microphone.
fn nes_text(action: InputAction, player: Option<usize>) -> String {
    let names: Vec<String> = input_action::ALL
        .iter()
        .filter(|single| action.contains(**single))
        .map(|single| nes_button_name(*single))
        .collect();
    let buttons = names.join(" + ");
    match player {
        Some(player) => text_with("assign.nes_player", &[&(player + 1).to_string(), &buttons]),
        None => text_with("assign.nes", &[&buttons]),
    }
}

/// What the keyboard does: player one's shortcuts and the menu's (with their modifiers), each
/// player's NES buttons, the accessories' keys.
#[must_use]
pub fn keyboard(bindings: &InputBindings, game: &GameContext) -> DeviceLines {
    let mut lines = DeviceLines::default();
    let table = shortcut_table::table(bindings, None);
    for row in &table.rows {
        for binding in &row.keyboard {
            if let Some((key, modifiers)) = binding.chord {
                let layer = super::menu_shortcuts::chord_text((key, modifiers));
                let layer = layer
                    .strip_suffix(key.name())
                    .unwrap_or_default()
                    .to_owned();
                lines.add(
                    PhysicalControl::key(key as i32),
                    Line {
                        layer: (!layer.is_empty()).then_some(layer),
                        text: row.name.clone(),
                        origin: Origin::Global,
                    },
                );
            } else if let Some(control) = binding.control {
                lines.add(
                    control,
                    Line {
                        layer: None,
                        text: row.name.clone(),
                        origin: Origin::Global,
                    },
                );
            }
        }
    }
    for player in 0..PLAYER_COUNT {
        for (target, control) in bindings.keyboard(player).bindings() {
            if !control.is_keyboard() || hotkey::is_shortcut(target) {
                continue;
            }
            let action = target.action();
            if action.is_empty() {
                continue;
            }
            let line = if action == InputAction::MICROPHONE {
                Line {
                    layer: None,
                    text: text("assign.microphone"),
                    origin: origin_now(game.accessories.microphone),
                }
            } else {
                Line {
                    layer: None,
                    text: nes_text(action, Some(player)),
                    origin: Origin::Global,
                }
            };
            lines.add(*control, line);
        }
    }
    for (owner, control, name) in accessory_triggers(bindings, game) {
        if let (Owner::Keyboard, Spot::Control(TriggerControl::Physical(control))) =
            (owner, control)
        {
            lines.add(
                control,
                Line {
                    layer: None,
                    text: name,
                    origin: Origin::Game,
                },
            );
        }
    }
    lines.sort();
    lines
}

/// One pad the window shows: a connected pad, or a pad type with no pad connected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PadView {
    /// Its type and, for a connected pad, its identity.
    pub column: Column,
    /// The player it plays, if any.
    pub player: Option<usize>,
}

/// The table of the shortcuts as `pad` has them in the game in play.
#[must_use]
pub fn pad_table(bindings: &InputBindings, pad: &PadView, game: &GameContext) -> ShortcutTable {
    shortcut_table::table(
        bindings,
        Some(&PadColumn {
            pad_type: pad.column.pad_type,
            identity: pad.column.identity.as_deref(),
            player: pad.player,
            zapper_ports: game.zapper_ports,
            microphone: game.accessories.microphone,
            pachinko: game.accessories.pachinko,
            paddle: game.accessories.paddle,
        }),
    )
}

/// The name of the layer button of the pads.
#[must_use]
pub fn hotkey_name(button: HotkeyButton) -> String {
    shortcut_table::hotkey_label(button)
}

/// What the pad `pad` does: its shortcuts (alone or with the Hotkey, the moves of the game
/// included), its NES buttons, and what the accessories of the game take on it.
#[must_use]
pub fn pad(bindings: &InputBindings, pad: &PadView, game: &GameContext) -> DeviceLines {
    let mut lines = DeviceLines::default();
    let table = pad_table(bindings, pad, game);
    let hotkey = hotkey_name(table.hotkey);
    if let Some(control) = table.hotkey.control() {
        lines.add(
            control,
            Line {
                layer: None,
                text: text_with("assign.layer_button", &[&hotkey]),
                origin: Origin::Global,
            },
        );
    }
    for row in &table.rows {
        for binding in &row.pad {
            lines.add(
                binding.control,
                Line {
                    layer: binding.needs_hotkey().then(|| hotkey.clone()),
                    text: row.name.clone(),
                    origin: if binding.moved {
                        Origin::Game
                    } else {
                        Origin::Global
                    },
                },
            );
        }
    }
    let set = pad
        .column
        .identity
        .as_deref()
        .and_then(|identity| bindings.find_gamepad(identity))
        .unwrap_or_else(|| bindings.type_set(pad.column.pad_type));
    for (target, control) in set.bindings() {
        if !control.is_gamepad() || hotkey::is_shortcut(target) {
            continue;
        }
        let action = target.action();
        if action.is_empty() {
            continue;
        }
        let layer = control.hotkey.then(|| hotkey.clone());
        let line = if action == InputAction::MICROPHONE {
            Line {
                layer,
                text: text("assign.microphone"),
                origin: origin_now(game.accessories.microphone),
            }
        } else {
            Line {
                layer,
                text: nes_text(action, pad.player),
                origin: Origin::Global,
            }
        };
        lines.add(*control, line);
    }
    add_pad_accessories(&mut lines, bindings, pad, game, set);
    lines.sort();
    lines
}

fn add_pad_accessories(
    lines: &mut DeviceLines,
    bindings: &InputBindings,
    pad: &PadView,
    game: &GameContext,
    set: &crate::input::BindingSet,
) {
    let identity = pad.column.identity.as_deref().unwrap_or_default();
    // What the Zappers' sticks aim with.
    for control in bindings.zapper_pad_controls(identity, pad.player, game.zapper_ports) {
        if control.kind == zax_platform::input::PhysicalControlKind::Axis {
            lines.add(
                control,
                Line {
                    layer: None,
                    text: text("assign.zapper_aim"),
                    origin: Origin::Game,
                },
            );
        }
    }
    // The paddle's knob and the pachinko lever, on player one's triggers.
    let first = pad.player.or(Some(0));
    let knob = paddle::taken_controls(bindings.paddle(), first);
    for (control, key) in knob
        .iter()
        .zip(["assign.paddle_left", "assign.paddle_right"])
    {
        lines.add(
            *control,
            Line {
                layer: None,
                text: text(key),
                origin: origin_now(game.accessories.paddle),
            },
        );
    }
    for control in pachinko::taken_controls(bindings.pachinko(), first) {
        lines.add(
            control,
            Line {
                layer: None,
                text: text("assign.pachinko"),
                origin: origin_now(game.accessories.pachinko),
            },
        );
    }
    for (owner, control, name) in accessory_triggers(bindings, game) {
        let mine = match &owner {
            Owner::PlayerPad(player) => pad.player == Some(*player),
            Owner::Pad(owner) => owner.eq_ignore_ascii_case(identity),
            Owner::Keyboard | Owner::Mouse => false,
        };
        if !mine {
            continue;
        }
        let control = match control {
            Spot::NesButton(action) => set.get_action(action),
            Spot::Control(TriggerControl::Physical(control)) => control,
            Spot::Control(TriggerControl::Mouse(_)) => continue,
        };
        lines.add(
            control,
            Line {
                layer: None,
                text: name,
                origin: Origin::Game,
            },
        );
    }
}

/// What the mice do: the accessories' buttons and what their motion moves.
#[must_use]
pub fn mouse(bindings: &InputBindings, game: &GameContext) -> DeviceLines {
    let mut lines = DeviceLines::default();
    for (owner, control, name) in accessory_triggers(bindings, game) {
        if let (Owner::Mouse, Spot::Control(TriggerControl::Mouse(button))) = (owner, control) {
            lines.add(
                mouse_control(button),
                Line {
                    layer: None,
                    text: name,
                    origin: Origin::Game,
                },
            );
        }
    }
    let mut motion = |key: &str, active: bool| {
        lines.add(
            mouse_motion(),
            Line {
                layer: None,
                text: text(key),
                origin: origin_now(active),
            },
        );
    };
    for port in 0..2 {
        if game.zapper_ports[port] {
            let config = bindings.zapper_of_port(port, game.zapper_ports);
            if matches!(config.mode, AimMode::System | AimMode::Raw) {
                motion("assign.motion.zapper", true);
            }
        }
    }
    if bindings.paddle().source == paddle::KnobSource::Raw {
        motion("assign.motion.paddle", game.accessories.paddle);
    }
    if game.snes_mouse || !game.in_game {
        motion("assign.motion.snes_mouse", game.snes_mouse);
    }
    if bindings.tablet() {
        motion("assign.motion.tablet", false);
    }
    lines.sort();
    lines
}

/// The tab title of a pad type with no pad connected.
#[must_use]
pub fn pad_type_tab(pad_type: PadType) -> String {
    super::controls::pad_type_name(pad_type)
}
