//! The command model over the host: whether a command can run, its toggle state, and what
//! running it does (SPEC-10 REQ-UI-205).

use crate::emulation::game_ports::PortDevice;
use zax_render::camera::CameraMode;

use super::{EmulationHost, GameView, HostEvent};
use crate::emulation::commands::{Command, CommandArgs};
use crate::emulation::emulation_state::EmulationState;
use crate::emulation::game_catalog::GameCatalog;
use crate::emulation::notification_center::{NotificationSeverity, SHORT_SECONDS};
use crate::emulation::speed_setting;
use crate::game_session::{DiskChange, GameSession};
use crate::persistence::app_settings::{AppSettings, AppSettingsMut, TvRegionSetting};
use crate::persistence::console_model::ConsoleModel;
use crate::persistence::save_slots::{is_valid_slot_id, numbered_slot_id, QUICK_SLOT_ID};

impl<C: GameCatalog, V: GameView> EmulationHost<C, V> {
    /// Whether `command` can run now with `args`.
    #[must_use]
    #[allow(clippy::too_many_lines)] // One arm per command family, the enumeration kept exhaustive.
    pub fn can_execute(&self, command: Command, args: &CommandArgs) -> bool {
        let loading = self.loading;
        let stopped = self.state == EmulationState::Stopped;
        match command {
            Command::OpenRom
            | Command::ChooseProfile
            | Command::ImportProfile
            | Command::ImportThreeDSen
            | Command::ImportThreeDSenSteam
            | Command::ImportThreeDSenBundle
            | Command::ImportThreeDSenArchive
            | Command::SetCameraMode => !loading,
            Command::LaunchGame => !loading && has_text(args),
            Command::Reset | Command::ToggleTwoDimensional => {
                !loading && self.current_game.is_some()
            }
            // AMD-044 REQ-LOOP-072: next to the hard reset, but it needs a running session.
            Command::SoftReset => self.can_soft_reset(),
            Command::InsertCoin1 | Command::InsertCoin2 | Command::VsService => {
                self.can_drive_vs_cabinet()
            }
            // Lot FDS: only with a disk drive.
            Command::SwitchDiskSide | Command::InsertNextDisk | Command::EjectDisk => {
                self.can_change_disk()
            }
            // AMD-053 REQ-LOOP-076: offered only while the resume point stands.
            Command::ResumeLast => !loading && self.resume_available(),
            Command::SaveSlot => self.can_save(args.number),
            Command::LoadSlot => {
                let slot = slot_of(args);
                !loading && is_valid_slot_id(&slot) && self.slots.is_occupied(&slot)
            }
            Command::QuickSave => self.current_game.is_some() && !stopped && !loading,
            Command::QuickLoad => !loading && self.slots.is_occupied(QUICK_SLOT_ID),
            Command::SaveCurrentSlot => self.can_save(self.current_slot),
            // An empty current slot still answers, with its notification.
            Command::LoadCurrentSlot => !loading && self.current_game.is_some(),
            Command::DeleteSlot => {
                let slot = args
                    .text
                    .clone()
                    .unwrap_or_else(|| numbered_slot_id(args.number));
                !loading && self.slots.is_occupied(&slot)
            }
            Command::PauseResume
            | Command::Stop
            | Command::Rollback
            | Command::FrameBack
            | Command::FrameAdvance => !stopped && !loading,
            Command::Pause => self.state == EmulationState::Running && !loading,
            // Lot ROB: there must be a robot to look at.
            Command::ToggleRobotCamera | Command::RobPutBack => {
                !loading && self.game_rob().is_some()
            }
            Command::Resume => self.state == EmulationState::Paused && !loading,
            Command::FastForward => self.state == EmulationState::Running,
            Command::SpeedUp => self.settings.game_speed() < speed_setting::MAXIMUM,
            Command::SpeedDown => self.settings.game_speed() > speed_setting::MINIMUM,
            Command::SetPortType => self.session.is_some() && matches!(args.number, 0 | 1),
            Command::ToggleHackOption => {
                usize::try_from(args.number).is_ok_and(|index| index < self.hack_options().len())
            }
            Command::CancelModal => self.modal_window_open(),
            Command::ToggleMovieRecording => {
                !loading && !stopped && self.session.as_ref().is_some_and(GameSession::has_rom)
            }
            Command::PlayMovie => {
                !loading
                    && self.session.as_ref().is_some_and(GameSession::has_rom)
                    && has_text(args)
            }
            Command::StopMovie => !loading && self.movie_mode().is_some(),
            // FCEUX-48: a note needs a movie of ours; an `.fm2` is never written over.
            Command::AnnotateMovie => !loading && self.movie_takes_notes(),
            // Lot CHEATS: T, Y and U need a game too.
            Command::OpenMovie
            | Command::ReloadScript
            | Command::PreviousCheat
            | Command::NextCheat
            | Command::ToggleCheat => {
                !loading && self.session.as_ref().is_some_and(GameSession::has_rom)
            }
            Command::NewLuaProfile | Command::CopyAgentPrompt => self.editor_allows(command),
            Command::SeekMovie => !loading && self.movie_timeline.is_some() && args.number >= 0,
            Command::NextShader | Command::PreviousShader | Command::TakeScreenshot => {
                !loading && self.session.is_some()
            }
            Command::OpenRecentRom
            | Command::PreviousSlot
            | Command::NextSlot
            | Command::Quit
            | Command::SetSpeed
            | Command::SetRegion
            | Command::ToggleAutoRegion
            | Command::SetConsoleModel
            | Command::ResetView
            | Command::SetSkybox
            | Command::ToggleLocalCamera
            | Command::ToggleShadows
            | Command::ToggleReflections
            | Command::ToggleFullscreen
            | Command::ToggleFpsCounter
            | Command::SetVolume
            | Command::VolumeUp
            | Command::VolumeDown
            | Command::ToggleMute
            | Command::ToggleMenuMusic
            | Command::ShowOptions
            | Command::ShowKeyConfig
            | Command::ShowDataFolder
            | Command::ToggleEditorMode
            | Command::SearchLibrary
            | Command::ShowAbout => true,
        }
    }

