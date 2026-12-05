//! Feeds the SDL events of the window to Dear `ImGui`: the pointer, the wheel, the typed text and
//! the keys the widgets use (the C# `ImGuiController` read them from `Silk.NET`). The upstream
//! `imgui-sdl2-support` crate needs `sdl2` 0.37 and the application uses 0.38, whose native
//! `links` key makes the two impossible to build together.

use imgui::{BackendFlags, ConfigFlags, Io, Key, MouseButton};
use sdl2::controller::{Axis, Button};
use sdl2::event::Event;
use sdl2::keyboard::{Mod, Scancode};
use sdl2::mouse::MouseButton as SdlButton;
use zax_platform::input::control::{standard_gamepad, PhysicalControl};
use zax_platform::input::wiimote::report::buttons as remote_buttons;
use zax_platform::input::wiimote::session::ExtensionState;
use zax_platform::input::GamepadHub;

use super::handheld::pad::{PadButton, PadState};

/// The system clipboard as `ImGui` reads and writes it: without it, a text field can neither
/// copy nor paste (the account fields of RetroAchievements, owner request).
pub struct SdlClipboard(pub sdl2::clipboard::ClipboardUtil);

impl imgui::ClipboardBackend for SdlClipboard {
    fn get(&mut self) -> Option<String> {
        if self.0.has_clipboard_text() {
            self.0.clipboard_text().ok()
        } else {
            None
        }
    }

    fn set(&mut self, value: &str) {
        // A clipboard that refuses the text leaves it as it was: nothing else to do.
        let _ = self.0.set_clipboard_text(value);
    }
}

/// The state between events: how the window's coordinates scale to the drawable's.
#[derive(Debug, Clone, Copy)]
#[allow(clippy::struct_excessive_bools)] // independent switches of each kind of platform
pub struct SdlPlatform {
    scale: [f32; 2],
    /// Whether the pointer events are dropped: `--ui-shots` photographs the interface as it is
    /// laid out, not as the host cursor happens to hover it (the C# capture has no pointer).
    ignore_pointer: bool,
    /// Whether the game-controller events drive the interface (the handheld mode): they feed
    /// `ImGui`'s gamepad keys and the [`PadState`] the handheld screens read.
    gamepad: bool,
    /// The [`PadState`] alone: the desktop's console mode reads it, `ImGui` does not.
    feeds_pad: bool,
    /// Whether the face buttons stand for the handheld's at the same places (the desktop: an
    /// `XInput` pad labels A the bottom button, a handheld the right one) rather than by label.
    positional: bool,
    pad: PadState,
    /// Lot SBS: 0 for one picture, 1 for Half SBS (the interface at the window's size, squeezed
    /// into each half), 2 for Full SBS (the interface at half the window's width, in each half).
    stereo: u8,
    /// The drawable's width, in pixels, where the pointer's half is found.
    drawable_width: f32,
    /// The buttons held on the pads SDL sends no event for (the Wii Remotes the program reads
    /// itself), one bit per entry of [`OTHER_PAD_BUTTONS`].
    other_pads: u32,
}

impl Default for SdlPlatform {
    fn default() -> Self {
        Self::new()
    }
}

