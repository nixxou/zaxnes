//! Lot CONTROLLER, phase P3 ("This game"): the ports of the game in play. The five sources and
//! their order, the game database's Zapper games, the player's choice kept by the data CRC of
//! the ROM image, the VS. System cabinet, the profile's `Setting:SetInputType`, the menu's port
//! items and the notice of a game's devices.
#![allow(clippy::expect_used, clippy::unwrap_used)] // test code

mod common;

use common::{LoopHarness, SyntheticRom};
use zax_app::emulation::commands::{Command, CommandArgs};
use zax_app::emulation::game_ports::{
    self, resolve, ConsoleKind, GamePorts, PortDevice, PortInputs, PortNote, PortPlan,
    PortSource, RobChoice, RobSet,
};
use zax_app::persistence::settings_store::SettingsStore;
use zax_core_api::ControllerPortType;
use zax_gamedb::Expansion;
use zax_nes::vs::VsWiring;

/// Duck Hunt (World): a Zapper on port 2 in the header database.
const DUCK_HUNT: u32 = 0x2459_8791;
/// Chiller (USA) (Unl): two Zappers.
const CHILLER: u32 = 0xB79F_2651;

const CONTROLLER: PortDevice = PortDevice::Controller;
const ZAPPER: PortDevice = PortDevice::Zapper;
const NOTHING: PortDevice = PortDevice::Nothing;

// ------------------------------------------------------------------ fixtures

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
/// (the method of `zax-nes`'s `vs_system_tests`: no commercial ROM may be in a test, so a
/// synthetic image is given the CRC of a row of the table).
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

/// The synthetic counter ROM, its data hashing to `wanted`: it stands for the image of that
/// CRC in the game database.
fn rom_of_crc(wanted: u32) -> Vec<u8> {
    let mut image = SyntheticRom::counter();
    // Four bytes of the PRG the program never reaches, well below the vectors.
    force_crc32(&mut image[16..], 0x1000, wanted);
    assert_eq!(wanted, zax_nes::builtin_patches::data_crc(&image));
    image
}

/// A NES 2.0 image of a VS. System game whose header names the device `byte15` (`$04` the
/// sticks, `$07` the VS. Zapper).
fn vs_rom(byte15: u8) -> Vec<u8> {
    let mut image = SyntheticRom::counter();
    image[7] = 0x09; // VS. System, NES 2.0.
    image[15] = byte15;
    image
}

fn with_store() -> LoopHarness {
    LoopHarness::create_with(|options| {
        options.settings_store = Some(SettingsStore::new(&options.paths));
    })
}

fn launch(harness: &mut LoopHarness, id: &str, image: &[u8], title: &str) {
    let rom = harness.write_rom(image, &format!("{id}.nes"));
    harness
        .catalog()
        .add_with(id, Some(&rom), None, false, Some(title));
    harness.run_with(Command::LaunchGame, CommandArgs::of_text(id));
    assert!(harness.host.session().is_some(), "{id} did not start");
}

fn plan(harness: &LoopHarness) -> PortPlan {
    harness.host.game_port_plan().expect("a game is in play")
}

fn core_ports(harness: &LoopHarness) -> [ControllerPortType; 2] {
    [0, 1].map(|port| harness.host.port_type(port))
}

fn sources(plan: &PortPlan) -> [PortSource; 2] {
    plan.ports.map(|port| port.source)
}

// ------------------------------------------------------------------ the order of the sources

