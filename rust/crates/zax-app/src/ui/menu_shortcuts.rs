//! The fixed shortcuts of the menu (SPEC-10 REQ-UI-204, Q-030): which key, with which
//! modifiers, runs which command.

use zax_platform::input::Key;

use super::commands::UiCommand;
use super::keys;
use super::strings;
use crate::emulation::commands::{Command, CommandArgs};
pub use crate::input::key_layout::{layout, set_layout, KeyLayout};
use crate::persistence::save_slots::EXPOSED_SLOT_COUNT;

/// The modifier keys a shortcut asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ShortcutModifiers {
    /// Control is held.
    pub control: bool,
    /// Shift is held.
    pub shift: bool,
    /// Alt is held.
    pub alt: bool,
}

impl ShortcutModifiers {
    /// No modifier.
    pub const NONE: Self = Self {
        control: false,
        shift: false,
        alt: false,
    };
    /// Control only.
    pub const CONTROL: Self = Self {
        control: true,
        shift: false,
        alt: false,
    };
    /// Shift only.
    pub const SHIFT: Self = Self {
        control: false,
        shift: true,
        alt: false,
    };
    /// Alt only.
    pub const ALT: Self = Self {
        control: false,
        shift: false,
        alt: true,
    };
}

/// What a shortcut runs: a command of the host's model or one the interface owns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShortcutCommand {
    /// A command of the host.
    Host(Command),
    /// A command of the interface.
    Ui(UiCommand),
}

impl ShortcutCommand {
    /// The stable name of the command.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Host(command) => command.name(),
            Self::Ui(command) => command.name(),
        }
    }
}

/// One fixed shortcut.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuShortcut {
    /// The key, as a physical position.
    pub key: Key,
    /// The modifiers that must be held, exactly.
    pub modifiers: ShortcutModifiers,
    /// The command it runs.
    pub command: ShortcutCommand,
    /// Its argument.
    pub args: CommandArgs,
    /// How the menu spells it.
    pub text: String,
}

/// The keys of the ten exposed slots, `F1` to `F10`.
pub const SLOT_KEYS: [Key; EXPOSED_SLOT_COUNT] = [
    Key::F1,
    Key::F2,
    Key::F3,
    Key::F4,
    Key::F5,
    Key::F6,
    Key::F7,
    Key::F8,
    Key::F9,
    Key::F10,
];

/// The shortcuts of both layouts.
fn common() -> Vec<MenuShortcut> {
    let shortcut = |key, modifiers, command, text: &str| MenuShortcut {
        key,
        modifiers,
        command,
        args: CommandArgs::default(),
        text: text.to_owned(),
    };
    let host = ShortcutCommand::Host;
    let mut list = vec![
        shortcut(
            Key::O,
            ShortcutModifiers::CONTROL,
            host(Command::OpenRom),
            "Ctrl+O",
        ),
        shortcut(
            Key::P,
            ShortcutModifiers::NONE,
            host(Command::PauseResume),
            "P",
        ),
        shortcut(
            Key::R,
            ShortcutModifiers::CONTROL,
            host(Command::Reset),
            "Ctrl+R",
        ),
        shortcut(
            Key::J,
            ShortcutModifiers::NONE,
            host(Command::FrameBack),
            "J",
        ),
        shortcut(
            Key::K,
            ShortcutModifiers::NONE,
            host(Command::FrameAdvance),
            "K",
        ),
        shortcut(
            Key::F11,
            ShortcutModifiers::NONE,
            host(Command::ToggleTwoDimensional),
            "F11",
        ),
        shortcut(
            Key::Enter,
            ShortcutModifiers::ALT,
            host(Command::ToggleFullscreen),
            &strings::get(keys::SHORTCUT_ALT_ENTER),
        ),
        shortcut(
            Key::Comma,
            ShortcutModifiers::CONTROL,
            host(Command::ShowOptions),
            "Ctrl+,",
        ),
        shortcut(
            Key::Q,
            ShortcutModifiers::CONTROL,
            host(Command::Quit),
            "Ctrl+Q",
        ),
        shortcut(
            Key::M,
            ShortcutModifiers::CONTROL,
            host(Command::AnnotateMovie),
            "Ctrl+M",
        ),
        // Lot NES20DB 10i: the cartridge's switches, D for DIP.
        shortcut(
            Key::D,
            ShortcutModifiers::CONTROL,
            ShortcutCommand::Ui(UiCommand::ShowCartridgeSwitches),
            "Ctrl+D",
        ),
        // Lot BARCODE: the reader's window, B for barcode.
        shortcut(
            Key::B,
            ShortcutModifiers::CONTROL,
            ShortcutCommand::Ui(UiCommand::ShowBarcode),
            "Ctrl+B",
        ),
        // The debug overlay of DEC-10-Q7's neighbourhood: an addition, off by default, on a key
        // no default game binding uses.
        shortcut(
            Key::F12,
            ShortcutModifiers::NONE,
            ShortcutCommand::Ui(UiCommand::ToggleDebugOverlay),
            "F12",
        ),
    ];
    list.extend([
        shortcut(
            Key::F1,
            ShortcutModifiers::NONE,
            ShortcutCommand::Ui(UiCommand::ToggleConsole),
            "F1",
        ),
        shortcut(
            Key::S,
            ShortcutModifiers::CONTROL,
            ShortcutCommand::Ui(UiCommand::SaveStates),
            "Ctrl+S",
        ),
        shortcut(
            Key::L,
            ShortcutModifiers::CONTROL,
            ShortcutCommand::Ui(UiCommand::LoadStates),
            "Ctrl+L",
        ),
    ]);
    list
}

