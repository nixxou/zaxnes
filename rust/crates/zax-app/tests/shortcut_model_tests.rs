//! Lot CONTROLLER, phase P4: the one table of every shortcut (groups, keys, pad controls), the
//! pad's Hotkey button and its combinations, the shortcuts a Zapper of the game in play moves
//! to Hotkey + control, the console menu on Guide (press, release, double press), and what
//! `input.json` keeps of it all.
#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)] // test code
#![allow(clippy::too_many_lines)] // one scenario per test
#![allow(clippy::assert_is_empty, clippy::similar_names)] // the lists checked are named in the assertions

mod common;
mod ui_harness;

use std::path::PathBuf;

use common::{FakeGamepad, FakeGamepadHub, LoopHarness, SyntheticRom, TemporaryRoot};
use time::OffsetDateTime;
use ui_harness::UiHarness;
use zax_app::emulation::commands::{Command, CommandArgs};
use zax_app::emulation::game_ports::PortDevice;
use zax_app::input::default_bindings;
use zax_app::input::hotkey::{
    ConsoleShortcut, GuideMenu, HotkeyButton, HotkeyStatus, MenuRule, DOUBLE_PRESS_SECONDS,
};
use zax_app::input::input_action::InputAction;
use zax_app::input::zapper_aim::{AimFrame, NoRawDevices, ZapperAimer};
use zax_app::input::zapper_config::{AimMode, ZapperSlot};
use zax_app::input::{BindingTarget, DesktopInputSource, DeviceRefs, InputBindings, InputSnapshot};
use zax_app::persistence::input_binding_store::{
    FileInputBindingStore, InputBindingStore, NullInputBindingStore,
};
use zax_app::ui::handheld::pad::{PadButton, PadState};
use zax_app::ui::handheld::{HandheldUi, Screen};
use zax_app::ui::menu_shortcuts::{self, KeyLayout, ShortcutCommand};
use zax_app::ui::shortcut_table::{self, Activation, PadColumn, ShortcutGroup};
use zax_app::ui::zax_ui::UiFrame;
use zax_app::user_data_paths::UserDataPaths;
use zax_platform::input::standard_gamepad as pad_map;
use zax_platform::input::{Key, PadType, PhysicalControl};

const FRAME: f32 = 1.0 / 60.0;
const PAD: &str = "Xbox Pad";

/// Duck Hunt (World): a Zapper on port 2 in the header database.
const DUCK_HUNT: u32 = 0x2459_8791;

// ------------------------------------------------------------------ fixtures

fn button(code: i32) -> PhysicalControl {
    PhysicalControl::button(code)
}

fn combo(code: i32) -> PhysicalControl {
    button(code).with_hotkey(true)
}

/// The bindings of the desktop: its console defaults.
fn desktop() -> InputBindings {
    let mut bindings = InputBindings::new();
    bindings.use_desktop_console_defaults();
    bindings
}

/// The bindings of the desktop whose Zapper is aimed with player one's stick.
fn desktop_with_a_stick_zapper() -> InputBindings {
    let mut bindings = desktop();
    bindings.edit_zapper(ZapperSlot::Main, |zapper| {
        zapper.mode = AimMode::StickAbsolute;
    });
    bindings
}

fn source_of(bindings: InputBindings) -> DesktopInputSource {
    DesktopInputSource::new(bindings, Box::new(NullInputBindingStore))
}

fn one_pad() -> (FakeGamepad, FakeGamepadHub) {
    let pad = FakeGamepad::with_type(PAD, PadType::Xbox);
    let mut hub = FakeGamepadHub::default();
    hub.plug(&pad);
    (pad, hub)
}

/// One sample of the devices, a second after the last (the pads are given once the program
/// has been up for a moment).
fn sample(source: &mut DesktopInputSource, hub: &mut FakeGamepadHub) -> InputSnapshot {
    source.sample(
        1.0,
        DeviceRefs {
            keyboard: None,
            pointer: None,
            hub,
        },
    )
}

/// What player one's pad triggers with the buttons `held` and the triggers `triggers` held.
fn held(
    source: &mut DesktopInputSource,
    pad: &FakeGamepad,
    hub: &mut FakeGamepadHub,
    buttons: &[i32],
    triggers: &[i32],
) -> InputAction {
    pad.release_all();
    for code in buttons {
        pad.press(*code);
    }
    for index in triggers {
        pad.trigger(*index, 1.0);
    }
    sample(source, hub).player_one
}

/// The CRC-32 table of the polynomial `$EDB88320` (`builtin_patches::data_crc`'s).
fn crc_table() -> [u32; 256] {
    let mut table = [0u32; 256];
    for (index, entry) in table.iter_mut().enumerate() {
        let mut value = u32::try_from(index).unwrap();
        for _ in 0..8 {
            value = if value & 1 == 0 {
                value >> 1
            } else {
                (value >> 1) ^ 0xEDB8_8320
            };
        }
        *entry = value;
    }
    table
}

/// Sets the four bytes of `data` at `at` so that the CRC-32 of the whole of `data` is `wanted`
/// (as `game_ports_tests`: no commercial ROM may be in a test).
fn force_crc32(data: &mut [u8], at: usize, wanted: u32) {
    let table = crc_table();
    let index_of = |register: u32| {
        table
            .iter()
            .position(|entry| entry >> 24 == register >> 24)
            .unwrap()
    };
    let mut register = wanted ^ 0xFFFF_FFFF;
    for &byte in data[at + 4..].iter().rev() {
        let index = index_of(register);
        register =
            ((register ^ table[index]) << 8) | u32::from(u8::try_from(index).unwrap() ^ byte);
    }
    let mut indices = [0usize; 4];
    for slot in (0..4).rev() {
        indices[slot] = index_of(register);
        register = (register ^ table[indices[slot]]) << 8;
    }
    let mut state = 0xFFFF_FFFFu32;
    for &byte in &data[..at] {
        state = (state >> 8) ^ table[usize::from(state.to_le_bytes()[0] ^ byte)];
    }
    for slot in 0..4 {
        let byte = u8::try_from(indices[slot]).unwrap() ^ state.to_le_bytes()[0];
        data[at + slot] = byte;
        state = (state >> 8) ^ table[usize::from(state.to_le_bytes()[0] ^ byte)];
    }
}

/// The synthetic counter ROM, its data hashing to `wanted`.
fn rom_of_crc(wanted: u32) -> Vec<u8> {
    let mut image = SyntheticRom::counter();
    force_crc32(&mut image[16..], 0x1000, wanted);
    assert_eq!(wanted, zax_nes::builtin_patches::data_crc(&image));
    image
}

fn launch(harness: &mut LoopHarness, id: &str, image: &[u8], title: &str) {
    let rom = harness.write_rom(image, &format!("{id}.nes"));
    harness
        .catalog()
        .add_with(id, Some(&rom), None, false, Some(title));
    harness.run_with(Command::LaunchGame, CommandArgs::of_text(id));
    assert!(harness.host.session().is_some(), "{id} did not start");
}

// ------------------------------------------------------------------ the table

