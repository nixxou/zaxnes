//! Lot CONTROLLER, phase P2: a Zapper per port, each with its aim (the pointer, a `RawInput`
//! device, a stick whose position is the aim or that moves a sight), its zone (the game
//! picture, straight to an NES pixel, or the window), its triggers, the calibration of a gun,
//! the former settings taken over, two Zappers at once and the left stick that aims.
#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)] // test code
#![allow(clippy::too_many_lines, clippy::float_cmp)] // one scenario per test, exact shares

mod common;

use common::{
    FakeGamepad, FakeGamepadHub, FakeKeyboard, FakePointer, LoopHarness, SyntheticRom,
    TemporaryRoot,
};
use serde_json::{json, Map, Value};
use time::OffsetDateTime;
use zax_app::application::migrate_former_zapper;
use zax_app::emulation::commands::{Command, CommandArgs};
use zax_app::input::input_action::InputAction;
use zax_app::input::zapper::{self, try_aim};
use zax_app::input::zapper_aim::{
    gun_buttons_with, AimFrame, AimTarget, NoRawDevices, RawDevices, ZapperAim, ZapperAimer,
};
use zax_app::input::zapper_config::{
    AimAxis, AimMode, AimZone, AxisDetection, DetectionStep, GunButton, GunCalibration,
    ModeFamily, PadRef,
    TriggerBinding, TriggerControl, TriggerDevice, ZapperAction, ZapperConfig, ZapperSlot,
    MOUSE_LEFT, MOUSE_MIDDLE, MOUSE_RIGHT,
};
use zax_app::input::{DesktopInputSource, DeviceRefs, InputBindings, InputSnapshot};
use zax_app::persistence::input_binding_store::{
    FileInputBindingStore, InputBindingStore, NullInputBindingStore,
};
use zax_app::persistence::settings_store::SettingsStore;
use zax_app::user_data_paths::UserDataPaths;
use zax_core_api::ControllerPortType;
use zax_nes::ZapperPosition;
use zax_platform::input::raw_mouse::RawMouseState;
use zax_platform::input::standard_gamepad as pad_map;
use zax_platform::input::{Key, PhysicalControl};
use zax_render::numerics::Vector3;
use zax_settings::model::SettingsModel;

const SIZE: [f32; 2] = [1280.0, 720.0];

/// The `RawInput` devices of a test: a state per device path.
#[derive(Default)]
struct FakeRaw(Vec<(String, RawMouseState)>);

impl RawDevices for FakeRaw {
    fn state(&mut self, id: &str) -> RawMouseState {
        self.0
            .iter()
            .find(|(known, _)| known == id)
            .map_or_else(RawMouseState::default, |(_, state)| *state)
    }
}

fn frame<'a>(hub: &'a FakeGamepadHub, pads: [Option<&'a str>; 2]) -> AimFrame<'a> {
    AimFrame {
        size: SIZE,
        window: Some([100.0, 50.0, 1280.0, 720.0]),
        hub,
        player_pads: pads,
        keyboard: None,
        pointer: [0.0, 0.0],
        mouse_buttons: 0,
        cut: [0; 4],
        seconds: 1.0 / 60.0,
        hotkey: None,
        hotkey_held: false,
    }
}

fn stick(mode: AimMode, zone: AimZone) -> ZapperConfig {
    let mut config = ZapperConfig::default();
    config.mode = mode;
    config.zone = zone;
    config
}

fn pixel(aim: ZapperAim) -> ZapperPosition {
    match aim.target {
        AimTarget::Pixel(position) => position,
        AimTarget::Pointer(point) => panic!("a point of the window: {point:?}"),
    }
}

fn pointer(aim: ZapperAim) -> [f32; 2] {
    match aim.target {
        AimTarget::Pointer(point) => point,
        AimTarget::Pixel(position) => panic!("an NES pixel: {position:?}"),
    }
}

fn one_pad() -> (FakeGamepad, FakeGamepadHub) {
    let pad = FakeGamepad::new("Pad One");
    let mut hub = FakeGamepadHub::default();
    hub.plug(&pad);
    (pad, hub)
}

// ---- Aim modes and zones ----

/// The system pointer aims at its point of the window, the right mouse button its trigger, no
/// sight (it has its cursor): what the Zapper did before.
#[test]
fn the_system_pointer_aims_where_it_is() {
    let (_, hub) = one_pad();
    let mut aimer = ZapperAimer::default();
    let mut at = frame(&hub, [None, None]);
    at.pointer = [300.0, 200.0];
    let config = ZapperConfig::default();
    let aim = aimer.sample_with(1, &config, None, &at, &mut NoRawDevices);
    assert_eq!([300.0, 200.0], pointer(aim));
    assert!(!aim.trigger && !aim.offscreen && !aim.sight);
    at.mouse_buttons = 1 << MOUSE_RIGHT;
    assert!(aimer.sample_with(1, &config, None, &at, &mut NoRawDevices).trigger);
    // The left button is the camera's.
    at.mouse_buttons = 1 << MOUSE_LEFT;
    assert!(!aimer.sample_with(1, &config, None, &at, &mut NoRawDevices).trigger);
}

/// A stick whose position is the aim covers the whole game picture: the middle at rest, the
/// last pixel with the stick held all the way, a corner in a diagonal.
#[test]
fn an_absolute_stick_covers_the_whole_picture() {
    let (pad, hub) = one_pad();
    let mut aimer = ZapperAimer::default();
    let at = frame(&hub, [Some("Pad One"), None]);
    let config = stick(AimMode::StickAbsolute, AimZone::Picture);
    let sample = |aimer: &mut ZapperAimer| {
        let aim = aimer.sample_with(1, &config, None, &at, &mut NoRawDevices);
        assert!(aim.sight);
        pixel(aim)
    };
    assert_eq!(ZapperPosition::new(128, 120), sample(&mut aimer));
    pad.axis(pad_map::LEFT_STICK_X, 1.0);
    assert_eq!(ZapperPosition::new(255, 120), sample(&mut aimer));
    pad.axis(pad_map::LEFT_STICK_X, -1.0);
    assert_eq!(ZapperPosition::new(0, 120), sample(&mut aimer));
    // The pads count their vertical axes upwards: down is the bottom of the picture.
    pad.axis(pad_map::LEFT_STICK_X, 0.0)
        .axis(pad_map::LEFT_STICK_Y, -1.0);
    assert_eq!(ZapperPosition::new(128, 239), sample(&mut aimer));
    // A round stick held in a diagonal reads 0.7 on each axis and still reaches the corner.
    pad.axis(pad_map::LEFT_STICK_X, std::f32::consts::FRAC_1_SQRT_2)
        .axis(pad_map::LEFT_STICK_Y, std::f32::consts::FRAC_1_SQRT_2);
    assert_eq!(ZapperPosition::new(255, 0), sample(&mut aimer));
    // The stick let go: back to the middle.
    pad.release_all();
    assert_eq!(ZapperPosition::new(128, 120), sample(&mut aimer));
}

/// The visible part leaves the sides the overscan cuts out of the stick's travel; without an
/// overscan it is the whole picture.
#[test]
fn the_visible_zone_leaves_the_cut_overscan_out() {
    let (pad, hub) = one_pad();
    let mut aimer = ZapperAimer::default();
    let config = stick(AimMode::StickAbsolute, AimZone::Visible);
    assert_eq!(AimZone::Visible, ZapperConfig::default().zone);
    let mut at = frame(&hub, [Some("Pad One"), None]);
    let corners = |aimer: &mut ZapperAimer, at: &AimFrame<'_>| {
        pad.axis(pad_map::LEFT_STICK_X, -1.0)
            .axis(pad_map::LEFT_STICK_Y, 1.0);
        let first = pixel(aimer.sample_with(1, &config, None, at, &mut NoRawDevices));
        pad.axis(pad_map::LEFT_STICK_X, 1.0)
            .axis(pad_map::LEFT_STICK_Y, -1.0);
        let last = pixel(aimer.sample_with(1, &config, None, at, &mut NoRawDevices));
        (first, last)
    };
    assert_eq!(
        (ZapperPosition::new(0, 0), ZapperPosition::new(255, 239)),
        corners(&mut aimer, &at)
    );
    // Left 4, top 8, right 12, bottom 16 cut.
    at.cut = [4, 8, 12, 16];
    assert_eq!(
        (ZapperPosition::new(4, 8), ZapperPosition::new(243, 223)),
        corners(&mut aimer, &at)
    );
    // The whole picture ignores the overscan.
    let whole = stick(AimMode::StickAbsolute, AimZone::Picture);
    assert_eq!(
        ZapperPosition::new(255, 239),
        pixel(aimer.sample_with(1, &whole, None, &at, &mut NoRawDevices))
    );
}