/// The `RetroArch` layout (lot KEYS): its hotkeys where Zaxnes has the function, the current slot
/// on F2, F4, F6 and F7 instead of one key per slot, the save state screens on Shift+F2 and
/// Shift+F4, the camera's default view on Home and the keypad's 5, Escape twice to quit.
fn retroarch() -> Vec<MenuShortcut> {
    let shortcut = |key, modifiers, command, text: &str| MenuShortcut {
        key,
        modifiers,
        command,
        args: CommandArgs::default(),
        text: text.to_owned(),
    };
    let host = ShortcutCommand::Host;
    let shift = strings::get(keys::SHORTCUT_SHIFT_PREFIX);
    let mut list = common();
    list.extend([
        shortcut(Key::H, ShortcutModifiers::NONE, host(Command::Reset), "H"),
        shortcut(
            Key::F,
            ShortcutModifiers::NONE,
            host(Command::ToggleFullscreen),
            "F",
        ),
        shortcut(
            Key::F2,
            ShortcutModifiers::NONE,
            host(Command::SaveCurrentSlot),
            "F2",
        ),
        shortcut(
            Key::F4,
            ShortcutModifiers::NONE,
            host(Command::LoadCurrentSlot),
            "F4",
        ),
        shortcut(
            Key::F6,
            ShortcutModifiers::NONE,
            host(Command::PreviousSlot),
            "F6",
        ),
        shortcut(
            Key::F7,
            ShortcutModifiers::NONE,
            host(Command::NextSlot),
            "F7",
        ),
        shortcut(
            Key::F2,
            ShortcutModifiers::SHIFT,
            ShortcutCommand::Ui(UiCommand::SaveStates),
            &format!("{shift}+F2"),
        ),
        shortcut(
            Key::F4,
            ShortcutModifiers::SHIFT,
            ShortcutCommand::Ui(UiCommand::LoadStates),
            &format!("{shift}+F4"),
        ),
        shortcut(
            Key::Home,
            ShortcutModifiers::NONE,
            host(Command::ResetView),
            &strings::get(keys::SHORTCUT_HOME),
        ),
        shortcut(
            Key::Keypad5,
            ShortcutModifiers::NONE,
            host(Command::ResetView),
            &strings::get(keys::SHORTCUT_KEYPAD_5),
        ),
        // Lot ROB: Home is the game's view again, End gives the camera's controls to the robot.
        shortcut(
            Key::End,
            ShortcutModifiers::NONE,
            host(Command::ToggleRobotCamera),
            "End",
        ),
        // And G puts a fallen gyro back.
        shortcut(
            Key::G,
            ShortcutModifiers::NONE,
            host(Command::RobPutBack),
            "G",
        ),
        shortcut(
            Key::F3,
            ShortcutModifiers::NONE,
            host(Command::ToggleFpsCounter),
            "F3",
        ),
        shortcut(
            Key::F9,
            ShortcutModifiers::NONE,
            host(Command::ToggleMute),
            "F9",
        ),
        shortcut(
            Key::KeypadAdd,
            ShortcutModifiers::NONE,
            host(Command::VolumeUp),
            &strings::get(keys::SHORTCUT_KEYPAD_ADD),
        ),
        shortcut(
            Key::KeypadSubtract,
            ShortcutModifiers::NONE,
            host(Command::VolumeDown),
            &strings::get(keys::SHORTCUT_KEYPAD_SUBTRACT),
        ),
        shortcut(
            Key::Escape,
            ShortcutModifiers::NONE,
            ShortcutCommand::Ui(UiCommand::EscapeQuit),
            &strings::get(keys::SHORTCUT_ESCAPE),
        ),
    ]);
    list.extend(retroarch_tools());
    list
}

