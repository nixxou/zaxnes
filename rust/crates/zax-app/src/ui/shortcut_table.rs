//! Every shortcut of the program in one table (lot CONTROLLER, phase P4): what the "Raccourcis"
//! section of the Contrôles window shows, a keyboard column and a pad column, by group.
//!
//! Three systems hold shortcuts, and the table reads them all without changing where they are
//! kept:
//!
//! - the **menu shortcuts** ([`menu_shortcuts`]): a command on a key with Control, Alt or
//!   Shift; the layout's defaults and what the player rebound (`ui.shortcuts`);
//! - the **actions of the bindings** ([`InputAction`]'s hotkeys and camera movements): a key of
//!   player one's keyboard set and a control of the pad's set, alone or with the pad's Hotkey
//!   button (`input.json`), plus the keys the input layer always reads (Tab, Page Up...);
//! - the **console's fixed pad buttons** ([`ConsoleShortcut`]): Guide, the default view, 2D,
//!   the camera memory.
//!
//! A row may be backed by more than one of them (the default view is a menu command and a
//! console button). The pad column is that of one pad type, or of one pad with its exceptions,
//! and says which shortcuts the Zappers of the game in play move to Hotkey + control.

use zax_platform::input::{labels, Key, PadType, PhysicalControl};

use super::commands::UiCommand;
use super::menu_shortcuts::{self, Action, Chord, ShortcutCommand};
use super::strings;
use crate::emulation::commands::Command;
use crate::input::hotkey::{ConsoleShortcut, HotkeyButton, HotkeyStatus, MenuRule, PadLayer};
use crate::input::input_action::{self, InputAction};
use crate::input::{BindingTarget, InputBindings};

/// The groups of the page, in its order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ShortcutGroup {
    /// The game: pause, reset, the menus, the cheats, the movie.
    Game,
    /// Speed and time: fast forward, rewind, frame by frame.
    Speed,
    /// The 3D camera.
    Camera,
    /// The save states.
    States,
    /// The window and the application.
    Window,
    /// The VS. System cabinet: coins and service.
    VsCabinet,
}

impl ShortcutGroup {
    /// Every group, in the order of the page.
    pub const ALL: [Self; 6] = [
        Self::Game,
        Self::Speed,
        Self::Camera,
        Self::States,
        Self::Window,
        Self::VsCabinet,
    ];

    /// The stable name of the group.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Game => "game",
            Self::Speed => "speed",
            Self::Camera => "camera",
            Self::States => "states",
            Self::Window => "window",
            Self::VsCabinet => "vs",
        }
    }

    /// The title of the group, in the language in force.
    #[must_use]
    pub fn title(self) -> String {
        strings::get(&format!("shortcuts.group.{}", self.key()))
    }
}

/// How a shortcut is used.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Activation {
    /// It acts once, on the press.
    Press,
    /// It acts as long as it is held.
    Hold,
}

/// One keyboard binding of a shortcut.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyboardBinding {
    /// How it is spelled, in the language in force.
    pub text: String,
    /// The key and its modifiers, for a menu shortcut.
    pub chord: Option<Chord>,
    /// The key of player one's keyboard set, for an action of the bindings.
    pub control: Option<PhysicalControl>,
    /// Whether the key is one the program always reads, which cannot be changed.
    pub fixed: bool,
}

/// One pad binding of a shortcut.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PadBinding {
    /// The control as it is bound: alone, or with the Hotkey ([`PhysicalControl::hotkey`]).
    pub control: PhysicalControl,
    /// Whether a Zapper of the game in play has the control, which moves the shortcut to
    /// Hotkey + control in that game.
    pub moved: bool,
    /// Whether the button is one the console interface always reads, which cannot be changed.
    pub fixed: bool,
}

impl PadBinding {
    /// Whether the shortcut needs the Hotkey button held, as things stand: bound with it, or
    /// moved.
    #[must_use]
    pub const fn needs_hotkey(&self) -> bool {
        self.control.hotkey || self.moved
    }

    /// How the binding is spelled: the control, after the Hotkey button when it needs it.
    #[must_use]
    pub fn text(&self, hotkey: HotkeyButton) -> String {
        let control = labels::of(self.control.plain());
        if self.needs_hotkey() {
            format!("{} + {control}", hotkey_label(hotkey))
        } else {
            control
        }
    }
}

/// The name of the Hotkey button `button`.
#[must_use]
pub fn hotkey_label(button: HotkeyButton) -> String {
    strings::get(&format!("shortcuts.hotkey.{}", button.key()))
}

