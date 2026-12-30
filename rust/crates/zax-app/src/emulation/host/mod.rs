//! The emulation host: the state machine of SPEC-07, the queue of commands, the frame clock,
//! the save states, the games, and the settings that steer them.
//!
//! One owner holds everything: the settings model, the scene's handle, the catalogue, the
//! mixer, the session of the game being played. Commands and events are enums; the
//! interface drives the host through [`Command`]s and reads it through [`HostEvent`]s.

mod achievements;
mod bezels;
pub use bezels::BezelWindow;
mod bk2_movies;
pub mod cheats;
mod commands;
mod floppies;
mod fns_link;
mod media_open;
mod game_options;
mod game_ports;
mod games;
pub mod hack_options;
mod hack_switch;
mod hacks;
pub use hacks::certificate_of;
mod jobs;
mod movies;
mod own_movies;
mod resume;
mod save_states;
mod script_reload;
mod tapes;
pub use tapes::{TypingKeyboard, TAPE_EXTENSION};

use std::collections::VecDeque;
use std::sync::Arc;

use time::OffsetDateTime;
use zax_core_api::NesRegion;
use zax_nes::RegionTiming;
use zax_scripting::{HookTime, NullScriptLog, ScriptLog};
use zax_settings::catalogue::SettingId;
use zax_settings::model::SettingsModel;

use super::commands::{Command, CommandArgs};
use super::emulation_state::EmulationState;
use super::fast_forward_state::FastForwardState;
use super::frame_pacer::{self, system_clock, CatchUp, Clock, FramePacer};
use super::game_catalog::{GameCatalog, ResolvedGame};
use super::hotkey_tracker::{HotkeyEvents, HotkeyTracker};
use super::notification_center::NotificationCenter;
use super::rollback_history::{RollbackHistory, SnapshotExtras};
use crate::achievements::AchievementSystem;
use crate::audio::rate_control::RateControl;
use crate::audio::stream::{self as stream, AudioLink};
use crate::audio::AudioMixer;
use crate::frame_profiler::{Stage, StageClock, StageTimes};
use crate::game_session::{GameSession, SessionEvent, SessionFrame};
use crate::input::routing;
use crate::input::zapper::{ZapperInput, ZapperState};
use crate::input::zapper_aim::{AimTarget, ZapperAim};
use crate::input::InputSnapshot;
use crate::persistence::app_settings::AppSettings;
use crate::persistence::battery_ram_store::BatteryRamStore;
use crate::persistence::save_slots::SaveSlotIndex;
use crate::persistence::settings_store::SettingsStore;
use crate::persistence::tile_cache_store::TileCacheStore;
use zax_profiles::hash::raw_tile::RawTile;
use zax_render::scene::SceneState;

use crate::scene_script_bridge;
use crate::user_data_paths::UserDataPaths;

pub use games::{
    delete_slot_question, ConfirmationRequest, ConfirmedAction, DELETE_GAME_QUESTION, NO_LABEL,
    YES_LABEL,
};
pub use game_ports::PortsNotice;
pub use jobs::{LoadKind, SlotPatchStatus, LOADING_TIMED_OUT_MESSAGE, LOADING_TIMEOUT_SECONDS};

/// Width of the save state and cover thumbnails.
pub const THUMBNAIL_WIDTH: usize = 256;
/// Height of the save state and cover thumbnails.
pub const THUMBNAIL_HEIGHT: usize = 192;

/// What the host tells the interface and the application around it.
#[derive(Debug, Clone, PartialEq)]
pub enum HostEvent {
    /// A command asks the interface for a window or a dialogue.
    UiRequested {
        /// The command.
        command: Command,
        /// Its argument.
        args: CommandArgs,
    },
    /// A setting changed, whoever changed it.
    SettingChanged(SettingId),
    /// The language of the interface changed; the value is the code now in force.
    LanguageChanged(String),
}

/// Produces the log a new session's scripts write to.
pub type ScriptLogFactory = Box<dyn Fn() -> Box<dyn ScriptLog>>;
/// The picture of the game as the player sees it, which the thumbnails of the save states and
/// the covers are cut from. The host owns the view it is given; the application reaches it
/// through [`EmulationHost::view`] to draw into it.
pub trait GameView {
    /// Captures the game view as a 256 x 192 RGB picture, rows top to bottom.
    fn capture_thumbnail(&mut self) -> Option<Vec<u8>>;
}

/// The view of a host that has none (the headless host of the tests that need no picture).
#[derive(Debug, Clone, Copy)]
pub enum NoView {}

impl GameView for NoView {
    fn capture_thumbnail(&mut self) -> Option<Vec<u8>> {
        match *self {}
    }
}
/// The time of day.
pub type Now = Box<dyn Fn() -> OffsetDateTime>;
/// Receives the lines the host logs.
pub type LogFn = Box<dyn Fn(&str)>;

/// What the host is made of.
#[allow(clippy::struct_excessive_bools)] // independent switches, as the C# options record
/// What a command asks of the editor mode, which the application carries out (it owns the
/// clipboard and the concrete library).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditorRequest {
    /// A blank Lua profile for the game on screen (`tools.new_lua_profile`).
    NewLuaProfile,
    /// The prompt for an AI agent into the clipboard (`tools.copy_agent_prompt`).
    CopyAgentPrompt,
}

#[allow(clippy::struct_excessive_bools)] // The independent flags of the host, as the C# record.
pub struct EmulationHostOptions<C: GameCatalog, V: GameView = NoView> {
    /// The user data folder.
    pub paths: UserDataPaths,
    /// The settings model, which the host owns from here on.
    pub settings: SettingsModel,
    /// The scene the renderer draws and the scripts drive.
    pub scene: SceneState,
    /// The library of games.
    pub games: C,
    /// The program's own audio mix.
    pub mixer: Option<AudioMixer>,
    /// Where each session's scripts log; the null log by default.
    pub script_log: Option<ScriptLogFactory>,
    /// The picture of the game, for the thumbnails.
    pub view: Option<V>,
    /// The time of day; the system's by default.
    pub now: Option<Now>,
    /// The monotonic clock of the frame pacer; the system's by default.
    pub clock: Option<Clock>,
    /// Where the host logs.
    pub log: Option<LogFn>,
    /// The handles on the audio thread's stream; none when no device opened **or** when the
    /// classic output of AUDIO-2 is the one that opened, and then the host drives no rate
    /// control of its own (Q-153).
    pub audio: Option<AudioLink>,
    /// Whether the device that opened is the classic output of `v0.4.2` (AUDIO-2,
    /// `audio.classic_output`). Decided once, by whoever opened the device; never read from the
    /// settings again, so the choice costs nothing per frame.
    pub classic_audio: bool,
    /// The settings and game list files; none when nothing is persisted.
    pub settings_store: Option<SettingsStore>,
    /// Whether deletions wait for the interface's confirmation (REQ-UI-110).
    pub confirm_with_interface: bool,
    /// `-noresume` (AMD-053 REQ-UI-213): the resume point is neither read, nor written, nor
    /// erased this run (Q-088).
    pub suspend_resume: bool,
    /// `-emustats` (AMD-053 REQ-UI-213): where the one line per emulated frame goes. `None` —
    /// the default — means the option is off, and the frame path then does nothing extra.
    pub emu_stats: Option<LogFn>,
    /// Whether the tiles a "3dh" profile resolved are kept between runs (AMD-062 REQ-PROF-082).
    /// False — what `--no-tile-cache` gives — starts every run from an empty resolved set, which
    /// is what the determinism of REQ-PROF-080 is stated at.
    pub tile_cache: bool,
}

/// The speed while the slow motion key is held (lot KEYS).
const SLOW_MOTION_FACTOR: f64 = 0.5;

impl<C: GameCatalog, V: GameView> EmulationHostOptions<C, V> {
    /// Options with the required parts; everything else is absent.
    #[must_use]
    pub fn new(paths: UserDataPaths, settings: SettingsModel, scene: SceneState, games: C) -> Self {
        Self {
            paths,
            settings,
            scene,
            games,
            mixer: None,
            script_log: None,
            view: None,
            now: None,
            clock: None,
            log: None,
            audio: None,
            classic_audio: false,
            settings_store: None,
            confirm_with_interface: false,
            suspend_resume: false,
            emu_stats: None,
            tile_cache: true,
        }
    }
}

/// What the slot lists read from each slot's state file, kept so a menu drawn every frame does
/// not read the files every frame.
#[derive(Default)]
struct SlotCaches {
    /// Whether each slot's state fits the built-in ROM patches, by slot, save time and setting.
    patch:
        std::cell::RefCell<std::collections::HashMap<(String, i64, bool), jobs::SlotPatchStatus>>,
    /// The engine that wrote each slot's state, by slot and save time (`None`: not one this
    /// build knows, or no readable state).
    engine: std::cell::RefCell<
        std::collections::HashMap<(String, i64), Option<zax_core_api::EngineKind>>,
    >,
}

