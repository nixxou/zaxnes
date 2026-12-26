//! One game being played: the core, the conversion engine, the Lua runtime and the bridges
//! between them (SPEC-07 §3.1, SPEC-05 REQ-LUA-015).
//!
//! # Ownership
//!
//! The settings model belongs to the host. The Lua runtime keeps a model of its own inside
//! `Setting`, so the session lends the host's model to the runtime for the length of each call
//! that can run a script (`lend`), by exchanging it with a placeholder, and gives it back
//! afterwards.
//!
//! The session owns the core and the script inputs; the host owns the scene and passes it to
//! every call that can run a script. The runtime keeps none of them: each call into the
//! conversion engine that can reach a hook borrows them for its length (`scripted`), through
//! `zax_scripting::lend_context`, so the compiler rules out a conflicting access.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};

use zax_core_api::{ControllerPortType, FrameBatch, RomLoadResult, TileRecord};
use zax_engine3d::draw_list::FrameDrawList;
use zax_engine3d::engine::ConversionEngine;
use zax_engine3d::error::EngineError;
use zax_engine3d::palette::Rgb24;
use zax_engine3d::settings::RenderAlgorithm;
use zax_engine3d::stereo::StereoTracker;
use zax_engine3d::vectors::Vec3;
use zax_nes::movie::{Movie, MovieRun};
use zax_nes::{NesBus, NesCore, ZapperPosition};
use zax_profiles::hash::tiles::TileResolver;

use crate::emulation::engine_handle::EngineHandle;
use zax_core_api::EngineKind;
use zax_profiles::profile::GameProfile;
use zax_profiles::setting_application;
use zax_render::scene::SceneState;
use zax_scripting::{
    lend_context, persistent, LuaScriptError, ProfileScriptRuntime, ScriptContext,
    ScriptEnvironment, ScriptInput, ScriptLight, ScriptLog, ScriptMemory, ScriptProfileInfo,
    ScriptSettings,
};
use zax_settings::catalogue::{Port, SettingId};
use zax_settings::model::SettingsModel;

use crate::core_worker::CoreWorker;
use crate::frame_profiler::{Stage, StageClock, Thread};
use crate::input::input_action::InputAction;
use crate::input::routing;
use crate::scene_script_bridge::{self, SceneBackdropBridge, SceneCameraBridge};

/// Why a session could not be created.
#[derive(Debug, thiserror::Error)]
pub enum SessionError {
    /// The Lua runtime could not be created.
    #[error(transparent)]
    Script(#[from] LuaScriptError),
    /// The profile cannot be loaded by the engine.
    #[error(transparent)]
    Engine(#[from] EngineError),
}

/// What a session reports to the host after the scripts ran.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionEvent {
    /// A setting changed, whoever changed it.
    SettingChanged(SettingId),
    /// `Setting:Save()`: write the settings file (REQ-PERS-015).
    SaveSettingsRequested,
    /// `Setting:Load()`: read the settings file again (REQ-PERS-015).
    ReloadSettingsRequested,
}

/// Tells the session an event happened. A closed channel means the session is being dropped, so
/// nobody is left to tell.
fn notify(sender: &Sender<SessionEvent>, event: SessionEvent) {
    if sender.send(event).is_err() {
        // The session, and with it the runtime that calls this, is going away.
    }
}

/// What the scripts read of the inputs and write of the Zapper aim.
#[derive(Debug, Default)]
struct ScriptInputState {
    players: [i32; 2],
    zapper_offset: Vec3,
    /// Lot CONTROLLER: the device each port holds whatever the scripts ask, when something
    /// stronger than the profile chose it (the player, the cabinet, the game database).
    port_locks: [Option<ControllerPortType>; 2],
    /// Lot CONTROLLER: what the profile's scripts last asked of the two ports
    /// (`Setting:SetInputType`), none while they asked nothing.
    script_ports: Option<[ControllerPortType; 2]>,
}

impl ScriptInputState {
    /// The device each port holds: its lock, else what the scripts asked, else a controller.
    fn ports(&self) -> [ControllerPortType; 2] {
        let asked = self.script_ports.unwrap_or_default();
        [0, 1].map(|port| self.port_locks[port].unwrap_or(asked[port]))
    }
}

/// The device a script names by `kind` in `Setting:SetInputType`: 1 a Zapper, else a controller.
fn script_port_type(kind: i32) -> ControllerPortType {
    if kind.clamp(0, 1) == 1 {
        ControllerPortType::Zapper
    } else {
        ControllerPortType::Controller
    }
}

/// The machine as scripts see it, borrowed for one call into the engine: the players' action
/// masks, the ports and the CPU address space of the core, and the Zapper aim offset.
struct CoreMachine<'a> {
    core: &'a mut EngineHandle,
    input: &'a mut ScriptInputState,
    /// The console RAM of the frame being converted while the core runs the next one
    /// (emulation ahead); `None` reads the core itself.
    snapshot: Option<&'a MemorySnapshot>,
}

/// The console RAM as it stood at the end of a captured frame, which the scripts' `ReadMem`
/// reads while the core is away running the next frame: the same bytes a read of the core would
/// have given right after that frame.
struct MemorySnapshot {
    ram: [u8; NesBus::RAM_SIZE],
    /// Whether a read asked for something the copy does not hold (cartridge space).
    missed: AtomicBool,
}

impl Default for MemorySnapshot {
    fn default() -> Self {
        Self {
            ram: [0; NesBus::RAM_SIZE],
            missed: AtomicBool::new(false),
        }
    }
}

impl MemorySnapshot {
    /// What `NesCore::read_memory` would read: the RAM and its mirrors, 0 for $2000-$401F
    /// (REQ-CORE-081); the cartridge space is not held, which `missed` records.
    fn read(&self, address: u16) -> u8 {
        if address < 0x2000 {
            return self.ram[usize::from(address) & (NesBus::RAM_SIZE - 1)];
        }
        if address < 0x4020 {
            return 0;
        }
        self.missed.store(true, Ordering::Relaxed);
        0
    }
}

impl ScriptInput for CoreMachine<'_> {
    fn player_state(&self, index: usize) -> i32 {
        self.input.players.get(index).copied().unwrap_or(0)
    }

    fn global_state(&self) -> i32 {
        let [one, two] = self.input.players;
        one | two
    }

    fn port_byte(&self, port: usize) -> i32 {
        if port < 2 {
            i32::from(self.core.port_byte(port))
        } else {
            0
        }
    }

    fn port_type(&self, port: usize) -> i32 {
        self.core.port_type(port).map_or(0, |kind| kind as i32)
    }

    /// `Setting:SetInputType`: the profile asks for its devices. Lot CONTROLLER: a port
    /// something stronger chose (the player, the cabinet, the game database) keeps its device;
    /// what the profile asked is remembered either way.
    fn set_port_types(&mut self, first: i32, second: i32) {
        self.input.script_ports = Some([first, second].map(script_port_type));
        for (port, kind) in self.input.ports().into_iter().enumerate() {
            if self.core.set_port_type(port, kind).is_err() {
                // Both ports exist, so this cannot happen; the type is simply not changed.
            }
        }
    }

    fn zapper_offset(&self) -> Vec3 {
        self.input.zapper_offset
    }

    fn set_zapper_offset(&mut self, offset: Vec3) {
        self.input.zapper_offset = offset;
    }
}

impl ScriptMemory for CoreMachine<'_> {
    fn read(&self, address: u16) -> u8 {
        match self.snapshot {
            Some(snapshot) => snapshot.read(address),
            None => self.core.read_memory(address),
        }
    }

    fn write(&mut self, address: u16, value: u8) {
        self.core.write_memory(address, value);
    }
}

/// Runs `operation` with the scene, the core and the script inputs lent to the script API.
fn with_context<R>(
    scene: &mut SceneState,
    core: &mut EngineHandle,
    input: &mut ScriptInputState,
    snapshot: Option<&MemorySnapshot>,
    operation: impl FnOnce(&mut ScriptContext<'_>) -> R,
) -> R {
    let mut camera = SceneCameraBridge(&mut scene.camera);
    let mut backdrop = SceneBackdropBridge(&mut scene.backdrop);
    let mut machine = CoreMachine {
        core,
        input,
        snapshot,
    };
    operation(&mut ScriptContext {
        camera: &mut camera,
        backdrop: &mut backdrop,
        machine: &mut machine,
    })
}

/// What `GameSession::create` needs to know besides the profile.
pub struct SessionRequest<'a> {
    /// The profile to play.
    pub profile: &'a GameProfile,
    /// The title to show when the profile has none.
    pub title: &'a str,
    /// The scene the camera and backdrop bridges drive.
    pub scene: &'a mut SceneState,
    /// Where `print` and the script errors go.
    pub log: Box<dyn ScriptLog>,
    /// Whether the profile's settings are applied to the model: true for a different game
    /// (REQ-PERS-005), false when the same game is relaunched (REQ-PERS-006).
    pub different_game: bool,
    /// Whether the game is played flat; `None` means "when the profile has no pattern".
    pub two_dimensional_mode: Option<bool>,
    /// Whether this run shows the gamepad-only interface (RO-2 part 4): a Lua write of
    /// `Setting.Msaa` leaves the anti-aliasing alone there.
    pub console_interface: bool,
    /// Which manifest strings of a "3dh" profile have their sixteen bytes, or none for a 3dn
    /// profile (AMD-062 REQ-PROF-080). The cache of REQ-PROF-082 and the walk through the ROM of
    /// REQ-PROF-078 happen before the session is made, so that the patterns are built from what
    /// the ROM gave; what is still waiting is looked for in each displayed frame and in the
    /// cartridge's CHR-RAM.
    pub tiles: Option<TileResolver>,
    /// The engine this game plays on (lot FCEUX-23 step 5, `emu.engine`). It is chosen **here**,
    /// when the session is made, because changing engines means a new machine: the host decides
    /// to rebuild the session when the choice changed, and the setting's effect is
    /// `NextRomLoad`.
    pub engine: EngineKind,
}

/// The inputs of one emulated frame.
#[derive(Debug, Clone, Copy)]
pub struct SessionFrame {
    /// The first player's actions.
    pub player_one: InputAction,
    /// The second player's actions.
    pub player_two: InputAction,
    /// The Zapper byte of each port (read only on a port that holds a Zapper).
    pub zapper_bytes: [u8; 2],
    /// Where the Zapper of each port aims.
    pub zapper_positions: [ZapperPosition; 2],
}

/// What [`GameSession::capture_batch`] keeps of a frame's batch besides its records: palettes
/// (the PPU's and a margin decoder's own), edge masks, widescreen margin and visible rows.
type CapturedBatch = (Palettes, i32, i32, (i32, zax_core_api::VisibleRows, i32));

/// The experimental smooth scrolling of a frame, kept with its 3D conversion: the shift and the
/// motion of [`NesCore::picture_shift`] and [`NesCore::picture_motion`], and the sprites that
/// move with the camera ([`NesCore::steady_sprites`]).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SmoothFrame {
    /// See [`NesCore::picture_shift`].
    pub shift: Option<(f32, i32, i32)>,
    /// See [`NesCore::picture_motion`].
    pub motion: Option<f32>,
    /// See [`NesCore::steady_sprites`].
    pub steady: Vec<i32>,
}

/// A frame's PPU palette and the margin decoder's own background palette, if any.
type Palettes = ([u8; 32], Option<[u8; 16]>);

/// Lot FDS: a disk change in the Famicom Disk System's drive, as a player makes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiskChange {
    /// The other side of the disk in the drive.
    SwitchSide,
    /// Side A of the next disk, back to the first after the last.
    NextDisk,
    /// The disk out.
    Eject,
}

