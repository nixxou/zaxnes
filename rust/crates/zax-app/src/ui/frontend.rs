//! The interface as the application loop holds it: a Dear `ImGui` context with its renderer and
//! platform input, over the screens of [`ZaxUi`] and the developer panel.

use std::path::PathBuf;
use std::rc::Rc;

use imgui::DrawData;
use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use zax_platform::imgui_renderer::ImguiRenderer;
use zax_platform::input::{Key, KeyboardDevice};
use zax_platform::ui_image::PictureUpdate;

use super::commands::UiCommand;
use super::debug_overlay::{self, DebugInfo};
use super::fonts::{FontSizes, UiFonts};
use super::handheld::keyboard::KeyboardPad;
use super::handheld::layout::Metrics;
use super::handheld::pointer::PointerInput;
use super::handheld::states::StatesMode;
use super::handheld::{HandheldUi, Screen as HandheldScreen};
use super::menu_shortcuts::ShortcutModifiers;
use super::platform::SdlPlatform;
use super::shots::{ShotStep, UiShots};
use super::zax_ui::{UiEffect, UiFrame, ZaxUi};
use crate::app_options::AppOptions;
use crate::application::AppHost;
use crate::emulation::host::HostEvent;
use crate::input::{DesktopInputSource, InputBindings};
use zax_settings::catalogue::SettingId;

/// The window sizes of one frame: the window's own and the drawable's.
#[derive(Debug, Clone, Copy)]
pub struct Sizes {
    /// The window, in screen coordinates.
    pub window: (u32, u32),
    /// The drawable, in pixels.
    pub drawable: (u32, u32),
}

/// What the interface is drawn with: the GL renderer of this crate, or the window's wgpu
/// display, which draws the data [`ImguiFrontend::draw_data`] gives it.
pub enum UiGraphics<'a> {
    Gl(&'a Rc<glow::Context>),
    #[cfg(feature = "wgpu")]
    Wgpu(&'a mut zax_platform::wgpu_display::WgpuDisplay),
}

/// The console mode of the desktop: on, and whether it came on by itself (the gamepad's menu
/// button, a save state shortcut), in which case it goes when the game is back.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct ConsoleMode {
    active: bool,
    automatic: bool,
}

/// The body height the console mode of the desktop is sized for, whatever the window: between
/// the smallest handheld and a full HD screen.
fn console_height(drawable_height: f32) -> f32 {
    drawable_height.clamp(480.0, 1080.0)
}

/// What the screenshot plan asks after a frame is drawn.
#[derive(Debug, Default)]
pub struct ShotRequest {
    /// The window is to be captured into this file.
    pub capture: Option<PathBuf>,
    /// The plan is over: the program quits.
    pub finished: bool,
}

/// `ImGui` over the window.
pub struct ImguiFrontend {
    context: imgui::Context,
    /// The GL renderer; none when the window's wgpu display draws the interface.
    renderer: Option<ImguiRenderer>,
    platform: SdlPlatform,
    ui: ZaxUi,
    /// The gamepad-only interface, which takes the place of `ui` in the handheld mode; `ui` stays
    /// for the texts and the commands the two share. On the desktop it is the console mode (F1),
    /// and the gamepad's gestures in game (Rust-only, owner request).
    handheld: Option<HandheldUi>,
    /// Whether this is a handheld, where the gamepad interface is the only one.
    device: bool,
    /// The console mode of the desktop.
    console: ConsoleMode,
    shots: Option<UiShots>,
    /// The keyboard as a pad of the handheld interface.
    keyboard_pad: KeyboardPad,
    /// The changes of the interface's pictures not handed to the renderer yet.
    pictures: Vec<PictureUpdate>,
    /// Lot SBS: how the interface is shown (0 one picture, 1 Half SBS, 2 Full SBS).
    stereo: u8,
    /// Lot BEZELS: the game's bezel to draw under the interface, and the size of the view it is
    /// laid out in.
    bezel: Option<(crate::bezels::show::Shown, (i32, i32))>,
    /// Lot ROB: the window's columns the game keeps, the window's width and the band under
    /// the view, in pixels, while the robot is drawn on the right; and the robot's view.
    rob_area: Option<(i32, i32, i32)>,
    rob_view: crate::rob::view::RobotView,
    /// The drawable's width of the last frame built, the window the GL renderer splits.
    window_width: i32,
    /// The ROM folder of the command line (`--roms`), which wins over the options.
    roms_option: Option<String>,
    /// The ROM folder of the options the ROM list was last given.
    roms_setting: String,
    /// The touch pad to draw over everything this frame (Rust-only).
    touch_pad: Option<zax_platform::input::touch::TouchPadView>,
    /// Where fingers tapped off the touch pad since the last frame (Rust-only).
    taps: Vec<[f32; 2]>,
    /// Where a free finger is on the screen (a handheld), and whether one was down last frame:
    /// the scrollbar of the console's lists.
    touch_point: Option<[f32; 2]>,
    touch_was_down: bool,
    /// A free finger resting on the screen of the console: past [`LONG_PRESS_SECONDS`] still,
    /// it clicks where it is and holds what it pressed until it lifts (owner, web page).
    touch_hold: Option<TouchHold>,
    /// The mouse pressed A on a row of the console and its button is still down.
    mouse_holds_a: bool,
    /// How far fingers slid down off the pad, in pixels, not yet turned into rows (Rust-only).
    swipe: f32,
    /// The system's keyboard is up for the console's keyboard screen (Android, Rust-only).
    system_typing: bool,
    /// Whether the last key that went down presses a button of the console's pad by itself, and
    /// whether Shift was held (owner request: such a letter jumps only with Shift).
    last_key_down: Option<(bool, bool)>,
}

impl ImguiFrontend {
    /// Gives the text fields the system clipboard (Ctrl+C, Ctrl+X, Ctrl+V).
    pub fn set_clipboard(&mut self, clipboard: sdl2::clipboard::ClipboardUtil) {
        self.context
            .set_clipboard_backend(super::platform::SdlClipboard(clipboard));
    }