/// One shortcut.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShortcutRow {
    /// The stable identity of the row.
    pub id: String,
    /// Its group.
    pub group: ShortcutGroup,
    /// Its name, in the language in force.
    pub name: String,
    /// The menu command behind it, if it has one: its keys are `ui.shortcuts`'.
    pub menu: Option<Action>,
    /// The action of the bindings behind it, if it has one: its key and its pad control are
    /// the binding sets'.
    pub input: Option<InputAction>,
    /// The console's fixed pad button behind it, if it has one.
    pub console: Option<ConsoleShortcut>,
    /// Its keys.
    pub keyboard: Vec<KeyboardBinding>,
    /// Its pad controls.
    pub pad: Vec<PadBinding>,
    /// Whether it acts on the press or while held.
    pub activation: Activation,
    /// Whether its keys can be changed.
    pub keyboard_editable: bool,
    /// Whether its pad control can be changed.
    pub pad_editable: bool,
}

impl ShortcutRow {
    /// Whether the shortcut is moved to Hotkey + control in the game in play.
    #[must_use]
    pub fn moved(&self) -> bool {
        self.pad.iter().any(|binding| binding.moved)
    }

    /// Whether the row answers to the search `query` (its name or one of its bindings, whatever
    /// the case); an empty query finds every row.
    #[must_use]
    pub fn matches(&self, query: &str, hotkey: HotkeyButton) -> bool {
        let query = query.trim().to_lowercase();
        query.is_empty()
            || self.name.to_lowercase().contains(&query)
            || self
                .keyboard
                .iter()
                .any(|binding| binding.text.to_lowercase().contains(&query))
            || self
                .pad
                .iter()
                .any(|binding| binding.text(hotkey).to_lowercase().contains(&query))
    }
}

/// The pad whose column the table shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PadColumn<'a> {
    /// The type of the pad: its set is shown when `identity` is none ("every pad of this
    /// type").
    pub pad_type: PadType,
    /// One precise pad: its set, with its exceptions, is shown ("this pad only").
    pub identity: Option<&'a str>,
    /// The player the pad plays, if it plays one: which Zappers it serves depends on it.
    pub player: Option<usize>,
    /// Which ports of the game in play hold a Zapper (none outside a game).
    pub zapper_ports: [bool; 2],
    /// Lot MIC: whether the game in play reads the Famicom's microphone, whose held action then
    /// takes its pad control as a Zapper's trigger does.
    pub microphone: bool,
    /// Whether the game in play is made for the pachinko controller, whose lever then takes
    /// player one's right trigger.
    pub pachinko: bool,
    /// Whether the game in play has the Arkanoid paddle, whose knob then takes player one's
    /// L2 and R2 (by default).
    pub paddle: bool,
    /// Whether the connected pad itself has a mapping, which gives it the console's fixed
    /// buttons; none: as its type has (a column of the type).
    pub device_standard: Option<bool>,
}

impl PadColumn<'_> {
    /// The column of the pad type `pad_type`, outside any game.
    #[must_use]
    pub const fn of_type(pad_type: PadType) -> Self {
        Self {
            pad_type,
            identity: None,
            player: None,
            zapper_ports: [false, false],
            microphone: false,
            pachinko: false,
            paddle: false,
            device_standard: None,
        }
    }
}

/// The whole page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShortcutTable {
    /// The rows, group after group ([`ShortcutGroup::ALL`]).
    pub rows: Vec<ShortcutRow>,
    /// The Hotkey button of the pads.
    pub hotkey: HotkeyButton,
    /// Whether a shortcut is moved to Hotkey + control in the game in play.
    pub moved: bool,
    /// How the console menu opens on Guide, as things stand.
    pub menu_rule: MenuRule,
}

impl ShortcutTable {
    /// The rows of `group`.
    pub fn group(&self, group: ShortcutGroup) -> impl Iterator<Item = &ShortcutRow> {
        self.rows.iter().filter(move |row| row.group == group)
    }

    /// The row named `id`.
    #[must_use]
    pub fn row(&self, id: &str) -> Option<&ShortcutRow> {
        self.rows.iter().find(|row| row.id == id)
    }

    /// The row of the action `action` of the bindings.
    #[must_use]
    pub fn input_row(&self, action: InputAction) -> Option<&ShortcutRow> {
        self.rows.iter().find(|row| row.input == Some(action))
    }

    /// The row of the console's fixed button `shortcut`.
    #[must_use]
    pub fn console_row(&self, shortcut: ConsoleShortcut) -> Option<&ShortcutRow> {
        self.rows.iter().find(|row| row.console == Some(shortcut))
    }

