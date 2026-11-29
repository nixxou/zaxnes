//! The handheld interface over a real host: the presses of a gamepad launch games, open the
//! in-game menu, carry out its rows, change the options and quit with the combination.

#![allow(clippy::expect_used, clippy::unwrap_used)] // test code

mod common;
mod ui_harness;

use std::path::PathBuf;

use common::SyntheticRom;
use ui_harness::bundle_support::synthetic_bundle::{self, SyntheticBundleOptions};
use ui_harness::{ImGuiHarness, UiHarness};
use zax_app::emulation::emulation_state::EmulationState;
use zax_app::persistence::app_settings::{AppSettings as _, AppSettingsMut as _};
use zax_app::ui::handheld::hacks::HacksView;
use zax_app::ui::handheld::pad::{PadButton, PadState};
use zax_app::ui::handheld::states::StatesMode;
use zax_app::ui::handheld::{HandheldUi, Screen};
use zax_app::ui::zax_ui::UiFrame;
use zax_settings::catalogue::SettingId;
use zax_settings::values::SettingValue;

/// A harness whose ROM folder holds the given files.
fn start(titles: &[&str], roms: &[&str]) -> (UiHarness, HandheldUi) {
    let harness = UiHarness::new(titles);
    let folder: PathBuf = harness.root.path().join("roms");
    std::fs::create_dir_all(&folder).unwrap();
    for rom in roms {
        std::fs::write(folder.join(rom), SyntheticRom::counter()).unwrap();
    }
    let handheld = HandheldUi::new(&harness.host, folder, 480.0);
    (harness, handheld)
}

/// One frame in which `buttons` go down together, then up.
fn press(harness: &mut UiHarness, handheld: &mut HandheldUi, buttons: &[PadButton]) {
    let mut pad = PadState::new();
    for button in buttons {
        pad.set(*button, true);
    }
    frame(harness, handheld, &pad, 1.0 / 60.0);
}

fn frame(harness: &mut UiHarness, handheld: &mut HandheldUi, pad: &PadState, seconds: f32) {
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
            real_seconds: seconds,
            frames_per_second: 60.0,
            profile_line: "",
        },
    );
    harness.host.set_modal_window_open(handheld.is_modal());
    harness.pump();
    harness.settle();
}

fn tap(harness: &mut UiHarness, handheld: &mut HandheldUi, button: PadButton) {
    press(harness, handheld, &[button]);
}

/// Plays the first game of the list and opens the in-game menu.
fn play(harness: &mut UiHarness, handheld: &mut HandheldUi) {
    tap(harness, handheld, PadButton::A);
    // The frame that follows the game, then the menu button.
    press(harness, handheld, &[]);
    tap(harness, handheld, PadButton::Menu);
    assert_eq!(Screen::Overlay, handheld.screen());
}

#[test]
fn the_list_shows_the_roms_in_order_with_the_profile_that_matches_by_name() {
    let (harness, handheld) = start(
        &["Castle Quest"],
        &["Zed.nes", "Castle Quest (U).nes", "x.txt"],
    );
    let entries = handheld.roms().entries();
    let names: Vec<&str> = entries.iter().map(|entry| entry.name.as_str()).collect();
    assert_eq!(["Castle Quest (U)", "Zed"], names.as_slice());
    assert_eq!(
        Some("Castle Quest"),
        entries[0]
            .profile
            .as_ref()
            .map(|profile| profile.title.as_str())
    );
    assert!(entries[1].profile.is_none());
    drop(harness);
}

#[test]
fn a_plays_the_game_in_2d_and_the_screen_gives_way_to_it() {
    let (mut harness, mut handheld) = start(&[], &["Game.nes"]);
    assert!(handheld.is_modal());
    tap(&mut harness, &mut handheld, PadButton::A);
    assert_eq!(Some("2d"), harness.host.current_game_id());
    // The next frame sees the game and steps aside.
    press(&mut harness, &mut handheld, &[]);
    assert_eq!(Screen::InGame, handheld.screen());
    assert!(!handheld.is_modal());
    assert_eq!(EmulationState::Running, harness.host.state());
}

#[test]
fn the_2d_picture_is_seen_head_on_and_leaves_the_camera_alone() {
    // The profiles of the harness hold no pattern: the game shows in 2D from the start, head on
    // (owner request: always from the front, filling the height).
    let (mut harness, mut handheld) = start(&["Castle Quest"], &["Castle Quest.nes"]);
    tap(&mut harness, &mut handheld, PadButton::A);
    press(&mut harness, &mut handheld, &[]);
    assert_eq!(Screen::InGame, handheld.screen());
    assert!(harness.host.showing_two_dimensional());
    assert!(harness.host.scene().picture_head_on);
    let camera = *harness.host.scene().camera.current();

    // Y held for most of a second: still 2D, head on.
    let mut held = PadState::new();
    held.set(PadButton::Y, true);
    for _ in 0..8 {
        frame(&mut harness, &mut handheld, &held, 0.1);
    }
    press(&mut harness, &mut handheld, &[]);
    assert!(harness.host.showing_two_dimensional());
    assert!(harness.host.scene().picture_head_on);
    assert_eq!(camera, *harness.host.scene().camera.current());

    // Leaving the 2D mode (here, the game) puts the camera back in charge.
    tap(&mut harness, &mut handheld, PadButton::Menu);
    for _ in 0..9 {
        tap(&mut harness, &mut handheld, PadButton::Down);
    }
    tap(&mut harness, &mut handheld, PadButton::A); // quit to the ROM list
    press(&mut harness, &mut handheld, &[]);
    assert!(!harness.host.showing_two_dimensional());
    assert!(!harness.host.scene().picture_head_on);
}

#[test]
fn x_chooses_the_profile_and_a_plays_with_it() {
    let (mut harness, mut handheld) = start(&["Castle Quest"], &["Castle Quest.nes"]);
    tap(&mut harness, &mut handheld, PadButton::X);
    assert_eq!(Screen::Profiles, handheld.screen());
    // The matching profile comes first: choosing it goes back to the list without playing
    // (owner request), and A plays with it from there.
    tap(&mut harness, &mut handheld, PadButton::A);
    assert_eq!(Screen::Home, handheld.screen());
    assert_eq!(None, harness.host.current_game_id());
    tap(&mut harness, &mut handheld, PadButton::A);
    assert_eq!(Some("g0"), harness.host.current_game_id());
    press(&mut harness, &mut handheld, &[]);
    assert_eq!(Screen::InGame, handheld.screen());
}

