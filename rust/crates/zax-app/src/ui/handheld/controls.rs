//! The Controls screen of the console interface (lot CONTROLLER, P6): the same five sections as
//! the desktop's Controls window, on the same models ([`crate::ui::controls`]), as lists a pad
//! goes through. A first list names the sections; each section is a list of rows whose value
//! Left and Right step and A changes or opens, with the explanation of the selected row under
//! the list.
//!
//! - **This game**: the console, what each port holds (AUTO while the player did not choose),
//!   who drives it, "Why this choice" as a list of its own, back to automatic.
//! - **Players and controllers**: player 1 and 2, the keyboard beside player 1 where there is a
//!   keyboard, the pause on an unplugged pad, the priority of the pad types, the devices found.
//! - **Controller buttons**: per pad type or for one pad, the face layout, the left stick, the
//!   eight NES buttons, captured with the pad itself.
//! - **Accessories**: both Zappers, with only what their aim mode uses.
//! - **Shortcuts**: the Hotkey button and the pad column of every shortcut, the keys shown where
//!   there is a keyboard.
//!
//! The capture is the window's ([`ControlsModel::begin`]): what is held when it starts is
//! ignored until released, a control someone else has asks before it moves, and the press that
//! ends it is not a press of the screen.

use zax_platform::input::raw_mouse::RawMouseInfo;
use zax_platform::input::wiimote::passthrough::{link_keys, AdapterInfo};
use zax_platform::input::{GamepadDevice, PhysicalControl};

use super::pad::PadButton;
use crate::emulation::game_ports::PortDevice;
use crate::input::control_capture::{CaptureInputs, RawButtons};
use crate::input::hotkey::HotkeyButton;
use crate::input::input_action::{InputAction, PLAYER_COUNT};
use crate::input::input_bindings::InputBindings;
use crate::input::pad_lights;
use crate::input::pad_model::FaceLayout;
use crate::input::port_notices;
use crate::input::zapper_aim::uses_raw_devices;
use crate::input::zapper_config::{
    IR_LAYOUTS,
    AimMode, AimZone, ZapperAction, ZapperConfig, ZapperSlot, MAX_DEAD_ZONE, SPEED_RANGE,
};
use crate::ui::controls::accessories::{self, TagContext};
use crate::ui::controls::capture::{self, zapper_name, CaptureTarget, DialogEvent, DialogState};
use crate::ui::controls::shortcuts::{self, Column};
use crate::ui::controls::{
    self, ControlsModel, ControlsSection, DeviceInputs, DeviceKind, GameView, PadScope, PadTab,
};
use crate::ui::zax_ui::controls::{edit_with_shortcuts, listened, raw_buttons};
use crate::ui::zax_ui::UiFrame;
use crate::ui::{keys, shortcut_table, strings};

/// How much one press of Left or Right changes the dead zone of a stick.
const DEAD_ZONE_STEP: f32 = 0.02;
/// How much one press of Left or Right changes the speed of a sight.
const SPEED_STEP: f32 = 0.1;

fn text(key: &str) -> String {
    strings::get(key)
}

fn text_with(key: &str, args: &[&str]) -> String {
    strings::format(&strings::get(key), args)
}

fn on_off(on: bool) -> String {
    text(if on {
        "controls.handheld.on"
    } else {
        "controls.handheld.off"
    })
}

fn player_name(player: usize) -> String {
    text_with("controls.player", &[&(player + 1).to_string()])
}

fn port_name(port: usize) -> String {
    text_with("controls.port", &[&(port + 1).to_string()])
}

/// The rank after `index` of `count`, or before it, going round.
const fn stepped(index: usize, count: usize, forward: bool) -> usize {
    if count == 0 {
        0
    } else if forward {
        (index + 1) % count
    } else {
        (index + count - 1) % count
    }
}

/// The list shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Page {
    /// The sections.
    #[default]
    Sections,
    /// The ports of the game in play.
    Game,
    /// What each of the five sources says of each port.
    Why,
    /// Who plays with which pad.
    Players,
    /// The NES buttons of the pads.
    Pads,
    /// The Zappers.
    Accessories,
    /// The shortcuts.
    Shortcuts,
}

impl Page {
    const fn of(section: ControlsSection) -> Self {
        match section {
            // The visualisation is the desktop's: the console lists the sections.
            ControlsSection::Overview
            | ControlsSection::Assignments
            | ControlsSection::Console => Self::Sections,
            ControlsSection::Game => Self::Game,
            ControlsSection::Players => Self::Players,
            ControlsSection::Pads => Self::Pads,
            ControlsSection::Accessories => Self::Accessories,
            ControlsSection::Shortcuts => Self::Shortcuts,
        }
    }

    const fn section(self) -> ControlsSection {
        match self {
            Self::Sections => ControlsSection::Overview,
            Self::Game | Self::Why => ControlsSection::Game,
            Self::Players => ControlsSection::Players,
            Self::Pads => ControlsSection::Pads,
            Self::Accessories => ControlsSection::Accessories,
            Self::Shortcuts => ControlsSection::Shortcuts,
        }
    }
}

/// What a row is, which says what the buttons do on it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RowId {
    /// A section, opened.
    Section(ControlsSection),
    /// The Controls window of the desktop (the console mode of the desktop only).
    DesktopWindow,
    /// Something to read.
    Info,
    /// The console of the game.
    Console,
    /// What a port of the game holds.
    Port(usize),
    /// Who drives a port: opens the section that sets it.
    Driver(usize, ControlsSection),
    /// "Why this choice", opened.
    Why,
    /// "Back to automatic for this game".
    ResetGame,
    /// Who plays a player.
    Player(usize),
    /// The keyboard beside player one.
    KeyboardPlays,
    /// The pause when a player's pad is unplugged.
    PauseOnUnplug,
    /// Whether a higher ranked pad takes the place of a lower one.
    PriorityTakeOver,
    /// Whether the pads are lit in their player's colour.
    PadLights,
    /// The colour of a player's pad.
    PlayerLight(usize),
    /// The colour of a pad without a player.
    FreeLight,
    /// An entry of the priority list (a pad type or a pad signature), by its rank.
    Priority(usize),
    /// "Default priority".
    PriorityReset,
    /// The pad type (or the keyboard) whose buttons are shown.
    Tab,
    /// Every pad of the type or one pad; the player of the keyboard's keys.
    Scope,
    /// The face layout of the type.
    FaceLayout,
    /// The left stick as a d-pad.
    LeftStick,
    /// A NES button, captured.
    Nes(InputAction),
    /// "Copy from another type".
    CopyFrom,
    /// The defaults of the type, or the exceptions of the pad removed.
    ResetTab,
    /// Which Zapper is shown.
    Zapper,
    /// What aims the Zapper.
    Mode,
    /// The pad whose stick aims.
    AimPad,
    /// How the IR emitters sit around the screen (a Wii Remote aims).
    IrLayout,
    /// The Wii Remote camera's sensitivity.
    IrSensitivity,
    /// Whether the Wii Remote's aim is steadied.
    IrSmoothing,
    /// The guide that shows where the IR emitters go.
    EmitterGuide,
    /// The Bluetooth adapter of the Wii Remotes' passthrough.
    PassAdapter,
    /// The adapter's driver: put on, or given back to Windows.
    PassDriver,
    /// Whether the adapter is used.
    PassEnabled,
    /// The adapter's SYNC button, and what it is doing.
    PassSync,
    /// Dolphin's file whose pairings are shared.
    PassDolphin,
    /// The horizontal (0) or vertical (1) axis.
    Axis(usize),
    /// The inversion of an axis.
    Invert(usize),
    /// The detection of the axes, and the stick as it reads now.
    Detect,
    /// The dead zone of the stick.
    DeadZone,
    /// The speed of the sight.
    Speed,
    /// The `RawInput` device.
    RawDevice,
    /// The calibration of a gun.
    Calibrate,
    /// The calibration forgotten.
    ForgetCalibration,
    /// The zone the aim covers.
    Zone,
    /// The sight.
    Sight,
    /// A trigger of an action, captured or removed.
    Trigger(ZapperAction, usize),
    /// A trigger added to an action.
    AddTrigger(ZapperAction),
    /// The default triggers of the mode.
    ResetTriggers,
    /// The aim test in full screen.
    AimTest,
    /// LIBRETRO-PORTABLE H1 (owner request, 2026-12-19: the console mode as complete as the
    /// desktop): the sight's picture, a PNG of the `crosshairs` folder or the built-in cross.
    Crosshair,
    /// The Bandai Hyper Shot in the game that asks for one (the main Zapper).
    HyperShot,
    /// What turns the Arkanoid paddle's knob.
    PaddleSource,
    /// The Konami Hyper Shot in the games made for it.
    RunnerPlugged,
    /// The pachinko controller in its games, and what pulls its lever.
    PachinkoPlugged,
    PachinkoLever,
    /// The Oeka Kids tablet in its games.
    Tablet,
    /// The Famicom microphone: a shake of the pad, the machine's microphone.
    MicShake,
    MicVoice,
    /// The adapter for four players.
    FourPlayers,
    /// The Hotkey button of the pads.
    Hotkey,
    /// The pad whose shortcuts are shown.
    Column,
    /// A shortcut, by the identity of its row in the table.
    Shortcut(String),
}

/// One row of a list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// What it is.
    pub id: RowId,
    /// Its name, on the left.
    pub label: String,
    /// Its value, on the right.
    pub value: String,
    /// A short mark before the value (AUTO, an exception, a moved shortcut).
    pub badge: Option<String>,
    /// Whether Left and Right step the value.
    pub steps: bool,
    /// Whether the row can be changed now; a row that cannot is dimmed and says why.
    pub enabled: bool,
    /// Whether the value stands out (a detection in progress, what is retained).
    pub accent: bool,
    /// What is said under the list while the row is selected.
    pub note: String,
}

impl Row {
    fn new(id: RowId, label: String) -> Self {
        Self {
            id,
            label,
            value: String::new(),
            badge: None,
            steps: false,
            enabled: true,
            accent: false,
            note: String::new(),
        }
    }

    fn info(label: String, value: String) -> Self {
        Self::new(RowId::Info, label).value(value)
    }

    fn value(mut self, value: String) -> Self {
        self.value = value;
        self
    }

    /// A value Left and Right step.
    fn choice(mut self, value: String) -> Self {
        self.value = value;
        self.steps = true;
        self
    }