    /// The rows the search `query` finds.
    #[must_use]
    pub fn search(&self, query: &str) -> Vec<&ShortcutRow> {
        self.rows
            .iter()
            .filter(|row| row.matches(query, self.hotkey))
            .collect()
    }
}

/// The actions of the bindings that are shortcuts, in the order of the page, with their group
/// and how they are used.
/// The Famicom microphone's held action is not one: the Accessories section binds it
/// ([`microphone_row`]).
pub const INPUT_SHORTCUTS: [(InputAction, ShortcutGroup, Activation); 15] = [
    (InputAction::MENU, ShortcutGroup::Game, Activation::Press),
    (
        InputAction::SOFT_RESET,
        ShortcutGroup::Game,
        Activation::Press,
    ),
    (
        InputAction::FAST_FORWARD,
        ShortcutGroup::Speed,
        Activation::Hold,
    ),
    (
        InputAction::ROLL_BACK,
        ShortcutGroup::Speed,
        Activation::Press,
    ),
    (
        InputAction::ROT_LEFT,
        ShortcutGroup::Camera,
        Activation::Hold,
    ),
    (
        InputAction::ROT_RIGHT,
        ShortcutGroup::Camera,
        Activation::Hold,
    ),
    (InputAction::ROT_UP, ShortcutGroup::Camera, Activation::Hold),
    (
        InputAction::ROT_DOWN,
        ShortcutGroup::Camera,
        Activation::Hold,
    ),
    (
        InputAction::ZOOM_IN,
        ShortcutGroup::Camera,
        Activation::Hold,
    ),
    (
        InputAction::ZOOM_OUT,
        ShortcutGroup::Camera,
        Activation::Hold,
    ),
    (
        InputAction::QUICK_SAVE,
        ShortcutGroup::States,
        Activation::Press,
    ),
    (
        InputAction::QUICK_LOAD,
        ShortcutGroup::States,
        Activation::Press,
    ),
    (
        InputAction::COIN_1,
        ShortcutGroup::VsCabinet,
        Activation::Press,
    ),
    (
        InputAction::COIN_2,
        ShortcutGroup::VsCabinet,
        Activation::Press,
    ),
    (
        InputAction::SERVICE,
        ShortcutGroup::VsCabinet,
        Activation::Press,
    ),
];

/// The keys the input layer always reads for player one beside the bindings
/// (`DesktopInputSource::fixed_keys`): the key, whether right Control is held with it, and the
/// action.
pub const FIXED_KEYS: [(Key, bool, InputAction); 7] = [
    (Key::Tab, false, InputAction::FAST_FORWARD),
    (Key::PageUp, false, InputAction::ZOOM_IN),
    (Key::PageDown, false, InputAction::ZOOM_OUT),
    (Key::Left, true, InputAction::ROT_LEFT),
    (Key::Right, true, InputAction::ROT_RIGHT),
    (Key::Up, true, InputAction::ROT_UP),
    (Key::Down, true, InputAction::ROT_DOWN),
];

/// The group of the menu command `command`.
#[must_use]
pub const fn group_of(command: ShortcutCommand) -> ShortcutGroup {
    match command {
        ShortcutCommand::Host(command) => match command {
            Command::PauseResume
            | Command::Reset
            | Command::SoftReset
            | Command::PreviousCheat
            | Command::NextCheat
            | Command::ToggleCheat
            | Command::RobPutBack
            | Command::ToggleMovieRecording
            | Command::AnnotateMovie => ShortcutGroup::Game,
            Command::FrameBack
            | Command::FrameAdvance
            | Command::FastForward
            | Command::Rollback => ShortcutGroup::Speed,
            Command::ToggleTwoDimensional | Command::ResetView | Command::ToggleRobotCamera => {
                ShortcutGroup::Camera
            }
            Command::SaveSlot
            | Command::LoadSlot
            | Command::QuickSave
            | Command::QuickLoad
            | Command::SaveCurrentSlot
            | Command::LoadCurrentSlot
            | Command::PreviousSlot
            | Command::NextSlot => ShortcutGroup::States,
            Command::InsertCoin1 | Command::InsertCoin2 | Command::VsService => {
                ShortcutGroup::VsCabinet
            }
            _ => ShortcutGroup::Window,
        },
        ShortcutCommand::Ui(command) => match command {
            UiCommand::ToggleConsole => ShortcutGroup::Game,
            UiCommand::SaveStates | UiCommand::LoadStates => ShortcutGroup::States,
            _ => ShortcutGroup::Window,
        },
    }
}

