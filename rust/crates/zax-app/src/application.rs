//! The application: the window, the loop that samples the input, runs the host, draws the
//! scene and pumps the audio (SPEC-07, SPEC-06 §3.13). The interface plugs in through
//! [`ApplicationUi`].

use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, Instant};

use sdl2::event::{Event, WindowEvent};
use time::OffsetDateTime;
use zax_engine3d::draw_list::FrameDrawList;
use zax_engine3d::frame::ConversionFrame;
use zax_nes::ppu::SpriteLimit;
use zax_platform::audio::PREFERRED_SAMPLE_RATE;
use zax_platform::framebuffer::{self, OffscreenFramebuffer};
use zax_platform::icon;
use zax_platform::input::sdl::SdlInput;
use zax_platform::pacing::DisplayPacingState;
use zax_platform::WindowGraphics;
use zax_platform::{
    AudioOutput, ClassicAudioOutput, HostWindow, HostWindowSettings, PlatformError,
};
use zax_profiles::catalogue::ProfileImportOutcome;
use zax_profiles::format;
use zax_render::assets::{NeutralSceneAssets, SceneAssets};
use zax_render::controls;
use zax_render::scene::{SceneFrame, SceneState};
use zax_render::sync::GpuFrameQueue;
use zax_render::SceneRenderer;
use zax_settings::catalogue::SettingId;
use zax_settings::model::SettingsModel;
use zax_settings::values::SettingValue;

use crate::app_log;
use crate::app_options::AppOptions;
use crate::audio::audio_assets::AudioAssets;
use crate::audio::stream::{self as audio_stream, AudioLink, AudioStream, ProgramWriter};
use crate::audio::synth_audio_library::SynthAudioLibrary;
use crate::audio::{AudioMixer, TrackRandom, UiAudioLibrary};
use crate::demo_game;
use crate::editor_mode;
use crate::emulation::commands::{Command, CommandArgs};
use crate::emulation::emulation_state::EmulationState;
use crate::emulation::frame_pacer::CatchUp;
use crate::emulation::game_catalog::GameCatalog;
use crate::emulation::host::{
    DeferredParts, EditorRequest, EmulationHost, EmulationHostOptions, HostEvent,
};
use crate::emulation::video_pacing::{VideoPacing, VideoPacingRequest};
use crate::frame_profiler::{self, FrameProfiler, Stage, StageClock, Thread};
use crate::frame_rate_counter::FrameRateCounter;
use crate::game_session::GameSession;
use crate::graphics::{Backend, Graphics, SceneView, StereoLayout, StereoPicture};
use crate::input::cursor_auto_hide::CursorAutoHide;
use crate::input::input_action::to_camera_actions;
use crate::input::{routing, DesktopInputSource, DeviceRefs, InputSnapshot};
use crate::library_game_catalog::LibraryGameCatalog;
use crate::persistence::app_settings::{AppSettings, AppSettingsMut as _};
use crate::persistence::command_line_settings;
use crate::persistence::input_binding_store::FileInputBindingStore;
use crate::persistence::save_slots;
use crate::persistence::settings_store::SettingsStore;
use crate::pipeline::{PipelineGovernor, PipelineMode};
use crate::render_scaling;
use crate::render_skip;
use crate::scene_script_bridge::{self, ConsoleScriptLog};
use crate::ui::debug_overlay::DebugInfo;
use crate::ui::frontend::{ImguiFrontend, Sizes, UiGraphics};
use crate::ui::handheld;
use crate::ui::strings::{self, UiLanguage};
use crate::ui::zax_ui::{UiEffect, UiFrame};
use crate::user_data_paths::UserDataPaths;
use crate::{neutral_assets, persistence::input_binding_store::InputBindingStore as _};

/// The host the application runs: over the library, with the offscreen picture of the scene as
/// its view of the game.
pub type AppHost = EmulationHost<LibraryGameCatalog, SceneView>;

/// The folder of the user data where the linked shader programs are kept.
const SHADER_CACHE_FOLDER: &str = "shader-cache";

/// How long before the refresh the real-time pad stops running the machine, so the swap is not
/// missed (lot FIDPLUS-B step 5).
const REALTIME_MARGIN: Duration = Duration::from_micros(2500);

/// Lot CONTROLLER P3: the pads found during the first displayed frames of the program are the
/// ones already plugged in when it started; they are given their players without a notice.
const PADS_AT_START_FRAMES: u64 = 120;

/// The window of AMD-051 REQ-E3D-646, as the diagnostic line states it: a late object has not
/// been drawable for this many emulated frames.
#[allow(clippy::cast_sign_loss)] // A positive constant of the specification.
const LATE_OBJECT_FRAMES_REPORTED: u32 = zax_engine3d::draw_list::LATE_OBJECT_FRAMES as u32;

/// Whether the window opens in full screen: the persisted choice, or always on a handheld,
/// except for smoke runs and screenshot runs.
#[must_use]
pub const fn should_open_fullscreen(options: &AppOptions, persisted: bool) -> bool {
    // Web build: the page is the window; SDL's full screen there would size the drawing for the
    // whole screen while the page shows the canvas at its own size.
    (persisted || options.handheld)
        && !options.smoke_test
        && options.ui_shot_directory.is_none()
        && !cfg!(target_os = "emscripten")
}

/// What the window's pacing should be: the settings, except that a smoke run is not paced by
/// the display's refresh rate.
#[must_use]
pub fn pacing_request(options: &AppOptions, model: &SettingsModel) -> VideoPacingRequest {
    if options.smoke_test {
        VideoPacingRequest {
            vsync: options.vsync.unwrap_or(0),
            target_frame_rate: 0,
        }
    } else {
        VideoPacingRequest {
            vsync: model.vsync(),
            target_frame_rate: model.frame_rate(),
        }
    }
}

/// The library entry the command line asks to start: a profile file that is in the library, an
/// identifier or title, a unique title prefix; "2D Mode" otherwise.
pub fn resolve_startup_game(
    options: &AppOptions,
    catalog: &LibraryGameCatalog,
    paths: &UserDataPaths,
    log: &dyn Fn(&str),
) -> Option<String> {
    let library = catalog.library();
    let mut request = options
        .profile
        .as_deref()
        .filter(|request| !request.trim().is_empty());
    if let Some(file) = request.filter(|request| Path::new(request).is_file()) {
        let id = std::fs::read(file)
            .ok()
            .and_then(|bytes| format::load(&bytes, None, Some(file)).ok())
            .and_then(|document| document.profile.id);
        if let Some(matched) = id.as_deref().and_then(|id| library.find(id)) {
            return Some(matched.id().to_owned());
        }
        log(&format!(
            "the profile '{file}' is not in the library; copy it into '{}' to play it. \
             Falling back to 2D Mode.",
            paths.profiles_directory.display()
        ));
        request = None;
    }
    if let Some(request) = request {
        let wanted = request.to_lowercase();
        if let Some(entry) = library.entries().iter().find(|entry| {
            entry.id().to_lowercase() == wanted || entry.display_title().to_lowercase() == wanted
        }) {
            return Some(entry.id().to_owned());
        }
        let mut matches = library
            .entries()
            .iter()
            .filter(|entry| entry.display_title().to_lowercase().starts_with(&wanted));
        match (matches.next(), matches.next()) {
            (Some(_), Some(_)) => {
                log(&format!(
                    "'{request}' matches several games; use the exact title."
                ));
                return catalog.two_dimensional_mode_id();
            }
            (Some(unique), None) => return Some(unique.id().to_owned()),
            _ => log(&format!(
                "no game matches '{request}'. Use --list-profiles to see the titles."
            )),
        }
    }
    catalog.two_dimensional_mode_id()
}

fn log(message: &str) {
    app_log::line(&format!("Zaxnes: {message}"));
}

/// Where the editor mode stands (`editor_mode.rs`).
#[derive(Debug, Clone, Copy)]
struct EditorState {
    /// Whether it is on.
    on: bool,
    /// Whether the setting was read once (the start does not make a profile by itself).
    checked: bool,
    /// Whether a game on a generic entry is to get a blank Lua profile once it runs.
    wants_project: bool,
}

/// The windowed application.
pub struct ZaxApplication {
    options: AppOptions,
}

impl ZaxApplication {
    /// Creates the application for one run.
    #[must_use]
    pub const fn new(options: AppOptions) -> Self {
        Self { options }
    }

    /// Runs the application to the end and returns the exit code (0 for success).
    #[must_use]
    pub fn run(self) -> i32 {
        match self.run_inner() {
            Ok(code) => code,
            Err(message) => {
                app_log::error(&message);
                1
            }
        }
    }

    fn run_inner(&self) -> Result<i32, String> {
        let mut running = Running::build(&self.options)?;
        // Web build: the browser drives the frames (one per display refresh) and the loop
        // never returns to here.
        #[cfg(target_os = "emscripten")]
        zax_platform::web::run_main_loop(move || match running.frame() {
            Ok(go_on) => go_on,
            Err(message) => {
                app_log::error(&message);
                false
            }
        });
        #[cfg(not(target_os = "emscripten"))]
        {
            while running.frame()? {}
            Ok(running.finish())
        }
    }
}

/// Everything a run owns once the window is open.
struct Running {
    options: AppOptions,
    ui: ImguiFrontend,
    // Field order is drop order: the renderer and the host (whose view is the scene picture)
    // go before the window, whose GL context or wgpu device they were made on.
    graphics: Graphics,
    /// Bounds the rendered frames the GPU keeps waiting for display (AMD-052 REQ-LOOP-077),
    /// `None` outside the OpenGL renderer and on a handheld at the default depth (see
    /// [`Running::bound_gpu_queue`]).
    gpu_queue: Option<GpuFrameQueue>,
    input: SdlInput,
    source: DesktopInputSource,
    /// The output that is open and what the main thread needs of it (AUDIO-2). It stands before
    /// `host` in the field order on purpose: dropping it closes the device, which must happen
    /// before the mixer and the core it reads go away.
    audio: AudioPath,
    /// Lot MIC: the machine's microphone, open while the player has it hear for the Famicom's.
    microphone: MicrophoneListening,
    host: AppHost,
    window: HostWindow,
    pacing: VideoPacing,
    counter: FrameRateCounter,
    cursor: CursorAutoHide,
    /// The pointer is hidden in full screen and a Zapper of the game aims with it: its sight
    /// is drawn in its place (owner request, 2026-12-09).
    pointer_crosshair: bool,
    /// Lot KEYBOARDS: Scroll Lock was down last frame (it switches the typing mode).
    scroll_lock_down: bool,
    state: RunState,
    last: Instant,
    /// When the import folder was last looked at (`import_folder.rs`), once a second.
    import_checked: Option<Instant>,
    /// The frame profiler (`ui.profiler`, or `ZAXNES_PROFILE=1`) and the clock of the loop's
    /// stages.
    profiler: Option<FrameProfiler>,
    clock: StageClock,
    /// The displayed and emulated frames counted since `rate_since`, logged every 5 s.
    rate_count: (u32, u32),
    rate_since: Instant,
    /// The pipelined frames (`emu.pipeline`).
    pipeline: Pipelined,
    /// The automatic resolution (`video.dynamic_resolution`).
    resolution: AutomaticResolution,
    /// The save state slot `-slot=<n>` (AMD-053 REQ-UI-213) or `--load-state` asks for, until the
    /// game accepts the load: `"1"` to `"36"` or `"quick"`.
    pending_state_load: Option<String>,
    /// When the audio counters were last written to the log.
    audio_logged_at: Instant,
    /// The MCP server of the editor (`--mcp`, the editor mode), off by default.
    mcp: Option<crate::mcp::McpBridge>,
    /// The editor mode (`editor_mode.rs`): whether it is on, and whether it is to make a blank
    /// Lua profile for the game once one runs.
    editor: EditorState,
}

/// Lot MIC: the machine's microphone, open while asked for; why it could not open, until the
/// player asks again.
#[derive(Default)]
struct MicrophoneListening {
    input: Option<zax_platform::MicrophoneInput>,
    error: Option<String>,
    wanted: bool,
}

/// The state of the automatic resolution between two displayed frames.
#[derive(Default)]
struct AutomaticResolution {
    governor: render_scaling::AutomaticScale,
    /// Whether it is in force: the setting is on, the render method scales the view, the
    /// renderer is the OpenGL one and the frames have a pace to keep.
    active: bool,
    /// When the frame before began and how long its work before the swap took: its outcome is
    /// known once the next one begins.
    previous: Option<(Instant, Duration)>,
    /// The profiler's window: the lowest and highest scale, and the frames late because of the
    /// drawing and because of the work.
    window: Option<(f32, f32, u32, u32)>,
}

/// The state of the pipelined frames between two displayed frames.
#[derive(Default)]
struct Pipelined {
    /// Whether the next frame is pipelined.
    governor: PipelineGovernor,
    /// The list a pipelined frame draws while the next one is built.
    displayed: FrameDrawList,
    /// Whether the engine holds a list newer than `displayed` (built by the last conversion or
    /// drawn by the direct path), which the next pipelined frame takes.
    list_waiting: bool,
}

impl Running {
    #[allow(clippy::too_many_lines)] // The start-up sequence, in its order.
    fn build(options: &AppOptions) -> Result<Self, String> {
        let asset_root = neutral_assets::locate(options.asset_root.as_deref().map(Path::new));
        let paths = resolve_user_data(options);
        let (store, mut model) = load_settings(options, &paths);
        let demo_rom = install_demo_game(&paths, &model);
        let coin_rom = install_accuracy_coin(&paths, &model);
        install_bundled_profiles(&paths);
        // Web build: which profiles are the program's own, not the player's.
        let shipped: Vec<&str> = std::iter::once(crate::demo_game::PROFILE_NAME)
            .chain(
                crate::bundled_profiles::PROFILES
                    .iter()
                    .map(|(name, _)| *name),
            )
            .collect();
        crate::web_bridge::report_shipped_profiles(&shipped);
        #[cfg(feature = "shaders")]
        install_shader_pack(&paths);
        let mut catalog = LibraryGameCatalog::open(asset_root.as_deref(), &paths, Box::new(log));
        if let Some(rom) = demo_rom {
            catalog.set_rom_path(demo_game::PROFILE_ID, &rom.to_string_lossy());
        }
        if let Some(rom) = options
            .rom_path
            .as_deref()
            .filter(|rom| !Path::new(rom).is_file())
        {
            return Err(format!("Zaxnes: the ROM '{rom}' does not exist."));
        }
        let startup_game = resolve_startup_game(options, &catalog, &paths, &log);
        let mut scene = SceneState::default();
        publish_settings_to_scene(&model, &mut scene);

        let request = pacing_request(options, &model);
        let window_settings = HostWindowSettings {
            title: "Zaxnes".to_owned(),
            width: options.width,
            height: options.height,
            vsync: request.vsync,
            target_frame_rate: request.target_frame_rate,
            fullscreen: should_open_fullscreen(options, model.fullscreen()),
            graphics: WindowGraphics::Gl,
        };
        let mut window = open_window(options, &model, &window_settings)?;
        // The display's refresh rate, which `video.frame_rate` Auto and the vsync's derived rates
        // read (60 until it is known).
        if let Some(rate) = window.refresh_rate() {
            model.set_display_refresh_rate(rate);
        }
        if options.smoke_test {
            println!("{}", smoke_banner(options));
        }
        log_window_icon(&mut window);
        let (renderer_name, version) = log_display(&window);
        let request_options = options.clone();
        let mut pacing = VideoPacing::new(
            Some(Box::new(move |model| {
                pacing_request(&request_options, model)
            })),
            Some(Box::new(log)),
        );
        let pacing_state = pacing.apply(&mut window, &model);
        // The screen's orientation (Android, owner request).
        window.set_orientation(orientation_of(&model));
        let profiling = frame_profiler::requested_by_environment()
            || model.get(SettingId::UiProfiler).as_bool();
        if profiling {
            log_profiler_startup(
                &model,
                pacing_state,
                options.catch_up.unwrap_or_else(|| {
                    CatchUp::from_setting(model.get(SettingId::EmuCatchUp).as_int())
                }),
                group_draws(options),
                separate_core(options),
                model.get(SettingId::EmuLuaSmoothGc).as_bool(),
            );
        }
        let (width, height) = window.drawable_size();
        // The host owns the picture of the scene: it reads it back for the thumbnails whenever
        // the game pauses, and the loop draws into it through the host.
        let (graphics, view) = open_graphics(
            &window,
            asset_root.as_deref(),
            &paths,
            group_draws(options),
            (to_i32(width), to_i32(height)),
        )?;
        let input = SdlInput::new(window.sdl()).map_err(|error| error.to_string())?;
        let mut bindings_store = FileInputBindingStore::new(paths.clone(), OffsetDateTime::now_utc);
        let mut bindings = load_bindings(&mut bindings_store, options.handheld);
        // Lot CONTROLLER: the single Zapper of the former settings becomes the Zapper of port 2,
        // once (the file then holds its Zappers).
        if migrate_former_zapper(&mut bindings, store.retired_settings()) {
            use crate::persistence::input_binding_store::InputBindingStore;
            bindings_store.save(&bindings);
        }
        let source = DesktopInputSource::new(bindings, Box::new(bindings_store));

        // AUDIO-2: which output opens is read here, once. `attach_audio` is what reads the
        // setting again, and only when the options window changes it.
        let classic_audio = model.classic_audio_output();
        let latency_ms = model.audio_latency_ms();
        let OpenedAudio {
            path: audio,
            sample_rate,
            link,
        } = open_audio(options, window.sdl(), latency_ms, classic_audio);
        let classic_audio = audio.is_classic();
        let parts = HostParts {
            paths: &paths,
            model,
            scene,
            catalog,
            store,
            asset_root: asset_root.as_deref(),
            sample_rate,
            audio: link,
            classic_audio,
            view,
            suspend_resume: options.no_resume,
            emu_stats: options.emu_stats,
            tile_cache: !options.no_tile_cache,
        };
        let mut host = build_host(parts);
        // Web build: the test cartridge plays on the "Faithful" preset's emulation, written once
        // with the ROM (the player's own changes to it are kept after).
        if let Some(rom) = coin_rom {
            host.set_game_options(&rom.to_string_lossy(), crate::accuracy_coin::options());
        }
        // REQ-UI-213: a value the command line could not use is logged, never refused.
        for notice in &options.notices {
            log(notice);
        }
        host.set_profiling(profiling);
        configure_pacing(&mut host, options);
        // The game in 2D (the "2D Mode" profile, F11) is seen head on and fills the height of the
        // view, not through the 3D camera (owner request); the console mode does the same.
        host.scene_mut().picture_head_on = true;
        report_startup_problems(&mut host, &paths);
        start_game_from_command_line(&mut host, options, startup_game.as_deref());
        let ui_graphics = match &graphics {
            Graphics::Gl { gl, .. } => UiGraphics::Gl(gl),
            #[cfg(feature = "wgpu")]
            Graphics::Wgpu(_) => UiGraphics::Wgpu(
                window
                    .wgpu_mut()
                    .ok_or("the wgpu renderer has no wgpu window")?,
            ),
        };
        // The editor's pens come with its MCP server (EDITOR-1).
        host.annotations_mut().enabled = options.mcp_port.is_some();
        if options.editor {
            host.update_settings(|model| model.set_editor_mode(true));
        }
        // The interface is sized by the screen's shorter side, its height in landscape (owner
        // request: a phone held upright keeps the sizes it has on its side, and its baked fonts).
        let mut ui = ImguiFrontend::new(ui_graphics, &host, options, width.min(height))?;
        ui.set_clipboard(window.clipboard());
        // REQ-LOOP-077 is presentation, so it only exists for the renderer that presents here.
        let gpu_queue = match &graphics {
            Graphics::Gl { gl, .. } => Some(GpuFrameQueue::new(Rc::clone(gl))),
            #[cfg(feature = "wgpu")]
            Graphics::Wgpu(_) => None,
        };
        Ok(Self {
            options: options.clone(),
            ui,
            graphics,
            gpu_queue,
            input,
            source,
            audio,
            microphone: MicrophoneListening::default(),
            host,
            window,
            pacing,
            counter: FrameRateCounter::new(),
            cursor: CursorAutoHide::new(),
            pointer_crosshair: false,
            scroll_lock_down: false,
            state: RunState::new(renderer_name, version),
            last: Instant::now(),
            import_checked: None,
            profiler: profiling.then(|| FrameProfiler::new(Instant::now())),
            clock: StageClock::new(profiling),
            rate_count: (0, 0),
            rate_since: Instant::now(),
            pipeline: Pipelined::default(),
            resolution: AutomaticResolution::default(),
            pending_state_load: options.slot.clone(),
            audio_logged_at: Instant::now(),
            mcp: options
                .mcp_port
                .and_then(|port| match crate::mcp::McpBridge::start(port) {
                    Ok(bridge) => {
                        log(&format!(
                            "MCP server: http://127.0.0.1:{}/mcp",
                            bridge.port()
                        ));
                        Some(bridge)
                    }
                    Err(error) => {
                        log(&format!("MCP server not started on port {port}: {error}"));
                        None
                    }
                }),
            editor: EditorState {
                on: false,
                checked: false,
                wants_project: false,
            },
        })
    }

    /// One displayed frame. Returns false once the application is to close.
    /// Logs the displayed and emulated frame rates every 5 seconds (the display's own rate
    /// seen, for the smooth scrolling between frames), only while the frame profiler is on:
    /// nothing is written in a loop by default (owner request, 2026-12-20).
    fn log_rates(&mut self, emulated: u32) {
        if self.profiler.is_none() {
            // The window starts afresh when the profiler is turned on.
            self.rate_count = (0, 0);
            self.rate_since = Instant::now();
            return;
        }
        self.rate_count.0 += 1;
        self.rate_count.1 += emulated;
        let seconds = self.rate_since.elapsed().as_secs_f64();
        if seconds >= 5.0 {
            let (shown, run) = self.rate_count;
            log(&format!(
                "frame rate: {:.1} displayed, {:.1} emulated per second",
                f64::from(shown) / seconds,
                f64::from(run) / seconds
            ));
            self.rate_count = (0, 0);
            self.rate_since = Instant::now();
        }
    }

    /// The import folder (owner request, 2026-11-20): what waits there is imported, once a
    /// second and never while a game is on the screen; the lists then show the new profiles.
    fn import_waiting_files(&mut self) {
        if self.ui.game_on_screen() && self.host.current_game_id().is_some() {
            return;
        }
        let now = Instant::now();
        // The first look a second after the start: the interface has its language by then, and
        // its notifications say what came of the import in it.
        let Some(checked) = self.import_checked else {
            self.import_checked = Some(now);
            return;
        };
        if now.duration_since(checked).as_secs_f32() < 1.0 {
            return;
        }
        self.import_checked = Some(now);
        // Web build: the page's pages of games changed (one added, one game downloaded).
        let imported = crate::import_folder::process(&mut self.host) > 0;
        if imported | crate::web_bridge::take_games_changed() {
            self.ui.profiles_imported(&self.host);
        }
    }

    #[allow(clippy::too_many_lines)] // One host frame, its steps in their order.
    fn frame(&mut self) -> Result<bool, String> {
        self.follow_the_profiler_setting();
        self.reopen_the_audio_output();
        self.follow_the_editor_setting();
        self.load_the_asked_state();
        // Web build: the ROM the page's dialogue chose, and whether a game is on the screen
        // for the page (it hides its own button then). No-ops elsewhere.
        if let Some(answer) = crate::web_bridge::take_open_answer() {
            // `?profile=` named the 3D profile to play it with: straight into the game.
            let profile = answer
                .profile
                .as_deref()
                .and_then(|wanted| self.host.games().find_profile(wanted));
            match profile {
                Some(game_id) => self.host.launch_rom_with_profile(&answer.path, &game_id),
                None => self
                    .host
                    .enqueue(Command::OpenRom, CommandArgs::of_text(&answer.path)),
            }
        }
        crate::web_bridge::report_playing(self.ui.game_on_screen());
        self.import_waiting_files();
        let frame_begin = self.clock.start();
        let busy_begin = Instant::now();
        let mark = self.clock.start();
        if self.pump_events() || self.state.close_requested {
            return Ok(false);
        }
        self.state.frame_time = self.host.pacer.elapsed_seconds();
        self.host.display_rate = self.display_rate();
        let now = Instant::now();
        let delta = now.duration_since(self.last).as_secs_f64();
        self.last = now;
        self.counter.add(delta);
        self.state.rendered_frames += 1;
        let real = delta.clamp(0.0, 0.25);
        #[allow(clippy::cast_possible_truncation)] // the C# `(float)` of a clamped delta
        let real_f = real as f32;
        self.host.set_modal_window_open(self.ui.is_modal());
        let (width, height) = self.window.drawable_size();
        let (width, height) = (to_i32(width), to_i32(height));
        let mut snapshot = self.sample_input(real_f, width, height);
        // Lot ROB: over the robot, the drag, the wheel and the pinch move its view, not the
        // game's camera.
        if steer_robot(&mut self.ui, &snapshot, &mut self.state) {
            snapshot.pointer_over_ui = true;
        }
        // L3, when nothing else uses it, gives the camera's controls to the robot and back.
        if self.source.free_left_stick_pressed() && self.host.game_rob().is_some() {
            self.host
                .enqueue(Command::ToggleRobotCamera, CommandArgs::default());
        }
        steer_robot_with_camera_controls(&mut self.ui, &self.host, &mut snapshot, real_f);
        handle_camera_input(&mut self.host, &snapshot, real_f, &mut self.state);
        // Owner request, 2026-12-09: in full screen the pointer stays hidden while a game runs
        // and the interface does not need it (a light gun moves it all the time).
        let always_hidden = self.fullscreen_pointer_hidden();
        update_cursor(
            &mut self.cursor,
            &self.host,
            &mut self.input,
            &snapshot,
            (real_f, self.ui.robot_hand_shown(), always_hidden),
        );
        self.clock.stop(Stage::Input, mark);
        let pipelined = self.next_frame_pipelined();
        self.host.defer_conversion = pipelined;
        let mark = self.clock.start();
        // The movie's marks: the view as the player sees it, the strokes over it, taken while the
        // game is paused (before the tick, which may resume it), for the drawing or note to come.
        if self.host.wants_mark_picture() {
            let png = self.mark_picture(width, height);
            self.host.set_mark_picture(png);
        }
        // The frames the real-time pad finished during the last wait are this frame's too.
        let mut emulated =
            self.host.tick(real, &snapshot) + std::mem::take(&mut self.state.carried_frames);
        if self.host.take_screenshot_request() {
            self.save_screenshot(width, height);
        }
        self.announce_game_devices();
        self.log_rates(emulated);
        self.state.emulated_now = emulated;
        self.source.end_sample();
        if let Some(mark) = mark {
            // The emulated frames' own stages are counted apart from the rest of the tick.
            let inner = self.host.take_stage_times();
            self.clock.add(
                Stage::Emulation,
                mark.elapsed().saturating_sub(inner.total()),
            );
            self.clock.merge(&inner);
        }
        // Lot FIDPLUS-D3a (`emu.late_present`): the wait before the refresh comes first, so the
        // picture drawn below is the machine as it stands just before the refresh.
        let late = self.late_present();
        if late {
            let margin = self.late_margin();
            self.run_the_realtime_pad(margin);
            emulated += std::mem::take(&mut self.state.carried_frames);
            self.state.emulated_now = emulated;
        }
        let render_begin = Instant::now();
        let mark = self.clock.start();
        update_scene(&mut self.host, &mut self.state);
        {
            let scene = self.host.scene_mut();
            scene.camera.advance(real_f);
            scene.real_time += real_f;
        }
        self.clock.stop(Stage::Scene, mark);
        forward_events(
            &mut self.host,
            &mut self.ui,
            &mut self.window,
            &mut self.pacing,
        );
        let bounded = self.wait_for_the_gpu_queue();
        let overlap = if pipelined {
            self.draw_pipelined(emulated, width, height, real_f)?
        } else {
            self.draw(emulated, width, height, real_f)?;
            Duration::ZERO
        };
        self.close_the_gpu_queue(bounded);
        self.state.last_render = render_begin.elapsed();
        self.serve_the_editor();
        self.carry_out_ui_effects();
        let mark = self.clock.start();
        pump_audio(&mut self.host, &mut self.audio, real);
        self.clock.stop(Stage::Audio, mark);
        let budget = self.frame_budget();
        self.pipeline
            .governor
            .record(pipelined, busy_begin.elapsed(), overlap, budget);
        self.clock.add_thread(Thread::Main, busy_begin.elapsed());
        if pipelined {
            self.clock.count_pipelined();
        }
        self.follow_the_frames(busy_begin, busy_begin.elapsed());
        if self.host.quit_requested()
            || (self.options.smoke_test
                && smoke_run_is_over(&self.options, &self.host, &self.state))
        {
            if let Some(shot) = self.options.smoke_shot_path.as_deref() {
                self.graphics
                    .capture_window(&self.window, width, height, Path::new(shot));
            }
            return Ok(false);
        }
        if !late {
            self.run_the_realtime_pad(REALTIME_MARGIN);
        }
        let mark = self.clock.start();
        self.window.swap();
        self.clock.stop(Stage::Swap, mark);
        self.state.last_swap = Some(Instant::now());
        let mark = self.clock.start();
        self.window.pace();
        self.clock.stop(Stage::Pacer, mark);
        if let Some(begin) = frame_begin {
            self.end_profiled_frame(begin, emulated);
        }
        Ok(true)
    }

