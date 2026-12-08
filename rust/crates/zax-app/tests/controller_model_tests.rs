//! Lot CONTROLLER, phase P1: the bindings per pad type with each pad's exceptions on top, the
//! face layout and the left stick of a type, the players (Auto by type priority, pinned,
//! nobody), the keyboard beside player one's pad, the events of an unplugged pad, and
//! `input.json` schema 2 with its reading of schema 1.
#![allow(clippy::expect_used, clippy::unwrap_used)] // test code
#![allow(clippy::too_many_lines, clippy::assert_is_empty)] // one scenario per test

mod common;

use common::{FakeGamepad, FakeGamepadHub, FakeKeyboard, FakePointer, TemporaryRoot};
use time::OffsetDateTime;
use zax_app::input::binding_target::BindingTarget;
use zax_app::input::gamepad_assignment::GamepadAssignment;
use zax_app::input::input_action::InputAction;
use zax_app::input::pad_model::{same_bindings, DEFAULT_AUTO_PRIORITY};
use zax_app::input::{
    default_bindings, DesktopInputSource, DeviceRefs, FaceLayout, InputBindings, InputSnapshot,
    PadEvent, PlayerSource,
};
use zax_app::persistence::input_binding_store::{
    FileInputBindingStore, InputBindingStore, NullInputBindingStore, SCHEMA_VERSION,
};
use zax_app::user_data_paths::UserDataPaths;
use zax_platform::input::standard_gamepad as pad_map;
use zax_platform::input::{GamepadHub, Key, PadType, PhysicalControl};

fn button(code: i32) -> PhysicalControl {
    PhysicalControl::button(code)
}

/// The bindings of the desktop, as the program has them once it chose its defaults.
fn desktop() -> InputBindings {
    let mut bindings = InputBindings::new();
    bindings.use_desktop_console_defaults();
    bindings
}

fn desktop_source() -> DesktopInputSource {
    DesktopInputSource::new(desktop(), Box::new(NullInputBindingStore))
}

fn sample(
    source: &mut DesktopInputSource,
    keyboard: Option<&FakeKeyboard>,
    hub: &mut FakeGamepadHub,
) -> InputSnapshot {
    let mut pointer = FakePointer::default();
    source.sample(
        1.0,
        DeviceRefs {
            keyboard: keyboard.map(|keyboard| keyboard as &dyn zax_platform::input::KeyboardDevice),
            pointer: Some(&mut pointer),
            hub,
        },
    )
}

fn playing(pads: &GamepadAssignment, hub: &dyn GamepadHub, player: usize) -> Option<String> {
    pads.device(hub, player)
        .map(|device| device.identity().to_owned())
}

fn open_store(paths: &UserDataPaths) -> FileInputBindingStore {
    FileInputBindingStore::new(paths.clone(), OffsetDateTime::now_utc)
}

/// What the program does at start-up: the defaults of the device, the file, the defaults again
/// for what an earlier version saved.
fn load_desktop(paths: &UserDataPaths) -> InputBindings {
    let mut bindings = desktop();
    open_store(paths).load(&mut bindings);
    bindings.use_desktop_console_defaults();
    bindings
}

// ---- Pad types and exceptions ----

/// A new pad plays with the set of its type, and a pad of another type with its own.
#[test]
fn a_new_pad_gets_the_bindings_of_its_type() {
    let mut bindings = desktop();
    bindings.edit_type_set(PadType::PlayStation, |set| {
        set.set_action(InputAction::QUICK_SAVE, button(pad_map::NORTH));
    });

    let sony = bindings
        .gamepad_of_type_mut("DualSense", PadType::PlayStation)
        .clone();
    let xbox = bindings
        .gamepad_of_type_mut("Xbox Pad", PadType::Xbox)
        .clone();

    assert_eq!(
        sony.get_action(InputAction::QUICK_SAVE),
        button(pad_map::NORTH)
    );
    // The other type keeps its default (P4: the quick save on Hotkey + R1).
    assert_eq!(
        xbox.get_action(InputAction::QUICK_SAVE),
        button(pad_map::RIGHT_BUMPER).with_hotkey(true)
    );
    assert_eq!(
        bindings.pad_type_of("dualsense"),
        Some(PadType::PlayStation)
    );
    assert!(!bindings.has_exceptions("DualSense"));
    assert!(!bindings.has_exceptions("Xbox Pad"));
}

/// The defaults of every mapped type are today's defaults of the device (P4: with the Hotkey
/// shortcuts, the quick save and the quick load), and a pad without a mapping has none.
#[test]
fn the_defaults_of_a_type_are_those_of_the_device() {
    let with_hotkey = |set| default_bindings::with_hotkey_shortcuts(set, true);
    let console = with_hotkey(default_bindings::create_desktop_console_gamepad(true));
    let bindings = desktop();
    for pad_type in [PadType::Xbox, PadType::PlayStation, PadType::Generic] {
        assert_eq!(
            bindings.type_set(pad_type).bindings(),
            console.bindings(),
            "{pad_type:?}"
        );
        assert!(bindings.type_changes(pad_type).is_empty());
    }
    assert_eq!(bindings.type_set(PadType::Unmapped).count(), 0);

    let mut handheld = InputBindings::new();
    handheld.use_handheld_defaults();
    let expected = with_hotkey(default_bindings::create_handheld_gamepad(true));
    for pad_type in [PadType::Handheld, PadType::Xbox, PadType::Nintendo] {
        assert_eq!(
            handheld.type_set(pad_type).bindings(),
            expected.bindings(),
            "{pad_type:?}"
        );
    }

    let mut android = InputBindings::new();
    android.use_android_defaults();
    assert_eq!(
        android.type_set(PadType::Handheld).bindings(),
        with_hotkey(default_bindings::create_android_gamepad(true)).bindings()
    );
    // The table of SPEC-08 §4.3 alone has no Hotkey shortcut.
    assert!(!InputBindings::new()
        .type_set(PadType::Xbox)
        .get_action(InputAction::QUICK_SAVE)
        .is_bound());
}

