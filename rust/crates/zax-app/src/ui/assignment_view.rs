//! The "Visualiser" window as data (owner request, 2026-12-09): for each real device, what each
//! of its controls does **now**: as the global bindings stand outside a game, as the game in
//! play computes them in one (its accessories take controls, its moved shortcuts go to Hotkey
//! and control). Nothing of another game is shown. The pad layer is "Hotkey + control", the
//! keyboard's are the modifiers of the menu shortcuts: the window prints them the way a laptop
//! keyboard prints its Fn functions. Nothing here draws.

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
use crate::input::{pachinko, InputBindings};

fn text(key: &str) -> String {
    strings::get(key)
}

fn text_with(key: &str, args: &[&str]) -> String {
    strings::format(&strings::get(key), args)
}

/// Where a line comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Origin {
    /// The game in play: an accessory of it took the control, or moved its shortcut.
    Game,
    /// The global bindings.
    Global,
}

/// Which key of a modifier a layer needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Side {
    /// Either one.
    Any,
    /// The left one only.
    Left,
    /// The right one only.
    Right,
}

impl Side {
    /// Whether a modifier held on `held` (a precise side) answers to this.
    const fn accepts(self, held: Self) -> bool {
        matches!(
            (self, held),
            (Self::Any, _) | (Self::Left, Self::Left) | (Self::Right, Self::Right)
        )
    }
}

/// What is held with a control: the keyboard's modifiers, or the pad's Hotkey button. None of
/// them is the control alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Modifiers {
    /// The pad's Hotkey button (Guide by default).
    pub hotkey: bool,
    /// Control.
    pub control: Option<Side>,
    /// Shift.
    pub shift: Option<Side>,
    /// Alt.
    pub alt: Option<Side>,
}

impl Modifiers {
    /// The pad's Hotkey layer.
    pub const HOTKEY: Self = Self {
        hotkey: true,
        control: None,
        shift: None,
        alt: None,
    };

    /// Whether this is the control alone.
    #[must_use]
    pub const fn is_base(self) -> bool {
        !self.hotkey && self.control.is_none() && self.shift.is_none() && self.alt.is_none()
    }

    /// How many keyboard modifiers it needs.
    #[must_use]
    pub fn count(self) -> usize {
        [self.control, self.shift, self.alt]
            .iter()
            .filter(|side| side.is_some())
            .count()
    }

    /// Whether the keyboard modifiers held, `held` (each on a precise side), are exactly this
    /// layer's.
    #[must_use]
    pub fn accepts(self, held: Self) -> bool {
        let one = |wanted: Option<Side>, held: Option<Side>| match (wanted, held) {
            (None, None) => true,
            (Some(wanted), Some(held)) => wanted.accepts(held),
            _ => false,
        };
        !self.hotkey
            && one(self.control, held.control)
            && one(self.shift, held.shift)
            && one(self.alt, held.alt)
    }

    /// How the layer is spelled: "Ctrl D", "Ctrl+Maj", the Hotkey button's name `hotkey`.
    #[must_use]
    pub fn label(self, hotkey: &str) -> String {
        if self.hotkey {
            return hotkey.to_owned();
        }
        let side = |name: &str, side: Option<Side>| {
            side.map(|side| match side {
                Side::Any => name.to_owned(),
                Side::Left => text_with("assign.mod.left", &[name]),
                Side::Right => text_with("assign.mod.right", &[name]),
            })
        };
        [
            side(&text("assign.mod.control"), self.control),
            side(&text("assign.mod.shift"), self.shift),
            side(&text("assign.mod.alt"), self.alt),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join("+")
    }
}

/// Where a line is set: the section of the Controls window, and the place in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Source {
    /// A row of the shortcuts, by its identity, and for a pad's line the pad column it is set
    /// in: one pad when the shortcut is an exception of that pad, its type otherwise.
    Shortcut {
        /// The row.
        row: String,
        /// The column of the pads; none for the keyboard.
        column: Option<Column>,
    },
    /// The pads' Hotkey button, chosen at the top of the shortcuts.
    HotkeyButton,
    /// A NES button of the keyboard set of `player`.
    Keyboard {
        /// The player whose set it is.
        player: usize,
        /// The NES button.
        action: InputAction,
    },
    /// A NES button of a pad type's set, or of one pad's exceptions.
    Pad {
        /// The type.
        pad_type: PadType,
        /// The pad whose exception it is; none for the type's set.
        exception: Option<String>,
        /// The NES button.
        action: InputAction,
    },
    /// An accessory's page.
    Accessory(ZapperSlot),
    /// The Famicom microphone's page, and for a pad's line the pad column its control is set
    /// in (as for [`Source::Shortcut`]).
    Microphone {
        /// The column of the pads; none for the keyboard.
        column: Option<Column>,
    },
}

