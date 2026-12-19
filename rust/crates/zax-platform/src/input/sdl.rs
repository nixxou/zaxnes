//! The SDL implementation of the input devices.
//!
//! The window loop feeds every SDL event to [`SdlInput::handle_event`]; the keyboard and the
//! pointer are snapshots of what those events said, and the gamepad hub reopens its devices
//! when SDL reports a plug or an unplug (REQ-INP-024).

use super::wiimote::{self, WiimoteDevice};
use std::borrow::Cow;
use std::fmt;

use sdl2::controller::{Axis, Button, GameController};
use sdl2::event::Event;
use sdl2::joystick::Joystick;
use sdl2::mouse::{MouseButton, MouseUtil};
use sdl2::{GameControllerSubsystem, JoystickSubsystem};

use super::calibration;
use super::control::{standard_gamepad as pad, PhysicalControl, PhysicalControlKind};
use super::devices::{
    is_virtual_reality, GamepadDevice, GamepadHub, KeyboardDevice, PointerDevice,
};
use super::keys::Key;
use super::pad_facts::{self, PadFacts};
use super::pad_type::PadType;
use super::xinput_ids;
use crate::PlatformError;

/// Highest GLFW key code plus one.
const KEY_SLOTS: usize = 349;

/// The keyboard: physical key positions (DEC-08-5), as reported by SDL scancodes.
pub struct SdlKeyboard {
    held: [bool; KEY_SLOTS],
}

impl SdlKeyboard {
    fn new() -> Self {
        Self {
            held: [false; KEY_SLOTS],
        }
    }

    fn set(&mut self, key: Key, down: bool) {
        // Key codes are positive and below `KEY_SLOTS` by construction of the key table.
        if let Some(slot) = usize::try_from(key.code())
            .ok()
            .and_then(|i| self.held.get_mut(i))
        {
            *slot = down;
        }
    }
}

impl KeyboardDevice for SdlKeyboard {
    fn is_down(&self, key_code: i32) -> bool {
        // A code outside the table simply is not pressed; a binding file written on another
        // backend must not fail (REQ-INP-052).
        key_code > 0
            && usize::try_from(key_code)
                .ok()
                .and_then(|i| self.held.get(i))
                .copied()
                .unwrap_or(false)
    }

    fn collect_held_keys(&self, keys: &mut Vec<i32>) {
        keys.extend(
            Key::ALL
                .iter()
                .filter(|key| self.is_down(key.code()))
                .map(|key| key.code()),
        );
    }
}

/// The mouse: position, the two buttons the game reads, the wheel and the cursor.
pub struct SdlPointer {
    mouse: MouseUtil,
    position: [f32; 2],
    left: bool,
    right: bool,
    wheel: f32,
}

impl SdlPointer {
    fn new(mouse: MouseUtil) -> Self {
        mouse.show_cursor(true);
        Self {
            mouse,
            position: [0.0; 2],
            left: false,
            right: false,
            wheel: 0.0,
        }
    }
}

impl PointerDevice for SdlPointer {
    fn position(&self) -> [f32; 2] {
        self.position
    }

    fn left_button(&self) -> bool {
        self.left
    }

    fn right_button(&self) -> bool {
        self.right
    }

    fn take_wheel_notches(&mut self) -> f32 {
        std::mem::take(&mut self.wheel)
    }

    fn cursor_visible(&self) -> bool {
        self.mouse.is_cursor_showing()
    }

    fn set_cursor_visible(&mut self, visible: bool) {
        self.mouse.show_cursor(visible);
    }
}

impl Drop for SdlPointer {
    /// Shows the cursor again (REQ-INP-111).
    fn drop(&mut self) {
        self.mouse.show_cursor(true);
    }
}

/// SDL reports axes as `i16`; the pads of Silk.NET reported −1 to 1.
fn normalised(raw: i16) -> f32 {
    (f32::from(raw) / 32767.0).max(-1.0)
}

/// The other axis of the same stick, for the radial dead zone of REQ-INP-031.
fn paired_axis(axis: i32) -> Option<i32> {
    match axis {
        pad::LEFT_STICK_X => Some(pad::LEFT_STICK_Y),
        pad::LEFT_STICK_Y => Some(pad::LEFT_STICK_X),
        pad::RIGHT_STICK_X => Some(pad::RIGHT_STICK_Y),
        pad::RIGHT_STICK_Y => Some(pad::RIGHT_STICK_X),
        _ => None,
    }
}