    /// Whether a command of the editor mode can run: the mode on, and a game for a new profile.
    fn editor_allows(&self, command: Command) -> bool {
        self.settings.editor_mode()
            && (command != Command::NewLuaProfile
                || !self.loading && self.session.as_ref().is_some_and(GameSession::has_rom))
    }

    /// Whether the toggle `command` is on.
    #[must_use]
    pub fn is_checked(&self, command: Command) -> bool {
        match command {
            Command::PauseResume => self.state == EmulationState::Paused,
            Command::FastForward => self.fast_forward.is_active(),
            Command::ToggleAutoRegion => self.settings.auto_tv_mode(),
            Command::ToggleTwoDimensional => self.showing_two_dimensional(),
            Command::ToggleLocalCamera => self.settings.local_camera(),
            Command::ToggleShadows => self.settings.shadow(),
            Command::ToggleReflections => self.settings.reflections(),
            Command::ToggleRobotCamera => self.robot_camera(),
            Command::ToggleFullscreen => self.settings.fullscreen(),
            Command::ToggleFpsCounter => self.settings.show_fps(),
            Command::ToggleEditorMode => self.settings.editor_mode(),
            Command::ToggleMute => self.settings.mute(),
            Command::ToggleMovieRecording => {
                self.movie_mode() == Some(zax_nes::movie::MovieMode::Recording)
            }
            Command::ToggleMenuMusic => self.settings.menu_music(),
            _ => false,
        }
    }

    /// Runs `command` at once if it can run. Returns whether it did.
    pub fn invoke(&mut self, command: Command, args: &CommandArgs) -> bool {
        if !self.can_execute(command, args) {
            return false;
        }
        self.execute(command, args);
        true
    }