/// One thing a control does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    /// What is held with the control: nothing for the control alone.
    pub layer: Modifiers,
    /// What it does.
    pub text: String,
    /// Where it comes from.
    pub origin: Origin,
    /// Where it is set.
    pub source: Source,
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

    /// Whether nothing is assigned on the device.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.controls.is_empty()
    }

    /// Puts each control's lines in order: alone before the layers, this game's first.
    fn sort(&mut self) {
        for entry in &mut self.controls {
            entry.lines.sort_by_key(|line| (line.layer, line.origin));
        }
    }
}

/// What the game in play holds, as far as the controls go: nothing outside a game.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)] // independent facts of the game
pub struct GameContext {
    /// Whether a game is in play.
    pub in_game: bool,
    /// Which ports hold a Zapper.
    pub zapper_ports: [bool; 2],
    /// Microphone, pachinko, paddle.
    pub accessories: GameAccessories,
    /// Whether the game takes the Konami Hyper Shot.
    pub konami_hyper_shot: bool,
    /// The box of buttons of the game.
    pub button_box: Option<ButtonBox>,
    /// Whether the game has a mat (Power Pad, Family Trainer).
    pub mat: bool,
    /// Whether the game has the Super NES mouse.
    pub snes_mouse: bool,
    /// Whether the game has the Oeka Kids tablet (its pen is the pointer).
    pub tablet: bool,
    /// Whether the keyboard's NES buttons reach player one: no pad plays player one, or the
    /// keyboard plays beside the pad.
    pub keyboard_plays_player_one: bool,
    /// Whether the game is a VS. System one, whose coins and service the shortcuts drive.
    pub vs_cabinet: bool,
    /// Whether the game has a disk drive (FDS), whose sides the shortcuts change.
    pub disk_drive: bool,
    /// Whether the game takes the Bandai Hyper Shot (the Zapper's own buttons count).
    pub hyper_shot: bool,
}

/// Whether the shortcut `row` acts in the game in play: the VS. System's coins and service in a
/// VS. System game only, the disk's commands with a disk drive only.
fn row_applies(row: &shortcut_table::ShortcutRow, game: &GameContext) -> bool {
    use super::menu_shortcuts::ShortcutCommand;
    use crate::emulation::commands::Command;
    if row.group == shortcut_table::ShortcutGroup::VsCabinet && !game.vs_cabinet {
        return false;
    }
    match row.menu.map(|action| action.command) {
        Some(ShortcutCommand::Host(
            Command::SwitchDiskSide | Command::InsertNextDisk | Command::EjectDisk,
        )) => game.disk_drive,
        Some(ShortcutCommand::Host(
            Command::InsertCoin1 | Command::InsertCoin2 | Command::VsService,
        )) => game.vs_cabinet,
        _ => true,
    }
}