impl SdlPlatform {
    /// A platform whose coordinates are the window's.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            scale: [1.0, 1.0],
            ignore_pointer: false,
            gamepad: false,
            feeds_pad: true,
            positional: true,
            pad: PadState::new(),
            stereo: 0,
            drawable_width: 0.0,
            other_pads: 0,
        }
    }

    /// A platform for the screenshot capture: the cursor, the buttons and the wheel of the host
    /// never reach the interface.
    #[must_use]
    pub const fn for_capture() -> Self {
        Self {
            scale: [1.0, 1.0],
            ignore_pointer: true,
            gamepad: false,
            feeds_pad: false,
            positional: false,
            pad: PadState::new(),
            stereo: 0,
            drawable_width: 0.0,
            other_pads: 0,
        }
    }

    /// A platform for the handheld mode: no pointer, and the gamepad navigates the interface.
    #[must_use]
    pub const fn for_handheld() -> Self {
        Self {
            scale: [1.0, 1.0],
            ignore_pointer: true,
            gamepad: true,
            feeds_pad: true,
            positional: false,
            pad: PadState::new(),
            stereo: 0,
            drawable_width: 0.0,
            other_pads: 0,
        }
    }

    /// Declares the gamepad to `ImGui` when this platform feeds it: the navigation flag, and the
    /// backend flag that says the keys are driven.
    pub fn configure(&self, io: &mut Io) {
        if self.gamepad {
            io.config_flags |= ConfigFlags::NAV_ENABLE_GAMEPAD | ConfigFlags::NO_MOUSE;
            io.backend_flags |= BackendFlags::HAS_GAMEPAD;
        }
    }

    /// The gamepad as the handheld screens read it.
    #[must_use]
    pub const fn pad(&self) -> &PadState {
        &self.pad
    }

    /// The gamepad, to move its clock and clear its presses.
    pub const fn pad_mut(&mut self) -> &mut PadState {
        &mut self.pad
    }

    /// The buttons held this frame on the pads SDL sends no event for (`held`: one bit per
    /// entry of [`OTHER_PAD_BUTTONS`]): the ones that changed are pressed or released as a
    /// game controller's would be.
    pub fn feed_other_pads(&mut self, io: &mut Io, held: u32) {
        // A remote's own A and B are the handheld's A (validate) and B (cancel), wherever this
        // platform puts those two on a game controller.
        let (validate, cancel) = if self.positional {
            (OTHER_PADS_EAST, OTHER_PADS_SOUTH)
        } else {
            (OTHER_PADS_SOUTH, OTHER_PADS_EAST)
        };
        let mut held = held;
        if held & OTHER_PADS_VALIDATE != 0 {
            held |= validate;
        }
        if held & OTHER_PADS_CANCEL != 0 {
            held |= cancel;
        }
        held &= !(OTHER_PADS_VALIDATE | OTHER_PADS_CANCEL);
        let changed = held ^ self.other_pads;
        self.other_pads = held;
        if !self.feeds_pad || changed == 0 {
            return;
        }
        for (index, (_, button)) in OTHER_PAD_BUTTONS.iter().enumerate() {
            let bit = 1_u32 << index;
            if changed & bit != 0 {
                self.press(io, *button, held & bit != 0);
            }
        }
    }

    /// Passes one SDL event on.
    #[allow(clippy::cast_precision_loss)] // pixel coordinates are far below 2^24
    pub fn handle_event(&mut self, io: &mut Io, event: &Event) {
        if self.feeds_pad {
            self.handle_gamepad_event(io, event);
        }
        if self.ignore_pointer
            && matches!(
                event,
                Event::MouseMotion { .. }
                    | Event::MouseButtonDown { .. }
                    | Event::MouseButtonUp { .. }
                    | Event::MouseWheel { .. }
            )
        {
            return;
        }
        match event {
            Event::MouseMotion { x, y, .. } => {
                let x = self.eye_x(*x as f32 * self.scale[0]);
                io.add_mouse_pos_event([x, *y as f32 * self.scale[1]]);
            }
            Event::MouseButtonDown { mouse_btn, .. } => button(io, *mouse_btn, true),
            Event::MouseButtonUp { mouse_btn, .. } => button(io, *mouse_btn, false),
            Event::MouseWheel {
                precise_x,
                precise_y,
                ..
            } => io.add_mouse_wheel_event([*precise_x, *precise_y]),
            Event::TextInput { text, .. } => {
                for character in text.chars() {
                    io.add_input_character(character);
                }
            }
            Event::KeyDown {
                scancode, keymod, ..
            } => key(io, *scancode, *keymod, true),
            Event::KeyUp {
                scancode, keymod, ..
            } => key(io, *scancode, *keymod, false),
            _ => {}
        }
    }

    /// A game-controller event: the button or the stick reaches the pad state and `ImGui`.
    fn handle_gamepad_event(&mut self, io: &mut Io, event: &Event) {
        match event {
            // Android's Back (its Home is the system's): the handheld's Menu button.
            Event::KeyDown {
                scancode: Some(Scancode::AcBack),
                repeat: false,
                ..
            } => self.pad.set(PadButton::Menu, true),
            Event::KeyUp {
                scancode: Some(Scancode::AcBack),
                ..
            } => self.pad.set(PadButton::Menu, false),
            Event::ControllerButtonDown { button, .. } => self.press(io, *button, true),
            Event::ControllerButtonUp { button, .. } => self.press(io, *button, false),
            Event::ControllerAxisMotion { axis, value, .. } => {
                self.move_stick(io, *axis, *value);
            }
            _ => {}
        }
    }

    fn press(&mut self, io: &mut Io, button: Button, down: bool) {
        let Some((pad_button, key)) = pad_mapping(button) else {
            return;
        };
        let pad_button = if self.positional {
            at_handheld_place(pad_button)
        } else {
            pad_button
        };
        self.pad.set(pad_button, down);
        if let Some(key) = key.filter(|_| self.gamepad) {
            io.add_key_event(key, down);
        }
    }

    fn move_stick(&mut self, io: &mut Io, axis: Axis, value: i16) {
        let horizontal = match axis {
            Axis::LeftX => true,
            Axis::LeftY => false,
            Axis::TriggerLeft => {
                self.pad.set(PadButton::L2, value > i16::MAX / 2);
                return;
            }
            Axis::TriggerRight => {
                self.pad.set(PadButton::R2, value > i16::MAX / 2);
                return;
            }
            _ => return,
        };
        self.pad.set_axis(horizontal, value);
        if !self.gamepad {
            return;
        }
        let (negative, positive) = if horizontal {
            (Key::GamepadLStickLeft, Key::GamepadLStickRight)
        } else {
            (Key::GamepadLStickUp, Key::GamepadLStickDown)
        };
        let amount = f32::from(value) / f32::from(i16::MAX);
        io.add_key_analog_event(negative, amount < 0.0, (-amount).max(0.0));
        io.add_key_analog_event(positive, amount > 0.0, amount.max(0.0));
    }

    /// Lot SBS: how the interface is shown (0 one picture, 1 Half SBS, 2 Full SBS).
    pub const fn set_stereo(&mut self, stereo: u8) {
        self.stereo = stereo;
    }

    /// Lot SBS: the interface's x of the pointer at drawable `x`: the place in its half, the
    /// half stretched back to the whole width in Half SBS.
    fn eye_x(&self, x: f32) -> f32 {
        let half = self.drawable_width / 2.0;
        if self.stereo == 0 || half <= 0.0 {
            return x;
        }
        let within = if x >= half { x - half } else { x };
        if self.stereo == 1 {
            within * 2.0
        } else {
            within
        }
    }

    /// Sets the size of the frame to draw and the time since the previous one.
    #[allow(clippy::cast_precision_loss)] // window sizes are far below 2^24
    pub fn prepare_frame(
        &mut self,
        io: &mut Io,
        window: (u32, u32),
        drawable: (u32, u32),
        delta_seconds: f32,
    ) {
        self.drawable_width = drawable.0 as f32;
        // Lot SBS: in Full SBS each eye has half the width, and the interface with it.
        let width = if self.stereo == 2 {
            (drawable.0 / 2).max(1)
        } else {
            drawable.0
        };
        io.display_size = [width as f32, drawable.1 as f32];
        io.delta_time = delta_seconds.max(1.0e-5);
        if window.0 > 0 && window.1 > 0 {
            self.scale = [
                drawable.0 as f32 / window.0 as f32,
                drawable.1 as f32 / window.1 as f32,
            ];
        }
    }
}