/// The window zone gives a point of the window, aimed through the camera as the pointer is.
#[test]
fn the_window_zone_gives_a_point_of_the_window() {
    let (pad, hub) = one_pad();
    let mut aimer = ZapperAimer::default();
    let at = frame(&hub, [Some("Pad One"), None]);
    let config = stick(AimMode::StickAbsolute, AimZone::Window);
    assert_eq!(
        [640.0, 360.0],
        pointer(aimer.sample_with(1, &config, None, &at, &mut NoRawDevices))
    );
    pad.axis(pad_map::LEFT_STICK_X, 1.0);
    assert_eq!(
        [1280.0, 360.0],
        pointer(aimer.sample_with(1, &config, None, &at, &mut NoRawDevices))
    );
}

/// A stick that moves a sight: the sight goes at the speed set, stays where it is at rest and
/// stops at the edge of its zone; each port has its own.
#[test]
fn a_relative_stick_moves_a_sight_that_stays() {
    let (pad, hub) = one_pad();
    let mut aimer = ZapperAimer::default();
    let mut at = frame(&hub, [Some("Pad One"), None]);
    at.seconds = 0.1;
    let mut config = stick(AimMode::StickRelative, AimZone::Picture);
    config.speed = 2.0;
    let sample = |aimer: &mut ZapperAimer, port: usize| {
        pixel(aimer.sample_with(port, &config, None, &at, &mut NoRawDevices))
    };
    assert_eq!(ZapperPosition::new(128, 120), sample(&mut aimer, 1));
    // Down for a tenth of a second at two heights a second: a fifth of the height, 48 lines.
    pad.axis(pad_map::LEFT_STICK_Y, -1.0);
    assert_eq!(ZapperPosition::new(128, 168), sample(&mut aimer, 1));
    pad.release_all();
    assert_eq!(ZapperPosition::new(128, 168), sample(&mut aimer, 1));
    // To the right: the same distance on screen, 48 pixels (a share of 240/256 of a fifth).
    pad.axis(pad_map::LEFT_STICK_X, 1.0);
    assert_eq!(ZapperPosition::new(176, 168), sample(&mut aimer, 1));
    for _ in 0..10 {
        sample(&mut aimer, 1);
    }
    assert_eq!(ZapperPosition::new(255, 168), sample(&mut aimer, 1));
    // The other port's sight did not move.
    pad.release_all();
    assert_eq!(ZapperPosition::new(128, 120), sample(&mut aimer, 0));
    aimer.reset_sight(1);
    assert_eq!(ZapperPosition::new(128, 120), sample(&mut aimer, 1));
}

/// The axes are chosen by number, a trigger included, each turned round or not; the dead zone
/// cuts the middle; a precise pad aims whoever plays.
#[test]
fn the_axes_the_dead_zone_and_the_pad_are_chosen() {
    let other = FakeGamepad::new("Pad Two");
    let (pad, mut hub) = one_pad();
    hub.plug(&other);
    let mut aimer = ZapperAimer::default();
    let at = frame(&hub, [Some("Pad One"), None]);
    let mut config = stick(AimMode::StickAbsolute, AimZone::Picture);
    config.pad = PadRef::Pad("pad two".to_owned());
    config.axes = [
        AimAxis {
            index: pad_map::RIGHT_STICK_X,
            invert: true,
        },
        // The right trigger as the vertical axis: 0 to 1, the middle to the bottom.
        AimAxis {
            index: 5,
            invert: false,
        },
    ];
    let sample = |aimer: &mut ZapperAimer, config: &ZapperConfig| {
        pixel(aimer.sample_with(1, config, None, &at, &mut NoRawDevices))
    };
    // Player one's pad does not aim.
    pad.axis(pad_map::RIGHT_STICK_X, 1.0);
    assert_eq!(ZapperPosition::new(128, 120), sample(&mut aimer, &config));
    other.axis(pad_map::RIGHT_STICK_X, 1.0);
    assert_eq!(ZapperPosition::new(0, 120), sample(&mut aimer, &config));
    other
        .axis(pad_map::RIGHT_STICK_X, 0.0)
        .trigger(pad_map::RIGHT_TRIGGER, 1.0);
    assert_eq!(ZapperPosition::new(128, 239), sample(&mut aimer, &config));
    // A small push inside the dead zone of the Zapper does nothing.
    other.release_all().axis(pad_map::RIGHT_STICK_X, 0.45);
    config.dead_zone = 0.5;
    assert_eq!(ZapperPosition::new(128, 120), sample(&mut aimer, &config));
    config.dead_zone = 0.0;
    assert!(sample(&mut aimer, &config).x < 128);
}

