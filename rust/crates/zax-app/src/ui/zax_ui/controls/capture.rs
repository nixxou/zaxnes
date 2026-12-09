//! The capture dialog of the Controls window, drawn (lot CONTROLLER, P5b): what it listens to
//! and how long, then, when the control received is already used, who has it and the three
//! answers. [`crate::ui::controls::capture`] holds what it does.

use imgui::{Condition, Ui, WindowFlags};
use zax_settings::catalogue::SettingId;
use zax_settings::values::SettingValue;

use super::{ACCENT, TAG};
use crate::audio::UiSound;
use crate::input::control_capture::{
    CaptureInputs, CaptureSources, KeyboardCapture, PadCapture, RawButtons,
};
use crate::input::gamepad_assignment::GamepadAssignment;
use crate::input::InputBindings;
use crate::ui::controls::capture::{self, DialogEvent, DialogState};
use crate::ui::controls::ControlsModel;
use crate::ui::zax_ui::{centre, play, UiFrame};
use crate::ui::{menu_shortcuts, shortcut_table, strings};

const DIALOG_WIDTH: f32 = 460.0;

/// The buttons of the system mouse held, a bit each: left and right, the two the input layer
/// reads.
pub(super) fn mouse_bits(ui: &Ui) -> u8 {
    let down = ui.io().mouse_down;
    u8::from(down[0]) | (u8::from(down[1]) << 1)
}

/// The `RawInput` devices with the buttons each holds.
pub(crate) fn raw_buttons(frame: &mut UiFrame<'_>) -> Vec<RawButtons> {
    let mice = frame.host.zapper_aimer.raw_mice();
    let devices = mice.devices();
    devices
        .iter()
        .map(|device| RawButtons {
            buttons: mice.buttons(&device.id).unwrap_or(0),
            id: device.id.clone(),
            // The name the dialog shows as the device tag: never the path.
            name: crate::input::raw_names::of(&device.id, &devices),
        })
        .collect()
}

/// An edit of the bindings that may also change the menu shortcuts (`ui.shortcuts`): the
/// setting is written, and in force at once, when its text moved.
pub(crate) fn edit_with_shortcuts<R>(
    frame: &mut UiFrame<'_>,
    edit: impl FnOnce(&mut InputBindings, &mut String, &GamepadAssignment) -> R,
) -> R {
    let before = frame
        .host
        .settings()
        .get(SettingId::UiShortcuts)
        .as_text()
        .to_owned();
    let mut text = before.clone();
    let result = frame
        .input
        .edit(|bindings, pads, _| edit(bindings, &mut text, pads));
    if text != before {
        frame.host.update_settings(|model| {
            model.set(SettingId::UiShortcuts, SettingValue::Text(text.clone()));
        });
        menu_shortcuts::set_overrides(&text);
    }
    result
}

/// One frame of everything of the window that listens to the devices: the capture dialog, the
/// detection of a Zapper's axes; and the devices are the window's meanwhile.
pub(super) fn follow(ui: &Ui, model: &mut ControlsModel, frame: &mut UiFrame<'_>) {
    let (keyboard, hub, seconds) = (frame.keyboard, frame.hub, frame.real_seconds);
    let raw = if model.listens_to_raw() {
        raw_buttons(frame)
    } else {
        Vec::new()
    };
    // A click on a button of the dialog is not the control.
    let masked = model.pointer_on_buttons;
    let raw: Vec<RawButtons> = raw
        .into_iter()
        .map(|device| RawButtons {
            buttons: if masked { 0 } else { device.buttons },
            ..device
        })
        .collect();
    let inputs = CaptureInputs {
        keyboard,
        hub,
        raw: &raw,
        mouse: if masked { 0 } else { mouse_bits(ui) },
    };
    if model.capture().is_some() {
        let event = edit_with_shortcuts(frame, |bindings, shortcuts, pads| {
            model.update_capture(bindings, shortcuts, pads, seconds, &inputs)
        });
        if matches!(event, Some(DialogEvent::Bound(_))) {
            play(frame.host, UiSound::Confirm);
        }
    }
    let slot = model.zapper();
    if model.detection(slot).is_some() {
        let step = frame.input.edit(|bindings, pads, _| {
            let device =
                crate::ui::controls::accessories::aiming_pad(bindings.zapper(slot), pads, hub);
            model.update_detection(bindings, device)
        });
        if step == Some(crate::input::zapper_config::DetectionStep::Done) {
            play(frame.host, UiSound::Confirm);
        }
    }
    if model.holds_devices(&inputs) {
        frame.input.hold_for_capture();
    }
}

