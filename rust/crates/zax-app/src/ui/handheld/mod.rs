//! The handheld interface (Rust-only): gamepad only, full-screen lists, no mouse and no
//! keyboard, for 640x480, 720x480 and 720x720 screens. The screens are models
//! ([`rom_list`], [`profile_list`], [`overlay`], [`options`]) that answer a press of a button with
//! a command; [`HandheldUi`] owns them, carries the commands out on the host and draws them.
//! In the console mode of the desktop the mouse acts too, through the same presses
//! ([`pointer`]).

pub mod achievement_grid;
pub mod achievements;
pub mod advanced;
pub mod cheats;
pub mod compat;
pub mod controls;
pub mod defaults;
mod draw;
pub mod exit_combo;
pub mod game_options;
pub mod hacks;
pub mod keyboard;
pub mod layout;
pub mod options;
pub mod overlay;
pub mod overscan;
pub mod pad;
pub mod pointer;
pub mod profile_list;
pub mod rom_list;
pub mod states;

use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};

use zax_platform::ui_image::{PictureUpdate, UiPicture, FIRST_PICTURE_ID};
use zax_render::numerics::Vector3;
use zax_settings::catalogue::SettingId;
use zax_settings::model::SettingsModel;
use zax_settings::values::SettingValue;

use self::achievements::{
    AchievementsCommand, AchievementsModel, Field, KeyboardCommand, KeyboardModel,
};
use self::exit_combo::{ComboEvent, ExitCombo};
use self::game_options::{GameOptionsCommand, GameOptionsModel};
use self::hacks::{HacksCommand, HacksModel, HacksView};
use self::layout::Metrics;
use self::options::{HandheldOptionsModel, OptionsCommand};
use self::overlay::{CameraPreset, OverlayCommand, OverlayModel};
use self::overscan::{OverscanCommand, OverscanModel};
use self::pad::{PadButton, PadState};
use crate::input::hotkey::{ConsoleShortcut, HotkeyButton, MenuRule};
use self::pointer::{PointerInput, Zone};
use self::profile_list::{ProfileListCommand, ProfileListModel};
use self::rom_list::{ProfileMatch, RomEntry, RomListCommand, RomListModel};
use self::states::{SlotState, StatesCommand, StatesMode, StatesModel};
use self::controls::{ControlsCommand, ControlsScreen};
use super::profile_chooser::{ProfileChoice, ProfileChooserModel};
use super::zax_ui::{UiEffect, UiFrame};
use crate::application::AppHost;
use crate::emulation::commands::{Command, CommandArgs};
use crate::emulation::game_catalog::GameCatalog as _;
use crate::emulation::host::{HostEvent, SlotPatchStatus};
use crate::ui::{keys, strings};

/// The texture id of the thumbnail the save state screen shows.
pub const STATE_PICTURE_ID: usize = FIRST_PICTURE_ID;

/// The screen in front.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    /// The list of games.
    Home,
    /// The profiles of one game.
    Profiles,
    /// The reduced options.
    Options,
    /// The options of one game, from the list of games.
    GameOptions,
    /// The hacks of one game (Rust-only): from the list, its options or the in-game menu.
    Hacks,
    /// The controls (lot CONTROLLER): the sections of the desktop's Controls window, as lists.
    Controls,
    /// The overscan (Rust-only): from the options, or a game's from its options.
    Overscan,
    /// The in-game menu.
    Overlay,
    /// The save state slots, to save or to load (from the in-game menu).
    States,
    /// RetroAchievements' switches and account (Rust-only), from the options.
    Achievements,
    /// The keyboard on the screen, typing a field of the RetroAchievements screen.
    Keyboard,
    /// The game's achievements, from the RetroAchievements screen.
    AchievementList,
    /// A game's achievements as a grid of icons (Rust-only): from the list or the in-game menu.
    AchievementGrid,
    /// The cheats of the game in play (lot CHEATS), from the in-game menu.
    Cheats,
    /// The game itself, with no interface.
    InGame,
}

/// What the console mode of the desktop asks of the desktop, which then takes over.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DesktopRequest {
    /// The Controls window (lot CONTROLLER): its row of the console mode's Controls screen.
    Controls,
}

/// A list scrolled away from its selection (owner request).
#[derive(Debug, Clone, Copy, Default)]
struct ListScroll {
    /// The first row the scrollbar, the wheel or a finger scrolled the list to; none while the
    /// list follows its selection, which any press of the pad brings back.
    first: Option<usize>,
    /// Whether the pointer holds the scrollbar.
    dragging: bool,
}

/// Guide in game: the tracker of its presses, and whether the menu opens on this frame.
#[derive(Debug, Clone, Copy, Default)]
struct GuideFollow {
    menu: crate::input::hotkey::GuideMenu,
    opens: bool,
    /// The menu button of the screen (the touch pad's).
    touch: TouchMenu,
}

/// The menu button of the screen: held at the last frame, and pressed since the last update.
#[derive(Debug, Clone, Copy, Default)]
struct TouchMenu {
    held: bool,
    pressed: bool,
}

/// The handheld interface.
pub struct HandheldUi {
    screen: Screen,
    /// Where the options go back to: the home screen, or the in-game menu.
    return_to: Screen,
    roms_directory: PathBuf,
    roms: RomListModel,
    library: Vec<ProfileChoice>,
    profiles: Option<ProfileListModel>,
    overlay: OverlayModel,
    options: HandheldOptionsModel,
    game_options: Option<GameOptionsModel>,
    /// The hacks of one game, while their screen is open.
    hacks: Option<HacksModel>,
    /// The cheats of the game in play, while their screen is open (lot CHEATS).
    cheats: Option<cheats::CheatsPage>,
    /// The widescreen button held (owner request: released, it turns the widescreen on with
    /// everything or off; held, it shows its settings).
    widescreen_hold: Option<WidescreenHold>,
    /// The seconds the in-game menu's Exit has been held (owner request, 2026-11-29: released,
    /// it quits; held, the program restarts).
    exit_hold: Option<f32>,
    /// A finger or the mouse that pressed A on a row and stays down: A held for the holds of
    /// the widescreen button and of Exit, as a pad's A would be (owner, web page, 2026-12-24).
    pointer_holds_a: bool,
    /// Where the hacks go back to: the list, the game's options or the in-game menu.
    hacks_return: Screen,
    /// The Controls screen (lot CONTROLLER, P6).
    controls: ControlsScreen,
    /// The overscan's screen; a game's goes back to its options, the other to the options.
    overscan: OverscanModel,
    combo: ExitCombo,
    /// Seconds until the next look for a game another application asked for
    /// (`launch_request`).
    launch_wait: f32,
    /// The ROM another application asked for and wants to have back on quitting it.
    return_on_quit: Option<std::path::PathBuf>,
    /// Whether "Back to library" was chosen (lot LAUNCH-OUTSIDE): the list shows the ROM folder,
    /// not the files of the command line.
    library_chosen: bool,
    /// The archive of several games whose list is shown (owner request): its games under a row
    /// that goes back to the folder, on the archive's row.
    opened_archive: Option<PathBuf>,
    /// The rows of the list before the filter: [`Self::roms`] shows those the filter keeps.
    unfiltered: Vec<RomEntry>,
    /// The text that filters the list (owner request), case-insensitive, in the names.
    filter: String,
    /// Whether the filter's field types: the keyboard's keys type in it.
    filter_typing: bool,
    metrics: Metrics,
    heading_font: Option<imgui::FontId>,
    effects: Vec<UiEffect>,
    camera_memory: CameraMemory,
    /// Guide in game (lot CONTROLLER P4): when the console menu opens on it.
    guide: GuideFollow,
    /// How long Y has been held in game, while it is, and whether the hold already acted.
    flat_view: Option<(f32, bool)>,
    /// The game the list rests on and for how long, until it is studied (owner request).
    resting_on: Option<(PathBuf, f32)>,
    /// Where the head-on 2D picture of a held Y stands.
    head_on: HeadOn,
    /// Whether the game was in 2D at the last look: going into it puts the picture head on,
    /// leaving it gives the camera back.
    was_two_dimensional: bool,
    states: StatesModel,
    /// The slot and the save time of the thumbnail shown, and whether it has one.
    shown_picture: Option<(String, i64, bool)>,
    /// The changes of the pictures, for the renderer.
    pictures: Vec<PictureUpdate>,
    /// Whether the host waits for an answer to a question, which the interface then asks.
    confirming: bool,
    /// Where the save state screen goes back to: the in-game menu, or the game when a shortcut
    /// of the desktop opened it.
    states_return: Screen,
    /// Whether this is a handheld, rather than the console mode of the desktop (F1).
    device: bool,
    /// What the console mode of the desktop asks of the desktop
    /// ([`Self::take_desktop_request`]).
    desktop_request: Option<DesktopRequest>,
    /// The sizes the desktop pins, its fonts being baked once whatever the window becomes.
    fixed_metrics: Option<Metrics>,
    /// The body face of the desktop's console mode; a handheld's is the atlas default.
    body_font: Option<imgui::FontId>,
    /// Where the rows and the hints of the last drawn screen lie, for the mouse.
    zones: RefCell<Vec<Zone>>,
    /// The rank of the selected row of the list drawn last, for the clicks.
    focus_rank: Cell<Option<usize>>,
    /// The rows the list drawn last shows and how many a selection can rest on: a page of
    /// Page Up and Page Down.
    list_span: Cell<(usize, usize)>,
    /// The list scrolled by its scrollbar, the wheel or a finger (owner request).
    scroll: ListScroll,
    /// How many lines the bar of hints took at the last drawing.
    hint_lines: Cell<u8>,
    /// The RetroAchievements screen.
    achievements: AchievementsModel,
    /// The keyboard on the screen, while it types.
    keyboard: Option<KeyboardModel>,
    /// How far the list of the game's achievements is scrolled, in pixels, and how far it can
    /// go (known once drawn).
    list_scroll: f32,
    list_scroll_max: Cell<f32>,
    /// The first row of the in-game menu shown when it is taller than the screen (owner
    /// request: a small window, or a page under its browser's bars, scrolls it).
    overlay_first: Cell<usize>,
    /// The grid of a game's achievements, while it shows, and the screen it goes back to.
    grid: Option<(achievement_grid::AchievementGridModel, Screen)>,
}

/// L2 in game (Rust-only, owner request): held, it keeps the camera's angles and distance; a
/// short press puts them back.
#[derive(Debug, Default)]
struct CameraMemory {
    /// How long L2 has been held, while it is.
    held: Option<f32>,
    /// Whether this hold already kept the camera.
    kept: bool,
    /// The kept angles and distance.
    saved: Option<(Vector3, f32)>,
}