/// A gun that reports a point of the screen aims at that point of the window, through its
/// calibration when it has one, whatever its zone; its left button is the trigger and its right
/// one the shot off the screen.
#[test]
fn a_gun_aims_at_its_point_of_the_screen() {
    let (_, hub) = one_pad();
    let mut aimer = ZapperAimer::default();
    let at = frame(&hub, [None, None]);
    let mut config = stick(AimMode::Raw, AimZone::Visible);
    config.raw_device = "gun".to_owned();
    let mut raw = FakeRaw(vec![(
        "gun".to_owned(),
        RawMouseState {
            // The middle of the window, which is at 100, 50 on the screen.
            absolute: Some([740.0, 410.0]),
            screen: None,
            moved: [0.0, 0.0],
            buttons: 1 << MOUSE_LEFT,
        },
    )]);
    let aim = aimer.sample_with(1, &config, None, &at, &mut raw);
    assert_eq!([640.0, 360.0], pointer(aim));
    assert!(aim.trigger && !aim.offscreen && aim.sight);
    raw.0[0].1.buttons = 1 << MOUSE_RIGHT;
    let aim = aimer.sample_with(1, &config, None, &at, &mut raw);
    assert!(!aim.trigger && aim.offscreen);
    // A gun that reports a screen half as large as it is, calibrated on the whole screen.
    let calibration = GunCalibration::new(
        [[0.0, 0.0], [960.0, 0.0], [960.0, 540.0], [0.0, 540.0]],
        [0.0, 0.0, 1920.0, 1080.0],
    )
    .unwrap();
    raw.0[0].1.absolute = Some([370.0, 205.0]);
    let [x, y] = pointer(aimer.sample_with(1, &config, Some(&calibration), &at, &mut raw));
    assert!((x - 640.0).abs() < 0.01 && (y - 360.0).abs() < 0.01, "{x} {y}");
}

/// A mouse of its own moves a sight by steps, in the zone of the Zapper: straight to an NES
/// pixel in the game picture.
#[test]
fn a_raw_mouse_moves_a_sight_in_its_zone() {
    let (_, hub) = one_pad();
    let mut aimer = ZapperAimer::default();
    let at = frame(&hub, [None, None]);
    let mut config = stick(AimMode::Raw, AimZone::Picture);
    let mut raw = FakeRaw(vec![(
        String::new(),
        RawMouseState {
            absolute: None,
            screen: None,
            // A quarter of the window's height down.
            moved: [0.0, 180.0],
            buttons: 0,
        },
    )]);
    assert_eq!(
        ZapperPosition::new(128, 180),
        pixel(aimer.sample_with(1, &config, None, &at, &mut raw))
    );
    raw.0[0].1.moved = [0.0, 0.0];
    assert_eq!(
        ZapperPosition::new(128, 180),
        pixel(aimer.sample_with(1, &config, None, &at, &mut raw))
    );
    // In the window zone a step is a pixel of the window.
    config.zone = AimZone::Window;
    aimer.reset_sight(1);
    raw.0[0].1.moved = [64.0, 36.0];
    assert_eq!(
        [704.0, 396.0],
        pointer(aimer.sample_with(1, &config, None, &at, &mut raw))
    );
}

// ---- Triggers ----

/// The stick modes start with R2 as the trigger and L2 as the shot off the screen, on the pad
/// that aims.
#[test]
fn the_stick_modes_start_on_r2_and_l2_of_the_aiming_pad() {
    let other = FakeGamepad::new("Pad Two");
    let (pad, mut hub) = one_pad();
    hub.plug(&other);
    let mut aimer = ZapperAimer::default();
    let at = frame(&hub, [Some("Pad One"), Some("Pad Two")]);
    let mut config = stick(AimMode::StickAbsolute, AimZone::Picture);
    let held = |aimer: &mut ZapperAimer, config: &ZapperConfig| {
        let aim = aimer.sample_with(1, config, None, &at, &mut NoRawDevices);
        (aim.trigger, aim.offscreen)
    };
    assert_eq!((false, false), held(&mut aimer, &config));
    pad.trigger(pad_map::RIGHT_TRIGGER, 1.0);
    assert_eq!((true, false), held(&mut aimer, &config));
    pad.release_all().trigger(pad_map::LEFT_TRIGGER, 1.0);
    assert_eq!((false, true), held(&mut aimer, &config));
    // The pad that aims is player two's: player one's triggers are no longer the Zapper's.
    config.pad = PadRef::Player(1);
    assert_eq!((false, false), held(&mut aimer, &config));
    other.trigger(pad_map::RIGHT_TRIGGER, 1.0);
    assert_eq!((true, false), held(&mut aimer, &config));
}