    /// Builds the context, loads the fonts and uploads the atlas. `drawable_height` sizes the
    /// fonts and the rows of the handheld interface.
    ///
    /// # Errors
    /// The renderer could not be built, or the folder of the screenshots could not be created.
    // The wgpu variant hands over a unique borrow; the GL one, the only one without the
    // feature, a shared one.
    #[cfg_attr(not(feature = "wgpu"), allow(clippy::needless_pass_by_value))]
    #[allow(clippy::too_many_lines)] // The start of the interface, step by step in its order.
    pub fn new(
        graphics: UiGraphics<'_>,
        host: &AppHost,
        options: &AppOptions,
        drawable_height: u32,
    ) -> Result<Self, String> {
        #[allow(clippy::cast_precision_loss)] // display heights are far below 2^24
        let height = drawable_height as f32;
        let metrics = Metrics::for_height(height);
        let mut context = imgui::Context::create();
        // Dear ImGui would otherwise drop an imgui.ini next to the working directory.
        context.set_ini_filename(None);
        context.set_log_filename(None);
        // Owner review before 0.5.0: the windows were 94 % opaque, the Dear ImGui default, so the
        // welcome window's text showed through the options. They are opaque now.
        context.style_mut()[imgui::StyleColor::WindowBg][3] = 1.0;
        let fonts = UiFonts::load_sized(
            context.fonts(),
            options.font_file.as_deref(),
            options.built_in_font,
            if options.handheld {
                metrics.font_sizes()
            } else {
                FontSizes::DESKTOP
            },
        );
        // The console mode of the desktop has faces of its own, baked for the window it opens in
        // (a screenshot run photographs the desktop as it is, without it).
        let console = (!options.handheld && options.ui_shot_directory.is_none()).then(|| {
            let metrics = Metrics::for_height(console_height(height));
            let faces = UiFonts::load_console(
                context.fonts(),
                options.font_file.as_deref(),
                options.built_in_font,
                metrics.font_sizes(),
            );
            (metrics, faces)
        });
        let renderer = match graphics {
            UiGraphics::Gl(gl) => {
                Some(ImguiRenderer::new(gl, context.fonts()).map_err(|error| error.to_string())?)
            }
            #[cfg(feature = "wgpu")]
            UiGraphics::Wgpu(display) => {
                display.upload_fonts(context.fonts());
                None
            }
        };
        // REQ-UI-207: the renderer has just built the font atlas, so the glyph tables exist; this
        // is the earliest moment a missing code point can be pointed at a glyph that is in it.
        fonts.remap_missing_glyphs(context.fonts());
        let mut ui = ZaxUi::new(host);
        ui.set_heading_font(fonts.heading);
        let roms_option = options.roms_directory.clone();
        let handheld = if options.handheld {
            let directory = roms_directory(host, roms_option.as_deref());
            if let Err(error) = std::fs::create_dir_all(&directory) {
                ui.log(format!(
                    "the ROM folder '{}' could not be created: {error}",
                    directory.display()
                ));
            }
            let mut handheld = HandheldUi::new(host, directory, height);
            handheld.set_heading_font(fonts.heading);
            Some(handheld)
        } else {
            console.map(|(metrics, (body, heading))| {
                let directory = roms_directory(host, roms_option.as_deref());
                let mut handheld = HandheldUi::new(host, directory, console_height(height));
                handheld.set_heading_font(heading);
                handheld.use_on_desktop(metrics, Some(body));
                handheld
            })
        };
        #[cfg(feature = "native-dialog")]
        if options.ui_shot_directory.is_none() {
            ui.set_file_picker(Box::new(super::native_picker::NativePicker::detect()));
        }
        ui.log(match &fonts.body_file {
            Some(file) => format!("interface font: {}", file.display()),
            None => "no system font was loaded; the built-in ImGui font has no accents.".to_owned(),
        });
        let shots = options
            .ui_shot_directory
            .as_deref()
            .map(|directory| UiShots::new(directory, options.handheld))
            .transpose()
            .map_err(|error| format!("the screenshot folder could not be created: {error}"))?;
        let platform = if options.handheld {
            SdlPlatform::for_handheld()
        } else if shots.is_some() {
            SdlPlatform::for_capture()
        } else {
            SdlPlatform::new()
        };
        platform.configure(context.io_mut());
        Ok(Self {
            context,
            renderer,
            platform,
            console: console_at_start(options, handheld.is_some()),
            ui,
            handheld,
            device: options.handheld,
            shots,
            keyboard_pad: KeyboardPad::new(),
            pictures: Vec::new(),
            stereo: 0,
            bezel: None,
            rob_area: None,
            rob_view: crate::rob::view::RobotView::default(),
            window_width: 0,
            roms_option,
            roms_setting: roms_setting(host),
            touch_pad: None,
            taps: Vec::new(),
            touch_point: None,
            touch_was_down: false,
            touch_hold: None,
            mouse_holds_a: false,
            swipe: 0.0,
            system_typing: false,
            last_key_down: None,
        })
    }

    /// An SDL event, before the input layer sees it.
    pub fn handle_event(&mut self, event: &Event) {
        self.platform.handle_event(self.context.io_mut(), event);
        if self.system_typing {
            self.type_on_system_keyboard(event);
        } else if self.console_shown() {
            self.type_on_the_list(event);
        }
    }

    /// The keyboard on the console's list (owner request): its filter's field types what is
    /// typed while it has the keyboard (Ctrl+F or / give it, Enter keeps the text, Escape
    /// empties it); otherwise a letter jumps to the games it starts the name of, a letter that
    /// presses a button of the pad only with Shift.
    fn type_on_the_list(&mut self, event: &Event) {
        use sdl2::keyboard::Mod;
        let Some(handheld) = &mut self.handheld else {
            return;
        };
        if handheld.filter_typing() {
            match event {
                Event::TextInput { text, .. } => handheld.type_text(text),
                Event::KeyDown {
                    keycode: Some(Keycode::Backspace),
                    ..
                } => handheld.erase_typed(),
                Event::KeyDown {
                    keycode: Some(Keycode::Return | Keycode::KpEnter),
                    ..
                } => handheld.finish_typing(),
                Event::KeyDown {
                    keycode: Some(Keycode::Escape),
                    ..
                } => handheld.clear_filter(),
                _ => {}
            }
            return;
        }
        match event {
            Event::KeyDown {
                keycode,
                scancode,
                keymod,
                ..
            } => {
                let control = keymod.intersects(Mod::LCTRLMOD | Mod::RCTRLMOD);
                let shift = keymod.intersects(Mod::LSHIFTMOD | Mod::RSHIFTMOD);
                if (control && *keycode == Some(Keycode::F)) || *keycode == Some(Keycode::Slash) {
                    handheld.start_filter();
                    self.last_key_down = None;
                    return;
                }
                let pad = scancode
                    .and_then(Key::from_scancode)
                    .is_some_and(KeyboardPad::is_pad_key);
                self.last_key_down = (!control).then_some((pad, shift));
            }
            Event::TextInput { text, .. } => {
                if let Some((pad, shift)) = self.last_key_down.take() {
                    if !pad || shift {
                        if let Some(letter) = text.chars().next() {
                            handheld.jump_to_letter(letter);
                        }
                    }
                }
            }
            _ => {}
        }
    }