    /// Hands the frame that began at `begin` to the profiler and logs its report when a window
    /// is over: the stages, the threads, then the Lua hooks.
    fn end_profiled_frame(&mut self, begin: Instant, emulated: u32) {
        if self.profiler.is_none() {
            return;
        }
        self.log_audio_counters();
        let Some(profiler) = self.profiler.as_mut() else {
            return;
        };
        let times = self.clock.take();
        if let Some(report) = profiler.end_frame(&times, begin.elapsed(), emulated, Instant::now())
        {
            log(&report);
            log(profiler.thread_report());
            let hooks = self.host.take_lua_hook_times(true);
            log(&frame_profiler::lua_report(
                &hooks,
                profiler.reported_frames(),
            ));
            if let Some(line) = self.resolution_report() {
                log(&line);
            }
        }
    }

    /// Writes the audio counters to the log once a second while the profiler is on (Q-153 §6):
    /// the latency measured against the one asked for, the extremes of the ring's fill over the
    /// last second, the correction in force and the count of droughts.
    fn log_audio_counters(&mut self) {
        let now = Instant::now();
        if now.duration_since(self.audio_logged_at) < Duration::from_secs(1) {
            return;
        }
        self.audio_logged_at = now;
        if let Some(line) = self.host.audio_report() {
            log(&format!("audio  {line}"));
        }
    }

    /// Lot FIDPLUS-B step 5 (`emu.realtime_input`, `docs/design/REALTIME-PACING.md`): the time
    /// the frame would spend waiting for its swap is spent instead reading the pads about every
    /// millisecond and running the machine up to the present, so that it follows the clock and
    /// the game reads a pad at most a millisecond old instead of one sampled once a refresh
    /// (9.3 ms on average, 16 at worst, measured with `padbench`). Stops 2.5 ms before the
    /// refresh is due, so the swap is not missed; nothing to do without a refresh to wait for
    /// (no vsync and no frame cap), when the setting is off or the game is not running.
    fn run_the_realtime_pad(&mut self, margin: Duration) {
        const STEP: Duration = Duration::from_millis(1);
        if !self.host.realtime_slices_active() {
            return;
        }
        let (Some(period), Some(last_swap)) = (self.paced_budget(), self.state.last_swap) else {
            return;
        };
        let Some(deadline) = (last_swap + period).checked_sub(margin) else {
            return;
        };
        while Instant::now() + STEP < deadline {
            std::thread::sleep(STEP);
            if self.pump_events() {
                self.state.close_requested = true;
                return;
            }
            let keyboard = (!self.ui.wants_keyboard())
                .then_some(&self.input.keyboard as &dyn zax_platform::input::KeyboardDevice);
            let (player_one, player_two) = self
                .source
                .sample_players(keyboard, &mut self.input.gamepads);
            self.state.carried_frames += self.host.realtime_slice(player_one, player_two);
        }
    }

    /// Whether `emu.late_present` applies to this frame: on, with the real-time pad running and a
    /// refresh to wait for (lot FIDPLUS-D3a).
    fn late_present(&self) -> bool {
        self.host
            .settings()
            .get(SettingId::EmuLatePresent)
            .as_bool()
            && self.host.realtime_slices_active()
            && self.paced_budget().is_some()
    }

    /// How long before the refresh the late wait ends: the last frame's scene and draw time plus
    /// 2 ms, at least the real-time pad's own margin, at most three quarters of the refresh (a
    /// draw that slow gains nothing from waiting).
    fn late_margin(&self) -> Duration {
        let ceiling = self
            .paced_budget()
            .map_or(Duration::from_millis(12), |period| period.mul_f32(0.75));
        (self.state.last_render + Duration::from_millis(2))
            .clamp(REALTIME_MARGIN, ceiling.max(REALTIME_MARGIN))
    }

    /// Feeds the window's events to the interface and the input layer. Returns whether the
    /// window is closing.
    fn pump_events(&mut self) -> bool {
        let mut closing = false;
        let (ui, input, host) = (&mut self.ui, &mut self.input, &mut self.host);
        self.window.pump_events(|event| {
            ui.handle_event(event);
            input.handle_event(event);
            match event {
                Event::Quit { .. } => closing = true,
                Event::Window {
                    win_event: WindowEvent::FocusLost,
                    ..
                } => host.suspend(),
                Event::Window {
                    win_event: WindowEvent::FocusGained,
                    ..
                } => host.resume_from_suspend(),
                _ => {}
            }
        });
        closing
    }

    /// The view of the game at the window's size with the strokes drawn into it, as a PNG, for a
    /// movie's mark (owner request, 2026-12-26).
    fn mark_picture(&mut self, width: i32, height: i32) -> Option<Vec<u8>> {
        let (Ok(width), Ok(height)) = (u32::try_from(width), u32::try_from(height)) else {
            return None;
        };
        let mut rgb = self
            .host
            .view_mut()
            .and_then(|view| view.capture_rgb(width, height))?;
        self.host.annotations().draw_into(&mut rgb, width, height);
        zax_render::assets::png_image::encode_rgb(width, height, &rgb).ok()
    }

    /// F8 (lot KEYS, `RetroArch`'s screenshot): the view of the game at the window's size, as a PNG
    /// in the `screenshots` folder of the user data, named after the ROM and the time.
    fn save_screenshot(&mut self, width: i32, height: i32) {
        use crate::ui::{keys, strings};
        let (Ok(width), Ok(height)) = (u32::try_from(width), u32::try_from(height)) else {
            return;
        };
        let Some(mut rgb) = self
            .host
            .view_mut()
            .and_then(|view| view.capture_rgb(width, height))
        else {
            return;
        };
        // The drawings over the view are in it, as the player sees them.
        self.host.annotations().draw_into(&mut rgb, width, height);
        let png = zax_render::assets::png_image::encode_rgb(width, height, &rgb);
        let stem = self
            .host
            .current_game_id()
            .and_then(|id| self.host.games().rom_path(id))
            .and_then(|rom| {
                std::path::Path::new(&rom)
                    .file_stem()
                    .map(|stem| stem.to_string_lossy().into_owned())
            })
            .unwrap_or_else(|| "zaxnes".to_owned());
        let now = OffsetDateTime::now_local().unwrap_or_else(|_| OffsetDateTime::now_utc());
        let name = format!(
            "{stem}-{:04}{:02}{:02}-{:02}{:02}{:02}.png",
            now.year(),
            u8::from(now.month()),
            now.day(),
            now.hour(),
            now.minute(),
            now.second()
        );
        let folder = self.host.paths().root.join("screenshots");
        let written = png
            .ok()
            .ok_or_else(|| std::io::Error::other("PNG"))
            .and_then(|bytes| {
                std::fs::create_dir_all(&folder)?;
                crate::user_data_paths::write_atomic(&folder.join(&name), &bytes)
            });
        match written {
            Ok(()) => {
                let text = strings::format(&strings::get(keys::SCREENSHOT_SAVED), &[&name]);
                self.host.notifications.show_normal(&text);
            }
            Err(error) => {
                log(&format!("screenshot {name} not written: {error}"));
                self.host
                    .notifications
                    .show_error(&strings::get(keys::SCREENSHOT_FAILED));
            }
        }
    }

    /// Puts the keyboard layout of the options in force (lot KEYS): the fixed shortcuts follow
    /// it at once, and player one's keys still on the defaults of the layout they were last
    /// brought to move to those of this one, once.
    fn follow_key_layout(&mut self) {
        use crate::input::key_layout::{self, KeyLayout};
        let settings = self.host.settings();
        // Owner, 2026-11-29: the layout is RetroArch's; the player rebinds the shortcuts instead.
        let layout = KeyLayout::RetroArch;
        crate::ui::menu_shortcuts::set_overrides(settings.get(SettingId::UiShortcuts).as_text());
        let applied = KeyLayout::from_value(settings.get(SettingId::UiKeyLayoutApplied).as_int());
        key_layout::set_layout(layout);
        if applied == layout {
            return;
        }
        // A handheld's keyboard is its pad's; its keys are not the desktop's.
        if !self.options.handheld {
            self.source.edit(|bindings, _, _| {
                crate::input::default_bindings::bring_to_layout(
                    bindings.keyboard_mut(0),
                    applied,
                    layout,
                )
            });
        }
        self.host.update_settings(|settings| {
            settings.set(
                SettingId::UiKeyLayoutApplied,
                SettingValue::Enum(layout.value()),
            );
        });
    }

    /// Lot CONTROLLER P3: the devices of the game are announced when it starts and when they
    /// change: its Zapper and what aims it, or that the game expects a gun and the mouse aims.
    fn announce_game_devices(&mut self) {
        let Some(notice) = self.host.take_ports_notice() else {
            return;
        };
        let pads = [0, 1].map(|player| self.source.assigned_pad(player).map(str::to_owned));
        let aims = crate::input::port_notices::zapper_aims(
            notice.plan.zappers(),
            self.source.bindings(),
            &mut self.host.zapper_aimer,
            &self.input.gamepads,
            [pads[0].as_deref(), pads[1].as_deref()],
        );
        if let Some(text) = crate::input::port_notices::ports_notice(&notice.title, &aims) {
            self.host.show_notification(&text, false);
        }
    }

    /// Lot MIC: what the Famicom's microphone hears on this frame: the action held by a player
    /// (L3, the V key), a breath asked for in the in-game menu, a shake of a pad, the machine's
    /// own microphone.
    fn drive_microphone(&mut self, snapshot: &InputSnapshot, real: f32) {
        use crate::input::microphone::{self, MicrophoneMeter, HEARD_SECONDS};
        let config = *self.source.bindings().microphone();
        self.follow_microphone_input(config.voice);
        let shake = zax_platform::input::GamepadHub::devices(&self.input.gamepads)
            .iter()
            .filter_map(|pad| pad.acceleration())
            .map(microphone::shake_of)
            .reduce(f32::max);
        let voice = self
            .microphone
            .input
            .as_ref()
            .map(zax_platform::MicrophoneInput::take_peak);
        self.source.microphone_meter = MicrophoneMeter {
            shake,
            voice,
            voice_error: self.microphone.error.clone(),
        };
        let held = (snapshot.player_one | snapshot.player_two)
            .contains(crate::input::input_action::InputAction::MICROPHONE);
        let Some(session) = self.host.session_mut() else {
            return;
        };
        let shaken = config.shake && shake.is_some_and(|shake| shake >= config.shake_strength);
        let spoken = config.voice && voice.is_some_and(|voice| voice >= config.voice_level);
        if shaken || spoken {
            session.hear(HEARD_SECONDS);
        }
        let heard = session.breathing(real) || held;
        if let Some(ports) = session.core_mut().input_ports_mut() {
            ports.set_microphone(heard);
        }
    }

    /// Lot MIC: opens the machine's microphone when the player asks for it, closes it when
    /// they no longer do. A refusal is kept until they ask again, not retried every frame.
    fn follow_microphone_input(&mut self, wanted: bool) {
        let listening = &mut self.microphone;
        if wanted && !listening.wanted {
            match zax_platform::MicrophoneInput::open(self.window.sdl()) {
                Ok(input) => {
                    listening.input = Some(input);
                    listening.error = None;
                }
                Err(error) => {
                    crate::app_log::line(&format!("Microphone: {error}"));
                    listening.error = Some(error.to_string());
                }
            }
        } else if !wanted && listening.wanted {
            listening.input = None;
            listening.error = None;
        }
        listening.wanted = wanted;
    }

    /// Lot CONTROLLER: the aim of each port's Zapper, as that Zapper is set (the pointer, a
    /// `RawInput` device, a stick), with its triggers; and the expansion port's accessories of
    /// the game in play.
    #[allow(clippy::too_many_lines)] // one pass over every accessory of the frame
    fn sample_zappers(&mut self, snapshot: &mut InputSnapshot, zapper_ports: [bool; 2], real: f32) {
        use crate::input::zapper_aim::AimFrame;
        use crate::input::zapper_config::{ZapperSlot, MOUSE_LEFT, MOUSE_RIGHT};
        // The gun of the game that takes a Bandai Hyper Shot is one, unless the player keeps a
        // plain Zapper: its buttons are then read with player one's.
        let hyper_shot = zapper_ports[1]
            && self.host.expects_hyper_shot()
            && self.source.bindings().zapper(ZapperSlot::Main).hyper_shot;
        // City Patrolman's gun (lot UM6578): the Zapper of port 2 is its aim and trigger.
        let city_patrolman = zapper_ports[1] && self.host.expects_city_patrolman();
        // The Konami Hyper Shot of the games made for it, unless the player keeps the pads.
        let runner =
            self.host.expects_konami_hyper_shot() && self.source.bindings().konami_hyper_shot();
        // The pachinko controller of the games made for it, unless the player keeps the pads.
        let pachinko = self.host.expects_pachinko() && !self.source.bindings().pachinko().off;
        // NES20DB step 7e: ABL Pinball's controller, its plunger pulled as the pachinko lever.
        let abl_pinball = self.host.expects_abl_pinball() && !self.source.bindings().pachinko().off;
        // The box of buttons of the games made for one (Party Tap, Exciting Boxing, mahjong); the
        // network controller's keypad is not on a port (`fns_keypad` below).
        let expected_box = self.host.expected_button_box();
        let network_keypad = expected_box == Some(zax_nes::input::ButtonBox::NetworkController);
        let button_box = expected_box.filter(|_| !network_keypad);
        // The Oeka Kids tablet of the games made for it: its pen is the pointer.
        let tablet = (self.host.expects_tablet() && self.source.bindings().tablet()).then(|| {
            let pixel = self
                .host
                .pixel_under(snapshot.pointer, snapshot.pointer_size);
            let (x, y) = pixel.map_or((-1, -1), |pixel| (pixel.x, pixel.y));
            // MesenCE: the pen touches the tablet below its 48 top lines, its button is the
            // mouse's left one.
            zax_nes::input::Tablet {
                x,
                y,
                touch: pixel.is_some() && y >= 48,
                click: snapshot.left_button,
            }
        });
        if let Some(session) = self.host.session_mut() {
            // Lot FNS-MODEM: the network controller's keypad is read below with the other
            // accessories; unplugged for any other game.
            if !network_keypad {
                if let Some(ports) = session.core_mut().input_ports_mut() {
                    ports.set_fns_keypad(None);
                }
            }
            session.core_mut().set_hyper_shot(hyper_shot);
            session.core_mut().set_city_patrolman(city_patrolman);
            if let Some(ports) = session.core_mut().input_ports_mut() {
                if !runner {
                    ports.set_konami_hyper_shot(None);
                }
                if !pachinko {
                    ports.set_pachinko(None);
                }
                if !abl_pinball {
                    ports.set_abl_pinball(None);
                }
                if button_box.is_none() {
                    ports.set_button_box(None);
                }
                ports.set_tablet(tablet);
            }
        }
        let accessory = self.host.game_accessory();
        let subor_mouse = self.host.subor_mouse().is_some();
        // Lot UM6578: the chip's PS/2 or serial mouse moves as the Super NES mouse does.
        let um6578_mouse = self.host.um6578_ps2().is_some();
        // NES20DB step 8: the BBK computers' PS/2 mouse, the same way.
        let bbk_mouse = self
            .host
            .session()
            .and_then(|session| session.core().zaxnes())
            .is_some_and(zax_nes::NesCore::is_bbk);
        if zapper_ports == [false, false]
            && accessory == crate::emulation::game_ports::Accessory::None
            && !subor_mouse
            && !um6578_mouse
            && !bbk_mouse
            && !runner
            && !pachinko
            && !abl_pinball
            && button_box.is_none()
            && !network_keypad
        {
            if let Some(ports) = self
                .host
                .session_mut()
                .and_then(|session| session.core_mut().input_ports_mut())
            {
                ports.set_accessory(accessory);
            }
            return;
        }
        let pads = [0, 1].map(|player| self.source.assigned_pad(player).map(str::to_owned));
        let keyboard: Option<&dyn zax_platform::input::KeyboardDevice> =
            (!self.source.keyboard_captured_by_ui).then_some(&self.input.keyboard);
        let frame = AimFrame {
            size: snapshot.pointer_size,
            window: Some(self.window.client_rect()),
            hub: &self.input.gamepads,
            player_pads: [pads[0].as_deref(), pads[1].as_deref()],
            keyboard,
            pointer: snapshot.pointer,
            mouse_buttons: (u8::from(snapshot.left_button) << MOUSE_LEFT)
                | (u8::from(snapshot.right_button) << MOUSE_RIGHT),
            cut: self.host.overscan_cut(),
            seconds: real,
            hotkey: self.source.bindings().hotkey_button().control(),
            hotkey_held: self.source.menu_button_held
                && self.source.bindings().hotkey_button() == crate::input::HotkeyButton::Guide,
        };
        self.host.zapper_aimer.begin_frame();
        let bindings = self.source.bindings();
        // Lot FNS-MODEM: the Famicom Network Controller's keypad, its keys as the player bound
        // them (Controls, Other controllers), by default the computer's digits and keypad.
        if network_keypad {
            let held = if self.source.keyboard_captured_by_ui {
                0
            } else {
                self.host.zapper_aimer.box_buttons(
                    bindings.zapper(ZapperSlot::ButtonBoxes),
                    zax_nes::input::ButtonBox::NetworkController,
                    &frame,
                )
            };
            if let Some(ports) = self
                .host
                .session_mut()
                .and_then(|session| session.core_mut().input_ports_mut())
            {
                ports.set_fns_keypad(Some(zax_nes::input::ButtonBox::keypad_word(held)));
            }
        }
        for port in 0..2 {
            if !zapper_ports[port] {
                continue;
            }
            let config = bindings.zapper_of_port(port, zapper_ports);
            let calibration = bindings.gun_calibration(config.calibration_key());
            let mut aim = self
                .host
                .zapper_aimer
                .sample(port, config, calibration, &frame);
            // The pointer hidden in full screen: the system pointer's Zapper shows its sight.
            if config.mode == crate::input::zapper_config::AimMode::System {
                aim.sight = self.pointer_crosshair && config.sight;
            }
            snapshot.zapper_aims[port] = Some(aim);
        }
        if hyper_shot {
            let gun = bindings.zapper(ZapperSlot::Main);
            snapshot.player_one |= self.host.zapper_aimer.gun_buttons(gun, &frame);
        }
        // The Konami Hyper Shot: a button bound to nothing is the player's B or A, which then
        // leaves the pad (owner request: no press counted twice).
        let runner_buttons = runner.then(|| {
            let held = self
                .host
                .zapper_aimer
                .runner_buttons(bindings.zapper(ZapperSlot::KonamiHyperShot), &frame);
            crate::input::accessory_input::runner_word(held, snapshot)
        });
        let pachinko_lever = pachinko.then(|| {
            crate::input::pachinko::lever_of(crate::input::accessory_input::pachinko_pull(
                bindings,
                &mut self.host.zapper_aimer,
                &frame,
            ))
        });
        let abl_plunger = abl_pinball.then(|| {
            zax_nes::input::abl_plunger_of(crate::input::accessory_input::pachinko_pull(
                bindings,
                &mut self.host.zapper_aimer,
                &frame,
            ))
        });
        let box_buttons = button_box.map(|device| {
            let held = self.host.zapper_aimer.box_buttons(
                bindings.zapper(ZapperSlot::ButtonBoxes),
                device,
                &frame,
            );
            (device, held)
        });
        // The paddle, the mouse or the mat of the game in play.
        let (aimer, mut session) = self.host.aimer_and_session();
        if let (Some(buttons), Some(ports)) = (
            box_buttons,
            session
                .as_deref_mut()
                .and_then(|session| session.core_mut().input_ports_mut()),
        ) {
            ports.set_button_box(Some(buttons));
        }
        if let (Some(lever), Some(ports)) = (
            pachinko_lever,
            session
                .as_deref_mut()
                .and_then(|session| session.core_mut().input_ports_mut()),
        ) {
            ports.set_pachinko(Some(lever));
        }
        if let (Some(plunger), Some(ports)) = (
            abl_plunger,
            session
                .as_deref_mut()
                .and_then(|session| session.core_mut().input_ports_mut()),
        ) {
            ports.set_abl_pinball(Some(plunger));
        }
        if let (Some(buttons), Some(ports)) = (
            runner_buttons,
            session
                .as_deref_mut()
                .and_then(|session| session.core_mut().input_ports_mut()),
        ) {
            ports.set_konami_hyper_shot(Some(buttons));
        }
        if um6578_mouse {
            if let Some(session) = session.as_deref_mut() {
                let config = bindings.zapper(ZapperSlot::Mouse);
                let (dx, dy, buttons) = aimer.mouse_motion(config, &frame);
                session.core_mut().move_um6578_mouse(dx, dy, buttons);
            }
        }
        if let Some(ports) = session.and_then(|session| session.core_mut().input_ports_mut()) {
            crate::input::accessory_input::drive(accessory, bindings, aimer, &frame, ports);
            // Lot KEYBOARDS: Subor's mouse moves as the Super NES mouse does (its tab).
            if subor_mouse {
                let config = bindings.zapper(ZapperSlot::Mouse);
                let (dx, dy, buttons) = aimer.mouse_motion(config, &frame);
                ports.move_subor_mouse(dx, dy, buttons);
            }
            if bbk_mouse {
                let config = bindings.zapper(ZapperSlot::Mouse);
                let (dx, dy, buttons) = aimer.mouse_motion(config, &frame);
                ports.move_ps2_mouse(dx, dy, buttons);
            }
        }
        // How far around its aim the game's Zapper sees light: the widest of the ports'.
        let reach = (0..2)
            .filter(|port| zapper_ports[*port])
            .map(|port| bindings.zapper_of_port(port, zapper_ports).light_reach)
            .max()
            .unwrap_or(0);
        if let Some(session) = self.host.session_mut() {
            session.core_mut().set_zapper_reach(reach);
        }
    }

    /// The adapter for four players of the game in play. Players three and four have their
    /// pads while one is plugged, or asked for whatever the game.
    fn follow_four_players(&mut self) -> crate::emulation::game_ports::Multitap {
        use crate::emulation::game_ports::{FourPlayers, Multitap};
        // Lot ROB: and the robot, there or not as the settings have it now.
        self.host.follow_game_rob();
        let wish = self.source.bindings().four_players();
        let multitap = self.host.game_multitap(wish);
        // Forced for every game, or for this one.
        let forced = self
            .host
            .game_ports_choice()
            .four_players
            .unwrap_or(wish == FourPlayers::On);
        self.source.four_players = multitap != Multitap::None || forced;
        multitap
    }

    /// The adapter and its two pads go to the core beside the frame's word, which holds two
    /// players.
    fn send_extra_players(
        &mut self,
        multitap: crate::emulation::game_ports::Multitap,
        snapshot: &InputSnapshot,
    ) {
        use crate::input::input_action::controller_byte;
        let [three, four] = snapshot.extra_players.map(controller_byte);
        if let Some(session) = self.host.session_mut() {
            session
                .core_mut()
                .set_extra_players(multitap, u16::from_le_bytes([three, four]));
        }
    }

