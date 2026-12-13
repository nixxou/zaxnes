//! The capture dialog of the Controls window (lot CONTROLLER, P5b): "press a control". One
//! dialog for everything the window binds: a NES button, a trigger of a Zapper, the key of a
//! shortcut (with Control, Alt or Shift for a menu shortcut), the pad control of a shortcut
//! (alone or with the pad's Hotkey button held).
//!
//! It listens to every device its target can be on ([`DeviceCapture`]), shows the device and
//! the control it received, and when that control is already used elsewhere asks: keep it here
//! and take it from the other ("Keep and move"), listen again, or give up. Nothing is bound
//! before the answer.

use zax_platform::input::{labels, GamepadHub, Key, PadType, PhysicalControl};

use super::{nes_button_name, PadScope, PadTab, NES_BUTTONS};
use crate::input::control_capture::{
    CaptureInputs, CaptureSources, Captured, DeviceCapture, DeviceStep, KeyboardCapture, PadCapture,
};
use crate::input::gamepad_assignment::GamepadAssignment;
use crate::input::input_action::{InputAction, PLAYER_COUNT};
use crate::input::zapper_config::{
    AimMode, GunButton, PadRef, RunnerButton, TriggerBinding, TriggerControl, TriggerDevice,
    ZapperAction, ZapperConfig, ZapperSlot, MAX_TRIGGERS, MOUSE_LEFT, MOUSE_MIDDLE, MOUSE_RIGHT,
};
use crate::input::{BindingSet, BindingTarget, InputBindings};
use crate::ui::menu_shortcuts::{self, Action, Chord, ShortcutModifiers};
use crate::ui::shortcut_table;
use crate::ui::{keys, strings};

fn text(key: &str) -> String {
    strings::get(key)
}

fn text_with(key: &str, args: &[&str]) -> String {
    strings::format(&strings::get(key), args)
}

/// What a capture binds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CaptureTarget {
    /// A NES button, where the tab and its scope say.
    Nes {
        tab: PadTab,
        scope: PadScope,
        player: usize,
        action: InputAction,
    },
    /// A trigger of an action of a Zapper: the one at `index`, a new one past the last.
    Trigger {
        slot: ZapperSlot,
        action: ZapperAction,
        index: usize,
    },
    /// The key of a menu shortcut, with its modifiers.
    ShortcutChord { action: Action },
    /// The key of a shortcut of the bindings (player one's keyboard set).
    ShortcutKey { action: InputAction },
    /// The pad control of a shortcut of the bindings: of every pad of the type, or of one pad.
    ShortcutPad {
        action: InputAction,
        pad_type: PadType,
        identity: Option<String>,
    },
}

/// The name of an action of a Zapper.
#[must_use]
pub fn zapper_action_name(action: ZapperAction) -> String {
    if let ZapperAction::Box(place) = action {
        let (device, button) = crate::input::zapper_config::box_of(place);
        return text(&format!("controls.box.{}.{button}", box_key(device)));
    }
    if let ZapperAction::Mat(button) = action {
        return strings::format(
            &strings::get("controls.mat.button"),
            &[&(u32::from(button) + 1).to_string()],
        );
    }
    text(match action {
        ZapperAction::Trigger => "controls.zapper.action.trigger",
        ZapperAction::Offscreen => "controls.zapper.action.offscreen",
        ZapperAction::Button(button) => match button {
            GunButton::Grenade => "controls.zapper.action.grenade",
            GunButton::Select => "controls.zapper.action.select",
            GunButton::Start => "controls.zapper.action.start",
            GunButton::Up => "controls.zapper.action.up",
            GunButton::Down => "controls.zapper.action.down",
            GunButton::Left => "controls.zapper.action.left",
            GunButton::Right => "controls.zapper.action.right",
        },
        ZapperAction::Mat(_) => "controls.mat.button",
        ZapperAction::Box(_) => "controls.zapper.boxes",
        ZapperAction::Runner(button) => match button {
            RunnerButton::Run1 => "controls.runner.run1",
            RunnerButton::Jump1 => "controls.runner.jump1",
            RunnerButton::Run2 => "controls.runner.run2",
            RunnerButton::Jump2 => "controls.runner.jump2",
        },
    })
}

