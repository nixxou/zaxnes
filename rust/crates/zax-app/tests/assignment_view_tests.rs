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
    // Every shortcut the paddle moves is shown on its control, with the layer.
    let table = assignment_view::pad_table(&bindings, &view, &game);
    for row in &table.rows {
        for binding in row.pad.iter().filter(|binding| binding.moved) {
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
    assert!(left
        .lines
        .iter()
        .any(|line| matches!(&line.source, Source::Shortcut(id) if id.contains("RotLeft"))));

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
        .all(|line| matches!(line.source, Source::Shortcut(_))));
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
