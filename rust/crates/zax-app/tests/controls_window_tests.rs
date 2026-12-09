//! Lot CONTROLLER, phase P5a: the Controls window. Its model (the sections, "This game", the
//! players and the devices, the NES buttons of each pad type, the capture of a control), the
//! ways it opens, its texts in both languages, and the frame it draws.
#![allow(clippy::expect_used, clippy::unwrap_used)] // test code
#![allow(clippy::too_many_lines, clippy::assert_is_empty)] // one scenario per test

mod common;
mod ui_harness;

use common::{FakeGamepad, FakeGamepadHub, FakeKeyboard};
use ui_harness::{UiHarness, UiLanguageScope};
use zax_app::emulation::game_ports::{ConsoleKind, GamePorts, PortDevice, PortSource};
use zax_app::input::control_capture::{
    CaptureDevice, CaptureInputs, CaptureStep, Captured, ControlCapture, CAPTURE_SECONDS,
};
use zax_app::input::gamepad_assignment::GamepadAssignment;
use zax_app::input::input_action::InputAction;
use zax_app::input::zapper_config::{AimMode, PadRef, ZapperSlot};
use zax_app::input::{DesktopInputSource, FaceLayout, InputBindings, PlayerSource};
use zax_app::persistence::input_binding_store::NullInputBindingStore;
use zax_app::ui::commands::UiCommand;
use zax_app::ui::controls::capture::{CaptureDialog, CaptureTarget, DialogEvent};
use zax_app::ui::controls::{
    self, ControlsModel, ControlsSection, DeviceInputs, DeviceKind, PadScope, PadTab,
};
use zax_app::ui::menu_bar::MenuBarModel;
use zax_app::ui::strings::{self, UiLanguage};
use zax_app::ui::text;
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

/// A harness whose input layer has the desktop's defaults, as the program's.
fn harness() -> UiHarness {
    let mut harness = UiHarness::new(&["Arkanoid"]);
    harness.input = DesktopInputSource::new(desktop(), Box::new(NullInputBindingStore));
    harness
}

/// The pads plugged in and given to the players, as a few frames of the program do.
fn assigned(hub: &FakeGamepadHub, bindings: &mut InputBindings) -> GamepadAssignment {
    let mut pads = GamepadAssignment::new();
    pads.skip_startup_delay(hub, bindings);
    pads.update(hub, bindings, 1.0);
    pads
}

/// What a capture reads of the keyboard and the pads, with no mouse nor gun.
fn inputs<'a>(keyboard: &'a FakeKeyboard, hub: &'a FakeGamepadHub) -> CaptureInputs<'a> {
    CaptureInputs {
        keyboard: Some(keyboard),
        hub,
        raw: &[],
        mouse: 0,
    }
}

// ------------------------------------------------------------------ opening

#[test]
fn the_window_opens_on_its_overview_without_a_game_and_on_this_game_from_a_game() {
    let mut harness = harness();

    harness.ui.run_ui_command(UiCommand::ShowControls);
    harness.draw();
    assert!(harness.ui.state.controls);
    assert_eq!(ControlsSection::Overview, harness.ui.controls.section);

    // Escape closes it as it closes every window.
    harness.ui.run_ui_command(UiCommand::CloseWindows);
    harness.draw();
    assert!(!harness.ui.state.controls);

    harness.launch("g0");
    harness.ui.run_ui_command(UiCommand::ShowControls);
    harness.draw();
    assert!(harness.ui.state.controls);
    assert_eq!(ControlsSection::Game, harness.ui.controls.section);
    assert!(harness.ui.state.any_window_open());
}

#[test]
fn the_tools_menu_has_the_controls_entry_enabled_without_a_game() {
    let mut harness = harness();
    harness.ui.menu_bar = MenuBarModel::new();
    let tools = harness
        .ui
        .menu_bar
        .menus()
        .iter()
        .find(|menu| menu.title == text::menu_tools())
        .expect("the Tools menu")
        .clone();
    let entry = tools
        .items
        .iter()
        .find(|item| item.ui_command == Some(UiCommand::ShowControls))
        .expect("the Controls entry");
    assert_eq!("Controls…", entry.label);
    assert!(MenuBarModel::is_enabled(entry, &harness.host));
    assert_eq!(
        Some(UiCommand::ShowControls),
        UiCommand::from_name("ui.show_controls")
    );
}

// ------------------------------------------------------------------ texts

#[test]
fn every_text_of_the_window_is_in_both_languages() {
    for language in [UiLanguage::English, UiLanguage::French] {
        let _scope = UiLanguageScope::new(language);
        let mut texts: Vec<String> = Vec::new();
        for section in ControlsSection::ALL {
            texts.push(section.title());
            texts.push(section.summary());
        }
        for section in ControlsSection::DESCRIBED {
            texts.push(section.scope());
        }
        texts.extend(controls::RULES.into_iter().map(strings::get));
        texts.extend(PadTab::ALL.into_iter().map(PadTab::title));
        texts.extend(
            controls::NES_BUTTONS
                .into_iter()
                .map(controls::nes_button_name),
        );
        texts.extend(
            controls::PORT_DEVICES
                .into_iter()
                .map(controls::device_name),
        );
        texts.extend(controls::CONSOLES.into_iter().map(controls::console_name));
        texts.extend(PortSource::ALL.into_iter().map(controls::source_name));
        texts.extend(
            [FaceLayout::ByPosition, FaceLayout::ByLabel]
                .into_iter()
                .map(controls::face_layout_name),
        );
        texts.extend(controls::raw_button_names(0b111));
        for text in texts {
            assert!(!text.trim().is_empty());
            assert!(!text.starts_with("controls."), "{text}");
        }
    }
    assert_eq!("", ControlsSection::Overview.scope());

    let _french = UiLanguageScope::new(UiLanguage::French);
    assert_eq!("Contrôles", strings::get("controls.title"));
    assert_eq!(
        vec![
            "Vue d'ensemble",
            "Ce jeu",
            "Joueurs et manettes",
            "Touches des manettes",
            "Accessoires",
            "Raccourcis",
            "Visualiser",
            "Visualiser (console)",
        ],
        ControlsSection::ALL.map(ControlsSection::title).to_vec()
    );
    assert_eq!("par jeu", ControlsSection::Game.scope());
    assert_eq!(
        vec![
            "Xbox / XInput",
            "Nintendo",
            "Wiimote",
            "PlayStation",
            "Pad générique",
            "Pad sans mapping",
            "Console portable",
            "Clavier"
        ],
        PadTab::ALL.map(PadTab::title).to_vec()
    );
}