#[test]
fn b_leaves_the_profiles_without_playing() {
    let (mut harness, mut handheld) = start(&["Castle Quest"], &["Castle Quest.nes"]);
    tap(&mut harness, &mut handheld, PadButton::X);
    tap(&mut harness, &mut handheld, PadButton::B);
    assert_eq!(Screen::Home, handheld.screen());
    assert_eq!(None, harness.host.current_game_id());
}

#[test]
fn the_menu_button_pauses_and_b_resumes() {
    let (mut harness, mut handheld) = start(&[], &["Game.nes"]);
    play(&mut harness, &mut handheld);
    assert_eq!(EmulationState::Paused, harness.host.state());
    tap(&mut harness, &mut handheld, PadButton::B);
    assert_eq!(Screen::InGame, handheld.screen());
    assert_eq!(EmulationState::Running, harness.host.state());
}

#[test]
fn save_state_writes_the_chosen_slot_and_the_game_goes_on() {
    let (mut harness, mut handheld) = start(&[], &["Game.nes"]);
    play(&mut harness, &mut handheld);
    tap(&mut harness, &mut handheld, PadButton::Down); // save state
    tap(&mut harness, &mut handheld, PadButton::Right); // slot 2
                                                        // A opens the slots on the one the menu showed; A again saves there.
    tap(&mut harness, &mut handheld, PadButton::A);
    assert_eq!(Screen::States, handheld.screen());
    assert_eq!(StatesMode::Save, handheld.states().mode());
    assert_eq!(Some(2), handheld.states().slot());
    tap(&mut harness, &mut handheld, PadButton::A);
    harness.settle();
    assert!(harness.host.slots.is_occupied("2"));
    assert_eq!(Screen::InGame, handheld.screen());
    assert_eq!(EmulationState::Running, harness.host.state());
}

#[test]
fn the_load_screen_loads_a_state_and_leaves_an_empty_slot_alone() {
    let (mut harness, mut handheld) = start(&[], &["Game.nes"]);
    play(&mut harness, &mut handheld);
    tap(&mut harness, &mut handheld, PadButton::Down); // save state
    tap(&mut harness, &mut handheld, PadButton::A);
    tap(&mut harness, &mut handheld, PadButton::A); // saves in slot 1
    harness.settle();
    assert!(harness.host.slots.is_occupied("1"));

    tap(&mut harness, &mut handheld, PadButton::Menu);
    tap(&mut harness, &mut handheld, PadButton::Down);
    tap(&mut harness, &mut handheld, PadButton::Down); // load state
    tap(&mut harness, &mut handheld, PadButton::A);
    assert_eq!(Screen::States, handheld.screen());
    assert_eq!(StatesMode::Load, handheld.states().mode());
    // Slot 2 is empty: A loads nothing and the screen stays.
    tap(&mut harness, &mut handheld, PadButton::Down);
    tap(&mut harness, &mut handheld, PadButton::A);
    assert_eq!(Screen::States, handheld.screen());
    // B goes back to the menu; the load of slot 1 resumes the game.
    tap(&mut harness, &mut handheld, PadButton::B);
    assert_eq!(Screen::Overlay, handheld.screen());
    tap(&mut harness, &mut handheld, PadButton::A);
    tap(&mut harness, &mut handheld, PadButton::A);
    harness.settle();
    assert_eq!(Screen::InGame, handheld.screen());
    assert_eq!(EmulationState::Running, harness.host.state());
}

#[test]
fn quit_to_the_rom_list_stops_the_game() {
    let (mut harness, mut handheld) = start(&[], &["Game.nes"]);
    play(&mut harness, &mut handheld);
    // Quit to ROM list is the tenth row (no Rewind row on the handheld; Widescreen, Hacks and
    // Cheats before it).
    for _ in 0..9 {
        tap(&mut harness, &mut handheld, PadButton::Down);
    }
    tap(&mut harness, &mut handheld, PadButton::A);
    harness.settle();
    assert_eq!(Screen::Home, handheld.screen());
    assert_eq!(None, harness.host.current_game_id());
    // Lot LAUNCH-OUTSIDE: the game left is in its auto slot, which it offers once played again.
    play(&mut harness, &mut handheld);
    assert!(harness.host.slots.is_occupied("auto"));
    assert!(harness.host.slot_state_file("auto").is_file());
}

#[test]
fn exit_to_the_launcher_quits_the_application() {
    let (mut harness, mut handheld) = start(&[], &["Game.nes"]);
    play(&mut harness, &mut handheld);
    tap(&mut harness, &mut handheld, PadButton::Up); // wraps to the last row
    tap(&mut harness, &mut handheld, PadButton::A);
    // Released at once, it quits (held, the program restarts: owner request, 2026-11-29).
    press(&mut harness, &mut handheld, &[]);
    harness.settle();
    assert!(harness.host.quit_requested());
    assert!(!zax_app::restart::requested());
}

#[test]
fn the_exit_combination_ends_with_the_settings_and_the_slot_index_written() {
    let (mut harness, mut handheld) = start(&[], &["Game.nes"]);
    play(&mut harness, &mut handheld);
    harness
        .host
        .update_settings(|model| model.set_show_fps(true));
    harness.settle();
    let mut pad = PadState::new();
    pad.set(PadButton::Select, true);
    pad.set(PadButton::Start, true);
    for _ in 0..12 {
        frame(&mut harness, &mut handheld, &pad, 0.1);
    }
    harness.settle();
    assert!(harness.host.quit_requested());
    // What the application does once the loop sees the quit request (`Running::finish`).
    harness.host.shutdown();
    let written = std::fs::read_to_string(&harness.paths.settings_file).unwrap();
    assert!(written.contains("show_fps"), "{written}");
}

#[test]
fn select_and_start_held_for_a_second_quit_and_a_tap_does_not() {
    let (mut harness, mut handheld) = start(&[], &["Game.nes"]);
    let mut pad = PadState::new();
    pad.set(PadButton::Select, true);
    pad.set(PadButton::Start, true);
    frame(&mut harness, &mut handheld, &pad, 0.3);
    pad.set(PadButton::Select, false);
    frame(&mut harness, &mut handheld, &pad, 0.016);
    assert!(!harness.host.quit_requested());

    pad.set(PadButton::Select, true);
    for _ in 0..12 {
        frame(&mut harness, &mut handheld, &pad, 0.1);
    }
    assert!(harness.host.quit_requested());
}

