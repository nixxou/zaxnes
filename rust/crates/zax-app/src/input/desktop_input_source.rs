//! Samples the keyboard, the pointer and the gamepads into one [`InputSnapshot`] per displayed
//! frame (SPEC-08 §3), through the bindings and the pad assignment.

use crate::input::zapper_config::{AimMode, PadRef, ZapperSlot};
use zax_platform::input::calibration;
use zax_platform::input::{
    GamepadDevice, GamepadHub, Key, KeyboardDevice, PhysicalControl, PointerDevice,
};

use super::gamepad_assignment::GamepadAssignment;
use super::hotkey::{ConsoleShortcut, HotkeyButton, HotkeyStatus, PadLayer};
use super::input_action::{InputAction, PLAYER_COUNT};
use super::input_bindings::InputBindings;
use super::input_snapshot::InputSnapshot;
use super::pad_model::PadEvent;
use super::rebinding_session::{PadAccess, RebindingSession};
use crate::persistence::input_binding_store::{InputBindingStore, NullInputBindingStore};

/// The devices a sample reads, lent by their owner for the duration of the call.
pub struct DeviceRefs<'a> {
    /// The keyboard, if there is one.
    pub keyboard: Option<&'a dyn KeyboardDevice>,
    /// The pointer, if there is one.
    pub pointer: Option<&'a mut dyn PointerDevice>,
    /// The gamepads.
    pub hub: &'a mut dyn GamepadHub,
}

/// The input layer as the loop sees it.
#[allow(clippy::struct_excessive_bools)] // independent facts the loop tells the layer
pub struct DesktopInputSource {
    bindings: InputBindings,
    pads: GamepadAssignment,
    rebinding: RebindingSession,
    store: Box<dyn InputBindingStore>,
    saved_revision: u64,
    triggered: Vec<String>,
    held_commands: Vec<String>,
    /// The keys an application shortcut consumed and that are still down: the game does not see
    /// them until they are released and pressed again.
    consumed_keys: Vec<i32>,
    last_pointer: [f32; 2],
    has_pointer: bool,
    /// What opens the Wii Remotes' Bluetooth adapter and keeps its pairings (lot WIIMOTE).
    pub passthrough: super::wiimote_passthrough::PassthroughRunner,
    /// The search that links Wii Remotes with Windows' own Bluetooth.
    pub pairing: super::wiimote_pairing::PairingRunner,
    /// Whether the interface has the keyboard (a text field has focus), so that no action is
    /// read from it.
    pub keyboard_captured_by_ui: bool,
    /// Whether the pointer is over the interface.
    pub pointer_over_ui: bool,
    /// Size of the render target, which the Zapper aims in.
    pub render_target_size: [f32; 2],
    /// Which ports of the running game hold a Zapper (lot CONTROLLER): the left stick of the
    /// pad that aims one leaves the d-pad alone.
    pub zapper_ports: [bool; 2],
    /// Lot MIC: whether the running game reads the Famicom's microphone: the pad control of its
    /// held action is then the microphone's, a shortcut on it moves to Hotkey + control.
    pub microphone_game: bool,
    /// Whether the running game is made for the pachinko controller: player one's right
    /// trigger is then its lever, a shortcut on it moves to Hotkey + control.
    pub pachinko_game: bool,
    /// Whether the running game has the Arkanoid paddle: player one's L2 and R2 then turn its
    /// knob (by default), a shortcut on them moves to Hotkey + control.
    pub paddle_game: bool,
    /// Whether the console interface's menu button is held (P4): Guide of any pad, Android's
    /// Back. It counts as the Hotkey button of the players' pads while that button is Guide,
    /// so that a system whose pad does not report its Guide button has the combinations too.
    pub menu_button_held: bool,
    /// Whether an adapter for four players is plugged for the game in play (or asked for
    /// whatever the game): players three and four then have their pads.
    pub four_players: bool,
    /// The Hotkey layer of each player's pad on the last sample.
    layers: [Option<PadLayer>; PLAYER_COUNT],
    /// Lot ROB: the left stick's click of a player's pad, free of any other use: held on
    /// the last sample, and pressed on this one.
    free_left_stick: (bool, bool),
    /// Lot MIC: what the microphone's sources read on the last frame (the Controls window shows
    /// it).
    pub microphone_meter: super::microphone::MicrophoneMeter,
    hotkey_status: HotkeyStatus,
    /// The samples left during which a capture of the Controls window holds the devices
    /// ([`Self::hold_for_capture`]).
    capture_hold: u8,
}