/// A change made on a pad is an exception of that pad alone; a change made on its type reaches
/// every pad of the type, each keeping its exceptions.
#[test]
fn a_pad_keeps_its_exceptions_on_top_of_its_type() {
    let mut bindings = desktop();
    bindings.gamepad_of_type_mut("First", PadType::Xbox);
    bindings.gamepad_of_type_mut("Second", PadType::Xbox);

    // "This pad only": Start moves to L3 and the rollback goes, on the first pad.
    let first = bindings.gamepad_of_type_mut("First", PadType::Xbox);
    first.set_action(InputAction::START, button(pad_map::LEFT_STICK));
    first.set_action(InputAction::ROLL_BACK, PhysicalControl::NONE);
    assert_eq!(
        bindings.exceptions("First"),
        vec![
            (
                BindingTarget::of(InputAction::START),
                button(pad_map::LEFT_STICK)
            ),
            (
                BindingTarget::of(InputAction::ROLL_BACK),
                PhysicalControl::NONE
            ),
        ]
    );
    assert!(!bindings.has_exceptions("Second"));

    // "Every pad of this type": Select and Start change for the type.
    bindings.edit_type_set(PadType::Xbox, |set| {
        set.set_action(InputAction::SELECT, button(pad_map::NORTH));
        set.set_action(InputAction::START, button(pad_map::WEST));
    });
    let first = bindings.find_gamepad("First").unwrap();
    assert_eq!(
        first.get_action(InputAction::SELECT),
        button(pad_map::NORTH)
    );
    assert_eq!(
        first.get_action(InputAction::START),
        button(pad_map::LEFT_STICK)
    );
    assert!(!first.get_action(InputAction::ROLL_BACK).is_bound());
    let second = bindings.find_gamepad("Second").unwrap();
    assert_eq!(second.get_action(InputAction::START), button(pad_map::WEST));
    assert_eq!(
        second.get_action(InputAction::ROLL_BACK),
        button(pad_map::RIGHT_STICK)
    );
    assert_eq!(bindings.exceptions("First").len(), 2);
    // A pad of another type is not concerned.
    assert_eq!(
        bindings
            .type_set(PadType::Generic)
            .get_action(InputAction::START),
        button(pad_map::START)
    );

    // Dropping the exceptions gives the pad its type's set again.
    bindings.clear_exceptions("First");
    assert!(!bindings.has_exceptions("First"));
    assert_eq!(
        bindings.find_gamepad("First").unwrap().bindings(),
        bindings.type_set(PadType::Xbox).bindings()
    );

    // Resetting the type leaves the pads' exceptions alone.
    bindings
        .gamepad_of_type_mut("Second", PadType::Xbox)
        .set_action(InputAction::A, button(pad_map::NORTH));
    bindings.reset_type(PadType::Xbox);
    assert!(bindings.type_changes(PadType::Xbox).is_empty());
    assert_eq!(
        bindings.exceptions("Second"),
        vec![(BindingTarget::of(InputAction::A), button(pad_map::NORTH))]
    );
}

/// By position NES A is the right button and NES B the bottom one; by label they are the
/// buttons the pad calls A and B. SDL already numbers a Nintendo pad's buttons by their labels,
/// where A is the right one.
#[test]
fn the_face_layout_of_a_type_places_a_and_b() {
    let mut bindings = desktop();
    assert_eq!(bindings.face_layout(PadType::Xbox), FaceLayout::ByPosition);
    assert!(!bindings.has_chosen_face_layout(PadType::Xbox));
    let a_and_b = |bindings: &InputBindings, pad_type: PadType| {
        let set = bindings.type_set(pad_type);
        (
            set.get_action(InputAction::A),
            set.get_action(InputAction::B),
        )
    };
    let east_south = (button(pad_map::EAST), button(pad_map::SOUTH));
    let south_east = (button(pad_map::SOUTH), button(pad_map::EAST));
    assert_eq!(a_and_b(&bindings, PadType::Xbox), east_south);
    assert_eq!(a_and_b(&bindings, PadType::Nintendo), south_east);

    bindings.gamepad_of_type_mut("Pad", PadType::Xbox);
    bindings.set_face_layout(PadType::Xbox, FaceLayout::ByLabel);
    assert_eq!(a_and_b(&bindings, PadType::Xbox), south_east);
    assert_eq!(bindings.face_layout(PadType::Xbox), FaceLayout::ByLabel);
    // The layout is the type's default from now on: nothing changed over it, and its pads follow.
    assert!(bindings.type_changes(PadType::Xbox).is_empty());
    assert!(!bindings.has_exceptions("Pad"));
    assert_eq!(
        bindings
            .find_gamepad("Pad")
            .unwrap()
            .get_action(InputAction::A),
        button(pad_map::SOUTH)
    );
    assert_eq!(a_and_b(&bindings, PadType::PlayStation), east_south);

    bindings.set_face_layout(PadType::Xbox, FaceLayout::ByPosition);
    assert_eq!(a_and_b(&bindings, PadType::Xbox), east_south);

    // A pad without a mapping has no face buttons to place.
    bindings.set_face_layout(PadType::Unmapped, FaceLayout::ByLabel);
    assert_eq!(bindings.type_set(PadType::Unmapped).count(), 0);
}

/// The left stick also plays the d-pad, unless the type says no, by the halves the pad binds to
/// nothing; a pad without a mapping has no known left stick.
#[test]
fn the_left_stick_also_plays_the_d_pad() {
    let pad = FakeGamepad::with_type("Xbox Pad", PadType::Xbox);
    let mut hub = FakeGamepadHub::default();
    hub.plug(&pad);
    let mut source = desktop_source();

    pad.axis(pad_map::LEFT_STICK_X, -1.0);
    assert_eq!(
        sample(&mut source, None, &mut hub).player_one,
        InputAction::LEFT
    );
    pad.axis(pad_map::LEFT_STICK_X, 0.0)
        .axis(pad_map::LEFT_STICK_Y, 1.0);
    assert_eq!(
        sample(&mut source, None, &mut hub).player_one,
        InputAction::UP
    );

    // A half bound to something else only does that.
    source.edit(|bindings, _, _| {
        bindings
            .gamepad_of_type_mut("Xbox Pad", PadType::Xbox)
            .set_action(
                InputAction::ZOOM_IN,
                PhysicalControl::axis_positive(pad_map::LEFT_STICK_Y),
            );
    });
    assert_eq!(
        sample(&mut source, None, &mut hub).player_one,
        InputAction::ZOOM_IN
    );
    pad.axis(pad_map::LEFT_STICK_Y, -1.0);
    assert_eq!(
        sample(&mut source, None, &mut hub).player_one,
        InputAction::DOWN
    );

    source.edit(|bindings, _, _| bindings.set_left_stick_dpad(PadType::Xbox, false));
    assert_eq!(
        sample(&mut source, None, &mut hub).player_one,
        InputAction::NONE
    );
    assert!(source.bindings().left_stick_dpad(PadType::Generic));

    // Raw indices: axis 0 of a pad without a mapping is not known to be a left stick.
    let raw = FakeGamepad::with_layout("Raw", false);
    let mut hub = FakeGamepadHub::default();
    hub.plug(&raw);
    let mut source = desktop_source();
    raw.press(3);
    sample(&mut source, None, &mut hub);
    raw.release_all().axis(pad_map::LEFT_STICK_X, 1.0);
    assert_eq!(playing(source.pads(), &hub, 0).as_deref(), Some("Raw"));
    assert_eq!(
        sample(&mut source, None, &mut hub).player_one,
        InputAction::NONE
    );
}