/// One table holds the three systems, by group: the menu shortcuts with their keys, the
/// actions of the bindings with their key and their pad control, the console's fixed buttons.
#[test]
fn the_table_groups_every_shortcut_with_its_keys_and_its_pad_control() {
    menu_shortcuts::set_layout(KeyLayout::RetroArch);
    menu_shortcuts::set_overrides("");
    let bindings = desktop();
    let table = shortcut_table::table(&bindings, Some(&PadColumn::of_type(PadType::Xbox)));
    assert_eq!(HotkeyButton::Guide, table.hotkey);
    assert!(!table.moved);

    // Every group of the page has rows, and the rows come group after group.
    for group in ShortcutGroup::ALL {
        assert!(table.group(group).count() > 0, "{group:?}");
        assert!(!group.title().is_empty() && !group.title().starts_with("shortcuts."));
    }
    let order: Vec<usize> = table
        .rows
        .iter()
        .map(|row| {
            ShortcutGroup::ALL
                .iter()
                .position(|group| *group == row.group)
                .unwrap()
        })
        .collect();
    assert!(order.windows(2).all(|pair| pair[0] <= pair[1]));
    // Every row has an identity of its own and a name.
    for (index, row) in table.rows.iter().enumerate() {
        assert!(
            !row.name.is_empty() && !row.name.starts_with("shortcuts."),
            "{}",
            row.id
        );
        assert!(
            table.rows[..index].iter().all(|other| other.id != row.id),
            "{}",
            row.id
        );
    }

    // Speed and time: the fast forward, held; RetroArch's L, the fixed Tab, R2 on the pad.
    let fast = table.input_row(InputAction::FAST_FORWARD).unwrap();
    assert_eq!(ShortcutGroup::Speed, fast.group);
    assert_eq!(Activation::Hold, fast.activation);
    assert!(fast.keyboard_editable && fast.pad_editable);
    let keys: Vec<(&str, bool)> = fast
        .keyboard
        .iter()
        .map(|key| (key.text.as_str(), key.fixed))
        .collect();
    assert_eq!(vec![("L", false), ("Tab", true)], keys);
    assert_eq!(
        vec![PhysicalControl::trigger(pad_map::RIGHT_TRIGGER)],
        fast.pad.iter().map(|pad| pad.control).collect::<Vec<_>>()
    );
    assert!(!fast.pad[0].needs_hotkey() && !fast.pad[0].fixed);
    assert_eq!("Right trigger", fast.pad[0].text(table.hotkey));
    let rewind = table.input_row(InputAction::ROLL_BACK).unwrap();
    assert_eq!(
        (ShortcutGroup::Speed, Activation::Press),
        (rewind.group, rewind.activation)
    );
    assert_eq!(button(pad_map::RIGHT_STICK), rewind.pad[0].control);

    // States: the new defaults, quick save on Guide + R1 and quick load on Guide + L1.
    let save = table.input_row(InputAction::QUICK_SAVE).unwrap();
    assert_eq!(ShortcutGroup::States, save.group);
    assert_eq!(combo(pad_map::RIGHT_BUMPER), save.pad[0].control);
    assert!(save.pad[0].needs_hotkey() && !save.pad[0].moved);
    assert_eq!("Guide + Right bumper", save.pad[0].text(table.hotkey));
    assert_eq!("View + Right bumper", save.pad[0].text(HotkeyButton::View));
    let load = table.input_row(InputAction::QUICK_LOAD).unwrap();
    assert_eq!(combo(pad_map::LEFT_BUMPER), load.pad[0].control);
    assert!(save.keyboard.is_empty(), "no default key");
    // The current slot's keys are the menu's.
    let slot = table.row("state.save_current_slot").unwrap();
    assert_eq!(ShortcutGroup::States, slot.group);
    assert_eq!("F2", slot.keyboard[0].text);
    assert_eq!(
        Some((Key::F2, menu_shortcuts::ShortcutModifiers::NONE)),
        slot.keyboard[0].chord
    );
    assert!(slot.keyboard_editable && !slot.pad_editable && slot.pad.is_empty());
    assert!(
        table.row("state.save_slot:3").is_some(),
        "each slot can be bound"
    );

    // 3D camera: zoom on the shoulders and the fixed Page Up, the orbit on the right stick and
    // right Control with the arrows; the console's fixed buttons.
    let zoom = table.input_row(InputAction::ZOOM_IN).unwrap();
    assert_eq!(ShortcutGroup::Camera, zoom.group);
    assert_eq!(button(pad_map::RIGHT_BUMPER), zoom.pad[0].control);
    assert!(zoom
        .keyboard
        .iter()
        .any(|key| key.fixed && key.text == "Page Up"));
    let turn = table.input_row(InputAction::ROT_LEFT).unwrap();
    assert_eq!(
        PhysicalControl::axis_negative(pad_map::RIGHT_STICK_X),
        turn.pad[0].control
    );
    assert!(turn
        .keyboard
        .iter()
        .any(|key| key.fixed && key.text == "Right Ctrl+Left arrow"));
    let view = table.console_row(ConsoleShortcut::DefaultView).unwrap();
    assert_eq!(
        Some(menu_shortcuts::Action {
            command: ShortcutCommand::Host(Command::ResetView),
            number: 0
        }),
        view.menu
    );
    assert_eq!(ShortcutGroup::Camera, view.group);
    assert_eq!(2, view.keyboard.len(), "Home and the keypad's 5");
    // The desktop has the handheld's buttons at their places: X is the top one.
    assert_eq!(button(pad_map::NORTH), view.pad[0].control);
    assert!(view.pad[0].fixed && !view.pad_editable && view.keyboard_editable);
    let flat = table.console_row(ConsoleShortcut::TwoDimensional).unwrap();
    assert_eq!("F11", flat.keyboard[0].text);
    assert_eq!(button(pad_map::WEST), flat.pad[0].control);
    let head_on = table.console_row(ConsoleShortcut::HeadOn).unwrap();
    assert_eq!(
        (Activation::Hold, button(pad_map::WEST)),
        (head_on.activation, head_on.pad[0].control)
    );
    assert!(head_on.keyboard.is_empty() && !head_on.keyboard_editable && !head_on.pad_editable);
    let memory = table.console_row(ConsoleShortcut::CameraMemory).unwrap();
    assert_eq!(ShortcutGroup::Camera, memory.group);
    assert_eq!(
        PhysicalControl::trigger(pad_map::LEFT_TRIGGER),
        memory.pad[0].control
    );

    // Game: the console menu on F1 and Guide; pause on P.
    let console = table.console_row(ConsoleShortcut::Menu).unwrap();
    assert_eq!(ShortcutGroup::Game, console.group);
    assert_eq!("F1", console.keyboard[0].text);
    assert_eq!(button(pad_map::GUIDE), console.pad[0].control);
    assert!(!console.pad[0].needs_hotkey());
    assert_eq!(
        ShortcutGroup::Game,
        table.row("emulation.pause_resume").unwrap().group
    );
    // Window and app, VS cabinet.
    assert_eq!(
        ShortcutGroup::Window,
        table.row("video.toggle_fullscreen").unwrap().group
    );
    assert_eq!(ShortcutGroup::Window, table.row("app.quit").unwrap().group);
    let coin = table.input_row(InputAction::COIN_1).unwrap();
    assert_eq!(ShortcutGroup::VsCabinet, coin.group);
    assert_eq!("Number5", coin.keyboard[0].text);
    assert!(coin.pad.is_empty() && coin.pad_editable);
    assert_eq!(3, table.group(ShortcutGroup::VsCabinet).count());

    // The search box: a name, a key, a pad control.
    let found = |query: &str| -> Vec<&str> {
        table
            .search(query)
            .into_iter()
            .map(|row| row.id.as_str())
            .collect()
    };
    assert_eq!(table.rows.len(), found("").len());
    assert_eq!(vec!["input:QuickSave", "input:QuickLoad"], found("guide +"));
    assert!(found("TAB").contains(&"input:FastForward"));
    assert!(found("quick").len() >= 2);
    assert!(found("no such shortcut").is_empty());

    // A key the player rebound shows in the same table.
    let pause = menu_shortcuts::Action::parse("emulation.pause_resume").unwrap();
    menu_shortcuts::set_overrides(&menu_shortcuts::with_binding(
        "",
        pause,
        &[(Key::F5, menu_shortcuts::ShortcutModifiers::SHIFT)],
    ));
    let table = shortcut_table::table(&bindings, None);
    assert_eq!(
        Some(Key::F5),
        table.row("emulation.pause_resume").unwrap().keyboard[0]
            .chord
            .map(|chord| chord.0)
    );
    // Without a pad column: the keys, and the console's fixed buttons alone.
    assert!(table
        .input_row(InputAction::FAST_FORWARD)
        .unwrap()
        .pad
        .is_empty());
    assert!(
        !table
            .input_row(InputAction::FAST_FORWARD)
            .unwrap()
            .pad_editable
    );
    assert_eq!(
        1,
        table
            .console_row(ConsoleShortcut::CameraMemory)
            .unwrap()
            .pad
            .len()
    );
    menu_shortcuts::set_overrides("");
}