/// The head-on 2D picture a held Y asks for: it waits for the 2D mode to show, then stays until
/// the game leaves the 2D mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HeadOn {
    Off,
    /// Asked for, the switch to 2D not done yet.
    Waiting,
    /// Shown.
    Shown,
}

/// How often the console interface looks for a game another application asked for.
const LAUNCH_CHECK_SECONDS: f32 = 0.5;
/// How long L2 is held to keep the camera, and Y to see the game in 2D from the front.
const CAMERA_KEEP_SECONDS: f32 = 0.6;
/// How long the widescreen button is held before its settings open.
const WIDESCREEN_HOLD_SECONDS: f32 = 0.5;
/// How long the in-game menu's Exit is held to restart the program rather than quit.
const RESTART_HOLD_SECONDS: f32 = 0.8;
/// Seconds the list rests on a game before its ROM is studied (owner request).
const STUDY_AFTER_SECONDS: f32 = 1.0;

/// The widescreen of a game asked for with a button (A in the in-game menu or on the widescreen
/// row of its options, L2 on the list), which may be held.
#[derive(Debug, Clone)]
pub(super) struct WidescreenHold {
    button: PadButton,
    rom: PathBuf,
    title: Option<String>,
    /// The screen its settings go back to.
    return_to: Screen,
    held: f32,
}

impl HandheldUi {
    /// The interface for a display `height` pixels high, listing the ROMs of `roms_directory`.
    #[must_use]
    pub fn new(host: &AppHost, roms_directory: PathBuf, height: f32) -> Self {
        let mut ui = Self {
            screen: Screen::Home,
            return_to: Screen::Home,
            roms_directory,
            roms: RomListModel::default(),
            library: Vec::new(),
            profiles: None,
            overlay: OverlayModel::new(),
            options: HandheldOptionsModel::new(),
            game_options: None,
            hacks: None,
            cheats: None,
            widescreen_hold: None,
            exit_hold: None,
            pointer_holds_a: false,
            hacks_return: Screen::Home,
            overscan: OverscanModel::new(false),
            controls: ControlsScreen::default(),
            combo: ExitCombo::new(),
            launch_wait: 0.0,
            return_on_quit: None,
            library_chosen: false,
            opened_archive: None,
            unfiltered: Vec::new(),
            filter: String::new(),
            filter_typing: false,
            metrics: Metrics::for_height(height),
            heading_font: None,
            effects: Vec::new(),
            camera_memory: CameraMemory::default(),
            guide: GuideFollow::default(),
            resting_on: None,
            flat_view: None,
            head_on: HeadOn::Off,
            was_two_dimensional: false,
            states: StatesModel::new(StatesMode::Save, 1),
            states_return: Screen::Overlay,
            device: true,
            desktop_request: None,
            fixed_metrics: None,
            body_font: None,
            shown_picture: None,
            pictures: Vec::new(),
            confirming: false,
            zones: RefCell::new(Vec::new()),
            focus_rank: Cell::new(None),
            list_span: Cell::new((0, 0)),
            scroll: ListScroll::default(),
            hint_lines: Cell::new(1),
            achievements: AchievementsModel::new(),
            keyboard: None,
            list_scroll: 0.0,
            list_scroll_max: Cell::new(0.0),
            overlay_first: Cell::new(0),
            grid: None,
        };
        ui.refresh_roms(host);
        ui
    }

    /// The face of the titles.
    pub const fn set_heading_font(&mut self, font: Option<imgui::FontId>) {
        self.heading_font = font;
    }

    /// Makes this the console mode of the desktop (Rust-only, owner request): the sizes of its
    /// fonts, baked for `metrics`, and the body face. Holding Select and Start does not quit
    /// there.
    pub const fn use_on_desktop(&mut self, metrics: Metrics, body_font: Option<imgui::FontId>) {
        self.device = false;
        self.fixed_metrics = Some(metrics);
        self.metrics = metrics;
        self.body_font = body_font;
    }

    /// The sizes of the screens for a display `height` pixels high.
    fn metrics_for(&self, height: f32) -> Metrics {
        self.fixed_metrics
            .unwrap_or_else(|| Metrics::for_height(height))
    }

    /// The body face, for the drawing.
    pub(super) const fn body_font(&self) -> Option<imgui::FontId> {
        self.body_font
    }

    /// Leaves the console mode of the desktop: a menu open over the game closes and the game
    /// goes on; with no game, the list is what comes back next time.
    pub fn leave_for_desktop(&mut self, host: &mut AppHost) {
        self.game_options = None;
        self.hacks = None;
        self.flat_view = None;
        if host.current_game_id().is_some() {
            if self.screen != Screen::InGame {
                host.enqueue(Command::Resume, CommandArgs::default());
            }
            self.screen = Screen::InGame;
        } else {
            self.screen = Screen::Home;
            self.return_to = Screen::Home;
        }
    }

    /// F1 of the desktop, whose console screens and menu bar are one interface (owner request,
    /// 2026-12-31): opens the menu over the game in play, or closes whatever console screen is
    /// over it and the game goes on. Nothing without a game: the list stays.
    pub fn toggle_game_menu(&mut self, host: &mut AppHost) {
        if host.current_game_id().is_none() || host.is_loading() {
            return;
        }
        if self.screen == Screen::InGame {
            self.toggle_overlay(host);
        } else {
            self.leave_for_desktop(host);
        }
    }

    /// Opens the save state screen over the game in play, which pauses (a shortcut of the
    /// desktop); going back resumes it. False with no game.
    pub fn open_states(&mut self, mode: StatesMode, host: &mut AppHost) -> bool {
        if host.current_game_id().is_none() || host.is_loading() {
            return false;
        }
        match self.screen {
            Screen::InGame => {
                host.enqueue(Command::Pause, CommandArgs::default());
                self.states_return = Screen::InGame;
            }
            Screen::States => {}
            _ => self.states_return = Screen::Overlay,
        }
        self.states = StatesModel::new(mode, self.overlay.slot());
        self.screen = Screen::States;
        true
    }

    /// The screen in front.
    #[must_use]
    pub const fn screen(&self) -> Screen {
        self.screen
    }

    /// Whether the interface holds the input: everything but the game.
    #[must_use]
    pub fn is_modal(&self) -> bool {
        self.screen != Screen::InGame || self.confirming
    }

    /// The changes of the interface's pictures since the last call, for the renderer.
    pub fn take_picture_updates(&mut self) -> Vec<PictureUpdate> {
        std::mem::take(&mut self.pictures)
    }

    /// What the interface asked of the application since the last call.
    pub fn take_effects(&mut self) -> Vec<UiEffect> {
        std::mem::take(&mut self.effects)
    }

    /// What the console mode asked of the desktop since the last call (lot CONTROLLER).
    pub const fn take_desktop_request(&mut self) -> Option<DesktopRequest> {
        self.desktop_request.take()
    }

    /// Reads the ROM folder again and finds the profile of each game.
    pub fn refresh_roms(&mut self, host: &AppHost) {
        // One look at the disk per file while the list is made (owner request).
        crate::persistence::rom_crc_cache::with_stamp_memo(|| self.make_rom_list(host));
    }

    fn make_rom_list(&mut self, host: &AppHost) {
        self.library = ProfileChooserModel::new(host.games().library())
            .all()
            .to_vec();
        // Lot LAUNCH-OUTSIDE: the files of the command line alone, under "Back to library",
        // until it is chosen.
        let outside = !self.library_chosen && !host.outside_library_roms().is_empty();
        // Web build: the games of the pages of games, downloaded when played (owner request).
        let mut entries = if let Some(archive) = &self.opened_archive {
            host.known_archive_games(archive)
                .unwrap_or_default()
                .iter()
                .map(|entry| {
                    RomEntry::new(crate::emulation::rom_file::member_path(archive, entry))
                })
                .collect::<Vec<RomEntry>>()
                
        } else if outside {
            host.outside_library_roms()
                .iter()
                .map(|rom| RomEntry::new(PathBuf::from(rom)))
                .collect()
        } else {
            rom_list::with_remote_games(
                rom_list::scan(&self.roms_directory),
                &crate::web_bridge::remote_games(),
            )
        };
        // The widescreen of the games without one of their own: the global value.
        let mut global = host.settings().clone();
        global.clear_session_layer();
        global.clear_game_values();
        let global_on = global.get(SettingId::VideoWidescreen).as_int() != 0;
        // An archive the background listed: none of its games, out of the list; several, a
        // folder of them (owner request). Not listed yet, a row like a game's meanwhile.
        entries.retain_mut(|entry| {
            if entry.archive.is_none() {
                return true;
            }
            match host.known_archive_games(&entry.path) {
                Some(games) if games.is_empty() => false,
                Some(games) => {
                    entry.archive_games = games.len();
                    true
                }
                None => true,
            }
        });
        for entry in entries.iter_mut().filter(|entry| entry.is_game()) {
            entry.crc = host.known_rom_crc(&entry.path);
            entry.profile = self.profile_of(host, entry);
            if entry.remote.is_some() {
                // No file to study nor options of its own yet: its widescreen is the name's.
                entry.widescreen_other = hacks::other_rom_patch(entry.profile_title(), &entry.name)
                    .map(|patch| patch.name);
                entry.widescreen_unstudied = entry.widescreen_other.is_some();
                continue;
            }
            Self::find_widescreen(host, entry);
            entry.widescreen_on = host
                .game_options(&entry.path.to_string_lossy())
                .iter()
                .find(|(id, _)| *id == SettingId::VideoWidescreen)
                .map_or(global_on, |(_, value)| value.as_int() != 0);
        }
        // REQ-LOOP-076: the Resume entry heads the enumeration of the games, the library's only
        // (lot LAUNCH-OUTSIDE): over the command line's files, "Back to library" heads instead.
        if let Some(archive) = &self.opened_archive {
            entries.insert(0, RomEntry::close_archive_row(archive));
        } else if outside {
            entries.insert(0, RomEntry::library_row());
        } else if let Some(game) = host.resume_game_title() {
            entries.insert(0, RomEntry::resume_row(&game));
        }
        // Lot GAMEHASH: the files the hash cache has not seen are hashed in the background, once
        // each, so that the game database can be asked for them (`take_rom_hashes`).
        host.hash_roms_in_background(
            entries
                .iter()
                .filter(|entry| entry.remote.is_none() && entry.is_game())
                .map(|entry| entry.path.clone()),
        );
        if self.opened_archive.is_some() {
            // Owner request: the verified dumps first, [!] then [!!], each in the archive's order.
            entries.sort_by_key(|entry| (!entry.close_archive, verified_rank(&entry.name)));
        }
        self.unfiltered = entries;
        self.apply_filter();
    }