/// The five sources, the strongest first; each port takes the first that says something.
#[test]
fn each_port_takes_the_strongest_source_that_speaks() {
    let everything = PortInputs {
        player: GamePorts {
            console: None,
            ports: [None, Some(NOTHING)],
            four_players: None,
            rob: None,
        },
        vs: Some(VsWiring::Zapper),
        expansion: Expansion::TwoZappers,
        profile: Some([CONTROLLER, ZAPPER]),
        japanese: false,
        suggested: None,
    };
    let plan = resolve(&everything);
    // Port 1: the player left it automatic, the cabinet is next (a gun cabinet keeps its two
    // controllers while the core has no VS. Zapper). Port 2: the player.
    assert_eq!([CONTROLLER, NOTHING], plan.devices());
    assert_eq!([PortSource::VsCabinet, PortSource::Player], sources(&plan));
    assert_eq!(PortSource::ALL, plan.sources.map(|line| line.source));
    assert_eq!([None, Some(NOTHING)], plan.line(PortSource::Player));
    assert_eq!(
        [Some(CONTROLLER), Some(CONTROLLER)],
        plan.line(PortSource::VsCabinet)
    );
    assert_eq!(
        Some(PortNote::VsZapperNotEmulated),
        plan.note(PortSource::VsCabinet)
    );
    assert_eq!(None, plan.note(PortSource::Database));
    assert_eq!([Some(ZAPPER); 2], plan.line(PortSource::Database));
    assert_eq!(
        [Some(CONTROLLER), Some(ZAPPER)],
        plan.line(PortSource::Profile)
    );
    assert_eq!([Some(CONTROLLER); 2], plan.line(PortSource::ConsoleDefault));

    // Without the cabinet the database is next, then the profile, then the default.
    let no_cabinet = PortInputs {
        vs: None,
        player: GamePorts::default(),
        ..everything
    };
    let plan = resolve(&no_cabinet);
    assert_eq!([ZAPPER, ZAPPER], plan.devices());
    assert_eq!([PortSource::Database; 2], sources(&plan));
    let profile_only = PortInputs {
        expansion: Expansion::Controllers,
        ..no_cabinet
    };
    let plan = resolve(&profile_only);
    assert_eq!([CONTROLLER, ZAPPER], plan.devices());
    assert_eq!([PortSource::Profile; 2], sources(&plan));
    assert_eq!([None, None], plan.line(PortSource::Database));
    // The profile's ports are left to its scripts: nothing is locked.
    assert_eq!([None, None], plan.locks());
    let nothing = PortInputs {
        profile: None,
        ..profile_only
    };
    assert_eq!([PortSource::ConsoleDefault; 2], sources(&resolve(&nothing)));
}

/// The devices of a source stronger than the profile are held whatever its scripts ask.
#[test]
fn a_source_stronger_than_the_profile_locks_its_port() {
    let plan = resolve(&PortInputs {
        player: GamePorts {
            console: None,
            ports: [Some(NOTHING), None],
            four_players: None,
            rob: None,
        },
        expansion: Expansion::ZapperPort2,
        ..PortInputs::default()
    });
    assert_eq!(
        [
            Some(ControllerPortType::Empty),
            Some(ControllerPortType::Zapper)
        ],
        plan.locks()
    );
    assert_eq!([false, true], plan.zappers());
}

/// The console: the player's choice, a cabinet for a VS image, a Famicom for a Japanese image,
/// a NES otherwise. A VS image the player puts on a NES is not wired as a cabinet.
#[test]
fn the_console_follows_the_image_unless_the_player_chose_it() {
    let console = |inputs: &PortInputs| {
        let plan = resolve(inputs);
        (plan.console.value, plan.console.source)
    };
    assert_eq!(
        (ConsoleKind::Nes, PortSource::ConsoleDefault),
        console(&PortInputs::default())
    );
    let japanese = PortInputs {
        japanese: true,
        ..PortInputs::default()
    };
    assert_eq!(
        (ConsoleKind::Famicom, PortSource::Database),
        console(&japanese)
    );
    let cabinet = PortInputs {
        vs: Some(VsWiring::Zapper),
        japanese: true,
        ..PortInputs::default()
    };
    assert_eq!((ConsoleKind::Vs, PortSource::VsCabinet), console(&cabinet));
    assert_eq!([CONTROLLER, CONTROLLER], resolve(&cabinet).devices());
    let on_a_nes = PortInputs {
        player: GamePorts {
            console: Some(ConsoleKind::Nes),
            ports: [None, None],
            four_players: None,
            rob: None,
        },
        ..cabinet
    };
    assert_eq!((ConsoleKind::Nes, PortSource::Player), console(&on_a_nes));
    let plan = resolve(&on_a_nes);
    assert_eq!([None, None], plan.line(PortSource::VsCabinet));
    assert_eq!([CONTROLLER, CONTROLLER], plan.devices());
    // The cabinet's sticks win over a database row of the same image.
    let sticks = PortInputs {
        vs: Some(VsWiring::PlayerOneOnPort1),
        expansion: Expansion::ZapperPort2,
        ..PortInputs::default()
    };
    assert_eq!([CONTROLLER, CONTROLLER], resolve(&sticks).devices());
    assert_eq!([PortSource::VsCabinet; 2], sources(&resolve(&sticks)));
}