/// The pad column of one pad shows its exceptions; a pad without a mapping has no fixed
/// button; a handheld names its face buttons by their labels.
#[test]
fn the_pad_column_is_that_of_a_type_or_of_one_pad() {
    let mut bindings = desktop();
    bindings
        .gamepad_of_type_mut(PAD, PadType::Xbox)
        .set_action(InputAction::QUICK_SAVE, combo(pad_map::NORTH));
    let of_type = shortcut_table::table(&bindings, Some(&PadColumn::of_type(PadType::Xbox)));
    let of_pad = shortcut_table::table(
        &bindings,
        Some(&PadColumn {
            identity: Some(PAD),
            ..PadColumn::of_type(PadType::Xbox)
        }),
    );
    let save = |table: &shortcut_table::ShortcutTable| {
        table.input_row(InputAction::QUICK_SAVE).unwrap().pad[0].control
    };
    assert_eq!(combo(pad_map::RIGHT_BUMPER), save(&of_type));
    assert_eq!(combo(pad_map::NORTH), save(&of_pad));

    let raw = shortcut_table::table(&bindings, Some(&PadColumn::of_type(PadType::Unmapped)));
    assert!(raw.console_row(ConsoleShortcut::CameraMemory).is_none());
    assert!(raw.console_row(ConsoleShortcut::Menu).is_none());
    assert!(raw
        .input_row(InputAction::FAST_FORWARD)
        .unwrap()
        .pad
        .is_empty());
    assert_eq!(MenuRule::OnPress, raw.menu_rule);

    let mut handheld = InputBindings::new();
    handheld.use_handheld_defaults();
    let table = shortcut_table::table(&handheld, Some(&PadColumn::of_type(PadType::Handheld)));
    assert_eq!(
        button(pad_map::WEST),
        table.console_row(ConsoleShortcut::DefaultView).unwrap().pad[0].control
    );
    assert_eq!(
        combo(pad_map::RIGHT_BUMPER),
        table.input_row(InputAction::QUICK_SAVE).unwrap().pad[0].control
    );
}

// ------------------------------------------------------------------ Hotkey + control

/// Guide + R1 saves and Guide + L1 loads; R1 and L1 alone stay the zoom, and while Guide is
/// held they are the combination's alone.
#[test]
fn a_hotkey_combination_runs_with_the_hotkey_held_only() {
    let mut source = source_of(desktop());
    let (pad, mut hub) = one_pad();
    let r1 = held(&mut source, &pad, &mut hub, &[pad_map::RIGHT_BUMPER], &[]);
    assert!(r1.contains(InputAction::ZOOM_IN) && !r1.contains(InputAction::QUICK_SAVE));
    assert!(!source.hotkey_status().held && source.hotkey_status().combos);
    assert!(!source.hotkey_status().moved);

    let combo_r1 = held(
        &mut source,
        &pad,
        &mut hub,
        &[pad_map::GUIDE, pad_map::RIGHT_BUMPER],
        &[],
    );
    assert!(combo_r1.contains(InputAction::QUICK_SAVE) && !combo_r1.contains(InputAction::ZOOM_IN));
    assert!(source.hotkey_status().held && source.hotkey_status().combined);
    let combo_l1 = held(
        &mut source,
        &pad,
        &mut hub,
        &[pad_map::GUIDE, pad_map::LEFT_BUMPER],
        &[],
    );
    assert!(
        combo_l1.contains(InputAction::QUICK_LOAD) && !combo_l1.contains(InputAction::ZOOM_OUT)
    );

    // Guide alone triggers nothing; a control no combination uses still acts beside it (the
    // d-pad of a player who runs, the fast forward), and is not "the combination".
    let guide = held(&mut source, &pad, &mut hub, &[pad_map::GUIDE], &[]);
    assert_eq!(InputAction::NONE, guide);
    assert!(source.hotkey_status().held && !source.hotkey_status().combined);
    let running = held(
        &mut source,
        &pad,
        &mut hub,
        &[pad_map::GUIDE, pad_map::D_PAD_RIGHT],
        &[pad_map::RIGHT_TRIGGER],
    );
    assert!(running.contains(InputAction::RIGHT) && running.contains(InputAction::FAST_FORWARD));
    assert!(!source.hotkey_status().combined);

    // The real-time reads between two frames follow the same rule.
    pad.release_all();
    pad.press(pad_map::GUIDE).press(pad_map::RIGHT_BUMPER);
    let (one, _) = source.sample_players(None, &mut hub);
    assert!(one.contains(InputAction::QUICK_SAVE) && !one.contains(InputAction::ZOOM_IN));
    pad.release(pad_map::GUIDE);
    let (one, _) = source.sample_players(None, &mut hub);
    assert!(one.contains(InputAction::ZOOM_IN) && !one.contains(InputAction::QUICK_SAVE));
}