// ------------------------------------------------------------------ this game

#[test]
fn this_game_shows_each_port_with_its_source_and_keeps_the_players_choice() {
    let mut harness = harness();
    assert_eq!(
        None,
        harness.host.game_port_plan(),
        "nothing without a game"
    );

    harness.launch("g0");
    let xbox = FakeGamepad::with_type("Xbox Controller", PadType::Xbox);
    harness.pads.plug(&xbox);
    harness.tick(1.0);

    let view = |harness: &mut UiHarness| {
        let plan = harness.host.game_port_plan().expect("a game runs");
        let drivers = [0, 1].map(|port| {
            controls::port_driver(
                port,
                plan.ports[port].value,
                harness.input.bindings(),
                harness.input.pads(),
                &harness.pads,
                None,
            )
        });
        controls::game_view(&plan, harness.host.game_ports_choice(), drivers)
    };

    // Two controllers by the console's default, each on AUTO.
    let before = view(&mut harness);
    assert_eq!(ConsoleKind::Nes, before.console);
    assert_eq!(None, before.console_choice);
    assert!(!before.has_choice);
    for card in &before.cards {
        assert_eq!(PortDevice::Controller, card.device);
        assert!(card.automatic);
        assert_eq!(PortSource::ConsoleDefault, card.source);
        assert_eq!("Source: console default", card.source_line);
        assert_eq!(ControlsSection::Players, card.link);
    }
    assert_eq!(
        "Player 1: Xbox Controller + keyboard",
        before.cards[0].driver
    );
    assert_eq!(5, before.sources.len());
    assert_eq!(PortSource::Player, before.sources[0].source);
    assert_eq!([None, None], before.sources[0].ports);
    let default = before.sources.last().expect("the console's default");
    assert_eq!([true, true], default.retained);
    assert_eq!("Set in Players and devices.", before.four_score_reason);

    // The player plugs a Zapper into port 2: no badge, the source is the player's choice.
    harness.host.set_game_port(1, Some(PortDevice::Zapper));
    let chosen = view(&mut harness);
    assert!(chosen.has_choice);
    assert!(chosen.cards[0].automatic);
    assert!(!chosen.cards[1].automatic);
    assert_eq!(PortDevice::Zapper, chosen.cards[1].device);
    assert_eq!(PortSource::Player, chosen.cards[1].source);
    assert_eq!(ControlsSection::Accessories, chosen.cards[1].link);
    assert_eq!("the mouse (system pointer)", chosen.cards[1].driver);
    assert_eq!([false, true], chosen.sources[0].retained);
    assert_eq!([true, false], chosen.sources[4].retained);
    assert_eq!(
        "Not available while a Zapper is plugged.",
        chosen.four_score_reason
    );

    // The console too, then back to automatic.
    harness.host.set_game_console(Some(ConsoleKind::Famicom));
    let famicom = view(&mut harness);
    assert_eq!(ConsoleKind::Famicom, famicom.console);
    assert_eq!(Some(ConsoleKind::Famicom), famicom.console_choice);
    harness.host.reset_game_ports();
    assert_eq!(GamePorts::default(), harness.host.game_ports_choice());
    assert_eq!(before, view(&mut harness));
}

// ------------------------------------------------------- players and devices

#[test]
fn a_players_combo_offers_auto_each_pad_and_nobody() {
    let mut bindings = desktop();
    let mut hub = FakeGamepadHub::default();
    let xbox = FakeGamepad::with_type("Xbox Controller", PadType::Xbox);
    let sony = FakeGamepad::with_type("DualSense", PadType::PlayStation);
    hub.plug(&sony).plug(&xbox);
    let pads = assigned(&hub, &mut bindings);

    // Auto gives the Xbox pad to player one by the priority list, and says so.
    let (selected, choices) = controls::player_choices(&bindings, &pads, &hub, 0);
    assert_eq!(0, selected);
    let labels: Vec<&str> = choices.iter().map(|choice| choice.label.as_str()).collect();
    assert_eq!(
        vec![
            "Auto: Xbox Controller",
            "DualSense",
            "Xbox Controller",
            "Nobody"
        ],
        labels
    );

    // Pinned to a pad that is then unplugged: the pad stays in the list, marked.
    controls::set_player(&mut bindings, 0, PlayerSource::Pad("DualSense".to_owned()));
    hub.unplug("DualSense");
    let (selected, choices) = controls::player_choices(&bindings, &pads, &hub, 0);
    assert_eq!("DualSense (unplugged)", choices[selected].label);
    assert_eq!("Auto", choices[0].label);

    // The same pad pinned to the other player: the first one goes back to Auto.
    controls::set_player(&mut bindings, 1, PlayerSource::Pad("dualsense".to_owned()));
    assert_eq!(PlayerSource::Auto, *bindings.player_source(0));
    assert_eq!(Some(1), bindings.pinned_player("DualSense"));
    controls::set_player(&mut bindings, 1, PlayerSource::Nobody);
    let (selected, choices) = controls::player_choices(&bindings, &pads, &hub, 1);
    assert_eq!("Nobody", choices[selected].label);
}