    fn note(mut self, note: String) -> Self {
        self.note = note;
        self
    }

    fn badge(mut self, badge: Option<String>) -> Self {
        self.badge = badge;
        self
    }

    const fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    const fn accent(mut self, accent: bool) -> Self {
        self.accent = accent;
        self
    }
}

/// One line of a list: a group title, which no selection rests on, or a row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Entry {
    /// A title.
    Group(String),
    /// A row.
    Row(Row),
}

/// How a line of the capture's message reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    /// What is being bound.
    Heading,
    /// Plain.
    Plain,
    /// Small print.
    Dim,
    /// What needs the player's eye.
    Accent,
}

/// What the screen shows for a frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct View {
    /// The title of the list.
    pub title: String,
    /// What the title band says on its right: what the section's settings apply to.
    pub scope: String,
    /// The lines of the list.
    pub entries: Vec<Entry>,
    /// The rank of the selected row among the lines.
    pub selected: usize,
    /// The explanation of the selected row.
    pub note: String,
    /// The buttons and what they do now.
    pub hints: Vec<(&'static str, String)>,
    /// The capture's message, in place of the list, while it is up.
    pub message: Option<Vec<(String, Tone)>>,
}

impl View {
    /// The rows a selection can rest on, in order.
    pub fn rows(&self) -> impl Iterator<Item = &Row> {
        self.entries.iter().filter_map(|entry| match entry {
            Entry::Row(row) => Some(row),
            Entry::Group(_) => None,
        })
    }

    /// The selected row.
    #[must_use]
    pub fn selected_row(&self) -> Option<&Row> {
        match self.entries.get(self.selected) {
            Some(Entry::Row(row)) => Some(row),
            _ => None,
        }
    }
}

/// What a press asks of the interface.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControlsCommand {
    /// Back to the options.
    Close,
    /// The Controls window of the desktop, which the console mode gives way to.
    DesktopWindow,
}

/// The Controls screen.
#[derive(Debug, Default)]
pub struct ControlsScreen {
    page: Page,
    /// The rank of the selected row among the rows of the page.
    selected: usize,
    /// The pages under the one shown, each with the row it was left on.
    trail: Vec<(Page, usize)>,
    /// What the desktop's window keeps too: the tab, the scope, the Zapper, the column, the
    /// capture, the detection, the fullscreen screens.
    model: ControlsModel,
    /// The rank of the type "Copy from another type" would copy.
    copy_from: usize,
    /// Whether this is the console mode of the desktop, which has the window as well.
    desktop: bool,
}

impl ControlsScreen {
    /// The screen on its list of sections. `desktop`: the console mode of the desktop, whose
    /// list also offers the Controls window.
    #[must_use]
    pub fn new(desktop: bool) -> Self {
        Self {
            desktop,
            ..Self::default()
        }
    }

    /// The list shown.
    #[must_use]
    pub const fn page(&self) -> Page {
        self.page
    }

    /// What the screen shares with the desktop's window.
    #[must_use]
    pub const fn model(&self) -> &ControlsModel {
        &self.model
    }

    /// The same, to change.
    pub const fn model_mut(&mut self) -> &mut ControlsModel {
        &mut self.model
    }

    /// Shows the list of `section` over the sections' (the overview is the sections' list).
    pub fn open(&mut self, section: ControlsSection) {
        self.trail.clear();
        self.page = Page::Sections;
        self.selected = 0;
        if section != ControlsSection::Overview {
            self.selected = ControlsSection::DESCRIBED
                .iter()
                .position(|described| *described == section)
                .unwrap_or(0);
            self.enter(Page::of(section));
        }
    }

    /// The screen is left: nothing listens any more.
    pub fn close(&mut self) {
        self.model.close();
    }

    fn enter(&mut self, page: Page) {
        self.trail.push((self.page, self.selected));
        self.page = page;
        self.selected = 0;
        self.model.go_to(page.section());
    }

    fn back(&mut self) -> Option<ControlsCommand> {
        let Some((page, selected)) = self.trail.pop() else {
            self.close();
            return Some(ControlsCommand::Close);
        };
        self.page = page;
        self.selected = selected;
        self.model.go_to(page.section());
        None
    }

    // ------------------------------------------------------------------ a frame

    /// One frame of what listens to the devices: the capture, the detection of a Zapper's
    /// axes; the devices are the screen's meanwhile. Returns whether a capture ended in this
    /// frame: the press that ended it is not a press of the screen.
    pub fn update(&mut self, seconds: f32, frame: &mut UiFrame<'_>) -> bool {
        let was_listening = self.listening();
        let (keyboard, hub) = (frame.keyboard, frame.hub);
        let raw: Vec<RawButtons> = if self.model.listens_to_raw() {
            raw_buttons(frame)
        } else {
            Vec::new()
        };
        // The pointer selects the rows and the hints here: it is never the control.
        let inputs = CaptureInputs {
            keyboard,
            hub,
            raw: &raw,
            mouse: 0,
        };
        let model = &mut self.model;
        let mut ended = false;
        if model.capture().is_some() {
            let event = edit_with_shortcuts(frame, |bindings, shortcuts, pads| {
                model.update_capture(bindings, shortcuts, pads, seconds, &inputs)
            });
            ended = matches!(
                event,
                Some(DialogEvent::Bound(_) | DialogEvent::Asked | DialogEvent::Cancelled)
            );
        }
        let slot = model.zapper();
        if model.detection(slot).is_some() {
            frame.input.edit(|bindings, pads, _| {
                let device = accessories::aiming_pad(bindings.zapper(slot), pads, hub);
                model.update_detection(bindings, device)
            });
        }
        if model.holds_devices(&inputs) {
            frame.input.hold_for_capture();
        }
        was_listening && ended
    }

    fn listening(&self) -> bool {
        self.model
            .capture()
            .is_some_and(|dialog| matches!(dialog.state(), DialogState::Listening))
    }

    /// Whether the menu button gives a capture up: always, unless it is the Hotkey button of a
    /// combination being captured (Guide held, then the control).
    fn menu_cancels(&self, frame: &UiFrame<'_>) -> bool {
        let combination = self
            .model
            .capture()
            .is_some_and(|dialog| dialog.takes_combinations() && dialog.sources().hotkey.is_some());
        !(combination && frame.input.bindings().hotkey_button() == HotkeyButton::Guide)
    }

    /// A press of `button`.
    pub fn handle(
        &mut self,
        button: PadButton,
        frame: &mut UiFrame<'_>,
    ) -> Option<ControlsCommand> {
        // The aim test and the calibration have the whole display and every button.
        if self.model.fullscreen() {
            if button == PadButton::Menu {
                self.model.leave_fullscreen();
            }
            return None;
        }
        if let Some(dialog) = self.model.capture() {
            let asking = matches!(dialog.state(), DialogState::Conflict { .. });
            let model = &mut self.model;
            match (asking, button) {
                (true, PadButton::A) => {
                    edit_with_shortcuts(frame, |bindings, shortcuts, pads| {
                        model.keep_and_move(bindings, shortcuts, pads)
                    });
                }
                (true, PadButton::X) => model.retry_capture(),
                (true, PadButton::B) => model.cancel_capture(),
                (false, PadButton::Menu) if self.menu_cancels(frame) => {
                    self.model.cancel_capture();
                }
                _ => {}
            }
            return None;
        }
        if self.model.detection(self.model.zapper()).is_some() {
            if button == PadButton::B {
                self.model.cancel_detection();
            }
            return None;
        }
        let rows: Vec<Row> = self
            .entries(frame)
            .into_iter()
            .filter_map(|entry| match entry {
                Entry::Row(row) => Some(row),
                Entry::Group(_) => None,
            })
            .collect();
        let count = rows.len();
        self.selected = self.selected.min(count.saturating_sub(1));
        let row = rows.get(self.selected).cloned();
        match button {
            PadButton::Up => self.selected = stepped(self.selected, count, false),
            PadButton::Down => self.selected = stepped(self.selected, count, true),
            PadButton::B => return self.back(),
            PadButton::Left | PadButton::Right => {
                if let Some(row) = row.filter(|row| row.enabled) {
                    self.step(&row.id, button == PadButton::Right, frame);
                }
            }
            PadButton::A => {
                if let Some(row) = row.filter(|row| row.enabled) {
                    return self.activate(&row, frame);
                }
            }
            PadButton::X => {
                if let Some(row) = row.filter(|row| row.enabled) {
                    self.clear(&row.id, frame);
                }
            }
            PadButton::Y => {
                if let Some(Row {
                    id: RowId::Shortcut(id),
                    enabled: true,
                    ..
                }) = row
                {
                    self.default_shortcut(&id, frame);
                }
            }
            _ => {}
        }
        None
    }

    /// The adapters of the passthrough's rows: listed when first shown and after a driver action.
    fn refresh_adapters(&mut self, frame: &UiFrame<'_>) {
        if frame.input.passthrough.driver_running() {
            self.model.adapters_stale = true;
        } else if std::mem::take(&mut self.model.adapters_stale) {
            self.model.adapters = None;
        }
        if self.page == Page::Players && self.model.adapters.is_none() {
            self.model.adapters = Some(zax_platform::input::wiimote::passthrough::usb::list());
        }
    }

    /// A on a row of the passthrough: the driver put on or taken off, SYNC, Dolphin's file taken
    /// where it was found or let go.
    fn pass_row(&mut self, id: &RowId, frame: &mut UiFrame<'_>) {
        let mut config = frame.input.bindings().passthrough().clone();
        match id {
            RowId::PassDriver => {
                let adapters = self.model.adapters.clone().unwrap_or_default();
                if let Some(adapter) = adapters.iter().find(|a| a.key() == config.adapter) {
                    let action = if adapter.ready() { "restore" } else { "install" };
                    frame.input.passthrough.start_driver(action, &adapter.key());
                }
            }
            RowId::PassSync => frame.input.passthrough.ask_sync(),
            RowId::PassDolphin => {
                config.dolphin_ini = if config.dolphin_ini.is_empty() {
                    crate::input::wiimote_passthrough::find_dolphin_ini().unwrap_or_default()
                } else {
                    String::new()
                };
            }
            _ => {}
        }
        frame
            .input
            .edit(|bindings, _, _| bindings.set_passthrough(config));
    }