// ---- Players ----

/// Auto: the first connected pad of the highest type takes player one, the next one player
/// two, without anyone pressing anything; a pad without a mapping waits to be used.
#[test]
fn auto_players_take_the_connected_pads_by_type_priority() {
    let generic = FakeGamepad::with_type("Generic Pad", PadType::Generic);
    let raw = FakeGamepad::with_layout("Raw Stick", false);
    let xbox = FakeGamepad::with_type("Xbox Pad", PadType::Xbox);
    let mut hub = FakeGamepadHub::default();
    hub.plug(&raw).plug(&generic).plug(&xbox);
    let mut bindings = desktop();
    assert_eq!(bindings.auto_priority(), &DEFAULT_AUTO_PRIORITY);
    let mut pads = GamepadAssignment::new();

    pads.update(&hub, &mut bindings, 1.0);
    assert_eq!(playing(&pads, &hub, 0).as_deref(), Some("Xbox Pad"));
    assert_eq!(playing(&pads, &hub, 1).as_deref(), Some("Generic Pad"));
    assert_eq!(bindings.last_gamepad(0), Some("Xbox Pad"));
    assert_eq!(bindings.pad_type_of("Xbox Pad"), Some(PadType::Xbox));

    // The player's own order: generic pads first.
    let mut bindings = desktop();
    bindings.set_auto_priority(Some(&[PadType::Generic, PadType::Xbox, PadType::Generic]));
    assert_eq!(bindings.auto_priority(), &[PadType::Generic, PadType::Xbox]);
    let mut pads = GamepadAssignment::new();
    pads.update(&hub, &mut bindings, 1.0);
    assert_eq!(playing(&pads, &hub, 0).as_deref(), Some("Generic Pad"));
    assert_eq!(playing(&pads, &hub, 1).as_deref(), Some("Xbox Pad"));

    // Alone, the pad without a mapping takes a player once it is used, as before.
    let mut hub = FakeGamepadHub::default();
    hub.plug(&raw);
    let mut bindings = desktop();
    let mut pads = GamepadAssignment::new();
    pads.update(&hub, &mut bindings, 1.0);
    assert_eq!(playing(&pads, &hub, 0), None);
    raw.press(2);
    pads.update(&hub, &mut bindings, 0.016);
    assert_eq!(playing(&pads, &hub, 0).as_deref(), Some("Raw Stick"));

    // An empty list gives the pads by activity only (REQ-INP-023), which is what the bindings
    // do before a device's defaults are chosen.
    assert!(InputBindings::new().auto_priority().is_empty());
}

/// Without the take-over, the pads the players had come back to them at start-up, whatever the
/// priority, and a pad that holds a player is not taken from it by a stronger one plugged in
/// later.
#[test]
fn the_remembered_pads_come_before_the_priority() {
    let generic = FakeGamepad::with_type("Generic Pad", PadType::Generic);
    let xbox = FakeGamepad::with_type("Xbox Pad", PadType::Xbox);
    let mut hub = FakeGamepadHub::default();
    hub.plug(&xbox).plug(&generic);
    let mut bindings = desktop();
    bindings.set_priority_takes_over(false);
    bindings.set_last_gamepad(0, Some("Generic Pad"));
    let mut pads = GamepadAssignment::new();

    pads.update(&hub, &mut bindings, 1.0);
    assert_eq!(playing(&pads, &hub, 0).as_deref(), Some("Generic Pad"));
    assert_eq!(playing(&pads, &hub, 1).as_deref(), Some("Xbox Pad"));

    let mut hub = FakeGamepadHub::default();
    hub.plug(&generic);
    let mut bindings = desktop();
    bindings.set_priority_takes_over(false);
    let mut pads = GamepadAssignment::new();
    pads.update(&hub, &mut bindings, 1.0);
    hub.plug(&xbox);
    pads.update(&hub, &mut bindings, 0.016);
    assert_eq!(playing(&pads, &hub, 0).as_deref(), Some("Generic Pad"));
    assert_eq!(playing(&pads, &hub, 1).as_deref(), Some("Xbox Pad"));
}

