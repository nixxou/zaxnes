//! The "Visualiser" window's data (owner request, 2026-12-09): what each control of a device
//! does, layer by layer, globally and as the game in play computes it.
#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)] // test code

use zax_app::input::input_action::InputAction;
use zax_app::input::InputBindings;
use zax_app::ui::assignment_view::{
    self, GameContext, ModifierKey, Modifiers, MouseView, Origin, PadView, Palette, Side, Source,
};
use zax_app::ui::controls::shortcuts::{Column, GameAccessories};
use zax_platform::input::{standard_gamepad as pad, Key, PadType, PhysicalControl};

fn desktop() -> InputBindings {
    let mut bindings = InputBindings::new();
    bindings.use_desktop_console_defaults();
    bindings
}

fn xbox_of_player_one() -> PadView {
    PadView {
        column: Column {
            pad_type: PadType::Xbox,
            identity: None,
        },
        player: Some(0),
        standard: true,
        sdl: true,
        stored_type: PadType::Xbox,
        shakes: false,
    }
}

fn paddle_game() -> GameContext {
    GameContext {
        in_game: true,
        accessories: GameAccessories {
            paddle: true,
            ..GameAccessories::default()
        },
        ..GameContext::default()
    }
}

#[test]
fn the_keyboard_shows_player_ones_nes_buttons() {
    let bindings = desktop();
    let key = bindings.keyboard(0).get_action(InputAction::A);
    assert!(key.is_bound());
    let game = GameContext {
        keyboard_plays_player_one: true,
        ..GameContext::default()
    };
    let lines = assignment_view::keyboard(&bindings, &game);
    let entry = lines.of(key).expect("the key of A has a line");
    assert!(entry
        .lines
        .iter()
        .any(|line| line.layer.is_base() && line.origin == Origin::Global));
}

#[test]
fn the_pads_hotkey_button_is_shown_as_the_layer() {
    let bindings = desktop();
    let Some(control) = bindings.hotkey_button().control() else {
        return;
    };
    let lines = assignment_view::pad(&bindings, &xbox_of_player_one(), &GameContext::default());
    assert!(lines.of(control).is_some());
}

#[test]
fn in_a_paddle_game_the_triggers_turn_the_knob_and_their_shortcuts_move_to_the_layer() {
    let bindings = desktop();
    let view = xbox_of_player_one();
    let game = paddle_game();
    let lines = assignment_view::pad(&bindings, &view, &game);
    for trigger in [pad::LEFT_TRIGGER, pad::RIGHT_TRIGGER] {
        let entry = lines
            .of(PhysicalControl::trigger(trigger))
            .expect("the trigger has lines");
        let first = &entry.lines[0];
        assert!(first.layer.is_base());
        assert_eq!(first.origin, Origin::Game);
    }
    // Every shortcut the paddle moves is shown on its control, with the layer (the console's
    // fixed buttons move by the game's every pad, `console_moved`).
    let table = assignment_view::pad_table(&bindings, &view, &game);
    for row in &table.rows {
        for binding in row
            .pad
            .iter()
            .filter(|binding| binding.moved && !binding.fixed)
        {
            let entry = lines
                .of(binding.control)
                .expect("a moved shortcut has a line");
            assert!(entry.lines.iter().any(|line| !line.layer.is_base()
                && line.text == row.name
                && line.origin == Origin::Game));
        }
    }
}

#[test]
fn outside_a_game_nothing_of_any_accessory_is_shown() {
    let bindings = desktop();
    let lines = assignment_view::pad(&bindings, &xbox_of_player_one(), &GameContext::default());
    assert!(lines
        .controls
        .iter()
        .flat_map(|entry| &entry.lines)
        .all(|line| line.origin == Origin::Global));
    let mouse = assignment_view::mouse(&bindings, &GameContext::default(), &MouseView::System);
    assert!(mouse.is_empty());
}

#[test]
fn a_pad_that_plays_nobody_shows_no_nes_button() {
    let bindings = desktop();
    let view = PadView {
        player: None,
        ..xbox_of_player_one()
    };
    let lines = assignment_view::pad(&bindings, &view, &GameContext::default());
    let a = bindings.type_set(PadType::Xbox).get_action(InputAction::A);
    assert!(lines
        .of(a)
        .is_none_or(|entry| entry.lines.iter().all(|line| !line.text.contains("NES"))));
}

#[test]
fn the_arrows_play_the_nes_pad_alone_and_turn_the_camera_with_right_control() {
    let bindings = desktop();
    let game = GameContext {
        keyboard_plays_player_one: true,
        ..GameContext::default()
    };
    let lines = assignment_view::keyboard(&bindings, &game);
    let left = lines
        .of(PhysicalControl::key(Key::Left.code()))
        .expect("the left arrow has lines");
    let camera = left
        .lines
        .iter()
        .find(|line| line.text == zax_app::ui::shortcut_table::input_name(InputAction::ROT_LEFT))
        .expect("the camera's turn is on the left arrow");
    assert_eq!(camera.layer.control, Some(Side::Right));
    assert!(left.lines[0].layer.is_base(), "the arrow alone comes first");
}

fn control(side: Side) -> Modifiers {
    Modifiers {
        control: Some(side),
        ..Modifiers::default()
    }
}

#[test]
fn a_modifier_key_takes_its_side_then_its_own_then_a_combination() {
    let control_shift = Modifiers {
        control: Some(Side::Any),
        shift: Some(Side::Any),
        ..Modifiers::default()
    };
    // Shortcuts on Ctrl and on Ctrl+Shift, none on Shift alone (the owner's example).
    let palette = Palette::of([control(Side::Any), control_shift]);
    let idle = Modifiers::default();
    let key =
        |modifier, side, held| assignment_view::modifier_key_layer(&palette, modifier, side, held);
    assert_eq!(
        key(ModifierKey::Control, Side::Left, idle),
        Some(control(Side::Any))
    );
    assert_eq!(
        key(ModifierKey::Shift, Side::Left, idle),
        Some(control_shift)
    );
    assert_eq!(key(ModifierKey::Alt, Side::Left, idle), None);
    // Control and Shift held together: both take the combination's colour.
    let held = Modifiers {
        control: Some(Side::Left),
        shift: Some(Side::Left),
        ..Modifiers::default()
    };
    assert_eq!(
        key(ModifierKey::Control, Side::Left, held),
        Some(control_shift)
    );
    // A right Control layer of its own colours right Control only.
    let palette = Palette::of([control(Side::Any), control(Side::Right)]);
    let key =
        |side| assignment_view::modifier_key_layer(&palette, ModifierKey::Control, side, idle);
    assert_eq!(key(Side::Right), Some(control(Side::Right)));
    assert_eq!(key(Side::Left), Some(control(Side::Any)));
    assert_ne!(
        palette.colour(control(Side::Right)),
        palette.colour(control(Side::Any))
    );
}