/// An action takes up to two triggers, each a control of a device of its own: a player's pad,
/// a precise pad, the keyboard, a `RawInput` device, the system mouse.
#[test]
fn a_trigger_is_a_control_of_a_device() {
    let other = FakeGamepad::new("Pedal");
    let (pad, mut hub) = one_pad();
    hub.plug(&other);
    let mut keyboard = FakeKeyboard::default();
    let mut aimer = ZapperAimer::default();
    let mut config = stick(AimMode::StickAbsolute, AimZone::Picture);
    let physical = TriggerControl::Physical;
    config.set_triggers(
        ZapperAction::Trigger,
        &[
            TriggerBinding::new(
                TriggerDevice::PlayerPad(0),
                physical(PhysicalControl::button(pad_map::SOUTH)),
            ),
            TriggerBinding::new(
                TriggerDevice::Keyboard,
                physical(PhysicalControl::key(Key::Space.code())),
            ),
        ],
    );
    config.set_triggers(
        ZapperAction::Offscreen,
        &[
            TriggerBinding::new(
                TriggerDevice::Pad("Pedal".to_owned()),
                physical(PhysicalControl::button(3)),
            ),
            TriggerBinding::new(
                TriggerDevice::Raw("gun".to_owned()),
                TriggerControl::Mouse(MOUSE_MIDDLE),
            ),
        ],
    );
    assert!(config.has_chosen_actions(ModeFamily::Stick));
    let mut raw = FakeRaw(vec![("gun".to_owned(), RawMouseState::default())]);
    let mut held = |keyboard: &FakeKeyboard, raw: &mut FakeRaw, config: &ZapperConfig| {
        let mut at = frame(&hub, [Some("Pad One"), None]);
        at.keyboard = Some(keyboard);
        let aim = aimer.sample_with(1, config, None, &at, raw);
        (aim.trigger, aim.offscreen)
    };
    assert_eq!((false, false), held(&keyboard, &mut raw, &config));
    // R2 is no longer the trigger.
    pad.trigger(pad_map::RIGHT_TRIGGER, 1.0);
    assert_eq!((false, false), held(&keyboard, &mut raw, &config));
    pad.release_all().press(pad_map::SOUTH);
    assert_eq!((true, false), held(&keyboard, &mut raw, &config));
    pad.release_all();
    keyboard.press(Key::Space.code());
    assert_eq!((true, false), held(&keyboard, &mut raw, &config));
    keyboard.release_all();
    other.press(3);
    assert_eq!((false, true), held(&keyboard, &mut raw, &config));
    other.release_all();
    raw.0[0].1.buttons = 1 << MOUSE_MIDDLE;
    assert_eq!((false, true), held(&keyboard, &mut raw, &config));
    // The triggers are those of the stick modes: the pointer keeps its own, the right button.
    config.mode = AimMode::System;
    assert!(!config.has_chosen_actions(ModeFamily::Pointer));
    let mut at = frame(&hub, [Some("Pad One"), None]);
    at.mouse_buttons = 1 << MOUSE_RIGHT;
    assert!(aimer.sample_with(1, &config, None, &at, &mut raw).trigger);
    // The system mouse can be a trigger of any mode; back on the defaults after a reset.
    config.mode = AimMode::StickAbsolute;
    config.set_triggers(
        ZapperAction::Trigger,
        &[TriggerBinding::new(
            TriggerDevice::SystemMouse,
            TriggerControl::Mouse(MOUSE_LEFT),
        )],
    );
    at.mouse_buttons = 1 << MOUSE_LEFT;
    assert!(aimer.sample_with(1, &config, None, &at, &mut raw).trigger);
    config.reset_actions(ModeFamily::Stick);
    assert!(!aimer.sample_with(1, &config, None, &at, &mut raw).trigger);
}

// ---- Axis detection ----

/// The detection finds the axes from a push to the right, then downwards, with their sense.
#[test]
fn the_axes_are_detected_from_two_pushes() {
    let (pad, _hub) = one_pad();
    let mut detection = AxisDetection::start(&pad);
    assert_eq!(DetectionStep::PushRight, detection.update(&pad));
    // The right stick, wired the wrong way round: to the right reads negative.
    pad.axis(pad_map::RIGHT_STICK_X, -1.0);
    assert_eq!(DetectionStep::Release, detection.update(&pad));
    assert_eq!(DetectionStep::Release, detection.update(&pad));
    pad.release_all();
    assert_eq!(DetectionStep::PushDown, detection.update(&pad));
    assert_eq!(None, detection.axes());
    // Down: the pads count upwards, so the raw value is negative and the axis is not turned.
    pad.axis(pad_map::RIGHT_STICK_Y, -1.0);
    assert_eq!(DetectionStep::Done, detection.update(&pad));
    assert_eq!(
        Some([
            AimAxis {
                index: pad_map::RIGHT_STICK_X,
                invert: true
            },
            AimAxis {
                index: pad_map::RIGHT_STICK_Y,
                invert: false
            },
        ]),
        detection.axes()
    );
    // A trigger can be an axis: number 5 is the right one.
    pad.release_all();
    let mut detection = AxisDetection::start(&pad);
    pad.trigger(pad_map::RIGHT_TRIGGER, 1.0);
    detection.update(&pad);
    assert_eq!(
        Some(AimAxis {
            index: 5,
            invert: false
        }),
        detection.horizontal()
    );
}

// ---- The sight ----

/// The sight of a Zapper aimed straight at an NES pixel is drawn where that pixel is shown:
/// aiming through the camera at that point gives the pixel back.
#[test]
fn the_sight_is_where_the_pixel_is_shown() {
    let mut camera = zax_render::camera::SceneCamera::new();
    camera.reset_view();
    camera.snap_to_setpoints();
    let view = camera.build_view(
        zax_engine3d::settings::ConversionSettings::DEFAULT_CLIPPING,
        SIZE[0] / SIZE[1],
    );
    let bend = zax_engine3d::space_bend::SpaceBend::NONE;
    for offset in [Vector3::ZERO, Vector3::new(3.0, -5.0, 12.0)] {
        for (x, y) in [(0, 0), (128, 120), (255, 239), (17, 200)] {
            #[allow(clippy::cast_precision_loss)]
            let centre = [x as f32 + 0.5, y as f32 + 0.5];
            let point = zapper::pointer_of_pixel(&view, SIZE, centre, offset, 1.0, bend).unwrap();
            assert_eq!(
                Some(ZapperPosition::new(x, y)),
                try_aim(&view, point, SIZE, offset, 1.0),
                "{x} {y} at {point:?}"
            );
        }
    }
}

// ---- Two Zappers, through the host ----

fn launched() -> LoopHarness {
    let mut harness = LoopHarness::create();
    let rom = harness.write_rom(&SyntheticRom::counter(), "game.nes");
    harness.catalog().add("g1", Some(&rom));
    harness.run_with(Command::LaunchGame, CommandArgs::of_text("g1"));
    harness
}