/// The keys of step 2 of lot KEYS in the `RetroArch` layout: the movie, the screenshot and the
/// shader presets.
fn retroarch_tools() -> [MenuShortcut; 7] {
    let shortcut = |key, command, text: &str| MenuShortcut {
        key,
        modifiers: ShortcutModifiers::NONE,
        command: ShortcutCommand::Host(command),
        args: CommandArgs::default(),
        text: text.to_owned(),
    };
    [
        shortcut(Key::O, Command::ToggleMovieRecording, "O"),
        shortcut(Key::F8, Command::TakeScreenshot, "F8"),
        shortcut(Key::M, Command::NextShader, "M"),
        shortcut(Key::N, Command::PreviousShader, "N"),
        // Lot CHEATS: RetroArch's cheat index minus, plus and toggle.
        shortcut(Key::T, Command::PreviousCheat, "T"),
        shortcut(Key::Y, Command::NextCheat, "Y"),
        shortcut(Key::U, Command::ToggleCheat, "U"),
    ]
}

/// The layout Zaxnes always had: one key per slot, Home for the console mode too.
fn zaxnes() -> Vec<MenuShortcut> {
    let host = ShortcutCommand::Host;
    let mut list = common();
    list.push(MenuShortcut {
        key: Key::Home,
        modifiers: ShortcutModifiers::NONE,
        command: ShortcutCommand::Ui(UiCommand::ToggleConsole),
        args: CommandArgs::default(),
        text: strings::get(keys::SHORTCUT_HOME),
    });
    for (index, key) in SLOT_KEYS.into_iter().enumerate() {
        let slot = i32::try_from(index + 1).unwrap_or(i32::MAX);
        // AMD-013 (Q-030): Ctrl+Fn loads, Shift ("Maj") + Fn saves.
        list.push(MenuShortcut {
            key,
            modifiers: ShortcutModifiers::CONTROL,
            command: host(Command::LoadSlot),
            args: CommandArgs::of_number(slot),
            text: format!("Ctrl+F{slot}"),
        });
        list.push(MenuShortcut {
            key,
            modifiers: ShortcutModifiers::SHIFT,
            command: host(Command::SaveSlot),
            args: CommandArgs::of_number(slot),
            text: format!("{}+F{slot}", strings::get(keys::SHORTCUT_SHIFT_PREFIX)),
        });
    }
    list
}

/// The keys that act without a modifier. REQ-INP-106 lets an implementation add fixed shortcuts
/// provided they use no key of the table of §4.2, which is what this list has to keep true.
#[must_use]
pub fn bare_keys() -> Vec<Key> {
    distinct(
        all()
            .into_iter()
            .filter(|shortcut| shortcut.modifiers == ShortcutModifiers::NONE)
            .map(|shortcut| shortcut.key),
    )
}

/// The keys the application watches for a rising edge: those of the shortcuts in force.
#[must_use]
pub fn watched_keys() -> Vec<Key> {
    // Escape closes the window in front whatever the layout (owner request, 2026-12-09).
    distinct(
        all()
            .into_iter()
            .map(|shortcut| shortcut.key)
            .chain([Key::Escape]),
    )
}

fn distinct(keys: impl Iterator<Item = Key>) -> Vec<Key> {
    let mut list = Vec::new();
    for key in keys {
        if !list.contains(&key) {
            list.push(key);
        }
    }
    list
}