    /// Shows the rows of [`Self::unfiltered`] the filter keeps: the heading rows (Resume, back)
    /// always, the games and folders whose name has the filter's text.
    fn apply_filter(&mut self) {
        let wanted = self.filter.to_lowercase();
        let kept: Vec<RomEntry> = self
            .unfiltered
            .iter()
            .filter(|entry| {
                wanted.is_empty()
                    || !entry.is_listed_game()
                    || entry.name.to_lowercase().contains(&wanted)
            })
            .cloned()
            .collect();
        self.roms.replace(kept);
    }

    /// Changes the row of `path`, in the list and in its unfiltered rows.
    fn change_row(&mut self, path: &Path, mut change: impl FnMut(&mut RomEntry)) {
        for entry in self
            .unfiltered
            .iter_mut()
            .chain(self.roms.entries_mut().iter_mut())
            .filter(|entry| entry.path == path)
        {
            change(entry);
        }
    }

    /// Whether the list has a filter (owner request); not on a `PortMaster` handheld, which has
    /// no keyboard.
    #[must_use]
    pub const fn filter_available(&self) -> bool {
        !(self.device && cfg!(target_os = "linux"))
    }

    /// The text that filters the list.
    #[must_use]
    pub fn filter(&self) -> &str {
        &self.filter
    }

    /// Whether the filter's field types.
    #[must_use]
    pub const fn filter_typing(&self) -> bool {
        self.filter_typing
    }

    /// The filter's field takes the keyboard (a click on it, Ctrl+F or /).
    pub fn start_filter(&mut self) {
        if self.filter_available() && self.screen == Screen::Home {
            self.filter_typing = true;
        }
    }

    /// The filter's field lets the keyboard go, its text kept.
    pub fn stop_filter(&mut self) {
        self.filter_typing = false;
    }

    /// Empties the filter (its clear button, Escape in the field).
    pub fn clear_filter(&mut self) {
        self.filter_typing = false;
        if !self.filter.is_empty() {
            self.filter.clear();
            self.apply_filter();
        }
    }

    /// Text typed in the filter's field.
    fn type_filter(&mut self, text: &str) {
        self.filter
            .extend(text.chars().filter(|character| !character.is_control()));
        self.apply_filter();
        self.select_first_game();
    }

    /// The filter's field's backspace.
    fn erase_filter(&mut self) {
        if self.filter.pop().is_some() {
            self.apply_filter();
            self.select_first_game();
        }
    }

    /// Selects the first game or folder of the list (under its heading row, if any).
    fn select_first_game(&mut self) {
        if let Some(index) = self
            .roms
            .entries()
            .iter()
            .position(RomEntry::is_listed_game)
        {
            self.roms.select_index(index);
        }
    }

    /// A letter typed on the list (owner request): the next game it starts the name of.
    pub fn jump_to_letter(&mut self, letter: char) {
        if self.screen == Screen::Home && !self.filter_typing && letter.is_alphanumeric() {
            self.roms.jump_to_initial(letter);
        }
    }

    /// The ROMs hashed in the background since the last frame: their profile and their
    /// widescreen are found again with their data CRC (lot GAMEHASH). The widescreen stays
    /// provisional (dark grey, `widescreen_unstudied`) until the ROM is studied.
    fn take_rom_hashes(&mut self, host: &AppHost) {
        let hashed: std::collections::HashSet<PathBuf> =
            host.take_rom_hashes().into_iter().collect();
        if hashed.is_empty() {
            return;
        }
        // Only the rows of what came back change, one by one: a folder of thousands of archives
        // listed as they come must not make the whole list again at every frame (owner request,
        // the scrolling slowed down).
        let mut changed = false;
        let mut removed: std::collections::HashSet<PathBuf> = std::collections::HashSet::new();
        for index in 0..self.unfiltered.len() {
            let Some(mut entry) = self
                .unfiltered
                .get(index)
                .filter(|entry| hashed.contains(&entry.path))
                .cloned()
            else {
                continue;
            };
            if entry.archive.is_some() && !entry.close_archive {
                match host.known_archive_games(&entry.path) {
                    // No game in it: out of the list.
                    Some(games) if games.is_empty() => {
                        removed.insert(entry.path.clone());
                        continue;
                    }
                    Some(games) => entry.archive_games = games.len(),
                    None => {}
                }
            }
            if entry.is_game() {
                entry.crc = host.known_rom_crc(&entry.path);
                entry.profile = self.profile_of(host, &entry);
                Self::find_widescreen(host, &mut entry);
            } else if entry.is_folder() {
                entry.crc = None;
                entry.profile = None;
                entry.widescreen = false;
                entry.widescreen_other = None;
            }
            if let Some(slot) = self.unfiltered.get_mut(index) {
                *slot = entry;
                changed = true;
            }
        }
        if !removed.is_empty() {
            self.unfiltered
                .retain(|entry| entry.close_archive || !removed.contains(&entry.path));
            changed = true;
        }
        if changed {
            self.apply_filter();
        }
    }

    /// Whether a widescreen hack fits the game of `entry`, without reading its file (owner
    /// request): what the study of the ROM found (its hacks screen, its start), or the CRC the
    /// cache keeps, or else the patch its profile or its name says, not studied yet.
    fn find_widescreen(host: &AppHost, entry: &mut RomEntry) {
        use crate::persistence::hack_compat_cache::Certificate;
        entry.crc = host.known_rom_crc(&entry.path);
        let certificate = host.rom_certificate(&entry.path);
        entry.widescreen = match &certificate {
            Some(Certificate::Fits { .. }) => true,
            Some(Certificate::Unfit) => false,
            None => entry
                .crc
                .is_some_and(zax_nes::builtin_patches::widescreen_capable),
        };
        entry.widescreen_other = (!entry.widescreen)
            .then(|| hacks::other_rom_patch(entry.profile_title(), &entry.name))
            .flatten()
            .map(|patch| patch.name);
        entry.widescreen_unstudied =
            certificate.is_none() && !entry.widescreen && entry.widescreen_other.is_some();
        let own = host.game_options(&entry.path.to_string_lossy());
        entry.widescreen_forced = entry.widescreen_other.is_some_and(|patch| {
            own.iter()
                .any(|(id, value)| *id == SettingId::EmuForcedPatch && value.as_text() == patch)
        });
    }

    /// The list shows what the study of the ROM in `path` found, once its hacks screen opened
    /// or its game started.
    fn note_study(&mut self, path: &Path, host: &AppHost) {
        self.change_row(path, |entry| Self::find_widescreen(host, entry));
    }

    /// The profile a game plays with: the one remembered for the file, the one that owns the
    /// file, the one the game database gives its data CRC (lot GAMEHASH: made for this image,
    /// else its game's built-in one, else its game's 3dSen one), or else one that carries the
    /// game's name.
    fn profile_of(&self, host: &AppHost, entry: &RomEntry) -> Option<ProfileMatch> {
        let path = entry.path.to_string_lossy();
        let remembered = host
            .settings_store()
            .and_then(|store| store.games().profile_for(&path).map(str::to_owned))
            .filter(|id| host.games().exists(id));
        // A remembered "2D Mode", retired, reads as "No profile" (owner request).
        let retired = host.games().two_dimensional_mode_id();
        let remembered = remembered.map(|id| {
            if retired.as_deref() == Some(id.as_str()) {
                host.games().default_three_dimensional_id().unwrap_or(id)
            } else {
                id
            }
        });
        let generic = |id: &str| {
            retired.as_deref() == Some(id)
                || host.games().default_three_dimensional_id().as_deref() == Some(id)
        };
        let real = || {
            host.games()
                .game_for_rom(&path)
                .filter(|id| !generic(id))
                .or_else(|| {
                    host.games()
                        .game_for_profile_names(&crate::gamedb::profile_names(entry.crc?))
                })
        };
        // "No profile" remembered gives way to a profile of the ROM the library got after the
        // choice (owner request), as when the game is launched.
        let chosen_at = host
            .settings_store()
            .map_or(0, |store| store.games().profile_time_for(&path));
        let remembered = match remembered {
            Some(id) if generic(&id) => real()
                .filter(|real| host.games().added_at(real) > chosen_at)
                .or(Some(id)),
            other => other,
        };
        let known = remembered.or_else(real);
        let choice = known
            .and_then(|id| self.library.iter().find(|choice| choice.id == id))
            .or_else(|| {
                rom_list::matching_profiles(&self.library, &entry.name)
                    .into_iter()
                    .next()
            })?;
        Some(ProfileMatch {
            id: choice.id.clone(),
            title: choice.title.clone(),
            two_dimensional: choice.is_two_dimensional,
        })
    }

    /// Takes one event of the host: a window asked for by a command.
    pub fn handle_host_event(&mut self, host: &AppHost, event: HostEvent) {
        let HostEvent::UiRequested { command, args } = event else {
            return;
        };
        match command {
            Command::ChooseProfile => {
                let entry = args
                    .text
                    .as_deref()
                    .map(|path| RomEntry::new(PathBuf::from(path)));
                if let Some(entry) = entry {
                    self.open_profiles(&entry);
                }
            }
            Command::ShowOptions => self.open_options(host),
            // Web build: the page's own dialogue (prepackaged ROMs, drop, the player's files).
            Command::OpenRom if crate::web_bridge::active() => {
                crate::web_bridge::request_open_dialog();
            }
            other => self.effects.push(UiEffect::Log(format!(
                "the handheld interface has nothing to do for '{}'.",
                other.name()
            ))),
        }
    }