fn button_of(code: i32) -> Option<Button> {
    Some(match code {
        pad::SOUTH => Button::A,
        pad::EAST => Button::B,
        pad::WEST => Button::X,
        pad::NORTH => Button::Y,
        pad::LEFT_BUMPER => Button::LeftShoulder,
        pad::RIGHT_BUMPER => Button::RightShoulder,
        pad::BACK => Button::Back,
        pad::START => Button::Start,
        pad::GUIDE => Button::Guide,
        pad::LEFT_STICK => Button::LeftStick,
        pad::RIGHT_STICK => Button::RightStick,
        pad::D_PAD_UP => Button::DPadUp,
        pad::D_PAD_RIGHT => Button::DPadRight,
        pad::D_PAD_DOWN => Button::DPadDown,
        pad::D_PAD_LEFT => Button::DPadLeft,
        _ => return None,
    })
}

/// A gamepad with the standard Xbox-style mapping of REQ-INP-020.
pub struct SdlGamepad {
    controller: GameController,
    name: String,
    facts: PadFacts,
    /// The light last given to the pad, so that SDL is only called when it changes.
    light: Option<([u8; 3], Option<u32>)>,
}

impl SdlGamepad {
    fn new(controller: GameController, facts: PadFacts) -> Self {
        let name = controller.name();
        // The identity is the persistence key of the pad's binding set (REQ-INP-025). SDL
        // exposes the readable name here, so two identical pads share one set, which is what
        // the original does as well ("a model or an instance", SPEC-08 §2).
        let name = if name.trim().is_empty() {
            "Gamepad".to_owned()
        } else {
            name
        };
        // Lot MIC: the accelerometer of a pad that has one (`DualShock` 4, `DualSense`, Switch
        // pads), read for a shake. SDL keeps it off until asked; a refusal leaves it off.
        #[cfg(feature = "pad-sensors")]
        if controller.has_sensor(sdl2::sensor::SensorType::Accelerometer) {
            let _ = controller.sensor_set_enabled(sdl2::sensor::SensorType::Accelerometer, true);
        }
        Self {
            controller,
            name,
            facts,
            light: None,
        }
    }

    fn is_button_down(&self, code: i32) -> bool {
        button_of(code).is_some_and(|button| self.controller.button(button))
    }

    fn raw_axis(&self, index: i32) -> f32 {
        // The scene frame and SPEC-08 §4.3 both count the vertical axis upwards; SDL counts
        // it downwards.
        let (axis, up) = match index {
            pad::LEFT_STICK_X => (Axis::LeftX, false),
            pad::LEFT_STICK_Y => (Axis::LeftY, true),
            pad::RIGHT_STICK_X => (Axis::RightX, false),
            pad::RIGHT_STICK_Y => (Axis::RightY, true),
            _ => return 0.0,
        };
        let value = normalised(self.controller.axis(axis));
        if up {
            -value
        } else {
            value
        }
    }

    fn raw_trigger(&self, index: i32) -> f32 {
        match index {
            pad::LEFT_TRIGGER => normalised(self.controller.axis(Axis::TriggerLeft)),
            pad::RIGHT_TRIGGER => normalised(self.controller.axis(Axis::TriggerRight)),
            _ => 0.0,
        }
    }
}

impl GamepadDevice for SdlGamepad {
    fn identity(&self) -> &str {
        &self.name
    }

    fn display_name(&self) -> &str {
        &self.name
    }

    fn is_standard(&self) -> bool {
        true
    }

    fn pad_type(&self) -> PadType {
        self.facts.pad_type
    }

    fn has_light(&self) -> bool {
        self.controller.has_led()
    }

    fn set_light(&mut self, color: [u8; 3], player: Option<u32>) {
        if self.light == Some((color, player)) || !self.controller.has_led() {
            return;
        }
        // The player index first: SDL gives the light the player's default colour with it.
        // A pad that refuses is left as it is; the next change tries again.
        let indexed = self.controller.set_player_index(player).is_ok();
        let lit = self.controller.set_led(color[0], color[1], color[2]).is_ok();
        if indexed && lit {
            self.light = Some((color, player));
        }
    }

