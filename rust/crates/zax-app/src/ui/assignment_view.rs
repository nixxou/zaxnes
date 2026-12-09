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
    /// A row of the shortcuts, by its identity.
    Shortcut(String),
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
    /// The Famicom microphone's page.
    Microphone,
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
    for row in &table.rows {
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
                        source: Source::Shortcut(row.id.clone()),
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
                        source: Source::Shortcut(row.id.clone()),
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
                        game_line(text("assign.microphone"), Source::Microphone),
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
    for row in &table.rows {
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
                    source: Source::Shortcut(row.id.clone()),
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
    let exceptions = pad
        .column
        .identity
        .as_deref()
        .map(|identity| bindings.exceptions(identity))
        .unwrap_or_default();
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
                        source: Source::Microphone,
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
    if !game.in_game {
        return;
    }
    let identity = pad.column.identity.as_deref().unwrap_or_default();
    // What the Zappers' sticks aim with.
    for control in bindings.zapper_pad_controls(identity, pad.player, game.zapper_ports) {
        if control.kind == zax_platform::input::PhysicalControlKind::Axis {
            lines.add(
                control,
                game_line(
                    text("assign.zapper_aim"),
                    Source::Accessory(ZapperSlot::Main),
                ),
            );
        }
    }
    // The paddle's knob and the pachinko lever, on player one's triggers.
    if game.accessories.paddle {
        let knob = paddle::taken_controls(bindings.paddle(), pad.player);
        for (control, key) in knob
            .iter()
            .zip(["assign.paddle_left", "assign.paddle_right"])
        {
            lines.add(
                *control,
                game_line(text(key), Source::Accessory(ZapperSlot::Paddle)),
            );
        }
    }
    if game.accessories.pachinko {
        for control in pachinko::taken_controls(bindings.pachinko(), pad.player) {
            lines.add(
                control,
                game_line(
                    text("assign.pachinko"),
                    Source::Accessory(ZapperSlot::Paddle),
                ),
            );
        }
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
    if game.accessories.paddle && bindings.paddle().source == paddle::KnobSource::Raw {
        let device = &bindings.paddle().raw_device;
        if mouse.aims(AimMode::Raw, device) {
            motion("assign.motion.paddle", ZapperSlot::Paddle);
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