    /// One frame of input: the exit combination, the menu button and the presses of the screen.
    pub fn update(&mut self, pad: &PadState, seconds: f32, frame: &mut UiFrame<'_>) {
        self.confirming =
            frame.host.pending_confirmation().is_some() || frame.host.bezel_window().is_some();
        self.take_launch_request(seconds, frame.host);
        self.follow_the_game(frame.host);
        self.update_combo(pad, seconds, frame.host);
        // A capture that ends this frame ended on the press that was bound: that press, sampled
        // before this update, is not a press of the screen as well (B would leave the list, A
        // start another capture). The screen's own guard cannot see it, the capture being over.
        let capture_ended =
            self.screen == Screen::Controls && self.controls.update(seconds, frame);
        // P4: the console's fixed buttons go through the Hotkey layer of the pads: a button a
        // Zapper of the game has is Hotkey + button meanwhile.
        let memory = frame
            .input
            .console_button(ConsoleShortcut::CameraMemory, pad.is_held(PadButton::L2));
        let flat = frame
            .input
            .console_button(ConsoleShortcut::HeadOn, pad.is_held(PadButton::Y));
        self.update_camera_memory(memory, seconds, frame.host);
        self.update_flat_view(flat, seconds, frame.host);
        self.follow_guide(pad, seconds, frame);
        if self.guide.menu.take_armed() {
            frame
                .host
                .notifications
                .show_normal(&strings::get("controls.guide_again"));
        }
        self.update_widescreen_hold(pad, seconds, frame.host);
        self.update_exit_hold(pad, seconds, frame.host);
        self.update_resting_study(seconds, frame.host);
        self.take_rom_hashes(frame.host);
        if capture_ended {
            return;
        }
        let presses: Vec<PadButton> = pad.presses().collect();
        for button in presses.iter().copied() {
            // A key that is A and Start at once (Enter) plays the game once, and Start with
            // Select held is the exit combination.
            let both = button == PadButton::Start
                && (presses.contains(&PadButton::A) || pad.is_held(PadButton::Select));
            if both && self.screen == Screen::Home {
                continue;
            }
            self.press(button, frame);
        }
        // The screen's own menu button opens it at once: it is no pad's Guide, which may be a
        // Hotkey held for a combination and so waits for its release.
        self.guide.opens |= std::mem::take(&mut self.guide.touch.pressed);
        // A Guide that opens the menu on its release has no press on this frame.
        if !self.confirming {
            self.open_on_guide(frame.host);
        }
        self.guide.opens = false;
    }

    /// Whether the game is on the screen, no menu over it.
    #[must_use]
    pub fn in_game(&self) -> bool {
        self.screen == Screen::InGame
    }

    /// The menu button of the screen (the touch pad's, on the web page), held or not: its press
    /// opens the in-game menu at the next update, whatever the pads' Guide does.
    pub const fn set_touch_menu(&mut self, held: bool) {
        if held && !self.guide.touch.held {
            self.guide.touch.pressed = true;
        }
        self.guide.touch.held = held;
    }

    /// Opens the console menu if Guide asked for it on this frame, once.
    fn open_on_guide(&mut self, host: &mut AppHost) {
        if std::mem::take(&mut self.guide.opens) && self.screen == Screen::InGame {
            self.toggle_overlay(host);
        }
    }

    /// One press of a button in game. X: the default view (owner request); Guide, Y and L2
    /// are followed by `follow_guide`, `update_flat_view` and `update_camera_memory`.
    fn press_in_game(button: PadButton, frame: &mut UiFrame<'_>) {
        let view = button == PadButton::X;
        if frame.input.console_button(ConsoleShortcut::DefaultView, view) {
            frame
                .host
                .enqueue(Command::ResetView, CommandArgs::default());
        }
    }

    /// Guide in game (lot CONTROLLER P4): the console menu opens on its press, on the release
    /// of a press alone when the pads have Hotkey combinations, or on a double press while a
    /// shortcut is moved to Hotkey + control (`crate::input::hotkey::MenuRule`).
    fn follow_guide(&mut self, pad: &PadState, seconds: f32, frame: &UiFrame<'_>) {
        let guide = pad.is_held(PadButton::Menu) || pad.was_pressed(PadButton::Menu);
        if self.screen != Screen::InGame {
            self.guide.menu.idle(guide);
            self.guide.opens = false;
            return;
        }
        let status = frame.input.hotkey_status();
        let guide_is_hotkey = frame.input.bindings().hotkey_button() == HotkeyButton::Guide;
        let rule = MenuRule::of(guide_is_hotkey, status);
        self.guide.opens = self
            .guide
            .menu
            .update(guide, status.combined, seconds, rule);
    }

    /// The widescreen button held: past [`WIDESCREEN_HOLD_SECONDS`] its settings open; let go
    /// before, the widescreen is turned on with everything or off.
    fn update_widescreen_hold(&mut self, pad: &PadState, seconds: f32, host: &mut AppHost) {
        let Some(mut hold) = self.widescreen_hold.take() else {
            return;
        };
        if pad.is_held(hold.button) || self.pointer_holds_a {
            hold.held += seconds;
            if hold.held >= WIDESCREEN_HOLD_SECONDS {
                self.open_hacks(
                    &hold.rom,
                    hold.title.as_deref(),
                    hold.return_to,
                    host,
                    HacksView::Widescreen,
                );
            } else {
                self.widescreen_hold = Some(hold);
            }
            return;
        }
        let mut hacks = HacksModel::for_rom(host, &hold.rom, hold.title.as_deref());
        let defaults = hacks.default_options(host);
        hacks.toggle_widescreen_all(&defaults);
        hacks.apply(host);
        self.note_widescreen(&hold.rom, hacks.widescreen_on());
        // The options of the game are read again, with the widescreen as it is now.
        if hold.return_to == Screen::GameOptions && self.screen == Screen::GameOptions {
            self.open_game_options(&hold.rom, host);
            if let Some(options) = &mut self.game_options {
                options.select(GameOptionsModel::WIDESCREEN_ROW);
            }
        }
    }

    /// The in-game menu's Exit held: past [`RESTART_HOLD_SECONDS`] the program restarts; let go
    /// before, it quits.
    fn update_exit_hold(&mut self, pad: &PadState, seconds: f32, host: &mut AppHost) {
        let Some(held) = self.exit_hold.take() else {
            return;
        };
        if pad.is_held(PadButton::A) || self.pointer_holds_a {
            let held = held + seconds;
            if held >= RESTART_HOLD_SECONDS {
                crate::restart::request();
                host.enqueue(Command::Quit, CommandArgs::default());
            } else {
                self.exit_hold = Some(held);
            }
            return;
        }
        host.enqueue(Command::Quit, CommandArgs::default());
    }

    /// The gear of the widescreen row clicked (owner, 2026-12-24): its settings, from the
    /// in-game menu or the game's options, as a hold of A opens them.
    fn open_widescreen_settings(&mut self, host: &mut AppHost) {
        let (rom, title) = match self.screen {
            Screen::Overlay if draw::playing_with_hacks(host) => {
                let Some(rom) = host.current_rom_path().map(PathBuf::from) else {
                    return;
                };
                (rom, host.current_game_title().map(str::to_owned))
            }
            Screen::GameOptions => {
                let Some(rom) = self
                    .game_options
                    .as_ref()
                    .map(|options| options.rom().clone())
                else {
                    return;
                };
                let title = self.profile_title_of(&rom);
                (rom, title)
            }
            _ => return,
        };
        let return_to = self.screen;
        self.widescreen_hold = None;
        self.open_hacks(&rom, title.as_deref(), return_to, host, HacksView::Widescreen);
    }

    /// Starts a press of the widescreen button `button` for the game in `rom`.
    fn hold_widescreen(
        &mut self,
        button: PadButton,
        rom: PathBuf,
        title: Option<String>,
        return_to: Screen,
    ) {
        self.widescreen_hold = Some(WidescreenHold {
            button,
            rom,
            title,
            return_to,
            held: 0.0,
        });
    }

    /// The mouse of the desktop's console mode (owner request): what it did over the screen
    /// drawn last frame, as presses of the pad. Nothing in game. Whether it pressed A.
    pub fn update_pointer(&mut self, input: &PointerInput, frame: &mut UiFrame<'_>) -> bool {
        if self.screen == Screen::InGame && frame.host.pending_confirmation().is_none() {
            self.scroll.dragging = false;
            return false;
        }
        // The scrollbar of the list (owner request): grabbed, it scrolls the list as long as it
        // is held, and selects nothing; let go, it presses nothing either.
        let bar = self
            .zones
            .borrow()
            .iter()
            .find(|zone| matches!(zone.action, pointer::ZoneAction::Scrollbar { .. }))
            .copied();
        if self.scroll.dragging {
            if input.button == pointer::Hold::Up {
                self.scroll.dragging = false;
            } else if let Some(first) =
                bar.and_then(|bar| pointer::scrolled_first(&bar, input.position[1]))
            {
                self.scroll.first = Some(first);
            }
            return false;
        }
        if input.button == pointer::Hold::Pressed {
            if let Some(bar) = bar.filter(|bar| bar.contains(input.position)) {
                self.scroll.dragging = true;
                self.scroll.first = pointer::scrolled_first(&bar, input.position[1]);
                return false;
            }
        }
        // The wheel and a finger's slide scroll the list too, without moving its selection.
        let mut input = *input;
        if let Some(pointer::Zone {
            action: pointer::ZoneAction::Scrollbar { first, rows, total },
            ..
        }) = bar
        {
            #[allow(clippy::cast_possible_truncation)] // a few notches
            let notches = input.wheel.round() as i64;
            if notches != 0 {
                let last = i64::try_from(total.saturating_sub(rows)).unwrap_or(0);
                let first = i64::try_from(first).unwrap_or(0);
                let next = (first - notches).clamp(0, last);
                self.scroll.first = usize::try_from(next).ok();
            }
            input.wheel = 0.0;
        } else {
            // The in-game menu has no scrollbar: the wheel and a finger's slide move its
            // selection, the rows it shows following it when it is taller than the screen.
            #[allow(clippy::cast_possible_truncation)] // a few notches
            let notches = input.wheel.round() as i64;
            if self.screen == Screen::Overlay && notches != 0 {
                let button = if notches > 0 {
                    PadButton::Up
                } else {
                    PadButton::Down
                };
                for _ in 0..notches.unsigned_abs() {
                    self.press(button, frame);
                }
            }
            input.wheel = 0.0;
        }
        // The filter's field and its clear button (owner request); a click elsewhere lets the
        // field's keyboard go.
        if input.clicked {
            let hit = self
                .zones
                .borrow()
                .iter()
                .rev()
                .find(|zone| zone.contains(input.position))
                .map(|zone| zone.action);
            match hit {
                Some(pointer::ZoneAction::FilterField) => {
                    self.start_filter();
                    return false;
                }
                Some(pointer::ZoneAction::FilterClear) => {
                    self.clear_filter();
                    return false;
                }
                Some(pointer::ZoneAction::Settings) => {
                    self.open_widescreen_settings(frame.host);
                    return false;
                }
                _ => self.stop_filter(),
            }
        }
        let presses = pointer::presses(&self.zones.borrow(), &input, self.focus_rank.get());
        // A click on a row of a long list leaves its rows where they are (owner request): the
        // row clicked stays under the pointer for the click that launches it, where a press
        // of the pad would bring the list back round its new selection.
        let kept = pointer::kept_first(&self.zones.borrow(), &input);
        let pressed_a = presses.contains(&PadButton::A);
        for button in presses {
            self.press(button, frame);
        }
        if kept.is_some() {
            self.scroll.first = kept;
        }
        pressed_a
    }

    /// Whether a finger or the mouse that pressed A on a row is still down: the holds of the
    /// widescreen button and of Exit count it as A held.
    pub const fn set_pointer_holds_a(&mut self, held: bool) {
        self.pointer_holds_a = held;
    }

