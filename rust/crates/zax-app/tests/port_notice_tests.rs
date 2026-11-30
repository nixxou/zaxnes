//! Lot CONTROLLER, phase P3: the notices of the devices (a game's accessory and what aims it,
//! a game that expects a gun while the mouse aims, a pad plugged in), and the Zapper whose
//! aiming device is not there, aimed with the system pointer meanwhile.
#![allow(clippy::expect_used, clippy::unwrap_used)] // test code

mod common;

use common::{FakeGamepad, FakeGamepadHub, LoopHarness, SyntheticRom};
use zax_app::emulation::commands::{Command, CommandArgs};
use zax_app::emulation::game_ports::PortDevice;
use zax_app::input::port_notices::{pad_notice, ports_notice, zapper_aims};
use zax_app::input::zapper_aim::{
    aim_device, AimDevice, AimFrame, AimTarget, RawPresence, ZapperAimer,
};
use zax_app::input::zapper_config::{AimMode, PadRef, ZapperConfig, ZapperSlot, MOUSE_RIGHT};
use zax_app::input::InputBindings;
use zax_app::ui::strings::{self, UiLanguage};
use zax_platform::input::raw_mouse::RawMouseInfo;

/// The interface language of a test (it is thread-local), put back at the end.
struct Language(UiLanguage);

impl Language {
    fn set(language: UiLanguage) -> Self {
        let previous = strings::language();
        strings::set_language(language);
        Self(previous)
    }
}

impl Drop for Language {
    fn drop(&mut self) {
        strings::set_language(self.0);
    }
}

fn of_mode(mode: AimMode) -> ZapperConfig {
    let mut config = ZapperConfig::default();
    config.mode = mode;
    config
}

fn one_pad() -> (FakeGamepad, FakeGamepadHub) {
    let pad = FakeGamepad::new("Pad One");
    let mut hub = FakeGamepadHub::default();
    hub.plug(&pad);
    (pad, hub)
}

fn gun(id: &str, name: &str) -> RawMouseInfo {
    RawMouseInfo {
        id: id.to_owned(),
        name: name.to_owned(),
    }
}