// ------------------------------------------------------------------ the game database

/// Duck Hunt starts with a Zapper on port 2, and says the database chose it.
#[test]
fn a_zapper_game_of_the_database_starts_with_its_zapper() {
    let mut harness = LoopHarness::create();
    launch(&mut harness, "duck", &rom_of_crc(DUCK_HUNT), "Duck Hunt");
    let plan = plan(&harness);
    assert_eq!([CONTROLLER, ZAPPER], plan.devices());
    assert_eq!([PortSource::Database; 2], sources(&plan));
    assert_eq!(
        [ControllerPortType::Controller, ControllerPortType::Zapper],
        core_ports(&harness)
    );
    assert_eq!([false, true], harness.host.zapper_ports());
    assert_eq!(ConsoleKind::Nes, plan.console.value);
}

/// Chiller takes two Zappers; a game the database names no Zapper for keeps two controllers.
#[test]
fn a_two_zapper_game_gets_both_and_another_game_none() {
    let mut harness = LoopHarness::create();
    launch(&mut harness, "chiller", &rom_of_crc(CHILLER), "Chiller");
    assert_eq!([ZAPPER, ZAPPER], plan(&harness).devices());
    assert_eq!([ControllerPortType::Zapper; 2], core_ports(&harness));

    // The next game goes back to what is known of it: nothing.
    launch(&mut harness, "plain", &SyntheticRom::counter(), "Plain");
    let plan = plan(&harness);
    assert_eq!([CONTROLLER, CONTROLLER], plan.devices());
    assert_eq!([PortSource::ConsoleDefault; 2], sources(&plan));
    assert_eq!([ControllerPortType::Controller; 2], core_ports(&harness));
}

// ------------------------------------------------------------------ the player's choice

/// The player's choice wins over the database, is kept by the data CRC of the ROM image over a
/// restart (wherever the file is), and "back to automatic" forgets it.
#[test]
fn the_players_choice_is_kept_for_the_game_and_can_be_reset() {
    let mut harness = with_store();
    launch(&mut harness, "duck", &rom_of_crc(DUCK_HUNT), "Duck Hunt");
    harness.host.set_game_port(1, Some(CONTROLLER));
    harness.host.set_game_port(0, Some(NOTHING));
    harness.host.set_game_console(Some(ConsoleKind::Famicom));
    let chosen = plan(&harness);
    assert_eq!([NOTHING, CONTROLLER], chosen.devices());
    assert_eq!([PortSource::Player; 2], sources(&chosen));
    assert_eq!(
        [ControllerPortType::Empty, ControllerPortType::Controller],
        core_ports(&harness)
    );
    assert_eq!(
        Some(ZAPPER),
        chosen.line(PortSource::Database)[1],
        "the database still says what it says"
    );
    harness.host.shutdown();

    // Another program start, the same image under another name and id.
    let mut harness = harness.restart_with(|options, _| {
        options.settings_store = Some({
            let mut store = SettingsStore::new(&options.paths);
            store.load(
                &mut options.settings,
                time::OffsetDateTime::from_unix_timestamp(0).unwrap(),
            );
            store
        });
    });
    launch(&mut harness, "canard", &rom_of_crc(DUCK_HUNT), "Canard");
    let kept = plan(&harness);
    assert_eq!([NOTHING, CONTROLLER], kept.devices());
    assert_eq!(ConsoleKind::Famicom, kept.console.value);
    assert_eq!(PortSource::Player, kept.console.source);
    assert_eq!(
        GamePorts {
            console: Some(ConsoleKind::Famicom),
            ports: [Some(NOTHING), Some(CONTROLLER)],
            four_players: None,
            rob: None,
        },
        harness.host.game_ports_choice()
    );
    assert_eq!(
        [ControllerPortType::Empty, ControllerPortType::Controller],
        core_ports(&harness)
    );
    // Another game is not concerned.
    launch(&mut harness, "chiller", &rom_of_crc(CHILLER), "Chiller");
    assert_eq!([ZAPPER, ZAPPER], plan(&harness).devices());
    assert!(harness.host.game_ports_choice().is_auto());

    // Back to automatic for Duck Hunt.
    launch(&mut harness, "canard", &rom_of_crc(DUCK_HUNT), "Canard");
    harness.host.reset_game_ports();
    let auto = plan(&harness);
    assert_eq!([CONTROLLER, ZAPPER], auto.devices());
    assert_eq!([PortSource::Database; 2], sources(&auto));
    assert_eq!(ConsoleKind::Nes, auto.console.value);
    assert_eq!(
        [ControllerPortType::Controller, ControllerPortType::Zapper],
        core_ports(&harness)
    );
    assert!(harness
        .host
        .settings_store()
        .unwrap()
        .games()
        .ports_for(DUCK_HUNT)
        .is_auto());
}

