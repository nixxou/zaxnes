//! The classic interface of AMD-010: the menu bar, the options and key configuration windows,
//! the dialogs, the welcome screen and the on-screen notifications, drawn with Dear `ImGui`. The
//! state is plain data in the models; this type owns it and draws it, one frame at a time.
//!
//! The window never reaches into the application: what it needs for a frame is lent in a
//! [`UiFrame`], and what it asks of the outside (a line for the log, the data folder opened in
//! the file manager) is returned as [`UiEffect`]s for the loop to carry out.

mod achievements;
mod barcode;
pub(crate) mod cartridge_switches;
mod systems;
mod cheats;
pub(crate) mod controls;
mod dialogs;
mod hacks;
mod menu;
pub use menu::{potato_draws_2d, shader_draws_2d};
mod movie_bar;
mod options;
mod options_new;
mod overlay;
mod pens;
mod shaders;

use std::path::{Path, PathBuf};

use zax_platform::input::{GamepadHub, Key, KeyboardDevice};
use zax_profiles::catalogue::{ProfileImportOutcome, ProfileImportPlan};

use super::commands::UiCommand;
use super::confirm_dialog::ConfirmationView;
use super::controls::{ControlsModel, ControlsSection};
use super::file_browser::{self, FileBrowserModel};
use super::file_picker::{FilePicker, PickPoll, PickRequest};
use super::keys;
use super::menu_bar::MenuBarModel;
use super::menu_shortcuts::{self, ShortcutCommand, ShortcutModifiers};
use super::notifications;
use super::options::{OptionsModel, OptionsTab};
use super::profile_chooser::ProfileChooserModel;
use super::profile_import::{self, ProfileImportDialog};
use super::state::UiState;
use super::strings;
use super::text;
use crate::application::AppHost;
use crate::audio::UiSound;
use crate::emulation::commands::{Command, CommandArgs};
use crate::emulation::host::HostEvent;
use crate::emulation::rom_file::INVALID_ROM_MESSAGE;
use crate::input::DesktopInputSource;
use crate::persistence::app_settings::{AppSettings as _, AppSettingsMut as _};
use zax_settings::catalogue::SettingId;

use super::handheld::hacks::HacksModel;

/// How close behind the first press of Escape the second one has to come to quit (lot KEYS).
const ESCAPE_QUIT_WINDOW: std::time::Duration = std::time::Duration::from_secs(2);

/// Space between the notification and the bottom of the window.
const NOTIFICATION_MARGIN: f32 = 48.0;

/// What a frame of the interface borrows from the application.
pub struct UiFrame<'a> {
    /// The host: settings, commands, notifications, the library.
    pub host: &'a mut AppHost,
    /// The input layer, whose bindings the key configuration window edits.
    pub input: &'a mut DesktopInputSource,
    /// The connected gamepads.
    pub hub: &'a dyn GamepadHub,
    /// The keyboard, for the captures and the device test of the Controls window; none where
    /// there is no keyboard to read.
    pub keyboard: Option<&'a dyn KeyboardDevice>,
    /// Where the window's client area is on the screen, in screen pixels (left, top, width,
    /// height), when known: what a gun that reports a point of the screen is calibrated and
    /// tested against.
    pub window_rect: Option<[f32; 4]>,
    /// The whole display the window is on, in the same screen pixels, when known: what the
    /// targets of a Wii Remote's calibration are placed in.
    pub screen_rect: Option<[f32; 4]>,
    /// Real seconds since the previous frame.
    pub real_seconds: f32,
    /// The frame rate the counter shows.
    pub frames_per_second: f32,
    /// The frame profiler's line shown under the counter (empty when it is off).
    pub profile_line: &'a str,
}

/// What the interface asks the application to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UiEffect {
    /// A line for the console log.
    Log(String),
    /// Open this folder in the desktop's file manager (REQ-PERS-072).
    RevealFolder(PathBuf),
    /// A native file dialog is about to open: take the window out of full screen.
    LeaveFullscreen,
    /// The native file dialog closed: put the window back as `ui.fullscreen` says.
    RestoreFullscreen,
}

/// What the file browser is open for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrowserPurpose {
    /// A ROM to open.
    Rom,
    /// A profile to import.
    Profile,
    /// The ROM folder of the console mode (Rust-only).
    RomsFolder,
    /// A 3dSen installation folder to import.
    ThreeDSen,
    /// 3dSen's profiles file (`.bundle`) to import, whatever its name (owner request).
    ThreeDSenBundle,
    /// An archive holding 3dSen or its profiles file.
    ThreeDSenArchive,
    /// A movie to play (EDITOR-1): `.fm2` or Zaxnes's own.
    Movie,
    /// The cheat database (lot CHEATS): a zip, or a sheet of a folder of them.
    CheatDatabase,
    /// A Gunmote folder to import its setup from (lot WIIMOTE).
    Gunmote,
}

impl BrowserPurpose {
    /// Whether the answer is a folder rather than a file.
    const fn wants_folder(self) -> bool {
        matches!(self, Self::ThreeDSen | Self::RomsFolder | Self::Gunmote)
    }
}

