//! What a Zapper is set to (lot CONTROLLER, P2): what aims it, in which zone, and what pulls
//! its trigger and fires it off the screen. There are two of them: the Zapper of port 2 (the
//! main one) and the second Zapper, on port 1, for the games that take two.
//!
//! The model is kept with the bindings ([`super::InputBindings`]) and written in `input.json`:
//! it names pads, `RawInput` devices and controls, holds lists (the triggers) and a calibration
//! per gun, none of which fits the flat settings table.

// RawInput is a name of the system here, not code.
#![allow(clippy::doc_markdown)]

use serde_json::{Map, Value};
use zax_platform::input::raw_mouse::RawMouseState;
use zax_platform::input::{standard_gamepad as pad, GamepadDevice, PhysicalControl};

/// How many triggers an action takes at most.
pub const MAX_TRIGGERS: usize = 2;

/// The mouse buttons a trigger can be: left, right, middle (the bits of
/// `raw_mouse::RawMouseState::buttons`).
pub const MOUSE_LEFT: u8 = 0;
pub const MOUSE_RIGHT: u8 = 1;
pub const MOUSE_MIDDLE: u8 = 2;

/// Which accessory a set of these settings is for: one of the two Zappers, or one of the
/// accessories that are set the same way (what aims is what turns the paddle's knob or moves
/// the mouse; the triggers are the buttons).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ZapperSlot {
    /// The Zapper, on port 2 (and the only Zapper of a game that has one, whatever its port).
    Main,
    /// The second Zapper, on port 1 while port 2 holds one too.
    Second,
    /// The Arkanoid paddle: where the aim is from left to right is where its knob is, the
    /// trigger is its button.
    Paddle,
    /// The Super NES mouse: the system pointer or a `RawInput` device moves it.
    Mouse,
    /// The mat (Power Pad, Family Trainer): its twelve buttons ([`ZapperAction::Mat`]).
    Mat,
    /// The Konami Hyper Shot: Run and Jump of two players ([`ZapperAction::Runner`]).
    KonamiHyperShot,
    /// The boxes of buttons on the expansion port: Party Tap, Exciting Boxing, Jissen Mahjong
    /// ([`ZapperAction::Box`]).
    ButtonBoxes,
}

impl ZapperSlot {
    /// Every one, the Zappers first.
    pub const ALL: [Self; 7] = [
        Self::Main,
        Self::Second,
        Self::Paddle,
        Self::Mouse,
        Self::Mat,
        Self::KonamiHyperShot,
        Self::ButtonBoxes,
    ];

    /// Whether it is a Zapper.
    #[must_use]
    pub const fn is_zapper(self) -> bool {
        matches!(self, Self::Main | Self::Second)
    }

    /// The persisted name.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Main => "main",
            Self::Second => "second",
            Self::Paddle => "paddle",
            Self::Mouse => "mouse",
            Self::Mat => "mat",
            Self::KonamiHyperShot => "konami_hyper_shot",
            Self::ButtonBoxes => "button_boxes",
        }
    }

    /// The place of the slot in a table of them all.
    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            Self::Main => 0,
            Self::Second => 1,
            Self::Paddle => 2,
            Self::Mouse => 3,
            Self::Mat => 4,
            Self::KonamiHyperShot => 5,
            Self::ButtonBoxes => 6,
        }
    }

    /// The Zapper the gun of `port` (0 or 1) is, given which ports hold a Zapper: port 2's is
    /// the main one, port 1's the second one, except a Zapper alone on port 1, which is the
    /// main one (the player's gun works whatever port the game reads it on).
    #[must_use]
    pub const fn of_port(port: usize, plugged: [bool; 2]) -> Self {
        if port == 0 && plugged[1] {
            Self::Second
        } else {
            Self::Main
        }
    }
}

/// What aims a Zapper.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum AimMode {
    /// The system pointer: the mouse, or the finger.
    #[default]
    System,
    /// One RawInput device: a light gun, or a mouse of its own.
    Raw,
    /// A stick whose position is the aim.
    StickAbsolute,
    /// A stick that moves a sight.
    StickRelative,
    /// A Wii Remote's IR camera, aimed at the emitters around the screen (lot WIIMOTE).
    WiiRemote,
    /// The touch screen: a finger aims where it touches and holds the trigger while it does
    /// (owner request, 2026-12-19). The system pointer underneath, which the finger moves.
    Touch,
}

impl AimMode {
    /// Every mode, in the order the interface lists them.
    pub const ALL: [Self; 6] = [
        Self::StickAbsolute,
        Self::StickRelative,
        Self::Raw,
        Self::WiiRemote,
        Self::Touch,
        Self::System,
    ];

    /// Whether the system pointer aims: the mouse, or a finger moving it.
    #[must_use]
    pub const fn is_pointer(self) -> bool {
        matches!(self, Self::System | Self::Touch)
    }

    /// The persisted name.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::System => "pointer",
            Self::Raw => "raw",
            Self::StickAbsolute => "stickAbsolute",
            Self::StickRelative => "stickRelative",
            Self::WiiRemote => "wiiRemote",
            Self::Touch => "touch",
        }
    }

    /// Reads a persisted name.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|mode| mode.key().eq_ignore_ascii_case(text.trim()))
    }

    /// Whether a stick aims.
    #[must_use]
    pub const fn is_stick(self) -> bool {
        matches!(self, Self::StickAbsolute | Self::StickRelative)
    }

    /// The family of the mode, which has its own triggers.
    #[must_use]
    pub const fn family(self) -> ModeFamily {
        match self {
            Self::System | Self::Touch => ModeFamily::Pointer,
            Self::Raw => ModeFamily::Raw,
            Self::StickAbsolute | Self::StickRelative => ModeFamily::Stick,
            Self::WiiRemote => ModeFamily::Remote,
        }
    }

    /// Whether a pad aims (its stick, or the Wii Remote's camera): the Zapper's `pad` says
    /// which.
    #[must_use]
    pub const fn uses_pad(self) -> bool {
        matches!(
            self,
            Self::StickAbsolute | Self::StickRelative | Self::WiiRemote
        )
    }
}

/// The modes that share their triggers: a mouse button means nothing to a pad.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ModeFamily {
    Pointer,
    Raw,
    Stick,
    /// The Wii Remote's camera (lot WIIMOTE): its own buttons fire.
    Remote,
}

impl ModeFamily {
    pub const ALL: [Self; 4] = [Self::Pointer, Self::Raw, Self::Stick, Self::Remote];

    /// The persisted name.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Pointer => "pointer",
            Self::Raw => "raw",
            Self::Stick => "stick",
            Self::Remote => "wiiRemote",
        }
    }

    const fn index(self) -> usize {
        match self {
            Self::Pointer => 0,
            Self::Raw => 1,
            Self::Stick => 2,
            Self::Remote => 3,
        }
    }
}

/// What the whole travel of a stick (or of a mouse that moves a sight) covers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum AimZone {
    /// The game picture without the sides the overscan cuts: straight to an NES pixel.
    #[default]
    Visible,
    /// The whole game picture, 256 by 240: straight to an NES pixel.
    Picture,
    /// The whole window: a point of it, aimed through the camera as the pointer is.
    Window,
}

impl AimZone {
    pub const ALL: [Self; 3] = [Self::Visible, Self::Picture, Self::Window];

    /// The persisted name.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Visible => "visible",
            Self::Picture => "picture",
            Self::Window => "window",
        }
    }

    /// Reads a persisted name.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|zone| zone.key().eq_ignore_ascii_case(text.trim()))
    }
}

/// What a light gun's own setting makes it aim at (owner request, 2026-12-09): most guns
/// (GUN4IR, Sinden…) are set up for the screen in their own tool, so they need no calibration
/// here; some are set to a centred 4:3 area of a wide screen, their whole travel in it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum GunArea {
    /// The whole screen.
    #[default]
    Screen,
    /// A 4:3 area in the middle of the screen, as tall as the screen.
    Centred4x3,
}

impl GunArea {
    pub const ALL: [Self; 2] = [Self::Screen, Self::Centred4x3];