/// The name of one of the two Zappers.
#[must_use]
pub fn zapper_name(slot: ZapperSlot) -> String {
    text(match slot {
        ZapperSlot::Main => "controls.zapper.main",
        ZapperSlot::Second => "controls.zapper.second",
        ZapperSlot::Paddle => "controls.zapper.paddle",
        ZapperSlot::Mouse => "controls.zapper.mouse",
        ZapperSlot::Mat => "controls.zapper.mat",
        ZapperSlot::KonamiHyperShot => "controls.zapper.runner",
        ZapperSlot::ButtonBoxes => "controls.zapper.boxes",
    })
}

/// The name of a box of buttons in the keys of the strings.
#[must_use]
pub const fn box_key(device: crate::input::zapper_config::ButtonBox) -> &'static str {
    use crate::input::zapper_config::ButtonBox;
    match device {
        ButtonBox::PartyTap => "party_tap",
        ButtonBox::ExcitingBoxing => "boxing",
        ButtonBox::JissenMahjong => "mahjong",
        ButtonBox::NetworkController => "network",
    }
}

impl CaptureTarget {
    /// What is being bound, for the title of the dialog.
    #[must_use]
    pub fn name(&self) -> String {
        match self {
            Self::Nes { action, .. } => {
                text_with("controls.capture.nes", &[&nes_button_name(*action)])
            }
            Self::Trigger { slot, action, .. } => {
                format!(
                    "{} \u{b7} {}",
                    zapper_name(*slot),
                    zapper_action_name(*action)
                )
            }
            Self::ShortcutChord { action } => action.label(),
            Self::ShortcutKey { action } | Self::ShortcutPad { action, .. } => {
                shortcut_table::input_name(*action)
            }
        }
    }

    /// Where the target's bindings are kept, for a target of a binding set.
    fn set(&self) -> Option<SetRef> {
        match self {
            Self::Nes {
                tab: PadTab::Keyboard,
                player,
                ..
            } => Some(SetRef::Keyboard(*player)),
            Self::Nes {
                tab: PadTab::Type(pad_type),
                scope,
                ..
            } => Some(match scope {
                PadScope::EveryPad => SetRef::Type(*pad_type),
                PadScope::Pad(identity) => SetRef::Pad(identity.clone(), *pad_type),
            }),
            Self::ShortcutKey { .. } => Some(SetRef::Keyboard(0)),
            Self::ShortcutPad {
                pad_type, identity, ..
            } => Some(
                identity
                    .as_ref()
                    .map_or(SetRef::Type(*pad_type), |identity| {
                        SetRef::Pad(identity.clone(), *pad_type)
                    }),
            ),
            Self::Trigger { .. } | Self::ShortcutChord { .. } => None,
        }
    }

    /// The target of the binding set the capture binds.
    fn binding_target(&self) -> Option<BindingTarget> {
        match self {
            Self::Nes { action, .. }
            | Self::ShortcutKey { action }
            | Self::ShortcutPad { action, .. } => Some(BindingTarget::of(*action)),
            Self::Trigger { .. } | Self::ShortcutChord { .. } => None,
        }
    }
}

/// A binding set of the bindings.
#[derive(Debug, Clone, PartialEq, Eq)]
enum SetRef {
    Keyboard(usize),
    Type(PadType),
    Pad(String, PadType),
}

impl SetRef {
    fn get<'a>(&self, bindings: &'a InputBindings) -> &'a BindingSet {
        match self {
            Self::Keyboard(player) => bindings.keyboard(*player),
            Self::Type(pad_type) => bindings.type_set(*pad_type),
            Self::Pad(identity, pad_type) => bindings
                .find_gamepad(identity)
                .unwrap_or_else(|| bindings.type_set(*pad_type)),
        }
    }

    fn set(&self, bindings: &mut InputBindings, target: BindingTarget, control: PhysicalControl) {
        match self {
            Self::Keyboard(player) => {
                bindings.keyboard_mut(*player).set(target, control);
            }
            Self::Type(pad_type) => {
                bindings.edit_type_set(*pad_type, |set| set.set(target, control));
            }
            Self::Pad(identity, pad_type) => {
                bindings
                    .gamepad_of_type_mut(identity, *pad_type)
                    .set(target, control);
            }
        }
    }

    /// The set as a few words, when it is not the one being edited.
    fn name(&self) -> String {
        match self {
            Self::Keyboard(player) => {
                text_with("controls.capture.keyboard_of", &[&(player + 1).to_string()])
            }
            Self::Type(pad_type) => super::pad_type_name(*pad_type),
            Self::Pad(identity, _) => identity.clone(),
        }
    }
}

