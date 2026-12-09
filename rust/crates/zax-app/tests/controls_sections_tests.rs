//! Lot CONTROLLER, phase P5b: the second half of the Controls window. The capture dialog (any
//! device, the Hotkey, the conflicts), the Accessories section (the Zappers, the detection of
//! the axes, the calibration of a gun, the aim test), the Shortcuts section, the former windows
//! gone and their ways in routed to the window, and the frames it draws.
#![allow(clippy::expect_used, clippy::unwrap_used)] // test code
#![allow(clippy::too_many_lines, clippy::float_cmp)] // one scenario per test, exact values
#![allow(clippy::assert_is_empty, clippy::items_after_statements)] // as the other suites

mod common;
mod ui_harness;

use common::{FakeGamepad, FakeGamepadHub, FakeKeyboard};
use ui_harness::{UiHarness, UiLanguageScope};
use zax_app::emulation::commands::Command;
use zax_app::emulation::game_ports::PortDevice;
use zax_app::input::control_capture::{
    CaptureInputs, CaptureSources, Captured, DeviceCapture, DeviceStep, HeldModifiers,
    KeyboardCapture, PadCapture, RawButtons, CAPTURE_SECONDS,
};
use zax_app::input::gamepad_assignment::GamepadAssignment;
use zax_app::input::hotkey::{HotkeyButton, MenuRule};
use zax_app::input::input_action::InputAction;
use zax_app::input::zapper_aim::{AimFrame, AimTarget, NoRawDevices};
use zax_app::input::zapper_config::{
    AimMode, AimZone, DetectionStep, PadRef, TriggerBinding, TriggerControl, TriggerDevice,
    ZapperAction, ZapperConfig, ZapperSlot, MOUSE_LEFT, MOUSE_RIGHT,
};
use zax_app::input::{DesktopInputSource, InputBindings};
use zax_app::persistence::input_binding_store::NullInputBindingStore;
use zax_app::ui::commands::UiCommand;
use zax_app::ui::controls::accessories::{self, AimTest, CalibrationFlow, TagContext};
use zax_app::ui::controls::capture::{self, CaptureTarget, DialogEvent, DialogState};
use zax_app::ui::controls::shortcuts::{self, Column};
use zax_app::ui::controls::{ControlsModel, ControlsSection, PadScope, PadTab};
use zax_app::ui::menu_bar::MenuBarModel;
use zax_app::ui::menu_shortcuts::{self, Action, ShortcutCommand, ShortcutModifiers};
use zax_app::ui::strings::{self, UiLanguage};
use zax_platform::input::raw_mouse::RawMouseInfo;
use zax_platform::input::standard_gamepad as pad_map;
use zax_platform::input::{Key, PadType, PhysicalControl};

fn button(code: i32) -> PhysicalControl {
    PhysicalControl::button(code)
}

/// The bindings of the desktop, as the program has them once it chose its defaults.
fn desktop() -> InputBindings {
    let mut bindings = InputBindings::new();
    bindings.use_desktop_console_defaults();
    bindings
}

fn harness() -> UiHarness {
    let mut harness = UiHarness::new(&["Arkanoid"]);
    harness.input = DesktopInputSource::new(desktop(), Box::new(NullInputBindingStore));
    harness
}

fn assigned(hub: &FakeGamepadHub, bindings: &mut InputBindings) -> GamepadAssignment {
    let mut pads = GamepadAssignment::new();
    pads.skip_startup_delay(hub, bindings);
    pads.update(hub, bindings, 1.0);
    pads
}

fn inputs<'a>(keyboard: &'a FakeKeyboard, hub: &'a FakeGamepadHub) -> CaptureInputs<'a> {
    CaptureInputs {
        keyboard: Some(keyboard),
        hub,
        raw: &[],
        mouse: 0,
    }
}

/// One frame of the model's dialog.
fn step(
    model: &mut ControlsModel,
    bindings: &mut InputBindings,
    shortcuts: &mut String,
    pads: &GamepadAssignment,
    inputs: &CaptureInputs<'_>,
) -> Option<DialogEvent> {
    model.update_capture(bindings, shortcuts, pads, 0.1, inputs)
}

// ------------------------------------------------------------- any device

#[test]
fn a_capture_listens_to_every_device_of_its_sources_and_names_the_one_it_received() {
    let mut hub = FakeGamepadHub::default();
    let xbox = FakeGamepad::with_type("Xbox Controller", PadType::Xbox);
    let sony = FakeGamepad::with_type("DualSense", PadType::PlayStation);
    hub.plug(&xbox).plug(&sony);
    let mut keyboard = FakeKeyboard::default();
    let everything = CaptureSources {
        keyboard: KeyboardCapture::Keys,
        pads: PadCapture::Any,
        raw: true,
        mouse: true,
        hotkey: None,
        combinations: false,
    };

    // A pad: its identity, its name and its control.
    let mut capture = DeviceCapture::new(everything.clone());
    assert_eq!(
        DeviceStep::Listening,
        capture.update(0.1, &inputs(&keyboard, &hub))
    );
    sony.press(pad_map::NORTH);
    assert_eq!(
        DeviceStep::Captured(Captured::Pad {
            identity: "DualSense".to_owned(),
            name: "DualSense".to_owned(),
            control: button(pad_map::NORTH),
        }),
        capture.update(0.1, &inputs(&keyboard, &hub))
    );
    sony.release_all();

    // A key.
    let mut capture = DeviceCapture::new(everything.clone());
    capture.update(0.1, &inputs(&keyboard, &hub));
    keyboard.press(Key::ShiftLeft.code());
    assert_eq!(
        DeviceStep::Captured(Captured::Key(Key::ShiftLeft.code())),
        capture.update(0.1, &inputs(&keyboard, &hub)),
        "a modifier is a key like any other for a binding set"
    );
    keyboard.release_all();

    // A button of one RawInput device, and of the system mouse; what was held at the start
    // (the click that opened the dialog) is not the control.
    let gun = |buttons: u8| {
        vec![RawButtons {
            id: "\\\\?\\HID#gun".to_owned(),
            name: "Sinden Lightgun".to_owned(),
            buttons,
        }]
    };
    let mut capture = DeviceCapture::new(everything.clone());
    let (none, pulled) = (gun(0), gun(0b10));
    fn with_raw<'a>(
        hub: &'a FakeGamepadHub,
        raw: &'a [RawButtons],
        mouse: u8,
    ) -> CaptureInputs<'a> {
        CaptureInputs {
            keyboard: None,
            hub,
            raw,
            mouse,
        }
    }
    let with = |raw, mouse| with_raw(&hub, raw, mouse);
    assert_eq!(DeviceStep::Listening, capture.update(0.1, &with(&none, 1)));
    assert_eq!(DeviceStep::Listening, capture.update(0.1, &with(&none, 1)));
    assert_eq!(
        DeviceStep::Captured(Captured::Raw {
            id: "\\\\?\\HID#gun".to_owned(),
            name: "Sinden Lightgun".to_owned(),
            button: 1,
        }),
        capture.update(0.1, &with(&pulled, 1))
    );
    let mut capture = DeviceCapture::new(everything.clone());
    capture.update(0.1, &with(&none, 0));
    assert_eq!(
        DeviceStep::Captured(Captured::Mouse(MOUSE_RIGHT)),
        capture.update(0.1, &with(&none, 1 << MOUSE_RIGHT))
    );

    // A source that is off is not listened to.
    let mut capture = DeviceCapture::new(CaptureSources {
        pads: PadCapture::PadType(PadType::Xbox),
        ..CaptureSources::default()
    });
    capture.update(0.1, &with(&none, 0));
    sony.press(pad_map::SOUTH);
    keyboard.press(Key::Q.code());
    assert_eq!(
        DeviceStep::Listening,
        capture.update(0.1, &with(&pulled, 1)),
        "another type's pad, a gun, the mouse"
    );
    assert_eq!(
        DeviceStep::Listening,
        capture.update(0.1, &inputs(&keyboard, &hub))
    );
    xbox.press(pad_map::WEST);
    assert!(matches!(
        capture.update(0.1, &inputs(&keyboard, &hub)),
        DeviceStep::Captured(Captured::Pad { control, .. }) if control == button(pad_map::WEST)
    ));
}