    /// Left and Right on a row of the passthrough: the adapter chosen, whether it is used.
    fn step_passthrough(&mut self, id: &RowId, forward: bool, frame: &mut UiFrame<'_>) {
        let mut config = frame.input.bindings().passthrough().clone();
        match id {
            RowId::PassAdapter => {
                let mut keys = vec![String::new()];
                keys.extend(self.model.adapters.iter().flatten().map(AdapterInfo::key));
                let index = keys
                    .iter()
                    .position(|key| *key == config.adapter)
                    .unwrap_or(0);
                config.adapter.clone_from(&keys[stepped(index, keys.len(), forward)]);
                // Another adapter is not taken before the player says so.
                config.enabled = false;
            }
            RowId::PassEnabled => config.enabled = !config.enabled,
            _ => {}
        }
        frame
            .input
            .edit(|bindings, _, _| bindings.set_passthrough(config));
    }

    /// The placement guide of the layout of the Zapper shown.
    fn show_emitter_guide(&mut self, frame: &UiFrame<'_>) {
        let layout = frame.input.bindings().zapper(self.model.zapper()).ir_layout;
        self.model.begin_emitter_guide(layout);
    }

    /// A: opens, captures or does what the row is for; a value that steps goes one step on.
    fn activate(&mut self, row: &Row, frame: &mut UiFrame<'_>) -> Option<ControlsCommand> {
        match &row.id {
            RowId::Section(section) => self.enter(Page::of(*section)),
            RowId::DesktopWindow => {
                self.close();
                return Some(ControlsCommand::DesktopWindow);
            }
            RowId::Driver(_, section) => {
                // From the sections' list, so that B comes back through it.
                self.trail.clear();
                self.page = Page::Sections;
                self.selected = ControlsSection::DESCRIBED
                    .iter()
                    .position(|described| described == section)
                    .unwrap_or(0);
                self.enter(Page::of(*section));
            }
            RowId::Why => self.enter(Page::Why),
            RowId::ResetGame => frame.host.reset_game_ports(),
            RowId::PriorityReset => {
                frame
                    .input
                    .edit(|bindings, _, _| controls::signatures::reset_priority(bindings));
            }
            RowId::Priority(_) => self.step(&row.id, false, frame),
            RowId::Nes(action) => {
                self.model
                    .begin_capture(*action, frame.input.bindings(), frame.hub);
            }
            RowId::CopyFrom => self.copy_type(frame),
            RowId::ResetTab => {
                let (tab, scope, player) = (
                    self.model.tab(),
                    self.model.scope.clone(),
                    self.model.keyboard_player,
                );
                frame
                    .input
                    .edit(|bindings, _, _| controls::reset_tab(bindings, tab, &scope, player));
            }
            RowId::Detect => {
                let slot = self.model.zapper();
                let config = frame.input.bindings().zapper(slot).clone();
                if let Some(device) =
                    accessories::aiming_pad(&config, frame.input.pads(), frame.hub)
                {
                    self.model.begin_detection(slot, device);
                }
            }
            RowId::EmitterGuide => self.show_emitter_guide(frame),
            RowId::PassDriver | RowId::PassSync | RowId::PassDolphin => self.pass_row(&row.id, frame),
            RowId::Calibrate => {
                let slot = self.model.zapper();
                let device = frame
                    .input
                    .bindings()
                    .zapper(slot)
                    .calibration_key()
                    .to_owned();
                self.model.begin_calibration(slot, &device);
            }
            RowId::ForgetCalibration => {
                let slot = self.model.zapper();
                let device = frame
                    .input
                    .bindings()
                    .zapper(slot)
                    .calibration_key()
                    .to_owned();
                frame
                    .input
                    .edit(|bindings, _, _| bindings.set_gun_calibration(&device, None));
            }
            RowId::Trigger(action, index) => self.capture_trigger(*action, *index, frame),
            RowId::AddTrigger(action) => {
                let slot = self.model.zapper();
                let index = frame
                    .input
                    .bindings()
                    .zapper(slot)
                    .actions()
                    .of(*action)
                    .len();
                self.capture_trigger(*action, index, frame);
            }
            RowId::ResetTriggers => {
                let slot = self.model.zapper();
                frame.input.edit(|bindings, _, _| {
                    bindings.edit_zapper(slot, |config| config.reset_actions(config.mode.family()));
                });
            }
            RowId::AimTest => {
                let slot = self.model.zapper();
                self.model.begin_aim_test(slot);
            }
            RowId::Shortcut(id) => self.capture_shortcut(id, frame),
            RowId::Info => {}
            _ if row.steps => self.step(&row.id, true, frame),
            _ => {}
        }
        None
    }

    fn capture_trigger(&mut self, action: ZapperAction, index: usize, frame: &UiFrame<'_>) {
        let target = CaptureTarget::Trigger {
            slot: self.model.zapper(),
            action,
            index,
        };
        self.model.begin(target, frame.input.bindings(), frame.hub);
    }

    fn column(&self, frame: &UiFrame<'_>) -> Column {
        shortcuts::column_in_force(
            self.model.shortcut_column.as_ref(),
            frame.input.pads(),
            frame.hub,
            frame.input.bindings(),
        )
    }

    fn shortcut_row(
        &self,
        id: &str,
        frame: &UiFrame<'_>,
    ) -> Option<(Column, shortcut_table::ShortcutRow)> {
        let column = self.column(frame);
        let player = shortcuts::column_player(&column, frame.input.pads(), frame.hub, frame.input.bindings());
        let now = shortcuts::tables(
            frame.input.bindings(),
            &column,
            player,
            frame.host.zapper_ports(),
            crate::ui::controls::shortcuts::GameAccessories {
                microphone: frame.host.microphone_game(),
                pachinko: frame.host.expects_lever(),
                paddle: frame.host.has_paddle(),
            },
            crate::ui::controls::shortcuts::device_standard(&column, frame.hub),
        )
        .now;
        let row = now.row(id)?.clone();
        Some((column, row))
    }

    fn capture_shortcut(&mut self, id: &str, frame: &UiFrame<'_>) {
        let Some((column, row)) = self.shortcut_row(id, frame) else {
            return;
        };
        let (true, Some(action)) = (row.pad_editable, row.input) else {
            return;
        };
        let target = CaptureTarget::ShortcutPad {
            action,
            pad_type: column.pad_type,
            identity: column.identity,
        };
        self.model.begin(target, frame.input.bindings(), frame.hub);
    }

    fn set_shortcut(&self, id: &str, default: bool, frame: &mut UiFrame<'_>) {
        let Some((column, row)) = self.shortcut_row(id, frame) else {
            return;
        };
        if !row.pad_editable {
            return;
        }
        let control = if default {
            shortcuts::default_pad(&row, frame.input.bindings(), column.pad_type)
        } else {
            PhysicalControl::NONE
        };
        frame
            .input
            .edit(|bindings, _, _| shortcuts::set_pad(&row, bindings, &column, control));
    }

    fn default_shortcut(&self, id: &str, frame: &mut UiFrame<'_>) {
        self.set_shortcut(id, true, frame);
    }

    /// X: the binding of the row emptied (a trigger removed, a shortcut with no pad control).
    fn clear(&self, id: &RowId, frame: &mut UiFrame<'_>) {
        match id {
            RowId::Trigger(action, index) => {
                let (slot, action, index) = (self.model.zapper(), *action, *index);
                frame.input.edit(|bindings, _, _| {
                    bindings.edit_zapper(slot, |config| {
                        accessories::remove_trigger(config, action, index);
                    });
                });
            }
            RowId::Shortcut(id) => self.set_shortcut(id, false, frame),
            // A signature of the priority list is deleted; a pad type stays.
            RowId::Priority(index) => {
                let index = *index;
                frame.input.edit(|bindings, _, _| {
                    controls::signatures::delete_signature(bindings, index);
                });
            }
            _ => {}
        }
    }

    fn copy_type(&self, frame: &mut UiFrame<'_>) {
        let PadTab::Type(pad_type) = self.model.tab() else {
            return;
        };
        let sources = controls::copy_sources(pad_type);
        if let Some(from) = sources.get(self.copy_from % sources.len().max(1)).copied() {
            frame
                .input
                .edit(|bindings, _, _| controls::copy_type(bindings, pad_type, from));
        }
    }