/// The Hotkey button is Guide, View, the left stick's click, or none; the console interface's
/// menu button counts as Guide.
#[test]
fn the_hotkey_button_is_chosen_among_four() {
    assert_eq!(
        vec!["guide", "view", "l3", "none"],
        HotkeyButton::ALL.map(HotkeyButton::key).to_vec()
    );
    for choice in HotkeyButton::ALL {
        assert_eq!(Some(choice), HotkeyButton::parse(choice.key()));
    }
    assert_eq!(None, HotkeyButton::parse("r3"));
    assert_eq!(Some(button(pad_map::GUIDE)), HotkeyButton::Guide.control());
    assert_eq!(Some(button(pad_map::BACK)), HotkeyButton::View.control());
    assert_eq!(
        Some(button(pad_map::LEFT_STICK)),
        HotkeyButton::LeftStick.control()
    );
    assert_eq!(None, HotkeyButton::None.control());

    let mut source = source_of(desktop());
    let (pad, mut hub) = one_pad();
    let saves = |source: &mut DesktopInputSource, hub: &mut FakeGamepadHub, hotkey: i32| {
        held(source, &pad, hub, &[hotkey, pad_map::RIGHT_BUMPER], &[])
            .contains(InputAction::QUICK_SAVE)
    };
    assert!(saves(&mut source, &mut hub, pad_map::GUIDE));
    assert!(!saves(&mut source, &mut hub, pad_map::BACK));

    source.edit(|bindings, _, _| bindings.set_hotkey_button(HotkeyButton::View));
    assert!(saves(&mut source, &mut hub, pad_map::BACK));
    assert!(!saves(&mut source, &mut hub, pad_map::GUIDE));
    source.edit(|bindings, _, _| bindings.set_hotkey_button(HotkeyButton::LeftStick));
    assert!(saves(&mut source, &mut hub, pad_map::LEFT_STICK));
    source.edit(|bindings, _, _| bindings.set_hotkey_button(HotkeyButton::None));
    for hotkey in [pad_map::GUIDE, pad_map::BACK, pad_map::LEFT_STICK] {
        assert!(!saves(&mut source, &mut hub, hotkey));
    }
    // R1 alone is still the zoom.
    assert!(
        held(&mut source, &pad, &mut hub, &[pad_map::RIGHT_BUMPER], &[])
            .contains(InputAction::ZOOM_IN)
    );

    // The menu button of the console interface (Guide of any pad, Android's Back) is the
    // Hotkey while that is Guide, and only then.
    source.edit(|bindings, _, _| bindings.set_hotkey_button(HotkeyButton::Guide));
    source.menu_button_held = true;
    assert!(
        held(&mut source, &pad, &mut hub, &[pad_map::RIGHT_BUMPER], &[])
            .contains(InputAction::QUICK_SAVE)
    );
    source.edit(|bindings, _, _| bindings.set_hotkey_button(HotkeyButton::View));
    assert!(
        !held(&mut source, &pad, &mut hub, &[pad_map::RIGHT_BUMPER], &[])
            .contains(InputAction::QUICK_SAVE)
    );
}

/// A shortcut is bound to Hotkey + control like to a control alone: per type, with a pad's
/// exception, and a command of the menu too.
#[test]
fn any_pad_shortcut_can_be_a_hotkey_combination() {
    let mut source = source_of(desktop());
    let (pad, mut hub) = one_pad();
    sample(&mut source, &mut hub);
    source.edit(|bindings, _, _| {
        bindings.edit_type_set(PadType::Xbox, |set| {
            set.set_action(InputAction::SOFT_RESET, combo(pad_map::START));
            set.set(
                BindingTarget::of_command("emulation.pause_resume"),
                combo(pad_map::SOUTH),
            );
        });
    });
    let start = held(&mut source, &pad, &mut hub, &[pad_map::START], &[]);
    assert!(start.contains(InputAction::START) && !start.contains(InputAction::SOFT_RESET));
    // Hotkey + Start: the soft reset, and Start is the combination's alone.
    let reset = held(
        &mut source,
        &pad,
        &mut hub,
        &[pad_map::GUIDE, pad_map::START],
        &[],
    );
    assert!(reset.contains(InputAction::SOFT_RESET) && !reset.contains(InputAction::START));

    held(&mut source, &pad, &mut hub, &[pad_map::SOUTH], &[]);
    assert!(source.triggered_commands().is_empty());
    held(
        &mut source,
        &pad,
        &mut hub,
        &[pad_map::GUIDE, pad_map::SOUTH],
        &[],
    );
    assert_eq!(["emulation.pause_resume"], source.triggered_commands());

    // A key is never a Hotkey combination.
    let mut bindings = desktop();
    let key = PhysicalControl::key(Key::F5.code());
    assert_eq!(key, key.with_hotkey(true));
    assert!(bindings
        .keyboard_mut(0)
        .set_action(InputAction::QUICK_SAVE, key));
}

// ------------------------------------------------------------------ the move rule

/// Duck Hunt with its Zapper aimed by player one's stick: R2 is the Zapper's trigger and L2
/// its shot off the screen, so the fast forward and the camera memory are Guide + R2 and
/// Guide + L2 in that game; a game without a Zapper has them on R2 and L2 alone.
#[test]
fn a_zapper_moves_the_shortcuts_of_its_controls_to_the_hotkey_in_its_game_only() {
    let mut harness = LoopHarness::create();
    let mut source = source_of(desktop_with_a_stick_zapper());
    let (pad, mut hub) = one_pad();
    let r2 = &[pad_map::RIGHT_TRIGGER][..];
    let l2 = &[pad_map::LEFT_TRIGGER][..];

    // A game without a Zapper.
    launch(
        &mut harness,
        "plain",
        &SyntheticRom::counter(),
        "Plain Game",
    );
    assert_eq!([false, false], harness.host.zapper_ports());
    source.zapper_ports = harness.host.zapper_ports();
    assert!(held(&mut source, &pad, &mut hub, &[], r2).contains(InputAction::FAST_FORWARD));
    assert!(!source.hotkey_status().moved);
    held(&mut source, &pad, &mut hub, &[], l2);
    assert!(source.console_button(ConsoleShortcut::CameraMemory, true));
    assert!(!source.console_button_moved(ConsoleShortcut::CameraMemory));

    // Duck Hunt: the database plugs its Zapper on port 2.
    launch(&mut harness, "duck", &rom_of_crc(DUCK_HUNT), "Duck Hunt");
    assert_eq!([false, true], harness.host.zapper_ports());
    source.zapper_ports = harness.host.zapper_ports();
    let alone = held(&mut source, &pad, &mut hub, &[], r2);
    assert!(
        !alone.contains(InputAction::FAST_FORWARD),
        "R2 alone is the Zapper's"
    );
    assert!(source.hotkey_status().moved);
    let with_guide = held(&mut source, &pad, &mut hub, &[pad_map::GUIDE], r2);
    assert!(with_guide.contains(InputAction::FAST_FORWARD));
    assert!(source.hotkey_status().combined);
    // The camera memory, a fixed button of the console: L2 alone no longer, Guide + L2.
    held(&mut source, &pad, &mut hub, &[], l2);
    assert!(source.console_button_moved(ConsoleShortcut::CameraMemory));
    assert!(!source.console_button(ConsoleShortcut::CameraMemory, true));
    held(&mut source, &pad, &mut hub, &[pad_map::GUIDE], l2);
    assert!(source.console_button(ConsoleShortcut::CameraMemory, true));
    assert!(source.hotkey_status().combined);
    // What the Zapper does not take stays as it was: the zoom, the default view, the rewind.
    assert!(
        held(&mut source, &pad, &mut hub, &[pad_map::RIGHT_BUMPER], &[])
            .contains(InputAction::ZOOM_IN)
    );
    assert!(
        held(&mut source, &pad, &mut hub, &[pad_map::RIGHT_STICK], &[])
            .contains(InputAction::ROLL_BACK)
    );
    assert!(source.console_button(ConsoleShortcut::DefaultView, true));
    assert!(!source.console_button_moved(ConsoleShortcut::DefaultView));

    // The Zapper has its controls alone: with Guide held they pull no trigger.
    let bindings = source.bindings().clone();
    let config = bindings.zapper(ZapperSlot::Main);
    let mut aimer = ZapperAimer::default();
    let mut aim = |pad_buttons: &[i32]| {
        pad.release_all();
        for code in pad_buttons {
            pad.press(*code);
        }
        pad.trigger(pad_map::RIGHT_TRIGGER, 1.0);
        let frame = AimFrame {
            size: [1280.0, 720.0],
            window: None,
            hub: &hub,
            player_pads: [Some(PAD), None],
            keyboard: None,
            pointer: [0.0, 0.0],
            mouse_buttons: 0,
            cut: [0; 4],
            seconds: FRAME,
            hotkey: bindings.hotkey_button().control(),
            hotkey_held: false,
        };
        aimer
            .sample_with(1, config, None, &frame, &mut NoRawDevices)
            .trigger
    };
    assert!(aim(&[]));
    assert!(!aim(&[pad_map::GUIDE]));

    // The table says the same, and that the menu waits for a double press.
    let column = PadColumn {
        pad_type: PadType::Xbox,
        identity: Some(PAD),
        player: Some(0),
        zapper_ports: harness.host.zapper_ports(),
        microphone: false,
        pachinko: false,
        paddle: false,
        device_standard: None,
    };
    let table = shortcut_table::table(source.bindings(), Some(&column));
    assert!(table.moved);
    assert_eq!(MenuRule::DoublePress, table.menu_rule);
    let fast = table.input_row(InputAction::FAST_FORWARD).unwrap();
    assert!(fast.moved() && fast.pad[0].needs_hotkey());
    assert!(
        !fast.pad[0].control.hotkey,
        "the binding itself is not changed"
    );
    assert_eq!("Guide + Right trigger", fast.pad[0].text(table.hotkey));
    let memory = table.console_row(ConsoleShortcut::CameraMemory).unwrap();
    assert!(memory.moved());
    assert_eq!("Guide + Left trigger", memory.pad[0].text(table.hotkey));
    let moved: Vec<&str> = table
        .rows
        .iter()
        .filter(|row| row.moved())
        .map(|row| row.id.as_str())
        .collect();
    assert_eq!(vec!["input:FastForward", "console.camera_memory"], moved);
    // Player two's pad does not aim that Zapper: nothing of it moves.
    let second = shortcut_table::table(
        source.bindings(),
        Some(&PadColumn {
            player: Some(1),
            ..column
        }),
    );
    assert!(!second.moved);
    assert_eq!(MenuRule::OnRelease, second.menu_rule);

    // Back to the game without a Zapper: R2 is the fast forward again. Nothing was written.
    launch(
        &mut harness,
        "plain",
        &SyntheticRom::counter(),
        "Plain Game",
    );
    source.zapper_ports = harness.host.zapper_ports();
    assert!(held(&mut source, &pad, &mut hub, &[], r2).contains(InputAction::FAST_FORWARD));
    assert!(!source.hotkey_status().moved);
    assert_eq!(
        PhysicalControl::trigger(pad_map::RIGHT_TRIGGER),
        source
            .bindings()
            .find_gamepad(PAD)
            .unwrap()
            .get_action(InputAction::FAST_FORWARD)
    );
}