    #[allow(clippy::too_many_lines)] // the frame's input, step after step
    fn sample_input(&mut self, real: f32, width: i32, height: i32) -> InputSnapshot {
        // The core comes back from the emulation thread before the accessories are written
        // into it (the tick right after would take it back anyway).
        self.host.bring_core_home();
        self.follow_key_layout();
        // Lot KEYBOARDS: in a Family BASIC game the keyboard types on the Famicom's (Scroll Lock
        // switches it): it then drives neither the players nor the shortcuts.
        let scroll_lock = zax_platform::input::KeyboardDevice::is_down(
            &self.input.keyboard,
            zax_platform::input::Key::ScrollLock as i32,
        );
        if scroll_lock && !self.scroll_lock_down {
            self.host.toggle_keyboard_typing();
        }
        self.scroll_lock_down = scroll_lock;
        let typing =
            self.host.keyboard_typing() && !self.ui.wants_keyboard() && !self.ui.console_shown();
        let family_keys = match self.host.typing_keyboard() {
            Some(kind) if typing => {
                crate::input::family_keyboard::keys_down_of(kind, &self.input.keyboard)
            }
            _ => 0,
        };
        self.host.drive_keyboard_devices(family_keys);
        self.source.keyboard_captured_by_ui = self.ui.wants_keyboard() || typing;
        self.source.pointer_over_ui = self.ui.wants_pointer();
        #[allow(clippy::cast_precision_loss)] // window sizes are far below 2^24
        {
            self.source.render_target_size = [width as f32, height as f32];
        }
        let consumed = self.ui.consumed_keys(&self.input.keyboard);
        self.source.consume_keys(consumed);
        // Lot CONTROLLER: the left stick of the pad that aims a Zapper of this game leaves the
        // d-pad alone.
        let zapper_ports = self.host.zapper_ports();
        self.source.zapper_ports = zapper_ports;
        // A Zapper on the touch screen: a free finger aims it and pulls its trigger, decided
        // just before the input is read.
        if zax_platform::input::touch::fingers_followed() {
            let bindings = self.source.bindings();
            let finger_zapper = (0..2).any(|port| {
                zapper_ports[port]
                    && bindings.zapper_of_port(port, zapper_ports).mode
                        == crate::input::zapper_config::AimMode::Touch
            });
            self.input.touch.set_aims_zapper(finger_zapper);
            self.input.before_touch_sample();
        }
        self.source.microphone_game = self.host.microphone_game();
        self.source.pachinko_game = self.host.expects_lever();
        self.source.paddle_game = self.host.has_paddle();
        let multitap = self.follow_four_players();
        // P4: the console interface's menu button (Guide, Android's Back) is the pads' Hotkey
        // button while that is Guide.
        self.source.menu_button_held = self.ui.menu_button_held();
        let mut snapshot = self.source.sample(
            real,
            DeviceRefs {
                keyboard: Some(&self.input.keyboard),
                pointer: Some(&mut self.input.pointer),
                hub: &mut self.input.gamepads,
            },
        );
        // Lot CONTROLLER: the game pauses when the pad of a player is unplugged, if asked.
        for event in self.source.take_pad_events() {
            match event {
                crate::input::PadEvent::Unplugged { player, .. } => {
                    if self.source.bindings().pause_on_unplug() {
                        self.host.enqueue(Command::Pause, CommandArgs::default());
                        // A game that stops without a word looks frozen (owner, 2026-12-05).
                        if self.host.current_game_id().is_some() {
                            let text = crate::input::port_notices::unplugged_notice(player);
                            self.host.show_notification(&text, false);
                        }
                    }
                }
                // P3: a pad that starts playing a player is announced; not the ones already
                // there when the program starts.
                crate::input::PadEvent::Assigned { player, name, .. } => {
                    if self.state.rendered_frames > PADS_AT_START_FRAMES {
                        let text = crate::input::port_notices::pad_notice(&name, player);
                        self.host.show_notification(&text, false);
                    }
                }
            }
        }
        // The touch pad's rewind and fast forward are the first player's hotkeys (owner
        // request), so that the double and triple press work on them too.
        let (rewind, forward) = self.input.touch.hotkeys_held();
        if rewind {
            snapshot.player_one |= crate::input::input_action::InputAction::ROLL_BACK;
        }
        if forward {
            snapshot.player_one |= crate::input::input_action::InputAction::FAST_FORWARD;
        }
        // Web build: no virtual controller carries the pad's buttons, they are the first
        // player's here (the whole pad, or its extras alone beside a real gamepad).
        {
            use crate::input::input_action::InputAction;
            use zax_platform::input::touch::TouchControl;
            for (control, action) in [
                (TouchControl::Up, InputAction::UP),
                (TouchControl::Down, InputAction::DOWN),
                (TouchControl::Left, InputAction::LEFT),
                (TouchControl::Right, InputAction::RIGHT),
                (TouchControl::A, InputAction::A),
                (TouchControl::B, InputAction::B),
                (TouchControl::Select, InputAction::SELECT),
                (TouchControl::Start, InputAction::START),
                (TouchControl::Menu, InputAction::MENU),
            ] {
                let held = self.input.touch.take_held(control);
                if held {
                    snapshot.player_one |= action;
                }
                // The console interface reads its own pad: the menu button opens its in-game
                // menu (on Android the virtual controller's guide button does that).
                // Web only: elsewhere the virtual controller's guide button already does it, and
                // writing the button every frame would cut a Menu held on a real pad or key.
                if cfg!(target_os = "emscripten") && control == TouchControl::Menu {
                    self.ui.set_touch_menu(held);
                }
            }
        }
        for command in self.input.touch.take_commands() {
            if let Some(command) = Command::from_name(command) {
                self.host.enqueue(command, CommandArgs::default());
            }
        }
        self.sample_zappers(&mut snapshot, zapper_ports, real);
        self.drive_microphone(&snapshot, real);
        self.send_extra_players(multitap, &snapshot);
        // RetroArch's slow motion (lot KEYS): E held, in game, keys of the game's own.
        let slow = crate::input::key_layout::layout()
            == crate::input::key_layout::KeyLayout::RetroArch
            && !self.ui.console_shown()
            && !self.ui.wants_keyboard()
            && !typing
            && zax_platform::input::KeyboardDevice::is_down(
                &self.input.keyboard,
                zax_platform::input::Key::E as i32,
            );
        self.host.set_slow_motion(slow);
        let capturing = self.source.capture_in_progress() || typing;
        self.ui.handle_shortcuts(
            &mut self.host,
            &self.input.keyboard,
            capturing,
            self.source.bindings(),
        );
        for command in self.source.triggered_commands() {
            if let Some(command) = Command::from_name(command) {
                self.host.enqueue(command, CommandArgs::default());
            }
        }
        // The commands the interface owns (F12 and its like) are not in the host's model.
        self.ui.run_bound_ui_commands(&self.source);
        snapshot
    }

    /// Asks the wgpu window for the slang preset of the display mode: the one `ZAXNES_SHADER`
    /// names, otherwise the slot of the mode (2D or 3D, widescreen or not) after its fallbacks.
    /// The share of the window the shaders draw at (`video.shader_resolution`, a percentage).
    #[cfg(feature = "shaders")]
    #[allow(clippy::cast_precision_loss)] // 50 to 100.
    fn shader_resolution(&self) -> f32 {
        self.host
            .settings()
            .get(SettingId::VideoShaderResolution)
            .as_int() as f32
            / 100.0
    }

    #[cfg(feature = "shaders")]
    fn request_shader(&mut self) {
        use crate::ui::shader_panel::{ShaderReport, ShaderState};
        use zax_platform::slang_chain::{preset_from_environment, ShaderRequest, ShaderStatus};
        let mega_background = self.mega_bezel_background();
        let scene = self.host.scene();
        let three_d = !scene.two_dimensional_mode;
        // The 2D picture seen head on is drawn alone, in a rectangle of its own aspect; once the
        // camera leaves it, the scene is drawn at the window's aspect, and the preset over the
        // whole window (owner remark, 2026-11-28: it was squeezed into the picture's rectangle).
        let head_on = scene.two_dimensional_mode && scene.picture_head_on;
        let wide = scene.margin > 0.0 || scene.margin_y > 0.0;
        // No tab is the one on screen without a game.
        let mode_slot = self
            .host
            .session()
            .map(|_| zax_settings::shader_slots::ShaderSlot::of(three_d, wide));
        let resolution = self.shader_resolution();
        // Lot FRAME-BLEND: `video.crt_beam`, the refreshes of the display a game's frame lasts
        // (2 at 120 Hz, 4 at 240 Hz), the beam simulator's subframes.
        let beam = crate::crt_beam::subframes(
            self.host.settings().get(SettingId::VideoCrtBeam).as_bool(),
            self.host.display_rate,
            self.host
                .session()
                .map_or(60, crate::game_session::GameSession::nominal_frame_rate),
        );
        self.state.beam_subframes = beam;
        let beam_preset = (beam >= 2).then(|| {
            crate::shader_pack::resolve(&self.host.paths().root, crate::crt_beam::PRESET)
        });
        let Some(display) = self.window.wgpu_mut() else {
            self.host.shader_report = ShaderReport {
                state: ShaderState::NoWgpu,
                mode_slot,
                ..ShaderReport::default()
            };
            return;
        };
        let request = match preset_from_environment() {
            Some(preset) => {
                let fills = zax_settings::shader_slots::fills_window(
                    zax_settings::shader_slots::AREA_AUTO,
                    &preset.to_string_lossy(),
                );
                Some(ShaderRequest {
                    preset,
                    lines: zax_settings::shader_slots::CONSOLE_LINES.unsigned_abs(),
                    parameters: Vec::new(),
                    picture_aspect: (head_on && !fills).then(|| scene.picture_aspect()),
                    scene_aspect: None,
                    resolution,
                    textures: Vec::new(),
                })
            }
            None => zax_settings::shader_slots::resolve(self.host.settings(), three_d, wide)
                .or_else(|| potato_choice(self.host.settings(), head_on && !three_d, wide))
                .map(|choice| {
                    // The 3D scene framed on the game's picture: drawn at its aspect, and placed
                    // in its rectangle by a preset that does not draw over the whole window.
                    let framed = three_d && choice.frames_picture;
                    let mut parameters = choice.parameters;
                    // The Mega Bezel guesses the screen's shape from the lines it reads: the
                    // console's 240 give a 4:3 TV, the window's lines of the framed 3D scene a
                    // square-pixel one. Framed in 4:3, the 3D TV takes the 2D picture's shape
                    // (4:3) unless the player picked a shape; the widescreen tabs start on PAR.
                    if framed
                        && !wide
                        && choice.preset.to_ascii_lowercase().contains("mega_bezel")
                        && !parameters
                            .iter()
                            .any(|(name, _)| name == "HSM_ASPECT_RATIO_MODE")
                    {
                        parameters.push(("HSM_ASPECT_RATIO_MODE".to_owned(), 2.0));
                    }
                    let preset =
                        crate::shader_pack::resolve(&self.host.paths().root, &choice.preset);
                    // The game's bezel as the Mega Bezel's background (owner request,
                    // 2026-11-28), given to the chain from memory (2026-11-29).
                    let mut textures = Vec::new();
                    if let Some(background) = mega_background.as_ref().filter(|_| {
                        preset
                            .to_string_lossy()
                            .to_ascii_lowercase()
                            .contains("mega_bezel")
                    }) {
                        textures.push((
                            crate::bezels::mega_bezel::TEXTURE.to_owned(),
                            background.clone(),
                        ));
                        for (name, value) in crate::bezels::mega_bezel::PARAMETERS {
                            if !parameters.iter().any(|(set, _)| set == name) {
                                parameters.push(((*name).to_owned(), *value));
                            }
                        }
                    }
                    ShaderRequest {
                        preset,
                        lines: choice.lines,
                        parameters,
                        picture_aspect: ((head_on || framed) && !choice.fills_window)
                            .then(|| scene.picture_aspect()),
                        scene_aspect: framed.then(|| scene.picture_aspect()),
                        resolution,
                        textures,
                    }
                }),
        };
        // The beam simulator after the preset of the mode, or alone.
        let request = match beam_preset {
            Some(beam) => Some(crate::crt_beam::with_beam(
                request,
                &beam,
                head_on.then(|| scene.picture_aspect()),
                resolution,
            )),
            None => request,
        };
        let shaders = display.shaders_mut();
        shaders.set_subframes(beam.max(1));
        shaders.request(request.as_ref());
        if let Some(line) =
            shaders.update(usize::try_from(self.host.emulated_frames()).unwrap_or(0))
        {
            crate::app_log::line(&line);
        }
        let (state, preset, problem) = match shaders.status() {
            ShaderStatus::None => (ShaderState::None, String::new(), String::new()),
            ShaderStatus::Compiling(preset) => (
                ShaderState::Compiling,
                preset.display().to_string(),
                String::new(),
            ),
            ShaderStatus::Active(preset) => (
                ShaderState::Active,
                preset.display().to_string(),
                String::new(),
            ),
            ShaderStatus::Refused(preset, problem) => (
                ShaderState::Refused,
                preset.display().to_string(),
                problem.to_owned(),
            ),
        };
        let report = &mut self.host.shader_report;
        if report.state != state || report.preset != preset || report.mode_slot != mode_slot {
            *report = ShaderReport {
                state,
                preset,
                problem,
                mode_slot,
            };
        }
    }

    /// Lot ROB: a game played with the robot keeps the left of the window and the robot is drawn
    /// on its right (one picture only, not side by side): the width the game keeps out of
    /// `width`.
    fn leave_room_for_the_robot(&mut self, width: i32, view_height: i32, view_bottom: i32) -> i32 {
        let robot = self.stereo_layout() == StereoLayout::Off
            && self
                .host
                .session()
                .is_some_and(|session| session.rob().is_some());
        let game_width = robot.then(|| crate::rob::game_width(width, view_height));
        self.state.rob_game_width = game_width;
        self.ui
            .set_rob_area(game_width.map(|game| (game, width, view_bottom)));
        game_width.unwrap_or(width)
    }

    /// Lot SBS: the side-by-side layout of this frame ([`sbs_layout`]).
    fn stereo_layout(&self) -> StereoLayout {
        sbs_layout(&self.host, &self.state)
    }

    /// Sizes the view for the window and decides whether the render-skip rule keeps the
    /// previous image.
    fn plan_view(&mut self, emulated: u32, width: i32, height: i32) -> Result<ViewPlan, String> {
        // Lot SBS: the interface is shown in each half too, for the frame built now.
        self.ui.set_stereo(match self.stereo_layout() {
            StereoLayout::Off => 0,
            StereoLayout::Half => 1,
            StereoLayout::Full => 2,
        });
        let below_chrome = (height - to_i32_f(self.ui.chrome_height())).max(1);
        // Portrait on a touch screen (owner request): the game takes the top of the screen at
        // 4:3, the whole width, and the touch pad the band left under it.
        let (view_height, view_bottom) = portrait_view(width, below_chrome);
        self.host.set_widescreen_held_off(view_bottom > 0);
        // Lot SBS: in Full SBS each eye has half the window's width, at its own aspect.
        let width = if self.stereo_layout() == StereoLayout::Full {
            (width / 2).max(1)
        } else {
            width
        };
        let width = self.leave_room_for_the_robot(width, view_height, view_bottom);
        self.state.view_size = (width.max(1), view_height);
        let automatic = self.resolution.active;
        let factor = if automatic {
            self.resolution.governor.factor()
        } else {
            self.host.settings().res_scale_factor()
        };
        let (scene_width, scene_height) = render_scaling::scene_size(
            width,
            view_height,
            self.host.settings().render_method(),
            factor,
        );
        // A slang preset is written for a resolution of its own (the console's 240 lines in
        // 2D): the scene is drawn at the window's aspect but at that line count, and the preset
        // scales it up to the window. 0 lines keeps the window's own.
        #[cfg(feature = "shaders")]
        let scene_aspect = self
            .window
            .wgpu()
            .and_then(zax_platform::wgpu_display::WgpuDisplay::shader_scene_aspect);
        #[cfg(feature = "shaders")]
        {
            let scene = self.host.scene_mut();
            scene.picture_framed =
                scene_aspect.is_some() && !(scene.two_dimensional_mode && scene.picture_head_on);
        }
        // Lot BEZELS: a slang preset that draws a bezel of its own (the Mega Bezel, the presets
        // of the bezel folder) leaves no room for the game's. Any other draws the picture where
        // it is without one, and the game's bezel goes around it (owner remark, 2026-11-28).
        #[cfg(feature = "shaders")]
        let shader = self.window.wgpu().and_then(|display| {
            display
                .shader_lines()
                .map(|_| match display.shaders().status() {
                    zax_platform::slang_chain::ShaderStatus::Active(preset) => preset
                        .to_string_lossy()
                        .to_ascii_lowercase()
                        .contains("bezel"),
                    _ => false,
                })
        });
        #[cfg(not(feature = "shaders"))]
        let shader: Option<bool> = None;
        #[cfg(feature = "shaders")]
        let (scene_width, scene_height) = match self
            .window
            .wgpu()
            .and_then(zax_platform::wgpu_display::WgpuDisplay::shader_lines)
        {
            // In 2D the preset gets the game picture alone, as in RetroArch: the scene is drawn
            // at the console's own pixels (240 lines) or a multiple, and the preset places it in
            // the window (a bezel around it, or the picture centred).
            Some(lines)
                if self.host.scene().two_dimensional_mode && self.host.scene().picture_head_on =>
            {
                render_scaling::picture_lines(self.host.scene().picture_size(), lines, view_height)
            }
            // The 3D scene framed on the game's picture: drawn at the picture's aspect, the
            // window's height or the lines asked for.
            Some(lines) if scene_aspect.is_some() => render_scaling::aspect_lines(
                scene_aspect.unwrap_or(1.0),
                lines,
                (width.max(1), view_height),
            ),
            Some(lines) if lines > 0 => {
                render_scaling::shader_lines(width.max(1), view_height, lines)
            }
            _ => (scene_width, scene_height),
        };
        // Lot POTATO-GL: the GL renderer's Mega Bezel POTATO, in 2D head-on: like a slang preset,
        // it reads the game picture at the console's own pixels and places it in the window.
        let potato_wanted = self.host.settings().get(SettingId::VideoPotato).as_bool();
        if let Some(problem) = self.graphics.set_potato(potato_wanted) {
            log(&format!("Potato look unavailable: {problem}"));
        }
        let potato = self.graphics.potato_on()
            && self.host.scene().two_dimensional_mode
            && self.host.scene().picture_head_on
            && self.stereo_layout() == StereoLayout::Off;
        self.graphics.set_potato_active(potato);
        if potato {
            // The preset's explicit ratio (`HSM_ASPECT_RATIO_MODE` 1) is the picture's own: the
            // console's pixels as `video.pixel_aspect` shapes them, a widescreen game wider.
            let scene = self.host.scene();
            let (picture_width, picture_height) = scene.picture_size();
            let aspect = picture_width * scene.pixel_aspect.max(0.1) / picture_height.max(1.0);
            #[allow(clippy::cast_precision_loss)]
            let viewport_aspect = width.max(1) as f32 / view_height.max(1) as f32;
            self.graphics.set_potato_aspect(aspect.clamp(0.5, 8.0), viewport_aspect);
        }
        let (scene_width, scene_height) = if potato {
            render_scaling::picture_lines(self.host.scene().picture_size(), 240, view_height)
        } else {
            (scene_width, scene_height)
        };
        let view = self
            .host
            .view_mut()
            .ok_or("the host has no view of the game")?;
        if automatic && !potato {
            // The scale changes every few frames: the buffers keep the room of the whole view,
            // and the scene is drawn into part of them.
            view.resize_within(scene_width, scene_height, (width.max(1), view_height))?;
        } else {
            view.resize(scene_width, scene_height)?;
        }
        let skip = render_skip::should_skip(
            self.host.scene().settings.skip_render,
            self.host.state() == EmulationState::Running,
            emulated,
            self.state.last_render_size == (scene_width, scene_height),
        ) && !self.state.picture_between
            // Lot FRAME-BLEND: the beam simulator draws every refresh, a new frame or not.
            && self.state.beam_subframes < 2;
        self.update_bezel(shader);
        Ok(ViewPlan {
            view_height,
            view_bottom,
            size: (scene_width, scene_height),
            skip,
        })
    }

    /// Lot BEZELS (owner request, 2026-11-27): the game's bezel this frame, when the option is
    /// on, the game has one, its 2D picture is seen head on and at rest (a camera moved off it
    /// takes the bezel away) and not in widescreen, and no slang preset places the picture
    /// itself. Puts the picture in its hole and hands the interface what it draws.
    /// `shader`: a slang preset draws the picture (it then fills the height, no integer scaling),
    /// `true` when it draws a bezel of its own (no room for the game's).
    fn update_bezel(&mut self, shader: Option<bool>) {
        let shader_draws_picture = shader.is_some();
        let shader_has_bezel = shader == Some(true);
        use crate::bezels::layout::Rim;
        use crate::bezels::show::{BezelShow, Wanted};
        let settings = self.host.settings();
        let scene = self.host.scene();
        // Owner, 2026-11-28: the bezel is switched on apart in 2D (`video.bezel`) and in 3D
        // (`video.bezel_3d`); in 2D it follows the camera, in 3D it stays fixed on the screen.
        let in_2d = scene.two_dimensional_mode;
        let on = settings
            .get(if in_2d {
                SettingId::VideoBezel
            } else {
                SettingId::VideoBezel3d
            })
            .as_bool();
        let rim = Rim::from_setting(settings.get(SettingId::VideoBezelRim).as_int());
        let follows = in_2d;
        let none = |value: f32| value.abs() < f32::EPSILON;
        // Owner, 2026-11-28: the bezel stays in 3D and whatever the camera does, and never moves
        // nor resizes the picture: it is laid around where the head-on picture is without it.
        // Only a widescreen margin (the bezel would hide what it shows) or a slang preset (which
        // places the picture itself) leave it out.
        let shown_with_bezel = none(scene.margin) && none(scene.margin_y);
        let picture_aspect = scene.picture_aspect();
        let view = self.state.view_size;
        // Lot SCALING: an integer scaling of the head-on picture (a slang preset places it
        // itself): its rows, and where it goes.
        let scaling = crate::picture_scaling::Scaling::from_setting(
            settings.get(SettingId::VideoScaling).as_int(),
        );
        #[allow(clippy::cast_possible_truncation)] // At most 240 rows.
        let integer_rows = (scaling.is_integer()
            && scene.two_dimensional_mode
            && scene.picture_head_on
            && !shader_draws_picture)
            .then(|| scene.picture_size().1.round() as i32)
            .filter(|rows| *rows > 0);
        let integer_frame = integer_rows.map(|rows| {
            let height = crate::picture_scaling::multiple(view.1, rows) * rows;
            #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)] // Screen sizes.
            let width = (height as f32 * picture_aspect).round() as i32;
            crate::picture_scaling::frame(view, width, height)
        });
        let bezel = if on && shown_with_bezel && !shader_has_bezel {
            self.rom_bezel()
        } else {
            None
        };
        self.host.report_bezel_download();
        self.host.scene_mut().picture_frame = integer_frame;
        if bezel.is_none() && self.state.bezels.is_none() {
            return;
        }
        let scene = self.host.scene();
        #[allow(clippy::cast_precision_loss)] // Screen sizes.
        let aspect = scene.projection_aspect(view.0.max(1) as f32 / view.1.max(1) as f32);
        // Where the picture is at rest, the bezel laid around it (owner, 2026-11-28): the
        // head-on picture in 2D, the game's plane as the camera's reset view shows it in 3D. A
        // fixed bezel stays there whatever the camera does (resized with a zoom, it looked
        // wrong); one that follows the camera gets the camera's motion applied to it.
        let corners = scene.picture_corners();
        let seen = if scene.two_dimensional_mode {
            None
        } else {
            let mut camera = scene.camera.clone();
            camera.reset_view();
            camera.snap_to_setpoints();
            let rest = scene.framed_view(camera.build_view(scene.view_clipping(), aspect));
            // The 3D scene fills the view: the bezel keeps the view's height (its rim over the
            // scene), only its screen's width taken from the game's plane (owner remark,
            // 2026-11-28: wrapping the plane's own height left black bands over the scene).
            // A bezel that follows the camera keeps the plane's own place, which its motion is
            // mapped from.
            crate::bezels::show::projected_place(&rest.view_projection(), &corners, view).map(
                |place| {
                    if follows {
                        place
                    } else {
                        crate::bezels::layout::Place {
                            y: 0,
                            height: view.1,
                            ..place
                        }
                    }
                },
            )
        };
        let picture = seen.unwrap_or_else(|| picture_place(view, picture_aspect, integer_frame));
        #[allow(clippy::cast_precision_loss)] // Screen sizes.
        let picture_aspect = if seen.is_some() {
            picture.width as f32 / picture.height as f32
        } else {
            picture_aspect
        };
        let follow = follows.then(|| crate::bezels::show::Follow {
            view_projection: scene.frame_view(aspect).view_projection(),
            corners: scene.picture_corners(),
        });
        let show = self.state.bezels.get_or_insert_with(BezelShow::default);
        let wanted = bezel.map(|bezel| Wanted {
            bezel,
            rim,
            view,
            picture_aspect,
            picture,
            follow,
        });
        let shown = show.update(wanted, self.host.bezel_downloader());
        let updates = show.take_picture_updates();
        self.ui.set_bezel(shown.map(|shown| (shown, view)), updates);
    }

    /// The background made from the game's bezel for the Mega Bezel, when the bezel is on for the
    /// mode (`video.bezel` in 2D, `video.bezel_3d` in 3D: owner decision, 2026-11-28, the game's
    /// bezel shown whatever draws it), once the bezel is on disk. Kept in memory while it is
    /// wanted, made again for another bezel or window aspect, let go otherwise (owner request,
    /// 2026-11-29: no file written for it).
    #[cfg(feature = "shaders")]
    fn mega_bezel_background(&mut self) -> Option<zax_platform::slang_chain::SharedImage> {
        let kept = self.mega_bezel_wanted();
        if kept.is_none() {
            self.state.mega_bezel_image = None;
        }
        let (file, bucket) = kept?;
        if let Some((kept_file, kept_bucket, image)) = &self.state.mega_bezel_image {
            if *kept_file == file && *kept_bucket == bucket {
                return Some(image.clone());
            }
        }
        if self.state.mega_bezel_failed.as_ref() == Some(&file) {
            return None;
        }
        #[allow(clippy::cast_precision_loss)] // A hundredth's count.
        let rounded = bucket as f32 / 100.0;
        match crate::bezels::mega_bezel::background(&file, rounded) {
            Ok((width, height, pixels)) => {
                let image = zax_platform::slang_chain::SharedImage(std::sync::Arc::new(
                    zax_platform::slang_chain::SlangImage {
                        width,
                        height,
                        pixels,
                    },
                ));
                self.state.mega_bezel_image = Some((file, bucket, image.clone()));
                Some(image)
            }
            Err(error) => {
                crate::app_log::line(&format!(
                    "Mega Bezel background from {}: {error}",
                    file.display()
                ));
                self.state.mega_bezel_image = None;
                self.state.mega_bezel_failed = Some(file);
                None
            }
        }
    }

    /// The bezel file the Mega Bezel's background is made from and the window's aspect bucket,
    /// when one is wanted.
    #[cfg(feature = "shaders")]
    fn mega_bezel_wanted(&mut self) -> Option<(PathBuf, i32)> {
        if !self
            .host
            .settings()
            .get(if self.host.scene().two_dimensional_mode {
                SettingId::VideoBezel
            } else {
                SettingId::VideoBezel3d
            })
            .as_bool()
        {
            return None;
        }
        // Only for a Mega Bezel preset in force.
        let three_d = !self.host.scene().two_dimensional_mode;
        let wide = self.host.scene().margin > 0.0 || self.host.scene().margin_y > 0.0;
        let preset = zax_settings::shader_slots::resolve(self.host.settings(), three_d, wide)?;
        if !preset.preset.to_ascii_lowercase().contains("mega_bezel") {
            return None;
        }
        let bezel = self.rom_bezel()?;
        let crate::bezels::BezelState::Ready(file) = self.host.bezel_downloader().request(bezel)
        else {
            return None;
        };
        // Made for the window's aspect (its sides reach the television's frame), rounded.
        let (width, height) = self.state.view_size;
        #[allow(clippy::cast_precision_loss)] // Window sizes.
        let aspect = width.max(1) as f32 / height.max(1) as f32;
        Some((file, crate::bezels::mega_bezel::aspect_bucket(aspect)))
    }