/// A save state carries the devices of the ports as they were; the ones chosen for the game
/// stay in force when it is loaded.
#[test]
fn loading_a_state_keeps_the_ports_chosen_for_the_game() {
    let mut harness = LoopHarness::create();
    launch(&mut harness, "duck", &rom_of_crc(DUCK_HUNT), "Duck Hunt");
    harness.run_frames(10);
    harness.run(Command::QuickSave);
    harness.host.set_game_port(1, Some(CONTROLLER));
    harness.run_frames(10);
    harness.run(Command::QuickLoad);
    harness.run_frames(2);
    assert_eq!([ControllerPortType::Controller; 2], core_ports(&harness));
    assert_eq!([CONTROLLER, CONTROLLER], plan(&harness).devices());
}

// ------------------------------------------------------------------ the menu's port items

/// The menu's port items are the player's choice for the game; choosing what the automatic
/// choice gives anyway leaves the port automatic.
#[test]
fn the_menu_port_items_are_the_players_choice_for_the_game() {
    let mut harness = with_store();
    launch(&mut harness, "plain", &SyntheticRom::counter(), "Plain");
    let port_two = |device: i32| CommandArgs {
        number: 1,
        text: None,
        number2: device,
    };
    harness.run_with(Command::SetPortType, port_two(1));
    assert_eq!([None, Some(ZAPPER)], harness.host.game_ports_choice().ports);
    assert_eq!(
        [PortSource::ConsoleDefault, PortSource::Player],
        sources(&plan(&harness))
    );
    assert_eq!(
        [ControllerPortType::Controller, ControllerPortType::Zapper],
        core_ports(&harness)
    );
    // The same game again: the Zapper is still there (it was reset to a controller before).
    harness.run_with(Command::LaunchGame, CommandArgs::of_text("plain"));
    assert_eq!(ControllerPortType::Zapper, harness.host.port_type(1));
    // Back to a controller, which is what the automatic choice gives: no choice is kept.
    harness.run_with(Command::SetPortType, port_two(0));
    assert!(harness.host.game_ports_choice().is_auto());
    assert_eq!([ControllerPortType::Controller; 2], core_ports(&harness));

    // On a Zapper game, "controller" is a choice and "Zapper" the way back to automatic.
    launch(&mut harness, "duck", &rom_of_crc(DUCK_HUNT), "Duck Hunt");
    harness.run_with(Command::SetPortType, port_two(0));
    assert_eq!(
        [None, Some(CONTROLLER)],
        harness.host.game_ports_choice().ports
    );
    harness.run_with(Command::SetPortType, port_two(1));
    assert!(harness.host.game_ports_choice().is_auto());
    assert_eq!([PortSource::Database; 2], sources(&plan(&harness)));
}

// ------------------------------------------------------------------ the profile