#[test]
fn the_options_change_the_settings_of_the_host() {
    let (mut harness, mut handheld) = start(&[], &["Game.nes"]);
    // Lot REWRITE-UI: the advanced mode, whose main page this walk follows.
    harness.host.update_settings(|settings| {
        settings.set(SettingId::UiOptionsAdvanced, SettingValue::Bool(true));
    });
    tap(&mut harness, &mut handheld, PadButton::Y);
    assert_eq!(Screen::Options, handheld.screen());
    // Mode, preset, preset page, language, then the volume.
    for _ in 0..4 {
        tap(&mut harness, &mut handheld, PadButton::Down);
    }
    tap(&mut harness, &mut handheld, PadButton::Left);
    assert!((harness.host.settings().volume() - 0.9).abs() < 1.0e-6);
    for _ in 0..4 {
        // widescreen, region, display, 2D picture (owner request, 2026-11-28)
        tap(&mut harness, &mut handheld, PadButton::Down);
    }
    tap(&mut harness, &mut handheld, PadButton::A);
    // A build without Vulkan has neither the rendering's row nor the shaders' page.
    let rows = if cfg!(feature = "wgpu") { 8 } else { 6 };
    for _ in 0..rows {
        // its own advanced mode, the rendering, the scaling, the fill, the scanlines, the
        // shaders, the pixel aspect, the HD pack, then the overscan
        tap(&mut harness, &mut handheld, PadButton::Down);
    }
    // The overscan's own screen: the NTSC preset first (lot SCALING), then the NTSC top.
    tap(&mut harness, &mut handheld, PadButton::A);
    assert_eq!(Screen::Overscan, handheld.screen());
    tap(&mut harness, &mut handheld, PadButton::Down);
    tap(&mut harness, &mut handheld, PadButton::Right);
    assert_eq!(
        9,
        harness
            .host
            .settings()
            .get(SettingId::VideoOverscanNtscTop)
            .as_int()
    );
    tap(&mut harness, &mut handheld, PadButton::B);
    assert_eq!(Screen::Options, handheld.screen());
    // Back to the main page, on the 2D picture's row: the signal, the widescreen, the 3D
    // rendering, the audio and the emulation come before the optimisations.
    tap(&mut harness, &mut handheld, PadButton::B);
    for _ in 0..6 {
        tap(&mut harness, &mut handheld, PadButton::Down);
    }
    // The optimizations page, on its frame cap row.
    tap(&mut harness, &mut handheld, PadButton::A);
    tap(&mut harness, &mut handheld, PadButton::A);
    assert_eq!(2, harness.host.settings().vsync());
    tap(&mut harness, &mut handheld, PadButton::B);
    assert_eq!(Screen::Options, handheld.screen());
    tap(&mut harness, &mut handheld, PadButton::B);
    assert_eq!(Screen::Home, handheld.screen());
}

#[test]
fn the_options_of_a_game_hold_only_what_changes_and_play_with_it() {
    let (mut harness, mut handheld) = start(&[], &["Game.nes", "Other.nes"]);
    let rom = harness.root.path().join("roms").join("Game.nes");
    let rom = rom.to_string_lossy().into_owned();
    let shadows = harness.host.settings().shadow();
    tap(&mut harness, &mut handheld, PadButton::Select);
    assert_eq!(Screen::GameOptions, handheld.screen());
    // Reset row, volume, render scale, shadows.
    for _ in 0..3 {
        tap(&mut harness, &mut handheld, PadButton::Down);
    }
    tap(&mut harness, &mut handheld, PadButton::A);
    assert_eq!(
        harness.host.game_options(&rom),
        [(SettingId::RenderShadow, SettingValue::Bool(!shadows))]
    );
    assert_eq!(
        shadows,
        harness.host.settings().shadow(),
        "the global value stays"
    );
    tap(&mut harness, &mut handheld, PadButton::B);
    assert_eq!(Screen::Home, handheld.screen());

    // The game plays with it, and the end of the game gives the global value back.
    tap(&mut harness, &mut handheld, PadButton::A);
    press(&mut harness, &mut handheld, &[]);
    assert_eq!(Screen::InGame, handheld.screen());
    assert_eq!(!shadows, harness.host.settings().shadow());
    tap(&mut harness, &mut handheld, PadButton::Menu);
    for _ in 0..9 {
        tap(&mut harness, &mut handheld, PadButton::Down);
    }
    tap(&mut harness, &mut handheld, PadButton::A); // quit to the ROM list
    press(&mut harness, &mut handheld, &[]);
    assert_eq!(Screen::Home, handheld.screen());
    assert_eq!(shadows, harness.host.settings().shadow());

    // X puts everything back.
    tap(&mut harness, &mut handheld, PadButton::Select);
    tap(&mut harness, &mut handheld, PadButton::X);
    assert_eq!(0, harness.host.game_options(&rom).len());
}

#[test]
fn the_options_of_the_menu_go_back_to_the_menu() {
    let (mut harness, mut handheld) = start(&[], &["Game.nes"]);
    play(&mut harness, &mut handheld);
    // Options is the sixth row (no Rewind row on the handheld).
    for _ in 0..5 {
        tap(&mut harness, &mut handheld, PadButton::Down);
    }
    tap(&mut harness, &mut handheld, PadButton::A);
    assert_eq!(Screen::Options, handheld.screen());
    tap(&mut harness, &mut handheld, PadButton::B);
    assert_eq!(Screen::Overlay, handheld.screen());
}

#[test]
fn select_and_start_tapped_open_the_menu_only_when_the_setting_says_so() {
    let (mut harness, mut handheld) = start(&[], &["Game.nes"]);
    tap(&mut harness, &mut handheld, PadButton::A);
    press(&mut harness, &mut handheld, &[]);
    assert_eq!(Screen::InGame, handheld.screen());
    let tap_combo = |harness: &mut UiHarness, handheld: &mut HandheldUi| {
        let mut pad = PadState::new();
        pad.set(PadButton::Select, true);
        pad.set(PadButton::Start, true);
        frame(harness, handheld, &pad, 0.2);
        frame(harness, handheld, &PadState::new(), 0.016);
    };
    tap_combo(&mut harness, &mut handheld);
    assert_eq!(Screen::InGame, handheld.screen(), "off by default");
    harness.host.update_settings(|settings| {
        settings.set(
            zax_settings::catalogue::SettingId::InputEmulatedMenuButton,
            true,
        );
    });
    tap_combo(&mut harness, &mut handheld);
    assert_eq!(Screen::Overlay, handheld.screen());
}