/// The buttons of a pad SDL sends no event for, by the standard numbering, and the
/// game-controller button each one stands for.
pub const OTHER_PAD_BUTTONS: [(i32, Button); 13] = [
    (standard_gamepad::D_PAD_UP, Button::DPadUp),
    (standard_gamepad::D_PAD_DOWN, Button::DPadDown),
    (standard_gamepad::D_PAD_LEFT, Button::DPadLeft),
    (standard_gamepad::D_PAD_RIGHT, Button::DPadRight),
    (standard_gamepad::SOUTH, Button::A),
    (standard_gamepad::EAST, Button::B),
    (standard_gamepad::WEST, Button::X),
    (standard_gamepad::NORTH, Button::Y),
    (standard_gamepad::LEFT_BUMPER, Button::LeftShoulder),
    (standard_gamepad::RIGHT_BUMPER, Button::RightShoulder),
    (standard_gamepad::BACK, Button::Back),
    (standard_gamepad::START, Button::Start),
    (standard_gamepad::GUIDE, Button::Guide),
];

/// The bit of the menu (guide) button in what [`other_pads_held`] gives: the last entry of
/// [`OTHER_PAD_BUTTONS`].
pub const OTHER_PADS_MENU: u32 = 1 << 12;

const OTHER_PADS_SOUTH: u32 = 1 << 4;
const OTHER_PADS_EAST: u32 = 1 << 5;
const OTHER_PADS_WEST: u32 = 1 << 6;
const OTHER_PADS_NORTH: u32 = 1 << 7;
/// The bits, above those of [`OTHER_PAD_BUTTONS`], of a Wii Remote's own A (which validates in
/// the interface) and B, its trigger (which cancels).
pub const OTHER_PADS_VALIDATE: u32 = 1 << 13;
pub const OTHER_PADS_CANCEL: u32 = 1 << 14;