    /// What the system's keyboard typed into the console's keyboard screen (Android): its text,
    /// backspace and enter.
    fn type_on_system_keyboard(&mut self, event: &Event) {
        let Some(handheld) = &mut self.handheld else {
            return;
        };
        match event {
            Event::TextInput { text, .. } => handheld.type_text(text),
            Event::KeyDown {
                keycode: Some(Keycode::Backspace),
                ..
            } => handheld.erase_typed(),
            Event::KeyDown {
                keycode: Some(Keycode::Return | Keycode::KpEnter),
                ..
            } => handheld.finish_typing(),
            _ => {}
        }
    }

    /// Raises the system's keyboard while the console's keyboard screen types, and lowers it
    /// after (Android only: a desktop types with its own keyboard).
    fn follow_system_keyboard(&mut self) {
        let typing = cfg!(target_os = "android")
            && self.device
            && self.handheld.as_ref().is_some_and(HandheldUi::typing);
        if typing != self.system_typing {
            self.system_typing = typing;
            zax_platform::input::text::show_system_keyboard(typing);
            self.keyboard_pad.release(self.platform.pad_mut());
        }
    }

    /// Whether a text field of the interface owns the keyboard.
    #[must_use]
    pub fn wants_keyboard(&self) -> bool {
        self.context.io().want_capture_keyboard
    }

    /// Whether the pointer is over a piece of the interface.
    #[must_use]
    pub fn wants_pointer(&self) -> bool {
        self.context.io().want_capture_mouse
    }

    /// Whether the gamepad interface is the one shown: always on a handheld, in the console
    /// mode on the desktop.
    #[must_use]
    pub const fn console_shown(&self) -> bool {
        self.handheld.is_some() && (self.device || self.console.active)
    }

    /// Whether the interface holds a modal window (REQ-UI-004).
    #[must_use]
    pub fn is_modal(&self) -> bool {
        match &self.handheld {
            Some(handheld) if self.console_shown() => handheld.is_modal(),
            _ => self.ui.state.is_modal(),
        }
    }

    /// Height of the menu bar, which the game view sits under (REQ-UI-200).
    #[must_use]
    pub const fn chrome_height(&self) -> f32 {
        if self.console_shown() {
            0.0
        } else {
            self.ui.chrome_height
        }
    }

    /// Switches the desktop to its console mode, or back to the menu bar. On the way back, a
    /// menu left open over the game is closed and the game resumes.
    fn switch_console(&mut self, host: &mut AppHost, active: bool, automatic: bool) {
        let Some(handheld) = &mut self.handheld else {
            return;
        };
        if self.device {
            return;
        }
        if !active && self.console.active {
            handheld.leave_for_desktop(host);
            self.keyboard_pad.release(self.platform.pad_mut());
        }
        self.console = ConsoleMode { active, automatic };
    }

    /// Gives the ROM list the ROM folder of the options when it changed.
    fn follow_roms_folder(&mut self, host: &AppHost) {
        let setting = roms_setting(host);
        if setting == self.roms_setting {
            return;
        }
        self.roms_setting = setting;
        let directory = roms_directory(host, self.roms_option.as_deref());
        if let Some(handheld) = &mut self.handheld {
            handheld.set_roms_directory(host, directory);
        }
    }

    /// Lot CONTROLLER: the Controls row of the console mode of the desktop opens the desktop's
    /// Controls window, which the console mode gives way to.
    fn follow_desktop_request(&mut self, host: &mut AppHost) {
        let request = self
            .handheld
            .as_mut()
            .and_then(HandheldUi::take_desktop_request);
        if request == Some(super::handheld::DesktopRequest::Controls) && !self.device {
            self.switch_console(host, false, false);
            self.ui.open_controls(host.current_game_id().is_some());
        }
    }

    /// Carries out what a shortcut, a binding or a menu entry asked of the console mode.
    fn follow_console_request(&mut self, host: &mut AppHost) {
        self.follow_desktop_request(host);
        let Some(request) = self.ui.take_console_request() else {
            return;
        };
        match request {
            UiCommand::ToggleConsole => {
                let active = !self.console.active;
                self.switch_console(host, active, false);
            }
            UiCommand::SaveStates | UiCommand::LoadStates => {
                let mode = if request == UiCommand::SaveStates {
                    StatesMode::Save
                } else {
                    StatesMode::Load
                };
                let opened = self
                    .handheld
                    .as_mut()
                    .is_some_and(|handheld| handheld.open_states(mode, host));
                if opened && !self.console.active {
                    self.switch_console(host, true, true);
                }
            }
            // Neither asks anything of the console mode: `ZaxUi::run_ui_command` does the whole
            // of each one itself.
            UiCommand::ToggleDebugOverlay
            | UiCommand::CloseWindows
            | UiCommand::AchievementsAccount
            | UiCommand::ShowShaders
            | UiCommand::ShowShortcuts
            | UiCommand::EscapeQuit => {}
            // The reader's window and the Systems window are the desktop's: the console mode gives
            // way to them.
            UiCommand::ShowBarcode | UiCommand::ShowSystems | UiCommand::ShowCartridgeSwitches => {
                if self.console.active {
                    self.switch_console(host, false, false);
                }
            }
            // The window is the desktop's: the console mode gives way to it.
            UiCommand::ShowControls
            | UiCommand::ShowAssignments
            | UiCommand::ShowConsoleAssignments => {
                if self.console.active {
                    self.switch_console(host, false, false);
                }
            }
        }
    }