#[test]
fn every_screen_draws_at_the_three_sizes_of_the_devices() {
    let (mut harness, mut handheld) = start(&["Castle Quest"], &["Castle Quest.nes", "Zed.nes"]);
    let mut imgui = ImGuiHarness::new();
    for size in [[640.0, 480.0], [720.0, 480.0], [720.0, 720.0]] {
        imgui.context_mut().io_mut().display_size = size;
        for screen in [
            Screen::Home,
            Screen::Profiles,
            Screen::Options,
            Screen::GameOptions,
            Screen::Controls,
            Screen::Overlay,
            Screen::InGame,
        ] {
            handheld.arrange_for_capture(screen);
            let UiHarness {
                host, input, pads, ..
            } = &mut harness;
            let frame = UiFrame {
                host,
                input,
                hub: pads,
                real_seconds: 1.0 / 60.0,
                frames_per_second: 60.0,
                profile_line: "",
            };
            imgui.frame(|ui| handheld.draw(ui, &frame));
            assert_eq!(screen, handheld.screen());
        }
    }
}

/// The shortcuts of the desktop (Ctrl+S, Ctrl+L) open the state screens over the game, which
/// pauses; going back resumes it. Leaving the console mode closes a menu left open and the game
/// goes on.
#[test]
fn the_state_screens_open_over_the_game_and_the_desktop_takes_the_game_back() {
    let (mut harness, mut handheld) = start(&[], &["Game.nes"]);
    assert!(
        !handheld.open_states(StatesMode::Load, &mut harness.host),
        "no game"
    );
    tap(&mut harness, &mut handheld, PadButton::A);
    press(&mut harness, &mut handheld, &[]);
    assert_eq!(Screen::InGame, handheld.screen());

    assert!(handheld.open_states(StatesMode::Save, &mut harness.host));
    press(&mut harness, &mut handheld, &[]);
    assert_eq!(Screen::States, handheld.screen());
    assert_eq!(StatesMode::Save, handheld.states().mode());
    assert_eq!(EmulationState::Paused, harness.host.state());
    tap(&mut harness, &mut handheld, PadButton::B);
    assert_eq!(Screen::InGame, handheld.screen());
    assert_eq!(EmulationState::Running, harness.host.state());

    tap(&mut harness, &mut handheld, PadButton::Menu);
    assert_eq!(Screen::Overlay, handheld.screen());
    handheld.leave_for_desktop(&mut harness.host);
    harness.pump();
    harness.settle();
    assert_eq!(Screen::InGame, handheld.screen());
    assert_eq!(EmulationState::Running, harness.host.state());
}

/// A ROM folder chosen in the options: the list shows its games from then on.
#[test]
fn another_rom_folder_lists_its_games() {
    let (harness, mut handheld) = start(&[], &["Old.nes"]);
    let other = harness.root.path().join("other");
    std::fs::create_dir_all(&other).unwrap();
    std::fs::write(other.join("New.nes"), SyntheticRom::counter()).unwrap();
    handheld.set_roms_directory(&harness.host, other.clone());
    assert_eq!(other.as_path(), handheld.roms_directory());
    let names: Vec<&str> = handheld
        .roms()
        .entries()
        .iter()
        .map(|entry| entry.name.as_str())
        .collect();
    assert_eq!(["New"], names.as_slice());
}

/// The hacks of a game (Rust-only, owner request) open from the list (Start), from the game's
/// options (their last row) and from the in-game menu; B goes back where they came from. A game
/// no hack is made for has none to show, and its list entry no [W].
#[test]
fn the_hacks_open_from_the_list_the_game_options_and_the_menu() {
    let (mut harness, mut handheld) = start(&[], &["Game.nes"]);
    assert!(!handheld.roms().entries()[0].widescreen);
    // The list reads no file: the ROM is studied when its hacks open.
    assert!(handheld.roms().entries()[0].crc.is_none());

    tap(&mut harness, &mut handheld, PadButton::R1);
    assert_eq!(Screen::Hacks, handheld.screen());
    assert_eq!(0, handheld.hacks().unwrap().rows().len());
    assert!(handheld.roms().entries()[0].crc.is_some());
    assert!(!handheld.roms().entries()[0].widescreen);
    tap(&mut harness, &mut handheld, PadButton::B);
    assert_eq!(Screen::Home, handheld.screen());

    tap(&mut harness, &mut handheld, PadButton::Select);
    tap(&mut harness, &mut handheld, PadButton::Up);
    tap(&mut harness, &mut handheld, PadButton::A);
    assert_eq!(Screen::Hacks, handheld.screen());
    tap(&mut harness, &mut handheld, PadButton::B);
    assert_eq!(Screen::GameOptions, handheld.screen());
    tap(&mut harness, &mut handheld, PadButton::B);
    assert_eq!(Screen::Home, handheld.screen());

    // The in-game menu (owner request): the hacks, the aids alone, then the widescreen.
    play(&mut harness, &mut handheld);
    for _ in 0..7 {
        tap(&mut harness, &mut handheld, PadButton::Down);
    }
    tap(&mut harness, &mut handheld, PadButton::A);
    assert_eq!(Screen::Hacks, handheld.screen());
    assert_eq!(HacksView::Aids, handheld.hacks().unwrap().view());
    tap(&mut harness, &mut handheld, PadButton::B);
    assert_eq!(Screen::Overlay, handheld.screen());
    // A on the widescreen let go at once turns it on, again off.
    tap(&mut harness, &mut handheld, PadButton::Up);
    let widescreen = |harness: &UiHarness| {
        harness
            .host
            .settings()
            .get(SettingId::VideoWidescreen)
            .as_int()
            != 0
    };
    let before = widescreen(&harness);
    tap(&mut harness, &mut handheld, PadButton::A);
    press(&mut harness, &mut handheld, &[]);
    assert_eq!(Screen::Overlay, handheld.screen());
    assert_ne!(before, widescreen(&harness));
    tap(&mut harness, &mut handheld, PadButton::A);
    press(&mut harness, &mut handheld, &[]);
    assert_eq!(before, widescreen(&harness));
    // A held shows its settings.
    let mut held = PadState::new();
    held.set(PadButton::A, true);
    for _ in 0..6 {
        frame(&mut harness, &mut handheld, &held, 0.1);
        // Held, not pressed again.
        held.end_frame();
    }
    assert_eq!(Screen::Hacks, handheld.screen());
    assert_eq!(HacksView::Widescreen, handheld.hacks().unwrap().view());
    assert_eq!(before, widescreen(&harness));
}