/// Only what the Zapper really takes moves: a Zapper aimed with the mouse takes nothing of
/// the pad; a stick that aims takes its axes (the camera's orbit on that stick moves).
#[test]
fn only_the_controls_the_zapper_takes_move() {
    let plugged = [false, true];
    let pointer = desktop();
    assert!(pointer
        .zapper_pad_controls(PAD, Some(0), plugged)
        .is_empty());

    let stick = desktop_with_a_stick_zapper();
    let taken = stick.zapper_pad_controls(PAD, Some(0), plugged);
    assert!(taken.contains(&PhysicalControl::trigger(pad_map::RIGHT_TRIGGER)));
    assert!(taken.contains(&PhysicalControl::trigger(pad_map::LEFT_TRIGGER)));
    assert!(taken.contains(&PhysicalControl::axis_negative(pad_map::LEFT_STICK_X)));
    assert!(stick.zapper_pad_controls(PAD, Some(1), plugged).is_empty());
    assert!(stick
        .zapper_pad_controls(PAD, Some(0), [false, false])
        .is_empty());

    // The Zapper aimed with the right stick: the orbit of the camera is Hotkey + right stick.
    let mut right = stick.clone();
    right.edit_zapper(ZapperSlot::Main, |zapper| {
        zapper.axes[0].index = pad_map::RIGHT_STICK_X;
        zapper.axes[1].index = pad_map::RIGHT_STICK_Y;
    });
    let mut source = source_of(right);
    source.zapper_ports = plugged;
    let (pad, mut hub) = one_pad();
    pad.axis(pad_map::RIGHT_STICK_X, 1.0);
    assert!(!sample(&mut source, &mut hub)
        .player_one
        .contains(InputAction::ROT_RIGHT));
    pad.press(pad_map::GUIDE);
    assert!(sample(&mut source, &mut hub)
        .player_one
        .contains(InputAction::ROT_RIGHT));
    // The eight NES buttons are not shortcuts: they never move.
    source.edit(|bindings, _, _| {
        bindings.edit_type_set(PadType::Xbox, |set| {
            set.set_action(
                InputAction::A,
                PhysicalControl::trigger(pad_map::RIGHT_TRIGGER),
            );
        });
    });
    pad.release_all();
    pad.trigger(pad_map::RIGHT_TRIGGER, 1.0);
    assert!(sample(&mut source, &mut hub)
        .player_one
        .contains(InputAction::A));
}

// ------------------------------------------------------------------ Guide and the menu

/// Feeds `frames` (Guide held, a combination's control pressed) and gives the frames the menu
/// opened on.
fn opens(menu: &mut GuideMenu, rule: MenuRule, frames: &[(bool, bool)]) -> Vec<usize> {
    frames
        .iter()
        .enumerate()
        .filter(|(_, (guide, combined))| menu.update(*guide, *combined, FRAME, rule))
        .map(|(index, _)| index)
        .collect()
}

/// `count` frames of the same state.
fn frames(guide: bool, combined: bool, count: usize) -> Vec<(bool, bool)> {
    vec![(guide, combined); count]
}

/// While a shortcut is moved, a single press of Guide never opens the menu; a second press
/// within the window does; a press another control joined is the combination.
#[test]
fn the_double_press_of_guide_has_a_window() {
    let rule = MenuRule::DoublePress;
    assert!((DOUBLE_PRESS_SECONDS - 2.0).abs() < f32::EPSILON);
    let within = 60; // 1 s at 60 frames a second
    let too_late = 150; // 2.5 s

    // One press, however long: nothing.
    let mut menu = GuideMenu::new();
    let single = [frames(true, false, 90), frames(false, false, 60)].concat();
    assert!(opens(&mut menu, rule, &single).is_empty());

    // Two presses close together: the menu opens on the second press, once.
    let mut menu = GuideMenu::new();
    let double = [
        frames(true, false, 5),
        frames(false, false, within),
        frames(true, false, 10),
        frames(false, false, 30),
    ]
    .concat();
    assert_eq!(vec![5 + within], opens(&mut menu, rule, &double));

    // The second press too late: nothing, and it counts as a first press of a new pair.
    let mut menu = GuideMenu::new();
    let late = [
        frames(true, false, 5),
        frames(false, false, too_late),
        frames(true, false, 5),
    ]
    .concat();
    assert!(opens(&mut menu, rule, &late).is_empty());
    let again = [frames(false, false, within), frames(true, false, 3)].concat();
    assert_eq!(vec![within], opens(&mut menu, rule, &again));

    // Guide + control (the moved shortcut), then Guide again at once: no menu.
    let mut menu = GuideMenu::new();
    let combination = [
        frames(true, false, 3),
        frames(true, true, 20),
        frames(false, false, within),
        frames(true, false, 5),
        frames(false, false, 5),
    ]
    .concat();
    assert!(opens(&mut menu, rule, &combination).is_empty());
    // A control pressed between the two presses breaks the pair too.
    let mut menu = GuideMenu::new();
    let broken = [
        frames(true, false, 3),
        frames(false, false, 3),
        frames(false, true, 3),
        frames(true, false, 3),
    ]
    .concat();
    assert!(opens(&mut menu, rule, &broken).is_empty());

    // The rule in force: Guide not the Hotkey, no combination, combinations, a move.
    let status = |combos, moved| HotkeyStatus {
        held: false,
        combined: false,
        combos,
        moved,
    };
    assert_eq!(MenuRule::OnPress, MenuRule::of(false, status(true, true)));
    assert_eq!(MenuRule::OnPress, MenuRule::of(true, status(false, false)));
    assert_eq!(MenuRule::OnRelease, MenuRule::of(true, status(true, false)));
    assert_eq!(
        MenuRule::DoublePress,
        MenuRule::of(true, status(true, true))
    );
}