    /// The menu shortcuts of REQ-UI-204: the rising edge of every watched key.
    pub fn handle_shortcuts(
        &mut self,
        host: &mut AppHost,
        keyboard: &dyn KeyboardDevice,
        binding_capture_active: bool,
        bindings: &InputBindings,
    ) {
        // In the console mode of the desktop, F1 and Home still switch back; the other keys
        // drive the pad, as on a handheld.
        if self.console_shown() && !self.device {
            let down = |key: Key| keyboard.is_down(key as i32);
            let pressed = self.ui.rising_keys(down);
            let plain = !(down(Key::ControlLeft)
                || down(Key::ControlRight)
                || down(Key::ShiftLeft)
                || down(Key::ShiftRight)
                || down(Key::AltLeft)
                || down(Key::AltRight));
            if !binding_capture_active
                && plain
                && pressed.iter().any(|key| {
                    *key == Key::F1
                        || *key == Key::Home
                            && super::menu_shortcuts::layout()
                                == super::menu_shortcuts::KeyLayout::Zaxnes
                })
            {
                self.switch_console(host, false, false);
                return;
            }
        }
        // A handheld has no menu bar: the keys drive its pad instead of the shortcuts; the
        // system's keyboard types its text instead (Android).
        if self.console_shown() {
            if binding_capture_active || self.system_typing {
                self.keyboard_pad.release(self.platform.pad_mut());
            } else {
                let typing = self.handheld.as_ref().is_some_and(HandheldUi::typing);
                let filtering = self
                    .handheld
                    .as_ref()
                    .is_some_and(HandheldUi::filter_typing);
                self.keyboard_pad.set_text_entry(filtering);
                self.keyboard_pad
                    .update(self.platform.pad_mut(), bindings, keyboard, typing);
            }
            return;
        }
        // While a binding capture is listening, the keyboard belongs to the capture: the fixed
        // shortcuts must not fire either, for the same reason REQ-INP-047 and DEC-08-2 suspend
        // the actions. A text field of the interface (the two search boxes) owns the keyboard
        // while it has the focus, so a shortcut must not fire from what is being typed.
        if binding_capture_active || self.wants_keyboard() {
            self.ui.release_held_keys();
            return;
        }
        let down = |key: Key| keyboard.is_down(key as i32);
        let pressed = self.ui.rising_keys(down);
        let modifiers = ShortcutModifiers {
            control: down(Key::ControlLeft) || down(Key::ControlRight),
            shift: down(Key::ShiftLeft) || down(Key::ShiftRight),
            alt: down(Key::AltLeft) || down(Key::AltRight),
        };
        self.ui.handle_shortcuts(host, &pressed, modifiers);
        self.follow_console_request(host);
    }

    /// The keys that go down this frame as an application shortcut, which the game must not see.
    #[must_use]
    pub fn consumed_keys(&self, keyboard: &dyn KeyboardDevice) -> Vec<i32> {
        if self.console_shown() || self.wants_keyboard() {
            return Vec::new();
        }
        self.ui
            .consumed_keys(|key: Key| keyboard.is_down(key as i32))
            .into_iter()
            .map(|key| key as i32)
            .collect()
    }

    /// The commands a binding triggered that belong to the interface.
    pub fn run_bound_ui_commands(&mut self, input: &DesktopInputSource) {
        for name in input.triggered_commands() {
            self.ui.run_named_ui_command(name);
        }
    }

    /// The step of the screenshot plan after a drawn frame, if there is a plan: the file to
    /// capture the window into, and whether the plan is over (the caller then quits).
    pub fn advance_shots(&mut self) -> ShotRequest {
        let Some(shots) = &mut self.shots else {
            return ShotRequest::default();
        };
        let capture = match shots.advance(&mut self.ui, self.handheld.as_mut()) {
            ShotStep::Capture(path) => Some(path),
            ShotStep::Wait => None,
        };
        ShotRequest {
            capture,
            finished: shots.finished(),
        }
    }

    /// Whether a screenshot plan drives the interface.
    #[must_use]
    pub const fn has_shots(&self) -> bool {
        self.shots.is_some()
    }

    /// What a frame needs before it is laid out: the buttons of the pads SDL sends no event
    /// for, the sights' pictures, and the picture of each port's Zapper (texture and size).
    fn before_frame(&mut self, frame: &mut UiFrame<'_>) -> [Option<(usize, [f32; 2])>; 2] {
        // The Wii Remotes the program reads itself drive the interface as the other pads do.
        // In the game they are the game's: only their menu button reaches the interface (the
        // console's fixed buttons, 2D/3D and the views, would answer the Zapper's trigger).
        let mut held = super::platform::other_pads_held(frame.hub);
        if !self.is_modal() {
            held &= super::platform::OTHER_PADS_MENU;
        }
        self.platform
            .feed_other_pads(self.context.io_mut(), held);
        // The players' own sights: their pictures, and the one of each port's Zapper.
        let user_data = frame.host.paths().root.clone();
        frame.host.crosshairs.ensure(&user_data);
        self.pictures.extend(frame.host.crosshairs.take_updates());
        let ports = frame.host.zapper_ports();
        [0, 1].map(|port| {
            let slot = crate::input::zapper_config::ZapperSlot::of_port(port, ports);
            let name = &frame.input.bindings().zapper(slot).crosshair;
            frame
                .host
                .crosshairs
                .find_for(name, slot.index())
                .map(|sight| (sight.id, sight.size))
        })
    }