/// The options of a game saved from their screen keep its hacks, which are not theirs: the
/// widescreen of the game stays.
#[test]
fn the_game_options_keep_the_hacks_of_the_game() {
    let (mut harness, mut handheld) = start(&[], &["Game.nes"]);
    let rom = harness.root.path().join("roms").join("Game.nes");
    let rom = rom.to_string_lossy().into_owned();
    let widescreen = (SettingId::VideoWidescreen, SettingValue::Enum(4));
    harness
        .host
        .set_game_options(&rom, vec![widescreen.clone()]);
    tap(&mut harness, &mut handheld, PadButton::Select);
    for _ in 0..3 {
        tap(&mut harness, &mut handheld, PadButton::Down);
    }
    tap(&mut harness, &mut handheld, PadButton::A); // the shadows
    let options = harness.host.game_options(&rom);
    assert!(options.contains(&widescreen));
    assert_eq!(2, options.len());
    // Putting every option back leaves the hacks.
    tap(&mut harness, &mut handheld, PadButton::X);
    assert_eq!(vec![widescreen], harness.host.game_options(&rom));
}

/// RO-3 §2: the advanced options of a game, on the console. Their row of the main screen opens
/// the hub, the hub opens *Display*, a value set there is the game's own, it is in force while the
/// game plays, the end of the game gives the global value back, and it comes back after a restart
/// out of `games.json`. The row that opened each page says how many own values are under it.
#[test]
fn ro_3_the_advanced_options_of_a_game_are_a_hub_of_pages() {
    use zax_app::ui::handheld::game_options::{GameOptionsModel, GAME_ADVANCED_HUB};
    use zax_app::ui::handheld::options::{OptionRow, OptionsPage};

    let (mut harness, mut handheld) = start(&[], &["Game.nes"]);
    let rom = harness.root.path().join("roms").join("Game.nes");
    let rom = rom.to_string_lossy().into_owned();
    let global = harness.host.settings().get(SettingId::VideoAntiAlias);

    tap(&mut harness, &mut handheld, PadButton::Select);
    assert_eq!(Screen::GameOptions, handheld.screen());
    for _ in 0..GameOptionsModel::ADVANCED_ROW {
        tap(&mut harness, &mut handheld, PadButton::Down);
    }
    let options = handheld.game_options().expect("the game's options");
    assert!(!options.in_advanced());
    assert_eq!(GameOptionsModel::ADVANCED_ROW, options.selected_index());
    assert!(
        options.own_count_text(OptionsPage::Advanced).is_empty(),
        "nothing of its own yet, so the row says nothing"
    );

    // The row opens the hub of four pages, whose first row opens *Display*.
    tap(&mut harness, &mut handheld, PadButton::A);
    let options = handheld.game_options().expect("the game's options");
    assert!(options.in_advanced());
    assert_eq!(GAME_ADVANCED_HUB.len(), options.row_count());
    assert_eq!(
        Some(OptionRow::Page(OptionsPage::Display)),
        options.selected_row()
    );
    tap(&mut harness, &mut handheld, PadButton::A);
    let options = handheld.game_options().expect("the game's options");
    assert_eq!(
        vec![OptionsPage::Advanced, OptionsPage::Display],
        options.path()
    );

    // The anti-aliasing is the third row of *Display*; stepping it keeps the game's own value and
    // leaves the preference alone.
    tap(&mut harness, &mut handheld, PadButton::Down);
    tap(&mut harness, &mut handheld, PadButton::Down);
    let options = handheld.game_options().expect("the game's options");
    assert_eq!(
        Some(OptionRow::Setting(SettingId::VideoAntiAlias)),
        options.selected_row()
    );
    tap(&mut harness, &mut handheld, PadButton::A);
    let own = harness.host.game_options(&rom);
    assert_eq!(1, own.len(), "{own:?}");
    assert_eq!(SettingId::VideoAntiAlias, own[0].0);
    assert_ne!(global.as_int(), own[0].1.as_int());
    assert_eq!(
        global,
        harness.host.settings().get(SettingId::VideoAntiAlias),
        "the global value stays"
    );

    // RO-3 §2 rule 2: the pages of the path now count the one own value.
    let options = handheld.game_options().expect("the game's options");
    assert_eq!(1, options.own_count(OptionsPage::Advanced));
    assert_eq!(1, options.own_count(OptionsPage::Display));
    assert_eq!(0, options.own_count(OptionsPage::Rendering3d));

    // B climbs back one page at a time, then leaves the screen.
    tap(&mut harness, &mut handheld, PadButton::B);
    let options = handheld.game_options().expect("the game's options");
    assert_eq!(
        Some(OptionRow::Page(OptionsPage::Display)),
        options.selected_row()
    );
    tap(&mut harness, &mut handheld, PadButton::B);
    let options = handheld.game_options().expect("the game's options");
    assert!(!options.in_advanced());
    assert_eq!(GameOptionsModel::ADVANCED_ROW, options.selected_index());
    assert_ne!("", options.own_count_text(OptionsPage::Advanced));
    tap(&mut harness, &mut handheld, PadButton::B);
    assert_eq!(Screen::Home, handheld.screen());

    // The game plays with it, and the end of the game gives the global value back.
    tap(&mut harness, &mut handheld, PadButton::A);
    press(&mut harness, &mut handheld, &[]);
    assert_eq!(Screen::InGame, handheld.screen());
    assert_eq!(
        own[0].1.as_int(),
        harness
            .host
            .settings()
            .get(SettingId::VideoAntiAlias)
            .as_int()
    );
    tap(&mut harness, &mut handheld, PadButton::Menu);
    for _ in 0..9 {
        tap(&mut harness, &mut handheld, PadButton::Down);
    }
    tap(&mut harness, &mut handheld, PadButton::A); // quit to the ROM list
    press(&mut harness, &mut handheld, &[]);
    assert_eq!(Screen::Home, handheld.screen());
    assert_eq!(
        global,
        harness.host.settings().get(SettingId::VideoAntiAlias)
    );

    // And it is still written down: a restart reads it back out of `games.json`.
    assert_eq!(own, harness.host.game_options(&rom));
}

