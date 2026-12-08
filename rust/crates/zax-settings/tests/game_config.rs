//! The per-ROM choices beside the library: the remembered profile and the ten recent ROMs (AMD-010
//! REQ-UI-200, REQ-UI-201; REQ-PERS-021, REQ-PERS-022, REQ-PERS-024).

use time::macros::datetime;
use time::OffsetDateTime;
use zax_settings::catalogue::{self, SettingId};
use zax_settings::games::GameConfigFile;
use zax_settings::persistence::SettingsLoadStatus;
use zax_settings::store::MemoryStorage;
use zax_settings::values::SettingValue;

fn now() -> OffsetDateTime {
    datetime!(2026-10-21 09:00:00 UTC)
}

/// AMD-010 REQ-UI-200: the File menu lists the ten last ROMs, most recent first.
#[test]
fn the_recent_list_keeps_the_ten_last_roms_most_recent_first() {
    let mut file = GameConfigFile::new(MemoryStorage::new());
    for i in 1..=12 {
        file.note_rom_opened(&format!(r"D:\roms\game{i}.nes"));
    }
    assert_eq!(
        file.recent_roms().len(),
        GameConfigFile::<MemoryStorage>::RECENT_ROM_LIMIT
    );
    assert_eq!(file.recent_roms()[0], r"D:\roms\game12.nes");
    assert_eq!(file.recent_roms()[9], r"D:\roms\game3.nes");
    assert!(!file
        .recent_roms()
        .contains(&r"D:\roms\game1.nes".to_owned()));
}

/// Opening a ROM again moves it to the head instead of adding a second entry.
#[test]
fn opening_a_rom_again_moves_it_to_the_head() {
    let mut file = GameConfigFile::new(MemoryStorage::new());
    file.note_rom_opened(r"D:\roms\a.nes");
    file.note_rom_opened(r"D:\roms\b.nes");
    file.note_rom_opened(r"D:\ROMS\A.NES");
    assert_eq!(file.recent_roms(), [r"D:\ROMS\A.NES", r"D:\roms\b.nes"]);
}

/// AMD-010 REQ-UI-201: the second opening of the same file starts straight away with the remembered
/// profile.
#[test]
fn the_profile_chosen_for_a_rom_file_is_remembered() {
    let mut first = GameConfigFile::new(MemoryStorage::new());
    assert_eq!(first.profile_for(r"D:\roms\digdug.nes"), None);
    first.set_profile_for(r"D:\roms\digdug.nes", "10");
    first.note_rom_opened(r"D:\roms\digdug.nes");
    first.save().expect("the store accepts the write");
    let mut second = GameConfigFile::new(first.storage().clone());
    assert_eq!(second.load(now()).status, SettingsLoadStatus::Loaded);
    assert_eq!(second.profile_for(r"D:\roms\digdug.nes"), Some("10"));
    assert_eq!(second.recent_roms(), [r"D:\roms\digdug.nes"]);
}

/// A disappeared ROM can be dropped from both lists.
#[test]
fn a_rom_can_be_forgotten() {
    let mut file = GameConfigFile::new(MemoryStorage::new());
    file.note_rom_opened(r"D:\roms\gone.nes");
    file.set_profile_for(r"D:\roms\gone.nes", "7");
    assert!(file.forget_rom(r"D:\roms\gone.nes"));
    assert_eq!(file.recent_roms(), Vec::<String>::new());
    assert_eq!(file.profile_for(r"D:\roms\gone.nes"), None);
    assert!(!file.forget_rom(r"D:\roms\gone.nes"));
}

/// REQ-PERS-022: an unreadable file is set aside and the lists start empty.
#[test]
fn an_unreadable_file_is_set_aside() {
    let mut storage = MemoryStorage::new();
    storage.put(
        GameConfigFile::<MemoryStorage>::DEFAULT_NAME,
        "not json at all",
    );
    let mut file = GameConfigFile::new(storage);
    let result = file.load(now());
    assert_eq!(result.status, SettingsLoadStatus::Unreadable);
    assert_eq!(
        result.message,
        Some(GameConfigFile::<MemoryStorage>::UNREADABLE_MESSAGE)
    );
    assert!(file
        .storage()
        .names()
        .any(|name| name == "games.json.corrupt-20261021-090000"));
    assert_eq!(file.recent_roms(), Vec::<String>::new());
}