    /// Left or Right on the row `id`: its value one step back or `forward`.
    #[allow(clippy::too_many_lines)] // one arm per value of the five sections
    fn step(&mut self, id: &RowId, forward: bool, frame: &mut UiFrame<'_>) {
        match id {
            RowId::Console => {
                let choices: Vec<_> = std::iter::once(None)
                    .chain(controls::CONSOLES.into_iter().map(Some))
                    .collect();
                let current = frame.host.game_ports_choice().console;
                let index = choices
                    .iter()
                    .position(|choice| *choice == current)
                    .unwrap_or(0);
                frame
                    .host
                    .set_game_console(choices[stepped(index, choices.len(), forward)]);
            }
            RowId::Port(port) => {
                let Some(plan) = frame.host.game_port_plan() else {
                    return;
                };
                let devices = controls::PORT_DEVICES;
                let index = devices
                    .iter()
                    .position(|device| *device == plan.ports[*port].value)
                    .unwrap_or(0);
                let device = devices[stepped(index, devices.len(), forward)];
                frame.host.set_game_port(*port, Some(device));
            }
            RowId::Player(player) => {
                let (selected, choices) = controls::player_choices(
                    frame.input.bindings(),
                    frame.input.pads(),
                    frame.hub,
                    *player,
                );
                let next = stepped(selected, choices.len(), forward);
                if let Some(choice) = choices.get(next) {
                    let (player, source) = (*player, choice.source.clone());
                    frame
                        .input
                        .edit(|bindings, _, _| controls::set_player(bindings, player, source));
                }
            }
            RowId::KeyboardPlays => {
                frame.input.edit(|bindings, _, _| {
                    bindings.set_keyboard_plays_player_one(!bindings.keyboard_plays_player_one());
                });
            }
            RowId::PauseOnUnplug => {
                frame.input.edit(|bindings, _, _| {
                    bindings.set_pause_on_unplug(!bindings.pause_on_unplug());
                });
            }
            RowId::PriorityTakeOver => {
                frame.input.edit(|bindings, _, _| {
                    bindings.set_priority_takes_over(!bindings.priority_takes_over());
                });
            }
            RowId::PadLights => {
                frame.input.edit(|bindings, _, _| {
                    bindings.set_pad_lights(!bindings.pad_lights());
                });
            }
            RowId::PlayerLight(player) => {
                let player = *player;
                frame.input.edit(|bindings, _, _| {
                    let next = pad_lights::next_preset(bindings.player_light(player), forward);
                    bindings.set_player_light(player, next);
                });
            }
            RowId::FreeLight => {
                frame.input.edit(|bindings, _, _| {
                    bindings.set_free_light(pad_lights::next_preset(bindings.free_light(), forward));
                });
            }
            RowId::Priority(index) => {
                // Left (and A) raises the entry, Right lowers it; the selection follows it.
                let count = frame.input.bindings().auto_entries().len();
                let (index, up) = (*index, !forward);
                let moves = if up { index > 0 } else { index + 1 < count };
                if moves {
                    frame
                        .input
                        .edit(|bindings, _, _| controls::move_priority(bindings, index, up));
                    self.selected = if up {
                        self.selected.saturating_sub(1)
                    } else {
                        self.selected + 1
                    };
                }
            }
            RowId::Tab => {
                let tabs = Self::tabs(frame);
                let index = tabs
                    .iter()
                    .position(|tab| *tab == self.model.tab())
                    .unwrap_or(0);
                self.model
                    .select_tab(tabs[stepped(index, tabs.len(), forward)]);
                self.copy_from = 0;
            }
            RowId::Scope => self.step_scope(forward, frame),
            RowId::FaceLayout => {
                let PadTab::Type(pad_type) = self.model.tab() else {
                    return;
                };
                let layout = match frame.input.bindings().face_layout(pad_type) {
                    FaceLayout::ByPosition => FaceLayout::ByLabel,
                    FaceLayout::ByLabel => FaceLayout::ByPosition,
                };
                frame
                    .input
                    .edit(|bindings, _, _| bindings.set_face_layout(pad_type, layout));
            }
            RowId::LeftStick => {
                let PadTab::Type(pad_type) = self.model.tab() else {
                    return;
                };
                frame.input.edit(|bindings, _, _| {
                    bindings.set_left_stick_dpad(pad_type, !bindings.left_stick_dpad(pad_type));
                });
            }
            RowId::CopyFrom => {
                if let PadTab::Type(pad_type) = self.model.tab() {
                    let count = controls::copy_sources(pad_type).len();
                    self.copy_from = stepped(self.copy_from % count.max(1), count, forward);
                }
            }
            RowId::Zapper => {
                let slots = ZapperSlot::ALL;
                let index = slots
                    .iter()
                    .position(|slot| *slot == self.model.zapper())
                    .unwrap_or(0);
                self.model
                    .select_zapper(slots[stepped(index, slots.len(), forward)]);
            }
            RowId::Hotkey => {
                let buttons = HotkeyButton::ALL;
                let index = buttons
                    .iter()
                    .position(|button| *button == frame.input.bindings().hotkey_button())
                    .unwrap_or(0);
                let button = buttons[stepped(index, buttons.len(), forward)];
                frame
                    .input
                    .edit(|bindings, _, _| bindings.set_hotkey_button(button));
            }
            RowId::Column => {
                let choices = shortcuts::column_choices(frame.hub, frame.input.bindings());
                let column = self.column(frame);
                let index = choices
                    .iter()
                    .position(|choice| choice.column == column)
                    .unwrap_or(0);
                if let Some(choice) = choices.get(stepped(index, choices.len(), forward)) {
                    self.model.shortcut_column = Some(choice.column.clone());
                }
            }
            RowId::PassAdapter | RowId::PassEnabled => self.step_passthrough(id, forward, frame),
            RowId::PaddleSource
            | RowId::RunnerPlugged
            | RowId::PachinkoPlugged
            | RowId::PachinkoLever
            | RowId::Tablet
            | RowId::MicShake
            | RowId::MicVoice
            | RowId::FourPlayers => Self::step_accessory(id, forward, frame),
            _ => self.step_zapper(id, forward, frame),
        }
    }

    fn step_scope(&mut self, forward: bool, frame: &UiFrame<'_>) {
        match self.model.tab() {
            PadTab::Keyboard => {
                self.model.keyboard_player =
                    stepped(self.model.keyboard_player, PLAYER_COUNT, forward);
                self.model.cancel_capture();
            }
            PadTab::Type(pad_type) => {
                let mut scopes = vec![PadScope::EveryPad];
                scopes.extend(
                    controls::pads_of_type(frame.hub, frame.input.bindings(), pad_type)
                        .into_iter()
                        .map(|(identity, _)| PadScope::Pad(identity)),
                );
                let index = scopes
                    .iter()
                    .position(|scope| *scope == self.model.scope)
                    .unwrap_or(0);
                let scope = scopes[stepped(index, scopes.len(), forward)].clone();
                self.model.select_scope(scope);
            }
        }
    }

    /// A value of the Zapper shown, one step back or `forward`.
    fn step_zapper(&self, id: &RowId, forward: bool, frame: &mut UiFrame<'_>) {
        let slot = self.model.zapper();
        let before = frame.input.bindings().zapper(slot).clone();
        let mut config = before.clone();
        match id {
            RowId::Mode => {
                let modes = aim_modes(config.mode);
                let index = modes
                    .iter()
                    .position(|mode| *mode == config.mode)
                    .unwrap_or(0);
                config.mode = modes[stepped(index, modes.len(), forward)];
            }
            RowId::AimPad => {
                let (selected, choices) =
                    accessories::pad_choices(&config, frame.input.pads(), frame.hub);
                if let Some(choice) = choices.get(stepped(selected, choices.len(), forward)) {
                    config.pad = choice.pad.clone();
                }
            }
            RowId::IrLayout => {
                let index = IR_LAYOUTS
                    .iter()
                    .position(|layout| *layout == config.ir_layout)
                    .unwrap_or(0);
                config.ir_layout = IR_LAYOUTS[stepped(index, IR_LAYOUTS.len(), forward)];
            }
            RowId::IrSensitivity => {
                config.ir_sensitivity = stepped(
                    config.ir_sensitivity,
                    zax_platform::input::wiimote::ir::SENSITIVITY.len(),
                    forward,
                );
            }
            RowId::Axis(which) => {
                let device = accessories::aiming_pad(&config, frame.input.pads(), frame.hub);
                let axes = accessories::axis_choices(device);
                let index = axes
                    .iter()
                    .position(|(index, _)| *index == config.axes[*which].index)
                    .unwrap_or(0);
                if let Some((axis, _)) = axes.get(stepped(index, axes.len(), forward)) {
                    config.axes[*which].index = *axis;
                }
            }
            RowId::Invert(which) => config.axes[*which].invert = !config.axes[*which].invert,
            RowId::DeadZone => {
                let step = if forward {
                    DEAD_ZONE_STEP
                } else {
                    -DEAD_ZONE_STEP
                };
                config.dead_zone = (config.dead_zone + step).clamp(0.0, MAX_DEAD_ZONE);
            }
            RowId::Speed => {
                let step = if forward { SPEED_STEP } else { -SPEED_STEP };
                config.speed = (config.speed + step).clamp(SPEED_RANGE.0, SPEED_RANGE.1);
            }
            RowId::RawDevice => {
                let raw = raw_devices(&config, frame);
                let (selected, choices) = accessories::raw_choices(&config, &raw);
                if let Some((id, _)) = choices.get(stepped(selected, choices.len(), forward)) {
                    config.raw_device.clone_from(id);
                }
            }
            RowId::Zone => {
                let zones = AimZone::ALL;
                let index = zones
                    .iter()
                    .position(|zone| *zone == config.zone)
                    .unwrap_or(0);
                config.zone = zones[stepped(index, zones.len(), forward)];
            }
            RowId::Sight => config.sight = !config.sight,
            RowId::IrSmoothing => config.ir_smoothing = !config.ir_smoothing,
            RowId::HyperShot => config.hyper_shot = !config.hyper_shot,
            RowId::Crosshair => {
                // The built-in cross, then the folder's pictures by name.
                let root = frame.host.paths().root.clone();
                frame.host.crosshairs.ensure(&root);
                let names: Vec<String> = std::iter::once(String::new())
                    .chain(frame.host.crosshairs.all().iter().map(|sight| sight.name.clone()))
                    .collect();
                let index = names
                    .iter()
                    .position(|name| name.eq_ignore_ascii_case(&config.crosshair))
                    .unwrap_or(0);
                config
                    .crosshair
                    .clone_from(&names[stepped(index, names.len(), forward)]);
            }
            _ => {}
        }
        if config != before {
            frame
                .input
                .edit(|bindings, _, _| bindings.set_zapper(slot, config));
        }
    }

    /// LIBRETRO-PORTABLE H1: steps the rows of the accessories that are no Zapper slot, as the
    /// desktop's tabs change them.
    fn step_accessory(id: &RowId, forward: bool, frame: &mut UiFrame<'_>) {
        use crate::input::pachinko::LeverSource;
        use crate::input::paddle::KnobSource;
        let bindings = frame.input.bindings();
        match id {
            RowId::PaddleSource => {
                let mut paddle = bindings.paddle().clone();
                let index = KnobSource::ALL
                    .iter()
                    .position(|source| *source == paddle.source)
                    .unwrap_or(0);
                paddle.source = KnobSource::ALL[stepped(index, KnobSource::ALL.len(), forward)];
                frame.input.edit(|bindings, _, _| bindings.set_paddle(paddle));
            }
            RowId::RunnerPlugged => {
                let plugged = !bindings.konami_hyper_shot();
                frame
                    .input
                    .edit(|bindings, _, _| bindings.set_konami_hyper_shot(plugged));
            }
            RowId::PachinkoPlugged | RowId::PachinkoLever => {
                let mut pachinko = bindings.pachinko();
                if *id == RowId::PachinkoPlugged {
                    pachinko.off = !pachinko.off;
                } else {
                    let index = LeverSource::ALL
                        .iter()
                        .position(|source| *source == pachinko.lever)
                        .unwrap_or(0);
                    pachinko.lever =
                        LeverSource::ALL[stepped(index, LeverSource::ALL.len(), forward)];
                }
                frame.input.edit(|bindings, _, _| bindings.set_pachinko(pachinko));
            }
            RowId::Tablet => {
                let plugged = !bindings.tablet();
                frame.input.edit(|bindings, _, _| bindings.set_tablet(plugged));
            }
            RowId::MicShake | RowId::MicVoice => {
                let mut microphone = *bindings.microphone();
                if *id == RowId::MicShake {
                    microphone.shake = !microphone.shake;
                } else {
                    microphone.voice = !microphone.voice;
                }
                frame
                    .input
                    .edit(|bindings, _, _| bindings.set_microphone(microphone));
            }
            RowId::FourPlayers => {
                use crate::emulation::game_ports::FourPlayers;
                let wish = bindings.four_players();
                let index = FourPlayers::ALL
                    .iter()
                    .position(|choice| *choice == wish)
                    .unwrap_or(0);
                let wish = FourPlayers::ALL[stepped(index, FourPlayers::ALL.len(), forward)];
                frame
                    .input
                    .edit(|bindings, _, _| bindings.set_four_players(wish));
            }
            _ => {}
        }
    }