/// The console's fixed button that does what the menu command `command` does.
#[must_use]
pub const fn console_of(command: ShortcutCommand) -> Option<ConsoleShortcut> {
    match command {
        ShortcutCommand::Ui(UiCommand::ToggleConsole) => Some(ConsoleShortcut::Menu),
        ShortcutCommand::Host(Command::ResetView) => Some(ConsoleShortcut::DefaultView),
        ShortcutCommand::Host(Command::ToggleTwoDimensional) => {
            Some(ConsoleShortcut::TwoDimensional)
        }
        _ => None,
    }
}

/// The name of the action `action` of the bindings, in the language in force.
#[must_use]
pub fn input_name(action: InputAction) -> String {
    strings::get(&format!("shortcuts.name.{}", input_action::name_of(action)))
}

/// The Hotkey layer of the pad of `pad` in the game in play, without its Hotkey held: which of
/// its shortcuts the game's accessories move to Hotkey + control.
#[must_use]
pub fn pad_layer(bindings: &InputBindings, pad: &PadColumn<'_>) -> PadLayer {
    PadSide::new(bindings, Some(pad)).layer
}

/// What the pad column is read from.
struct PadSide<'a> {
    /// The set shown, none without a pad column.
    set: Option<&'a crate::input::BindingSet>,
    /// The Hotkey layer of the pad: which shortcuts the Zappers of the game move.
    layer: PadLayer,
    /// Whether the pad has a mapping, and with it the console's fixed buttons.
    standard: bool,
    /// Whether the console's face buttons go by their places.
    by_position: bool,
}

impl<'a> PadSide<'a> {
    fn new(bindings: &'a InputBindings, pad: Option<&PadColumn<'_>>) -> Self {
        let set = pad.map(|pad| {
            pad.identity
                .and_then(|identity| bindings.find_gamepad(identity))
                .unwrap_or_else(|| bindings.type_set(pad.pad_type))
        });
        let standard =
            pad.is_none_or(|pad| pad.device_standard.unwrap_or(pad.pad_type.is_standard()));
        let by_position = bindings.console_buttons_by_position();
        let console: Vec<PhysicalControl> = ConsoleShortcut::ALL
            .into_iter()
            .filter(|shortcut| standard && *shortcut != ConsoleShortcut::Menu)
            .map(|shortcut| shortcut.control(by_position))
            .collect();
        let taken = pad.map_or_else(Vec::new, |pad| {
            let mut taken = bindings.zapper_pad_controls(
                pad.identity.unwrap_or(""),
                pad.player,
                pad.zapper_ports,
            );
            if pad.microphone {
                for control in crate::input::microphone::taken_controls(set) {
                    if !taken.contains(&control) {
                        taken.push(control);
                    }
                }
            }
            if pad.paddle {
                for control in crate::input::paddle::taken_controls(bindings.paddle(), pad.player) {
                    if !taken.contains(&control) {
                        taken.push(control);
                    }
                }
            }
            if pad.pachinko {
                let config = bindings.pachinko();
                for control in crate::input::pachinko::taken_controls(config, pad.player) {
                    if !taken.contains(&control) {
                        taken.push(control);
                    }
                }
            }
            taken
        });
        Self {
            set,
            layer: PadLayer::new(set, &console, false, taken),
            standard,
            by_position,
        }
    }

    /// The pad binding of the console's fixed button `shortcut`.
    fn console_binding(&self, shortcut: ConsoleShortcut) -> PadBinding {
        let control = shortcut.control(self.by_position);
        PadBinding {
            control,
            moved: shortcut != ConsoleShortcut::Menu && self.layer.is_taken(control),
            fixed: true,
        }
    }
}

/// The rows of the menu shortcuts, with the console's fixed button that does the same.
fn menu_rows(side: &PadSide<'_>) -> Vec<ShortcutRow> {
    menu_shortcuts::actions()
        .into_iter()
        .map(|action| {
            let console = console_of(action.command).filter(|_| side.standard);
            ShortcutRow {
                id: action.key(),
                group: group_of(action.command),
                name: action.label(),
                menu: Some(action),
                input: None,
                console,
                keyboard: menu_shortcuts::chords_of(action)
                    .into_iter()
                    .map(|chord| KeyboardBinding {
                        text: menu_shortcuts::chord_text(chord),
                        chord: Some(chord),
                        control: None,
                        fixed: false,
                    })
                    .collect(),
                pad: console
                    .map(|shortcut| side.console_binding(shortcut))
                    .into_iter()
                    .collect(),
                activation: Activation::Press,
                keyboard_editable: true,
                pad_editable: false,
            }
        })
        .collect()
}