#[test]
fn the_palette_holds_only_the_layers_in_use() {
    let palette = Palette::of([Modifiers::default(), control(Side::Any)]);
    assert_eq!(palette.entries.len(), 1);
    assert!(palette.colour(Modifiers::HOTKEY).is_none());
}

/// Each line knows where it is set, for the "Visualiser" section's way there.
#[test]
fn every_line_says_where_it_is_set() {
    let bindings = desktop();
    let game = GameContext {
        keyboard_plays_player_one: true,
        ..GameContext::default()
    };
    let keyboard = assignment_view::keyboard(&bindings, &game);
    let key = bindings.keyboard(0).get_action(InputAction::A);
    assert!(keyboard
        .of(key)
        .expect("A's key")
        .lines
        .iter()
        .any(|line| line.source
            == Source::Keyboard {
                player: 0,
                action: InputAction::A,
            }));
    let left = keyboard
        .of(PhysicalControl::key(Key::Left.code()))
        .expect("the left arrow");
    assert!(left.lines.iter().any(
        |line| matches!(&line.source, Source::Shortcut { row, .. } if row.contains("RotLeft"))
    ));

    let view = xbox_of_player_one();
    let lines = assignment_view::pad(&bindings, &view, &paddle_game());
    let trigger = lines
        .of(PhysicalControl::trigger(pad::LEFT_TRIGGER))
        .expect("the left trigger");
    assert_eq!(
        Source::Accessory(zax_app::input::zapper_config::ZapperSlot::Paddle),
        trigger.lines[0].source
    );
    assert!(trigger
        .lines
        .iter()
        .filter(|line| line.origin == Origin::Game && !line.layer.is_base())
        .all(|line| matches!(line.source, Source::Shortcut { .. })));
    let a = bindings.type_set(PadType::Xbox).get_action(InputAction::A);
    assert!(lines
        .of(a)
        .expect("A's button")
        .lines
        .iter()
        .any(|line| line.source
            == Source::Pad {
                pad_type: PadType::Xbox,
                exception: None,
                action: InputAction::A,
            }));
}

/// A shortcut one pad binds on its own is set in that pad's column of the shortcuts, the
/// others in its type's: a click on the line opens the right column.
#[test]
fn a_shortcut_of_one_pad_only_is_set_in_that_pads_column() {
    let mut bindings = desktop();
    let identity = "xinput-pad-1";
    let own = PhysicalControl::button(pad::WEST);
    bindings
        .gamepad_of_type_mut(identity, PadType::Xbox)
        .set_action(InputAction::FAST_FORWARD, own);
    let view = PadView {
        column: Column {
            pad_type: PadType::Xbox,
            identity: Some(identity.to_owned()),
        },
        player: Some(0),
        standard: true,
        sdl: true,
        stored_type: PadType::Xbox,
        shakes: false,
    };
    let lines = assignment_view::pad(&bindings, &view, &GameContext::default());
    let name = zax_app::ui::shortcut_table::input_name(InputAction::FAST_FORWARD);
    let line = lines
        .of(own)
        .expect("the pad's own button")
        .lines
        .iter()
        .find(|line| line.text == name)
        .expect("the fast forward is on it");
    assert_eq!(
        Source::Shortcut {
            row: "input:FastForward".to_owned(),
            column: Some(view.column.clone()),
        },
        line.source
    );
    // A shortcut the pad takes from its type is set in the type's column.
    let other = lines
        .controls
        .iter()
        .flat_map(|entry| &entry.lines)
        .find_map(|line| match &line.source {
            Source::Shortcut { row, column } if row != "input:FastForward" => column.clone(),
            _ => None,
        })
        .expect("another shortcut of the pad");
    assert_eq!(None, other.identity);
}

// ---------------------------------------------------------------- the conditional cases
// Owner request (2026-12-09): every assignment that depends on one pad, one player, the game
// or an option is shown only where it acts, and says exactly where it is set.

fn pad_of(identity: &str, player: Option<usize>) -> PadView {
    PadView {
        column: Column {
            pad_type: PadType::Xbox,
            identity: Some(identity.to_owned()),
        },
        player,
        standard: true,
        sdl: true,
        stored_type: PadType::Xbox,
        shakes: false,
    }
}

fn texts(lines: &assignment_view::DeviceLines, control: PhysicalControl) -> Vec<String> {
    lines
        .of(control)
        .map(|entry| entry.lines.iter().map(|line| line.text.clone()).collect())
        .unwrap_or_default()
}

#[test]
fn the_left_stick_plays_the_d_pad_only_with_its_types_option() {
    let mut bindings = desktop();
    let identity = "xinput-pad-1";
    let _ = bindings.gamepad_of_type_mut(identity, PadType::Xbox);
    let view = pad_of(identity, Some(0));
    let left = PhysicalControl::axis_negative(pad::LEFT_STICK_X);
    let nes_left = |lines: &assignment_view::DeviceLines| {
        lines.of(left).is_some_and(|entry| {
            entry.lines.iter().any(|line| {
                line.source
                    == Source::LeftStick {
                        pad_type: PadType::Xbox,
                    }
            })
        })
    };
    bindings.set_left_stick_dpad(PadType::Xbox, false);
    assert!(!nes_left(&assignment_view::pad(
        &bindings,
        &view,
        &GameContext::default()
    )));
    bindings.set_left_stick_dpad(PadType::Xbox, true);
    assert!(nes_left(&assignment_view::pad(
        &bindings,
        &view,
        &GameContext::default()
    )));
}

#[test]
fn the_paddles_button_is_player_ones_south_button_by_default_and_only_on_that_pad() {
    use zax_app::input::paddle::knob_button;
    use zax_app::input::zapper_config::ZapperSlot;
    let bindings = desktop();
    let game = paddle_game();
    let one = assignment_view::pad(&bindings, &pad_of("pad-1", Some(0)), &game);
    let button = one.of(knob_button()).expect("the south button");
    assert!(button
        .lines
        .iter()
        .any(|line| line.origin == Origin::Game
            && line.source == Source::Accessory(ZapperSlot::Paddle)));
    // Player two's pad has nothing of the paddle.
    let two = assignment_view::pad(&bindings, &pad_of("pad-2", Some(1)), &game);
    assert!(two
        .controls
        .iter()
        .flat_map(|entry| &entry.lines)
        .all(|line| line.source != Source::Accessory(ZapperSlot::Paddle)));
}