    // ------------------------------------------------------------------ what is shown

    /// The tabs of the pad buttons: the pad types, and the keyboard where there is one.
    fn tabs(frame: &UiFrame<'_>) -> Vec<PadTab> {
        PadTab::ALL
            .into_iter()
            .filter(|tab| *tab != PadTab::Keyboard || frame.keyboard.is_some())
            .collect()
    }

    /// The screen for this frame: the list, its selection, the note and the hints, or the
    /// capture's message.
    pub fn view(&mut self, frame: &mut UiFrame<'_>) -> View {
        self.refresh_adapters(frame);
        let entries = self.entries(frame);
        let rows = entries
            .iter()
            .filter(|entry| matches!(entry, Entry::Row(_)))
            .count();
        self.selected = self.selected.min(rows.saturating_sub(1));
        // The rank of the selected row among the lines, its titles counted.
        let selected = entries
            .iter()
            .enumerate()
            .filter(|(_, entry)| matches!(entry, Entry::Row(_)))
            .nth(self.selected)
            .map_or(0, |(index, _)| index);
        let row = match entries.get(selected) {
            Some(Entry::Row(row)) => Some(row.clone()),
            _ => None,
        };
        let message = self.message(frame);
        let hints = self.hints(row.as_ref(), frame);
        let section = self.page.section();
        let (title, scope) = match self.page {
            Page::Sections => (text("controls.title"), String::new()),
            Page::Why => (text("controls.why"), String::new()),
            _ => (section.title(), section.scope()),
        };
        View {
            title: if message.is_some() {
                text("controls.capture.title")
            } else {
                title
            },
            scope,
            entries,
            selected,
            note: row.map_or_else(String::new, |row| row.note),
            hints,
            message,
        }
    }

    /// What the capture says, while it is up.
    fn message(&self, frame: &UiFrame<'_>) -> Option<Vec<(String, Tone)>> {
        let dialog = self.model.capture()?;
        let hotkey = shortcut_table::hotkey_label(frame.input.bindings().hotkey_button());
        let mut lines = vec![(dialog.target.name(), Tone::Heading)];
        match dialog.state() {
            DialogState::Listening => {
                lines.push((
                    text_with(
                        "controls.handheld.capture.press",
                        &[&dialog.seconds_left().to_string()],
                    ),
                    Tone::Plain,
                ));
                lines.push((
                    text_with("controls.capture.listens", &[&listened(dialog.sources())]),
                    Tone::Dim,
                ));
                if dialog.takes_combinations() && dialog.sources().hotkey.is_some() {
                    lines.push((
                        text_with("controls.capture.combination", &[&hotkey]),
                        Tone::Plain,
                    ));
                } else if dialog.hotkey_pressed() {
                    lines.push((
                        text_with("controls.capture.hotkey_refused", &[&hotkey]),
                        Tone::Accent,
                    ));
                }
            }
            DialogState::Conflict { captured, found } => {
                let (tag, control) = capture::captured_text(frame.input.bindings(), captured);
                lines.push((
                    format!("{} [{tag}] {control}", text("controls.capture.received")),
                    Tone::Plain,
                ));
                let others: Vec<&str> =
                    found.iter().map(|conflict| conflict.who.as_str()).collect();
                lines.push((
                    text_with("controls.capture.used", &[&others.join(", ")]),
                    Tone::Accent,
                ));
            }
        }
        Some(lines)
    }

    /// The buttons and what they do, as things stand.
    fn hints(&self, row: Option<&Row>, frame: &UiFrame<'_>) -> Vec<(&'static str, String)> {
        let back = ("B", text(keys::HANDHELD_HINT_BACK));
        let cancel = text(keys::HANDHELD_HINT_CANCEL);
        if self.model.fullscreen() {
            return vec![("Menu", back.1)];
        }
        if let Some(dialog) = self.model.capture() {
            return match dialog.state() {
                DialogState::Listening if self.menu_cancels(frame) => vec![("Menu", cancel)],
                DialogState::Listening => Vec::new(),
                DialogState::Conflict { .. } => vec![
                    ("A", text("controls.capture.keep")),
                    ("X", text("controls.capture.retry")),
                    ("B", cancel),
                ],
            };
        }
        if self.model.detection(self.model.zapper()).is_some() {
            return vec![("B", cancel)];
        }
        let Some(row) = row.filter(|row| row.enabled) else {
            return vec![back];
        };
        let open = ("A", text("controls.handheld.hint.open"));
        let choose = ("A", text(keys::HANDHELD_HINT_CHOOSE));
        let rebind = ("A", text(keys::HANDHELD_HINT_REBIND));
        let change = ("</>", text(keys::HANDHELD_HINT_CHANGE));
        let none = ("X", text("controls.remove"));
        let mut hints = match &row.id {
            RowId::Section(_) | RowId::DesktopWindow | RowId::Driver(..) | RowId::Why => {
                vec![open]
            }
            RowId::Info => Vec::new(),
            RowId::Nes(_) | RowId::AddTrigger(_) => vec![rebind],
            RowId::Trigger(..) => vec![rebind, none],
            RowId::Shortcut(_) => vec![rebind, none, ("Y", text("controls.default"))],
            RowId::Priority(index) => {
                let mut hints = vec![("</>", text("controls.handheld.hint.order"))];
                let signature = frame
                    .input
                    .bindings()
                    .auto_entries()
                    .get(*index)
                    .is_some_and(|entry| entry.signature().is_some());
                if signature {
                    hints.push(("X", text("controls.signature.delete")));
                }
                hints
            }
            RowId::CopyFrom => vec![("A", text("controls.handheld.hint.copy")), change],
            _ if row.steps => vec![change],
            _ => vec![choose],
        };
        hints.push(back);
        hints
    }

    /// The lines of the list shown.
    pub fn entries(&mut self, frame: &mut UiFrame<'_>) -> Vec<Entry> {
        match self.page {
            Page::Sections => self.section_entries(frame),
            Page::Game => game_entries(frame),
            Page::Why => why_entries(frame),
            Page::Players => {
                let mut entries = player_entries(frame);
                let adapters = self.model.adapters.as_deref().unwrap_or_default();
                passthrough_entries(frame, adapters, &mut entries);
                entries
            }
            Page::Pads => self.pad_entries(frame),
            Page::Accessories => self.zapper_entries(frame),
            Page::Shortcuts => self.shortcut_entries(frame),
        }
    }

    fn section_entries(&self, frame: &UiFrame<'_>) -> Vec<Entry> {
        let mut entries: Vec<Entry> = ControlsSection::DESCRIBED
            .into_iter()
            .map(|section| {
                let value = match section {
                    ControlsSection::Game => frame
                        .host
                        .current_game_title()
                        .map_or_else(|| text("controls.role.none"), str::to_owned),
                    _ => String::new(),
                };
                Entry::Row(
                    Row::new(RowId::Section(section), section.title())
                        .value(value)
                        .note(format!("{} ({})", section.summary(), section.scope())),
                )
            })
            .collect();
        if self.desktop {
            entries.push(Entry::Row(
                Row::new(RowId::DesktopWindow, text("controls.handheld.window"))
                    .note(text("controls.handheld.window.help")),
            ));
        }
        entries
    }

    fn pad_entries(&mut self, frame: &UiFrame<'_>) -> Vec<Entry> {
        // Before any choice: the type of the pad that plays, which is the one in hand.
        if self.model.pad_tab.is_none() {
            let pad_type = (0..PLAYER_COUNT)
                .find_map(|player| frame.input.pads().device(frame.hub, player))
                .map(|device| controls::kept_type(frame.input.bindings(), device));
            if let Some(pad_type) = pad_type {
                self.model.select_tab(PadTab::Type(pad_type));
            }
        }
        self.model.follow_pads(frame.hub, frame.input.bindings());
        let model = &self.model;
        let bindings = frame.input.bindings();
        let tab = model.tab();
        let mut entries = vec![Entry::Row(
            Row::new(RowId::Tab, text("controls.handheld.pad_type"))
                .choice(tab.title())
                .note(ControlsSection::Pads.summary()),
        )];
        match tab {
            PadTab::Keyboard => entries.push(Entry::Row(
                Row::new(RowId::Scope, text("controls.pads.keyboard_set"))
                    .choice(player_name(model.keyboard_player)),
            )),
            PadTab::Type(pad_type) => {
                let pads = controls::pads_of_type(frame.hub, frame.input.bindings(), pad_type);
                let scope = match &model.scope {
                    PadScope::EveryPad => text("controls.pads.every"),
                    PadScope::Pad(identity) => {
                        let name = pads
                            .iter()
                            .find(|(candidate, _)| candidate.eq_ignore_ascii_case(identity))
                            .map_or(identity.as_str(), |(_, name)| name.as_str());
                        text_with("controls.pads.this_pad", &[name])
                    }
                };
                entries.push(Entry::Row(
                    Row::new(RowId::Scope, text("controls.pads.settings_for"))
                        .choice(scope)
                        .note(if pads.is_empty() {
                            text("controls.pads.none_connected")
                        } else {
                            text("controls.handheld.scope.help")
                        }),
                ));
                // The face layout and the left stick belong to the type.
                let of_type = model.scope == PadScope::EveryPad && pad_type.is_standard();
                let belongs = if of_type {
                    String::new()
                } else {
                    text("controls.handheld.type_only")
                };
                entries.push(Entry::Row(
                    Row::new(RowId::FaceLayout, text("controls.pads.layout"))
                        .choice(controls::face_layout_name(bindings.face_layout(pad_type)))
                        .enabled(of_type)
                        .note(belongs.clone()),
                ));
                entries.push(Entry::Row(
                    Row::new(RowId::LeftStick, text("controls.pads.left_stick"))
                        .choice(on_off(bindings.left_stick_dpad(pad_type)))
                        .enabled(of_type)
                        .note(belongs),
                ));
            }
        }
        entries.push(Entry::Group(text("controls.pads.button")));
        let can_capture = model.capture_device(frame.hub, frame.input.bindings()).is_some();
        for row in controls::nes_rows(bindings, tab, &model.scope, model.keyboard_player) {
            entries.push(Entry::Row(
                Row::new(RowId::Nes(row.action), row.name)
                    .value(row.label)
                    .badge(row.exception.then(|| text("controls.pads.exception")))
                    .enabled(can_capture)
                    .note(if can_capture {
                        text("controls.pads.note")
                    } else {
                        text("controls.pads.none_connected")
                    }),
            ));
        }
        if let (PadTab::Type(pad_type), PadScope::EveryPad) = (tab, &model.scope) {
            let sources = controls::copy_sources(pad_type);
            if let Some(from) = sources.get(self.copy_from % sources.len().max(1)) {
                entries.push(Entry::Row(
                    Row::new(RowId::CopyFrom, text("controls.pads.copy"))
                        .choice(controls::pad_type_name(*from))
                        .note(text("controls.handheld.copy.help")),
                ));
            }
        }
        let reset = match (&tab, &model.scope) {
            (PadTab::Type(_), PadScope::Pad(_)) => "controls.pads.clear_exceptions",
            _ => "controls.pads.reset",
        };
        entries.push(Entry::Row(Row::new(RowId::ResetTab, text(reset))));
        entries
    }