/// With the take-over (the default), a pad ranked higher takes an Auto player's place: from the
/// remembered pad at start-up, from a pad already playing, the lower pad going to the next
/// player or staying free; a pad a player chose itself, or pinned, is kept.
#[test]
fn a_higher_ranked_pad_takes_the_place_of_a_lower_one() {
    let generic = FakeGamepad::with_type("Generic Pad", PadType::Generic);
    let xbox = FakeGamepad::with_type("Xbox Pad", PadType::Xbox);
    let sony = FakeGamepad::with_type("DualSense", PadType::PlayStation);
    let raw = FakeGamepad::with_layout("Raw Stick", false);
    assert!(desktop().priority_takes_over());
    let rank = |bindings: &InputBindings, pad_type| {
        bindings
            .auto_priority()
            .iter()
            .position(|candidate| *candidate == pad_type)
    };

    // The remembered pad gives way at start-up; it plays player two.
    let mut hub = FakeGamepadHub::default();
    hub.plug(&xbox).plug(&generic);
    let mut bindings = desktop();
    assert!(rank(&bindings, PadType::Xbox) < rank(&bindings, PadType::Generic));
    bindings.set_last_gamepad(0, Some("Generic Pad"));
    let mut pads = GamepadAssignment::new();
    pads.update(&hub, &mut bindings, 1.0);
    assert_eq!(playing(&pads, &hub, 0).as_deref(), Some("Xbox Pad"));
    assert_eq!(playing(&pads, &hub, 1).as_deref(), Some("Generic Pad"));

    // A stronger pad turned on later takes player one; the weaker one moves to player two.
    let mut hub = FakeGamepadHub::default();
    hub.plug(&generic);
    let mut bindings = desktop();
    let mut pads = GamepadAssignment::new();
    pads.update(&hub, &mut bindings, 1.0);
    assert_eq!(playing(&pads, &hub, 0).as_deref(), Some("Generic Pad"));
    hub.plug(&xbox);
    pads.update(&hub, &mut bindings, 0.016);
    assert_eq!(playing(&pads, &hub, 0).as_deref(), Some("Xbox Pad"));
    assert_eq!(playing(&pads, &hub, 1).as_deref(), Some("Generic Pad"));
    let events = pads.take_events();
    assert!(!events
        .iter()
        .any(|event| matches!(event, PadEvent::Unplugged { .. })));

    // Both players full: a third, stronger pad takes the weakest place; the weakest pad is free.
    if rank(&bindings, PadType::PlayStation) < rank(&bindings, PadType::Generic) {
        hub.plug(&sony);
        pads.update(&hub, &mut bindings, 0.016);
        assert_eq!(pads.player_of(&hub, "Generic Pad"), None);
        assert!(pads.player_of(&hub, "DualSense").is_some());
        hub.unplug("DualSense");
        pads.update(&hub, &mut bindings, 0.016);
    }

    // A pad no entry matches gives way to any pad an entry matches.
    let mut hub = FakeGamepadHub::default();
    hub.plug(&raw);
    let mut bindings = desktop();
    bindings.set_player_source(1, PlayerSource::Nobody);
    let mut pads = GamepadAssignment::new();
    pads.update(&hub, &mut bindings, 1.0);
    raw.press(2);
    pads.update(&hub, &mut bindings, 0.016);
    assert_eq!(playing(&pads, &hub, 0).as_deref(), Some("Raw Stick"));
    hub.plug(&generic);
    pads.update(&hub, &mut bindings, 0.016);
    assert_eq!(playing(&pads, &hub, 0).as_deref(), Some("Generic Pad"));

    // A pad the player chose itself stays, the stronger pad goes to the next player.
    let mut hub = FakeGamepadHub::default();
    hub.plug(&generic);
    let mut bindings = desktop();
    let mut pads = GamepadAssignment::new();
    pads.update(&hub, &mut bindings, 1.0);
    pads.assign(&mut bindings, 0, Some(&generic));
    assert_eq!(*bindings.player_source(0), PlayerSource::Auto);
    hub.plug(&xbox);
    pads.update(&hub, &mut bindings, 0.016);
    assert_eq!(playing(&pads, &hub, 0).as_deref(), Some("Generic Pad"));
    assert_eq!(playing(&pads, &hub, 1).as_deref(), Some("Xbox Pad"));

    // A pinned pad is never taken.
    let mut hub = FakeGamepadHub::default();
    hub.plug(&generic).plug(&xbox);
    let mut bindings = desktop();
    bindings.set_player_source(0, PlayerSource::Pad("Generic Pad".to_owned()));
    let mut pads = GamepadAssignment::new();
    pads.update(&hub, &mut bindings, 1.0);
    assert_eq!(playing(&pads, &hub, 0).as_deref(), Some("Generic Pad"));
    assert_eq!(playing(&pads, &hub, 1).as_deref(), Some("Xbox Pad"));
}

/// A pinned player has its pad and no other; a player set to nobody has none; the pins win over
/// the priority and over the pad a player had.
#[test]
fn a_pinned_player_has_its_pad_and_no_other() {
    let generic = FakeGamepad::with_type("Generic Pad", PadType::Generic);
    let xbox = FakeGamepad::with_type("Xbox Pad", PadType::Xbox);
    let sony = FakeGamepad::with_type("DualSense", PadType::PlayStation);
    let mut hub = FakeGamepadHub::default();
    hub.plug(&xbox).plug(&generic);
    let mut bindings = desktop();
    bindings.set_last_gamepad(0, Some("Generic Pad"));
    bindings.set_player_source(1, PlayerSource::Pad("generic pad".to_owned()));
    let mut pads = GamepadAssignment::new();

    pads.update(&hub, &mut bindings, 1.0);
    assert_eq!(playing(&pads, &hub, 0).as_deref(), Some("Xbox Pad"));
    assert_eq!(playing(&pads, &hub, 1).as_deref(), Some("Generic Pad"));

    // Its pad unplugged, the pinned player waits for it: no other pad takes its place.
    hub.unplug("Generic Pad");
    hub.plug(&sony);
    sony.press(pad_map::SOUTH);
    pads.update(&hub, &mut bindings, 0.016);
    assert_eq!(playing(&pads, &hub, 1), None);
    assert_eq!(pads.player_of(&hub, "DualSense"), None);
    hub.plug(&generic);
    pads.update(&hub, &mut bindings, 0.016);
    assert_eq!(playing(&pads, &hub, 1).as_deref(), Some("Generic Pad"));

    // Pinning player one to the pad of player two takes it: player two is back on Auto.
    bindings.set_player_source(0, PlayerSource::Pad("Generic Pad".to_owned()));
    assert_eq!(*bindings.player_source(1), PlayerSource::Auto);
    assert_eq!(bindings.pinned_player("GENERIC PAD"), Some(0));
    pads.update(&hub, &mut bindings, 0.016);
    assert_eq!(playing(&pads, &hub, 0).as_deref(), Some("Generic Pad"));
    assert_eq!(playing(&pads, &hub, 1).as_deref(), Some("Xbox Pad"));

    // Nobody: the player has no pad, and the free pad stays free.
    bindings.set_player_source(1, PlayerSource::Nobody);
    xbox.press(pad_map::SOUTH);
    pads.update(&hub, &mut bindings, 0.016);
    assert_eq!(playing(&pads, &hub, 1), None);
    assert_eq!(pads.player_of(&hub, "Xbox Pad"), None);
}

/// The choice of the former pad list still works: "none" frees the player for good, a pad
/// chosen for a player that was not on Auto pins it.
#[test]
fn choosing_a_pad_by_hand_moves_the_source_when_auto_would_undo_it() {
    let xbox = FakeGamepad::with_type("Xbox Pad", PadType::Xbox);
    let mut hub = FakeGamepadHub::default();
    hub.plug(&xbox);
    let mut bindings = desktop();
    let mut pads = GamepadAssignment::new();
    pads.update(&hub, &mut bindings, 1.0);
    assert_eq!(playing(&pads, &hub, 0).as_deref(), Some("Xbox Pad"));

    pads.assign(&mut bindings, 0, None);
    pads.update(&hub, &mut bindings, 0.016);
    assert_eq!(*bindings.player_source(0), PlayerSource::Nobody);
    assert_eq!(playing(&pads, &hub, 0), None);
    // The pad is free: the other player, on Auto, takes it.
    assert_eq!(playing(&pads, &hub, 1).as_deref(), Some("Xbox Pad"));

    pads.assign(&mut bindings, 0, Some(&xbox));
    pads.update(&hub, &mut bindings, 0.016);
    assert_eq!(
        *bindings.player_source(0),
        PlayerSource::Pad("Xbox Pad".to_owned())
    );
    assert_eq!(playing(&pads, &hub, 0).as_deref(), Some("Xbox Pad"));
    assert_eq!(playing(&pads, &hub, 1), None);
}