    #[cfg(feature = "pad-sensors")]
    fn acceleration(&self) -> Option<[f32; 3]> {
        /// SDL gives metres per second squared.
        const G: f32 = 9.806_65;
        let sensor = sdl2::sensor::SensorType::Accelerometer;
        if !self.controller.sensor_enabled(sensor) {
            return None;
        }
        let mut data = [0.0_f32; 3];
        self.controller.sensor_get_data(sensor, &mut data).ok()?;
        Some(data.map(|value| value / G))
    }

    fn facts(&self) -> Cow<'_, PadFacts> {
        Cow::Borrowed(&self.facts)
    }

    fn value(&self, control: PhysicalControl) -> f32 {
        match control.kind {
            PhysicalControlKind::Button => f32::from(u8::from(self.is_button_down(control.code))),
            PhysicalControlKind::Axis => {
                let other = paired_axis(control.code).map_or(0.0, |axis| self.raw_axis(axis));
                calibration::half_axis(self.raw_axis(control.code), other, control.direction)
            }
            PhysicalControlKind::Trigger => calibration::trigger(self.raw_trigger(control.code)),
            PhysicalControlKind::Key | PhysicalControlKind::None => 0.0,
        }
    }

    fn collect_active_controls(&self, controls: &mut Vec<PhysicalControl>) {
        for button in 0..pad::BUTTON_COUNT {
            if self.is_button_down(button) {
                controls.push(PhysicalControl::button(button));
            }
        }
        for axis in 0..pad::AXIS_COUNT {
            for direction in [1, -1] {
                let half = PhysicalControl::axis(axis, direction);
                if calibration::is_pressed(self.value(half)) {
                    controls.push(half);
                }
            }
        }
        for trigger in 0..pad::TRIGGER_COUNT {
            let control = PhysicalControl::trigger(trigger);
            if calibration::is_pressed(self.value(control)) {
                controls.push(control);
            }
        }
    }
}

/// A joystick with no standard mapping, whose raw buttons and axes can still be bound by
/// remapping (REQ-INP-021).
pub struct SdlJoystick {
    joystick: Joystick,
    name: String,
    facts: PadFacts,
}

impl SdlJoystick {
    fn new(joystick: Joystick, facts: PadFacts) -> Self {
        let name = joystick.name();
        let name = if name.trim().is_empty() {
            "Joystick".to_owned()
        } else {
            name
        };
        Self {
            joystick,
            name,
            facts,
        }
    }

    fn is_button_down(&self, code: i32) -> bool {
        // A device that vanished mid-frame reads as released; the hub drops it at the next
        // plug or unplug event.
        u32::try_from(code).is_ok_and(|index| self.joystick.button(index).unwrap_or(false))
    }

    fn raw_axis(&self, index: i32) -> f32 {
        // Same as above: a vanished device reads as centred.
        u32::try_from(index)
            .ok()
            .and_then(|index| self.joystick.axis(index).ok())
            .map_or(0.0, normalised)
    }
}

impl GamepadDevice for SdlJoystick {
    fn identity(&self) -> &str {
        &self.name
    }

    fn display_name(&self) -> &str {
        &self.name
    }

    fn is_standard(&self) -> bool {
        false
    }

    fn facts(&self) -> Cow<'_, PadFacts> {
        Cow::Borrowed(&self.facts)
    }

    fn value(&self, control: PhysicalControl) -> f32 {
        match control.kind {
            PhysicalControlKind::Button => f32::from(u8::from(self.is_button_down(control.code))),
            // A generic axis has no known pair, so the dead zone is applied to that axis alone.
            PhysicalControlKind::Axis => {
                calibration::half_axis(self.raw_axis(control.code), 0.0, control.direction)
            }
            _ => 0.0,
        }
    }

    fn collect_active_controls(&self, controls: &mut Vec<PhysicalControl>) {
        for button in 0..self.joystick.num_buttons() {
            if let Ok(code) = i32::try_from(button) {
                if self.is_button_down(code) {
                    controls.push(PhysicalControl::button(code));
                }
            }
        }
        for axis in 0..self.joystick.num_axes() {
            let Ok(index) = i32::try_from(axis) else {
                continue;
            };
            for direction in [1, -1] {
                let half = PhysicalControl::axis(index, direction);
                if calibration::is_pressed(self.value(half)) {
                    controls.push(half);
                }
            }
        }
    }
}