/// The name of what a target of a binding set does.
#[must_use]
pub fn target_name(target: &BindingTarget) -> String {
    if let Some(command) = target.command() {
        return strings::get(&keys::command(command));
    }
    let action = target.action();
    if NES_BUTTONS.contains(&action) {
        text_with("controls.capture.nes", &[&nes_button_name(action)])
    } else {
        shortcut_table::input_name(action)
    }
}

/// The name of a mouse button (0 left, 1 right, 2 middle).
#[must_use]
pub fn mouse_button_name(button: u8) -> String {
    match button {
        MOUSE_LEFT => text("controls.mouse.left"),
        MOUSE_RIGHT => text("controls.mouse.right"),
        MOUSE_MIDDLE => text("controls.mouse.middle"),
        other => text_with("controls.mouse.other", &[&(other + 1).to_string()]),
    }
}

/// A pad control as the window spells it: the control, after the real Hotkey button when it is
/// a combination.
#[must_use]
pub fn pad_control_text(bindings: &InputBindings, control: PhysicalControl) -> String {
    let plain = labels::of(control.plain());
    if control.hotkey {
        format!(
            "{} + {plain}",
            shortcut_table::hotkey_label(bindings.hotkey_button())
        )
    } else {
        plain
    }
}

fn chord_of(code: i32, modifiers: crate::input::control_capture::HeldModifiers) -> Option<Chord> {
    Some((
        Key::from_code(code)?,
        ShortcutModifiers {
            control: modifiers.control,
            shift: modifiers.shift,
            alt: modifiers.alt,
        },
    ))
}

/// The device a capture received, and its control, as the dialog shows them.
#[must_use]
pub fn captured_text(bindings: &InputBindings, captured: &Captured) -> (String, String) {
    match captured {
        Captured::Key(code) => (
            text("controls.tag.keyboard"),
            labels::of(PhysicalControl::key(*code)),
        ),
        Captured::Chord(code, modifiers) => (
            text("controls.tag.keyboard"),
            chord_of(*code, *modifiers).map_or_else(String::new, menu_shortcuts::chord_text),
        ),
        Captured::Pad { name, control, .. } => (name.clone(), pad_control_text(bindings, *control)),
        Captured::Raw { name, button, .. } => (name.clone(), mouse_button_name(*button)),
        Captured::Mouse(button) => (text("controls.tag.mouse"), mouse_button_name(*button)),
    }
}

/// The identity of the pad that aims `config` now.
#[must_use]
pub fn aiming_identity<'a>(
    config: &'a ZapperConfig,
    pads: &'a GamepadAssignment,
) -> Option<&'a str> {
    match &config.pad {
        PadRef::Player(player) => pads.assigned_identity(*player),
        PadRef::Pad(identity) => Some(identity),
    }
}

/// The trigger `captured` is for the Zapper `config`: on "the device that aims" when it came
/// from that device (so that it follows a change of aiming pad or gun), on the precise device
/// otherwise.
#[must_use]
pub fn trigger_of(
    config: &ZapperConfig,
    captured: &Captured,
    pads: &GamepadAssignment,
) -> Option<TriggerBinding> {
    Some(match captured {
        Captured::Key(code) | Captured::Chord(code, _) => TriggerBinding::new(
            TriggerDevice::Keyboard,
            TriggerControl::Physical(PhysicalControl::key(*code)),
        ),
        Captured::Pad {
            identity, control, ..
        } => {
            let aims = config.mode.is_stick()
                && aiming_identity(config, pads)
                    .is_some_and(|aiming| aiming.eq_ignore_ascii_case(identity));
            let device = if aims {
                TriggerDevice::AimDevice
            } else {
                TriggerDevice::Pad(identity.clone())
            };
            TriggerBinding::new(device, TriggerControl::Physical(control.plain()))
        }
        Captured::Raw { id, button, .. } => {
            let aims = config.mode == AimMode::Raw
                && (config.raw_device.is_empty() || config.raw_device == *id);
            let device = if aims {
                TriggerDevice::AimDevice
            } else {
                TriggerDevice::Raw(id.clone())
            };
            TriggerBinding::new(device, TriggerControl::Mouse(*button))
        }
        Captured::Mouse(button) => {
            let device = if config.mode == AimMode::System {
                TriggerDevice::AimDevice
            } else {
                TriggerDevice::SystemMouse
            };
            TriggerBinding::new(device, TriggerControl::Mouse(*button))
        }
    })
}