    /// Builds the interface of the frame, which [`ImguiFrontend::render`] then draws: a
    /// pipelined frame builds it before the host is lent to the conversion thread.
    pub fn build(&mut self, frame: &mut UiFrame<'_>, sizes: Sizes, debug: &DebugInfo<'_>) {
        self.platform.prepare_frame(
            self.context.io_mut(),
            sizes.window,
            sizes.drawable,
            frame.real_seconds,
        );
        self.window_width = i32::try_from(sizes.drawable.0).unwrap_or(i32::MAX);
        // A menu entry clicked last frame.
        self.follow_console_request(frame.host);
        self.follow_roms_folder(frame.host);
        // The console interface over the game hides the sights; a handheld's game shows them.
        let (shown, covered) = (self.console_shown(), self.console_shown() && self.is_modal());
        let (device, desktop_modal) = (self.device, self.ui.state.is_modal());
        let (bezel, rob_panel) = (self.bezel_shown(), self.rob_panel());
        let sights = self.before_frame(frame);
        let ui = self.context.new_frame();
        // Under the windows: the bezel, then the Zappers' sights (lot CONTROLLER), then the
        // robot on the right of the game (lot ROB).
        draw_under_windows(ui, bezel, frame.host, covered, sights);
        draw_robot(ui, frame, rob_panel, &mut self.rob_view, &mut self.pictures);
        let mut open_console = false;
        let mut leave_console = false;
        if let Some(handheld) = &mut self.handheld {
            // A screenshot run has no gamepad, and its screens are staged by the plan.
            if self.shots.is_none() {
                self.platform.pad_mut().advance(frame.real_seconds);
            }
            let playing = frame.host.current_game_id().is_some() || frame.host.is_loading();
            if shown {
                if self.shots.is_none() {
                    handheld.update(self.platform.pad(), frame.real_seconds, frame);
                    // The mouse of the desktop (owner request), but not through a menu of the
                    // bar over it.
                    if !device && !self.ui.menu_engaged() {
                        let pressed_a = handheld.update_pointer(&pointer_input(ui), frame);
                        self.mouse_holds_a = (self.mouse_holds_a || pressed_a)
                            && ui.is_mouse_down(imgui::MouseButton::Left);
                    } else {
                        self.mouse_holds_a = false;
                    }
                    // A tap of a touch screen is a click (Rust-only, owner request): the rows,
                    // and the hints of the buttons the touch pad does not have.
                    let taps = std::mem::take(&mut self.taps);
                    // A tap while the keyboard screen types raises the system's keyboard again,
                    // in case it was put away.
                    if self.system_typing && !taps.is_empty() {
                        zax_platform::input::text::show_system_keyboard(true);
                    }
                    // The web page is a desktop for the interface, but a phone's fingers are
                    // fingers there too: only while one acts, so the mouse keeps its own way.
                    // A computer's touch screen too, its gestures turned on.
                    let web_touch = (cfg!(target_os = "emscripten")
                        || zax_platform::input::touch::gestures_only())
                        && (!taps.is_empty()
                            || self.touch_point.is_some()
                            || self.touch_was_down
                            || self.swipe != 0.0);
                    if device || web_touch {
                        #[allow(clippy::cast_precision_loss)] // a window's height
                        let slop = sizes.drawable.1 as f32 * 0.03;
                        touch_on_console(
                            handheld,
                            frame,
                            taps,
                            &mut self.swipe,
                            self.touch_point,
                            &mut self.touch_was_down,
                            &mut self.touch_hold,
                            slop,
                        );
                    } else {
                        self.touch_hold = None;
                    }
                    let finger = self.touch_hold.is_some_and(|hold| hold.holds_a);
                    handheld.set_pointer_holds_a(self.mouse_holds_a || finger);
                }
                handheld.draw(ui, frame);
                self.pictures.extend(handheld.take_picture_updates());
                // The menu bar of the desktop stays at hand over its console mode (owner
                // request); an entry the desktop carries out brings the desktop back.
                if !device && self.shots.is_none() {
                    leave_console = self.ui.draw_menu_bar_over_console(ui, frame.host);
                }
                self.ui.fps_lowered = handheld.title_band();
                self.ui.draw_fps_counter(ui, frame);
                self.ui.fps_lowered = 0.0;
            } else if !device && playing && !desktop_modal && self.shots.is_none() {
                // The gamepad plays as in the console mode (owner request): the menu button
                // opens its menu, X, Y and L2 act in game.
                handheld.update(self.platform.pad(), frame.real_seconds, frame);
                open_console = handheld.screen() != HandheldScreen::InGame;
            }
        }
        if !shown {
            self.ui.draw(ui, frame);
            if self.ui.state.debug_overlay_visible() {
                debug_overlay::draw(ui, frame.host, self.ui.chrome_height, debug);
            }
        }
        self.pictures.extend(self.ui.take_picture_updates());
        // RetroAchievements' pop-ups and indicators, over either interface (Rust-only).
        let top = if shown { 0.0 } else { self.ui.chrome_height };
        let challenges = frame
            .host
            .settings()
            .get(zax_settings::catalogue::SettingId::AchievementsChallenges)
            .as_bool();
        super::achievements_view::draw_overlay(ui, &frame.host.achievements, top, challenges);
        if let Some(view) = &self.touch_pad {
            super::touch_pad_view::draw(ui, view);
        }
        self.follow_system_keyboard();
        self.pictures
            .extend(frame.host.achievements.take_picture_updates());
        if leave_console {
            self.switch_console(frame.host, false, false);
        }
        if open_console {
            self.console = ConsoleMode {
                active: true,
                automatic: true,
            };
        }
        // A console mode that came by itself goes when the game is back.
        let back_in_game = self
            .handheld
            .as_ref()
            .is_some_and(|handheld| handheld.screen() == HandheldScreen::InGame);
        if shown && !device && self.console.automatic && back_in_game {
            self.console = ConsoleMode::default();
        }
        self.platform.pad_mut().end_frame();
    }

    /// The touch pad the next [`ImguiFrontend::build`] draws (none while it is hidden), where
    /// fingers tapped off it and how far they slid down: on a handheld, the clicks of the
    /// console's rows and hints, and the scroll of its lists.
    pub fn set_touch_pad(
        &mut self,
        view: Option<zax_platform::input::touch::TouchPadView>,
        taps: Vec<[f32; 2]>,
        swipe: f32,
        point: Option<[f32; 2]>,
    ) {
        self.touch_pad = view;
        self.taps = taps;
        self.swipe += swipe;
        self.touch_point = point;
    }

    /// Whether the console interface's menu button is held: Guide of a pad, Android's Back,
    /// the touch pad's menu button (lot CONTROLLER P4: the pads' Hotkey button while that is
    /// Guide).
    #[must_use]
    pub const fn menu_button_held(&self) -> bool {
        self.platform
            .pad()
            .is_held(super::handheld::pad::PadButton::Menu)
    }

    /// The touch pad's menu button, held or not, for the console interface's own pad (the web
    /// build, whose touch pad has no virtual controller to press it).
    pub fn set_touch_menu(&mut self, held: bool) {
        // On the desktop (the web page), the press first brings the console interface over the
        // game, by itself: it goes again when the game resumes.
        if held && !self.console_shown() && self.handheld.is_some() && !self.device {
            self.console = ConsoleMode {
                active: true,
                automatic: true,
            };
        }
        // In game the button opens the menu itself, at once: as a pad's Guide it would wait
        // for its release when a real pad has Hotkey combinations, and the console interface,
        // brought over the game for this press alone, would be gone before then.
        if let Some(handheld) = &mut self.handheld {
            handheld.set_touch_menu(held);
            if handheld.in_game() {
                return;
            }
        }
        if self.console_shown() {
            self.platform
                .pad_mut()
                .set(super::handheld::pad::PadButton::Menu, held);
        }
    }

    /// Profiles joined the library (the import folder): the lists show them.
    pub fn profiles_imported(&mut self, host: &AppHost) {
        if let Some(handheld) = &mut self.handheld {
            handheld.refresh_roms(host);
        }
        self.ui.profiles_imported(host);
    }