impl DesktopInputSource {
    /// Creates a source over `bindings`, writing them through `store` whenever they change.
    #[must_use]
    pub fn new(bindings: InputBindings, store: Box<dyn InputBindingStore>) -> Self {
        let saved_revision = bindings.revision();
        Self {
            bindings,
            pads: GamepadAssignment::new(),
            rebinding: RebindingSession::new(),
            store,
            saved_revision,
            triggered: Vec::new(),
            held_commands: Vec::new(),
            consumed_keys: Vec::new(),
            last_pointer: [0.0, 0.0],
            has_pointer: false,
            passthrough: super::wiimote_passthrough::PassthroughRunner::default(),
            pairing: super::wiimote_pairing::PairingRunner::default(),
            keyboard_captured_by_ui: false,
            pointer_over_ui: false,
            render_target_size: [1.0, 1.0],
            zapper_ports: [false, false],
            microphone_game: false,
            pachinko_game: false,
            paddle_game: false,
            menu_button_held: false,
            layers: std::array::from_fn(|_| None),
            free_left_stick: (false, false),
            microphone_meter: super::microphone::MicrophoneMeter::default(),
            four_players: false,
            hotkey_status: HotkeyStatus::default(),
            capture_hold: 0,
        }
    }

    /// A source over the default bindings that is never written anywhere.
    #[must_use]
    pub fn unsaved() -> Self {
        Self::new(InputBindings::new(), Box::new(NullInputBindingStore))
    }

    /// The bindings.
    #[must_use]
    pub const fn bindings(&self) -> &InputBindings {
        &self.bindings
    }

    /// The pad assignment.
    #[must_use]
    pub const fn pads(&self) -> &GamepadAssignment {
        &self.pads
    }

    /// The capture in progress.
    #[must_use]
    pub const fn rebinding(&self) -> &RebindingSession {
        &self.rebinding
    }

    /// A capture of the Controls window listens (lot CONTROLLER P5): said at every frame it
    /// does, it keeps the actions and the commands of the devices silent for the next sample
    /// and the one after, so that the control that ends the capture does nothing else.
    pub const fn hold_for_capture(&mut self) {
        self.capture_hold = 2;
    }

    /// Whether a capture has the devices: the rebinding session's, or the Controls window's.
    /// Neither the actions nor the shortcuts of the keyboard run meanwhile (REQ-INP-047).
    #[must_use]
    pub const fn capture_in_progress(&self) -> bool {
        self.rebinding.suppresses_actions() || self.capture_hold > 0
    }

    /// Lot LIGHTGUN: the identity of the pad playing `player`, if one is assigned.
    #[must_use]
    pub fn assigned_pad(&self, player: usize) -> Option<&str> {
        self.pads.assigned_identity(player)
    }

    /// The pads plugged in and unplugged under the players since the last call (lot CONTROLLER):
    /// what the pause on unplug and the notices read.
    pub fn take_pad_events(&mut self) -> Vec<PadEvent> {
        self.pads.take_events()
    }

    /// What the Hotkey button of the players' pads did on the last sample (P4): whether it is
    /// held, whether a combination ran with it, whether the pads have combinations, and
    /// whether a shortcut is moved to Hotkey + control in the game in play.
    #[must_use]
    pub const fn hotkey_status(&self) -> HotkeyStatus {
        self.hotkey_status
    }

    /// The Hotkey layer of the pad of `player` on the last sample, none without a pad.
    #[must_use]
    pub fn pad_layer_of(&self, player: usize) -> Option<&PadLayer> {
        self.layers.get(player).and_then(Option::as_ref)
    }

    /// Whether the console's fixed button `shortcut` runs, its button being `pressed` on the
    /// console interface's pad: not while a Zapper of the game has its control without the
    /// Hotkey held, nor while the Hotkey makes that control a combination's.
    #[must_use]
    pub fn console_button(&self, shortcut: ConsoleShortcut, pressed: bool) -> bool {
        let control = shortcut.control(self.bindings.console_buttons_by_position());
        pressed
            && self
                .layers
                .iter()
                .flatten()
                .all(|layer| layer.console_fires(control, true))
    }