/// Two Zappers at once: each port carries its own trigger and its own aim.
#[test]
fn two_zappers_each_aim_and_fire_on_their_port() {
    let mut harness = launched();
    for port in 0..2 {
        harness
            .host
            .session_mut()
            .unwrap()
            .set_port_type(port, ControllerPortType::Zapper);
    }
    assert_eq!([true, true], harness.host.zapper_ports());
    let aim = |x, y, trigger| {
        Some(ZapperAim {
            target: AimTarget::Pixel(ZapperPosition::new(x, y)),
            trigger,
            offscreen: false,
            sight: true,
        })
    };
    let snapshot = InputSnapshot {
        pointer_size: SIZE,
        // Both players hold A: a Zapper port shows none of it.
        player_one: InputAction::A,
        player_two: InputAction::A,
        zapper_aims: [aim(10, 20, false), aim(200, 100, true)],
        ..InputSnapshot::EMPTY
    };
    harness.tick_snapshot(1.0 / 60.0, &snapshot);
    let core = |harness: &LoopHarness, port: usize| {
        let core = harness.host.session().unwrap().core();
        (core.zapper_position(port), core.port_byte(port))
    };
    assert_eq!((ZapperPosition::new(10, 20), 0x10), core(&harness, 0));
    assert_eq!((ZapperPosition::new(200, 100), 0x00), core(&harness, 1));
    // Each has its sight, where its pixel is shown.
    let (sights, size) = harness.host.zapper_sights();
    assert_eq!(SIZE, size);
    let (first, second) = (sights[0].unwrap(), sights[1].unwrap());
    assert!(first[0] < second[0] && first[1] < second[1], "{sights:?}");
    // The first one fires off the screen, the second lets go.
    let mut shot = snapshot;
    shot.zapper_aims[0] = Some(ZapperAim {
        offscreen: true,
        ..shot.zapper_aims[0].unwrap()
    });
    shot.zapper_aims[1] = aim(200, 100, false);
    harness.tick_snapshot(1.0 / 60.0, &shot);
    assert_eq!((ZapperPosition::OFF_SCREEN, 0x00), core(&harness, 0));
    assert_eq!((ZapperPosition::new(200, 100), 0x10), core(&harness, 1));
    // A port whose aim was not read is the pointer's, as before.
    let former = InputSnapshot {
        pointer_size: SIZE,
        right_button: true,
        ..InputSnapshot::EMPTY
    };
    harness.tick_snapshot(1.0 / 60.0, &former);
    assert_eq!(0x00, core(&harness, 0).1);
    assert_eq!(0x00, core(&harness, 1).1);
    assert_eq!([None, None], harness.host.zapper_sights().0);
}

/// A sight a stick moves stays still on the screen when the profile moves its offset (Duck Hunt
/// sways its ducks): it sits where its pixel is drawn on the flat plane and aims from there.
#[test]
fn a_stick_sight_stays_still_while_the_profile_moves_its_offset() {
    let mut harness = launched();
    harness
        .host
        .session_mut()
        .unwrap()
        .set_port_type(1, ControllerPortType::Zapper);
    let snapshot = |harness: &mut LoopHarness| {
        let mut aims = [None, None];
        aims[1] = Some(ZapperAim {
            target: AimTarget::Pixel(ZapperPosition::new(128, 100)),
            trigger: false,
            offscreen: false,
            sight: true,
        });
        let snapshot = InputSnapshot {
            pointer_size: SIZE,
            zapper_aims: aims,
            ..InputSnapshot::EMPTY
        };
        harness.tick_snapshot(1.0 / 60.0, &snapshot);
        harness.host.zapper_sights().0[1].unwrap()
    };
    let still = snapshot(&mut harness);
    for offset in [[30.0, 0.0, 40.0], [-30.0, 20.0, 100.0]] {
        harness
            .host
            .session_mut()
            .unwrap()
            .set_zapper_offset(zax_engine3d::vectors::Vec3::new(offset[0], offset[1], offset[2]));
        let sight = snapshot(&mut harness);
        assert!(
            (sight[0] - still[0]).abs() < 0.01 && (sight[1] - still[1]).abs() < 0.01,
            "{still:?} then {sight:?} at {offset:?}"
        );
    }
}

/// The Zapper of port 2 is the main one and port 1's the second; a Zapper alone on port 1 is
/// the main one.
#[test]
fn each_port_has_its_zapper() {
    let mut bindings = InputBindings::new();
    bindings.edit_zapper(ZapperSlot::Main, |zapper| zapper.mode = AimMode::Raw);
    bindings.edit_zapper(ZapperSlot::Second, |zapper| {
        zapper.mode = AimMode::StickRelative;
    });
    assert_eq!(AimMode::Raw, bindings.zapper_of_port(1, [false, true]).mode);
    assert_eq!(AimMode::Raw, bindings.zapper_of_port(1, [true, true]).mode);
    assert_eq!(
        AimMode::StickRelative,
        bindings.zapper_of_port(0, [true, true]).mode
    );
    assert_eq!(AimMode::Raw, bindings.zapper_of_port(0, [true, false]).mode);
}

// ---- The left stick that aims ----

fn sample(source: &mut DesktopInputSource, hub: &mut FakeGamepadHub) -> InputSnapshot {
    let mut pointer = FakePointer::default();
    source.sample(
        1.0,
        DeviceRefs {
            keyboard: None,
            pointer: Some(&mut pointer),
            hub,
        },
    )
}

/// The left stick of the pad that aims a Zapper of the running game leaves the d-pad alone;
/// it plays it again in a game without a Zapper, and with the right stick aiming.
#[test]
fn the_left_stick_that_aims_does_not_play_the_d_pad() {
    let mut bindings = InputBindings::new();
    bindings.use_desktop_console_defaults();
    let mut source = DesktopInputSource::new(bindings, Box::new(NullInputBindingStore));
    let (pad, mut hub) = one_pad();
    sample(&mut source, &mut hub);
    pad.axis(pad_map::LEFT_STICK_X, 1.0);
    assert!(sample(&mut source, &mut hub)
        .player_one
        .contains(InputAction::RIGHT));
    source.edit(|bindings, _, _| {
        bindings.edit_zapper(ZapperSlot::Main, |zapper| {
            zapper.mode = AimMode::StickAbsolute;
        });
    });
    // No Zapper in this game: the stick still plays.
    assert!(sample(&mut source, &mut hub)
        .player_one
        .contains(InputAction::RIGHT));
    source.zapper_ports = [false, true];
    assert!(!sample(&mut source, &mut hub)
        .player_one
        .contains(InputAction::RIGHT));
    // The d-pad itself still plays.
    pad.press(pad_map::D_PAD_RIGHT);
    assert!(sample(&mut source, &mut hub)
        .player_one
        .contains(InputAction::RIGHT));
    pad.release(pad_map::D_PAD_RIGHT);
    // The right stick aims: the left one is the d-pad's again.
    source.edit(|bindings, _, _| {
        bindings.edit_zapper(ZapperSlot::Main, |zapper| {
            zapper.axes[0].index = pad_map::RIGHT_STICK_X;
            zapper.axes[1].index = pad_map::RIGHT_STICK_Y;
        });
    });
    assert!(sample(&mut source, &mut hub)
        .player_one
        .contains(InputAction::RIGHT));
    // Another pad aims, not this one.
    source.edit(|bindings, _, _| {
        bindings.edit_zapper(ZapperSlot::Main, |zapper| {
            zapper.axes[0].index = pad_map::LEFT_STICK_X;
            zapper.pad = PadRef::Pad("Another Pad".to_owned());
        });
    });
    assert!(sample(&mut source, &mut hub)
        .player_one
        .contains(InputAction::RIGHT));
}