/// A version of a game a widescreen hack is made for another ROM of (here by its name): a dark
/// grey [W] while the ROM was not studied, then L2 opens its widescreen and hacks, which study it:
/// no hack fits, the [W] turns red and nothing changes in the game's options.
#[test]
fn another_version_of_a_widened_game_is_studied_when_its_hacks_open() {
    let (mut harness, mut handheld) =
        start(&[], &["Zelda II - The Adventure of Link (Europe).nes"]);
    let entry = &handheld.roms().entries()[0];
    assert!(!entry.widescreen);
    assert!(entry.widescreen_unstudied);
    assert_eq!(
        Some(zax_nes::builtin_patches::ZELDA2_USA),
        entry.widescreen_other
    );
    tap(&mut harness, &mut handheld, PadButton::R1);
    assert_eq!(Screen::Hacks, handheld.screen());
    assert_eq!(
        Some(zax_nes::builtin_patches::ZELDA2_USA),
        handheld
            .hacks()
            .unwrap()
            .other_rom_patch()
            .map(|patch| patch.name)
    );
    let entry = &handheld.roms().entries()[0];
    assert!(!entry.widescreen_unstudied, "studied as the hacks opened");
    assert!(!entry.widescreen);
    tap(&mut harness, &mut handheld, PadButton::B);
    assert_eq!(Screen::Home, handheld.screen());
    let rom = harness
        .root
        .path()
        .join("roms")
        .join("Zelda II - The Adventure of Link (Europe).nes");
    assert_eq!(0, harness.host.game_options(&rom.to_string_lossy()).len());
}

/// The press that a capture of the Controls screen binds is not a press of the screen too: B
/// ending a capture stays on the list (it used to leave it), the next B leaves it.
#[test]
fn the_press_that_ends_a_capture_is_not_a_press_of_the_screen() {
    let (mut harness, mut handheld) = start(&[], &["Game.nes"]);
    let pad = common::FakeGamepad::new("Pad");
    harness.pads.plug(&pad);
    {
        use zax_platform::input::GamepadHub as _;
        let hub = &harness.pads;
        harness.input.edit(|bindings, pads, _| {
            pads.skip_startup_delay(hub, bindings);
            pads.assign(bindings, 0, hub.devices().first().map(|device| &**device));
        });
    }
    handheld.arrange_for_capture(Screen::Controls);
    tap(&mut harness, &mut handheld, PadButton::A);
    assert!(
        harness.input.rebinding().is_listening(),
        "A starts a capture"
    );
    // The sample that starts the listening, then the one the press of the pad's button ends it in.
    harness.sample(1.0 / 60.0);
    pad.press(zax_platform::input::standard_gamepad::EAST);
    harness.sample(1.0 / 60.0);
    assert!(
        !harness.input.rebinding().is_listening(),
        "the press is bound"
    );
    // The same press reaches the screen as B in that frame.
    tap(&mut harness, &mut handheld, PadButton::B);
    assert_eq!(Screen::Controls, handheld.screen());
    pad.release_all();
    tap(&mut harness, &mut handheld, PadButton::B);
    assert_ne!(Screen::Controls, handheld.screen());
}

/// A game an Android frontend asks for (the request file the activity writes) plays at once,
/// and quitting it goes back to the frontend rather than to the list (GitHub issue #1).
#[test]
fn a_game_a_frontend_asks_for_plays_and_quitting_goes_back_to_it() {
    let (mut harness, mut handheld) = start(&[], &["Game.nes"]);
    let elsewhere = harness.root.path().join("frontend");
    std::fs::create_dir_all(&elsewhere).unwrap();
    let rom = elsewhere.join("Asked.nes");
    std::fs::write(&rom, SyntheticRom::counter()).unwrap();
    let folder = harness.paths.root.join(zax_app::launch_request::FOLDER);
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(
        folder.join(zax_app::launch_request::FILE),
        format!("rom={}\nreturn=1\n", rom.display()),
    )
    .unwrap();
    press(&mut harness, &mut handheld, &[]);
    harness.settle();
    press(&mut harness, &mut handheld, &[]);
    assert!(harness.host.current_game_id().is_some(), "the game plays");
    assert_eq!(Screen::InGame, handheld.screen());
    assert!(!folder.join(zax_app::launch_request::FILE).exists());
    // The menu, then Quit to ROM list (the tenth row): the application quits.
    tap(&mut harness, &mut handheld, PadButton::Menu);
    for _ in 0..9 {
        tap(&mut harness, &mut handheld, PadButton::Down);
    }
    tap(&mut harness, &mut handheld, PadButton::A);
    harness.settle();
    assert!(harness.host.quit_requested());
}

/// A 3dSen bundle opened with or shared to Zaxnes on Android (the activity copies it into the
/// import folder) is imported by the application's loop, then marked done (owner request,
/// 2026-11-20).
#[test]
fn a_bundle_in_the_import_folder_is_imported_and_marked_done() {
    use zax_profiles::import::{UnityCompression, BUNDLE_EXTENSION, BUNDLE_PREFIX};
    let (mut harness, mut handheld) = start(&[], &["Game.nes"]);
    let mut profile = zax_profiles::profile::GameProfile::create_empty();
    profile.id = Some("ABCDEFGHIJKL".to_owned());
    profile.title = Some("Pinball".to_owned());
    zax_profiles::export::normalize(&mut profile, None).expect("a valid profile");
    let bytes = zax_profiles::format::save(&profile, zax_profiles::layout::FieldPresence::All);
    let bundle = synthetic_bundle::build(
        &[("Pinball", bytes)],
        &SyntheticBundleOptions {
            block_compression: UnityCompression::Lz4,
            block_size: 128 * 1024,
            info_at_end: true,
            ..SyntheticBundleOptions::default()
        },
    );
    let folder = harness
        .paths
        .root
        .join(zax_app::launch_request::IMPORT_FOLDER);
    std::fs::create_dir_all(&folder).unwrap();
    let file = folder.join(format!("{BUNDLE_PREFIX}feedface{BUNDLE_EXTENSION}"));
    std::fs::write(&file, bundle).unwrap();
    assert_eq!(1, zax_app::import_folder::process(&mut harness.host));
    // Done once: the next look imports nothing.
    assert_eq!(0, zax_app::import_folder::process(&mut harness.host));
    press(&mut harness, &mut handheld, &[]);
    assert!(harness
        .paths
        .profiles_directory
        .join("Pinball.3dn")
        .is_file());
    // The bundle stays, marked imported (owner request, 2026-11-20): not imported again.
    assert!(file.exists());
    assert!(std::fs::read_to_string(
        folder.join(format!("{BUNDLE_PREFIX}feedface{BUNDLE_EXTENSION}.done"))
    )
    .unwrap()
    .starts_with("ok"));
    assert!(folder.join("README.txt").is_file());
}