#[test]
fn the_hotkey_button_is_never_the_control_and_makes_a_combination_where_asked() {
    let mut hub = FakeGamepadHub::default();
    let xbox = FakeGamepad::with_type("Xbox Controller", PadType::Xbox);
    hub.plug(&xbox);
    let keyboard = FakeKeyboard::default();
    let guide = HotkeyButton::Guide.control();
    assert_eq!(Some(button(pad_map::GUIDE)), guide);

    // A shortcut: Guide held, then R1, is Hotkey + R1; the wait does not run out meanwhile.
    let mut capture = DeviceCapture::new(CaptureSources {
        pads: PadCapture::Any,
        hotkey: guide,
        combinations: true,
        ..CaptureSources::default()
    });
    capture.update(0.1, &inputs(&keyboard, &hub));
    xbox.press(pad_map::GUIDE);
    for _ in 0..4 {
        assert_eq!(
            DeviceStep::Listening,
            capture.update(CAPTURE_SECONDS, &inputs(&keyboard, &hub)),
            "Guide alone is half a combination"
        );
    }
    assert!(capture.hotkey_pressed());
    xbox.press(pad_map::RIGHT_BUMPER);
    assert!(matches!(
        capture.update(0.1, &inputs(&keyboard, &hub)),
        DeviceStep::Captured(Captured::Pad { control, .. })
            if control == button(pad_map::RIGHT_BUMPER).with_hotkey(true)
    ));
    xbox.release_all();

    // A NES button: Guide is refused, and a control pressed with it is captured alone.
    let mut capture = DeviceCapture::new(CaptureSources {
        pads: PadCapture::Any,
        hotkey: guide,
        combinations: false,
        ..CaptureSources::default()
    });
    capture.update(0.1, &inputs(&keyboard, &hub));
    xbox.press(pad_map::GUIDE);
    assert_eq!(
        DeviceStep::Listening,
        capture.update(0.1, &inputs(&keyboard, &hub))
    );
    assert!(capture.hotkey_pressed());
    xbox.press(pad_map::EAST);
    assert!(matches!(
        capture.update(0.1, &inputs(&keyboard, &hub)),
        DeviceStep::Captured(Captured::Pad { control, .. }) if control == button(pad_map::EAST)
    ));
    xbox.release_all();

    // A pad without a mapping has no Hotkey button: its button 8 is a button.
    let raw = FakeGamepad::with_type("Arcade Stick", PadType::Unmapped);
    hub.plug(&raw);
    let mut capture = DeviceCapture::new(CaptureSources {
        pads: PadCapture::Any,
        hotkey: guide,
        ..CaptureSources::default()
    });
    capture.update(0.1, &inputs(&keyboard, &hub));
    raw.press(pad_map::GUIDE);
    assert!(matches!(
        capture.update(0.1, &inputs(&keyboard, &hub)),
        DeviceStep::Captured(Captured::Pad { identity, control, .. })
            if identity == "Arcade Stick" && control == button(pad_map::GUIDE)
    ));
}

#[test]
fn a_menu_shortcut_is_a_key_with_its_modifiers_and_escape_or_five_idle_seconds_give_up() {
    let hub = FakeGamepadHub::default();
    let mut keyboard = FakeKeyboard::default();
    let chords = CaptureSources {
        keyboard: KeyboardCapture::Chords,
        ..CaptureSources::default()
    };

    // A modifier alone is never the key, and holding it is not idleness.
    let mut capture = DeviceCapture::new(chords.clone());
    capture.update(0.1, &inputs(&keyboard, &hub));
    keyboard.press(Key::ControlLeft.code());
    keyboard.press(Key::ShiftRight.code());
    assert_eq!(
        DeviceStep::Listening,
        capture.update(CAPTURE_SECONDS * 2.0, &inputs(&keyboard, &hub))
    );
    keyboard.press(Key::K.code());
    assert_eq!(
        DeviceStep::Captured(Captured::Chord(
            Key::K.code(),
            HeldModifiers {
                control: true,
                alt: false,
                shift: true,
            }
        )),
        capture.update(0.1, &inputs(&keyboard, &hub))
    );
    keyboard.release_all();

    // Escape alone gives up; so do five seconds without a control.
    let mut capture = DeviceCapture::new(chords.clone());
    capture.update(0.1, &inputs(&keyboard, &hub));
    keyboard.press(Key::Escape.code());
    assert_eq!(
        DeviceStep::Cancelled,
        capture.update(0.1, &inputs(&keyboard, &hub))
    );
    keyboard.release_all();
    let mut capture = DeviceCapture::new(chords);
    capture.update(0.1, &inputs(&keyboard, &hub));
    assert_eq!(
        DeviceStep::Listening,
        capture.update(CAPTURE_SECONDS - 0.5, &inputs(&keyboard, &hub))
    );
    assert_eq!(
        DeviceStep::Cancelled,
        capture.update(1.0, &inputs(&keyboard, &hub))
    );
}

// ------------------------------------------------------------------ conflicts

#[test]
fn a_control_already_used_asks_and_keep_and_move_takes_it_from_the_other() {
    let mut bindings = desktop();
    let mut hub = FakeGamepadHub::default();
    let xbox = FakeGamepad::with_type("Xbox Controller", PadType::Xbox);
    hub.plug(&xbox);
    let pads = assigned(&hub, &mut bindings);
    let keyboard = FakeKeyboard::default();
    let mut shortcuts = String::new();
    let mut model = ControlsModel::new();
    model.go_to(ControlsSection::Pads);
    let nes_b = bindings.type_set(PadType::Xbox).get_action(InputAction::B);
    assert!(nes_b.is_bound());

    // NES A on the button NES B has: the dialog asks, nothing is bound yet.
    assert!(model.begin_capture(InputAction::A, &bindings, &hub));
    step(
        &mut model,
        &mut bindings,
        &mut shortcuts,
        &pads,
        &inputs(&keyboard, &hub),
    );
    xbox.press(nes_b.code);
    assert_eq!(
        Some(DialogEvent::Asked),
        step(
            &mut model,
            &mut bindings,
            &mut shortcuts,
            &pads,
            &inputs(&keyboard, &hub)
        )
    );
    let before = bindings.type_set(PadType::Xbox).get_action(InputAction::A);
    assert_ne!(nes_b, before);
    let Some(DialogState::Conflict { captured, found }) =
        model.capture().map(|dialog| dialog.state().clone())
    else {
        panic!("the dialog asks");
    };
    assert_eq!(1, found.len());
    assert_eq!("NES button B", found[0].who);
    assert_eq!(
        (
            "Xbox Controller".to_owned(),
            zax_platform::input::labels::of(nes_b)
        ),
        capture::captured_text(&bindings, &captured)
    );
    // While it asks, the wait does not run out and the devices stay the window's.
    xbox.release_all();
    assert_eq!(
        Some(DialogEvent::Open),
        model.update_capture(
            &mut bindings,
            &mut shortcuts,
            &pads,
            CAPTURE_SECONDS * 3.0,
            &inputs(&keyboard, &hub)
        )
    );
    assert!(model.holds_devices(&inputs(&keyboard, &hub)));

    // "Try again" listens anew; a free button is bound at once (the left face button: L3
    // is the Famicom microphone's since lot MIC).
    model.retry_capture();
    assert_eq!(
        Some(&DialogState::Listening),
        model.capture().map(capture::CaptureDialog::state)
    );
    step(
        &mut model,
        &mut bindings,
        &mut shortcuts,
        &pads,
        &inputs(&keyboard, &hub),
    );
    xbox.press(pad_map::WEST);
    assert!(matches!(
        step(
            &mut model,
            &mut bindings,
            &mut shortcuts,
            &pads,
            &inputs(&keyboard, &hub)
        ),
        Some(DialogEvent::Bound(_))
    ));
    assert_eq!(
        button(pad_map::WEST),
        bindings.type_set(PadType::Xbox).get_action(InputAction::A)
    );
    xbox.release_all();

    // "Keep and move": NES A takes the button, NES B has none left.
    assert!(model.begin_capture(InputAction::A, &bindings, &hub));
    step(
        &mut model,
        &mut bindings,
        &mut shortcuts,
        &pads,
        &inputs(&keyboard, &hub),
    );
    xbox.press(nes_b.code);
    step(
        &mut model,
        &mut bindings,
        &mut shortcuts,
        &pads,
        &inputs(&keyboard, &hub),
    );
    assert!(model.keep_and_move(&mut bindings, &mut shortcuts, &pads));
    assert!(model.capture().is_none());
    let set = bindings.type_set(PadType::Xbox);
    assert_eq!(nes_b, set.get_action(InputAction::A));
    assert!(!set.get_action(InputAction::B).is_bound());
    xbox.release_all();

    // "Cancel" changes nothing; a shortcut of the pad is a conflict too.
    let fast = bindings
        .type_set(PadType::Xbox)
        .get_action(InputAction::FAST_FORWARD);
    assert_eq!(PhysicalControl::trigger(pad_map::RIGHT_TRIGGER), fast);
    assert!(model.begin_capture(InputAction::B, &bindings, &hub));
    step(
        &mut model,
        &mut bindings,
        &mut shortcuts,
        &pads,
        &inputs(&keyboard, &hub),
    );
    xbox.trigger(pad_map::RIGHT_TRIGGER, 1.0);
    assert_eq!(
        Some(DialogEvent::Asked),
        step(
            &mut model,
            &mut bindings,
            &mut shortcuts,
            &pads,
            &inputs(&keyboard, &hub)
        )
    );
    let Some(DialogState::Conflict { found, .. }) = model.capture().map(|d| d.state().clone())
    else {
        panic!("the dialog asks");
    };
    assert_eq!(
        vec!["Fast forward".to_owned()],
        found.iter().map(|c| c.who.clone()).collect::<Vec<_>>()
    );
    model.cancel_capture();
    assert!(!model.keep_and_move(&mut bindings, &mut shortcuts, &pads));
    assert_eq!(
        fast,
        bindings
            .type_set(PadType::Xbox)
            .get_action(InputAction::FAST_FORWARD)
    );
    assert!(!bindings
        .type_set(PadType::Xbox)
        .get_action(InputAction::B)
        .is_bound());
    assert!(shortcuts.is_empty());
}