/// The program is told when a pad comes under a player and when a player's pad is unplugged.
#[test]
fn an_unplugged_pad_is_reported() {
    let xbox = FakeGamepad::with_type("Xbox Pad", PadType::Xbox);
    let mut hub = FakeGamepadHub::default();
    hub.plug(&xbox);
    let mut source = desktop_source();
    assert!(source.bindings().pause_on_unplug());

    sample(&mut source, None, &mut hub);
    assert_eq!(
        source.take_pad_events(),
        vec![PadEvent::Assigned {
            player: 0,
            identity: "Xbox Pad".to_owned(),
            name: "Xbox Pad".to_owned(),
        }]
    );
    sample(&mut source, None, &mut hub);
    assert!(source.take_pad_events().is_empty());

    hub.unplug("Xbox Pad");
    sample(&mut source, None, &mut hub);
    assert_eq!(
        source.take_pad_events(),
        vec![PadEvent::Unplugged {
            player: 0,
            identity: "Xbox Pad".to_owned(),
        }]
    );
    sample(&mut source, None, &mut hub);
    assert!(source.take_pad_events().is_empty());

    // A pad taken away by a choice is not an unplugged pad.
    hub.plug(&xbox);
    sample(&mut source, None, &mut hub);
    source.take_pad_events();
    source.edit(|bindings, _, _| bindings.set_player_source(0, PlayerSource::Nobody));
    sample(&mut source, None, &mut hub);
    assert!(source
        .take_pad_events()
        .iter()
        .all(|event| !matches!(event, PadEvent::Unplugged { player: 0, .. })));
}

/// The keyboard also plays player one; switched off, its NES buttons are player one's only
/// while no pad plays that player, and its other keys always work.
#[test]
fn the_keyboard_plays_player_one_beside_the_pad_unless_told_not_to() {
    let xbox = FakeGamepad::with_type("Xbox Pad", PadType::Xbox);
    let mut hub = FakeGamepadHub::default();
    hub.plug(&xbox);
    let mut source = desktop_source();
    let mut keyboard = FakeKeyboard::default();
    keyboard.press(Key::X.code());
    keyboard.press(Key::Tab.code());
    xbox.press(pad_map::START);

    assert!(source.bindings().keyboard_plays_player_one());
    assert_eq!(
        sample(&mut source, Some(&keyboard), &mut hub).player_one,
        InputAction::A | InputAction::START | InputAction::FAST_FORWARD
    );

    source.edit(|bindings, _, _| bindings.set_keyboard_plays_player_one(false));
    assert_eq!(
        sample(&mut source, Some(&keyboard), &mut hub).player_one,
        InputAction::START | InputAction::FAST_FORWARD
    );

    hub.unplug("Xbox Pad");
    assert_eq!(
        sample(&mut source, Some(&keyboard), &mut hub).player_one,
        InputAction::A | InputAction::FAST_FORWARD
    );
}

// ---- input.json ----

/// Schema 2: the pad types, each pad's type and exceptions, the players and their options
/// survive a round trip.
#[test]
fn schema_2_survives_a_round_trip() {
    let root = TemporaryRoot::new("zax-controller");
    let paths = UserDataPaths::resolve(Some(root.path()), None, None);

    let mut written = desktop();
    written.set_face_layout(PadType::Xbox, FaceLayout::ByLabel);
    written.set_left_stick_dpad(PadType::PlayStation, false);
    written.edit_type_set(PadType::PlayStation, |set| {
        set.set_action(InputAction::QUICK_LOAD, button(pad_map::LEFT_STICK));
        set.set_action(InputAction::ROLL_BACK, PhysicalControl::NONE);
    });
    written.gamepad_of_type_mut("Plain Xbox", PadType::Xbox);
    let sony = written.gamepad_of_type_mut("DualSense", PadType::PlayStation);
    sony.set_action(InputAction::A, button(pad_map::NORTH));
    sony.set_action(InputAction::START, PhysicalControl::NONE);
    written
        .gamepad_of_type_mut("Raw", PadType::Unmapped)
        .set_action(InputAction::A, button(7));
    written.set_player_source(0, PlayerSource::Pad("DualSense".to_owned()));
    written.set_player_source(1, PlayerSource::Nobody);
    written.set_auto_priority(Some(&[PadType::Nintendo, PadType::Xbox]));
    written.set_keyboard_plays_player_one(false);
    written.set_pause_on_unplug(false);
    written.set_priority_takes_over(false);
    written.set_pad_lights(false);
    written.set_player_light(3, [1, 2, 3]);
    written.set_free_light([4, 5, 6]);
    written.set_last_gamepad(0, Some("DualSense"));
    open_store(&paths).save(&written);

    let text = std::fs::read_to_string(&paths.input_file).unwrap();
    let json: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(json["schemaVersion"], SCHEMA_VERSION);
    assert_eq!(SCHEMA_VERSION, 2);
    // Only what differs is written.
    assert_eq!(json["gamepads"]["Plain Xbox"]["type"], "xbox");
    assert_eq!(
        json["gamepads"]["Plain Xbox"]["exceptions"]
            .as_object()
            .unwrap()
            .len(),
        0
    );
    assert_eq!(
        json["gamepads"]["DualSense"]["exceptions"]
            .as_object()
            .unwrap()
            .len(),
        2
    );
    assert_eq!(json["gamepads"]["DualSense"]["exceptions"]["Start"], "");
    assert_eq!(json["padTypes"]["xbox"]["faceLayout"], "label");
    assert_eq!(
        json["padTypes"]["xbox"]["changes"]
            .as_object()
            .unwrap()
            .len(),
        0
    );
    assert_eq!(
        json["padTypes"]["playstation"]["changes"]
            .as_object()
            .unwrap()
            .len(),
        2
    );
    assert!(json["padTypes"]["generic"].get("faceLayout").is_none());

    let read = load_desktop(&paths);
    assert_eq!(read.face_layout(PadType::Xbox), FaceLayout::ByLabel);
    assert!(read.has_chosen_face_layout(PadType::Xbox));
    assert!(!read.has_chosen_face_layout(PadType::Generic));
    assert!(!read.left_stick_dpad(PadType::PlayStation));
    assert!(read.left_stick_dpad(PadType::Xbox));
    for pad_type in zax_platform::input::pad_type::ALL {
        assert!(
            same_bindings(read.type_set(pad_type), written.type_set(pad_type)),
            "{pad_type:?}"
        );
    }
    for identity in ["Plain Xbox", "DualSense", "Raw"] {
        assert!(
            same_bindings(
                read.find_gamepad(identity).unwrap(),
                written.find_gamepad(identity).unwrap()
            ),
            "{identity}"
        );
        assert_eq!(read.pad_type_of(identity), written.pad_type_of(identity));
        assert_eq!(read.exceptions(identity), written.exceptions(identity));
    }
    assert_eq!(
        *read.player_source(0),
        PlayerSource::Pad("DualSense".to_owned())
    );
    assert_eq!(*read.player_source(1), PlayerSource::Nobody);
    assert_eq!(read.auto_priority(), &[PadType::Nintendo, PadType::Xbox]);
    assert!(!read.keyboard_plays_player_one());
    assert!(!read.pause_on_unplug());
    assert!(!read.priority_takes_over());
    assert!(!read.pad_lights());
    assert_eq!(read.player_light(0), [255, 0, 0]);
    assert_eq!(read.player_light(3), [1, 2, 3]);
    assert_eq!(read.free_light(), [4, 5, 6]);
    assert_eq!(read.last_gamepad(0), Some("DualSense"));

    // A file that says nothing of the players leaves them at their defaults.
    let mut plain = desktop();
    plain.gamepad_of_type_mut("Pad", PadType::Generic);
    open_store(&paths).save(&plain);
    let read = load_desktop(&paths);
    assert_eq!(*read.player_source(0), PlayerSource::Auto);
    assert!(!read.has_chosen_auto_priority());
    assert_eq!(read.auto_priority(), &DEFAULT_AUTO_PRIORITY);
    assert!(read.keyboard_plays_player_one());
    assert!(read.pause_on_unplug());
}