/// The emulation host.
#[allow(clippy::struct_excessive_bools)] // independent flags of the loop, as the C# class
pub struct EmulationHost<C: GameCatalog, V: GameView = NoView> {
    paths: UserDataPaths,
    /// Lot BEZELS: the bezel downloader, made the first time it is wanted.
    bezel_downloader: Option<crate::bezels::Downloader>,
    /// Lot BEZELS: what the notifications of the download of every bezel said last.
    bezel_report: bezels::BezelReport,
    /// Lot FNS-MODEM: the Famicom Network System's modem connection and the built-in server.
    fns: fns_link::FnsLink,
    /// Lot BEZELS: whether the window of the download of every bezel is shown.
    bezel_window: bool,
    scene: SceneState,
    games: C,
    mixer: Option<AudioMixer>,
    settings: SettingsModel,
    settings_store: Option<SettingsStore>,
    script_log: ScriptLogFactory,
    view: Option<V>,
    now: Now,
    log: LogFn,
    modal_window_open: bool,
    audio: Option<AudioLink>,
    /// Whether the classic output of `v0.4.2` is the one that is open (AUDIO-2). One field read
    /// instead of a settings lookup: the two places that branch on it run once per tick.
    classic_audio: bool,
    /// Set when `audio.classic_output` changed and the device is to be reopened under the other
    /// output; the application drains it once per rendered frame ([`Self::take_audio_reopen`]).
    audio_reopen: bool,
    /// The rate controller of the audio output; it also keeps the correction in force, for the
    /// overlay.
    audio_rate: RateControl,
    confirm_with_interface: bool,
    pending: VecDeque<(Command, CommandArgs)>,
    hotkeys: HotkeyTracker,
    battery: BatteryRamStore,
    /// The flash save of a board whose save medium is its flash chip (lot MAPPERS-P).
    flash: BatteryRamStore,
    /// The content of ASCII's Turbo File, for the games that plug one, and what its file held
    /// when the game started, until the core has it.
    turbo_file: BatteryRamStore,
    turbo_file_saved: Option<Vec<u8>>,
    /// The content of IGS's Battle Box, the same way.
    battle_box: BatteryRamStore,
    battle_box_saved: Option<Vec<u8>>,
    /// Lot KEYBOARDS: in a Family BASIC keyboard game, whether the PC keyboard types on the
    /// Famicom keyboard (Scroll Lock switches it; on at first).
    keyboard_typing: bool,
    /// Lots SB2000 and MAPPERS-R: the file of the disk in the computer's drive.
    floppy_path: Option<std::path::PathBuf>,
    /// Lot SYSTEMS: the floppies and tapes of the archive the game in play came from.
    archive_media: Vec<crate::emulation::rom_file::PackedFile>,
    /// Lot SYSTEMS: a floppy or tape opened as a game, waiting for its machine to start.
    pending_medium: Option<media_open::PendingMedium>,
    /// Lot SYSTEMS: a tape opened as a game, offered in the tape panel.
    opened_tape: Option<std::path::PathBuf>,
    /// The resolved tiles of the "3dh" profiles, kept between runs (AMD-062 REQ-PROF-082).
    tile_cache: TileCacheStore,
    session: Option<GameSession>,
    current_game: Option<ResolvedGame>,
    /// The `games.json` key of the ROM whose options are in force, while a game plays.
    game_options_rom: Option<String>,
    pause_thumbnail: Option<Vec<u8>>,
    /// The file of the movie being played, where the notes written on it go.
    movie_file: Option<std::path::PathBuf>,
    /// The checkpoints of the movie being played and the seek under way (EDITOR-1); `None`
    /// unless a movie plays.
    movie_timeline: Option<super::movie_timeline::MovieTimeline>,
    /// The movie to play once the next game has started (`--movie`).
    movie_after_launch: Option<String>,
    /// The thread exploring the movie being played, while it runs (EDITOR-1).
    movie_explorer: Option<super::movie_explorer::MovieExplorer>,
    /// The engine a `.fm2` playback forced on this session (lot FCEUX-48 step 4), `None`
    /// otherwise. It is **not** the game's stored `emu.engine`: a movie only replays on the
    /// engine that recorded it, so opening one forces that engine for the session and leaves the
    /// user's choice alone. `ensure_session` reads it in place of the game's own.
    movie_engine: Option<zax_core_api::EngineKind>,
    /// The drawings over the view and the editor's pens (EDITOR-1).
    annotations: super::annotations::Annotations,
    /// The marks of the movie: the picture taken for the drawing under way, the frame it lies on.
    marks: super::movie_marks::MarkState,
    /// What the editor mode is asked to do, for the application (`editor_mode.rs`).
    editor_request: Option<EditorRequest>,
    job: Option<jobs::LoadJob>,
    loading: bool,
    /// The widescreen held off whatever the settings say, the screen too narrow for it (portrait,
    /// owner request); nothing is written to the settings.
    widescreen_held_off: bool,
    /// A `.bk2` is being set up for playback (lot NESHAWK-HACKS): with
    /// [`Self::plain_for_bk2`], the game loads with no built-in patch, no aid and no margin.
    bk2_loading: bool,
    confirmation: Option<ConfirmationRequest>,
    events: Vec<HostEvent>,
    state: EmulationState,
    load_progress: f32,
    /// Holds the loading progress of REQ-E3D-600 at this value instead of reading it from the
    /// engine: the seam the acceptance criterion of AMD-051 REQ-LOOP-073 asks for ("le harnais
    /// bloque l'étape 6 de REQ-LOOP-021"). `None` — always, outside a test — reads the engine.
    pub load_progress_stall: Option<f32>,
    two_dimensional_view: bool,
    emulated_frames: i64,
    quit_requested: bool,
    scene_scale: f32,
    elapsed: f64,
    was_running_before_suspend: bool,
    stage_clock: StageClock,
    /// The frame clock.
    pub pacer: FramePacer,
    /// Lot FIDPLUS-B (B3): the core cycle the sliced run has to reach, real time turned into
    /// cycles (fractional, so no cycle is lost to rounding).
    slice_target: f64,
    /// The frames the display shows a second (its refresh over the swap interval, or the frame
    /// cap), told by the application each frame: the smooth scrolling from the run-ahead does
    /// nothing at 60 or less.
    pub display_rate: f64,
    /// The rollback history.
    pub rollback: RollbackHistory,
    /// The last frames one by one, for stepping back (J) and on (K).
    frame_steps: crate::emulation::frame_steps::FrameSteps,
    /// `RetroArch`'s current slot (lot KEYS): the numbered slot F2 saves and F4 loads, chosen with
    /// F6 and F7; slot 1 at start.
    current_slot: i32,
    /// The input of the last tick, which a frame stepped on (K) runs with.
    step_input: (crate::input::InputAction, crate::input::InputAction),
    /// Whether the rollback snapshots are taken (REQ-LOOP-030); off on a handheld (Rust-only,
    /// owner request): no savestate every 60 frames, and the rollback finds nothing to go back to.
    pub rollback_enabled: bool,
    /// Whether each emulated frame runs on the emulation thread while the previous one is drawn
    /// (Rust-only "emulation on a separate core", handheld default): the game sees its inputs
    /// one displayed frame later, nothing else changes. See `GameSession::prepare_frame_timed`.
    pub separate_core: bool,
    /// Whether this run shows the gamepad-only interface: a handheld (`--handheld`) or the
    /// desktop opened in its console mode (`--console`). Handed to each session so that a Lua
    /// write of `Setting.Msaa` leaves the anti-aliasing alone there (RO-2 part 4).
    pub console_interface: bool,
    /// Whether, with [`EmulationHost::separate_core`], the next frame may start before the
    /// scripts of the last one have run, for a profile whose scripts leave the core alone
    /// (`GameSession::can_run_ahead`): "emulation ahead", on by default.
    pub core_ahead: bool,
    /// The fast-forward burst.
    pub fast_forward: FastForwardState,
    /// The multiplier of the speed the console's in-game menu sets, x1 to x10 (Rust-only, owner
    /// request); see [`EmulationHost::set_speed_boost`].
    speed_boost: f64,
    /// Whether the slow motion key is held (lot KEYS, `RetroArch`'s E): half the speed.
    slow_motion: bool,
    /// Whether F8 asked for a picture of the game, which the application takes (lot KEYS).
    pub(super) screenshot_requested: bool,
    /// The notification area.
    pub notifications: NotificationCenter,
    /// What the renderer does with the slang shaders, for the shaders window (Rust-only).
    pub shader_report: crate::ui::shader_panel::ShaderReport,
    /// Owner, 2026-12-19: a background setting (2D or 3D) changed, so the frame loop works the
    /// 2D picture's background out again (it does nothing a frame otherwise).
    pub background_dirty: bool,
    /// The save slots of the game chosen (owner request: its ROM's files; none without a game).
    pub slots: SaveSlotIndex,
    /// The cheats of the game in play (lot CHEATS).
    cheats: cheats::CheatState,
    /// The slots shared by every game before the files were named after the ROM: a game's
    /// states move to its files when it is chosen.
    pub legacy_slots: SaveSlotIndex,
    /// What the slot lists read from the slots' state files.
    slot_caches: SlotCaches,
    /// The CRC of the data of the ROM files, which tells the games a hack is made for.
    rom_crcs: std::cell::RefCell<crate::persistence::rom_crc_cache::RomCrcCache>,
    /// The ROM files being hashed in the background for the list (lot GAMEHASH).
    rom_hasher: std::cell::RefCell<crate::persistence::rom_hasher::RomHasher>,
    /// When the ROM hashes of the background were first kept without the cache being written
    /// since, in host seconds: the file is written every two seconds while files
    /// are being hashed, and once at the end.
    rom_crcs_unsaved_since: std::cell::Cell<Option<f64>>,
    /// What the study of each ROM file found: whether a widescreen hack fits it.
    hack_compat: std::cell::RefCell<crate::persistence::hack_compat_cache::HackCompatCache>,
    /// The content of an archive read as it was opened (its profile imported then), kept for the
    /// launch that follows so that it is not decompressed twice: its full path and what it held.
    packed_content: Option<(std::path::PathBuf, crate::emulation::rom_file::GameContent)>,
    /// Lot CONTROLLER: the ports of the game in play (the player's choice, the notice).
    game_ports: game_ports::GamePortsState,
    /// The Zapper of each port (lot CONTROLLER: two games take two).
    pub zappers: [ZapperState; 2],
    /// Lot LIGHTGUN: the Zappers' aim from `RawInput` or a stick (the interface lists its
    /// devices).
    pub zapper_aimer: crate::input::zapper_aim::ZapperAimer,
    /// The players' own sights, read from the `crosshairs` folder of the user data.
    pub crosshairs: crate::ui::crosshairs::CrosshairStore,
    /// Where the sight of each port's Zapper is drawn this frame, in render-target pixels; none
    /// for a Zapper without a sight (the pointer has its cursor) or that aims nowhere.
    zapper_sights: [Option<[f32; 2]>; 2],
    zapper_sight_size: [f32; 2],
    /// RetroAchievements (Rust-only, owner request), softcore.
    pub achievements: AchievementSystem,
    /// How far the frame clock catches up when the command line or the environment says so;
    /// `None` follows the `emu.catch_up` setting (Rust-only).
    pub catch_up: Option<CatchUp>,
    /// Whether this tick leaves the conversion of its last frame to the caller, which runs it
    /// on a thread of its own ([`EmulationHost::deferred_parts`], `GameSession::convert_deferred`)
    /// while it draws the frame before: the pipelined frames of `emu.pipeline` (Rust-only). Only
    /// honoured when [`EmulationHost::can_defer_conversion`].
    pub defer_conversion: bool,
    /// What the resume point holds at this launch, when the `Resume` entry is offered
    /// (AMD-053 REQ-LOOP-076).
    resume: Option<crate::persistence::resume_point::ResumePoint>,
    /// `-noresume`: the resume point is neither read, nor written, nor erased this run (Q-088).
    suspend_resume: bool,
    /// The ROM files given on the command line (lot LAUNCH-OUTSIDE), as absolute paths: the list
    /// shows only them until "Back to library", and they leave the resume point alone.
    outside_library: Vec<String>,
    /// `-emustats`: where the one line per emulated frame goes; none when the option is off,
    /// which is the default (AMD-053 REQ-UI-213).
    emu_stats: Option<LogFn>,
    /// The text typed in the search of the enumeration of the games (REQ-UI-211, command
    /// `library.search`); blank excludes nothing.
    library_search: String,
}

/// The three caches the host keeps beside the other files of the user data: the CRCs of the ROM
/// files, what the study of each ROM found, and the folder of the RetroAchievements icons and
/// lists. With nothing persisted (`persisted` false) none of them has a file.
fn caches(
    paths: &UserDataPaths,
    persisted: bool,
) -> (
    crate::persistence::rom_crc_cache::RomCrcCache,
    crate::persistence::hack_compat_cache::HackCompatCache,
    Option<std::path::PathBuf>,
) {
    (
        crate::persistence::rom_crc_cache::RomCrcCache::new(persisted.then(|| {
            paths
                .root
                .join(crate::persistence::rom_crc_cache::FILE_NAME)
        })),
        crate::persistence::hack_compat_cache::HackCompatCache::new(persisted.then(|| {
            paths
                .root
                .join(crate::persistence::hack_compat_cache::FILE_NAME)
        })),
        persisted.then(|| paths.root.join(crate::achievements::CACHE_FOLDER)),
    )
}

/// What the conversion of a pipelined frame works on, and the view the main thread draws into
/// meanwhile.
pub struct DeferredParts<'a, V> {
    pub session: &'a mut GameSession,
    pub settings: &'a mut SettingsModel,
    pub scene: &'a mut SceneState,
    pub view: Option<&'a V>,
}