/// One game being played.
#[allow(clippy::struct_excessive_bools)] // Independent states of the session.
pub struct GameSession {
    core: EngineHandle,
    engine: ConversionEngine,
    input: ScriptInputState,
    events: Receiver<SessionEvent>,
    title: String,
    frame_counter: i32,
    /// `emu.pause_3d_in_2d` while the 2D picture is shown ([`GameSession::pause_3d`]).
    paused_3d: bool,
    /// The frame being finished is not the one a catch-up will show
    /// ([`GameSession::set_catching_up`]).
    catching_up: bool,
    /// The last frame captured while the 3D was paused, its records in `batch_records`: the
    /// one converted when the 3D comes back.
    skipped_batch: Option<CapturedBatch>,
    /// The smooth scrolling of the frame last captured, and of the one last converted to 3D.
    smooth_captured: SmoothFrame,
    smooth_published: SmoothFrame,
    started: bool,
    aimed: Option<[ZapperPosition; 2]>,
    batch_records: Vec<TileRecord>,
    /// The PPU palette of the frame whose records are in `batch_records` (lot HD-PACK).
    batch_palette: [u8; 32],
    pipeline: FramePipeline,
    /// Lots F3D and SBS: the last fields of the game and the eye each was for, so that a Famicom
    /// 3D System game shows each eye's own picture (`stereo_eye`).
    stereo: StereoTracker,
    /// `video.widescreen_strict_edges`: whether the engine is told where each band of a
    /// widescreen frame stops being drawn, so that a shape cut there stays unfinished.
    strict_wide_edges: bool,
    /// The picture's sides cut for this game (`crate::overscan`): the tiles half or more in them
    /// are left out of the 3D scene.
    overscan: crate::overscan::Overscan,
    /// The movie being recorded or played (see `zax_nes::movie`).
    movie: Option<MovieRun>,
    /// Lot FIDPLUS-B (B3): the scripts' pad of the frame being run in slices, taken at its start
    /// by the input hook (the mask and the player it goes to), so that each slice merges it with
    /// the pad's state of its own time.
    slice_script_pad: (InputAction, i32),
    /// The resets and power cycles of a played `.bk2`, each at the movie frame it comes before,
    /// in order: Zaxnes's movie format has no column for them (`bk2_movies.rs`).
    movie_commands: Vec<(u32, zax_nes::movie::tas::FrameCommand)>,
    /// Run-ahead N, 0 to `NesCore::MAX_RUN_AHEAD` (AMD-041 REQ-LOOP-064, and `Q-181` for the
    /// bound the owner raised to 10): the frames of a real frame the core runs in
    /// advance of it. 0 — what a freshly created session carries — runs the frame of
    /// REQ-LOOP-060 unchanged, so a host that drives the session itself gets no run-ahead unless
    /// it asks for one (AMD-041 §4, the libretro frontend).
    run_ahead: u8,
    /// Q-103: whether a script of this profile names a member that changes the core from a frame
    /// hook, in which case the **effective** run-ahead of this game is 0 whatever the setting
    /// says. Decided once at profile load ([`scripts_change_the_core`]) and read by
    /// [`GameSession::apply_run_ahead_setting`] and by the two interfaces.
    run_ahead_forced_to_zero: bool,
    /// Whether the effective run-ahead is 0: the scripts' guard-rail above, or a movie being
    /// played (its frames are shown as they are, not one ahead computed with the movie's last
    /// word). Recomputed when either changes, so the loop still tests one `bool`.
    run_ahead_held_at_zero: bool,
    /// Lot ROB: the robot in front of the screen, for a game that uses it.
    rob: Option<zax_nes::rob::Rob>,
    /// The set the robot above is played with, and the one the game's image or name asks
    /// for (`crate::rob::set_for`), which is what stands there until the host says.
    rob_set: Option<crate::emulation::game_ports::RobSet>,
    rob_found: Option<crate::emulation::game_ports::RobSet>,
    /// Lot MIC: whether the game reads the Famicom's microphone
    /// (`crate::input::microphone::uses_microphone`), and the seconds left of a breath
    /// asked for in the in-game menu.
    microphone_game: bool,
    breath: f32,
    /// Whether no script names a member that reads or drives the core ([`CORE_MEMBERS`]), so
    /// that the core's frames follow from the inputs alone: a movie's frames may then run without
    /// the scripts (the timeline of a seek). Decided once at profile load.
    core_follows_the_inputs: bool,
}

/// The state of the "emulation on a separate core" setting (Rust-only, handhelds): the next
/// frame is prepared (input hook, input word) during the host's tick and runs on the emulation
/// thread while the main thread draws the frame before it; the next tick takes the core back
/// and finishes the frame (tile capture, conversion, frame hooks) before anything else.
#[derive(Default)]
struct FramePipeline {
    /// Lot FRAME-BLEND: the palette entries of `picture` and the frame before, kept with it.
    kept_entries: KeptEntries,
    worker: Option<CoreWorker>,
    /// An engine without a ROM that stands in `GameSession::core` while the real one is away.
    ///
    /// Always a **Zaxnes** core, whatever engine the game is running: it is only ever a
    /// placeholder for a moved-out field, nothing is ever asked of it, and FCEUX cannot have two
    /// instances in one process (lot FCEUX-23 step 4).
    spare: Option<EngineHandle>,
    /// The input word of the prepared frame that has not started yet.
    prepared: Option<u16>,
    /// Whether the emulation thread holds the core.
    in_flight: bool,
    /// The devices of the real core's ports while it is away: the stand-in has pads on both,
    /// which made a Zapper game read as one without (owner's Retroid, 2026-12-19: the touch
    /// shot one tap in ten, the stick's sight blinked and R2 ran the fast forward).
    ports_away: [ControllerPortType; 2],
    /// The picture of the last finished frame, kept while the core is away.
    picture: Vec<u8>,
    /// Its rows.
    picture_height: usize,
    /// Its colour emphasis, empty without any (lot FIDPLUS-D2b).
    picture_emphasis: Vec<u8>,
    /// Its subcarrier phase ([`NesCore::video_phase`]).
    video_phase: usize,
    /// Its experimental smooth scrolling shift ([`NesCore::picture_shift`]).
    picture_shift: Option<(f32, i32, i32)>,
    /// Its camera motion to the next frame ([`NesCore::picture_motion`]).
    picture_motion: Option<f32>,
    /// Its sprites that move with the camera, moved out of it ([`NesCore::split_steady_sprites`]).
    overlay: Vec<u8>,
    /// Whether the profile's scripts leave the core alone (no input hook, no memory or port
    /// access), so that the next frame may run while the scripts of the last one do
    /// ([`GameSession::launch_ahead`]).
    ahead_allowed: bool,
    /// The palette and edge masks of a frame captured but not converted yet; its tile records
    /// are in `GameSession::batch_records`.
    pending: Option<CapturedBatch>,
    /// The RAM of the captured frame, for the scripts' `ReadMem` while the core is away.
    memory: MemorySnapshot,
}

/// The members of the script API that read or drive the core: a profile whose scripts name
/// none of them cannot tell whether the next frame has already started. `ReadMem` is not one:
/// it reads the RAM copied when the frame came back ([`MemorySnapshot`]).
const CORE_MEMBERS: [&str; 6] = [
    "InputProcess",
    "WriteMem",
    "GetInput",
    "GetInputType",
    "SetInputType",
    "ZapperEnable",
];

/// Whether no script of `profile` names a member of [`CORE_MEMBERS`].
fn scripts_leave_the_core_alone(profile: &GameProfile) -> bool {
    profile.scripts.iter().all(|script| {
        script
            .source
            .as_deref()
            .is_none_or(|source| CORE_MEMBERS.iter().all(|member| !source.contains(member)))
    })
}

/// The members of [`CORE_MEMBERS`] through which a **frame** hook can change the core, so that
/// what it writes would be thrown away by step 5 of REQ-LOOP-065 — the guard-rail Q-103's answer
/// asks for. A documented subset, kept here beside the whole list so the two are read together:
///
/// - `WriteMem` writes the bus (`ctx.machine.write`), which the in-memory state of REQ-CORE-121
///   holds and the restore puts back;
/// - `SetInputType` writes the core's controller ports (`ctx.machine.set_port_types`), also in
///   that state, and its other half — the setting — would persist, leaving the two disagreeing;
/// - `GetInput`, `GetInputType` and `ZapperEnable` only read, so they are not concerned;
/// - `InputProcess` runs at step (a), **before** the real frame, so what it writes is part of the
///   real state, as the answer of Q-103 says itself.
///
/// The Zapper aim a script writes is not concerned either: it lives in `ScriptInputState`, on this
/// side of the core.
// Q-103
const CORE_CHANGING_MEMBERS: [&str; 2] = ["WriteMem", "SetInputType"];

/// Whether a script of `profile` names a member of [`CORE_CHANGING_MEMBERS`] (Q-103). The same
/// kind of text test as [`scripts_leave_the_core_alone`], with the same accepted false positive —
/// the name in a comment counts — because the result stays safe: run-ahead off.
fn scripts_change_the_core(profile: &GameProfile) -> bool {
    profile.scripts.iter().any(|script| {
        script.source.as_deref().is_some_and(|source| {
            CORE_CHANGING_MEMBERS
                .iter()
                .any(|member| source.contains(member))
        })
    })
}

impl GameSession {
    /// Creates the session of a profile: the Lua chunks run first (REQ-LUA-015 step 1), then the
    /// profile's settings reach the model (step 2), then the patterns and their `BuildPattern`
    /// hooks (step 3). `model` is the host's settings model.
    ///
    /// # Errors
    /// The runtime could not be installed, or a pattern of the profile is invalid.
    pub fn create(
        request: SessionRequest<'_>,
        model: &mut SettingsModel,
    ) -> Result<Self, SessionError> {
        let SessionRequest {
            profile,
            title,
            scene,
            log,
            different_game,
            two_dimensional_mode,
            console_interface,
            tiles,
            engine: engine_kind,
        } = request;
        let mut core = EngineHandle::of_kind(engine_kind);
        let mut input = ScriptInputState::default();
        let mut engine = ConversionEngine::new();
        engine.use_geometry();
        engine.two_dimensional_mode = two_dimensional_mode.unwrap_or(
            profile.permanent_patterns.is_empty() && profile.temporary_patterns.is_empty(),
        );
        let (sender, events) = channel();
        let optimized = model.get(SettingId::EmuLuaOptimized).as_bool();
        let experimental = model.get(SettingId::EmuLuaExperimental).as_bool();
        let mut settings = ScriptSettings::new(
            std::mem::replace(model, SettingsModel::new()),
            ScriptLight::Model,
        );
        // RO-2 part 4: read once, when the session is made. The desktop's F1 switches the
        // presentation mid-game, which is not a change of platform and does not change this.
        settings.set_console_interface(console_interface);
        let changes = sender.clone();
        settings.set_on_changed(move |id| notify(&changes, SessionEvent::SettingChanged(id)));
        let saves = sender.clone();
        settings.set_on_save_requested(move || notify(&saves, SessionEvent::SaveSettingsRequested));
        settings
            .set_on_load_requested(move || notify(&sender, SessionEvent::ReloadSettingsRequested));
        // The scene starts from the settings as they stand; the profile's own then reach it
        // through the changes the model reports.
        scene_script_bridge::push_settings(settings.model(), scene);
        let environment = ScriptEnvironment {
            settings,
            log,
            profile: ScriptProfileInfo {
                title: profile.title.clone().unwrap_or_else(|| title.to_owned()),
                maker: profile.author.clone().unwrap_or_default(),
                game_dev: profile.publisher.clone().unwrap_or_default(),
                description: profile.description.clone().unwrap_or_default(),
                id: profile.id.clone().unwrap_or_default(),
                version: profile.version_text.clone().unwrap_or_default(),
            },
            optimized,
            experimental,
            ..ScriptEnvironment::default()
        };
        // REQ-LUA-015 step 1: every chunk runs before anything else, with the scene and the
        // machine at hand.
        let runtime = with_context(scene, &mut core, &mut input, None, |context| {
            ProfileScriptRuntime::create_in(profile, environment, engine.state_mut(), Some(context))
        })?;
        let light = runtime.light_update_s_scripts();
        if !light.is_empty() {
            crate::app_log::line(&format!(
                "Zaxnes: Lua: the UpdateS of {} take(s) the light shape.",
                light.join(", ")
            ));
        }
        engine.set_script_host(Box::new(runtime));
        let mut session = Self {
            core,
            engine,
            input,
            events,
            title: title.to_owned(),
            frame_counter: 0,
            paused_3d: false,
            catching_up: false,
            skipped_batch: None,
            smooth_captured: SmoothFrame::default(),
            smooth_published: SmoothFrame::default(),
            started: false,
            aimed: None,
            batch_records: Vec::new(),
            batch_palette: [0; 32],
            strict_wide_edges: false,
            overscan: crate::overscan::Overscan::default(),
            movie: None,
            slice_script_pad: (InputAction::NONE, 0),
            movie_commands: Vec::new(),
            run_ahead: 0,
            run_ahead_forced_to_zero: false,
            run_ahead_held_at_zero: false,
            rob: None,
            rob_set: None,
            rob_found: None,
            microphone_game: false,
            breath: 0.0,
            core_follows_the_inputs: false,
            pipeline: FramePipeline::default(),
            stereo: StereoTracker::default(),
        };
        session.pipeline.ahead_allowed = scripts_leave_the_core_alone(profile);
        session.core_follows_the_inputs = session.pipeline.ahead_allowed;
        // Q-103: the guard-rail is decided here, once, and nothing of it reaches the frame loop.
        session.run_ahead_forced_to_zero = scripts_change_the_core(profile);
        session.run_ahead_held_at_zero = session.run_ahead_forced_to_zero;
        if session.run_ahead_forced_to_zero {
            crate::app_log::line(
                "Zaxnes: run-ahead: the scripts of this profile change the core from a frame \
                 hook, so the game runs at run-ahead 0 (Q-103); the setting is kept for the next \
                 game.",
            );
        }
        // The runtime holds the model from here until the last line of this function.
        let loaded = session.load_profile(profile, different_game, scene, tiles);
        session.exchange_model(model);
        loaded?;
        Ok(session)
    }

