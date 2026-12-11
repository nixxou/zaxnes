//! Writes the game database's tables (`gamedb-tables.rs`) from `data/gamedb_roms.csv`,
//! `data/gamedb_games.csv`, `data/ra_games.csv` and `data/gamedb_expansion.csv`: nothing is
//! parsed at run time.

use std::path::{Path, PathBuf};

fn main() {
    if let Err(error) = gamedb() {
        println!("cargo::error=the game database: {error}");
    }
}

/// The fields of one CSV line (`tools/gamedb_build.py` writes them with Python's `csv`: a field
/// with a comma or a quote is quoted, a quote inside doubled).
fn csv_fields(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    let mut field = String::new();
    let mut quoted = false;
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        match (c, quoted) {
            ('"', true) if chars.peek() == Some(&'"') => {
                field.push('"');
                chars.next();
            }
            ('"', _) => quoted = !quoted,
            (',', false) => fields.push(std::mem::take(&mut field)),
            _ => field.push(c),
        }
    }
    fields.push(field);
    fields
}

/// What a name is compared by: its letters and digits, in lowercase (as
/// `zax-app`'s `ui::handheld::rom_list::normalise` and this crate's `normalise`).
fn normalise(name: &str) -> String {
    name.chars()
        .filter(|character| character.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

/// The data lines of the CSV `path`, each split in fields.
fn csv_rows(path: &Path) -> std::io::Result<Vec<Vec<String>>> {
    println!("cargo:rerun-if-changed={}", path.display());
    Ok(std::fs::read_to_string(path)?
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(csv_fields)
        .collect())
}

/// Writes `gamedb-tables.rs` from `data/gamedb_roms.csv` and `data/gamedb_games.csv`
/// (`tools/gamedb_build.py`): the ROMs sorted by data CRC, the games sorted by id, and the indexes
/// by game, by No-Intro name and by whole-file CRC (see `src/gamedb.rs`). A malformed, unsorted or
/// repeated line, or a ROM of an unknown game, fails the build.
#[allow(clippy::too_many_lines)]
fn gamedb() -> std::io::Result<()> {
    use std::fmt::Write as _;
    let bad = |what: String| std::io::Error::other(what);
    let data = environment("CARGO_MANIFEST_DIR")?.join("data");
    let roms = csv_rows(&data.join("gamedb_roms.csv"))?;
    let games = csv_rows(&data.join("gamedb_games.csv"))?;

    let mut code = String::from("pub static GAMES: &[Game] = &[\n");
    let mut last_game: Option<&str> = None;
    for row in &games {
        let [id, profile, threedsen] = row.as_slice() else {
            return Err(bad(format!("gamedb_games.csv: 3 fields expected: {row:?}")));
        };
        if last_game.is_some_and(|last| id.as_str() <= last) {
            return Err(bad(format!(
                "gamedb_games.csv: not sorted, or repeated: {id}"
            )));
        }
        last_game = Some(id);
        let _ = writeln!(
            code,
            "    Game {{ id: {id:?}, profile: {profile:?}, threedsen_profiles: &[{}] }},",
            names_list(threedsen)
        );
    }
    code.push_str("];\n\npub static ROMS: &[Rom] = &[\n");
    let mut last_crc: Option<u32> = None;
    let mut by_game = Vec::new();
    let mut by_no_intro = Vec::new();
    let mut by_file = Vec::new();
    for (index, row) in roms.iter().enumerate() {
        let [crc, game, name, region, md5, files, threedsen, others, bezel] = row.as_slice() else {
            return Err(bad(format!("gamedb_roms.csv: 9 fields expected: {row:?}")));
        };
        let crc = u32::from_str_radix(crc, 16).map_err(|_| bad(format!("bad CRC {crc}")))?;
        if last_crc.is_some_and(|last| crc <= last) {
            return Err(bad(format!(
                "gamedb_roms.csv: not sorted, or repeated: {crc:08X}"
            )));
        }
        last_crc = Some(crc);
        if games
            .binary_search_by(|row| row[0].as_str().cmp(game))
            .is_err()
        {
            return Err(bad(format!(
                "gamedb_roms.csv: {crc:08X} of an unknown game {game}"
            )));
        }
        if !(md5.is_empty() || md5.len() == 32 && md5.bytes().all(|b| b.is_ascii_hexdigit())) {
            return Err(bad(format!("gamedb_roms.csv: {crc:08X}: bad MD5 {md5}")));
        }
        let mut file_crcs = Vec::new();
        for file in files.split_whitespace() {
            let file = u32::from_str_radix(file, 16).map_err(|_| bad(format!("bad CRC {file}")))?;
            file_crcs.push(format!("0x{:04X}_{:04X}", file >> 16, file & 0xFFFF));
            by_file.push((file, index));
        }
        by_game.push((normalise(game), index));
        // Lot BEZELS: the image's No-Intro names, the one its bezel is named after first.
        let (names, has_bezel) = rom_names(name, others, bezel)
            .ok_or_else(|| bad(format!("gamedb_roms.csv: {crc:08X}: bad bezel {bezel}")))?;
        for name in &names {
            by_no_intro.push((normalise(name), index));
        }
        let names = names_list(&names.join("|"));
        let _ = writeln!(
            code,
            "    Rom {{ data_crc: 0x{:04X}_{:04X}, game: {game:?}, no_intro_names: &[{names}], \
             has_bezel: {has_bezel}, region: {region:?}, data_md5: {md5:?}, file_crc32s: &[{}], \
             threedsen_profiles: &[{}] }},",
            crc >> 16,
            crc & 0xFFFF,
            file_crcs.join(", "),
            names_list(threedsen)
        );
    }
    code.push_str("];\n");
    by_game.sort();
    by_no_intro.sort();
    by_file.sort_unstable();
    for (table, index) in [("BY_GAME", &by_game), ("BY_NO_INTRO_NAME", &by_no_intro)] {
        let _ = writeln!(code, "\npub static {table}: &[(&str, u32)] = &[");
        for (key, rom) in index {
            let _ = writeln!(code, "    ({key:?}, {rom}),");
        }
        code.push_str("];\n");
    }
    ra_games(&data.join("ra_games.csv"), &mut code)?;
    expansions(&data.join("gamedb_expansion.csv"), "EXPANSIONS", &mut code)?;
    expansions(
        &data.join("gamedb_expansion_suggested.csv"),
        "SUGGESTED_EXPANSIONS",
        &mut code,
    )?;
    code.push_str("\npub static BY_FILE_CRC32: &[(u32, u32)] = &[\n");
    for (crc, rom) in &by_file {
        let _ = writeln!(
            code,
            "    (0x{:04X}_{:04X}, {rom}),",
            crc >> 16,
            crc & 0xFFFF
        );
    }
    code.push_str("];\n");
    std::fs::write(environment("OUT_DIR")?.join("gamedb-tables.rs"), code)
}

/// The No-Intro names of an image: the Hackset's `name`, then the `|`-separated `others`, the
/// one at index `bezel` (counting `name` even when empty) first; and whether it has a bezel.
/// `None` for a bezel index past the names.
fn rom_names<'a>(name: &'a str, others: &'a str, bezel: &str) -> Option<(Vec<&'a str>, bool)> {
    let mut names: Vec<&str> = std::iter::once(name)
        .chain(others.split('|').filter(|other| !other.is_empty()))
        .collect();
    let has_bezel = !bezel.is_empty();
    if has_bezel {
        let at: usize = bezel.parse().ok().filter(|at| *at < names.len())?;
        let first = names.remove(at);
        names.insert(0, first);
    }
    names.retain(|kept| !kept.is_empty());
    Some((names, has_bezel))
}

/// The `|`-separated names of `field` as the items of a Rust `&[&str]`.
fn names_list(field: &str) -> String {
    field
        .split('|')
        .filter(|name| !name.is_empty())
        .map(|name| format!("{name:?}"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Appends `RA_GAMES` to `code`: RetroAchievements' games by MD5 from `source`
/// (`tools/ra_game_list.py`), which must be sorted by it.
fn ra_games(source: &Path, code: &mut String) -> std::io::Result<()> {
    use std::fmt::Write as _;
    let bad = |what: String| std::io::Error::other(what);
    code.push_str("\npub static RA_GAMES: &[RaGame] = &[\n");
    let mut last_md5: Option<String> = None;
    for row in csv_rows(source)? {
        let [md5, id, console, achievements, points, title] = row.as_slice() else {
            return Err(bad(format!("ra_games.csv: 6 fields expected: {row:?}")));
        };
        if md5.len() != 32 || !md5.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(bad(format!("ra_games.csv: bad MD5 {md5}")));
        }
        if last_md5.as_deref().is_some_and(|last| md5.as_str() <= last) {
            return Err(bad(format!("ra_games.csv: not sorted, or repeated: {md5}")));
        }
        last_md5 = Some(md5.clone());
        let number = |text: &str| {
            text.parse::<u32>()
                .map_err(|_| bad(format!("ra_games.csv: bad number {text}")))
        };
        let _ = writeln!(
            code,
            "    RaGame {{ md5: {md5:?}, game_id: {}, console: {console:?}, achievements: {}, \
             points: {}, title: {title:?} }},",
            number(id)?,
            number(achievements)?,
            number(points)?
        );
    }
    code.push_str("];\n");
    Ok(())
}

/// Appends `EXPANSIONS` to `code`: the images whose expansion device is a Zapper, by data CRC,
/// from `source` (`tools/gamedb_expansion.py`), which must be sorted by it (lot CONTROLLER).
fn expansions(source: &Path, table: &str, code: &mut String) -> std::io::Result<()> {
    use std::fmt::Write as _;
    let bad = |what: String| std::io::Error::other(what);
    let _ = writeln!(code, "\npub static {table}: &[(u32, Expansion)] = &[");
    let mut last_crc: Option<u32> = None;
    for row in csv_rows(source)? {
        let [crc, device, _title] = row.as_slice() else {
            return Err(bad(format!(
                "gamedb_expansion.csv: 3 fields expected: {row:?}"
            )));
        };
        let crc = u32::from_str_radix(crc, 16).map_err(|_| bad(format!("bad CRC {crc}")))?;
        if last_crc.is_some_and(|last| crc <= last) {
            return Err(bad(format!(
                "gamedb_expansion.csv: not sorted, or repeated: {crc:08X}"
            )));
        }
        last_crc = Some(crc);
        let device = match device.as_str() {
            "zapper" => "ZapperPort2",
            "zappers" => "TwoZappers",
            "hypershot" => "HyperShot",
            "fourscore" => "FourScore",
            "famicom4" => "FamicomFourPlayers",
            "powerpad_a" => "PowerPadA",
            "powerpad_b" => "PowerPadB",
            "ftrainer_a" => "FamilyTrainerA",
            "moguraa" => "PokkunMoguraa",
            "ftrainer_b" => "FamilyTrainerB",
            "vaus" => "VausNes",
            "vaus_famicom" => "VausFamicom",
            "snesmouse" => "SnesMouse",
            "rob_gyro" => "RobGyro",
            "rob_block" => "RobBlock",
            "konami_hypershot" => "KonamiHyperShot",
            "pachinko" => "Pachinko",
            "exciting_boxing" => "ExcitingBoxing",
            "jissen_mahjong" => "JissenMahjong",
            "party_tap" => "PartyTap",
            "oeka_kids" => "OekaKids",
            "turbo_file" => "TurboFile",
            "battle_box" => "BattleBox",
            "barcode_battler" => "BarcodeBattler",
            "data_recorder" => "DataRecorder",
            "family_keyboard" => "FamilyKeyboard",
            "pec586_keyboard" => "Pec586Keyboard",
            "subor_keyboard" => "SuborKeyboard",
            "subor_mouse_3x8" => "SuborMouse3x8",
            "subor_mouse_24" => "SuborMouse24",
            "city_patrolman" => "CityPatrolman",
            "abl_pinball" => "AblPinball",
            "um6578_keyboard" => "Um6578Keyboard",
            "um6578_mouse" => "Um6578Mouse",
            other => {
                return Err(bad(format!(
                    "gamedb_expansion.csv: {crc:08X}: unknown device {other}"
                )))
            }
        };
        let _ = writeln!(
            code,
            "    (0x{:04X}_{:04X}, Expansion::{device}),",
            crc >> 16,
            crc & 0xFFFF
        );
    }
    code.push_str("];\n");
    Ok(())
}

fn environment(name: &str) -> std::io::Result<PathBuf> {
    std::env::var_os(name)
        .map(PathBuf::from)
        .ok_or_else(|| std::io::Error::other(format!("{name} is not set")))
}