/// A console harness with one game in its folder.
fn console() -> (UiHarness, HandheldUi) {
    let harness = UiHarness::new(&[]);
    let folder: PathBuf = harness.root.path().join("roms");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("Game.nes"), SyntheticRom::counter()).unwrap();
    let handheld = HandheldUi::new(&harness.host, folder, 480.0);
    (harness, handheld)
}

/// One frame as the application runs it: the input layer sampled with the devices, then the
/// console interface with its own pad.
fn step(
    harness: &mut UiHarness,
    handheld: &mut HandheldUi,
    pad: &mut PadState,
    seconds: f32,
) -> InputSnapshot {
    harness.input.zapper_ports = harness.host.zapper_ports();
    harness.input.menu_button_held = pad.is_held(PadButton::Menu);
    let snapshot = harness.sample(seconds);
    pad.advance(seconds);
    let UiHarness {
        host, input, pads, ..
    } = harness;
    handheld.update(
        pad,
        seconds,
        &mut UiFrame {
            host,
            input,
            hub: pads,
            keyboard: None,
            window_rect: None,
            screen_rect: None,
            real_seconds: seconds,
            frames_per_second: 60.0,
            profile_line: "",
        },
    );
    pad.end_frame();
    harness.host.set_modal_window_open(handheld.is_modal());
    harness.pump();
    harness.settle();
    snapshot
}

/// Guide goes down or up, on the console's pad and on the player's.
fn guide(pad: &mut PadState, device: &FakeGamepad, down: bool) {
    pad.set(PadButton::Menu, down);
    if down {
        device.press(pad_map::GUIDE);
    } else {
        device.release(pad_map::GUIDE);
    }
}

fn wait(harness: &mut UiHarness, handheld: &mut HandheldUi, pad: &mut PadState, seconds: f32) {
    let mut left = seconds;
    while left > 0.0 {
        step(harness, handheld, pad, FRAME);
        left -= FRAME;
    }
}

/// In the console interface, with a pad that has Hotkey combinations: Guide alone opens the
/// menu when it is let go, Guide + R1 saves and opens nothing; in a game whose Zapper moved a
/// shortcut, a single press opens nothing and a double press opens the menu.
#[test]
fn guide_opens_the_console_menu_alone_and_never_with_a_combination() {
    let (mut harness, mut handheld) = console();
    harness
        .input
        .edit(|bindings, _, _| bindings.use_desktop_console_defaults());
    let device = FakeGamepad::with_type(PAD, PadType::Xbox);
    let mut pad = PadState::new();

    // No pad yet: the menu button opens the menu on its press, as it always did.
    pad.set(PadButton::A, true);
    step(&mut harness, &mut handheld, &mut pad, FRAME);
    pad.set(PadButton::A, false);
    step(&mut harness, &mut handheld, &mut pad, FRAME);
    assert_eq!(Screen::InGame, handheld.screen());
    pad.set(PadButton::Menu, true);
    step(&mut harness, &mut handheld, &mut pad, FRAME);
    assert_eq!(Screen::Overlay, handheld.screen(), "on the press");
    pad.set(PadButton::Menu, false);
    step(&mut harness, &mut handheld, &mut pad, FRAME);
    pad.set(PadButton::B, true);
    step(&mut harness, &mut handheld, &mut pad, FRAME);
    pad.set(PadButton::B, false);
    step(&mut harness, &mut handheld, &mut pad, FRAME);
    assert_eq!(Screen::InGame, handheld.screen());

    // The pad plays player one: it has combinations (Guide + R1, Guide + L1).
    harness.pads.plug(&device);
    harness.sample(1.0);
    step(&mut harness, &mut handheld, &mut pad, FRAME);
    assert_eq!(Some(PAD), harness.input.assigned_pad(0));
    assert!(harness.input.hotkey_status().combos);

    // Guide alone: nothing while it is held, the menu when it is let go.
    guide(&mut pad, &device, true);
    wait(&mut harness, &mut handheld, &mut pad, 0.2);
    assert_eq!(Screen::InGame, handheld.screen(), "not on the press");
    guide(&mut pad, &device, false);
    step(&mut harness, &mut handheld, &mut pad, FRAME);
    assert_eq!(Screen::Overlay, handheld.screen(), "on the release");
    // Guide closes the menu; let go, it does not open it again.
    guide(&mut pad, &device, true);
    step(&mut harness, &mut handheld, &mut pad, FRAME);
    assert_eq!(Screen::InGame, handheld.screen());
    wait(&mut harness, &mut handheld, &mut pad, 0.1);
    guide(&mut pad, &device, false);
    wait(&mut harness, &mut handheld, &mut pad, 0.1);
    assert_eq!(Screen::InGame, handheld.screen());

    // Guide + R1: the quick save, and no menu.
    guide(&mut pad, &device, true);
    step(&mut harness, &mut handheld, &mut pad, FRAME);
    device.press(pad_map::RIGHT_BUMPER);
    pad.set(PadButton::R1, true);
    let snapshot = step(&mut harness, &mut handheld, &mut pad, FRAME);
    assert!(snapshot.player_one.contains(InputAction::QUICK_SAVE));
    assert!(!snapshot.player_one.contains(InputAction::ZOOM_IN));
    device.release(pad_map::RIGHT_BUMPER);
    pad.set(PadButton::R1, false);
    step(&mut harness, &mut handheld, &mut pad, FRAME);
    guide(&mut pad, &device, false);
    wait(&mut harness, &mut handheld, &mut pad, 0.2);
    assert_eq!(
        Screen::InGame,
        handheld.screen(),
        "the combination is not the menu"
    );

    // The game's port 2 gets a Zapper aimed with the stick: the fast forward moves to
    // Guide + R2, and the menu to a double press of Guide.
    harness.input.edit(|bindings, _, _| {
        bindings.edit_zapper(ZapperSlot::Main, |zapper| {
            zapper.mode = AimMode::StickAbsolute;
        });
    });
    harness.host.set_game_port(1, Some(PortDevice::Zapper));
    assert_eq!([false, true], harness.host.zapper_ports());
    step(&mut harness, &mut handheld, &mut pad, FRAME);
    assert!(harness.input.hotkey_status().moved);

    // A single press, short or long: never the menu.
    guide(&mut pad, &device, true);
    wait(&mut harness, &mut handheld, &mut pad, 0.1);
    guide(&mut pad, &device, false);
    wait(
        &mut harness,
        &mut handheld,
        &mut pad,
        DOUBLE_PRESS_SECONDS + 0.2,
    );
    assert_eq!(Screen::InGame, handheld.screen(), "a single press");
    // Guide + R2: the fast forward, no menu; the press that follows is a first press.
    guide(&mut pad, &device, true);
    step(&mut harness, &mut handheld, &mut pad, FRAME);
    device.trigger(pad_map::RIGHT_TRIGGER, 1.0);
    pad.set(PadButton::R2, true);
    let snapshot = step(&mut harness, &mut handheld, &mut pad, FRAME);
    assert!(snapshot.player_one.contains(InputAction::FAST_FORWARD));
    device.trigger(pad_map::RIGHT_TRIGGER, 0.0);
    pad.set(PadButton::R2, false);
    guide(&mut pad, &device, false);
    wait(&mut harness, &mut handheld, &mut pad, 0.1);
    guide(&mut pad, &device, true);
    wait(&mut harness, &mut handheld, &mut pad, 0.1);
    guide(&mut pad, &device, false);
    wait(
        &mut harness,
        &mut handheld,
        &mut pad,
        DOUBLE_PRESS_SECONDS + 0.2,
    );
    assert_eq!(
        Screen::InGame,
        handheld.screen(),
        "a combination, then one press"
    );
    // Two presses too far apart: no menu.
    guide(&mut pad, &device, true);
    wait(&mut harness, &mut handheld, &mut pad, 0.05);
    guide(&mut pad, &device, false);
    wait(
        &mut harness,
        &mut handheld,
        &mut pad,
        DOUBLE_PRESS_SECONDS + 0.1,
    );
    guide(&mut pad, &device, true);
    wait(&mut harness, &mut handheld, &mut pad, 0.05);
    assert_eq!(Screen::InGame, handheld.screen(), "too late");
    guide(&mut pad, &device, false);
    // That late press was a first press: one more close behind it is the double press.
    wait(&mut harness, &mut handheld, &mut pad, 0.15);
    assert_eq!(Screen::InGame, handheld.screen());
    guide(&mut pad, &device, true);
    step(&mut harness, &mut handheld, &mut pad, FRAME);
    assert_eq!(Screen::Overlay, handheld.screen(), "the double press");
    guide(&mut pad, &device, false);
    step(&mut harness, &mut handheld, &mut pad, FRAME);

    // With another Hotkey button, Guide is the menu's alone again: on the press.
    pad.set(PadButton::B, true);
    step(&mut harness, &mut handheld, &mut pad, FRAME);
    pad.set(PadButton::B, false);
    step(&mut harness, &mut handheld, &mut pad, FRAME);
    assert_eq!(Screen::InGame, handheld.screen());
    harness
        .input
        .edit(|bindings, _, _| bindings.set_hotkey_button(HotkeyButton::View));
    guide(&mut pad, &device, true);
    step(&mut harness, &mut handheld, &mut pad, FRAME);
    assert_eq!(Screen::Overlay, handheld.screen());
}