#[test]
fn a_shortcut_key_conflicts_with_the_menu_shortcuts_and_the_keyboard_sets() {
    let mut bindings = desktop();
    let hub = FakeGamepadHub::default();
    let pads = assigned(&hub, &mut bindings);
    menu_shortcuts::set_overrides("");
    let pause = Action {
        command: ShortcutCommand::Host(Command::PauseResume),
        number: 0,
    };
    let reset = Action {
        command: ShortcutCommand::Host(Command::Reset),
        number: 0,
    };
    let chord = |key: Key, modifiers: HeldModifiers| Captured::Chord(key.code(), modifiers);
    let control = HeldModifiers {
        control: true,
        ..HeldModifiers::default()
    };
    let none = HeldModifiers::default();

    // A free combination: no conflict, and the action has that chord alone.
    let target = CaptureTarget::ShortcutChord { action: pause };
    let free = chord(Key::F9, control);
    assert!(capture::conflicts(&target, &free, &bindings, &pads).is_empty());
    let mut shortcuts = String::new();
    assert!(capture::apply(
        &target,
        &free,
        &mut bindings,
        &mut shortcuts,
        &pads
    ));
    menu_shortcuts::set_overrides(&shortcuts);
    assert_eq!(
        vec![(
            Key::F9,
            ShortcutModifiers {
                control: true,
                shift: false,
                alt: false
            }
        )],
        menu_shortcuts::chords_of(pause)
    );

    // The same chord for another action: the first one is named, and loses it when moved.
    let other = CaptureTarget::ShortcutChord { action: reset };
    let found = capture::conflicts(&other, &free, &bindings, &pads);
    assert_eq!(
        vec![pause.label()],
        found.iter().map(|c| c.who.clone()).collect::<Vec<_>>()
    );
    let mut model = ControlsModel::new();
    let mut keyboard = FakeKeyboard::default();
    assert!(model.begin(other, &bindings, &hub));
    step(
        &mut model,
        &mut bindings,
        &mut shortcuts,
        &pads,
        &inputs(&keyboard, &hub),
    );
    keyboard.press(Key::ControlLeft.code());
    keyboard.press(Key::F9.code());
    assert_eq!(
        Some(DialogEvent::Asked),
        step(
            &mut model,
            &mut bindings,
            &mut shortcuts,
            &pads,
            &inputs(&keyboard, &hub)
        )
    );
    assert!(model.keep_and_move(&mut bindings, &mut shortcuts, &pads));
    menu_shortcuts::set_overrides(&shortcuts);
    assert!(menu_shortcuts::chords_of(pause).is_empty());
    assert_eq!(1, menu_shortcuts::chords_of(reset).len());

    // A bare key that a keyboard set binds: that binding is the conflict.
    let nes_a = bindings.keyboard(0).get_action(InputAction::A);
    let key = Key::from_code(nes_a.code).expect("a key");
    let found = capture::conflicts(
        &CaptureTarget::ShortcutChord { action: pause },
        &chord(key, none),
        &bindings,
        &pads,
    );
    assert!(
        found.iter().any(|c| c.who.contains("NES button A")),
        "{found:?}"
    );

    // A key of player one's set for a shortcut of the bindings: the other action of the set
    // that has it, and the menu shortcut on that bare key.
    let fast = CaptureTarget::ShortcutKey {
        action: InputAction::FAST_FORWARD,
    };
    let found = capture::conflicts(&fast, &Captured::Key(nes_a.code), &bindings, &pads);
    assert!(found.iter().any(|c| c.who == "NES button A"), "{found:?}");
    let mut text = shortcuts.clone();
    assert!(capture::apply(
        &fast,
        &Captured::Key(Key::F12.code()),
        &mut bindings,
        &mut text,
        &pads
    ));
    assert_eq!(
        PhysicalControl::key(Key::F12.code()),
        bindings.keyboard(0).get_action(InputAction::FAST_FORWARD)
    );
    menu_shortcuts::set_overrides("");
}

#[test]
fn a_pad_shortcut_is_bound_alone_or_with_the_hotkey_for_a_type_or_one_pad() {
    let mut bindings = desktop();
    let mut hub = FakeGamepadHub::default();
    let xbox = FakeGamepad::with_type("Xbox Controller", PadType::Xbox);
    hub.plug(&xbox);
    let pads = assigned(&hub, &mut bindings);
    let keyboard = FakeKeyboard::default();
    let mut shortcuts = String::new();
    let mut model = ControlsModel::new();

    // No pad of the type: nothing to press.
    assert!(!model.begin(
        CaptureTarget::ShortcutPad {
            action: InputAction::SOFT_RESET,
            pad_type: PadType::Nintendo,
            identity: None,
        },
        &bindings,
        &hub
    ));

    // Guide + L3 for the soft reset of every Xbox pad.
    assert!(model.begin(
        CaptureTarget::ShortcutPad {
            action: InputAction::SOFT_RESET,
            pad_type: PadType::Xbox,
            identity: None,
        },
        &bindings,
        &hub
    ));
    assert!(model
        .capture()
        .is_some_and(capture::CaptureDialog::takes_combinations));
    step(
        &mut model,
        &mut bindings,
        &mut shortcuts,
        &pads,
        &inputs(&keyboard, &hub),
    );
    xbox.press(pad_map::GUIDE);
    step(
        &mut model,
        &mut bindings,
        &mut shortcuts,
        &pads,
        &inputs(&keyboard, &hub),
    );
    xbox.press(pad_map::LEFT_STICK);
    assert!(matches!(
        step(
            &mut model,
            &mut bindings,
            &mut shortcuts,
            &pads,
            &inputs(&keyboard, &hub)
        ),
        Some(DialogEvent::Bound(_))
    ));
    assert_eq!(
        button(pad_map::LEFT_STICK).with_hotkey(true),
        bindings
            .type_set(PadType::Xbox)
            .get_action(InputAction::SOFT_RESET)
    );
    assert_eq!(
        format!(
            "Guide + {}",
            zax_platform::input::labels::of(button(pad_map::LEFT_STICK))
        ),
        capture::pad_control_text(&bindings, button(pad_map::LEFT_STICK).with_hotkey(true))
    );
    xbox.release_all();

    // A combination and the control alone are two different bindings: Guide + R1 is the quick
    // save, R1 alone the zoom; capturing R1 alone for one pad meets the zoom only.
    let found = capture::conflicts(
        &CaptureTarget::ShortcutPad {
            action: InputAction::SOFT_RESET,
            pad_type: PadType::Xbox,
            identity: Some("Xbox Controller".to_owned()),
        },
        &Captured::Pad {
            identity: "Xbox Controller".to_owned(),
            name: "Xbox Controller".to_owned(),
            control: button(pad_map::RIGHT_BUMPER),
        },
        &bindings,
        &pads,
    );
    assert_eq!(1, found.len(), "{found:?}");
    // For one pad, what is bound is its exception.
    let one_pad = CaptureTarget::ShortcutPad {
        action: InputAction::SOFT_RESET,
        pad_type: PadType::Xbox,
        identity: Some("Xbox Controller".to_owned()),
    };
    assert!(capture::apply(
        &one_pad,
        &Captured::Pad {
            identity: "Xbox Controller".to_owned(),
            name: "Xbox Controller".to_owned(),
            control: button(pad_map::LEFT_STICK),
        },
        &mut bindings,
        &mut shortcuts,
        &pads
    ));
    assert!(bindings.has_exceptions("Xbox Controller"));
    assert_eq!(
        button(pad_map::LEFT_STICK).with_hotkey(true),
        bindings
            .type_set(PadType::Xbox)
            .get_action(InputAction::SOFT_RESET)
    );
}

// ------------------------------------------------------------------ accessories

fn stick_zapper() -> ZapperConfig {
    let mut config = ZapperConfig::default();
    config.mode = AimMode::StickAbsolute;
    config
}

