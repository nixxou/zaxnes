//! Lot CONTROLLER, phase P6: the Controls screen of the console interface (handheld consoles,
//! Android, the console mode of the desktop). The same five sections as the desktop's window,
//! as lists a pad goes through, on the same models: this game, the players, the buttons of the
//! pads with a capture made with the pad itself, the Zappers, the shortcuts.
#![allow(clippy::expect_used, clippy::unwrap_used)] // test code
#![allow(clippy::too_many_lines, clippy::float_cmp)] // one scenario per test, exact values
#![allow(clippy::assert_is_empty, clippy::panic)] // as the other suites; a helper that fails says why

mod common;
mod ui_harness;

use std::path::PathBuf;

use common::{FakeGamepad, SyntheticRom};
use ui_harness::{ImGuiHarness, UiHarness, UiLanguageScope};
use zax_app::emulation::game_ports::{PortDevice, PortSource};
use zax_app::input::hotkey::HotkeyButton;
use zax_app::input::input_action::InputAction;
use zax_app::input::zapper_config::{AimMode, ZapperAction, ZapperSlot};
use zax_app::input::{DesktopInputSource, InputBindings, PlayerSource};
use zax_app::persistence::input_binding_store::NullInputBindingStore;
use zax_app::ui::controls::capture::DialogState;
use zax_app::ui::controls::{ControlsSection, PadScope, PadTab};
use zax_app::ui::handheld::controls::{Entry, Page, Row, RowId, View};
use zax_app::ui::handheld::layout::Metrics;
use zax_app::ui::handheld::pad::{PadButton, PadState};
use zax_app::ui::handheld::{DesktopRequest, HandheldUi, Screen};
use zax_app::ui::strings::UiLanguage;
use zax_app::ui::zax_ui::UiFrame;
use zax_platform::input::standard_gamepad as pad_map;
use zax_platform::input::{GamepadHub as _, PadType, PhysicalControl};

/// A harness whose bindings are those of a device that chose its defaults, with one game in
/// its ROM folder.
fn start() -> (UiHarness, HandheldUi) {
    let mut harness = UiHarness::new(&["Castle Quest"]);
    let mut bindings = InputBindings::new();
    bindings.use_desktop_console_defaults();
    harness.input = DesktopInputSource::new(bindings, Box::new(NullInputBindingStore));
    let folder: PathBuf = harness.root.path().join("roms");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("Castle Quest.nes"), SyntheticRom::counter()).unwrap();
    let handheld = HandheldUi::new(&harness.host, folder, 480.0);
    (harness, handheld)
}

/// Plugs `pad` in and gives it to player one.
fn plug(harness: &mut UiHarness, pad: &FakeGamepad) {
    harness.pads.plug(pad);
    let hub = &harness.pads;
    harness.input.edit(|bindings, pads, _| {
        pads.skip_startup_delay(hub, bindings);
        pads.assign(bindings, 0, hub.devices().first().map(|device| &**device));
    });
}