/// A profile's `Setting:SetInputType` still plugs its Zapper, and the plan says the profile
/// chose it.
#[test]
fn a_profile_script_still_plugs_its_zapper() {
    let mut harness = LoopHarness::create();
    harness.launch_with_script("gun", "function Start() Setting:SetInputType(0, 1) end\n");
    let plan = plan(&harness);
    assert_eq!([CONTROLLER, ZAPPER], plan.devices());
    assert_eq!([PortSource::Profile; 2], sources(&plan));
    assert_eq!(
        [ControllerPortType::Controller, ControllerPortType::Zapper],
        core_ports(&harness)
    );
    // The player's choice wins over it, and going back to automatic gives the port back to
    // the profile.
    harness.host.set_game_port(1, Some(CONTROLLER));
    assert_eq!([ControllerPortType::Controller; 2], core_ports(&harness));
    assert_eq!(
        [PortSource::Profile, PortSource::Player],
        sources(&self::plan(&harness))
    );
    harness.host.reset_game_ports();
    assert_eq!(ControllerPortType::Zapper, harness.host.port_type(1));

    // The next game has no script: nothing is left of what the profile asked.
    launch(&mut harness, "plain", &SyntheticRom::counter(), "Plain");
    assert_eq!([None, None], self::plan(&harness).line(PortSource::Profile));
    assert_eq!([ControllerPortType::Controller; 2], core_ports(&harness));
}

/// The database wins over a profile that asks for two controllers, and the script reads the
/// device really plugged.
#[test]
fn the_database_wins_over_what_a_profile_asks() {
    let mut harness = LoopHarness::create();
    harness.launch_rom_with_script(
        "chiller",
        &rom_of_crc(CHILLER),
        Some(
            "function Start()\n  Setting:SetInputType(0, 0)\n  \
             if Setting:GetInputType(1) == 1 then print('port 2: zapper') end\nend\n",
        ),
    );
    let plan = plan(&harness);
    assert_eq!([ZAPPER, ZAPPER], plan.devices());
    assert_eq!([PortSource::Database; 2], sources(&plan));
    assert_eq!([Some(CONTROLLER); 2], plan.line(PortSource::Profile));
    assert_eq!([ControllerPortType::Zapper; 2], core_ports(&harness));
    assert!(
        harness
            .script_lines()
            .iter()
            .any(|line| line == "port 2: zapper"),
        "{:?}",
        harness.script_lines()
    );
}

// ------------------------------------------------------------------ the VS. System

/// A VS. Zapper cabinet keeps two controllers while the core does not emulate the VS. Zapper
/// (P4: a NES Zapper on its first port took player one's stick away and did not make the gun
/// work), and its line says why; a cabinet with sticks has two controllers; the player may
/// still choose otherwise.
#[test]
fn a_vs_cabinet_is_wired_as_its_header_says() {
    let mut harness = LoopHarness::create();
    launch(&mut harness, "vs-gun", &vs_rom(0x07), "Vs. Gun");
    let gun = plan(&harness);
    assert_eq!(ConsoleKind::Vs, gun.console.value);
    assert_eq!(PortSource::VsCabinet, gun.console.source);
    assert_eq!([CONTROLLER, CONTROLLER], gun.devices());
    assert_eq!([PortSource::VsCabinet; 2], sources(&gun));
    assert_eq!(
        Some(PortNote::VsZapperNotEmulated),
        gun.note(PortSource::VsCabinet)
    );
    assert_eq!([ControllerPortType::Controller; 2], core_ports(&harness));
    assert_eq!([false, false], harness.host.zapper_ports());
    harness.host.set_game_port(0, Some(ZAPPER));
    assert_eq!(
        [ControllerPortType::Zapper, ControllerPortType::Controller],
        core_ports(&harness)
    );

    launch(&mut harness, "vs-sticks", &vs_rom(0x04), "Vs. Sticks");
    let sticks = plan(&harness);
    assert_eq!([CONTROLLER, CONTROLLER], sticks.devices());
    assert_eq!([PortSource::VsCabinet; 2], sources(&sticks));
    assert_eq!(None, sticks.note(PortSource::VsCabinet));
}

// ------------------------------------------------------------------ the notice