    /// Whether the pointer holds the scrollbar of a list: a finger doing so does not swipe.
    #[must_use]
    pub const fn scroll_dragging(&self) -> bool {
        self.scroll.dragging
    }

    /// The list resting [`STUDY_AFTER_SECONDS`] on a game not studied yet studies its ROM (owner
    /// request): a few milliseconds, and the list then shows whether a widescreen hack fits it.
    fn update_resting_study(&mut self, seconds: f32, host: &mut AppHost) {
        let selected = (self.screen == Screen::Home && !self.confirming)
            .then(|| self.roms.selected_entry().map(|entry| entry.path.clone()))
            .flatten();
        let Some(path) = selected else {
            self.resting_on = None;
            return;
        };
        let held = match self.resting_on.take() {
            Some((rested, held)) if rested == path => held + seconds,
            _ => 0.0,
        };
        if held < STUDY_AFTER_SECONDS {
            self.resting_on = Some((path, held));
            return;
        }
        // Studied once: the same game stays without a new reading until the list moves.
        self.resting_on = Some((path.clone(), f32::NEG_INFINITY));
        // Read and studied on a thread of its own; the row follows when it comes back
        // (`take_rom_hashes`).
        if host.rom_certificate(&path).is_none() {
            host.study_rom_in_background(&path);
        }
        // Then its achievements, while RetroAchievements is on and someone is signed in.
        host.achievements.study_rom(&path);
    }

    /// Y in game (owner request): a short press switches between 2D and 3D; a hold shows the game
    /// in 2D seen head on, its picture filling the height of the view, as on a television. The
    /// camera is left alone: back in 3D, it has the angle and the zoom it had.
    fn update_flat_view(&mut self, held: bool, seconds: f32, host: &mut AppHost) {
        self.follow_head_on(host);
        if self.screen != Screen::InGame {
            self.flat_view = None;
            return;
        }
        if held {
            let (held, acted) = self.flat_view.get_or_insert((0.0, false));
            *held += seconds;
            if *held >= CAMERA_KEEP_SECONDS && !*acted {
                *acted = true;
                if !host.showing_two_dimensional() {
                    host.enqueue(Command::ToggleTwoDimensional, CommandArgs::default());
                }
                self.head_on = HeadOn::Waiting;
                self.follow_head_on(host);
            }
        } else if let Some((_, acted)) = self.flat_view.take() {
            if !acted {
                host.enqueue(Command::ToggleTwoDimensional, CommandArgs::default());
            }
        }
    }

    /// The head-on picture shows once the game is in 2D, and goes when it leaves it.
    fn follow_head_on(&mut self, host: &mut AppHost) {
        let two_dimensional = host.showing_two_dimensional();
        self.head_on = match (self.head_on, two_dimensional) {
            (HeadOn::Waiting | HeadOn::Shown, true) => HeadOn::Shown,
            (HeadOn::Shown, false) | (HeadOn::Off, _) => HeadOn::Off,
            (HeadOn::Waiting, false) => HeadOn::Waiting,
        };
        // Head on whenever the game goes into 2D (owner request: always from the front, filling
        // the height), not only once asked for; a pull on the picture gives it to the camera
        // until the next time (`crate::head_on_pull`).
        if two_dimensional != self.was_two_dimensional {
            host.scene_mut().picture_head_on = two_dimensional;
        }
        self.was_two_dimensional = two_dimensional;
    }

    /// L2 in game: a hold keeps the camera, a short press puts it back.
    fn update_camera_memory(&mut self, held: bool, seconds: f32, host: &mut AppHost) {
        let memory = &mut self.camera_memory;
        if self.screen != Screen::InGame {
            memory.held = None;
            memory.kept = false;
            return;
        }
        if held {
            let held = memory.held.get_or_insert(0.0);
            *held += seconds;
            if *held >= CAMERA_KEEP_SECONDS && !memory.kept {
                memory.kept = true;
                let current = host.scene().camera.current();
                memory.saved = Some((current.angles, current.distance()));
                host.notifications
                    .show_normal(&strings::get(keys::HANDHELD_CAMERA_KEPT));
            }
        } else if memory.held.take().is_some() && !std::mem::take(&mut memory.kept) {
            if let Some((angles, distance)) = memory.saved {
                let setpoint = host.scene_mut().camera.current_mut();
                setpoint.angles = angles;
                setpoint.set_distance(distance);
                host.notifications
                    .show_normal(&strings::get(keys::HANDHELD_CAMERA_RESTORED));
            }
        }
    }

    /// The thumbnail of the slot selected on the save state screen, read again when the
    /// selection or the slot's state changes.
    fn follow_the_state_picture(&mut self, host: &AppHost) {
        // Called by the drawing, which runs in the screenshot runs too.
        if self.screen != Screen::States {
            return;
        }
        let slot = self.states.slot_id();
        let record = host.slots.find(&slot);
        let saved_at = record
            .filter(|record| record.is_occupied())
            .map_or(0, |record| record.saved_at);
        if self
            .shown_picture
            .as_ref()
            .is_some_and(|(shown, at, _)| (shown.as_str(), *at) == (slot.as_str(), saved_at))
        {
            return;
        }
        let picture = (saved_at != 0)
            .then(|| state_picture(host, &slot))
            .flatten();
        self.shown_picture = Some((slot, saved_at, picture.is_some()));
        self.pictures.push(PictureUpdate {
            id: STATE_PICTURE_ID,
            picture,
        });
    }

    /// Whether the save state screen has a thumbnail to show for its selected slot.
    #[must_use]
    pub fn state_picture_shown(&self) -> bool {
        self.shown_picture
            .as_ref()
            .is_some_and(|(slot, _, shown)| *shown && *slot == self.states.slot_id())
    }

    /// The save state screen.
    #[must_use]
    pub const fn states(&self) -> &StatesModel {
        &self.states
    }

    /// The screen follows the game: it hides when one runs and comes back when it stops.
    fn follow_the_game(&mut self, host: &AppHost) {
        let playing = host.current_game_id().is_some() || host.is_loading();
        let hacks_of_the_list = self.hacks_return != Screen::Overlay;
        match (playing, self.screen) {
            (true, Screen::Home | Screen::Profiles | Screen::GameOptions) => {
                self.game_options = None;
                self.screen = Screen::InGame;
            }
            (true, Screen::Overscan) if self.overscan.is_game() => {
                self.game_options = None;
                self.screen = Screen::InGame;
            }
            (true, Screen::Hacks) if hacks_of_the_list => {
                self.game_options = None;
                self.hacks = None;
                self.screen = Screen::InGame;
            }
            (false, Screen::Hacks) if !hacks_of_the_list => {
                self.hacks = None;
                self.show_home(host);
            }
            (false, Screen::InGame | Screen::Overlay | Screen::States) => self.show_home(host),
            _ => {}
        }
    }

    fn show_home(&mut self, host: &AppHost) {
        self.screen = Screen::Home;
        self.return_to = Screen::Home;
        self.refresh_roms(host);
    }

    fn update_combo(&mut self, pad: &PadState, seconds: f32, host: &mut AppHost) {
        let both = pad.is_held(PadButton::Select) && pad.is_held(PadButton::Start);
        match self.combo.update(seconds, both) {
            // The PortMaster convention; a desktop has its window to close.
            ComboEvent::Quit if self.device => {
                host.enqueue(Command::Quit, CommandArgs::default());
            }
            ComboEvent::Tap if menu_is_select_start(host) => self.toggle_overlay(host),
            ComboEvent::Quit | ComboEvent::Tap | ComboEvent::Idle => {}
        }
    }

    /// The menu button or the combination: opens the in-game menu, or closes it.
    fn toggle_overlay(&mut self, host: &mut AppHost) {
        match self.screen {
            Screen::InGame => {
                host.enqueue(Command::Pause, CommandArgs::default());
                self.overlay.reopen();
                self.overlay
                    .set_achievements(host.achievements.is_enabled());
                self.overlay.set_robot(host.game_rob().is_some());
                self.overlay.set_microphone(host.microphone_game());
                self.screen = Screen::Overlay;
            }
            Screen::Overlay => self.carry_out_overlay(OverlayCommand::Resume, host),
            _ => {}
        }
    }

    /// A game another application asked for (an Android frontend): played at once, in place
    /// of the one playing. Looked for twice a second.
    fn take_launch_request(&mut self, seconds: f32, host: &mut AppHost) {
        self.launch_wait -= seconds;
        if self.launch_wait > 0.0 {
            return;
        }
        self.launch_wait = LAUNCH_CHECK_SECONDS;
        let Some(request) = crate::launch_request::take(&host.paths().root) else {
            return;
        };
        crate::app_log::line(&format!("launch request: {}", request.rom.display()));
        self.return_on_quit = request.return_on_quit.then(|| request.rom.clone());
        // Played as from the list: the profile that matches it, else in 2D.
        if self.library.is_empty() {
            self.refresh_roms(host);
        }
        let entry = RomEntry::new(request.rom);
        let profile = self
            .profile_of(host, &entry)
            .map(|profile| profile.id)
            .or_else(|| host.games().default_three_dimensional_id())
            .or_else(|| host.games().two_dimensional_mode_id());
        let rom = entry.path.to_string_lossy();
        match profile {
            Some(id) => host.launch_rom_with_profile(&rom, &id),
            None => host.enqueue(Command::OpenRom, CommandArgs::of_text(&rom)),
        }
        if matches!(self.screen, Screen::Overlay | Screen::States) {
            self.screen = Screen::InGame;
        }
    }

    /// A screenful of rows (owner request): that many presses of up or down, stopping at the
    /// list's ends rather than going round.
    fn press_page(&mut self, button: PadButton, frame: &mut UiFrame<'_>) {
        let (rows, count) = self.list_span.get();
        let focus = self.focus_rank.get().unwrap_or(0);
        let room = rows.saturating_sub(1).max(1);
        let (step, presses) = if button == PadButton::PageUp {
            (PadButton::Up, room.min(focus))
        } else {
            (
                PadButton::Down,
                room.min(count.saturating_sub(1).saturating_sub(focus)),
            )
        };
        for _ in 0..presses {
            self.press(step, frame);
        }
        // The rank the presses reached, for a second page before the next drawing.
        self.focus_rank.set(Some(if button == PadButton::PageUp {
            focus - presses
        } else {
            focus + presses
        }));
    }

    fn press(&mut self, button: PadButton, frame: &mut UiFrame<'_>) {
        // A press brings the list back round its selection (a scrolled list follows it again).
        self.scroll.first = None;
        if let PadButton::PageUp | PadButton::PageDown = button {
            self.press_page(button, frame);
        } else {
            self.press_button(button, frame);
        }
    }