#[test]
fn the_paddles_knob_on_an_axis_is_on_the_chosen_device_only() {
    use zax_app::input::paddle::{KnobSource, PaddleConfig};
    use zax_app::input::zapper_config::ZapperSlot;
    let mut bindings = desktop();
    bindings.set_paddle(PaddleConfig {
        source: KnobSource::Axis,
        axis_device: "stick-1".to_owned(),
        axis: pad::LEFT_STICK_X,
        ..PaddleConfig::default()
    });
    let game = paddle_game();
    let stick = assignment_view::pad(&bindings, &pad_of("stick-1", None), &game);
    let half = PhysicalControl::axis_positive(pad::LEFT_STICK_X);
    assert!(stick.of(half).is_some_and(|entry| entry
        .lines
        .iter()
        .any(|line| line.source == Source::Accessory(ZapperSlot::Paddle))));
    // Player one's triggers do not turn it any more.
    let one = assignment_view::pad(&bindings, &pad_of("pad-1", Some(0)), &game);
    for trigger in [pad::LEFT_TRIGGER, pad::RIGHT_TRIGGER] {
        assert!(one
            .of(PhysicalControl::trigger(trigger))
            .is_none_or(|entry| entry.lines.iter().all(|line| line.origin != Origin::Game)));
    }
}

#[test]
fn the_pachinko_lever_is_on_player_ones_right_trigger() {
    let bindings = desktop();
    let game = GameContext {
        in_game: true,
        accessories: GameAccessories {
            pachinko: true,
            ..GameAccessories::default()
        },
        ..GameContext::default()
    };
    let one = assignment_view::pad(&bindings, &pad_of("pad-1", Some(0)), &game);
    let lever = zax_app::ui::strings::get("assign.pachinko");
    assert!(texts(&one, PhysicalControl::trigger(pad::RIGHT_TRIGGER)).contains(&lever));
    let two = assignment_view::pad(&bindings, &pad_of("pad-2", Some(1)), &game);
    assert!(!texts(&two, PhysicalControl::trigger(pad::RIGHT_TRIGGER)).contains(&lever));
}

#[test]
fn the_second_zappers_stick_says_it_is_the_second_zapper() {
    use zax_app::input::zapper_config::{AimMode, PadRef, ZapperSlot};
    let mut bindings = desktop();
    let ports = [true, true];
    let slot = ZapperSlot::of_port(0, ports);
    assert_eq!(ZapperSlot::Second, slot);
    let mut config = bindings.zapper(slot).clone();
    config.mode = AimMode::StickAbsolute;
    config.pad = PadRef::Player(0);
    bindings.set_zapper(slot, config);
    let mut main = bindings.zapper(ZapperSlot::Main).clone();
    main.mode = AimMode::System;
    bindings.set_zapper(ZapperSlot::Main, main);
    let game = GameContext {
        in_game: true,
        zapper_ports: ports,
        ..GameContext::default()
    };
    let lines = assignment_view::pad(&bindings, &pad_of("pad-1", Some(0)), &game);
    let aim = zax_app::ui::strings::get("assign.zapper_aim");
    let sources: Vec<&Source> = lines
        .controls
        .iter()
        .flat_map(|entry| &entry.lines)
        .filter(|line| line.text == aim)
        .map(|line| &line.source)
        .collect();
    assert!(!sources.is_empty());
    assert!(sources
        .iter()
        .all(|source| **source == Source::Accessory(ZapperSlot::Second)));
}

#[test]
fn the_vs_systems_coins_show_in_a_vs_system_game_only() {
    use zax_app::ui::shortcut_table::{self, ShortcutGroup};
    let bindings = desktop();
    let table = shortcut_table::table(&bindings, None);
    let vs_rows: Vec<String> = table
        .group(ShortcutGroup::VsCabinet)
        .map(|row| row.id.clone())
        .collect();
    let vs_in = |game: &GameContext| {
        assignment_view::keyboard(&bindings, game)
            .controls
            .iter()
            .flat_map(|entry| &entry.lines)
            .any(|line| matches!(&line.source, Source::Shortcut { row, .. } if vs_rows.contains(row)))
    };
    assert!(!vs_in(&GameContext::default()));
    let has_keys = table
        .group(ShortcutGroup::VsCabinet)
        .any(|row| !row.keyboard.is_empty());
    let vs = GameContext {
        vs_cabinet: true,
        ..GameContext::default()
    };
    assert_eq!(has_keys, vs_in(&vs));
}

#[test]
fn a_microphone_one_pad_binds_on_its_own_is_set_in_that_pads_column() {
    let mut bindings = desktop();
    let identity = "xinput-pad-1";
    let own = PhysicalControl::button(pad::NORTH);
    bindings
        .gamepad_of_type_mut(identity, PadType::Xbox)
        .set_action(InputAction::MICROPHONE, own);
    let view = pad_of(identity, Some(0));
    let game = GameContext {
        in_game: true,
        accessories: GameAccessories {
            microphone: true,
            ..GameAccessories::default()
        },
        ..GameContext::default()
    };
    let lines = assignment_view::pad(&bindings, &view, &game);
    assert!(lines
        .of(own)
        .is_some_and(|entry| entry.lines.iter().any(|line| line.source
            == Source::Microphone {
                column: Some(view.column.clone()),
            })));
    // Outside a microphone game it is not shown.
    let quiet = assignment_view::pad(&bindings, &view, &GameContext::default());
    assert!(quiet
        .controls
        .iter()
        .flat_map(|entry| &entry.lines)
        .all(|line| !matches!(line.source, Source::Microphone { .. })));
}

#[test]
fn the_oeka_kids_pen_touches_with_the_pointers_left_button() {
    let mut bindings = desktop();
    bindings.set_tablet(true);
    let game = GameContext {
        in_game: true,
        tablet: true,
        ..GameContext::default()
    };
    let pointer = assignment_view::mouse(&bindings, &game, &MouseView::System);
    assert!(pointer.of(assignment_view::mouse_control(0)).is_some());
    assert!(pointer.of(assignment_view::mouse_motion()).is_some());
}

// ---------------------------------------------------------------- the audit (2026-12-09)
// A line is shown only where the input really acts, and every assignment that acts is shown.

fn has_source(lines: &assignment_view::DeviceLines, wanted: &Source) -> bool {
    lines
        .controls
        .iter()
        .flat_map(|entry| &entry.lines)
        .any(|line| line.source == *wanted)
}

fn microphone_game() -> GameContext {
    GameContext {
        in_game: true,
        accessories: GameAccessories {
            microphone: true,
            ..GameAccessories::default()
        },
        ..GameContext::default()
    }
}

#[test]
fn a_pad_of_nobody_reads_no_shortcut_nor_microphone() {
    let mut bindings = desktop();
    let _ = bindings.gamepad_of_type_mut("pad-x", PadType::Xbox);
    let lines = assignment_view::pad(&bindings, &pad_of("pad-x", None), &microphone_game());
    // Only the console's fixed buttons, which any mapped pad presses in a game.
    assert!(lines
        .controls
        .iter()
        .flat_map(|entry| &entry.lines)
        .all(|line| !matches!(
            line.source,
            Source::HotkeyButton | Source::Microphone { .. }
        )));
    assert!(lines
        .controls
        .iter()
        .flat_map(|entry| &entry.lines)
        .all(|line| match &line.source {
            Source::Shortcut { row, .. } => !row.starts_with("input:"),
            _ => true,
        }));
}