/// REQ-PERS-024: a file from a newer version is read at best and left alone.
#[test]
fn a_newer_file_is_read_at_best_and_never_rewritten() {
    let mut storage = MemoryStorage::new();
    storage.put(
        GameConfigFile::<MemoryStorage>::DEFAULT_NAME,
        r#"{ "schemaVersion": 99, "recentRoms": ["D:\\a.nes"], "romProfiles": { "D:\\a.nes": "3" } }"#,
    );
    let mut file = GameConfigFile::new(storage);
    let result = file.load(now());
    assert_eq!(result.status, SettingsLoadStatus::NewerVersion);
    assert_eq!(file.recent_roms(), [r"D:\a.nes"]);
    assert_eq!(file.profile_for(r"D:\a.nes"), Some("3"));
    file.note_rom_opened(r"D:\b.nes");
    assert!(file.save().is_err());
    let text = file
        .storage()
        .text(GameConfigFile::<MemoryStorage>::DEFAULT_NAME)
        .expect("the file is still there");
    assert!(text.contains("\"schemaVersion\": 99"));
}

/// REQ-PERS-024: an older file leaves a `.vN.bak` copy behind.
#[test]
fn an_older_file_leaves_a_backup_copy() {
    let mut storage = MemoryStorage::new();
    storage.put(
        GameConfigFile::<MemoryStorage>::DEFAULT_NAME,
        r#"{ "schemaVersion": 0, "recentRoms": [] }"#,
    );
    let mut file = GameConfigFile::new(storage);
    assert_eq!(file.load(now()).status, SettingsLoadStatus::Migrated);
    assert!(file
        .storage()
        .names()
        .any(|name| name == "games.json.v0.bak"));
}

/// REQ-PERS-075: an absent file is not an error: the lists simply start empty, with no notification.
#[test]
fn an_absent_file_starts_empty_without_a_notification() {
    let mut file = GameConfigFile::new(MemoryStorage::new());
    let result = file.load(now());
    assert_eq!(result.status, SettingsLoadStatus::Absent);
    assert_eq!(result.message, None);
    assert_eq!(file.recent_roms(), Vec::<String>::new());
}

/// REQ-PERS-031: no setting is remembered per game. The file beside the library carries the recent list
/// and the ROM-to-profile choices and nothing else.
#[test]
fn the_file_carries_no_settings() {
    let mut file = GameConfigFile::new(MemoryStorage::new());
    file.note_rom_opened(r"D:\roms\a.nes");
    file.set_profile_for(r"D:\roms\a.nes", "4");
    file.save().expect("the store accepts the write");
    let written = file
        .storage()
        .text(GameConfigFile::<MemoryStorage>::DEFAULT_NAME)
        .expect("the file was written");
    for descriptor in catalogue::descriptors() {
        assert!(
            !written.contains(descriptor.key().as_ref()),
            "{}",
            descriptor.key()
        );
    }
}

/// The options of a game (Rust-only) are kept with the file, by setting key, and only for the
/// ROM they were set for; forgetting the ROM drops them.
#[test]
fn the_options_of_a_game_are_remembered_per_rom() {
    let rom = r"D:\roms\zelda2.nes";
    let mut first = GameConfigFile::new(MemoryStorage::new());
    assert_eq!(0, first.options_for(rom).len());
    let options = vec![
        (SettingId::RenderShadow, SettingValue::Bool(false)),
        (SettingId::EmuCatchUp, SettingValue::Enum(3)),
    ];
    first.set_options_for(rom, options.clone());
    assert!(first.is_dirty());
    first.save().expect("the store accepts the write");
    let mut second = GameConfigFile::new(first.storage().clone());
    assert_eq!(second.load(now()).status, SettingsLoadStatus::Loaded);
    assert_eq!(second.options_for(&rom.to_uppercase()), options.as_slice());
    assert_eq!(0, second.options_for(r"D:\roms\other.nes").len());
    second.set_options_for(rom, Vec::new());
    assert_eq!(0, second.options_for(rom).len());
    second.set_options_for(rom, options);
    assert!(second.forget_rom(rom));
    assert_eq!(0, second.options_for(rom).len());
}