#[test]
fn the_priority_list_moves_a_type_up_and_down() {
    let mut bindings = desktop();
    let before = controls::priority(&bindings);
    assert_eq!(PadType::Handheld, before[0]);
    assert_eq!(PadType::Xbox, before[1]);
    assert_eq!(
        vec![PadType::Unmapped],
        controls::outside_priority(&bindings)
    );

    controls::move_priority(&mut bindings, 1, true);
    let after = controls::priority(&bindings);
    assert_eq!(PadType::Xbox, after[0]);
    assert_eq!(PadType::Handheld, after[1]);
    assert!(bindings.has_chosen_auto_priority());

    // Nothing at the ends.
    controls::move_priority(&mut bindings, 0, true);
    let last = after.len() - 1;
    controls::move_priority(&mut bindings, last, false);
    controls::move_priority(&mut bindings, 99, true);
    assert_eq!(after, controls::priority(&bindings));

    controls::move_priority(&mut bindings, 0, false);
    assert_eq!(before, controls::priority(&bindings));
}

#[test]
fn the_device_table_gives_each_device_its_type_and_its_role() {
    let mut bindings = desktop();
    let mut hub = FakeGamepadHub::default();
    let xbox = FakeGamepad::with_type("Xbox Controller", PadType::Xbox);
    let stick = FakeGamepad::with_type("Flight Stick", PadType::Unmapped);
    hub.plug(&xbox).plug(&stick);
    let pads = assigned(&hub, &mut bindings);
    let gun = zax_platform::input::raw_mouse::RawMouseInfo {
        id: "gun-path".to_owned(),
        name: "Sinden".to_owned(),
    };
    let raw = [gun];
    let rows = |bindings: &InputBindings, zapper_ports| {
        controls::device_rows(
            bindings,
            &DeviceInputs {
                pads: &pads,
                hub: &hub,
                raw: &raw,
                zapper_ports,
            },
        )
    };

    let table = rows(&bindings, [false, false]);
    let shown: Vec<(DeviceKind, &str, &str, String)> = table
        .iter()
        .map(|row| {
            (
                row.kind,
                row.name.as_str(),
                row.type_name.as_str(),
                row.role_line(),
            )
        })
        .collect();
    assert_eq!(
        vec![
            (
                DeviceKind::Keyboard,
                "Keyboard",
                "Keyboard",
                "Player 1 \u{b7} Shortcuts".to_owned()
            ),
            (
                DeviceKind::Pad,
                "Xbox Controller",
                "Xbox / XInput",
                "Player 1".to_owned()
            ),
            (
                DeviceKind::Pad,
                "Flight Stick",
                "Pad without a mapping",
                "\u{2014}".to_owned()
            ),
            (
                DeviceKind::RawMouse,
                "Sinden",
                "Mouse or gun (RawInput)",
                "\u{2014}".to_owned()
            ),
        ],
        shown
    );

    // The keyboard off player one while a pad plays it.
    bindings.set_keyboard_plays_player_one(false);
    assert_eq!("Shortcuts", rows(&bindings, [false, false])[0].role_line());

    // A Zapper on port 2 aimed with player one's stick: that pad aims and fires it.
    bindings.edit_zapper(ZapperSlot::Main, |config| {
        config.mode = AimMode::StickAbsolute;
        config.pad = PadRef::Player(0);
    });
    let table = rows(&bindings, [false, true]);
    assert_eq!(
        "Player 1 \u{b7} Aims the Zapper (port 2) \u{b7} Zapper trigger (port 2)",
        table[1].role_line()
    );
    assert_eq!("\u{2014}", table[3].role_line());

    // The same Zapper on the gun.
    bindings.edit_zapper(ZapperSlot::Main, |config| {
        config.mode = AimMode::Raw;
        config.raw_device = "gun-path".to_owned();
    });
    let table = rows(&bindings, [false, true]);
    assert_eq!("Player 1", table[1].role_line());
    assert_eq!(
        "Aims the Zapper (port 2) \u{b7} Zapper trigger (port 2)",
        table[3].role_line()
    );
}

#[test]
fn the_test_button_follows_one_device_at_a_time() {
    let mut model = ControlsModel::new();
    model.toggle_test(DeviceKind::Pad, "Xbox Controller");
    assert!(model.is_tested(DeviceKind::Pad, "Xbox Controller"));
    model.toggle_test(DeviceKind::Keyboard, "");
    assert!(!model.is_tested(DeviceKind::Pad, "Xbox Controller"));
    assert!(model.is_tested(DeviceKind::Keyboard, ""));
    model.toggle_test(DeviceKind::Keyboard, "");
    assert_eq!(None, model.tested);

    let mut hub = FakeGamepadHub::default();
    let xbox = FakeGamepad::with_type("Xbox Controller", PadType::Xbox);
    hub.plug(&xbox);
    xbox.press(pad_map::SOUTH);
    assert_eq!(
        vec![zax_platform::input::labels::of(button(pad_map::SOUTH))],
        controls::pressed_on_pad(&hub, "xbox controller")
    );
    let mut keyboard = FakeKeyboard::default();
    keyboard.press(Key::Enter.code());
    assert_eq!(vec!["Enter"], controls::pressed_on_keyboard(&keyboard));
    assert_eq!(
        vec!["Left button", "Middle button"],
        controls::raw_button_names(0b101)
    );
}

