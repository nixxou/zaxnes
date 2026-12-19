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
use crate::input::hotkey::{self, ConsoleShortcut, HotkeyButton};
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
    /// Lot FNS-MODEM: the Famicom Network System's modem, an accessory with no control: its
    /// page of the accessories.
    Modem,
    /// The left stick that plays the d-pad: the option of a pad type, for every pad of it.
    LeftStick {
        /// The type.
        pad_type: PadType,
    },
    /// Nowhere in the window: the configuration file only (a menu command bound to a control,
    /// the shortcuts of the keyboard sets of players 2 to 4).
    File,
    /// Nowhere: the program does it by itself, or by a rule the window does not set; the
    /// string key of the explanation.
    Fixed(&'static str),
}

impl Source {
    /// Whether the window has a place where the line is set, that a click on it goes to.
    #[must_use]
    pub const fn opens(&self) -> bool {
        !matches!(self, Self::File | Self::Fixed(_))
    }
}

/// What a line acts on, on the console's side: the reverse view
/// ([`console_view`]) gathers the lines by it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    /// NES buttons of a player's pad.
    Nes {
        /// The player.
        player: usize,
        /// The buttons.
        buttons: InputAction,
    },
    /// A part of an accessory of the game, by its tab.
    Accessory(ZapperSlot, Part),
    /// An accessory's button that presses NES buttons of a player's pad (the Bandai Hyper
    /// Shot's, `gun_buttons`): both the accessory and the pad show it.
    AccessoryNes {
        /// The accessory's tab.
        slot: ZapperSlot,
        /// The part of the accessory.
        part: Part,
        /// The player.
        player: usize,
        /// The buttons.
        buttons: InputAction,
    },
    /// The Famicom's microphone.
    Microphone,
    /// R.O.B. and its camera.
    Robot,
    /// The game's barcode reader: its window's shortcut, the camera that reads the cards.
    Barcode,
    /// The game's keyboard (lot KEYBOARDS): typed on from the PC keyboard.
    Keyboard,
    /// The emulator itself: shortcuts, menu commands, the camera.
    Emulator,
}

/// The part of a console accessory a line drives, for its picture.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Part {
    /// An action of its tab: a trigger, a button of the mat, of a box...
    Action(ZapperAction),
    /// What aims it or moves it: the pointer, a stick, a Wii Remote's camera.
    Aim,
    /// The paddle's knob turned to the left, to the right, or as a whole.
    KnobLeft,
    /// The paddle's knob turned to the right.
    KnobRight,
    /// The paddle's knob, as a whole.
    Knob,
    /// The paddle's button.
    PaddleButton,
    /// The pachinko's lever.
    Lever,
    /// The pachinko's lever pulled all the way.
    LeverFull,
    /// The Super NES mouse's left button.
    MouseLeft,
    /// The Super NES mouse's right button.
    MouseRight,
    /// The Oeka Kids pen touching the tablet.
    PenTouch,
    /// ABL Pinball's left flipper.
    FlipperLeft,
    /// ABL Pinball's right flipper.
    FlipperRight,
    /// ABL Pinball's nudge.
    Nudge,
    /// ABL Pinball's Start.
    AblStart,
    /// ABL Pinball's Select.
    AblSelect,
    /// Anything else.
    Other,
}

impl Part {
    /// Its "control" in a reverse [`DeviceLines`]: one per part.
    #[must_use]
    pub fn control(self) -> PhysicalControl {
        let code = match self {
            Self::Action(ZapperAction::Trigger) => 0,
            Self::Action(ZapperAction::Offscreen) => 1,
            Self::Action(ZapperAction::Button(button)) => 10 + button as i32,
            Self::Action(ZapperAction::Mat(button)) => 20 + i32::from(button),
            Self::Action(ZapperAction::Runner(button)) => 40 + button as i32,
            Self::Action(ZapperAction::Box(place)) => 50 + i32::from(place),
            Self::Aim => 100,
            Self::KnobLeft => 101,
            Self::KnobRight => 102,
            Self::Knob => 103,
            Self::PaddleButton => 104,
            Self::Lever => 105,
            Self::LeverFull => 106,
            Self::MouseLeft => 107,
            Self::MouseRight => 108,
            Self::PenTouch => 109,
            Self::Other => 110,
            Self::FlipperLeft => 111,
            Self::FlipperRight => 112,
            Self::Nudge => 113,
            Self::AblStart => 114,
            Self::AblSelect => 115,
        };
        PhysicalControl::button(code)
    }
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
    /// What it acts on, on the console's side.
    pub target: Target,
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
    /// What the device does as a whole, on no one control (a Wii Remote's camera that aims, a
    /// combination of two buttons).
    pub notes: Vec<Line>,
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
        self.controls.is_empty() && self.notes.is_empty()
    }

    fn note(&mut self, line: Line) {
        if !self.notes.contains(&line) {
            self.notes.push(line);
        }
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
    /// The mat is the Family Trainer (else the Power Pad).
    pub family_trainer: bool,
    /// The mat has its side B up (twelve buttons; side A has eight).
    pub mat_side_b: bool,
    /// The game's paddle is the Famicom's (else the NES's).
    pub paddle_famicom: bool,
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
    /// Whether players 3 and 4 play (the four players' adapter of the game).
    pub four_players: bool,
    /// The players 1 and 2 whose port carries no pad: a Zapper there, or port 2 taken whole by
    /// an accessory (Arkanoid NES paddle, Super NES mouse, Power Pad).
    pub port_taken: [bool; 2],
    /// The ports whose Zapper aims with a device that is not there: the pointer aims meanwhile,
    /// with the pointer's triggers.
    pub aim_missing: [bool; 2],
    /// The console's fixed buttons the game moves to Hotkey + button, with the players whose
    /// pad has that button taken (`console_button`: each of them must hold the Hotkey).
    pub console_moved: Vec<(crate::input::hotkey::ConsoleShortcut, Vec<usize>)>,
    /// Whether the main Zapper's aiming device is missing (its Bandai Hyper Shot buttons are
    /// then not read, `gun_buttons`).
    pub main_aim_missing: bool,
    /// Whether a tap of Select + Start on a pad opens the menu in the game (the setting
    /// "Menu = Select + Start").
    pub select_start_menu: bool,
    /// Whether the keyboard layout is `RetroArch`'s, whose E held slows the game.
    pub retroarch_keys: bool,
    /// Whether the 2D picture is seen head on: the camera does not turn or zoom, the
    /// rotations pull the picture (`pull_head_on`).
    pub head_on: bool,
    /// Whether the camera's controls drive R.O.B.'s view (`steer_robot_with_camera_controls`).
    pub robot_camera: bool,
    /// Whether the game has R.O.B. (its commands do nothing without it).
    pub robot: bool,
    /// Whether the editor mode is on (its commands do nothing otherwise).
    pub editor: bool,
    /// The barcode reader of the game (lot BARCODE): the Datach's, or the Barcode Battler II.
    pub barcode: Option<BarcodeReader>,
    /// The keyboard of the game (lot KEYBOARDS), and whether the PC keyboard types on it now.
    pub keyboard: Option<crate::emulation::host::TypingKeyboard>,
    /// The PC keyboard types on the game's keyboard (Scroll Lock switches it).
    pub typing: bool,
    /// The game's mat is the Pokkun Moguraa (read as the Family Trainer's side A).
    pub moguraa: bool,
    /// NES20DB step 7e: the game is ABL Pinball, its own controller in the pads' place (the
    /// pachinko lever's settings draw its plunger).
    pub abl_pinball: bool,
    /// Lot UM6578: the game's gun is City Patrolman's (the Zapper of port 2, its shot off the
    /// screen the reload).
    pub city_patrolman: bool,
    /// A mouse the PC mouse moves as the Super NES mouse, beside the pads: Subor's (lot
    /// KEYBOARDS) or the UM6578's PS/2 one (lot UM6578).
    pub other_mouse: Option<OtherMouse>,
}