// ------------------------------------------------------------------ what the file keeps

fn open_store(paths: &UserDataPaths) -> FileInputBindingStore {
    FileInputBindingStore::new(paths.clone(), OffsetDateTime::now_utc)
}

fn load_desktop(paths: &UserDataPaths) -> InputBindings {
    let mut bindings = desktop();
    open_store(paths).load(&mut bindings);
    bindings.use_desktop_console_defaults();
    bindings
}

fn file_of(paths: &UserDataPaths) -> serde_json::Value {
    serde_json::from_slice(&std::fs::read(&paths.input_file).unwrap()).unwrap()
}

/// The Hotkey button and the combinations go through `input.json`: the defaults write
/// nothing more, a combination is written `hotkey+button:N`.
#[test]
fn the_hotkey_button_and_the_combinations_survive_a_round_trip() {
    let root = TemporaryRoot::new("zax-shortcuts");
    let paths = UserDataPaths::resolve(Some(root.path()), None, None);
    let mut store = open_store(&paths);

    let mut bindings = desktop();
    bindings.gamepad_of_type_mut(PAD, PadType::Xbox);
    store.save(&bindings);
    let file = file_of(&paths);
    assert_eq!(2, file["schemaVersion"]);
    assert!(file.get("hotkeyButton").is_none(), "Guide is the default");
    assert_eq!(serde_json::json!({}), file["padTypes"]["xbox"]["changes"]);
    let loaded = load_desktop(&paths);
    assert_eq!(HotkeyButton::Guide, loaded.hotkey_button());
    assert_eq!(
        combo(pad_map::RIGHT_BUMPER),
        loaded
            .type_set(PadType::Xbox)
            .get_action(InputAction::QUICK_SAVE)
    );

    bindings.set_hotkey_button(HotkeyButton::LeftStick);
    bindings.edit_type_set(PadType::Xbox, |set| {
        set.set_action(InputAction::QUICK_SAVE, combo(pad_map::NORTH));
        // The quick load on a button alone, the rewind on a combination.
        set.set_action(InputAction::QUICK_LOAD, button(pad_map::LEFT_STICK));
        set.set_action(InputAction::ROLL_BACK, combo(pad_map::RIGHT_STICK));
    });
    bindings
        .gamepad_of_type_mut(PAD, PadType::Xbox)
        .set_action(InputAction::SOFT_RESET, combo(pad_map::START));
    store.save(&bindings);
    let file = file_of(&paths);
    assert_eq!("l3", file["hotkeyButton"]);
    let changes = &file["padTypes"]["xbox"]["changes"];
    assert_eq!("hotkey+button:3", changes["QuickSave"]);
    assert_eq!("button:9", changes["QuickLoad"]);
    assert_eq!("hotkey+button:10", changes["RollBack"]);
    assert_eq!(
        serde_json::json!({ "SoftReset": "hotkey+button:7" }),
        file["gamepads"][PAD]["exceptions"]
    );

    let loaded = load_desktop(&paths);
    assert_eq!(HotkeyButton::LeftStick, loaded.hotkey_button());
    let set = loaded.find_gamepad(PAD).unwrap();
    assert_eq!(
        combo(pad_map::NORTH),
        set.get_action(InputAction::QUICK_SAVE)
    );
    assert_eq!(
        button(pad_map::LEFT_STICK),
        set.get_action(InputAction::QUICK_LOAD)
    );
    assert_eq!(
        combo(pad_map::RIGHT_STICK),
        set.get_action(InputAction::ROLL_BACK)
    );
    assert_eq!(
        combo(pad_map::START),
        set.get_action(InputAction::SOFT_RESET)
    );
    assert_eq!(
        vec![(
            BindingTarget::of(InputAction::SOFT_RESET),
            combo(pad_map::START)
        )],
        loaded.exceptions(PAD)
    );

    // A reset puts the Hotkey button back.
    let mut reset = loaded;
    reset.reset_all();
    assert_eq!(HotkeyButton::Guide, reset.hotkey_button());
    // An unknown button in the file is left aside.
    let mut file = file_of(&paths);
    file["hotkeyButton"] = serde_json::json!("r3");
    std::fs::write(&paths.input_file, format!("{file:#}")).unwrap();
    assert_eq!(HotkeyButton::Guide, load_desktop(&paths).hotkey_button());
}