// ---- Persistence and the former settings ----

/// The Zappers and the guns' calibrations are written in `input.json` and read back.
#[test]
fn the_zappers_are_kept_in_the_bindings_file() {
    let root = TemporaryRoot::new("zax-zapper");
    let paths = UserDataPaths::resolve(Some(root.path()), None, None);
    let mut store = FileInputBindingStore::new(paths.clone(), OffsetDateTime::now_utc);
    let mut bindings = InputBindings::new();
    assert!(!bindings.zappers_saved());
    bindings.edit_zapper(ZapperSlot::Main, |zapper| {
        zapper.mode = AimMode::Raw;
        zapper.raw_device = r"\\?\HID#VID_16C0&PID_0F38".to_owned();
        zapper.zone = AimZone::Window;
    });
    bindings.edit_zapper(ZapperSlot::Second, |zapper| {
        zapper.mode = AimMode::StickRelative;
        zapper.pad = PadRef::Player(1);
        zapper.speed = 3.0;
        zapper.set_triggers(
            ZapperAction::Trigger,
            &[TriggerBinding::aim_pad(PhysicalControl::button(
                pad_map::RIGHT_BUMPER,
            ))],
        );
    });
    let calibration = GunCalibration::new(
        [[10.0, 12.0], [1900.0, 8.0], [1905.0, 1070.0], [6.0, 1075.0]],
        [0.0, 0.0, 1920.0, 1080.0],
    );
    assert!(calibration.is_some());
    bindings.set_gun_calibration(r"\\?\HID#VID_16C0&PID_0F38", calibration);
    store.save(&bindings);
    let mut read = InputBindings::new();
    store.load(&mut read);
    assert!(read.zappers_saved());
    for slot in ZapperSlot::ALL {
        assert_eq!(bindings.zapper(slot), read.zapper(slot));
    }
    assert_eq!(
        calibration.as_ref(),
        read.gun_calibration(r"\\?\HID#VID_16C0&PID_0F38")
    );
    assert_eq!(None, read.gun_calibration("another gun"));
    // A file without Zappers (an earlier version's) leaves them on their defaults, not saved.
    let text = std::fs::read_to_string(&paths.input_file).unwrap();
    let mut root_node: Value = serde_json::from_str(&text).unwrap();
    root_node.as_object_mut().unwrap().remove("zappers");
    std::fs::write(&paths.input_file, root_node.to_string()).unwrap();
    let mut former = InputBindings::new();
    store.load(&mut former);
    assert!(!former.zappers_saved());
    assert_eq!(&ZapperConfig::default(), former.zapper(ZapperSlot::Main));
}

/// The single Zapper of the former settings becomes the Zapper of port 2.
#[test]
fn the_former_settings_become_the_zapper_of_port_two() {
    let former: Map<String, Value> = json!({
        "input.zapper_aim": 3,
        "input.zapper_pad": "Pad Two",
        "input.zapper_axis_x": 2,
        "input.zapper_axis_y": 3,
        "input.zapper_invert_y": true,
        "input.zapper_deadzone": 0.3,
        "input.zapper_speed": 2.5,
        "input.zapper_trigger": 5,
        "input.zapper_offscreen": -1,
    })
    .as_object()
    .cloned()
    .unwrap();
    let mut bindings = InputBindings::new();
    assert!(migrate_former_zapper(&mut bindings, &former));
    let zapper = bindings.zapper(ZapperSlot::Main);
    assert_eq!(AimMode::StickRelative, zapper.mode);
    assert_eq!(PadRef::Pad("Pad Two".to_owned()), zapper.pad);
    assert_eq!(
        [
            AimAxis {
                index: 2,
                invert: false
            },
            AimAxis {
                index: 3,
                invert: true
            }
        ],
        zapper.axes
    );
    assert_eq!((0.3, 2.5), (zapper.dead_zone, zapper.speed));
    let actions = zapper.actions();
    assert_eq!(
        vec![TriggerBinding::aim_pad(PhysicalControl::button(
            pad_map::RIGHT_BUMPER
        ))],
        actions.trigger
    );
    assert_eq!(Vec::<TriggerBinding>::new(), actions.offscreen);
    // The second Zapper is untouched.
    assert_eq!(&ZapperConfig::default(), bindings.zapper(ZapperSlot::Second));
    // The RawInput device, with the default buttons: nothing chosen for the triggers.
    let raw: Map<String, Value> = json!({
        "input.zapper_aim": 1,
        "input.zapper_device": "gun path",
    })
    .as_object()
    .cloned()
    .unwrap();
    let mut bindings = InputBindings::new();
    assert!(migrate_former_zapper(&mut bindings, &raw));
    let zapper = bindings.zapper(ZapperSlot::Main);
    assert_eq!((AimMode::Raw, "gun path"), (zapper.mode, zapper.raw_device.as_str()));
    assert!(!zapper.has_chosen_actions(ModeFamily::Stick));
    // Nothing to take over: no former setting, or Zappers the file already holds.
    let mut bindings = InputBindings::new();
    assert!(!migrate_former_zapper(&mut bindings, &Map::new()));
    bindings.load_zapper(ZapperSlot::Main, ZapperConfig::default());
    assert!(!migrate_former_zapper(&mut bindings, &former));
    assert_eq!(AimMode::System, bindings.zapper(ZapperSlot::Main).mode);
}

/// The settings file hands the former Zapper settings over and no longer writes them.
#[test]
fn the_settings_file_hands_the_former_zapper_settings_over() {
    let root = TemporaryRoot::new("zax-zapper-settings");
    let paths = UserDataPaths::resolve(Some(root.path()), None, None);
    std::fs::create_dir_all(paths.settings_file.parent().unwrap()).unwrap();
    std::fs::write(
        &paths.settings_file,
        json!({
            "schemaVersion": 1,
            "values": { "input.zapper_aim": 2, "input.zapper_deadzone": 0.25, "ui.show_fps": true },
        })
        .to_string(),
    )
    .unwrap();
    let mut store = SettingsStore::new(&paths);
    let mut model = SettingsModel::new();
    store.load(&mut model, OffsetDateTime::now_utc());
    let mut bindings = InputBindings::new();
    assert!(migrate_former_zapper(&mut bindings, store.retired_settings()));
    let zapper = bindings.zapper(ZapperSlot::Main);
    assert_eq!((AimMode::StickAbsolute, 0.25), (zapper.mode, zapper.dead_zone));
    store.save(&model);
    let written = std::fs::read_to_string(&paths.settings_file).unwrap();
    assert!(!written.contains("zapper"), "{written}");
    assert!(written.contains("ui.show_fps"), "{written}");
}