/// The shortcut text of `command` (empty when the command has none).
#[must_use]
pub fn text_of(command: ShortcutCommand) -> String {
    all()
        .into_iter()
        .find(|shortcut| shortcut.command == command)
        .map(|shortcut| shortcut.text)
        .unwrap_or_default()
}

/// The commands the shortcuts pressed now with exactly `modifiers` run.
#[must_use]
pub fn resolve(
    pressed: &[Key],
    modifiers: ShortcutModifiers,
) -> Vec<(ShortcutCommand, CommandArgs)> {
    if pressed.is_empty() {
        return Vec::new();
    }
    all()
        .into_iter()
        .filter(|shortcut| shortcut.modifiers == modifiers && pressed.contains(&shortcut.key))
        .map(|shortcut| (shortcut.command, shortcut.args))
        .collect()
}

/// The keys among `pressed` that a shortcut with exactly `modifiers` (some modifier at least)
/// uses.
#[must_use]
pub fn resolve_keys(pressed: &[Key], modifiers: ShortcutModifiers) -> Vec<Key> {
    if modifiers == ShortcutModifiers::NONE {
        return Vec::new();
    }
    distinct(
        all()
            .into_iter()
            .filter(|shortcut| shortcut.modifiers == modifiers && pressed.contains(&shortcut.key))
            .map(|shortcut| shortcut.key),
    )
}

// ---------------------------------------------------------------------------------------------
// Owner request, 2026-11-29: the shortcuts rebound by the player (`ui.shortcuts`), key
// combinations included, and the save and load of each slot offered as well.

/// What a shortcut does: a command and its number (a slot), the unit the player binds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Action {
    /// The command.
    pub command: ShortcutCommand,
    /// Its number argument (a slot), 0 for none.
    pub number: i32,
}

/// A key with the modifiers held with it.
pub type Chord = (Key, ShortcutModifiers);

impl Action {
    /// The action's name in `ui.shortcuts`: the command's, then `:N` for a number.
    #[must_use]
    pub fn key(self) -> String {
        if self.number == 0 {
            self.command.name().to_owned()
        } else {
            format!("{}:{}", self.command.name(), self.number)
        }
    }

    /// The action named `text` (see [`Self::key`]).
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let (name, number) = match text.split_once(':') {
            Some((name, number)) => (name, number.parse().ok()?),
            None => (text, 0),
        };
        let command = Command::from_name(name)
            .map(ShortcutCommand::Host)
            .or_else(|| UiCommand::from_name(name).map(ShortcutCommand::Ui))?;
        Some(Self { command, number })
    }

    /// The argument the command runs with.
    #[must_use]
    pub const fn args(self) -> CommandArgs {
        CommandArgs::of_number(self.number)
    }

    /// What the action does, in the language in force.
    #[must_use]
    pub fn label(self) -> String {
        let base = match self.command {
            ShortcutCommand::Host(command) => strings::get(&command.label_key()),
            ShortcutCommand::Ui(command) => strings::get(&keys::command(command.name())),
        };
        if self.number == 0 {
            base
        } else {
            format!("{base} {}", self.number)
        }
    }

    fn of(shortcut: &MenuShortcut) -> Self {
        Self {
            command: shortcut.command,
            number: shortcut.args.number,
        }
    }
}

thread_local! {
    /// The text of `ui.shortcuts` in force and what it rebinds.
    static OVERRIDES: std::cell::RefCell<(String, Vec<(Action, Vec<Chord>)>)> =
        const { std::cell::RefCell::new((String::new(), Vec::new())) };
}

/// Puts the rebound shortcuts of `ui.shortcuts` in force (read again only when it changed).
pub fn set_overrides(text: &str) {
    OVERRIDES.with(|cell| {
        let mut cell = cell.borrow_mut();
        if cell.0 == text {
            return;
        }
        cell.0 = text.to_owned();
        cell.1 = parse_overrides(text);
    });
}