/// RO-2 part 2: the fourteen settings the lot added to the options of a game survive a restart
/// like the sixteen that were there before — `games.json` writes an option by its stable key and
/// reads it back through the catalogue, so a new row needs nothing of its own in the format.
#[test]
fn ro_2_the_new_options_of_a_game_survive_a_restart() {
    let rom = r"D:\roms\castlevania.nes";
    let options = vec![
        (SettingId::EmuRunAhead, SettingValue::Int(3)),
        (SettingId::VideoAntiAlias, SettingValue::Enum(0)),
        (SettingId::VideoMaxQueuedFrames, SettingValue::Int(1)),
        (SettingId::RenderVisualStyle, SettingValue::Int(4)),
        (SettingId::RenderStyleVoxelGrid, SettingValue::Int(1)),
        (SettingId::RenderStylePixelShadow, SettingValue::Int(1)),
        (SettingId::RenderStyleAo, SettingValue::Int(1)),
        (SettingId::RenderStyleReflections, SettingValue::Int(1)),
        (SettingId::RenderBackdropLighting, SettingValue::Bool(true)),
        // A rung of the finer grid of RO-1 point 7, which the 30° grid of AMD-043 has not got.
        (SettingId::SceneBendLr, SettingValue::Int(15)),
        (SettingId::SceneBendTb, SettingValue::Int(-5)),
        (SettingId::SceneArcH, SettingValue::Int(30)),
        (SettingId::SceneArcCenter, SettingValue::Int(1)),
        // A switch, not a number (AMD-046 REQ-SCN-074); the file keeps it as one.
        (SettingId::SceneBend2dMode, SettingValue::Bool(false)),
    ];
    let mut first = GameConfigFile::new(MemoryStorage::new());
    first.set_options_for(rom, options.clone());
    first.save().expect("the store accepts the write");

    let written = first
        .storage()
        .text(GameConfigFile::<MemoryStorage>::DEFAULT_NAME)
        .expect("the file was written");
    assert!(written.contains("scene.bend_lr"), "{written}");

    let mut second = GameConfigFile::new(first.storage().clone());
    assert_eq!(second.load(now()).status, SettingsLoadStatus::Loaded);
    let read = second.options_for(rom);
    assert_eq!(options.len(), read.len(), "{read:?}");
    for (id, value) in &options {
        let found = read
            .iter()
            .find(|(known, _)| known == id)
            .map(|(_, value)| value.as_int());
        assert_eq!(Some(value.as_int()), found, "{id:?}");
    }
}

/// RO-5 part 2: a game's own arc centre survives a restart at **any** of its five rungs,
/// the three new ones included. The key's JSON is a number either way — `0` and `1` for the two
/// values AMD-043 names, `0.25` and the rest for the quarters — so the file format of the key is
/// unchanged for everything an older Zaxnes could have written.
#[test]
fn ro_5_an_intermediate_arc_centre_of_a_game_survives_a_restart() {
    let rom = r"D:\roms\zelda2.nes";
    for (written, expected) in [(0.0_f32, "0"), (0.25, "0.25"), (0.75, "0.75"), (1.0, "1")] {
        let mut first = GameConfigFile::new(MemoryStorage::new());
        first.set_options_for(
            rom,
            vec![(SettingId::SceneArcCenter, SettingValue::Float(written))],
        );
        first.save().expect("the store accepts the write");

        let text = first
            .storage()
            .text(GameConfigFile::<MemoryStorage>::DEFAULT_NAME)
            .expect("the file was written");
        assert!(
            text.contains(&format!("\"scene.arc_center\": {expected}\n")),
            "{written} should be written as {expected}: {text}"
        );

        let mut second = GameConfigFile::new(first.storage().clone());
        assert_eq!(second.load(now()).status, SettingsLoadStatus::Loaded);
        let read = second.options_for(rom);
        assert_eq!(1, read.len(), "{written}");
        assert!(
            (read[0].1.as_float() - written).abs() < f32::EPSILON,
            "{written} read back as {:?}",
            read[0].1
        );
    }
}