// ------------------------------------------------------------------ pad keys

#[test]
fn the_nes_buttons_are_bound_per_type_and_a_pad_holds_its_exceptions() {
    let mut bindings = desktop();
    let tab = PadTab::Type(PadType::Xbox);
    let every = PadScope::EveryPad;
    let pad = PadScope::Pad("Xbox Controller".to_owned());
    bindings.gamepad_of_type_mut("Xbox Controller", PadType::Xbox);

    let rows = controls::nes_rows(&bindings, tab, &every, 0);
    assert_eq!(
        controls::NES_BUTTONS.to_vec(),
        rows.iter().map(|row| row.action).collect::<Vec<_>>()
    );
    let a = |bindings: &InputBindings, scope: &PadScope| {
        controls::nes_rows(bindings, tab, scope, 0)
            .into_iter()
            .find(|row| row.action == InputAction::A)
            .expect("NES A")
    };
    // By position on the desktop: NES A on the right button.
    assert_eq!(button(pad_map::EAST), a(&bindings, &every).control);
    assert!(!a(&bindings, &pad).exception);

    // "Every pad of this type": the pad follows.
    assert!(controls::bind_nes_button(
        &mut bindings,
        tab,
        &every,
        0,
        InputAction::A,
        button(pad_map::NORTH)
    ));
    assert_eq!(button(pad_map::NORTH), a(&bindings, &every).control);
    assert_eq!(button(pad_map::NORTH), a(&bindings, &pad).control);
    assert!(!a(&bindings, &pad).exception);

    // "This pad only": an exception, which the type does not see.
    assert!(controls::bind_nes_button(
        &mut bindings,
        tab,
        &pad,
        0,
        InputAction::A,
        button(pad_map::WEST)
    ));
    let own = a(&bindings, &pad);
    assert_eq!(button(pad_map::WEST), own.control);
    assert!(own.exception);
    assert_eq!(
        zax_platform::input::labels::of(button(pad_map::WEST)),
        own.label
    );
    assert_eq!(button(pad_map::NORTH), a(&bindings, &every).control);
    assert!(bindings.has_exceptions("Xbox Controller"));

    // The pad's reset removes its exceptions, the type's puts the defaults back.
    controls::reset_tab(&mut bindings, tab, &pad, 0);
    assert!(!bindings.has_exceptions("Xbox Controller"));
    assert_eq!(button(pad_map::NORTH), a(&bindings, &pad).control);
    controls::reset_tab(&mut bindings, tab, &every, 0);
    assert_eq!(button(pad_map::EAST), a(&bindings, &every).control);

    // A key is refused by a pad set, a pad button by the keyboard's.
    assert!(!controls::bind_nes_button(
        &mut bindings,
        tab,
        &every,
        0,
        InputAction::A,
        PhysicalControl::key(Key::Z.code())
    ));
    assert!(!controls::bind_nes_button(
        &mut bindings,
        PadTab::Keyboard,
        &every,
        0,
        InputAction::A,
        button(pad_map::SOUTH)
    ));
}

#[test]
fn the_keyboard_tab_edits_the_set_of_each_player() {
    let mut bindings = desktop();
    let every = PadScope::EveryPad;
    let key = PhysicalControl::key(Key::Q.code());
    assert!(controls::bind_nes_button(
        &mut bindings,
        PadTab::Keyboard,
        &every,
        1,
        InputAction::START,
        key
    ));
    assert_eq!(key, bindings.keyboard(1).get_action(InputAction::START));
    assert_ne!(key, bindings.keyboard(0).get_action(InputAction::START));
    let start = controls::nes_rows(&bindings, PadTab::Keyboard, &every, 1)
        .into_iter()
        .find(|row| row.action == InputAction::START)
        .expect("Start");
    assert_eq!(key, start.control);
    assert!(!start.exception);

    let before = bindings.keyboard(0).bindings().to_vec();
    controls::reset_tab(&mut bindings, PadTab::Keyboard, &every, 1);
    assert_ne!(key, bindings.keyboard(1).get_action(InputAction::START));
    assert_eq!(before, bindings.keyboard(0).bindings().to_vec());
}

#[test]
fn a_type_copies_the_nes_buttons_of_another_mapped_type() {
    let mut bindings = desktop();
    assert!(controls::copy_sources(PadType::Unmapped).is_empty());
    let sources = controls::copy_sources(PadType::PlayStation);
    assert!(sources.contains(&PadType::Xbox));
    assert!(!sources.contains(&PadType::PlayStation));
    assert!(!sources.contains(&PadType::Unmapped));

    bindings.edit_type_set(PadType::Xbox, |set| {
        set.set_action(InputAction::A, button(pad_map::LEFT_BUMPER));
        set.set_action(InputAction::START, button(pad_map::NORTH));
    });
    bindings.set_left_stick_dpad(PadType::Xbox, false);
    let shortcut = bindings
        .type_set(PadType::PlayStation)
        .get_action(InputAction::FAST_FORWARD);

    controls::copy_type(&mut bindings, PadType::PlayStation, PadType::Xbox);
    let sony = bindings.type_set(PadType::PlayStation);
    assert_eq!(
        button(pad_map::LEFT_BUMPER),
        sony.get_action(InputAction::A)
    );
    assert_eq!(button(pad_map::NORTH), sony.get_action(InputAction::START));
    assert_eq!(shortcut, sony.get_action(InputAction::FAST_FORWARD));
    assert!(!bindings.left_stick_dpad(PadType::PlayStation));

    // Nothing from or to a pad without a mapping.
    let unmapped = bindings.type_set(PadType::Unmapped).bindings().to_vec();
    controls::copy_type(&mut bindings, PadType::Unmapped, PadType::Xbox);
    assert_eq!(
        unmapped,
        bindings.type_set(PadType::Unmapped).bindings().to_vec()
    );
}