fn former_set(set: &zax_app::input::BindingSet) -> serde_json::Value {
    let mut entries = serde_json::Map::new();
    for (target, control) in set.bindings() {
        entries.insert(target.key(), serde_json::Value::String(control.to_string()));
    }
    serde_json::Value::Object(entries)
}

/// A schema 1 file kept one whole set per pad. Read by this version, such a set becomes
/// exceptions only where it differs from its type: at once for a pad whose name gives its type
/// away, the first time the pad is seen for the others.
#[test]
fn a_schema_1_file_becomes_types_and_exceptions() {
    let root = TemporaryRoot::new("zax-controller");
    let paths = UserDataPaths::resolve(Some(root.path()), None, None);
    let console = default_bindings::create_desktop_console_gamepad(true);
    let mut changed = console.clone();
    changed.set_action(InputAction::A, button(pad_map::NORTH));
    let mut mystery = console.clone();
    mystery.set_action(InputAction::SELECT, button(pad_map::LEFT_STICK));
    mystery.set_action(InputAction::ZOOM_IN, PhysicalControl::NONE);
    let mut raw =
        zax_app::input::BindingSet::new(zax_app::input::binding_target::BindingDeviceKind::Gamepad);
    raw.set_action(InputAction::A, button(9));
    let file = serde_json::json!({
        "schemaVersion": 1,
        "keyboard": { "0": { "A": PhysicalControl::key(Key::K.code()).to_string() }, "1": {} },
        "gamepads": {
            "Xbox Wireless Controller": former_set(&changed),
            "PS4 Controller": former_set(&console),
            // What a version before the console defaults saved for an untouched pad.
            "DualSense Wireless Controller": former_set(&default_bindings::create_gamepad(true)),
            "Mystery Pad": former_set(&mystery),
            "Untouched Pad": former_set(&console),
            "Raw Stick": former_set(&raw),
        },
        "lastGamepad": { "0": "Mystery Pad", "1": null },
    });
    std::fs::create_dir_all(paths.input_file.parent().unwrap()).unwrap();
    std::fs::write(&paths.input_file, format!("{file:#}")).unwrap();

    let mut store = open_store(&paths);
    let mut bindings = desktop();
    store.load(&mut bindings);
    bindings.use_desktop_console_defaults();
    assert!(store.message().is_none());
    assert!(!store.is_read_only_session());
    assert_eq!(bindings.last_gamepad(0), Some("Mystery Pad"));

    // The names say enough for these.
    assert_eq!(
        bindings.pad_type_of("Xbox Wireless Controller"),
        Some(PadType::Xbox)
    );
    assert_eq!(
        bindings.exceptions("Xbox Wireless Controller"),
        vec![(BindingTarget::of(InputAction::A), button(pad_map::NORTH))]
    );
    for untouched in ["PS4 Controller", "DualSense Wireless Controller"] {
        assert_eq!(
            bindings.pad_type_of(untouched),
            Some(PadType::PlayStation),
            "{untouched}"
        );
        assert!(!bindings.has_exceptions(untouched), "{untouched}");
    }

    // The others keep their whole set until the pad says what it is.
    for identity in ["Mystery Pad", "Untouched Pad", "Raw Stick"] {
        assert_eq!(bindings.pad_type_of(identity), None, "{identity}");
    }
    assert!(same_bindings(
        bindings.find_gamepad("Mystery Pad").unwrap(),
        &mystery
    ));
    assert!(same_bindings(
        bindings.find_gamepad("Raw Stick").unwrap(),
        &raw
    ));

    // Written back before the pads are seen, nothing is lost.
    store.save(&bindings);
    let mut bindings = load_desktop(&paths);
    assert_eq!(bindings.pad_type_of("Mystery Pad"), None);
    assert!(same_bindings(
        bindings.find_gamepad("Mystery Pad").unwrap(),
        &mystery
    ));
    assert_eq!(
        bindings.exceptions("Xbox Wireless Controller"),
        vec![(BindingTarget::of(InputAction::A), button(pad_map::NORTH))]
    );

    // The pads are plugged in: a Nintendo pad, a generic one, a raw one.
    bindings.gamepad_of_type_mut("Mystery Pad", PadType::Generic);
    bindings.gamepad_of_type_mut("Untouched Pad", PadType::Nintendo);
    bindings.gamepad_of_type_mut("Raw Stick", PadType::Unmapped);
    assert_eq!(
        bindings.exceptions("Mystery Pad"),
        vec![
            (
                BindingTarget::of(InputAction::SELECT),
                button(pad_map::LEFT_STICK)
            ),
            (
                BindingTarget::of(InputAction::ZOOM_IN),
                PhysicalControl::NONE
            ),
        ]
    );
    // Left at the defaults of every pad, it follows its type, whose A is the right button.
    assert!(!bindings.has_exceptions("Untouched Pad"));
    assert_eq!(
        bindings
            .find_gamepad("Untouched Pad")
            .unwrap()
            .get_action(InputAction::A),
        button(pad_map::SOUTH)
    );
    assert_eq!(
        bindings.exceptions("Raw Stick"),
        vec![(BindingTarget::of(InputAction::A), button(9))]
    );

    store.save(&bindings);
    let text = std::fs::read_to_string(&paths.input_file).unwrap();
    let json: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(json["schemaVersion"], 2);
    assert_eq!(json["gamepads"]["Mystery Pad"]["type"], "generic");
    assert_eq!(
        json["gamepads"]["Mystery Pad"]["exceptions"]
            .as_object()
            .unwrap()
            .len(),
        2
    );
    assert_eq!(
        json["gamepads"]["Untouched Pad"]["exceptions"]
            .as_object()
            .unwrap()
            .len(),
        0
    );
    let read = load_desktop(&paths);
    for identity in bindings.gamepad_identities() {
        assert!(
            same_bindings(
                read.find_gamepad(identity).unwrap(),
                bindings.find_gamepad(identity).unwrap()
            ),
            "{identity}"
        );
    }
}