/// The rebound shortcuts of `text`: `action=chord|chord` entries separated by `;`, a chord
/// `Ctrl+Alt+Shift+Key` (none for an action left unbound).
#[must_use]
pub fn parse_overrides(text: &str) -> Vec<(Action, Vec<Chord>)> {
    text.split(';')
        .filter_map(|entry| {
            let (action, chords) = entry.split_once('=')?;
            let action = Action::parse(action.trim())?;
            let chords = chords
                .split('|')
                .filter(|chord| !chord.trim().is_empty())
                .filter_map(|chord| parse_chord(chord.trim()))
                .collect();
            Some((action, chords))
        })
        .collect()
}

/// `text` with `action` bound to `chords` (none: unbound).
#[must_use]
pub fn with_binding(text: &str, action: Action, chords: &[Chord]) -> String {
    let mut entries: Vec<(Action, Vec<Chord>)> = parse_overrides(text)
        .into_iter()
        .filter(|(own, _)| *own != action)
        .collect();
    entries.push((action, chords.to_vec()));
    write_overrides(&entries)
}

/// `text` with `action` back to its default keys.
#[must_use]
pub fn without_binding(text: &str, action: Action) -> String {
    let entries: Vec<(Action, Vec<Chord>)> = parse_overrides(text)
        .into_iter()
        .filter(|(own, _)| *own != action)
        .collect();
    write_overrides(&entries)
}

fn write_overrides(entries: &[(Action, Vec<Chord>)]) -> String {
    entries
        .iter()
        .map(|(action, chords)| {
            let chords: Vec<String> = chords.iter().map(|chord| chord_key(*chord)).collect();
            format!("{}={}", action.key(), chords.join("|"))
        })
        .collect::<Vec<_>>()
        .join(";")
}

/// A chord as `ui.shortcuts` stores it.
fn chord_key((key, modifiers): Chord) -> String {
    let mut text = String::new();
    if modifiers.control {
        text.push_str("Ctrl+");
    }
    if modifiers.alt {
        text.push_str("Alt+");
    }
    if modifiers.shift {
        text.push_str("Shift+");
    }
    text.push_str(key.name());
    text
}

fn parse_chord(text: &str) -> Option<Chord> {
    let mut modifiers = ShortcutModifiers::NONE;
    let mut parts: Vec<&str> = text.split('+').collect();
    let key = parts.pop()?;
    for part in parts {
        match part {
            "Ctrl" => modifiers.control = true,
            "Alt" => modifiers.alt = true,
            "Shift" => modifiers.shift = true,
            _ => return None,
        }
    }
    let key = Key::ALL.iter().copied().find(|own| own.name() == key)?;
    Some((key, modifiers))
}

/// How the menu spells a chord, in the language in force.
#[must_use]
pub fn chord_text((key, modifiers): Chord) -> String {
    let mut text = String::new();
    if modifiers.control {
        text.push_str("Ctrl+");
    }
    if modifiers.alt {
        text.push_str("Alt+");
    }
    if modifiers.shift {
        text.push_str(&strings::get(keys::SHORTCUT_SHIFT_PREFIX));
        text.push('+');
    }
    text.push_str(key.name());
    platform_text(&text)
}

/// The shortcuts of the layout, before the player's.
fn defaults() -> Vec<MenuShortcut> {
    let mut list = match layout() {
        KeyLayout::Zaxnes => zaxnes(),
        KeyLayout::RetroArch => retroarch(),
    };
    for shortcut in &mut list {
        shortcut.text = platform_text(&shortcut.text);
    }
    list
}

/// Whether the shortcuts' Control is held: either Ctrl key, and on macOS either Command key too
/// (Cmd+O, Cmd+Q... as Mac programs have them; Ctrl keeps working there).
#[must_use]
pub fn control_held(down: impl Fn(Key) -> bool) -> bool {
    let control = down(Key::ControlLeft) || down(Key::ControlRight);
    #[cfg(target_os = "macos")]
    let control = control || down(Key::SuperLeft) || down(Key::SuperRight);
    control
}

/// A shortcut's text as the menu shows it on this system: on macOS `Ctrl+` reads `Cmd+`, the
/// key the Mac's shortcuts use ([`control_held`]); elsewhere the text as it is.
#[must_use]
pub fn platform_text(text: &str) -> String {
    #[cfg(target_os = "macos")]
    {
        text.replace("Ctrl+", "Cmd+")
    }
    #[cfg(not(target_os = "macos"))]
    {
        text.to_owned()
    }
}