// ---- The Bandai Hyper Shot ----

/// The buttons of a Hyper Shot are read from the aiming pad as the pad buttons the game takes
/// them as: its d-pad and, for a Wii Remote, the Nunchuk's stick, Z and C for the grenade.
#[test]
fn the_buttons_of_a_hyper_shot_are_read_from_the_aiming_pad() {
    let (pad, hub) = one_pad();
    let at = frame(&hub, [Some("Pad One"), None]);
    let held = |config: &ZapperConfig| gun_buttons_with(config, &at, &mut NoRawDevices);

    // The pointer aims: the gun's buttons are player one's pad and keys alone.
    assert_eq!(InputAction::NONE, held(&ZapperConfig::default()));

    let config = stick(AimMode::StickAbsolute, AimZone::Picture);
    assert_eq!(InputAction::NONE, held(&config));
    pad.press(pad_map::SOUTH).press(pad_map::D_PAD_LEFT);
    assert_eq!(InputAction::B | InputAction::LEFT, held(&config));
    pad.release_all().press(pad_map::START).press(pad_map::BACK);
    assert_eq!(InputAction::START | InputAction::SELECT, held(&config));
    // The stick aims, it does not move.
    pad.release_all().axis(pad_map::LEFT_STICK_Y, 1.0);
    assert_eq!(InputAction::NONE, held(&config));

    // A Wii Remote: the Nunchuk's stick moves (a pad counts its vertical axes upwards).
    let mut remote = stick(AimMode::WiiRemote, AimZone::Window);
    assert_eq!(InputAction::UP, held(&remote));
    pad.release_all().axis(pad_map::LEFT_STICK_X, -1.0);
    assert_eq!(InputAction::LEFT, held(&remote));
    pad.release_all().trigger(pad_map::LEFT_TRIGGER, 1.0);
    assert_eq!(InputAction::B, held(&remote));
    pad.release_all().press(pad_map::LEFT_BUMPER);
    assert_eq!(InputAction::B, held(&remote));

    // A button the player gave a key of its own.
    remote.set_triggers(
        ZapperAction::Button(GunButton::Grenade),
        &[TriggerBinding::aim_pad(PhysicalControl::button(pad_map::EAST))],
    );
    assert_eq!(InputAction::NONE, held(&remote));
    pad.release_all().press(pad_map::EAST);
    assert_eq!(InputAction::B, held(&remote));
}

/// The Hyper Shot's buttons and its tick box go through the persisted form; the triggers a
/// player chose before the buttons existed keep their family's default buttons.
#[test]
fn the_hyper_shot_goes_through_the_persisted_form() {
    let mut config = stick(AimMode::WiiRemote, AimZone::Window);
    assert!(config.hyper_shot);
    config.hyper_shot = false;
    config.set_triggers(
        ZapperAction::Button(GunButton::Up),
        &[TriggerBinding::new(
            TriggerDevice::Keyboard,
            TriggerControl::Physical(PhysicalControl::key(Key::W.code())),
        )],
    );
    let read = ZapperConfig::read(&config.write());
    assert_eq!(config, read);
    assert!(!read.hyper_shot);
    assert_eq!(1, read.actions().of(ZapperAction::Button(GunButton::Up)).len());

    // A file from before: the trigger chosen, no button written.
    let mut former = config.write();
    let actions = former["actions"]["wiiRemote"].as_object_mut().unwrap();
    actions.remove("buttons");
    former.as_object_mut().unwrap().remove("hyperShot");
    let read = ZapperConfig::read(&former);
    assert!(read.hyper_shot);
    let defaults = ZapperConfig::default().actions_of(ModeFamily::Remote);
    assert_eq!(defaults.buttons, read.actions().buttons);
    assert_eq!(2, defaults.of(ZapperAction::Button(GunButton::Up)).len());
}

// ---- The paddle, the mouse, the mat ----

/// The eight bits of the paddle's knob as the game reads them, and whether its button is held.
fn paddle_read(ports: &mut zax_nes::input::InputPorts) -> (u8, bool) {
    ports.write(1, 10);
    ports.write(0, 14);
    let bits: Vec<u8> = (0..8).map(|_| ports.read(1, 0, 1_000, |_| false)).collect();
    let knob = bits.iter().fold(0_u8, |value, bit| (value << 1) | ((bit >> 4) & 1));
    (!knob, bits[0] & 0x08 != 0)
}

/// The Arkanoid paddle on an axis: where the axis of the chosen device is, is where the knob is;
/// A of player one's pad is its button while nothing is bound to it.
#[test]
fn the_paddle_follows_an_axis_of_the_chosen_device() {
    use zax_app::input::accessory_input::drive;
    use zax_app::input::paddle::{KnobSource, PaddleConfig};
    use zax_nes::input::{Accessory, InputPorts};
    let (pad, hub) = one_pad();
    let at = frame(&hub, [Some("Pad One"), None]);
    let mut bindings = InputBindings::new();
    bindings.set_paddle(PaddleConfig {
        source: KnobSource::Axis,
        axis: pad_map::LEFT_STICK_X,
        ..PaddleConfig::default()
    });
    let mut aimer = ZapperAimer::default();
    let mut ports = InputPorts::new();

    pad.axis(pad_map::LEFT_STICK_X, 1.0);
    drive(Accessory::VausNes, &bindings, &mut aimer, &at, &mut ports);
    assert_eq!(Accessory::VausNes, ports.accessory());
    assert_eq!((244, false), paddle_read(&mut ports));
    pad.axis(pad_map::LEFT_STICK_X, -1.0).press(pad_map::SOUTH);
    drive(Accessory::VausNes, &bindings, &mut aimer, &at, &mut ports);
    assert_eq!((84, true), paddle_read(&mut ports));
    // Turned round.
    bindings.set_paddle(PaddleConfig {
        source: KnobSource::Axis,
        axis: pad_map::LEFT_STICK_X,
        invert: true,
        ..PaddleConfig::default()
    });
    drive(Accessory::VausNes, &bindings, &mut aimer, &at, &mut ports);
    assert_eq!((244, true), paddle_read(&mut ports));

    // No accessory: the port is a pad's again.
    drive(Accessory::None, &bindings, &mut aimer, &at, &mut ports);
    assert_eq!(Accessory::None, ports.accessory());
}