/// A mouse of [`GameContext::other_mouse`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OtherMouse {
    /// Subor's mouse, beside its keyboard.
    Subor,
    /// The UM6578's PS/2 mouse (or the serial mouse of its keyboard unit).
    Ps2,
}

/// A barcode reader of a game (lot BARCODE).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BarcodeReader {
    /// The Bandai Datach: the reader is the base unit the cartridge goes in.
    Datach,
    /// The Barcode Battler II, on the Famicom's expansion port (Barcode World).
    Battler,
}

impl GameContext {
    /// Whether the NES buttons of `player` reach the game.
    #[must_use]
    pub fn nes_reaches(&self, player: usize) -> bool {
        match player {
            0 | 1 => !self.port_taken[player],
            _ => self.four_players,
        }
    }

    /// Whether the camera actions of `player` act: players 1 and 2 only, not through a port
    /// that holds a Zapper ([`crate::input::routing::camera_sources`]).
    #[must_use]
    pub fn camera_reaches(&self, player: usize) -> bool {
        player < 2 && !self.zapper_ports[player]
    }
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
        Some(ShortcutCommand::Host(Command::ToggleRobotCamera | Command::RobPutBack)) => game.robot,
        Some(ShortcutCommand::Host(Command::CopyAgentPrompt)) => game.editor,
        _ if game.head_on
            && !game.robot_camera
            && row.input.is_some_and(|action| {
                action.intersects(InputAction::ZOOM_IN | InputAction::ZOOM_OUT)
            }) =>
        {
            false
        }
        Some(ShortcutCommand::Host(Command::NewLuaProfile)) => game.editor && game.in_game,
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

/// The "control" of the mouse's wheel in a [`DeviceLines`].
#[must_use]
pub fn mouse_wheel() -> PhysicalControl {
    PhysicalControl::axis_positive(1)
}

/// The mouse buttons the window draws.
pub const MOUSE_BUTTONS: [u8; 3] = [MOUSE_LEFT, MOUSE_MIDDLE, MOUSE_RIGHT];

/// The accessories of the game in play, each with the actions to show and the settings they
/// are read with (a Zapper whose aiming device is missing reads the pointer's).
fn active_slots(
    bindings: &InputBindings,
    game: &GameContext,
) -> Vec<(ZapperSlot, Vec<ZapperAction>, ZapperConfig)> {
    let mut slots = Vec::new();
    if !game.in_game {
        return slots;
    }
    for port in 0..2 {
        if game.zapper_ports[port] {
            let slot = ZapperSlot::of_port(port, game.zapper_ports);
            let mut config = bindings.zapper(slot).clone();
            // `ZapperAimer::sample`: the pointer aims, with its triggers, while the device the
            // Zapper is set to is not there.
            if game.aim_missing[port] {
                config.mode = AimMode::System;
            }
            // Those triggers are the pointer's, set in the pointer mode only: no click.
            slots.push((
                slot,
                vec![ZapperAction::Trigger, ZapperAction::Offscreen],
                config,
            ));
        }
    }
    // The Bandai Hyper Shot's own buttons: the gun on port 2 of the game made for it, read from
    // the main Zapper's tab, unless the player keeps a plain Zapper (`sample_zappers`).
    let main = bindings.zapper(ZapperSlot::Main);
    // The bus reads the gun's buttons in player one's pad word: not with a Zapper on port 1.
    if game.hyper_shot
        && game.zapper_ports[1]
        && !game.zapper_ports[0]
        && main.hyper_shot
        && !game.main_aim_missing
    {
        slots.push((
            ZapperSlot::Main,
            crate::input::zapper_config::GunButton::ALL
                .into_iter()
                .map(ZapperAction::Button)
                .collect(),
            main.clone(),
        ));
    }
    // The paddle's button, the pachinko's full pull ([`paddle_and_pachinko`]) and the Super
    // NES mouse ([`mouse`]) are read apart: their own rules.
    if game.mat {
        slots.push((
            ZapperSlot::Mat,
            (0..12).map(ZapperAction::Mat).collect(),
            bindings.zapper(ZapperSlot::Mat).clone(),
        ));
    }
    if game.konami_hyper_shot && bindings.konami_hyper_shot() {
        // A button left to nothing is its player's B or A ([`runner_takes`]).
        let runner = crate::input::zapper_config::RunnerButton::ALL
            .into_iter()
            .map(ZapperAction::Runner)
            .collect();
        slots.push((
            ZapperSlot::KonamiHyperShot,
            runner,
            bindings.zapper(ZapperSlot::KonamiHyperShot).clone(),
        ));
    }
    if let Some(device) = game.button_box {
        let start = BUTTON_BOXES
            .iter()
            .find(|(entry, _)| *entry == device)
            .map_or(0, |(_, start)| *start);
        let places = (start..start + device.buttons())
            .map(ZapperAction::Box)
            .collect();
        slots.push((
            ZapperSlot::ButtonBoxes,
            places,
            bindings.zapper(ZapperSlot::ButtonBoxes).clone(),
        ));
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
            AimMode::System | AimMode::Touch => Owner::SystemMouse,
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

/// One trigger of an accessory of the game: its device, its control, its line, and the
/// accessory.
type Trigger = (Owner, TriggerControl, String, Source, Target);

/// Whether the trigger of `owner` on `control` is read at all: the system pointer gives its
/// left and right buttons only, and only players 1 and 2 have their pad read for the
/// accessories (`sample_zappers`).
fn trigger_read(owner: &Owner, control: TriggerControl) -> bool {
    match (owner, control) {
        (Owner::SystemMouse, TriggerControl::Mouse(button)) => button != MOUSE_MIDDLE,
        (Owner::PlayerPad(player), _) => *player < 2,
        _ => true,
    }
}

/// Every trigger of the accessories of the game in play that is read.
fn accessory_triggers(bindings: &InputBindings, game: &GameContext) -> Vec<Trigger> {
    let mut found = Vec::new();
    for (slot, actions, config) in active_slots(bindings, game) {
        let fallback = (0..2).any(|port| {
            game.zapper_ports[port]
                && game.aim_missing[port]
                && ZapperSlot::of_port(port, game.zapper_ports) == slot
                && actions.contains(&ZapperAction::Trigger)
        });
        let all = config.actions();
        for action in actions {
            // The Bandai Hyper Shot's buttons press player one's pad (`gun_buttons`).
            let (name, target) = match action {
                ZapperAction::Button(button) => (
                    format!(
                        "{} : {}",
                        text("assign.slot.bandai"),
                        zapper_action_name(action)
                    ),
                    Target::AccessoryNes {
                        slot,
                        part: Part::Action(action),
                        player: 0,
                        buttons: crate::input::zapper_aim::gun_button_action(button),
                    },
                ),
                _ => (
                    format!("{} : {}", slot_name(slot), zapper_action_name(action)),
                    Target::Accessory(slot, Part::Action(action)),
                ),
            };
            let bound = all.of(action);
            // A button of a box left to nothing has its default (`box_buttons`).
            let defaults = match action {
                ZapperAction::Box(place) if bound.is_empty() => {
                    crate::input::zapper_config::box_default(place)
                }
                _ => Vec::new(),
            };
            for trigger in bound.iter().chain(&defaults) {
                let owner = owner_of(trigger, &config);
                if trigger_read(&owner, trigger.control) {
                    found.push((
                        owner,
                        trigger.control,
                        name.clone(),
                        if fallback {
                            Source::Fixed("assign.fixed.aim_missing")
                        } else {
                            Source::Accessory(slot)
                        },
                        target.clone(),
                    ));
                }
            }
        }
    }
    found
}

/// The NES buttons the Konami Hyper Shot takes off its players in the game in play: each of its
/// buttons left to nothing is that player's B or A, which no longer reaches the game as such
/// ([`crate::input::accessory_input::runner_word`]); with the line it shows instead.
fn runner_takes(bindings: &InputBindings, game: &GameContext) -> Vec<Taken> {
    let mut taken = Vec::new();
    // NES20DB step 7e: ABL Pinball's controller takes all of player one's pad: its flippers
    // are Left or B and Right or A, its nudge Up or Down (`InputPorts::abl_buttons`).
    if game.in_game && game.abl_pinball && !bindings.pachinko().off {
        let name = |key: &str| format!("{} : {}", text("assign.console.abl_pinball"), text(key));
        for (nes, key, part) in [
            (
                InputAction::LEFT | InputAction::B,
                "assign.abl.left",
                Part::FlipperLeft,
            ),
            (
                InputAction::RIGHT | InputAction::A,
                "assign.abl.right",
                Part::FlipperRight,
            ),
            (
                InputAction::UP | InputAction::DOWN,
                "assign.abl.nudge",
                Part::Nudge,
            ),
            (InputAction::START, "assign.abl.start", Part::AblStart),
            (InputAction::SELECT, "assign.abl.select", Part::AblSelect),
        ] {
            taken.push((0, nes, name(key), ZapperSlot::Paddle, part));
        }
    }
    if !(game.in_game && game.konami_hyper_shot && bindings.konami_hyper_shot()) {
        return taken;
    }
    let config = bindings.zapper(ZapperSlot::KonamiHyperShot);
    let actions = config.actions();
    for button in crate::input::zapper_config::RunnerButton::ALL {
        let action = ZapperAction::Runner(button);
        if actions.of(action).is_empty() {
            let (player, nes) = button.default_button();
            taken.push((
                player,
                nes,
                format!(
                    "{} : {}",
                    slot_name(ZapperSlot::KonamiHyperShot),
                    zapper_action_name(action)
                ),
                ZapperSlot::KonamiHyperShot,
                Part::Action(action),
            ));
        }
    }
    taken
}

/// NES buttons of a player an accessory takes: the player, the buttons, the line shown in their
/// place, and the accessory's tab and part.
type Taken = (usize, InputAction, String, ZapperSlot, Part);

/// The lines of a control that plays the NES buttons `action` of `player`: the buttons that
/// reach the game, from `source`, and those the Konami Hyper Shot takes (`taken`).
fn add_nes(
    lines: &mut DeviceLines,
    control: PhysicalControl,
    layer: Modifiers,
    (action, player): (InputAction, usize),
    source: Source,
    taken: &[Taken],
) {
    let mut left = action;
    for (owner, nes, name, slot, part) in taken {
        if *owner == player && action.intersects(*nes) {
            left = InputAction::from_bits(left.bits() & !nes.bits());
            lines.add(
                control,
                Line {
                    layer,
                    text: name.clone(),
                    origin: Origin::Game,
                    source: Source::Accessory(*slot),
                    target: Target::Accessory(*slot, *part),
                },
            );
        }
    }
    if !left.is_empty() {
        lines.add(
            control,
            Line {
                layer,
                text: nes_text(left, player),
                origin: Origin::Global,
                source,
                target: Target::Nes {
                    player,
                    buttons: left,
                },
            },
        );
    }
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
    let target = match &source {
        Source::Accessory(slot) => Target::Accessory(*slot, Part::Other),
        Source::Microphone { .. } => Target::Microphone,
        _ => Target::Emulator,
    };
    Line {
        layer: Modifiers::default(),
        text,
        origin: Origin::Game,
        source,
        target,
    }
}

/// The line of an accessory's control, set at `source` (its tab, or nowhere).
fn accessory_line(text: String, source: Source, slot: ZapperSlot, part: Part) -> Line {
    Line {
        target: Target::Accessory(slot, part),
        ..game_line(text, source)
    }
}

/// What the shortcut row `row` acts on: R.O.B. for its commands, and for the camera's while
/// they drive its view; the emulator otherwise.
fn row_target(row: &shortcut_table::ShortcutRow, game: &GameContext) -> Target {
    use super::menu_shortcuts::ShortcutCommand;
    use crate::emulation::commands::Command;
    let camera = InputAction::ROT_LEFT
        | InputAction::ROT_RIGHT
        | InputAction::ROT_UP
        | InputAction::ROT_DOWN
        | InputAction::ZOOM_IN
        | InputAction::ZOOM_OUT;
    match row.menu.map(|action| action.command) {
        Some(ShortcutCommand::Host(Command::ToggleRobotCamera | Command::RobPutBack)) => {
            Target::Robot
        }
        Some(ShortcutCommand::Ui(super::commands::UiCommand::ShowBarcode))
            if game.barcode.is_some() =>
        {
            Target::Barcode
        }
        _ if game.robot_camera && row.input.is_some_and(|action| action.intersects(camera)) => {
            Target::Robot
        }
        _ => Target::Emulator,
    }
}

/// What the menu command `command` (its stable name) acts on.
fn command_target(command: &str) -> Target {
    use crate::emulation::commands::Command;
    match Command::from_name(command) {
        Some(Command::ToggleRobotCamera | Command::RobPutBack) => Target::Robot,
        _ => Target::Emulator,
    }
}

/// The name of the shortcut row `row` as it acts now: the camera's turns pull the 2D picture
/// seen head on, or drive R.O.B.'s view.
fn row_name(row: &shortcut_table::ShortcutRow, game: &GameContext) -> String {
    let turns = InputAction::ROT_LEFT
        | InputAction::ROT_RIGHT
        | InputAction::ROT_UP
        | InputAction::ROT_DOWN;
    if !row.input.is_some_and(|action| {
        action.intersects(turns | InputAction::ZOOM_IN | InputAction::ZOOM_OUT)
    }) {
        return row.name.clone();
    }
    if game.robot_camera {
        text_with("assign.on_robot", &[&row.name])
    } else if game.head_on && row.input.is_some_and(|action| action.intersects(turns)) {
        text_with("assign.on_picture", &[&row.name])
    } else {
        row.name.clone()
    }
}

/// Whether the shortcut row of the action `action` acts for `player`: a camera action only
/// when that player's camera is read.
fn shortcut_reaches(action: Option<InputAction>, player: usize, game: &GameContext) -> bool {
    !action.is_some_and(|action| action.intersects(InputAction::CAMERA_MASK))
        || game.camera_reaches(player)
}

/// Whether the menu command `command` (its stable name) acts in the game in play, as its row
/// of the shortcuts would ([`row_applies`]).
fn command_applies(command: &str, game: &GameContext) -> bool {
    use super::menu_shortcuts::ShortcutCommand;
    crate::emulation::commands::Command::from_name(command).is_none_or(|command| {
        let table = shortcut_table::table(&InputBindings::new(), None);
        table
            .rows
            .iter()
            .filter(|row| {
                row.menu
                    .is_some_and(|action| action.command == ShortcutCommand::Host(command))
            })
            .all(|row| row_applies(row, game))
    })
}

/// Whether the shortcut action `action` acts in the game in play, as its row would.
fn action_applies(action: InputAction, game: &GameContext) -> bool {
    let table = shortcut_table::table(&InputBindings::new(), None);
    table
        .rows
        .iter()
        .filter(|row| row.input == Some(action))
        .all(|row| row_applies(row, game))
}

/// The line of a menu command bound to a control in a set: it is set in the configuration file
/// only.
fn command_line(command: &str, layer: Modifiers) -> Line {
    Line {
        layer,
        text: command.to_owned(),
        origin: Origin::Global,
        source: Source::File,
        target: command_target(command),
    }
}

/// What the keyboard does: player one's shortcuts and the menu's (with their modifiers), each
/// player's NES buttons as they reach the game, the accessories' keys.
#[must_use]
#[allow(clippy::too_many_lines)] // one source after the other, each with its rules
pub fn keyboard(bindings: &InputBindings, game: &GameContext) -> DeviceLines {
    let mut lines = DeviceLines::default();
    // Lot KEYBOARDS: in a game with a keyboard, Scroll Lock switches the typing; while it
    // types, the PC keyboard is the game's and nothing else.
    if game.keyboard.is_some() {
        lines.add(
            PhysicalControl::key(zax_platform::input::Key::ScrollLock as i32),
            Line {
                layer: Modifiers::default(),
                text: text("assign.keyboard.switch"),
                origin: Origin::Game,
                source: Source::Fixed("assign.fixed.typing"),
                target: Target::Keyboard,
            },
        );
        if game.typing {
            lines.notes.push(Line {
                layer: Modifiers::default(),
                text: text("assign.keyboard.types"),
                origin: Origin::Game,
                source: Source::Fixed("assign.fixed.typing"),
                target: Target::Keyboard,
            });
            return lines;
        }
    }
    let table = shortcut_table::table(bindings, None);
    // The keys of the table are player one's set, and the fixed keys, read with player one.
    for row in table
        .rows
        .iter()
        .filter(|row| row_applies(row, game) && shortcut_reaches(row.input, 0, game))
    {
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
                        text: row_name(row, game),
                        origin: Origin::Global,
                        source: Source::Shortcut {
                            row: row.id.clone(),
                            column: None,
                        },
                        target: row_target(row, game),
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
                        text: row_name(row, game),
                        origin: Origin::Global,
                        source: Source::Shortcut {
                            row: row.id.clone(),
                            column: None,
                        },
                        target: row_target(row, game),
                    },
                );
            }
        }
    }
    let taken = runner_takes(bindings, game);
    for player in 0..PLAYER_COUNT {
        for (target, control) in bindings.keyboard(player).bindings() {
            if !control.is_keyboard() {
                continue;
            }
            // A menu command of any set runs (`collect_commands`).
            if let crate::input::BindingTarget::Command(command) = target {
                if command_applies(command, game) {
                    lines.add(*control, command_line(command, Modifiers::default()));
                }
                continue;
            }
            let action = target.action();
            if action.is_empty() {
                continue;
            }
            if hotkey::is_shortcut(target) {
                // Player one's are the table's; player two's run too (the shortcuts read
                // players 1 and 2), set in the file only. Its camera's turn R.O.B.'s view as
                // player one's do.
                let robot_view = game.robot_camera
                    && action.intersects(
                        InputAction::ROT_LEFT
                            | InputAction::ROT_RIGHT
                            | InputAction::ROT_UP
                            | InputAction::ROT_DOWN
                            | InputAction::ZOOM_IN
                            | InputAction::ZOOM_OUT,
                    );
                if player == 1
                    && shortcut_reaches(Some(action), 1, game)
                    && action_applies(action, game)
                {
                    lines.add(
                        *control,
                        Line {
                            layer: Modifiers::default(),
                            text: if robot_view {
                                text_with("assign.on_robot", &[&shortcut_table::input_name(action)])
                            } else {
                                shortcut_table::input_name(action)
                            },
                            origin: Origin::Global,
                            source: Source::File,
                            target: if robot_view {
                                Target::Robot
                            } else {
                                Target::Emulator
                            },
                        },
                    );
                }
                continue;
            }
            if action == InputAction::MICROPHONE {
                // The microphone is held from players 1 and 2 (whether the keyboard plays
                // player one beside a pad or not); the window sets player one's key.
                if game.accessories.microphone && player < 2 {
                    lines.add(
                        *control,
                        Line {
                            target: Target::Microphone,
                            ..game_line(
                                text("assign.microphone"),
                                if player == 0 {
                                    Source::Microphone { column: None }
                                } else {
                                    Source::File
                                },
                            )
                        },
                    );
                }
                continue;
            }
            // `sample_player`: player one's NES buttons leave the keyboard beside a pad that
            // plays player one, unless the keyboard plays beside it.
            if (player == 0 && !game.keyboard_plays_player_one) || !game.nes_reaches(player) {
                continue;
            }
            add_nes(
                &mut lines,
                *control,
                Modifiers::default(),
                (action, player),
                Source::Keyboard { player, action },
                &taken,
            );
        }
    }
    for (owner, control, name, source, target) in accessory_triggers(bindings, game) {
        if let (Owner::Keyboard, TriggerControl::Physical(control)) = (owner, control) {
            lines.add(
                control,
                Line {
                    target,
                    ..game_line(name, source)
                },
            );
        }
    }
    for (spot, line) in paddle_and_pachinko(bindings, game) {
        if let Knob::Keyboard(control) = spot {
            lines.add(control, line);
        }
    }
    // RetroArch's slow motion: E held in a game (`Application::frame`).
    if game.in_game && game.retroarch_keys {
        lines.add(
            PhysicalControl::key(zax_platform::input::Key::E as i32),
            game_line(
                text("assign.slow_motion"),
                Source::Fixed("assign.fixed.builtin"),
            ),
        );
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
    /// Whether it has a mapping (its controls are the standard pad's).
    pub standard: bool,
    /// Whether SDL sends its buttons (not a Wii Remote the program reads itself): the
    /// console's fixed buttons and Select + Start come through SDL.
    pub sdl: bool,
    /// The type the bindings keep for it, fixed when it was first seen: the one the editors
    /// file it under ([`super::controls::kept_type`]), whose set it follows.
    pub stored_type: PadType,
    /// Whether it feels its motion (an accelerometer), which a shake can blow with.
    pub shakes: bool,
}