    /// Whether the console's fixed button `shortcut` is moved to Hotkey + control in the game
    /// in play.
    #[must_use]
    pub fn console_button_moved(&self, shortcut: ConsoleShortcut) -> bool {
        let control = shortcut.control(self.bindings.console_buttons_by_position());
        self.layers
            .iter()
            .flatten()
            .any(|layer| layer.is_taken(control))
    }

    /// Whether the Hotkey button of `pad` is held now.
    fn hotkey_held_on(&self, pad: &dyn GamepadDevice) -> bool {
        let button = self.bindings.hotkey_button();
        (button == HotkeyButton::Guide && self.menu_button_held)
            || button
                .control()
                .is_some_and(|control| pad.is_standard() && gamepad_pressed(pad, control))
    }

    /// The Hotkey layer of `pad`, which plays `player`, as the devices stand now.
    fn pad_layer(&self, player: usize, pad: &dyn GamepadDevice) -> PadLayer {
        let standard = pad.is_standard();
        let held = self.hotkey_held_on(pad);
        let set = self.bindings.find_gamepad(pad.identity());
        let mut taken = self
            .bindings
            .zapper_pad_controls(pad.identity(), Some(player), self.zapper_ports);
        if self.microphone_game {
            for control in super::microphone::taken_controls(set) {
                if !taken.contains(&control) {
                    taken.push(control);
                }
            }
        }
        if self.paddle_game {
            for control in super::paddle::taken_controls(self.bindings.paddle(), Some(player)) {
                if !taken.contains(&control) {
                    taken.push(control);
                }
            }
        }
        if self.pachinko_game {
            for control in super::pachinko::taken_controls(self.bindings.pachinko(), Some(player)) {
                if !taken.contains(&control) {
                    taken.push(control);
                }
            }
        }
        let by_position = self.bindings.console_buttons_by_position();
        let console: Vec<PhysicalControl> = ConsoleShortcut::ALL
            .into_iter()
            .filter(|shortcut| standard && *shortcut != ConsoleShortcut::Menu)
            .map(|shortcut| shortcut.control(by_position))
            .collect();
        PadLayer::new(
            set,
            &console,
            held,
            taken,
        )
    }

    /// Lot ROB: whether the left stick of a player's pad was clicked on this sample, when
    /// nothing else uses that click on that pad: not the Hotkey button, no binding of its set,
    /// no Zapper of the game. The left one (owner request): the right one's click is taken by
    /// default (the menu on the desktop, the rollback in the console mode and on Android).
    #[must_use]
    pub const fn free_left_stick_pressed(&self) -> bool {
        self.free_left_stick.1
    }

    /// Reads the left stick's click for [`Self::free_left_stick_pressed`].
    fn follow_left_stick(&mut self, hub: &dyn GamepadHub) {
        let click = PhysicalControl::button(zax_platform::input::standard_gamepad::LEFT_STICK);
        if self.bindings.hotkey_button() == HotkeyButton::LeftStick {
            self.free_left_stick = (false, false);
            return;
        }
        let mut held = false;
        for player in 0..PLAYER_COUNT {
            let Some(pad) = self.pads.device(hub, player) else {
                continue;
            };
            // The microphone's binding does not count: no game has both the robot and the
            // microphone, so L3 does each in its own games.
            let microphone = super::binding_target::BindingTarget::Action(InputAction::MICROPHONE);
            let bound = self.bindings.find_gamepad(pad.identity()).is_some_and(|set| {
                set.bindings().iter().any(|(target, control)| {
                    *target != microphone && control.with_hotkey(false) == click
                })
            });
            let taken = self
                .bindings
                .zapper_pad_controls(pad.identity(), Some(player), self.zapper_ports)
                .contains(&click);
            held |= pad.is_standard() && !bound && !taken && gamepad_pressed(pad, click);
        }
        self.free_left_stick = (held, held && !self.free_left_stick.0);
    }

    /// Reads the Hotkey layers of the players' pads, and what the Hotkey does on this sample.
    fn follow_hotkey(&mut self, hub: &dyn GamepadHub) {
        self.follow_left_stick(hub);
        let button = self.bindings.hotkey_button();
        let mut status = HotkeyStatus {
            held: button == HotkeyButton::Guide && self.menu_button_held,
            ..HotkeyStatus::default()
        };
        let mut pressed: Vec<PhysicalControl> = Vec::new();
        for player in 0..PLAYER_COUNT {
            let Some(pad) = self.pads.device(hub, player) else {
                self.layers[player] = None;
                continue;
            };
            // A pad seen for the first time gets its set here.
            let _ = self.pads.gamepad_bindings(hub, &mut self.bindings, player);
            let layer = self.pad_layer(player, pad);
            status.held |= layer.hotkey_held;
            status.combos |= layer.has_combos();
            status.moved |= layer.has_moves();
            if layer.hotkey_held {
                pressed.clear();
                pad.collect_active_controls(&mut pressed);
                status.combined |= pressed.iter().any(|control| layer.uses_in_a_combo(*control));
            }
            self.layers[player] = Some(layer);
        }
        self.hotkey_status = status;
    }