#[test]
fn the_tab_and_the_scope_follow_the_connected_pads() {
    let mut hub = FakeGamepadHub::default();
    let xbox = FakeGamepad::with_type("Xbox Controller", PadType::Xbox);
    hub.plug(&xbox);
    let mut model = ControlsModel::new();
    let bindings = desktop();
    assert_eq!(PadTab::Type(PadType::Xbox), model.tab());
    assert_eq!(
        vec![("Xbox Controller".to_owned(), "Xbox Controller".to_owned())],
        controls::pads_of_type(&hub, &bindings, PadType::Xbox)
    );
    assert!(controls::pads_of_type(&hub, &bindings, PadType::Nintendo).is_empty());

    model.select_scope(PadScope::Pad("Xbox Controller".to_owned()));
    assert_eq!(
        Some(CaptureDevice::Pad("Xbox Controller".to_owned())),
        model.capture_device(&hub, &bindings)
    );
    model.follow_pads(&hub, &bindings);
    assert_eq!(PadScope::Pad("Xbox Controller".to_owned()), model.scope);

    // Another tab: every pad of that type again; no pad of it, nothing to press.
    model.select_tab(PadTab::Type(PadType::Nintendo));
    assert_eq!(PadScope::EveryPad, model.scope);
    assert_eq!(None, model.capture_device(&hub, &bindings));
    assert!(!model.begin_capture(InputAction::A, &desktop(), &hub));
    model.select_tab(PadTab::Keyboard);
    assert_eq!(
        Some(CaptureDevice::Keyboard),
        model.capture_device(&hub, &bindings)
    );

    // The pad of the scope unplugged: back to every pad of the type.
    model.select_tab(PadTab::Type(PadType::Xbox));
    model.select_scope(PadScope::Pad("Xbox Controller".to_owned()));
    hub.unplug("Xbox Controller");
    model.follow_pads(&hub, &bindings);
    assert_eq!(PadScope::EveryPad, model.scope);
}

// A pad the bindings filed under a type before it was detected as another (owner request,
// 2026-12-09): the editors file it under the type whose set it follows, and a capture for
// that type listens to it.
#[test]
fn a_pad_is_filed_under_the_type_its_bindings_keep() {
    let mut hub = FakeGamepadHub::default();
    let pad = FakeGamepad::with_type("Old Pad", PadType::Nintendo);
    hub.plug(&pad);
    let mut bindings = desktop();
    let _ = bindings.gamepad_of_type_mut("Old Pad", PadType::Xbox);
    assert_eq!(
        vec![("Old Pad".to_owned(), "Old Pad".to_owned())],
        controls::pads_of_type(&hub, &bindings, PadType::Xbox)
    );
    assert!(controls::pads_of_type(&hub, &bindings, PadType::Nintendo).is_empty());
    let mut model = ControlsModel::new();
    model.select_tab(PadTab::Type(PadType::Xbox));
    assert_eq!(
        Some(CaptureDevice::Pads(
            PadType::Xbox,
            vec!["Old Pad".to_owned()]
        )),
        model.capture_device(&hub, &bindings)
    );
    model.select_scope(PadScope::Pad("Old Pad".to_owned()));
    model.follow_pads(&hub, &bindings);
    assert_eq!(PadScope::Pad("Old Pad".to_owned()), model.scope);
}

// ------------------------------------------------------------------ capture

#[test]
fn a_capture_takes_the_first_control_pressed_after_it_started() {
    let mut hub = FakeGamepadHub::default();
    let xbox = FakeGamepad::with_type("Xbox Controller", PadType::Xbox);
    let sony = FakeGamepad::with_type("DualSense", PadType::PlayStation);
    hub.plug(&xbox).plug(&sony);
    let keyboard = FakeKeyboard::default();

    // What is held when it starts does not count until it is released.
    xbox.press(pad_map::SOUTH);
    let mut capture = ControlCapture::new(CaptureDevice::PadType(PadType::Xbox));
    assert_eq!(
        CaptureStep::Listening,
        capture.update(0.1, Some(&keyboard), &hub)
    );
    assert_eq!(
        CaptureStep::Listening,
        capture.update(0.1, Some(&keyboard), &hub)
    );
    // Another type's pad is not listened to.
    sony.press(pad_map::NORTH);
    assert_eq!(
        CaptureStep::Listening,
        capture.update(0.1, Some(&keyboard), &hub)
    );
    xbox.press(pad_map::WEST);
    assert_eq!(
        CaptureStep::Captured(button(pad_map::WEST)),
        capture.update(0.1, Some(&keyboard), &hub)
    );

    // Released then pressed again, the control held at the start is captured.
    let mut capture = ControlCapture::new(CaptureDevice::Pad("xbox controller".to_owned()));
    assert_eq!(CaptureStep::Listening, capture.update(0.1, None, &hub));
    xbox.release(pad_map::SOUTH).release(pad_map::WEST);
    assert_eq!(CaptureStep::Listening, capture.update(0.1, None, &hub));
    xbox.press(pad_map::SOUTH);
    assert_eq!(
        CaptureStep::Captured(button(pad_map::SOUTH)),
        capture.update(0.1, None, &hub)
    );
}

