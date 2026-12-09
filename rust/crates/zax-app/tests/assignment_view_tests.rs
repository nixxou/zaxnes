//! The "Visualiser" window's data (owner request, 2026-12-09): what each control of a device
//! does, layer by layer, globally and as the game in play computes it.
#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)] // test code

use zax_app::input::input_action::InputAction;
use zax_app::input::InputBindings;
use zax_app::ui::assignment_view::{self, GameContext, MouseView, Origin, PadView};
use zax_app::ui::controls::shortcuts::{Column, GameAccessories};
use zax_platform::input::{standard_gamepad as pad, PadType, PhysicalControl};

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
        .any(|line| line.layer.is_none() && line.origin == Origin::Global));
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
        assert!(first.layer.is_none());
        assert_eq!(first.origin, Origin::Game);
    }
    // Every shortcut the paddle moves is shown on its control, with the layer.
    let table = assignment_view::pad_table(&bindings, &view, &game);
    for row in &table.rows {
        for binding in row.pad.iter().filter(|binding| binding.moved) {
            let entry = lines
                .of(binding.control)
                .expect("a moved shortcut has a line");
            assert!(entry.lines.iter().any(|line| line.layer.is_some()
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