/// The gamepad hub over SDL: the connected non-VR pads, refreshed when SDL reports a plug or
/// an unplug so that it is visible at the next frame (REQ-INP-024, REQ-INP-041).
pub struct SdlGamepadHub {
    controllers: GameControllerSubsystem,
    joysticks: JoystickSubsystem,
    /// SDL's pads first, then the Wii Remotes the program drives itself (lot WIIMOTE).
    devices: Vec<Box<dyn GamepadDevice>>,
    /// How many of [`Self::devices`] are SDL's.
    sdl_count: usize,
    /// The device paths of the Wii Remotes open, in the order of the end of [`Self::devices`].
    remote_paths: Vec<String>,
    /// When the Wii Remotes were last looked for.
    remote_scan: Option<std::time::Instant>,
    /// The Bluetooth passthrough, while it is open.
    passthrough: Option<wiimote::passthrough::Host>,
    dirty: bool,
}

impl SdlGamepadHub {
    fn new(controllers: GameControllerSubsystem, joysticks: JoystickSubsystem) -> Self {
        let mut hub = Self {
            controllers,
            joysticks,
            devices: Vec::new(),
            sdl_count: 0,
            remote_paths: Vec::new(),
            remote_scan: None,
            passthrough: None,
            dirty: true,
        };
        hub.poll();
        hub
    }

    /// What SDL says of the joystick at `index`.
    fn facts_of(&self, index: u32, name: &str, mapped: bool) -> PadFacts {
        let guid = self
            .joysticks
            .device_guid(index)
            .map(|guid| guid.string())
            .unwrap_or_default();
        let (ids, path) = device_ids_and_path(index);
        PadFacts {
            path,
            player_index: self
                .joysticks
                .player_index_for_device_id(index)
                .ok()
                .flatten(),
            ..PadFacts::from_sdl(name, &guid, mapped, ids)
        }
    }

    fn reopen(&mut self) -> Result<(), String> {
        // The Wii Remotes stay as they are: only SDL's pads are opened again.
        let remotes: Vec<Box<dyn GamepadDevice>> = self.devices.drain(self.sdl_count..).collect();
        self.devices.clear();
        self.sdl_count = 0;
        let result = self.reopen_sdl();
        self.sdl_count = self.devices.len();
        self.devices.extend(remotes);
        result
    }

    /// Drops the Wii Remotes that stopped answering and, every [`wiimote::SCAN_SECONDS`], opens
    /// the ones Windows connected since (lot WIIMOTE).
    fn follow_remotes(&mut self) {
        let mut index = self.sdl_count;
        while index < self.devices.len() {
            if self.devices[index].is_lost() {
                self.devices.remove(index);
                self.remote_paths.remove(index - self.sdl_count);
            } else {
                index += 1;
            }
        }
        if let Some(host) = &mut self.passthrough {
            for (path, remote) in host.poll() {
                self.remote_paths.push(path);
                self.devices.push(Box::new(remote));
            }
        }
        let now = std::time::Instant::now();
        if self
            .remote_scan
            .is_some_and(|last| now.duration_since(last).as_secs_f32() < wiimote::SCAN_SECONDS)
        {
            return;
        }
        self.remote_scan = Some(now);
        for found in wiimote::windows_hid::list() {
            if self.remote_paths.iter().any(|path| path.eq_ignore_ascii_case(&found.path)) {
                continue;
            }
            if let Some(remote) = WiimoteDevice::open(&found) {
                self.remote_paths.push(found.path.clone());
                self.devices.push(Box::new(remote));
            }
        }
    }

    fn reopen_sdl(&mut self) -> Result<(), String> {
        // What the system says of each pad first, every pad together: which XInput slot is whose
        // and which is probably virtual is told from all of them.
        let mut found: Vec<(u32, PadFacts)> = Vec::new();
        for index in 0..self.joysticks.num_joysticks()? {
            let mapped = self.controllers.is_game_controller(index);
            let name = if mapped {
                self.controllers.name_for_index(index)
            } else {
                self.joysticks.name_for_index(index)
            }
            .map_err(|e| e.to_string())?;
            if is_virtual_reality(&name) {
                continue;
            }
            let facts = self.facts_of(index, &name, mapped);
            if handled_as_remote(&name, facts.vendor, facts.product) {
                // The program reads the Wii Remote itself: SDL's bare joystick of it would be a
                // second pad, without a mapping.
                continue;
            }
            found.push((index, facts));
        }
        let mut facts: Vec<PadFacts> = found.iter().map(|(_, facts)| facts.clone()).collect();
        pad_facts::link_xinput(&mut facts, &xinput_ids::slots().0);
        for ((index, _), facts) in found.into_iter().zip(facts) {
            if facts.mapped {
                let controller = self.controllers.open(index).map_err(|e| e.to_string())?;
                self.devices
                    .push(Box::new(SdlGamepad::new(controller, facts)));
            } else {
                let joystick = self.joysticks.open(index).map_err(|e| e.to_string())?;
                self.devices
                    .push(Box::new(SdlJoystick::new(joystick, facts)));
            }
        }
        Ok(())
    }
}