    /// Lot BEZELS: the bezel of the ROM in play, looked up when the ROM changes.
    fn rom_bezel(&mut self) -> Option<crate::bezels::Bezel> {
        let path = self.host.current_rom_path()?.to_owned();
        if let Some((known, bezel)) = &self.state.bezel_of_rom {
            if *known == path {
                return *bezel;
            }
        }
        let own = crate::bezels::Bezel::own(self.host.bezel_downloader().root(), Path::new(&path));
        let bezel = own.or_else(|| {
            self.host
                .current_rom_data_crc()
                .and_then(crate::bezels::Bezel::of_rom)
        });
        // Not cached before the ROM's CRC is known (a launch fills it).
        if self.host.current_rom_data_crc().is_some() {
            self.state.bezel_of_rom = Some((path, bezel));
        }
        bezel
    }

    /// Runs `operation` on the interface with the frame it is drawn for.
    fn with_ui_frame(
        &mut self,
        real: f32,
        operation: impl FnOnce(&mut ImguiFrontend, &mut UiFrame<'_>, Sizes, &DebugInfo<'_>),
    ) {
        let debug = DebugInfo {
            frames_per_second: self.counter.frames_per_second(),
            frame_milliseconds: self.counter.frame_milliseconds(),
            rendered_frames: self.state.rendered_frames,
            scene_frames: self.state.scene_frames,
            skipped_frames: self.state.skipped_frames,
            statistics: self.graphics.statistics(),
            gl_renderer: &self.state.renderer_name,
        };
        let sizes = Sizes {
            window: self.window.window().size(),
            drawable: self.window.drawable_size(),
        };
        let mut frame = UiFrame {
            host: &mut self.host,
            input: &mut self.source,
            hub: &self.input.gamepads,
            keyboard: Some(&self.input.keyboard),
            window_rect: Some(self.window.client_rect()),
            screen_rect: self.window.display_rect(),
            real_seconds: real,
            #[allow(clippy::cast_possible_truncation)] // the C# `(float)FramesPerSecond`
            frames_per_second: debug.frames_per_second as f32,
            profile_line: self.profiler.as_ref().map_or("", FrameProfiler::summary),
        };
        if zax_platform::input::touch::fingers_followed() {
            // The gestures alone (a computer's touch screen): the pad is never drawn.
            let mode = if zax_platform::input::touch::gestures_only() {
                zax_platform::input::touch::TouchPadMode::Off
            } else {
                zax_platform::input::touch::TouchPadMode::from_setting(
                    frame
                        .host
                        .settings()
                        .get(zax_settings::catalogue::SettingId::InputTouchPad)
                        .as_int(),
                )
            };
            let options = touch_options(frame.host.settings());
            #[allow(clippy::cast_precision_loss)] // window sizes are far below 2^24
            let size = |(width, height): (u32, u32)| [width as f32, height as f32];
            let playing = self.ui.game_on_screen();
            let drawable = size(sizes.drawable);
            // Portrait: the pad's band starts where the game's view ends.
            #[allow(clippy::cast_possible_truncation, clippy::cast_precision_loss)] // Window sizes.
            let pad_top = {
                let (width, height) = (drawable[0] as i32, drawable[1] as i32);
                let (view, below) = portrait_view(width, height);
                (below > 0).then_some(view as f32)
            };
            self.input.touch.update(
                mode,
                options,
                playing,
                size(sizes.window),
                drawable,
                pad_top,
            );
            let (taps, swipe) = (self.input.touch.take_taps(), self.input.touch.take_scroll());
            let point = self.input.touch.free_point();
            self.ui
                .set_touch_pad(self.input.touch.view(), taps, swipe, point);
        }
        operation(&mut self.ui, &mut frame, sizes, &debug);
    }

    /// `-slot=<n>` (AMD-053 REQ-UI-213) and `--load-state`: loads the slot once the game runs and
    /// the host accepts the load — after step 7 of REQ-LOOP-021, the state having gone to Running
    /// (the game loads in the background, and a slot of another game is refused).
    ///
    /// The slot is dropped at the first displayed frame where the game runs, whether the load was
    /// accepted or not: an empty slot is ignored, the game of `--rom` stays launched, and the fact
    /// is logged.
    ///
    /// `-slot=<n>` names a slot **of the game this run starts**. The clause of REQ-UI-213 about a
    /// slot belonging to another game has no referent here: there is no `-id=` option and no
    /// common slot index to look a game up in, a game's states being the files of its ROM.
    /// Q-102.
    // Q-102
    fn load_the_asked_state(&mut self) {
        let Some(slot) = self.pending_state_load.clone() else {
            return;
        };
        if self.host.state() != EmulationState::Running {
            return;
        }
        self.pending_state_load = None;
        let (command, args) = if slot == save_slots::QUICK_SLOT_ID {
            (Command::QuickLoad, CommandArgs::default())
        } else {
            let number = slot.parse::<i32>().unwrap_or(0);
            (Command::LoadSlot, CommandArgs::of_number(number))
        };
        if self.host.can_execute(command, &args) {
            self.host.enqueue(command, args);
            log(&format!("save state slot {slot} loaded (-slot)."));
        } else {
            // « Si le slot est vide, il est ignoré, le jeu de -id reste lancé et le fait est
            // journalisé. »
            log(&format!(
                "save state slot {slot} is empty; the option is ignored and the start-up carries \
                 on (REQ-UI-213)."
            ));
        }
    }

    /// Turns the frame profiler on or off with `ui.profiler` (`ZAXNES_PROFILE=1` keeps it on):
    /// off, the loop measures nothing and writes no profile line.
    /// AUDIO-2: `audio.classic_output` changed, so the device is closed and reopened under the
    /// other output — the choice takes effect when the device is (re)opened and at no other
    /// moment. One `bool` read and one branch per rendered frame; the rest only runs on the
    /// frame a user ticks the box.
    fn reopen_the_audio_output(&mut self) {
        if !self.host.take_audio_reopen() {
            return;
        }
        // The old device first, so that its callbacks have stopped before the host is told
        // anything: dropping it closes it and, on the default output, drops the stream with it.
        self.audio = AudioPath::Silent;
        self.host.attach_audio(None, false);
        let classic = self.host.settings().classic_audio_output();
        let latency_ms = self.host.settings().audio_latency_ms();
        let opened = open_audio(&self.options, self.window.sdl(), latency_ms, classic);
        let is_classic = opened.path.is_classic();
        self.audio = opened.path;
        self.host.attach_audio(opened.link, is_classic);
        log(if is_classic {
            "audio output: the classic one of v0.4.2."
        } else {
            "audio output: the default one."
        });
    }

    fn follow_the_profiler_setting(&mut self) {
        let wanted = frame_profiler::requested_by_environment()
            || self.host.settings().get(SettingId::UiProfiler).as_bool();
        if wanted == self.profiler.is_some() {
            return;
        }
        self.profiler = wanted.then(|| FrameProfiler::new(Instant::now()));
        self.clock = StageClock::new(wanted);
        self.host.set_profiling(wanted);
        self.host.take_lua_hook_times(wanted);
        log(if wanted {
            "frame profiler on"
        } else {
            "frame profiler off"
        });
    }

    /// Turns the editor mode on or off with `ui.editor_mode` (`--mcp` keeps its server on): on,
    /// the editor folder is laid out, the MCP server listens and the pens show; turned on while
    /// running (or by `--editor`), a game on a generic entry gets a blank Lua profile.
    fn follow_the_editor_setting(&mut self) {
        let wanted = self.host.settings().editor_mode() || self.options.mcp_port.is_some();
        let first = !self.editor.checked;
        self.editor.checked = true;
        if wanted == self.editor.on {
            return;
        }
        self.editor.on = wanted;
        self.host.annotations_mut().enabled = wanted;
        if !wanted {
            self.editor.wants_project = false;
            if self.options.mcp_port.is_none() && self.mcp.take().is_some() {
                log("editor mode off: MCP server closed");
            }
            return;
        }
        let folder = editor_mode::folder(&self.host.paths().root);
        match editor_mode::deploy(&folder) {
            Ok(true) => log(&format!("editor folder laid out: {}", folder.display())),
            Ok(false) => {}
            Err(error) => log(&format!("editor folder {}: {error}", folder.display())),
        }
        if self.mcp.is_none() {
            let port = self.options.mcp_port.unwrap_or(crate::mcp::DEFAULT_PORT);
            match crate::mcp::McpBridge::start(port) {
                Ok(bridge) => {
                    log(&format!(
                        "MCP server: http://127.0.0.1:{}/mcp",
                        bridge.port()
                    ));
                    self.mcp = Some(bridge);
                }
                Err(error) => log(&format!("MCP server not started on port {port}: {error}")),
            }
        }
        self.editor.wants_project = !first || self.options.editor;
    }

    /// The editor mode's work of a frame, after it is drawn: the MCP calls, a blank profile for a game on a generic entry once it
    /// runs, and the requests of the menu.
    fn serve_the_editor(&mut self) {
        // Its MCP server, after the frame is drawn so a screenshot is of it.
        if let Some(mcp) = &mut self.mcp {
            let port = mcp.port();
            let info =
                move |host: &AppHost| editor_mode::agent_prompt(&prompt_context(host, Some(port)));
            mcp.serve(&mut self.host, &info);
        }
        if !self.editor.on {
            return;
        }
        if self.editor.wants_project
            && !self.host.is_loading()
            && self.host.current_game_id().is_some()
        {
            self.editor.wants_project = false;
            if self.host.current_game_is_generic() {
                self.new_lua_profile();
            }
        }
        match self.host.take_editor_request() {
            Some(EditorRequest::NewLuaProfile) => self.new_lua_profile(),
            Some(EditorRequest::CopyAgentPrompt) => {
                let prompt = editor_mode::agent_prompt(&self.prompt_context());
                self.copy_prompt(&prompt);
            }
            None => {}
        }
    }

    /// What the agent's prompt says of this session.
    fn prompt_context(&self) -> editor_mode::PromptContext {
        prompt_context(
            &self.host,
            self.mcp.as_ref().map(crate::mcp::McpBridge::port),
        )
    }
}

/// What the agent's prompt says of this session: the game on `host`, the MCP server on
/// `mcp_port` when it runs (also the `editor_info` tool's answer).
fn prompt_context(host: &AppHost, mcp_port: Option<u16>) -> editor_mode::PromptContext {
    {
        let folder = editor_mode::folder(&host.paths().root);
        let game_id = host.current_game_id();
        let rom = game_id.and_then(|id| host.games().rom_path(id));
        let game = game_id.zip(rom).map(|(id, rom)| {
            let title = host.games().title(id).unwrap_or_else(|| id.to_owned());
            (title, rom)
        });
        let project = game_id.and_then(|id| editor_mode::project_of(&folder, id));
        let rom_identity = game.as_ref().and_then(|(_, rom)| {
            let image = std::fs::read(rom).ok()?;
            let mapper = image
                .get(6..8)
                .filter(|_| image.starts_with(b"NES\x1a"))
                .map(|flags| (flags[0] >> 4) | (flags[1] & 0xF0));
            let region = host.session().map(|session| session.core().region());
            Some(format!(
                "data CRC {:08x} (No-Intro), mapper {}, {}",
                zax_nes::builtin_patches::data_crc(&image),
                mapper.map_or_else(|| "?".to_owned(), |m| m.to_string()),
                region.map_or_else(|| "?".to_owned(), |r| format!("{r:?}")),
            ))
        });
        let movie = host
            .movie_file()
            .zip(host.movie_position())
            .map(|(file, (_, length))| (file.to_path_buf(), length));
        let harness = ["zax-harness.exe", "zax-harness"]
            .iter()
            .map(|name| host.paths().executable_directory.join(name))
            .find(|path| path.is_file());
        editor_mode::PromptContext {
            folder,
            game,
            project,
            rom_identity,
            movie,
            mcp_url: mcp_port.map(|port| format!("http://127.0.0.1:{port}/mcp")),
            harness,
            french: strings::language() == UiLanguage::French,
        }
    }
}

impl Running {
    /// Puts `prompt` into the clipboard, and says so.
    fn copy_prompt(&mut self, prompt: &str) {
        let french = strings::language() == UiLanguage::French;
        match self.window.clipboard().set_clipboard_text(prompt) {
            Ok(()) => self.host.show_notification(
                if french {
                    "Prompt pour l'agent IA copié dans le presse-papiers"
                } else {
                    "Prompt for the AI agent copied to the clipboard"
                },
                false,
            ),
            Err(error) => {
                log(&format!("clipboard: {error}"));
                self.host.show_notification(&error, true);
            }
        }
    }

    /// A blank Lua profile for the game on screen: a project in the editor folder, its profile
    /// built and imported, the game started again on it, and the agent's prompt written into the
    /// project and copied.
    fn new_lua_profile(&mut self) {
        let french = strings::language() == UiLanguage::French;
        let Some(game_id) = self.host.current_game_id().map(str::to_owned) else {
            return;
        };
        let Some(rom) = self.host.games().rom_path(&game_id) else {
            return;
        };
        let movie = self.host.movie_file().map(Path::to_path_buf);
        let name = Path::new(&rom).file_stem().map_or_else(
            || "game".to_owned(),
            |stem| stem.to_string_lossy().into_owned(),
        );
        let folder = editor_mode::folder(&self.host.paths().root);
        // A game already on a project's profile has nothing to make: its prompt is copied.
        if editor_mode::project_of(&folder, &game_id).is_some() {
            let prompt = editor_mode::agent_prompt(&self.prompt_context());
            self.copy_prompt(&prompt);
            return;
        }
        // A game with a profile of its own gets a project built on it, else a blank one.
        let source = self.host.games().profile_file(&game_id);
        let made = editor_mode::deploy(&folder)
            .map_err(|error| format!("{}: {error}", folder.display()))
            .and_then(|_| match &source {
                Some(source) => editor_mode::export_project(&folder, &name, source),
                None => editor_mode::create_project(&folder, &name),
            });
        let project = match made {
            Ok(project) => project,
            Err(message) => {
                log(&format!("new Lua profile: {message}"));
                self.host.show_notification(&message, true);
                return;
            }
        };
        let result = self.host.games_mut().import_profile(&project.profile_file);
        let Some(profile) = result.profile.filter(|_| {
            matches!(
                result.outcome,
                ProfileImportOutcome::Added | ProfileImportOutcome::Replaced
            )
        }) else {
            log(&format!("new Lua profile: {}", result.message));
            self.host.show_notification(&result.message, true);
            return;
        };
        log(&format!(
            "new Lua profile '{}' for {rom}: project {}",
            project.title,
            project.folder.display()
        ));
        if let Some(movie) = movie {
            self.host.play_movie_after_launch(&movie.to_string_lossy());
        }
        self.host.launch_rom_with_profile(&rom, &profile.id);
        let mut context = self.prompt_context();
        context.game = Some((project.title.clone(), rom));
        context.project = Some(project.folder.clone());
        let prompt = editor_mode::agent_prompt(&context);
        if let Err(error) = editor_mode::write_prompt(&project.folder, &prompt) {
            log(&format!("PROMPT.txt: {error}"));
        }
        self.copy_prompt(&prompt);
        self.host.show_notification(
            &if french {
                format!(
                    "Profil Lua créé : {}. Le prompt de l'agent est copié.",
                    project.folder.display()
                )
            } else {
                format!(
                    "Lua profile made: {}. The agent's prompt is copied.",
                    project.folder.display()
                )
            },
            false,
        );
    }

    /// AMD-052 REQ-LOOP-077: waits until the GPU holds fewer rendered frames than the depth in
    /// force. It runs after the emulated frames of the tick and before the first drawing
    /// command, so that it cannot shift the cadence of the emulated frames (REQ-LOOP-010).
    /// Returns whether this frame is bounded at all, for [`Self::close_the_gpu_queue`].
    fn wait_for_the_gpu_queue(&mut self) -> bool {
        let Some(depth) = self.bound_gpu_queue() else {
            return false;
        };
        if let Some(queue) = self.gpu_queue.as_mut() {
            let mark = self.clock.start();
            queue.begin_frame(depth);
            self.clock.stop(Stage::Wait, mark);
            return true;
        }
        false
    }

    /// Places the fence the next [`Self::wait_for_the_gpu_queue`] waits on, after the frame's
    /// last drawing command (AMD-052 REQ-LOOP-077).
    fn close_the_gpu_queue(&mut self, bounded: bool) {
        if bounded {
            if let Some(queue) = self.gpu_queue.as_mut() {
                queue.end_frame();
            }
        }
    }

    /// The depth the GPU frame queue of AMD-052 REQ-LOOP-077 is to be bounded at this frame, or
    /// `None` when no fence is to be issued at all.
    ///
    /// **Handheld (D).** On `PortMaster` and Android the default depth of 2 issues **no fence
    /// call at all** and keeps the behaviour the device has today (owner decision): that depth
    /// is the driver's own queue, and the Mali keeps three frames of its own, so bounding it
    /// could cost frames rather than latency. The depth of 1 — the one a player picks to lower
    /// the latency — works on every build, there as on the desktop.
    fn bound_gpu_queue(&self) -> Option<i32> {
        let depth = self
            .host
            .settings()
            .max_queued_frames()
            .clamp(zax_render::sync::MIN_DEPTH, zax_render::sync::MAX_DEPTH);
        if self.options.handheld && depth >= zax_render::sync::MAX_DEPTH {
            return None;
        }
        Some(depth)
    }

    /// Whether the next frame is pipelined: `emu.pipeline`, for a game running in 3D whose
    /// scripts leave the core alone, with no modal window and no screenshot plan.
    fn next_frame_pipelined(&mut self) -> bool {
        let allows = self.host.can_defer_conversion()
            && !self.host.showing_two_dimensional()
            && !self.ui.is_modal()
            && !self.ui.has_shots();
        self.pipeline
            .governor
            .next_frame(PipelineMode::of(self.host.settings()), allows)
    }

    /// The automatic resolution: the outcome of the frame before (on time, late because of the
    /// drawing, late because of the work) goes to the governor, once this frame, which began at
    /// `began` and worked `work` before its swap, tells how long it lasted.
    fn follow_the_frames(&mut self, began: Instant, work: Duration) {
        let settings = self.host.settings();
        let budget = self.paced_budget();
        let wanted = settings.get(SettingId::VideoDynamicResolution).as_bool()
            && render_scaling::scale_applies(settings.render_method())
            && self.graphics.is_gl()
            && budget.is_some();
        let resolution = &mut self.resolution;
        if wanted != resolution.active {
            resolution.active = wanted;
            resolution.previous = None;
            if wanted {
                log(&format!(
                    "automatic resolution: on, from scale {:.2}",
                    resolution.governor.factor()
                ));
            }
        }
        let Some(budget) = budget.filter(|_| resolution.active) else {
            return;
        };
        let Some((start, previous_work)) = resolution.previous.replace((began, work)) else {
            return;
        };
        let outcome =
            render_scaling::frame_outcome(began.duration_since(start), previous_work, budget);
        resolution.governor.record(outcome);
        let scale = resolution.governor.factor();
        let window = resolution.window.get_or_insert((scale, scale, 0, 0));
        window.0 = window.0.min(scale);
        window.1 = window.1.max(scale);
        match outcome {
            render_scaling::FrameOutcome::LateDrawing => window.2 += 1,
            render_scaling::FrameOutcome::LateWork => window.3 += 1,
            render_scaling::FrameOutcome::OnTime => {}
        }
    }

    /// The resolution line of a profiler report while the automatic resolution is in force:
    /// the scales of the window and the late frames. Starts the next window.
    fn resolution_report(&mut self) -> Option<String> {
        let resolution = &mut self.resolution;
        let window = resolution.window.take();
        if !resolution.active {
            return None;
        }
        let (lowest, highest, drawing, work) = window.unwrap_or_default();
        Some(format!(
            "profile resolution: scale {:.2} now, {lowest:.2} to {highest:.2} in the window | \
             late frames: {drawing} because of the drawing, {work} because of the work",
            resolution.governor.factor()
        ))
    }

    /// The time a displayed frame has, as the pacing in force sets it: the swap interval at the
    /// display's refresh rate, or the frame cap's period; none when nothing paces the frames.
    /// The display's refresh rate, 60 when the system does not say: a display mode may report 0
    /// for "unknown" (browsers do), which must not become one frame a second.
    fn refresh_rate(&self) -> i32 {
        self.window
            .window()
            .display_mode()
            .map(|mode| mode.refresh_rate)
            .ok()
            .filter(|&rate| rate > 0)
            .unwrap_or(60)
    }

    fn paced_budget(&self) -> Option<Duration> {
        let interval = self.window.vsync_interval();
        if interval > 0 {
            let refresh = self.refresh_rate();
            return Some(Duration::from_secs_f64(
                f64::from(interval) / f64::from(refresh),
            ));
        }
        self.window.frame_cap()
    }

    /// The frames the display shows a second: the display's refresh over the swap interval, or
    /// the frame cap's rate (a high one when nothing caps the frames).
    fn display_rate(&self) -> f64 {
        let interval = self.window.vsync_interval();
        if interval > 0 {
            let refresh = self.refresh_rate();
            return f64::from(refresh) / f64::from(interval);
        }
        self.window
            .frame_cap()
            .map_or(1000.0, |period| 1.0 / period.as_secs_f64().max(0.001))
    }

    /// The time one displayed frame may take: the swap interval at the display's refresh rate.
    fn frame_budget(&self) -> Duration {
        let refresh = self.refresh_rate();
        // The interval in force, which `video.half_rate_3d` may double.
        let interval = self.window.vsync_interval().max(1);
        Duration::from_secs_f64(f64::from(interval) / f64::from(refresh))
    }

    /// The pipelined frame: the interface is built first, then the conversion the tick left
    /// over runs on its own thread while the list of the frame before is drawn with the scene
    /// as it stood. Returns how long the conversion ran beside the drawing.
    fn draw_pipelined(
        &mut self,
        emulated: u32,
        width: i32,
        height: i32,
        real: f32,
    ) -> Result<Duration, String> {
        let ViewPlan {
            view_height,
            view_bottom,
            size: (scene_width, scene_height),
            skip,
        } = self.plan_view(emulated, width, height)?;
        let mark = self.clock.start();
        self.with_ui_frame(real, |ui, frame, sizes, debug| {
            ui.build(frame, sizes, debug);
        });
        self.clock.stop(Stage::Ui, mark);
        let stereo_layout = self.stereo_layout();
        let rob_game_width = self.state.rob_game_width;
        let strength = self
            .host
            .settings()
            .get(SettingId::VideoSbs3dStrength)
            .as_float();
        // The scene as the frame drawn now left it; the conversion thread changes the live one.
        let scene = self.host.scene().clone();
        let Some(DeferredParts {
            session,
            settings,
            scene: live_scene,
            view,
        }) = self.host.deferred_parts()
        else {
            self.graphics.draw_window(
                &mut self.window,
                None,
                &mut self.ui,
                (width, height),
                (view_height, view_bottom),
                StereoPicture {
                    layout: StereoLayout::Off,
                    right: None,
                    game_width: None,
                },
            );
            return Ok(Duration::ZERO);
        };
        let view = view.ok_or("the host has no view of the game")?;
        // Lot SBS: the right eye's picture, made (again) at the main picture's size.
        let mut right_view = std::mem::take(&mut self.state.right_view);
        if stereo_layout == StereoLayout::Off {
            right_view = None;
        } else if right_view.as_ref().map(SceneView::size) != Some(view.size()) {
            right_view = self.graphics.new_view(view, view.size().0, view.size().1);
        }
        if std::mem::take(&mut self.pipeline.list_waiting) {
            session.exchange_draw_list(&mut self.pipeline.displayed);
        }
        // Without a new frame the conversion thread has nothing to do.
        let convert = session.has_captured_frame();
        self.pipeline.list_waiting = convert;
        let mut converting = StageClock::new(self.clock.enabled());
        let converting_clock = &mut converting;
        let (graphics, clock, ui, window, displayed) = (
            &mut self.graphics,
            &mut self.clock,
            &mut self.ui,
            &mut self.window,
            &self.pipeline.displayed,
        );
        let shadow_reported = &mut self.state.shadow_map_reported;
        let (converted, wait, drawn) = std::thread::scope(|threads| {
            let conversion = convert.then(|| {
                threads.spawn(move || {
                    let started = Instant::now();
                    session.convert_deferred(settings, live_scene, converting_clock);
                    started.elapsed()
                })
            });
            let drawn = if skip {
                Ok(())
            } else {
                let frame = SceneFrame {
                    draw_list: Some(displayed),
                    nes_picture: &[],
                    nes_picture_height: 0,
                    nes_picture_emphasis: &[],
                    nes_picture_rgb: &[],
                    nes_picture_hd: None,
                    nes_overlay_hd: None,
                };
                draw_eyes(
                    graphics,
                    (view, right_view.as_ref()),
                    &scene,
                    sbs_strength(strength),
                    &frame,
                    shadow_reported,
                    clock,
                )
            };
            let mark = clock.start();
            graphics.draw_window(
                window,
                Some(view),
                ui,
                (width, height),
                (view_height, view_bottom),
                StereoPicture {
                    layout: stereo_layout,
                    right: right_view.as_ref(),
                    game_width: rob_game_width,
                },
            );
            clock.stop(Stage::Ui, mark);
            let waiting = Instant::now();
            let converted = conversion.map_or(Duration::ZERO, |conversion| {
                conversion
                    .join()
                    .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
            });
            (converted, waiting.elapsed(), drawn)
        });
        self.state.right_rendered = right_view.is_some() && !skip;
        self.state.right_view = right_view;
        drawn?;
        self.clock.merge(&converting.take());
        self.clock.add(Stage::Wait, wait);
        self.clock.add_thread(Thread::Conversion, converted);
        if skip {
            self.state.skipped_frames += 1;
        } else {
            self.state.last_render_size = (scene_width, scene_height);
            self.state.scene_frames += 1;
        }
        Ok(converted.saturating_sub(wait))
    }