    /// The persisted name.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Screen => "screen",
            Self::Centred4x3 => "centred-4-3",
        }
    }

    /// Reads a persisted name.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|area| area.key().eq_ignore_ascii_case(text.trim()))
    }
}

/// The point of the screen a gun aims at, from what it reported and the area its own setting
/// gives its travel: as reported for the whole screen; for a centred 4:3 area, its share of the
/// screen it reports on placed in that area. None for a device that reports no point.
#[must_use]
pub fn gun_point(state: &RawMouseState, area: GunArea) -> Option<[f32; 2]> {
    let point = state.absolute?;
    match (area, state.screen) {
        (GunArea::Centred4x3, Some([left, _, width, height])) if width > 0.0 && height > 0.0 => {
            let share = (point[0] - left) / width;
            let wide = (height * 4.0 / 3.0).min(width);
            Some([left + (width - wide) * 0.5 + share * wide, point[1]])
        }
        _ => Some(point),
    }
}

/// The pad whose stick aims.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PadRef {
    /// The pad that plays this player (0 or 1), whichever it is.
    Player(usize),
    /// One pad, by its identity.
    Pad(String),
}

impl Default for PadRef {
    fn default() -> Self {
        Self::Player(0)
    }
}

/// One axis of the aim: which axis of the pad, and whether it is turned round.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AimAxis {
    /// The axis, by its number ([`axis_value`]): 0 to 3 the sticks and 4, 5 the triggers of a
    /// pad with a mapping, the raw axis of another.
    pub index: i32,
    /// Whether the axis is turned round.
    pub invert: bool,
}

/// The device a trigger is on.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TriggerDevice {
    /// The device that aims: the aiming pad, the RawInput device or the system mouse.
    AimDevice,
    /// The pad that plays this player (0 or 1).
    PlayerPad(usize),
    /// One pad, by its identity.
    Pad(String),
    /// Any keyboard.
    Keyboard,
    /// One RawInput device, by its path; empty: every mouse and gun together.
    Raw(String),
    /// The system mouse.
    SystemMouse,
}

impl TriggerDevice {
    fn write(&self) -> String {
        match self {
            Self::AimDevice => "aim".to_owned(),
            Self::PlayerPad(player) => format!("player:{player}"),
            Self::Pad(identity) => format!("pad:{identity}"),
            Self::Keyboard => "keyboard".to_owned(),
            Self::Raw(id) => format!("raw:{id}"),
            Self::SystemMouse => "mouse".to_owned(),
        }
    }

    fn parse(text: &str) -> Option<Self> {
        let (kind, rest) = text.split_once(':').unwrap_or((text, ""));
        match kind.trim() {
            "aim" => Some(Self::AimDevice),
            "player" => rest.trim().parse().ok().filter(|p| *p < 2).map(Self::PlayerPad),
            "pad" if !rest.trim().is_empty() => Some(Self::Pad(rest.to_owned())),
            "keyboard" => Some(Self::Keyboard),
            "raw" => Some(Self::Raw(rest.to_owned())),
            "mouse" => Some(Self::SystemMouse),
            _ => None,
        }
    }
}

/// The control of a trigger.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TriggerControl {
    /// A pad's button, half-axis or trigger, or a key.
    Physical(PhysicalControl),
    /// A mouse button ([`MOUSE_LEFT`], [`MOUSE_RIGHT`], [`MOUSE_MIDDLE`]).
    Mouse(u8),
}

impl TriggerControl {
    fn write(self) -> String {
        match self {
            Self::Physical(control) => control.to_string(),
            Self::Mouse(button) => format!("mouse:{button}"),
        }
    }

    fn parse(text: &str) -> Option<Self> {
        if let Some(button) = text.trim().strip_prefix("mouse:") {
            return button.trim().parse().ok().filter(|b| *b < 8).map(Self::Mouse);
        }
        let control = PhysicalControl::parse(text);
        control.is_bound().then_some(Self::Physical(control))
    }
}

/// One trigger of an action: a control of a device.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TriggerBinding {
    pub device: TriggerDevice,
    pub control: TriggerControl,
}

impl TriggerBinding {
    /// `control` of `device`.
    #[must_use]
    pub const fn new(device: TriggerDevice, control: TriggerControl) -> Self {
        Self { device, control }
    }

    /// A button of the aiming mouse or gun.
    #[must_use]
    pub const fn aim_mouse(button: u8) -> Self {
        Self::new(TriggerDevice::AimDevice, TriggerControl::Mouse(button))
    }

    /// A control of the aiming pad.
    #[must_use]
    pub const fn aim_pad(control: PhysicalControl) -> Self {
        Self::new(TriggerDevice::AimDevice, TriggerControl::Physical(control))
    }

    fn write(&self) -> Value {
        let mut entry = Map::new();
        entry.insert("device".to_owned(), Value::String(self.device.write()));
        entry.insert("control".to_owned(), Value::String(self.control.write()));
        Value::Object(entry)
    }

    fn read(node: &Value) -> Option<Self> {
        let device = TriggerDevice::parse(node.get("device")?.as_str()?)?;
        let control = TriggerControl::parse(node.get("control")?.as_str()?)?;
        Some(Self { device, control })
    }
}

/// The buttons a Bandai Hyper Shot has besides its trigger: those of a pad but A. Space Shadow
/// throws its grenades with B.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GunButton {
    Grenade,
    Select,
    Start,
    Up,
    Down,
    Left,
    Right,
}

impl GunButton {
    /// Every button, in the order the interface lists them.
    pub const ALL: [Self; 7] = [
        Self::Grenade,
        Self::Start,
        Self::Select,
        Self::Up,
        Self::Down,
        Self::Left,
        Self::Right,
    ];

    /// The persisted name.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Grenade => "grenade",
            Self::Select => "select",
            Self::Start => "start",
            Self::Up => "up",
            Self::Down => "down",
            Self::Left => "left",
            Self::Right => "right",
        }
    }

    const fn index(self) -> usize {
        self as usize
    }
}

/// The actions of a Zapper.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ZapperAction {
    /// The trigger.
    Trigger,
    /// The shot off the screen: the reload of most shooting games.
    Offscreen,
    /// A button of the Bandai Hyper Shot, for the game that takes one.
    Button(GunButton),
    /// A button of the mat, 0 for button 1 to 11 for button 12.
    Mat(u8),
    /// A button of the Konami Hyper Shot ([`RunnerButton`]).
    Runner(RunnerButton),
    /// A button of a box of buttons, by its place in [`BOX_BUTTONS`].
    Box(u8),
}

pub use zax_nes::input::ButtonBox;

/// The boxes of buttons, each with where its buttons start in the table of [`ZapperAction::Box`].
pub const BUTTON_BOXES: [(ButtonBox, u8); 4] = [
    (ButtonBox::PartyTap, 0),
    (ButtonBox::ExcitingBoxing, 6),
    (ButtonBox::JissenMahjong, 14),
    // Lot FNS-MODEM: the Famicom Network Controller's keypad (its keys after the others, so
    // that the places saved before it keep their buttons).
    (ButtonBox::NetworkController, 35),
];

/// How many buttons the boxes have together.
pub const BOX_BUTTONS: usize = 50;

/// The box a place of [`ZapperAction::Box`] belongs to, and the button's number in it.
#[must_use]
pub fn box_of(place: u8) -> (ButtonBox, u8) {
    let mut found = BUTTON_BOXES[0];
    for entry in BUTTON_BOXES {
        if place >= entry.1 {
            found = entry;
        }
    }
    (found.0, place - found.1)
}