    /// REQ-LUA-015 step 2, REQ-LOOP-021 step 2 and REQ-PERS-005: the profile's P settings land in
    /// the model, which mirrors them into the engine slice and into the scene. This runs after
    /// the chunks, so an assignment made at the main level of a chunk is overwritten, as
    /// REQ-LUA-015 demands. Relaunching the same game skips it, so the scripts' changes survive
    /// (REQ-PERS-006).
    fn load_profile(
        &mut self,
        profile: &GameProfile,
        different_game: bool,
        scene: &mut SceneState,
        tiles: Option<TileResolver>,
    ) -> Result<(), SessionError> {
        let ports = self
            .engine
            .with_script_host::<ProfileScriptRuntime, _>(|runtime, _| {
                if different_game {
                    let values = profile
                        .settings
                        .as_ref()
                        .map(setting_application::to_setting_values)
                        .unwrap_or_default();
                    runtime.settings_mut().model_mut().apply_profile(values);
                }
                // Both ports go back to Gamepad at every load of a different game (REQ-PERS-012,
                // DEC-09-Q6); the input layer stays the authority and takes its types from the model.
                let model = runtime.settings().model();
                [
                    model.get(SettingId::InputPortType(Port::ALL[0])).as_int(),
                    model.get(SettingId::InputPortType(Port::ALL[1])).as_int(),
                ]
            });
        if let Some(ports) = ports {
            // Lot CONTROLLER: the model remembers what the scripts asked of the ports of the
            // game (nothing left of it for a different game); the host's choice for the game
            // comes on top (`set_port_locks`).
            self.input.script_ports = (!different_game && ports != [0, 0])
                .then(|| ports.map(script_port_type));
            self.apply_ports();
        }
        // Step 3: the patterns with their BuildPattern hooks. The settings were applied above,
        // through the model, so the engine must not copy them a second time.
        self.sync_runtime_settings(scene);
        let mut loaded = Ok(());
        let mut tiles = tiles;
        self.scripted(scene, |engine| {
            // AMD-062 REQ-PROF-080: from here on the conversion looks for the tiles that are
            // still waiting, in the frame it converts and in the cartridge's CHR-RAM.
            loaded = engine.load_profile_with_tiles(profile, false, tiles.take());
        });
        loaded?;
        self.sync_runtime_settings(scene);
        Ok(())
    }

    /// Offers the cartridge's CHR-RAM to the resolution of a "3dh" profile's waiting tiles
    /// (AMD-062 REQ-PROF-080, SPEC-02 REQ-CORE-123). The read costs nothing for a 3dn profile,
    /// for a cartridge without CHR-RAM, and once nothing waits any more.
    fn offer_chr_ram(&mut self) {
        let chr_ram = self.core.chr_ram();
        self.engine.offer_chr_ram(chr_ram);
    }

    /// Runs `operation` on the engine with the scene, the core and the script inputs lent to the
    /// script API for its length. The borrows end with the call: the runtime keeps none.
    fn scripted(&mut self, scene: &mut SceneState, operation: impl FnOnce(&mut ConversionEngine)) {
        let Self {
            core,
            input,
            engine,
            pipeline,
            ..
        } = self;
        // While the core is away, the scripts read the RAM copied when their frame came back.
        let snapshot = pipeline.in_flight.then_some(&pipeline.memory);
        with_context(scene, core, input, snapshot, |context| {
            lend_context(engine, |engine| engine, context, operation);
        });
    }

    /// Runs `operation` on the Lua runtime and the conversion state it works on, or returns `None`
    /// when the session has no runtime. The scripts it runs see `scene` and the core. Used by the
    /// acceptance harness to evaluate chunks; the settings model is not lent, so what a chunk
    /// writes to the settings stays in the runtime.
    pub fn with_runtime<R>(
        &mut self,
        scene: &mut SceneState,
        operation: impl FnOnce(
            &mut ProfileScriptRuntime,
            &mut zax_engine3d::engine::ConversionState,
        ) -> R,
    ) -> Option<R> {
        let mut result = None;
        self.scripted(scene, |engine| {
            result = engine.with_script_host::<ProfileScriptRuntime, R>(operation);
        });
        result
    }

    fn sync_runtime_settings(&mut self, scene: &mut SceneState) {
        self.with_runtime(scene, ProfileScriptRuntime::sync_settings);
    }

    fn exchange_model(&mut self, model: &mut SettingsModel) {
        self.engine
            .with_script_host::<ProfileScriptRuntime, _>(|runtime, _| {
                std::mem::swap(runtime.settings_mut().model_mut(), model);
            });
    }

    /// Lends the host's `model` to the Lua runtime for the length of `operation`, then mirrors
    /// what the scripts changed and gives the model back.
    fn lend<R>(
        &mut self,
        model: &mut SettingsModel,
        scene: &mut SceneState,
        operation: impl FnOnce(&mut Self, &mut SceneState) -> R,
    ) -> R {
        self.exchange_model(model);
        let result = operation(self, scene);
        self.sync_runtime_settings(scene);
        self.exchange_model(model);
        result
    }

    /// Whether the core is here, not away running a frame on the emulation thread (where
    /// [`GameSession::core`] is a stand-in).
    #[must_use]
    pub const fn core_is_home(&self) -> bool {
        !self.pipeline.in_flight
    }

    /// The core, for reading.
    #[must_use]
    pub fn core(&self) -> &EngineHandle {
        &self.core
    }

    /// The core, for writing.
    #[must_use]
    pub fn core_mut(&mut self) -> &mut EngineHandle {
        &mut self.core
    }

    /// Sets `video.widescreen_strict_edges` (see the field `strict_wide_edges`).
    pub fn set_strict_wide_edges(&mut self, strict: bool) {
        self.strict_wide_edges = strict;
    }

    /// Sets the picture's sides cut for this game (see the field `overscan`).
    pub fn set_overscan(&mut self, overscan: crate::overscan::Overscan) {
        self.overscan = overscan;
    }

    /// The conversion engine.
    #[must_use]
    pub const fn engine(&self) -> &ConversionEngine {
        &self.engine
    }

    /// The conversion engine, for writing.
    pub fn engine_mut(&mut self) -> &mut ConversionEngine {
        &mut self.engine
    }

    /// The title of the game.
    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Emulated frames since the game started or was reset.
    #[must_use]
    pub const fn frame_counter(&self) -> i32 {
        self.frame_counter
    }

    /// The Lua runtime.
    #[must_use]
    pub fn runtime(&self) -> Option<&ProfileScriptRuntime> {
        self.engine.script_host_as::<ProfileScriptRuntime>()
    }

    /// Puts the scripts' Lua collector in its smooth or its original tuning (see
    /// `ProfileScriptRuntime::set_smooth_gc`).
    pub fn set_smooth_gc(&self, smooth: bool) {
        if let Some(runtime) = self.runtime() {
            runtime.set_smooth_gc(smooth);
        }
    }