/// Lot LAUNCH-OUTSIDE: a game given on the command line, from another folder than the ROM
/// folder, is the only game of the list once quit, under "Back to library", which goes back to
/// the ROM folder. No Resume row is offered over it.
#[test]
fn a_game_of_the_command_line_has_the_list_to_itself_until_back_to_library() {
    let (mut harness, mut handheld) = start(&[], &["Game.nes"]);
    let far = harness.root.path().join("elsewhere");
    std::fs::create_dir_all(&far).unwrap();
    let far = far.join("Far.nes");
    std::fs::write(&far, SyntheticRom::counter()).unwrap();
    let far = far.to_string_lossy().into_owned();
    harness.host.mark_outside_library(&far);
    // As `start_game_from_command_line` does with a profile: here "2D Mode".
    harness.host.launch_rom_with_profile(&far, "2d");
    harness.settle();
    press(&mut harness, &mut handheld, &[]);
    tap(&mut harness, &mut handheld, PadButton::Menu);
    assert_eq!(Screen::Overlay, handheld.screen());
    // Quit to ROM list is the row before the last (Exit).
    tap(&mut harness, &mut handheld, PadButton::Up);
    tap(&mut harness, &mut handheld, PadButton::Up);
    tap(&mut harness, &mut handheld, PadButton::A);
    harness.settle();
    assert_eq!(Screen::Home, handheld.screen());
    let entries = handheld.roms().entries();
    assert_eq!(2, entries.len());
    assert!(entries[0].back_to_library);
    assert_eq!("Far", entries[1].name);
    assert!(entries.iter().all(|entry| !entry.resume));
    // Back to library: the ROM folder.
    assert!(handheld.roms().selected_entry().unwrap().back_to_library);
    tap(&mut harness, &mut handheld, PadButton::A);
    let names: Vec<&str> = handheld
        .roms()
        .entries()
        .iter()
        .map(|entry| entry.name.as_str())
        .collect();
    assert_eq!(["Game"], names.as_slice());
}

/// Lot LAUNCH-OUTSIDE: an archive of several games on the command line lists its games under
/// "Back to library"; each plays as a file of the archive and gets its own auto slot.
#[test]
fn an_archive_of_several_games_lists_them_and_each_plays_on_its_own() {
    use std::io::Write as _;
    let (mut harness, mut handheld) = start(&[], &["Game.nes"]);
    let far = harness.root.path().join("elsewhere");
    std::fs::create_dir_all(&far).unwrap();
    let archive = far.join("Pack.zip");
    let mut writer = zip::ZipWriter::new(std::fs::File::create(&archive).unwrap());
    for name in ["One.nes", "Two.nes"] {
        writer
            .start_file(name, zip::write::SimpleFileOptions::default())
            .unwrap();
        writer.write_all(&SyntheticRom::counter()).unwrap();
    }
    writer.finish().unwrap();
    // What `start_game_from_command_line` does with it.
    let games = zax_app::emulation::rom_file::several_games(&archive).expect("two games");
    for game in &games {
        harness.host.mark_outside_library(&game.to_string_lossy());
    }
    handheld.refresh_roms(&harness.host);
    let names: Vec<&str> = handheld
        .roms()
        .entries()
        .iter()
        .map(|entry| entry.name.as_str())
        .collect();
    assert_eq!(["", "One", "Two"], names.as_slice());
    assert!(handheld.roms().entries()[0].back_to_library);

    // Two plays as a file of the archive.
    tap(&mut harness, &mut handheld, PadButton::Down);
    tap(&mut harness, &mut handheld, PadButton::Down);
    tap(&mut harness, &mut handheld, PadButton::A);
    harness.settle();
    assert_eq!(
        Some(games[1].to_string_lossy().as_ref()),
        harness.host.current_rom_path()
    );
    press(&mut harness, &mut handheld, &[]);
    tap(&mut harness, &mut handheld, PadButton::Menu);
    tap(&mut harness, &mut handheld, PadButton::Up);
    tap(&mut harness, &mut handheld, PadButton::Up);
    tap(&mut harness, &mut handheld, PadButton::A); // quit to the list
    harness.settle();
    assert_eq!(Screen::Home, handheld.screen());
    assert_eq!(3, handheld.roms().entries().len());
    assert!(harness.paths.slot_state_file("Two", "auto").is_file());
    assert!(!harness.paths.slot_state_file("One", "auto").exists());
}

/// Owner request (lot LAUNCH-OUTSIDE): a ROM of the command line without a known profile plays
/// at once in the default 3D; the profile chooser never shows.
#[test]
fn a_rom_of_the_command_line_plays_without_the_profile_chooser() {
    use zax_app::emulation::game_catalog::GameCatalog as _;
    let (mut harness, _handheld) = start(&[], &[]);
    let far = harness.root.path().join("Unknown.nes");
    std::fs::write(&far, SyntheticRom::counter()).unwrap();
    let far = far.to_string_lossy().into_owned();
    harness.host.open_rom_from_command_line(&far);
    harness.settle();
    let wanted = harness
        .host
        .games()
        .default_three_dimensional_id()
        .or_else(|| harness.host.games().two_dimensional_mode_id());
    assert!(wanted.is_some());
    assert_eq!(wanted.as_deref(), harness.host.current_game_id());
    // The fallback is not remembered for the file: a profile installed later is found for it.
    let remembered = harness
        .host
        .settings_store()
        .and_then(|store| store.games().profile_for(&far).map(str::to_owned));
    assert_eq!(None, remembered);
    // A second launch: the default 3D entry keeps this ROM as its last one, which does not make
    // it the ROM's profile (it plays the same way, through the fallback, not remembered either).
    harness.host.enqueue(
        zax_app::emulation::commands::Command::Stop,
        zax_app::emulation::commands::CommandArgs::default(),
    );
    harness.settle();
    harness.host.open_rom_from_command_line(&far);
    harness.settle();
    assert_eq!(wanted.as_deref(), harness.host.current_game_id());
    let remembered = harness
        .host
        .settings_store()
        .and_then(|store| store.games().profile_for(&far).map(str::to_owned));
    assert_eq!(None, remembered);
}