impl<C: GameCatalog, V: GameView> EmulationHost<C, V> {
    /// Creates the host: loads the slot index, reconciles it with the library, reads the
    /// language and the speed from the settings.
    #[must_use]
    #[allow(clippy::too_many_lines)] // One field per option, in the order of the struct.
    pub fn new(options: EmulationHostOptions<C, V>) -> Self {
        let EmulationHostOptions {
            paths,
            settings,
            scene,
            games,
            mixer,
            script_log,
            view,
            now,
            clock,
            log,
            audio,
            classic_audio,
            settings_store,
            confirm_with_interface,
            suspend_resume,
            emu_stats,
            tile_cache,
        } = options;
        let now: Now = now.unwrap_or_else(|| Box::new(OffsetDateTime::now_utc));
        let persisted = settings_store.is_some();
        let (rom_crcs, hack_compat, achievement_cache) = caches(&paths, persisted);
        let mut legacy_slots = SaveSlotIndex::load(&paths, now());
        legacy_slots.reconcile(&paths, |game_id| games.exists(game_id));
        let mut host = Self {
            slice_target: 0.0,
            pacer: FramePacer::new(
                f64::from(RegionTiming::for_region(NesRegion::Ntsc).nominal_frames_per_second),
                clock.unwrap_or_else(system_clock),
            ),
            display_rate: 60.0,
            paths,
            bezel_downloader: None,
            bezel_report: bezels::BezelReport::default(),
            fns: fns_link::FnsLink::default(),
            bezel_window: false,
            scene,
            games,
            mixer,
            settings,
            settings_store,
            script_log: script_log.unwrap_or_else(|| Box::new(|| Box::new(NullScriptLog))),
            view,
            now,
            log: log.unwrap_or_else(|| Box::new(|_| {})),
            modal_window_open: false,
            audio,
            classic_audio,
            audio_reopen: false,
            audio_rate: RateControl::new(),
            confirm_with_interface,
            pending: VecDeque::new(),
            hotkeys: HotkeyTracker::new(),
            battery: BatteryRamStore::new(),
            flash: BatteryRamStore::for_flash(),
            turbo_file: BatteryRamStore::for_turbo_file(),
            turbo_file_saved: None,
            keyboard_typing: true,
            floppy_path: None,
            archive_media: Vec::new(),
            pending_medium: None,
            opened_tape: None,
            battle_box: BatteryRamStore::for_battle_box(),
            battle_box_saved: None,
            tile_cache: TileCacheStore::new(tile_cache),
            session: None,
            current_game: None,
            game_options_rom: None,
            pause_thumbnail: None,
            movie_file: None,
            movie_timeline: None,
            movie_after_launch: None,
            movie_explorer: None,
            movie_engine: None,
            annotations: super::annotations::Annotations::default(),
            marks: super::movie_marks::MarkState::default(),
            editor_request: None,
            job: None,
            loading: false,
            widescreen_held_off: false,
            bk2_loading: false,
            confirmation: None,
            events: Vec::new(),
            state: EmulationState::Stopped,
            load_progress: 0.0,
            load_progress_stall: None,
            two_dimensional_view: false,
            emulated_frames: 0,
            quit_requested: false,
            scene_scale: 1.0,
            elapsed: 0.0,
            was_running_before_suspend: false,
            stage_clock: StageClock::default(),
            rollback: RollbackHistory::new(),
            frame_steps: crate::emulation::frame_steps::FrameSteps::new(),
            current_slot: 1,
            step_input: Default::default(),
            rollback_enabled: true,
            separate_core: false,
            console_interface: false,
            core_ahead: true,
            fast_forward: FastForwardState::new(),
            speed_boost: 1.0,
            slow_motion: false,
            screenshot_requested: false,
            notifications: NotificationCenter::new(),
            shader_report: crate::ui::shader_panel::ShaderReport::default(),
            background_dirty: true,
            slots: SaveSlotIndex::new(),
            cheats: cheats::CheatState::default(),
            legacy_slots,
            slot_caches: SlotCaches::default(),
            rom_crcs: std::cell::RefCell::new(rom_crcs),
            rom_hasher: std::cell::RefCell::default(),
            rom_crcs_unsaved_since: std::cell::Cell::new(None),
            hack_compat: std::cell::RefCell::new(hack_compat),
            packed_content: None,
            game_ports: game_ports::GamePortsState::default(),
            zappers: [ZapperState::new(); 2],
            zapper_aimer: crate::input::zapper_aim::ZapperAimer::default(),
            crosshairs: crate::ui::crosshairs::CrosshairStore::default(),
            zapper_sights: [None, None],
            zapper_sight_size: [1.0, 1.0],
            achievements: AchievementSystem::new(&format!("Zaxnes/{}", env!("CARGO_PKG_VERSION")))
                .with_cache(achievement_cache),
            catch_up: None,
            defer_conversion: false,
            resume: None,
            suspend_resume,
            outside_library: Vec::new(),
            emu_stats,
            library_search: String::new(),
        };
        host.start_up();
        host
    }

    /// What the start-up does once the host stands: the language, the resume point, the speed,
    /// the achievement settings, and the first published state.
    ///
    /// Apart from `new`, which is a field-by-field initialiser and nothing else (LUA-MERGE: both
    /// sides of the merge added fields to it, and together they took it past the hundred lines
    /// clippy allows).
    fn start_up(&mut self) {
        // AMD-035 §1: the language in force is the setting's, read once here and kept in step
        // by `on_setting_changed` afterwards. While none is saved, the model's default is the
        // operating-system language (set at start-up), amending AMD-035 §1.
        let language = self.settings.language();
        self.events.push(HostEvent::LanguageChanged(language));
        // AMD-053 REQ-LOOP-076: what the start-up does with the resume point, before anything can
        // play. It reads one file and no more (Q-102).
        self.prepare_resume_point();
        self.apply_speed();
        self.apply_achievement_settings();
        self.publish_state();
    }

    // ------------------------------------------------------------------ accessors

    /// The state of the emulation.
    #[must_use]
    pub const fn state(&self) -> EmulationState {
        self.state
    }

    /// Whether a load is in progress (REQ-LOOP-020).
    #[must_use]
    pub const fn is_loading(&self) -> bool {
        self.loading
    }

    /// How far the meshes of the game being loaded are built, 0 to 1.
    #[must_use]
    pub const fn load_progress(&self) -> f32 {
        self.load_progress
    }

    /// The settings model.
    #[must_use]
    pub const fn settings(&self) -> &SettingsModel {
        &self.settings
    }

    /// Changes the settings with `edit`, then applies what changed (REQ-PERS-084): every effect
    /// of a change takes place before this returns, as if each write had notified its
    /// listeners.
    pub fn update_settings<R>(&mut self, edit: impl FnOnce(&mut SettingsModel) -> R) -> R {
        let result = edit(&mut self.settings);
        self.dispatch_setting_changes();
        result
    }

    /// The directory layout of the user data.
    #[must_use]
    pub const fn paths(&self) -> &UserDataPaths {
        &self.paths
    }

    /// The scene.
    #[must_use]
    pub const fn scene(&self) -> &SceneState {
        &self.scene
    }

    /// The scene, for writing.
    pub const fn scene_mut(&mut self) -> &mut SceneState {
        &mut self.scene
    }

    /// The library of games.
    #[must_use]
    pub const fn games(&self) -> &C {
        &self.games
    }

    /// The library of games, for writing.
    pub fn games_mut(&mut self) -> &mut C {
        &mut self.games
    }

    /// The program's audio mix.
    #[must_use]
    pub const fn mixer(&self) -> Option<&AudioMixer> {
        self.mixer.as_ref()
    }

    /// The program's audio mix, for writing.
    pub fn mixer_mut(&mut self) -> Option<&mut AudioMixer> {
        self.mixer.as_mut()
    }

    /// The handles on the audio thread's stream, when a device is open.
    #[must_use]
    pub const fn audio(&self) -> Option<&AudioLink> {
        self.audio.as_ref()
    }

    /// Whether the open device is the classic output of `v0.4.2` (AUDIO-2).
    #[must_use]
    pub const fn classic_audio(&self) -> bool {
        self.classic_audio
    }

    /// Whether `audio.classic_output` changed since this was last asked: the application reopens
    /// the device when it has (AUDIO-2). One field read and one branch per rendered frame, which
    /// is the whole run-time cost of the choice.
    pub const fn take_audio_reopen(&mut self) -> bool {
        let wanted = self.audio_reopen;
        self.audio_reopen = false;
        wanted
    }

    /// Hands the host the device that has just been (re)opened (AUDIO-2): the stream's handles on
    /// the default output, `None` and `classic_audio` on the classic one or when nothing opened.
    ///
    /// It re-installs the running game's samples on the new path, applies `audio.latency_ms` and
    /// resynchronises, so that switching outputs while a game plays is a short dip and not a
    /// silence.
    pub fn attach_audio(&mut self, audio: Option<AudioLink>, classic_audio: bool) {
        // The source of the output that is going away, if it was the classic one, before the new
        // path claims the console.
        if let Some(mixer) = self.mixer.as_mut() {
            mixer.set_emulation_source(None);
        }
        if let Some(link) = self.audio.as_ref() {
            link.set_console(None);
        }
        self.audio = audio;
        self.classic_audio = classic_audio;
        self.audio_rate.restart();
        self.attach_console();
        self.publish_state();
        self.apply_audio_latency();
        self.resynchronise_audio();
    }

    /// Installs the loaded game's samples on whichever output is open (AUDIO-2): the audio
    /// thread's console slot on the default output ([`stream::ApuSamples`]), the mixer's own
    /// source on the classic output of `v0.4.2`. With no session there is nothing to install.
    ///
    /// Any session will do, and deliberately **not** only one that `has_rom()`: this is called
    /// from `launch_session`, where the session has just been built from the ROM but the core has
    /// not been reset yet, so `has_rom` is still false. The reader is a clone of the APU's ring
    /// handle, which survives that reset; filtering on `has_rom` here left the output with no
    /// console at all and every game silent.
    fn attach_console(&mut self) {
        let Some(session) = self.session.as_ref() else {
            return;
        };
        if self.classic_audio {
            // `v0.4.2`'s source, byte for byte on Zaxnes: the mixer reads the APU's ring on the
            // main thread and the read is all or nothing. Lot FCEUX-23 step 5: on an engine whose
            // samples are behind a `!Sync` handle the source reads the handle's shared ring,
            // which the session fills once a frame.
            let Some(source) = session.core().audio_source() else {
                return;
            };
            if let Some(mixer) = self.mixer.as_mut() {
                mixer.set_emulation_source(Some(source));
            }
        } else if let Some(audio) = &self.audio {
            // The audio thread reads the engine's ring itself from here on (Q-153).
            let Some(samples) = session.core().console_samples() else {
                return;
            };
            audio.set_console(Some(samples));
        }
    }

    /// One line on the state of the audio output, for the performance overlay and the
    /// per-second line of the profiler's log: the latency measured against the one asked for,
    /// the correction in force, the extremes of the ring's fill and the under-runs (Q-153 §6).
    ///
    /// The classic output of AUDIO-2 has none of those — no measured latency, no prefill, no
    /// ramp — so it reports what it does have: that it is the one running, and the blocks of
    /// zeros it sent out because the console was late. That count is the defect Q-153 §1
    /// describes, and the reason the output is a fallback and not the default.
    #[must_use]
    pub fn audio_report(&self) -> Option<String> {
        if self.classic_audio {
            let silent = self.mixer.as_ref().map_or(0, |mixer| mixer.underrun_blocks);
            return Some(format!(
                "classic output (v0.4.2): {} blocks of {} frames, silence blocks {silent}",
                zax_platform::audio::BLOCK_COUNT,
                crate::audio::audio_mixer::BLOCK
            ));
        }
        let audio = self.audio.as_ref()?;
        let rate = audio.sample_rate;
        let extremes = audio.control.extreme_fill().map_or_else(
            || "-".to_owned(),
            |(least, most)| {
                #[allow(clippy::cast_precision_loss)] // fills are a few thousand frames
                let (least, most) = (least as f32, most as f32);
                format!(
                    "{:.0}-{:.0} ms",
                    crate::audio::stream::ms_of_frames(rate, least),
                    crate::audio::stream::ms_of_frames(rate, most)
                )
            },
        );
        Some(format!(
            "latency {:.1} / {:.0} ms  [{extremes}]  rate {:+.3} %  underruns {}{}",
            audio.measured_ms(),
            audio.target_ms(),
            self.audio_rate.adjustment() * 100.0,
            audio.control.underruns(),
            if audio.control.playing() {
                ""
            } else {
                "  prefilling"
            }
        ))
    }

    /// The settings and game list files.
    #[must_use]
    pub const fn settings_store(&self) -> Option<&SettingsStore> {
        self.settings_store.as_ref()
    }

    /// The settings and game list files, for writing.
    pub fn settings_store_mut(&mut self) -> Option<&mut SettingsStore> {
        self.settings_store.as_mut()
    }

    /// The session of the game being played.
    #[must_use]
    pub const fn session(&self) -> Option<&GameSession> {
        self.session.as_ref()
    }

    /// The session, for writing.
    pub fn session_mut(&mut self) -> Option<&mut GameSession> {
        self.session.as_mut()
    }

    /// The Zappers' aimer and the session together, for what reads an accessory with the one
    /// and gives it to the other's core.
    pub fn aimer_and_session(
        &mut self,
    ) -> (
        &mut crate::input::zapper_aim::ZapperAimer,
        Option<&mut GameSession>,
    ) {
        (&mut self.zapper_aimer, self.session.as_mut())
    }

    /// The session and the scene together, for what draws the scene from the session.
    pub fn session_and_scene(&mut self) -> (Option<&mut GameSession>, &SceneState) {
        (self.session.as_mut(), &self.scene)
    }

    /// As [`Self::session_and_scene`], with the view of the game the scene is drawn into.
    pub fn session_scene_and_view(
        &mut self,
    ) -> (Option<&mut GameSession>, &SceneState, Option<&V>) {
        (self.session.as_mut(), &self.scene, self.view.as_ref())
    }

    /// The session for reading and the scene for writing, for what the session publishes to the
    /// scene.
    pub fn session_and_scene_mut(&mut self) -> (Option<&GameSession>, &mut SceneState) {
        (self.session.as_ref(), &mut self.scene)
    }