    /// Draws the scene into the offscreen buffer (unless the render-skip rule keeps the
    /// previous image), blits it under the interface and draws the interface.
    fn draw(&mut self, emulated: u32, width: i32, height: i32, real: f32) -> Result<(), String> {
        #[cfg(feature = "shaders")]
        self.request_shader();
        let ViewPlan {
            view_height,
            view_bottom,
            size: (scene_width, scene_height),
            skip,
        } = self.plan_view(emulated, width, height)?;
        if skip {
            self.state.skipped_frames += 1;
        } else {
            render_scene(
                &mut self.graphics,
                &mut self.host,
                &mut self.state,
                &mut self.clock,
            )?;
            self.state.last_render_size = (scene_width, scene_height);
            self.state.scene_frames += 1;
            // The engine's list is the one drawn now: a pipelined frame that follows draws it
            // again while the next is built.
            self.pipeline.list_waiting = !self.host.showing_two_dimensional();
        }
        let mark = self.clock.start();
        self.with_ui_frame(real, |ui, frame, sizes, debug| {
            ui.build(frame, sizes, debug);
        });
        let stereo = StereoPicture {
            layout: self.stereo_layout(),
            right: self
                .state
                .right_view
                .as_ref()
                .filter(|_| self.state.right_rendered),
            game_width: self.state.rob_game_width,
        };
        self.graphics.draw_window(
            &mut self.window,
            self.host.view(),
            &mut self.ui,
            (width, height),
            (view_height, view_bottom),
            stereo,
        );
        let shot = self.ui.advance_shots();
        if let Some(path) = shot.capture {
            self.graphics
                .capture_window(&self.window, width, height, &path);
        }
        if shot.finished {
            self.host.enqueue(Command::Quit, CommandArgs::default());
        }
        self.clock.stop(Stage::Ui, mark);
        Ok(())
    }

    /// Does what the interface asked: the lines of the log, the data folder in the file manager.
    fn carry_out_ui_effects(&mut self) {
        for effect in self.ui.take_effects() {
            match effect {
                UiEffect::Log(message) => log(&message),
                UiEffect::RevealFolder(folder) => reveal_folder(&folder),
                UiEffect::LeaveFullscreen => self.set_window_fullscreen(false),
                UiEffect::RestoreFullscreen => {
                    self.set_window_fullscreen(self.host.settings().fullscreen());
                }
            }
        }
    }

    /// Whether the pointer stays hidden while the game runs (owner requests, 2026-12-09): in
    /// full screen with `ui.hide_cursor_fullscreen`, while the interface does not need it.
    /// A Zapper aimed with the system pointer keeps it, unless that Zapper shows its sight,
    /// which is then drawn in its place. Otherwise, with `ui.hide_cursor_show_on_move`, it
    /// shows while it moves, except in a game whose Zapper aims with a RawInput device (a light
    /// gun moves it all the time). Sets [`Self::pointer_crosshair`] on the way.
    fn fullscreen_pointer_hidden(&mut self) -> bool {
        use crate::input::zapper_config::AimMode;
        self.pointer_crosshair = false;
        let settings = self.host.settings();
        if !settings.fullscreen() || !settings.hide_cursor_fullscreen() || self.ui.needs_pointer() {
            return false;
        }
        let zapper_ports = self.host.zapper_ports();
        let bindings = self.source.bindings();
        let zappers: Vec<&crate::input::zapper_config::ZapperConfig> = (0..2)
            .filter(|port| zapper_ports[*port])
            .map(|port| bindings.zapper_of_port(port, zapper_ports))
            .collect();
        let pointer = zappers
            .iter()
            .filter(|config| config.mode == AimMode::System);
        if pointer.clone().next().is_some() {
            let sight = pointer.clone().any(|config| config.sight);
            self.pointer_crosshair = sight;
            return sight;
        }
        let raw_gun = zappers.iter().any(|config| config.mode == AimMode::Raw);
        !settings.hide_cursor_show_on_move() || raw_gun
    }

    /// Puts the window in or out of full screen without touching `ui.fullscreen` (a native file
    /// dialog needs the window out of the way while it is open).
    fn set_window_fullscreen(&mut self, fullscreen: bool) {
        if let Err(error) = self.window.set_fullscreen(fullscreen) {
            log(&format!("the window state could not be changed: {error}"));
        }
        // As for any window-state change (FIX-1): the vsync interval is applied again.
        self.pacing.apply(&mut self.window, self.host.settings());
    }

    /// REQ-LOOP-052: the current game is stopped (End hook), the settings and the slot metadata
    /// are written, and nothing is auto-saved.
    #[cfg_attr(target_os = "emscripten", allow(dead_code))] // the browser never ends the loop
    fn finish(mut self) -> i32 {
        ImguiFrontend::close_capture(&mut self.source);
        let emulated_frames = self.host.emulated_frames();
        self.host.shutdown();
        // REQ-INP-050 / REQ-PERS-065: the bindings are written at exit as well as after each
        // change.
        self.source.flush_changes();
        self.host.games().save();
        // The Wii Remotes of Windows' Bluetooth are turned off, unless the player keeps them.
        if !self.source.bindings().passthrough().keep_on_exit {
            let _ = zax_platform::input::wiimote::windows_pair::turn_off();
        }
        finish(&self.options, &self.state, emulated_frames)
    }
}

fn load_settings(options: &AppOptions, paths: &UserDataPaths) -> (SettingsStore, SettingsModel) {
    let mut store = SettingsStore::new(paths);
    let mut model = SettingsModel::new();
    // The economical defaults of a PortMaster handheld; the Android package keeps the desktop's
    // (owner request: some devices are powerful, each player tunes for his own).
    // Not in the browser either: the web build runs as a handheld for its interface only.
    if options.handheld && !cfg!(any(target_os = "android", target_os = "emscripten")) {
        handheld::defaults::apply(&mut model);
    }
    if cfg!(target_os = "android") {
        handheld::defaults::apply_android(&mut model);
    }
    // Web build (owner request): starts on the fastest preset, without the real-time pad, whose
    // millisecond polling would hold the browser's only thread until each refresh.
    if cfg!(target_os = "emscripten") {
        handheld::defaults::apply_fastest(&mut model);
        model.set_environment_default(SettingId::EmuRealtimeInput, SettingValue::Bool(false));
        // The widescreen on by default (owner request): the ROMs made for it fill the page.
        model.set_environment_default(SettingId::VideoWidescreen, SettingValue::Enum(1));
    }
    // Rust-only (owner request): the region comes from the ROM header unless the user turned the
    // automatic mode off, so a European dump runs at 50 Hz (`emu.auto_tv_mode` is off in C#).
    model.set_environment_default(SettingId::EmuAutoTvMode, SettingValue::Bool(true));
    if let Some(locale) = options.system_locale.as_deref() {
        // Only the default: a saved `ui.language` (read next) always wins.
        model.set_environment_default(
            SettingId::UiLanguage,
            UiLanguage::from_locale(locale).code(),
        );
    }
    store.load(&mut model, OffsetDateTime::now_utc());
    // Rust-only (owner request): the widescreen, its margin and the built-in patches are options
    // of each game now, with no global choice left; a value an earlier version saved goes.
    for id in [
        SettingId::VideoWidescreen,
        SettingId::VideoWidescreenExtra,
        SettingId::VideoWidescreenAdvanced,
        SettingId::EmuBuiltinPatches,
        SettingId::EmuForcedPatch,
    ] {
        model.reset(id);
    }
    // The command line wins over the file, but only for the options it really carries (Q-066);
    // then the scene gets the values that came out of the two.
    command_line_settings::apply(options, &mut model);
    if !paths.is_writable {
        app_log::error(&format!(
            "Zaxnes: {}",
            paths.unwritable_message.clone().unwrap_or_default()
        ));
    }
    (store, model)
}

#[allow(clippy::struct_excessive_bools)] // The independent flags a launch carries.
struct HostParts<'a> {
    paths: &'a UserDataPaths,
    model: SettingsModel,
    scene: SceneState,
    catalog: LibraryGameCatalog,
    store: SettingsStore,
    asset_root: Option<&'a Path>,
    sample_rate: u32,
    audio: Option<AudioLink>,
    /// Whether the device that opened is the classic output of `v0.4.2` (AUDIO-2).
    classic_audio: bool,
    view: SceneView,
    /// `-noresume` (AMD-053 REQ-UI-213).
    suspend_resume: bool,
    /// `-emustats` (AMD-053 REQ-UI-213).
    emu_stats: bool,
    /// Whether the resolved tiles of a "3dh" profile are kept between runs (AMD-062
    /// REQ-PROF-082); `--no-tile-cache` turns it off.
    tile_cache: bool,
}

fn build_host(parts: HostParts<'_>) -> AppHost {
    let library: Box<dyn UiAudioLibrary> = match AudioAssets::try_open(parts.asset_root, log) {
        Some(files) => Box::new(files),
        None => Box::new(SynthAudioLibrary::new(parts.sample_rate)),
    };
    let mut mixer = AudioMixer::new(parts.sample_rate, Some(library), TrackRandom::new(seed()));
    mixer.set_volume(parts.model.effective_volume());
    // Owner (2026-11-17): no music in the interface, only its sound effects. The setting stays
    // in the model for the compatibility of settings.json, without effect.
    mixer.set_menu_music_enabled(false);
    let mut options =
        EmulationHostOptions::new(parts.paths.clone(), parts.model, parts.scene, parts.catalog);
    options.mixer = Some(mixer);
    options.script_log = Some(Box::new(|| Box::new(ConsoleScriptLog)));
    options.audio = parts.audio;
    options.classic_audio = parts.classic_audio;
    options.log = Some(Box::new(log));
    options.settings_store = Some(parts.store);
    options.confirm_with_interface = true;
    options.view = Some(parts.view);
    options.suspend_resume = parts.suspend_resume;
    // AMD-053 REQ-UI-213: the per-frame lines go to the log file only, which a normal launch
    // does not share with a parent console. Absent, the frame loop does nothing extra.
    options.emu_stats = parts
        .emu_stats
        .then(|| Box::new(app_log::file_line) as crate::emulation::host::LogFn);
    // AMD-062 REQ-PROF-082: `--no-tile-cache` starts from an empty resolved set.
    options.tile_cache = parts.tile_cache;
    EmulationHost::new(options)
}

/// The 3D profiles made for Zaxnes that the executable carries, into the user's profiles when
/// this version of the set is not there yet.
fn install_bundled_profiles(paths: &UserDataPaths) {
    match crate::bundled_profiles::install(paths) {
        Ok(names) if !names.is_empty() => {
            log(&format!("3D profiles installed: {}.", names.join(", ")));
        }
        Ok(_) => {}
        Err(error) => log(&format!("The 3D profiles could not be installed: {error}")),
    }
}

/// The user folder, and the file copy of the log opened in it. On a handheld, a root the
/// command line names that refuses writes is replaced by the per-user folder when that one
/// accepts them (Rust-only: the settings and the saves would otherwise be lost silently).
/// `FlappyZaxNes` into the ROM folder of the options (or the user data's `roms`) and the user's
/// profiles, when this version is not there yet; the path of its ROM when it was written now.
fn install_demo_game(paths: &UserDataPaths, model: &SettingsModel) -> Option<PathBuf> {
    match demo_game::install(paths, &roms_folder(paths, model)) {
        Ok(rom) => {
            if let Some(rom) = &rom {
                log(&format!("FlappyZaxNes installed: '{}'.", rom.display()));
            }
            rom
        }
        Err(error) => {
            log(&format!("FlappyZaxNes could not be installed: {error}"));
            None
        }
    }
}

/// The ROM folder of the options, or the user data's `roms`.
fn roms_folder(paths: &UserDataPaths, model: &SettingsModel) -> PathBuf {
    let folder = model
        .get(SettingId::UiRomsFolder)
        .as_text()
        .trim()
        .to_owned();
    if folder.is_empty() {
        paths.root.join("roms")
    } else {
        PathBuf::from(folder)
    }
}

/// Web build only (owner request, 2026-12-20): `AccuracyCoin` into the ROM folder, when this
/// version is not there yet; the path of its ROM when it was written now, for its options.
fn install_accuracy_coin(paths: &UserDataPaths, model: &SettingsModel) -> Option<PathBuf> {
    if !cfg!(target_os = "emscripten") {
        return None;
    }
    match crate::accuracy_coin::install(paths, &roms_folder(paths, model)) {
        Ok(rom) => {
            if let Some(rom) = &rom {
                log(&format!("AccuracyCoin installed: '{}'.", rom.display()));
            }
            rom
        }
        Err(error) => {
            log(&format!("AccuracyCoin could not be installed: {error}"));
            None
        }
    }
}

/// The slang shader pack into the user folder, when this version is not there yet.
#[cfg(feature = "shaders")]
fn install_shader_pack(paths: &UserDataPaths) {
    if !paths.is_writable {
        return;
    }
    let started = std::time::Instant::now();
    match crate::shader_pack::install(&paths.root) {
        Ok(true) => log(&format!(
            "Shader pack {} written to '{}' in {} ms.",
            crate::shader_pack::version(),
            crate::shader_pack::folder(&paths.root).display(),
            started.elapsed().as_millis()
        )),
        Ok(false) => {}
        Err(error) => log(&format!("The shader pack could not be written: {error}")),
    }
}

fn resolve_user_data(options: &AppOptions) -> UserDataPaths {
    let explicit = options.user_data_root.as_deref().map(Path::new);
    let mut paths = UserDataPaths::resolve(explicit, None, None);
    if !paths.is_writable && explicit.is_some() && options.handheld {
        let fallback = UserDataPaths::resolve(None, None, None);
        if fallback.is_writable {
            app_log::error(&format!(
                "Zaxnes: '{}' refuses writes; the user data goes to '{}' instead.",
                paths.root.display(),
                fallback.root.display()
            ));
            paths = fallback;
        }
    }
    if explicit.is_none()
        && paths.kind == crate::user_data_paths::UserDataRootKind::LocalAppData
        && paths
            .executable_directory
            .join(crate::user_data_paths::PORTABLE_MARKER_NAME)
            .is_file()
    {
        log(&format!(
            "the portable folder next to the program refuses writes; the user data is in '{}'.",
            paths.root.display()
        ));
    }
    // AMD-029 §2: the first run after the rename seeds the new root from the old one; the first
    // portable start, from the per-user root.
    if let Some(legacy) = &paths.migrated_from {
        log(&format!(
            "user data copied from '{}' to '{}'; the old folder was left untouched.",
            legacy.display(),
            paths.root.display()
        ));
    }
    open_log_file(&paths);
    paths
}

/// The start-up report of the display: SDL's driver and mode, the GL context it created and the
/// GL strings, with a warning when the renderer is a software one, or the wgpu adapter. Returns
/// the renderer's name and version for the statistics.
fn log_display(window: &HostWindow) -> (String, String) {
    log(&window.display_report());
    #[cfg(feature = "wgpu")]
    if let Some(display) = window.wgpu() {
        log(&display.report());
        return (display.adapter_name(), "wgpu".to_owned());
    }
    let gl = window.glow_context();
    log(&window.gl_config_report());
    log(&framebuffer::gl_report(&gl));
    if let Some(warning) = framebuffer::software_renderer_warning(&gl) {
        log(&warning);
    }
    framebuffer::gl_strings(&gl)
}

/// The window for the graphics API `video.backend` (or `--backend`) asks: a GL one, or a wgpu
/// one in the desktop builds. A wgpu window that cannot be made (no Vulkan driver, say) falls
/// back to GL, and the log says why.
fn open_window(
    options: &AppOptions,
    model: &SettingsModel,
    settings: &HostWindowSettings,
) -> Result<HostWindow, String> {
    let asked = Backend::from_setting(
        options
            .backend
            .unwrap_or_else(|| model.get(SettingId::VideoBackend).as_int()),
    );
    let (backend, why) = asked.available();
    if let Some(why) = why {
        log(&format!("{asked:?} asked: {why}; using {backend:?}."));
    }
    let graphics = backend.window_graphics();
    if graphics == WindowGraphics::Gl {
        return HostWindow::create(settings).map_err(|error| error.to_string());
    }
    match HostWindow::create(&HostWindowSettings {
        graphics,
        ..settings.clone()
    }) {
        Ok(window) => Ok(window),
        Err(error) => {
            log(&format!(
                "{backend:?} could not be opened ({error}); using OpenGL."
            ));
            HostWindow::create(settings).map_err(|error| error.to_string())
        }
    }
}

/// The scene renderer of the window's graphics and the picture it draws into.
fn open_graphics(
    window: &HostWindow,
    asset_root: Option<&Path>,
    paths: &UserDataPaths,
    group: bool,
    (width, height): (i32, i32),
) -> Result<(Graphics, SceneView), String> {
    #[cfg(feature = "wgpu")]
    if let Some(display) = window.wgpu() {
        if asset_root.is_some() {
            log("the skybox cubemaps of an asset folder are a GL-only option: the wgpu renderer draws the procedural skies.");
        }
        let mut renderer = zax_render::wgpu_backend::WgpuSceneRenderer::new(
            display.adapter(),
            display.device().clone(),
            display.queue().clone(),
            crate::graphics::WgpuView::FORMAT,
        )
        .map_err(|error| error.to_string())?;
        renderer.set_group_opaque_draws(group);
        let view = crate::graphics::WgpuView::new(display.device(), display.queue(), width, height);
        return Ok((Graphics::Wgpu(Box::new(renderer)), SceneView::Wgpu(view)));
    }
    let gl = window.glow_context();
    let view = OffscreenFramebuffer::new(Rc::clone(&gl), width, height)
        .map_err(|error| error.to_string())?;
    // The linked programs are kept in the user folder, where the next start finds them.
    let mut renderer = open_renderer(&gl, asset_root, paths)?;
    renderer.set_group_opaque_draws(group);
    Ok((
        Graphics::Gl {
            gl,
            renderer,
            potato: std::cell::RefCell::default(),
        },
        SceneView::Gl(view),
    ))
}

/// Opens the file copy of the log (Rust-only): in the user folder's `logs`, else next to the
/// executable, else in the temporary folder. The start-up report and the profiler reach it even
/// when the launcher loses the console. Says where the user data and the log are.
fn open_log_file(paths: &UserDataPaths) {
    let candidates = [
        paths.logs_directory.clone(),
        paths.executable_directory.join("logs"),
        std::env::temp_dir(),
    ];
    let (file, failures) = app_log::open_first(&candidates);
    match &file {
        Some(file) => log(&format!(
            "zaxnes {} ({}), log file '{}'",
            env!("CARGO_PKG_VERSION"),
            frame_profiler::build_profile(),
            file.display()
        )),
        None => app_log::error("Zaxnes: no log file could be created; the console has the log."),
    }
    for failure in failures {
        app_log::error(&format!(
            "Zaxnes: the log file could not be created at {failure}"
        ));
    }
    log(&format!(
        "user data folder '{}' ({})",
        paths.root.display(),
        if paths.is_writable {
            "writable"
        } else {
            "NOT writable: settings and saves will not be kept"
        }
    ));
    let packs = zax_nes::pack_files::report();
    log(&format!(
        "hack packs: {} built in, {} in '{}'",
        packs.embedded,
        packs.from_folder,
        packs.folder.as_deref().map_or_else(
            || "(no folder)".to_owned(),
            |folder| folder.display().to_string()
        )
    ));
}

/// The Rust-only choices of the host's loop: forced catch-up, rewind, emulation thread and
/// emulation ahead.
fn configure_pacing(host: &mut AppHost, options: &AppOptions) {
    host.catch_up = options.catch_up;
    // No rewind on a PortMaster handheld (owner request): its snapshot every 60 frames costs a
    // spike. The Android package has it, as the desktop (owner request).
    // The web build, a handheld for its interface only, keeps it too.
    host.rollback_enabled =
        !options.handheld || cfg!(any(target_os = "android", target_os = "emscripten"));
    host.separate_core = separate_core(options);
    // RO-2 part 4: a handheld build, `--handheld`, or a desktop opened in its console mode. It
    // is the launch-time choice of interface; F1 switching the presentation later does not make
    // a desktop a handheld.
    host.console_interface = options.handheld || options.console;
    // `ZAXNES_CORE_AHEAD=0` keeps the next frame waiting for the scripts of the last one.
    host.core_ahead = std::env::var("ZAXNES_CORE_AHEAD").map_or(true, |value| value.trim() != "0");
}

/// Whether the renderer reorders the opaque tiles by draw state, which batches far more of them
/// but may change a few edge pixels where two surfaces sit at the same depth:
/// `ZAXNES_GROUP_DRAWS=1` or `0`, else on a handheld only.
fn group_draws(options: &AppOptions) -> bool {
    match std::env::var(GROUP_DRAWS_VARIABLE)
        .as_deref()
        .map(str::trim)
    {
        Ok("1") => true,
        Ok("0") => false,
        _ => options.handheld,
    }
}

/// Whether each emulated frame runs on its own thread while the previous one is drawn:
/// `ZAXNES_SEPARATE_CORE=1` or `0`, else on a handheld only (the game reads its inputs one
/// displayed frame later).
fn separate_core(options: &AppOptions) -> bool {
    match std::env::var(SEPARATE_CORE_VARIABLE)
        .as_deref()
        .map(str::trim)
    {
        Ok("1") => true,
        Ok("0") => false,
        // The browser gives the program one thread.
        _ => options.handheld && !cfg!(target_os = "emscripten"),
    }
}

/// The variable that forces [`separate_core`].
const SEPARATE_CORE_VARIABLE: &str = "ZAXNES_SEPARATE_CORE";

/// The variable that forces [`group_draws`].
const GROUP_DRAWS_VARIABLE: &str = "ZAXNES_GROUP_DRAWS";

/// The saved bindings, a gamepad left at its defaults taking those of the handheld: the desktop's
/// pads play as in its console mode (owner request), the menu button, X, Y and L2 being the
/// console interface's, its face buttons where a handheld has them.
fn load_bindings(store: &mut FileInputBindingStore, device: bool) -> crate::input::InputBindings {
    let device_defaults = |bindings: &mut crate::input::InputBindings| {
        if cfg!(target_os = "android") {
            bindings.use_android_defaults();
        } else if device {
            bindings.use_handheld_defaults();
        } else {
            bindings.use_desktop_console_defaults();
        }
    };
    let mut bindings = crate::input::InputBindings::new();
    // Lot CONTROLLER: the file says what each pad type and each pad change over the defaults of
    // the device, so those are chosen before it is read; and once more after it, for the pads an
    // earlier version saved whole with its own defaults.
    device_defaults(&mut bindings);
    store.load(&mut bindings);
    let loaded = bindings.revision();
    device_defaults(&mut bindings);
    // A pad moved to the new defaults is written, so that the file says what it plays with.
    if bindings.revision() != loaded {
        store.save(&bindings);
    }
    bindings
}

/// Gives the Zapper of port 2 what the single Zapper of the former settings (`input.zapper_*`,
/// `retired` being what `settings.json` held of them) was set to, unless `input.json` already
/// holds its Zappers. Whether anything changed.
pub fn migrate_former_zapper(
    bindings: &mut crate::input::InputBindings,
    retired: &serde_json::Map<String, serde_json::Value>,
) -> bool {
    use crate::input::zapper_config::{ZapperConfig, ZapperSlot};
    if bindings.zappers_saved() {
        return false;
    }
    let Some(config) = ZapperConfig::from_former_settings(retired) else {
        return false;
    };
    let before = bindings.revision();
    bindings.set_zapper(ZapperSlot::Main, config);
    bindings.revision() != before
}

/// The Mega Bezel POTATO preset the OpenGL renderer's CRT television look was converted from.
#[cfg(feature = "shaders")]
const POTATO_SLANG_PRESET: &str =
    "bezel/Mega_Bezel/Presets/Variations/Screen-Only/Default/_5__POTATO.slangp";

/// Lot POTATO-GL: on a renderer with slang shaders, the CRT television look (`video.potato`) is
/// the slang preset it comes from, with the OpenGL chain's parameters, while the built-in
/// rendering draws the 2D picture head-on (`picture`) and no shader of the player's does (owner's
/// Retroid in Vulkan, 2026-12-19: the look did nothing). The OpenGL renderer takes no slang
/// preset: its own chain draws it.
#[cfg(feature = "shaders")]
fn potato_choice(
    settings: &zax_settings::model::SettingsModel,
    picture: bool,
    wide: bool,
) -> Option<zax_settings::shader_slots::ShaderChoice> {
    (picture && settings.get(SettingId::VideoPotato).as_bool()).then(|| {
        zax_settings::shader_slots::ShaderChoice {
            slot: zax_settings::shader_slots::ShaderSlot::of(false, wide),
            preset: POTATO_SLANG_PRESET.to_owned(),
            lines: zax_settings::shader_slots::CONSOLE_LINES.unsigned_abs(),
            parameters: crate::graphics::POTATO_PARAMETERS
                .iter()
                .map(|(name, value)| ((*name).to_owned(), *value))
                .collect(),
            fills_window: false,
            frames_picture: true,
        }
    })
}

/// The scene renderer, with its linked programs kept in the user folder.
fn open_renderer(
    gl: &Rc<glow::Context>,
    asset_root: Option<&Path>,
    paths: &UserDataPaths,
) -> Result<SceneRenderer, String> {
    SceneRenderer::with_program_cache(
        Rc::clone(gl),
        NeutralSceneAssets::try_open(asset_root)
            .map(|assets| Box::new(assets) as Box<dyn SceneAssets>),
        paths
            .is_writable
            .then(|| paths.root.join(SHADER_CACHE_FOLDER)),
    )
    .map_err(|error| error.to_string())
}

/// The start-up line of the frame profiler: the machine, the build, the render settings and
/// the pacing in force.
fn log_profiler_startup(
    model: &SettingsModel,
    pacing: DisplayPacingState,
    catch_up: CatchUp,
    group_draws: bool,
    separate_core: bool,
    smooth_gc: bool,
) {
    log(&frame_profiler::startup_report(
        &format!(
            "render scale {}, automatic resolution {}, render method {}, shadows {}, \
             MSAA setting {}, vsync {}, frame rate setting {}",
            model.res_scale_factor(),
            model.get(SettingId::VideoDynamicResolution).as_bool(),
            model.render_method(),
            model.shadow(),
            model.anti_alias(),
            model.vsync(),
            model.frame_rate()
        ),
        &format!("{pacing}, catch-up {catch_up:?}, grouped draws {group_draws}, separate core {separate_core}, Lua GC {}", if smooth_gc { "smooth" } else { "original" }),
    ));
}

fn log_window_icon(window: &mut HostWindow) {
    let (images, problems) = icon::load_embedded();
    let state = icon::apply(Some(window), &images);
    let detail = if problems.is_empty() {
        String::new()
    } else {
        format!(" [{}]", problems.join("; "))
    };
    log(&format!("{state}{detail}"));
}

/// The view of one displayed frame: its height under the menu bar, the scene size and whether
/// the render-skip rule keeps the previous image.
struct ViewPlan {
    view_height: i32,
    /// The pixels under the view: the touch pad's band in portrait, none otherwise.
    view_bottom: i32,
    size: (i32, i32),
    skip: bool,
}