/// What a button of a box is bound to while the player bound it to nothing: the Party Tap's
/// buttons on the keys 1 to 6; the punching bag on player one's pad (the hooks on the
/// shoulders, the moves on the d-pad, the jabs, body and straight on the face buttons); the
/// mahjong tiles on the letters A to N, its calls on 1 to 5, Start and Select on player one's
/// keys of the `RetroArch` layout (Enter, right Shift).
#[must_use]
pub fn box_default(place: u8) -> Vec<TriggerBinding> {
    use zax_platform::input::Key;
    const DIGITS: [Key; 6] = [
        Key::Number1,
        Key::Number2,
        Key::Number3,
        Key::Number4,
        Key::Number5,
        Key::Number6,
    ];
    const LETTERS: [Key; 14] = [
        Key::A, Key::B, Key::C, Key::D, Key::E, Key::F, Key::G, Key::H, Key::I, Key::J, Key::K,
        Key::L, Key::M, Key::N,
    ];
    let key = |key: Key| {
        vec![TriggerBinding::new(
            TriggerDevice::Keyboard,
            TriggerControl::Physical(PhysicalControl::key(key.code())),
        )]
    };
    let pad_button = |button: i32| {
        vec![TriggerBinding::new(
            TriggerDevice::PlayerPad(0),
            TriggerControl::Physical(PhysicalControl::button(button)),
        )]
    };
    let (device, button) = box_of(place);
    let button = usize::from(button);
    match device {
        ButtonBox::PartyTap => DIGITS.get(button).map_or_else(Vec::new, |digit| key(*digit)),
        ButtonBox::ExcitingBoxing => pad_button(
            [
                pad::LEFT_BUMPER,
                pad::D_PAD_RIGHT,
                pad::D_PAD_LEFT,
                pad::RIGHT_BUMPER,
                pad::WEST,
                pad::SOUTH,
                pad::EAST,
                pad::NORTH,
            ]
            .get(button)
            .copied()
            .unwrap_or(pad::SOUTH),
        ),
        ButtonBox::JissenMahjong => match button {
            0..=13 => key(LETTERS[button]),
            14 => key(Key::ShiftRight),
            15 => key(Key::Enter),
            16..=20 => key(DIGITS[button - 16]),
            _ => Vec::new(),
        },
        // The network controller's keypad: each digit on the row of digits and the numeric
        // keypad, * and # on the keypad's * and /, the full stop on both, C on Backspace,
        // 通信終了 on End.
        ButtonBox::NetworkController => {
            const ROW: [Key; 10] = [
                Key::Number0, Key::Number1, Key::Number2, Key::Number3, Key::Number4,
                Key::Number5, Key::Number6, Key::Number7, Key::Number8, Key::Number9,
            ];
            const PAD: [Key; 10] = [
                Key::Keypad0, Key::Keypad1, Key::Keypad2, Key::Keypad3, Key::Keypad4,
                Key::Keypad5, Key::Keypad6, Key::Keypad7, Key::Keypad8, Key::Keypad9,
            ];
            match button {
                0..=9 => [key(ROW[button]), key(PAD[button])].concat(),
                10 => key(Key::KeypadMultiply),
                11 => key(Key::KeypadDivide),
                12 => [key(Key::Period), key(Key::KeypadDecimal)].concat(),
                13 => key(Key::Backspace),
                14 => key(Key::End),
                _ => Vec::new(),
            }
        }
    }
}

/// The four buttons of the Konami Hyper Shot, in the order of their bits on `$4017`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RunnerButton {
    /// Player 1's Run.
    Run1,
    /// Player 1's Jump.
    Jump1,
    /// Player 2's Run.
    Run2,
    /// Player 2's Jump.
    Jump2,
}

impl RunnerButton {
    /// Every one, in the order of their bits.
    pub const ALL: [Self; 4] = [Self::Run1, Self::Jump1, Self::Run2, Self::Jump2];

    /// Its place, which is its bit for the core.
    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            Self::Run1 => 0,
            Self::Jump1 => 1,
            Self::Run2 => 2,
            Self::Jump2 => 3,
        }
    }

    /// The persisted name.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Run1 => "run1",
            Self::Jump1 => "jump1",
            Self::Run2 => "run2",
            Self::Jump2 => "jump2",
        }
    }

    /// The player (0 or 1) and the NES button whose press is this button's while the player
    /// bound it to nothing (owner request): B runs and A jumps, as the box has Run on the
    /// left, nearer its cord, and Jump on the right.
    #[must_use]
    pub const fn default_button(self) -> (usize, crate::input::input_action::InputAction) {
        use crate::input::input_action::InputAction;
        match self {
            Self::Run1 => (0, InputAction::B),
            Self::Jump1 => (0, InputAction::A),
            Self::Run2 => (1, InputAction::B),
            Self::Jump2 => (1, InputAction::A),
        }
    }
}

/// The buttons of a mat.
pub const MAT_BUTTONS: u8 = 12;

impl ZapperAction {
    /// Every action: the Zapper's two, then the Hyper Shot's buttons.
    pub const ALL: [Self; 25] = [
        Self::Trigger,
        Self::Offscreen,
        Self::Button(GunButton::Grenade),
        Self::Button(GunButton::Start),
        Self::Button(GunButton::Select),
        Self::Button(GunButton::Up),
        Self::Button(GunButton::Down),
        Self::Button(GunButton::Left),
        Self::Button(GunButton::Right),
        Self::Mat(0),
        Self::Mat(1),
        Self::Mat(2),
        Self::Mat(3),
        Self::Mat(4),
        Self::Mat(5),
        Self::Mat(6),
        Self::Mat(7),
        Self::Mat(8),
        Self::Mat(9),
        Self::Mat(10),
        Self::Mat(11),
        Self::Runner(RunnerButton::Run1),
        Self::Runner(RunnerButton::Jump1),
        Self::Runner(RunnerButton::Run2),
        Self::Runner(RunnerButton::Jump2),
    ];

    /// The buttons of the boxes, in the order of [`BUTTON_BOXES`].
    #[must_use]
    pub fn boxes() -> Vec<Self> {
        (0..BOX_BUTTONS).filter_map(|place| u8::try_from(place).ok()).map(Self::Box).collect()
    }
}

/// What pulls the trigger, what fires off the screen and what presses each button of a Hyper
/// Shot: up to [`MAX_TRIGGERS`] each.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ZapperActions {
    pub trigger: Vec<TriggerBinding>,
    pub offscreen: Vec<TriggerBinding>,
    /// The Hyper Shot's buttons, by [`GunButton`].
    pub buttons: [Vec<TriggerBinding>; 7],
    /// The mat's buttons: none until the player gives them.
    pub mat: [Vec<TriggerBinding>; 12],
    /// The Konami Hyper Shot's buttons, by [`RunnerButton`]: none for the default (the
    /// players' B and A, [`RunnerButton::default_button`]).
    pub runner: [Vec<TriggerBinding>; 4],
    /// The boxes of buttons' buttons, by place ([`BUTTON_BOXES`]): none for the default
    /// ([`box_default`]).
    pub boxes: [Vec<TriggerBinding>; BOX_BUTTONS],
}

impl Default for ZapperActions {
    fn default() -> Self {
        Self {
            trigger: Vec::new(),
            offscreen: Vec::new(),
            buttons: Default::default(),
            mat: Default::default(),
            runner: Default::default(),
            boxes: std::array::from_fn(|_| Vec::new()),
        }
    }
}

/// The place of a mat's button in its table.
fn mat_place(button: u8) -> usize {
    usize::from(button.min(MAT_BUTTONS - 1))
}

/// The Hyper Shot's buttons on the aiming pad: its d-pad, and with `stick` its left stick too
/// (a Wii Remote's Nunchuk); the grenade on `grenade`.
fn pad_gun_buttons(stick: bool, grenade: &[PhysicalControl]) -> [Vec<TriggerBinding>; 7] {
    let on = |controls: &[PhysicalControl]| -> Vec<TriggerBinding> {
        controls.iter().copied().map(TriggerBinding::aim_pad).collect()
    };
    let way = |half: PhysicalControl, button: i32| {
        let button = PhysicalControl::button(button);
        if stick {
            on(&[half, button])
        } else {
            on(&[button])
        }
    };
    let mut buttons: [Vec<TriggerBinding>; 7] = Default::default();
    buttons[GunButton::Grenade.index()] = on(grenade);
    buttons[GunButton::Start.index()] = on(&[PhysicalControl::button(pad::START)]);
    buttons[GunButton::Select.index()] = on(&[PhysicalControl::button(pad::BACK)]);
    // A pad with a mapping counts its vertical axes upwards.
    buttons[GunButton::Up.index()] =
        way(PhysicalControl::axis_positive(pad::LEFT_STICK_Y), pad::D_PAD_UP);
    buttons[GunButton::Down.index()] =
        way(PhysicalControl::axis_negative(pad::LEFT_STICK_Y), pad::D_PAD_DOWN);
    buttons[GunButton::Left.index()] =
        way(PhysicalControl::axis_negative(pad::LEFT_STICK_X), pad::D_PAD_LEFT);
    buttons[GunButton::Right.index()] =
        way(PhysicalControl::axis_positive(pad::LEFT_STICK_X), pad::D_PAD_RIGHT);
    buttons
}