    /// The identifier of the game being played.
    #[must_use]
    pub fn current_game_id(&self) -> Option<&str> {
        self.current_game.as_ref().map(|game| game.id.as_str())
    }

    /// Whether the game being played is on one of the two generic entries ("2D Mode", "3D by
    /// default"), which have no profile of their own.
    #[must_use]
    pub fn current_game_is_generic(&self) -> bool {
        self.current_game
            .as_ref()
            .is_some_and(ResolvedGame::is_generic)
    }

    /// The movie file being played, if any.
    #[must_use]
    pub fn movie_file(&self) -> Option<&std::path::Path> {
        self.movie_file.as_deref()
    }

    /// The title of the game being played.
    #[must_use]
    pub fn current_game_title(&self) -> Option<&str> {
        self.current_game.as_ref().map(|game| game.title.as_str())
    }

    /// Whether the hot 2D toggle is on (Q-037).
    #[must_use]
    pub const fn two_dimensional_view(&self) -> bool {
        self.two_dimensional_view
    }

    /// Whether the scene shows the flat picture: the toggle, or a game played flat.
    #[must_use]
    pub fn showing_two_dimensional(&self) -> bool {
        self.two_dimensional_view
            || self
                .session
                .as_ref()
                .is_some_and(GameSession::two_dimensional_mode)
    }

    /// `video.half_rate_3d` in force: a running game whose 3D is shown (a paused game's menus
    /// keep every refresh). The window then swaps every other refresh and a catch-up converts
    /// its shown frame only.
    #[must_use]
    pub fn half_rate_3d(&self) -> bool {
        self.settings.get(SettingId::VideoHalfRate3d).as_bool()
            && self.state == EmulationState::Running
            && self.session.as_ref().is_some_and(GameSession::has_rom)
            && !self.showing_two_dimensional()
    }

    /// Emulated frames run since the host was created.
    #[must_use]
    pub const fn emulated_frames(&self) -> i64 {
        self.emulated_frames
    }

    /// Whether the user asked to quit.
    #[must_use]
    pub const fn quit_requested(&self) -> bool {
        self.quit_requested
    }

    /// How many commands are waiting.
    #[must_use]
    pub fn pending_commands(&self) -> usize {
        self.pending.len()
    }

    /// Times the stages of the emulated frames from now on (the frame profiler) or stops.
    pub const fn set_profiling(&mut self, enabled: bool) {
        self.stage_clock.set_enabled(enabled);
    }

    /// The time of each Lua hook of each script of the game being played since the last call,
    /// the longest first. Turns their timing on or off (`timed`) first, so that a runtime made
    /// since the last call (a reloaded profile) follows.
    pub fn take_lua_hook_times(&mut self, timed: bool) -> Vec<HookTime> {
        let Some(session) = self.session.as_mut() else {
            return Vec::new();
        };
        session
            .with_runtime(&mut self.scene, |runtime, _| {
                let taken = runtime.take_hook_times();
                if runtime.keeps_hook_times() != timed {
                    runtime.set_hook_times(timed);
                }
                taken
            })
            .unwrap_or_default()
    }

    /// The stage times of the emulated frames since the last call: core, capture, conversion,
    /// Lua, rollback (all zero while the profiling is off).
    pub fn take_stage_times(&mut self) -> StageTimes {
        self.stage_clock.take()
    }

    /// The capture of the game view taken when the game was paused (REQ-LOOP-006).
    #[must_use]
    pub fn pause_thumbnail(&self) -> Option<&[u8]> {
        self.pause_thumbnail.as_deref()
    }

    /// The scale of the scene (1 on the desktop), which the Zapper aim divides by.
    /// The scene scale `s` (REQ-SCN-002), 1 on the desktop.
    #[must_use]
    pub const fn scene_scale(&self) -> f32 {
        self.scene_scale
    }

    /// Sets the scene scale.
    pub const fn set_scene_scale(&mut self, scale: f32) {
        self.scene_scale = scale;
    }

    /// The device plugged into `port` of the game being played.
    #[must_use]
    pub fn port_type(&self, port: usize) -> zax_core_api::ControllerPortType {
        self.session
            .as_ref()
            .map_or(zax_core_api::ControllerPortType::Controller, |session| {
                session.port_type(port)
            })
    }

    /// Which ports of the game being played hold a Zapper.
    #[must_use]
    pub fn zapper_ports(&self) -> [bool; 2] {
        [0, 1].map(|port| self.port_type(port) == zax_core_api::ControllerPortType::Zapper)
    }

    /// Where the sight of each port's Zapper is drawn, in pixels of the render target the aim
    /// was read in (`size`); none for a port without a sight. Empty outside a running game.
    #[must_use]
    pub fn zapper_sights(&self) -> ([Option<[f32; 2]>; 2], [f32; 2]) {
        (self.zapper_sights, self.zapper_sight_size)
    }

    /// The sides of the game picture the overscan cuts for the game being played, in NES
    /// pixels: left, top, right, bottom (the left and right ones only without a widescreen
    /// margin, as the picture shows them). What a Zapper's "visible picture" zone leaves out.
    #[must_use]
    pub fn overscan_cut(&self) -> [i32; 4] {
        let Some(session) = self.session.as_ref() else {
            return [0; 4];
        };
        let ntsc = session.nominal_frame_rate() > 55;
        #[allow(clippy::cast_possible_truncation)] // a margin of 0..=128
        let margin = self.scene.margin.max(0.0) as i32;
        let cut = crate::overscan::Overscan::from_settings(&self.settings, ntsc).in_force(margin);
        [cut.left, cut.top, cut.right, cut.bottom]
    }

    fn zapper_bytes(&self) -> [u8; 2] {
        [self.zappers[0].port_byte(), self.zappers[1].port_byte()]
    }

    fn zapper_positions(&self) -> [zax_nes::ZapperPosition; 2] {
        [self.zappers[0].position(), self.zappers[1].position()]
    }

    /// Whether the pointer drives a Zapper (REQ-INP-061).
    #[must_use]
    pub fn zapper_active(&self) -> bool {
        routing::zapper_active(
            self.state == EmulationState::Running,
            self.port_type(0),
            self.port_type(1),
        )
    }

    /// Whether the interface holds a modal window.
    #[must_use]
    pub const fn modal_window_open(&self) -> bool {
        self.modal_window_open
    }

    /// Tells the host whether the interface holds a modal window (REQ-UI-004 cases 2 and 3). The
    /// loop says so before each frame.
    pub const fn set_modal_window_open(&mut self, open: bool) {
        self.modal_window_open = open;
    }

    /// The picture of the game the host captures its thumbnails from.
    #[must_use]
    pub const fn view(&self) -> Option<&V> {
        self.view.as_ref()
    }

    /// The same, for drawing into it.
    pub const fn view_mut(&mut self) -> Option<&mut V> {
        self.view.as_mut()
    }

    /// Takes the events raised since the last call.
    pub fn take_events(&mut self) -> Vec<HostEvent> {
        std::mem::take(&mut self.events)
    }

    /// The largest save state file this game can produce (REQ-ARCH-013), 0 without a ROM.
    #[must_use]
    pub fn max_save_state_size(&self) -> usize {
        self.session
            .as_ref()
            .filter(|session| session.has_rom())
            .map_or(0, |session| {
                crate::persistence::save_state_file::max_file_size(session.core().max_state_size())
            })
    }

    fn log(&self, message: &str) {
        (self.log)(message);
    }

    // ------------------------------------------------------------------ the loop

    /// Queues a command for the next drain (REQ-LOOP-007).
    pub fn enqueue(&mut self, command: Command, args: CommandArgs) {
        self.pending.push_back((command, args));
    }

    /// One displayed frame: the notifications' timer, the Zapper, the hotkeys, a step of the
    /// load or the queued commands and the emulated frames that are due. Returns how many
    /// emulated frames ran.
    pub fn tick(&mut self, real_seconds: f64, snapshot: &InputSnapshot) -> u32 {
        // The core the emulation thread held during the last drawing comes back before anything
        // of this tick can read or change it: finished, or only captured with emulation ahead.
        self.take_core_back();
        self.update_achievements(real_seconds);
        self.elapsed += real_seconds;
        // The ROMs of the list are hashed while no game plays (owner request).
        self.rom_hasher.borrow().set_paused(self.game_in_play());
        // What the hashing or a study kept back is written once the game no longer runs.
        self.write_rom_crcs_in_batches(false);
        // The notification timer is real time: neither the pause nor the game speed affect it
        // (REQ-UI-080).
        self.notifications.advance(real_seconds);
        // REQ-INP-061: the Zapper is refreshed once per displayed frame, before the hotkeys and
        // before any emulated frame reads its position.
        self.update_zapper(snapshot);
        self.read_hotkeys(snapshot, real_seconds);
        if self.loading {
            self.advance_load(real_seconds);
            self.dispatch_setting_changes();
            // REQ-LOOP-021 step 6: no emulated frame runs before the loading indicator clears.
            self.publish_state();
            return 0;
        }
        self.apply_commands();
        self.attach_drawing_if_left();
        self.follow_movie_marks();
        // Lot CHEATS: the cheats changed, or a new ROM dropped them.
        self.sync_cheats();
        if self.advance_movie_seek() {
            // A seek takes the tick: its frames are the movie's, not the pacer's.
            self.dispatch_setting_changes();
            self.publish_state();
            return 0;
        }
        self.check_movie_end();
        self.follow_the_3d_pause();
        let ahead = self.runs_ahead();
        if ahead {
            // Emulation ahead: the core leaves during the frames, so what reads or changes it
            // runs before them.
            self.advance_battery(real_seconds);
            self.correct_audio_drift(real_seconds);
            self.dispatch_setting_changes();
        }
        let frames = self.run_due_frames(snapshot.player_one, snapshot.player_two);
        if ahead && !self.defers() {
            // A frame captured with nothing due since is converted all the same.
            if let Some(session) = self.session.as_mut() {
                session.finish_captured(&mut self.settings, &mut self.scene, &mut self.stage_clock);
            }
        } else {
            self.advance_battery(real_seconds);
            self.correct_audio_drift(real_seconds);
            self.dispatch_setting_changes();
        }
        if let Some(store) = &mut self.settings_store {
            store.tick(&self.settings, self.elapsed);
        }
        self.publish_state();
        // Last: the prepared frame runs on the emulation thread while the host draws.
        if let Some(session) = self.session.as_mut() {
            session.launch_prepared();
        }
        frames
    }

    /// Whether a tick may leave the conversion of its last frame to the caller
    /// ([`EmulationHost::defer_conversion`]): a game running with its frames ahead.
    #[must_use]
    pub fn can_defer_conversion(&self) -> bool {
        self.state == EmulationState::Running && self.runs_ahead()
    }