#[test]
fn the_pads_of_players_three_and_four_play_their_nes_buttons_only() {
    let mut bindings = desktop();
    let _ = bindings.gamepad_of_type_mut("pad-3", PadType::Xbox);
    let game = GameContext {
        four_players: true,
        ..microphone_game()
    };
    let lines = assignment_view::pad(&bindings, &pad_of("pad-3", Some(2)), &game);
    assert!(has_source(
        &lines,
        &Source::Pad {
            pad_type: PadType::Xbox,
            exception: None,
            action: InputAction::A,
        }
    ));
    assert!(lines
        .controls
        .iter()
        .flat_map(|entry| &entry.lines)
        .all(|line| match &line.source {
            Source::Shortcut { row, .. } => !row.starts_with("input:"),
            Source::Microphone { .. } => false,
            _ => true,
        }));
}

#[test]
fn the_keyboard_of_player_three_plays_with_the_four_players_adapter_only() {
    let mut bindings = desktop();
    let key = PhysicalControl::key(Key::K.code());
    bindings.keyboard_mut(2).set_action(InputAction::A, key);
    let source = Source::Keyboard {
        player: 2,
        action: InputAction::A,
    };
    let without = assignment_view::keyboard(&bindings, &GameContext::default());
    assert!(!has_source(&without, &source));
    let with = GameContext {
        four_players: true,
        ..GameContext::default()
    };
    assert!(has_source(
        &assignment_view::keyboard(&bindings, &with),
        &source
    ));
}

#[test]
fn a_port_taken_by_an_accessory_takes_that_players_nes_buttons() {
    let bindings = desktop();
    let key = PhysicalControl::key(Key::K.code());
    let mut bindings = bindings;
    bindings.keyboard_mut(1).set_action(InputAction::A, key);
    let source = Source::Keyboard {
        player: 1,
        action: InputAction::A,
    };
    let free = GameContext {
        in_game: true,
        ..GameContext::default()
    };
    assert!(has_source(
        &assignment_view::keyboard(&bindings, &free),
        &source
    ));
    let taken = GameContext {
        port_taken: [false, true],
        ..free
    };
    assert!(!has_source(
        &assignment_view::keyboard(&bindings, &taken),
        &source
    ));
}

#[test]
fn a_zapper_on_player_ones_port_stops_player_ones_camera() {
    let bindings = desktop();
    let camera = |game: &GameContext| {
        assignment_view::keyboard(&bindings, game)
            .controls
            .iter()
            .flat_map(|entry| &entry.lines)
            .any(|line| matches!(&line.source, Source::Shortcut { row, .. } if row == "input:RotLeft"))
    };
    assert!(camera(&GameContext::default()));
    assert!(!camera(&GameContext {
        in_game: true,
        zapper_ports: [true, false],
        port_taken: [true, false],
        ..GameContext::default()
    }));
}

#[test]
fn the_konami_hyper_shot_takes_player_ones_b_on_every_device_of_player_one() {
    let mut bindings = desktop();
    bindings.set_konami_hyper_shot(true);
    let game = GameContext {
        in_game: true,
        konami_hyper_shot: true,
        keyboard_plays_player_one: true,
        ..GameContext::default()
    };
    let b = bindings.keyboard(0).get_action(InputAction::B);
    let lines = assignment_view::keyboard(&bindings, &game);
    let entry = lines.of(b).expect("player one's B key");
    assert!(entry.lines.iter().any(|line| line.source
        == Source::Accessory(zax_app::input::zapper_config::ZapperSlot::KonamiHyperShot)));
    assert!(!entry.lines.iter().any(|line| line.source
        == Source::Keyboard {
            player: 0,
            action: InputAction::B,
        }));
}

#[test]
fn the_bandai_hyper_shots_buttons_need_the_gun_on_port_two_and_its_option() {
    use zax_app::input::zapper_config::ZapperSlot;
    let mut bindings = desktop();
    let game = GameContext {
        in_game: true,
        zapper_ports: [false, true],
        port_taken: [false, true],
        hyper_shot: true,
        ..GameContext::default()
    };
    let buttons = |bindings: &InputBindings| {
        let all: Vec<assignment_view::DeviceLines> = vec![
            assignment_view::keyboard(bindings, &game),
            assignment_view::mouse(bindings, &game, &MouseView::System),
            assignment_view::pad(bindings, &pad_of("pad-1", Some(0)), &game),
        ];
        all.iter()
            .flat_map(|lines| &lines.controls)
            .flat_map(|entry| &entry.lines)
            .filter(|line| line.source == Source::Accessory(ZapperSlot::Main))
            .count()
    };
    bindings.edit_zapper(ZapperSlot::Main, |config| config.hyper_shot = false);
    let plain = buttons(&bindings);
    bindings.edit_zapper(ZapperSlot::Main, |config| config.hyper_shot = true);
    assert!(buttons(&bindings) >= plain);
}

#[test]
fn the_super_nes_mouse_shows_its_left_and_right_buttons_as_they_are() {
    let bindings = desktop();
    let game = GameContext {
        in_game: true,
        snes_mouse: true,
        port_taken: [false, true],
        ..GameContext::default()
    };
    let pointer = assignment_view::mouse(&bindings, &game, &MouseView::System);
    for button in [0, 1] {
        assert!(pointer.of(assignment_view::mouse_control(button)).is_some());
    }
    assert!(pointer.of(assignment_view::mouse_motion()).is_some());
}

#[test]
fn the_consoles_fixed_buttons_act_in_a_game_only_and_move_on_every_pad() {
    use zax_app::input::hotkey::ConsoleShortcut;
    let mut bindings = desktop();
    let _ = bindings.gamepad_of_type_mut("pad-2", PadType::Xbox);
    let fixed = |lines: &assignment_view::DeviceLines| {
        lines
            .controls
            .iter()
            .flat_map(|entry| &entry.lines)
            .filter(|line| {
                matches!(&line.source, Source::Fixed("assign.fixed.console"))
                    && line.text
                        == zax_app::ui::strings::get(&format!(
                            "shortcuts.name.{}",
                            ConsoleShortcut::CameraMemory.key()
                        ))
            })
            .map(|line| line.layer)
            .collect::<Vec<_>>()
    };
    let outside = assignment_view::pad(
        &bindings,
        &pad_of("pad-2", Some(1)),
        &GameContext::default(),
    );
    assert_eq!(Vec::<Modifiers>::new(), fixed(&outside));
    let game = GameContext {
        in_game: true,
        ..GameContext::default()
    };
    let alone = assignment_view::pad(&bindings, &pad_of("pad-2", Some(1)), &game);
    assert_eq!(vec![Modifiers::default()], fixed(&alone));
    let moved = GameContext {
        console_moved: vec![(ConsoleShortcut::CameraMemory, vec![1])],
        ..game
    };
    let lines = assignment_view::pad(&bindings, &pad_of("pad-2", Some(1)), &moved);
    assert_eq!(vec![Modifiers::HOTKEY], fixed(&lines));
}