impl ZapperActions {
    /// What a mode of `family` starts with, which is what the single Zapper did before: the
    /// right mouse button with the pointer; the gun's left button, and its right one off the
    /// screen; R2 and L2 of the aiming pad.
    #[must_use]
    pub fn defaults(family: ModeFamily) -> Self {
        match family {
            ModeFamily::Pointer => Self {
                trigger: vec![TriggerBinding::aim_mouse(MOUSE_RIGHT)],
                offscreen: Vec::new(),
                // Player one's pad and keys press the gun's buttons too.
                buttons: Default::default(),
                mat: Default::default(),
                runner: Default::default(),
                boxes: std::array::from_fn(|_| Vec::new()),
            },
            ModeFamily::Raw => Self {
                trigger: vec![TriggerBinding::aim_mouse(MOUSE_LEFT)],
                offscreen: vec![TriggerBinding::aim_mouse(MOUSE_RIGHT)],
                buttons: Default::default(),
                mat: Default::default(),
                runner: Default::default(),
                boxes: std::array::from_fn(|_| Vec::new()),
            },
            ModeFamily::Stick => Self {
                trigger: vec![TriggerBinding::aim_pad(PhysicalControl::trigger(
                    pad::RIGHT_TRIGGER,
                ))],
                offscreen: vec![TriggerBinding::aim_pad(PhysicalControl::trigger(
                    pad::LEFT_TRIGGER,
                ))],
                buttons: pad_gun_buttons(false, &[PhysicalControl::button(pad::SOUTH)]),
                mat: Default::default(),
                runner: Default::default(),
                boxes: std::array::from_fn(|_| Vec::new()),
            },
            // The remote's B (its trigger, the left face button held sideways) and A.
            ModeFamily::Remote => Self {
                trigger: vec![TriggerBinding::aim_pad(PhysicalControl::button(pad::WEST))],
                offscreen: vec![TriggerBinding::aim_pad(PhysicalControl::button(pad::NORTH))],
                // The Nunchuk's stick moves, its Z and C throw the grenade.
                buttons: pad_gun_buttons(
                    true,
                    &[
                        PhysicalControl::trigger(pad::LEFT_TRIGGER),
                        PhysicalControl::button(pad::LEFT_BUMPER),
                    ],
                ),
                mat: Default::default(),
                runner: Default::default(),
                boxes: std::array::from_fn(|_| Vec::new()),
            },
        }
    }

    /// The triggers of `action`.
    #[must_use]
    pub fn of(&self, action: ZapperAction) -> &[TriggerBinding] {
        match action {
            ZapperAction::Trigger => &self.trigger,
            ZapperAction::Offscreen => &self.offscreen,
            ZapperAction::Button(button) => &self.buttons[button.index()],
            ZapperAction::Mat(button) => &self.mat[mat_place(button)],
            ZapperAction::Runner(button) => &self.runner[button.index()],
            ZapperAction::Box(place) => &self.boxes[usize::from(place).min(BOX_BUTTONS - 1)],
        }
    }

    fn of_mut(&mut self, action: ZapperAction) -> &mut Vec<TriggerBinding> {
        match action {
            ZapperAction::Trigger => &mut self.trigger,
            ZapperAction::Offscreen => &mut self.offscreen,
            ZapperAction::Button(button) => &mut self.buttons[button.index()],
            ZapperAction::Mat(button) => &mut self.mat[mat_place(button)],
            ZapperAction::Runner(button) => &mut self.runner[button.index()],
            ZapperAction::Box(place) => &mut self.boxes[usize::from(place).min(BOX_BUTTONS - 1)],
        }
    }

    fn write(&self) -> Value {
        let list = |triggers: &[TriggerBinding]| {
            Value::Array(triggers.iter().map(TriggerBinding::write).collect())
        };
        let mut entry = Map::new();
        entry.insert("trigger".to_owned(), list(&self.trigger));
        entry.insert("offscreen".to_owned(), list(&self.offscreen));
        let mut buttons = Map::new();
        for button in GunButton::ALL {
            buttons.insert(button.key().to_owned(), list(&self.buttons[button.index()]));
        }
        entry.insert("buttons".to_owned(), Value::Object(buttons));
        let mut mat = Map::new();
        for (place, triggers) in self.mat.iter().enumerate() {
            if !triggers.is_empty() {
                mat.insert((place + 1).to_string(), list(triggers));
            }
        }
        entry.insert("mat".to_owned(), Value::Object(mat));
        let mut runner = Map::new();
        for button in RunnerButton::ALL {
            let triggers = &self.runner[button.index()];
            if !triggers.is_empty() {
                runner.insert(button.key().to_owned(), list(triggers));
            }
        }
        entry.insert("runner".to_owned(), Value::Object(runner));
        let mut boxes = Map::new();
        for (place, triggers) in self.boxes.iter().enumerate() {
            if !triggers.is_empty() {
                boxes.insert(place.to_string(), list(triggers));
            }
        }
        entry.insert("boxes".to_owned(), Value::Object(boxes));
        Value::Object(entry)
    }

    /// Reads the actions of the modes of `family`; a form from before the Hyper Shot's buttons
    /// has that family's default ones.
    fn read(node: &Value, family: ModeFamily) -> Option<Self> {
        let list_of = |node: &Value, key: &str| -> Vec<TriggerBinding> {
            node.get(key)
                .and_then(Value::as_array)
                .map(|entries| {
                    entries
                        .iter()
                        .filter_map(TriggerBinding::read)
                        .take(MAX_TRIGGERS)
                        .collect()
                })
                .unwrap_or_default()
        };
        let buttons = match node.get("buttons") {
            Some(held) if held.is_object() => {
                let mut buttons: [Vec<TriggerBinding>; 7] = Default::default();
                for button in GunButton::ALL {
                    buttons[button.index()] = list_of(held, button.key());
                }
                buttons
            }
            _ => Self::defaults(family).buttons,
        };
        let mut mat: [Vec<TriggerBinding>; 12] = Default::default();
        if let Some(held) = node.get("mat") {
            for (place, triggers) in mat.iter_mut().enumerate() {
                *triggers = list_of(held, &(place + 1).to_string());
            }
        }
        let mut runner: [Vec<TriggerBinding>; 4] = Default::default();
        if let Some(held) = node.get("runner") {
            for button in RunnerButton::ALL {
                runner[button.index()] = list_of(held, button.key());
            }
        }
        let mut boxes: [Vec<TriggerBinding>; BOX_BUTTONS] = std::array::from_fn(|_| Vec::new());
        if let Some(held) = node.get("boxes") {
            for (place, triggers) in boxes.iter_mut().enumerate() {
                *triggers = list_of(held, &place.to_string());
            }
        }
        node.is_object().then(|| Self {
            trigger: list_of(node, "trigger"),
            offscreen: list_of(node, "offscreen"),
            buttons,
            mat,
            runner,
            boxes,
        })
    }
}

/// How far around its aim a Zapper sees light when the player set nothing, in pixels: what FCEUX
/// looks at (NesHawk looks about 10 around, the first Zaxnes at the aim's pixel alone).
pub const DEFAULT_REACH: u8 = 4;
/// The furthest a Zapper may see around its aim, in pixels.
pub const MOST_REACH: u8 = 12;