    /// Whether a game is on the screen, not a menu: the touch pad is shown only then.
    #[must_use]
    pub fn game_on_screen(&self) -> bool {
        if !self.console_shown() {
            return true;
        }
        self.handheld
            .as_ref()
            .is_some_and(|handheld| handheld.screen() == HandheldScreen::InGame)
    }

    /// Draws the interface [`ImguiFrontend::build`] built, with the GL renderer (a wgpu window
    /// draws [`ImguiFrontend::draw_data`] itself).
    pub fn render(&mut self) {
        let stereo = self.stereo;
        let window_width = self.window_width;
        if let Some(renderer) = &mut self.renderer {
            renderer.update_pictures(&std::mem::take(&mut self.pictures));
            let data = self.context.render();
            if stereo == 0 {
                renderer.render(data);
            } else {
                // Lot SBS: the interface in each half.
                let half = window_width / 2;
                for columns in [(0, half), (half, window_width - half)] {
                    renderer.render_in(data, Some(columns));
                }
            }
        }
    }

    /// Lot SBS: how the interface is shown (0 one picture, 1 Half SBS, 2 Full SBS), from the next
    /// frame [`ImguiFrontend::build`] builds.
    pub fn set_stereo(&mut self, stereo: u8) {
        self.stereo = stereo;
        self.platform.set_stereo(stereo);
    }

    /// Lot BEZELS: the game's bezel the next frames draw (none for no bezel), laid out in a view
    /// of `view`'s size, and the changes of its picture.
    pub fn set_bezel(
        &mut self,
        bezel: Option<(crate::bezels::show::Shown, (i32, i32))>,
        updates: Vec<PictureUpdate>,
    ) {
        self.bezel = bezel;
        self.pictures.extend(updates);
    }

    /// Lot ROB: the window's columns the game keeps, the window's width and the band under the
    /// view (pixels), while a game played with the robot is shown; none otherwise.
    pub const fn set_rob_area(&mut self, area: Option<(i32, i32, i32)>) {
        self.rob_area = area;
    }

    /// Whether the interface needs the pointer: a window is open, or the pointer is over a piece
    /// of it (the menu bar that shows at the top in full screen).
    #[must_use]
    pub fn needs_pointer(&self) -> bool {
        let state = &self.ui.state;
        self.wants_pointer()
            || state.any_window_open()
            || state.cheats
            || state.ram_search
            || state.native_dialog
            || self.console_shown()
    }

    /// Lot ROB: whether the robot's hand stands for the mouse pointer (it is over the robot).
    #[must_use]
    pub fn robot_hand_shown(&self) -> bool {
        let mouse = self.context.io().mouse_pos;
        self.rob_panel().is_some_and(|panel| panel.contains(mouse))
    }

    /// Lot ROB: a drag of `drag` pixels (right, up) and `wheel` notches over the robot turn and
    /// zoom its view, as they do the game's camera elsewhere.
    pub fn steer_robot(&mut self, drag: [f32; 2], wheel: f32) {
        self.rob_view.orbit(drag[0], drag[1]);
        if wheel != 0.0 {
            self.rob_view.zoom(wheel);
        }
    }

    /// Lot ROB: where the robot is drawn this frame, in interface points.
    #[allow(clippy::cast_precision_loss)] // Pixel counts of a screen, far below 2^24.
    fn rob_panel(&self) -> Option<crate::rob::view::Panel> {
        let (game, window, bottom) = self
            .rob_area
            .filter(|_| self.game_on_screen() && !self.console_shown())?;
        let size = self.context.io().display_size;
        let scale = size[0] / window.max(1) as f32;
        Some(crate::rob::view::Panel {
            min: [game as f32 * scale, self.chrome_height()],
            max: [size[0], size[1] - bottom as f32 * scale],
        })
    }

    /// Lot BEZELS: the bezel drawn this frame, with its view's size and how far down the window
    /// it starts: none while the game is not on screen.
    fn bezel_shown(&self) -> Option<(crate::bezels::show::Shown, (i32, i32), f32)> {
        self.bezel
            .filter(|_| self.game_on_screen())
            .map(|(shown, view)| (shown, view, self.chrome_height()))
    }

    /// The changes of the interface's pictures since the last call, for a renderer that is not
    /// the front end's own (wgpu).
    pub fn take_picture_updates(&mut self) -> Vec<PictureUpdate> {
        std::mem::take(&mut self.pictures)
    }

    /// The draw data of the interface [`ImguiFrontend::build`] built, for a wgpu window.
    pub fn draw_data(&mut self) -> &DrawData {
        self.context.render()
    }

    /// Takes one event of the host.
    pub fn handle_host_event(&mut self, host: &mut AppHost, event: HostEvent) {
        let shown = self.console_shown();
        match (&mut self.handheld, event) {
            (Some(_), HostEvent::LanguageChanged(code)) if shown => self.ui.language_changed(&code),
            (Some(handheld), event) if shown => handheld.handle_host_event(host, event),
            (_, event) => self.ui.handle_host_event(host, event),
        }
    }

    /// Stops a binding capture in progress (REQ-UI-067).
    pub fn close_capture(input: &mut DesktopInputSource) {
        ZaxUi::close_capture(input);
    }

    /// What the interface asked of the application since the last call.
    pub fn take_effects(&mut self) -> Vec<UiEffect> {
        let mut effects = self.ui.take_effects();
        if let Some(handheld) = &mut self.handheld {
            effects.extend(handheld.take_effects());
        }
        effects
    }
}

/// How long a free finger rests still on the console's screen before it clicks there: a press
/// held, for the rows a hold acts on (the widescreen button, Exit), where a tap clicks only as
/// the finger lifts (owner, web page, 2026-12-24).
const LONG_PRESS_SECONDS: f32 = 0.25;

/// A free finger down on the console's screen, followed for its long press.
#[derive(Debug, Clone, Copy)]
struct TouchHold {
    /// Where it went down, in drawable pixels.
    start: [f32; 2],
    /// How long it has been down.
    held: f32,
    /// It slid away or grabbed the scrollbar: no long press.
    moved: bool,
    /// It clicked already: its lift taps nothing.
    clicked: bool,
    /// Its click pressed A, held while it stays down.
    holds_a: bool,
}