/// Whether SDL's joystick is a Wii Remote the program reads itself (on Windows, through the
/// remote's own HID device): by its ids, or by its name when SDL has no ids for it.
fn handled_as_remote(name: &str, vendor: Option<u16>, product: Option<u16>) -> bool {
    cfg!(windows)
        && (vendor
            .zip(product)
            .is_some_and(|(vendor, product)| wiimote::is_remote(vendor, product))
            || wiimote::windows_pair::is_remote_name(name))
}

/// The USB vendor, product and version SDL reports for the joystick at `index` (zeros when it
/// knows none) and the path of the device. The safe wrapper has no call for them by index.
fn device_ids_and_path(index: u32) -> ((u16, u16, u16), Option<String>) {
    let Ok(index) = i32::try_from(index) else {
        return ((0, 0, 0), None);
    };
    // SAFETY: plain SDL queries by device index on the initialised joystick subsystem (the hub
    // holds it); an index out of range gives zeros and a null path. The path is a NUL-terminated
    // string SDL owns, copied before the next SDL call.
    unsafe {
        let ids = (
            sdl2::sys::SDL_JoystickGetDeviceVendor(index),
            sdl2::sys::SDL_JoystickGetDeviceProduct(index),
            sdl2::sys::SDL_JoystickGetDeviceProductVersion(index),
        );
        let path = sdl2::sys::SDL_JoystickPathForIndex(index);
        let path = (!path.is_null())
            .then(|| std::ffi::CStr::from_ptr(path).to_string_lossy().into_owned())
            .filter(|path| !path.is_empty());
        (ids, path)
    }
}

impl GamepadHub for SdlGamepadHub {
    fn devices(&self) -> &[Box<dyn GamepadDevice>] {
        &self.devices
    }

    fn devices_mut(&mut self) -> &mut [Box<dyn GamepadDevice>] {
        &mut self.devices
    }

    fn poll(&mut self) {
        if self.dirty {
            // A device that cannot be opened right now (it was unplugged between the event and
            // this call) is transient: the list stays as far as it got and the next frame
            // retries.
            self.dirty = self.reopen().is_err();
        }
        self.follow_remotes();
        for device in &mut self.devices[self.sdl_count..] {
            device.update();
        }
    }

    fn open_passthrough(
        &mut self,
        adapter: &wiimote::passthrough::AdapterInfo,
        keys: wiimote::passthrough::Pairings,
    ) -> Result<(), String> {
        // The adapter is let go before it is opened again.
        self.passthrough = None;
        self.passthrough = Some(wiimote::passthrough::Host::open(adapter, keys)?);
        Ok(())
    }

    fn close_passthrough(&mut self) {
        self.passthrough = None;
    }

    fn passthrough_status(&self) -> Option<wiimote::passthrough::HostStatus> {
        self.passthrough
            .as_ref()
            .map(wiimote::passthrough::Host::status)
    }

    fn sync_passthrough(&mut self) {
        if let Some(host) = &self.passthrough {
            host.sync();
        }
    }

    fn take_passthrough_keys(&mut self) -> Option<wiimote::passthrough::Pairings> {
        self.passthrough
            .as_mut()
            .and_then(wiimote::passthrough::Host::take_keys)
    }
}

/// Everything the input layer reads from SDL: keyboard, pointer and gamepads.
pub struct SdlInput {
    /// The keyboard, by physical position.
    pub keyboard: SdlKeyboard,
    /// The mouse.
    pub pointer: SdlPointer,
    /// The gamepads.
    pub gamepads: SdlGamepadHub,
    /// The touch pad (Rust-only): a virtual gamepad among `gamepads` while it is shown.
    pub touch: super::touch::TouchPad,
    /// A finger of the touch pad holds the pointer's left button (it turns the camera).
    touch_drag: bool,
    /// A finger holds the pointer's right button: the trigger of a Zapper on the pointer.
    touch_shot: bool,
}