/// What one Zapper is set to.
#[derive(Debug, Clone, PartialEq)]
pub struct ZapperConfig {
    /// What aims.
    pub mode: AimMode,
    /// The RawInput device that aims (its path); empty: every mouse and gun together.
    pub raw_device: String,
    /// The pad whose stick aims.
    pub pad: PadRef,
    /// The horizontal and the vertical axis.
    pub axes: [AimAxis; 2],
    /// The dead zone of the stick, 0 to 0.5.
    pub dead_zone: f32,
    /// Zone heights a second the sight crosses with the stick held all the way (relative).
    pub speed: f32,
    /// What the stick's travel, or the travel of a mouse that moves a sight, covers. The
    /// pointer and a gun that reports a point of the screen always aim through the window.
    pub zone: AimZone,
    /// Whether a sight is drawn where the Zapper aims (never with the system pointer, which
    /// has its cursor).
    pub sight: bool,
    /// The picture drawn as the sight: a PNG file of the `crosshairs` folder; empty for the
    /// cross the program draws itself.
    pub crosshair: String,
    /// How the IR emitters sit around the screen, for a Wii Remote (lot WIIMOTE).
    pub ir_layout: IrLayout,
    /// The Wii Remote camera's sensitivity level, 0 to 4.
    pub ir_sensitivity: usize,
    /// Whether the Wii Remote's aim is steadied (a still hand smoothed, a flick left as it is).
    pub ir_smoothing: bool,
    /// How far inside the screen the four targets of the Wii Remote's calibration stand, as
    /// a share of its width and of its height, 0 (the screen's corners) to
    /// [`MOST_CALIBRATION_MARGIN`]: nearer targets keep more emitters in the camera's sight.
    pub calibration_margin: f32,
    /// How far around its aim the Zapper sees light, in pixels of the picture, 0 to
    /// [`MOST_REACH`]: a real Zapper's lens takes in a patch of the screen, not a point.
    pub light_reach: u8,
    /// Whether this gun is a Bandai Hyper Shot in the game that asks for one (the main Zapper
    /// only): its buttons are then read, on top of the trigger.
    pub hyper_shot: bool,
    /// What a light gun's own setting makes it aim at: the whole screen or a centred 4:3 area.
    pub gun_area: GunArea,
    /// The triggers the player chose, per family of modes; none: that family's defaults.
    actions: [Option<ZapperActions>; 4],
}

pub use zax_platform::input::wiimote::aim::Layout as IrLayout;

/// The key the Wii Remote's calibration is kept under: the emitters around the screen are the
/// same whichever remote aims.
pub const REMOTE_CALIBRATION: &str = "wiiremote";

/// Every IR layout, in the order the interface lists them.
pub const IR_LAYOUTS: [IrLayout; 3] = [IrLayout::Square, IrLayout::Diamond, IrLayout::Bar];

/// The persisted name of an IR layout.
#[must_use]
pub const fn ir_layout_key(layout: IrLayout) -> &'static str {
    match layout {
        IrLayout::Square => "square",
        IrLayout::Diamond => "diamond",
        IrLayout::Bar => "bar",
    }
}

/// Reads a persisted IR layout.
#[must_use]
pub fn parse_ir_layout(text: &str) -> Option<IrLayout> {
    IR_LAYOUTS
        .into_iter()
        .find(|layout| ir_layout_key(*layout).eq_ignore_ascii_case(text.trim()))
}

impl Default for ZapperConfig {
    fn default() -> Self {
        Self {
            mode: AimMode::System,
            raw_device: String::new(),
            pad: PadRef::default(),
            axes: [
                AimAxis {
                    index: pad::LEFT_STICK_X,
                    invert: false,
                },
                AimAxis {
                    index: pad::LEFT_STICK_Y,
                    invert: false,
                },
            ],
            dead_zone: DEFAULT_DEAD_ZONE,
            speed: DEFAULT_SPEED,
            zone: AimZone::default(),
            sight: true,
            crosshair: String::new(),
            ir_layout: IrLayout::Square,
            ir_sensitivity: zax_platform::input::wiimote::ir::DEFAULT_SENSITIVITY,
            ir_smoothing: true,
            calibration_margin: DEFAULT_CALIBRATION_MARGIN,
            light_reach: DEFAULT_REACH,
            hyper_shot: true,
            gun_area: GunArea::Screen,
            actions: [None, None, None, None],
        }
    }
}

/// The dead zone and the speed a Zapper starts with, and their bounds.
pub const DEFAULT_DEAD_ZONE: f32 = 0.15;
pub const MAX_DEAD_ZONE: f32 = 0.5;
pub const DEFAULT_SPEED: f32 = 1.0;
/// The calibration targets' margin at first: a quarter of the screen in from each edge.
pub const DEFAULT_CALIBRATION_MARGIN: f32 = 0.25;
/// The largest margin: the four targets still well apart.
pub const MOST_CALIBRATION_MARGIN: f32 = 0.4;
pub const SPEED_RANGE: (f32, f32) = (0.2, 4.0);

impl ZapperConfig {
    /// A Zapper whose sight the first pad's left stick moves, as a handheld starts with.
    #[must_use]
    pub fn stick_sight() -> Self {
        Self {
            mode: AimMode::StickRelative,
            ..Self::default()
        }
    }

    /// A Zapper the touch screen aims; it draws no sight under the finger, and a stick chosen
    /// later shows its sight.
    #[must_use]
    pub fn finger() -> Self {
        Self {
            mode: AimMode::Touch,
            ..Self::default()
        }
    }

    /// The triggers in force: the player's for the mode's family, or its defaults.
    #[must_use]
    pub fn actions(&self) -> ZapperActions {
        self.actions_of(self.mode.family())
    }

    /// The triggers of the modes of `family`.
    #[must_use]
    pub fn actions_of(&self, family: ModeFamily) -> ZapperActions {
        self.actions[family.index()]
            .clone()
            .unwrap_or_else(|| ZapperActions::defaults(family))
    }

    /// Whether the player chose the triggers of `family`.
    #[must_use]
    pub const fn has_chosen_actions(&self, family: ModeFamily) -> bool {
        self.actions[family.index()].is_some()
    }

    /// Gives `action` its `triggers` (the first [`MAX_TRIGGERS`]) in the modes of the current
    /// family; an empty list leaves the action on nothing.
    pub fn set_triggers(&mut self, action: ZapperAction, triggers: &[TriggerBinding]) {
        let family = self.mode.family();
        let mut actions = self.actions_of(family);
        *actions.of_mut(action) = triggers.iter().take(MAX_TRIGGERS).cloned().collect();
        self.actions[family.index()] = Some(actions);
    }

    /// Puts the triggers of `family` back on its defaults.
    pub fn reset_actions(&mut self, family: ModeFamily) {
        self.actions[family.index()] = None;
    }

    /// Whether the left stick of the aiming pad is one of the two axes of the aim (a pad with a
    /// mapping; the axes of another are not a stick the d-pad could also be on).
    #[must_use]
    pub fn aims_with_left_stick(&self) -> bool {
        self.mode.is_stick()
            && self
                .axes
                .iter()
                .any(|axis| axis.index == pad::LEFT_STICK_X || axis.index == pad::LEFT_STICK_Y)
    }

    /// The key the gun calibration of this Zapper is kept under: its RawInput device, or the
    /// Wii Remote's.
    #[must_use]
    pub fn calibration_key(&self) -> &str {
        if self.mode == AimMode::WiiRemote {
            REMOTE_CALIBRATION
        } else {
            &self.raw_device
        }
    }

    /// Whether the pad `identity`, which plays `player` (if it plays one), is the aiming pad.
    #[must_use]
    pub fn aims_with_pad(&self, identity: &str, player: Option<usize>) -> bool {
        self.mode.is_stick()
            && match &self.pad {
                PadRef::Player(aiming) => player == Some(*aiming),
                PadRef::Pad(aiming) => aiming.eq_ignore_ascii_case(identity),
            }
    }

    /// The values within their bounds.
    pub fn clamp(&mut self) {
        self.dead_zone = if self.dead_zone.is_finite() {
            self.dead_zone.clamp(0.0, MAX_DEAD_ZONE)
        } else {
            DEFAULT_DEAD_ZONE
        };
        self.speed = if self.speed.is_finite() {
            self.speed.clamp(SPEED_RANGE.0, SPEED_RANGE.1)
        } else {
            DEFAULT_SPEED
        };
        for axis in &mut self.axes {
            axis.index = axis.index.clamp(0, MAX_AXIS_INDEX);
        }
        self.ir_sensitivity = self
            .ir_sensitivity
            .min(zax_platform::input::wiimote::ir::SENSITIVITY.len() - 1);
    }