    /// The commands whose binding went down on the last sample, on their rising edge.
    #[must_use]
    pub fn triggered_commands(&self) -> &[String] {
        &self.triggered
    }

    /// The store the bindings are written through.
    #[must_use]
    pub fn store(&self) -> &dyn InputBindingStore {
        self.store.as_ref()
    }

    /// Loads the bindings from the store, and takes the result as the saved state.
    pub fn load(&mut self) {
        self.store.load(&mut self.bindings);
        self.saved_revision = self.bindings.revision();
    }

    /// Edits the bindings and the pad assignment, then writes the bindings if they changed
    /// (REQ-INP-051: the original only writes at exit; writing after each change as well is
    /// the recommended behaviour, so nothing is lost on a hard kill).
    pub fn edit<R>(
        &mut self,
        edit: impl FnOnce(&mut InputBindings, &mut GamepadAssignment, &mut RebindingSession) -> R,
    ) -> R {
        let result = edit(&mut self.bindings, &mut self.pads, &mut self.rebinding);
        self.flush_changes();
        result
    }

    /// Writes the bindings when they changed since the last write.
    pub fn flush_changes(&mut self) {
        let revision = self.bindings.revision();
        if revision != self.saved_revision {
            self.store.save(&self.bindings);
            self.saved_revision = revision;
        }
    }

    /// Keys that an application shortcut consumed on this press (Alt+Enter, Ctrl+O...): neither
    /// the actions nor the commands see them until they are released.
    pub fn consume_keys(&mut self, keys: impl IntoIterator<Item = i32>) {
        for key in keys {
            if !self.consumed_keys.contains(&key) {
                self.consumed_keys.push(key);
            }
        }
    }

    /// Turns on the IR camera of each Wii Remote a Zapper aims with, at that Zapper's
    /// sensitivity, and off the others' (lot WIIMOTE). A remote keeps the request it was given:
    /// its own state machine sends nothing when nothing changes.
    fn follow_ir_cameras(&self, hub: &mut dyn GamepadHub) {
        let wanted: Vec<(String, usize)> = [ZapperSlot::Main, ZapperSlot::Second, ZapperSlot::Paddle]
            .into_iter()
            .map(|slot| self.bindings.zapper(slot))
            .filter(|config| config.mode == AimMode::WiiRemote)
            .filter_map(|config| {
                let identity = match &config.pad {
                    PadRef::Player(player) => self.pads.assigned_identity(*player)?.to_owned(),
                    PadRef::Pad(identity) => identity.clone(),
                };
                Some((identity, config.ir_sensitivity))
            })
            .collect();
        for device in hub.devices_mut() {
            if device.wii_remote().is_none() {
                continue;
            }
            let level = wanted
                .iter()
                .find(|(identity, _)| identity.eq_ignore_ascii_case(device.identity()))
                .map(|(_, level)| *level);
            device.set_ir_camera(level);
            device.set_wii_hold(self.bindings.passthrough().hold);
        }
    }