/// The fingers on the screen of a handheld, over the console's screens: a finger on a list's
/// scrollbar drags it (owner request), one sliding over a menu scrolls it — a row per row's
/// height, the list following the finger (Rust-only, owner request) — a tap is a click, and a
/// finger resting still clicks and holds what it pressed (`hold`).
#[allow(clippy::too_many_arguments)]
fn touch_on_console(
    handheld: &mut HandheldUi,
    frame: &mut UiFrame<'_>,
    mut taps: Vec<[f32; 2]>,
    swipe: &mut f32,
    point: Option<[f32; 2]>,
    was_down: &mut bool,
    hold: &mut Option<TouchHold>,
    slop: f32,
) {
    let on_bar = finger_on_scrollbar(handheld, frame, point, was_down);
    if on_bar {
        // The finger dragging the scrollbar does not slide the list as well.
        *swipe = 0.0;
    }
    // The long press: the finger's own lift taps nothing once it clicked.
    match (point, hold.as_mut()) {
        (Some(at), Some(down)) => {
            down.held += frame.real_seconds;
            let [dx, dy] = [at[0] - down.start[0], at[1] - down.start[1]];
            down.moved |= on_bar || dx.hypot(dy) > slop;
        }
        (Some(at), None) => {
            *hold = Some(TouchHold {
                start: at,
                held: 0.0,
                moved: on_bar,
                clicked: false,
                holds_a: false,
            });
        }
        (None, Some(down)) => {
            if down.clicked {
                let start = down.start;
                taps.retain(|tap| (tap[0] - start[0]).hypot(tap[1] - start[1]) > slop);
            }
            *hold = None;
        }
        (None, None) => {}
    }
    let row = handheld.row_height().max(1.0);
    let rows = (*swipe / row).trunc();
    *swipe -= rows * row;
    if rows != 0.0 {
        if let Some(down) = hold.as_mut() {
            down.moved = true;
        }
        let input = PointerInput {
            wheel: rows,
            ..Default::default()
        };
        handheld.update_pointer(&input, frame);
    }
    if let Some(down) = hold
        .as_mut()
        .filter(|down| !down.moved && !down.clicked && down.held >= LONG_PRESS_SECONDS)
    {
        down.clicked = true;
        let input = PointerInput {
            position: down.start,
            clicked: true,
            button: super::handheld::pointer::Hold::Down,
            ..Default::default()
        };
        down.holds_a = handheld.update_pointer(&input, frame);
    }
    for tap in taps {
        let input = PointerInput {
            position: tap,
            clicked: true,
            ..Default::default()
        };
        handheld.update_pointer(&input, frame);
    }
}

/// A finger on the screen of a handheld, for the scrollbar of the console's lists (owner
/// request): it grabs it as it goes down there and drags it while it stays. Whether it holds it.
fn finger_on_scrollbar(
    handheld: &mut HandheldUi,
    frame: &mut UiFrame<'_>,
    point: Option<[f32; 2]>,
    was_down: &mut bool,
) -> bool {
    let input = PointerInput {
        position: point.unwrap_or_default(),
        button: super::handheld::pointer::Hold::of(point.is_some(), *was_down),
        ..Default::default()
    };
    *was_down = point.is_some();
    handheld.update_pointer(&input, frame);
    handheld.scroll_dragging()
}

/// What the mouse did this frame, for the console mode of the desktop.
fn pointer_input(ui: &imgui::Ui) -> PointerInput {
    PointerInput {
        position: ui.io().mouse_pos,
        clicked: ui.is_mouse_clicked(imgui::MouseButton::Left),
        right_clicked: ui.is_mouse_clicked(imgui::MouseButton::Right),
        wheel: ui.io().mouse_wheel,
        button: if ui.is_mouse_clicked(imgui::MouseButton::Left) {
            super::handheld::pointer::Hold::Pressed
        } else if ui.is_mouse_down(imgui::MouseButton::Left) {
            super::handheld::pointer::Hold::Down
        } else {
            super::handheld::pointer::Hold::Up
        },
    }
}

/// The console mode the desktop starts in: without a game to start, it opens on the ROM list of
/// its console mode, which goes by itself once a game plays (owner request); F1 or Home leaves
/// it. `--console` keeps it on. An archive of several games starts none (lot LAUNCH-OUTSIDE).
fn console_at_start(options: &AppOptions, has_console: bool) -> ConsoleMode {
    let no_game = options.rom_path.as_deref().is_none_or(|rom| {
        crate::emulation::rom_file::several_games(std::path::Path::new(rom)).is_some()
    });
    let opens_on_list =
        !options.handheld && !options.console && !options.smoke_test && no_game && has_console;
    ConsoleMode {
        active: options.console || opens_on_list,
        automatic: opens_on_list,
    }
}

/// The ROM folder of the options, as stored.
fn roms_setting(host: &AppHost) -> String {
    host.settings()
        .get(SettingId::UiRomsFolder)
        .as_text()
        .to_owned()
}

/// The folder the handheld ROM list reads: `--roms`, the ROM folder of the options, or the
/// `roms` folder of the user data.
fn roms_directory(host: &AppHost, option: Option<&str>) -> PathBuf {
    let setting = host.settings().get(SettingId::UiRomsFolder);
    let directory = option
        .or_else(|| Some(setting.as_text().trim()).filter(|folder| !folder.is_empty()))
        .map_or_else(|| host.paths().root.join("roms"), PathBuf::from);
    std::path::absolute(&directory).unwrap_or(directory)
}

/// What is drawn under the interface's windows: the game's bezel, then the Zappers' sights.
fn draw_under_windows(
    ui: &imgui::Ui,
    bezel: Option<(crate::bezels::show::Shown, (i32, i32), f32)>,
    host: &AppHost,
    console: bool,
    pictures: [Option<(usize, [f32; 2])>; 2],
) {
    if let Some((shown, view, top)) = bezel {
        draw_bezel(ui, &shown, view, top);
    }
    draw_zapper_sights(ui, host, console, pictures);
}

/// Lot CONTROLLER: the sight of each Zapper that has one, where it aims: a white cross with a
/// dark edge, its centre left clear, under the interface's windows; none while the console
/// interface covers the game (`console`), as a handheld's menus do. A Zapper that has a picture of its own (`pictures`, by port: the
/// texture and its size) is drawn with it, centred on the aim.
fn draw_zapper_sights(
    ui: &imgui::Ui,
    host: &AppHost,
    console: bool,
    pictures: [Option<(usize, [f32; 2])>; 2],
) {
    const ARM: f32 = 9.0;
    const GAP: f32 = 3.0;
    if console {
        return;
    }
    let (sights, size) = host.zapper_sights();
    let display = ui.io().display_size;
    let scale = [display[0] / size[0].max(1.0), display[1] / size[1].max(1.0)];
    let list = ui.get_background_draw_list();
    for (sight, picture) in sights.into_iter().zip(pictures) {
        let Some([x, y]) = sight else {
            continue;
        };
        let (x, y) = (x * scale[0], y * scale[1]);
        if let Some((id, [width, height])) = picture {
            list.add_image(
                imgui::TextureId::new(id),
                [x - width / 2.0, y - height / 2.0],
                [x + width / 2.0, y + height / 2.0],
            )
            .build();
            continue;
        }
        for (thickness, colour) in [(4.0, [0.0, 0.0, 0.0, 0.8]), (2.0, [1.0, 1.0, 1.0, 1.0])] {
            for (dx, dy) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
                list.add_line(
                    [x + dx * GAP, y + dy * GAP],
                    [x + dx * ARM, y + dy * ARM],
                    colour,
                )
                .thickness(thickness)
                .build();
            }
        }
    }
}