/// Every shortcut in force: the layout's, each action the player rebound with its own keys.
#[must_use]
pub fn all() -> Vec<MenuShortcut> {
    let mut list = defaults();
    OVERRIDES.with(|cell| {
        let cell = cell.borrow();
        list.retain(|shortcut| {
            !cell
                .1
                .iter()
                .any(|(action, _)| *action == Action::of(shortcut))
        });
        for (action, chords) in &cell.1 {
            for chord in chords {
                list.push(MenuShortcut {
                    key: chord.0,
                    modifiers: chord.1,
                    command: action.command,
                    args: action.args(),
                    text: chord_text(*chord),
                });
            }
        }
    });
    list
}

/// Every action the player may bind: the layout's, then the save and the load of each slot.
#[must_use]
pub fn actions() -> Vec<Action> {
    let mut list: Vec<Action> = Vec::new();
    for shortcut in defaults() {
        let action = Action::of(&shortcut);
        if !list.contains(&action) {
            list.push(action);
        }
    }
    for command in [Command::SaveSlot, Command::LoadSlot] {
        for slot in 1..=i32::try_from(EXPOSED_SLOT_COUNT).unwrap_or(10) {
            let action = Action {
                command: ShortcutCommand::Host(command),
                number: slot,
            };
            if !list.contains(&action) {
                list.push(action);
            }
        }
    }
    list
}

/// The keys of `action` in force.
#[must_use]
pub fn chords_of(action: Action) -> Vec<Chord> {
    all()
        .into_iter()
        .filter(|shortcut| Action::of(shortcut) == action)
        .map(|shortcut| (shortcut.key, shortcut.modifiers))
        .collect()
}

/// Whether the player rebound `action`.
#[must_use]
pub fn is_rebound(action: Action) -> bool {
    OVERRIDES.with(|cell| cell.borrow().1.iter().any(|(own, _)| *own == action))
}

/// Whether `key` is a modifier, never a shortcut's key by itself.
#[must_use]
pub fn is_modifier(key: Key) -> bool {
    matches!(
        key,
        Key::ControlLeft
            | Key::ControlRight
            | Key::ShiftLeft
            | Key::ShiftRight
            | Key::AltLeft
            | Key::AltRight
            | Key::SuperLeft
            | Key::SuperRight
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Owner request, 2026-11-29: a shortcut rebound to a key combination replaces its default
    /// keys, a slot's save is bound, and putting the default back undoes it.
    #[test]
    fn rebound_shortcuts_replace_the_defaults() {
        set_layout(KeyLayout::RetroArch);
        let pause = Action {
            command: ShortcutCommand::Host(Command::PauseResume),
            number: 0,
        };
        let save_3 = Action {
            command: ShortcutCommand::Host(Command::SaveSlot),
            number: 3,
        };
        assert_eq!(vec![(Key::P, ShortcutModifiers::NONE)], chords_of(pause));
        assert!(chords_of(save_3).is_empty());
        assert!(actions().contains(&save_3));
        let alt_x = (
            Key::X,
            ShortcutModifiers {
                alt: true,
                ..ShortcutModifiers::NONE
            },
        );
        let text = with_binding("", pause, &[alt_x]);
        let text = with_binding(&text, save_3, &[(Key::F5, ShortcutModifiers::SHIFT)]);
        assert_eq!(Some(pause), Action::parse(&pause.key()));
        set_overrides(&text);
        assert_eq!(vec![alt_x], chords_of(pause));
        assert_eq!(
            vec![(
                ShortcutCommand::Host(Command::PauseResume),
                CommandArgs::of_number(0)
            )],
            resolve(&[Key::X], alt_x.1)
        );
        assert!(resolve(&[Key::P], ShortcutModifiers::NONE).is_empty());
        assert_eq!(
            vec![(
                ShortcutCommand::Host(Command::SaveSlot),
                CommandArgs::of_number(3)
            )],
            resolve(&[Key::F5], ShortcutModifiers::SHIFT)
        );
        // Unbound, then back to the default.
        set_overrides(&with_binding(&text, pause, &[]));
        assert!(chords_of(pause).is_empty());
        set_overrides(&without_binding(&text, pause));
        assert_eq!(vec![(Key::P, ShortcutModifiers::NONE)], chords_of(pause));
        set_overrides("");
    }
}