/// Lot CONTROLLER: the ports the player chose for a game are kept by its data CRC, each part
/// on its own, and a choice left wholly automatic is forgotten.
#[test]
fn the_ports_chosen_for_a_game_are_remembered_by_its_data_crc() {
    use zax_settings::games::{ConsoleKind, GamePorts, PortDevice};
    const DUCK_HUNT: u32 = 0x2459_8791;
    let mut first = GameConfigFile::new(MemoryStorage::new());
    assert!(first.ports_for(DUCK_HUNT).is_auto());
    let chosen = GamePorts {
        console: Some(ConsoleKind::Famicom),
        ports: [None, Some(PortDevice::Nothing)],
        // The adapter for four players, taken away for this game.
        four_players: Some(false),
        // R.O.B. with its blocks, for a game the database names no robot for.
        rob: Some(zax_settings::games::RobChoice::With(
            zax_settings::games::RobSet::Blocks,
        )),
    };
    first.set_ports_for(DUCK_HUNT, chosen);
    // The adapter alone is a choice too.
    first.set_ports_for(
        0x0000_00AC,
        GamePorts {
            four_players: Some(true),
            ..GamePorts::default()
        },
    );
    first.set_ports_for(
        0x0000_00AB,
        GamePorts {
            console: None,
            ports: [Some(PortDevice::Zapper), Some(PortDevice::Controller)],
            four_players: None,
            rob: None,
        },
    );
    assert!(first.is_dirty());
    first.save().expect("the store accepts the write");
    let text = first
        .storage()
        .text(GameConfigFile::<MemoryStorage>::DEFAULT_NAME)
        .expect("the file was written");
    assert!(text.contains("\"24598791\""), "{text}");
    assert!(text.contains("\"000000AB\""), "{text}");

    let mut second = GameConfigFile::new(first.storage().clone());
    assert_eq!(second.load(now()).status, SettingsLoadStatus::Loaded);
    assert_eq!(second.ports_for(DUCK_HUNT), chosen);
    assert_eq!(
        second.ports_for(0xAB).ports,
        [Some(PortDevice::Zapper), Some(PortDevice::Controller)]
    );
    assert!(second.ports_for(0xFFFF_FFF1).is_auto());
    assert_eq!(Some(true), second.ports_for(0xAC).four_players);
    assert!(!second.is_dirty());
    second.set_ports_for(0xAC, GamePorts::default());
    second.save().expect("the store accepts the write");

    // Back to the automatic choice: the game leaves the file, and the section with the last.
    second.set_ports_for(DUCK_HUNT, GamePorts::default());
    second.set_ports_for(0xAB, GamePorts::default());
    assert!(second.is_dirty());
    second.save().expect("the store accepts the write");
    let text = second
        .storage()
        .text(GameConfigFile::<MemoryStorage>::DEFAULT_NAME)
        .expect("the file was written");
    assert!(!text.contains("gamePorts"), "{text}");
}

/// Lot CONTROLLER, REQ-PERS-022: a game that is not named after a CRC, or a value that names
/// nothing known, is skipped alone.
#[test]
fn an_unknown_port_value_is_skipped_alone() {
    use zax_settings::games::{ConsoleKind, PortDevice};
    let mut storage = MemoryStorage::new();
    storage.put(
        GameConfigFile::<MemoryStorage>::DEFAULT_NAME,
        r#"{ "schemaVersion": 1, "gamePorts": {
            "24598791": { "console": "pc-engine", "port1": "power pad", "port2": "zapper" },
            "not a crc": { "port1": "zapper" },
            "B79F2651": { "console": "vs", "port1": 3 },
            "00000001": { "port1": "arkanoid" } } }"#,
    );
    let mut file = GameConfigFile::new(storage);
    assert_eq!(file.load(now()).status, SettingsLoadStatus::Loaded);
    let duck_hunt = file.ports_for(0x2459_8791);
    assert_eq!(duck_hunt.console, None);
    assert_eq!(duck_hunt.ports, [None, Some(PortDevice::Zapper)]);
    assert_eq!(file.ports_for(0xB79F_2651).console, Some(ConsoleKind::Vs));
    assert_eq!(file.ports_for(0xB79F_2651).ports, [None, None]);
    assert!(file.ports_for(1).is_auto());
}