#[allow(clippy::struct_excessive_bools)] // independent loop flags, not a state machine
struct RunState {
    rendered_frames: u64,
    scene_frames: u64,
    skipped_frames: u64,
    last_render_size: (i32, i32),
    /// The size of the view the scene fills, before any resolution scale: its ratio is the
    /// picture's, which the widescreen margins follow (the scene's own size moves with the
    /// automatic resolution, and its rounding with it).
    view_size: (i32, i32),
    /// Lot ROB: the width of the window the game keeps while the robot is drawn on its right.
    rob_game_width: Option<i32>,
    renderer_name: String,
    #[cfg_attr(target_os = "emscripten", allow(dead_code))] // the browser never ends the loop
    version: String,
    shadow_map_reported: bool,
    drag_origin: Option<[f32; 2]>,
    /// Lot ROB: where the drag turning the robot's view last was.
    robot_drag_origin: Option<[f32; 2]>,
    /// The pull on the head-on 2D picture (`crate::head_on_pull`).
    head_on_pull: crate::head_on_pull::HeadOnPull,
    /// Whether the game was in 2D last frame: going into it puts the picture head on.
    was_two_dimensional: bool,
    picture: Vec<u8>,
    /// Its rows.
    picture_height: usize,
    /// Its colour emphasis, empty without any (lot FIDPLUS-D2b).
    picture_emphasis: Vec<u8>,
    /// It decoded from the composite signal (`video.composite_signal`), three bytes a pixel;
    /// empty with the option off.
    picture_rgb: Vec<u8>,
    /// Lot FRAME-BLEND: the frames `video.frame_blend` mixes.
    frame_blend: crate::frame_blend::FrameBlend,
    /// Whether the game alternates its two halves (`video.frame_blend` Auto), and the debug
    /// notice of a change, shown the next frame.
    dither_watch: crate::frame_blend::DitherWatch,
    dither_notice: Option<bool>,
    /// The 2D background last written (owner, 2026-12-19): whether the picture was 2D and the
    /// scene's skybox and colour then, so that it is worked out again only on a change.
    background_2d: Option<(bool, zax_render::scene::SkyboxKind, zax_engine3d::palette::Rgb24)>,
    /// The sprites the smooth scrolling draws apart, mixed by the palette mix (four bytes a
    /// pixel), empty otherwise.
    overlay_rgba: Vec<u8>,
    /// A new number each time `overlay_rgba` is made (the HD picture's `generation`): with the
    /// same number, the GL renderer kept the first overlay it was sent, every frame after it.
    overlay_generation: u64,
    /// Lot HD-PACK: the game's HD pack and the HD picture of the frame shown.
    hd: crate::hd_pack::HdPackState,
    /// The scale of `hd.picture` when this frame has one, 0 otherwise.
    hd_scale: usize,
    composite: zax_nes::composite::RowDecoder,
    /// Whether its playfield is drawn between two frames (the experimental 120 Hz scrolling):
    /// every display frame is then drawn, a new emulated frame or not.
    picture_between: bool,
    /// Lot FRAME-BLEND: the beam simulator's subframes in force, below 2 without it.
    beam_subframes: u32,
    /// The emulated frames of this display frame, and the scrolling debug log
    /// (`ZAXNES_SCROLL_LOG`, a file path): one line per display frame.
    emulated_now: u32,
    /// The smooth scrolling's edge filled from the frame before: the 2D pictures (256 wide,
    /// colour indices, before the overscan) of the frame before the one shown and of the one
    /// shown.
    edge_frames: [Vec<u8>; 2],
    /// When this display frame began, on the frame pacer's clock.
    frame_time: f64,
    scroll_log: Option<std::fs::File>,
    /// Lot FIDPLUS-B step 5: the frames the real-time pad finished while the last displayed frame
    /// waited for its swap, which the next one shows.
    carried_frames: u32,
    /// A quit the real-time pad's event pump saw, acted on at the next frame.
    close_requested: bool,
    /// When the last swap returned: the display's refresh, the start of the wait the real-time
    /// pad fills.
    last_swap: Option<Instant>,
    /// How long the last frame's scene and draw took (`emu.late_present`'s margin).
    last_render: Duration,
    /// Lot SBS: the last 2D picture of each eye of a Famicom 3D System game (left, right), both
    /// `None` for every other game.
    eyes: [Option<EyePicture>; 2],
    /// Lot SBS: the picture of the right eye, made the first time one is drawn.
    right_view: Option<SceneView>,
    /// Lot BEZELS: the game's bezel, made the first time one is wanted.
    bezels: Option<crate::bezels::show::BezelShow>,
    /// Lot BEZELS: the bezel of the ROM of this path, looked up once per ROM.
    bezel_of_rom: Option<(String, Option<crate::bezels::Bezel>)>,
    /// The Mega Bezel background that could not be made from the game's bezel, not tried again.
    #[cfg_attr(not(feature = "shaders"), allow(dead_code))]
    mega_bezel_failed: Option<PathBuf>,
    /// The Mega Bezel's background while it is wanted: the bezel file and window aspect bucket
    /// it was made for, and its pixels.
    #[cfg(feature = "shaders")]
    mega_bezel_image: Option<(PathBuf, i32, zax_platform::slang_chain::SharedImage)>,
    /// Whether `right_view` holds this frame's right eye.
    right_rendered: bool,
}

/// Lot SBS: the 2D picture of one eye, as `RunState` keeps the displayed one.
#[derive(Debug, Default)]
struct EyePicture {
    picture: Vec<u8>,
    height: usize,
    emphasis: Vec<u8>,
    rgb: Vec<u8>,
}

impl EyePicture {
    /// The frame that shows this picture.
    fn frame(&self) -> SceneFrame<'_> {
        SceneFrame {
            draw_list: None,
            nes_picture: &self.picture,
            nes_picture_height: self.height,
            nes_picture_emphasis: &self.emphasis,
            nes_picture_rgb: &self.rgb,
            // An eye of a Famicom 3D System game is drawn as the console drew it: no HD pack.
            nes_picture_hd: None,
            nes_overlay_hd: None,
        }
    }
}

impl RunState {
    fn new(renderer_name: String, version: String) -> Self {
        Self {
            rendered_frames: 0,
            scene_frames: 0,
            skipped_frames: 0,
            last_render_size: (0, 0),
            view_size: (0, 0),
            rob_game_width: None,
            renderer_name,
            version,
            shadow_map_reported: false,
            drag_origin: None,
            robot_drag_origin: None,
            head_on_pull: crate::head_on_pull::HeadOnPull::new(),
            was_two_dimensional: false,
            picture: Vec::new(),
            picture_height: 0,
            picture_emphasis: Vec::new(),
            picture_rgb: Vec::new(),
            frame_blend: crate::frame_blend::FrameBlend::default(),
            dither_watch: crate::frame_blend::DitherWatch::default(),
            dither_notice: None,
            background_2d: None,
            overlay_rgba: Vec::new(),
            overlay_generation: 0,
            hd: crate::hd_pack::HdPackState::default(),
            hd_scale: 0,
            composite: zax_nes::composite::RowDecoder::default(),
            picture_between: false,
            beam_subframes: 0,
            emulated_now: 0,
            edge_frames: [Vec::new(), Vec::new()],
            frame_time: 0.0,
            scroll_log: std::env::var_os("ZAXNES_SCROLL_LOG")
                .and_then(|path| std::fs::File::create(path).ok()),
            carried_frames: 0,
            close_requested: false,
            last_swap: None,
            last_render: Duration::ZERO,
            eyes: [None, None],
            right_view: None,
            bezels: None,
            bezel_of_rom: None,
            mega_bezel_failed: None,
            #[cfg(feature = "shaders")]
            mega_bezel_image: None,
            right_rendered: false,
        }
    }
}

/// The columns the 2D picture is widened by on each side while the smooth scrolling is on: the
/// most a frame's scroll leaves bare.
const EDGE_STRIP: usize = 8;

/// Widens `buffer`, `rows` rows of `from` values, to rows of `to`, centred, `fill` in the new
/// columns.
fn widen_rows(buffer: &mut Vec<u8>, rows: usize, from: usize, to: usize, fill: u8) {
    if from == 0 || to <= from || buffer.len() != rows * from {
        return;
    }
    let side = (to - from) / 2;
    let mut wide = vec![fill; rows * to];
    for (row, source) in wide.chunks_mut(to).zip(buffer.chunks(from)) {
        row[side..side + from].copy_from_slice(source);
    }
    *buffer = wide;
}

/// The smooth scrolling's edge (owner request, 2026-11-28, always on with it): the 2D picture,
/// 256 wide, widened by [`EDGE_STRIP`] columns each side, left out, and the strip the smooth
/// scrolling uncovers on the side the camera leaves filled from the frame before. The picture is shown shifted back
/// toward the frame before's camera, `motion` pixels behind, so the columns that frame showed at
/// that edge are the ones at the same place in the world. Filled only on the rows that scroll,
/// on a side the overscan does not cut (`open`), and when the two frames match next to the
/// strip (not on a flash or a room changed); left out otherwise, as without the option.
fn fill_bare_edge(
    state: &mut RunState,
    overlay: &mut Vec<u8>,
    smooth: Option<((f32, i32, i32), f32)>,
    open: (bool, bool),
) {
    const HIDDEN: u8 = zax_render::interop::HIDDEN_PIXEL;
    const WIDE: usize = 256 + 2 * EDGE_STRIP;
    let rows = state.picture_height;
    if rows < 240 || state.picture.len() != rows * 256 {
        return;
    }
    let previous = &state.edge_frames[0];
    let current = &state.edge_frames[1];
    let mut strip: Option<(bool, usize, usize, usize)> = None;
    // Only a picture shifted back toward the frame before (the run-ahead's smoothing): a hack's
    // camera slides it ahead, toward the next frame, which is not there yet.
    let behind = smooth.filter(|((shift, _, _), motion)| shift * motion < 0.0);
    if let Some(((_, start, end), motion)) = behind {
        #[allow(clippy::cast_possible_truncation)] // -8..=8.
        let motion = motion.round() as i32;
        let top = (rows - 240) / 2;
        let start = top + usize::try_from(start.clamp(0, 240)).unwrap_or(0);
        let end = top + usize::try_from(end.clamp(0, 240)).unwrap_or(0);
        let width = usize::try_from(motion.unsigned_abs())
            .unwrap_or(0)
            .min(EDGE_STRIP);
        let left = motion > 0;
        let matching = previous.len() == current.len()
            && current.len() == state.picture.len()
            && width > 0
            && start < end
            && if left { open.0 } else { open.1 }
            && frames_match(previous, current, (start, end), width, left);
        if matching {
            strip = Some((left, width, start, end));
        }
    }
    let mut wide = vec![HIDDEN; rows * WIDE];
    for (row, source) in wide.chunks_mut(WIDE).zip(state.picture.chunks(256)) {
        row[EDGE_STRIP..EDGE_STRIP + 256].copy_from_slice(source);
    }
    if let Some((left, width, start, end)) = strip {
        for row in start..end {
            let from = &previous[row * 256..(row + 1) * 256];
            let into = &mut wide[row * WIDE..(row + 1) * WIDE];
            if left {
                into[EDGE_STRIP - width..EDGE_STRIP].copy_from_slice(&from[..width]);
            } else {
                into[EDGE_STRIP + 256..EDGE_STRIP + 256 + width]
                    .copy_from_slice(&from[256 - width..]);
            }
        }
    }
    state.picture = wide;
    if !overlay.is_empty() {
        widen_rows(overlay, rows, 256, WIDE, HIDDEN);
    }
}

/// Whether the frame before, `width` pixels behind on the side `left` (the camera moved right),
/// shows what the frame shown does next to that edge: nine pixels in ten the same over the 16
/// columns there, on the rows that scroll.
fn frames_match(
    previous: &[u8],
    current: &[u8],
    (start, end): (usize, usize),
    width: usize,
    left: bool,
) -> bool {
    const COLUMNS: usize = 16;
    let (mut same, mut total) = (0usize, 0usize);
    for row in start..end {
        let base = row * 256;
        for column in 0..COLUMNS {
            // Column `i` of the frame shown is column `i + width` of the frame before when the
            // camera moved right, `i - width` when it moved left.
            let (shown, before) = if left {
                (column, column + width)
            } else {
                (255 - column, 255 - column - width)
            };
            total += 1;
            same += usize::from(current[base + shown] == previous[base + before]);
        }
    }
    total > 0 && same * 10 >= total * 9
}

/// The view of the smooth scrolling (`emu.smooth_scroll_view`): the band it slides of `picture`
/// (NES colour indexes, `height` rows, its vertical margin centred) in reds, its brightness kept,
/// the sprites it keeps still (`overlay`) in greens; the blacks stay black.
fn tint_smooth_band(
    picture: &mut [u8],
    height: usize,
    (start, end): (i32, i32),
    overlay: &mut [u8],
) {
    const HIDDEN: u8 = 0xFF;
    let recolour = |pixel: &mut u8, hue: u8| {
        if *pixel != HIDDEN && *pixel & 0x0F < 0x0D {
            *pixel = (*pixel & !0x0F) | hue;
        }
    };
    let width = picture.len() / height.max(1);
    let margin_y = height.saturating_sub(240) / 2;
    let line = |screen: i32| usize::try_from(screen).map_or(0, |screen| margin_y + screen);
    let from = if start <= 0 { 0 } else { line(start) };
    let to = if end >= 240 { height } else { line(end) };
    for row in picture.chunks_mut(width.max(1)).take(to).skip(from) {
        for pixel in row.iter_mut() {
            recolour(pixel, 0x06);
        }
    }
    for pixel in overlay.iter_mut() {
        recolour(pixel, 0x0A);
    }
}

fn to_i32(value: u32) -> i32 {
    i32::try_from(value).unwrap_or(i32::MAX)
}

#[allow(clippy::cast_possible_truncation)] // the C# `(int)MathF.Round(ChromeHeight)`
fn to_i32_f(value: f32) -> i32 {
    value.round() as i32
}

fn seed() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| u64::from(elapsed.subsec_nanos()))
}

fn smoke_banner(options: &AppOptions) -> String {
    if options.smoke_emulated_frames > 0 {
        format!(
            "Zaxnes smoke test: playing {} emulated frames.",
            options.smoke_emulated_frames
        )
    } else {
        format!(
            "Zaxnes smoke test: rendering {} frames.",
            options.smoke_test_frames
        )
    }
}

fn smoke_run_is_over(options: &AppOptions, host: &AppHost, state: &RunState) -> bool {
    if options.smoke_emulated_frames > 0 {
        u64::try_from(host.emulated_frames()).unwrap_or(0) >= options.smoke_emulated_frames
    } else {
        state.rendered_frames >= u64::from(options.smoke_test_frames)
    }
}

#[cfg_attr(target_os = "emscripten", allow(dead_code))] // the browser never ends the loop
fn finish(options: &AppOptions, state: &RunState, emulated: i64) -> i32 {
    if !options.smoke_test {
        return 0;
    }
    let emulated = u64::try_from(emulated).unwrap_or(0);
    println!(
        "Zaxnes smoke test: rendered {} frames and emulated {emulated} on {} ({}).",
        state.rendered_frames, state.renderer_name, state.version
    );
    if options.smoke_emulated_frames > 0 {
        // AMD-024 REQ-PUB-001: what the run had to reach is a number of emulated frames, that is
        // a duration of play, not a number of redraws.
        if emulated >= options.smoke_emulated_frames {
            return 0;
        }
        eprintln!(
            "Zaxnes smoke test: expected {} emulated frames, only {emulated} were produced.",
            options.smoke_emulated_frames
        );
        return 1;
    }
    if state.rendered_frames >= u64::from(options.smoke_test_frames) {
        return 0;
    }
    eprintln!(
        "Zaxnes smoke test: expected {} frames, only {} rendered.",
        options.smoke_test_frames, state.rendered_frames
    );
    1
}

fn publish_settings_to_scene(model: &SettingsModel, scene: &mut SceneState) {
    scene_script_bridge::push_settings(model, scene);
    scene.settings.skip_render = model.skip_frame();
    scene.settings.set_target_frame_rate(model.frame_rate());
    scene.settings.set_vsync(model.vsync());
    scene.settings.set_anti_alias(model.anti_alias());
    scene.camera.snap_to_setpoints();
}

/// Which output is open, and everything the main thread needs of it (AUDIO-2).
///
/// The choice is made **once**, when the device opens, from `audio.classic_output`; nothing reads
/// that setting again. What it costs the loop afterwards is the one `match` of [`pump_audio`] per
/// rendered frame — no second device, no dispatch through a trait object, nothing per sample.
enum AudioPath {
    /// No device: either `--no-audio` or a machine SDL found no sound card on.
    Silent,
    /// The default output (AUDIO-1, Q-153): SDL's own thread pulls the stream, which reads the
    /// core's ring itself, and the main thread only keeps the programme ring a few tens of
    /// milliseconds ahead.
    Pull {
        /// The open device. Nothing reads it: it is held so that it outlives the stream it pulls
        /// from, since dropping it closes the device and stops the callbacks.
        #[allow(dead_code)]
        device: AudioOutput,
        /// The main thread's end of the stream's programme ring (menu music, interface sounds).
        program: ProgramWriter,
        /// The block the mixer produces the programme into, allocated once.
        block: Vec<f32>,
    },
    /// The classic output of `v0.4.2` (`audio.classic_output`): the main thread tops an SDL queue
    /// of four 512-frame blocks up once per rendered frame, mixing the console into each.
    Classic { device: ClassicAudioOutput },
}

impl AudioPath {
    /// Whether this is the classic output, which is what the host branches on.
    const fn is_classic(&self) -> bool {
        matches!(self, Self::Classic { .. })
    }
}

/// What opening the audio device produced: the path the loop keeps, the rate it opened at, and
/// the handles the host needs on the stream when the default output is the one that opened.
struct OpenedAudio {
    path: AudioPath,
    sample_rate: u32,
    link: Option<AudioLink>,
}

/// Opens the output `classic` asks for: `false` — the default — the pull output of AUDIO-1,
/// `true` the queue of `v0.4.2` (AUDIO-2). `latency_ms` belongs to the pull output alone; the
/// classic one has the fixed four blocks it always had.
fn open_audio(
    options: &AppOptions,
    sdl: &sdl2::Sdl,
    latency_ms: f32,
    classic: bool,
) -> OpenedAudio {
    let default_rate = u32::try_from(PREFERRED_SAMPLE_RATE).unwrap_or(48_000);
    let silent = OpenedAudio {
        path: AudioPath::Silent,
        sample_rate: default_rate,
        link: None,
    };
    if !options.audio {
        return silent;
    }
    if classic {
        return open_classic_audio(sdl, default_rate).unwrap_or_else(|error| {
            log(&format!("no audio output ({error}); the host runs silent."));
            silent
        });
    }
    // The stream is built inside, once SDL has said what rate and block size it gave us: both
    // size its buffers, and the rate turns the latency in milliseconds into frames.
    let opened = AudioOutput::open(sdl, |freq, block_frames| {
        let rate = u32::try_from(freq).unwrap_or(default_rate);
        // What the core's ring can hold bounds the latency, since the core is not to change
        // (Q-153 §3).
        let usable = audio_stream::usable_latency_ms(
            rate,
            audio_stream::core_ring_samples(rate),
            latency_ms,
        );
        if usable < latency_ms - 0.5 {
            log(&format!(
                "audio latency {latency_ms:.0} ms is more than the core's ring can hold; using {usable:.0} ms."
            ));
        }
        let target = audio_stream::frames_of_ms(rate, usable);
        let (stream, control, console, program) = AudioStream::open(rate, block_frames, target);
        let link = AudioLink {
            control,
            console,
            sample_rate: rate,
        };
        let render: Box<dyn zax_platform::AudioRender> = Box::new(stream);
        (render, (link, program))
    });
    match opened {
        Ok((device, (link, program))) => {
            let rate = u32::try_from(device.sample_rate()).unwrap_or(default_rate);
            log(&format!(
                "audio: {rate} Hz, blocks of {} frames, target latency {:.0} ms.",
                device.block_frames(),
                link.target_ms()
            ));
            OpenedAudio {
                path: AudioPath::Pull {
                    device,
                    program,
                    // One block of programme, the size the mixer works in.
                    block: vec![0.0; crate::audio::audio_mixer::BLOCK * 2],
                },
                sample_rate: rate,
                link: Some(link),
            }
        }
        Err(error) => {
            log(&format!("no audio output ({error}); the host runs silent."));
            silent
        }
    }
}

/// The classic output of `v0.4.2` (AUDIO-2): no stream, no link, no latency to negotiate — the
/// device is an SDL queue and the mixer fills it from the main thread.
fn open_classic_audio(sdl: &sdl2::Sdl, default_rate: u32) -> Result<OpenedAudio, PlatformError> {
    let device = ClassicAudioOutput::open(sdl)?;
    let rate = u32::try_from(device.sample_rate()).unwrap_or(default_rate);
    log(&format!(
        "audio: {rate} Hz, the classic output of v0.4.2 ({} blocks of {} frames); \
         audio.latency_ms and the output counters do not apply to it.",
        zax_platform::audio::BLOCK_COUNT,
        zax_platform::audio::BLOCK_FRAMES
    ));
    Ok(OpenedAudio {
        path: AudioPath::Classic { device },
        sample_rate: rate,
        link: None,
    })
}

fn report_startup_problems(host: &mut AppHost, paths: &UserDataPaths) {
    use crate::emulation::notification_center::{NotificationSeverity, DEFAULT_SECONDS};
    if host.legacy_slots.was_recovered {
        host.notifications.show(
            "Save slots were rebuilt from the state files.",
            DEFAULT_SECONDS,
            NotificationSeverity::Warning,
        );
    }
    let messages: Vec<String> = host
        .settings_store()
        .map(|store| store.messages().to_vec())
        .unwrap_or_default();
    for message in messages {
        host.notifications
            .show(&message, DEFAULT_SECONDS, NotificationSeverity::Warning);
    }
    if let Some(message) = &paths.unwritable_message {
        host.notifications.show_error(message);
    }
}

fn start_game_from_command_line(
    host: &mut AppHost,
    options: &AppOptions,
    startup_game: Option<&str>,
) {
    let Some(rom) = options.rom_path.as_deref() else {
        log("no --rom given; the window opens on the ROM list of the console mode (F1: the welcome screen).");
        return;
    };
    let full: PathBuf = std::path::absolute(rom).unwrap_or_else(|_| PathBuf::from(rom));
    let full = full.to_string_lossy().into_owned();
    // Lot LAUNCH-OUTSIDE: an archive of several games is not played; the list shows its games,
    // under "Back to library".
    if let Some(games) = crate::emulation::rom_file::several_games(Path::new(&full)) {
        for game in &games {
            host.mark_outside_library(&game.to_string_lossy());
        }
        log(&format!(
            "{full} holds {} games: the list shows them.",
            games.len()
        ));
        return;
    }
    // Back to the list shows this file alone, under "Back to library".
    host.mark_outside_library(&full);
    if let Some(movie) = options.movie_path.as_deref() {
        let movie = std::path::absolute(movie).unwrap_or_else(|_| PathBuf::from(movie));
        host.play_movie_after_launch(&movie.to_string_lossy());
    }
    // A smoke test must never stop on a dialog, so it takes the resolved entry, "2D Mode" when
    // no profile was named, rather than the interactive flow.
    if options.profile.is_some() || options.smoke_test {
        if let Some(game_id) = startup_game {
            host.launch_rom_with_profile(&full, game_id);
            return;
        }
    }
    // Owner request: a ROM given on the command line plays at once, never through the chooser.
    host.open_rom_from_command_line(&full);
}

/// Lot ROB: a drag that starts over the robot turns its view and the wheel (a pinch on a touch
/// screen) zooms it, until the button is released. Whether the pointer is the robot's.
fn steer_robot(ui: &mut ImguiFrontend, snapshot: &InputSnapshot, state: &mut RunState) -> bool {
    let over = ui.robot_hand_shown();
    let dragging = snapshot.left_button && (state.robot_drag_origin.is_some() || over);
    if !dragging {
        state.robot_drag_origin = None;
    }
    if !over && !dragging {
        return false;
    }
    let mut drag = [0.0; 2];
    if dragging {
        if let Some(origin) = state.robot_drag_origin {
            // The screen y axis points down.
            drag = [
                snapshot.pointer[0] - origin[0],
                origin[1] - snapshot.pointer[1],
            ];
        }
        state.robot_drag_origin = Some(snapshot.pointer);
    }
    ui.steer_robot(drag, if over { snapshot.wheel } else { 0.0 });
    true
}

/// Lot ROB: while the camera's controls are the robot's (`Command::ToggleRobotCamera`), the
/// rotations and the zoom the players hold turn and zoom its view, at the game camera's rates,
/// and are taken out of `snapshot`: the game's camera does not see them.
fn steer_robot_with_camera_controls(
    ui: &mut ImguiFrontend,
    host: &AppHost,
    snapshot: &mut InputSnapshot,
    real: f32,
) {
    use crate::input::input_action::InputAction;
    use controls::CameraAction;
    use zax_render::geometry::{DRAG_DEGREES_PER_PIXEL, ROTATION_DEGREES_PER_SECOND};
    /// Notches of the wheel a second a held zoom is worth.
    const ZOOM_NOTCHES_PER_SECOND: f32 = 6.0;
    if !host.robot_camera() {
        return;
    }
    let held = to_camera_actions(routing::camera_sources(
        snapshot.player_one,
        snapshot.player_two,
        host.port_type(0),
        host.port_type(1),
    ));
    let keep = !InputAction::CAMERA_MASK.bits();
    snapshot.player_one = InputAction::from_bits(snapshot.player_one.bits() & keep);
    snapshot.player_two = InputAction::from_bits(snapshot.player_two.bits() & keep);
    if host.state() != EmulationState::Running {
        return;
    }
    // As a drag would: a rotation to the right is a drag to the right, one up a drag up.
    let pixels = ROTATION_DEGREES_PER_SECOND * real / DRAG_DEGREES_PER_PIXEL;
    let axis = |less: CameraAction, more: CameraAction| {
        if held.contains(less) {
            -1.0
        } else if held.contains(more) {
            1.0
        } else {
            0.0
        }
    };
    let turn = axis(CameraAction::ROTATE_LEFT, CameraAction::ROTATE_RIGHT);
    let tilt = axis(CameraAction::ROTATE_DOWN, CameraAction::ROTATE_UP);
    let zoom = -axis(CameraAction::ZOOM_IN, CameraAction::ZOOM_OUT);
    ui.steer_robot(
        [turn * pixels, tilt * pixels],
        zoom * ZOOM_NOTCHES_PER_SECOND * real,
    );
}