    /// Samples every device once for the displayed frame.
    pub fn sample(&mut self, real_seconds: f32, devices: DeviceRefs<'_>) -> InputSnapshot {
        let DeviceRefs {
            keyboard,
            pointer,
            hub,
        } = devices;
        hub.poll();
        self.consumed_keys
            .retain(|key| keyboard.is_some_and(|keyboard| keyboard.is_down(*key)));
        self.pads.set_four_players(self.four_players);
        self.pads.update(&*hub, &mut self.bindings, real_seconds);
        self.pads.apply_lights(hub, &self.bindings);
        self.follow_ir_cameras(hub);
        self.pairing
            .follow(self.bindings.passthrough().system_search);
        if let Some(keys) = self.passthrough.follow(self.bindings.passthrough(), hub) {
            let mut passthrough = self.bindings.passthrough().clone();
            passthrough.keys = keys;
            self.bindings.set_passthrough(passthrough);
            self.flush_changes();
        }
        let hub: &dyn GamepadHub = hub;
        // A capture consumes the sample: no action and no command is produced from the command
        // that is being captured (REQ-INP-047, DEC-08-2).
        let access = PadAccess {
            pads: &self.pads,
            hub,
        };
        self.rebinding
            .capture(&mut self.bindings, Some(access), keyboard);
        let suppressed = self.capture_in_progress();
        self.capture_hold = self.capture_hold.saturating_sub(1);
        self.follow_hotkey(hub);
        let (player_one, player_two) = if suppressed {
            (InputAction::NONE, InputAction::NONE)
        } else {
            (
                self.sample_player(0, keyboard, hub),
                self.sample_player(1, keyboard, hub),
            )
        };
        let extra_players = if suppressed || !self.four_players {
            [InputAction::NONE; 2]
        } else {
            [2, 3].map(|player| self.sample_player(player, keyboard, hub))
        };
        self.collect_commands(suppressed, keyboard, hub);
        let has_pointer = pointer.is_some();
        let (position, left_button, right_button, wheel) = match pointer {
            Some(pointer) => (
                pointer.position(),
                pointer.left_button(),
                pointer.right_button(),
                pointer.take_wheel_notches(),
            ),
            None => ([0.0, 0.0], false, false, 0.0),
        };
        let moved = self.has_pointer && pointer_differs(position, self.last_pointer);
        self.last_pointer = position;
        self.has_pointer = has_pointer;
        self.flush_changes();
        InputSnapshot {
            player_one,
            player_two,
            extra_players,
            pointer: position,
            pointer_size: self.render_target_size,
            left_button,
            right_button,
            wheel,
            pointer_over_ui: self.pointer_over_ui,
            pointer_moved: moved,
            zapper_aims: [None, None],
        }
    }

    /// The two players' buttons as they stand now, for the real-time pad's reads between two
    /// displayed frames (lot FIDPLUS-B step 5, `emu.realtime_input`). Unlike [`Self::sample`] it
    /// moves nothing: no command edge, no capture, no pointer; the hotkeys and the commands stay
    /// with the displayed frame's sample.
    pub fn sample_players(
        &mut self,
        keyboard: Option<&dyn KeyboardDevice>,
        hub: &mut dyn GamepadHub,
    ) -> (InputAction, InputAction) {
        hub.poll();
        if self.capture_in_progress() {
            return (InputAction::NONE, InputAction::NONE);
        }
        let hub: &dyn GamepadHub = hub;
        (
            self.sample_player(0, keyboard, hub),
            self.sample_player(1, keyboard, hub),
        )
    }

    /// Ends the sample: a capture no longer suppresses the actions.
    pub fn end_sample(&mut self) {
        self.rebinding.end_sample();
    }

    fn sample_player(
        &mut self,
        player: usize,
        keyboard: Option<&dyn KeyboardDevice>,
        hub: &dyn GamepadHub,
    ) -> InputAction {
        let mut mask = InputAction::NONE;
        let pad = self.pads.device(hub, player);
        if let Some(keyboard) = keyboard.filter(|_| !self.keyboard_captured_by_ui) {
            // Right Control held turns the arrows into the camera's: the game sees none of them.
            let camera_arrows = player == 0 && keyboard.is_down(Key::ControlRight.code());
            mask |= self.bindings.keyboard(player).sample(|control| {
                !self.consumed_keys.contains(&control.code)
                    && (!camera_arrows || !is_arrow(control))
                    && keyboard_pressed(keyboard, control)
            });
            // Lot CONTROLLER: a keyboard that does not play player one beside the pad keeps its
            // camera keys and shortcuts, and its NES buttons while no pad plays that player.
            if player == 0 && pad.is_some() && !self.bindings.keyboard_plays_player_one() {
                mask = InputAction::from_bits(
                    mask.bits() & !InputAction::CONTROLLER_BYTE.bits(),
                );
            }
            if player == 0 {
                mask |= self.fixed_keys(keyboard, camera_arrows);
            }
        }
        if let Some(pad) = pad {
            // P4: the Hotkey button of the pad decides which of its bindings run. The layer is
            // the displayed frame's (`follow_hotkey`), its Hotkey button read again: the
            // real-time reads between two frames come here too.
            let _ = self.pads.gamepad_bindings(hub, &mut self.bindings, player);
            let mut layer = match self.layers[player].take() {
                Some(layer) => layer,
                None => self.pad_layer(player, pad),
            };
            layer.hotkey_held = self.hotkey_held_on(pad);
            if let Some(set) = self.bindings.find_gamepad(pad.identity()) {
                mask |= set.sample_bindings(|target, control| {
                    layer.fires(target, control, gamepad_pressed(pad, control.plain()))
                });
            }
            self.layers[player] = Some(layer);
            // Lot CONTROLLER: the left stick also plays the d-pad, by the halves the pad's set
            // binds to nothing, when the pad's type says so; not while it aims a Zapper.
            let aims = self.bindings.left_stick_aims_zapper(
                pad.identity(),
                Some(player),
                self.zapper_ports,
            );
            if !aims {
                for (half, direction) in self.bindings.left_stick_directions(pad.identity()) {
                    if gamepad_pressed(pad, half) {
                        mask |= direction;
                    }
                }
            }
        }
        mask
    }