/// By default player one's L2 and R2 turn the paddle's knob, the deeper the faster, and A is its
/// button (owner request, 2026-12-09).
#[test]
fn by_default_the_pads_triggers_turn_the_paddles_knob() {
    use zax_app::input::accessory_input::drive;
    use zax_nes::input::{Accessory, InputPorts};
    let (pad, hub) = one_pad();
    let mut at = frame(&hub, [Some("Pad One"), None]);
    at.seconds = 0.1;
    let bindings = InputBindings::new();
    let mut aimer = ZapperAimer::default();
    let mut ports = InputPorts::new();
    // Nothing pressed: the knob rests in the middle.
    drive(Accessory::VausNes, &bindings, &mut aimer, &at, &mut ports);
    assert_eq!((164, false), paddle_read(&mut ports));
    // R2 all the way for a tenth of a second at 1.5 travels a second: 0.65 across.
    pad.trigger(pad_map::RIGHT_TRIGGER, 1.0).press(pad_map::SOUTH);
    drive(Accessory::VausNes, &bindings, &mut aimer, &at, &mut ports);
    assert_eq!((84 + 104, true), paddle_read(&mut ports));
}

/// The mat's buttons are the keys and the pad buttons the player gave them, none at first; the
/// Super NES mouse follows the system pointer.
#[test]
fn the_mat_and_the_mouse_are_read_as_they_are_set() {
    use zax_app::input::zapper_config::MAT_BUTTONS;
    let (pad, hub) = one_pad();
    let mut keyboard = FakeKeyboard::default();
    let mut config = ZapperConfig::default();
    assert_eq!(12, MAT_BUTTONS);
    assert!(config.actions().mat.iter().all(Vec::is_empty));
    config.set_triggers(
        ZapperAction::Mat(0),
        &[TriggerBinding::new(
            TriggerDevice::Keyboard,
            TriggerControl::Physical(PhysicalControl::key(Key::A.code())),
        )],
    );
    config.set_triggers(
        ZapperAction::Mat(11),
        &[TriggerBinding::new(
            TriggerDevice::Pad("Pad One".to_owned()),
            TriggerControl::Physical(PhysicalControl::button(pad_map::SOUTH)),
        )],
    );
    assert_eq!(config, ZapperConfig::read(&config.write()));

    let mut aimer = ZapperAimer::default();
    keyboard.press(Key::A.code());
    {
        let mut at = frame(&hub, [None, None]);
        at.keyboard = Some(&keyboard);
        assert_eq!(0b0000_0000_0001, aimer.mat_buttons(&config, &at));
        pad.press(pad_map::SOUTH);
        assert_eq!(0b1000_0000_0001, aimer.mat_buttons(&config, &at));
    }

    // The mouse: nothing on the first frame, then what the pointer moved, scaled.
    let mut mouse = ZapperConfig::default();
    mouse.speed = 2.0;
    let mut at = frame(&hub, [None, None]);
    at.pointer = [100.0, 100.0];
    assert_eq!((0, 0, 0), aimer.mouse_motion(&mouse, &at));
    at.pointer = [103.0, 98.5];
    at.mouse_buttons = 1 << MOUSE_LEFT;
    assert_eq!((6, -3, 1), aimer.mouse_motion(&mouse, &at));
    aimer.release_mouse();
    at.pointer = [500.0, 500.0];
    assert_eq!((0, 0, 1), aimer.mouse_motion(&mouse, &at));
}

/// The boxes of buttons: a button bound to nothing has its default (the Party Tap's on the keys
/// 1 to 6, the punching bag on player one's pad); a binding of the player replaces it.
#[test]
fn the_boxes_of_buttons_have_defaults_the_player_can_replace() {
    use zax_app::input::zapper_config::ButtonBox;
    let (pad, hub) = one_pad();
    let mut keyboard = FakeKeyboard::default();
    let mut config = ZapperConfig::default();
    let mut aimer = ZapperAimer::default();
    keyboard.press(Key::Number3.code());
    pad.press(pad_map::LEFT_BUMPER);
    {
        let mut at = frame(&hub, [Some("Pad One"), None]);
        at.keyboard = Some(&keyboard);
        assert_eq!(0b100, aimer.box_buttons(&config, ButtonBox::PartyTap, &at));
        assert_eq!(0b1, aimer.box_buttons(&config, ButtonBox::ExcitingBoxing, &at));
    }
    // Button 3 of the Party Tap on the A key instead.
    config.set_triggers(
        ZapperAction::Box(2),
        &[TriggerBinding::new(
            TriggerDevice::Keyboard,
            TriggerControl::Physical(PhysicalControl::key(Key::A.code())),
        )],
    );
    assert_eq!(config, ZapperConfig::read(&config.write()));
    let mut at = frame(&hub, [Some("Pad One"), None]);
    at.keyboard = Some(&keyboard);
    assert_eq!(0, aimer.box_buttons(&config, ButtonBox::PartyTap, &at));
}

/// Owner request (2026-12-09): a gun set to a centred 4:3 area of a wide screen in its own tool
/// reports its whole travel across that screen; its point is placed in that area. Kept with
/// the settings.
#[test]
fn a_gun_set_to_a_centred_4_3_area_aims_in_it() {
    use zax_app::input::zapper_config::{gun_point, GunArea};
    let state = RawMouseState {
        // Three quarters across a 1920 x 1080 screen.
        absolute: Some([1440.0, 540.0]),
        screen: Some([0.0, 0.0, 1920.0, 1080.0]),
        moved: [0.0, 0.0],
        buttons: 0,
    };
    assert_eq!(Some([1440.0, 540.0]), gun_point(&state, GunArea::Screen));
    // The area is 1440 wide from 240: three quarters of it is 1320.
    assert_eq!(Some([1320.0, 540.0]), gun_point(&state, GunArea::Centred4x3));
    // A device that reports no point aims nowhere.
    assert_eq!(None, gun_point(&RawMouseState::default(), GunArea::Centred4x3));
    let mut config = ZapperConfig::default();
    assert_eq!(GunArea::Screen, config.gun_area);
    config.gun_area = GunArea::Centred4x3;
    assert_eq!(config, ZapperConfig::read(&config.write()));
}