#[test]
fn a_trigger_is_a_device_and_a_control_and_follows_the_device_that_aims() {
    let mut bindings = desktop();
    let mut hub = FakeGamepadHub::default();
    let xbox = FakeGamepad::with_type("Xbox Controller", PadType::Xbox);
    let sony = FakeGamepad::with_type("DualSense", PadType::PlayStation);
    hub.plug(&xbox).plug(&sony);
    let pads = assigned(&hub, &mut bindings);
    bindings.set_zapper(ZapperSlot::Main, stick_zapper());
    let config = bindings.zapper(ZapperSlot::Main).clone();
    let pad = |identity: &str, control: PhysicalControl| Captured::Pad {
        identity: identity.to_owned(),
        name: identity.to_owned(),
        control,
    };

    // The pad that aims (player one's): "the device that aims", so the trigger follows it.
    assert_eq!(Some("Xbox Controller"), pads.assigned_identity(0));
    assert_eq!(
        Some(TriggerBinding::aim_pad(button(pad_map::SOUTH))),
        capture::trigger_of(
            &config,
            &pad("Xbox Controller", button(pad_map::SOUTH)),
            &pads
        )
    );
    // Another pad, a key, a gun, the mouse: that precise device.
    assert_eq!(
        Some(TriggerBinding::new(
            TriggerDevice::Pad("DualSense".to_owned()),
            TriggerControl::Physical(button(pad_map::SOUTH))
        )),
        capture::trigger_of(&config, &pad("DualSense", button(pad_map::SOUTH)), &pads)
    );
    assert_eq!(
        Some(TriggerBinding::new(
            TriggerDevice::Keyboard,
            TriggerControl::Physical(PhysicalControl::key(Key::Space.code()))
        )),
        capture::trigger_of(&config, &Captured::Key(Key::Space.code()), &pads)
    );
    let gun = Captured::Raw {
        id: "gun-path".to_owned(),
        name: "Gun".to_owned(),
        button: MOUSE_LEFT,
    };
    assert_eq!(
        Some(TriggerBinding::new(
            TriggerDevice::Raw("gun-path".to_owned()),
            TriggerControl::Mouse(MOUSE_LEFT)
        )),
        capture::trigger_of(&config, &gun, &pads)
    );
    assert_eq!(
        Some(TriggerBinding::new(
            TriggerDevice::SystemMouse,
            TriggerControl::Mouse(MOUSE_RIGHT)
        )),
        capture::trigger_of(&config, &Captured::Mouse(MOUSE_RIGHT), &pads)
    );
    // A gun that aims is the device that aims; so is the mouse of a Zapper on the pointer.
    let mut raw = config.clone();
    raw.mode = AimMode::Raw;
    raw.raw_device = "gun-path".to_owned();
    assert_eq!(
        Some(TriggerBinding::aim_mouse(MOUSE_LEFT)),
        capture::trigger_of(&raw, &gun, &pads)
    );
    assert_eq!(
        Some(TriggerBinding::aim_mouse(MOUSE_RIGHT)),
        capture::trigger_of(
            &ZapperConfig::default(),
            &Captured::Mouse(MOUSE_RIGHT),
            &pads
        )
    );

    // The table: device tag and control, two triggers at most.
    let devices = [RawMouseInfo {
        id: "gun-path".to_owned(),
        name: "Gun".to_owned(),
    }];
    let context = TagContext {
        pads: &pads,
        hub: &hub,
        raw: &devices,
    };
    let rows = accessories::action_rows(&config, &context);
    assert_eq!(ZapperAction::Trigger, rows[0].action);
    assert_eq!("Trigger", rows[0].name);
    assert_eq!("Shot off the screen", rows[1].name);
    assert_eq!(1, rows[0].cells.len());
    assert_eq!("P1's pad", rows[0].cells[0].tag);
    assert!(rows[0].can_add);

    // A second trigger through the dialog's target; a third has no place.
    let mut shortcuts = String::new();
    let second = CaptureTarget::Trigger {
        slot: ZapperSlot::Main,
        action: ZapperAction::Trigger,
        index: 1,
    };
    assert!(capture::apply(
        &second,
        &gun,
        &mut bindings,
        &mut shortcuts,
        &pads
    ));
    let third = CaptureTarget::Trigger {
        slot: ZapperSlot::Main,
        action: ZapperAction::Trigger,
        index: 2,
    };
    assert!(!capture::apply(
        &third,
        &Captured::Key(Key::Space.code()),
        &mut bindings,
        &mut shortcuts,
        &pads
    ));
    let config = bindings.zapper(ZapperSlot::Main).clone();
    let rows = accessories::action_rows(&config, &context);
    assert_eq!(
        vec![
            ("P1's pad".to_owned(), rows[0].cells[0].control.clone()),
            ("Gun".to_owned(), "Left button".to_owned())
        ],
        rows[0]
            .cells
            .iter()
            .map(|cell| (cell.tag.clone(), cell.control.clone()))
            .collect::<Vec<_>>()
    );
    assert!(!rows[0].can_add);
    assert!(config.has_chosen_actions(accessories::family(&config)));

    // The same trigger for the shot off the screen is a conflict; moved, the trigger loses it.
    let offscreen = CaptureTarget::Trigger {
        slot: ZapperSlot::Main,
        action: ZapperAction::Offscreen,
        index: 0,
    };
    let found = capture::conflicts(&offscreen, &gun, &bindings, &pads);
    assert_eq!(1, found.len());
    assert_eq!("Zapper (port 2) \u{b7} Trigger", found[0].who);
    // Replacing a trigger by itself is no conflict.
    assert!(capture::conflicts(&second, &gun, &bindings, &pads).is_empty());

    // Removing one.
    bindings.edit_zapper(ZapperSlot::Main, |config| {
        accessories::remove_trigger(config, ZapperAction::Trigger, 0);
    });
    let actions = bindings.zapper(ZapperSlot::Main).actions();
    assert_eq!(
        vec![TriggerBinding::new(
            TriggerDevice::Raw("gun-path".to_owned()),
            TriggerControl::Mouse(MOUSE_LEFT)
        )],
        actions.trigger
    );
}

#[test]
fn the_pad_and_axis_choices_name_what_they_are() {
    let mut bindings = desktop();
    let mut hub = FakeGamepadHub::default();
    let xbox = FakeGamepad::with_type("Xbox Controller", PadType::Xbox);
    let stick = FakeGamepad::with_type("Flight Stick", PadType::Unmapped);
    hub.plug(&xbox).plug(&stick);
    let pads = assigned(&hub, &mut bindings);
    let mut config = stick_zapper();

    let (selected, choices) = accessories::pad_choices(&config, &pads, &hub);
    assert_eq!(0, selected);
    assert_eq!(
        vec![
            "Player 1's pad (Xbox Controller)",
            "Player 2's pad",
            "Xbox Controller",
            "Flight Stick"
        ],
        choices
            .iter()
            .map(|choice| choice.label.as_str())
            .collect::<Vec<_>>()
    );
    assert_eq!(PadRef::Player(0), choices[0].pad);
    // A precise pad that is unplugged stays in the list, marked.
    config.pad = PadRef::Pad("Gone Pad".to_owned());
    let (selected, choices) = accessories::pad_choices(&config, &pads, &hub);
    assert_eq!("Gone Pad (unplugged)", choices[selected].label);
    assert!(accessories::aiming_pad(&config, &pads, &hub).is_none());

    // The axes of a pad with a mapping have names, triggers included.
    config.pad = PadRef::Player(0);
    let device = accessories::aiming_pad(&config, &pads, &hub);
    assert_eq!(
        Some("Xbox Controller"),
        device.map(zax_platform::input::GamepadDevice::identity)
    );
    let axes = accessories::axis_choices(device);
    assert_eq!(
        vec![
            "Axis 0 \u{b7} left stick X",
            "Axis 1 \u{b7} left stick Y",
            "Axis 2 \u{b7} right stick X",
            "Axis 3 \u{b7} right stick Y",
            "Axis 4 \u{b7} left trigger (L2)",
            "Axis 5 \u{b7} right trigger (R2)"
        ],
        axes.iter()
            .map(|(_, name)| name.as_str())
            .collect::<Vec<_>>()
    );
    // Those of a pad without one are numbers.
    config.pad = PadRef::Pad("Flight Stick".to_owned());
    let axes = accessories::axis_choices(accessories::aiming_pad(&config, &pads, &hub));
    assert_eq!(16, axes.len());
    assert_eq!("Axis 7", axes[7].1);

    // The RawInput devices: all of them, each one, and the one chosen when it is gone.
    let devices = [RawMouseInfo {
        id: "gun-path".to_owned(),
        name: "Gun".to_owned(),
    }];
    config.raw_device = "old-gun".to_owned();
    let (selected, choices) = accessories::raw_choices(&config, &devices);
    assert_eq!(
        vec!["Every gun and mouse", "Gun", "RawInput mouse (unplugged)"],
        choices
            .iter()
            .map(|(_, name)| name.as_str())
            .collect::<Vec<_>>()
    );
    assert_eq!(2, selected);
    assert!(accessories::has_zone(AimMode::StickRelative));
    assert!(accessories::has_zone(AimMode::Raw));
    assert!(!accessories::has_zone(AimMode::System));
}