    /// The persisted form.
    #[must_use]
    pub fn write(&self) -> Value {
        let mut entry = Map::new();
        entry.insert("mode".to_owned(), Value::String(self.mode.key().to_owned()));
        entry.insert(
            "rawDevice".to_owned(),
            Value::String(self.raw_device.clone()),
        );
        entry.insert(
            "pad".to_owned(),
            Value::String(match &self.pad {
                PadRef::Player(player) => format!("player:{player}"),
                PadRef::Pad(identity) => format!("pad:{identity}"),
            }),
        );
        let axis = |axis: AimAxis| {
            let mut entry = Map::new();
            entry.insert("index".to_owned(), Value::from(axis.index));
            entry.insert("invert".to_owned(), Value::Bool(axis.invert));
            Value::Object(entry)
        };
        entry.insert("axisX".to_owned(), axis(self.axes[0]));
        entry.insert("axisY".to_owned(), axis(self.axes[1]));
        entry.insert("deadZone".to_owned(), Value::from(f64::from(self.dead_zone)));
        entry.insert("speed".to_owned(), Value::from(f64::from(self.speed)));
        entry.insert("zone".to_owned(), Value::String(self.zone.key().to_owned()));
        entry.insert("sight".to_owned(), Value::Bool(self.sight));
        entry.insert(
            "crosshair".to_owned(),
            Value::String(self.crosshair.clone()),
        );
        entry.insert(
            "irLayout".to_owned(),
            Value::String(ir_layout_key(self.ir_layout).to_owned()),
        );
        entry.insert("irSensitivity".to_owned(), Value::from(self.ir_sensitivity));
        entry.insert("irSmoothing".to_owned(), Value::Bool(self.ir_smoothing));
        entry.insert(
            "calibrationMargin".to_owned(),
            Value::from(f64::from(self.calibration_margin)),
        );
        entry.insert("lightReach".to_owned(), Value::from(self.light_reach));
        entry.insert("hyperShot".to_owned(), Value::Bool(self.hyper_shot));
        entry.insert(
            "gunArea".to_owned(),
            Value::String(self.gun_area.key().to_owned()),
        );
        let mut actions = Map::new();
        for family in ModeFamily::ALL {
            if let Some(chosen) = &self.actions[family.index()] {
                actions.insert(family.key().to_owned(), chosen.write());
            }
        }
        entry.insert("actions".to_owned(), Value::Object(actions));
        Value::Object(entry)
    }

    /// Reads a persisted form: what is missing or unreadable keeps its default.
    #[must_use]
    #[allow(clippy::cast_possible_truncation)] // small values, clamped after
    pub fn read(node: &Value) -> Self {
        let mut config = Self::default();
        let text = |key: &str| node.get(key).and_then(Value::as_str);
        if let Some(mode) = text("mode").and_then(AimMode::parse) {
            config.mode = mode;
        }
        if let Some(device) = text("rawDevice") {
            device.clone_into(&mut config.raw_device);
        }
        if let Some(pad) = text("pad") {
            match pad.split_once(':') {
                Some(("player", player)) => {
                    if let Some(player) = player.trim().parse().ok().filter(|p| *p < 2) {
                        config.pad = PadRef::Player(player);
                    }
                }
                Some(("pad", identity)) if !identity.trim().is_empty() => {
                    config.pad = PadRef::Pad(identity.to_owned());
                }
                _ => {}
            }
        }
        for (which, key) in ["axisX", "axisY"].into_iter().enumerate() {
            let Some(axis) = node.get(key) else { continue };
            if let Some(index) = axis.get("index").and_then(Value::as_i64) {
                config.axes[which].index = i32::try_from(index).unwrap_or(0);
            }
            if let Some(invert) = axis.get("invert").and_then(Value::as_bool) {
                config.axes[which].invert = invert;
            }
        }
        if let Some(zone) = node.get("deadZone").and_then(Value::as_f64) {
            config.dead_zone = zone as f32;
        }
        if let Some(speed) = node.get("speed").and_then(Value::as_f64) {
            config.speed = speed as f32;
        }
        if let Some(zone) = text("zone").and_then(AimZone::parse) {
            config.zone = zone;
        }
        if let Some(sight) = node.get("sight").and_then(Value::as_bool) {
            config.sight = sight;
        }
        if let Some(crosshair) = text("crosshair") {
            crosshair.clone_into(&mut config.crosshair);
        }
        if let Some(layout) = text("irLayout").and_then(parse_ir_layout) {
            config.ir_layout = layout;
        }
        if let Some(level) = node.get("irSensitivity").and_then(Value::as_u64) {
            config.ir_sensitivity = usize::try_from(level).unwrap_or(usize::MAX);
        }
        if let Some(smoothing) = node.get("irSmoothing").and_then(Value::as_bool) {
            config.ir_smoothing = smoothing;
        }
        if let Some(margin) = node.get("calibrationMargin").and_then(Value::as_f64) {
            config.calibration_margin = (margin as f32).clamp(0.0, MOST_CALIBRATION_MARGIN);
        }
        if let Some(reach) = node.get("lightReach").and_then(Value::as_u64) {
            config.light_reach = u8::try_from(reach).unwrap_or(MOST_REACH).min(MOST_REACH);
        }
        if let Some(hyper_shot) = node.get("hyperShot").and_then(Value::as_bool) {
            config.hyper_shot = hyper_shot;
        }
        if let Some(area) = text("gunArea").and_then(GunArea::parse) {
            config.gun_area = area;
        }
        if let Some(actions) = node.get("actions") {
            for family in ModeFamily::ALL {
                config.actions[family.index()] = actions
                    .get(family.key())
                    .and_then(|node| ZapperActions::read(node, family));
            }
        }
        config.clamp();
        config
    }

    /// The Zapper of the single-Zapper settings of lot LIGHTGUN (`input.zapper_*`, the values
    /// `settings.json` held): none when the file held none of them. The zone is the new
    /// default; a trigger or a shot off the screen that was not the default one becomes the
    /// stick modes' own.
    #[must_use]
    #[allow(clippy::cast_possible_truncation)] // small values, clamped after
    pub fn from_former_settings(values: &Map<String, Value>) -> Option<Self> {
        const PREFIX: &str = "input.zapper_";
        if !values.keys().any(|key| key.starts_with(PREFIX)) {
            return None;
        }
        let get = |name: &str| values.get(&format!("{PREFIX}{name}"));
        let int = |name: &str| get(name).and_then(Value::as_i64);
        let flag = |name: &str| get(name).and_then(Value::as_bool);
        let float = |name: &str| get(name).and_then(Value::as_f64);
        let text = |name: &str| get(name).and_then(Value::as_str);
        let mut config = Self {
            mode: match int("aim") {
                Some(1) => AimMode::Raw,
                Some(2) => AimMode::StickAbsolute,
                Some(3) => AimMode::StickRelative,
                _ => AimMode::System,
            },
            ..Self::default()
        };
        if let Some(device) = text("device") {
            device.clone_into(&mut config.raw_device);
        }
        if let Some(identity) = text("pad").filter(|identity| !identity.trim().is_empty()) {
            config.pad = PadRef::Pad(identity.to_owned());
        }
        for (which, (axis, invert)) in [("axis_x", "invert_x"), ("axis_y", "invert_y")]
            .into_iter()
            .enumerate()
        {
            if let Some(index) = int(axis).filter(|index| (0..4).contains(index)) {
                config.axes[which].index = i32::try_from(index).unwrap_or(0);
            }
            if let Some(invert) = flag(invert) {
                config.axes[which].invert = invert;
            }
        }
        if let Some(zone) = float("deadzone") {
            config.dead_zone = zone as f32;
        }
        if let Some(speed) = float("speed") {
            config.speed = speed as f32;
        }
        // The pad buttons of the former list: A, B, X, Y, L1, R1, L2, R2; -1 none.
        let button = |index: i64| -> Option<PhysicalControl> {
            Some(match index {
                0 => PhysicalControl::button(pad::SOUTH),
                1 => PhysicalControl::button(pad::EAST),
                2 => PhysicalControl::button(pad::WEST),
                3 => PhysicalControl::button(pad::NORTH),
                4 => PhysicalControl::button(pad::LEFT_BUMPER),
                5 => PhysicalControl::button(pad::RIGHT_BUMPER),
                6 => PhysicalControl::trigger(pad::LEFT_TRIGGER),
                7 => PhysicalControl::trigger(pad::RIGHT_TRIGGER),
                _ => return None,
            })
        };
        let (trigger, offscreen) = (int("trigger"), int("offscreen"));
        if trigger.is_some_and(|index| index != 7) || offscreen.is_some_and(|index| index != 6) {
            let list = |index: Option<i64>, default: i64| -> Vec<TriggerBinding> {
                button(index.unwrap_or(default))
                    .map(TriggerBinding::aim_pad)
                    .into_iter()
                    .collect()
            };
            config.actions[ModeFamily::Stick.index()] = Some(ZapperActions {
                trigger: list(trigger, 7),
                offscreen: list(offscreen, 6),
                buttons: ZapperActions::defaults(ModeFamily::Stick).buttons,
                mat: Default::default(),
                runner: Default::default(),
                boxes: std::array::from_fn(|_| Vec::new()),
            });
        }
        config.clamp();
        Some(config)
    }
}