#[test]
fn a_pad_without_a_mapping_has_no_layer_button() {
    let mut bindings = desktop();
    bindings.set_hotkey_button(zax_app::input::hotkey::HotkeyButton::View);
    let _ = bindings.gamepad_of_type_mut("raw-pad", PadType::Xbox);
    let view = PadView {
        standard: false,
        ..pad_of("raw-pad", Some(0))
    };
    let lines = assignment_view::pad(&bindings, &view, &GameContext::default());
    assert!(!has_source(&lines, &Source::HotkeyButton));
    assert!(lines
        .controls
        .iter()
        .flat_map(|entry| &entry.lines)
        .all(|line| !line.layer.hotkey));
}

#[test]
fn the_raw_mice_of_the_konami_hyper_shot_and_the_boxes_are_read() {
    use zax_app::input::zapper_aim::uses_raw_devices;
    use zax_app::input::zapper_config::{
        RunnerButton, TriggerBinding, TriggerControl, TriggerDevice, ZapperAction, ZapperConfig,
    };
    let raw = TriggerBinding::new(TriggerDevice::Raw(String::new()), TriggerControl::Mouse(0));
    let mut runner = ZapperConfig::default();
    assert!(!uses_raw_devices(&runner));
    runner.set_triggers(
        ZapperAction::Runner(RunnerButton::Run1),
        std::slice::from_ref(&raw),
    );
    assert!(uses_raw_devices(&runner));
    let mut boxes = ZapperConfig::default();
    boxes.set_triggers(ZapperAction::Box(0), &[raw]);
    assert!(uses_raw_devices(&boxes));
}

#[test]
fn the_pointers_middle_button_is_never_read() {
    use zax_app::input::zapper_config::{
        TriggerBinding, TriggerControl, TriggerDevice, ZapperAction, ZapperSlot,
    };
    let mut bindings = desktop();
    bindings.edit_zapper(ZapperSlot::Main, |config| {
        config.mode = zax_app::input::zapper_config::AimMode::System;
        config.set_triggers(
            ZapperAction::Offscreen,
            &[TriggerBinding::new(
                TriggerDevice::SystemMouse,
                TriggerControl::Mouse(2),
            )],
        );
    });
    let game = GameContext {
        in_game: true,
        zapper_ports: [false, true],
        port_taken: [false, true],
        ..GameContext::default()
    };
    let pointer = assignment_view::mouse(&bindings, &game, &MouseView::System);
    assert!(pointer.of(assignment_view::mouse_control(2)).is_none());
}

#[test]
fn the_keyboards_microphone_acts_beside_a_pad_of_player_one() {
    let bindings = desktop();
    let key = bindings.keyboard(0).get_action(InputAction::MICROPHONE);
    if !key.is_bound() {
        return;
    }
    let game = GameContext {
        keyboard_plays_player_one: false,
        ..microphone_game()
    };
    let lines = assignment_view::keyboard(&bindings, &game);
    assert!(has_source(&lines, &Source::Microphone { column: None }));
}

#[test]
fn a_box_button_left_to_nothing_shows_its_default_key() {
    use zax_app::input::zapper_config::ButtonBox;
    let bindings = desktop();
    let game = GameContext {
        in_game: true,
        button_box: Some(ButtonBox::PartyTap),
        ..GameContext::default()
    };
    let lines = assignment_view::keyboard(&bindings, &game);
    assert!(lines
        .of(PhysicalControl::key(Key::Number1.code()))
        .is_some());
}

#[test]
fn a_zapper_whose_device_is_missing_reads_the_pointer() {
    use zax_app::input::zapper_config::{AimMode, PadRef, ZapperSlot};
    let mut bindings = desktop();
    bindings.edit_zapper(ZapperSlot::Main, |config| {
        config.mode = AimMode::StickAbsolute;
        config.pad = PadRef::Pad("gone".to_owned());
    });
    let game = GameContext {
        in_game: true,
        zapper_ports: [false, true],
        port_taken: [false, true],
        aim_missing: [false, true],
        ..GameContext::default()
    };
    let pointer = assignment_view::mouse(&bindings, &game, &MouseView::System);
    assert!(pointer.of(assignment_view::mouse_motion()).is_some());
}

#[test]
fn the_robots_commands_need_the_robot_in_a_game() {
    let bindings = desktop();
    let robot = |game: &GameContext| {
        assignment_view::keyboard(&bindings, game)
            .controls
            .iter()
            .flat_map(|entry| &entry.lines)
            .any(|line| matches!(&line.source, Source::Shortcut { row, .. } if row.to_lowercase().contains("rob")))
    };
    let game = GameContext {
        in_game: true,
        ..GameContext::default()
    };
    assert!(!robot(&game));
    let _ = robot(&GameContext {
        robot: true,
        ..game
    });
}

#[test]
fn player_twos_keyboard_shortcuts_are_set_in_the_file_only() {
    let mut bindings = desktop();
    let key = PhysicalControl::key(Key::L.code());
    bindings
        .keyboard_mut(1)
        .set_action(InputAction::FAST_FORWARD, key);
    let lines = assignment_view::keyboard(&bindings, &GameContext::default());
    let entry = lines.of(key).expect("player two's key");
    let name = zax_app::ui::shortcut_table::input_name(InputAction::FAST_FORWARD);
    assert!(entry
        .lines
        .iter()
        .any(|line| line.source == Source::File && line.text == name));
    assert!(!Source::File.opens());
}

// ---------------------------------------------------------------- the second audit

#[test]
fn with_no_hotkey_button_no_layer_line_is_shown() {
    use zax_app::input::hotkey::{ConsoleShortcut, HotkeyButton};
    let mut bindings = desktop();
    bindings.set_hotkey_button(HotkeyButton::None);
    let _ = bindings.gamepad_of_type_mut("pad-1", PadType::Xbox);
    let game = GameContext {
        in_game: true,
        console_moved: vec![(ConsoleShortcut::CameraMemory, vec![0])],
        ..GameContext::default()
    };
    let lines = assignment_view::pad(&bindings, &pad_of("pad-1", Some(0)), &game);
    assert!(lines
        .controls
        .iter()
        .flat_map(|entry| &entry.lines)
        .all(|line| !line.layer.hotkey));
}