/// Writes a zip at `path` holding `files` (name, bytes).
fn write_zip(path: &std::path::Path, files: &[(&str, &[u8])]) {
    use std::io::Write as _;
    let mut zip = zip::ZipWriter::new(std::fs::File::create(path).unwrap());
    for (name, bytes) in files {
        zip.start_file(*name, zip::write::SimpleFileOptions::default())
            .unwrap();
        zip.write_all(bytes).unwrap();
    }
    zip.finish().unwrap();
}

/// Frames until the background has listed and hashed what the list asked for.
fn wait_for_the_hashes(harness: &mut UiHarness, handheld: &mut HandheldUi) {
    for _ in 0..300 {
        press(harness, handheld, &[]);
        if handheld
            .roms()
            .entries()
            .iter()
            .all(|entry| entry.archive.is_none() || entry.archive_games > 1 || entry.crc.is_some())
        {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
}

/// Owner request: an archive of several games is a folder row under the archive's name, which
/// opens on its games and goes back to its row; an archive of one game is a game's row with its
/// badge; an archive with no game leaves the list.
#[test]
fn an_archive_of_several_games_is_a_folder_and_back_returns_to_its_row() {
    let (mut harness, mut handheld) = start(&[], &["Alpha.nes", "Zeta.nes"]);
    let folder = harness.root.path().join("roms");
    let game = SyntheticRom::counter();
    let mut other = game.clone();
    if let Some(last) = other.last_mut() {
        *last ^= 0xFF;
    }
    write_zip(
        &folder.join("Compilation.zip"),
        &[("One.nes", &game), ("Two.nes", &other)],
    );
    write_zip(&folder.join("Single.zip"), &[("Single.nes", &game)]);
    write_zip(&folder.join("Empty.zip"), &[("readme.txt", b"no game")]);
    handheld.refresh_roms(&harness.host);
    wait_for_the_hashes(&mut harness, &mut handheld);

    let rows: Vec<(String, usize, Option<&str>)> = handheld
        .roms()
        .entries()
        .iter()
        .map(|entry| (entry.name.clone(), entry.archive_games, entry.archive))
        .collect();
    assert_eq!(
        vec![
            ("Alpha".to_owned(), 0, None),
            ("Compilation".to_owned(), 2, Some("ZIP")),
            ("Single".to_owned(), 1, Some("ZIP")),
            ("Zeta".to_owned(), 0, None),
        ],
        rows
    );

    // The folder row opens on its games, the first one selected under the row going back.
    tap(&mut harness, &mut handheld, PadButton::Down);
    tap(&mut harness, &mut handheld, PadButton::A);
    let names: Vec<&str> = handheld
        .roms()
        .entries()
        .iter()
        .map(|entry| entry.name.as_str())
        .collect();
    assert_eq!(["Compilation", "One", "Two"], names.as_slice());
    assert!(handheld.roms().entries()[0].close_archive);
    assert_eq!(1, handheld.roms().selected());

    // B goes back to the folder, on the archive's row.
    tap(&mut harness, &mut handheld, PadButton::B);
    assert_eq!(
        Some("Compilation"),
        handheld
            .roms()
            .selected_entry()
            .map(|entry| entry.name.as_str())
    );
}

/// Resting on a game for a second studies it (its hashes, the widescreen that fits it) on a
/// thread of its own, not the interface's; the row follows when the study comes back.
#[test]
fn resting_on_a_game_studies_it_in_the_background() {
    let (mut harness, mut handheld) = start(&[], &["Game.nes"]);
    let path = handheld.roms().entries()[0].path.clone();
    assert!(harness.host.rom_certificate(&path).is_none());
    let pad = PadState::new();
    frame(&mut harness, &mut handheld, &pad, 0.6);
    frame(&mut harness, &mut handheld, &pad, 0.6);
    for _ in 0..300 {
        if harness.host.rom_certificate(&path).is_some() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
        frame(&mut harness, &mut handheld, &pad, 0.01);
    }
    assert!(harness.host.rom_certificate(&path).is_some());
    assert!(handheld.roms().entries()[0].crc.is_some());
}

/// Owner request: in an archive, the verified dumps first, [!] then [!!], each in the archive's
/// order.
#[test]
fn the_games_of_an_archive_list_the_verified_dumps_first() {
    let (mut harness, mut handheld) = start(&[], &[]);
    let folder = harness.root.path().join("roms");
    let game = SyntheticRom::counter();
    write_zip(
        &folder.join("Set.zip"),
        &[
            ("Game (Hack).nes", &game),
            ("Game [!!].nes", &game),
            ("Game [!].nes", &game),
            ("Game (Beta).nes", &game),
        ],
    );
    handheld.refresh_roms(&harness.host);
    wait_for_the_hashes(&mut harness, &mut handheld);
    tap(&mut harness, &mut handheld, PadButton::A);
    let names: Vec<&str> = handheld
        .roms()
        .entries()
        .iter()
        .map(|entry| entry.name.as_str())
        .collect();
    assert_eq!(
        ["Set", "Game [!]", "Game [!!]", "Game (Hack)", "Game (Beta)"],
        names.as_slice()
    );
}

/// Owner request: the list's filter keeps the games whose name has its text, any case; its
/// clear button gives the whole list back; a letter jumps to the next game it starts.
#[test]
fn the_filter_and_the_letters_find_a_game() {
    let (_harness, mut handheld) =
        start(&[], &["Alpha.nes", "Bravo.nes", "Beta.nes", "Charlie.nes"]);
    handheld.start_filter();
    assert!(handheld.filter_typing());
    handheld.type_text("bE");
    let names: Vec<&str> = handheld
        .roms()
        .entries()
        .iter()
        .map(|entry| entry.name.as_str())
        .collect();
    assert_eq!(["Beta"], names.as_slice());
    handheld.finish_typing();
    assert!(!handheld.filter_typing());
    assert_eq!("bE", handheld.filter());
    handheld.clear_filter();
    assert_eq!(4, handheld.roms().entries().len());

    // The selection stayed on Beta, the game the filter had kept.
    handheld.jump_to_letter('b');
    assert_eq!(
        Some("Bravo"),
        handheld.roms().selected_entry().map(|e| e.name.as_str())
    );
    handheld.jump_to_letter('B');
    assert_eq!(
        Some("Beta"),
        handheld.roms().selected_entry().map(|e| e.name.as_str())
    );
    handheld.jump_to_letter('c');
    assert_eq!(
        Some("Charlie"),
        handheld.roms().selected_entry().map(|e| e.name.as_str())
    );
}