/// What a capture for `target` listens to; none when there is nothing to press (a pad type no
/// connected pad has).
#[must_use]
pub fn sources_of(
    target: &CaptureTarget,
    bindings: &InputBindings,
    hub: &dyn GamepadHub,
) -> Option<CaptureSources> {
    let hotkey = bindings.hotkey_button().control();
    let pads_of = |pad_type: PadType, identity: Option<&String>| match identity {
        Some(identity) => Some(PadCapture::Pad(identity.clone())),
        None => super::type_capture(
            hub,
            bindings,
            pad_type,
            PadCapture::PadType,
            PadCapture::Pads,
        ),
    };
    Some(match target {
        CaptureTarget::Nes {
            tab: PadTab::Keyboard,
            ..
        }
        | CaptureTarget::ShortcutKey { .. } => CaptureSources {
            keyboard: KeyboardCapture::Keys,
            ..CaptureSources::default()
        },
        CaptureTarget::Nes {
            tab: PadTab::Type(pad_type),
            scope,
            ..
        } => {
            let identity = match scope {
                PadScope::EveryPad => None,
                PadScope::Pad(identity) => Some(identity),
            };
            CaptureSources {
                pads: pads_of(*pad_type, identity)?,
                // Never a NES button, and never part of one: on a pad that has a mapping, which
                // the capture checks pad by pad (the type a pad is filed under may not say).
                hotkey,
                ..CaptureSources::default()
            }
        }
        CaptureTarget::ShortcutPad {
            pad_type, identity, ..
        } => CaptureSources {
            pads: pads_of(*pad_type, identity.as_ref())?,
            hotkey: pad_type.is_standard().then_some(hotkey).flatten(),
            combinations: true,
            ..CaptureSources::default()
        },
        CaptureTarget::ShortcutChord { .. } => CaptureSources {
            keyboard: KeyboardCapture::Chords,
            ..CaptureSources::default()
        },
        CaptureTarget::Trigger { slot, .. } => {
            // Any device; the mouse of the system only where no RawInput device stands for it.
            let mode = bindings.zapper(*slot).mode;
            CaptureSources {
                keyboard: KeyboardCapture::Keys,
                pads: PadCapture::Any,
                raw: mode != AimMode::System,
                mouse: true,
                hotkey,
                combinations: false,
            }
        }
    })
}

/// Someone else that has the control a capture received.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Conflict {
    /// Who has it, by name.
    pub who: String,
    fix: Fix,
}

/// How a conflict is moved out of the way: the other loses the control.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Fix {
    Set(SetRef, BindingTarget),
    Chord(Action, Chord),
    Trigger(ZapperSlot, ZapperAction, TriggerBinding),
}

fn set_conflicts(
    bindings: &InputBindings,
    set: &SetRef,
    control: PhysicalControl,
    except: Option<&BindingTarget>,
    named: bool,
) -> Vec<Conflict> {
    set.get(bindings)
        .bindings()
        .iter()
        .filter(|(target, bound)| *bound == control && Some(target) != except)
        .map(|(target, _)| Conflict {
            who: if named {
                format!("{} ({})", target_name(target), set.name())
            } else {
                target_name(target)
            },
            fix: Fix::Set(set.clone(), target.clone()),
        })
        .collect()
}

fn chord_conflicts(chord: Chord, except: Option<Action>) -> Vec<Conflict> {
    menu_shortcuts::actions()
        .into_iter()
        .filter(|action| Some(*action) != except)
        .filter(|action| menu_shortcuts::chords_of(*action).contains(&chord))
        .map(|action| Conflict {
            who: action.label(),
            fix: Fix::Chord(action, chord),
        })
        .collect()
}