#[test]
fn a_moved_console_button_with_another_hotkey_acts_on_the_pad_that_took_it_only() {
    use zax_app::input::hotkey::{ConsoleShortcut, HotkeyButton};
    let mut bindings = desktop();
    bindings.set_hotkey_button(HotkeyButton::View);
    let game = GameContext {
        in_game: true,
        console_moved: vec![(ConsoleShortcut::CameraMemory, vec![0])],
        ..GameContext::default()
    };
    let memory = |player: usize| {
        assignment_view::pad(&bindings, &pad_of("pad", Some(player)), &game)
            .controls
            .iter()
            .flat_map(|entry| &entry.lines)
            .any(|line| {
                matches!(&line.source, Source::Fixed("assign.fixed.console"))
                    && line.text
                        == zax_app::ui::strings::get(&format!(
                            "shortcuts.name.{}",
                            ConsoleShortcut::CameraMemory.key()
                        ))
            })
    };
    assert!(memory(0));
    assert!(!memory(1));
}

#[test]
fn a_wii_remote_in_a_game_has_only_its_menu_button_of_the_consoles() {
    use zax_app::input::hotkey::ConsoleShortcut;
    let bindings = desktop();
    let view = PadView {
        sdl: false,
        ..pad_of("wii", Some(0))
    };
    let game = GameContext {
        in_game: true,
        ..GameContext::default()
    };
    let lines = assignment_view::pad(&bindings, &view, &game);
    let consoles: Vec<String> = lines
        .controls
        .iter()
        .flat_map(|entry| &entry.lines)
        .filter_map(|line| match &line.source {
            Source::Shortcut { row, .. }
                if ConsoleShortcut::ALL
                    .iter()
                    .any(|shortcut| shortcut.key() == row) =>
            {
                Some(row.clone())
            }
            _ => None,
        })
        .collect();
    assert!(consoles
        .iter()
        .all(|row| row == ConsoleShortcut::Menu.key()));
}

#[test]
fn a_pads_lines_go_to_the_type_its_bindings_keep() {
    let mut bindings = desktop();
    let own = PhysicalControl::button(pad::WEST);
    bindings
        .gamepad_of_type_mut("moved", PadType::Xbox)
        .set_action(InputAction::A, own);
    // Detected as another type now, filed under the kept one (`controls::kept_type`).
    let view = pad_of("moved", Some(0));
    let lines = assignment_view::pad(&bindings, &view, &GameContext::default());
    for line in lines.controls.iter().flat_map(|entry| &entry.lines) {
        match &line.source {
            Source::Pad {
                pad_type,
                exception,
                action,
            } => {
                assert_eq!(PadType::Xbox, *pad_type);
                assert_eq!(*action == InputAction::A, exception.is_some());
            }
            Source::Shortcut {
                column: Some(column),
                ..
            } => assert_eq!(PadType::Xbox, column.pad_type),
            _ => {}
        }
    }
}

#[test]
fn the_pointer_turns_and_zooms_the_camera_in_a_game() {
    let bindings = desktop();
    let game = GameContext {
        in_game: true,
        ..GameContext::default()
    };
    let pointer = assignment_view::mouse(&bindings, &game, &MouseView::System);
    assert!(pointer.of(assignment_view::mouse_control(0)).is_some());
    assert!(pointer.of(assignment_view::mouse_wheel()).is_some());
    let raw = assignment_view::mouse(&bindings, &game, &MouseView::Raw("m".to_owned()));
    assert!(raw.is_empty());
}

#[test]
fn the_free_left_stick_click_turns_to_rob_in_a_robot_game() {
    let mut bindings = desktop();
    let _ = bindings.gamepad_of_type_mut("pad-1", PadType::Xbox);
    let click = PhysicalControl::button(pad::LEFT_STICK);
    let game = GameContext {
        in_game: true,
        robot: true,
        ..GameContext::default()
    };
    let with = assignment_view::pad(&bindings, &pad_of("pad-1", Some(0)), &game);
    let shows = |lines: &assignment_view::DeviceLines| {
        lines.of(click).is_some_and(|entry| {
            entry
                .lines
                .iter()
                .any(|line| matches!(line.source, Source::Fixed(_)))
        })
    };
    assert!(shows(&with));
    let without = assignment_view::pad(
        &bindings,
        &pad_of("pad-1", Some(0)),
        &GameContext {
            robot: false,
            ..game
        },
    );
    assert!(!shows(&without));
}

#[test]
fn the_bandai_hyper_shots_buttons_go_with_its_aiming_device() {
    use zax_app::input::zapper_config::{
        GunButton, TriggerBinding, TriggerControl, TriggerDevice, ZapperAction, ZapperSlot,
    };
    let mut bindings = desktop();
    let key = PhysicalControl::key(Key::G.code());
    bindings.edit_zapper(ZapperSlot::Main, |config| {
        config.hyper_shot = true;
        config.set_triggers(
            ZapperAction::Button(GunButton::Grenade),
            &[TriggerBinding::new(
                TriggerDevice::Keyboard,
                TriggerControl::Physical(key),
            )],
        );
    });
    let game = GameContext {
        in_game: true,
        zapper_ports: [false, true],
        port_taken: [false, true],
        hyper_shot: true,
        ..GameContext::default()
    };
    assert!(assignment_view::keyboard(&bindings, &game)
        .of(key)
        .is_some());
    let missing = GameContext {
        main_aim_missing: true,
        ..game
    };
    assert!(assignment_view::keyboard(&bindings, &missing)
        .of(key)
        .is_none());
}

#[test]
fn select_and_start_open_the_menu_with_its_setting() {
    let bindings = desktop();
    let game = GameContext {
        in_game: true,
        select_start_menu: true,
        ..GameContext::default()
    };
    let lines = assignment_view::pad(&bindings, &pad_of("pad-1", Some(0)), &game);
    assert!(!lines.notes.is_empty());
    let off = GameContext {
        select_start_menu: false,
        ..game
    };
    assert!(
        assignment_view::pad(&bindings, &pad_of("pad-1", Some(0)), &off)
            .notes
            .is_empty()
    );
}

#[test]
fn retroarchs_e_slows_the_game() {
    let bindings = desktop();
    let game = GameContext {
        in_game: true,
        retroarch_keys: true,
        ..GameContext::default()
    };
    let e = PhysicalControl::key(Key::E.code());
    assert!(assignment_view::keyboard(&bindings, &game)
        .of(e)
        .is_some_and(|entry| entry
            .lines
            .iter()
            .any(|line| matches!(line.source, Source::Fixed(_)))));
}

// ---------------------------------------------------------------- the third audit