/// A device a trigger of an accessory belongs to.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Owner {
    Keyboard,
    /// The system pointer.
    SystemMouse,
    /// One `RawInput` device by its path, every one together for an empty path.
    Raw(String),
    PlayerPad(usize),
    Pad(String),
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
    if !game.in_game {
        return slots;
    }
    let gun = vec![ZapperAction::Trigger, ZapperAction::Offscreen];
    for port in 0..2 {
        if game.zapper_ports[port] {
            let mut actions = gun.clone();
            // The Bandai Hyper Shot's own buttons, in the game made for it.
            if game.hyper_shot {
                actions.extend(
                    crate::input::zapper_config::GunButton::ALL
                        .into_iter()
                        .map(ZapperAction::Button),
                );
            }
            slots.push((ZapperSlot::of_port(port, game.zapper_ports), actions));
        }
    }
    // The paddle's button and the pachinko's full pull are read apart
    // ([`paddle_and_pachinko`]): their own rules.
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
        TriggerDevice::SystemMouse => Owner::SystemMouse,
        TriggerDevice::Raw(id) => Owner::Raw(id.clone()),
        TriggerDevice::PlayerPad(player) => Owner::PlayerPad(*player),
        TriggerDevice::Pad(identity) => Owner::Pad(identity.clone()),
        TriggerDevice::AimDevice => match config.mode {
            AimMode::System => Owner::SystemMouse,
            AimMode::Raw => Owner::Raw(config.raw_device.clone()),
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

/// Every trigger of the accessories of the game in play: its device, its control, its line.
/// One trigger of an accessory of the game: its device, where it is on it, its line, and the
/// accessory.
type Trigger = (Owner, Spot, String, ZapperSlot);

fn accessory_triggers(bindings: &InputBindings, game: &GameContext) -> Vec<Trigger> {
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
                    found.push((Owner::PlayerPad(player), Spot::NesButton(nes), name, slot));
                }
                continue;
            }
            for trigger in triggers {
                found.push((
                    owner_of(trigger, config),
                    Spot::Control(trigger.control),
                    name.clone(),
                    slot,
                ));
            }
        }
    }
    found
}

/// The name of an action of the bindings that is not a shortcut: the NES buttons of player
/// `player`.
fn nes_text(action: InputAction, player: usize) -> String {
    let names: Vec<String> = input_action::ALL
        .iter()
        .filter(|single| action.contains(**single))
        .map(|single| nes_button_name(*single))
        .collect();
    text_with(
        "assign.nes_player",
        &[&(player + 1).to_string(), &names.join(" + ")],
    )
}

fn game_line(text: String, source: Source) -> Line {
    Line {
        layer: Modifiers::default(),
        text,
        origin: Origin::Game,
        source,
    }
}

/// What the keyboard does: player one's shortcuts and the menu's (with their modifiers), each
/// player's NES buttons as they reach the game, the accessories' keys.
#[must_use]
pub fn keyboard(bindings: &InputBindings, game: &GameContext) -> DeviceLines {
    let mut lines = DeviceLines::default();
    let table = shortcut_table::table(bindings, None);
    for row in table.rows.iter().filter(|row| row_applies(row, game)) {
        for binding in &row.keyboard {
            if let Some((key, modifiers)) = binding.chord {
                let any = |held: bool| held.then_some(Side::Any);
                lines.add(
                    PhysicalControl::key(key as i32),
                    Line {
                        layer: Modifiers {
                            hotkey: false,
                            control: any(modifiers.control),
                            shift: any(modifiers.shift),
                            alt: any(modifiers.alt),
                        },
                        text: row.name.clone(),
                        origin: Origin::Global,
                        source: Source::Shortcut {
                            row: row.id.clone(),
                            column: None,
                        },
                    },
                );
            } else if let Some(control) = binding.control {
                // The fixed camera arrows work with right Control held only.
                let right_control = binding.fixed
                    && shortcut_table::FIXED_KEYS
                        .iter()
                        .any(|(key, right, action)| {
                            *right && key.code() == control.code && Some(*action) == row.input
                        });
                lines.add(
                    control,
                    Line {
                        layer: Modifiers {
                            control: right_control.then_some(Side::Right),
                            ..Modifiers::default()
                        },
                        text: row.name.clone(),
                        origin: Origin::Global,
                        source: Source::Shortcut {
                            row: row.id.clone(),
                            column: None,
                        },
                    },
                );
            }
        }
    }
    for player in 0..PLAYER_COUNT {
        if player == 0 && !game.keyboard_plays_player_one {
            continue;
        }
        for (target, control) in bindings.keyboard(player).bindings() {
            if !control.is_keyboard() || hotkey::is_shortcut(target) {
                continue;
            }
            let action = target.action();
            if action.is_empty() {
                continue;
            }
            if action == InputAction::MICROPHONE {
                if game.accessories.microphone {
                    lines.add(
                        *control,
                        game_line(
                            text("assign.microphone"),
                            Source::Microphone { column: None },
                        ),
                    );
                }
            } else {
                lines.add(
                    *control,
                    Line {
                        layer: Modifiers::default(),
                        text: nes_text(action, player),
                        origin: Origin::Global,
                        source: Source::Keyboard { player, action },
                    },
                );
            }
        }
    }
    for (owner, control, name, slot) in accessory_triggers(bindings, game) {
        if let (Owner::Keyboard, Spot::Control(TriggerControl::Physical(control))) =
            (owner, control)
        {
            lines.add(control, game_line(name, Source::Accessory(slot)));
        }
    }
    lines.sort();
    lines
}