/// Who else has what `captured` is for `target`: the other buttons and shortcuts of the same
/// set, the menu shortcuts on the same key, the other triggers of the Zappers.
#[must_use]
pub fn conflicts(
    target: &CaptureTarget,
    captured: &Captured,
    bindings: &InputBindings,
    pads: &GamepadAssignment,
) -> Vec<Conflict> {
    let own = target.binding_target();
    match (target, captured) {
        (
            CaptureTarget::Trigger {
                slot,
                action,
                index,
            },
            _,
        ) => {
            let Some(binding) = trigger_of(bindings.zapper(*slot), captured, pads) else {
                return Vec::new();
            };
            let mut found = Vec::new();
            for other_slot in ZapperSlot::ALL {
                // An accessory is not played with a Zapper, nor with another accessory: only
                // its own controls can clash.
                if other_slot != *slot && !(other_slot.is_zapper() && slot.is_zapper()) {
                    continue;
                }
                let actions = bindings.zapper(other_slot).actions();
                for other_action in ZapperAction::ALL {
                    for (place, other) in actions.of(other_action).iter().enumerate() {
                        let same_place =
                            other_slot == *slot && other_action == *action && place == *index;
                        // "The device that aims" is not the same device on the other Zapper.
                        let comparable =
                            other_slot == *slot || binding.device != TriggerDevice::AimDevice;
                        if *other == binding && !same_place && comparable {
                            found.push(Conflict {
                                who: format!(
                                    "{} \u{b7} {}",
                                    zapper_name(other_slot),
                                    zapper_action_name(other_action)
                                ),
                                fix: Fix::Trigger(other_slot, other_action, other.clone()),
                            });
                        }
                    }
                }
            }
            found
        }
        (CaptureTarget::ShortcutChord { action }, Captured::Chord(code, modifiers)) => {
            let Some(chord) = chord_of(*code, *modifiers) else {
                return Vec::new();
            };
            let mut found = chord_conflicts(chord, Some(*action));
            if chord.1 == ShortcutModifiers::NONE {
                let key = PhysicalControl::key(*code);
                for player in 0..PLAYER_COUNT {
                    found.extend(set_conflicts(
                        bindings,
                        &SetRef::Keyboard(player),
                        key,
                        None,
                        true,
                    ));
                }
            }
            found
        }
        (_, Captured::Key(code)) => {
            let Some(set) = target.set() else {
                return Vec::new();
            };
            let key = PhysicalControl::key(*code);
            let mut found = Vec::new();
            for player in 0..PLAYER_COUNT {
                let other = SetRef::Keyboard(player);
                let same = other == set;
                found.extend(set_conflicts(
                    bindings,
                    &other,
                    key,
                    same.then_some(own.as_ref()).flatten(),
                    !same,
                ));
            }
            if let Some(key) = Key::from_code(*code) {
                found.extend(chord_conflicts((key, ShortcutModifiers::NONE), None));
            }
            found
        }
        (_, Captured::Pad { control, .. }) => {
            let Some(set) = target.set() else {
                return Vec::new();
            };
            let control = match target {
                CaptureTarget::ShortcutPad { .. } => *control,
                _ => control.plain(),
            };
            set_conflicts(bindings, &set, control, own.as_ref(), false)
        }
        _ => Vec::new(),
    }
}

/// Takes what each conflict names away from who had it.
fn move_away(found: &[Conflict], bindings: &mut InputBindings, shortcuts: &mut String) {
    for conflict in found {
        match &conflict.fix {
            Fix::Set(set, target) => set.set(bindings, target.clone(), PhysicalControl::NONE),
            Fix::Chord(action, chord) => {
                let kept: Vec<Chord> = menu_shortcuts::parse_overrides(shortcuts)
                    .into_iter()
                    .find(|(own, _)| own == action)
                    .map_or_else(|| menu_shortcuts::chords_of(*action), |(_, chords)| chords)
                    .into_iter()
                    .filter(|own| own != chord)
                    .collect();
                *shortcuts = menu_shortcuts::with_binding(shortcuts, *action, &kept);
            }
            Fix::Trigger(slot, action, binding) => {
                bindings.edit_zapper(*slot, |config| {
                    let kept: Vec<TriggerBinding> = config
                        .actions()
                        .of(*action)
                        .iter()
                        .filter(|own| *own != binding)
                        .cloned()
                        .collect();
                    config.set_triggers(*action, &kept);
                });
            }
        }
    }
}

