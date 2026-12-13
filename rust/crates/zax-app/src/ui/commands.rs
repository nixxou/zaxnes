//! The commands that belong to the interface itself, beside those of the host's command model
//! (SPEC-10 REQ-UI-205).

/// Shows or hides the debug overlay.
pub const TOGGLE_DEBUG_OVERLAY: &str = "ui.toggle_debug_overlay";

/// Closes every window of the interface.
pub const CLOSE_WINDOWS: &str = "ui.close_windows";

/// Switches the desktop between its menu bar and the console mode (Rust-only, owner request).
pub const TOGGLE_CONSOLE: &str = "ui.toggle_console";

/// Opens the save state screen of the console mode over the game (Rust-only, owner request).
pub const SAVE_STATES: &str = "ui.save_states";

/// Opens the load state screen of the console mode over the game (Rust-only, owner request).
pub const LOAD_STATES: &str = "ui.load_states";

/// Opens the options window on its RetroAchievements tab, where the account is (Rust-only, owner
/// request: RO-2 part 1 moved that entry out of a menu of its own and into Tools, and the Tools
/// menu is data, so the entry needs a command to name).
pub const ACHIEVEMENTS_ACCOUNT: &str = "ui.achievements_account";

/// Opens the shaders window (Rust-only, owner request): the slang preset of each display mode.
pub const SHOW_SHADERS: &str = "ui.show_shaders";
/// The keyboard shortcuts' window.
pub const SHOW_SHORTCUTS: &str = "ui.show_shortcuts";

/// The Controls window (lot CONTROLLER): this game's ports, the players, the keys of the pads,
/// the accessories and the shortcuts, in one place.
pub const SHOW_CONTROLS: &str = "ui.show_controls";

/// The "Visualiser" window: what each control of each device does (owner request, 2026-12-09).
pub const SHOW_ASSIGNMENTS: &str = "ui.show_assignments";

/// The "Visualiser (console)" section: the console's devices and what drives them.
pub const SHOW_CONSOLE_ASSIGNMENTS: &str = "ui.show_console_assignments";

/// The barcode reader's window (lot BARCODE): a code typed or chosen, swiped through the game's
/// reader.
pub const SHOW_BARCODE: &str = "ui.show_barcode";

/// The Systems window (lot SYSTEMS).
pub const SHOW_SYSTEMS: &str = "ui.show_systems";

/// The cartridge's switches over the game (lot NES20DB 10i).
pub const SHOW_CARTRIDGE_SWITCHES: &str = "ui.show_cartridge_switches";

/// Escape in game (lot KEYS, `RetroArch` layout): the first press warns, a second one close behind
/// quits, when `ui.escape_quits` is on.
pub const ESCAPE_QUIT: &str = "ui.escape_quit";

/// A command the interface owns, beside the commands of the host's model (REQ-UI-205).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiCommand {
    /// Shows or hides the debug overlay.
    ToggleDebugOverlay,
    /// Closes every window of the interface.
    CloseWindows,
    /// Switches between the menu bar and the console mode.
    ToggleConsole,
    /// The save state screen of the console mode.
    SaveStates,
    /// The load state screen of the console mode.
    LoadStates,
    /// The options window on its RetroAchievements tab, where the account is.
    AchievementsAccount,
    /// The shaders window.
    ShowShaders,
    /// Escape twice to quit.
    EscapeQuit,
    /// The keyboard shortcuts' window (owner request, 2026-11-29).
    ShowShortcuts,
    /// The Controls window (lot CONTROLLER).
    ShowControls,
    /// The "Visualiser" window.
    ShowAssignments,
    /// The "Visualiser (console)" section.
    ShowConsoleAssignments,
    /// The barcode reader's window (lot BARCODE).
    ShowBarcode,
    /// The Systems window (lot SYSTEMS).
    ShowSystems,
    /// The cartridge's switches (lot NES20DB 10i).
    ShowCartridgeSwitches,
}

impl UiCommand {
    /// Every command of the interface.
    pub const ALL: [Self; 15] = [
        Self::ToggleDebugOverlay,
        Self::CloseWindows,
        Self::ToggleConsole,
        Self::SaveStates,
        Self::LoadStates,
        Self::AchievementsAccount,
        Self::ShowShaders,
        Self::EscapeQuit,
        Self::ShowShortcuts,
        Self::ShowControls,
        Self::ShowAssignments,
        Self::ShowConsoleAssignments,
        Self::ShowBarcode,
        Self::ShowSystems,
        Self::ShowCartridgeSwitches,
    ];

    /// The stable name of the command.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::ToggleDebugOverlay => TOGGLE_DEBUG_OVERLAY,
            Self::CloseWindows => CLOSE_WINDOWS,
            Self::ToggleConsole => TOGGLE_CONSOLE,
            Self::SaveStates => SAVE_STATES,
            Self::LoadStates => LOAD_STATES,
            Self::AchievementsAccount => ACHIEVEMENTS_ACCOUNT,
            Self::ShowShaders => SHOW_SHADERS,
            Self::EscapeQuit => ESCAPE_QUIT,
            Self::ShowShortcuts => SHOW_SHORTCUTS,
            Self::ShowControls => SHOW_CONTROLS,
            Self::ShowAssignments => SHOW_ASSIGNMENTS,
            Self::ShowConsoleAssignments => SHOW_CONSOLE_ASSIGNMENTS,
            Self::ShowBarcode => SHOW_BARCODE,
            Self::ShowSystems => SHOW_SYSTEMS,
            Self::ShowCartridgeSwitches => SHOW_CARTRIDGE_SWITCHES,
        }
    }

    /// The command with the stable name `name`.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|command| command.name() == name)
    }
}