impl PadView {
    /// The column a line of the pad is set in: the pad's own for an exception of it, else its
    /// type's, under the type the editors file it under.
    fn column_of(&self, exception: bool) -> Column {
        Column {
            pad_type: self.stored_type,
            identity: self.column.identity.clone().filter(|_| exception),
        }
    }
}

/// The pad column of `pad` in the game in play.
fn pad_column<'a>(pad: &'a PadView, game: &GameContext) -> PadColumn<'a> {
    PadColumn {
        pad_type: pad.column.pad_type,
        identity: pad.column.identity.as_deref(),
        player: pad.player,
        zapper_ports: game.zapper_ports,
        microphone: game.accessories.microphone,
        pachinko: game.accessories.pachinko,
        paddle: game.accessories.paddle,
        device_standard: Some(pad.standard),
    }
}

/// The table of the shortcuts as `pad` has them in the game in play.
#[must_use]
pub fn pad_table(bindings: &InputBindings, pad: &PadView, game: &GameContext) -> ShortcutTable {
    shortcut_table::table(bindings, Some(&pad_column(pad, game)))
}

/// The name of the layer button of the pads.
#[must_use]
pub fn hotkey_name(button: HotkeyButton) -> String {
    shortcut_table::hotkey_label(button)
}

/// What the pad `pad` does: its shortcuts (alone or with the Hotkey, the moves of the game
/// included), the NES buttons of the player it plays, and what the accessories of the game
/// take on it. Only a pad that plays a player is read
/// ([`crate::input::DesktopInputSource`]), but for the console's fixed buttons, which any
/// mapped pad presses in a game.
#[must_use]
#[allow(clippy::too_many_lines)] // one source after the other, each with its rules
pub fn pad(bindings: &InputBindings, pad: &PadView, game: &GameContext) -> DeviceLines {
    let mut lines = DeviceLines::default();
    let table = pad_table(bindings, pad, game);
    let hotkey = hotkey_name(table.hotkey);
    // The Hotkey is held on a mapped pad; Guide is the menu button of any pad; "None" never
    // is (`hotkey_held_on`).
    let hotkey_works =
        table.hotkey != HotkeyButton::None && (pad.standard || table.hotkey == HotkeyButton::Guide);
    let layer_of = |hotkey: bool| {
        if hotkey {
            Modifiers::HOTKEY
        } else {
            Modifiers::default()
        }
    };
    if let (Some(control), Some(_), true) = (table.hotkey.control(), pad.player, pad.standard) {
        lines.add(
            control,
            Line {
                layer: Modifiers::default(),
                text: text_with(
                    if table.hotkey == HotkeyButton::Guide {
                        "assign.layer_button_any"
                    } else {
                        "assign.layer_button"
                    },
                    &[&hotkey],
                ),
                origin: Origin::Global,
                source: Source::HotkeyButton,
                target: Target::Emulator,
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
    let shortcut_column = |action: Option<InputAction>| {
        pad.column_of(action.is_some_and(|action| {
            pad.column.identity.is_some()
                && exceptions
                    .iter()
                    .any(|(target, _)| *target == crate::input::BindingTarget::of(action))
        }))
    };
    for row in table.rows.iter().filter(|row| row_applies(row, game)) {
        for binding in &row.pad {
            let (needs_hotkey, moved) = if binding.fixed {
                // The console's fixed buttons: read on any mapped pad in a game, moved to
                // Hotkey + button on every pad when a player's pad has that button taken
                // (`console_button`).
                let Some(shortcut) = row.console else {
                    continue;
                };
                // A Wii Remote is the game's in play: only its menu button reaches the
                // interface (`before_frame`).
                let menu_only = !pad.sdl && shortcut != ConsoleShortcut::Menu;
                if !game.in_game || !pad.standard || menu_only {
                    continue;
                }
                let takers = game
                    .console_moved
                    .iter()
                    .find(|(own, _)| *own == shortcut)
                    .map(|(_, takers)| takers.as_slice())
                    .unwrap_or_default();
                let moved = !takers.is_empty();
                // Moved, it runs with the Hotkey held on each pad that has it taken: Guide is
                // held on any pad; another button, on this pad when it is the only one.
                if moved
                    && (table.hotkey == HotkeyButton::None
                        || (table.hotkey != HotkeyButton::Guide
                            && (takers.len() != 1 || pad.player != Some(takers[0]))))
                {
                    continue;
                }
                lines.add(
                    binding.control,
                    Line {
                        layer: layer_of(moved),
                        text: row_name(row, game),
                        origin: if moved { Origin::Game } else { Origin::Global },
                        // The console's fixed buttons are set nowhere.
                        source: Source::Fixed("assign.fixed.console"),
                        target: row_target(row, game),
                    },
                );
                continue;
            } else {
                // The shortcuts read players 1 and 2's pads; the camera's, a pad whose port
                // holds no Zapper.
                let Some(player) = pad.player.filter(|player| *player < 2) else {
                    continue;
                };
                if !shortcut_reaches(row.input, player, game)
                    || (binding.needs_hotkey() && !hotkey_works)
                {
                    continue;
                }
                (binding.needs_hotkey(), binding.moved)
            };
            lines.add(
                binding.control,
                Line {
                    layer: layer_of(needs_hotkey),
                    text: row_name(row, game),
                    origin: if moved { Origin::Game } else { Origin::Global },
                    source: Source::Shortcut {
                        row: row.id.clone(),
                        column: Some(shortcut_column(row.input)),
                    },
                    target: row_target(row, game),
                },
            );
        }
    }
    add_pad_notes(&mut lines, bindings, pad, game, table.hotkey);
    let taken = runner_takes(bindings, game);
    if let Some(player) = pad.player {
        add_pad_set(
            &mut lines,
            bindings,
            pad,
            (player, hotkey_works),
            game,
            &taken,
        );
    }
    add_pad_accessories(&mut lines, bindings, pad, game, &taken);
    lines.sort();
    lines
}

/// What the program does by itself with `pad` in the game: Select + Start opens the menu
/// with its setting, the free left stick click turns the camera to R.O.B., and the Wii
/// Remote's camera aims a Zapper.
fn add_pad_notes(
    lines: &mut DeviceLines,
    bindings: &InputBindings,
    pad: &PadView,
    game: &GameContext,
    hotkey: HotkeyButton,
) {
    if !game.in_game {
        return;
    }
    let identity = pad.column.identity.as_deref().unwrap_or_default();
    // `Handheld::update_combo`, from the pads SDL sends.
    if game.select_start_menu && pad.sdl && pad.standard {
        lines.note(game_line(
            text("assign.select_start_menu"),
            Source::Fixed("assign.fixed.select_start"),
        ));
    }
    // `follow_left_stick`: a player's mapped pad whose left stick click nothing else uses.
    if let (true, Some(player), true) = (game.robot, pad.player, pad.standard && pad.sdl) {
        let click = PhysicalControl::button(zax_platform::input::standard_gamepad::LEFT_STICK);
        let microphone = crate::input::BindingTarget::Action(InputAction::MICROPHONE);
        let bound = bindings.find_gamepad(identity).is_some_and(|set| {
            set.bindings().iter().any(|(target, control)| {
                *target != microphone && control.with_hotkey(false) == click
            })
        });
        let taken = bindings
            .zapper_pad_controls(identity, Some(player), game.zapper_ports)
            .contains(&click);
        if hotkey != HotkeyButton::LeftStick && !bound && !taken {
            lines.add(
                click,
                Line {
                    target: Target::Robot,
                    ..game_line(
                        text("assign.robot_camera"),
                        Source::Fixed("assign.fixed.builtin"),
                    )
                },
            );
        }
    }
    // A shake of any pad that feels it blows into the microphone (`drive_microphone`).
    if game.accessories.microphone && bindings.microphone().shake && pad.shakes {
        lines.note(game_line(
            text("assign.shake_microphone"),
            Source::Microphone { column: None },
        ));
    }
    // A Zapper aimed with this Wii Remote's camera.
    for port in (0..2).filter(|port| game.zapper_ports[*port] && !game.aim_missing[*port]) {
        let slot = ZapperSlot::of_port(port, game.zapper_ports);
        let config = bindings.zapper(slot);
        let aims = match &config.pad {
            PadRef::Player(player) => pad.player == Some(*player),
            PadRef::Pad(own) => own.eq_ignore_ascii_case(identity),
        };
        if config.mode == AimMode::WiiRemote && aims {
            lines.note(accessory_line(
                text("assign.wii_aim"),
                Source::Accessory(slot),
                slot,
                Part::Aim,
            ));
        }
    }
}

/// The bindings of the set of `pad`, which plays `player`: its NES buttons, its microphone,
/// the menu commands bound to it.
fn add_pad_set(
    lines: &mut DeviceLines,
    bindings: &InputBindings,
    pad: &PadView,
    (player, hotkey_works): (usize, bool),
    game: &GameContext,
    taken: &[Taken],
) {
    let exceptions = pad
        .column
        .identity
        .as_deref()
        .map(|identity| bindings.exceptions(identity))
        .unwrap_or_default();
    let layer_of = |hotkey: bool| {
        if hotkey {
            Modifiers::HOTKEY
        } else {
            Modifiers::default()
        }
    };
    let set = pad
        .column
        .identity
        .as_deref()
        .and_then(|identity| bindings.find_gamepad(identity))
        .unwrap_or_else(|| bindings.type_set(pad.column.pad_type));
    let pad_layer = shortcut_table::pad_layer(bindings, &pad_column(pad, game));
    for (target, control) in set.bindings() {
        if !control.is_gamepad() || (control.hotkey && !hotkey_works) {
            continue;
        }
        let layer = layer_of(control.hotkey);
        // A menu command bound to the pad runs (`collect_commands`), moved to Hotkey + control
        // as the shortcuts are when the game takes its control.
        if let crate::input::BindingTarget::Command(command) = target {
            let moved = pad_layer.is_moved(target, *control);
            if (control.hotkey || moved) && !hotkey_works {
                continue;
            }
            if command_applies(command, game) {
                lines.add(
                    *control,
                    command_line(command, layer_of(control.hotkey || moved)),
                );
            }
            continue;
        }
        let action = target.action();
        if action.is_empty() || hotkey::is_shortcut(target) {
            continue;
        }
        if action == InputAction::MICROPHONE {
            // The microphone is held from players 1 and 2.
            if game.accessories.microphone && player < 2 {
                lines.add(
                    *control,
                    Line {
                        layer,
                        text: text("assign.microphone"),
                        origin: Origin::Game,
                        source: Source::Microphone {
                            column: Some(pad.column_of(
                                pad.column.identity.is_some()
                                    && exceptions.iter().any(|(own, _)| {
                                        *own == crate::input::BindingTarget::of(
                                            InputAction::MICROPHONE,
                                        )
                                    }),
                            )),
                        },
                        target: Target::Microphone,
                    },
                );
            }
        } else if game.nes_reaches(player) {
            add_nes(
                lines,
                *control,
                layer,
                (action, player),
                {
                    let column = pad.column_of(
                        pad.column.identity.is_some()
                            && exceptions.iter().any(|(own, _)| own == target),
                    );
                    Source::Pad {
                        pad_type: column.pad_type,
                        exception: column.identity,
                        action,
                    }
                },
                taken,
            );
        }
    }
}

fn add_pad_accessories(
    lines: &mut DeviceLines,
    bindings: &InputBindings,
    pad: &PadView,
    game: &GameContext,
    taken: &[Taken],
) {
    let identity = pad.column.identity.as_deref().unwrap_or_default();
    // The left stick that plays the d-pad (the type's option), where the pad binds nothing
    // else on it; not while it aims a Zapper (`sample_player`).
    if let Some(player) = pad.player.filter(|player| game.nes_reaches(*player)) {
        if !bindings.left_stick_aims_zapper(identity, Some(player), game.zapper_ports) {
            for (half, action) in bindings.left_stick_directions(identity) {
                add_nes(
                    lines,
                    half,
                    Modifiers::default(),
                    (action, player),
                    // The option of the type the bindings keep for the pad.
                    Source::LeftStick {
                        pad_type: pad.stored_type,
                    },
                    taken,
                );
            }
        }
    }
    if !game.in_game {
        return;
    }
    // What each Zapper's stick aims with; the pointer aims for a Zapper whose pad is missing.
    for port in (0..2).filter(|port| game.zapper_ports[*port] && !game.aim_missing[*port]) {
        let slot = ZapperSlot::of_port(port, game.zapper_ports);
        let config = bindings.zapper(slot);
        if !config.aims_with_pad(identity, pad.player) {
            continue;
        }
        for axis in config.axes {
            for control in axis_controls(axis.index) {
                lines.add(
                    control,
                    accessory_line(
                        text("assign.zapper_aim"),
                        Source::Accessory(slot),
                        slot,
                        Part::Aim,
                    ),
                );
            }
        }
    }
    for (spot, line) in paddle_and_pachinko(bindings, game) {
        let control = match spot {
            Knob::Pad { player, control } => {
                if pad.player != Some(player) {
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
            Knob::Mouse(..) | Knob::Keyboard(_) => continue,
        };
        lines.add(control, line);
    }
    for (owner, control, name, source, target) in accessory_triggers(bindings, game) {
        let mine = match &owner {
            Owner::PlayerPad(player) => pad.player == Some(*player),
            Owner::Pad(owner) => owner.eq_ignore_ascii_case(identity),
            Owner::Keyboard | Owner::SystemMouse | Owner::Raw(_) => false,
        };
        if let (true, TriggerControl::Physical(control)) = (mine, control) {
            lines.add(
                control,
                Line {
                    target,
                    ..game_line(name, source)
                },
            );
        }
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
    /// On the pad of player `player`.
    Pad {
        player: usize,
        control: PhysicalControl,
    },
    /// On the keyboard.
    Keyboard(PhysicalControl),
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
#[allow(clippy::too_many_lines)] // the knob, the button, the lever, each with its rules
fn paddle_and_pachinko(bindings: &InputBindings, game: &GameContext) -> Vec<(Knob, Line)> {
    use crate::input::paddle::{knob_button, knob_triggers, KnobSource};
    let mut found = Vec::new();
    if !game.in_game || !(game.accessories.paddle || game.accessories.pachinko) {
        return found;
    }
    let paddle = bindings.paddle();
    let source = Source::Accessory(ZapperSlot::Paddle);
    let line = |key: &str| {
        accessory_line(
            text(key),
            source.clone(),
            ZapperSlot::Paddle,
            part_of_key(key),
        )
    };
    // ABL Pinball's plunger is pulled as the pachinko lever (`expects_lever`).
    let (lever_key, lever_full_key) = if game.abl_pinball {
        ("assign.abl.plunger", "assign.abl.plunger_full")
    } else {
        ("assign.pachinko", "assign.pachinko_full")
    };
    // The knob, which turns the paddle, or pulls the lever when the lever follows it.
    let lever_on_knob = game.accessories.pachinko
        && bindings.pachinko().lever == pachinko::LeverSource::Knob
        && !bindings.pachinko().off;
    let knob_keys: Option<[&str; 2]> = if game.accessories.paddle {
        Some(["assign.paddle_left", "assign.paddle_right"])
    } else if lever_on_knob {
        Some([lever_key, lever_key])
    } else {
        None
    };
    if let Some(keys) = knob_keys {
        match paddle.source {
            KnobSource::Triggers => {
                for (control, key) in knob_triggers().into_iter().zip(keys) {
                    found.push((Knob::Pad { player: 0, control }, line(key)));
                }
            }
            KnobSource::Axis => {
                for control in axis_controls(paddle.axis) {
                    let spot = if paddle.axis_device.is_empty() {
                        Knob::Pad { player: 0, control }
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
            // Nothing chosen in the tab: the default, which its row leaves empty.
            let line = |key: &str| {
                accessory_line(
                    text_with("assign.by_default", &[&text(key)]),
                    source.clone(),
                    ZapperSlot::Paddle,
                    part_of_key(key),
                )
            };
            found.push((
                Knob::Pad {
                    player: 0,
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
            found.push((Knob::Pad { player: 0, control }, line(lever_key)));
        }
        let chosen = slot.has_chosen_actions(slot.mode.family());
        for trigger in slot.actions().of(ZapperAction::Trigger) {
            if let Some(spot) = knob_of_trigger(trigger, slot) {
                found.push((
                    spot,
                    if chosen {
                        line(lever_full_key)
                    } else {
                        accessory_line(
                            text_with("assign.by_default", &[&text(lever_full_key)]),
                            source.clone(),
                            ZapperSlot::Paddle,
                            Part::LeverFull,
                        )
                    },
                ));
            }
        }
    }
    found
}

/// The part of the paddle or the pachinko a line of `key` drives.
fn part_of_key(key: &str) -> Part {
    match key {
        "assign.paddle_left" => Part::KnobLeft,
        "assign.paddle_right" => Part::KnobRight,
        "assign.paddle_button" => Part::PaddleButton,
        "assign.pachinko" | "assign.abl.plunger" => Part::Lever,
        "assign.pachinko_full" | "assign.abl.plunger_full" => Part::LeverFull,
        _ => Part::Knob,
    }
}

/// Where the trigger `trigger` of the paddle's tab is, the tab set as `config`.
fn knob_of_trigger(trigger: &TriggerBinding, config: &ZapperConfig) -> Option<Knob> {
    let owner = owner_of(trigger, config);
    let control = match trigger.control {
        TriggerControl::Physical(control) => control,
        TriggerControl::Mouse(button) => {
            return match owner {
                Owner::Raw(id) => Some(Knob::Mouse(id, mouse_control(button))),
                // The system pointer's buttons, but its middle one: a mouse tab of its own.
                Owner::SystemMouse if button != MOUSE_MIDDLE => Some(Knob::Mouse(
                    SYSTEM_POINTER.to_owned(),
                    mouse_control(button),
                )),
                _ => None,
            };
        }
    };
    match owner {
        // Players 1 and 2's pads are read (`sample_zappers`).
        Owner::PlayerPad(player) if player < 2 => Some(Knob::Pad { player, control }),
        Owner::Pad(identity) => Some(Knob::Device { identity, control }),
        Owner::Keyboard => Some(Knob::Keyboard(control)),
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
            (Self::System, AimMode::System | AimMode::Touch) => true,
            (Self::Raw(id), AimMode::Raw) => raw_device.is_empty() || raw_device == id,
            _ => false,
        }
    }
}

/// What the mouse `mouse` does in the game in play: the accessories' buttons on it, what its
/// motion moves, and the pointer's own camera drag and wheel. Nothing outside a game.
#[must_use]
#[allow(clippy::too_many_lines)] // one accessory after the other, each with its rules
pub fn mouse(bindings: &InputBindings, game: &GameContext, mouse: &MouseView) -> DeviceLines {
    let mut lines = DeviceLines::default();
    if !game.in_game {
        return lines;
    }
    for (owner, control, name, source, target) in accessory_triggers(bindings, game) {
        if let (true, TriggerControl::Mouse(button)) = (mouse.holds(&owner), control) {
            lines.add(
                mouse_control(button),
                Line {
                    target,
                    ..game_line(name, source)
                },
            );
        }
    }
    let motion = |lines: &mut DeviceLines, key: &str, slot: ZapperSlot| {
        lines.add(
            mouse_motion(),
            accessory_line(text(key), Source::Accessory(slot), slot, Part::Aim),
        );
    };
    for port in 0..2 {
        if game.zapper_ports[port] {
            let config = bindings.zapper_of_port(port, game.zapper_ports);
            // The pointer aims for a Zapper whose device is missing.
            let mode = if game.aim_missing[port] {
                AimMode::System
            } else {
                config.mode
            };
            if mouse.aims(mode, &config.raw_device) {
                lines.add(
                    mouse_motion(),
                    accessory_line(
                        text("assign.motion.zapper"),
                        // Aiming for a missing device: no setting of the tab makes it so.
                        if game.aim_missing[port] {
                            Source::Fixed("assign.fixed.aim_missing")
                        } else {
                            Source::Accessory(ZapperSlot::of_port(port, game.zapper_ports))
                        },
                        ZapperSlot::of_port(port, game.zapper_ports),
                        Part::Aim,
                    ),
                );
            }
        }
    }
    if game.snes_mouse || game.other_mouse.is_some() {
        // `ZapperAimer::mouse_motion`: the RawInput device in that mode, else the pointer,
        // with its left and right buttons as they are. Subor's and the UM6578's mice take the
        // same motion (`sample_zappers`).
        let (motion_key, left_key, right_key) = match game.other_mouse.filter(|_| !game.snes_mouse) {
            Some(OtherMouse::Subor) => (
                "assign.motion.subor_mouse",
                "assign.subor_mouse.left",
                "assign.subor_mouse.right",
            ),
            Some(OtherMouse::Ps2) => (
                "assign.motion.ps2_mouse",
                "assign.ps2_mouse.left",
                "assign.ps2_mouse.right",
            ),
            None => (
                "assign.motion.snes_mouse",
                "assign.snes_mouse.left",
                "assign.snes_mouse.right",
            ),
        };
        let config = bindings.zapper(ZapperSlot::Mouse);
        let mode = if config.mode == AimMode::Raw {
            AimMode::Raw
        } else {
            AimMode::System
        };
        if mouse.aims(mode, &config.raw_device) {
            motion(&mut lines, motion_key, ZapperSlot::Mouse);
            for (button, key, part) in [
                (MOUSE_LEFT, left_key, Part::MouseLeft),
                (MOUSE_RIGHT, right_key, Part::MouseRight),
            ] {
                lines.add(
                    mouse_control(button),
                    accessory_line(
                        text(key),
                        Source::Accessory(ZapperSlot::Mouse),
                        ZapperSlot::Mouse,
                        part,
                    ),
                );
            }
        }
    }
    // The pointer turns the camera by a left drag and zooms by the wheel, in any game
    // (`handle_camera_input`), off the interface.
    if *mouse == MouseView::System {
        lines.add(
            mouse_control(MOUSE_LEFT),
            game_line(
                text(if game.head_on {
                    "assign.picture_drag"
                } else {
                    "assign.camera_drag"
                }),
                Source::Fixed("assign.fixed.builtin"),
            ),
        );
        if !game.head_on {
            lines.add(
                mouse_wheel(),
                game_line(
                    text("assign.camera_wheel"),
                    Source::Fixed("assign.fixed.builtin"),
                ),
            );
        }
    }
    if game.tablet && bindings.tablet() && *mouse == MouseView::System {
        motion(&mut lines, "assign.motion.tablet", ZapperSlot::Mouse);
        // MesenCE: the pen touches with the mouse's left button.
        lines.add(
            mouse_control(MOUSE_LEFT),
            accessory_line(
                text("assign.tablet_touch"),
                Source::Accessory(ZapperSlot::Mouse),
                ZapperSlot::Mouse,
                Part::PenTouch,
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

// ------------------------------------------------------------------ the console's side

/// The NES pad's buttons, in the order the reverse view draws them.
pub const NES_BUTTONS: [InputAction; 8] = [
    InputAction::UP,
    InputAction::DOWN,
    InputAction::LEFT,
    InputAction::RIGHT,
    InputAction::SELECT,
    InputAction::START,
    InputAction::B,
    InputAction::A,
];

/// The "control" of the NES button `button` in a reverse [`DeviceLines`].
#[must_use]
pub fn nes_control(button: InputAction) -> PhysicalControl {
    let index = NES_BUTTONS
        .iter()
        .position(|own| *own == button)
        .unwrap_or_default();
    PhysicalControl::button(i32::try_from(index).unwrap_or_default())
}

/// One real device, as the reverse view reads it: its name, its lines, and how its controls
/// are named.
pub struct ConsoleDevice<'a> {
    /// The device's name ("Keyboard", "Xbox pad (player 1)").
    pub name: String,
    /// What it does ([`keyboard`], [`pad`], [`mouse`]).
    pub lines: &'a DeviceLines,
    /// The name of one of its controls.
    pub label: &'a dyn Fn(PhysicalControl) -> String,
}

/// A part of the console's side besides the NES pads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConsoleGroup {
    /// An accessory of the game, by its tab.
    Accessory(ZapperSlot),
    /// The Famicom's microphone.
    Microphone,
    /// R.O.B.
    Robot,
    /// The game's barcode reader (lot BARCODE).
    Barcode,
    /// The game's keyboard (lot KEYBOARDS).
    Keyboard,
    /// The emulator: shortcuts, commands, the camera.
    Emulator,
}

/// The reverse view (owner request, 2026-12-09): the console's devices, each with the real
/// controls that drive it now.
/// What a part of the console's side does ("Zapper: trigger"), and the real controls that do it.
pub type ConsolePart = (String, Vec<Line>);

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ConsoleView {
    /// Each player's NES pad, its buttons as [`nes_control`]s, each line "device: control".
    pub players: Vec<(usize, DeviceLines)>,
    /// The other parts, each with what it does ("Zapper: trigger") and the real controls.
    pub groups: Vec<(ConsoleGroup, Vec<ConsolePart>)>,
    /// The same, for the pictures: each part of a device as its [`Part::control`], each line
    /// "device: control".
    pub pictures: Vec<(ConsoleGroup, DeviceLines)>,
}

/// The reverse view of `devices`: every line of every device, gathered by what it acts on.
/// `players` are the NES pads always shown (the ports, the four players' adapter's).
#[must_use]
pub fn console_view(devices: &[ConsoleDevice<'_>], players: usize) -> ConsoleView {
    let mut view = ConsoleView {
        players: (0..players)
            .map(|player| (player, DeviceLines::default()))
            .collect(),
        groups: Vec::new(),
        pictures: Vec::new(),
    };
    for device in devices {
        let entries = device
            .lines
            .controls
            .iter()
            .flat_map(|entry| {
                entry
                    .lines
                    .iter()
                    .map(move |line| (Some(entry.control), line))
            })
            .chain(device.lines.notes.iter().map(|line| (None, line)));
        for (control, line) in entries {
            let place = match control {
                Some(control) => format!("{} : {}", device.name, (device.label)(control)),
                None => device.name.clone(),
            };
            let reverse = Line {
                text: place,
                ..line.clone()
            };
            if let Target::AccessoryNes { slot, part, .. } = line.target {
                add_to_group(
                    &mut view,
                    ConsoleGroup::Accessory(slot),
                    &line.text,
                    reverse.clone(),
                );
                add_to_picture(
                    &mut view,
                    ConsoleGroup::Accessory(slot),
                    part,
                    reverse.clone(),
                );
            }
            match line.target {
                Target::Nes { player, buttons }
                | Target::AccessoryNes {
                    player, buttons, ..
                } => {
                    if !view.players.iter().any(|(own, _)| *own == player) {
                        view.players.push((player, DeviceLines::default()));
                        view.players.sort_by_key(|(own, _)| *own);
                    }
                    let Some((_, pad)) = view.players.iter_mut().find(|(own, _)| *own == player)
                    else {
                        continue;
                    };
                    for button in NES_BUTTONS
                        .into_iter()
                        .filter(|button| buttons.contains(*button))
                    {
                        // A control that presses several buttons says so.
                        let pressed_alone =
                            buttons == button && matches!(line.target, Target::Nes { .. });
                        let reverse = if pressed_alone {
                            reverse.clone()
                        } else {
                            Line {
                                text: format!("{} ({})", reverse.text, line.text),
                                ..reverse.clone()
                            }
                        };
                        pad.add(nes_control(button), reverse);
                    }
                }
                Target::Accessory(slot, part) => {
                    add_to_group(
                        &mut view,
                        ConsoleGroup::Accessory(slot),
                        &line.text,
                        reverse.clone(),
                    );
                    add_to_picture(&mut view, ConsoleGroup::Accessory(slot), part, reverse);
                }
                Target::Microphone => {
                    add_to_group(
                        &mut view,
                        ConsoleGroup::Microphone,
                        &line.text,
                        reverse.clone(),
                    );
                    // The device's one spot: what it does is in the line.
                    let reverse = Line {
                        text: format!("{} ({})", reverse.text, line.text),
                        ..reverse
                    };
                    add_to_picture(&mut view, ConsoleGroup::Microphone, Part::Other, reverse);
                }
                Target::Keyboard => {
                    add_to_group(
                        &mut view,
                        ConsoleGroup::Keyboard,
                        &line.text,
                        reverse.clone(),
                    );
                    let reverse = Line {
                        text: format!("{} ({})", reverse.text, line.text),
                        ..reverse
                    };
                    add_to_picture(&mut view, ConsoleGroup::Keyboard, Part::Other, reverse);
                }
                Target::Barcode => {
                    add_to_group(
                        &mut view,
                        ConsoleGroup::Barcode,
                        &line.text,
                        reverse.clone(),
                    );
                    let reverse = Line {
                        text: format!("{} ({})", reverse.text, line.text),
                        ..reverse
                    };
                    add_to_picture(&mut view, ConsoleGroup::Barcode, Part::Other, reverse);
                }
                Target::Robot => {
                    add_to_group(&mut view, ConsoleGroup::Robot, &line.text, reverse.clone());
                    let reverse = Line {
                        text: format!("{} ({})", reverse.text, line.text),
                        ..reverse
                    };
                    add_to_picture(&mut view, ConsoleGroup::Robot, Part::Other, reverse);
                }
                Target::Emulator => {
                    add_to_group(&mut view, ConsoleGroup::Emulator, &line.text, reverse);
                }
            }
        }
    }
    for (_, pad) in &mut view.players {
        pad.sort();
    }
    for (_, picture) in &mut view.pictures {
        picture.sort();
    }
    for (_, parts) in &mut view.groups {
        for (_, lines) in parts {
            lines.sort_by_key(|line| (line.layer, line.origin));
        }
    }
    // The game's devices first, the emulator last.
    view.groups.sort_by_key(|(group, _)| match group {
        ConsoleGroup::Accessory(slot) => (0, slot.index()),
        ConsoleGroup::Microphone => (1, 0),
        ConsoleGroup::Barcode => (1, 1),
        ConsoleGroup::Keyboard => (1, 2),
        ConsoleGroup::Robot => (2, 0),
        ConsoleGroup::Emulator => (3, 0),
    });
    view
}

fn add_to_picture(view: &mut ConsoleView, group: ConsoleGroup, part: Part, line: Line) {
    if let Some((_, picture)) = view.pictures.iter_mut().find(|(own, _)| *own == group) {
        picture.add(part.control(), line);
    } else {
        let mut picture = DeviceLines::default();
        picture.add(part.control(), line);
        view.pictures.push((group, picture));
    }
}

fn add_to_group(view: &mut ConsoleView, group: ConsoleGroup, what: &str, line: Line) {
    let index = if let Some(index) = view.groups.iter().position(|(own, _)| *own == group) {
        index
    } else {
        view.groups.push((group, Vec::new()));
        view.groups.len() - 1
    };
    let parts = &mut view.groups[index].1;
    let part = if let Some(part) = parts.iter().position(|(own, _)| own == what) {
        part
    } else {
        parts.push((what.to_owned(), Vec::new()));
        parts.len() - 1
    };
    if !parts[part].1.contains(&line) {
        parts[part].1.push(line);
    }
}