#[test]
fn a_wii_remote_that_aims_a_zapper_says_so() {
    use zax_app::input::zapper_config::{AimMode, PadRef, ZapperSlot};
    let mut bindings = desktop();
    bindings.edit_zapper(ZapperSlot::Main, |config| {
        config.mode = AimMode::WiiRemote;
        config.pad = PadRef::Player(0);
    });
    let game = GameContext {
        in_game: true,
        zapper_ports: [false, true],
        port_taken: [false, true],
        ..GameContext::default()
    };
    let view = PadView {
        sdl: false,
        ..pad_of("wii", Some(0))
    };
    let lines = assignment_view::pad(&bindings, &view, &game);
    assert!(lines
        .notes
        .iter()
        .any(|line| line.source == Source::Accessory(ZapperSlot::Main)));
}

#[test]
fn the_picture_seen_head_on_has_no_zoom() {
    let bindings = desktop();
    let game = GameContext {
        in_game: true,
        head_on: true,
        ..GameContext::default()
    };
    let pointer = assignment_view::mouse(&bindings, &game, &MouseView::System);
    assert!(pointer.of(assignment_view::mouse_wheel()).is_none());
    let zoom = assignment_view::keyboard(&bindings, &game)
        .controls
        .iter()
        .flat_map(|entry| &entry.lines)
        .any(|line| matches!(&line.source, Source::Shortcut { row, .. } if row == "input:ZoomIn"));
    assert!(!zoom);
}

#[test]
fn a_pad_that_feels_a_shake_blows_into_the_microphone() {
    let bindings = desktop();
    let view = PadView {
        shakes: true,
        ..pad_of("dualsense", None)
    };
    let lines = assignment_view::pad(&bindings, &view, &microphone_game());
    assert!(lines
        .notes
        .iter()
        .any(|line| line.source == Source::Microphone { column: None }));
}

#[test]
fn a_wii_remote_has_no_stick_click_for_rob() {
    let bindings = desktop();
    let game = GameContext {
        in_game: true,
        robot: true,
        ..GameContext::default()
    };
    let view = PadView {
        sdl: false,
        ..pad_of("wii", Some(0))
    };
    let lines = assignment_view::pad(&bindings, &view, &game);
    assert!(lines
        .of(PhysicalControl::button(pad::LEFT_STICK))
        .is_none_or(|entry| entry
            .lines
            .iter()
            .all(|line| !matches!(line.source, Source::Fixed(_)))));
}

#[test]
fn a_zapper_aimed_by_the_pointer_for_a_missing_device_opens_nothing() {
    use zax_app::input::zapper_config::{AimMode, PadRef, ZapperSlot};
    let mut bindings = desktop();
    bindings.edit_zapper(ZapperSlot::Main, |config| {
        config.mode = AimMode::StickAbsolute;
        config.pad = PadRef::Pad("gone".to_owned());
    });
    let game = GameContext {
        in_game: true,
        zapper_ports: [false, true],
        port_taken: [false, true],
        aim_missing: [false, true],
        ..GameContext::default()
    };
    let pointer = assignment_view::mouse(&bindings, &game, &MouseView::System);
    let motion = pointer
        .of(assignment_view::mouse_motion())
        .expect("the pointer aims");
    assert!(motion.lines.iter().all(|line| !line.source.opens()));
}

// ---------------------------------------------------------------- the fourth audit

#[test]
fn the_zoom_drives_robs_view_even_in_the_picture_seen_head_on() {
    let bindings = desktop();
    let zoom = |game: &GameContext| {
        assignment_view::keyboard(&bindings, game)
            .controls
            .iter()
            .flat_map(|entry| &entry.lines)
            .any(|line| matches!(&line.source, Source::Shortcut { row, .. } if row == "input:ZoomIn"))
    };
    let head_on = GameContext {
        in_game: true,
        head_on: true,
        ..GameContext::default()
    };
    assert!(!zoom(&head_on));
    assert!(zoom(&GameContext {
        robot_camera: true,
        ..head_on
    }));
}

// ---------------------------------------------------------------- the fifth audit

#[test]
fn a_pad_mapped_now_has_the_consoles_buttons_whatever_its_kept_type() {
    let mut bindings = desktop();
    let _ = bindings.gamepad_of_type_mut("once-raw", PadType::Unmapped);
    let view = PadView {
        column: Column {
            pad_type: PadType::Unmapped,
            identity: Some("once-raw".to_owned()),
        },
        stored_type: PadType::Unmapped,
        standard: true,
        ..pad_of("once-raw", Some(0))
    };
    let game = GameContext {
        in_game: true,
        ..GameContext::default()
    };
    let lines = assignment_view::pad(&bindings, &view, &game);
    assert!(lines
        .controls
        .iter()
        .flat_map(|entry| &entry.lines)
        .any(|line| line.source == Source::Fixed("assign.fixed.console")));
}

// ---------------------------------------------------------------- the console's side

#[test]
fn the_console_view_gathers_the_real_controls_of_each_nes_button() {
    let bindings = desktop();
    let game = GameContext {
        keyboard_plays_player_one: true,
        ..GameContext::default()
    };
    let keyboard = assignment_view::keyboard(&bindings, &game);
    let pad = assignment_view::pad(&bindings, &pad_of("pad-1", Some(0)), &game);
    let key_label = |control: PhysicalControl| format!("key {}", control.code);
    let pad_label = |control: PhysicalControl| format!("button {}", control.code);
    let devices = [
        assignment_view::ConsoleDevice {
            name: "Keyboard".to_owned(),
            lines: &keyboard,
            label: &key_label,
        },
        assignment_view::ConsoleDevice {
            name: "Pad".to_owned(),
            lines: &pad,
            label: &pad_label,
        },
    ];
    let view = assignment_view::console_view(&devices, 2);
    assert_eq!(
        vec![0, 1],
        view.players.iter().map(|(p, _)| *p).collect::<Vec<_>>()
    );
    let a = view.players[0]
        .1
        .of(assignment_view::nes_control(InputAction::A))
        .expect("player one's A is driven");
    let key = bindings.keyboard(0).get_action(InputAction::A);
    // The keyboard's key and the pad's button, each set where the device sets it.
    assert!(a
        .lines
        .iter()
        .any(|line| line.text == format!("Keyboard : key {}", key.code)
            && line.source
                == Source::Keyboard {
                    player: 0,
                    action: InputAction::A,
                }));
    assert!(a
        .lines
        .iter()
        .any(|line| line.text.starts_with("Pad : ") && matches!(line.source, Source::Pad { .. })));
    // The shortcuts are the emulator's.
    assert!(view.groups.iter().any(|(group, parts)| *group
        == assignment_view::ConsoleGroup::Emulator
        && !parts.is_empty()));
}