#[test]
fn escape_or_five_idle_seconds_give_a_capture_up() {
    let hub = FakeGamepadHub::default();
    let mut keyboard = FakeKeyboard::default();

    let mut capture = ControlCapture::new(CaptureDevice::Keyboard);
    assert_eq!(
        CaptureStep::Listening,
        capture.update(0.1, Some(&keyboard), &hub)
    );
    keyboard.press(Key::Escape.code());
    assert_eq!(
        CaptureStep::Cancelled,
        capture.update(0.1, Some(&keyboard), &hub)
    );

    // Escape cancels a pad's capture too.
    let mut capture = ControlCapture::new(CaptureDevice::PadType(PadType::Xbox));
    keyboard.release_all();
    assert_eq!(
        CaptureStep::Listening,
        capture.update(0.1, Some(&keyboard), &hub)
    );
    keyboard.press(Key::Escape.code());
    assert_eq!(
        CaptureStep::Cancelled,
        capture.update(0.1, Some(&keyboard), &hub)
    );

    // A key is captured by the keyboard's.
    keyboard.release_all();
    let mut capture = ControlCapture::new(CaptureDevice::Keyboard);
    assert_eq!(
        CaptureStep::Listening,
        capture.update(0.1, Some(&keyboard), &hub)
    );
    keyboard.press(Key::Q.code());
    assert_eq!(
        CaptureStep::Captured(PhysicalControl::key(Key::Q.code())),
        capture.update(0.1, Some(&keyboard), &hub)
    );

    // The wait runs out.
    keyboard.release_all();
    let mut capture = ControlCapture::new(CaptureDevice::Keyboard);
    assert_eq!(
        CaptureStep::Listening,
        capture.update(1.0, Some(&keyboard), &hub)
    );
    assert_eq!(
        CaptureStep::Listening,
        capture.update(CAPTURE_SECONDS - 0.5, Some(&keyboard), &hub)
    );
    assert_eq!(
        CaptureStep::Cancelled,
        capture.update(1.0, Some(&keyboard), &hub)
    );
}

#[test]
fn change_binds_the_control_pressed_where_the_tab_says_and_holds_the_devices_meanwhile() {
    let mut bindings = desktop();
    let mut hub = FakeGamepadHub::default();
    let xbox = FakeGamepad::with_type("Xbox Controller", PadType::Xbox);
    hub.plug(&xbox);
    let pads = assigned(&hub, &mut bindings);
    let mut keyboard = FakeKeyboard::default();
    let mut shortcuts = String::new();
    let mut model = ControlsModel::new();
    model.go_to(ControlsSection::Pads);

    // Every Xbox pad: NES B on the button pressed.
    assert!(!model.holds_devices(&inputs(&keyboard, &hub)));
    assert!(model.begin_capture(InputAction::B, &bindings, &hub));
    assert!(matches!(
        model.capture().map(|dialog| &dialog.target),
        Some(CaptureTarget::Nes {
            action: InputAction::B,
            ..
        })
    ));
    assert_eq!(Some(5), model.capture().map(CaptureDialog::seconds_left));
    assert!(model.holds_devices(&inputs(&keyboard, &hub)));
    assert_eq!(
        Some(DialogEvent::Open),
        model.update_capture(
            &mut bindings,
            &mut shortcuts,
            &pads,
            0.1,
            &inputs(&keyboard, &hub)
        )
    );
    xbox.press(pad_map::WEST);
    assert!(matches!(
        model.update_capture(
            &mut bindings,
            &mut shortcuts,
            &pads,
            0.1,
            &inputs(&keyboard, &hub)
        ),
        Some(DialogEvent::Bound(Captured::Pad { control, .. })) if control == button(pad_map::WEST)
    ));
    assert_eq!(
        button(pad_map::WEST),
        bindings.type_set(PadType::Xbox).get_action(InputAction::B)
    );
    assert!(model.capture().is_none());
    // The button that ended the capture keeps the devices until it is released.
    assert!(model.holds_devices(&inputs(&keyboard, &hub)));
    xbox.release(pad_map::WEST);
    assert!(!model.holds_devices(&inputs(&keyboard, &hub)));
    assert_eq!(
        None,
        model.update_capture(
            &mut bindings,
            &mut shortcuts,
            &pads,
            0.1,
            &inputs(&keyboard, &hub)
        )
    );

    // Player two's keyboard set; Escape gives up and changes nothing.
    model.select_tab(PadTab::Keyboard);
    model.keyboard_player = 1;
    let before = bindings.keyboard(1).get_action(InputAction::A);
    assert!(model.begin_capture(InputAction::A, &bindings, &hub));
    model.update_capture(
        &mut bindings,
        &mut shortcuts,
        &pads,
        0.1,
        &inputs(&keyboard, &hub),
    );
    keyboard.press(Key::Escape.code());
    assert_eq!(
        Some(DialogEvent::Cancelled),
        model.update_capture(
            &mut bindings,
            &mut shortcuts,
            &pads,
            0.1,
            &inputs(&keyboard, &hub)
        )
    );
    assert_eq!(before, bindings.keyboard(1).get_action(InputAction::A));
    assert!(
        model.holds_devices(&inputs(&keyboard, &hub)),
        "Escape still held"
    );
    keyboard.release_all();
    assert!(!model.holds_devices(&inputs(&keyboard, &hub)));

    // Leaving the section or closing the window stops a capture.
    model.begin_capture(InputAction::A, &bindings, &hub);
    model.go_to(ControlsSection::Players);
    assert!(model.capture().is_none());
    model.go_to(ControlsSection::Pads);
    model.begin_capture(InputAction::A, &bindings, &hub);
    model.close();
    assert!(!model.holds_devices(&inputs(&keyboard, &hub)));
}