    /// Runs `command` without asking whether it can.
    pub(super) fn execute(&mut self, command: Command, args: &CommandArgs) {
        match command {
            Command::OpenRom
            | Command::LaunchGame
            | Command::OpenRecentRom
            | Command::ChooseProfile
            | Command::ImportProfile
            | Command::ImportThreeDSen
            | Command::ImportThreeDSenSteam
            | Command::ImportThreeDSenBundle
            | Command::ImportThreeDSenArchive
            | Command::ResumeLast
            | Command::SearchLibrary
            | Command::Quit => self.execute_file(command, args),
            Command::SaveSlot
            | Command::LoadSlot
            | Command::QuickSave
            | Command::QuickLoad
            | Command::SaveCurrentSlot
            | Command::LoadCurrentSlot
            | Command::PreviousSlot
            | Command::NextSlot
            | Command::DeleteSlot => self.execute_state(command, args),
            Command::PauseResume
            | Command::Pause
            | Command::Resume
            | Command::Reset
            | Command::SoftReset
            | Command::InsertCoin1
            | Command::InsertCoin2
            | Command::VsService
            | Command::RobPutBack
            | Command::SwitchDiskSide
            | Command::InsertNextDisk
            | Command::EjectDisk
            | Command::Stop
            | Command::FastForward
            | Command::Rollback
            | Command::FrameBack
            | Command::FrameAdvance
            | Command::SetSpeed
            | Command::SpeedUp
            | Command::SpeedDown
            | Command::SetRegion
            | Command::ToggleAutoRegion
            | Command::SetConsoleModel
            | Command::SetPortType => self.execute_emulation(command, args),
            Command::ToggleTwoDimensional
            | Command::ResetView
            | Command::ToggleRobotCamera
            | Command::SetSkybox
            | Command::SetCameraMode
            | Command::ToggleLocalCamera
            | Command::ToggleShadows
            | Command::ToggleReflections
            | Command::ToggleHackOption
            | Command::ToggleFullscreen
            | Command::ToggleFpsCounter
            | Command::NextShader
            | Command::PreviousShader
            | Command::TakeScreenshot => self.execute_video(command, args),
            Command::SetVolume
            | Command::VolumeUp
            | Command::VolumeDown
            | Command::ToggleMute
            | Command::ToggleMenuMusic => self.execute_audio(command, args),
            Command::ShowOptions
            | Command::ShowKeyConfig
            | Command::ShowDataFolder
            | Command::ShowAbout
            | Command::CancelModal => self.request_ui(command, args),
            Command::PreviousCheat => self.step_selected_cheat(-1),
            Command::NextCheat => self.step_selected_cheat(1),
            Command::ToggleCheat => self.toggle_selected_cheat(),
            Command::ToggleMovieRecording => self.toggle_movie_recording(),
            Command::PlayMovie => self.play_movie(args.text.as_deref().unwrap_or_default()),
            Command::StopMovie => self.stop_movie(),
            Command::SeekMovie => self.seek_movie(args.number),
            Command::ReloadScript => self.reload_script(args.number == 1),
            Command::OpenMovie => match args.text.as_deref().filter(|text| !text.is_empty()) {
                Some(path) => self.play_movie(path),
                None => self.request_ui(Command::OpenMovie, args),
            },
            Command::AnnotateMovie => self.annotate_movie(args),
            Command::ToggleEditorMode => self.update_settings(|model| {
                let value = !model.editor_mode();
                model.set_editor_mode(value);
            }),
            Command::NewLuaProfile => {
                self.editor_request = Some(super::EditorRequest::NewLuaProfile);
            }
            Command::CopyAgentPrompt => {
                self.editor_request = Some(super::EditorRequest::CopyAgentPrompt);
            }
        }
    }

    fn execute_file(&mut self, command: Command, args: &CommandArgs) {
        match command {
            Command::OpenRom => self.open_rom_or_ask_for_one(args),
            Command::LaunchGame => self.launch_game(args.text.as_deref().unwrap_or_default()),
            Command::Quit => self.quit_requested = true,
            // AMD-053 REQ-LOOP-076: the only path that reads the resume point.
            Command::ResumeLast => self.resume_last_game(),
            Command::SearchLibrary => {
                self.set_library_search(args.text.as_deref().unwrap_or_default());
            }
            // The folder pickers and the imports belong to the interface, which owns the
            // library (AMD-030 §2).
            _ => self.request_ui(command, args),
        }
    }