/// The interface.
#[allow(clippy::struct_excessive_bools)] // independent flags of the menu bar and the windows
pub struct ZaxUi {
    /// Which windows are open.
    pub state: UiState,
    /// The menus.
    pub menu_bar: MenuBarModel,
    /// The options window.
    pub options: OptionsModel,
    /// Lot REWRITE-UI: the new window's advanced mode (every tab) rather than its simple one.
    pub options_advanced: bool,
    /// Lot REWRITE-UI: the preset last chosen on the slider (0 fastest to 4 most faithful).
    pub options_preset: usize,
    /// The profile chooser.
    pub chooser: ProfileChooserModel,
    /// The file browser.
    pub browser: FileBrowserModel,
    /// Height of the menu bar, which the game view sits under (REQ-UI-200).
    pub chrome_height: f32,
    /// How far under the bar the FPS counter goes: the console's title band, which holds the
    /// list's position on the right (owner request: the counter hid it).
    pub fps_lowered: f32,
    /// Whether the menu bar was drawn this frame: during a game it shows only under the pointer.
    pub menu_bar_drawn: bool,
    /// Whether a menu of the bar was open, or the bar under the pointer, last frame.
    menu_engaged: bool,
    /// The height of the bar when it was last drawn, the band that reveals it.
    menu_bar_height: f32,
    /// Whether an entry of the bar the desktop carries out (a command of the host, the hacks)
    /// was chosen since the front end last asked.
    menu_chosen: bool,
    /// The capture aid of `--ui-shots`: the menu to open on the next frame.
    pub force_open_menu: Option<String>,
    /// What a shortcut or a menu entry asked of the console mode, for the front end.
    console_request: Option<UiCommand>,
    /// When Escape was last pressed in game with nothing to close (lot KEYS): a second press
    /// within [`ESCAPE_QUIT_WINDOW`] quits.
    escape_armed: Option<std::time::Instant>,
    /// The capture aid of `--ui-shots`: the options tab to select on the next frame.
    pub force_options_tab: Option<OptionsTab>,
    heading_font: Option<imgui::FontId>,
    purpose: BrowserPurpose,
    picker: Option<Box<dyn FilePicker>>,
    fps_shown: f32,
    fps_text: String,
    fps_countdown: f32,
    held_keys: Vec<Key>,
    effects: Vec<UiEffect>,
    /// The note being typed for the frame on screen of the movie (`state.movie_note`).
    movie_note: String,
    /// The hacks of the game in play, while their window is open (`state.hacks`).
    hacks: Option<HacksModel>,
    /// The hacks of the game in play as the game options menu shows them, studied once as the
    /// menu opens (the study reads the ROM and its hack packs' signatures).
    menu_hacks: Option<HacksModel>,
    /// The text of the folder field of the options while it is being typed.
    folder_text: String,
    /// Whether the folder field has the focus (its text is then the one being typed).
    folder_editing: bool,
    /// The RetroAchievements sign-in fields of the options.
    sign_in: super::achievements_view::SignInForm,
    /// The import dialogue of AMD-056 REQ-UI-214 while it is up, with the plan its first button
    /// would carry out. A refusal and an « Already in Zaxnes » carry a plan that writes nothing.
    import_dialog: Option<(ProfileImportPlan, ProfileImportDialog)>,
    /// The movie bar (EDITOR-1).
    movie_bar: movie_bar::MovieBar,
    /// The fields of the shaders window.
    shader_window: shaders::ShaderWindow,
    /// The fields of the cheats and RAM search windows (lot CHEATS).
    cheats: cheats::CheatsWindow,
    /// The fields of the barcode reader's window (lot BARCODE).
    barcode: barcode::BarcodeWindow,
    /// The Systems window's reading of the machines' folders (lot SYSTEMS).
    systems: systems::SystemsWindow,
    /// The Controls window (lot CONTROLLER): its section, its tab, its capture.
    pub controls: ControlsModel,
    /// The Controls window was asked for: it opens at the next frame, on "This game" when a
    /// game runs.
    controls_requested: bool,
}

/// The band at the top of the window that reveals the hidden menu bar before it was ever drawn.
const MENU_BAR_REVEAL: f32 = 24.0;

/// Whether the pointer is in the window, within `band` pixels of its top.
fn pointer_at_top(ui: &imgui::Ui, band: f32) -> bool {
    let [x, y] = ui.io().mouse_pos;
    let [width, _] = ui.io().display_size;
    (0.0..=band.max(MENU_BAR_REVEAL)).contains(&y) && (0.0..=width).contains(&x)
}

impl ZaxUi {
    /// Builds the interface over the library of `host`.
    #[must_use]
    pub fn new(host: &AppHost) -> Self {
        Self {
            state: UiState::default(),
            menu_bar: MenuBarModel::new(),
            options: OptionsModel::new(),
            options_advanced: false,
            options_preset: 2,
            chooser: ProfileChooserModel::new(host.games().library()),
            browser: FileBrowserModel::new(),
            chrome_height: 0.0,
            fps_lowered: 0.0,
            menu_bar_drawn: false,
            menu_engaged: false,
            menu_bar_height: MENU_BAR_REVEAL,
            menu_chosen: false,
            force_open_menu: None,
            force_options_tab: None,
            console_request: None,
            escape_armed: None,
            heading_font: None,
            purpose: BrowserPurpose::Rom,
            picker: None,
            fps_shown: 0.0,
            fps_text: String::from("0.0 FPS"),
            fps_countdown: 0.0,
            movie_note: String::new(),
            hacks: None,
            menu_hacks: None,
            folder_text: String::new(),
            folder_editing: false,
            sign_in: super::achievements_view::SignInForm::default(),
            held_keys: Vec::new(),
            effects: Vec::new(),
            import_dialog: None,
            movie_bar: movie_bar::MovieBar::default(),
            shader_window: shaders::ShaderWindow::default(),
            cheats: cheats::CheatsWindow::default(),
            barcode: barcode::BarcodeWindow::default(),
            systems: systems::SystemsWindow::default(),
            controls: ControlsModel::new(),
            controls_requested: false,
        }
    }