#[test]
fn the_game_sees_nothing_while_the_window_holds_the_devices() {
    let mut harness = harness();
    harness.keyboard.press(
        harness
            .input
            .bindings()
            .keyboard(0)
            .get_action(InputAction::A)
            .code,
    );
    assert!(harness.sample(1.0).player_one.contains(InputAction::A));

    harness.input.hold_for_capture();
    assert!(harness.input.capture_in_progress());
    assert_eq!(InputAction::NONE, harness.sample(1.0).player_one);
    // The frame after the last one that held them is silent too, then the game is back.
    assert_eq!(InputAction::NONE, harness.sample(1.0).player_one);
    assert!(!harness.input.capture_in_progress());
    assert!(harness.sample(1.0).player_one.contains(InputAction::A));
}

// ------------------------------------------------------------------ drawing

#[test]
fn every_section_draws_with_and_without_a_game_in_both_languages() {
    for language in [UiLanguage::English, UiLanguage::French] {
        let _scope = UiLanguageScope::new(language);
        let mut harness = harness();
        let xbox = FakeGamepad::with_type("Xbox Controller", PadType::Xbox);
        harness.pads.plug(&xbox);
        harness.ui.open_controls(false);
        for in_game in [false, true] {
            if in_game {
                harness.launch("g0");
                harness.host.set_game_port(1, Some(PortDevice::Zapper));
            }
            for section in ControlsSection::ALL {
                harness.ui.open_controls_on(section);
                harness.draw_frames(2);
                assert!(harness.ui.state.controls);
                assert_eq!(section, harness.ui.controls.section);
            }
        }
        // A device under test and a capture in progress are drawn too.
        harness.ui.open_controls_on(ControlsSection::Players);
        harness
            .ui
            .controls
            .toggle_test(DeviceKind::Pad, "Xbox Controller");
        xbox.press(pad_map::SOUTH);
        harness.draw_frames(2);
        xbox.release(pad_map::SOUTH);
        harness.ui.open_controls_on(ControlsSection::Pads);
        harness.draw();
        assert!(harness.ui.controls.begin_capture(
            InputAction::A,
            harness.input.bindings(),
            &harness.pads
        ));
        harness.draw_frames(2);
        assert!(harness.input.capture_in_progress());
        xbox.press(pad_map::WEST);
        harness.draw();
        assert_eq!(
            button(pad_map::WEST),
            harness
                .input
                .bindings()
                .type_set(PadType::Xbox)
                .get_action(InputAction::A)
        );
        assert!(harness.ui.controls.capture().is_none());
    }
}

/// Owner request (2026-12-09): a click on a line of the "Visualiser" section goes to where it
/// is set: its section, its tab chosen, its row highlighted a moment, with a way back.
#[test]
fn a_line_of_the_visualisation_goes_to_where_it_is_set() {
    use zax_app::ui::assignment_view::Source;
    let mut harness = harness();
    let xbox = FakeGamepad::with_type("Xbox Controller", PadType::Xbox);
    harness.pads.plug(&xbox);
    harness.ui.open_controls_on(ControlsSection::Assignments);
    harness.draw_frames(2);

    // A NES button of the Xbox set: the pad keys, on the Xbox tab, for every pad.
    harness.ui.controls.reveal(Source::Pad {
        pad_type: PadType::Xbox,
        exception: None,
        action: InputAction::A,
    });
    assert_eq!(ControlsSection::Pads, harness.ui.controls.section);
    assert_eq!(PadTab::Type(PadType::Xbox), harness.ui.controls.tab());
    assert_eq!(PadScope::EveryPad, harness.ui.controls.scope);
    assert!(harness.ui.controls.from_assignments);
    harness.draw_frames(3);
    // The tab bar followed, and the model kept the tab.
    assert!(!harness.ui.controls.reveal_tab_pending());
    assert_eq!(PadTab::Type(PadType::Xbox), harness.ui.controls.tab());

    // A NES button of the keyboard set of player 2.
    harness.ui.controls.reveal(Source::Keyboard {
        player: 1,
        action: InputAction::B,
    });
    assert_eq!(PadTab::Keyboard, harness.ui.controls.tab());
    assert_eq!(1, harness.ui.controls.keyboard_player);
    harness.draw_frames(3);
    assert_eq!(PadTab::Keyboard, harness.ui.controls.tab());

    // A shortcut: the search that would hide it is emptied.
    harness.ui.controls.search = "zzz".to_owned();
    harness.ui.controls.reveal(Source::Shortcut {
        row: "input:FastForward".to_owned(),
        column: None,
    });
    assert_eq!(ControlsSection::Shortcuts, harness.ui.controls.section);
    assert!(harness.ui.controls.search.is_empty());
    harness.draw_frames(2);
    // A shortcut one pad binds on its own: that pad's column is chosen.
    let column = zax_app::ui::controls::shortcuts::Column {
        pad_type: PadType::Xbox,
        identity: Some("xinput-pad-1".to_owned()),
    };
    harness.ui.controls.reveal(Source::Shortcut {
        row: "input:FastForward".to_owned(),
        column: Some(column.clone()),
    });
    assert_eq!(Some(column), harness.ui.controls.shortcut_column);
    harness.draw_frames(2);

    // An accessory: its tab.
    harness
        .ui
        .controls
        .reveal(Source::Accessory(ZapperSlot::Paddle));
    assert_eq!(ControlsSection::Accessories, harness.ui.controls.section);
    assert_eq!(ZapperSlot::Paddle, harness.ui.controls.zapper());
    harness.draw_frames(3);
    assert_eq!(ZapperSlot::Paddle, harness.ui.controls.zapper());
    harness
        .ui
        .controls
        .reveal(Source::Microphone { column: None });
    harness.draw_frames(3);
    assert!(!harness.ui.controls.reveal_tab_pending());

    // The boxes of buttons: their tab, then the box's sub-tab, chosen once.
    harness
        .ui
        .controls
        .reveal(Source::Accessory(ZapperSlot::ButtonBoxes));
    assert!(harness
        .ui
        .controls
        .reveal
        .as_ref()
        .is_some_and(|reveal| reveal.box_pending));
    harness.draw_frames(3);
    assert!(harness
        .ui
        .controls
        .reveal
        .as_ref()
        .is_some_and(|reveal| !reveal.box_pending));

    // The left stick that plays the d-pad: the option of the type, for every pad.
    harness.ui.controls.reveal(Source::LeftStick {
        pad_type: PadType::Xbox,
    });
    assert_eq!(ControlsSection::Pads, harness.ui.controls.section);
    assert_eq!(PadTab::Type(PadType::Xbox), harness.ui.controls.tab());
    assert_eq!(PadScope::EveryPad, harness.ui.controls.scope);
    harness.draw_frames(3);

    // What nothing in the window sets: no click goes anywhere.
    let before = harness.ui.controls.section;
    harness.ui.controls.reveal(Source::File);
    harness
        .ui
        .controls
        .reveal(Source::Fixed("assign.fixed.builtin"));
    assert_eq!(before, harness.ui.controls.section);

    // The highlight fades after a moment.
    harness.draw_frames(200);
    assert!(harness.ui.controls.reveal.is_none());
    assert!(harness.ui.controls.from_assignments, "the way back stays");
}