#[test]
fn the_stick_view_and_the_detection_follow_the_aiming_pad() {
    let mut bindings = desktop();
    let mut hub = FakeGamepadHub::default();
    let xbox = FakeGamepad::with_type("Xbox Controller", PadType::Xbox);
    hub.plug(&xbox);
    let pads = assigned(&hub, &mut bindings);
    let mut config = stick_zapper();
    config.dead_zone = 0.3;
    config.axes[1].invert = true;
    bindings.set_zapper(ZapperSlot::Main, config.clone());

    // At rest: the middle. Inside the dead zone: seen, but not aimed with.
    let device = accessories::aiming_pad(&config, &pads, &hub);
    let rest = accessories::stick_view(&config, device);
    assert_eq!(
        ([0.0, 0.0], [0.0, 0.0], 0.3),
        (rest.position, rest.aim, rest.dead_zone)
    );
    xbox.axis(pad_map::LEFT_STICK_X, 1.0);
    let right = accessories::stick_view(&config, device);
    assert!(right.position[0] > 0.9 && right.aim[0] > 0.9, "{right:?}");
    xbox.axis(pad_map::LEFT_STICK_X, 0.0);
    // The pad counts upwards, the view downwards, and this Zapper turns its vertical axis round.
    xbox.axis(pad_map::LEFT_STICK_Y, 1.0);
    let up = accessories::stick_view(&config, device);
    assert!(up.position[1] > 0.9, "{up:?}");
    xbox.release_all();
    assert_eq!([0.0, 0.0], accessories::stick_view(&config, None).position);

    // Detect: right, then down, on the right stick; the Zapper takes both axes.
    let mut model = ControlsModel::new();
    model.go_to(ControlsSection::Accessories);
    model.begin_detection(ZapperSlot::Main, device.expect("the pad"));
    assert_eq!(
        Some(DetectionStep::PushRight),
        model.detection(ZapperSlot::Main)
    );
    assert_eq!(None, model.detection(ZapperSlot::Second));
    assert!(model.holds_devices(&inputs(&FakeKeyboard::default(), &hub)));
    assert_eq!(
        "Push the stick to the right...",
        accessories::detection_text(DetectionStep::PushRight)
    );
    xbox.axis(pad_map::RIGHT_STICK_X, 1.0);
    assert_eq!(
        Some(DetectionStep::Release),
        model.update_detection(&mut bindings, device)
    );
    xbox.axis(pad_map::RIGHT_STICK_X, 0.0);
    assert_eq!(
        Some(DetectionStep::PushDown),
        model.update_detection(&mut bindings, device)
    );
    xbox.axis(pad_map::RIGHT_STICK_Y, -1.0);
    assert_eq!(
        Some(DetectionStep::Done),
        model.update_detection(&mut bindings, device)
    );
    assert_eq!(None, model.detection(ZapperSlot::Main));
    let axes = bindings.zapper(ZapperSlot::Main).axes;
    assert_eq!(
        (pad_map::RIGHT_STICK_X, pad_map::RIGHT_STICK_Y),
        (axes[0].index, axes[1].index)
    );
    assert!(!axes[0].invert && !axes[1].invert);
    xbox.release_all();

    // The pad gone, or another Zapper's tab shown: the detection stops.
    model.begin_detection(ZapperSlot::Main, device.expect("the pad"));
    assert_eq!(None, model.update_detection(&mut bindings, None));
    assert_eq!(None, model.detection(ZapperSlot::Main));
    model.begin_detection(ZapperSlot::Main, device.expect("the pad"));
    model.select_zapper(ZapperSlot::Second);
    assert_eq!(None, model.detection(ZapperSlot::Main));
    assert_eq!(ZapperSlot::Second, model.zapper());
}

#[test]
fn a_gun_is_calibrated_on_the_four_corners_of_the_window() {
    let mut bindings = desktop();
    let window = [100.0, 50.0, 1280.0, 720.0];
    let mut model = ControlsModel::new();
    model.begin_calibration(ZapperSlot::Main, "gun-path");
    assert!(model.fullscreen());
    let reported = [
        [110.0, 70.0],
        [1300.0, 60.0],
        [1350.0, 700.0],
        [90.0, 740.0],
    ];

    // The click that started it is not a shot; a device that reports no point is not one.
    assert!(!model.update_calibration(&mut bindings, Some(reported[0]), true, window));
    assert!(!model.update_calibration(&mut bindings, Some(reported[0]), false, window));
    assert!(!model.update_calibration(&mut bindings, None, true, window));
    assert!(!model.update_calibration(&mut bindings, None, false, window));
    assert_eq!(
        Some(0),
        model.calibration.as_ref().map(CalibrationFlow::corner)
    );
    assert_eq!("top left", accessories::corner_name(0));

    for (index, point) in reported.into_iter().enumerate() {
        assert_eq!(
            Some(index),
            model.calibration.as_ref().map(CalibrationFlow::corner)
        );
        let done = model.update_calibration(&mut bindings, Some(point), true, window);
        assert_eq!(index == 3, done);
        // Held: one shot only.
        assert!(!model.update_calibration(&mut bindings, Some(point), true, window));
        model.update_calibration(&mut bindings, Some(point), false, window);
    }
    assert!(model.calibration.is_none());
    let calibration = bindings
        .gun_calibration("gun-path")
        .expect("kept for the gun");
    assert_eq!(window, calibration.target);
    let [x, y] = calibration.apply(reported[2]);
    assert!(
        (x - 1380.0).abs() < 0.5 && (y - 770.0).abs() < 0.5,
        "{x} {y}"
    );

    // Four shots at the same place enclose nothing: the flow starts again and says so.
    let mut flow = CalibrationFlow::new(ZapperSlot::Second, "other".to_owned());
    flow.update(None, false, window);
    for _ in 0..4 {
        assert_eq!(None, flow.update(Some([5.0, 5.0]), true, window));
        flow.update(Some([5.0, 5.0]), false, window);
    }
    assert!(flow.failed);
    assert_eq!(0, flow.corner());

    // Escape leaves, and does nothing else while it is held.
    let hub = FakeGamepadHub::default();
    let mut keyboard = FakeKeyboard::default();
    model.begin_calibration(ZapperSlot::Main, "gun-path");
    keyboard.press(Key::Escape.code());
    assert!(accessories::leave_asked(Some(&keyboard), &hub));
    model.leave_fullscreen();
    assert!(!model.fullscreen());
    assert!(model.holds_devices(&inputs(&keyboard, &hub)));
    keyboard.release_all();
    assert!(!model.holds_devices(&inputs(&keyboard, &hub)));
}