    /// The face of the headings (the product name on the welcome screen and in the about
    /// window); the body face when none is set.
    pub const fn set_heading_font(&mut self, font: Option<imgui::FontId>) {
        self.heading_font = font;
    }

    /// Chooses files with `picker` (the platform's dialog) instead of the `ImGui` browser, which
    /// stays the fallback when the picker cannot start or fails.
    pub fn set_file_picker(&mut self, picker: Box<dyn FilePicker>) {
        self.picker = Some(picker);
    }

    /// Takes the answer of the native file dialog, when one is open. A dialog that could not be
    /// shown opens the `ImGui` browser instead.
    pub fn poll_file_picker(&mut self, host: &mut AppHost) {
        if !self.state.native_dialog {
            return;
        }
        let Some(picker) = self.picker.as_mut() else {
            self.state.native_dialog = false;
            return;
        };
        let poll = picker.poll();
        if poll == PickPoll::Pending {
            return;
        }
        self.state.native_dialog = false;
        if picker.needs_windowed() {
            self.effects.push(UiEffect::RestoreFullscreen);
        }
        match poll {
            PickPoll::Chosen(path) => self.on_file_chosen(host, &path),
            PickPoll::Failed => {
                self.log(
                    "the native file dialog is unavailable; using the built-in browser.".into(),
                );
                self.open_imgui_browser(host, self.purpose);
            }
            PickPoll::Pending | PickPoll::Cancelled => {}
        }
    }

    /// What the interface asked of the application since the last call.
    pub fn take_effects(&mut self) -> Vec<UiEffect> {
        std::mem::take(&mut self.effects)
    }