    /// Lot BEZELS: while the download of every bezel shows its window, B (or A) cancels it, then
    /// closes the window; returns whether the window took the press.
    fn press_bezel_window(button: PadButton, host: &mut AppHost) -> bool {
        if host.bezel_window().is_none() {
            return false;
        }
        if matches!(button, PadButton::A | PadButton::B | PadButton::Menu) {
            host.bezel_window_button();
        }
        true
    }

    /// One press of a button of the pad on the screen shown.
    fn press_button(&mut self, button: PadButton, frame: &mut UiFrame<'_>) {
        // A question of the host (a save state made with the built-in patches set the other
        // way, for instance) is answered first: A agrees, B declines.
        if frame.host.pending_confirmation().is_some() {
            match button {
                PadButton::A => {
                    frame.host.confirm_pending();
                    // A patch forced from the list shows on it at once.
                    if self.screen == Screen::Home {
                        self.refresh_roms(frame.host);
                    }
                }
                // The question's second answer, if it has one.
                PadButton::X => {
                    frame.host.alternative_pending();
                }
                // A message with one button goes with B as well.
                PadButton::B | PadButton::Menu => frame.host.cancel_pending(),
                _ => {}
            }
            return;
        }
        if Self::press_bezel_window(button, frame.host) {
            return;
        }
        // Guide in game: `follow_guide` said whether this press opens the menu.
        if button == PadButton::Menu && self.screen == Screen::InGame {
            self.open_on_guide(frame.host);
            return;
        }
        match self.screen {
            Screen::Home => {
                if let Some(command) = self.roms.handle(button) {
                    self.carry_out_home(command, frame.host);
                }
            }
            Screen::Profiles => {
                let command = self
                    .profiles
                    .as_mut()
                    .and_then(|profiles| profiles.handle(button));
                if let Some(command) = command {
                    self.carry_out_profiles(command, frame.host);
                }
            }
            Screen::Options => {
                let options = &mut self.options;
                let command = frame
                    .host
                    .update_settings(|settings| options.handle(button, settings));
                if let Some(command) = command {
                    self.carry_out_options(command, frame);
                }
            }
            Screen::GameOptions => {
                let command = self
                    .game_options
                    .as_mut()
                    .and_then(|options| options.handle(button));
                if let Some(command) = command {
                    self.carry_out_game_options(command, frame.host);
                }
            }
            Screen::Hacks => {
                let command = self.hacks.as_mut().and_then(|hacks| hacks.handle(button));
                if let Some(command) = command {
                    self.carry_out_hacks(command, frame.host);
                }
            }
            Screen::Controls => self.press_controls(button, frame),
            Screen::Overscan => self.press_overscan(button, frame.host),
            Screen::Achievements => self.press_achievements(button, frame.host),
            Screen::Keyboard => self.press_keyboard(button),
            Screen::AchievementList => self.press_achievement_list(button),
            Screen::AchievementGrid => {
                if let Some((grid, back)) = &mut self.grid {
                    if grid.handle(button) {
                        self.screen = *back;
                        self.grid = None;
                    }
                }
            }
            Screen::Overlay => {
                if let Some(command) = self.overlay.handle(button) {
                    self.carry_out_overlay(command, frame.host);
                }
            }
            Screen::Cheats => self.press_cheats(button, frame.host),
            Screen::States => {
                let host = &*frame.host;
                let command = self.states.handle(button, |slot| slot_state(host, slot));
                if let Some(command) = command {
                    self.carry_out_states(command, frame.host);
                }
            }
            Screen::InGame => Self::press_in_game(button, frame),
        }
    }

    fn carry_out_home(&mut self, command: RomListCommand, host: &mut AppHost) {
        // A game of a page of games: played once the page downloaded it, which then answers as
        // for any ROM; its file, options and hacks come with the download.
        let remote = |path: &Path| {
            self.roms
                .entries()
                .iter()
                .find(|entry| entry.path == path)
                .and_then(|entry| entry.remote.clone().map(|url| (url, entry.clone())))
        };
        match &command {
            RomListCommand::Play(path) => {
                if let Some((url, entry)) = remote(path) {
                    // As for a ROM of the folder: its profile, else "No profile".
                    let profile = entry
                        .profile
                        .as_ref()
                        .map(|profile| profile.id.clone())
                        .or_else(|| host.games().default_three_dimensional_id())
                        .or_else(|| host.games().two_dimensional_mode_id());
                    crate::web_bridge::request_remote_game(&url, &entry.name, profile.as_deref());
                    return;
                }
            }
            RomListCommand::ChooseProfile(_)
            | RomListCommand::Options
            | RomListCommand::ResumeLast
            | RomListCommand::BackToLibrary
            | RomListCommand::OpenArchive(_)
            | RomListCommand::CloseArchive => {}
            RomListCommand::GameOptions(path)
            | RomListCommand::Widescreen(path)
            | RomListCommand::Hacks(path)
            | RomListCommand::Achievements(path) => {
                if remote(path).is_some() {
                    return;
                }
            }
        }
        match command {
            RomListCommand::Play(path) => {
                let profile = self
                    .roms
                    .entries()
                    .iter()
                    .find(|entry| entry.path == path)
                    .and_then(|entry| entry.profile.as_ref())
                    .map(|profile| profile.id.clone())
                    .or_else(|| host.games().default_three_dimensional_id())
                    .or_else(|| host.games().two_dimensional_mode_id());
                let rom = path.to_string_lossy();
                match profile {
                    Some(id) => host.launch_rom_with_profile(&rom, &id),
                    None => host.enqueue(Command::OpenRom, CommandArgs::of_text(&rom)),
                }
                self.note_study(&path, host);
            }
            RomListCommand::ChooseProfile(path) => {
                if let Some(entry) = self
                    .roms
                    .entries()
                    .iter()
                    .find(|entry| entry.path == path)
                    .cloned()
                {
                    self.open_profiles(&entry);
                }
            }
            RomListCommand::GameOptions(path) => self.open_game_options(&path, host),
            RomListCommand::Options => self.open_options(host),
            RomListCommand::Widescreen(path) => {
                // L1 opens the widescreen's settings, no quick toggle on the list (owner request).
                let title = self.profile_title_of(&path);
                self.open_hacks(
                    &path,
                    title.as_deref(),
                    Screen::Home,
                    host,
                    HacksView::Widescreen,
                );
            }
            RomListCommand::Hacks(path) => {
                let title = self.profile_title_of(&path);
                self.open_hacks(&path, title.as_deref(), Screen::Home, host, HacksView::Aids);
            }
            RomListCommand::Achievements(path) => {
                if host.achievements.is_enabled() {
                    // Not studied yet: asked now, the grid shows it once it comes.
                    host.achievements.study_rom(&path);
                    self.open_grid(achievement_grid::GridSource::Rom(path), Screen::Home);
                }
            }
            // AMD-053 REQ-LOOP-076: the Resume row, which loads the resume point.
            RomListCommand::ResumeLast => {
                host.enqueue(Command::ResumeLast, CommandArgs::default());
            }
            // Lot LAUNCH-OUTSIDE: the ROM folder from now on.
            RomListCommand::BackToLibrary => {
                self.library_chosen = true;
                self.refresh_roms(host);
            }
            RomListCommand::OpenArchive(path) => self.open_archive(Some(path), host),
            RomListCommand::CloseArchive => self.open_archive(None, host),
        }
    }

    /// The list of the games of the archive `archive`, on its first game; none goes back to the
    /// folder, on the archive's row (owner request).
    fn open_archive(&mut self, archive: Option<PathBuf>, host: &AppHost) {
        match archive {
            Some(path) => {
                self.opened_archive = Some(path);
                self.refresh_roms(host);
                self.roms.select_index(1);
            }
            None => {
                if let Some(archive) = self.opened_archive.take() {
                    self.refresh_roms(host);
                    self.roms.select_path(&archive);
                }
            }
        }
    }

    /// Shows the grid of `source`'s achievements; B goes back to `back`.
    fn open_grid(&mut self, source: achievement_grid::GridSource, back: Screen) {
        self.grid = Some((achievement_grid::AchievementGridModel::new(source), back));
        self.screen = Screen::AchievementGrid;
    }

    /// The title of the 3D profile the list found for the game in `path`, if any.
    fn profile_title_of(&self, path: &Path) -> Option<String> {
        self.roms
            .entries()
            .iter()
            .find(|entry| entry.path == path)
            .and_then(RomEntry::profile_title)
            .map(str::to_owned)
    }

    /// Opens the hacks of the game in `path` (whose profile is called `title`, if it has one);
    /// B goes back to `return_to`.
    fn open_hacks(
        &mut self,
        path: &Path,
        title: Option<&str>,
        return_to: Screen,
        host: &AppHost,
        view: HacksView,
    ) {
        self.hacks = Some(HacksModel::for_rom(host, path, title).with_view(view));
        self.note_study(path, host);
        self.hacks_return = return_to;
        self.screen = Screen::Hacks;
    }

    fn carry_out_hacks(&mut self, command: HacksCommand, host: &mut AppHost) {
        let Some(hacks) = self.hacks.as_ref() else {
            return;
        };
        let rom = hacks.rom().to_path_buf();
        match command {
            HacksCommand::Save => {
                hacks.apply(host);
                let on = hacks.widescreen_on();
                self.note_widescreen(&rom, on);
            }
            HacksCommand::Close => {
                self.hacks = None;
                self.screen = self.hacks_return;
                // The options of the game are read again, with the hacks as they are now.
                if self.screen == Screen::GameOptions {
                    self.open_game_options(&rom, host);
                    if let Some(options) = &mut self.game_options {
                        options.select(GameOptionsModel::HACKS_ROW);
                    }
                }
            }
        }
    }

    /// The list shows the widescreen of the game in `path` as `on`.
    fn note_widescreen(&mut self, path: &Path, on: bool) {
        self.change_row(path, |entry| entry.widescreen_on = on);
    }

    /// The hacks screen, while it is open.
    #[must_use]
    pub const fn hacks(&self) -> Option<&HacksModel> {
        self.hacks.as_ref()
    }

    /// The options of a game, while their screen is open.
    #[must_use]
    pub const fn game_options(&self) -> Option<&GameOptionsModel> {
        self.game_options.as_ref()
    }