/// The buttons held on the hub's pads SDL sends no event for (the Wii Remotes), as
/// [`SdlPlatform::feed_other_pads`] takes them. A remote's own A and B come as
/// [`OTHER_PADS_VALIDATE`] and [`OTHER_PADS_CANCEL`], not as the face buttons their numbers
/// stand for (which change with the extension plugged).
#[must_use]
pub fn other_pads_held(hub: &dyn GamepadHub) -> u32 {
    let mut held = 0;
    for device in hub.devices() {
        let Some(remote) = device.wii_remote() else {
            continue;
        };
        let mut own = 0;
        for (index, (code, _)) in OTHER_PAD_BUTTONS.iter().enumerate() {
            if device.value(PhysicalControl::button(*code)) > 0.5 {
                own |= 1_u32 << index;
            }
        }
        let state = remote.state();
        // Where the remote's A and B are on the standard numbering (`device::map_held`).
        own &= !match state.extension {
            Some(ExtensionState::Nunchuk(..)) => OTHER_PADS_SOUTH | OTHER_PADS_EAST,
            Some(ExtensionState::Classic(..)) => 0,
            _ => OTHER_PADS_NORTH | OTHER_PADS_WEST,
        };
        if state.buttons & remote_buttons::A != 0 {
            own |= OTHER_PADS_VALIDATE;
        }
        if state.buttons & remote_buttons::B != 0 {
            own |= OTHER_PADS_CANCEL;
        }
        held |= own;
    }
    held
}