    /// The session, the settings and the scene for the conversion a tick left over, and the view;
    /// `None` without a session.
    pub fn deferred_parts(&mut self) -> Option<DeferredParts<'_, V>> {
        let session = self.session.as_mut()?;
        Some(DeferredParts {
            session,
            settings: &mut self.settings,
            scene: &mut self.scene,
            view: self.view.as_ref(),
        })
    }

    /// `emu.pause_3d_in_2d` while the 2D picture is shown: the session leaves the 3D alone, and
    /// converts the frame it kept when the 3D comes back (see [`GameSession::pause_3d`]).
    fn follow_the_3d_pause(&mut self) {
        let paused = self.settings.get(SettingId::EmuPause3dIn2d).as_bool()
            && self.showing_two_dimensional();
        if let Some(session) = self.session.as_mut() {
            session.pause_3d(
                paused,
                &mut self.settings,
                &mut self.scene,
                &mut self.stage_clock,
            );
        }
    }

    /// Whether this tick runs its frames ahead: the core on its own thread, emulation ahead on,
    /// and a profile whose scripts leave the core alone.
    fn runs_ahead(&self) -> bool {
        self.separate_core
            && self.core_ahead
            && self
                .session
                .as_ref()
                .is_some_and(GameSession::can_run_ahead)
    }

    /// Brings the core back from the emulation thread: with emulation ahead its frame is only
    /// captured (converted after the next frame has left), otherwise it is finished.
    fn take_core_back(&mut self) {
        if self.runs_ahead() {
            if let Some(session) = self.session.as_mut() {
                session.capture_in_flight(&mut self.stage_clock);
            }
        } else {
            self.complete_frame_in_flight();
        }
    }

    /// The catch-up in force: the forced one, else the `emu.catch_up` setting.
    #[must_use]
    pub fn effective_catch_up(&self) -> CatchUp {
        self.catch_up.unwrap_or_else(|| {
            CatchUp::from_setting(self.settings.get(SettingId::EmuCatchUp).as_int())
        })
    }

    /// Brings the core home before the frame's input writes the accessories into it, as the
    /// tick would (it then finds it home). Between two ticks the session holds a stand-in core
    /// while the emulation thread runs the frame ([`EmulationHost::separate_core`], a handheld's
    /// default): the R.O.B., the paddle, the mats, the keypads, the tablet or the mice written
    /// then went to the stand-in.
    pub fn bring_core_home(&mut self) {
        self.take_core_back();
    }

    /// Finishes the frame the emulation thread holds or that was prepared for it, if any.
    pub fn complete_frame_in_flight(&mut self) {
        if let Some(session) = self.session.as_mut() {
            session.complete_frame_timed(
                &mut self.settings,
                &mut self.scene,
                &mut self.stage_clock,
            );
        }
    }

    /// A tick carrying only the two players' actions.
    pub fn tick_actions(
        &mut self,
        real_seconds: f64,
        player_one: crate::input::InputAction,
        player_two: crate::input::InputAction,
    ) -> u32 {
        self.tick(real_seconds, &InputSnapshot::of(player_one, player_two))
    }

    /// Runs the queued commands. A command that queues another one leaves it for the next
    /// drain, which keeps the first-in first-out order of REQ-LOOP-007 observable. Returns how
    /// many commands ran.
    pub fn apply_commands(&mut self) -> usize {
        if self.loading {
            return 0;
        }
        let mut budget = self.pending.len();
        let mut ran = 0;
        while budget > 0 && !self.loading {
            budget -= 1;
            let Some((command, args)) = self.pending.pop_front() else {
                break;
            };
            ran += 1;
            self.execute(command, &args);
        }
        self.dispatch_setting_changes();
        self.publish_state();
        ran
    }

    /// Runs the emulated frames that are due now.
    pub fn run_due_frames(
        &mut self,
        player_one: crate::input::InputAction,
        player_two: crate::input::InputAction,
    ) -> u32 {
        self.step_input = (player_one, player_two);
        if self.state != EmulationState::Running
            || !self.session.as_ref().is_some_and(GameSession::has_rom)
        {
            return 0;
        }
        self.apply_speed();
        let displayed_rate = f64::from(
            self.settings
                .get(SettingId::VideoTargetFramerate)
                .as_float(),
        );
        self.pacer.max_backlog = self
            .effective_catch_up()
            .frames_per_display(self.pacer.effective_rate(), displayed_rate)
            .max(frame_pacer::frames_for_speed(self.pacer.speed));
        if self.slices_on() {
            return self.run_due_slices(player_one, player_two);
        }
        let due = self.pacer.due_frames();
        let ahead = self.runs_ahead();
        let last_3d =
            self.settings.get(SettingId::EmuCatchUpLast3d).as_bool() || self.half_rate_3d();
        for round in 0..due {
            // `emu.catch_up_last_3d`: what is finished before the last round is not shown.
            if let Some(session) = self.session.as_mut() {
                session.set_catching_up(last_3d && round + 1 < due);
            }
            // The frame of the previous round comes back first.
            self.take_core_back();
            if !self.begin_emulated_frame(player_one, player_two) {
                break;
            }
            if ahead {
                // The accounting touches the core: it comes before the frame leaves. The frame
                // then runs on the emulation thread, so the host has no span to report for it.
                self.count_emulated_frame(None);
                // The last frame of a pipelined tick is converted by the caller.
                let convert = round + 1 < due || !self.defers();
                self.launch_ahead_frame(player_one, player_two, convert);
                continue;
            }
            // REQ-INP-005: one emulated frame is one sample, fast forward included.
            // AMD-053 REQ-UI-213: with `-emustats` the clock is read around the frame; without
            // it this is one `Option::is_some` per emulated frame and nothing more.
            let begin = self.emu_stats.is_some().then(std::time::Instant::now);
            if self.separate_core {
                self.prepare_session_frame(player_one, player_two);
            } else {
                self.run_session_frame(player_one, player_two);
            }
            self.count_emulated_frame(begin);
        }
        if let Some(session) = self.session.as_mut() {
            session.set_catching_up(false);
        }
        if !ahead {
            self.dispatch_setting_changes();
        }
        due
    }

    /// The work that comes before an emulated frame, on its first instant: the achievements, the
    /// run-ahead setting, the rollback and movie checkpoints and the step-back copy. `false`
    /// without a session.
    fn begin_emulated_frame(
        &mut self,
        player_one: crate::input::InputAction,
        player_two: crate::input::InputAction,
    ) -> bool {
        self.evaluate_achievements();
        // AMD-041 REQ-LOOP-064: the setting is read again here, so a change made during the
        // game applies at the next real frame and never in the middle of one. One `i32` read
        // of the model per emulated frame, which is what the catch-up limit and the speed
        // already cost above.
        let run_ahead = self.settings.run_ahead();
        let Some(session) = self.session.as_mut() else {
            return false;
        };
        // Q-103: and the guard-rail is applied here rather than in the setter — a profile
        // whose scripts change the core from a frame hook runs at 0, the setting untouched
        // for the next game. One `bool` test, the detection having been done at load.
        session.apply_run_ahead_setting(run_ahead);
        // REQ-LOOP-030: the snapshot is taken at the start of a frame whose core frame
        // counter is a multiple of 60, so before that frame executes. AMD-042 REQ-LOOP-069:
        // it carries the 64 `PData` values and the camera state as well, read as they stand
        // at that instant and with no script hook involved.
        // EDITOR-1: a movie being played keeps a checkpoint on those frames as well: one more
        // `bool` read beside `rollback_enabled`, and nothing more unless the frame is one.
        if (self.rollback_enabled || self.movie_timeline.is_some())
            && RollbackHistory::is_snapshot_frame(session.core().frame_count())
        {
            if let Some(timeline) = self.movie_timeline.as_mut() {
                let frame_count = session.core().frame_count();
                if timeline.wants(frame_count) {
                    if let Ok(state) = session.core().save_state(false) {
                        let digest = super::movie_timeline::machine_digest(session.core());
                        let verdict = timeline.record(frame_count, state, digest);
                        if movies::explorer_verdict(verdict) {
                            self.movie_explorer = None;
                        }
                    }
                }
            }
            if self.rollback_enabled {
                let started = self.stage_clock.start();
                let extras = SnapshotExtras {
                    persistent_data: session.capture_rollback_data(),
                    camera: Some(self.scene.camera.capture()),
                    // AMD-063 REQ-LUA-119, the fourth element of REQ-LOOP-069.
                    rot_override: self.scene.camera.rot_override(),
                };
                let core = session.core();
                // A failure (no ROM) leaves the history as it was, as before.
                let _ = self
                    .rollback
                    .capture_with(extras, |buffer| core.save_state_to(false, buffer));
                self.stage_clock.stop(Stage::Rollback, started);
            }
        }
        let core = session.core();
        // Every frame, for stepping back one at a time (J).
        if self.rollback_enabled {
            let _ = self.frame_steps.capture_with(
                |buffer| core.save_state_to(false, buffer),
                player_one,
                player_two,
            );
        }
        true
    }

    /// Lot FIDPLUS-B step 5 (`docs/design/REALTIME-PACING.md`): a slice of real time run between
    /// two displayed frames, with the pads as they stand now, so that the machine follows the
    /// clock about every millisecond and the game reads a pad at most a millisecond old. Only when
    /// [`Self::slices_on`] holds and the game runs; returns how many frames ended, which the
    /// caller hands to the next displayed frame.
    pub fn realtime_slice(
        &mut self,
        player_one: crate::input::InputAction,
        player_two: crate::input::InputAction,
    ) -> u32 {
        if self.loading
            || self.state != EmulationState::Running
            || !self.session.as_ref().is_some_and(GameSession::has_rom)
            || !self.slices_on()
        {
            return 0;
        }
        // The hotkey bits of the displayed frame's sample stay with it.
        let keep = |fresh: crate::input::InputAction, frame: crate::input::InputAction| {
            (fresh & crate::input::InputAction::CONTROLLER_BYTE)
                | crate::input::InputAction::from_bits(
                    frame.bits() & !crate::input::InputAction::CONTROLLER_BYTE.bits(),
                )
        };
        let player_one = keep(player_one, self.step_input.0);
        let player_two = keep(player_two, self.step_input.1);
        self.step_input = (player_one, player_two);
        self.run_due_slices(player_one, player_two)
    }

    /// Whether the real-time pad runs between displayed frames now ([`Self::realtime_slice`]).
    #[must_use]
    pub fn realtime_slices_active(&self) -> bool {
        !self.loading && self.state == EmulationState::Running && self.slices_on()
    }

    /// Whether this tick runs the machine in slices of real time (lot FIDPLUS-B step 3,
    /// `emu.realtime_input`): on a Zaxnes core, with run-ahead off and no movie recorded or played,
    /// which keep whole frames.
    fn slices_on(&self) -> bool {
        self.settings.get(SettingId::EmuRealtimeInput).as_bool()
            && !self.runs_ahead()
            && self.settings.run_ahead() == 0
            && self.movie_timeline.is_none()
            && self.session.as_ref().is_some_and(|session| {
                session.core().kind() == zax_core_api::EngineKind::Zaxnes && !session.has_movie()
            })
    }

    /// Lot FIDPLUS-B step 3 (`docs/design/REALTIME-PACING.md`): the real time since the last tick
    /// turned into CPU cycles and run in one slice, the pads as they stand now; the frames that end
    /// in it are finished (converted, their hooks run) as whole frames are. A frame not yet ended
    /// goes on at the next tick with that tick's pads, which the game reads at its next strobe.
    /// Returns how many frames ended.
    fn run_due_slices(
        &mut self,
        player_one: crate::input::InputAction,
        player_two: crate::input::InputAction,
    ) -> u32 {
        let frames = self.pacer.slice_frames();
        let Some(session) = self.session.as_ref() else {
            return 0;
        };
        #[allow(clippy::cast_precision_loss)] // Cycle counts stay far below 2^52.
        let now = session.core().cycle_count() as f64;
        let per_frame = session.core().timing().cycles_per_frame();
        // Never behind the machine (a load, a reset, a restored state), and never more than the
        // pacer's backlog ahead of it.
        self.slice_target = self.slice_target.max(now) + frames * per_frame;
        #[allow(clippy::cast_possible_truncation)] // Same.
        let until = self.slice_target as i64;
        let limit = self.pacer.max_backlog.max(1);
        let mut ended = 0;
        while ended < limit {
            let starts = !self
                .session
                .as_ref()
                .is_some_and(GameSession::frame_in_progress);
            if starts && !self.begin_emulated_frame(player_one, player_two) {
                break;
            }
            let begin = self.emu_stats.is_some().then(std::time::Instant::now);
            let frame = SessionFrame {
                player_one,
                player_two,
                zapper_bytes: self.zapper_bytes(),
                zapper_positions: self.zapper_positions(),
            };
            let Some(session) = self.session.as_mut() else {
                break;
            };
            if !session.run_frame_slice_timed(
                &mut self.settings,
                &mut self.scene,
                frame,
                until,
                &mut self.stage_clock,
            ) {
                break;
            }
            ended += 1;
            self.count_emulated_frame(begin);
        }
        if ended == limit {
            // The backlog limit: the rest of the time is dropped, as whole frames drop it.
            if let Some(session) = self.session.as_ref() {
                #[allow(clippy::cast_precision_loss)]
                let now = session.core().cycle_count() as f64;
                self.slice_target = now;
            }
        }
        self.dispatch_setting_changes();
        ended
    }

    /// The accounting of one emulated frame: the count, the `-emustats` line, and the
    /// fast-forward burst. `begin` is the instant the frame began, or none when `-emustats` is
    /// off, which is the default.
    ///
    /// AMD-053 REQ-UI-213: one line per emulated frame, in English (AMD-035 §2), through the sink
    /// the application points at the log file and not at the parent console. With the emulation on
    /// a separate core the figure is the host's share of the frame — launching it — the thread's
    /// own busy time being what the frame profiler reports.
    fn count_emulated_frame(&mut self, begin: Option<std::time::Instant>) {
        self.emulated_frames += 1;
        if let Some(sink) = self.emu_stats.as_ref() {
            let frame = self.emulated_frames;
            match begin {
                Some(begin) => sink(&format!(
                    "emustats frame {frame} {:.3} ms",
                    begin.elapsed().as_secs_f64() * 1000.0
                )),
                // The frame left for the emulation thread: the line is still one per emulated
                // frame, but the host has no span of its own to report.
                None => sink(&format!("emustats frame {frame} on the emulation thread")),
            }
        }
        if self.fast_forward.is_active() {
            self.fast_forward.on_frame_run();
            if !self.fast_forward.is_active() {
                // The factor goes back to the setting as soon as the burst ends, so a held key
                // re-arms without a visible step (REQ-LOOP-016).
                self.apply_speed();
            }
        }
    }

    /// Whether this tick leaves its last conversion to the caller.
    fn defers(&self) -> bool {
        self.defer_conversion && self.runs_ahead()
    }

    /// Emulation ahead: the next frame leaves for the emulation thread, then the frame captured
    /// before it is converted here while it runs, when `convert`.
    fn launch_ahead_frame(
        &mut self,
        player_one: crate::input::InputAction,
        player_two: crate::input::InputAction,
        convert: bool,
    ) {
        let port_bytes = self.zapper_bytes();
        let positions = self.zapper_positions();
        if let Some(session) = self.session.as_mut() {
            let frame = SessionFrame {
                player_one,
                player_two,
                zapper_bytes: port_bytes,
                zapper_positions: positions,
            };
            session.launch_ahead(
                &mut self.settings,
                &mut self.scene,
                frame,
                &mut self.stage_clock,
            );
            if convert {
                session.finish_captured(&mut self.settings, &mut self.scene, &mut self.stage_clock);
            }
        }
    }

    /// Runs one emulated frame of the session right now, outside the frame clock: no rollback
    /// snapshot, no accounting. The input is the sample of that frame.
    pub fn run_session_frame(
        &mut self,
        player_one: crate::input::InputAction,
        player_two: crate::input::InputAction,
    ) {
        self.complete_frame_in_flight();
        let port_bytes = self.zapper_bytes();
        let positions = self.zapper_positions();
        if let Some(session) = self.session.as_mut() {
            let frame = SessionFrame {
                player_one,
                player_two,
                zapper_bytes: port_bytes,
                zapper_positions: positions,
            };
            session.run_frame_timed(
                &mut self.settings,
                &mut self.scene,
                frame,
                &mut self.stage_clock,
            );
        }
    }

    /// Prepares one emulated frame for the emulation thread ([`EmulationHost::separate_core`]):
    /// the scripts' input hook and the input word now, the frame itself at the end of the tick.
    fn prepare_session_frame(
        &mut self,
        player_one: crate::input::InputAction,
        player_two: crate::input::InputAction,
    ) {
        let port_bytes = self.zapper_bytes();
        let positions = self.zapper_positions();
        if let Some(session) = self.session.as_mut() {
            let frame = SessionFrame {
                player_one,
                player_two,
                zapper_bytes: port_bytes,
                zapper_positions: positions,
            };
            session.prepare_frame_timed(
                &mut self.settings,
                &mut self.scene,
                frame,
                &mut self.stage_clock,
            );
        }
    }

    /// Stops the current game, writes the slot index and the settings (REQ-LOOP-052), the resume
    /// point written first (AMD-053 REQ-LOOP-076).
    ///
    /// The order REQ-LOOP-076 prescribes: (1) the `Save` hook of every active script, before the
    /// capture, and (2) the capture and the write, both inside
    /// [`EmulationHost::write_or_clear_resume_point`]; (3) the end hook and the stop of the
    /// current game; (4) the settings and the slot metadata. No emulated frame runs from here on,
    /// which satisfies REQ-LOOP-041's "between two emulated frames" by construction.
    pub fn shutdown(&mut self) {
        self.complete_frame_in_flight();
        // Lot LAUNCH-OUTSIDE: the auto slot of the game left, as a stop writes it, from the
        // resume point's capture (one Save hook per exit, REQ-LOOP-076); its own capture when
        // the resume point is suspended. A loading exit writes nothing.
        if self.suspend_resume && !self.loading {
            self.write_auto_save();
        }
        self.write_or_clear_resume_point();
        self.stop_current_game(true, true);
        if self.legacy_slots.save(&self.paths).is_err() {
            self.log("the save slot index could not be written.");
        }
        if let Some(store) = &mut self.settings_store {
            store.save(&self.settings);
        }
    }

    // ------------------------------------------------------------------ states

    fn set_state(&mut self, next: EmulationState) {
        if self.state == next {
            return;
        }
        // REQ-LOOP-006: the capture of the game view is taken before the menu appears.
        if self.state == EmulationState::Running && next == EmulationState::Paused {
            if let Some(capture) = self.view.as_mut().and_then(GameView::capture_thumbnail) {
                self.pause_thumbnail = Some(capture);
            }
        }
        let was_running = self.state == EmulationState::Running;
        self.state = next;
        self.publish_state();
        if next == EmulationState::Running {
            // Q-153 §4: the ring is empty or holds a stale fragment of the moment the game
            // stopped at, so it is emptied and prefilled again rather than played as it is, and
            // the signal is ramped in. Leaving Running needs nothing: `publish_state` has just
            // told the audio thread the console has stopped producing, and it ramps out over a
            // few milliseconds instead of ending on the hard cut of finding 4.
            self.resynchronise_audio();
        } else if was_running {
            // The latency the controller learnt belongs to the fill that is about to drain.
            self.audio_rate.restart();
        }
    }

    fn publish_state(&mut self) {
        // REQ-SCN-047 wants the 3D scene hidden outside a running game. With the classic menu
        // bar of AMD-010 there is no opaque menu covering it, so the scene stays visible while
        // the game is paused, the frozen frame a desktop emulator shows. Q-029.
        self.scene.game_running = self.state != EmulationState::Stopped;
        self.load_progress = self.session.as_ref().map_or(
            if self.state == EmulationState::Stopped {
                0.0
            } else {
                1.0
            },
            |session| session.engine().load_progress(),
        );
        if let Some(mixer) = &mut self.mixer {
            // REQ-AUD-010 and REQ-AUD-020: the console is audible only in Running, and the menu
            // music is in its active phase in every other state.
            mixer.set_emulation_audible(self.state == EmulationState::Running);
            mixer.set_volume(self.settings.effective_volume());
            // Owner (2026-11-17): no music in the interface (see `application.rs`).
            mixer.set_menu_music_enabled(false);
        }
        self.publish_audio_state();
    }

    /// Empties the core's ring and asks the stream to prefill again before it plays: no stale
    /// fragment of the previous moment is replayed (REQ-AUD-010), and the signal is ramped in
    /// rather than cut (Q-153 §4). What a resume, a state load, a rewind, a reset or a change
    /// of the latency needs.
    pub(super) fn resynchronise_audio(&mut self) {
        let Some(control) = self.audio.as_ref().map(|audio| Arc::clone(&audio.control)) else {
            return;
        };
        if let Some(session) = self.session.as_mut().filter(|session| session.has_rom()) {
            session.core_mut().drop_pending_samples();
        }
        control.request_resync();
        self.audio_rate.restart();
    }

    /// Applies `audio.latency_ms`: the target the stream prefills to and the rate controller
    /// aims at. A value the core's ring cannot hold is clamped and the clamp is logged (Q-153
    /// §3).
    fn apply_audio_latency(&mut self) {
        let Some(audio) = self.audio.clone() else {
            return;
        };
        let wanted = self.settings.audio_latency_ms();
        let usable = stream::usable_latency_ms(
            audio.sample_rate,
            stream::core_ring_samples(audio.sample_rate),
            wanted,
        );
        if usable < wanted - 0.5 {
            self.log(&format!(
                "audio latency {wanted:.0} ms is more than the core's ring can hold; using {usable:.0} ms."
            ));
        }
        let before = audio.control.target_frames();
        audio.set_target_ms(usable);
        if audio.control.target_frames() != before {
            self.resynchronise_audio();
        }
    }

    /// Tells the audio thread the gain to play the console at and whether to expect samples
    /// from it (Q-153). The gain is the fade of REQ-AUD-020, which the mixer still owns; the
    /// audio thread follows it per sample.
    fn publish_audio_state(&self) {
        let Some(audio) = &self.audio else {
            return;
        };
        let gain = self.mixer.as_ref().map_or(0.0, AudioMixer::emulation_gain);
        audio.control.set_console_gain(gain);
        // A dry ring is only an under-run while a game is actually producing samples; in every
        // other state it is the silence REQ-AUD-010 asks for.
        let producing = self.state == EmulationState::Running
            && self.session.as_ref().is_some_and(GameSession::has_rom);
        audio.control.set_console_active(producing);
    }

    /// The multiplier of the game speed the console's in-game menu sets.
    #[must_use]
    pub const fn speed_boost(&self) -> f64 {
        self.speed_boost
    }

    /// Half the game speed while `held` (lot KEYS, `RetroArch`'s slow motion key held).
    pub fn set_slow_motion(&mut self, held: bool) {
        if held == self.slow_motion {
            return;
        }
        self.slow_motion = held;
        self.apply_speed();
        self.pacer.reset();
    }

    /// Whether F8 asked for a picture of the game since the last call (lot KEYS).
    pub fn take_screenshot_request(&mut self) -> bool {
        std::mem::take(&mut self.screenshot_requested)
    }

    /// The next (`step` 1) or previous (-1) shader preset of the display mode on screen, no
    /// shader among them (owner request: `RetroArch`'s M and N, the presets only), with its
    /// notification.
    pub(super) fn step_shader(&mut self, step: i32) {
        use crate::ui::{keys, shader_looks, strings};
        use zax_settings::shader_slots::{self, ShaderSlot};
        use zax_settings::values::SettingValue;
        let three_d = !self.showing_two_dimensional();
        let wide = self.scene.margin > 0.0 || self.scene.margin_y > 0.0;
        let slot = ShaderSlot::of(three_d, wide);
        // None first, then the families the pack holds.
        let order: Vec<Option<usize>> = std::iter::once(None)
            .chain(shader_looks::looks().map(|(index, _)| Some(index)))
            .collect();
        let ids = slot.ids();
        let current = (self.settings.get(ids.mode).as_int() == shader_slots::PRESET)
            .then(|| shader_looks::state_of(&self.settings, slot).map(|state| state.look))
            .flatten();
        let at = order.iter().position(|look| *look == current).unwrap_or(0);
        let count = i32::try_from(order.len()).unwrap_or(1);
        let at = i32::try_from(at).unwrap_or(0);
        let next = usize::try_from((at + step).rem_euclid(count)).unwrap_or(0);
        let chosen = order.get(next).copied().flatten();
        self.update_settings(|settings| match chosen {
            Some(look) => {
                settings.set(ids.mode, SettingValue::Enum(shader_slots::PRESET));
                shader_looks::choose_look(settings, slot, look);
            }
            None => {
                settings.set(ids.mode, SettingValue::Enum(shader_slots::OFF));
            }
        });
        let name = chosen.map_or_else(
            || strings::get(keys::SHADER_NONE),
            |look| shader_looks::LOOKS[look].name(),
        );
        let text = strings::format(&strings::get(keys::SHADER_CHOSEN), &[&name]);
        self.notifications.show_normal(&text);
    }

    /// Multiplies the game speed by `boost`, 1 to 10 (Rust-only, owner request): on top of
    /// `emu.game_speed` and fast forward, kept until it is changed again. The clock is reset as
    /// for a change of the speed setting (REQ-LOOP-075).
    pub fn set_speed_boost(&mut self, boost: f64) {
        let boost = boost.clamp(1.0, 10.0);
        if (boost - self.speed_boost).abs() < f64::EPSILON {
            return;
        }
        self.speed_boost = boost;
        self.apply_speed();
        self.pacer.reset();
    }

    fn apply_speed(&mut self) {
        // REQ-LOOP-016: during a burst the factor is 1.5 whatever the setting says, which means
        // a setting above +2 is slowed down by fast forward. That is faithful (DEC-07-Q2).
        // The console's in-game menu multiplies the speed (Rust-only, owner request).
        let factor = if self.fast_forward.is_active() {
            self.fast_forward.factor()
        } else {
            self.settings.speed_factor()
        } * self.speed_boost
            * if self.slow_motion {
                SLOW_MOTION_FACTOR
            } else {
                1.0
            };
        self.pacer.speed = factor;
        let exact_rate = self.settings.get(SettingId::EmuExactRate).as_bool();
        if let Some(session) = &mut self.session {
            self.pacer.nominal_rate = session.frame_rate(exact_rate);
            session.core_mut().set_exact_rate(exact_rate);
            // REQ-AUD-011: the audio follows k by time compression with a proportional pitch
            // change; the core retimes its resampler, it never drops samples for that.
            if session.core_mut().set_speed(factor).is_err() {
                self.log("the core refused the speed factor.");
            }
        }
    }

    // ------------------------------------------------------------------ settings

    /// Applies what changed in the settings since the last call: the effects the host owns, the
    /// mirror into the engine and the scene, and the events for the interface. Effects can
    /// change settings in turn, so it runs until nothing is left.
    pub fn dispatch_setting_changes(&mut self) {
        self.keep_game_options_edits();
        for _ in 0..8 {
            let ids = self.collect_setting_changes();
            if ids.is_empty() {
                return;
            }
            for id in ids {
                self.on_setting_changed(id);
            }
        }
    }

    fn collect_setting_changes(&mut self) -> Vec<SettingId> {
        let mut ids = Vec::new();
        if let Some(session) = self.session.as_mut() {
            // The runtime drains the model's changes, mirrors them into the engine and
            // reports them back.
            for event in session.sync_settings(&mut self.settings, &mut self.scene) {
                match event {
                    SessionEvent::SettingChanged(id) => ids.push(id),
                    SessionEvent::SaveSettingsRequested => self.save_settings_file(),
                    SessionEvent::ReloadSettingsRequested => self.reload_settings_file(),
                }
            }
        }
        ids.extend(self.settings.drain_changes().map(|change| change.id));
        ids
    }

    fn save_settings_file(&mut self) {
        if let Some(store) = &mut self.settings_store {
            store.save(&self.settings);
        }
    }

    fn reload_settings_file(&mut self) {
        let now = (self.now)();
        if let Some(store) = &mut self.settings_store {
            store.load(&mut self.settings, now);
        }
    }

    fn on_setting_changed(&mut self, id: SettingId) {
        if let Some(store) = &mut self.settings_store {
            store.on_setting_changed(&self.settings, id);
        }
        match id {
            SettingId::EmuGameSpeed => {
                self.apply_speed();

                // AMD-052 REQ-LOOP-075: a change of the speed setting — the options window, a
                // script, a libretro core option or the ±1 shortcuts — resets the cadence
                // clock, so the frames the old period had made late are abandoned rather than
                // run in a burst at the new one. The fast-forward cycle of REQ-LOOP-016 goes
                // through `apply_speed` without coming here, which is exactly what the
                // requirement asks for: its bursts expire and re-arm about six times a second.
                self.pacer.reset();
            }
            // Lot REWRITE-UI: both switch at the next frame, the machine's state being the same
            // either way (the fast core's savestates cross both ways; Fidélité+ finishes its
            // pending edges on its own loop when it is turned off).
            SettingId::EmuFastCore => {
                let on = self.settings.get(id).as_bool();
                if let Some(session) = self.session.as_mut().filter(|session| session.has_rom()) {
                    session.core_mut().set_fast_core(on);
                }
            }
            // Lot MXM-FAST: the board's paths switch at once, its state being the same either way.
            SettingId::EmuMxmFast => {
                let on = self.settings.get(id).as_bool();
                if let Some(session) = self.session.as_mut() {
                    session.core_mut().set_mxm_fast(on);
                }
            }
            SettingId::EmuFidelityPlus => {
                let on = self.settings.get(id).as_bool();
                if let Some(session) = self.session.as_mut().filter(|session| session.has_rom()) {
                    session.core_mut().set_fidelity_plus(on);
                }
            }
            SettingId::EmuLuaSmoothGc => {
                let smooth = self.settings.get(id).as_bool();
                if let Some(session) = &self.session {
                    session.set_smooth_gc(smooth);
                }
            }
            SettingId::EmuTvMode => {
                // REQ-LOOP-017: a region change is applied at once, to the core and to the
                // cadence, even in the middle of a game.
                if let Some(session) = self.session.as_mut().filter(|session| session.has_rom()) {
                    session.core_mut().set_region(self.settings.region());
                }
                self.apply_speed();
            }
            // The widescreen hack switched while its game plays (see `hack_switch`).
            SettingId::VideoWidescreen
            | SettingId::VideoWidescreenAdvanced
            | SettingId::EmuBuiltinPatches => self.follow_patch_switch(),
            SettingId::AchievementsEnabled
            | SettingId::AchievementsEncore
            | SettingId::AchievementsUnofficial => self.apply_achievement_settings(),
            SettingId::AudioVolume | SettingId::AudioMute | SettingId::AudioBgMusic => {
                self.publish_state();
            }
            SettingId::AudioLatencyMs => self.apply_audio_latency(),
            // Lot FIDELITY step 3: the profile changes the sound at once, game running or not.
            SettingId::AudioConsoleProfile => {
                let profile = self.console_audio_profile();
                if let Some(session) = self.session.as_mut().filter(|session| session.has_rom()) {
                    session.core_mut().set_console_audio_profile(profile);
                }
            }
            // AUDIO-2: the choice of output takes effect when the device is (re)opened, and only
            // the application can reopen an SDL device, so the change is recorded here and
            // drained by the loop ([`Self::take_audio_reopen`]).
            SettingId::AudioClassicOutput => {
                if self.settings.classic_audio_output() != self.classic_audio {
                    self.audio_reopen = true;
                }
            }
            SettingId::UiLanguage => {
                // AMD-035 §1: the change applies immediately. Everything the interface draws
                // reads the table through the language, and the models that cache their labels
                // watch its generation counter.
                self.events
                    .push(HostEvent::LanguageChanged(self.settings.language()));
            }
            SettingId::VideoSkipFrame => {
                self.scene.settings.skip_render = self.settings.skip_frame();
            }
            SettingId::VideoFrameRate => {
                self.scene
                    .settings
                    .set_target_frame_rate(self.settings.frame_rate());
            }
            SettingId::VideoVSync => self.scene.settings.set_vsync(self.settings.vsync()),
            SettingId::VideoAntiAlias => {
                // AMD-032 §2: the setting takes effect on the next rendered frame, the renderer
                // reallocating its multisampled target by itself. No restart. AMD-060 §2 adds the
                // fourth level, whose targets the renderer allocates and releases the same way —
                // which is why the **level** goes to the scene and not only the sample count.
                self.scene
                    .settings
                    .set_anti_alias(self.settings.anti_alias());
            }
            _ => {}
        }
        // The fov, shadows, skybox, local camera and light follow the model into the scene
        // (REQ-SCN-009), whoever changed them.
        scene_script_bridge::apply_setting(id, &self.settings, &mut self.scene);
        if matches!(
            id,
            SettingId::SceneSkybox
                | SettingId::SceneCustomBgColor
                | SettingId::SceneSkybox2d
                | SettingId::SceneCustomBgColor2d
        ) {
            self.background_dirty = true;
        }
        self.events.push(HostEvent::SettingChanged(id));
    }

    // ------------------------------------------------------------------ Zapper and hotkeys

    /// The profile's Zapper offset the aim takes: none in 2D, whose sprites are not raised (a
    /// profile moves the offset onto its raised sprites, Duck Hunt's onto its ducks; owner's
    /// Duck Hunt in 2D, 2026-12-19, shot 20 to 30 pixels off the duck under the sight).
    fn aimed_zapper_offset(&self, session: &crate::game_session::GameSession) -> zax_render::numerics::Vector3 {
        if self.scene.two_dimensional_mode {
            zax_render::numerics::Vector3::ZERO
        } else {
            session.zapper_offset().into()
        }
    }

    /// The NES pixel of the game in play under `pointer`, in a view of `size`, through the camera
    /// and the curvature, as a Zapper aims (the Oeka Kids tablet's pen). None outside a game or
    /// off the picture's plane.
    #[must_use]
    pub fn pixel_under(&self, pointer: [f32; 2], size: [f32; 2]) -> Option<zax_nes::ZapperPosition> {
        let session = self.session.as_ref()?;
        let aspect = if size[1] > 0.0 {
            size[0] / size[1]
        } else {
            1.0
        };
        let scene = &self.scene;
        // The view the frame is drawn with: the head-on 2D picture's in 2D, the framed camera's.
        let view = scene.frame_view(scene.projection_aspect(aspect));
        zax_render::zapper::try_aim_bent(
            &view,
            pointer,
            size,
            self.aimed_zapper_offset(session),
            self.scene_scale,
            scene.effective_bend(),
        )
    }

    /// Where the NES pixel `pixel` (fractions allowed) of the game in play is shown in a view
    /// of `size`, through the camera and the curvature, as the sight of a Zapper is placed:
    /// what frames the game picture on the aim test screen (lot CONTROLLER). None outside a
    /// game, or for a point behind the camera.
    #[must_use]
    pub fn picture_point(&self, size: [f32; 2], pixel: [f32; 2]) -> Option<[f32; 2]> {
        let session = self.session.as_ref()?;
        let aspect = if size[1] > 0.0 {
            size[0] / size[1]
        } else {
            1.0
        };
        let scene = &self.scene;
        // The view the frame is drawn with: the head-on 2D picture's in 2D, the framed camera's.
        let view = scene.frame_view(scene.projection_aspect(aspect));
        crate::input::zapper::pointer_of_pixel(
            &view,
            size,
            pixel,
            self.aimed_zapper_offset(session),
            self.scene_scale,
            self.scene.effective_bend(),
        )
    }

    fn update_zapper(&mut self, snapshot: &InputSnapshot) {
        self.zapper_sights = [None, None];
        if !self.zapper_active() {
            // In pause, or with no Zapper port, moving the mouse changes nothing of what the
            // core sees (REQ-INP-061).
            return;
        }
        let size = snapshot.pointer_size;
        let aspect = if size[1] > 0.0 {
            size[0] / size[1]
        } else {
            1.0
        };
        let view = {
            let scene = &self.scene;
            // As the renderer draws the frame (`Scene::frame_view`): the head-on 2D picture's
            // in 2D, the 3D camera's framed as the profile asks; the bare camera aimed beside
            // the sight of a profiled game shown in 2D (owner's Duck Hunt, 2026-12-19).
            scene.frame_view(scene.projection_aspect(aspect))
        };
        let offset = self
            .session
            .as_ref()
            .map_or(zax_render::numerics::Vector3::ZERO, |session| {
                self.aimed_zapper_offset(session)
            });
        let scene_scale = self.scene_scale;
        // AMD-043 REQ-INP-124, with the exception AMD-046 REQ-SCN-074 adds: a flat 2D mode aims
        // as at curvature 0. One read of a field the renderer already keeps.
        let bend = self.scene.effective_bend();
        self.zapper_sight_size = size;
        for (port, plugged) in self.zapper_ports().into_iter().enumerate() {
            if !plugged {
                continue;
            }
            // Lot CONTROLLER: each port's Zapper aims as it is set; a port whose aim was not
            // read is the pointer's, its right button the trigger, as before.
            let aim = snapshot.zapper_aims[port].unwrap_or(ZapperAim {
                target: AimTarget::Pointer(snapshot.pointer),
                trigger: snapshot.right_button,
                offscreen: false,
                sight: false,
            });
            // A sight a stick moves over the picture is held where its pixel is drawn on the
            // flat plane, and aims from there as the pointer does: a profile that moves its offset
            // (Duck Hunt sways its ducks) would carry a sight drawn through it along (owner's
            // Duck Hunt in 3D, 2026-12-19: the sight moved by itself).
            let target = match aim.target {
                AimTarget::Pixel(position) if offset != zax_render::numerics::Vector3::ZERO => {
                    #[allow(clippy::cast_precision_loss)] // 0 to 255
                    let centre = [position.x as f32 + 0.5, position.y as f32 + 0.5];
                    crate::input::zapper::pointer_of_pixel(
                        &view,
                        size,
                        centre,
                        zax_render::numerics::Vector3::ZERO,
                        scene_scale,
                        bend,
                    )
                    .map_or(aim.target, AimTarget::Pointer)
                }
                target => target,
            };
            match target {
                AimTarget::Pointer(pointer) => {
                    self.zappers[port].update(
                        true,
                        &ZapperInput {
                            view: &view,
                            pointer,
                            size,
                            right_button: aim.trigger,
                            offscreen: aim.offscreen,
                            offset,
                            scene_scale,
                            bend,
                        },
                    );
                    if aim.sight {
                        self.zapper_sights[port] = Some(pointer);
                    }
                }
                AimTarget::Pixel(position) => {
                    // Straight to the NES pixel, no camera; the sight goes where that pixel is
                    // shown (its centre), through the camera and the curvature.
                    self.zappers[port].aim_at(true, position, aim.trigger, aim.offscreen);
                    if aim.sight {
                        #[allow(clippy::cast_precision_loss)] // 0 to 255
                        let centre = [position.x as f32 + 0.5, position.y as f32 + 0.5];
                        self.zapper_sights[port] = crate::input::zapper::pointer_of_pixel(
                            &view,
                            size,
                            centre,
                            offset,
                            scene_scale,
                            bend,
                        );
                    }
                }
            }
        }
    }

    #[allow(clippy::cast_possible_truncation)] // the C# `(float)realSeconds`
    fn read_hotkeys(&mut self, snapshot: &InputSnapshot, real_seconds: f64) {
        let events = self.hotkeys.update(
            snapshot.player_one,
            snapshot.player_two,
            real_seconds as f32,
        );
        if events.contains(HotkeyEvents::MENU_LONG) && !self.loading {
            // REQ-INP-101 and REQ-UI-005: a long press resets the view without changing the
            // pause state, and is inactive while the loading indicator is up.
            self.enqueue(Command::ResetView, CommandArgs::default());
        }
        if events.contains(HotkeyEvents::MENU_SHORT) && !self.loading {
            // REQ-INP-101 and REQ-UI-004 case 1: a Menu press made during a load is ignored,
            // not deferred. REQ-LOOP-007 defers the commands that are already in the queue,
            // which is right; the point here is that this one is never issued at all, so the
            // game does not pause the instant the load ends.
            //
            // Cases 2 and 3: a modal window takes the press before the emulation does. What it
            // does with it belongs to the frontend: the browser closes as with "Cancel", a
            // confirmation dialog swallows it (REQ-UI-110).
            let command = if self.modal_window_open() {
                Command::CancelModal
            } else {
                Command::PauseResume
            };
            self.enqueue(command, CommandArgs::default());
        }
        for (flag, command) in [
            (HotkeyEvents::ROLLBACK, Command::Rollback),
            (HotkeyEvents::FAST_FORWARD, Command::FastForward),
            (HotkeyEvents::QUICK_SAVE, Command::QuickSave),
            (HotkeyEvents::QUICK_LOAD, Command::QuickLoad),
            (HotkeyEvents::SOFT_RESET, Command::SoftReset),
            (HotkeyEvents::COIN_1, Command::InsertCoin1),
            (HotkeyEvents::COIN_2, Command::InsertCoin2),
            (HotkeyEvents::SERVICE, Command::VsService),
        ] {
            if events.contains(flag) {
                // Fast forward carries how many times it was pressed in a row (Rust-only).
                let args = if command == Command::FastForward {
                    CommandArgs::of_number(i32::from(self.hotkeys.fast_forward_presses()))
                } else {
                    CommandArgs::default()
                };
                self.enqueue(command, args);
            }
        }
    }

    // ------------------------------------------------------------------ housekeeping

    /// Keeps the core's ring at the configured latency (Q-153 §3, REQ-AUD-005). The error is
    /// what the **audio thread** measured of the ring, in milliseconds, averaged over about a
    /// second — not what the main thread sees just after producing a frame — and the correction
    /// is the dead band, capped proportional and slowly accumulating law of
    /// [`crate::audio::rate_control`].
    ///
    /// The classic output of AUDIO-2 has its own, simpler law, in
    /// [`Self::correct_audio_drift_classic`]: the one branch the choice of output costs on the
    /// main thread, the other being the pump of the loop.
    fn correct_audio_drift(&mut self, real_seconds: f64) {
        if self.classic_audio {
            self.correct_audio_drift_classic();
            return;
        }
        let Some(audio) = self.audio.clone() else {
            return;
        };
        let cap = zax_core_api::MAX_RATIO_ADJUSTMENT;
        // REQ-AUD-011: at any speed other than 100 % the core is retiming its own resampler, so
        // there is nothing to correct; and a recorded movie must not depend on the drift of
        // this machine's sound card.
        let steady = self.state == EmulationState::Running
            && !self.fast_forward.is_active()
            && (self.settings.speed_factor() - 1.0).abs() < 1e-9
            && self.movie_mode() != Some(zax_nes::movie::MovieMode::Recording);
        let correction = if steady {
            let error = f64::from(audio.measured_ms() - audio.target_ms());
            self.audio_rate
                .step(error, real_seconds, audio.control.playing(), cap)
        } else {
            self.audio_rate.idle(real_seconds)
        };
        // The window the overlay and the per-second log report on (Q-153 §6).
        if self.audio_rate.window_closed(real_seconds) {
            audio.control.close_window();
        }
        if let Some(session) = self.session.as_mut().filter(|session| session.has_rom()) {
            if session
                .core_mut()
                .set_audio_ratio_adjustment(correction.adjustment)
                .is_err()
            {
                self.log("the core refused the audio ratio adjustment.");
            }
        }
        if correction.resynchronise {
            self.log(&format!(
                "audio: the latency drifted to {:.0} ms against {:.0} ms; resynchronising.",
                audio.measured_ms(),
                audio.target_ms()
            ));
            self.resynchronise_audio();
        }
    }

    /// `v0.4.2`'s drift correction, for the classic output of AUDIO-2 only: proportional, with
    /// no integral term, on what the **main thread** sees of the core's ring just after
    /// producing a frame, against a target of two blocks.
    ///
    /// Finding 2 of Q-153 is right about it — with no accumulating term a steady clock offset
    /// leaves a steady error, so the latency settles below its target and the deficit is paid in
    /// the blocks of zeros of finding 1 — and that is the behaviour this output is here to
    /// reproduce. It is restored unchanged rather than improved.
    fn correct_audio_drift_classic(&mut self) {
        const TARGET: usize = 2 * crate::audio::audio_mixer::BLOCK;
        if self.state != EmulationState::Running {
            return;
        }
        let Some(session) = self.session.as_mut().filter(|session| session.has_rom()) else {
            return;
        };
        let available = session.core().audio_available();
        #[allow(clippy::cast_precision_loss)] // sample counts are far below 2^52
        let error = (available as f64 - TARGET as f64) / TARGET as f64;
        // A proportional correction that saturates at the cap: a full buffer slows the
        // production down, an empty one speeds it up.
        let cap = zax_core_api::MAX_RATIO_ADJUSTMENT;
        let adjustment = (-error * 0.002).clamp(-cap, cap);
        if session
            .core_mut()
            .set_audio_ratio_adjustment(adjustment)
            .is_err()
        {
            self.log("the core refused the audio ratio adjustment.");
        }
    }

    /// Keeps the tiles the session resolved while it ran (AMD-062 REQ-PROF-080): the catalogue
    /// takes them, so a relaunch of the same game starts from them, and the cache file of
    /// REQ-PROF-082 is written so the next run does too. Nothing happens for a 3dn profile.
    fn keep_resolved_tiles(&mut self, session: &GameSession) {
        let Some(tiles) = session.engine().hash_tiles() else {
            return;
        };
        let Some(game) = self.current_game.as_ref().map(|game| game.id.clone()) else {
            return;
        };

        let entries: Vec<(String, RawTile)> = tiles
            .resolver()
            .entries()
            .into_iter()
            .map(|(key, raw)| (key.to_owned(), *raw))
            .collect();
        if let Some(cache) = self.games.absorb_hash_tiles(&game, &entries) {
            // A cache that could not be written costs nothing: the tiles are found again.
            let _written = self.tile_cache.write(&self.paths, &game, &cache);
        }
    }

    fn advance_battery(&mut self, real_seconds: f64) {
        let Some(session) = self.session.as_mut().filter(|session| session.has_rom()) else {
            return;
        };
        // REQ-PERS-060: written at most every 30 s, and only when the content changed.
        let core = session.core();
        self.battery
            .advance(&self.paths, real_seconds, &core.battery_ram());
        self.flash
            .advance_with(&self.paths, real_seconds, || core.export_flash_save());
        self.advance_turbo_file(real_seconds);
        self.advance_fns_link();
    }

    /// The Turbo File of a game made for one: plugged with its file's content when the game
    /// starts, written as the cartridge RAM is.
    fn advance_turbo_file(&mut self, real_seconds: f64) {
        if self.expects_battle_box() {
            if let Some(ports) = self
                .session
                .as_mut()
                .and_then(|session| session.core_mut().input_ports_mut())
            {
                if ports.battle_box().is_none() {
                    let saved = self.battle_box_saved.take().unwrap_or_default();
                    ports.set_battle_box(Some(&saved));
                }
                let content = ports.battle_box().unwrap_or_default();
                self.battle_box.advance(&self.paths, real_seconds, &content);
            }
        }
        if !self.expects_turbo_file() {
            return;
        }
        let Some(session) = self.session.as_mut() else {
            return;
        };
        let Some(ports) = session.core_mut().input_ports_mut() else {
            return;
        };
        if ports.turbo_file().is_none() {
            let saved = self.turbo_file_saved.take().unwrap_or_default();
            ports.set_turbo_file(Some(&saved));
        }
        let content = ports.turbo_file().map(<[u8]>::to_vec).unwrap_or_default();
        self.turbo_file.advance(&self.paths, real_seconds, &content);
    }

    /// Stops the game being played: the cartridge RAM is written (REQ-PERS-060), the `End`
    /// hooks run and the scene is emptied. With `clear_current_game` the game is forgotten and
    /// the state goes to Stopped; with `dispose_session` the session is dropped.
    fn stop_current_game(&mut self, clear_current_game: bool, dispose_session: bool) {
        self.finish_movie();
        // A tape being recorded is kept.
        if let Err(error) = self.stop_tape() {
            self.show_notification(&error, true);
        }
        // The disk in a computer's drive keeps what the machine wrote to it.
        if let Err(error) = self.eject_floppy() {
            self.show_notification(&error, true);
        }
        if let Some(mut session) = self.session.take() {
            {
                let core = session.core();
                self.battery.flush(&self.paths, &core.battery_ram());
                self.flash.flush(&self.paths, &core.export_flash_save());
                if let Some(content) = core.input_ports().and_then(|ports| ports.turbo_file()) {
                    let content = content.to_vec();
                    self.turbo_file.flush(&self.paths, &content);
                }
                if let Some(content) = core
                    .input_ports()
                    .and_then(zax_nes::input::InputPorts::battle_box)
                {
                    self.battle_box.flush(&self.paths, &content);
                }
            }
            // AMD-062 REQ-PROF-082: what the game resolved is kept for the next launch, and the
            // catalogue keeps it for a relaunch of the same game (REQ-PROF-080).
            self.keep_resolved_tiles(&session);
            session.end(&mut self.settings, &mut self.scene);
            session.engine_mut().clear_frames();
            if dispose_session {
                session.dispose(&mut self.settings, &mut self.scene);
                self.battery.detach();
                self.flash.detach();
                if let Some(audio) = &self.audio {
                    audio.set_console(None);
                }
                // The classic output's source holds the same ring (AUDIO-2); the core it reads
                // is going away.
                if let Some(mixer) = self.mixer.as_mut() {
                    mixer.set_emulation_source(None);
                }
            } else {
                self.session = Some(session);
            }
        }
        if clear_current_game {
            self.achievements.stop_game();
            self.current_game = None;
            self.game_options_rom = None;
            // No game: no slots shown (owner request).
            self.slots = SaveSlotIndex::new();
            self.pause_thumbnail = None;
            self.rollback.clear();
            self.frame_steps.clear();
            self.fast_forward.clear();
            // REQ-PERS-012: the speed setting goes back to 0 at the end of a game.
            self.settings.end_of_game();
            // REQ-SCN-013: the end of a game is a view-reset trigger, and it must in addition
            // go back to TPV and put the smoothing time back to 0.4 s. `end_game` does all
            // three.
            self.scene.camera.end_game();
            self.set_state(EmulationState::Stopped);
            self.dispatch_setting_changes();
        }
    }
}