fn handle_camera_input(
    host: &mut AppHost,
    snapshot: &InputSnapshot,
    real: f32,
    state: &mut RunState,
) {
    // REQ-SCN-018 / REQ-INP-083: the camera controls only act while the game is running —
    // and, for the editor (EDITOR-1), while a movie is paused, to look around a frame.
    let paused_movie = host.state() == EmulationState::Paused && host.movie_position().is_some();
    if host.state() != EmulationState::Running && !paused_movie {
        state.drag_origin = None;
        return;
    }
    // REQ-INP-080: a player whose port is in Zapper does not drive the camera.
    let camera_actions = to_camera_actions(routing::camera_sources(
        snapshot.player_one,
        snapshot.player_two,
        host.port_type(0),
        host.port_type(1),
    ));
    let scene = host.scene_mut();
    // Rust-only (owner request): going into 2D puts the picture head on.
    if scene.two_dimensional_mode && !state.was_two_dimensional {
        scene.picture_head_on = true;
    }
    state.was_two_dimensional = scene.two_dimensional_mode;
    if scene.two_dimensional_mode && scene.picture_head_on {
        pull_head_on(scene, snapshot, camera_actions, real, state);
        return;
    }
    state.head_on_pull.clear();
    scene.picture_tilt = [0.0; 2];
    controls::apply(&mut scene.camera, camera_actions, real);
    // REQ-INP-090: the wheel is ignored over a piece of interface and while a zoom action is
    // held; 5 scene units per notch (DEC-08-3).
    if snapshot.wheel != 0.0 && !snapshot.pointer_over_ui {
        controls::apply_wheel(&mut scene.camera, snapshot.wheel, camera_actions);
    }
    // REQ-INP-091: left-button drag orbits, 0.1 degrees per pixel.
    if snapshot.left_button && !snapshot.pointer_over_ui {
        if let Some(origin) = state.drag_origin {
            // The screen y axis points down, so the vertical delta is negated (REQ-SCN-017).
            controls::apply_drag(
                &mut scene.camera,
                snapshot.pointer[0] - origin[0],
                origin[1] - snapshot.pointer[1],
            );
        }
        state.drag_origin = Some(snapshot.pointer);
    } else {
        state.drag_origin = None;
    }
}

/// The 2D picture seen head on (Rust-only, owner request): the camera does not turn, the
/// rotation asked for (camera actions, a drag; not the zoom) pulls the picture instead, which
/// gives way to the camera past the gauge's limit (`crate::head_on_pull`).
fn pull_head_on(
    scene: &mut SceneState,
    snapshot: &InputSnapshot,
    camera_actions: controls::CameraAction,
    real: f32,
    state: &mut RunState,
) {
    use crate::head_on_pull::Pull;
    use zax_render::numerics::Vector3;
    // The rotation asked for, on a copy of the camera (its zoom is not kept).
    let mut asked = scene.camera.clone();
    controls::apply(&mut asked, camera_actions, real);
    if snapshot.left_button && !snapshot.pointer_over_ui {
        if let Some(origin) = state.drag_origin {
            controls::apply_drag(
                &mut asked,
                snapshot.pointer[0] - origin[0],
                origin[1] - snapshot.pointer[1],
            );
        }
        state.drag_origin = Some(snapshot.pointer);
    } else {
        state.drag_origin = None;
    }
    let before = scene.camera.current().angles;
    let after = asked.current().angles;
    match state
        .head_on_pull
        .update([after.x - before.x, after.y - before.y], real)
    {
        Pull::Held(tilt) => scene.picture_tilt = tilt,
        Pull::Released(tilt, whole) => {
            let clipping = scene.picture_clipping();
            scene.camera.leave_picture_view(
                clipping,
                Vector3::new(tilt[0], tilt[1], 0.0),
                Vector3::new(whole[0], whole[1], 0.0),
            );
            scene.picture_head_on = false;
            scene.picture_tilt = [0.0; 2];
        }
    }
}

/// The height of the game's view in a window `width` wide with `height` pixels under its menu
/// bar, and the band left under it: in portrait on a touch screen, the whole width at 4:3 on top
/// and the rest for the touch pad (owner request); the whole height otherwise.
#[must_use]
pub fn portrait_view(width: i32, height: i32) -> (i32, i32) {
    if !zax_platform::input::touch::offered() || height <= width {
        return (height, 0);
    }
    let view = (width * 3 / 4).clamp(1, height);
    (view, height - view)
}

/// The orientation the screen may take, from the settings.
fn orientation_of(
    settings: &zax_settings::model::SettingsModel,
) -> zax_platform::window::Orientation {
    zax_platform::window::Orientation::from_setting(settings.get(SettingId::UiOrientation).as_int())
}

/// The touch pad's size and vibrations, from the settings.
fn touch_options(
    settings: &zax_settings::model::SettingsModel,
) -> zax_platform::input::touch::TouchOptions {
    use zax_settings::catalogue::SettingId;
    #[allow(clippy::cast_precision_loss)] // 50 to 175 percent.
    let scale = settings
        .get(SettingId::InputTouchScale)
        .as_int()
        .clamp(25, 300) as f32
        / 100.0;
    zax_platform::input::touch::TouchOptions {
        scale,
        haptic_dpad: settings.get(SettingId::InputTouchHapticDpad).as_int(),
        haptic_buttons: settings.get(SettingId::InputTouchHapticButtons).as_int(),
        extra: settings.get(SettingId::InputTouchExtra).as_int() != 0,
        ab: settings.get(SettingId::InputTouchAb).as_int() != 0,
    }
}

fn update_cursor(
    cursor: &mut CursorAutoHide,
    host: &AppHost,
    input: &mut SdlInput,
    snapshot: &InputSnapshot,
    (real, robot_hand, always_hidden): (f32, bool, bool),
) {
    use zax_platform::input::PointerDevice as _;
    let visible = cursor.update(
        host.state() == EmulationState::Running,
        snapshot.pointer_moved,
        real,
    ) || cfg!(target_os = "emscripten"); // Web: the page keeps the mouse (it clicks the pad).
                                         // Lot ROB: over the robot the hand is the pointer. In full screen with the pointer hidden,
                                         // nothing while the game runs.
    let visible =
        visible && !robot_hand && !(always_hidden && host.state() == EmulationState::Running);
    if input.pointer.cursor_visible() != visible {
        input.pointer.set_cursor_visible(visible);
    }
}

/// The percentages of the `video.widescreen_extra` choices, by index.
const WIDESCREEN_EXTRA_PERCENT: [u16; 14] =
    [0, 5, 10, 15, 20, 25, 30, 40, 50, 75, 100, 150, 200, 300];

/// Lot BEZELS: where the head-on picture of `aspect` is in a view of `view` without a bezel:
/// the place an integer scaling gives it (`frame`), else as high as the view lets it, centred.
#[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)] // Screen sizes.
fn picture_place(
    view: (i32, i32),
    aspect: f32,
    frame: Option<zax_render::camera::PictureFrame>,
) -> crate::bezels::layout::Place {
    let (width, height) = (view.0.max(1) as f32, view.1.max(1) as f32);
    let aspect = if aspect.is_finite() && aspect > 0.0 {
        aspect
    } else {
        4.0 / 3.0
    };
    let (picture_height, centre) = frame.map_or_else(
        || ((width / aspect).min(height), [width / 2.0, height / 2.0]),
        |frame| {
            (
                frame.height * height,
                [
                    width / 2.0 + frame.offset[0] * height,
                    height / 2.0 + frame.offset[1] * height,
                ],
            )
        },
    );
    let picture_width = picture_height * aspect;
    crate::bezels::layout::Place {
        x: (centre[0] - picture_width / 2.0).round() as i32,
        y: (centre[1] - picture_height / 2.0).round() as i32,
        width: picture_width.round() as i32,
        height: picture_height.round() as i32,
    }
}

/// The widescreen margin, in NES pixels on each side, that the `video.widescreen` choice offers
/// a ROM made for the extension: none, enough to fill the view's `size` (width, height, before
/// any resolution scale) with a 240-line picture, or enough for a fixed ratio; then `extra`
/// (`video.widescreen_extra`, an index into [`WIDESCREEN_EXTRA_PERCENT`]) wider, so that the 3D
/// objects at the edges of the view are already whole when they come into sight. Always a
/// whole number of tiles, at most [`zax_nes::wide::MAX_MARGIN`].
///
/// Returns the margins on each side and above and below: the picture keeps the chosen ratio,
/// so `extra` makes it as much taller as wider (only a margin decoder fills the height).
///
/// The ratio is the one shown: with pixels `pixel_aspect` times wider than high (lot SCALING,
/// `video.pixel_aspect`), fewer columns fill it, 8:7 ones about 12 % fewer than square ones.
fn widescreen_margin(choice: i32, extra: i32, size: (i32, i32), pixel_aspect: f32) -> (i32, i32) {
    #[allow(clippy::cast_precision_loss)] // Window sizes.
    let ratio = match choice {
        1 if size.1 > 0 => size.0 as f32 / size.1 as f32,
        2 => 3.0 / 2.0,
        3 => 16.0 / 10.0,
        4 => 16.0 / 9.0,
        _ => return (0, 0),
    };
    let ratio = if pixel_aspect.is_finite() && pixel_aspect > 0.0 {
        ratio / pixel_aspect
    } else {
        ratio
    };
    let percent = usize::try_from(extra)
        .ok()
        .and_then(|index| WIDESCREEN_EXTRA_PERCENT.get(index))
        .copied()
        .unwrap_or(0);
    let bonus = 1.0 + (f32::from(percent) / 100.0);
    let whole_tiles = |pixels: f32, max: i32| {
        #[allow(clippy::cast_possible_truncation)] // Clamped right after.
        let tiles = (pixels.max(0.0) / 8.0).ceil() as i32;
        (tiles * 8).clamp(0, max)
    };
    (
        whole_tiles(
            (240.0 * ratio * bonus - 256.0) / 2.0,
            zax_nes::wide::MAX_MARGIN,
        ),
        whole_tiles(
            240.0 * (bonus - 1.0) / 2.0,
            zax_nes::wide::MAX_VERTICAL_MARGIN,
        ),
    )
}

/// `video.emphasis_3d` (lot FIDPLUS-D2b): the 3D scene's colours take the displayed frame's most
/// common colour emphasis; off, or in 2D (whose picture carries its own), none.
fn tint_scene(host: &AppHost, state: &mut RunState, two_dimensional: bool) {
    let wanted = !two_dimensional && host.settings().get(SettingId::VideoEmphasis3d).as_bool();
    let mut emphasis = 0;
    if let (true, Some(session)) = (wanted, host.session()) {
        session.copy_nes_emphasis(&mut state.picture_emphasis);
        let mut counts = [0usize; 8];
        for &bits in &state.picture_emphasis {
            counts[usize::from(bits & 7)] += 1;
        }
        // An empty plane is a frame without emphasis; ties go to the lower value.
        emphasis = (0..8u8)
            .rev()
            .max_by_key(|&bits| counts[usize::from(bits)])
            .filter(|_| !state.picture_emphasis.is_empty())
            .unwrap_or(0);
    }
    zax_engine3d::palette::set_scene_emphasis(emphasis);
}

/// The television of the signal options (lot REWRITE-UI): `video.tv_model` and its knobs.
pub(crate) fn tv_look(settings: &SettingsModel) -> zax_nes::tv::TvLook {
    let knob = |id: SettingId| settings.get(id).as_int();
    let byte = |id: SettingId, low: i32, high: i32| knob(id).clamp(low, high);
    zax_nes::tv::TvLook {
        model: zax_nes::tv::TvModel::from_index(knob(SettingId::VideoTvModel)),
        knobs: zax_nes::tv::TvKnobs {
            hue: i8::try_from(byte(SettingId::VideoTvHue, -30, 30)).unwrap_or(0),
            saturation: u8::try_from(byte(SettingId::VideoTvSaturation, 0, 200)).unwrap_or(100),
            contrast: u8::try_from(byte(SettingId::VideoTvContrast, 50, 150)).unwrap_or(100),
            brightness: i8::try_from(byte(SettingId::VideoTvBrightness, -50, 50)).unwrap_or(0),
        },
    }
}

/// What the composite decoder is set to (`video.composite_signal` on), and whether the dot crawl
/// is frozen; `None` with the signal off.
fn composite_options(host: &AppHost) -> Option<(zax_nes::composite::DecoderOptions, bool)> {
    use zax_nes::composite::{DecoderOptions, Sharpness, Signal};
    let settings = host.settings();
    if !settings.get(SettingId::VideoCompositeSignal).as_bool() {
        return None;
    }
    #[allow(clippy::cast_precision_loss)] // 0 to 100
    let fraction = |id: SettingId| settings.get(id).as_int().clamp(0, 100) as f32 / 100.0;
    let options = DecoderOptions {
        signal: match settings.get(SettingId::VideoSignalKind).as_int() {
            1 => Signal::SVideo,
            2 => Signal::Rf,
            _ => Signal::Composite,
        },
        sharpness: match settings.get(SettingId::VideoDecoderSharpness).as_int() {
            0 => Sharpness::Soft,
            2 => Sharpness::Sharp,
            _ => Sharpness::Normal,
        },
        comb: settings.get(SettingId::VideoCombFilter).as_bool(),
        rf_noise: fraction(SettingId::VideoRfNoise),
        rf_ghost: fraction(SettingId::VideoRfGhost),
        look: tv_look(settings),
    };
    Some((
        options,
        settings.get(SettingId::VideoFrozenDotCrawl).as_bool(),
    ))
}

/// The 2D picture's colours beside its indices (lot FIDPLUS-D2b): its emphasis, and with
/// `composite` the whole picture decoded from the composite signal.
fn colour_picture(
    state: &mut RunState,
    session: &GameSession,
    width: usize,
    composite: Option<(zax_nes::composite::DecoderOptions, bool)>,
) {
    session.copy_nes_emphasis(&mut state.picture_emphasis);
    // A picture widened by `fill_bare_edge`: its emphasis too, none on the strips.
    let rows = state.picture_height.max(1);
    if width > 256 && state.picture_emphasis.len() == 256 * rows {
        widen_rows(&mut state.picture_emphasis, rows, 256, width, 0);
    }
    let video_phase = composite.map(|(options, frozen)| {
        if state.composite.options() != &options {
            state.composite.set_options(options);
        }
        let phase = session.nes_video_phase();
        // Frozen: every frame at the same phase (the 2C07's does not crawl anyway).
        if frozen {
            phase & zax_nes::composite::PAL_VIDEO
        } else {
            phase
        }
    });
    decode_composite(state, width, video_phase);
    if let Some(colors) = session.nes_vt_colors() {
        vt_picture(state, width, colors);
    }
}

/// NES20DB step 7b: the 2D picture of a VT game that drew its own colours (`COLCOMP`), into
/// `state.picture_rgb`: those pixels from the chip's colour frame, the others from the palette
/// with their emphasis. It replaces the composite decoder's picture, which reads colour indices
/// and cannot carry the chip's colours.
fn vt_picture(state: &mut RunState, width: usize, colors: &[u32]) {
    use zax_engine3d::palette::{nes_color, nes_color_emphasized};
    let rows = state.picture_height;
    if width < 256 || rows < 240 || state.picture.len() < width * rows || colors.len() < 256 * 240 {
        return;
    }
    let (margin, margin_y) = ((width - 256) / 2, (rows - 240) / 2);
    let emphasis_ok = state.picture_emphasis.len() == state.picture.len();
    state.picture_rgb.clear();
    state.picture_rgb.resize(width * rows * 3, 0);
    for row in 0..rows {
        for column in 0..width {
            let at = row * width + column;
            let screen = (row.checked_sub(margin_y), column.checked_sub(margin));
            let entry = match screen {
                (Some(y), Some(x)) if y < 240 && x < 256 => colors[y * 256 + x],
                _ => 0,
            };
            let rgb = if entry & zax_nes::ppu::VT_COLOR != 0 {
                let packed = entry & 0x00FF_FFFF;
                zax_engine3d::palette::Rgb24::new(
                    ((packed >> 16) & 0xFF) as u8,
                    ((packed >> 8) & 0xFF) as u8,
                    (packed & 0xFF) as u8,
                )
            } else {
                let index = usize::from(state.picture[at] & 0x3F);
                match state.picture_emphasis.get(at) {
                    Some(&bits) if emphasis_ok && bits != 0 => nes_color_emphasized(index, bits),
                    _ => nes_color(index),
                }
            };
            state.picture_rgb[at * 3..at * 3 + 3].copy_from_slice(&[rgb.r, rgb.g, rgb.b]);
        }
    }
}

/// `video.composite_signal` (lot FIDPLUS-D2b step 2): the 2D picture decoded from the 2C02's
/// composite signal, row by row, into `state.picture_rgb`. Row `r` of the screen starts its
/// subcarrier 4 half-clocks after row `r - 1`; a widescreen margin column `c` before the screen is
/// `8 c` half-clocks earlier. A pixel the overscan leaves out decodes as black and stays hidden.
fn decode_composite(state: &mut RunState, width: usize, video_phase: Option<usize>) {
    use zax_nes::composite::PHASES;
    state.picture_rgb.clear();
    let Some(video_phase) = video_phase else {
        return;
    };
    let rows = state.picture_height;
    if width == 0 || rows == 0 || state.picture.len() < width * rows {
        return;
    }
    let margin = width.saturating_sub(256) / 2;
    let margin_y = rows.saturating_sub(240) / 2;
    state.picture_rgb.resize(width * rows * 3, 0);
    let emphasis_ok = state.picture_emphasis.len() == state.picture.len();
    for row in 0..rows {
        // Phases mod 12, the margins counted backwards from the screen's first row and column.
        let line = (row + PHASES * 60 - margin_y % PHASES) % PHASES;
        let phase = (video_phase + 4 * line + PHASES * 1000 - (margin * 8) % PHASES) % PHASES;
        let line_of = |row: usize| {
            let pixels = &state.picture[row * width..(row + 1) * width];
            let emphasis: &[u8] = if emphasis_ok {
                &state.picture_emphasis[row * width..(row + 1) * width]
            } else {
                &[]
            };
            (pixels, emphasis)
        };
        let (pixels, emphasis) = line_of(row);
        // The comb filter's rows around (none at the picture's top and bottom).
        let neighbours = (row > 0 && row + 1 < rows).then(|| zax_nes::composite::Neighbours {
            above: line_of(row - 1),
            below: line_of(row + 1),
        });
        let out = &mut state.picture_rgb[row * width * 3..(row + 1) * width * 3];
        if video_phase & zax_nes::composite::PAL_VIDEO != 0 {
            // The 2C07 (lot FIDPLUS-D2c): the phase follows the picture line and column.
            #[allow(clippy::cast_possible_wrap)] // a picture is far below i64::MAX rows
            let (line, first_x) = (row as i64 - margin_y as i64, -(margin as i64));
            state
                .composite
                .decode_row_pal(pixels, emphasis, line, first_x, out);
        } else {
            state
                .composite
                .decode_row_with(pixels, emphasis, phase, neighbours, out);
        }
    }
}

#[allow(clippy::too_many_lines)] // The scene of a frame, each source of motion in its order.
/// Lot HD-PACK: the 2D picture of `session` (`width` wide, in `state.picture`) drawn with the
/// game's HD pack into `state.hd.picture`, once the pack is read.
fn draw_hd_picture(state: &mut RunState, session: &GameSession, width: usize) {
    let Some(loaded) = state.hd.pack() else {
        return;
    };
    let height = state.picture_height;
    if width == 0 || height == 0 {
        return;
    }
    let palette = session.copy_picture_records(&mut state.hd.records);
    let mut rgb = [[0u8; 3]; 64];
    for (index, colour) in rgb.iter_mut().enumerate() {
        let nes = zax_engine3d::palette::nes_color(index);
        *colour = [nes.r, nes.g, nes.b];
    }
    let core = session.core();
    let frame = u64::try_from(core.frame_count()).unwrap_or(0);
    let pack_id = std::sync::Arc::as_ptr(&loaded) as usize;
    if state
        .hd
        .drawn_from
        .as_ref()
        .is_some_and(|(pack, drawn, picture)| {
            *pack == pack_id && *drawn == frame && *picture == state.picture
        })
        && !state.hd.picture.is_empty()
    {
        state.hd_scale = loaded.pack.scale.max(1) as usize;
        return;
    }
    let memory = |address: u16| core.read_memory(address);
    #[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)] // margins of a few dozen
    let input = zax_hdpacks::FrameInput {
        picture: &state.picture,
        width,
        height,
        margin: (width.saturating_sub(256) / 2) as i32,
        margin_y: (height.saturating_sub(240) / 2) as i32,
        records: &state.hd.records,
        palette,
        frame,
        rgb: &rgb,
        memory: &memory,
        scroll: core.playfield_origin(),
    };
    state
        .hd
        .composer
        .compose(&loaded.pack, &loaded.chr, &input, &mut state.hd.picture);
    state.hd.generation += 1;
    state.hd_scale = loaded.pack.scale.max(1) as usize;
    let mut source = state
        .hd
        .drawn_from
        .take()
        .map(|(_, _, picture)| picture)
        .unwrap_or_default();
    source.clear();
    source.extend_from_slice(&state.picture);
    state.hd.drawn_from = Some((pack_id, frame, source));
}

/// Owner request, 2026-12-19: the 2D picture's own background (`scene.skybox_2d`,
/// `scene.custom_bg_color_2d`), apart from the 3D scene's: while the picture is 2D and the
/// setting is not "Same as in 3D", the scene's skybox and colour are this frame's 2D ones;
/// otherwise the 3D settings', as the scene bridge sets them.
fn background_of_2d(host: &mut AppHost, two_dimensional: bool) {
    use crate::scene_script_bridge::{color_of, skybox_of};
    use zax_render::scene::SkyboxKind;
    let model = host.settings();
    let own = if two_dimensional {
        model.get(SettingId::SceneSkybox2d).as_int()
    } else {
        0
    };
    let (skybox, color) = match own {
        1 => (SkyboxKind::Default, color_of(model, SettingId::SceneCustomBgColor)),
        2 => (SkyboxKind::Color, color_of(model, SettingId::SceneCustomBgColor2d)),
        _ => (
            skybox_of(model.get(SettingId::SceneSkybox).as_int()),
            color_of(model, SettingId::SceneCustomBgColor),
        ),
    };
    let settings = &mut host.scene_mut().settings;
    settings.skybox = skybox;
    settings.custom_background_color = color;
}