/// The keys of the action `action` of the bindings: player one's, then the fixed ones.
fn input_keys(bindings: &InputBindings, action: InputAction) -> Vec<KeyboardBinding> {
    let mut keyboard: Vec<KeyboardBinding> = Vec::new();
    let key = bindings.keyboard(0).get_action(action);
    if key.is_bound() {
        keyboard.push(KeyboardBinding {
            text: labels::of(key),
            chord: None,
            control: Some(key),
            fixed: false,
        });
    }
    for (fixed, right_control, _) in FIXED_KEYS.into_iter().filter(|(_, _, own)| *own == action) {
        let control = PhysicalControl::key(fixed.code());
        let label = labels::of(control);
        let held = labels::of(PhysicalControl::key(Key::ControlRight.code()));
        keyboard.push(KeyboardBinding {
            text: if right_control {
                format!("{held}+{label}")
            } else {
                label
            },
            chord: None,
            control: Some(control),
            fixed: true,
        });
    }
    keyboard
}

/// The row of the action `action` of the bindings.
fn input_row(
    bindings: &InputBindings,
    side: &PadSide<'_>,
    (action, group, activation): (InputAction, ShortcutGroup, Activation),
) -> ShortcutRow {
    let target = BindingTarget::of(action);
    let control = side
        .set
        .map_or(PhysicalControl::NONE, |set| set.get(&target));
    let pad = control.is_bound().then(|| PadBinding {
        control,
        moved: side.layer.is_moved(&target, control),
        fixed: false,
    });
    ShortcutRow {
        id: format!("input:{}", input_action::name_of(action)),
        group,
        name: input_name(action),
        menu: None,
        input: Some(action),
        console: None,
        keyboard: input_keys(bindings, action),
        pad: pad.into_iter().collect(),
        activation,
        keyboard_editable: true,
        pad_editable: side.set.is_some(),
    }
}

/// The rows of the actions of the bindings.
fn input_rows(bindings: &InputBindings, side: &PadSide<'_>) -> Vec<ShortcutRow> {
    INPUT_SHORTCUTS
        .into_iter()
        .map(|shortcut| input_row(bindings, side, shortcut))
        .collect()
}

/// Lot MIC: the row of the Famicom microphone's held action, its key and its pad control in the
/// column of `pad`, for the Accessories section (owner request: it is bound there, as a
/// Zapper's actions are, not among the shortcuts).
#[must_use]
pub fn microphone_row(bindings: &InputBindings, pad: Option<&PadColumn<'_>>) -> ShortcutRow {
    let side = PadSide::new(bindings, pad);
    input_row(
        bindings,
        &side,
        (
            InputAction::MICROPHONE,
            ShortcutGroup::Game,
            Activation::Hold,
        ),
    )
}

/// The rows of the console's fixed buttons no menu command stands for.
fn console_rows(side: &PadSide<'_>) -> Vec<ShortcutRow> {
    [ConsoleShortcut::HeadOn, ConsoleShortcut::CameraMemory]
        .into_iter()
        .filter(|_| side.standard)
        .map(|shortcut| ShortcutRow {
            id: shortcut.key().to_owned(),
            group: ShortcutGroup::Camera,
            name: strings::get(&format!("shortcuts.name.{}", shortcut.key())),
            menu: None,
            input: None,
            console: Some(shortcut),
            keyboard: Vec::new(),
            pad: vec![side.console_binding(shortcut)],
            activation: Activation::Hold,
            keyboard_editable: false,
            pad_editable: false,
        })
        .collect()
}

/// The table of every shortcut: the keys in force, and the pad column of `pad` (none: no pad
/// column but the console's fixed buttons of the desktop).
#[must_use]
pub fn table(bindings: &InputBindings, pad: Option<&PadColumn<'_>>) -> ShortcutTable {
    let side = PadSide::new(bindings, pad);
    let mut rows = menu_rows(&side);
    rows.extend(input_rows(bindings, &side));
    rows.extend(console_rows(&side));
    // Group after group, each in the order above.
    let mut ordered: Vec<ShortcutRow> = Vec::with_capacity(rows.len());
    for group in ShortcutGroup::ALL {
        ordered.extend(rows.iter().filter(|row| row.group == group).cloned());
    }
    let hotkey = bindings.hotkey_button();
    let status = HotkeyStatus {
        held: false,
        combined: false,
        combos: side.layer.has_combos(),
        moved: side.layer.has_moves(),
    };
    ShortcutTable {
        rows: ordered,
        hotkey,
        moved: side.layer.has_moves(),
        menu_rule: MenuRule::of(hotkey == HotkeyButton::Guide, status),
    }
}