/// A crash the owner met (2026-12-09): the pointer over a line of the key listed under the
/// "Visualiser" keyboard asked imgui for the window's draw list while the keyboard still held
/// it. The pointer goes over the whole window, a key pinned.
#[test]
fn the_pointer_anywhere_on_the_visualisation_draws_without_a_crash() {
    let mut harness = harness();
    harness.ui.open_controls_on(ControlsSection::Assignments);
    let key = harness
        .input
        .bindings()
        .keyboard(0)
        .get_action(InputAction::A);
    harness.ui.controls.assignments_key = Some(key.code);
    // Room for the whole section, the list under the keyboard included.
    harness.set_display_size([1920.0, 1200.0]);
    harness.draw_frames(2);
    for y in (0..1200).step_by(12) {
        for x in (0..1920).step_by(60) {
            #[allow(clippy::cast_precision_loss)] // small coordinates
            harness.move_pointer([x as f32, y as f32]);
            harness.draw();
        }
    }
}

/// Owner request (2026-12-09): the console's side of the Visualiser draws, the pointer going
/// over it, and a click there comes back to it.
#[test]
fn the_console_side_of_the_visualisation_draws_and_comes_back() {
    use zax_app::ui::assignment_view::Source;
    let mut harness = harness();
    let xbox = FakeGamepad::with_type("Xbox Controller", PadType::Xbox);
    harness.pads.plug(&xbox);
    harness.ui.open_controls_on(ControlsSection::Console);
    harness.set_display_size([1920.0, 1200.0]);
    harness.draw_frames(2);
    for y in (0..1200).step_by(20) {
        for x in (0..1920).step_by(60) {
            #[allow(clippy::cast_precision_loss)] // small coordinates
            harness.move_pointer([x as f32, y as f32]);
            harness.draw();
        }
    }
    assert_eq!(ControlsSection::Console, harness.ui.controls.section);
    harness.ui.controls.reveal(Source::Keyboard {
        player: 0,
        action: InputAction::A,
    });
    assert_eq!(ControlsSection::Pads, harness.ui.controls.section);
    assert_eq!(ControlsSection::Console, harness.ui.controls.back_section);
}

/// Owner request (2026-12-09): one Visualiser with its two sides; it draws in a small window
/// (the pictures shrink, then the controls are listed) and the navigation goes back to the
/// side shown last.
#[test]
fn the_visualiser_draws_small_and_remembers_its_side() {
    let mut harness = harness();
    let xbox = FakeGamepad::with_type("Xbox Controller", PadType::Xbox);
    harness.pads.plug(&xbox);
    for size in [[1920.0, 1200.0], [1000.0, 700.0], [640.0, 440.0]] {
        harness.set_display_size(size);
        for section in [ControlsSection::Assignments, ControlsSection::Console] {
            harness.ui.open_controls_on(section);
            harness.draw_frames(2);
            assert_eq!(section, harness.ui.controls.section);
        }
    }
    harness.ui.controls.go_to(ControlsSection::Console);
    assert_eq!(ControlsSection::Console, harness.ui.controls.visualiser());
    harness.ui.controls.go_to(ControlsSection::Pads);
    assert_eq!(ControlsSection::Console, harness.ui.controls.visualiser());
    harness.ui.controls.go_to(ControlsSection::Assignments);
    assert_eq!(
        ControlsSection::Assignments,
        harness.ui.controls.visualiser()
    );
}