    #[allow(clippy::too_many_lines)] // one Zapper, top to bottom, only what its mode uses
    fn zapper_entries(&self, frame: &mut UiFrame<'_>) -> Vec<Entry> {
        let slot = self.model.zapper();
        let config = frame.input.bindings().zapper(slot).clone();
        let raw = raw_devices(&config, frame);
        let bindings = frame.input.bindings();
        let mut entries = vec![
            Entry::Row(
                Row::new(RowId::Zapper, text("controls.device.zapper"))
                    .choice(zapper_name(slot))
                    .note(text("controls.zapper.intro")),
            ),
            Entry::Row(
                Row::new(RowId::Mode, text("controls.zapper.mode"))
                    .choice(accessories::mode_name(config.mode))
                    .note(accessories::mode_help(config.mode)),
            ),
        ];
        match config.mode {
            AimMode::System => {}
            AimMode::Raw => {
                let (selected, choices) = accessories::raw_choices(&config, &raw);
                let shown = choices
                    .get(selected)
                    .map_or_else(String::new, |(_, name)| name.clone());
                entries.push(Entry::Row(
                    Row::new(RowId::RawDevice, text("controls.zapper.raw.device"))
                        .choice(shown)
                        .note(if raw.is_empty() {
                            text("controls.zapper.raw.none")
                        } else {
                            text("controls.zapper.gun_note")
                        }),
                ));
                let precise = !config.raw_device.is_empty();
                let calibrated = bindings.gun_calibration(&config.raw_device).is_some();
                entries.push(Entry::Row(
                    Row::new(RowId::Calibrate, text("controls.zapper.calibrate"))
                        .value(match (precise, calibrated) {
                            (false, _) => String::new(),
                            (true, true) => text("controls.zapper.calibrated"),
                            (true, false) => text("controls.zapper.not_calibrated"),
                        })
                        .accent(calibrated)
                        .enabled(precise)
                        .note(if precise {
                            text("controls.zapper.gun_note")
                        } else {
                            text("controls.zapper.calibrate.choose")
                        }),
                ));
                if precise && calibrated {
                    entries.push(Entry::Row(Row::new(
                        RowId::ForgetCalibration,
                        text("controls.handheld.calibration.forget"),
                    )));
                }
            }
            AimMode::WiiRemote => remote_entries(&config, bindings, frame, &mut entries),
            AimMode::StickAbsolute | AimMode::StickRelative => {
                let (selected, choices) =
                    accessories::pad_choices(&config, frame.input.pads(), frame.hub);
                let shown = choices
                    .get(selected)
                    .map_or_else(String::new, |choice| choice.label.clone());
                let device = accessories::aiming_pad(&config, frame.input.pads(), frame.hub);
                entries.push(Entry::Row(
                    Row::new(RowId::AimPad, text("controls.zapper.pad"))
                        .choice(shown)
                        .note(if device.is_none() {
                            text("controls.zapper.pad.missing")
                        } else {
                            String::new()
                        }),
                ));
                let standard = device.is_none_or(GamepadDevice::is_standard);
                for (which, label) in [
                    "controls.zapper.axis.horizontal",
                    "controls.zapper.axis.vertical",
                ]
                .into_iter()
                .enumerate()
                {
                    entries.push(Entry::Row(
                        Row::new(RowId::Axis(which), text(label))
                            .choice(accessories::axis_name(config.axes[which].index, standard)),
                    ));
                    entries.push(Entry::Row(
                        Row::new(
                            RowId::Invert(which),
                            format!(
                                "{} \u{b7} {}",
                                text(label),
                                text("controls.zapper.axis.invert")
                            ),
                        )
                        .choice(on_off(config.axes[which].invert)),
                    ));
                }
                // The detection, and the stick as it reads now in its place meanwhile.
                let view = accessories::stick_view(&config, device);
                let detection = self.model.detection(slot);
                entries.push(Entry::Row(
                    Row::new(RowId::Detect, text("controls.handheld.detect"))
                        .value(detection.map_or_else(
                            || format!("X {:+.2}  Y {:+.2}", view.position[0], view.position[1]),
                            accessories::detection_text,
                        ))
                        .accent(detection.is_some() || view.aim != [0.0, 0.0])
                        .enabled(device.is_some())
                        .note(if device.is_some() {
                            text("controls.handheld.detect.help")
                        } else {
                            text("controls.zapper.pad.missing")
                        }),
                ));
                entries.push(Entry::Row(
                    Row::new(RowId::DeadZone, text("controls.zapper.dead_zone"))
                        .choice(format!("{:.0} %", config.dead_zone * 100.0)),
                ));
                if config.mode == AimMode::StickRelative {
                    entries.push(Entry::Row(
                        Row::new(RowId::Speed, text("controls.zapper.speed"))
                            .choice(format!("{:.1}", config.speed)),
                    ));
                }
            }
        }
        if accessories::has_zone(config.mode) {
            let mut help = accessories::zone_help(config.zone);
            if config.mode == AimMode::Raw {
                help = format!("{help} {}", text("controls.zapper.zone.gun"));
            }
            entries.push(Entry::Row(
                Row::new(RowId::Zone, text("controls.zapper.zone"))
                    .choice(accessories::zone_name(config.zone))
                    .note(help),
            ));
            entries.push(Entry::Row(
                Row::new(RowId::Sight, text("controls.zapper.sight")).choice(on_off(config.sight)),
            ));
        }
        // LIBRETRO-PORTABLE H1: what the desktop's tab of each slot adds.
        if matches!(slot, ZapperSlot::Main | ZapperSlot::Second) {
            entries.push(Entry::Row(
                Row::new(RowId::Crosshair, text("controls.zapper.crosshair"))
                    .choice(if config.crosshair.is_empty() {
                        text("controls.zapper.crosshair.default")
                    } else {
                        config.crosshair.clone()
                    })
                    .note(text_with(
                        "controls.zapper.crosshair.help",
                        &[&crate::ui::crosshairs::folder(&frame.host.paths().root)
                            .display()
                            .to_string()],
                    )),
            ));
        }
        if slot == ZapperSlot::Main {
            entries.push(Entry::Row(
                Row::new(RowId::HyperShot, text("controls.zapper.hyper_shot"))
                    .choice(on_off(config.hyper_shot))
                    .note(text("controls.zapper.hyper_shot.help")),
            ));
        }
        if slot == ZapperSlot::Paddle {
            let source = bindings.paddle().source;
            entries.push(Entry::Row(
                Row::new(RowId::PaddleSource, text("controls.paddle.source"))
                    .choice(text(&format!("controls.paddle.source.{}", source.key())))
                    .note(text(&format!("controls.paddle.source.{}.help", source.key()))),
            ));
        }
        if slot == ZapperSlot::KonamiHyperShot {
            entries.push(Entry::Row(
                Row::new(RowId::RunnerPlugged, text("controls.runner.plugged"))
                    .choice(on_off(bindings.konami_hyper_shot()))
                    .note(text("controls.runner.intro")),
            ));
        }
        entries.push(Entry::Group(text("controls.zapper.triggers")));
        let context = TagContext {
            pads: frame.input.pads(),
            hub: frame.hub,
            raw: &raw,
        };
        for action in accessories::action_rows(&config, &context) {
            for (index, cell) in action.cells.iter().enumerate() {
                entries.push(Entry::Row(
                    Row::new(
                        RowId::Trigger(action.action, index),
                        format!("{} {}", action.name, index + 1),
                    )
                    .value(format!("[{}] {}", cell.tag, cell.control)),
                ));
            }
            if action.can_add {
                entries.push(Entry::Row(
                    Row::new(
                        RowId::AddTrigger(action.action),
                        text_with("controls.handheld.add_trigger", &[&action.name]),
                    )
                    .value(if action.cells.is_empty() {
                        text("controls.zapper.no_trigger")
                    } else {
                        String::new()
                    })
                    .note(text("controls.handheld.trigger.help")),
                ));
            }
        }
        if config.has_chosen_actions(accessories::family(&config)) {
            entries.push(Entry::Row(Row::new(
                RowId::ResetTriggers,
                text("controls.zapper.actions.reset"),
            )));
        }
        entries.push(Entry::Row(
            Row::new(RowId::AimTest, text("controls.zapper.test"))
                .note(text("controls.handheld.test.help")),
        ));
        entries.push(Entry::Row(
            Row::info(text("controls.zapper.feedback"), String::new()).enabled(false),
        ));
        // LIBRETRO-PORTABLE H1: the accessories that are no slot of their own, as the desktop's
        // tabs set them.
        entries.push(Entry::Group(text("controls.handheld.other_accessories")));
        let pachinko = bindings.pachinko();
        let microphone = *bindings.microphone();
        let four = bindings.four_players();
        entries.extend(
            [
                Row::new(
                    RowId::PachinkoPlugged,
                    format!("{} \u{b7} {}", text("controls.pachinko"), text("controls.pachinko.plugged")),
                )
                .choice(on_off(!pachinko.off))
                .note(text("controls.pachinko.intro")),
                Row::new(
                    RowId::PachinkoLever,
                    format!("{} \u{b7} {}", text("controls.pachinko"), text("controls.pachinko.lever")),
                )
                .choice(text(&format!("controls.pachinko.lever.{}", pachinko.lever.key())))
                .enabled(!pachinko.off),
                Row::new(
                    RowId::Tablet,
                    format!("{} \u{b7} {}", text("controls.tablet"), text("controls.tablet.plugged")),
                )
                .choice(on_off(bindings.tablet()))
                .note(text("controls.tablet.intro")),
                Row::new(RowId::MicShake, text("controls.microphone.shake"))
                    .choice(on_off(microphone.shake))
                    .note(text("controls.microphone.intro")),
                Row::new(RowId::MicVoice, text("controls.microphone.voice"))
                    .choice(on_off(microphone.voice)),
                Row::new(RowId::FourPlayers, text("controls.four_players"))
                    .choice(text(&format!("controls.four_players.{}", four.key())))
                    .note(text("controls.four_players.help")),
            ]
            .into_iter()
            .map(Entry::Row),
        );
        entries
    }