/// The devices of a game are announced once when it starts, and again when they change.
#[test]
fn the_devices_of_a_game_are_announced_once() {
    let mut harness = LoopHarness::create();
    assert_eq!(None, harness.host.take_ports_notice());
    launch(&mut harness, "duck", &rom_of_crc(DUCK_HUNT), "Duck Hunt");
    let notice = harness.host.take_ports_notice().expect("a game started");
    assert_eq!("Duck Hunt", notice.title);
    assert_eq!([false, true], notice.plan.zappers());
    assert_eq!(None, harness.host.take_ports_notice());

    harness.host.set_game_port(0, Some(ZAPPER));
    let notice = harness
        .host
        .take_ports_notice()
        .expect("the devices changed");
    assert_eq!([true, true], notice.plan.zappers());
    // Choosing what is already there changes nothing and announces nothing.
    harness.host.set_game_port(1, Some(ZAPPER));
    assert_eq!(None, harness.host.take_ports_notice());
}

// ------------------------------------------------------------------ R.O.B.

/// Gyromite (World): R.O.B. with its gyro set in the header database.
const GYROMITE: u32 = 0x023A_5A32;

/// R.O.B. is in no port: the player's choice for the game first, else the game database while
/// the general setting has the robot with the games made for it.
#[test]
fn rob_follows_the_player_then_the_database() {
    let named = PortInputs {
        expansion: Expansion::RobGyro,
        ..PortInputs::default()
    };
    assert_eq!(Some(RobSet::Gyro), game_ports::rob(true, &named));
    assert_eq!(None, game_ports::rob(false, &named));
    assert_eq!([CONTROLLER; 2], resolve(&named).devices());
    let blocks = PortInputs {
        expansion: Expansion::RobBlock,
        ..PortInputs::default()
    };
    assert_eq!(Some(RobSet::Blocks), game_ports::rob(true, &blocks));
    assert_eq!(None, game_ports::rob(true, &PortInputs::default()));

    let mut chosen = named;
    chosen.player.rob = Some(RobChoice::Off);
    assert_eq!(None, game_ports::rob(true, &chosen));
    chosen.player.rob = Some(RobChoice::With(RobSet::Blocks));
    assert_eq!(Some(RobSet::Blocks), game_ports::rob(true, &chosen));
    // The player's choice holds without the general setting, and for any game.
    assert_eq!(Some(RobSet::Blocks), game_ports::rob(false, &chosen));
    for choice in RobChoice::ALL {
        assert_eq!(Some(choice), RobChoice::parse(choice.key()));
    }
}

/// The robot stands in front of a game the database names it for, is taken away or given
/// another set for that game, and comes back with "back to automatic"; another game has none
/// until the player puts one there.
#[test]
fn the_robot_of_a_game_is_the_hosts_to_put_and_take_away() {
    let mut harness = with_store();
    launch(&mut harness, "gyro", &rom_of_crc(GYROMITE), "Some robot game");
    let there = |harness: &LoopHarness| {
        harness
            .host
            .session()
            .is_some_and(|session| session.rob().is_some())
    };
    assert_eq!(Some(RobSet::Gyro), harness.host.game_rob());
    assert!(there(&harness));
    assert!(harness.host.game_ports_choice().is_auto());

    harness.host.set_game_rob(Some(RobChoice::Off));
    assert_eq!(None, harness.host.game_rob());
    assert_eq!(Some(RobSet::Gyro), harness.host.game_rob_automatic());
    assert!(!there(&harness));
    assert!(!harness.host.game_ports_choice().is_auto());

    harness.host.set_game_rob(Some(RobChoice::With(RobSet::Blocks)));
    assert_eq!(Some(RobSet::Blocks), harness.host.game_rob());
    assert!(there(&harness));

    harness.host.reset_game_ports();
    assert_eq!(Some(RobSet::Gyro), harness.host.game_rob());
    assert!(there(&harness));

    // The general setting: no robot unless the player chose one for the game.
    harness.host.update_settings(|model| {
        model.set(
            zax_settings::catalogue::SettingId::VideoRobEnabled,
            zax_settings::values::SettingValue::Bool(false),
        );
    });
    harness.host.follow_game_rob();
    assert_eq!(None, harness.host.game_rob());
    assert!(!there(&harness));
    harness.host.set_game_rob(Some(RobChoice::With(RobSet::Gyro)));
    assert!(there(&harness));

    // Another game: none, until the player puts one there.
    let mut harness = with_store();
    launch(&mut harness, "duck", &rom_of_crc(DUCK_HUNT), "Duck Hunt");
    assert_eq!(None, harness.host.game_rob());
    assert!(!there(&harness));
    harness.host.set_game_rob(Some(RobChoice::With(RobSet::Blocks)));
    assert!(there(&harness));
}