    /// The names of the scripts, in hook order.
    #[must_use]
    pub fn script_names(&self) -> Vec<String> {
        self.runtime()
            .map(|runtime| {
                runtime
                    .scripts()
                    .iter()
                    .map(|script| script.name().to_owned())
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Nominal frames per second of the core's region.
    #[must_use]
    pub fn nominal_frame_rate(&self) -> i32 {
        self.core.timing().nominal_frames_per_second
    }

    /// The rate frames are chained at: the console's own with `emu.exact_rate` on a Zaxnes core
    /// (lot FIDPLUS-B, whose sound follows it), else the nominal one.
    #[must_use]
    pub fn frame_rate(&self, exact: bool) -> f64 {
        let timing = self.core.timing();
        if exact && self.core.kind() == zax_core_api::EngineKind::Zaxnes {
            timing.exact_frames_per_second()
        } else {
            f64::from(timing.nominal_frames_per_second)
        }
    }

    /// Loads a ROM image into the core (REQ-LOOP-021 step 4). The core patches a ROM a
    /// built-in patch was made for (the file is left alone).
    pub fn load_rom(&mut self, image: &[u8], name: &str) -> RomLoadResult {
        let result = self.core.load_rom(image, name);
        // Lot ROB: switched on with the console, set up for the game.
        self.rob_found = if result.success {
            crate::rob::set_for(image, name)
        } else {
            None
        };
        self.rob = None;
        self.rob_set = None;
        self.set_rob(self.rob_found);
        self.microphone_game =
            result.success && crate::input::microphone::uses_microphone(image, name);
        self.breath = 0.0;
        if let Some(patch) = self.core.builtin_patch() {
            crate::app_log::line(&format!("{name}: built-in patch applied ({patch})."));
        }
        if result.success {
            self.frame_counter = 0;
        }
        result
    }

    /// Lot ROB: the robot in front of the screen, when the game uses it.
    #[must_use]
    pub const fn rob(&self) -> Option<&zax_nes::rob::Rob> {
        self.rob.as_ref()
    }

    /// Lot MIC: whether the game reads the Famicom's microphone.
    #[must_use]
    pub const fn microphone_game(&self) -> bool {
        self.microphone_game
    }

    /// Lot MIC: a breath into the microphone, from the in-game menu, for
    /// [`crate::input::microphone::BREATH_SECONDS`].
    pub const fn blow(&mut self) {
        self.breath = crate::input::microphone::BREATH_SECONDS;
    }

    /// Lot MIC: the microphone hears for `seconds` at least (a shake, a sound).
    pub const fn hear(&mut self, seconds: f32) {
        if self.breath < seconds {
            self.breath = seconds;
        }
    }

    /// Lot MIC: whether a breath asked for is still going on, `seconds` later than the last
    /// call.
    pub fn breathing(&mut self, seconds: f32) -> bool {
        let going = self.breath > 0.0;
        self.breath = (self.breath - seconds).max(0.0);
        going
    }

    /// Lot ROB: the set the game's image or its name asks the robot for.
    #[must_use]
    pub const fn rob_found(&self) -> Option<crate::emulation::game_ports::RobSet> {
        self.rob_found
    }

    /// Lot ROB: the robot is put in front of the screen with `set`, or taken away (`None`).
    /// Nothing happens while that is how things already are: the robot stays as it stands.
    pub fn set_rob(&mut self, set: Option<crate::emulation::game_ports::RobSet>) {
        if self.rob_set != set {
            self.rob_set = set;
            self.rob = set.map(|set| zax_nes::rob::Rob::new(crate::rob::accessory_of(set)));
        }
    }

    /// Lot ROB: the robot, for the player's hand.
    pub const fn rob_mut(&mut self) -> Option<&mut zax_nes::rob::Rob> {
        self.rob.as_mut()
    }

    /// Lot ROB: the robot, with the tiles and palette of the last frame the console showed, for
    /// the television in the robot's room.
    pub fn rob_and_frame(
        &mut self,
    ) -> Option<(&mut zax_nes::rob::Rob, &[TileRecord], &[u8; 32])> {
        let rob = self.rob.as_mut()?;
        Some((rob, &self.batch_records, &self.batch_palette))
    }

    /// Whether a ROM is loaded.
    #[must_use]
    pub fn has_rom(&self) -> bool {
        self.pipeline.in_flight || self.core.is_running()
    }

    /// Whether the next frame may run on the emulation thread while the scripts of the last one
    /// run here: the profile's scripts leave the core alone.
    ///
    /// **Not** the run-ahead of AMD-041 ([`GameSession::set_run_ahead`]): this is the Rust-only
    /// "emulation ahead" of `docs/PERFORMANCE-HISTORY.md` §5.5, a pipelining choice with no
    /// visible latency change. The two are orthogonal and compose.
    #[must_use]
    pub const fn can_run_ahead(&self) -> bool {
        self.pipeline.ahead_allowed
    }

    /// Sets the run-ahead of AMD-041 REQ-LOOP-064: the number of frames the core runs in advance
    /// of the real one, brought into `[0, NesCore::MAX_RUN_AHEAD]` (`Q-181`).
    ///
    /// The loop writes it before every real frame, which is how "applied at the next real frame"
    /// is honoured: the value is a property of the session rather than an argument of
    /// [`GameSession::run_frame`], so a frame already under way is never cut in half.
    ///
    /// This is the **raw** setter — the guard-rail of Q-103 lives in
    /// [`GameSession::apply_run_ahead_setting`], which is what the loop calls. A host that drives
    /// the session itself (the frame steps, the tests, a frontend) gets exactly the N it asks for.
    pub fn set_run_ahead(&mut self, frames: i32) {
        #[allow(clippy::cast_sign_loss, clippy::cast_possible_truncation)] // Clamped to the domain.
        {
            self.run_ahead = frames.clamp(0, i32::from(NesCore::MAX_RUN_AHEAD)) as u8;
        }
    }

    /// The run-ahead the user's setting asks for, with the guard-rail of Q-103 applied: a profile
    /// whose scripts change the core from a frame hook runs at **0** whatever the setting says,
    /// because step 5 of REQ-LOOP-065 would throw that change away (REQ-LOOP-066).
    ///
    /// The setting itself is left alone — nothing is written and nothing is persisted — so the
    /// next game gets the user's value back. This is the one site the loop calls, where it already
    /// reads the setting once per emulated frame; the guard costs one `bool` test there and
    /// nothing anywhere else.
    // Q-103
    pub fn apply_run_ahead_setting(&mut self, frames: i32) {
        // Lot ROB: the robot watches the frames the console really shows; frames run in advance
        // would make it see flashes the game has not sent yet. Lot FNS-MODEM: a frame run in
        // advance and taken back would dial, send and hang up on a real line, and the state
        // loaded back would drop the calls the real frames placed.
        let modem = self
            .core
            .zaxnes()
            .is_some_and(zax_nes::NesCore::is_fns);
        self.set_run_ahead(if self.run_ahead_held_at_zero || self.rob.is_some() || modem {
            0
        } else {
            frames
        });
    }

    /// Q-103: whether this game's run-ahead is forced to 0 by its own scripts, which is what the
    /// two interfaces show beside the Run-ahead setting while it is playing.
    #[must_use]
    pub const fn forces_run_ahead_to_zero(&self) -> bool {
        self.run_ahead_forced_to_zero
    }

    /// The run-ahead in force (AMD-041 REQ-LOOP-064) — the **effective** one, so 0 for a game the
    /// guard-rail of Q-103 holds back.
    #[must_use]
    pub const fn run_ahead(&self) -> u8 {
        self.run_ahead
    }

    /// Step 5 of REQ-LOOP-065: the real state goes back once everything that reads the displayed
    /// frame has read it.
    ///
    /// **Invariant**: every public entry point of the session that runs a frame leaves the core
    /// in the **real** state. That is what makes REQ-LOOP-066 true by construction — the rollback
    /// snapshots, the frame steps, the savestates, the input recording and the achievements all
    /// read `GameSession::core()` between two frames and can never see a frame in advance.
    ///
    /// Q-103: the same invariant means a `Script:WriteMem` called from a **frame** hook writes
    /// into the displayed state and is lost here, which is REQ-LOOP-066 read to the letter and
    /// what the .NET implementation of AMD-041 does too. The input hook `InputProcess` runs at
    /// step (a), before the real frame, so it is not concerned.
    ///
    /// R0's answer keeps that — the write is **not** replayed, so what happens here is right —
    /// and adds the guard-rail that stops a profile from losing its writes silently: a profile
    /// whose scripts name a member of [`CORE_CHANGING_MEMBERS`] runs at an **effective** run-ahead
    /// of 0, the user's setting kept ([`GameSession::apply_run_ahead_setting`], decided once at
    /// profile load by [`scripts_change_the_core`], with a note beside the setting in both
    /// interfaces and a line in the log). So this restore only ever loses the writes of a profile
    /// the text test did not see — one that reaches the member without naming it.
    ///
    /// REQ-LOOP-067 allows the restore to be delayed past step (d), and in this application that
    /// is the placement that needs no copy at all: the conversion pulls `core.frame_batch()`
    /// after the frame rather than through the video callback, the frame hooks read the live core
    /// through `Script:ReadMem`, and the 2D picture is composed from the core's own pixels and
    /// records. All three therefore see the displayed frame, and this runs after them. With
    /// run-ahead off it is one `bool` test and nothing else.
    fn put_the_real_frame_back(&mut self, clock: &mut StageClock) {
        if !self.core.holds_a_real_frame() {
            return;
        }
        let started = clock.start();
        self.core.restore_real_frame();
        clock.stop(Stage::Core, started);
    }

    /// Takes the core back from the emulation thread, if it is away, and captures the frame it
    /// ran (tile records, palette, picture) for [`GameSession::finish_captured`]: the core is
    /// free again for the host, the conversion of the frame comes later. "Emulation ahead".
    pub fn capture_in_flight(&mut self, clock: &mut StageClock) {
        if !self.pipeline.in_flight {
            return;
        }
        self.pipeline.in_flight = false;
        let Some(finished) = self.pipeline.worker.as_ref().and_then(CoreWorker::finish) else {
            crate::app_log::error("Zaxnes: the emulation thread stopped during a frame.");
            return;
        };
        self.pipeline.spare = Some(std::mem::replace(&mut self.core, finished.core));
        clock.add(Stage::Core, finished.elapsed);
        clock.add_thread(Thread::Emulation, finished.elapsed);
        let captured = self.capture_batch(clock);
        self.pipeline.pending = Some(captured);
        self.core.work_ram_into(&mut self.pipeline.memory.ram);
        self.pipeline.picture_height = self.core.wide_picture_into(&mut self.pipeline.picture);
        self.keep_entries();
        self.core
            .wide_emphasis_into(&mut self.pipeline.picture_emphasis);
        self.pipeline.video_phase = self.core.video_phase();
        self.pipeline.picture_shift = self.core.picture_shift();
        self.pipeline.picture_motion = self.core.picture_motion();
        self.core
            .split_steady_sprites(&mut self.pipeline.picture, &mut self.pipeline.overlay);
        // Step 5 of REQ-LOOP-065 on the emulation-ahead path: the three things this path reads
        // from the displayed frame — its batch, the RAM copy the scripts' `ReadMem` will serve
        // (REQ-LOOP-067) and its 2D picture — have just been taken, and the next frame has not
        // been launched yet, so the real state goes back here.
        self.put_the_real_frame_back(clock);
    }

    /// Starts the next frame on the emulation thread at once ("emulation ahead"): its input word
    /// (the scripts have no input hook) and the core leave now, and the frame captured before it
    /// is converted afterwards by [`GameSession::finish_captured`], while it runs.
    pub fn launch_ahead(
        &mut self,
        model: &mut SettingsModel,
        scene: &mut SceneState,
        frame: SessionFrame,
        clock: &mut StageClock,
    ) {
        if clock.enabled() != self.engine.last_hook_time().is_some() {
            self.engine.set_hook_timing(clock.enabled());
        }
        let word = self.lend(model, scene, |session, scene| {
            session.begin_frame_lent(scene, frame, clock)
        });
        self.pipeline.prepared = Some(word);
        self.launch_prepared();
        if !self.pipeline.in_flight {
            // No thread: the frame captured before is converted first, then this one runs here
            // and is captured like one that came back.
            if let Some(word) = self.pipeline.prepared.take() {
                self.finish_captured(model, scene, clock);
                let started = clock.start();
                self.core.run_frame_ahead(word, self.run_ahead);
                clock.stop(Stage::Core, started);
                let captured = self.capture_batch(clock);
                self.pipeline.pending = Some(captured);
                self.pipeline.picture_height =
                    self.core.wide_picture_into(&mut self.pipeline.picture);
                self.keep_entries();
                self.core
                    .wide_emphasis_into(&mut self.pipeline.picture_emphasis);
                self.pipeline.video_phase = self.core.video_phase();
                self.pipeline.picture_shift = self.core.picture_shift();
                self.pipeline.picture_motion = self.core.picture_motion();
                self.core
                    .split_steady_sprites(&mut self.pipeline.picture, &mut self.pipeline.overlay);
                // Step 5 here too, so that the invariant below holds on this path as well. The
                // frame hooks of this frame run from `finish_captured`, just after this returns,
                // and on this path alone they read the real frame rather than the displayed one
                // (the memory snapshot of REQ-LOOP-067 is only served while the core is away).
                // The path is taken only when the operating system refused the emulation thread.
                self.put_the_real_frame_back(clock);
            }
        }
    }

    /// Converts the frame [`GameSession::capture_in_flight`] captured, if any: conversion, frame
    /// hooks, camera tracking, publication.
    pub fn finish_captured(
        &mut self,
        model: &mut SettingsModel,
        scene: &mut SceneState,
        clock: &mut StageClock,
    ) {
        let Some((palette, mask_x, mask_y, margin)) = self.pipeline.pending.take() else {
            return;
        };
        self.lend(model, scene, |session, scene| {
            session.convert_batch_lent(scene, clock, palette, (mask_x, mask_y), margin);
        });
        if self.pipeline.memory.missed.swap(false, Ordering::Relaxed) {
            // A script read cartridge space, which the copy does not hold: from now on the next
            // frame waits for the scripts again.
            self.pipeline.ahead_allowed = false;
            crate::app_log::error(
                "Zaxnes: a script read cartridge memory; emulation ahead is off for this game.",
            );
        }
    }

    /// The conversion a pipelined frame left to its own thread ([`EmulationHost`]'s
    /// `defer_conversion`): the captured frame is converted, then its draw list is built.
    ///
    /// [`EmulationHost`]: crate::emulation::host::EmulationHost
    pub fn convert_deferred(
        &mut self,
        model: &mut SettingsModel,
        scene: &mut SceneState,
        clock: &mut StageClock,
    ) {
        self.finish_captured(model, scene, clock);
        let started = clock.start();
        self.engine.build_draw_list();
        clock.stop(Stage::DrawList, started);
    }

    /// Whether a frame was captured and waits for its conversion.
    #[must_use]
    pub const fn has_captured_frame(&self) -> bool {
        self.pipeline.pending.is_some()
    }

    /// Swaps the draw list built last with `list`, which the caller then draws.
    pub fn exchange_draw_list(&mut self, list: &mut zax_engine3d::draw_list::FrameDrawList) {
        self.engine.exchange_draw_list(list);
    }

    /// Puts the frame counter back to zero.
    pub const fn reset_frame_counter(&mut self) {
        self.frame_counter = 0;
    }

    /// The soft reset of AMD-044 REQ-CORE-122 and REQ-LOOP-072: the core imitates a press on
    /// the RESET button and the frame counter goes back to 0, but the profile is **not**
    /// relaunched — no `End`, no `Start`, the Lua state and `PData` untouched.
    ///
    /// The converted frames in flight belong to before the reset and are dropped, as they are
    /// on a relaunch and on a savestate restore (REQ-E3D-281); the learned conversion state is
    /// kept, which is what distinguishes this from a relaunch. Called with the core home, like
    /// every other command of the tick.
    /// Whether the game loaded is a VS. System (lot MAPPERS-N).
    #[must_use]
    pub fn is_vs_system(&self) -> bool {
        self.core.is_vs_system()
    }

    /// Whether the game has a coin slot (a VS. System, or mapper 124's arcade cartridge).
    #[must_use]
    pub fn has_coin_slot(&self) -> bool {
        self.core.has_coin_slot()
    }

    /// A coin in slot `slot` (1 or 2), or the service button with `None`.
    pub fn drive_vs_cabinet(&mut self, slot: Option<usize>) {
        self.core.drive_vs_cabinet(slot);
    }

    /// Lot FDS: the disk sides of the game's Disk System drive, 0 without one.
    #[must_use]
    pub fn disk_sides(&self) -> usize {
        self.core.disk_sides()
    }

    /// Lot FDS: a disk change in the drive.
    pub fn change_disk(&mut self, change: DiskChange) {
        self.core.change_disk(change);
    }

    pub fn soft_reset(&mut self) {
        self.core.soft_reset();
        self.frame_counter = 0;
        self.engine.clear_frames();
    }

    /// Restores a core state block, clearing the engine's frames (they described the old
    /// state).
    ///
    /// # Errors
    /// The text of the refusal.
    ///
    /// Lot CONTROLLER: the block carries the devices of the ports as they were when it was
    /// made; the ones chosen for the game stay in force (outside a movie, whose own they are).
    pub fn restore_core(&mut self, block: &[u8]) -> Result<(), String> {
        self.restore_core_as_saved(block)?;
        if self.movie.is_none() {
            self.apply_ports();
        }
        Ok(())
    }

    /// [`Self::restore_core`] with the devices of the ports the block carries.
    fn restore_core_as_saved(&mut self, block: &[u8]) -> Result<(), String> {
        let restored = self
            .core
            .try_load_state(block, 0)
            .map(|_| ())
            .map_err(|error| error.to_string());
        if restored.is_ok() {
            self.engine.clear_frames();
        }
        restored
    }

    /// Starts recording a movie from the current state (the core is home).
    ///
    /// # Errors
    /// No ROM loaded.
    pub fn start_movie_recording(&mut self) -> Result<(), String> {
        let state = self
            .core
            .save_state(true)
            .map_err(|error| error.to_string())?;
        self.movie = Some(MovieRun::record(self.core.frame_count(), state));
        self.hold_run_ahead_for_the_movie();
        Ok(())
    }

    /// Loads the start state of `movie` and plays it from there.
    ///
    /// # Errors
    /// The start state does not load.
    pub fn start_movie_playback(&mut self, movie: Movie) -> Result<(), String> {
        self.restore_core_as_saved(&movie.start_state)?;
        self.movie_commands.clear();
        self.movie = Some(MovieRun::play(self.core.frame_count(), movie));
        self.hold_run_ahead_for_the_movie();
        Ok(())
    }

    /// Ends the movie being recorded or played, and gives it.
    pub fn stop_movie(&mut self) -> Option<Movie> {
        self.movie_commands.clear();
        let movie = self.movie.take().map(MovieRun::into_movie);
        self.hold_run_ahead_for_the_movie();
        // Lot CONTROLLER: the ports go back to the devices chosen for the game.
        self.apply_ports();
        movie
    }

    /// A played movie holds the run-ahead at 0 for as long as it plays.
    fn hold_run_ahead_for_the_movie(&mut self) {
        let playing = self
            .movie
            .as_ref()
            .is_some_and(|movie| movie.mode() == zax_nes::movie::MovieMode::Playing);
        self.run_ahead_held_at_zero = self.run_ahead_forced_to_zero || playing;
    }

    /// Whether no script reads or drives the core, so that the core's frames follow from the
    /// inputs alone.
    #[must_use]
    pub const fn core_follows_the_inputs(&self) -> bool {
        self.core_follows_the_inputs
    }

    /// The resets and power cycles of the movie being played, each at the movie frame it comes
    /// before (a `.bk2`'s, owner request).
    pub fn set_movie_commands(
        &mut self,
        mut commands: Vec<(u32, zax_nes::movie::tas::FrameCommand)>,
    ) {
        commands.sort_by_key(|(frame, _)| *frame);
        self.movie_commands = commands;
    }

    /// Applies the movie's reset or power cycle due before the frame about to run, if any. The
    /// frame counter is kept, so the movie's frames go on being read where they were.
    fn apply_movie_command(&mut self) {
        use zax_nes::movie::tas::FrameCommand;
        if self.movie_commands.is_empty() {
            return;
        }
        let frame_count = self.core.frame_count();
        let Some(index) = self
            .movie
            .as_ref()
            .and_then(|movie| movie.frame_at(frame_count))
        else {
            return;
        };
        let Ok(at) = self
            .movie_commands
            .binary_search_by_key(&index, |(frame, _)| *frame)
        else {
            return;
        };
        match self.movie_commands[at].1 {
            FrameCommand::SoftReset => self.core.soft_reset(),
            FrameCommand::HardReset => self.core.reset(),
            FrameCommand::None => return,
        }
        self.core.set_frame_count(frame_count);
    }

    /// Runs the frame of the movie being played with the core alone: no input hook, no capture,
    /// no conversion, no frame hook (a seek, when [`GameSession::core_follows_the_inputs`]).
    /// Returns `false`, running nothing, outside the movie.
    pub fn run_movie_frame_core_only(&mut self) -> bool {
        // Lot FCEUX-48 step 4: a movie the **engine** plays itself needs no word from us — its
        // movie mode loads each frame's record over the pad state inside `run_frame` — and has no
        // `MovieRun` to take one from. The word handed over is therefore ignored, and the only
        // question is whether the movie still has a frame.
        if self.movie.is_none() {
            if let Some((frame, length)) = self.core.own_movie_position() {
                if frame >= length {
                    return false;
                }
                self.core.run_frame(0);
                return true;
            }
            return false;
        }
        let frame_count = self.core.frame_count();
        let Some(word) = self
            .movie
            .as_ref()
            .and_then(|movie| movie.word_at(frame_count))
        else {
            return false;
        };
        self.apply_movie_command();
        self.core.run_frame(word);
        true
    }

    /// The movie run, taken out of the session (a script reload moves it to the next session).
    pub fn take_movie_run(&mut self) -> Option<MovieRun> {
        let run = self.movie.take();
        self.hold_run_ahead_for_the_movie();
        run
    }

    /// Puts back a movie run taken from another session of the same game.
    pub fn put_movie_run(&mut self, run: Option<MovieRun>) {
        self.movie = run;
        self.hold_run_ahead_for_the_movie();
    }

    /// Whether a script of this profile changes the core from a frame hook (Q-103).
    #[must_use]
    pub const fn scripts_change_the_core(&self) -> bool {
        self.run_ahead_forced_to_zero
    }

    /// A seek took the movie being played back inside its frames.
    pub fn rewind_movie(&mut self) {
        if let Some(movie) = self.movie.as_mut() {
            movie.rewind();
        }
    }

    /// The movie being recorded or played.
    #[must_use]
    pub const fn movie(&self) -> Option<&MovieRun> {
        self.movie.as_ref()
    }

    /// Writes `text` on the frame on screen of the movie; returns that frame.
    pub fn annotate_movie(&mut self, text: &str) -> Option<u32> {
        let frame_count = self.core.frame_count();
        self.movie.as_mut()?.annotate(frame_count, text)
    }

    /// Writes on the frame of the core's frame count `frame_count` of the movie a note (may be
    /// empty), the strokes drawn over it and the picture the player saw (a PNG); returns that
    /// frame.
    pub fn mark_movie(
        &mut self,
        frame_count: i64,
        text: &str,
        strokes: Vec<zax_nes::movie::MovieStroke>,
        picture: Vec<u8>,
    ) -> Option<u32> {
        self.movie
            .as_mut()?
            .mark(frame_count, text, strokes, picture)
    }

    /// The movie, to complete its header before it is written back.
    pub const fn movie_mut(&mut self) -> Option<&mut MovieRun> {
        self.movie.as_mut()
    }

    /// Runs the `Start` hooks, once.
    pub fn start(&mut self, model: &mut SettingsModel, scene: &mut SceneState) {
        if self.started {
            return;
        }
        self.started = true;
        self.lend(model, scene, |session, scene| {
            session.with_runtime(scene, ProfileScriptRuntime::invoke_start);
        });
    }

    /// Runs the `End` hooks and resets what a game leaves in the scene and the settings.
    pub fn end(&mut self, model: &mut SettingsModel, scene: &mut SceneState) {
        if !self.started {
            return;
        }
        self.started = false;
        self.lend(model, scene, |session, scene| {
            session.with_runtime(scene, ProfileScriptRuntime::invoke_end);
            scene.backdrop.reset();
            session.with_runtime(scene, |runtime, _| runtime.settings_mut().end_game());
        });
    }

    /// Resets the game: `End`, a power cycle of the core, `Start`.
    pub fn reset(&mut self, model: &mut SettingsModel, scene: &mut SceneState) {
        self.end(model, scene);
        self.core.reset();
        self.frame_counter = 0;
        self.start(model, scene);
    }

    /// The scripts' state for a save state: runs `Save`, then reads `PData`.
    ///
    /// # Errors
    /// The Lua state could not be read.
    pub fn capture_script_state(
        &mut self,
        model: &mut SettingsModel,
        scene: &mut SceneState,
    ) -> Result<Vec<u8>, LuaScriptError> {
        self.lend(model, scene, |session, scene| {
            session
                .with_runtime(scene, |runtime, state| {
                    runtime.invoke_save(state);
                    runtime
                        .capture_persistent_data()
                        .map(|block| block.to_vec())
                })
                .unwrap_or_else(|| Ok(Vec::new()))
        })
    }

    /// The 64 `PData` values a rollback snapshot carries (AMD-042 REQ-LOOP-069), read the way
    /// `GetPData(i)` reads them. The `Save` hook is **not** called: it stays reserved for
    /// savestates and for serialisation (REQ-LOOP-070, REQ-LUA-075).
    ///
    /// Nothing is lent to the Lua state and no script runs, so this is a read of 64 table
    /// entries and nothing more — it sits in the frame loop, once every 60 frames.
    pub fn capture_rollback_data(&mut self) -> Option<[u8; persistent::BLOCK_SIZE]> {
        self.engine
            .with_script_host::<ProfileScriptRuntime, _>(|runtime, _| {
                runtime.capture_persistent_data().ok()
            })
            .flatten()
    }

    /// The value of `PData[index]`, as `GetPData(index - 1)` reads it, or `None` without a Lua
    /// runtime. No script runs and nothing is lent.
    pub fn read_persistent_data(&mut self, index: i64) -> Option<f64> {
        self.engine
            .with_script_host::<ProfileScriptRuntime, _>(|runtime, _| {
                runtime.read_persistent_data(index).ok()
            })
            .flatten()
    }

    /// Writes the 64 `PData` values of a rollback snapshot back, exactly as `SetPData` would
    /// (AMD-042 REQ-LOOP-070). The `Load` hook is **not** called.
    pub fn restore_rollback_data(&mut self, block: &[u8]) {
        self.engine
            .with_script_host::<ProfileScriptRuntime, _>(|runtime, _| {
                let _ = runtime.restore_persistent_data(block);
            });
    }

    /// Puts the scripts' state back and runs `Start` then `Load` (REQ-LUA-072, DEC-R2-T6).
    ///
    /// # Errors
    /// The Lua state could not be written.
    pub fn complete_script_restore(
        &mut self,
        model: &mut SettingsModel,
        scene: &mut SceneState,
        block: &[u8],
    ) -> Result<(), LuaScriptError> {
        let restored = self
            .with_runtime(scene, |runtime, _| runtime.restore_persistent_data(block))
            .unwrap_or(Ok(()));
        self.frame_counter = 0;
        self.start(model, scene);
        self.lend(model, scene, |session, scene| {
            session.with_runtime(scene, ProfileScriptRuntime::invoke_load);
        });
        restored
    }

    /// The `retro_unserialize` path of REQ-LUA-075 and DEC-R2-D5: the profile stays loaded, so
    /// the entries go back and `Load` runs, with no `End` and no `Start`.
    ///
    /// # Errors
    /// The Lua state could not be written.
    pub fn restore_script_state_in_place(
        &mut self,
        model: &mut SettingsModel,
        scene: &mut SceneState,
        block: &[u8],
    ) -> Result<(), LuaScriptError> {
        let restored = self
            .with_runtime(scene, |runtime, _| runtime.restore_persistent_data(block))
            .unwrap_or(Ok(()));
        self.lend(model, scene, |session, scene| {
            session.with_runtime(scene, ProfileScriptRuntime::invoke_load);
        });
        restored
    }

    /// Runs one emulated frame: the script pad, the core, the conversion, the publication.
    ///
    /// The script pad runs before the core sees the frame and is additive: it adds bits to the
    /// player it is attached to and can never mask a physical input (REQ-INP-071, 072).
    pub fn run_frame(
        &mut self,
        model: &mut SettingsModel,
        scene: &mut SceneState,
        player_one: InputAction,
        player_two: InputAction,
        zapper_byte: u8,
        zapper_position: ZapperPosition,
    ) {
        // One Zapper for both ports: a caller with two gives a `SessionFrame`.
        let frame = SessionFrame {
            player_one,
            player_two,
            zapper_bytes: [zapper_byte; 2],
            zapper_positions: [zapper_position; 2],
        };
        self.run_frame_timed(model, scene, frame, &mut StageClock::default());
    }

    /// [`GameSession::run_frame`] with its stages timed on `clock` when the clock is on (the
    /// frame profiler): core, tile-record capture, conversion and Lua hooks.
    pub fn run_frame_timed(
        &mut self,
        model: &mut SettingsModel,
        scene: &mut SceneState,
        frame: SessionFrame,
        clock: &mut StageClock,
    ) {
        self.complete_frame_timed(model, scene, clock);
        if clock.enabled() != self.engine.last_hook_time().is_some() {
            self.engine.set_hook_timing(clock.enabled());
        }
        self.lend(model, scene, |session, scene| {
            let word = session.begin_frame_lent(scene, frame, clock);
            let started = clock.start();
            // REQ-LOOP-065: the real frame and the frames in advance, step (b) of REQ-LOOP-060.
            session.core.run_frame_ahead(word, session.run_ahead);
            clock.stop(Stage::Core, started);
            // Steps (c) and (d), on the displayed frame (REQ-LOOP-067).
            session.finish_frame_lent(scene, clock);
        });
        // Step 5, once (c) and (d) are over.
        self.put_the_real_frame_back(clock);
    }

    /// Prepares the next frame for the emulation thread ("emulation on a separate core"): the
    /// frame before it is finished first, then the input hook of the scripts runs and the input
    /// word is computed, as at the start of [`GameSession::run_frame_timed`]. The frame itself
    /// runs from [`GameSession::launch_prepared`] and is finished by
    /// [`GameSession::complete_frame_timed`].
    pub fn prepare_frame_timed(
        &mut self,
        model: &mut SettingsModel,
        scene: &mut SceneState,
        frame: SessionFrame,
        clock: &mut StageClock,
    ) {
        self.complete_frame_timed(model, scene, clock);
        if clock.enabled() != self.engine.last_hook_time().is_some() {
            self.engine.set_hook_timing(clock.enabled());
        }
        let word = self.lend(model, scene, |session, scene| {
            session.begin_frame_lent(scene, frame, clock)
        });
        self.pipeline.prepared = Some(word);
    }

    /// Hands the core and the prepared frame to the emulation thread, which is started the first
    /// time. Without a thread (the system refused one) the frame stays prepared and runs on the
    /// calling thread when it is completed.
    pub fn launch_prepared(&mut self) {
        let Some(word) = self.pipeline.prepared.take() else {
            return;
        };
        if self.pipeline.worker.is_none() {
            match CoreWorker::spawn() {
                Ok(worker) => {
                    self.pipeline.worker = Some(worker);
                    self.pipeline.spare = Some(EngineHandle::zaxnes_core());
                }
                Err(error) => {
                    crate::app_log::error(&format!(
                        "Zaxnes: no emulation thread ({error}); the emulation stays on the main thread."
                    ));
                }
            }
        }
        let (Some(worker), Some(spare)) = (&self.pipeline.worker, self.pipeline.spare.take())
        else {
            self.pipeline.prepared = Some(word);
            return;
        };

        // The 2D mode shows the core's picture while the next frame runs (emulation ahead has
        // kept the picture of the frame it captured).
        if self.pipeline.pending.is_none() {
            self.pipeline.picture_height = self.core.wide_picture_into(&mut self.pipeline.picture);
            keep_entry_frames(&self.core, &mut self.pipeline.kept_entries);
            self.core
                .wide_emphasis_into(&mut self.pipeline.picture_emphasis);
            self.pipeline.video_phase = self.core.video_phase();
            self.pipeline.picture_shift = self.core.picture_shift();
            self.pipeline.picture_motion = self.core.picture_motion();
            self.core
                .split_steady_sprites(&mut self.pipeline.picture, &mut self.pipeline.overlay);
        }
        self.pipeline.ports_away = [0, 1].map(|port| self.core.port_type(port).unwrap_or_default());
        let core = std::mem::replace(&mut self.core, spare);
        match worker.start(core, word, self.run_ahead) {
            Ok(()) => self.pipeline.in_flight = true,
            Err(core) => {
                self.pipeline.spare = Some(std::mem::replace(&mut self.core, core));
                self.pipeline.prepared = Some(word);
            }
        }
    }

    /// Finishes the frame [`GameSession::prepare_frame_timed`] prepared, if any: takes the core
    /// back from the emulation thread (or runs the frame here when it never left), then captures
    /// the tile records, converts the frame and runs the frame hooks. Whatever reads or changes
    /// the core calls this first.
    pub fn complete_frame_timed(
        &mut self,
        model: &mut SettingsModel,
        scene: &mut SceneState,
        clock: &mut StageClock,
    ) {
        if self.pipeline.in_flight {
            self.pipeline.in_flight = false;
            let Some(finished) = self.pipeline.worker.as_ref().and_then(CoreWorker::finish) else {
                crate::app_log::error("Zaxnes: the emulation thread stopped during a frame.");
                return;
            };
            self.pipeline.spare = Some(std::mem::replace(&mut self.core, finished.core));
            clock.add(Stage::Core, finished.elapsed);
            clock.add_thread(Thread::Emulation, finished.elapsed);
        } else if let Some(word) = self.pipeline.prepared.take() {
            // A frame captured ahead of this one is converted first: its records are pending.
            self.finish_captured(model, scene, clock);
            let started = clock.start();
            self.core.run_frame_ahead(word, self.run_ahead);
            clock.stop(Stage::Core, started);
        } else {
            self.finish_captured(model, scene, clock);
            return;
        }
        // The frame before the one that came back, captured ahead, is converted first.
        self.finish_captured(model, scene, clock);
        self.lend(model, scene, |session, scene| {
            session.finish_frame_lent(scene, clock);
        });
        // Step 5 of REQ-LOOP-065, after the conversion and the frame hooks of this frame.
        self.put_the_real_frame_back(clock);
    }

    /// The scripts' input hook and the input word of the next frame (the first half of a frame).
    fn begin_frame_lent(
        &mut self,
        scene: &mut SceneState,
        frame: SessionFrame,
        clock: &mut StageClock,
    ) -> u16 {
        let counter = self.frame_counter;
        let started = clock.start();
        #[allow(clippy::cast_precision_loss)] // the C# `FrameCounter / 60f`
        let time = counter as f32 / 60.0;
        let (pad, pad_index) = self
            .with_runtime(scene, |runtime, state| {
                (
                    runtime.invoke_input_process(state, counter, time),
                    runtime.script_pad_index(),
                )
            })
            .unwrap_or((0, 0));
        clock.stop(Stage::Lua, started);
        self.slice_script_pad = (
            InputAction::from_bits(u32::try_from(pad).unwrap_or(0)),
            pad_index,
        );
        let word = self.frame_word(frame);
        self.apply_movie_command();
        let frame_count = self.core.frame_count();
        self.movie
            .as_mut()
            .map_or(word, |movie| movie.input(frame_count, word))
    }

    /// The core's input word for `frame`'s physical pads merged with the scripts' pad of the
    /// frame ([`GameSession::begin_frame_lent`] takes it; a frame run in slices keeps it).
    fn frame_word(&mut self, frame: SessionFrame) -> u16 {
        let SessionFrame {
            player_one,
            player_two,
            zapper_bytes,
            zapper_positions,
        } = frame;
        let (pad, pad_index) = self.slice_script_pad;
        let (first, second) = routing::merge_script_pad(player_one, player_two, pad, pad_index);
        self.input.players = [
            i32::try_from(first.bits()).unwrap_or(0),
            i32::try_from(second.bits()).unwrap_or(0),
        ];
        if self.aimed != Some(zapper_positions) {
            self.aimed = Some(zapper_positions);
            self.core
                .set_zapper_position_source(Some(Box::new(move |port| {
                    zapper_positions[port.min(1)]
                })));
        }
        // REQ-INP-004: a Zapper port carries the Zapper byte and no controller button at all.
        let word = routing::core_word_of(
            first,
            second,
            self.core.port_type(0).unwrap_or_default(),
            self.core.port_type(1).unwrap_or_default(),
            zapper_bytes,
        );
        // Lot ROB: the trays press pad 2's buttons, as on the console, with the second pad's
        // own buttons.
        word | self.rob.as_ref().map_or(0, zax_nes::rob::Rob::pad_two_bits)
    }

    /// Lot FIDPLUS-B (B3, `docs/design/REALTIME-PACING.md`): one real-time slice of a frame, up
    /// to core cycle `until`. A slice that starts a frame runs the first half of
    /// [`GameSession::run_frame_timed`] (the scripts' input hook, the movie word); one that ends
    /// it runs the second half (capture, conversion, frame hooks). The slices in between take the
    /// pads of their own time, which the game reads at its next strobe. Whether a frame ended.
    /// Run-ahead and movies keep whole frames: the host does not slice with them on.
    pub fn run_frame_slice_timed(
        &mut self,
        model: &mut SettingsModel,
        scene: &mut SceneState,
        frame: SessionFrame,
        until: i64,
        clock: &mut StageClock,
    ) -> bool {
        self.complete_frame_timed(model, scene, clock);
        if clock.enabled() != self.engine.last_hook_time().is_some() {
            self.engine.set_hook_timing(clock.enabled());
        }
        if !self.core.frame_in_progress() {
            // The frame the slices begin is shown only once it ends: until then the display
            // reads the picture of the frame before it, kept here, and not the core halfway
            // through a frame (its margins are built from the tile records of the frame in
            // progress, so they would vanish on every display tick that falls inside one).
            self.keep_picture();
        }
        self.lend(model, scene, |session, scene| {
            let word = if session.core.frame_in_progress() {
                session.frame_word(frame)
            } else {
                session.begin_frame_lent(scene, frame, clock)
            };
            let started = clock.start();
            let ended = session.core.run_frame_slice(word, until).is_some();
            clock.stop(Stage::Core, started);
            if ended {
                session.finish_frame_lent(scene, clock);
            }
            ended
        })
    }

    /// Whether a frame run in slices is in progress (lot FIDPLUS-B).
    #[must_use]
    pub fn frame_in_progress(&self) -> bool {
        self.core.frame_in_progress()
    }

    /// Whether a movie is being recorded or played: its frames are whole ones (lot FIDPLUS-B).
    #[must_use]
    pub const fn has_movie(&self) -> bool {
        self.movie.is_some()
    }

    /// The tile capture, the conversion and the frame hooks of the frame the core just ran (the
    /// second half of a frame).
    fn finish_frame_lent(&mut self, scene: &mut SceneState, clock: &mut StageClock) {
        let (palette, mask_x, mask_y, margin) = self.capture_batch(clock);
        // Lot ROB: the robot sees the frame the console has just shown, and the frame's time
        // goes by for it.
        if self.rob.is_some() {
            let seconds = 1.0 / self.frame_rate(true).max(1.0);
            if let Some(rob) = &mut self.rob {
                rob.end_published_frame(&self.batch_records, &self.batch_palette, seconds);
            }
        }
        self.convert_batch_lent(scene, clock, palette, (mask_x, mask_y), margin);
    }

    /// Copies the tile records of the frame the core just ran into `batch_records`; returns its
    /// palette, edge masks and widescreen margin.
    fn capture_batch(&mut self, clock: &mut StageClock) -> CapturedBatch {
        let started = clock.start();
        self.smooth_captured.shift = self.core.picture_shift();
        self.smooth_captured.motion = self.core.picture_motion();
        self.smooth_captured.steady.clear();
        self.smooth_captured
            .steady
            .extend_from_slice(self.core.steady_sprites());
        let batch = self.core.frame_batch();
        self.batch_records.clear();
        self.batch_records.extend_from_slice(batch.records);
        self.stereo.note_eye(self.core.expansion_output());
        self.batch_palette = batch.palette;
        let captured = (
            (batch.palette, batch.margin_palette),
            batch.mask_x,
            batch.mask_y,
            (batch.margin, batch.visible_rows, batch.margin_y),
        );
        clock.stop(Stage::Capture, started);
        captured
    }

    /// Pauses the 3D (`paused`, `emu.pause_3d_in_2d` while the 2D picture is shown) or brings it
    /// back: while paused, the frames of a profile whose scripts leave the core alone are
    /// neither converted nor shown to the frame hooks, since nothing of the 3D scene is drawn;
    /// the last of them is converted when the 3D comes back, before it is drawn. The scripts'
    /// input hook still runs: it steers the game.
    pub fn pause_3d(
        &mut self,
        paused: bool,
        model: &mut SettingsModel,
        scene: &mut SceneState,
        clock: &mut StageClock,
    ) {
        self.paused_3d = paused;
        if paused {
            return;
        }
        if let Some((palettes, mask_x, mask_y, margins)) = self.skipped_batch.take() {
            // The kept frame already counted when it was skipped; its conversion counts it.
            self.frame_counter -= 1;
            self.lend(model, scene, |session, scene| {
                session.convert_batch_lent(scene, clock, palettes, (mask_x, mask_y), margins);
            });
        }
    }

    /// Whether the frames finished from now on are ones a catch-up runs before the frame it shows
    /// (`emu.catch_up_last_3d`): those of a profile whose scripts leave the core alone are
    /// neither converted nor shown to the frame hooks, as with [`GameSession::pause_3d`].
    pub const fn set_catching_up(&mut self, catching_up: bool) {
        self.catching_up = catching_up;
    }

    /// The conversion, frame hooks and camera tracking of the captured frame.
    fn convert_batch_lent(
        &mut self,
        scene: &mut SceneState,
        clock: &mut StageClock,
        (palette, margin_palette): Palettes,
        (mask_x, mask_y): (i32, i32),
        (margin, visible_rows, margin_y): (i32, zax_core_api::VisibleRows, i32),
    ) {
        if (self.paused_3d || self.catching_up) && self.pipeline.ahead_allowed {
            // Kept for when the 3D comes back; the scripts' clock goes on.
            self.skipped_batch = Some((
                (palette, margin_palette),
                mask_x,
                mask_y,
                (margin, visible_rows, margin_y),
            ));
            self.frame_counter += 1;
            return;
        }
        self.skipped_batch = None;
        self.smooth_published.clone_from(&self.smooth_captured);
        let visible_rows = if self.strict_wide_edges || margin == 0 {
            visible_rows
        } else {
            // Every band counts as drawn across the whole margin.
            #[allow(clippy::cast_possible_truncation)] // At most 512.
            let margin = margin as i16;
            [(-margin, 256 + margin); 30]
        };
        let counter = self.frame_counter;
        let mut records = std::mem::take(&mut self.batch_records);
        let overscan = self.overscan.in_force(margin);
        if !overscan.is_none() {
            // A tile half or more in a cut side is not shown.
            records.retain(|record| overscan.keeps(record.x, record.y));
        }
        // The conversion is synchronous, right after the frame, as REQ-LOOP-060 (c) requires.
        let batch = FrameBatch {
            records: &records,
            palette,
            margin_palette,
            mask_x,
            mask_y,
            margin,
            visible_rows,
            margin_y,
        };
        // AMD-062 REQ-PROF-080: on each displayed frame, before the recognition, the tiles a
        // "3dh" profile is still waiting for are looked for in the cartridge's CHR-RAM
        // (SPEC-02 REQ-CORE-123) as well as in the tiles of the frame, which the conversion
        // reads from the batch itself. Nothing at all happens for a 3dn profile.
        self.offer_chr_ram();
        let started = clock.start();
        self.scripted(scene, |engine| {
            engine.convert(&batch, counter);
        });
        if let Some(started) = started {
            // The frame hooks are timed inside the conversion and counted apart.
            let hooks = self.engine.last_hook_time().unwrap_or_default();
            clock.add(Stage::Conversion, started.elapsed().saturating_sub(hooks));
            clock.add(Stage::Lua, hooks);
        }
        self.batch_records = records;
        // The subjective camera follows the shape a script picked, through the tracker of
        // SPEC-04 (REQ-LUA-088, REQ-SCN-021).
        let started = clock.start();
        self.with_runtime(scene, ProfileScriptRuntime::advance_camera_tracking);
        clock.stop(Stage::Lua, started);
        self.engine.publish();
        self.frame_counter += 1;
    }

    /// The device plugged into `port`.
    #[must_use]
    pub fn port_type(&self, port: usize) -> ControllerPortType {
        if self.pipeline.in_flight {
            return self.pipeline.ports_away.get(port).copied().unwrap_or_default();
        }
        self.core.port_type(port).unwrap_or_default()
    }

    /// Plugs `kind` into `port`, whatever the scripts ask from here on (a lock of that port,
    /// until [`Self::set_port_locks`] says otherwise).
    pub fn set_port_type(&mut self, port: usize, kind: ControllerPortType) {
        if let Some(lock) = self.input.port_locks.get_mut(port) {
            *lock = Some(kind);
        }
        if self.core.set_port_type(port, kind).is_err() {
            // Only ports 0 and 1 exist; the command model has already checked the number.
        }
    }

    /// Lot CONTROLLER: the device each port holds whatever the profile's scripts ask (`None`
    /// leaves the port to them, a controller while they ask nothing), in force at once
    /// (when a movie ends, for one being recorded or played: its ports are its own).
    pub fn set_port_locks(&mut self, locks: [Option<ControllerPortType>; 2]) {
        self.input.port_locks = locks;
        if self.movie.is_none() {
            self.apply_ports();
        }
    }

    /// What the profile's scripts last asked of the two ports (`Setting:SetInputType`), none
    /// while they asked nothing.
    #[must_use]
    pub const fn script_ports(&self) -> Option<[ControllerPortType; 2]> {
        self.input.script_ports
    }

    /// Plugs into the core the device each port is to hold.
    fn apply_ports(&mut self) {
        for (port, kind) in self.input.ports().into_iter().enumerate() {
            if self.core.set_port_type(port, kind).is_err() {
                // Both ports exist.
            }
        }
    }

    /// The Zapper aim offset the scripts set.
    #[must_use]
    pub fn zapper_offset(&self) -> Vec3 {
        self.input.zapper_offset
    }

    /// Sets the Zapper aim offset, as a profile's script does.
    pub fn set_zapper_offset(&mut self, offset: Vec3) {
        self.input.zapper_offset = offset;
    }

    /// The list of tiles to draw for the published frame.
    pub fn build_draw_list(&mut self) -> &FrameDrawList {
        self.engine.build_draw_list()
    }

    /// The 3D objects that have been undrawable for the whole window of AMD-051 REQ-E3D-646,
    /// each once. Empty on every frame of a healthy profile.
    pub fn take_late_objects(&mut self) -> Vec<zax_engine3d::instance::InstanceRef> {
        self.engine.take_late_objects()
    }

    /// Whether the game is played flat.
    #[must_use]
    pub fn two_dimensional_mode(&self) -> bool {
        self.engine.two_dimensional_mode
    }

    /// Lot FRAME-BLEND: keeps the palette entries of the picture just kept.
    fn keep_entries(&mut self) {
        keep_entry_frames(&self.core, &mut self.pipeline.kept_entries);
    }

    /// Lot FRAME-BLEND: the palette entry of each pixel of the picture
    /// [`GameSession::copy_nes_picture`] copies and the palette it was shown with, when the core
    /// tags them (`NesCore::set_entry_tags`).
    #[must_use]
    pub fn picture_entries(&self) -> Option<crate::frame_blend::EntryFrames<'_>> {
        let frames = if self.shows_kept_picture() {
            let kept = &self.pipeline.kept_entries;
            crate::frame_blend::EntryFrames {
                entries: &kept.entries,
                palettes: kept.palettes,
                previous_entries: &kept.previous_entries,
                partner_pixels: &kept.partner_pixels,
                partner_palette: kept.partner_palette,
            }
        } else {
            let core = self.core.zaxnes()?;
            let (entries, palettes) = core.pixel_entries();
            let (_, previous_entries) = core.previous_entry_frame();
            let (partner_pixels, partner_palette) = core.entry_partners();
            crate::frame_blend::EntryFrames {
                entries,
                palettes,
                previous_entries,
                partner_pixels,
                partner_palette,
            }
        };
        (!frames.entries.is_empty()).then_some(frames)
    }

    /// Whether the display reads the picture kept in the pipeline rather than the core's: while
    /// a frame runs on the emulation thread or waits to be converted, and while a frame run in
    /// real-time slices is in progress (lot FIDPLUS-B).
    fn shows_kept_picture(&self) -> bool {
        self.pipeline.in_flight || self.pipeline.pending.is_some() || self.core.frame_in_progress()
    }

    /// Keeps the core's picture of the frame that just ended (and its emphasis, phase, smooth
    /// scrolling shift and motion, steady sprites) for the display.
    fn keep_picture(&mut self) {
        self.pipeline.picture_height = self.core.wide_picture_into(&mut self.pipeline.picture);
        self.keep_entries();
        self.core
            .wide_emphasis_into(&mut self.pipeline.picture_emphasis);
        self.pipeline.video_phase = self.core.video_phase();
        self.pipeline.picture_shift = self.core.picture_shift();
        self.pipeline.picture_motion = self.core.picture_motion();
        self.core
            .split_steady_sprites(&mut self.pipeline.picture, &mut self.pipeline.overlay);
    }

    /// Copies the core's indexed picture (256 x 240, larger with widescreen margins) into
    /// `destination`; returns its rows.
    pub fn copy_nes_picture(&self, destination: &mut Vec<u8>) -> usize {
        destination.clear();
        if self.shows_kept_picture() {
            destination.extend_from_slice(&self.pipeline.picture);
            self.pipeline.picture_height
        } else {
            self.core.wide_picture_into(destination)
        }
    }

    /// Lot SBS: which eye the field the core just ran is for, while a Famicom 3D System game
    /// alternates its eyes: `Some(true)` for the right one; `None` for every other game.
    #[must_use]
    pub fn stereo_eye(&self) -> Option<bool> {
        self.stereo.newest_eye()
    }

    /// [`GameSession::copy_nes_picture`] with the sprites the experimental smooth scrolling draws
    /// apart moved to `overlay` ([`NesCore::split_steady_sprites`]; empty without them).
    pub fn copy_nes_picture_layers(
        &self,
        destination: &mut Vec<u8>,
        overlay: &mut Vec<u8>,
    ) -> usize {
        if self.shows_kept_picture() {
            overlay.clear();
            overlay.extend_from_slice(&self.pipeline.overlay);
            return self.copy_nes_picture(destination);
        }
        let height = self.copy_nes_picture(destination);
        self.core.split_steady_sprites(destination, overlay);
        height
    }

    /// Lot HD-PACK: the tile records of the picture [`GameSession::copy_nes_picture`] copies,
    /// into `records`, and its PPU palette.
    pub fn copy_picture_records(&self, records: &mut Vec<TileRecord>) -> [u8; 32] {
        records.clear();
        if self.shows_kept_picture() {
            records.extend_from_slice(&self.batch_records);
            self.batch_palette
        } else {
            let batch = self.core.frame_batch();
            records.extend_from_slice(batch.records);
            batch.palette
        }
    }

    /// The colour emphasis of the picture [`GameSession::copy_nes_picture`] copies, into
    /// `destination`; empty for a frame without any (lot FIDPLUS-D2b).
    pub fn copy_nes_emphasis(&self, destination: &mut Vec<u8>) {
        if self.shows_kept_picture() {
            destination.clear();
            destination.extend_from_slice(&self.pipeline.picture_emphasis);
        } else {
            self.core.wide_emphasis_into(destination);
        }
    }

    /// NES20DB step 7b: the VT chip's colour frame of the picture [`GameSession::copy_nes_picture`]
    /// copies, `None` for a kept picture (its colours are the index picture's then).
    #[must_use]
    pub fn nes_vt_colors(&self) -> Option<&[u32]> {
        if self.shows_kept_picture() {
            None
        } else {
            self.core.vt_colors()
        }
    }

    /// The subcarrier phase of the picture [`GameSession::copy_nes_picture`] copies.
    #[must_use]
    pub fn nes_video_phase(&self) -> usize {
        if self.shows_kept_picture() {
            self.pipeline.video_phase
        } else {
            self.core.video_phase()
        }
    }

    /// The experimental smooth scrolling's shift of the picture [`GameSession::copy_nes_picture`]
    /// copies ([`NesCore::picture_shift`]).
    #[must_use]
    pub fn nes_picture_shift(&self) -> Option<(f32, i32, i32)> {
        if self.shows_kept_picture() {
            self.pipeline.picture_shift
        } else {
            self.core.picture_shift()
        }
    }

    /// The camera motion to the next frame of the picture [`GameSession::copy_nes_picture`]
    /// copies ([`NesCore::picture_motion`]).
    #[must_use]
    pub fn nes_picture_motion(&self) -> Option<f32> {
        if self.shows_kept_picture() {
            self.pipeline.picture_motion
        } else {
            self.core.picture_motion()
        }
    }

    /// The smooth scrolling of the frame the 3D scene shows ([`SmoothFrame`]).
    #[must_use]
    pub const fn published_smooth(&self) -> &SmoothFrame {
        &self.smooth_published
    }

    /// The camera the core's last picture shows ([`NesCore::picture_camera`]), for a debug log.
    #[must_use]
    pub fn nes_picture_camera(&self) -> Option<f64> {
        self.core.picture_camera()
    }

    /// The shape the subjective camera follows.
    #[must_use]
    pub fn followed_shape(&self) -> Option<zax_engine3d::frame::ShapeId> {
        self.runtime().and_then(ProfileScriptRuntime::fpv_shape)
    }

    /// The colour of the first palette entry of the newest frame, behind the NES picture.
    #[must_use]
    pub fn nes_background_color(&self) -> Rgb24 {
        // With the 3D paused (`emu.pause_3d_in_2d`) no frame is converted: the core's own
        // backdrop, not the last converted frame's (grey around a game started in 2D, or after
        // its widescreen was turned off). A profile whose scripts reach into the core is still
        // converted while paused (`convert_batch_lent`): its frames hold the colour, the core's
        // snapshot not (a grey sky in SMB3's 2D on a handheld). The kept frame's palette comes
        // first: the core may be on its own thread, its copy here not the frame's. An engine with
        // no Zaxnes PPU gives its frame's palette.
        if self.paused_3d && self.pipeline.ahead_allowed {
            let backdrop = self.skipped_batch.as_ref().map_or_else(
                || {
                    self.core.ppu().map_or_else(
                        || self.core.frame_batch().palette[0],
                        |ppu| ppu.snapshot_palette()[0],
                    )
                },
                |((palette, _), ..)| palette[0],
            ) & 0x3F;
            return zax_engine3d::palette::nes_color(usize::from(backdrop));
        }
        let state = self.engine.state();
        state
            .published_frame()
            .unwrap_or_else(|| state.converting_frame())
            .palette()
            .color(0)
            .unwrap_or_default()
    }

    /// Emulated time of the newest frame, in seconds.
    #[must_use]
    pub fn emulated_time(&self) -> f32 {
        let state = self.engine.state();
        state
            .published_frame()
            .unwrap_or_else(|| state.converting_frame())
            .time()
    }

    /// Switches the meshing algorithm; the geometry is rebuilt (REQ-LOOP-024).
    pub fn set_render_algorithm(
        &mut self,
        model: &mut SettingsModel,
        scene: &mut SceneState,
        algorithm: RenderAlgorithm,
    ) {
        self.lend(model, scene, |session, scene| {
            session.scripted(scene, |engine| engine.set_render_algorithm(algorithm));
        });
    }

    /// Mirrors the settings changed since the last call into the engine, and reports what the
    /// scripts and the model changed.
    pub fn sync_settings(
        &mut self,
        model: &mut SettingsModel,
        scene: &mut SceneState,
    ) -> Vec<SessionEvent> {
        self.lend(model, scene, |_, _| ());
        self.events.try_iter().collect()
    }

    /// The events the scripts raised since the last call.
    pub fn take_events(&mut self) -> Vec<SessionEvent> {
        self.events.try_iter().collect()
    }

    /// Ends the game and drops the session.
    pub fn dispose(mut self, model: &mut SettingsModel, scene: &mut SceneState) {
        self.end(model, scene);
    }
}

// The pipelined frames (`emu.pipeline`) lend the session, the settings and the scene to the
// conversion thread for the length of a frame.
const _: fn() = || {
    fn send<T: Send>() {}
    send::<GameSession>();
    send::<SettingsModel>();
    send::<SceneState>();
};

#[cfg(test)]
mod tests {
    use zax_profiles::script::ProfileScript;

    use super::*;

    fn profile(sources: &[&str]) -> GameProfile {
        GameProfile {
            scripts: sources
                .iter()
                .map(|source| ProfileScript {
                    source: Some((*source).to_owned()),
                    ..ProfileScript::default()
                })
                .collect(),
            ..GameProfile::default()
        }
    }

    #[test]
    fn only_scripts_that_leave_the_core_alone_run_ahead() {
        assert!(scripts_leave_the_core_alone(&GameProfile::default()));
        assert!(scripts_leave_the_core_alone(&profile(&[
            "function UpdateS() shape.Offset.z = 2 end"
        ])));
        // `ReadMem` reads the copy of the RAM taken when the frame came back.
        assert!(scripts_leave_the_core_alone(&profile(&[
            "function Update() local lane = Script:ReadMem(0x70) end"
        ])));
        for member in CORE_MEMBERS {
            let source = format!("function Update() local v = Script.{member} end");
            assert!(
                !scripts_leave_the_core_alone(&profile(&["function Start() end", &source])),
                "{member}"
            );
        }
    }

    /// Q-103: of the six members of the "emulation ahead" rule, the two that **change** the core
    /// force the run-ahead to 0; the three read-only ones and the input hook do not.
    #[test]
    fn only_the_members_that_change_the_core_force_the_run_ahead_to_zero() {
        assert!(!scripts_change_the_core(&GameProfile::default()));
        assert!(!scripts_change_the_core(&profile(&[
            "function Update() local lane = Script:ReadMem(0x70) end"
        ])));
        for member in CORE_MEMBERS {
            let source = format!("function Update() local v = Script.{member} end");
            let changes = scripts_change_the_core(&profile(&["function Start() end", &source]));
            assert_eq!(CORE_CHANGING_MEMBERS.contains(&member), changes, "{member}");
        }
        // One script of the profile is enough, and `WriteMem` from a frame hook is the case the
        // ticket is about.
        assert!(scripts_change_the_core(&profile(&[
            "function UpdateS() shape.Offset.z = 2 end",
            "function Update() Script:WriteMem(0x75A, 5) end",
        ])));
    }
}

/// Lot FRAME-BLEND: the palette entries of the picture the pipeline keeps, and the frame before
/// ([`crate::frame_blend::EntryFrames`]), copied from the core with it.
#[derive(Debug, Default)]
struct KeptEntries {
    entries: Vec<u8>,
    palettes: [[u8; 32]; 2],
    previous_entries: Vec<u8>,
    partner_pixels: Vec<u8>,
    partner_palette: [u8; 32],
}

/// Copies the core's [`KeptEntries`] into `kept`.
fn keep_entry_frames(core: &crate::emulation::engine_handle::EngineHandle, kept: &mut KeptEntries) {
    kept.entries.clear();
    kept.previous_entries.clear();
    kept.partner_pixels.clear();
    if let Some(core) = core.zaxnes() {
        let (entries, palettes) = core.pixel_entries();
        kept.entries.extend_from_slice(entries);
        kept.palettes = palettes;
        kept.previous_entries
            .extend_from_slice(core.previous_entry_frame().1);
        let (partners, palette) = core.entry_partners();
        kept.partner_pixels.extend_from_slice(partners);
        kept.partner_palette = palette;
    }
}