#[test]
fn the_aim_test_aims_as_the_zapper_is_set_and_marks_each_shot() {
    let mut bindings = desktop();
    let mut hub = FakeGamepadHub::default();
    let xbox = FakeGamepad::with_type("Xbox Controller", PadType::Xbox);
    hub.plug(&xbox);
    let pads = assigned(&hub, &mut bindings);
    let mut config = stick_zapper();
    config.zone = AimZone::Visible;
    let cut = [8, 8, 8, 8];
    let frame = AimFrame {
        size: [1280.0, 720.0],
        window: None,
        hub: &hub,
        player_pads: [pads.assigned_identity(0), None],
        keyboard: None,
        pointer: [0.0, 0.0],
        mouse_buttons: 0,
        cut,
        seconds: 1.0 / 60.0,
        hotkey: None,
        hotkey_held: false,
    };
    let mut test = AimTest::new(ZapperSlot::Main);
    assert_eq!(Some(ZapperSlot::Main), test.slot);

    // At rest: the middle of the visible picture.
    let aim = test.update(&config, None, &frame, &mut NoRawDevices);
    let AimTarget::Pixel(pixel) = aim.target else {
        panic!("a game-picture zone aims at an NES pixel");
    };
    assert_eq!((128, 120), (pixel.x, pixel.y));
    assert!(test.shots.is_empty());

    // Stick to the top left corner of the zone, trigger pulled: one mark, there.
    xbox.axis(pad_map::LEFT_STICK_X, -1.0);
    xbox.axis(pad_map::LEFT_STICK_Y, 1.0);
    xbox.trigger(pad_map::RIGHT_TRIGGER, 1.0);
    let aim = test.update(&config, None, &frame, &mut NoRawDevices);
    assert!(aim.trigger && !aim.offscreen);
    test.update(&config, None, &frame, &mut NoRawDevices);
    assert_eq!(1, test.shots.len(), "held: one shot");
    let AimTarget::Pixel(corner) = test.shots[0] else {
        panic!("an NES pixel");
    };
    assert_eq!((8, 8), (corner.x, corner.y));
    xbox.trigger(pad_map::RIGHT_TRIGGER, 0.0);
    test.update(&config, None, &frame, &mut NoRawDevices);
    xbox.trigger(pad_map::LEFT_TRIGGER, 1.0);
    let aim = test.update(&config, None, &frame, &mut NoRawDevices);
    assert!(aim.offscreen && !aim.trigger);
    assert_eq!(1, test.shots.len());
    // The list is capped.
    for _ in 0..(accessories::MAX_SHOTS + 10) {
        xbox.trigger(pad_map::RIGHT_TRIGGER, 1.0);
        test.update(&config, None, &frame, &mut NoRawDevices);
        xbox.trigger(pad_map::RIGHT_TRIGGER, 0.0);
        test.update(&config, None, &frame, &mut NoRawDevices);
    }
    assert_eq!(accessories::MAX_SHOTS, test.shots.len());

    // The neutral frame: 4:3, centred above the strip, and it maps pixels both ways.
    let picture = accessories::neutral_picture([1280.0, 720.0], 64.0);
    assert!((picture[2] / picture[3] - 4.0 / 3.0).abs() < 0.001);
    assert!((picture[0] * 2.0 + picture[2] - 1280.0).abs() < 0.01);
    assert!(picture[1] + picture[3] <= 720.0 - 64.0);
    let point = accessories::point_of_pixel(picture, [128.0, 120.0]);
    assert!((point[0] - 640.0).abs() < 0.01);
    assert_eq!(
        Some([128, 120]),
        accessories::pixel_of_point(picture, point)
    );
    assert_eq!(None, accessories::pixel_of_point(picture, [0.0, 0.0]));
    assert_eq!(
        Some([255, 239]),
        accessories::pixel_of_point(
            picture,
            [
                picture[0] + picture[2] - 0.01,
                picture[1] + picture[3] - 0.01
            ]
        )
    );

    // View + Menu on a pad leaves as Escape does.
    xbox.release_all();
    assert!(!accessories::leave_asked(None, &hub));
    xbox.press(pad_map::BACK);
    assert!(!accessories::leave_asked(None, &hub));
    xbox.press(pad_map::START);
    assert!(accessories::leave_asked(None, &hub));
}

// ------------------------------------------------------------------ shortcuts

#[test]
fn the_shortcuts_page_groups_searches_and_marks_what_a_zapper_moves() {
    let mut bindings = desktop();
    let mut hub = FakeGamepadHub::default();
    let xbox = FakeGamepad::with_type("Xbox Controller", PadType::Xbox);
    hub.plug(&xbox);
    let pads = assigned(&hub, &mut bindings);
    menu_shortcuts::set_overrides("");

    // The column: the type of player one's pad by default; a pad that is gone gives its type.
    let column = shortcuts::column_in_force(None, &pads, &hub, &bindings);
    assert_eq!(
        Column {
            pad_type: PadType::Xbox,
            identity: None
        },
        column
    );
    assert_eq!(
        Some(0),
        shortcuts::column_player(&column, &pads, &hub, &bindings)
    );
    let gone = Column {
        pad_type: PadType::Nintendo,
        identity: Some("Switch Pro".to_owned()),
    };
    assert_eq!(
        Column {
            pad_type: PadType::Nintendo,
            identity: None
        },
        shortcuts::column_in_force(Some(&gone), &pads, &hub, &bindings)
    );
    let choices = shortcuts::column_choices(&hub, &bindings);
    assert_eq!(8, choices.len(), "seven types and the connected pad");
    assert_eq!("Xbox / XInput", choices[0].label);
    assert_eq!("Xbox Controller only", choices[1].label);

    // Outside a game, with the Zapper on the mouse: nothing moves; the only badges are those of
    // the shortcuts on L2 and R2, which the pachinko lever and the paddle's knob take in their
    // games.
    let tables = shortcuts::tables(
        &bindings,
        &column,
        Some(0),
        [false, false],
        shortcuts::GameAccessories::default(),
        None,
    );
    let now = &tables.now;
    let page = shortcuts::lines(&tables, "");
    assert_eq!(6, page.len(), "every group has shortcuts");
    assert!(page.iter().flat_map(|(_, lines)| lines).all(|line| {
        line.badge.as_deref().is_none_or(|badge| {
            badge.ends_with("in pachinko games") || badge.ends_with("in paddle games")
        })
    }));
    assert_eq!(MenuRule::OnRelease, now.menu_rule);
    assert_eq!(
        "Now: the console menu opens when Guide, pressed alone, is let go (Guide + control is a combination).",
        shortcuts::menu_rule_text(now.menu_rule)
    );

    // The Zapper aimed with player one's stick: its triggers are R2 and L2. Outside a game the
    // fast forward is marked "in Zapper games"; in a game with a Zapper, "in this game".
    bindings.set_zapper(ZapperSlot::Main, stick_zapper());
    let tables = shortcuts::tables(
        &bindings,
        &column,
        Some(0),
        [false, false],
        shortcuts::GameAccessories::default(),
        None,
    );
    let now = &tables.now;
    let page = shortcuts::lines(&tables, "fast forward");
    let lines: Vec<_> = page.iter().flat_map(|(_, lines)| lines).collect();
    let fast = lines
        .iter()
        .find(|line| line.row.input == Some(InputAction::FAST_FORWARD))
        .expect("the fast forward");
    assert_eq!(
        Some(format!(
            "Guide + {} in Zapper games",
            zax_platform::input::labels::of(PhysicalControl::trigger(pad_map::RIGHT_TRIGGER))
        )),
        fast.badge
    );
    assert!(!fast.row.moved());
    let tables = shortcuts::tables(
        &bindings,
        &column,
        Some(0),
        [false, true],
        shortcuts::GameAccessories::default(),
        None,
    );
    let now = &tables.now;
    let page = shortcuts::lines(&tables, "");
    let fast = page
        .iter()
        .flat_map(|(_, lines)| lines)
        .find(|line| line.row.input == Some(InputAction::FAST_FORWARD))
        .expect("the fast forward");
    assert!(fast.row.moved());
    assert!(fast
        .badge
        .as_deref()
        .is_some_and(|badge| badge.ends_with("in this game")));
    assert_eq!(MenuRule::DoublePress, now.menu_rule);

    // The search leaves out the groups it finds nothing in; a search that finds nothing, all.
    let tables = shortcuts::tables(
        &bindings,
        &column,
        Some(0),
        [false, false],
        shortcuts::GameAccessories::default(),
        None,
    );
    let now = &tables.now;
    let found = shortcuts::lines(&tables, "quick");
    assert_eq!(1, found.len());
    assert!(found[0].1.len() >= 2);
    assert!(shortcuts::lines(&tables, "no such shortcut").is_empty());
}