    fn shortcut_entries(&self, frame: &UiFrame<'_>) -> Vec<Entry> {
        let bindings = frame.input.bindings();
        let column = self.column(frame);
        let player = shortcuts::column_player(&column, frame.input.pads(), frame.hub, frame.input.bindings());
        let tables = shortcuts::tables(
            bindings,
            &column,
            player,
            frame.host.zapper_ports(),
            crate::ui::controls::shortcuts::GameAccessories {
                microphone: frame.host.microphone_game(),
                pachinko: frame.host.expects_lever(),
                paddle: frame.host.has_paddle(),
            },
            crate::ui::controls::shortcuts::device_standard(&column, frame.hub),
        );
        let now = &tables.now;
        let can_capture = column.identity.is_some()
            || !controls::pads_of_type(frame.hub, frame.input.bindings(), column.pad_type).is_empty();
        let shown = shortcuts::column_choices(frame.hub, frame.input.bindings())
            .into_iter()
            .find(|choice| choice.column == column)
            .map_or_else(String::new, |choice| choice.label);
        let mut entries = vec![
            Entry::Row(
                Row::new(RowId::Hotkey, text("controls.shortcuts.hotkey"))
                    .choice(shortcut_table::hotkey_label(bindings.hotkey_button()))
                    .note(format!(
                        "{} {}",
                        text("controls.shortcuts.rule"),
                        shortcuts::menu_rule_text(now.menu_rule)
                    )),
            ),
            Entry::Row(
                Row::new(RowId::Column, text("controls.shortcuts.column"))
                    .choice(shown)
                    .note(if can_capture {
                        text("controls.handheld.column.help")
                    } else {
                        text("controls.pads.none_connected")
                    }),
            ),
        ];
        for (group, lines) in shortcuts::lines(&tables, "") {
            entries.push(Entry::Group(group.title()));
            for line in lines {
                let row = &line.row;
                let pad: Vec<String> = row
                    .pad
                    .iter()
                    .map(|binding| {
                        if binding.fixed {
                            format!(
                                "{} {}",
                                binding.text(now.hotkey),
                                text("controls.shortcuts.fixed")
                            )
                        } else {
                            binding.text(now.hotkey)
                        }
                    })
                    .collect();
                let name = if row.activation == shortcut_table::Activation::Hold {
                    format!("{} {}", row.name, text("controls.shortcuts.held"))
                } else {
                    row.name.clone()
                };
                // Under the list: the badge in full, then the keys where there is a keyboard.
                let mut note: Vec<String> = line.badge.iter().cloned().collect();
                if frame.keyboard.is_some() && !row.keyboard.is_empty() {
                    let keys: Vec<&str> = row
                        .keyboard
                        .iter()
                        .map(|binding| binding.text.as_str())
                        .collect();
                    note.push(text_with(
                        "controls.handheld.keyboard",
                        &[&keys.join(" / ")],
                    ));
                }
                let editable = row.pad_editable && row.input.is_some();
                if !editable {
                    note.push(text("controls.handheld.fixed.help"));
                } else if !can_capture {
                    note.push(text("controls.pads.none_connected"));
                }
                entries.push(Entry::Row(
                    Row::new(RowId::Shortcut(row.id.clone()), name)
                        .value(if pad.is_empty() {
                            text("controls.role.none")
                        } else {
                            pad.join(" / ")
                        })
                        .badge(line.badge.as_ref().map(|_| text("controls.handheld.moved")))
                        .accent(row.moved())
                        .enabled(editable && can_capture)
                        .note(note.join(" ")),
                ));
            }
        }
        entries
    }
}

/// The aim modes a Zapper can be put on here: the `RawInput` one only where the system reads
/// such devices (Windows), or when the Zapper is already on it.
/// The rows of a Wii Remote that aims: its pad, the emitters, the camera, the calibration.
fn remote_entries(
    config: &ZapperConfig,
    bindings: &InputBindings,
    frame: &UiFrame<'_>,
    entries: &mut Vec<Entry>,
) {
    let (selected, choices) = accessories::pad_choices(config, frame.input.pads(), frame.hub);
    let shown = choices
        .get(selected)
        .map_or_else(String::new, |choice| choice.label.clone());
    let spots = accessories::ir_spots(config, frame.input.pads(), frame.hub);
    entries.push(Entry::Row(
        Row::new(RowId::AimPad, text("controls.zapper.pad"))
            .choice(shown)
            .note(spots.map_or_else(
                || text("controls.zapper.ir.none"),
                |spots| {
                    let seen = spots.iter().flatten().count();
                    text_with("controls.zapper.ir.seen", &[&seen.to_string()])
                },
            )),
    ));
    entries.push(Entry::Row(
        Row::new(RowId::IrLayout, text("controls.zapper.ir.layout"))
            .choice(accessories::ir_layout_name(config.ir_layout))
            .note(accessories::ir_layout_help(config.ir_layout)),
    ));
    entries.push(Entry::Row(
        Row::new(RowId::EmitterGuide, text("controls.zapper.ir.guide"))
            .note(accessories::emitter_guide_text(config.ir_layout)),
    ));
    entries.push(Entry::Row(
        Row::new(RowId::IrSensitivity, text("controls.zapper.ir.sensitivity"))
            .choice(accessories::ir_sensitivity_name(config.ir_sensitivity)),
    ));
    entries.push(Entry::Row(
        Row::new(RowId::IrSmoothing, text("controls.zapper.ir.smoothing"))
            .choice(on_off(config.ir_smoothing)),
    ));
    let calibrated = bindings.gun_calibration(config.calibration_key()).is_some();
    entries.push(Entry::Row(
        Row::new(RowId::Calibrate, text("controls.zapper.calibrate"))
            .value(text(if calibrated {
                "controls.zapper.calibrated"
            } else {
                "controls.zapper.not_calibrated"
            }))
            .accent(calibrated)
            .note(text("controls.zapper.ir.calibrate.note")),
    ));
    if calibrated {
        entries.push(Entry::Row(Row::new(
            RowId::ForgetCalibration,
            text("controls.handheld.calibration.forget"),
        )));
    }
}

fn aim_modes(current: AimMode) -> Vec<AimMode> {
    AimMode::ALL
        .into_iter()
        .filter(|mode| *mode != AimMode::Raw || cfg!(windows) || current == AimMode::Raw)
        .collect()
}

/// The `RawInput` devices, when `config` reads some.
fn raw_devices(config: &ZapperConfig, frame: &mut UiFrame<'_>) -> Vec<RawMouseInfo> {
    if uses_raw_devices(config) {
        frame.host.zapper_aimer.raw_mice().devices()
    } else {
        Vec::new()
    }
}

/// The section of the game in play, as the window reads it.
fn game_view(frame: &mut UiFrame<'_>) -> Option<GameView> {
    let plan = frame.host.game_port_plan()?;
    let choice = frame.host.game_ports_choice();
    let pads = [0, 1].map(|player| frame.input.assigned_pad(player).map(str::to_owned));
    let aims = port_notices::zapper_aims(
        plan.zappers(),
        frame.input.bindings(),
        &mut frame.host.zapper_aimer,
        frame.hub,
        [pads[0].as_deref(), pads[1].as_deref()],
    );
    let drivers = [0, 1].map(|port| {
        controls::port_driver(
            port,
            plan.ports[port].value,
            frame.input.bindings(),
            frame.input.pads(),
            frame.hub,
            aims[port].as_ref(),
        )
    });
    Some(controls::game_view(&plan, choice, drivers))
}

fn game_entries(frame: &mut UiFrame<'_>) -> Vec<Entry> {
    let Some(view) = game_view(frame) else {
        return vec![Entry::Row(
            Row::info(text("controls.section.game"), text("controls.role.none"))
                .enabled(false)
                .note(text("controls.game.none")),
        )];
    };
    let console = view.console_choice.map_or_else(
        || {
            text_with(
                "controls.console.auto",
                &[&controls::console_name(view.console)],
            )
        },
        controls::console_name,
    );
    let mut entries = vec![Entry::Row(
        Row::new(RowId::Console, text("controls.game.console"))
            .choice(console)
            .note(
                frame
                    .host
                    .current_game_title()
                    .unwrap_or_default()
                    .to_owned(),
            ),
    )];
    for card in &view.cards {
        entries.push(Entry::Row(
            Row::new(RowId::Port(card.port), port_name(card.port))
                .choice(controls::device_name(card.device))
                .badge(card.automatic.then(|| text("controls.auto_badge")))
                .note(card.source_line.clone()),
        ));
        let driver = Row::new(
            if card.device == PortDevice::Nothing {
                RowId::Info
            } else {
                RowId::Driver(card.port, card.link)
            },
            text_with("controls.handheld.driver", &[&(card.port + 1).to_string()]),
        )
        .value(card.driver.clone());
        entries.push(Entry::Row(if card.device == PortDevice::Nothing {
            driver
        } else {
            driver.note(text_with(
                "controls.handheld.driver.help",
                &[&card.link.title()],
            ))
        }));
    }
    // The Four Score: not in this lot, and never with a Zapper.
    entries.push(Entry::Row(
        Row::info(text("controls.four_score"), on_off(false))
            .enabled(false)
            .note(view.four_score_reason.clone()),
    ));
    entries.push(Entry::Row(
        Row::new(RowId::Why, text("controls.why")).note(text("controls.handheld.why.help")),
    ));
    entries.push(Entry::Row(
        Row::new(RowId::ResetGame, text("controls.game.reset"))
            .enabled(view.has_choice)
            .note(if view.has_choice {
                String::new()
            } else {
                text("controls.handheld.reset.nothing")
            }),
    ));
    entries
}