    fn execute_state(&mut self, command: Command, args: &CommandArgs) {
        match command {
            Command::SaveSlot => self.save_slot_announced(&numbered_slot_id(args.number)),
            Command::LoadSlot => self.load_slot_announced(&slot_of(args)),
            Command::SaveCurrentSlot => {
                self.save_slot_announced(&numbered_slot_id(self.current_slot));
            }
            Command::LoadCurrentSlot => {
                self.load_slot_announced(&numbered_slot_id(self.current_slot));
            }
            Command::PreviousSlot => self.choose_slot(-1),
            Command::NextSlot => self.choose_slot(1),
            Command::QuickSave => self.quick_save(),
            Command::QuickLoad => self.quick_load(),
            Command::DeleteSlot => {
                let slot = args
                    .text
                    .clone()
                    .unwrap_or_else(|| numbered_slot_id(args.number));
                self.request_delete_slot(&slot);
            }
            _ => {}
        }
    }

    fn execute_emulation(&mut self, command: Command, args: &CommandArgs) {
        match command {
            Command::PauseResume => self.toggle_pause(),
            Command::Pause => self.pause(),
            Command::Resume => self.resume(),
            Command::Reset => self.reset_game(),
            Command::SoftReset => self.soft_reset_game(),
            Command::InsertCoin1 => self.drive_vs_cabinet(Some(1)),
            Command::InsertCoin2 => self.drive_vs_cabinet(Some(2)),
            Command::VsService => self.drive_vs_cabinet(None),
            Command::RobPutBack => self.rob_put_back(),
            Command::SwitchDiskSide => self.change_disk(DiskChange::SwitchSide),
            Command::InsertNextDisk => self.change_disk(DiskChange::NextDisk),
            Command::EjectDisk => self.change_disk(DiskChange::Eject),
            Command::Stop => {
                self.write_auto_save();
                self.stop_current_game(true, true);
            }
            Command::FastForward => self.request_fast_forward(args.number),
            Command::Rollback => self.perform_rollback(),
            Command::FrameBack => self.step_frame_back(),
            Command::FrameAdvance => self.step_frame(),
            Command::SetSpeed => self.update_settings(|model| model.set_game_speed(args.number)),
            Command::SpeedUp => self.update_settings(|model| {
                let speed = speed_setting::clamp(model.game_speed() + 1);
                model.set_game_speed(speed);
            }),
            Command::SpeedDown => self.update_settings(|model| {
                let speed = speed_setting::clamp(model.game_speed() - 1);
                model.set_game_speed(speed);
            }),
            Command::SetRegion => self.update_settings(|model| {
                model.set_tv_mode(TvRegionSetting::from_raw(args.number));
            }),
            Command::ToggleAutoRegion => self.update_settings(|model| {
                let value = !model.auto_tv_mode();
                model.set_auto_tv_mode(value);
            }),
            // Lot FIDPLUS-1, G1: region and revision options in one go.
            Command::SetConsoleModel => {
                if let Some(console) = ConsoleModel::from_raw(args.number) {
                    self.update_settings(|model| console.apply(model));
                }
            }
            Command::SetPortType => {
                // Lot CONTROLLER: the device is the player's choice for this game (kept by
                // its ROM), not a plug that lasts until the next game.
                if let Ok(port) = usize::try_from(args.number) {
                    let device = match args.number2 {
                        1 => PortDevice::Zapper,
                        2 => PortDevice::Nothing,
                        _ => PortDevice::Controller,
                    };
                    self.choose_port_from_menu(port, device);
                }
            }
            _ => {}
        }
    }