#[test]
fn the_buttons_of_a_shortcut_clear_it_put_its_default_back_and_reset_the_layout() {
    let mut bindings = desktop();
    menu_shortcuts::set_overrides("");
    let column = Column {
        pad_type: PadType::Xbox,
        identity: None,
    };
    let table = |bindings: &InputBindings| {
        shortcuts::tables(
            bindings,
            &column,
            None,
            [false, false],
            shortcuts::GameAccessories::default(),
            None,
        )
        .now
    };
    let mut text = String::new();

    // A shortcut of the bindings: its key and its pad control.
    let row = table(&bindings)
        .input_row(InputAction::FAST_FORWARD)
        .expect("the fast forward")
        .clone();
    let default_key = bindings.keyboard(0).get_action(InputAction::FAST_FORWARD);
    assert!(!shortcuts::keyboard_changed(&row, &bindings));
    shortcuts::clear_keyboard(&row, &mut bindings, &mut text);
    assert!(!bindings
        .keyboard(0)
        .get_action(InputAction::FAST_FORWARD)
        .is_bound());
    assert_eq!(
        default_key.is_bound(),
        shortcuts::keyboard_changed(&row, &bindings)
    );
    shortcuts::default_keyboard(&row, &mut bindings, &mut text);
    assert_eq!(
        default_key,
        bindings.keyboard(0).get_action(InputAction::FAST_FORWARD)
    );

    let default_pad = shortcuts::default_pad(&row, &bindings, PadType::Xbox);
    assert_eq!(
        PhysicalControl::trigger(pad_map::RIGHT_TRIGGER),
        default_pad
    );
    shortcuts::set_pad(&row, &mut bindings, &column, PhysicalControl::NONE);
    assert!(!bindings
        .type_set(PadType::Xbox)
        .get_action(InputAction::FAST_FORWARD)
        .is_bound());
    shortcuts::set_pad(
        &row,
        &mut bindings,
        &column,
        button(pad_map::LEFT_STICK).with_hotkey(true),
    );
    assert_eq!(
        button(pad_map::LEFT_STICK).with_hotkey(true),
        bindings
            .type_set(PadType::Xbox)
            .get_action(InputAction::FAST_FORWARD)
    );

    // A menu shortcut: left without a key, then back on its default.
    let menu_row = table(&bindings)
        .rows
        .iter()
        .find(|row| row.menu.is_some() && !row.keyboard.is_empty())
        .expect("a menu shortcut with a key")
        .clone();
    let action = menu_row.menu.expect("a menu action");
    shortcuts::clear_keyboard(&menu_row, &mut bindings, &mut text);
    menu_shortcuts::set_overrides(&text);
    assert!(menu_shortcuts::chords_of(action).is_empty());
    assert!(shortcuts::keyboard_changed(&menu_row, &bindings));
    shortcuts::default_keyboard(&menu_row, &mut bindings, &mut text);
    menu_shortcuts::set_overrides(&text);
    assert!(!menu_shortcuts::chords_of(action).is_empty());
    assert!(!menu_shortcuts::is_rebound(action));

    // "Default RetroArch layout": every keyboard shortcut and the pad shortcuts of the type back
    // on their defaults; the NES buttons stay where the player put them.
    shortcuts::clear_keyboard(&menu_row, &mut bindings, &mut text);
    bindings.edit_type_set(PadType::Xbox, |set| {
        set.set_action(InputAction::A, button(pad_map::LEFT_STICK))
    });
    shortcuts::reset_layout(&mut bindings, &mut text, PadType::Xbox);
    assert!(text.is_empty());
    assert_eq!(
        default_key,
        bindings.keyboard(0).get_action(InputAction::FAST_FORWARD)
    );
    let set = bindings.type_set(PadType::Xbox);
    assert_eq!(default_pad, set.get_action(InputAction::FAST_FORWARD));
    assert_eq!(button(pad_map::LEFT_STICK), set.get_action(InputAction::A));
    menu_shortcuts::set_overrides("");
}

// ------------------------------------------------------------------ texts

#[test]
fn every_text_of_the_new_sections_is_in_both_languages() {
    for language in [UiLanguage::English, UiLanguage::French] {
        let _scope = UiLanguageScope::new(language);
        let mut texts: Vec<String> = Vec::new();
        for mode in AimMode::ALL {
            texts.push(accessories::mode_name(mode));
            texts.push(accessories::mode_help(mode));
        }
        for zone in AimZone::ALL {
            texts.push(accessories::zone_name(zone));
            texts.push(accessories::zone_help(zone));
        }
        for step in [
            DetectionStep::PushRight,
            DetectionStep::Release,
            DetectionStep::PushDown,
            DetectionStep::Done,
        ] {
            texts.push(accessories::detection_text(step));
        }
        texts.extend((0..4).map(accessories::corner_name));
        texts.extend((0..6).map(|index| accessories::axis_name(index, true)));
        texts.push(accessories::axis_name(9, false));
        texts.extend(ZapperSlot::ALL.into_iter().map(capture::zapper_name));
        texts.extend(
            [ZapperAction::Trigger, ZapperAction::Offscreen]
                .into_iter()
                .map(capture::zapper_action_name),
        );
        texts.extend((0..4).map(capture::mouse_button_name));
        for rule in [
            MenuRule::OnPress,
            MenuRule::OnRelease,
            MenuRule::DoublePress,
        ] {
            texts.push(shortcuts::menu_rule_text(rule));
        }
        for key in [
            "controls.capture.title",
            "controls.capture.listens",
            "controls.capture.combination",
            "controls.capture.hotkey_refused",
            "controls.capture.received",
            "controls.capture.used",
            "controls.capture.keep",
            "controls.capture.retry",
            "controls.capture.cancel",
            "controls.capture.device.keyboard",
            "controls.capture.device.pads",
            "controls.capture.device.raw",
            "controls.capture.device.mouse",
            "controls.accessories.later",
            "controls.zapper.intro",
            "controls.zapper.mode",
            "controls.zapper.pad",
            "controls.zapper.pad.missing",
            "controls.zapper.axis.horizontal",
            "controls.zapper.axis.vertical",
            "controls.zapper.axis.invert",
            "controls.zapper.detect",
            "controls.zapper.dead_zone",
            "controls.zapper.speed",
            "controls.zapper.zone",
            "controls.zapper.zone.gun",
            "controls.zapper.sight",
            "controls.zapper.raw.device",
            "controls.zapper.raw.none",
            "controls.zapper.calibrate",
            "controls.zapper.calibrate.choose",
            "controls.zapper.calibrated",
            "controls.zapper.not_calibrated",
            "controls.zapper.calibration.forget",
            "controls.zapper.gun_note",
            "controls.zapper.calibration.aim",
            "controls.zapper.calibration.pull",
            "controls.zapper.calibration.no_point",
            "controls.zapper.calibration.failed",
            "controls.zapper.calibration.leave",
            "controls.zapper.actions",
            "controls.zapper.action",
            "controls.zapper.triggers",
            "controls.zapper.no_trigger",
            "controls.zapper.add_trigger",
            "controls.zapper.actions.reset",
            "controls.zapper.test",
            "controls.zapper.test.help",
            "controls.zapper.feedback",
            "controls.zapper.feedback.recoil",
            "controls.zapper.feedback.hotr",
            "controls.test.on",
            "controls.test.off",
            "controls.test.outside",
            "controls.test.through_camera",
            "controls.test.strip",
            "controls.test.leave",
            "controls.shortcuts.hotkey",
            "controls.shortcuts.rule.title",
            "controls.shortcuts.rule",
            "controls.shortcuts.column",
            "controls.shortcuts.search",
            "controls.shortcuts.reset_layout",
            "controls.shortcuts.reset_layout.help",
            "controls.shortcuts.nothing_found",
            "controls.shortcuts.shortcut",
            "controls.shortcuts.keyboard",
            "controls.shortcuts.pad",
            "controls.shortcuts.held",
            "controls.shortcuts.fixed",
            "controls.shortcuts.badge.game",
            "controls.shortcuts.badge.zapper",
            "controls.remove",
            "controls.default",
            "controls.tag.keyboard",
            "controls.tag.mouse",
            "controls.tag.player_pad",
            "options.new.controllers_line",
        ] {
            let text = strings::get(key);
            assert_ne!(key, text, "{key} has no text in {language:?}");
            texts.push(text);
        }
        for text in texts {
            assert!(!text.is_empty());
            assert!(
                !text.starts_with("controls."),
                "a text key is shown as it is: {text}"
            );
        }
    }
    let _scope = UiLanguageScope::new(UiLanguage::French);
    assert_eq!(
        "Gâchette",
        capture::zapper_action_name(ZapperAction::Trigger)
    );
    assert_eq!(
        "Tir hors écran",
        capture::zapper_action_name(ZapperAction::Offscreen)
    );
    assert_eq!(
        "Joystick absolu",
        accessories::mode_name(AimMode::StickAbsolute)
    );
    assert_eq!("Garder et déplacer", strings::get("controls.capture.keep"));
    assert_eq!(
        "Axe 0 \u{b7} stick gauche X",
        accessories::axis_name(0, true)
    );
    assert_eq!(
        "Disposition RetroArch par défaut",
        strings::get("controls.shortcuts.reset_layout")
    );
}

// ------------------------------------------------------------------ the former windows

#[test]
fn the_former_windows_are_gone_and_their_ways_in_open_the_controls_window() {
    let mut harness = harness();

    // The key configuration command: the window, on the keys of the pads.
    harness.run(Command::ShowKeyConfig);
    harness.draw();
    assert!(harness.ui.state.controls);
    assert_eq!(ControlsSection::Pads, harness.ui.controls.section);
    assert_eq!(
        Some(UiCommand::ShowControls),
        harness.ui.take_console_request()
    );
    harness.ui.run_ui_command(UiCommand::CloseWindows);
    assert!(!harness.ui.state.any_window_open());

    // The shortcuts command: the window, on its shortcuts.
    harness.ui.run_ui_command(UiCommand::ShowShortcuts);
    harness.draw();
    assert!(harness.ui.state.controls);
    assert_eq!(ControlsSection::Shortcuts, harness.ui.controls.section);
    assert_eq!(
        Some(UiCommand::ShowControls),
        harness.ui.take_console_request()
    );

    // The menu bar has one entry for everything that is a control, and none that sets a port.
    harness.ui.menu_bar = MenuBarModel::new();
    let mut controls = 0;
    for menu in harness.ui.menu_bar.menus().to_vec() {
        for item in &menu.items {
            assert_ne!(Some(Command::ShowKeyConfig), item.command, "{}", item.label);
            assert_ne!(Some(Command::SetPortType), item.command, "{}", item.label);
            assert_ne!(
                Some(UiCommand::ShowShortcuts),
                item.ui_command,
                "{}",
                item.label
            );
            if item.ui_command == Some(UiCommand::ShowControls) {
                controls += 1;
            }
        }
    }
    assert_eq!(1, controls);
    // The commands still exist for a binding or a script.
    assert!(Command::from_name("tools.key_config").is_some());
    assert!(Command::from_name("emulation.set_port_type").is_some());
    assert_eq!(
        Some(UiCommand::ShowShortcuts),
        UiCommand::from_name("ui.show_shortcuts")
    );
}