/// The camera's controls are the robot's on request, while a robot is there; a game without
/// one has nothing to give them to.
#[test]
fn the_cameras_controls_go_to_the_robot_on_request() {
    let args = CommandArgs::default();
    let mut harness = with_store();
    launch(&mut harness, "gyro", &rom_of_crc(GYROMITE), "Some robot game");
    // The robot's from the start; the command gives them to the game and back.
    assert!(harness.host.robot_camera());
    assert!(harness.host.is_checked(Command::ToggleRobotCamera));
    assert!(harness.host.can_execute(Command::ToggleRobotCamera, &args));
    harness.run_with(Command::ToggleRobotCamera, args.clone());
    assert!(!harness.host.robot_camera());
    harness.run_with(Command::ToggleRobotCamera, args.clone());
    assert!(harness.host.robot_camera());
    // The robot taken away: the controls are the game's again.
    harness.host.set_game_rob(Some(RobChoice::Off));
    assert!(!harness.host.robot_camera());
    assert!(!harness.host.can_execute(Command::ToggleRobotCamera, &args));
}

/// A savestate keeps the robot (the extensions' section of the file, member `rob`): loading it
/// puts the robot back where it was. A state of a game without a robot has no such section, and
/// a file with a member nobody knows still loads.
#[test]
fn a_savestate_brings_the_robot_back() {
    use zax_app::persistence::save_state_file;
    let robot = |harness: &LoopHarness| {
        let session = harness.host.session().expect("a game");
        session.rob().expect("a robot").save()
    };
    let mut harness = with_store();
    launch(&mut harness, "gyro", &rom_of_crc(GYROMITE), "Some robot game");
    harness.run_frames(40);
    harness.run_with(Command::SaveSlot, CommandArgs::of_number(1));
    let saved = robot(&harness);

    let file = std::fs::read(harness.host.slot_state_file("1")).unwrap();
    let mut content = save_state_file::try_read(&file).expect("a readable state");
    let extensions = save_state_file::read_extensions(&content.extensions);
    assert_eq!(Some("gyro"), extensions["rob"]["set"].as_str());
    assert_eq!(Some(1), extensions["rob"]["version"].as_u64());

    // The robot goes on with its switch-on movement, then the state brings it back.
    harness.run_frames(90);
    assert_ne!(saved, robot(&harness));
    harness.run_with(Command::LoadSlot, CommandArgs::of_number(1));
    assert_eq!(saved, robot(&harness));

    // A member nobody knows beside the robot's: the file reads, the robot's is still there.
    let mut more = extensions;
    more.insert("something_else".to_owned(), serde_json::json!({ "a": 1 }));
    content.extensions = save_state_file::extensions_bytes(&more);
    let again = save_state_file::try_read(&save_state_file::write(&content)).expect("readable");
    assert_eq!(content, again);
    // No extension: no section, and the file is the seven sections' it always was.
    content.extensions.clear();
    let plain = save_state_file::write(&content);
    assert_eq!(
        Vec::<u8>::new(),
        save_state_file::try_read(&plain).unwrap().extensions
    );

    // A game without a robot writes no extension.
    let mut harness = with_store();
    launch(&mut harness, "duck", &rom_of_crc(DUCK_HUNT), "Duck Hunt");
    harness.run_frames(10);
    let content = harness.host.capture_save_state("1").unwrap();
    assert_eq!(Vec::<u8>::new(), content.extensions);
}