/// Binds what `captured` is to `target`. `shortcuts` is the text of `ui.shortcuts`, changed
/// for a menu shortcut. Returns whether anything was bound.
pub fn apply(
    target: &CaptureTarget,
    captured: &Captured,
    bindings: &mut InputBindings,
    shortcuts: &mut String,
    pads: &GamepadAssignment,
) -> bool {
    match (target, captured) {
        (
            CaptureTarget::Trigger {
                slot,
                action,
                index,
            },
            _,
        ) => {
            let Some(binding) = trigger_of(bindings.zapper(*slot), captured, pads) else {
                return false;
            };
            bindings.edit_zapper(*slot, |config| {
                let mut triggers = config.actions().of(*action).to_vec();
                if *index < triggers.len() {
                    triggers[*index] = binding;
                } else if triggers.len() < MAX_TRIGGERS {
                    triggers.push(binding);
                } else {
                    return false;
                }
                triggers.dedup();
                config.set_triggers(*action, &triggers);
                true
            })
        }
        (CaptureTarget::ShortcutChord { action }, Captured::Chord(code, modifiers)) => {
            let Some(chord) = chord_of(*code, *modifiers) else {
                return false;
            };
            *shortcuts = menu_shortcuts::with_binding(shortcuts, *action, &[chord]);
            true
        }
        (_, Captured::Key(code)) => match (target.set(), target.binding_target()) {
            (Some(set), Some(own)) => {
                set.set(bindings, own, PhysicalControl::key(*code));
                true
            }
            _ => false,
        },
        (_, Captured::Pad { control, .. }) => match (target.set(), target.binding_target()) {
            (Some(set), Some(own)) => {
                let control = match target {
                    CaptureTarget::ShortcutPad { .. } => *control,
                    _ => control.plain(),
                };
                set.set(bindings, own, control);
                true
            }
            _ => false,
        },
        _ => false,
    }
}

/// Where the dialog is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DialogState {
    /// Waiting for a control.
    Listening,
    /// A control was received that others have: waiting for the player's answer.
    Conflict {
        /// What was received.
        captured: Captured,
        /// Who else has it.
        found: Vec<Conflict>,
    },
}

/// What a frame of the dialog did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DialogEvent {
    /// Still listening, or waiting for the answer.
    Open,
    /// The control was bound; the dialog is closed.
    Bound(Captured),
    /// The control received is used elsewhere: the dialog asks.
    Asked,
    /// Escape or the end of the wait: the dialog is closed, nothing changed.
    Cancelled,
}

/// The dialog while it is up.
#[derive(Debug, Clone, PartialEq)]
pub struct CaptureDialog {
    /// What is being bound.
    pub target: CaptureTarget,
    capture: DeviceCapture,
    state: DialogState,
}

impl CaptureDialog {
    /// A dialog that binds `target`, listening to `sources`.
    #[must_use]
    pub const fn new(target: CaptureTarget, sources: CaptureSources) -> Self {
        Self {
            target,
            capture: DeviceCapture::new(sources),
            state: DialogState::Listening,
        }
    }

    /// Where it is.
    #[must_use]
    pub const fn state(&self) -> &DialogState {
        &self.state
    }

    /// What it listens to.
    #[must_use]
    pub const fn sources(&self) -> &CaptureSources {
        self.capture.sources()
    }

    /// The whole seconds left before it gives up, rounded up.
    #[must_use]
    pub fn seconds_left(&self) -> u32 {
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // 0 to 5 seconds
        let seconds = self.capture.seconds_left().max(0.0).ceil() as u32;
        seconds
    }

    /// Whether the pad's Hotkey button was pressed, which is never the control.
    #[must_use]
    pub const fn hotkey_pressed(&self) -> bool {
        self.capture.hotkey_pressed()
    }

    /// Whether a control pressed with the Hotkey held is taken as a combination.
    #[must_use]
    pub const fn takes_combinations(&self) -> bool {
        self.capture.sources().combinations
    }

    pub(super) fn listen_again(&mut self) {
        self.capture = DeviceCapture::new(self.capture.sources().clone());
        self.state = DialogState::Listening;
    }

    pub(super) fn step(&mut self, seconds: f32, inputs: &CaptureInputs<'_>) -> DeviceStep {
        self.capture.update(seconds, inputs)
    }

    pub(super) fn ask(&mut self, captured: Captured, found: Vec<Conflict>) {
        self.state = DialogState::Conflict { captured, found };
    }
}

/// "Keep and move": the answer to a conflict that binds the control here and takes it from the
/// others.
pub(super) fn keep_and_move(
    target: &CaptureTarget,
    captured: &Captured,
    found: &[Conflict],
    bindings: &mut InputBindings,
    shortcuts: &mut String,
    pads: &GamepadAssignment,
) -> bool {
    move_away(found, bindings, shortcuts);
    apply(target, captured, bindings, shortcuts, pads)
}