    /// The question the host is asking, if any, as the box shows it (REQ-UI-110).
    #[must_use]
    pub fn confirmation(host: &AppHost) -> Option<ConfirmationView<'_>> {
        host.pending_confirmation().map(ConfirmationView::new)
    }

    /// Opens the profile chooser as the `--ui-shots` capture wants it.
    pub fn open_profile_chooser_for_capture(&mut self) {
        self.open_profile_chooser(None);
    }

    /// The pictures the windows made since the last call (the barcode reader's camera), for the
    /// renderer.
    pub fn take_picture_updates(&mut self) -> Vec<zax_platform::ui_image::PictureUpdate> {
        self.barcode.take_pictures()
    }

    /// Draws one frame of the interface over the game view.
    pub fn draw(&mut self, ui: &imgui::Ui, frame: &mut UiFrame<'_>) {
        self.poll_file_picker(frame.host);
        // The window state is the setting's (REQ-PERS-067); a change made by a shortcut, by the
        // options window or by the menu reaches the interface here.
        self.state.fullscreen = frame.host.settings().fullscreen();
        self.state.has_current_game = frame.host.current_game_id().is_some();
        self.sync_confirmation(frame.host);

        // During a game the bar hides until the pointer reaches the top of the window, or while
        // one of its menus is open, and then lies over the view (owner request); with no game
        // it stays, above the welcome screen. In full screen it hides the same way, game or
        // not (owner request, 2026-12-08: it used not to show at all).
        let auto_hide = self.state.has_current_game || !self.state.menu_bar_visible();
        let shown = !auto_hide
            || self.menu_engaged
            || self.force_open_menu.is_some()
            || pointer_at_top(ui, self.menu_bar_height);
        let bar = if shown {
            let (height, engaged) = self.draw_menu_bar(ui, frame.host);
            self.menu_bar_height = height;
            self.menu_engaged = engaged;
            height
        } else {
            self.menu_engaged = false;
            0.0
        };
        self.menu_bar_drawn = shown;
        self.chrome_height = if auto_hide { 0.0 } else { bar };
        // Lot REWRITE-UI (owner, 2026-11-17): no welcome window any more; a game opens from the
        // File menu. `UiState::welcome_visible` still says when it would show.
        if self.state.has_current_game {
            pens::draw_pens(ui, frame.host);
            self.draw_movie_bar(ui, frame.host);
        }
        if self.state.options {
            self.draw_options_new(ui, frame.host);
        }
        if self.state.shaders {
            self.draw_shaders(ui, frame.host);
        }
        if std::mem::take(&mut self.controls_requested) {
            self.open_controls(frame.host.current_game_id().is_some());
        }
        if self.state.controls {
            self.draw_controls(ui, frame);
            if let Some(slot) = self.controls.gunmote_ask.take() {
                self.controls.gunmote_browse = Some(slot);
                self.open_browser(frame.host, BrowserPurpose::Gunmote);
            }
        } else {
            self.controls.close();
        }
        if self.state.about {
            self.draw_about(ui);
        }
        if self.state.file_browser {
            self.draw_file_browser(ui, frame.host);
        }
        if self.state.profile_chooser {
            self.draw_profile_chooser(ui, frame.host);
        }
        if self.state.movie_note {
            self.draw_movie_note(ui, frame.host);
        }
        if self.state.hacks {
            self.draw_hacks(ui, frame.host);
        }
        if self.state.achievements {
            self.draw_achievement_list(ui, frame.host);
        }
        if self.state.cheats {
            self.draw_cheats(ui, frame.host);
        }
        if self.state.ram_search {
            self.draw_ram_search(ui, frame.host);
        }
        if self.state.barcode {
            self.draw_barcode(ui, frame.host);
        } else {
            // A camera reads only while its window is open.
            self.barcode.release_camera();
        }
        if self.state.systems {
            self.draw_systems(ui, frame.host);
        }
        if self.state.cartridge_switches {
            self.draw_cartridge_switches(ui, frame.host);
        }
        Self::draw_bezel_window(ui, frame.host);
        // REQ-UI-110: the confirmation box is drawn last, so it sits over everything else. The
        // import dialogue of AMD-056 REQ-UI-214 belongs to the interface, not to the host, and
        // shares the same flag.
        if self.state.dialog {
            if self.import_dialog().is_some() {
                self.draw_import_dialog(ui, frame.host);
            } else {
                self.draw_confirm_dialog(ui, frame.host);
            }
        }
        // REQ-UI-206: the OSD is the one layer full screen keeps.
        Self::draw_notification(ui, frame.host, NOTIFICATION_MARGIN);
        self.draw_fps_counter(ui, frame);
    }

    /// The menu bar over the console mode of the desktop (owner request): as during a game, it
    /// shows while the pointer is at the top of the window or one of its menus is open, and
    /// lies over the screen. Returns whether an entry the desktop carries out was chosen, for
    /// which the front end leaves the console mode.
    pub fn draw_menu_bar_over_console(&mut self, ui: &imgui::Ui, host: &mut AppHost) -> bool {
        self.state.fullscreen = host.settings().fullscreen();
        self.state.has_current_game = host.current_game_id().is_some();
        let shown = self.menu_engaged || pointer_at_top(ui, self.menu_bar_height);
        if shown {
            let (height, engaged) = self.draw_menu_bar(ui, host);
            self.menu_bar_height = height;
            self.menu_engaged = engaged;
        } else {
            self.menu_engaged = false;
        }
        self.menu_bar_drawn = shown;
        std::mem::take(&mut self.menu_chosen)
    }

    /// Whether a menu of the bar was open, or the bar under the pointer, last frame: the screen
    /// under it then leaves the pointer alone.
    #[must_use]
    pub const fn menu_engaged(&self) -> bool {
        self.menu_engaged
    }

    /// Takes one event of the host: a window or a dialogue asked for by a command, or the new
    /// language.
    pub fn handle_host_event(&mut self, host: &mut AppHost, event: HostEvent) {
        match event {
            HostEvent::UiRequested { command, args } => {
                self.handle_ui_request(host, command, &args);
            }
            HostEvent::LanguageChanged(code) => self.language_changed(&code),
            HostEvent::SettingChanged(_) => {}
        }
        self.sync_confirmation(host);
    }

    /// The language of the interface changed: the tables follow at once (AMD-035 §4).
    pub fn language_changed(&mut self, code: &str) {
        strings::set_language(strings::UiLanguage::parse(code));
    }

    /// A command asked the interface for a window or a dialogue.
    pub fn handle_ui_request(&mut self, host: &mut AppHost, command: Command, args: &CommandArgs) {
        match command {
            // Web build: the page's own dialogue (prepackaged ROMs, drop, the player's files).
            Command::OpenRom if crate::web_bridge::active() => {
                crate::web_bridge::request_open_dialog();
            }
            Command::OpenRom => self.open_browser(host, BrowserPurpose::Rom),
            Command::OpenRecentRom => Self::open_recent(host, args.number),
            Command::ChooseProfile => {
                let rom = args.text.clone().or_else(|| Self::current_rom_path(host));
                self.open_profile_chooser(rom.as_deref());
            }
            Command::ImportProfile => self.open_browser(host, BrowserPurpose::Profile),
            Command::ImportThreeDSen => {
                match args.text.as_deref().filter(|path| !path.is_empty()) {
                    // AMD-030 §2: with a path already given (a drag, a script), import straight
                    // away; without one, ask for the folder.
                    Some(installation) => self.import_three_d_sen(host, installation),
                    None => self.open_browser(host, BrowserPurpose::ThreeDSen),
                }
            }
            Command::ImportThreeDSenBundle => {
                self.open_browser(host, BrowserPurpose::ThreeDSenBundle);
            }
            Command::ImportThreeDSenArchive => {
                self.open_browser(host, BrowserPurpose::ThreeDSenArchive);
            }
            // Owner request: Steam's 3dSen, found by itself, imported at once.
            Command::ImportThreeDSenSteam => {
                match crate::steam_three_d_sen::installations().into_iter().next() {
                    Some(installation) => {
                        self.import_three_d_sen(host, &installation.to_string_lossy());
                    }
                    None => {
                        let message = strings::get(keys::IMPORT_THREE_DSEN_STEAM_MISSING);
                        host.notifications.show_error(&message);
                        self.log(message);
                    }
                }
            }
            Command::OpenMovie => self.open_browser(host, BrowserPurpose::Movie),
            Command::CancelModal => self.cancel_topmost_modal(),
            Command::ShowOptions => self.state.options = true,
            // The keys are a section of the Controls window (lot CONTROLLER); the console
            // mode gives way to it, as for its own entry.
            Command::ShowKeyConfig => {
                self.open_controls_on(ControlsSection::Pads);
                self.console_request = Some(UiCommand::ShowControls);
            }
            Command::ShowAbout => self.state.about = true,
            Command::ShowDataFolder => self.show_data_folder(host),
            // The host already flipped the setting; the window itself is the caller's job.
            Command::ToggleFullscreen => self.state.fullscreen = host.settings().fullscreen(),
            Command::AnnotateMovie => {
                self.movie_note.clear();
                self.state.movie_note = true;
            }
            other => self.log(format!(
                "the interface has nothing to do for '{}'.",
                other.name()
            )),
        }
    }

    /// Runs a command the interface owns (REQ-UI-205).
    pub fn run_ui_command(&mut self, command: UiCommand) {
        match command {
            UiCommand::ToggleDebugOverlay => self.state.debug_overlay = !self.state.debug_overlay,
            UiCommand::CloseWindows => self.state.close_all(),
            // Escape needs the host: [`Self::handle_shortcuts`] takes it.
            UiCommand::EscapeQuit => {}
            // The console mode belongs to the front end, which takes the request.
            UiCommand::ToggleConsole | UiCommand::SaveStates | UiCommand::LoadStates => {
                self.console_request = Some(command);
            }
            // RO-2 part 1: the RetroAchievements account, which must stay reachable without a
            // game, is an entry of the Tools menu now. It opens the window where it always was.
            UiCommand::ShowShaders => self.state.shaders = true,
            // The shortcuts are a section of the Controls window (lot CONTROLLER).
            UiCommand::ShowShortcuts => {
                self.open_controls_on(ControlsSection::Shortcuts);
                // The front end takes the request too: the console mode gives way.
                self.console_request = Some(UiCommand::ShowControls);
            }
            UiCommand::ShowAssignments => {
                self.open_controls_on(ControlsSection::Assignments);
                self.console_request = Some(UiCommand::ShowControls);
            }
            UiCommand::ShowConsoleAssignments => {
                self.open_controls_on(ControlsSection::Console);
                self.console_request = Some(UiCommand::ShowControls);
            }
            UiCommand::ShowBarcode => {
                self.open_barcode();
                self.console_request = Some(UiCommand::ShowBarcode);
            }
            UiCommand::ShowCartridgeSwitches => {
                self.state.cartridge_switches = !self.state.cartridge_switches;
                self.console_request = Some(UiCommand::ShowCartridgeSwitches);
            }
            UiCommand::ShowSystems => {
                self.systems.refresh();
                self.state.systems = true;
                self.console_request = Some(UiCommand::ShowSystems);
            }
            UiCommand::ShowControls => {
                self.controls_requested = true;
                // The front end takes the request too: the console mode gives way.
                self.console_request = Some(command);
            }
            UiCommand::AchievementsAccount => {
                self.state.options = true;
                self.force_options_tab = Some(crate::ui::options::OptionsTab::Achievements);
            }
        }
    }

    /// Opens the Controls window if it was asked for (the menu bar's entry): at once, so that it
    /// opens over the console's screens too, where the desktop's frame is not drawn.
    pub fn open_requested_controls(&mut self, in_game: bool) {
        if std::mem::take(&mut self.controls_requested) {
            self.open_controls(in_game);
        }
    }

    /// Opens the Controls window: on "This game" from a game (`in_game`), on its overview
    /// otherwise (lot CONTROLLER).
    pub fn open_controls(&mut self, in_game: bool) {
        self.controls.open(in_game);
        self.state.controls = true;
    }

    /// Opens the Controls window on `section`.
    pub fn open_controls_on(&mut self, section: ControlsSection) {
        self.controls.go_to(section);
        // Opened afresh: no way back to a Visualiser left before.
        self.controls.from_assignments = false;
        self.controls.reveal = None;
        self.state.controls = true;
    }

    /// What was asked of the console mode since the last call: switching to it or back, or one
    /// of its save state screens.
    pub fn take_console_request(&mut self) -> Option<UiCommand> {
        self.console_request.take()
    }

    /// Runs the command a binding named, when it is one the interface owns. Returns whether it
    /// was.
    pub fn run_named_ui_command(&mut self, name: &str) -> bool {
        UiCommand::from_name(name)
            .map(|command| self.run_ui_command(command))
            .is_some()
    }

    /// The menu shortcuts of REQ-UI-204: the keys pressed this frame, with the modifiers held.
    pub fn handle_shortcuts(
        &mut self,
        host: &mut AppHost,
        pressed: &[Key],
        modifiers: ShortcutModifiers,
    ) {
        // Escape alone closes the window in front (owner request, 2026-12-09). The front end
        // does not get here while a capture listens or a text field has the keyboard, so a
        // capture keeps its Escape.
        let mut pressed = pressed.to_vec();
        if modifiers == ShortcutModifiers::NONE
            && pressed.contains(&Key::Escape)
            && self.close_front_window()
        {
            self.escape_armed = None;
            pressed.retain(|key| *key != Key::Escape);
        }
        for (command, args) in menu_shortcuts::resolve(&pressed, modifiers) {
            match command {
                // The shortcut of a window toggles it.
                ShortcutCommand::Host(Command::ShowOptions) if self.state.options => {
                    self.state.options = false;
                }
                ShortcutCommand::Host(command) => host.enqueue(command, args),
                ShortcutCommand::Ui(UiCommand::EscapeQuit) => self.escape_pressed(host),
                ShortcutCommand::Ui(command) => self.run_ui_command(command),
            }
        }
    }

    /// Closes one window of the interface, the small ones first: what Escape does. The
    /// Controls window stays while its fullscreen aim test or calibration is up, which reads
    /// Escape itself. Returns whether a window was closed.
    fn close_front_window(&mut self) -> bool {
        let state = &mut self.state;
        for open in [
            &mut state.about,
            &mut state.achievements,
            &mut state.hacks,
            &mut state.cheats,
            &mut state.ram_search,
            &mut state.barcode,
            &mut state.systems,
            &mut state.shaders,
        ] {
            if *open {
                *open = false;
                return true;
            }
        }
        if self.state.controls && !self.controls.fullscreen() {
            self.state.controls = false;
            self.controls.close();
            return true;
        }
        if self.state.options {
            self.state.options = false;
            return true;
        }
        false
    }

    /// Escape in game (lot KEYS, owner request): with `ui.escape_quits` on, the first press
    /// warns and a second one within [`ESCAPE_QUIT_WINDOW`] quits. A window or a dialogue open
    /// takes the press for itself; the web page and Android never quit this way.
    fn escape_pressed(&mut self, host: &mut AppHost) {
        // A modal window closes as with "Cancel", as the menu key closed it (REQ-UI-004).
        if host.can_execute(Command::CancelModal, &CommandArgs::default()) && !self.state.dialog {
            self.escape_armed = None;
            host.enqueue(Command::CancelModal, CommandArgs::default());
            return;
        }
        if !crate::ui::options::escape_can_quit()
            || !host.settings().get(SettingId::UiEscapeQuits).as_bool()
            || self.state.any_window_open()
            || self.state.dialog
        {
            self.escape_armed = None;
            return;
        }
        let now = std::time::Instant::now();
        if self
            .escape_armed
            .is_some_and(|armed| now.duration_since(armed) <= ESCAPE_QUIT_WINDOW)
        {
            self.escape_armed = None;
            host.enqueue(Command::Quit, CommandArgs::default());
            return;
        }
        self.escape_armed = Some(now);
        host.show_notification(&strings::get(keys::ESCAPE_AGAIN_TO_QUIT), false);
    }

    /// The keys that go down now (not yet seen by [`Self::rising_keys`]) with the modifiers of a
    /// shortcut: that press belongs to the application and not to the game.
    pub fn consumed_keys(&self, is_down: impl Fn(Key) -> bool) -> Vec<Key> {
        let modifiers = ShortcutModifiers {
            control: is_down(Key::ControlLeft) || is_down(Key::ControlRight),
            shift: is_down(Key::ShiftLeft) || is_down(Key::ShiftRight),
            alt: is_down(Key::AltLeft) || is_down(Key::AltRight),
        };
        let fresh: Vec<Key> = menu_shortcuts::watched_keys()
            .into_iter()
            .filter(|key| is_down(*key) && !self.held_keys.contains(key))
            .collect();
        menu_shortcuts::resolve_keys(&fresh, modifiers)
    }

    /// The rising edge of every watched key since the previous call, from the keys held now.
    pub fn rising_keys(&mut self, is_down: impl Fn(Key) -> bool) -> Vec<Key> {
        let mut pressed = Vec::new();
        for key in menu_shortcuts::watched_keys() {
            if is_down(key) {
                if !self.held_keys.contains(&key) {
                    self.held_keys.push(key);
                    pressed.push(key);
                }
            } else {
                self.held_keys.retain(|held| *held != key);
            }
        }
        pressed
    }

    /// Forgets the keys held, when the keyboard belongs to something else for a while.
    pub fn release_held_keys(&mut self) {
        self.held_keys.clear();
    }

    /// REQ-UI-067: a binding capture in progress stops.
    pub fn close_capture(input: &mut DesktopInputSource) {
        input.edit(|_, _, session| session.close());
    }

    /// Keeps the dialogue flag in step with the question the host is asking. The import dialogue
    /// of AMD-056 REQ-UI-214 is the interface's own, so it keeps the flag up on its own account.
    pub fn sync_confirmation(&mut self, host: &AppHost) {
        self.state.dialog = host.pending_confirmation().is_some() || self.import_dialog.is_some();
    }

    /// Adds a line to the console log, through the effects.
    pub fn log(&mut self, message: String) {
        self.effects.push(UiEffect::Log(message));
    }

    fn current_rom_path(host: &AppHost) -> Option<String> {
        use crate::emulation::game_catalog::GameCatalog as _;
        host.current_game_id()
            .and_then(|id| host.games().rom_path(id))
    }

    fn recent_roms(host: &AppHost) -> Vec<String> {
        host.settings_store()
            .map_or_else(Vec::new, |store| store.games().recent_roms().to_vec())
    }

    fn open_browser(&mut self, host: &AppHost, purpose: BrowserPurpose) {
        self.purpose = purpose;
        if self.start_native_dialog(host, purpose) {
            return;
        }
        self.open_imgui_browser(host, purpose);
    }

    fn browser_title(purpose: BrowserPurpose) -> String {
        match purpose {
            BrowserPurpose::Rom => text::open_rom_title(),
            BrowserPurpose::ThreeDSen => text::import_three_d_sen_title(),
            BrowserPurpose::ThreeDSenBundle => strings::get(keys::IMPORT_THREE_DSEN_BUNDLE_TITLE),
            BrowserPurpose::ThreeDSenArchive => strings::get(keys::IMPORT_THREE_DSEN_ARCHIVE_TITLE),
            BrowserPurpose::Profile => text::import_profile_title(),
            BrowserPurpose::RomsFolder => text::roms_folder_title(),
            BrowserPurpose::Movie => text::open_movie_title(),
            BrowserPurpose::CheatDatabase => strings::get(keys::CHEATS_DATABASE_HEADER),
            BrowserPurpose::Gunmote => strings::get("controls.zapper.gunmote.title"),
        }
    }

    fn browser_filters(purpose: BrowserPurpose) -> Vec<file_browser::FileFilter> {
        match purpose {
            BrowserPurpose::Rom => file_browser::rom_filters(),
            BrowserPurpose::ThreeDSen | BrowserPurpose::ThreeDSenBundle => {
                file_browser::three_d_sen_filters()
            }
            BrowserPurpose::ThreeDSenArchive => file_browser::three_d_sen_archive_filters(),
            BrowserPurpose::Profile => file_browser::profile_filters(),
            BrowserPurpose::RomsFolder | BrowserPurpose::Gunmote => Vec::new(),
            BrowserPurpose::Movie => file_browser::movie_filters(),
            BrowserPurpose::CheatDatabase => file_browser::cheat_database_filters(),
        }
    }

    /// Asks the platform's dialog, when there is a picker and it can work. Returns whether the
    /// dialog is open.
    fn start_native_dialog(&mut self, host: &AppHost, purpose: BrowserPurpose) -> bool {
        let Some(picker) = self.picker.as_mut() else {
            return false;
        };
        let request = PickRequest {
            title: Self::browser_title(purpose),
            filters: Self::browser_filters(purpose),
            start_directory: Some(Self::browser_start(host, purpose)),
            // AMD-030 §2: the 3dSen import answers with a folder, and so does the ROM folder.
            folder: purpose.wants_folder(),
        };
        if !picker.start(request) {
            return false;
        }
        if picker.needs_windowed() {
            self.effects.push(UiEffect::LeaveFullscreen);
        }
        self.state.native_dialog = true;
        true
    }

    fn open_imgui_browser(&mut self, host: &AppHost, purpose: BrowserPurpose) {
        let three_d_sen = purpose == BrowserPurpose::ThreeDSen;
        let hint = text::import_three_d_sen_hint();
        self.browser.open(
            &Self::browser_title(purpose),
            Self::browser_filters(purpose),
            Some(&Self::browser_start(host, purpose)),
            // AMD-030 §2: the 3dSen import answers with a folder, and so does the ROM folder.
            purpose.wants_folder(),
            three_d_sen.then_some(hint.as_str()),
        );
        self.state.file_browser = true;
    }

    /// The folder a dialog opens on: the ROM folder in force for the ROM folder, else the last
    /// one browsed (REQ-PERS-066).
    fn browser_start(host: &AppHost, purpose: BrowserPurpose) -> String {
        let folder = host.settings().get(SettingId::UiRomsFolder);
        if purpose == BrowserPurpose::RomsFolder && !folder.as_text().is_empty() {
            return folder.as_text().to_owned();
        }
        host.settings().last_browse_directory()
    }

    fn open_profile_chooser(&mut self, rom_path: Option<&str>) {
        self.chooser.reset(rom_path);
        self.state.profile_chooser = true;
    }

    fn open_recent(host: &mut AppHost, index: i32) {
        let recent = Self::recent_roms(host);
        let Some(path) = usize::try_from(index)
            .ok()
            .and_then(|index| recent.get(index))
        else {
            return;
        };
        // A game of an archive is `<archive>/<entry>`: its archive is the file that must be there.
        let game = Path::new(path);
        if !game.is_file() && crate::emulation::rom_file::archive_member(game).is_none() {
            // The file has gone: it leaves the list and the user is told, with the text SPEC-10
            // REQ-UI-083 fixes for an unusable ROM.
            if let Some(store) = host.settings_store_mut() {
                store.games_mut().forget_rom(path);
            }
            host.notifications.show_error(INVALID_ROM_MESSAGE);
            return;
        }
        host.enqueue(Command::OpenRom, CommandArgs::of_text(path));
    }

    /// The file browser answered with `path`.
    fn on_file_chosen(&mut self, host: &mut AppHost, path: &str) {
        // REQ-PERS-066: the folder the dialog closed on is the next one it opens on.
        if let Some(directory) = Path::new(path)
            .parent()
            .map(|directory| directory.to_string_lossy().into_owned())
            .filter(|directory| !directory.is_empty())
        {
            host.update_settings(|model| model.set_last_browse_directory(&directory));
        }
        match self.purpose {
            BrowserPurpose::Rom => host.enqueue(Command::OpenRom, CommandArgs::of_text(path)),
            BrowserPurpose::Movie => host.enqueue(Command::OpenMovie, CommandArgs::of_text(path)),
            BrowserPurpose::ThreeDSen
            | BrowserPurpose::ThreeDSenBundle
            | BrowserPurpose::ThreeDSenArchive => self.import_three_d_sen(host, path),
            BrowserPurpose::Profile => self.import_profile(host, path),
            BrowserPurpose::RomsFolder => {
                host.update_settings(|model| model.set(SettingId::UiRomsFolder, path));
            }
            BrowserPurpose::CheatDatabase => {
                let chosen = Path::new(path);
                let database = if chosen
                    .extension()
                    .is_some_and(|extension| extension.eq_ignore_ascii_case("zip"))
                {
                    chosen.to_path_buf()
                } else {
                    chosen
                        .parent()
                        .map_or_else(|| chosen.to_path_buf(), Path::to_path_buf)
                };
                let database = database.to_string_lossy().into_owned();
                host.set_cheat_database(&database);
                self.cheats.database_chosen(&database);
            }
            BrowserPurpose::Gunmote => {
                if let Some(slot) = self.controls.gunmote_browse.take() {
                    self.controls.gunmote_folder = Some((slot, path.to_owned()));
                }
            }
        }
    }

    fn import_three_d_sen(&mut self, host: &mut AppHost, path: &str) {
        let report = host.games_mut().import_from_three_d_sen(Path::new(path));
        let Some(summary) = report.summary else {
            // AMD-030 §3, §5: nothing was found or nothing could be read, and the message says
            // where it looked.
            host.notifications.show_error(&report.message);
            self.log(report.message);
            return;
        };
        // AMD-036 §1: the notification follows the interface language, the log stays English.
        host.notifications
            .show_normal(&notifications::three_d_sen_summary(
                summary.imported,
                summary.already_present,
                summary.failed,
            ));
        self.log(report.message);
        if summary.imported > 0 {
            play(host, UiSound::Confirm);
            self.rebuild_chooser(host);
        }
    }

    /// « Importer un profil… » answered with `path` (AMD-056 REQ-UI-214): the file is read and
    /// **nothing is written yet**. An unknown identifier goes straight through and shows nothing;
    /// the three other outcomes put up their dialogue, and only `Replace` writes.
    fn import_profile(&mut self, host: &mut AppHost, path: &str) {
        let plan = host.games().inspect_profile_import(Path::new(path));
        match profile_import::decide(&plan) {
            // Row 4: a new identifier. The import goes through, with neither notification nor
            // dialogue, and the imported entry becomes the selected one.
            None => self.apply_profile_import(host, &plan),
            Some(dialog) if dialog.needs_confirmation() => {
                // Row 3: nothing happens until `Replace` is pressed.
                self.import_dialog = Some((plan, dialog));
                self.state.dialog = true;
            }
            Some(dialog) => {
                // Rows 1 and 2: the plan writes nothing, so it is applied now — which is what
                // logs the fact (REQ-PERS-041) — and the dialogue only reports it.
                self.apply_profile_import(host, &plan);
                self.import_dialog = Some((plan, dialog));
                self.state.dialog = true;
            }
        }
    }

    /// Carries the plan out and, on success, shows the imported entry (REQ-UI-214: « l'entrée
    /// importée DEVRAIT devenir l'entrée sélectionnée de la boîte de sélection »). A write that
    /// fails after the confirmation replaces the dialogue with the refusal one, carrying the
    /// message of its own error.
    fn apply_profile_import(&mut self, host: &mut AppHost, plan: &ProfileImportPlan) {
        let result = host.games_mut().apply_profile_import(plan);
        if result.outcome == ProfileImportOutcome::Rejected && plan.writes() {
            let name = plan
                .source_path
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default();
            self.import_dialog = Some((
                plan.clone(),
                profile_import::refused(&name, &result.message),
            ));
            self.state.dialog = true;
            return;
        }
        if let (ProfileImportOutcome::Added | ProfileImportOutcome::Replaced, Some(profile)) =
            (result.outcome, &result.profile)
        {
            self.log(format!("profile '{}' imported.", profile.title));
            play(host, UiSound::Confirm);
            // The chooser is rebuilt from the library, so a new profile shows up at once.
            self.rebuild_chooser(host);
            self.chooser.selected_id = Some(profile.id.clone());
        }
    }

    /// The import dialogue of REQ-UI-214 while it is up.
    #[must_use]
    pub fn import_dialog(&self) -> Option<&ProfileImportDialog> {
        self.import_dialog.as_ref().map(|(_, dialog)| dialog)
    }

    /// The first button of the import dialogue: it carries the import out when the dialogue is
    /// the replacement confirmation, and only acknowledges otherwise.
    pub fn confirm_import_dialog(&mut self, host: &mut AppHost) {
        let Some((plan, dialog)) = self.import_dialog.take() else {
            return;
        };
        self.state.dialog = false;
        if dialog.needs_confirmation() {
            self.apply_profile_import(host, &plan);
        }
    }

    /// `Cancel`, or the closing of the dialogue: nothing changes (REQ-UI-214).
    pub fn cancel_import_dialog(&mut self) {
        self.import_dialog = None;
        self.state.dialog = false;
    }

    /// « Importer un profil… » answered with `path`, as the file browser answers it: what a test
    /// drives to reach the dialogues of REQ-UI-214 without a window.
    pub fn choose_profile_to_import(&mut self, host: &mut AppHost, path: &str) {
        self.import_profile(host, path);
    }

    /// Profiles joined the library (the import folder): the chooser shows them.
    pub fn profiles_imported(&mut self, host: &AppHost) {
        self.rebuild_chooser(host);
    }

    fn rebuild_chooser(&mut self, host: &AppHost) {
        let rom = self.chooser.rom_path.clone();
        self.chooser = ProfileChooserModel::new(host.games().library());
        self.chooser.reset(rom.as_deref());
    }

    fn cancel_topmost_modal(&mut self) {
        if self.state.dialog {
            // Case 2: "rien". One leaves the box by its buttons only.
            return;
        }
        if self.state.movie_note {
            self.state.movie_note = false;
        } else if self.state.profile_chooser {
            self.state.profile_chooser = false;
        } else if self.state.file_browser {
            self.state.file_browser = false;
        }
    }

    fn show_data_folder(&mut self, host: &AppHost) {
        let root = host.paths().root.clone();
        self.log(format!("user data folder is {}", root.display()));
        self.effects.push(UiEffect::RevealFolder(root));
    }

    /// Plays a sound of the interface (REQ-AUD-040).
    fn activate(host: &mut AppHost, command: Command, args: CommandArgs) {
        play(host, UiSound::Confirm);
        host.enqueue(command, args);
    }
}

/// Plays `sound` on the interface voice, when the host has a mixer.
fn play(host: &mut AppHost, sound: UiSound) {
    if let Some(mixer) = host.mixer_mut() {
        mixer.play_sound(sound);
    }
}

/// The centre of the display for a window of the given size.
fn centre(ui: &imgui::Ui, width: f32, height: f32) -> [f32; 2] {
    let display = ui.io().display_size;
    [(display[0] - width) * 0.5, (display[1] - height) * 0.5]
}