/// One connected pad the window shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PadView {
    /// Its type and its identity.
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
/// included), the NES buttons of the player it plays, and what the accessories of the game
/// take on it.
#[must_use]
#[allow(clippy::too_many_lines)] // one source after the other, each with its rules
pub fn pad(bindings: &InputBindings, pad: &PadView, game: &GameContext) -> DeviceLines {
    let mut lines = DeviceLines::default();
    let table = pad_table(bindings, pad, game);
    let hotkey = hotkey_name(table.hotkey);
    if let Some(control) = table.hotkey.control() {
        lines.add(
            control,
            Line {
                layer: Modifiers::default(),
                text: text_with("assign.layer_button", &[&hotkey]),
                origin: Origin::Global,
                source: Source::HotkeyButton,
            },
        );
    }
    let exceptions = pad
        .column
        .identity
        .as_deref()
        .map(|identity| bindings.exceptions(identity))
        .unwrap_or_default();
    // A shortcut the pad binds on its own is set in the column of that pad, the others in its
    // type's.
    let shortcut_column = |action: Option<InputAction>| Column {
        pad_type: pad.column.pad_type,
        identity: action
            .filter(|action| {
                exceptions
                    .iter()
                    .any(|(target, _)| *target == crate::input::BindingTarget::of(*action))
            })
            .and(pad.column.identity.clone()),
    };
    for row in table.rows.iter().filter(|row| row_applies(row, game)) {
        for binding in &row.pad {
            lines.add(
                binding.control,
                Line {
                    layer: if binding.needs_hotkey() {
                        Modifiers::HOTKEY
                    } else {
                        Modifiers::default()
                    },
                    text: row.name.clone(),
                    origin: if binding.moved {
                        Origin::Game
                    } else {
                        Origin::Global
                    },
                    source: Source::Shortcut {
                        row: row.id.clone(),
                        column: Some(shortcut_column(row.input)),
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
        let layer = if control.hotkey {
            Modifiers::HOTKEY
        } else {
            Modifiers::default()
        };
        if action == InputAction::MICROPHONE {
            if game.accessories.microphone {
                lines.add(
                    *control,
                    Line {
                        layer,
                        text: text("assign.microphone"),
                        origin: Origin::Game,
                        source: Source::Microphone {
                            column: Some(shortcut_column(Some(InputAction::MICROPHONE))),
                        },
                    },
                );
            }
        } else if let Some(player) = pad.player {
            lines.add(
                *control,
                Line {
                    layer,
                    text: nes_text(action, player),
                    origin: Origin::Global,
                    source: Source::Pad {
                        pad_type: pad.column.pad_type,
                        exception: exceptions
                            .iter()
                            .any(|(own, _)| own == target)
                            .then(|| pad.column.identity.clone())
                            .flatten(),
                        action,
                    },
                },
            );
        }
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
    // The left stick that plays the d-pad (the type's option), where the pad binds nothing
    // else on it.
    if let Some(player) = pad.player {
        for (half, action) in bindings.left_stick_directions(identity) {
            lines.add(
                half,
                Line {
                    layer: Modifiers::default(),
                    text: nes_text(action, player),
                    origin: Origin::Global,
                    source: Source::Pad {
                        pad_type: pad.column.pad_type,
                        exception: None,
                        action,
                    },
                },
            );
        }
    }
    if !game.in_game {
        return;
    }
    // What each Zapper's stick aims with.
    for port in (0..2).filter(|port| game.zapper_ports[*port]) {
        let slot = ZapperSlot::of_port(port, game.zapper_ports);
        let config = bindings.zapper(slot);
        if !config.aims_with_pad(identity, pad.player) {
            continue;
        }
        for axis in config.axes {
            for control in axis_controls(axis.index) {
                lines.add(
                    control,
                    game_line(text("assign.zapper_aim"), Source::Accessory(slot)),
                );
            }
        }
    }
    for (spot, line) in paddle_and_pachinko(bindings, game) {
        let control = match spot {
            Knob::Pad {
                player_one,
                control,
            } => {
                if player_one && pad.player != Some(0) {
                    continue;
                }
                control
            }
            Knob::Device {
                identity: owner,
                control,
            } => {
                if !owner.eq_ignore_ascii_case(identity) {
                    continue;
                }
                control
            }
            Knob::Mouse(..) => continue,
        };
        lines.add(control, line);
    }
    for (owner, control, name, slot) in accessory_triggers(bindings, game) {
        let mine = match &owner {
            Owner::PlayerPad(player) => pad.player == Some(*player),
            Owner::Pad(owner) => owner.eq_ignore_ascii_case(identity),
            Owner::Keyboard | Owner::SystemMouse | Owner::Raw(_) => false,
        };
        if !mine {
            continue;
        }
        let control = match control {
            Spot::NesButton(action) => set.get_action(action),
            Spot::Control(TriggerControl::Physical(control)) => control,
            Spot::Control(TriggerControl::Mouse(_)) => continue,
        };
        lines.add(control, game_line(name, Source::Accessory(slot)));
    }
}

/// The controls of the aim axis `index` ([`crate::input::zapper_config::axis_value`]'s
/// numbering): both halves of a stick axis, or a trigger.
fn axis_controls(index: i32) -> Vec<PhysicalControl> {
    use zax_platform::input::standard_gamepad as standard;
    if index < standard::AXIS_COUNT {
        vec![
            PhysicalControl::axis_negative(index),
            PhysicalControl::axis_positive(index),
        ]
    } else if index < crate::input::zapper_config::STANDARD_AXES {
        vec![PhysicalControl::trigger(index - standard::AXIS_COUNT)]
    } else {
        // A raw axis of a pad without a mapping.
        vec![
            PhysicalControl::axis_negative(index),
            PhysicalControl::axis_positive(index),
        ]
    }
}

/// Where a control of the paddle or of the pachinko lever is.
enum Knob {
    /// On a pad: player one's (`player_one`), or any pad that has it.
    Pad {
        player_one: bool,
        control: PhysicalControl,
    },
    /// On one pad or joystick, by its identity.
    Device {
        identity: String,
        control: PhysicalControl,
    },
    /// On a mouse: the `RawInput` one by its path (empty: every mouse), its motion or a button.
    Mouse(String, PhysicalControl),
}

/// The paddle's knob and button, and the pachinko's lever, as
/// [`crate::input::accessory_input::paddle_knob`] and `pachinko_pull` read them.
fn paddle_and_pachinko(bindings: &InputBindings, game: &GameContext) -> Vec<(Knob, Line)> {
    use crate::input::paddle::{knob_button, knob_triggers, KnobSource};
    let mut found = Vec::new();
    if !game.in_game || !(game.accessories.paddle || game.accessories.pachinko) {
        return found;
    }
    let paddle = bindings.paddle();
    let source = Source::Accessory(ZapperSlot::Paddle);
    let line = |key: &str| game_line(text(key), source.clone());
    // The knob, which turns the paddle, or pulls the lever when the lever follows it.
    let lever_on_knob = game.accessories.pachinko
        && bindings.pachinko().lever == pachinko::LeverSource::Knob
        && !bindings.pachinko().off;
    let knob_keys: Option<[&str; 2]> = if game.accessories.paddle {
        Some(["assign.paddle_left", "assign.paddle_right"])
    } else if lever_on_knob {
        Some(["assign.pachinko", "assign.pachinko"])
    } else {
        None
    };
    if let Some(keys) = knob_keys {
        match paddle.source {
            KnobSource::Triggers => {
                for (control, key) in knob_triggers().into_iter().zip(keys) {
                    found.push((
                        Knob::Pad {
                            player_one: true,
                            control,
                        },
                        line(key),
                    ));
                }
            }
            KnobSource::Axis => {
                for control in axis_controls(paddle.axis) {
                    let spot = if paddle.axis_device.is_empty() {
                        Knob::Pad {
                            player_one: true,
                            control,
                        }
                    } else {
                        Knob::Device {
                            identity: paddle.axis_device.clone(),
                            control,
                        }
                    };
                    found.push((spot, line(keys[0])));
                }
            }
            KnobSource::Raw => found.push((
                Knob::Mouse(paddle.raw_device.clone(), mouse_motion()),
                line(keys[0]),
            )),
        }
    }
    let slot = bindings.zapper(ZapperSlot::Paddle);
    if game.accessories.paddle {
        // The button: the tab's own triggers when it has some, else player one's pad's south
        // button, and with a mouse turning the knob its left button.
        let family = AimMode::System.family();
        if slot.has_chosen_actions(family) {
            let mut config = slot.clone();
            config.mode = AimMode::System;
            for trigger in config.actions_of(family).of(ZapperAction::Trigger) {
                if let Some(spot) = knob_of_trigger(trigger, &config) {
                    found.push((spot, line("assign.paddle_button")));
                }
            }
        } else {
            found.push((
                Knob::Pad {
                    player_one: true,
                    control: knob_button(),
                },
                line("assign.paddle_button"),
            ));
            if paddle.source == KnobSource::Raw {
                found.push((
                    Knob::Mouse(paddle.raw_device.clone(), mouse_control(MOUSE_LEFT)),
                    line("assign.paddle_button"),
                ));
            }
        }
    }
    if game.accessories.pachinko
        && !bindings.pachinko().off
        && bindings.pachinko().lever == pachinko::LeverSource::Trigger
    {
        // The lever on player one's right trigger, all the way down on the tab's triggers.
        for control in pachinko::taken_controls(bindings.pachinko(), Some(0)) {
            found.push((
                Knob::Pad {
                    player_one: true,
                    control,
                },
                line("assign.pachinko"),
            ));
        }
        for trigger in slot.actions().of(ZapperAction::Trigger) {
            if let Some(spot) = knob_of_trigger(trigger, slot) {
                found.push((spot, line("assign.pachinko_full")));
            }
        }
    }
    found
}

/// Where the trigger `trigger` of the paddle's tab is, the tab set as `config`.
fn knob_of_trigger(trigger: &TriggerBinding, config: &ZapperConfig) -> Option<Knob> {
    let owner = owner_of(trigger, config);
    let control = match trigger.control {
        TriggerControl::Physical(control) => control,
        TriggerControl::Mouse(button) => {
            return match owner {
                Owner::Raw(id) => Some(Knob::Mouse(id, mouse_control(button))),
                // The system pointer's buttons: a mouse tab of its own.
                Owner::SystemMouse => Some(Knob::Mouse(
                    SYSTEM_POINTER.to_owned(),
                    mouse_control(button),
                )),
                _ => None,
            };
        }
    };
    match owner {
        Owner::PlayerPad(0) => Some(Knob::Pad {
            player_one: true,
            control,
        }),
        Owner::Pad(identity) => Some(Knob::Device { identity, control }),
        // Another player's pad, the keyboard: the paddle reads player one's pad and the mice.
        _ => None,
    }
}

/// The path that stands for the system pointer in a [`Knob::Mouse`].
const SYSTEM_POINTER: &str = "\u{0}system";

/// A mouse the window shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MouseView {
    /// The system pointer.
    System,
    /// One `RawInput` device, by its path.
    Raw(String),
}

impl MouseView {
    fn holds(&self, owner: &Owner) -> bool {
        match (self, owner) {
            (Self::System, Owner::SystemMouse) => true,
            (Self::Raw(id), Owner::Raw(wanted)) => wanted.is_empty() || wanted == id,
            _ => false,
        }
    }

    /// Whether a Zapper (or the Super NES mouse) in `mode` aiming with `raw_device` aims with
    /// this mouse.
    fn aims(&self, mode: AimMode, raw_device: &str) -> bool {
        match (self, mode) {
            (Self::System, AimMode::System) => true,
            (Self::Raw(id), AimMode::Raw) => raw_device.is_empty() || raw_device == id,
            _ => false,
        }
    }
}

/// What the mouse `mouse` does in the game in play: the accessories' buttons on it, and what
/// its motion moves. Nothing outside a game: the mice only serve the accessories.
#[must_use]
pub fn mouse(bindings: &InputBindings, game: &GameContext, mouse: &MouseView) -> DeviceLines {
    let mut lines = DeviceLines::default();
    if !game.in_game {
        return lines;
    }
    for (owner, control, name, slot) in accessory_triggers(bindings, game) {
        if let (true, Spot::Control(TriggerControl::Mouse(button))) = (mouse.holds(&owner), control)
        {
            lines.add(
                mouse_control(button),
                game_line(name, Source::Accessory(slot)),
            );
        }
    }
    let mut motion = |key: &str, slot: ZapperSlot| {
        lines.add(
            mouse_motion(),
            game_line(text(key), Source::Accessory(slot)),
        );
    };
    for port in 0..2 {
        if game.zapper_ports[port] {
            let config = bindings.zapper_of_port(port, game.zapper_ports);
            if mouse.aims(config.mode, &config.raw_device) {
                motion(
                    "assign.motion.zapper",
                    ZapperSlot::of_port(port, game.zapper_ports),
                );
            }
        }
    }
    if game.snes_mouse {
        let config = bindings.zapper(ZapperSlot::Mouse);
        if mouse.aims(config.mode, &config.raw_device) {
            motion("assign.motion.snes_mouse", ZapperSlot::Mouse);
        }
    }
    if game.tablet && bindings.tablet() && *mouse == MouseView::System {
        motion("assign.motion.tablet", ZapperSlot::Mouse);
        // MesenCE: the pen touches with the mouse's left button.
        lines.add(
            mouse_control(MOUSE_LEFT),
            game_line(
                text("assign.tablet_touch"),
                Source::Accessory(ZapperSlot::Mouse),
            ),
        );
    }
    for (spot, line) in paddle_and_pachinko(bindings, game) {
        if let Knob::Mouse(device, control) = spot {
            let mine = if device == SYSTEM_POINTER {
                *mouse == MouseView::System
            } else {
                mouse.aims(AimMode::Raw, &device)
            };
            if mine {
                lines.add(control, line);
            }
        }
    }
    lines.sort();
    lines
}

/// The colour of each layer the assignments use, for the legend and the keys.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Palette {
    /// Each layer used, in a stable order, with its colour.
    pub entries: Vec<(Modifiers, [f32; 4])>,
}

/// The colour of the pad's Hotkey layer.
pub const HOTKEY_COLOUR: [f32; 4] = [0.94, 0.66, 0.19, 1.0];
const CONTROL_COLOUR: [f32; 4] = [0.35, 0.8, 0.4, 1.0];
const SHIFT_COLOUR: [f32; 4] = [0.93, 0.36, 0.36, 1.0];
const ALT_COLOUR: [f32; 4] = [0.72, 0.52, 1.0, 1.0];
/// The colours of the combinations, in turn.
const COMBO_COLOURS: [[f32; 4]; 5] = [
    [0.25, 0.8, 0.75, 1.0],
    [0.96, 0.52, 0.78, 1.0],
    [1.0, 0.6, 0.22, 1.0],
    [0.72, 0.9, 0.3, 1.0],
    [0.45, 0.75, 1.0, 1.0],
];

fn variant(colour: [f32; 4], side: Side) -> [f32; 4] {
    match side {
        Side::Any => colour,
        // Darker on the left, lighter on the right.
        Side::Left => [colour[0] * 0.65, colour[1] * 0.65, colour[2] * 0.65, 1.0],
        Side::Right => [
            colour[0] + (1.0 - colour[0]) * 0.45,
            colour[1] + (1.0 - colour[1]) * 0.45,
            colour[2] + (1.0 - colour[2]) * 0.45,
            1.0,
        ],
    }
}

impl Palette {
    /// The palette of the layers `layers` use (the control alone has none).
    #[must_use]
    pub fn of(layers: impl IntoIterator<Item = Modifiers>) -> Self {
        let mut used: Vec<Modifiers> = layers.into_iter().filter(|l| !l.is_base()).collect();
        used.sort();
        used.dedup();
        let mut combos = 0;
        let entries = used
            .into_iter()
            .map(|layer| {
                let colour = if layer.hotkey {
                    HOTKEY_COLOUR
                } else if layer.count() > 1 {
                    combos += 1;
                    COMBO_COLOURS[(combos - 1) % COMBO_COLOURS.len()]
                } else if let Some(side) = layer.control {
                    variant(CONTROL_COLOUR, side)
                } else if let Some(side) = layer.shift {
                    variant(SHIFT_COLOUR, side)
                } else {
                    variant(ALT_COLOUR, layer.alt.unwrap_or(Side::Any))
                };
                (layer, colour)
            })
            .collect();
        Self { entries }
    }

    /// The palette of every layer `devices` use.
    #[must_use]
    pub fn of_devices<'a>(devices: impl IntoIterator<Item = &'a DeviceLines>) -> Self {
        Self::of(
            devices
                .into_iter()
                .flat_map(|device| &device.controls)
                .flat_map(|entry| &entry.lines)
                .map(|line| line.layer),
        )
    }

    /// The colour of `layer`, if it is used.
    #[must_use]
    pub fn colour(&self, layer: Modifiers) -> Option<[f32; 4]> {
        self.entries
            .iter()
            .find(|(own, _)| *own == layer)
            .map(|(_, colour)| *colour)
    }
}

/// A modifier key of the keyboard.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModifierKey {
    /// A Control key.
    Control,
    /// A Shift key.
    Shift,
    /// An Alt key.
    Alt,
}

fn side_of(layer: Modifiers, key: ModifierKey) -> Option<Side> {
    match key {
        ModifierKey::Control => layer.control,
        ModifierKey::Shift => layer.shift,
        ModifierKey::Alt => layer.alt,
    }
}

/// The layer whose colour the modifier key `key` on `side` (left or right) takes, the
/// modifiers `held` being held (each on its side): the layer held when it is a used one and the
/// key is part of it; else its own side's layer; else the modifier alone; else the first
/// combination that uses it. None when no layer uses the key.
#[must_use]
pub fn modifier_key_layer(
    palette: &Palette,
    key: ModifierKey,
    side: Side,
    held: Modifiers,
) -> Option<Modifiers> {
    let layers = || {
        palette
            .entries
            .iter()
            .map(|(layer, _)| *layer)
            .filter(|l| !l.hotkey)
    };
    if side_of(held, key) == Some(side) {
        if let Some(layer) = layers().find(|layer| layer.accepts(held)) {
            return Some(layer);
        }
    }
    let alone = |wanted: Side| {
        layers().find(|layer| layer.count() == 1 && side_of(*layer, key) == Some(wanted))
    };
    alone(side).or_else(|| alone(Side::Any)).or_else(|| {
        layers().find(|layer| {
            layer.count() > 1 && side_of(*layer, key).is_some_and(|own| own.accepts(side))
        })
    })
}