/// The handheld button and the `ImGui` gamepad key a game-controller button stands for.
const fn pad_mapping(button: Button) -> Option<(PadButton, Option<Key>)> {
    Some(match button {
        Button::DPadUp => (PadButton::Up, Some(Key::GamepadDpadUp)),
        Button::DPadDown => (PadButton::Down, Some(Key::GamepadDpadDown)),
        Button::DPadLeft => (PadButton::Left, Some(Key::GamepadDpadLeft)),
        Button::DPadRight => (PadButton::Right, Some(Key::GamepadDpadRight)),
        Button::A => (PadButton::A, Some(Key::GamepadFaceDown)),
        Button::B => (PadButton::B, Some(Key::GamepadFaceRight)),
        Button::X => (PadButton::X, Some(Key::GamepadFaceLeft)),
        Button::Y => (PadButton::Y, Some(Key::GamepadFaceUp)),
        Button::LeftShoulder => (PadButton::L1, Some(Key::GamepadL1)),
        Button::RightShoulder => (PadButton::R1, Some(Key::GamepadR1)),
        Button::Back => (PadButton::Select, Some(Key::GamepadBack)),
        Button::Start => (PadButton::Start, Some(Key::GamepadStart)),
        Button::Guide => (PadButton::Menu, None),
        _ => return None,
    })
}

/// The handheld button at the place of a face button named `labelled` on an `XInput` pad: a
/// handheld has A on the right, B at the bottom, X on top and Y on the left.
const fn at_handheld_place(labelled: PadButton) -> PadButton {
    match labelled {
        PadButton::A => PadButton::B,
        PadButton::B => PadButton::A,
        PadButton::X => PadButton::Y,
        PadButton::Y => PadButton::X,
        other => other,
    }
}

fn button(io: &mut Io, button: SdlButton, down: bool) {
    let mapped = match button {
        SdlButton::Left => MouseButton::Left,
        SdlButton::Right => MouseButton::Right,
        SdlButton::Middle => MouseButton::Middle,
        SdlButton::X1 => MouseButton::Extra1,
        SdlButton::X2 => MouseButton::Extra2,
        SdlButton::Unknown => return,
    };
    io.add_mouse_button_event(mapped, down);
}

fn key(io: &mut Io, scancode: Option<Scancode>, modifiers: Mod, down: bool) {
    io.add_key_event(
        Key::ModCtrl,
        modifiers.intersects(Mod::LCTRLMOD | Mod::RCTRLMOD),
    );
    io.add_key_event(
        Key::ModShift,
        modifiers.intersects(Mod::LSHIFTMOD | Mod::RSHIFTMOD),
    );
    io.add_key_event(
        Key::ModAlt,
        modifiers.intersects(Mod::LALTMOD | Mod::RALTMOD),
    );
    io.add_key_event(
        Key::ModSuper,
        modifiers.intersects(Mod::LGUIMOD | Mod::RGUIMOD),
    );
    if let Some(mapped) = scancode.and_then(imgui_key) {
        io.add_key_event(mapped, down);
    }
}