/// What the dialog listens to, in a few words.
pub(crate) fn listened(sources: &CaptureSources) -> String {
    let mut devices: Vec<String> = Vec::new();
    if sources.keyboard != KeyboardCapture::Off {
        devices.push(strings::get("controls.capture.device.keyboard"));
    }
    match &sources.pads {
        PadCapture::Off => {}
        PadCapture::Pad(identity) => devices.push(identity.clone()),
        PadCapture::PadType(pad_type) | PadCapture::Pads(pad_type, _) => {
            devices.push(crate::ui::controls::pad_type_name(*pad_type));
        }
        PadCapture::Any => devices.push(strings::get("controls.capture.device.pads")),
    }
    if sources.raw {
        devices.push(strings::get("controls.capture.device.raw"));
    }
    if sources.mouse {
        devices.push(strings::get("controls.capture.device.mouse"));
    }
    devices.join(", ")
}

/// A device tag: the name of the device a control is on.
pub(super) fn draw_tag(ui: &Ui, tag: &str) {
    ui.text_colored(TAG, format!("[{tag}]"));
}

/// The dialog, over the window, while a capture is up.
pub(super) fn draw(ui: &Ui, model: &mut ControlsModel, frame: &mut UiFrame<'_>) {
    let Some(dialog) = model.capture() else {
        model.pointer_on_buttons = false;
        return;
    };
    let title = format!("{}###capture", strings::get("controls.capture.title"));
    let name = dialog.target.name();
    let state = dialog.state().clone();
    let seconds = dialog.seconds_left();
    let sources = dialog.sources().clone();
    let hotkey_pressed = dialog.hotkey_pressed();
    let combinations = dialog.takes_combinations();
    let hotkey = shortcut_table::hotkey_label(frame.input.bindings().hotkey_button());

    let mut keep = false;
    let mut retry = false;
    let mut cancel = false;
    let mut hovered = false;
    let window = ui
        .window(&title)
        .position(centre(ui, DIALOG_WIDTH, 200.0), Condition::Appearing)
        .size([DIALOG_WIDTH, 0.0], Condition::Always)
        .flags(
            WindowFlags::NO_COLLAPSE
                | WindowFlags::NO_RESIZE
                | WindowFlags::NO_SAVED_SETTINGS
                | WindowFlags::ALWAYS_AUTO_RESIZE,
        )
        .focus_on_appearing(true)
        .begin();
    if let Some(_window) = window {
        ui.text_colored(ACCENT, &name);
        ui.separator();
        match &state {
            DialogState::Listening => {
                ui.text_wrapped(strings::format(
                    &strings::get("controls.capture.press"),
                    &[&seconds.to_string()],
                ));
                ui.text_disabled(strings::format(
                    &strings::get("controls.capture.listens"),
                    &[&listened(&sources)],
                ));
                if combinations && sources.hotkey.is_some() {
                    ui.text_wrapped(strings::format(
                        &strings::get("controls.capture.combination"),
                        &[&hotkey],
                    ));
                } else if hotkey_pressed {
                    ui.text_colored(
                        ACCENT,
                        strings::format(
                            &strings::get("controls.capture.hotkey_refused"),
                            &[&hotkey],
                        ),
                    );
                }
            }
            DialogState::Conflict { captured, found } => {
                let (tag, control) = capture::captured_text(frame.input.bindings(), captured);
                ui.text(strings::get("controls.capture.received"));
                ui.same_line();
                draw_tag(ui, &tag);
                ui.same_line();
                ui.text(&control);
                let others: Vec<&str> =
                    found.iter().map(|conflict| conflict.who.as_str()).collect();
                ui.text_wrapped(strings::format(
                    &strings::get("controls.capture.used"),
                    &[&others.join(", ")],
                ));
                ui.spacing();
                keep = ui.button(strings::get("controls.capture.keep"));
                hovered |= ui.is_item_hovered();
                ui.same_line();
                retry = ui.button(strings::get("controls.capture.retry"));
                hovered |= ui.is_item_hovered();
                ui.same_line();
            }
        }
        cancel = ui.button(strings::get("controls.capture.cancel"));
        hovered |= ui.is_item_hovered();
    }
    model.pointer_on_buttons = hovered;
    if keep {
        let bound = edit_with_shortcuts(frame, |bindings, shortcuts, pads| {
            model.keep_and_move(bindings, shortcuts, pads)
        });
        if bound {
            play(frame.host, UiSound::Confirm);
        }
    } else if retry {
        model.retry_capture();
    } else if cancel {
        model.cancel_capture();
    }
}