    fn execute_video(&mut self, command: Command, args: &CommandArgs) {
        match command {
            Command::NextShader => self.step_shader(1),
            Command::PreviousShader => self.step_shader(-1),
            // The picture is taken by the application, which has the window (lot KEYS).
            Command::TakeScreenshot => self.screenshot_requested = true,
            Command::ToggleTwoDimensional => self.two_dimensional_view = !self.two_dimensional_view,
            Command::ResetView => {
                self.scene.camera.reset_view();
                // The 2D picture head on again (Rust-only, owner request).
                self.scene.picture_head_on = true;
            }
            Command::SetCameraMode => {
                // SPEC-06 REQ-SCN-006: the two camera modes, with their own setpoints. The
                // menu entry "Mode caméra" of REQ-UI-200 switches between them; REQ-SCN-009's
                // local camera is the third item of the same submenu.
                let mode = if args.number == 1 {
                    CameraMode::Fpv
                } else {
                    CameraMode::Tpv
                };
                self.scene.camera.set_mode(mode);
            }
            Command::ToggleLocalCamera => self.update_settings(|model| {
                let value = !model.local_camera();
                model.set_local_camera(value);
            }),
            Command::SetSkybox => self.update_settings(|model| model.set_skybox(args.number)),
            Command::ToggleHackOption => self.toggle_hack_option(args.number),
            Command::ToggleShadows => self.update_settings(|model| {
                let value = !model.shadow();
                model.set_shadow(value);
            }),
            Command::ToggleRobotCamera => self.toggle_robot_camera(),
            Command::ToggleReflections => {
                self.update_settings(|model| model.set_reflections(!model.reflections()));
            }
            Command::ToggleFullscreen => {
                self.update_settings(|model| {
                    let value = !model.fullscreen();
                    model.set_fullscreen(value);
                });
                self.request_ui(command, &CommandArgs::default());
            }
            Command::ToggleFpsCounter => self.update_settings(|model| {
                let value = !model.show_fps();
                model.set_show_fps(value);
            }),
            _ => {}
        }
    }

    fn execute_audio(&mut self, command: Command, args: &CommandArgs) {
        match command {
            Command::SetVolume => self.update_settings(|model| {
                #[allow(clippy::cast_precision_loss)] // a percentage
                model.set_volume(args.number.clamp(0, 100) as f32 / 100.0);
            }),
            Command::VolumeUp => self.update_settings(|model| {
                let volume = (model.volume() + 0.05).min(1.0);
                model.set_volume(volume);
            }),
            Command::VolumeDown => self.update_settings(|model| {
                let volume = (model.volume() - 0.05).max(0.0);
                model.set_volume(volume);
            }),
            Command::ToggleMute => self.update_settings(|model| {
                let value = !model.mute();
                model.set_mute(value);
            }),
            Command::ToggleMenuMusic => self.update_settings(|model| {
                let value = !model.menu_music();
                model.set_menu_music(value);
            }),
            _ => {}
        }
    }

    pub(super) fn request_ui(&mut self, command: Command, args: &CommandArgs) {
        self.events.push(HostEvent::UiRequested {
            command,
            args: args.clone(),
        });
    }

    fn open_rom_or_ask_for_one(&mut self, args: &CommandArgs) {
        match args.text.as_deref().filter(|text| !text.is_empty()) {
            Some(path) => self.open_rom(path),
            None => self.request_ui(Command::OpenRom, args),
        }
    }

    fn can_save(&self, slot_number: i32) -> bool {
        !self.loading
            && self.state != EmulationState::Stopped
            && self.current_game.is_some()
            && is_valid_slot_id(&numbered_slot_id(slot_number))
    }

    fn toggle_pause(&mut self) {
        match self.state {
            EmulationState::Running => self.pause(),
            EmulationState::Paused => self.resume(),
            // REQ-LOOP-004: Pause outside Running and Play outside Paused do nothing.
            EmulationState::Stopped => {}
        }
    }

    pub(super) fn pause(&mut self) {
        if self.state != EmulationState::Running || self.loading {
            return;
        }
        self.set_state(EmulationState::Paused);
    }

    pub(super) fn resume(&mut self) {
        if self.state != EmulationState::Paused || self.loading {
            return;
        }
        self.set_state(EmulationState::Running);
        // REQ-LOOP-013: no catch-up of the time spent paused.
        self.pacer.reset();
    }

    fn reset_game(&mut self) {
        if self.loading {
            return;
        }
        if let Some(id) = self.current_game_id().map(str::to_owned) {
            self.launch_game(&id);
        }
    }