    /// Player one's fixed keys beside the bindings (lot KEYS, owner request), for a keyboard
    /// without a keypad: right Control with the arrows turns and tilts the camera, Page Up and
    /// Page Down zoom, Tab holds the fast forward as `RetroArch`'s L does.
    fn fixed_keys(&self, keyboard: &dyn KeyboardDevice, camera_arrows: bool) -> InputAction {
        let down =
            |key: Key| !self.consumed_keys.contains(&key.code()) && keyboard.is_down(key.code());
        let mut mask = InputAction::NONE;
        let mut add = |key: Key, action: InputAction| {
            if down(key) {
                mask |= action;
            }
        };
        if camera_arrows {
            add(Key::Left, InputAction::ROT_LEFT);
            add(Key::Right, InputAction::ROT_RIGHT);
            add(Key::Up, InputAction::ROT_UP);
            add(Key::Down, InputAction::ROT_DOWN);
        }
        add(Key::PageUp, InputAction::ZOOM_IN);
        add(Key::PageDown, InputAction::ZOOM_OUT);
        add(Key::Tab, InputAction::FAST_FORWARD);
        mask
    }

    fn collect_commands(
        &mut self,
        suppressed: bool,
        keyboard: Option<&dyn KeyboardDevice>,
        hub: &dyn GamepadHub,
    ) {
        self.triggered.clear();
        if suppressed {
            // Nothing is pressed as far as the commands are concerned, so the next real press
            // is a rising edge again.
            self.held_commands.clear();
            return;
        }
        let mut pressed: Vec<String> = Vec::new();
        for player in 0..PLAYER_COUNT {
            if let Some(keyboard) = keyboard.filter(|_| !self.keyboard_captured_by_ui) {
                self.bindings.keyboard(player).sample_commands(
                    |control| {
                        !self.consumed_keys.contains(&control.code)
                            && keyboard_pressed(keyboard, control)
                    },
                    &mut pressed,
                );
            }
            if let Some(pad) = self.pads.device(hub, player) {
                let layer = match self.layers[player].take() {
                    Some(layer) => layer,
                    None => self.pad_layer(player, pad),
                };
                if let Some(set) = self.bindings.find_gamepad(pad.identity()) {
                    set.sample_command_bindings(
                        |target, control| {
                            layer.fires(target, control, gamepad_pressed(pad, control.plain()))
                        },
                        &mut pressed,
                    );
                }
                self.layers[player] = Some(layer);
            }
        }
        for command in &pressed {
            if !self.held_commands.contains(command) {
                self.held_commands.push(command.clone());
                self.triggered.push(command.clone());
            }
        }
        self.held_commands.retain(|held| pressed.contains(held));
    }
}

#[allow(clippy::float_cmp)] // the C# compares the pointer vectors exactly
fn pointer_differs(left: [f32; 2], right: [f32; 2]) -> bool {
    left != right
}

/// Whether `control` is one of the four arrow keys.
fn is_arrow(control: PhysicalControl) -> bool {
    control.is_keyboard()
        && [Key::Left, Key::Right, Key::Up, Key::Down]
            .iter()
            .any(|key| key.code() == control.code)
}

fn keyboard_pressed(keyboard: &dyn KeyboardDevice, control: PhysicalControl) -> bool {
    control.is_keyboard() && keyboard.is_down(control.code)
}

fn gamepad_pressed(pad: &dyn GamepadDevice, control: PhysicalControl) -> bool {
    control.is_gamepad() && calibration::is_pressed(pad.value(control))
}