// ------------------------------------------------------------------ drawing

#[test]
fn the_new_sections_the_dialog_and_the_fullscreen_screens_draw_in_both_languages() {
    for language in [UiLanguage::English, UiLanguage::French] {
        let _scope = UiLanguageScope::new(language);
        let mut harness = harness();
        let xbox = FakeGamepad::with_type("Xbox Controller", PadType::Xbox);
        harness.pads.plug(&xbox);
        {
            let hub = &harness.pads;
            harness.input.edit(|bindings, pads, _| {
                pads.skip_startup_delay(hub, bindings);
                pads.update(hub, bindings, 1.0);
            });
        }
        assert_eq!(Some("Xbox Controller"), harness.input.assigned_pad(0));
        harness.draw_frames(2);

        // Every aim mode of both Zappers, with and without a game.
        for in_game in [false, true] {
            if in_game {
                harness.launch("g0");
                harness.host.set_game_port(1, Some(PortDevice::Zapper));
            }
            harness.ui.open_controls_on(ControlsSection::Accessories);
            for slot in ZapperSlot::ALL {
                for mode in AimMode::ALL {
                    harness.input.edit(|bindings, _, _| {
                        bindings.edit_zapper(slot, |config| {
                            config.mode = mode;
                            config.raw_device = "gun-path".to_owned();
                        });
                    });
                    harness.ui.controls.select_zapper(slot);
                    harness.draw_frames(2);
                }
            }
            // The fullscreen aim test, a shot fired, then left with View + Menu.
            harness.input.edit(|bindings, _, _| {
                bindings.edit_zapper(ZapperSlot::Main, |config| {
                    config.mode = AimMode::StickRelative;
                });
            });
            harness.ui.controls.begin_aim_test(ZapperSlot::Main);
            harness.draw_frames(2);
            xbox.trigger(pad_map::RIGHT_TRIGGER, 1.0);
            xbox.axis(pad_map::LEFT_STICK_X, 1.0);
            harness.draw_frames(3);
            assert_eq!(
                Some(1),
                harness
                    .ui
                    .controls
                    .aim_test
                    .as_ref()
                    .map(|test| test.shots.len())
            );
            assert!(harness.input.capture_in_progress());
            xbox.release_all();
            xbox.press(pad_map::BACK).press(pad_map::START);
            harness.draw();
            assert!(!harness.ui.controls.fullscreen());
            xbox.release_all();
            harness.draw_frames(2);
            assert!(harness.ui.state.controls);

            // The calibration screen, left with Escape.
            harness
                .ui
                .controls
                .begin_calibration(ZapperSlot::Main, "gun-path");
            harness.draw_frames(2);
            assert!(harness.ui.controls.fullscreen());
            harness.keyboard.press(Key::Escape.code());
            harness.draw();
            assert!(!harness.ui.controls.fullscreen());
            harness.keyboard.release_all();
            harness.draw_frames(2);

            // The shortcuts, with a search.
            harness.ui.open_controls_on(ControlsSection::Shortcuts);
            harness.draw_frames(2);
            harness.ui.controls.search = "zoom".to_owned();
            harness.draw_frames(2);
            harness.ui.controls.search = "nothing answers".to_owned();
            harness.draw_frames(2);
            harness.ui.controls.search.clear();
            harness.ui.controls.shortcut_column = Some(Column {
                pad_type: PadType::Xbox,
                identity: Some("Xbox Controller".to_owned()),
            });
            harness.draw_frames(2);
        }

        // The dialog: listening, then asking about a control that is used.
        harness.ui.open_controls_on(ControlsSection::Pads);
        harness.ui.controls.select_tab(PadTab::Type(PadType::Xbox));
        harness.ui.controls.select_scope(PadScope::EveryPad);
        harness.draw();
        assert!(harness.ui.controls.begin_capture(
            InputAction::A,
            harness.input.bindings(),
            &harness.pads
        ));
        harness.draw_frames(2);
        let nes_b = harness
            .input
            .bindings()
            .type_set(PadType::Xbox)
            .get_action(InputAction::B);
        xbox.press(nes_b.code);
        harness.draw_frames(2);
        assert!(matches!(
            harness
                .ui
                .controls
                .capture()
                .map(capture::CaptureDialog::state),
            Some(DialogState::Conflict { .. })
        ));
        xbox.release_all();
        harness.draw_frames(2);
        harness.ui.controls.cancel_capture();
        harness.draw_frames(2);

        // A trigger of the Zapper and a menu shortcut go through the same dialog.
        harness.ui.open_controls_on(ControlsSection::Accessories);
        assert!(harness.ui.controls.begin(
            CaptureTarget::Trigger {
                slot: ZapperSlot::Main,
                action: ZapperAction::Trigger,
                index: 0,
            },
            harness.input.bindings(),
            &harness.pads
        ));
        harness.draw_frames(2);
        harness.keyboard.press(Key::Space.code());
        harness.draw();
        assert!(harness.ui.controls.capture().is_none());
        assert_eq!(
            vec![TriggerBinding::new(
                TriggerDevice::Keyboard,
                TriggerControl::Physical(PhysicalControl::key(Key::Space.code()))
            )],
            harness
                .input
                .bindings()
                .zapper(ZapperSlot::Main)
                .actions()
                .trigger
        );
        harness.keyboard.release_all();
        harness.draw_frames(2);
    }
}

#[test]
fn a_menu_shortcut_captured_in_the_window_is_written_to_the_setting() {
    use zax_settings::catalogue::SettingId;
    let mut harness = harness();
    menu_shortcuts::set_overrides("");
    let pause = Action {
        command: ShortcutCommand::Host(Command::PauseResume),
        number: 0,
    };
    harness.ui.open_controls_on(ControlsSection::Shortcuts);
    harness.draw();
    assert!(harness.ui.controls.begin(
        CaptureTarget::ShortcutChord { action: pause },
        harness.input.bindings(),
        &harness.pads
    ));
    harness.draw_frames(2);
    harness.keyboard.press(Key::AltLeft.code());
    harness.keyboard.press(Key::F9.code());
    harness.draw();
    assert!(harness.ui.controls.capture().is_none());
    let text = harness
        .host
        .settings()
        .get(SettingId::UiShortcuts)
        .as_text()
        .to_owned();
    assert!(text.contains("Alt+F9"), "{text}");
    assert_eq!(
        vec![(
            Key::F9,
            ShortcutModifiers {
                control: false,
                shift: false,
                alt: true
            }
        )],
        menu_shortcuts::chords_of(pause)
    );
    // Until the keys are released the shortcut just bound does not run.
    assert!(harness.input.capture_in_progress());
    harness.keyboard.release_all();
    harness.draw();
    // The input layer lets go a frame after the window stopped holding the devices.
    harness.sample(1.0);
    harness.sample(1.0);
    assert!(!harness.input.capture_in_progress());
    menu_shortcuts::set_overrides("");
}

/// A calibration with a margin aims at four targets that far inside the screen; without one,
/// at the screen's corners. The margin is the Zapper's, kept with its settings.
#[test]
fn a_calibration_with_a_margin_aims_inside_the_screen() {
    use zax_app::input::zapper_config::{ZapperConfig, DEFAULT_CALIBRATION_MARGIN};
    use zax_app::ui::controls::accessories::inset;
    assert_eq!(
        [480.0, 270.0, 960.0, 540.0],
        inset([0.0, 0.0, 1920.0, 1080.0], 0.25)
    );
    assert_eq!(
        [100.0, 50.0, 800.0, 900.0],
        inset([100.0, 50.0, 800.0, 900.0], 0.0)
    );
    let mut model = ControlsModel::new();
    model.begin_calibration(ZapperSlot::Main, "gun-path");
    assert!(model.calibration.as_ref().unwrap().margin.abs() < f32::EPSILON);
    model.begin_calibration_within(ZapperSlot::Main, "gun-path", 0.25);
    assert!((model.calibration.as_ref().unwrap().margin - 0.25).abs() < f32::EPSILON);

    let mut config = ZapperConfig::default();
    assert!((config.calibration_margin - DEFAULT_CALIBRATION_MARGIN).abs() < f32::EPSILON);
    config.calibration_margin = 0.1;
    assert_eq!(config, ZapperConfig::read(&config.write()));
}