fn update_scene(host: &mut AppHost, state: &mut RunState) {
    let two_dimensional = host.showing_two_dimensional();
    // Lot FRAME-BLEND (owner, 2026-12-16): a debug notice when the palette mix starts or stops.
    // Owner, 2026-12-19: only with `ZAXNES_DEBUG_BLEND` set, for a release (the change is still
    // in the log).
    if let Some(on) = state
        .dither_notice
        .take()
        .filter(|_| std::env::var_os("ZAXNES_DEBUG_BLEND").is_some())
    {
        let text = if on {
            "Debug : Blend activ\u{e9}"
        } else {
            "Debug : Blend d\u{e9}sactiv\u{e9}"
        };
        host.show_notification(text, false);
    }
    let composite = composite_options(host);
    tint_scene(host, state, two_dimensional);
    // Only when the picture goes between 2D and 3D, a background setting changed, or someone
    // else wrote the scene's background: nothing a frame otherwise.
    let written = {
        let settings = &host.scene().settings;
        (two_dimensional, settings.skybox, settings.custom_background_color)
    };
    if std::mem::take(&mut host.background_dirty) || state.background_2d != Some(written) {
        background_of_2d(host, two_dimensional);
        let settings = &host.scene().settings;
        state.background_2d = Some((two_dimensional, settings.skybox, settings.custom_background_color));
    }
    // How far into the emulated frame the display is, for the experimental 120 Hz scrolling.
    let phase = host.pacer.phase_at(state.frame_time);
    let show_band = host
        .settings()
        .get(SettingId::EmuSmoothScrollView)
        .as_bool();
    state.picture_between = false;
    // Portrait (owner request): the widescreen is held off while the screen is too narrow.
    let widescreen_choice = if host.widescreen_held_off() {
        0
    } else {
        host.settings().get(SettingId::VideoWidescreen).as_int()
    };
    // Lot SCALING: the shape of a console pixel, which the widescreen margin depends on.
    let ntsc = host
        .session()
        .is_some_and(|session| session.nominal_frame_rate() > 55);
    let mut overscan = crate::overscan::Overscan::default();
    if host.session().is_some() {
        overscan = crate::overscan::Overscan::from_settings(host.settings(), ntsc);
    }
    let aspect_choice = crate::pixel_aspect::Choice::from_setting(
        host.settings().get(SettingId::VideoPixelAspect).as_int(),
    );
    // `video.scaling` and `video.scaling_fill_height`, read before the scene is borrowed.
    let host_scaling = (
        host.settings().get(SettingId::VideoScaling).as_int(),
        host.settings()
            .get(SettingId::VideoScalingFillHeight)
            .as_bool(),
    );
    // `video.scanlines` (owner request, 2026-11-28).
    // Owner, 2026-11-28: a slang preset drawing the 2D picture replaces them.
    // Lot POTATO-GL: so does the CRT television look, which has its own.
    let host_scanlines = host.settings().get(SettingId::VideoScanlines).as_bool()
        && !crate::ui::zax_ui::shader_draws_2d(host)
        && !(two_dimensional && crate::ui::zax_ui::potato_draws_2d(host));
    // Lot SCANLINES: their shape, `video.scanlines_shape`.
    let host_scanlines = host_scanlines.then(|| {
        host.settings()
            .get(SettingId::VideoScanlinesShape)
            .as_int()
            .clamp(0, zax_render::scene::SCANLINES_COUNT - 1)
    });
    // Lot FRAME-BLEND: `video.frame_blend`, the frames mixed, and `emu.mxm_flicker_fix`, an MXM
    // board's two halves mixed by palette entry (or its frames mixed), which the core tags in 2D (the run-ahead's
    // displayed frame included: its picture and its entries are read before the real frame is
    // put back, and neither is in the state).
    // Owner, 2026-12-18: the fix of the boards that alternate halves is chosen in the Emulation
    // tab (`emu.mxm_flicker_fix`), the frame blend of every game in the picture's.
    // Owner, 2026-12-19: the frame blend is only another way to fix the MXM boards' flicker
    // (`emu.mxm_flicker_fix`'s Frame blend), so `video.frame_blend` is no longer shown nor read;
    // the setting stays so that the files that carry it still load.
    let flicker_fix =
        crate::frame_blend::FlickerFix::from_setting(host.settings().get(SettingId::EmuMxmFlickerFix).as_int());
    let blend_mode = crate::frame_blend::Mode::of(false, flicker_fix);
    let palette_mix = flicker_fix == crate::frame_blend::FlickerFix::PaletteMix && two_dimensional;
    // The palette mix watches this game: an MXM board with a phase.
    let mixing_board = palette_mix
        && host
            .session()
            .and_then(|session| session.core().zaxnes())
            .and_then(zax_nes::NesCore::cartridge)
            .is_some_and(|cartridge| crate::frame_blend::board_phases(cartridge.mapper_number()));
    #[allow(clippy::cast_precision_loss)] // 0..=240.
    let rows = if overscan.resize {
        (240 - overscan.top - overscan.bottom).max(1) as f32
    } else {
        240.0
    };
    let (widescreen, widescreen_y) = widescreen_margin(
        widescreen_choice,
        host.settings()
            .get(SettingId::VideoWidescreenExtra)
            .as_int(),
        state.view_size,
        aspect_choice.for_widescreen(ntsc, rows),
    );
    let strict_edges = host
        .settings()
        .get(SettingId::VideoWidescreenStrictEdges)
        .as_bool();
    // The colours the NES ones are shown in: the whole process's.
    zax_engine3d::palette::select_nes_palette(
        u8::try_from(host.settings().get(SettingId::VideoNesPalette).as_int()).unwrap_or(0),
    );
    // And the television they are shown on (lot REWRITE-UI), the 3D scene's as the picture's.
    zax_engine3d::palette::set_tv_look(tv_look(host.settings()));
    let hack_options = host.hack_option_bits();
    let scene_scale = host.scene_scale();
    // `emu.smooth_scroll_3d`: the 3D scene slides as well (owner, 2026-11-20).
    let smooth_3d = host.settings().get(SettingId::EmuSmoothScroll3d).as_bool();
    // Lot HD-PACK: the pack of the game in play, read once a game starts.
    let hd_2d = host.settings().get(SettingId::VideoHdPack2d).as_bool();
    let rom = host.current_rom_path().map(str::to_owned);
    let user_root = host.paths().root.clone();
    state
        .hd
        .follow(rom.as_deref(), Some(&user_root), &crate::app_log::line);
    state.hd_scale = 0;
    // An HD pack's backgrounds with a scroll ratio follow the playfield's scroll, kept while one
    // is drawn.
    let hd_scroll = hd_2d && state.hd.pack().is_some();
    // The smooth scrolling from the run-ahead: nothing to draw between two frames at 60 frames a
    // second or less, nor a real frame to slide from without run-ahead; then nothing is done.
    let smooth_ahead = host
        .settings()
        .get(SettingId::EmuSmoothScrollAhead)
        .as_bool()
        && host.settings().get(SettingId::EmuRunAhead).as_int() >= 1
        && host.display_rate > 61.0;
    // Owner, 2026-11-28: the bare edge filled from the frame before whenever the smoothing is
    // on, not an option. Lot FRAME-BLEND: not while the palette mix runs, whose entries are the
    // core's picture's: the edge would widen it, and the frame before is the other half (its
    // strip would flicker); the few columns uncovered are left out, as without the option.
    let fill_edge = smooth_ahead && !(mixing_board && state.dither_watch.active());
    let sprite_limit = match host
        .settings()
        .get(SettingId::VideoRemoveSpriteLimit)
        .as_int()
    {
        0 => SpriteLimit::Kept,
        1 => SpriteLimit::Removed,
        _ => SpriteLimit::Smart,
    };
    if let Some(session) = host.session_mut() {
        session.set_overscan(overscan);
        session.core_mut().set_hack_options(hack_options);
        session.core_mut().set_smooth_scroll_ahead(smooth_ahead);
        session.core_mut().set_tracks_playfield_scroll(hd_scroll);
        session.core_mut().set_sprite_limit(sprite_limit);
        if let Some(core) = session.core_mut().zaxnes_mut() {
            core.set_entry_tags(mixing_board);
        }
        session.core_mut().set_widescreen_margin(widescreen);
        session
            .core_mut()
            .set_widescreen_vertical_margin(widescreen_y);
        session.set_strict_wide_edges(strict_edges);
    }
    let anti_alias_setting = host.settings().get(SettingId::VideoAntiAlias).as_int();
    let (session, scene) = host.session_and_scene_mut();
    let Some(session) = session else {
        scene.two_dimensional_mode = false;
        scene.followed_shape = None;
        scene.pixel_aspect = 1.0;
        return;
    };
    scene.nes_background_color = session.nes_background_color();
    scene.emulated_time = session.emulated_time();
    scene.clipping = session.engine().settings().clipping;
    #[allow(clippy::cast_precision_loss)] // 0..=128.
    let margin = session
        .engine()
        .published_frame()
        .map_or(0, ConversionFrame::margin) as f32;
    scene.margin = margin;
    #[allow(clippy::cast_precision_loss)] // 0..=240.
    let margin_y = session
        .engine()
        .published_frame()
        .map_or(0, ConversionFrame::margin_y) as f32;
    scene.margin_y = margin_y;
    // AMD-009 (Q-022): the 2D mode shows the core's pixel frame on the NES plane. AMD-017
    // (Q-037) adds the hot F11 toggle to the "2D Mode" profile of REQ-SCN-055: the host combines
    // the two, and nothing of the session is reloaded to switch.
    scene.two_dimensional_mode = two_dimensional;
    // Owner, 2026-12-17: no anti-aliasing on the 2D picture. Multisampling only smooths the
    // edges of triangles: on the picture's two it smoothed nothing and showed their shared edge,
    // a diagonal line across a moving picture (Former Dawn with MegaBezel). The player's level
    // stays the setting and is back in 3D.
    let anti_alias = if two_dimensional { 0 } else { anti_alias_setting };
    if scene.settings.anti_alias() != anti_alias {
        scene.settings.set_anti_alias(anti_alias);
    }
    if two_dimensional {
        state.picture_height =
            session.copy_nes_picture_layers(&mut state.picture, &mut scene.picture_overlay);
        // Lot HD-PACK (owner, 2026-11-27): with an HD pack, the sprites the smooth scrolling
        // drew apart go back into the picture, drawn with it: an overlay of its own showed them
        // in their NES colours over the HD picture.
        if hd_2d && state.hd.pack().is_some() && !scene.picture_overlay.is_empty() {
            for (pixel, &sprite) in state.picture.iter_mut().zip(&scene.picture_overlay) {
                if sprite != zax_hdpacks::compose::HIDDEN_PIXEL {
                    *pixel = sprite;
                }
            }
            scene.picture_overlay.clear();
        }
        scene.picture_shift = session.nes_picture_shift();
        // Experimental (owner request): on a display faster than the game, the playfield drawn
        // between two frames, along the camera's motion to the next one.
        if let (Some((shift, start, end)), Some(motion)) =
            (scene.picture_shift, session.nes_picture_motion())
        {
            #[allow(clippy::cast_possible_truncation)] // 0 to 1.
            let along = motion * phase as f32;
            scene.picture_shift = Some((shift + along, start, end));
            state.picture_between = true;
            if let Some(file) = state.scroll_log.as_mut() {
                use std::io::Write as _;
                let camera = session.nes_picture_camera().unwrap_or(0.0);
                let _ = writeln!(
                    file,
                    "{:.5} {} {phase:.4} {camera:.4} {shift:.4} {motion:.4} {:.4}",
                    state.frame_time,
                    state.emulated_now,
                    camera + f64::from(shift) + f64::from(along),
                );
            }
        }
        if show_band {
            if let Some((_, start, end)) = scene.picture_shift {
                tint_smooth_band(
                    &mut state.picture,
                    state.picture_height,
                    (start, end),
                    &mut scene.picture_overlay,
                );
            }
        }
        // The cut sides left out, the scene's background showing there; in Resize the head-on
        // view frames the rest. The picture's own size tells its margins: one 256 wide has none,
        // whatever margin the 3D conversion was asked for.
        let mut width = state.picture.len() / state.picture_height.max(1);
        // The picture's margins, not the conversion's: with `emu.pause_3d_in_2d` no frame is
        // converted in 2D, and the margin of the last one (none, in a game started in 2D) cut
        // the sides off, grey bands where the widescreen picture is.
        #[allow(clippy::cast_precision_loss)] // 0..=512.
        {
            scene.margin = (width.saturating_sub(256) / 2) as f32;
            scene.margin_y = (state.picture_height.saturating_sub(240) / 2) as f32;
        }
        let mut in_force =
            overscan.in_force(i32::try_from(width).map_or(0, |width| (width - 256) / 2));
        // Owner rule, 2026-11-28: while the smooth scrolling slides the picture, the overscan's
        // left and right sides are cut where the screen's edges are rather than with the picture
        // (the same picture without a shift); the view framed on them as before. Without the
        // smooth scrolling (from the run-ahead or a hack's camera), the order as it always was.
        let framed = in_force;
        if scene.picture_shift.is_some() && width == 256 {
            #[allow(clippy::cast_precision_loss)] // 0..=128.
            {
                scene.picture_edge_cut = [in_force.left as f32, in_force.right as f32];
            }
            in_force.left = 0;
            in_force.right = 0;
        } else {
            scene.picture_edge_cut = [0.0; 2];
        }
        // The smooth scrolling's edge filled from the frame before: the frames kept, the picture
        // as the core made it.
        let fill = fill_edge && width == 256 && !(hd_2d && state.hd.pack().is_some());
        if fill {
            if state.emulated_now > 0 || state.edge_frames[1].len() != state.picture.len() {
                state.edge_frames.swap(0, 1);
                state.edge_frames[1].clone_from(&state.picture);
            }
        } else {
            state.edge_frames[0].clear();
            state.edge_frames[1].clear();
        }
        in_force.leave_out(&mut state.picture, state.picture_height);
        if fill {
            let motion = session.nes_picture_motion();
            fill_bare_edge(
                state,
                &mut scene.picture_overlay,
                scene.picture_shift.zip(motion),
                (in_force.left == 0, in_force.right == 0),
            );
            width = state.picture.len() / state.picture_height.max(1);
        }
        colour_picture(state, session, width, composite);
        // Lot FRAME-BLEND: a Famicom 3D System picture alternates the two eyes, never mixed.
        let blend_mode = if session.stereo_eye().is_some() {
            crate::frame_blend::Mode::Off
        } else {
            blend_mode
        };
        let cartridge = session
            .core()
            .zaxnes()
            .and_then(zax_nes::NesCore::cartridge);
        // A board the palette mix watches is not frame-blended by the flicker fix: between its
        // alternations the picture is left as it is (it would shake while scrolling).
        let board_dithers = !mixing_board
            && cartridge.is_some_and(|cartridge| {
                crate::frame_blend::board_dithers(
                    cartridge.mapper_number(),
                    cartridge.rom().header().submapper,
                )
            });
        // Owner, 2026-12-16: the palette mix only while the game is seen alternating its two
        // halves (the board's phase flipped 8 frames in a row), not on the board's number alone.
        if mixing_board && session.stereo_eye().is_none() {
            let phase = cartridge.and_then(zax_nes::cartridges::Cartridge::display_phase);
            if let Some(change) = state.dither_watch.update(phase, state.emulated_now) {
                state.dither_notice = Some(change);
                crate::app_log::line(&format!(
                    "frame blend: palette mix {} (last looks, oldest first: {})",
                    if change { "on" } else { "off" },
                    state.dither_watch.history_text()
                ));
            }
        } else if state.dither_watch.reset() {
            state.dither_notice = Some(false);
        }
        // The palette mix: each pixel mixed with its palette entry's other colour (the entries
        // the core tagged, see the core's options above); otherwise `video.frame_blend`.
        // The sprites the smooth scrolling draws apart are mixed the same way, given to the
        // renderer as direct colours.
        state.overlay_rgba.clear();
        match session.picture_entries() {
            Some(frames) if state.dither_watch.active() => {
                state.frame_blend.apply_entries(
                    (&state.picture, &state.picture_emphasis),
                    &frames,
                    &scene.picture_overlay,
                    &mut state.picture_rgb,
                );
                crate::frame_blend::mix_overlay(
                    &scene.picture_overlay,
                    &frames,
                    &mut state.overlay_rgba,
                );
                state.overlay_generation = state.overlay_generation.wrapping_add(1);
            }
            _ => state.frame_blend.apply(
                blend_mode,
                board_dithers,
                state.emulated_now > 0,
                (&state.picture, &state.picture_emphasis),
                &mut state.picture_rgb,
            ),
        }
        if hd_2d {
            draw_hd_picture(state, session, width);
        }
        let crop = framed.crop();
        scene.picture_crop = zax_profiles::values::Vec4F::new(crop[0], crop[1], crop[2], crop[3]);
        // Lot SBS: a Famicom 3D System game's picture is kept for its eye: the faithful
        // picture of each eye, as the glasses showed them.
        match session.stereo_eye() {
            Some(right) => {
                let eye = state.eyes[usize::from(right)].get_or_insert_with(EyePicture::default);
                eye.picture.clone_from(&state.picture);
                eye.height = state.picture_height;
                eye.emphasis.clone_from(&state.picture_emphasis);
                eye.rgb.clone_from(&state.picture_rgb);
            }
            None => state.eyes = [None, None],
        }
    } else {
        state.eyes = [None, None];
        state.frame_blend.clear();
        if state.dither_watch.reset() {
            state.dither_notice = Some(false);
        }
        // The 3D scene framed on the game's picture for a slang preset leaves the same sides
        // out: the overscan's in Resize, none in Fit (the cut sides show the scene there).
        #[allow(clippy::cast_possible_truncation)] // A margin of 0..=128.
        let crop = overscan.in_force(scene.margin.max(0.0) as i32).crop();
        scene.picture_crop = zax_profiles::values::Vec4F::new(crop[0], crop[1], crop[2], crop[3]);
        scene.picture_shift = None;
        scene.picture_overlay.clear();
        // Experimental (owner request, 2026-11-20): the 3D playfield between two frames too,
        // from the shift and motion kept with the frame the scene shows.
        let smooth = session.published_smooth();
        scene.three_d_shift = match (smooth.shift, smooth.motion) {
            (Some((shift, start, end)), Some(motion)) if smooth_3d => {
                #[allow(clippy::cast_possible_truncation)] // 0 to 1.
                let along = motion * phase as f32;
                state.picture_between = true;
                Some(zax_render::scene::ThreeDShift {
                    amount: (shift + along) * scene_scale,
                    start,
                    end,
                    steady: smooth.steady.clone(),
                })
            }
            _ => None,
        };
    }
    // Lot SCALING: how the 2D picture is scaled. In the integer scalings with
    // `video.scaling_fill_height`, a few more rows are cut so that the next multiple fills the
    // view's height (the overscan's own values stay as they are).
    let scaling = crate::picture_scaling::Scaling::from_setting(host_scaling.0);
    scene.picture_filter = if two_dimensional {
        zax_render::scene::picture_code(scaling.filter(), host_scanlines)
    } else {
        zax_render::scene::PICTURE_NEAREST
    };
    if two_dimensional && scaling.is_integer() && host_scaling.1 {
        #[allow(clippy::cast_possible_truncation)] // At most 240 rows.
        let rows = scene.picture_size().1.round() as i32;
        let cut = crate::picture_scaling::fill_rows(state.view_size.1, rows);
        if cut > 0 {
            #[allow(clippy::cast_precision_loss)] // At most 12.
            let cut = cut as f32;
            // The bottom side counts from the frame's row 239 at y = 8 (`Overscan::crop`); the
            // top one from 8 under the picture's top.
            scene.picture_crop.y = scene.picture_crop.y.max(8.0) + cut;
            scene.picture_crop.w += cut;
        }
    }
    // Lot SCALING: the shape of a console pixel, from what the view frames now: the head-on
    // picture in 2D, the profile's visible rectangle in 3D.
    let picture = if two_dimensional {
        scene.picture_size()
    } else {
        let rect = scene.visible_rectangle();
        (rect.width().max(1.0), rect.height().max(1.0))
    };
    #[allow(clippy::cast_precision_loss)] // Window sizes.
    let view = (state.view_size.0 as f32, state.view_size.1 as f32);
    scene.pixel_aspect = aspect_choice.in_force(
        ntsc,
        picture,
        (picture.0 - 2.0 * scene.margin.max(0.0)).max(1.0),
        view,
    );
    // Integer strict: whole screen columns per console pixel too, the nearest ratio.
    if two_dimensional && scaling == crate::picture_scaling::Scaling::IntegerStrict {
        #[allow(clippy::cast_possible_truncation)] // At most 240 rows.
        let multiple =
            crate::picture_scaling::multiple(state.view_size.1, picture.1.round() as i32);
        scene.pixel_aspect = crate::picture_scaling::strict_aspect(scene.pixel_aspect, multiple);
    }
    // REQ-SCN-022: the renderer needs the followed shape to find the occluders.
    scene.followed_shape = session.followed_shape();
}

fn render_scene(
    graphics: &mut Graphics,
    host: &mut AppHost,
    state: &mut RunState,
    clock: &mut StageClock,
) -> Result<(), String> {
    let layout = sbs_layout(host, state);
    let host_strength = host
        .settings()
        .get(SettingId::VideoSbs3dStrength)
        .as_float();
    let (mut session, scene, view) = host.session_scene_and_view();
    let view = view.ok_or("the host has no view of the game")?;
    state.right_rendered = false;
    // Lot SBS: a Famicom 3D System game in 2D shows the picture of each eye, faithfully: the
    // left one alone without a stereo output (no more flicker between the eyes), each in its
    // half with one.
    if let (true, [Some(left), Some(right)]) = (scene.two_dimensional_mode, &state.eyes) {
        draw_scene(
            graphics,
            view,
            scene,
            &left.frame(),
            &mut state.shadow_map_reported,
            clock,
        )?;
        if layout != StereoLayout::Off {
            let size = view.size();
            if state.right_view.as_ref().map(SceneView::size) != Some(size) {
                state.right_view = graphics.new_view(view, size.0, size.1);
            }
            if let Some(right_view) = state.right_view.as_ref() {
                draw_scene(
                    graphics,
                    right_view,
                    scene,
                    &right.frame(),
                    &mut state.shadow_map_reported,
                    clock,
                )?;
                state.right_rendered = true;
            }
        }
        return Ok(());
    }
    // AMD-051 REQ-E3D-646: the objects the last build found waiting, handed to the shared line
    // budget before the new list is built — the list is borrowed for the whole of this frame's
    // drawing, so a diagnostic found during a build is logged on the frame after it. An ordinary
    // frame takes an empty vector and allocates nothing.
    if let Some(session) = session.as_mut() {
        for object in session.take_late_objects() {
            graphics.report_late_object(object, LATE_OBJECT_FRAMES_REPORTED);
        }
    }
    let picture: &[u8] = if scene.two_dimensional_mode {
        &state.picture
    } else {
        &[]
    };
    // In 2D mode the renderer shows the core's picture alone (AMD-009) and reads nothing of the
    // draw list, so it is not built (Rust-only saving: the C# loop builds it every frame).
    let started = clock.start();
    let list = if picture.is_empty() {
        session.map(GameSession::build_draw_list)
    } else {
        None
    };
    clock.stop(Stage::DrawList, started);
    let frame = SceneFrame {
        draw_list: list,
        nes_picture: picture,
        nes_picture_height: state.picture_height,
        nes_picture_emphasis: if picture.is_empty() {
            &[]
        } else {
            &state.picture_emphasis
        },
        nes_picture_rgb: if picture.is_empty() {
            &[]
        } else {
            &state.picture_rgb
        },
        nes_picture_hd: (!picture.is_empty() && state.hd_scale > 0).then_some(
            zax_render::scene::HdPicture {
                rgba: &state.hd.picture,
                scale: state.hd_scale,
                generation: state.hd.generation,
            },
        ),
        // Lot FRAME-BLEND: the palette mix's sprites drawn apart, as direct colours (the HD
        // pack's path at scale 1; an HD pack draws its sprites in the picture instead).
        nes_overlay_hd: (!picture.is_empty() && !state.overlay_rgba.is_empty()).then_some(
            zax_render::scene::HdPicture {
                rgba: &state.overlay_rgba,
                scale: 1,
                generation: state.overlay_generation,
            },
        ),
    };
    if layout == StereoLayout::Off || scene.two_dimensional_mode {
        return draw_scene(
            graphics,
            view,
            scene,
            &frame,
            &mut state.shadow_map_reported,
            clock,
        );
    }
    // Lot SBS: the 3D scene seen by two eyes.
    let size = view.size();
    if state.right_view.as_ref().map(SceneView::size) != Some(size) {
        state.right_view = graphics.new_view(view, size.0, size.1);
    }
    draw_eyes(
        graphics,
        (view, state.right_view.as_ref()),
        scene,
        sbs_strength(host_strength),
        &frame,
        &mut state.shadow_map_reported,
        clock,
    )?;
    state.right_rendered = state.right_view.is_some();
    Ok(())
}

/// Lot SBS: how far each eye of the 3D scene is from the camera, a fraction of its distance to
/// the point it looks at (about 2° each side, the strength the owner validated on still frames).
const EYE_FRACTION: f32 = 0.035;

/// Lot SBS: the eyes' distance for `video.sbs_3d_strength`.
fn sbs_strength(strength: f32) -> f32 {
    EYE_FRACTION * strength.clamp(0.0, 4.0)
}

/// Lot SBS: the side-by-side layout of this frame: the Famicom 3D System setting while such a
/// game shows its two pictures in 2D, the 3D one for every other frame (the 2D picture of any
/// other game is then shown in both halves, so a television left in SBS keeps its layout).
fn sbs_layout(host: &AppHost, state: &RunState) -> StereoLayout {
    let famicom = host.showing_two_dimensional() && state.eyes.iter().all(Option::is_some);
    let id = if famicom {
        SettingId::VideoSbsFamicom3d
    } else {
        SettingId::VideoSbs3d
    };
    StereoLayout::from_setting(host.settings().get(id).as_int())
}

/// Lot SBS: `frame` drawn into `left` for the left eye and into `right` for the right one, or
/// into `left` alone as the single view when there is no right picture.
fn draw_eyes(
    graphics: &mut Graphics,
    (left, right): (&SceneView, Option<&SceneView>),
    scene: &SceneState,
    eye_fraction: f32,
    frame: &SceneFrame<'_>,
    shadow_map_reported: &mut bool,
    clock: &mut StageClock,
) -> Result<(), String> {
    let Some(right) = right else {
        return draw_scene(graphics, left, scene, frame, shadow_map_reported, clock);
    };
    let mut eye = scene.clone();
    eye.stereo_eye = -eye_fraction;
    draw_scene(graphics, left, &eye, frame, shadow_map_reported, clock)?;
    eye.stereo_eye = eye_fraction;
    draw_scene(graphics, right, &eye, frame, shadow_map_reported, clock)
}

/// Renders `frame` with `scene` into `view`, timing the collection and the passes.
fn draw_scene(
    graphics: &mut Graphics,
    view: &SceneView,
    scene: &SceneState,
    frame: &SceneFrame<'_>,
    shadow_map_reported: &mut bool,
    clock: &mut StageClock,
) -> Result<(), String> {
    let started = clock.start();
    graphics.render(view, scene, frame)?;
    let statistics = graphics.statistics();
    if let Some(started) = started {
        clock.add(Stage::Collect, statistics.collect_time);
        clock.add(
            Stage::Scene,
            started.elapsed().saturating_sub(statistics.collect_time),
        );
    }
    if !*shadow_map_reported && statistics.shadow_map_size != statistics.requested_shadow_map_size {
        *shadow_map_reported = true;
        log(&format!(
            "the hardware refused a {}-texel shadow map; it is {} texels (AMD-034).",
            statistics.requested_shadow_map_size, statistics.shadow_map_size
        ));
    }
    // AMD-051 REQ-E3D-644 and REQ-E3D-646: the renderer degrades instead of failing, and says so
    // here, at most 100 lines a game and then one summary a minute. An ordinary frame hands back
    // an empty vector, which allocates nothing.
    for line in graphics.take_render_diagnostics() {
        log(&line);
    }
    Ok(())
}

fn forward_events(
    host: &mut AppHost,
    ui: &mut ImguiFrontend,
    window: &mut HostWindow,
    pacing: &mut VideoPacing,
) {
    // `video.half_rate_3d`: the swap interval follows the 2D / 3D view.
    let half_rate = host.half_rate_3d();
    if half_rate != pacing.half_rate_3d {
        pacing.half_rate_3d = half_rate;
        pacing.apply(window, host.settings());
    }
    for event in host.take_events() {
        match &event {
            HostEvent::SettingChanged(id) => {
                pacing.on_setting_changed(window, host.settings(), *id);
                if *id == SettingId::UiOrientation {
                    window.set_orientation(orientation_of(host.settings()));
                }
            }
            // REQ-UI-209: the window state follows ui.fullscreen, whoever flipped it.
            HostEvent::UiRequested {
                command: Command::ToggleFullscreen,
                ..
            } => {
                if let Err(error) = window.set_fullscreen(host.settings().fullscreen()) {
                    log(&format!("the window state could not be changed: {error}"));
                }
                // FIX-1: a window-state change makes the windowing layer re-apply its own
                // boolean vsync, which would lose the interval 2 and, on some drivers, the
                // interval altogether.
                pacing.apply(window, host.settings());
            }
            HostEvent::UiRequested { .. } | HostEvent::LanguageChanged(_) => {}
        }
        ui.handle_host_event(host, event);
    }
}

/// Feeds the output that is open, once per rendered frame — the one branch the choice of output
/// of AUDIO-2 costs the loop.
///
/// On the **default** output (Q-153) this keeps the menu music and the interface sounds a few
/// tens of milliseconds ahead of the audio thread, and nothing else: the console's samples do not
/// pass through here, the audio thread reading the core's ring itself, so a long frame on this
/// thread cannot starve the device. The mixer's clock advances with the programme it produced,
/// and the ring is drained in real time, so the fades of REQ-AUD-020 and REQ-AUD-022 keep their
/// real-time slope.
///
/// On the **classic** output this is `v0.4.2`'s `pump_audio`, unchanged: the device pulls as many
/// whole blocks as it has free buffers and the mixer fills each with the console, the music and
/// the sounds, so its clock advances with the audio it produced, which is real time.
fn pump_audio(host: &mut AppHost, audio: &mut AudioPath, real: f64) {
    let Some(mixer) = host.mixer_mut() else {
        return;
    };
    match audio {
        AudioPath::Pull { program, block, .. } => {
            let mut missing = program.missing_frames();
            while missing > 0 {
                let frames = missing.min(block.len() / 2);
                let slice = &mut block[..frames * 2];
                mixer.fill(slice);
                program.push(slice);
                missing -= frames;
            }
        }
        AudioPath::Classic { device } => {
            match device.pump(|buffer| mixer.fill_with_console(buffer)) {
                Ok(0) => mixer.advance(real),
                Ok(_) => {}
                Err(error) => {
                    log(&format!("audio output: {error}"));
                    mixer.advance(real);
                }
            }
        }
        // No device: the fades and the music selection still advance, so the state machine
        // behaves identically in silence.
        AudioPath::Silent => mixer.advance(real),
    }
}

/// Opens `folder` in the desktop's file manager (REQ-PERS-072). A failure is logged and nothing
/// else: the path is also printed.
fn reveal_folder(folder: &Path) {
    let opener = if cfg!(windows) {
        "explorer"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    let result = std::fs::create_dir_all(folder).and_then(|()| {
        std::process::Command::new(opener)
            .arg(folder)
            .spawn()
            .map(drop)
    });
    if let Err(error) = result {
        log(&format!("the data folder could not be opened: {error}"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_nes_palette_choices_are_the_engines_palettes() {
        let labels: Vec<&str> = zax_settings::catalogue::descriptor(SettingId::VideoNesPalette)
            .domain()
            .options()
            .unwrap_or_default()
            .iter()
            .map(|option| option.label.as_str())
            .collect();
        assert_eq!(labels, zax_engine3d::palette::NesPalette::LABELS);
    }
}