/// A frame of the aim: the pointer in the window, the right button of the mouse held.
fn frame<'a>(hub: &'a FakeGamepadHub, pads: [Option<&'static str>; 2]) -> AimFrame<'a> {
    AimFrame {
        size: [1280.0, 720.0],
        window: Some([0.0, 0.0, 1280.0, 720.0]),
        hub,
        player_pads: pads,
        keyboard: None,
        pointer: [320.0, 200.0],
        mouse_buttons: 1 << MOUSE_RIGHT,
        cut: [0; 4],
        seconds: 1.0 / 60.0,
        hotkey: None,
        hotkey_held: false,
    }
}

// ------------------------------------------------------------------ the device that aims

/// The device that aims a Zapper is the one it is set to when it is there, and "missing" when
/// it is not: the pad unplugged or given to nobody, the gun absent, no `RawInput` at all.
#[test]
fn the_aiming_device_is_found_or_missing() {
    let (_pad, hub) = one_pad();
    let nothing = FakeGamepadHub::default();
    let none = RawPresence::default();
    assert_eq!(
        AimDevice::Pointer,
        aim_device(&ZapperConfig::default(), &hub, [None, None], none)
    );

    // A stick: the pad of player one, or a precise pad.
    let stick = of_mode(AimMode::StickAbsolute);
    assert_eq!(
        AimDevice::Stick("Pad One".to_owned()),
        aim_device(&stick, &hub, [Some("Pad One"), None], none)
    );
    assert_eq!(
        AimDevice::Missing,
        aim_device(&stick, &hub, [None, None], none),
        "nobody plays player one with a pad"
    );
    assert_eq!(
        AimDevice::Missing,
        aim_device(&stick, &nothing, [Some("Pad One"), None], none),
        "the pad is unplugged"
    );
    let mut precise = of_mode(AimMode::StickRelative);
    precise.pad = PadRef::Pad("Pad One".to_owned());
    assert_eq!(
        AimDevice::Stick("Pad One".to_owned()),
        aim_device(&precise, &hub, [None, None], none)
    );
    assert_eq!(
        AimDevice::Missing,
        aim_device(&precise, &nothing, [None, None], none)
    );

    // A RawInput device: every mouse and gun, or a precise one among those connected.
    let devices = [gun("path-1", "Sinden Lightgun"), gun("path-2", "Mouse")];
    let read = RawPresence {
        running: true,
        devices: &devices,
    };
    let mut raw = of_mode(AimMode::Raw);
    assert_eq!(
        AimDevice::Raw(None),
        aim_device(&raw, &hub, [None, None], read)
    );
    assert_eq!(
        AimDevice::Missing,
        aim_device(&raw, &hub, [None, None], none),
        "RawInput is not read on this system"
    );
    raw.raw_device = "path-1".to_owned();
    assert_eq!(
        AimDevice::Raw(Some("Sinden Lightgun".to_owned())),
        aim_device(&raw, &hub, [None, None], read)
    );
    raw.raw_device = "path-9".to_owned();
    assert_eq!(
        AimDevice::Missing,
        aim_device(&raw, &hub, [None, None], read)
    );
    assert!(AimDevice::Missing.is_the_pointer());
    assert!(AimDevice::Pointer.is_the_pointer());
    assert!(!AimDevice::Raw(None).is_the_pointer());
}

/// A Zapper set to a stick whose pad is not there is aimed with the system pointer, with the
/// pointer's trigger, and goes back to the stick when the pad is.
#[test]
fn a_zapper_whose_pad_is_missing_is_aimed_with_the_pointer() {
    let (pad, hub) = one_pad();
    let nothing = FakeGamepadHub::default();
    let config = of_mode(AimMode::StickAbsolute);
    let mut aimer = ZapperAimer::default();
    let missing = aimer.sample(1, &config, None, &frame(&nothing, [Some("Pad One"), None]));
    assert_eq!(AimTarget::Pointer([320.0, 200.0]), missing.target);
    assert!(missing.trigger, "the right button of the mouse fires");
    assert!(!missing.sight, "the pointer has its cursor");

    pad.axis(0, 1.0);
    let found = aimer.sample(1, &config, None, &frame(&hub, [Some("Pad One"), None]));
    assert!(
        matches!(found.target, AimTarget::Pixel(_)),
        "the stick aims at a pixel of the game picture: {:?}",
        found.target
    );
    assert!(!found.trigger, "the mouse is no longer the trigger");
}

// ------------------------------------------------------------------ the texts

/// The notice of a game's accessory names the game, the port and what aims.
#[test]
fn the_notice_of_an_accessory_names_the_game_the_port_and_the_aim() {
    let _language = Language::set(UiLanguage::English);
    let stick = Some(AimDevice::Stick("Xbox Controller".to_owned()));
    assert_eq!(None, ports_notice("Super Mario Bros.", &[None, None]));
    assert_eq!(
        Some("Duck Hunt \u{b7} Zapper plugged into port 2 \u{b7} aim: stick of Xbox Controller"),
        ports_notice("Duck Hunt", &[None, stick.clone()]).as_deref()
    );
    assert_eq!(
        Some("Vs. Duck Hunt \u{b7} Zapper plugged into port 1 \u{b7} aim: gun Sinden Lightgun"),
        ports_notice(
            "Vs. Duck Hunt",
            &[
                Some(AimDevice::Raw(Some("Sinden Lightgun".to_owned()))),
                None
            ]
        )
        .as_deref()
    );
    assert_eq!(
        Some(
            "Chiller \u{b7} Zappers plugged into ports 1 and 2 \u{b7} aim: RawInput gun or \
             mouse / stick of Xbox Controller"
        ),
        ports_notice("Chiller", &[Some(AimDevice::Raw(None)), stick.clone()]).as_deref()
    );

    strings::set_language(UiLanguage::French);
    assert_eq!(
        Some(
            "Duck Hunt \u{b7} Zapper branché sur le port 2 \u{b7} visée : stick de Xbox Controller"
        ),
        ports_notice("Duck Hunt", &[None, stick.clone()]).as_deref()
    );
    assert_eq!(
        Some(
            "Chiller \u{b7} Zappers branchés sur les ports 1 et 2 \u{b7} visée : stick de Xbox \
             Controller"
        ),
        ports_notice("Chiller", &[stick.clone(), stick]).as_deref()
    );
}

/// A game that expects a gun while the mouse aims (the Zapper left on the pointer, or its
/// device not there) says so.
#[test]
fn a_game_that_expects_a_gun_says_the_mouse_aims() {
    let _language = Language::set(UiLanguage::French);
    let expected = Some("Ce jeu attend un pistolet : la visée passe par la souris");
    assert_eq!(
        expected,
        ports_notice("Duck Hunt", &[None, Some(AimDevice::Pointer)]).as_deref()
    );
    assert_eq!(
        expected,
        ports_notice("Duck Hunt", &[None, Some(AimDevice::Missing)]).as_deref()
    );
    assert_eq!(
        expected,
        ports_notice(
            "Chiller",
            &[
                Some(AimDevice::Stick("Pad One".to_owned())),
                Some(AimDevice::Missing)
            ]
        )
        .as_deref()
    );
    strings::set_language(UiLanguage::English);
    assert_eq!(
        Some("This game expects a light gun: the mouse aims"),
        ports_notice("Duck Hunt", &[None, Some(AimDevice::Pointer)]).as_deref()
    );
}

/// A pad that starts playing a player is announced with its name and the player.
#[test]
fn a_pad_plugged_in_is_announced_with_its_player() {
    let _language = Language::set(UiLanguage::French);
    assert_eq!(
        "Manette 8BitDo Pro 2 branchée \u{b7} joue J2",
        pad_notice("8BitDo Pro 2", 1)
    );
    strings::set_language(UiLanguage::English);
    assert_eq!(
        "Controller 8BitDo Pro 2 plugged in \u{b7} plays P1",
        pad_notice("8BitDo Pro 2", 0)
    );
}

// ------------------------------------------------------------------ from the game to the text

/// From a game's start to its notice: the host says which ports hold a Zapper, the bindings
/// which device aims each, and the text follows.
#[test]
fn a_game_with_a_zapper_is_announced_when_it_starts() {
    let _language = Language::set(UiLanguage::English);
    let mut harness = LoopHarness::create();
    let rom = harness.write_rom(&SyntheticRom::counter(), "gun.nes");
    harness
        .catalog()
        .add_with("gun", Some(&rom), None, false, Some("Gun Game"));
    harness.run_with(Command::LaunchGame, CommandArgs::of_text("gun"));
    // No accessory: the start of the game is announced by nothing.
    let started = harness.host.take_ports_notice().expect("the game started");
    let (_pad, hub) = one_pad();
    let mut bindings = InputBindings::new();
    let mut aimer = ZapperAimer::default();
    let pads = [Some("Pad One"), None];
    let aims = zapper_aims(started.plan.zappers(), &bindings, &mut aimer, &hub, pads);
    assert_eq!([None, None], aims);
    assert_eq!(None, ports_notice(&started.title, &aims));

    // The player plugs a Zapper: the Zapper is still on the pointer.
    harness.host.set_game_port(1, Some(PortDevice::Zapper));
    let plugged = harness
        .host
        .take_ports_notice()
        .expect("a Zapper is plugged");
    let aims = zapper_aims(plugged.plan.zappers(), &bindings, &mut aimer, &hub, pads);
    assert_eq!([None, Some(AimDevice::Pointer)], aims);
    assert_eq!(
        Some("This game expects a light gun: the mouse aims"),
        ports_notice(&plugged.title, &aims).as_deref()
    );

    // Once the Zapper is set to player one's stick, the notice names the game and the pad.
    bindings.edit_zapper(ZapperSlot::Main, |config| {
        config.mode = AimMode::StickRelative;
    });
    let aims = zapper_aims(plugged.plan.zappers(), &bindings, &mut aimer, &hub, pads);
    assert_eq!(
        Some("Gun Game \u{b7} Zapper plugged into port 2 \u{b7} aim: stick of Pad One"),
        ports_notice(&plugged.title, &aims).as_deref()
    );
    // The pad unplugged: the mouse aims again.
    let aims = zapper_aims(
        plugged.plan.zappers(),
        &bindings,
        &mut aimer,
        &FakeGamepadHub::default(),
        pads,
    );
    assert_eq!([None, Some(AimDevice::Missing)], aims);
}