/// The highest axis number an aim can name.
pub const MAX_AXIS_INDEX: i32 = 31;
/// The axes of a pad with a mapping: the four of the sticks, then the two triggers.
pub const STANDARD_AXES: i32 = pad::AXIS_COUNT + pad::TRIGGER_COUNT;
/// How many raw axes are looked at on a pad without a mapping.
pub const RAW_AXES_SCANNED: i32 = 16;

/// How many axes of `device` an aim can be on.
#[must_use]
pub fn axis_count(device: &dyn GamepadDevice) -> i32 {
    if device.is_standard() {
        STANDARD_AXES
    } else {
        RAW_AXES_SCANNED
    }
}

/// The value of axis `index` of `device`, -1 to 1, counted the way the screen is: to the right
/// and downwards. On a pad with a mapping 0 to 3 are the sticks (left X, left Y, right X,
/// right Y) and 4, 5 the triggers (0 to 1); on another, the raw axis of that number.
#[must_use]
pub fn axis_value(device: &dyn GamepadDevice, index: i32) -> f32 {
    if device.is_standard() && index >= pad::AXIS_COUNT {
        let trigger = index - pad::AXIS_COUNT;
        return if trigger < pad::TRIGGER_COUNT {
            device.value(PhysicalControl::trigger(trigger))
        } else {
            0.0
        };
    }
    let value =
        device.value(PhysicalControl::axis(index, 1)) - device.value(PhysicalControl::axis(index, -1));
    // The pads with a mapping count their vertical axes upwards, the screen downwards.
    if device.is_standard() && index % 2 == 1 {
        -value
    } else {
        value
    }
}

/// The corners of a gun's calibration, in the order they are aimed at.
pub const CORNERS: usize = 4;

/// The calibration of a gun that reports a point of the screen: what it reported while aimed at
/// the four corners of a rectangle of the screen (top left, top right, bottom right, bottom
/// left), and that rectangle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GunCalibration {
    /// What the gun reported at each corner, in its own screen pixels.
    pub corners: [[f32; 2]; CORNERS],
    /// The rectangle the corners are those of, in screen pixels: left, top, width, height.
    pub target: [f32; 4],
}

impl GunCalibration {
    /// The calibration of the four `corners` reported for `target`; none when they do not
    /// enclose anything (a gun that did not move, corners aimed at twice).
    #[must_use]
    pub fn new(corners: [[f32; 2]; CORNERS], target: [f32; 4]) -> Option<Self> {
        let finite = corners.iter().flatten().chain(&target).all(|v| v.is_finite());
        // Twice the area of the four-sided shape (the shoelace sum).
        let area: f32 = (0..CORNERS)
            .map(|index| {
                let [x0, y0] = corners[index];
                let [x1, y1] = corners[(index + 1) % CORNERS];
                x0 * y1 - x1 * y0
            })
            .sum();
        (finite && area.abs() > 1.0 && target[2] > 0.0 && target[3] > 0.0)
            .then_some(Self { corners, target })
    }

    /// The point of the screen the gun aims at when it reports `point`.
    #[must_use]
    pub fn apply(&self, point: [f32; 2]) -> [f32; 2] {
        let [u, v] = inverse_bilinear(point, self.corners);
        [
            self.target[0] + u * self.target[2],
            self.target[1] + v * self.target[3],
        ]
    }

    /// [`GunCalibration::apply`] for a device whose reported point is a perspective view of the
    /// screen (the Wii Remote's camera): the four corners solved as one perspective, exact
    /// wherever the emitters sit in the screen's plane. The bilinear patch when the corners
    /// allow no perspective.
    #[must_use]
    pub fn apply_perspective(&self, point: [f32; 2]) -> [f32; 2] {
        use zax_platform::input::wiimote::aim::Homography;
        let [left, top, width, height] = self.target;
        let screen = [
            [left, top],
            [left + width, top],
            [left + width, top + height],
            [left, top + height],
        ];
        Homography::between(self.corners, screen)
            .and_then(|view| view.map(point))
            .filter(|found| found.iter().all(|value| value.is_finite()))
            .unwrap_or_else(|| self.apply(point))
    }

    /// The persisted form.
    #[must_use]
    pub fn write(&self) -> Value {
        let number = |value: f32| Value::from(f64::from(value));
        let mut entry = Map::new();
        entry.insert(
            "corners".to_owned(),
            Value::Array(
                self.corners
                    .iter()
                    .map(|corner| Value::Array(corner.iter().copied().map(number).collect()))
                    .collect(),
            ),
        );
        entry.insert(
            "target".to_owned(),
            Value::Array(self.target.iter().copied().map(number).collect()),
        );
        Value::Object(entry)
    }

    /// Reads a persisted form.
    #[must_use]
    #[allow(clippy::cast_possible_truncation)] // screen coordinates
    pub fn read(node: &Value) -> Option<Self> {
        let numbers = |node: &Value, count: usize| -> Option<Vec<f32>> {
            let list = node.as_array()?;
            (list.len() == count)
                .then(|| list.iter().map(|v| v.as_f64().map(|v| v as f32)).collect())
                .flatten()
        };
        let list = node.get("corners")?.as_array()?;
        if list.len() != CORNERS {
            return None;
        }
        let mut corners = [[0.0; 2]; CORNERS];
        for (corner, node) in corners.iter_mut().zip(list) {
            let point = numbers(node, 2)?;
            *corner = [point[0], point[1]];
        }
        let target = numbers(node.get("target")?, 4)?;
        Self::new(corners, [target[0], target[1], target[2], target[3]])
    }
}

/// Where `point` is in the four-sided shape of `corners` (top left, top right, bottom right,
/// bottom left): 0 to 1 across and down inside it, beyond outside.
#[allow(clippy::many_single_char_names)] // the usual names of the inverse of a bilinear patch
fn inverse_bilinear(point: [f32; 2], corners: [[f32; 2]; CORNERS]) -> [f32; 2] {
    let sub = |a: [f32; 2], b: [f32; 2]| [a[0] - b[0], a[1] - b[1]];
    let cross = |a: [f32; 2], b: [f32; 2]| a[0] * b[1] - a[1] * b[0];
    let [p0, p1, p2, p3] = corners;
    let e = sub(p1, p0);
    let f = sub(p3, p0);
    let g = [p0[0] - p1[0] + p2[0] - p3[0], p0[1] - p1[1] + p2[1] - p3[1]];
    let h = sub(point, p0);
    let k2 = cross(g, f);
    let k1 = cross(e, f) + cross(h, g);
    let k0 = cross(h, e);
    // Across, once down is known, by the larger of the two denominators.
    let across = |v: f32| {
        let (dx, dy) = (e[0] + g[0] * v, e[1] + g[1] * v);
        if dx.abs() >= dy.abs() {
            (h[0] - f[0] * v) / dx
        } else {
            (h[1] - f[1] * v) / dy
        }
    };
    let scale = cross(e, f).abs().max(1.0);
    if k2.abs() <= scale * 1e-6 {
        // The sides are parallel: one solution.
        let v = if k1.abs() > f32::EPSILON { -k0 / k1 } else { 0.0 };
        return [across(v), v];
    }
    let discriminant = (k1 * k1 - 4.0 * k0 * k2).max(0.0).sqrt();
    let outside = |value: f32| (value - value.clamp(0.0, 1.0)).abs();
    let first = (-k1 - discriminant) / (2.0 * k2);
    let second = (-k1 + discriminant) / (2.0 * k2);
    let candidates = [[across(first), first], [across(second), second]];
    // The solution inside the shape, or the nearer to it.
    let distance = |uv: [f32; 2]| outside(uv[0]) + outside(uv[1]);
    if distance(candidates[0]) <= distance(candidates[1]) {
        candidates[0]
    } else {
        candidates[1]
    }
}