/// The `ImGui` key for the keys the widgets read: navigation, editing and the clipboard letters.
fn imgui_key(scancode: Scancode) -> Option<Key> {
    Some(match scancode {
        Scancode::Tab => Key::Tab,
        Scancode::Left => Key::LeftArrow,
        Scancode::Right => Key::RightArrow,
        Scancode::Up => Key::UpArrow,
        Scancode::Down => Key::DownArrow,
        Scancode::PageUp => Key::PageUp,
        Scancode::PageDown => Key::PageDown,
        Scancode::Home => Key::Home,
        Scancode::End => Key::End,
        Scancode::Insert => Key::Insert,
        Scancode::Delete => Key::Delete,
        Scancode::Backspace => Key::Backspace,
        Scancode::Space => Key::Space,
        Scancode::Return => Key::Enter,
        Scancode::KpEnter => Key::KeypadEnter,
        Scancode::Escape => Key::Escape,
        Scancode::A => Key::A,
        Scancode::C => Key::C,
        Scancode::V => Key::V,
        Scancode::X => Key::X,
        Scancode::Y => Key::Y,
        Scancode::Z => Key::Z,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn motion() -> Event {
        Event::MouseMotion {
            timestamp: 0,
            window_id: 0,
            which: 0,
            mousestate: sdl2::mouse::MouseState::from_sdl_state(0),
            x: 120,
            y: 80,
            xrel: 0,
            yrel: 0,
        }
    }

    fn press() -> Event {
        Event::MouseButtonDown {
            timestamp: 0,
            window_id: 0,
            which: 0,
            mouse_btn: SdlButton::Left,
            clicks: 1,
            x: 120,
            y: 80,
        }
    }

    /// The desktop's pad has the handheld's face buttons at their places (owner request): an
    /// `XInput` pad labels A the bottom button, a handheld the right one.
    #[test]
    fn the_desktop_face_buttons_are_the_handhelds_at_the_same_places() {
        assert_eq!(PadButton::A, at_handheld_place(PadButton::B));
        assert_eq!(PadButton::B, at_handheld_place(PadButton::A));
        assert_eq!(PadButton::X, at_handheld_place(PadButton::Y));
        assert_eq!(PadButton::Y, at_handheld_place(PadButton::X));
        assert_eq!(PadButton::Start, at_handheld_place(PadButton::Start));
        assert!(SdlPlatform::new().positional);
        assert!(!SdlPlatform::for_handheld().positional);
    }

    /// Dear `ImGui` allows one context per process, so the platforms are checked in turn.
    #[test]
    fn a_capture_platform_ignores_the_host_cursor_and_buttons() {
        let mut context = imgui::Context::create();
        context.io_mut().display_size = [800.0, 600.0];
        let _ = context.fonts().build_rgba32_texture();

        let mut capture = SdlPlatform::for_capture();
        capture.handle_event(context.io_mut(), &motion());
        capture.handle_event(context.io_mut(), &press());
        context.new_frame();
        // The pointer stays where Dear ImGui starts it: nowhere (far off screen).
        let position = context.io().mouse_pos;
        assert!(position[0] < -1.0e6 && position[1] < -1.0e6, "{position:?}");
        assert!(!context.io().mouse_down[0]);
        let _ = context.render();

        SdlPlatform::new().handle_event(context.io_mut(), &motion());
        context.new_frame();
        assert_eq!(context.io().mouse_pos, [120.0, 80.0]);
        let _ = context.render();

        // The handheld platform declares the gamepad to Dear ImGui and feeds the pad state; the
        // desktop one feeds the pad of its console mode only, and the capture one neither.
        let start = Event::ControllerButtonDown {
            timestamp: 0,
            which: 0,
            button: Button::Start,
        };
        let mut handheld = SdlPlatform::for_handheld();
        handheld.configure(context.io_mut());
        assert!(context
            .io()
            .config_flags
            .contains(ConfigFlags::NAV_ENABLE_GAMEPAD));
        assert!(context
            .io()
            .backend_flags
            .contains(BackendFlags::HAS_GAMEPAD));
        handheld.handle_event(context.io_mut(), &start);
        assert!(handheld.pad().is_held(PadButton::Start));
        context.io_mut().config_flags = ConfigFlags::empty();
        let mut desktop = SdlPlatform::new();
        desktop.configure(context.io_mut());
        assert!(!context
            .io()
            .config_flags
            .contains(ConfigFlags::NAV_ENABLE_GAMEPAD));
        desktop.handle_event(context.io_mut(), &start);
        assert!(desktop.pad().is_held(PadButton::Start));
        let mut capture = SdlPlatform::for_capture();
        capture.handle_event(context.io_mut(), &start);
        assert!(!capture.pad().is_held(PadButton::Start));
    }
    #[test]
    fn the_standard_buttons_reach_the_handheld_buttons_and_the_imgui_keys() {
        assert_eq!(
            Some((PadButton::A, Some(Key::GamepadFaceDown))),
            pad_mapping(Button::A)
        );
        assert_eq!(
            Some((PadButton::L1, Some(Key::GamepadL1))),
            pad_mapping(Button::LeftShoulder)
        );
        assert_eq!(Some((PadButton::Menu, None)), pad_mapping(Button::Guide));
        assert_eq!(None, pad_mapping(Button::LeftStick));
    }
}