    fn open_game_options(&mut self, path: &Path, host: &AppHost) {
        // Lot NES20DB 10i: the switch rows are the game in play's; another game's options have
        // none (its switches are known once it runs).
        let in_play = host.current_rom_path() == Some(path.to_string_lossy().as_ref());
        crate::cartridge_switch_context::set_current(if in_play {
            host.session()
                .and_then(|session| session.core().cartridge_switches())
                .map(|(game, _)| game)
        } else {
            None
        });
        let name = RomEntry::new(path.to_path_buf()).name;
        let options = host.game_options(&path.to_string_lossy());
        self.game_options = Some(GameOptionsModel::new(
            path.to_path_buf(),
            name,
            host.settings(),
            options,
        ));
        self.screen = Screen::GameOptions;
    }

    fn carry_out_game_options(&mut self, command: GameOptionsCommand, host: &mut AppHost) {
        match command {
            GameOptionsCommand::Save => {
                if let Some(options) = &self.game_options {
                    host.set_game_options(&options.rom().to_string_lossy(), options.options());
                }
            }
            GameOptionsCommand::Close => {
                self.game_options = None;
                self.screen = Screen::Home;
            }
            GameOptionsCommand::OpenOverscan => {
                self.overscan = OverscanModel::new(true);
                self.screen = Screen::Overscan;
            }
            GameOptionsCommand::Widescreen | GameOptionsCommand::OpenWidescreen => {
                if let Some(rom) = self
                    .game_options
                    .as_ref()
                    .map(|options| options.rom().clone())
                {
                    let title = self.profile_title_of(&rom);
                    if command == GameOptionsCommand::Widescreen {
                        self.hold_widescreen(PadButton::A, rom, title, Screen::GameOptions);
                    } else {
                        self.open_hacks(
                            &rom,
                            title.as_deref(),
                            Screen::GameOptions,
                            host,
                            HacksView::Widescreen,
                        );
                    }
                }
            }
            GameOptionsCommand::OpenHacks => {
                if let Some(rom) = self
                    .game_options
                    .as_ref()
                    .map(|options| options.rom().clone())
                {
                    let title = self.profile_title_of(&rom);
                    self.open_hacks(
                        &rom,
                        title.as_deref(),
                        Screen::GameOptions,
                        host,
                        HacksView::Aids,
                    );
                }
            }
        }
    }

    /// Whether the game in `path` has options of its own, for the hint of the list.
    fn has_game_options(host: &AppHost, path: &Path) -> bool {
        host.game_options(&path.to_string_lossy())
            .iter()
            .any(|(id, _)| game_options::is_game_row_setting(*id))
    }

    fn open_profiles(&mut self, entry: &RomEntry) {
        self.profiles = Some(ProfileListModel::for_rom(entry, &self.library));
        self.screen = Screen::Profiles;
    }

    fn carry_out_profiles(&mut self, command: ProfileListCommand, host: &mut AppHost) {
        self.screen = Screen::Home;
        if let ProfileListCommand::Choose { rom, id } = command {
            // The choice is kept for the ROM; the list plays it as usual (owner request).
            host.choose_profile_for_rom(&rom.to_string_lossy(), &id);
            self.refresh_roms(host);
            self.roms.select_path(&rom);
        }
        self.profiles = None;
    }

    fn open_options(&mut self, host: &AppHost) {
        if !matches!(
            self.screen,
            Screen::Options
                | Screen::Controls
                | Screen::Overscan
                | Screen::Achievements
                | Screen::Keyboard
                | Screen::AchievementList
        ) {
            let playing = host.current_game_id().is_some();
            self.return_to = if playing {
                Screen::Overlay
            } else {
                Screen::Home
            };
        }
        self.options.sync(host.settings());
        self.screen = Screen::Options;
    }

    fn carry_out_options(&mut self, command: OptionsCommand, frame: &mut UiFrame<'_>) {
        match command {
            OptionsCommand::Close => self.screen = self.return_to,
            // Lot CONTROLLER: one Controls screen, the same on a handheld and in the console
            // mode of the desktop, whose list also offers the desktop's window.
            OptionsCommand::OpenControls => {
                self.controls = ControlsScreen::new(!self.device);
                self.screen = Screen::Controls;
            }
            OptionsCommand::OpenOverscan => {
                self.overscan = OverscanModel::new(false);
                self.screen = Screen::Overscan;
            }
            OptionsCommand::DownloadBezels => frame.host.download_all_bezels(),
            OptionsCommand::OpenAchievements => {
                if self.achievements.username.is_empty() {
                    frame
                        .host
                        .settings()
                        .get(SettingId::AchievementsUsername)
                        .as_text()
                        .clone_into(&mut self.achievements.username);
                }
                self.screen = Screen::Achievements;
            }
            OptionsCommand::StepCamera(step) => {
                let preset = self.overlay.step_camera(step);
                apply_camera(preset, frame.host);
            }
        }
    }

    /// A press on the cheats screen (lot CHEATS): B goes back to the in-game menu.
    fn press_cheats(&mut self, button: PadButton, host: &mut AppHost) {
        let leave = self
            .cheats
            .as_mut()
            .is_none_or(|page| page.handle(button, host));
        if leave {
            self.cheats = None;
            self.screen = Screen::Overlay;
        }
    }

    /// A press on the RetroAchievements screen.
    fn press_achievements(&mut self, button: PadButton, host: &mut AppHost) {
        let signed_in = matches!(
            host.achievements.account(),
            crate::achievements::Account::SignedIn { .. }
        );
        let model = &mut self.achievements;
        let command = host.update_settings(|settings| model.handle(button, settings, signed_in));
        match command {
            Some(AchievementsCommand::Close) => self.screen = Screen::Options,
            Some(AchievementsCommand::Edit(field)) => {
                let text = match field {
                    Field::Username => self.achievements.username.clone(),
                    Field::Password => self.achievements.password.clone(),
                };
                self.keyboard = Some(KeyboardModel::new(field, &text));
                self.screen = Screen::Keyboard;
            }
            Some(AchievementsCommand::SignIn) => {
                let username = self.achievements.username.trim().to_owned();
                if username.is_empty() || self.achievements.password.is_empty() {
                    return;
                }
                let password = std::mem::take(&mut self.achievements.password);
                host.sign_in_to_achievements(&username, &password);
            }
            Some(AchievementsCommand::SignOut) => host.sign_out_of_achievements(),
            Some(AchievementsCommand::OpenList) => {
                self.list_scroll = 0.0;
                self.screen = Screen::AchievementList;
            }
            None => {}
        }
    }

    /// The height of the title band of the screens, in pixels.
    #[must_use]
    pub fn title_band(&self) -> f32 {
        self.metrics.title_band()
    }

    /// The height of a row of the lists, in pixels.
    #[must_use]
    pub const fn row_height(&self) -> f32 {
        self.metrics.row
    }

    /// Whether the keyboard of the RetroAchievements screen is typing: the system's keyboard
    /// types with it on Android (Rust-only, owner request).
    #[must_use]
    pub fn typing(&self) -> bool {
        self.screen == Screen::Keyboard && self.keyboard.is_some() || self.filter_typing
    }

    /// Text typed on the system's keyboard.
    pub fn type_text(&mut self, text: &str) {
        if self.filter_typing {
            self.type_filter(text);
            return;
        }
        if let Some(keyboard) = self
            .keyboard
            .as_mut()
            .filter(|_| self.screen == Screen::Keyboard)
        {
            keyboard.type_text(text);
        }
    }

    /// The system keyboard's backspace.
    pub fn erase_typed(&mut self) {
        if self.filter_typing {
            self.erase_filter();
            return;
        }
        if let Some(keyboard) = self
            .keyboard
            .as_mut()
            .filter(|_| self.screen == Screen::Keyboard)
        {
            keyboard.erase();
        }
    }

    /// The system keyboard's enter: the text goes to its field.
    pub fn finish_typing(&mut self) {
        if self.filter_typing {
            self.stop_filter();
            return;
        }
        let Some(keyboard) = self
            .keyboard
            .as_ref()
            .filter(|_| self.screen == Screen::Keyboard)
        else {
            return;
        };
        let (field, command) = (keyboard.field(), keyboard.done());
        self.follow_keyboard(field, Some(command));
    }

    /// A press on the keyboard: the text goes to its field when done.
    fn press_keyboard(&mut self, button: PadButton) {
        let Some(keyboard) = self.keyboard.as_mut() else {
            self.screen = Screen::Achievements;
            return;
        };
        let field = keyboard.field();
        let command = keyboard.handle(button);
        self.follow_keyboard(field, command);
    }

    fn follow_keyboard(&mut self, field: Field, command: Option<KeyboardCommand>) {
        match command {
            Some(KeyboardCommand::Done(text)) => {
                match field {
                    Field::Username => self.achievements.username = text,
                    Field::Password => self.achievements.password = text,
                }
                self.keyboard = None;
                self.screen = Screen::Achievements;
            }
            Some(KeyboardCommand::Cancel) => {
                self.keyboard = None;
                self.screen = Screen::Achievements;
            }
            None => {}
        }
    }

    /// A press on the list of the game's achievements: up and down scroll a row, L and R a
    /// page.
    fn press_achievement_list(&mut self, button: PadButton) {
        let row = self.metrics.row;
        let page = row * 5.0;
        let step = match button {
            PadButton::Up => -row,
            PadButton::Down => row,
            PadButton::L1 | PadButton::Left => -page,
            PadButton::R1 | PadButton::Right => page,
            PadButton::B | PadButton::Menu => {
                self.screen = Screen::Achievements;
                return;
            }
            _ => return,
        };
        self.list_scroll = (self.list_scroll + step).clamp(0.0, self.list_scroll_max.get());
    }

    /// A press on the overscan's screen: a game's values go to its options, the others to the
    /// preferences.
    fn press_overscan(&mut self, button: PadButton, host: &mut AppHost) {
        let overscan = &mut self.overscan;
        let command = if overscan.is_game() {
            let Some(options) = self.game_options.as_mut() else {
                self.screen = Screen::Home;
                return;
            };
            overscan.handle(button, |entry, step| match entry {
                overscan::Entry::Setting(id) => options.step_setting(id, step),
                overscan::Entry::Preset(sides) => {
                    let values = sides.map(|id| options.edited().get(id).as_int());
                    if let Some(wanted) = overscan::stepped_preset(sides, values, step) {
                        for (id, value) in sides.into_iter().zip(wanted) {
                            options.set_setting(id, value);
                        }
                    }
                }
            })
        } else {
            host.update_settings(|settings| {
                overscan.handle(button, |entry, step| match entry {
                    overscan::Entry::Setting(id) => overscan::step(id, settings, step),
                    overscan::Entry::Preset(sides) => overscan::step_preset(sides, settings, step),
                })
            })
        };
        match command {
            Some(OverscanCommand::Changed) if self.overscan.is_game() => {
                self.carry_out_game_options(GameOptionsCommand::Save, host);
            }
            Some(OverscanCommand::Close) => {
                self.screen = if self.overscan.is_game() {
                    Screen::GameOptions
                } else {
                    Screen::Options
                };
            }
            _ => {}
        }
    }