/// "Why this choice" as a list: each of the five sources, strongest first, and what it says of
/// each port, the retained one marked.
fn why_entries(frame: &mut UiFrame<'_>) -> Vec<Entry> {
    let Some(view) = game_view(frame) else {
        return vec![Entry::Row(
            Row::info(text("controls.why"), text("controls.role.none"))
                .enabled(false)
                .note(text("controls.game.none")),
        )];
    };
    let mut entries = Vec::new();
    for source in &view.sources {
        entries.push(Entry::Group(source.name.clone()));
        for port in 0..2 {
            let (value, retained) = match source.ports[port] {
                Some(device) if source.retained[port] => (
                    format!(
                        "{} ({})",
                        controls::device_name(device),
                        text("controls.why.retained")
                    ),
                    true,
                ),
                Some(device) => (controls::device_name(device), false),
                None => (text("controls.why.nothing"), false),
            };
            entries.push(Entry::Row(
                Row::info(port_name(port), value)
                    .accent(retained)
                    .note(source.note.clone().unwrap_or_default()),
            ));
        }
    }
    entries
}

/// The pad lights: on or off, then the colour of each player and of a pad without a player.
fn light_entries(bindings: &InputBindings, entries: &mut Vec<Entry>) {
    entries.push(Entry::Row(
        Row::new(RowId::PadLights, text("controls.lights"))
            .choice(on_off(bindings.pad_lights()))
            .note(text("controls.lights.help")),
    ));
    if !bindings.pad_lights() {
        return;
    }
    let name = |color: [u8; 3]| pad_lights::preset_name(color).map_or_else(|| pad_lights::to_hex(color), text);
    for player in 0..PLAYER_COUNT {
        entries.push(Entry::Row(
            Row::new(
                RowId::PlayerLight(player),
                text_with("controls.lights.player", &[&(player + 1).to_string()]),
            )
            .choice(name(bindings.player_light(player))),
        ));
    }
    entries.push(Entry::Row(
        Row::new(RowId::FreeLight, text("controls.lights.free"))
            .choice(name(bindings.free_light())),
    ));
}

/// The priority list, its take-over and its reset.
fn priority_entries(bindings: &InputBindings, entries: &mut Vec<Entry>) {
    entries.push(Entry::Group(text("controls.priority")));
    let outside: Vec<String> = controls::outside_priority(bindings)
        .into_iter()
        .map(controls::pad_type_name)
        .collect();
    let mut help = text("controls.priority.help");
    if !outside.is_empty() {
        help = format!(
            "{help} {}",
            text_with("controls.priority.outside", &[&outside.join(", ")])
        );
    }
    let rows = controls::signatures::priority_rows(bindings);
    let signatures = rows.iter().filter(|row| row.signature).count();
    for (index, row) in rows.into_iter().enumerate() {
        // A signature says what it asks, and an entry never reached says who catches it.
        let mut note = help.clone();
        if row.signature {
            note = format!("{}. {note}", row.detail);
        }
        if let Some(warning) = &row.warning {
            note = format!("{warning}. {note}");
        }
        entries.push(Entry::Row(
            Row::new(
                RowId::Priority(index),
                format!("{}. {}", index + 1, row.label),
            )
            .badge(
                row.warning
                    .is_some()
                    .then(|| text("controls.priority.never.badge")),
            )
            .note(note),
        ));
    }
    // Signatures are made in the desktop window: the screen says so.
    entries.push(Entry::Row(
        Row::info(
            text("controls.signature.handheld.label"),
            text_with(
                "controls.signature.handheld.count",
                &[&signatures.to_string()],
            ),
        )
        .note(text("controls.signature.handheld")),
    ));
    entries.push(Entry::Row(
        Row::new(RowId::PriorityTakeOver, text("controls.priority.take_over"))
            .choice(on_off(bindings.priority_takes_over()))
            .note(text("controls.priority.take_over.help")),
    ));
    if controls::signatures::can_reset_priority(bindings) {
        entries.push(Entry::Row(Row::new(
            RowId::PriorityReset,
            text("controls.priority.reset"),
        )));
    }
}

/// The Wii Remotes' Bluetooth adapter (lot WIIMOTE, W4): the adapter chosen and its driver,
/// whether it is used, the SYNC button, the file shared with Dolphin, the remotes paired.
fn passthrough_entries(frame: &UiFrame<'_>, adapters: &[AdapterInfo], entries: &mut Vec<Entry>) {
    let config = frame.input.bindings().passthrough();
    let runner = &frame.input.passthrough;
    let chosen = adapters
        .iter()
        .find(|adapter| adapter.key() == config.adapter);
    entries.push(Entry::Group(text("controls.passthrough.title")));
    let shown = chosen.map_or_else(
        || {
            if config.adapter.is_empty() {
                text("controls.passthrough.adapter.none")
            } else {
                text_with("controls.passthrough.adapter.absent", &[&config.adapter])
            }
        },
        |adapter| format!("{} ({})", adapter.name, adapter.key()),
    );
    entries.push(Entry::Row(
        Row::new(RowId::PassAdapter, text("controls.passthrough.adapter"))
            .choice(shown)
            .note(text("controls.passthrough.intro")),
    ));
    if let Some(adapter) = chosen {
        let (value, note) = if runner.driver_running() {
            (
                text("controls.passthrough.driver.running"),
                String::new(),
            )
        } else if adapter.ready() {
            (
                text("controls.passthrough.driver.ready"),
                text("controls.passthrough.driver.restore"),
            )
        } else {
            (
                text("controls.passthrough.driver.install"),
                text(if adapter.for_dolphin_only() {
                    "controls.passthrough.driver.libusbk"
                } else {
                    "controls.passthrough.driver.needed"
                }),
            )
        };
        let note = match runner.driver_report() {
            Some(Ok(report)) => report.lines().last().unwrap_or_default().to_owned(),
            Some(Err(report)) => report.clone(),
            None => note,
        };
        entries.push(Entry::Row(
            Row::new(RowId::PassDriver, text("controls.passthrough.driver"))
                .value(value)
                .accent(adapter.ready())
                .enabled(!runner.driver_running())
                .note(note),
        ));
    }
    let ready = chosen.is_some_and(AdapterInfo::ready);
    entries.push(Entry::Row(
        Row::new(RowId::PassEnabled, text("controls.passthrough.enabled"))
            .choice(on_off(config.enabled))
            .enabled(ready || config.enabled)
            .note(runner.error().map_or_else(String::new, str::to_owned)),
    ));
    if let Some(status) = frame.hub.passthrough_status() {
        let value = match (&status.failed, status.address) {
            (Some(failed), _) => text_with("controls.passthrough.failed", &[failed]),
            (None, Some(address)) => text_with(
                "controls.passthrough.up",
                &[
                    &link_keys::display(address),
                    &status.remotes.len().to_string(),
                ],
            ),
            (None, None) => text("controls.passthrough.starting"),
        };
        entries.push(Entry::Row(
            Row::new(RowId::PassSync, text("controls.passthrough.sync"))
                .value(value)
                .note(text("controls.passthrough.sync.help")),
        ));
        for (address, _) in &config.keys {
            let connected = status.remotes.contains(address);
            entries.push(Entry::Row(Row::info(
                link_keys::display(*address),
                if connected {
                    text("controls.passthrough.connected")
                } else {
                    String::new()
                },
            )));
        }
    }
    entries.push(Entry::Row(
        Row::new(RowId::PassDolphin, text("controls.passthrough.dolphin"))
            .value(if config.dolphin_ini.is_empty() {
                text("controls.passthrough.adapter.none")
            } else {
                config.dolphin_ini.clone()
            })
            .note(text("controls.passthrough.dolphin.help")),
    ));
}

fn player_entries(frame: &mut UiFrame<'_>) -> Vec<Entry> {
    // The RawInput devices are only read where the system has them.
    let raw: Vec<RawMouseInfo> = if cfg!(windows) {
        frame.host.zapper_aimer.raw_mice().devices()
    } else {
        Vec::new()
    };
    let bindings = frame.input.bindings();
    let mut entries = Vec::new();
    for player in 0..PLAYER_COUNT {
        let (selected, choices) =
            controls::player_choices(bindings, frame.input.pads(), frame.hub, player);
        let shown = choices
            .get(selected)
            .map_or_else(String::new, |choice| choice.label.clone());
        entries.push(Entry::Row(
            Row::new(RowId::Player(player), player_name(player))
                .choice(shown)
                .note(text("controls.priority.help")),
        ));
    }
    if frame.keyboard.is_some() {
        entries.push(Entry::Row(
            Row::new(RowId::KeyboardPlays, text("controls.players.keyboard"))
                .choice(on_off(bindings.keyboard_plays_player_one())),
        ));
    }
    entries.push(Entry::Row(
        Row::new(RowId::PauseOnUnplug, text("controls.players.pause"))
            .choice(on_off(bindings.pause_on_unplug())),
    ));
    light_entries(bindings, &mut entries);
    priority_entries(bindings, &mut entries);
    entries.push(Entry::Group(text("controls.devices")));
    let devices = controls::device_rows(
        bindings,
        &DeviceInputs {
            pads: frame.input.pads(),
            hub: frame.hub,
            raw: &raw,
            zapper_ports: frame.host.zapper_ports(),
        },
    );
    for device in devices {
        if device.kind == DeviceKind::Keyboard && frame.keyboard.is_none() {
            continue;
        }
        entries.push(Entry::Row(
            Row::info(device.name.clone(), device.role_line()).note(device.type_name),
        ));
    }
    entries
}