/// A file of a later schema is read as far as it goes and never written over.
#[test]
fn a_file_of_a_later_schema_is_not_overwritten() {
    let root = TemporaryRoot::new("zax-controller");
    let paths = UserDataPaths::resolve(Some(root.path()), None, None);
    let file = serde_json::json!({ "schemaVersion": 3, "keyboard": {}, "gamepads": {} });
    std::fs::create_dir_all(paths.input_file.parent().unwrap()).unwrap();
    std::fs::write(&paths.input_file, format!("{file:#}")).unwrap();
    let before = std::fs::read(&paths.input_file).unwrap();

    let mut store = open_store(&paths);
    let mut bindings = desktop();
    store.load(&mut bindings);
    assert!(store.is_read_only_session());
    bindings.gamepad_of_type_mut("Pad", PadType::Xbox);
    store.save(&bindings);
    assert_eq!(std::fs::read(&paths.input_file).unwrap(), before);
}

/// With the take-over, an Auto player without a pad takes the pad a later Auto player holds,
/// the one remembered from the last run included. A player whose pad was unplugged during the
/// run keeps its place for it against a pad of the same rank, not against a lower one.
#[test]
fn an_empty_player_takes_the_pad_of_a_later_one() {
    let sony = FakeGamepad::with_type("PS4 Controller", PadType::PlayStation);
    let sense = FakeGamepad::with_type("DualSense", PadType::PlayStation);
    let generic = FakeGamepad::with_type("Generic Pad", PadType::Generic);

    // Player one remembers a pad that is away, player two the pad that is here.
    let mut hub = FakeGamepadHub::default();
    hub.plug(&sony);
    let mut bindings = desktop();
    bindings.set_last_gamepad(0, Some("Xbox 360 Controller"));
    bindings.set_last_gamepad(1, Some("PS4 Controller"));
    let mut pads = GamepadAssignment::new();
    pads.update(&hub, &mut bindings, 1.0);
    assert_eq!(playing(&pads, &hub, 0).as_deref(), Some("PS4 Controller"));
    assert_eq!(playing(&pads, &hub, 1), None);

    // A pad of the same rank does not move up into the place of a pad unplugged during the run.
    hub.plug(&sense);
    pads.update(&hub, &mut bindings, 0.016);
    assert_eq!(playing(&pads, &hub, 1).as_deref(), Some("DualSense"));
    hub.unplug("PS4 Controller");
    pads.update(&hub, &mut bindings, 0.016);
    assert_eq!(playing(&pads, &hub, 0), None);
    assert_eq!(playing(&pads, &hub, 1).as_deref(), Some("DualSense"));
    hub.plug(&sony);
    pads.update(&hub, &mut bindings, 0.016);
    assert_eq!(playing(&pads, &hub, 0).as_deref(), Some("PS4 Controller"));
    assert_eq!(playing(&pads, &hub, 1).as_deref(), Some("DualSense"));

    // A lower one does; the pad back takes its place again.
    hub.unplug("DualSense");
    hub.plug(&generic);
    pads.update(&hub, &mut bindings, 0.016);
    assert_eq!(playing(&pads, &hub, 1).as_deref(), Some("Generic Pad"));
    hub.unplug("PS4 Controller");
    pads.update(&hub, &mut bindings, 0.016);
    assert_eq!(playing(&pads, &hub, 0).as_deref(), Some("Generic Pad"));
    hub.plug(&sony);
    pads.update(&hub, &mut bindings, 0.016);
    assert_eq!(playing(&pads, &hub, 0).as_deref(), Some("PS4 Controller"));
    assert_eq!(playing(&pads, &hub, 1).as_deref(), Some("Generic Pad"));
}