    /// The soft reset of AMD-044 REQ-LOOP-072: the core imitates a press on the RESET button
    /// and the rest of the program behaves as it does after the hard reset of REQ-LOOP-050 —
    /// the pause is lifted, the pacing clock is reset, the rollback history is emptied
    /// (REQ-LOOP-031). What it does **not** do is relaunch the profile: the ROM is not read
    /// again, no `End` or `Start` hook runs, and the learned conversion state stays.
    fn soft_reset_game(&mut self) {
        if !self.can_soft_reset() {
            return;
        }
        let Some(session) = self.session.as_mut() else {
            return;
        };
        session.soft_reset();

        // REQ-AUD-010 as on a relaunch: the samples of before the press are not replayed.
        self.rollback.clear();
        self.frame_steps.clear();
        self.fast_forward.clear();
        self.apply_speed();
        self.set_state(EmulationState::Running);
        self.pacer.reset();
    }

    /// Whether the soft reset of AMD-044 REQ-LOOP-072 can run: it needs a running session, not
    /// just a current game — there is nothing to reset in a core that holds no ROM.
    /// Lot MAPPERS-N: a VS. System is loaded and running; NES20DB lot 10h: or mapper 124's
    /// arcade cartridge, whose coin line takes the first coin key.
    pub(super) fn can_drive_vs_cabinet(&self) -> bool {
        self.can_soft_reset()
            && self
                .session
                .as_ref()
                .is_some_and(crate::game_session::GameSession::has_coin_slot)
    }

    /// A coin in slot `slot` (1 or 2), or the service button with `None`: the core holds the
    /// line a few frames, as the coin mechanism does.
    fn drive_vs_cabinet(&mut self, slot: Option<usize>) {
        if !self.can_drive_vs_cabinet() {
            return;
        }
        if let Some(session) = self.session.as_mut() {
            session.drive_vs_cabinet(slot);
        }
    }

    /// Lot FDS: whether the game running has a disk drive to change disks in.
    pub(super) fn can_change_disk(&self) -> bool {
        self.can_soft_reset()
            && self
                .session
                .as_ref()
                .is_some_and(|session| session.disk_sides() > 0)
    }

    /// A disk change in the Famicom Disk System's drive.
    fn change_disk(&mut self, change: DiskChange) {
        if !self.can_change_disk() {
            return;
        }
        if let Some(session) = self.session.as_mut() {
            session.change_disk(change);
        }
    }

    pub(super) fn can_soft_reset(&self) -> bool {
        !self.loading
            && self.state != EmulationState::Stopped
            && self
                .session
                .as_ref()
                .is_some_and(crate::game_session::GameSession::has_rom)
    }

    /// A fast-forward request after `presses` presses in a row (0 or 1 for one, Rust-only).
    fn request_fast_forward(&mut self, presses: i32) {
        if self.state != EmulationState::Running {
            return;
        }
        self.fast_forward
            .request_at(speed_setting::fast_forward_tier_factor(presses));
        self.apply_speed();
        // REQ-LOOP-016: the notification is refreshed for as long as the key is held; it says
        // the speed (owner request).
        let text = format!(
            "Fast Forward {}",
            speed_setting::factor_text(self.pacer.speed)
        );
        self.notifications
            .show(&text, SHORT_SECONDS, NotificationSeverity::Normal);
    }

    /// Rebuilds the meshes with another algorithm; the state and the core do not change
    /// (REQ-LOOP-024).
    pub fn change_mesh_algorithm(&mut self, algorithm: zax_engine3d::settings::RenderAlgorithm) {
        self.regenerate_meshes(algorithm);
    }

    /// The window lost the focus or was minimised: a running game pauses and will resume.
    pub fn suspend(&mut self) {
        if self.state == EmulationState::Running {
            self.was_running_before_suspend = true;
            self.pause();
        }
    }

    /// The window is back: the game that was running resumes.
    pub fn resume_from_suspend(&mut self) {
        if self.was_running_before_suspend {
            self.was_running_before_suspend = false;
            self.resume();
        }
    }
}

/// Whether a command carries a non-empty text argument — the check two arms of
/// [`EmulationHost::can_execute`] make, lifted out so that the match stays inside clippy's line
/// budget.
fn has_text(args: &CommandArgs) -> bool {
    args.text.as_deref().is_some_and(|text| !text.is_empty())
}

/// The slot a load names: its identifier as text (the auto slot), else its number.
fn slot_of(args: &CommandArgs) -> String {
    args.text
        .clone()
        .unwrap_or_else(|| numbered_slot_id(args.number))
}