fn with_frame<R>(harness: &mut UiHarness, act: impl FnOnce(&mut UiFrame<'_>) -> R) -> R {
    let UiHarness {
        host, input, pads, ..
    } = harness;
    act(&mut UiFrame {
        host,
        input,
        hub: pads,
        keyboard: None,
        window_rect: None,
        screen_rect: None,
        real_seconds: 1.0 / 60.0,
        frames_per_second: 60.0,
        profile_line: "",
    })
}

/// One frame of the interface with `buttons` going down.
fn press(harness: &mut UiHarness, handheld: &mut HandheldUi, buttons: &[PadButton]) {
    let mut pad = PadState::new();
    for button in buttons {
        pad.set(*button, true);
    }
    with_frame(harness, |frame| handheld.update(&pad, 1.0 / 60.0, frame));
    harness.host.set_modal_window_open(handheld.is_modal());
    harness.pump();
    harness.settle();
}

fn tap(harness: &mut UiHarness, handheld: &mut HandheldUi, button: PadButton) {
    press(harness, handheld, &[button]);
}

fn view(harness: &mut UiHarness, handheld: &mut HandheldUi) -> View {
    with_frame(harness, |frame| handheld.controls_mut().view(frame))
}

fn rows(harness: &mut UiHarness, handheld: &mut HandheldUi) -> Vec<Row> {
    view(harness, handheld).rows().cloned().collect()
}

fn row(harness: &mut UiHarness, handheld: &mut HandheldUi, id: &RowId) -> Row {
    rows(harness, handheld)
        .into_iter()
        .find(|row| row.id == *id)
        .unwrap_or_else(|| panic!("no row {id:?}"))
}

/// Moves the selection down to the row `id`.
fn select(harness: &mut UiHarness, handheld: &mut HandheldUi, id: &RowId) {
    let count = rows(harness, handheld).len();
    for _ in 0..=count {
        if view(harness, handheld).selected_row().map(|row| &row.id) == Some(id) {
            return;
        }
        tap(harness, handheld, PadButton::Down);
    }
    panic!("the row {id:?} cannot be selected");
}

/// The Controls screen on the list of `section`.
fn open(harness: &mut UiHarness, handheld: &mut HandheldUi, section: ControlsSection) {
    handheld.arrange_for_capture(Screen::Controls);
    handheld.controls_mut().open(section);
    // A frame, so that the list is the one of the section.
    press(harness, handheld, &[]);
}

/// Plays the game of the list and opens the Controls screen on `section`.
fn open_in_game(harness: &mut UiHarness, handheld: &mut HandheldUi, section: ControlsSection) {
    tap(harness, handheld, PadButton::A);
    press(harness, handheld, &[]);
    assert!(harness.host.game_port_plan().is_some(), "a game plays");
    open(harness, handheld, section);
}

#[test]
fn the_controls_row_of_the_options_opens_one_screen_with_the_five_sections() {
    let _language = UiLanguageScope::new(UiLanguage::English);
    let (mut harness, mut handheld) = start();
    open(&mut harness, &mut handheld, ControlsSection::Overview);
    assert_eq!(Page::Sections, handheld.controls().page());
    let ids: Vec<RowId> = rows(&mut harness, &mut handheld)
        .into_iter()
        .map(|row| row.id)
        .collect();
    assert_eq!(
        vec![
            RowId::Section(ControlsSection::Game),
            RowId::Section(ControlsSection::Players),
            RowId::Section(ControlsSection::Pads),
            RowId::Section(ControlsSection::Accessories),
            RowId::Section(ControlsSection::Shortcuts),
        ],
        ids,
        "a handheld has no desktop window to offer"
    );
    // Each section says what it holds and what its settings apply to.
    let shown = view(&mut harness, &mut handheld);
    assert_eq!("Controls", shown.title);
    assert!(shown.note.contains("kept for each game"), "{}", shown.note);

    // A opens the section, B comes back on its row, B again leaves for the options.
    select(
        &mut harness,
        &mut handheld,
        &RowId::Section(ControlsSection::Players),
    );
    tap(&mut harness, &mut handheld, PadButton::A);
    assert_eq!(Page::Players, handheld.controls().page());
    tap(&mut harness, &mut handheld, PadButton::B);
    assert_eq!(Page::Sections, handheld.controls().page());
    assert_eq!(
        Some(RowId::Section(ControlsSection::Players)),
        view(&mut harness, &mut handheld)
            .selected_row()
            .map(|row| row.id.clone())
    );
    tap(&mut harness, &mut handheld, PadButton::B);
    assert_eq!(Screen::Options, handheld.screen());
}

#[test]
fn the_console_mode_of_the_desktop_keeps_the_screen_and_offers_the_window() {
    let (mut harness, mut handheld) = start();
    handheld.use_on_desktop(Metrics::for_height(480.0), None);
    open(&mut harness, &mut handheld, ControlsSection::Overview);
    assert_eq!(Screen::Controls, handheld.screen());
    assert_eq!(None, handheld.take_desktop_request());
    assert_eq!(6, rows(&mut harness, &mut handheld).len());
    select(&mut harness, &mut handheld, &RowId::DesktopWindow);
    tap(&mut harness, &mut handheld, PadButton::A);
    assert_eq!(
        Some(DesktopRequest::Controls),
        handheld.take_desktop_request()
    );
    assert_ne!(Screen::Controls, handheld.screen());
}

#[test]
fn this_game_sets_the_ports_says_why_and_goes_back_to_automatic() {
    let _language = UiLanguageScope::new(UiLanguage::English);
    let (mut harness, mut handheld) = start();
    // Without a game: one line that says so, nothing to change.
    open(&mut harness, &mut handheld, ControlsSection::Game);
    let alone = rows(&mut harness, &mut handheld);
    assert_eq!(1, alone.len());
    assert!(!alone[0].enabled && alone[0].note.contains("No game is running"));
    tap(&mut harness, &mut handheld, PadButton::B);
    tap(&mut harness, &mut handheld, PadButton::B);
    handheld.arrange_for_capture(Screen::Home);

    open_in_game(&mut harness, &mut handheld, ControlsSection::Game);
    let port = row(&mut harness, &mut handheld, &RowId::Port(1));
    assert_eq!("Controller", port.value);
    assert_eq!(Some("AUTO".to_owned()), port.badge);
    assert!(port.note.contains("console default"), "{}", port.note);
    let reset = row(&mut harness, &mut handheld, &RowId::ResetGame);
    assert!(!reset.enabled, "nothing was chosen yet");

    // Right on port 2: the Zapper, which is the player's choice for the game.
    select(&mut harness, &mut handheld, &RowId::Port(1));
    tap(&mut harness, &mut handheld, PadButton::Right);
    let plan = harness.host.game_port_plan().unwrap();
    assert_eq!(PortDevice::Zapper, plan.ports[1].value);
    assert_eq!(PortSource::Player, plan.ports[1].source);
    let port = row(&mut harness, &mut handheld, &RowId::Port(1));
    assert_eq!("Zapper", port.value);
    assert_eq!(None, port.badge);
    // Who drives it opens the section that sets it.
    let driver = row(
        &mut harness,
        &mut handheld,
        &RowId::Driver(1, ControlsSection::Accessories),
    );
    assert!(!driver.value.is_empty());

    // "Why this choice" is a list: the five sources, each with both ports.
    select(&mut harness, &mut handheld, &RowId::Why);
    tap(&mut harness, &mut handheld, PadButton::A);
    assert_eq!(Page::Why, handheld.controls().page());
    let why = view(&mut harness, &mut handheld);
    let groups = why
        .entries
        .iter()
        .filter(|entry| matches!(entry, Entry::Group(_)))
        .count();
    assert_eq!(5, groups);
    assert_eq!(10, why.rows().count());
    let retained: Vec<&Row> = why.rows().filter(|row| row.accent).collect();
    assert_eq!(2, retained.len(), "one retained source for each port");
    assert!(retained
        .iter()
        .any(|row| row.value.starts_with("Zapper") && row.value.contains("retained")));
    tap(&mut harness, &mut handheld, PadButton::B);
    assert_eq!(Page::Game, handheld.controls().page());

    // Back to automatic.
    select(&mut harness, &mut handheld, &RowId::ResetGame);
    tap(&mut harness, &mut handheld, PadButton::A);
    let plan = harness.host.game_port_plan().unwrap();
    assert_eq!(PortDevice::Controller, plan.ports[1].value);
    assert_ne!(PortSource::Player, plan.ports[1].source);
}

#[test]
fn players_are_put_on_a_pad_or_nobody_and_the_priority_follows_the_selection() {
    let (mut harness, mut handheld) = start();
    let pad = FakeGamepad::new("Pad");
    plug(&mut harness, &pad);
    open(&mut harness, &mut handheld, ControlsSection::Players);
    // No keyboard is read here: the row of the keyboard beside player one is not shown.
    assert!(!rows(&mut harness, &mut handheld)
        .iter()
        .any(|row| row.id == RowId::KeyboardPlays));

    // Left on player 2 from Auto: nobody (the last choice of the list).
    select(&mut harness, &mut handheld, &RowId::Player(1));
    tap(&mut harness, &mut handheld, PadButton::Left);
    assert_eq!(
        PlayerSource::Nobody,
        *harness.input.bindings().player_source(1)
    );
    tap(&mut harness, &mut handheld, PadButton::Right);
    assert_eq!(
        PlayerSource::Auto,
        *harness.input.bindings().player_source(1)
    );

    select(&mut harness, &mut handheld, &RowId::PauseOnUnplug);
    assert!(harness.input.bindings().pause_on_unplug());
    tap(&mut harness, &mut handheld, PadButton::A);
    assert!(!harness.input.bindings().pause_on_unplug());

    // Right lowers a type of the priority list, and the selection goes with it.
    let before = harness.input.bindings().auto_priority().to_vec();
    select(&mut harness, &mut handheld, &RowId::Priority(0));
    tap(&mut harness, &mut handheld, PadButton::Right);
    let after = harness.input.bindings().auto_priority().to_vec();
    assert_eq!(before[0], after[1]);
    assert_eq!(before[1], after[0]);
    assert_eq!(
        Some(RowId::Priority(1)),
        view(&mut harness, &mut handheld)
            .selected_row()
            .map(|row| row.id.clone())
    );
    // The default priority is one press away once the list was changed.
    select(&mut harness, &mut handheld, &RowId::PriorityReset);
    tap(&mut harness, &mut handheld, PadButton::A);
    assert_eq!(before, harness.input.bindings().auto_priority().to_vec());

    // What is only read: the line about the pad signatures (made in the desktop window), then
    // the devices found: the pad with its role, no keyboard.
    let devices: Vec<Row> = rows(&mut harness, &mut handheld)
        .into_iter()
        .filter(|row| row.id == RowId::Info)
        .collect();
    assert_eq!(2, devices.len());
    assert!(!devices[0].note.is_empty());
    assert_eq!("Pad", devices[1].label);
}

#[test]
fn a_nes_button_is_captured_with_the_pad_and_that_press_is_not_a_press_of_the_screen() {
    let _language = UiLanguageScope::new(UiLanguage::English);
    let (mut harness, mut handheld) = start();
    let pad = FakeGamepad::new("Pad");
    plug(&mut harness, &pad);
    open(&mut harness, &mut handheld, ControlsSection::Pads);
    // The buttons shown first are those of the type of the pad that plays: the NES pad's eight
    // and A+B (issue #4).
    assert_eq!(
        9,
        rows(&mut harness, &mut handheld)
            .iter()
            .filter(|row| matches!(row.id, RowId::Nes(_)))
            .count()
    );
    assert_eq!(
        PadTab::Type(PadType::Generic),
        handheld.controls().model().tab()
    );
    assert_eq!(PadScope::EveryPad, handheld.controls().model().scope);

    select(&mut harness, &mut handheld, &RowId::Nes(InputAction::START));
    tap(&mut harness, &mut handheld, PadButton::A);
    let shown = view(&mut harness, &mut handheld);
    assert!(shown.message.is_some(), "the capture is up");
    assert_eq!("Press a control", shown.title);
    // What is held when the capture starts is not the control: one frame with nothing held.
    press(&mut harness, &mut handheld, &[]);

    // The pad's button is the control; the same press reaches the screen as B in that frame,
    // and does not leave the list.
    pad.press(pad_map::WEST);
    tap(&mut harness, &mut handheld, PadButton::B);
    assert_eq!(Page::Pads, handheld.controls().page());
    assert!(handheld.controls().model().capture().is_none());
    assert_eq!(
        PhysicalControl::button(pad_map::WEST),
        harness
            .input
            .bindings()
            .type_set(PadType::Generic)
            .get_action(InputAction::START)
    );
    pad.release_all();
    press(&mut harness, &mut handheld, &[]);

    // A control another NES button has: the screen asks, A keeps it here and takes it there.
    let taken = harness
        .input
        .bindings()
        .type_set(PadType::Generic)
        .get_action(InputAction::A);
    select(
        &mut harness,
        &mut handheld,
        &RowId::Nes(InputAction::SELECT),
    );
    tap(&mut harness, &mut handheld, PadButton::A);
    press(&mut harness, &mut handheld, &[]);
    pad.press(taken.code);
    press(&mut harness, &mut handheld, &[]);
    assert!(matches!(
        handheld
            .controls()
            .model()
            .capture()
            .map(zax_app::ui::controls::capture::CaptureDialog::state),
        Some(DialogState::Conflict { .. })
    ));
    let asked = view(&mut harness, &mut handheld);
    let buttons: Vec<&str> = asked.hints.iter().map(|(button, _)| *button).collect();
    assert_eq!(vec!["A", "X", "B"], buttons);
    pad.release_all();
    tap(&mut harness, &mut handheld, PadButton::A);
    let set = harness.input.bindings().type_set(PadType::Generic);
    assert_eq!(taken, set.get_action(InputAction::SELECT));
    assert_eq!(PhysicalControl::NONE, set.get_action(InputAction::A));

    // The defaults of the type are one row away.
    select(&mut harness, &mut handheld, &RowId::ResetTab);
    tap(&mut harness, &mut handheld, PadButton::A);
    assert_eq!(
        taken,
        harness
            .input
            .bindings()
            .type_set(PadType::Generic)
            .get_action(InputAction::A)
    );

    // One pad only: its changes are its exceptions; the face layout then belongs to the type.
    select(&mut harness, &mut handheld, &RowId::Scope);
    tap(&mut harness, &mut handheld, PadButton::Right);
    assert_eq!(
        PadScope::Pad("Pad".to_owned()),
        handheld.controls().model().scope
    );
    assert!(!row(&mut harness, &mut handheld, &RowId::FaceLayout).enabled);
}

#[test]
fn a_capture_is_given_up_with_the_menu_button_or_by_waiting() {
    let (mut harness, mut handheld) = start();
    let pad = FakeGamepad::new("Pad");
    plug(&mut harness, &pad);
    open(&mut harness, &mut handheld, ControlsSection::Pads);
    let before = harness
        .input
        .bindings()
        .type_set(PadType::Generic)
        .get_action(InputAction::B);
    select(&mut harness, &mut handheld, &RowId::Nes(InputAction::B));
    tap(&mut harness, &mut handheld, PadButton::A);
    assert!(handheld.controls().model().capture().is_some());
    // The other buttons of the screen do nothing meanwhile.
    tap(&mut harness, &mut handheld, PadButton::B);
    assert!(handheld.controls().model().capture().is_some());
    tap(&mut harness, &mut handheld, PadButton::Menu);
    assert!(handheld.controls().model().capture().is_none());

    tap(&mut harness, &mut handheld, PadButton::A);
    assert!(handheld.controls().model().capture().is_some());
    let mut idle = PadState::new();
    idle.advance(6.0);
    press(&mut harness, &mut handheld, &[]);
    with_frame(&mut harness, |frame| handheld.update(&idle, 6.0, frame));
    assert!(handheld.controls().model().capture().is_none());
    assert_eq!(
        before,
        harness
            .input
            .bindings()
            .type_set(PadType::Generic)
            .get_action(InputAction::B)
    );
    assert_eq!(Page::Pads, handheld.controls().page());
}

#[test]
fn the_zappers_show_what_their_mode_uses_and_take_a_trigger_from_the_pad() {
    let (mut harness, mut handheld) = start();
    let pad = FakeGamepad::new("Pad");
    plug(&mut harness, &pad);
    open(&mut harness, &mut handheld, ControlsSection::Accessories);
    assert_eq!(
        AimMode::System,
        harness.input.bindings().zapper(ZapperSlot::Main).mode
    );
    let ids = |rows: &[Row]| -> Vec<RowId> { rows.iter().map(|row| row.id.clone()).collect() };
    let pointer = ids(&rows(&mut harness, &mut handheld));
    assert!(!pointer.contains(&RowId::AimPad) && !pointer.contains(&RowId::Zone));

    // Right from the system pointer: the absolute stick, with its pad, axes, dead zone, zone.
    select(&mut harness, &mut handheld, &RowId::Mode);
    tap(&mut harness, &mut handheld, PadButton::Right);
    assert_eq!(
        AimMode::StickAbsolute,
        harness.input.bindings().zapper(ZapperSlot::Main).mode
    );
    let stick = ids(&rows(&mut harness, &mut handheld));
    for id in [
        RowId::AimPad,
        RowId::Axis(0),
        RowId::Invert(0),
        RowId::Axis(1),
        RowId::Invert(1),
        RowId::Detect,
        RowId::DeadZone,
        RowId::Zone,
        RowId::Sight,
        RowId::AimTest,
    ] {
        assert!(stick.contains(&id), "{id:?}");
    }
    assert!(
        !stick.contains(&RowId::Speed),
        "the speed is the relative stick's"
    );

    let dead_zone = harness.input.bindings().zapper(ZapperSlot::Main).dead_zone;
    select(&mut harness, &mut handheld, &RowId::DeadZone);
    tap(&mut harness, &mut handheld, PadButton::Right);
    assert!(harness.input.bindings().zapper(ZapperSlot::Main).dead_zone > dead_zone);
    select(&mut harness, &mut handheld, &RowId::Invert(1));
    tap(&mut harness, &mut handheld, PadButton::A);
    assert!(harness.input.bindings().zapper(ZapperSlot::Main).axes[1].invert);

    // The live stick: the row of the detection shows what the stick reads.
    pad.axis(pad_map::LEFT_STICK_X, 1.0);
    let detect = row(&mut harness, &mut handheld, &RowId::Detect);
    assert!(detect.value.contains("+1.00"), "{}", detect.value);
    assert!(detect.accent);
    pad.release_all();

    // The trigger: captured on the pad, then removed with X.
    let first = RowId::Trigger(ZapperAction::Trigger, 0);
    select(&mut harness, &mut handheld, &first);
    tap(&mut harness, &mut handheld, PadButton::A);
    assert!(handheld.controls().model().capture().is_some());
    press(&mut harness, &mut handheld, &[]);
    pad.press(pad_map::WEST);
    press(&mut harness, &mut handheld, &[]);
    assert!(handheld.controls().model().capture().is_none());
    pad.release_all();
    press(&mut harness, &mut handheld, &[]);
    let config = harness.input.bindings().zapper(ZapperSlot::Main).clone();
    assert!(config.has_chosen_actions(config.mode.family()));
    assert_eq!(1, config.actions().trigger.len());
    select(&mut harness, &mut handheld, &first);
    tap(&mut harness, &mut handheld, PadButton::X);
    let config = harness.input.bindings().zapper(ZapperSlot::Main).clone();
    assert!(config.actions().trigger.is_empty());
    // The defaults of the mode come back with their row.
    select(&mut harness, &mut handheld, &RowId::ResetTriggers);
    tap(&mut harness, &mut handheld, PadButton::A);
    let config = harness.input.bindings().zapper(ZapperSlot::Main).clone();
    assert!(!config.has_chosen_actions(config.mode.family()));

    // The second Zapper has its own settings.
    select(&mut harness, &mut handheld, &RowId::Zapper);
    tap(&mut harness, &mut handheld, PadButton::Right);
    assert_eq!(ZapperSlot::Second, handheld.controls().model().zapper());
    assert!(!ids(&rows(&mut harness, &mut handheld)).contains(&RowId::AimPad));

    // The aim test takes the whole display; the menu button leaves it.
    select(&mut harness, &mut handheld, &RowId::AimTest);
    tap(&mut harness, &mut handheld, PadButton::A);
    assert!(handheld.controls().model().fullscreen());
    tap(&mut harness, &mut handheld, PadButton::B);
    assert!(handheld.controls().model().fullscreen());
    tap(&mut harness, &mut handheld, PadButton::Menu);
    assert!(!handheld.controls().model().fullscreen());
    assert_eq!(Screen::Controls, handheld.screen());
}

#[test]
fn the_shortcuts_show_the_pad_column_and_change_it_with_the_pad() {
    let _language = UiLanguageScope::new(UiLanguage::English);
    let (mut harness, mut handheld) = start();
    let pad = FakeGamepad::new("Pad");
    plug(&mut harness, &pad);
    open(&mut harness, &mut handheld, ControlsSection::Shortcuts);

    select(&mut harness, &mut handheld, &RowId::Hotkey);
    tap(&mut harness, &mut handheld, PadButton::Right);
    assert_eq!(HotkeyButton::View, harness.input.bindings().hotkey_button());
    tap(&mut harness, &mut handheld, PadButton::Left);
    assert_eq!(
        HotkeyButton::Guide,
        harness.input.bindings().hotkey_button()
    );

    // The quick save is Guide + R1 on a device that chose its defaults.
    let all = rows(&mut harness, &mut handheld);
    let save = all
        .iter()
        .find(|row| row.value == "Guide + Right shoulder" || row.value.starts_with("Guide + R"))
        .unwrap_or_else(|| panic!("no Guide combination among {all:?}"))
        .clone();
    let default = harness
        .input
        .bindings()
        .type_set(PadType::Generic)
        .get_action(InputAction::QUICK_SAVE);
    assert!(default.hotkey);
    // The keys are not shown where no keyboard is read.
    assert!(!save.note.contains("Keyboard"), "{}", save.note);

    // X: no pad control; Y: the default again.
    select(&mut harness, &mut handheld, &save.id);
    tap(&mut harness, &mut handheld, PadButton::X);
    let quick_save = |harness: &UiHarness| {
        harness
            .input
            .bindings()
            .type_set(PadType::Generic)
            .get_action(InputAction::QUICK_SAVE)
    };
    assert_eq!(PhysicalControl::NONE, quick_save(&harness));
    tap(&mut harness, &mut handheld, PadButton::Y);
    assert_eq!(default, quick_save(&harness));

    // A: captured with the pad, the Hotkey held with the control for a combination. Guide is
    // the Hotkey: the menu button does not give this capture up.
    tap(&mut harness, &mut handheld, PadButton::A);
    assert!(handheld.controls().model().capture().is_some());
    assert!(view(&mut harness, &mut handheld).hints.is_empty());
    tap(&mut harness, &mut handheld, PadButton::Menu);
    assert!(handheld.controls().model().capture().is_some());
    pad.press(pad_map::GUIDE);
    press(&mut harness, &mut handheld, &[]);
    pad.press(pad_map::NORTH);
    press(&mut harness, &mut handheld, &[]);
    pad.release_all();
    press(&mut harness, &mut handheld, &[]);
    let bound = quick_save(&harness);
    assert_eq!(pad_map::NORTH, bound.code);
    assert!(bound.hotkey);

    // The console's fixed buttons are shown and cannot be changed.
    let fixed: Vec<Row> = rows(&mut harness, &mut handheld)
        .into_iter()
        .filter(|row| row.value.contains("(fixed)"))
        .collect();
    assert!(!fixed.is_empty());
    assert!(fixed.iter().all(|row| !row.enabled));
}

#[test]
fn every_list_of_the_screen_draws_at_the_sizes_of_the_devices_in_both_languages() {
    let (mut harness, mut handheld) = start();
    let pad = FakeGamepad::new("Pad");
    plug(&mut harness, &pad);
    harness.input.edit(|bindings, _, _| {
        bindings.edit_zapper(ZapperSlot::Main, |config| {
            config.mode = AimMode::StickRelative;
        });
    });
    tap(&mut harness, &mut handheld, PadButton::A);
    press(&mut harness, &mut handheld, &[]);
    let mut imgui = ImGuiHarness::new();
    for language in [UiLanguage::English, UiLanguage::French] {
        let _language = UiLanguageScope::new(language);
        for size in [[640.0, 480.0], [720.0, 480.0], [720.0, 720.0]] {
            imgui.context_mut().io_mut().display_size = size;
            for section in ControlsSection::ALL {
                handheld.arrange_for_capture(Screen::Controls);
                handheld.controls_mut().open(section);
                // Each row selected in turn: its note takes its room under the list.
                let count = rows(&mut harness, &mut handheld).len();
                for _ in 0..count {
                    with_frame(&mut harness, |frame| {
                        imgui.frame(|ui| handheld.draw(ui, frame));
                    });
                    tap(&mut harness, &mut handheld, PadButton::Down);
                }
                assert_eq!(Screen::Controls, handheld.screen());
            }
            // "Why this choice", a capture and the aim test.
            handheld.controls_mut().open(ControlsSection::Game);
            select(&mut harness, &mut handheld, &RowId::Why);
            tap(&mut harness, &mut handheld, PadButton::A);
            with_frame(&mut harness, |frame| {
                imgui.frame(|ui| handheld.draw(ui, frame));
            });
            handheld.controls_mut().open(ControlsSection::Pads);
            select(&mut harness, &mut handheld, &RowId::Nes(InputAction::A));
            tap(&mut harness, &mut handheld, PadButton::A);
            assert!(handheld.controls().model().capture().is_some());
            with_frame(&mut harness, |frame| {
                imgui.frame(|ui| handheld.draw(ui, frame));
            });
            tap(&mut harness, &mut handheld, PadButton::Menu);
            handheld.controls_mut().open(ControlsSection::Accessories);
            select(&mut harness, &mut handheld, &RowId::AimTest);
            tap(&mut harness, &mut handheld, PadButton::A);
            with_frame(&mut harness, |frame| {
                imgui.frame(|ui| handheld.draw(ui, frame));
            });
            tap(&mut harness, &mut handheld, PadButton::Menu);
            assert!(!handheld.controls().model().fullscreen());
        }
    }
}

#[test]
fn the_other_accessories_are_set_from_the_console_screen_as_from_the_window() {
    let (mut harness, mut handheld) = start();
    let pad = FakeGamepad::new("Pad");
    plug(&mut harness, &pad);
    open(&mut harness, &mut handheld, ControlsSection::Accessories);
    let ids: Vec<RowId> = rows(&mut harness, &mut handheld)
        .iter()
        .map(|row| row.id.clone())
        .collect();
    for id in [
        RowId::Crosshair,
        RowId::HyperShot,
        RowId::PachinkoPlugged,
        RowId::PachinkoLever,
        RowId::Tablet,
        RowId::MicShake,
        RowId::MicVoice,
        RowId::FourPlayers,
    ] {
        assert!(ids.contains(&id), "{id:?}");
    }

    let tablet = harness.input.bindings().tablet();
    select(&mut harness, &mut handheld, &RowId::Tablet);
    tap(&mut harness, &mut handheld, PadButton::A);
    assert_eq!(!tablet, harness.input.bindings().tablet());

    let wish = harness.input.bindings().four_players();
    select(&mut harness, &mut handheld, &RowId::FourPlayers);
    tap(&mut harness, &mut handheld, PadButton::Right);
    assert_ne!(wish, harness.input.bindings().four_players());

    let shake = harness.input.bindings().microphone().shake;
    select(&mut harness, &mut handheld, &RowId::MicShake);
    tap(&mut harness, &mut handheld, PadButton::A);
    assert_eq!(!shake, harness.input.bindings().microphone().shake);
}