impl SdlInput {
    /// Opens the input subsystems of `sdl`.
    ///
    /// # Errors
    /// [`PlatformError`] if SDL cannot initialise the controller or joystick subsystem.
    pub fn new(sdl: &sdl2::Sdl) -> Result<Self, PlatformError> {
        Ok(Self {
            keyboard: SdlKeyboard::new(),
            pointer: SdlPointer::new(sdl.mouse()),
            gamepads: SdlGamepadHub::new(sdl.game_controller()?, sdl.joystick()?),
            touch: super::touch::TouchPad::new(!cfg!(target_os = "android")),
            touch_drag: false,
            touch_shot: false,
        })
    }

    /// Once a frame, just before the frame reads the pointer: a Zapper on the touch screen
    /// shoots where a finger went down since the last read, even if it was lifted already, and
    /// while one touches (the right button, its trigger). Decided here, not as the events come:
    /// a frame may pump its events several times, and whether the game has a Zapper on the
    /// touch screen is only known for sure at this read.
    pub fn before_touch_sample(&mut self) {
        if let Some(point) = self.touch.take_shot() {
            self.pointer.position = point;
            self.pointer.right = true;
            self.touch_shot = true;
        } else if self.touch_shot && self.touch.zapper_finger().is_none() {
            self.pointer.right = false;
            self.touch_shot = false;
        }
    }

    /// Updates the snapshots with one SDL event.
    pub fn handle_event(&mut self, event: &Event) {
        if super::touch::fingers_followed() {
            self.touch.handle_event(event);
            self.follow_touch_camera();
        }
        match event {
            Event::KeyDown {
                scancode: Some(scancode),
                ..
            } => {
                if let Some(key) = Key::from_scancode(*scancode) {
                    self.keyboard.set(key, true);
                }
            }
            Event::KeyUp {
                scancode: Some(scancode),
                ..
            } => {
                if let Some(key) = Key::from_scancode(*scancode) {
                    self.keyboard.set(key, false);
                }
            }
            // Web build, in game: the mouse is one of the pad's fingers (see
            // `TouchPad::holds_mouse`); its buttons and moves reach the pointer through it.
            Event::MouseMotion { .. } | Event::MouseButtonDown { .. }
                if self.touch.holds_mouse() => {}
            #[allow(clippy::cast_precision_loss)] // pixel coordinates are far below 2^24
            Event::MouseMotion { x, y, .. } => self.pointer.position = [*x as f32, *y as f32],
            Event::MouseButtonDown { mouse_btn, .. } => self.set_button(*mouse_btn, true),
            Event::MouseButtonUp { mouse_btn, .. } => self.set_button(*mouse_btn, false),
            Event::MouseWheel { precise_y, .. } => self.pointer.wheel += precise_y,
            Event::ControllerDeviceAdded { .. }
            | Event::ControllerDeviceRemoved { .. }
            | Event::JoyDeviceAdded { .. }
            | Event::JoyDeviceRemoved { .. } => self.gamepads.dirty = true,
            _ => {}
        }
    }

    /// The fingers turning and pinching the camera stand for the mouse's drag and wheel, so the
    /// camera follows them as it follows the mouse, with the same smoothing (Rust-only).
    fn follow_touch_camera(&mut self) {
        if !self.touch.drives_pointer() {
            return;
        }
        if let Some(point) = self.touch.zapper_finger() {
            self.pointer.position = point;
            self.pointer.right = true;
            self.touch_shot = true;
        }
        if let Some(point) = self.touch.camera_finger() {
            self.pointer.position = point;
            self.pointer.left = true;
            self.touch_drag = true;
        } else if self.touch_drag {
            self.pointer.left = false;
            self.touch_drag = false;
        }
        self.pointer.wheel += self.touch.take_zoom();
    }

    fn set_button(&mut self, button: MouseButton, down: bool) {
        match button {
            MouseButton::Left => self.pointer.left = down,
            MouseButton::Right => self.pointer.right = down,
            _ => {}
        }
    }
}

impl fmt::Debug for SdlInput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SdlInput")
            .field("gamepads", &self.gamepads.devices.len())
            .finish_non_exhaustive()
    }
}