/// A file from before the Hotkey button is read as it was, with the new shortcuts where the
/// player had bound nothing: the schema 2 files of the earlier phases (changes over the
/// defaults) and the schema 1 files (one whole set per pad).
#[test]
fn files_from_before_the_hotkey_button_get_its_shortcuts() {
    let root = TemporaryRoot::new("zax-shortcuts");
    let paths = UserDataPaths::resolve(Some(root.path()), None, None);
    std::fs::create_dir_all(paths.input_file.parent().unwrap()).unwrap();

    // Schema 2, written before P4: no Hotkey button, the pad's exception kept.
    let earlier = serde_json::json!({
        "schemaVersion": 2,
        "keyboard": { "0": {}, "1": {} },
        "padTypes": { "xbox": { "leftStickDpad": true, "changes": { "RollBack": "button:3" } } },
        "gamepads": { PAD: { "type": "xbox", "exceptions": { "FastForward": "button:1" } } },
        "lastGamepad": { "0": PAD, "1": null },
    });
    std::fs::write(&paths.input_file, format!("{earlier:#}")).unwrap();
    let bindings = load_desktop(&paths);
    assert_eq!(HotkeyButton::Guide, bindings.hotkey_button());
    let set = bindings.find_gamepad(PAD).unwrap();
    assert_eq!(
        button(pad_map::NORTH),
        set.get_action(InputAction::ROLL_BACK)
    );
    assert_eq!(
        button(pad_map::EAST),
        set.get_action(InputAction::FAST_FORWARD)
    );
    assert_eq!(
        combo(pad_map::RIGHT_BUMPER),
        set.get_action(InputAction::QUICK_SAVE)
    );
    assert_eq!(
        combo(pad_map::LEFT_BUMPER),
        set.get_action(InputAction::QUICK_LOAD)
    );
    assert_eq!(
        vec![(
            BindingTarget::of(InputAction::FAST_FORWARD),
            button(pad_map::EAST)
        )],
        bindings.exceptions(PAD)
    );

    // Schema 1: whole sets. A pad the player changed, one that had its own quick save, and
    // one whose name does not say its type.
    let former = default_bindings::create_desktop_console_gamepad(true);
    let whole = |set: &zax_app::input::BindingSet| {
        let mut entries = serde_json::Map::new();
        for (target, control) in set.bindings() {
            entries.insert(target.key(), serde_json::Value::String(control.to_string()));
        }
        serde_json::Value::Object(entries)
    };
    let mut changed = former.clone();
    changed.set_action(InputAction::A, button(pad_map::NORTH));
    let mut own_save = former.clone();
    own_save.set_action(InputAction::QUICK_SAVE, button(pad_map::LEFT_STICK));
    let mut mystery = former.clone();
    mystery.set_action(InputAction::SELECT, button(pad_map::LEFT_STICK));
    let old = serde_json::json!({
        "schemaVersion": 1,
        "keyboard": { "0": {}, "1": {} },
        "gamepads": {
            "Xbox Wireless Controller": whole(&changed),
            "PS4 Controller": whole(&own_save),
            "Mystery Pad": whole(&mystery),
        },
        "lastGamepad": { "0": null, "1": null },
    });
    std::fs::write(&paths.input_file, format!("{old:#}")).unwrap();
    let bindings = load_desktop(&paths);
    // The pad the player changed keeps its change alone, and has the new shortcuts.
    assert_eq!(
        vec![(BindingTarget::of(InputAction::A), button(pad_map::NORTH))],
        bindings.exceptions("Xbox Wireless Controller")
    );
    let xbox = bindings.find_gamepad("Xbox Wireless Controller").unwrap();
    assert_eq!(
        combo(pad_map::RIGHT_BUMPER),
        xbox.get_action(InputAction::QUICK_SAVE)
    );
    assert_eq!(
        combo(pad_map::LEFT_BUMPER),
        xbox.get_action(InputAction::QUICK_LOAD)
    );
    // A quick save the player had bound stays theirs; the quick load is the new one.
    let sony = bindings.find_gamepad("PS4 Controller").unwrap();
    assert_eq!(
        button(pad_map::LEFT_STICK),
        sony.get_action(InputAction::QUICK_SAVE)
    );
    assert_eq!(
        combo(pad_map::LEFT_BUMPER),
        sony.get_action(InputAction::QUICK_LOAD)
    );
    // A pad whose type is not known keeps its whole set, through a write too, until it is
    // seen: then it has the shortcuts and its own change alone.
    assert!(bindings.is_pre_hotkey("Mystery Pad"));
    open_store(&paths).save(&bindings);
    assert_eq!(
        serde_json::json!(true),
        file_of(&paths)["gamepads"]["Mystery Pad"]["preHotkey"]
    );
    let mut bindings = load_desktop(&paths);
    assert!(!bindings
        .find_gamepad("Mystery Pad")
        .unwrap()
        .get_action(InputAction::QUICK_SAVE)
        .is_bound());
    bindings.gamepad_of_type_mut("Mystery Pad", PadType::Generic);
    assert!(!bindings.is_pre_hotkey("Mystery Pad"));
    assert_eq!(
        vec![(
            BindingTarget::of(InputAction::SELECT),
            button(pad_map::LEFT_STICK)
        )],
        bindings.exceptions("Mystery Pad")
    );
    assert_eq!(
        combo(pad_map::RIGHT_BUMPER),
        bindings
            .find_gamepad("Mystery Pad")
            .unwrap()
            .get_action(InputAction::QUICK_SAVE)
    );
}

/// Lot MIC: the microphone's held action is bound in the Accessories section, not among the
/// shortcuts; in a game that reads the microphone, its pad control is the microphone's, as a
/// Zapper's trigger is: a shortcut on the same control moves to Hotkey + control there only.
#[test]
fn the_microphone_takes_its_pad_control_in_the_games_that_read_it() {
    menu_shortcuts::set_overrides("");
    let mut bindings = desktop();
    let l3 = PhysicalControl::button(pad_map::LEFT_STICK);
    let table = shortcut_table::table(&bindings, Some(&PadColumn::of_type(PadType::Xbox)));
    assert!(table.input_row(InputAction::MICROPHONE).is_none());
    let mic = shortcut_table::microphone_row(&bindings, Some(&PadColumn::of_type(PadType::Xbox)));
    assert_eq!(l3, mic.pad[0].control);

    // The fast forward put on L3 as well: alone outside a microphone game, Hotkey + L3 in one.
    bindings.edit_type_set(PadType::Xbox, |set| {
        set.set_action(InputAction::FAST_FORWARD, l3)
    });
    let outside = shortcut_table::table(&bindings, Some(&PadColumn::of_type(PadType::Xbox)));
    assert!(!outside
        .input_row(InputAction::FAST_FORWARD)
        .unwrap()
        .moved());
    let inside = shortcut_table::table(
        &bindings,
        Some(&PadColumn {
            microphone: true,
            ..PadColumn::of_type(PadType::Xbox)
        }),
    );
    assert!(inside.input_row(InputAction::FAST_FORWARD).unwrap().moved());
    assert!(inside.moved);
    assert_eq!(MenuRule::DoublePress, inside.menu_rule);
}

/// The pachinko controller's lever is player one's right trigger in the games made for it: the
/// fast forward on that trigger moves to Hotkey + trigger there, for player one only.
#[test]
fn the_pachinko_lever_takes_player_ones_right_trigger_in_its_games() {
    menu_shortcuts::set_overrides("");
    let bindings = desktop();
    let column = |player, pachinko| PadColumn {
        player,
        pachinko,
        ..PadColumn::of_type(PadType::Xbox)
    };
    let fast = |column: PadColumn<'_>| {
        shortcut_table::table(&bindings, Some(&column))
            .input_row(InputAction::FAST_FORWARD)
            .unwrap()
            .moved()
    };
    assert!(!fast(column(Some(0), false)));
    assert!(fast(column(Some(0), true)));
    assert!(!fast(column(Some(1), true)));
}