    fn carry_out_overlay(&mut self, command: OverlayCommand, host: &mut AppHost) {
        let close = |ui: &mut Self, host: &mut AppHost| {
            host.enqueue(Command::Resume, CommandArgs::default());
            ui.screen = Screen::InGame;
        };
        match command {
            OverlayCommand::Resume => close(self, host),
            OverlayCommand::ChooseState(mode, slot) => {
                self.states_return = Screen::Overlay;
                self.states = StatesModel::new(mode, slot);
                self.screen = Screen::States;
            }
            OverlayCommand::SetSpeed(tenths) => {
                self.overlay.set_speed(tenths);
                host.set_speed_boost(f64::from(tenths) / 10.0);
            }
            OverlayCommand::SetCamera(preset) => apply_camera(preset, host),
            OverlayCommand::Options => self.open_options(host),
            // Zaxnes's own bus: nothing to open on an engine without it (FCEUX), which the row says.
            OverlayCommand::Widescreen | OverlayCommand::Hacks
                if !draw::playing_with_hacks(host) => {}
            OverlayCommand::Widescreen => {
                if let Some(rom) = host.current_rom_path().map(PathBuf::from) {
                    let title = host.current_game_title().map(str::to_owned);
                    self.hold_widescreen(PadButton::A, rom, title, Screen::Overlay);
                }
            }
            // Lot ROB: the menu stays, its row says whose view it is now.
            OverlayCommand::RobotCamera => {
                host.enqueue(Command::ToggleRobotCamera, CommandArgs::default());
            }
            // Lot MIC: the game goes on and hears the breath.
            OverlayCommand::Microphone => {
                host.blow_microphone();
                self.carry_out_overlay(OverlayCommand::Resume, host);
            }
            OverlayCommand::Achievements => {
                self.open_grid(achievement_grid::GridSource::Playing, Screen::Overlay);
            }
            OverlayCommand::Cheats => {
                self.cheats = Some(cheats::CheatsPage::open(host));
                self.screen = Screen::Cheats;
            }
            OverlayCommand::Hacks => {
                if let Some(rom) = host.current_rom_path().map(PathBuf::from) {
                    let title = host.current_game_title().map(str::to_owned);
                    self.open_hacks(
                        &rom,
                        title.as_deref(),
                        Screen::Overlay,
                        host,
                        HacksView::Aids,
                    );
                }
            }
            // A game a frontend asked for goes back to it.
            OverlayCommand::QuitToList if self.return_on_quit.is_some() => {
                host.enqueue(Command::Quit, CommandArgs::default());
            }
            OverlayCommand::QuitToList => {
                host.enqueue(Command::Stop, CommandArgs::default());
                self.show_home(host);
            }
            // The page's dialogue shows over the menu, which stays: the game waits behind both.
            OverlayCommand::WebDialog(dialog) => crate::web_bridge::request_dialog(dialog),
            // Held, the program restarts (owner request, 2026-11-29).
            OverlayCommand::ExitToLauncher if crate::restart::offered() => {
                self.exit_hold = Some(0.0);
            }
            OverlayCommand::ExitToLauncher => host.enqueue(Command::Quit, CommandArgs::default()),
        }
    }

    fn carry_out_states(&mut self, command: StatesCommand, host: &mut AppHost) {
        let (command, slot) = match command {
            StatesCommand::Back => {
                if self.states_return == Screen::InGame {
                    host.enqueue(Command::Resume, CommandArgs::default());
                }
                self.screen = self.states_return;
                return;
            }
            StatesCommand::Save(slot) => (Command::SaveSlot, CommandArgs::of_number(slot)),
            StatesCommand::Load(slot) => (Command::LoadSlot, CommandArgs::of_text(&slot)),
        };
        // The menu then shows the numbered slot used last.
        if let Some(slot) = self.states.slot() {
            self.overlay.set_slot(slot);
        }
        host.enqueue(command, slot);
        host.enqueue(Command::Resume, CommandArgs::default());
        self.screen = Screen::InGame;
    }

    fn press_controls(&mut self, button: PadButton, frame: &mut UiFrame<'_>) {
        match self.controls.handle(button, frame) {
            Some(ControlsCommand::Close) => self.screen = Screen::Options,
            // The console mode gives way to the desktop, whose window opens.
            Some(ControlsCommand::DesktopWindow) => {
                self.screen = Screen::Options;
                self.desktop_request = Some(DesktopRequest::Controls);
            }
            None => {}
        }
    }

    /// The Controls screen.
    #[must_use]
    pub const fn controls(&self) -> &ControlsScreen {
        &self.controls
    }

    /// The same, to arrange it (the tests, `--ui-shots`).
    pub const fn controls_mut(&mut self) -> &mut ControlsScreen {
        &mut self.controls
    }

    /// The list of games.
    #[must_use]
    pub const fn roms(&self) -> &RomListModel {
        &self.roms
    }

    /// The ROM folder shown.
    #[must_use]
    pub fn roms_directory(&self) -> &Path {
        &self.roms_directory
    }

    /// Shows the ROMs of `directory` from now on (the ROM folder of the options changed).
    pub fn set_roms_directory(&mut self, host: &AppHost, directory: PathBuf) {
        if directory != self.roms_directory {
            self.roms_directory = directory;
            self.refresh_roms(host);
        }
    }

    /// Puts the interface on `screen` with what it needs to be photographed (`--ui-shots`).
    pub fn arrange_for_capture(&mut self, screen: Screen) {
        if self.roms.entries().is_empty() {
            self.roms = draw::sample_roms();
        }
        match screen {
            Screen::Profiles => {
                if let Some(entry) = self.roms.selected_entry().cloned() {
                    self.open_profiles(&entry);
                }
            }
            Screen::Options => self.open_options_for_capture(),
            Screen::GameOptions => {
                if let Some(entry) = self.roms.selected_entry().cloned() {
                    let options = vec![
                        (SettingId::RenderShadow, SettingValue::Bool(false)),
                        (SettingId::EmuCatchUp, SettingValue::Enum(3)),
                    ];
                    self.game_options = Some(GameOptionsModel::new(
                        entry.path,
                        entry.name,
                        &SettingsModel::new(),
                        options,
                    ));
                    self.screen = Screen::GameOptions;
                }
            }
            Screen::Controls => {
                self.controls = ControlsScreen::new(!self.device);
                self.screen = Screen::Controls;
            }
            Screen::Overscan => {
                self.open_options_for_capture();
                self.overscan = OverscanModel::new(false);
                self.screen = Screen::Overscan;
            }
            // The hacks of Mega Man 2 (USA), told by the CRC of its data, the widescreen on.
            Screen::Hacks => {
                if let Some(entry) = self.roms.selected_entry().cloned() {
                    let mut hacks = HacksModel::new(
                        entry.path,
                        Some(0x0FCF_C04D),
                        &SettingsModel::new(),
                        Vec::new(),
                        |patch| {
                            patch
                                .options
                                .iter()
                                .map(|option| (*option, option.default))
                                .collect()
                        },
                    );
                    hacks.toggle_widescreen();
                    self.hacks = Some(hacks);
                    self.hacks_return = Screen::Home;
                    self.screen = Screen::Hacks;
                }
            }
            Screen::Overlay => {
                self.overlay.reopen();
                self.screen = Screen::Overlay;
            }
            // Twice in a row: the screen that loads, then the one that saves.
            Screen::States => {
                let mode = if self.screen == Screen::States {
                    StatesMode::Save
                } else {
                    StatesMode::Load
                };
                self.states = StatesModel::new(mode, 1);
                self.screen = Screen::States;
            }
            Screen::AchievementGrid => {
                self.open_grid(achievement_grid::GridSource::Playing, Screen::Home);
            }
            Screen::Achievements | Screen::AchievementList => {
                self.open_options_for_capture();
                "Player".clone_into(&mut self.achievements.username);
                self.screen = screen;
            }
            Screen::Keyboard => {
                self.keyboard = Some(KeyboardModel::new(Field::Username, "Player"));
                self.screen = Screen::Keyboard;
            }
            Screen::Cheats => {
                self.cheats = Some(cheats::CheatsPage::default());
                self.screen = Screen::Cheats;
            }
            Screen::Home | Screen::InGame => self.screen = screen,
        }
    }

    fn open_options_for_capture(&mut self) {
        self.return_to = Screen::Home;
        self.screen = Screen::Options;
    }

    /// The exit combination, for the bar the screens draw while it is held.
    #[must_use]
    pub const fn combo(&self) -> &ExitCombo {
        &self.combo
    }
}

/// How the slot `id` stands for the game being played.
fn slot_state(host: &AppHost, id: &str) -> SlotState {
    if !host.slots.is_occupied(id) {
        return SlotState::Empty;
    }
    match host.slot_patch_status(id) {
        SlotPatchStatus::Fits => SlotState::Fits,
        SlotPatchStatus::OtherComponents => SlotState::OtherMode,
        SlotPatchStatus::OtherVersion => SlotState::OtherVersion,
    }
}

/// The thumbnail of the slot `slot`, as the renderer takes it: none when it has no readable one.
fn state_picture(host: &AppHost, slot: &str) -> Option<UiPicture> {
    let file = host.slot_thumbnail_file(slot);
    let image = zax_render::assets::png_image::decode(&std::fs::read(file).ok()?).ok()?;
    Some(UiPicture {
        width: u32::try_from(image.width).ok()?,
        height: u32::try_from(image.height).ok()?,
        rgba: image.pixels,
    })
}

/// Whether the setting "Menu = Select + Start" makes a tap of the combination open the menu.
fn menu_is_select_start(host: &AppHost) -> bool {
    host.settings()
        .get(SettingId::InputEmulatedMenuButton)
        .as_bool()
}

/// Puts the camera on `preset`.
fn apply_camera(preset: CameraPreset, host: &mut AppHost) {
    match preset {
        CameraPreset::Orbit => host.enqueue(Command::SetCameraMode, CommandArgs::of_number(0)),
        CameraPreset::FirstPerson => {
            host.enqueue(Command::SetCameraMode, CommandArgs::of_number(1));
        }
        CameraPreset::ResetView => host.enqueue(Command::ResetView, CommandArgs::default()),
    }
}

/// Where a game of an archive comes (owner request): a `[!]` dump first, then `[!!]`, then the
/// others.
fn verified_rank(name: &str) -> u8 {
    if name.contains("[!]") {
        0
    } else if name.contains("[!!]") {
        1
    } else {
        2
    }
}