/// Lot ROB: the robot on the right of the game, whose pictures go to `pictures` the first time.
fn draw_robot(
    ui: &imgui::Ui,
    frame: &mut UiFrame<'_>,
    rob_panel: Option<crate::rob::view::Panel>,
    rob_view: &mut crate::rob::view::RobotView,
    pictures: &mut Vec<PictureUpdate>,
) {
    let Some(panel) = rob_panel else {
        return;
    };
    {
        let settings = frame.host.settings();
        let on = |id: SettingId| settings.get(id).as_bool();
        rob_view.set_options(crate::rob::view::RoomOptions {
            room: on(SettingId::VideoRobRoom),
            tv: on(SettingId::VideoRobTv),
            tv_screen: on(SettingId::VideoRobTvScreen),
            room_light: settings.get(SettingId::VideoRobRoomLight).as_float(),
            tv_light: settings.get(SettingId::VideoRobTvLight).as_float(),
            flash_light: on(SettingId::VideoRobFlashLight),
            stem_marker: on(SettingId::VideoRobStemMarker),
            invert_turn: on(SettingId::VideoRobInvertTurn),
        });
    }
    if let Some((rob, records, palette)) = frame
        .host
        .session_mut()
        .and_then(crate::game_session::GameSession::rob_and_frame)
    {
        let screen = crate::rob::view::Screen { records, palette };
        pictures.extend(rob_view.draw(ui, rob, screen, panel, frame.real_seconds));
    }
}

/// Lot BEZELS: the game's bezel under the interface: black where the view shows no picture (the
/// sides, the bars, above and below the bezel), then the bezel itself, `shown` laid out in a view
/// of `view`'s size whose top is `top` points down the window (under the menu bar). The
/// interface's width is the view's (an eye's in side-by-side, which it is drawn in).
#[allow(clippy::cast_precision_loss)] // Pixel counts of a screen, far below 2^24.
fn draw_bezel(ui: &imgui::Ui, shown: &crate::bezels::show::Shown, view: (i32, i32), top: f32) {
    let layout = &shown.layout;
    let size = ui.io().display_size;
    let scale = size[0] / view.0.max(1) as f32;
    let point = |x: i32, y: i32| [x as f32 * scale, top + y as f32 * scale];
    let list = ui.get_background_draw_list();
    let texture = imgui::TextureId::new(crate::bezels::show::BEZEL_PICTURE_ID);
    if shown.follow.is_some() {
        // Owner request, 2026-11-28: the bezel in the picture's plane, through the camera: a grid
        // of small quads, each projected at its corners, keeps the perspective near enough.
        const COLUMNS: i32 = 48;
        const ROWS: i32 = 27;
        let bezel = layout.bezel();
        let corner = |column: i32, row: i32| {
            let x = bezel.x as f32 + bezel.width as f32 * column as f32 / COLUMNS as f32;
            let y = bezel.y as f32 + bezel.height as f32 * row as f32 / ROWS as f32;
            shown
                .point(x, y, view)
                .map(|[x, y]| [x * scale, top + y * scale])
        };
        let uv = |column: i32, row: i32| {
            [column as f32 / COLUMNS as f32, row as f32 / ROWS as f32]
        };
        for row in 0..ROWS {
            for column in 0..COLUMNS {
                let (Some(a), Some(b), Some(c), Some(d)) = (
                    corner(column, row),
                    corner(column + 1, row),
                    corner(column + 1, row + 1),
                    corner(column, row + 1),
                ) else {
                    continue;
                };
                list.add_image_quad(texture, a, b, c, d)
                    .uv(
                        uv(column, row),
                        uv(column + 1, row),
                        uv(column + 1, row + 1),
                        uv(column, row + 1),
                    )
                    .build();
            }
        }
        return;
    }
    let black = [0.0, 0.0, 0.0, 1.0];
    let (width, height) = view;
    let area = layout.area;
    for (from, to) in [
        (point(0, 0), point(area.x, height)),
        (point(area.right(), 0), point(width, height)),
        (point(area.x, 0), point(area.right(), area.y)),
        (point(area.x, area.bottom()), point(area.right(), height)),
    ] {
        if to[0] > from[0] && to[1] > from[1] {
            list.add_rect(from, to, black).filled(true).build();
        }
    }
    let bezel = layout.bezel();
    list.add_image(
        texture,
        point(bezel.x, bezel.y),
        point(bezel.right(), bezel.bottom()),
    )
    .build();
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Without a game to start, the desktop opens on the ROM list of its console mode, which
    /// goes once a game plays; a game on the command line, a smoke run or a handheld do not.
    #[test]
    fn the_desktop_opens_on_the_rom_list_without_a_game() {
        let plain = AppOptions::default();
        let on_list = ConsoleMode {
            active: true,
            automatic: true,
        };
        assert_eq!(on_list, console_at_start(&plain, true));
        assert_eq!(ConsoleMode::default(), console_at_start(&plain, false));
        let with_game = AppOptions {
            rom_path: Some("game.nes".to_owned()),
            ..AppOptions::default()
        };
        assert_eq!(ConsoleMode::default(), console_at_start(&with_game, true));
        let smoke = AppOptions {
            smoke_test: true,
            ..AppOptions::default()
        };
        assert_eq!(ConsoleMode::default(), console_at_start(&smoke, true));
        let device = AppOptions {
            handheld: true,
            ..AppOptions::default()
        };
        assert_eq!(ConsoleMode::default(), console_at_start(&device, true));
        // --console keeps it on, game or not.
        let console = AppOptions {
            console: true,
            rom_path: Some("game.nes".to_owned()),
            ..AppOptions::default()
        };
        assert_eq!(
            ConsoleMode {
                active: true,
                automatic: false
            },
            console_at_start(&console, true)
        );
    }
}