/// The pads with a light take their player's colour, red for player one and blue for player two,
/// the colour of none when they play nobody, follow their player when they move, and are left
/// alone when the lights are off.
#[test]
fn the_pads_are_lit_in_their_player_colour() {
    let sense = FakeGamepad::with_type("DualSense", PadType::PlayStation);
    let shock = FakeGamepad::with_type("PS4 Controller", PadType::PlayStation);
    let xbox = FakeGamepad::with_type("Xbox Pad", PadType::Xbox);
    let mut hub = FakeGamepadHub::default();
    hub.plug(&sense);
    let mut bindings = desktop();
    assert!(bindings.pad_lights());
    let mut pads = GamepadAssignment::new();
    let mut step = |hub: &mut FakeGamepadHub, bindings: &mut InputBindings, seconds| {
        pads.update(&*hub, bindings, seconds);
        pads.apply_lights(hub, bindings);
    };
    step(&mut hub, &mut bindings, 1.0);
    assert_eq!(sense.light(), Some(([255, 0, 0], Some(0))));
    hub.plug(&shock);
    step(&mut hub, &mut bindings, 0.016);
    assert_eq!(shock.light(), Some(([0, 0, 255], Some(1))));

    // A higher ranked pad takes player one: the pad it replaced plays nobody and turns white.
    hub.plug(&xbox);
    step(&mut hub, &mut bindings, 0.016);
    assert_eq!(sense.light(), Some(([255, 255, 255], None)));
    assert_eq!(shock.light(), Some(([0, 0, 255], Some(1))));

    // A new colour shows at once.
    bindings.set_player_light(1, [0, 255, 0]);
    step(&mut hub, &mut bindings, 0.016);
    assert_eq!(shock.light(), Some(([0, 255, 0], Some(1))));

    // Lights off: a pad that changes player keeps its light.
    bindings.set_pad_lights(false);
    hub.unplug("Xbox Pad");
    step(&mut hub, &mut bindings, 0.016);
    assert_eq!(sense.light(), Some(([255, 255, 255], None)));
}

/// With the take-over, a pad a stronger one pushed to player two comes back to player one when
/// the stronger pad is unplugged; that pad, back, takes player one again.
#[test]
fn a_pushed_pad_comes_back_when_the_stronger_one_leaves() {
    let shock = FakeGamepad::with_type("PS4 Controller", PadType::PlayStation);
    let xbox = FakeGamepad::with_type("Xbox Pad", PadType::Xbox);
    let mut hub = FakeGamepadHub::default();
    hub.plug(&shock);
    let mut bindings = desktop();
    let mut pads = GamepadAssignment::new();
    pads.update(&hub, &mut bindings, 1.0);
    assert_eq!(playing(&pads, &hub, 0).as_deref(), Some("PS4 Controller"));
    hub.plug(&xbox);
    pads.update(&hub, &mut bindings, 0.016);
    assert_eq!(playing(&pads, &hub, 0).as_deref(), Some("Xbox Pad"));
    assert_eq!(playing(&pads, &hub, 1).as_deref(), Some("PS4 Controller"));
    hub.unplug("Xbox Pad");
    pads.update(&hub, &mut bindings, 0.016);
    assert_eq!(playing(&pads, &hub, 0).as_deref(), Some("PS4 Controller"));
    assert_eq!(playing(&pads, &hub, 1), None);
    hub.plug(&xbox);
    pads.update(&hub, &mut bindings, 0.016);
    assert_eq!(playing(&pads, &hub, 0).as_deref(), Some("Xbox Pad"));
    assert_eq!(playing(&pads, &hub, 1).as_deref(), Some("PS4 Controller"));
}

// ---- Four players ----

/// Players three and four only have a pad while an adapter for four is plugged: they then take
/// theirs as players one and two do, their buttons come beside the two players', and their pads
/// are free again, without a word, once the adapter is gone.
#[test]
fn players_three_and_four_play_through_an_adapter() {
    let mut source = desktop_source();
    let mut hub = FakeGamepadHub::default();
    let pads: Vec<FakeGamepad> = (1..=4)
        .map(|number| FakeGamepad::new(&format!("Pad {number}")))
        .collect();
    for pad in &pads {
        hub.plug(pad);
    }
    let _ = sample(&mut source, None, &mut hub);
    let _ = sample(&mut source, None, &mut hub);
    assert_eq!(Some("Pad 1".to_owned()), playing(source.pads(), &hub, 0));
    assert_eq!(Some("Pad 2".to_owned()), playing(source.pads(), &hub, 1));
    assert_eq!(None, playing(source.pads(), &hub, 2));
    assert_eq!(None, playing(source.pads(), &hub, 3));
    pads[2].press(pad_map::D_PAD_UP);
    let snapshot = sample(&mut source, None, &mut hub);
    assert_eq!([InputAction::NONE; 2], snapshot.extra_players);
    let _ = source.take_pad_events();

    source.four_players = true;
    pads[3].press(pad_map::D_PAD_LEFT);
    let snapshot = sample(&mut source, None, &mut hub);
    assert_eq!(Some("Pad 3".to_owned()), playing(source.pads(), &hub, 2));
    assert_eq!(Some("Pad 4".to_owned()), playing(source.pads(), &hub, 3));
    assert_eq!([InputAction::UP, InputAction::LEFT], snapshot.extra_players);
    assert_eq!(InputAction::NONE, snapshot.player_one | snapshot.player_two);
    let events = source.take_pad_events();
    assert!(events
        .iter()
        .any(|event| matches!(event, PadEvent::Assigned { player: 2, .. })));

    // A player pinned to a pad keeps its choice for the next adapter.
    source.edit(|bindings, _, _| {
        bindings.set_player_source(3, PlayerSource::Pad("Pad 3".to_owned()));
    });
    let _ = sample(&mut source, None, &mut hub);
    assert_eq!(Some("Pad 3".to_owned()), playing(source.pads(), &hub, 3));
    let _ = source.take_pad_events();

    source.four_players = false;
    let snapshot = sample(&mut source, None, &mut hub);
    assert_eq!(None, playing(source.pads(), &hub, 2));
    assert_eq!(None, playing(source.pads(), &hub, 3));
    assert_eq!([InputAction::NONE; 2], snapshot.extra_players);
    assert!(source.take_pad_events().is_empty());
    assert_eq!(
        PlayerSource::Pad("Pad 3".to_owned()),
        *source.bindings().player_source(3)
    );
}

/// What the player wants of the adapter is kept in the file, and players three and four start
/// without a key.
#[test]
fn the_adapter_choice_goes_through_the_file() {
    use zax_app::emulation::game_ports::FourPlayers;
    let root = TemporaryRoot::new("zax-controller");
    let paths = UserDataPaths::resolve(Some(root.path()), None, None);
    let mut bindings = desktop();
    assert_eq!(FourPlayers::Auto, bindings.four_players());
    assert_eq!(0, bindings.keyboard(2).count());
    assert_eq!(0, bindings.keyboard(3).count());
    bindings.set_four_players(FourPlayers::On);
    bindings.set_player_source(2, PlayerSource::Nobody);
    open_store(&paths).save(&bindings);
    let read = load_desktop(&paths);
    assert_eq!(FourPlayers::On, read.four_players());
    assert_eq!(PlayerSource::Nobody, *read.player_source(2));
    assert_eq!(PlayerSource::Auto, *read.player_source(3));
}