/// How far an axis has to move, from where it rested, to be the one the player pushed.
const DETECTION_PUSH: f32 = 0.6;
/// How close to its rest every axis has to come back before the next push is listened to.
const DETECTION_REST: f32 = 0.25;

/// Where the detection of the aim's axes is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DetectionStep {
    /// Waiting for the stick pushed to the right.
    PushRight,
    /// The horizontal axis is known; waiting for the stick to come back to rest.
    Release,
    /// Waiting for the stick pushed downwards.
    PushDown,
    /// Both axes are known.
    Done,
}

/// Finds the two axes of the aim from what the player does: the stick pushed to the right, then
/// downwards. Each push gives the axis that moved and whether it is turned round.
#[derive(Debug, Clone, PartialEq)]
pub struct AxisDetection {
    step: DetectionStep,
    /// Where each axis rested when the detection started (a trigger read as an axis, a
    /// throttle, do not rest at 0).
    rest: Vec<f32>,
    found: [Option<AimAxis>; 2],
}

impl AxisDetection {
    /// Starts on `device` as it stands now, which is taken as its rest.
    #[must_use]
    pub fn start(device: &dyn GamepadDevice) -> Self {
        Self {
            step: DetectionStep::PushRight,
            rest: (0..axis_count(device))
                .map(|index| axis_value(device, index))
                .collect(),
            found: [None, None],
        }
    }

    /// Where the detection is.
    #[must_use]
    pub const fn step(&self) -> DetectionStep {
        self.step
    }

    /// The horizontal axis, once known.
    #[must_use]
    pub const fn horizontal(&self) -> Option<AimAxis> {
        self.found[0]
    }

    /// Both axes, once the detection is done.
    #[must_use]
    pub fn axes(&self) -> Option<[AimAxis; 2]> {
        Some([self.found[0]?, self.found[1]?])
    }

    /// Looks at `device` once (every frame while the detection runs) and says where it is.
    pub fn update(&mut self, device: &dyn GamepadDevice) -> DetectionStep {
        let moved: Vec<f32> = self
            .rest
            .iter()
            .zip(0..)
            .map(|(rest, index)| axis_value(device, index) - rest)
            .collect();
        // The axis pushed the furthest, the horizontal one left out once it is known.
        let pushed = |skip: Option<i32>| {
            moved
                .iter()
                .zip(0..)
                .filter(|(_, index)| Some(*index) != skip)
                .max_by(|a, b| a.0.abs().total_cmp(&b.0.abs()))
                .filter(|(value, _)| value.abs() >= DETECTION_PUSH)
                .map(|(value, index)| AimAxis {
                    index,
                    invert: *value < 0.0,
                })
        };
        match self.step {
            DetectionStep::PushRight => {
                if let Some(axis) = pushed(None) {
                    self.found[0] = Some(axis);
                    self.step = DetectionStep::Release;
                }
            }
            DetectionStep::Release => {
                if moved.iter().all(|value| value.abs() <= DETECTION_REST) {
                    self.step = DetectionStep::PushDown;
                }
            }
            DetectionStep::PushDown => {
                if let Some(axis) = pushed(self.found[0].map(|axis| axis.index)) {
                    self.found[1] = Some(axis);
                    self.step = DetectionStep::Done;
                }
            }
            DetectionStep::Done => {}
        }
        self.step
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_calibration_maps_its_corners_onto_its_rectangle() {
        // A gun that reports a skewed, shrunk screen.
        let corners = [[100.0, 80.0], [1800.0, 60.0], [1850.0, 1000.0], [90.0, 1040.0]];
        let calibration = GunCalibration::new(corners, [0.0, 0.0, 1920.0, 1080.0]).unwrap();
        let expected = [[0.0, 0.0], [1920.0, 0.0], [1920.0, 1080.0], [0.0, 1080.0]];
        for (corner, expected) in corners.into_iter().zip(expected) {
            let [x, y] = calibration.apply(corner);
            assert!((x - expected[0]).abs() < 0.5 && (y - expected[1]).abs() < 0.5, "{x} {y}");
        }
        // The middle of the four corners is near the middle of the screen.
        let [x, y] = calibration.apply([960.0, 545.0]);
        assert!((x - 960.0).abs() < 40.0 && (y - 540.0).abs() < 40.0, "{x} {y}");
        // A gun that did not move gives no calibration.
        assert!(GunCalibration::new([[5.0, 5.0]; 4], [0.0, 0.0, 1920.0, 1080.0]).is_none());
    }

    #[test]
    fn a_straight_calibration_is_a_scale() {
        let corners = [[0.0, 0.0], [100.0, 0.0], [100.0, 50.0], [0.0, 50.0]];
        let calibration = GunCalibration::new(corners, [10.0, 20.0, 200.0, 100.0]).unwrap();
        let [x, y] = calibration.apply([50.0, 25.0]);
        assert!((x - 110.0).abs() < 1e-3 && (y - 70.0).abs() < 1e-3, "{x} {y}");
        // Outside its corners the gun aims outside the rectangle.
        let [x, _] = calibration.apply([-10.0, 25.0]);
        assert!((x + 10.0).abs() < 1e-3, "{x}");
        let read = GunCalibration::read(&calibration.write()).unwrap();
        assert_eq!(calibration, read);
    }

    #[test]
    fn a_zapper_round_trips_through_its_persisted_form() {
        let mut config = ZapperConfig {
            mode: AimMode::StickRelative,
            raw_device: r"\\?\HID#VID_16C0".to_owned(),
            pad: PadRef::Pad("Some: Pad".to_owned()),
            axes: [
                AimAxis { index: 2, invert: true },
                AimAxis { index: 5, invert: false },
            ],
            dead_zone: 0.25,
            speed: 2.5,
            zone: AimZone::Picture,
            sight: false,
            ..ZapperConfig::default()
        };
        config.set_triggers(
            ZapperAction::Trigger,
            &[
                TriggerBinding::new(
                    TriggerDevice::Keyboard,
                    TriggerControl::Physical(PhysicalControl::key(32)),
                ),
                TriggerBinding::new(
                    TriggerDevice::Raw("gun: 1".to_owned()),
                    TriggerControl::Mouse(MOUSE_MIDDLE),
                ),
                // A third one is not kept.
                TriggerBinding::aim_mouse(MOUSE_LEFT),
            ],
        );
        assert_eq!(2, config.actions().trigger.len());
        assert_eq!(config, ZapperConfig::read(&config.write()));
        // An empty or broken form is the default Zapper.
        assert_eq!(ZapperConfig::default(), ZapperConfig::read(&Value::Null));
    }

    #[test]
    fn the_slot_of_a_port() {
        assert_eq!(ZapperSlot::Main, ZapperSlot::of_port(1, [false, true]));
        assert_eq!(ZapperSlot::Main, ZapperSlot::of_port(1, [true, true]));
        assert_eq!(ZapperSlot::Second, ZapperSlot::of_port(0, [true, true]));
        // A Zapper alone on port 1 is the player's gun.
        assert_eq!(ZapperSlot::Main, ZapperSlot::of_port(0, [true, false]));
    }
}