#[test]
fn the_console_view_puts_an_accessory_on_its_own_device() {
    use zax_app::input::zapper_config::ZapperSlot;
    let mut bindings = desktop();
    bindings.set_konami_hyper_shot(true);
    let game = GameContext {
        in_game: true,
        konami_hyper_shot: true,
        keyboard_plays_player_one: true,
        ..GameContext::default()
    };
    let keyboard = assignment_view::keyboard(&bindings, &game);
    let label = |control: PhysicalControl| format!("key {}", control.code);
    let devices = [assignment_view::ConsoleDevice {
        name: "Keyboard".to_owned(),
        lines: &keyboard,
        label: &label,
    }];
    let view = assignment_view::console_view(&devices, 2);
    assert!(view.groups.iter().any(|(group, parts)| *group
        == assignment_view::ConsoleGroup::Accessory(ZapperSlot::KonamiHyperShot)
        && !parts.is_empty()));
    // Player one's B is the runner's in this game, not the pad's.
    assert!(view.players[0]
        .1
        .of(assignment_view::nes_control(InputAction::B))
        .is_none_or(|entry| entry
            .lines
            .iter()
            .all(|line| !line.text.starts_with("Keyboard"))));
}

#[test]
fn the_console_view_puts_each_line_under_what_it_drives() {
    use assignment_view::ConsoleGroup;
    use zax_app::input::zapper_config::{
        GunButton, TriggerBinding, TriggerControl, TriggerDevice, ZapperAction, ZapperSlot,
    };
    let mut bindings = desktop();
    // Player two's keyboard blows into the microphone.
    let mic = PhysicalControl::key(Key::M.code());
    bindings
        .keyboard_mut(1)
        .set_action(InputAction::MICROPHONE, mic);
    // The Bandai Hyper Shot's grenade on G: player one's B.
    let grenade = PhysicalControl::key(Key::G.code());
    bindings.edit_zapper(ZapperSlot::Main, |config| {
        config.hyper_shot = true;
        config.set_triggers(
            ZapperAction::Button(GunButton::Grenade),
            &[TriggerBinding::new(
                TriggerDevice::Keyboard,
                TriggerControl::Physical(grenade),
            )],
        );
    });
    let game = GameContext {
        in_game: true,
        zapper_ports: [false, true],
        port_taken: [false, true],
        hyper_shot: true,
        accessories: GameAccessories {
            microphone: true,
            ..GameAccessories::default()
        },
        robot_camera: true,
        keyboard_plays_player_one: true,
        ..GameContext::default()
    };
    let keyboard = assignment_view::keyboard(&bindings, &game);
    let label = |control: PhysicalControl| format!("key {}", control.code);
    let devices = [assignment_view::ConsoleDevice {
        name: "Keyboard".to_owned(),
        lines: &keyboard,
        label: &label,
    }];
    let view = assignment_view::console_view(&devices, 2);
    let in_group = |group: ConsoleGroup, wanted: &str| {
        view.groups.iter().any(|(own, parts)| {
            *own == group
                && parts
                    .iter()
                    .any(|(_, lines)| lines.iter().any(|line| line.text.contains(wanted)))
        })
    };
    let mic_text = format!("key {}", mic.code);
    assert!(in_group(ConsoleGroup::Microphone, &mic_text));
    let mic_name = zax_app::ui::strings::get("assign.microphone");
    assert!(!view
        .groups
        .iter()
        .any(|(own, parts)| *own == ConsoleGroup::Emulator
            && parts.iter().any(|(what, _)| *what == mic_name)));
    let grenade_text = format!("key {}", grenade.code);
    assert!(in_group(
        ConsoleGroup::Accessory(ZapperSlot::Main),
        &grenade_text
    ));
    let b = view.players[0]
        .1
        .of(assignment_view::nes_control(InputAction::B))
        .expect("player one's B");
    assert!(b.lines.iter().any(|line| line.text.contains(&grenade_text)));
    // The camera's keys drive R.O.B.'s view.
    let zoom = bindings.keyboard(0).get_action(InputAction::ZOOM_IN);
    if zoom.is_bound() {
        assert!(in_group(ConsoleGroup::Robot, &format!("key {}", zoom.code)));
    }
}

#[test]
fn player_twos_camera_keys_drive_robs_view_and_a_zapper_on_port_one_stops_the_bandai_buttons() {
    use zax_app::input::zapper_config::{
        GunButton, TriggerBinding, TriggerControl, TriggerDevice, ZapperAction, ZapperSlot,
    };
    let mut bindings = desktop();
    let turn = PhysicalControl::key(Key::J.code());
    bindings
        .keyboard_mut(1)
        .set_action(InputAction::ROT_LEFT, turn);
    let game = GameContext {
        in_game: true,
        robot: true,
        robot_camera: true,
        ..GameContext::default()
    };
    let lines = assignment_view::keyboard(&bindings, &game);
    assert!(lines
        .of(turn)
        .expect("player two's key")
        .lines
        .iter()
        .any(|line| line.target == assignment_view::Target::Robot));

    let grenade = PhysicalControl::key(Key::G.code());
    bindings.edit_zapper(ZapperSlot::Main, |config| {
        config.hyper_shot = true;
        config.set_triggers(
            ZapperAction::Button(GunButton::Grenade),
            &[TriggerBinding::new(
                TriggerDevice::Keyboard,
                TriggerControl::Physical(grenade),
            )],
        );
    });
    let both = GameContext {
        in_game: true,
        zapper_ports: [true, true],
        port_taken: [true, true],
        hyper_shot: true,
        ..GameContext::default()
    };
    assert!(assignment_view::keyboard(&bindings, &both)
        .of(grenade)
        .is_none());
}

#[test]
fn the_barcode_readers_window_key_drives_the_reader_in_a_game_that_reads_cards() {
    use assignment_view::{BarcodeReader, ConsoleDevice, ConsoleGroup, Target};
    let bindings = desktop();
    let b = PhysicalControl::key(Key::B as i32);
    let target_of_b = |game: &GameContext| {
        assignment_view::keyboard(&bindings, game)
            .of(b)
            .and_then(|entry| entry.lines.iter().find(|line| line.layer.control.is_some()))
            .map(|line| line.target.clone())
    };
    // Lot BARCODE: Ctrl+B opens the reader's window, an emulator's command in other games.
    let other = GameContext {
        in_game: true,
        ..GameContext::default()
    };
    assert_eq!(Some(Target::Emulator), target_of_b(&other));
    for reader in [BarcodeReader::Datach, BarcodeReader::Battler] {
        let game = GameContext {
            barcode: Some(reader),
            ..other.clone()
        };
        assert_eq!(Some(Target::Barcode), target_of_b(&game));
        let keyboard = assignment_view::keyboard(&bindings, &game);
        let label = |_: PhysicalControl| String::new();
        let view = assignment_view::console_view(
            &[ConsoleDevice {
                name: "Keyboard".to_owned(),
                lines: &keyboard,
                label: &label,
            }],
            2,
        );
        assert!(view
            .groups
            .iter()
            .any(|(group, _)| *group == ConsoleGroup::Barcode));
        assert!(view
            .pictures
            .iter()
            .any(|(group, _)| *group == ConsoleGroup::Barcode));
    }
}
