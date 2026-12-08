//! The per-ROM choices beside the library: the profile the user picked for a ROM file and the ten
//! most recent ROMs (AMD-010 REQ-UI-200, REQ-UI-201, REQ-UI-207), and the options of a game
//! (Rust-only, owner request: the few settings the user set for that ROM, only those that differ
//! from the preferences; REQ-PERS-031 knew none). Its key is a path, not a profile identifier, so
//! it lives beside `library.json` (Q-036).
//!
//! Lot CONTROLLER (owner request, 2026-11-29): what the player plugged into the ports of a game
//! (`gamePorts`). Its key is the **data CRC** of the ROM image and not a path, so that the
//! choice follows the game wherever its file is.

use serde_json::{Map, Value};
use time::OffsetDateTime;

use crate::catalogue::{self, SettingId};
use crate::json;
use crate::persistence::{self, SaveError, SettingsLoadResult, SettingsLoadStatus};
use crate::store::{SettingsStorage, StorageError};
use crate::values::SettingValue;

/// The options of one game: the settings it holds a value of its own for.
pub type GameOptions = Vec<(SettingId, SettingValue)>;

/// What a port of the console holds (lot CONTROLLER).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum PortDevice {
    /// A standard controller.
    #[default]
    Controller,
    /// A Zapper.
    Zapper,
    /// Nothing plugged in.
    Nothing,
    /// The Arkanoid paddle.
    Paddle,
    /// The Super NES mouse.
    Mouse,
    /// A mat: the Power Pad, or the Famicom's Family Trainer.
    Mat,
}

impl PortDevice {
    /// Every device, in the order a list shows them.
    pub const ALL: [Self; 6] = [
        Self::Controller,
        Self::Zapper,
        Self::Paddle,
        Self::Mouse,
        Self::Mat,
        Self::Nothing,
    ];

    /// The name the file knows it by.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Controller => "controller",
            Self::Zapper => "zapper",
            Self::Nothing => "nothing",
            Self::Paddle => "paddle",
            Self::Mouse => "mouse",
            Self::Mat => "mat",
        }
    }

    /// The device of the name `key`.
    #[must_use]
    pub fn parse(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|device| device.key() == key)
    }
}

/// The console a game is played on (lot CONTROLLER).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ConsoleKind {
    /// A NES: two controller ports.
    #[default]
    Nes,
    /// A Famicom: two hardwired controllers and the expansion port.
    Famicom,
    /// A VS. System cabinet.
    Vs,
}

impl ConsoleKind {
    /// Every console, in the order a list shows them.
    pub const ALL: [Self; 3] = [Self::Nes, Self::Famicom, Self::Vs];

    /// The name the file knows it by.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Nes => "nes",
            Self::Famicom => "famicom",
            Self::Vs => "vs",
        }
    }

    /// The console of the name `key`.
    #[must_use]
    pub fn parse(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|console| console.key() == key)
    }
}

/// The set R.O.B. is played with (lot ROB).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RobSet {
    /// The gyros, their holders, the spinner and the two trays (Gyromite).
    Gyro,
    /// The five blocks and their five trays (Stack-Up).
    Blocks,
}

/// What the player chose of R.O.B. for one game: not there, or there with one of its sets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RobChoice {
    /// No robot in front of the screen.
    Off,
    /// The robot, with this set.
    With(RobSet),
}

impl RobChoice {
    /// Every choice, in the order the interface lists them.
    pub const ALL: [Self; 3] = [
        Self::Off,
        Self::With(RobSet::Gyro),
        Self::With(RobSet::Blocks),
    ];

    /// The persisted name.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::With(RobSet::Gyro) => "gyro",
            Self::With(RobSet::Blocks) => "blocks",
        }
    }

    /// The choice of a persisted name.
    #[must_use]
    pub fn parse(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|choice| choice.key() == key)
    }
}

/// What the player chose for the ports of one game (lot CONTROLLER): each part is `None` while
/// it is left to the automatic choice.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct GamePorts {
    /// The console, `None` for the automatic one.
    pub console: Option<ConsoleKind>,
    /// The device of port 1 and of port 2, `None` for the automatic one.
    pub ports: [Option<PortDevice>; 2],
    /// The adapter for players three and four: plugged (`true`) or not (`false`) for this
    /// game whatever the general setting says, `None` to follow it.
    pub four_players: Option<bool>,
    /// R.O.B. in front of the screen (lot ROB): the player's choice for this game, `None`
    /// to leave it to the game database and the general setting.
    pub rob: Option<RobChoice>,
}

impl GamePorts {
    /// Whether everything is left to the automatic choice.
    #[must_use]
    pub fn is_auto(&self) -> bool {
        *self == Self::default()
    }
}

/// The per-ROM choices of the user root, over a blob store.
pub struct GameConfigFile<S> {
    storage: S,
    recent: Vec<String>,
    rom_profiles: Vec<(String, String)>,
    /// When each choice of `rom_profiles` was made, in Unix seconds (Rust-only, owner request):
    /// a "No profile" choice gives way to a profile of the ROM the library got after it. A
    /// choice of a file written before has none (0).
    rom_profile_times: Vec<(String, i64)>,
    rom_options: Vec<(String, GameOptions)>,
    /// Lot CONTROLLER: the ports the player chose, by the data CRC of the ROM image.
    game_ports: Vec<(u32, GamePorts)>,
    read_only: bool,
    dirty: bool,
}

impl<S: SettingsStorage> GameConfigFile<S> {
    /// The blob name, beside `library.json` in the user root.
    pub const DEFAULT_NAME: &'static str = "games.json";
    /// The schema version this build writes.
    pub const CURRENT_SCHEMA_VERSION: i64 = 1;
    /// How many recent ROMs the File menu lists (AMD-010 REQ-UI-200).
    pub const RECENT_ROM_LIMIT: usize = 10;
    /// Notification shown when the file could not be read.
    pub const UNREADABLE_MESSAGE: &'static str = "Game list was unreadable and has been reset.";
    /// Notification shown for a file from a newer version.
    pub const NEWER_VERSION_MESSAGE: &'static str = "Game list was created by a newer version.";

    /// Creates the file over `storage`; nothing is read until [`load`](Self::load).
    #[must_use]
    pub fn new(storage: S) -> Self {
        Self {
            storage,
            recent: Vec::new(),
            rom_profiles: Vec::new(),
            rom_profile_times: Vec::new(),
            rom_options: Vec::new(),
            game_ports: Vec::new(),
            read_only: false,
            dirty: false,
        }
    }

    /// The blob store this file reads and writes.
    #[must_use]
    pub fn storage(&self) -> &S {
        &self.storage
    }

    /// The recent ROM paths, most recent first, at most [`RECENT_ROM_LIMIT`](Self::RECENT_ROM_LIMIT).
    #[must_use]
    pub fn recent_roms(&self) -> &[String] {
        &self.recent
    }

    /// Whether a change has not been written yet.
    #[must_use]
    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    /// Records that `rom_path` was just started: it moves to the head of the recent list, which keeps
    /// at most ten entries.
    pub fn note_rom_opened(&mut self, rom_path: &str) {
        if rom_path.trim().is_empty() {
            return;
        }
        self.recent.retain(|path| !same_path(path, rom_path));
        self.recent.insert(0, rom_path.to_owned());
        self.recent.truncate(Self::RECENT_ROM_LIMIT);
        self.dirty = true;
    }

    /// Forgets `rom_path`, for a file that has disappeared. Reports whether anything was forgotten.
    pub fn forget_rom(&mut self, rom_path: &str) -> bool {
        if rom_path.trim().is_empty() {
            return false;
        }
        let recent_before = self.recent.len();
        self.recent.retain(|path| !same_path(path, rom_path));
        let removed = self.recent.len() != recent_before;
        let profiles_before = self.rom_profiles.len();
        self.rom_profiles
            .retain(|(path, _)| !same_path(path, rom_path));
        self.rom_profile_times
            .retain(|(path, _)| !same_path(path, rom_path));
        let options_before = self.rom_options.len();
        self.rom_options
            .retain(|(path, _)| !same_path(path, rom_path));
        let dropped =
            self.rom_profiles.len() != profiles_before || self.rom_options.len() != options_before;
        self.dirty |= removed || dropped;
        removed || dropped
    }

    /// The profile identifier the user chose for `rom_path`, or none when this ROM has never been
    /// started (AMD-010 REQ-UI-201 step 1).
    #[must_use]
    pub fn profile_for(&self, rom_path: &str) -> Option<&str> {
        self.rom_profiles
            .iter()
            .find(|(path, _)| same_path(path, rom_path))
            .map(|(_, id)| id.as_str())
    }

    /// When the choice of [`Self::profile_for`] was made, in Unix seconds; 0 for a choice of a
    /// file written before the dates existed.
    #[must_use]
    pub fn profile_time_for(&self, rom_path: &str) -> i64 {
        self.rom_profile_times
            .iter()
            .find(|(path, _)| same_path(path, rom_path))
            .map_or(0, |(_, time)| *time)
    }

    /// Remembers the profile chosen for a ROM file (AMD-010 REQ-UI-201), dated now.
    pub fn set_profile_for(&mut self, rom_path: &str, profile_id: &str) {
        self.set_profile_for_at(
            rom_path,
            profile_id,
            OffsetDateTime::now_utc().unix_timestamp(),
        );
    }

    /// [`Self::set_profile_for`], dated `unix_seconds`.
    pub fn set_profile_for_at(&mut self, rom_path: &str, profile_id: &str, unix_seconds: i64) {
        if rom_path.trim().is_empty() || profile_id.trim().is_empty() {
            return;
        }
        if self.profile_for(rom_path) == Some(profile_id) {
            return;
        }
        match self
            .rom_profiles
            .iter_mut()
            .find(|(path, _)| same_path(path, rom_path))
        {
            Some((_, id)) => profile_id.clone_into(id),
            None => self
                .rom_profiles
                .push((rom_path.to_owned(), profile_id.to_owned())),
        }
        self.rom_profile_times
            .retain(|(path, _)| !same_path(path, rom_path));
        self.rom_profile_times
            .push((rom_path.to_owned(), unix_seconds));
        self.dirty = true;
    }

    /// The options of the game in `rom_path` (Rust-only): empty when it has none.
    #[must_use]
    pub fn options_for(&self, rom_path: &str) -> &[(SettingId, SettingValue)] {
        self.rom_options
            .iter()
            .find(|(path, _)| same_path(path, rom_path))
            .map_or(&[], |(_, options)| options.as_slice())
    }

    /// Remembers the options of the game in `rom_path`; none forgets them.
    pub fn set_options_for(&mut self, rom_path: &str, options: GameOptions) {
        if rom_path.trim().is_empty() || self.options_for(rom_path) == options.as_slice() {
            return;
        }
        self.rom_options
            .retain(|(path, _)| !same_path(path, rom_path));
        if !options.is_empty() {
            self.rom_options.push((rom_path.to_owned(), options));
        }
        self.dirty = true;
    }

    /// The ports the player chose for the game of data CRC `data_crc` (lot CONTROLLER):
    /// everything automatic when none.
    #[must_use]
    pub fn ports_for(&self, data_crc: u32) -> GamePorts {
        self.game_ports
            .iter()
            .find(|(crc, _)| *crc == data_crc)
            .map(|(_, ports)| *ports)
            .unwrap_or_default()
    }

    /// Remembers the ports the player chose for the game of data CRC `data_crc`; a choice that
    /// leaves everything automatic forgets them.
    pub fn set_ports_for(&mut self, data_crc: u32, ports: GamePorts) {
        if self.ports_for(data_crc) == ports {
            return;
        }
        self.game_ports.retain(|(crc, _)| *crc != data_crc);
        if !ports.is_auto() {
            self.game_ports.push((data_crc, ports));
        }
        self.dirty = true;
    }

    /// Reads the file; an absent file leaves empty lists (REQ-PERS-075).
    pub fn load(&mut self, now: OffsetDateTime) -> SettingsLoadResult {
        self.recent.clear();
        self.rom_profiles.clear();
        self.rom_profile_times.clear();
        self.rom_options.clear();
        self.game_ports.clear();
        self.read_only = false;
        self.dirty = false;
        let name = Self::DEFAULT_NAME;
        if !self.storage.exists(name) {
            return SettingsLoadResult {
                status: SettingsLoadStatus::Absent,
                message: None,
                version: Self::CURRENT_SCHEMA_VERSION,
            };
        }
        let Some(root) = self
            .storage
            .read(name)
            .as_deref()
            .and_then(persistence::parse_object)
        else {
            // The set-aside is best effort, as in the C#: the empty lists are in force either way.
            let _ = self
                .storage
                .rename(name, &persistence::corrupt_name(name, now));
            self.dirty = true;
            return SettingsLoadResult {
                status: SettingsLoadStatus::Unreadable,
                message: Some(Self::UNREADABLE_MESSAGE),
                version: 0,
            };
        };
        let version = persistence::schema_version(&root, Self::CURRENT_SCHEMA_VERSION);
        self.read_recent(&root);
        self.read_profiles(&root);
        self.read_options(&root);
        self.read_ports(&root);
        if version > Self::CURRENT_SCHEMA_VERSION {
            self.read_only = true;
            return SettingsLoadResult {
                status: SettingsLoadStatus::NewerVersion,
                message: Some(Self::NEWER_VERSION_MESSAGE),
                version,
            };
        }
        if version < Self::CURRENT_SCHEMA_VERSION {
            // The copy is best effort, as in the C#: a failed copy must not block the migration.
            let _ = self
                .storage
                .copy(name, &persistence::backup_name(name, version));
            self.dirty = true;
            return SettingsLoadResult {
                status: SettingsLoadStatus::Migrated,
                message: None,
                version,
            };
        }
        SettingsLoadResult {
            status: SettingsLoadStatus::Loaded,
            message: None,
            version,
        }
    }

    /// Writes the file atomically.
    ///
    /// # Errors
    /// Returns [`SaveError::ReadOnlySession`] for a file from a newer version, [`SaveError::Storage`]
    /// when the store refuses or fails the write, and [`SaveError::Encode`] when the content cannot be
    /// encoded.
    pub fn save(&mut self) -> Result<(), SaveError> {
        if self.read_only {
            return Err(SaveError::ReadOnlySession);
        }
        if !self.storage.is_writable() {
            return Err(StorageError::ReadOnly.into());
        }
        let recent: Vec<Value> = self
            .recent
            .iter()
            .map(|path| Value::String(path.clone()))
            .collect();
        let associations: Map<String, Value> = self
            .rom_profiles
            .iter()
            .map(|(path, id)| (path.clone(), Value::String(id.clone())))
            .collect();
        let times: Map<String, Value> = self
            .rom_profile_times
            .iter()
            .filter(|(path, _)| self.profile_for(path).is_some())
            .map(|(path, time)| (path.clone(), Value::from(*time)))
            .collect();
        let options: Map<String, Value> = self
            .rom_options
            .iter()
            .map(|(path, options)| {
                let values: Map<String, Value> = options
                    .iter()
                    .filter_map(|(id, value)| {
                        json::to_json(catalogue::descriptor(*id), value)
                            .map(|node| (id.key().into_owned(), node))
                    })
                    .collect();
                (path.clone(), Value::Object(values))
            })
            .collect();
        let mut root = serde_json::json!({
            "schemaVersion": Self::CURRENT_SCHEMA_VERSION,
            "recentRoms": recent,
            "romProfiles": associations,
            "romOptions": options,
        });
        if !times.is_empty() {
            root["romProfileTimes"] = Value::Object(times);
        }
        if !self.game_ports.is_empty() {
            root["gamePorts"] = Value::Object(self.ports_node());
        }
        let bytes = persistence::encode(&root)?;
        self.storage.write(Self::DEFAULT_NAME, &bytes)?;
        self.dirty = false;
        Ok(())
    }

    fn read_recent(&mut self, root: &Map<String, Value>) {
        let Some(entries) = root.get("recentRoms").and_then(Value::as_array) else {
            return;
        };
        for path in entries
            .iter()
            .filter_map(|entry| entry.as_str().filter(|path| !path.is_empty()))
        {
            if self.recent.len() < Self::RECENT_ROM_LIMIT
                && !self.recent.iter().any(|known| same_path(known, path))
            {
                self.recent.push(path.to_owned());
            }
        }
    }

    fn read_profiles(&mut self, root: &Map<String, Value>) {
        let Some(associations) = root.get("romProfiles").and_then(Value::as_object) else {
            return;
        };
        for (path, id) in associations {
            if let Some(id) = id.as_str().filter(|id| !id.is_empty()) {
                match self
                    .rom_profiles
                    .iter_mut()
                    .find(|(known, _)| same_path(known, path))
                {
                    Some((_, value)) => id.clone_into(value),
                    None => self.rom_profiles.push((path.clone(), id.to_owned())),
                }
            }
        }
        let Some(times) = root.get("romProfileTimes").and_then(Value::as_object) else {
            return;
        };
        for (path, time) in times {
            if let Some(time) = time.as_i64().filter(|time| *time > 0) {
                self.rom_profile_times
                    .retain(|(known, _)| !same_path(known, path));
                self.rom_profile_times.push((path.clone(), time));
            }
        }
    }
}

impl<S> GameConfigFile<S> {
    /// `gamePorts`: an object per game, named after its data CRC in eight hexadecimal digits,
    /// holding only what the player chose (`console`, `port1`, `port2`, `fourPlayers`, `rob`).
    fn ports_node(&self) -> Map<String, Value> {
        let mut games: Vec<&(u32, GamePorts)> = self.game_ports.iter().collect();
        games.sort_by_key(|(crc, _)| *crc);
        games
            .into_iter()
            .map(|(crc, ports)| {
                let mut node = Map::new();
                if let Some(console) = ports.console {
                    node.insert("console".to_owned(), Value::from(console.key()));
                }
                for (name, device) in PORT_KEYS.into_iter().zip(ports.ports) {
                    if let Some(device) = device {
                        node.insert(name.to_owned(), Value::from(device.key()));
                    }
                }
                if let Some(plugged) = ports.four_players {
                    let value = if plugged { "on" } else { "off" };
                    node.insert("fourPlayers".to_owned(), Value::from(value));
                }
                if let Some(rob) = ports.rob {
                    node.insert("rob".to_owned(), Value::from(rob.key()));
                }
                (format!("{crc:08X}"), Value::Object(node))
            })
            .collect()
    }

    /// Reads `gamePorts`: a game whose name is not a CRC is skipped, and so is a value that
    /// names nothing known, alone (REQ-PERS-022).
    fn read_ports(&mut self, root: &Map<String, Value>) {
        let Some(games) = root.get("gamePorts").and_then(Value::as_object) else {
            return;
        };
        for (key, node) in games {
            let (Ok(crc), Some(node)) = (u32::from_str_radix(key, 16), node.as_object()) else {
                continue;
            };
            let text = |name: &str| node.get(name).and_then(Value::as_str);
            let ports = GamePorts {
                console: text("console").and_then(ConsoleKind::parse),
                ports: PORT_KEYS.map(|name| text(name).and_then(PortDevice::parse)),
                four_players: match text("fourPlayers") {
                    Some("on") => Some(true),
                    Some("off") => Some(false),
                    _ => None,
                },
                rob: text("rob").and_then(RobChoice::parse),
            };
            self.game_ports.retain(|(known, _)| *known != crc);
            if !ports.is_auto() {
                self.game_ports.push((crc, ports));
            }
        }
    }

    /// Reads `romOptions`: an unknown key or a value of the wrong type is skipped, alone
    /// (REQ-PERS-022).
    fn read_options(&mut self, root: &Map<String, Value>) {
        let Some(games) = root.get("romOptions").and_then(Value::as_object) else {
            return;
        };
        for (path, values) in games {
            let Some(values) = values.as_object() else {
                continue;
            };
            let options: GameOptions = values
                .iter()
                .filter_map(|(key, node)| {
                    let id = SettingId::from_key(key)?;
                    json::from_json(catalogue::descriptor(id), node).map(|value| (id, value))
                })
                .collect();
            if !options.is_empty() && path.trim() != "" {
                self.rom_options
                    .retain(|(known, _)| !same_path(known, path));
                self.rom_options.push((path.clone(), options));
            }
        }
    }
}

/// The names of the two ports in `gamePorts`.
const PORT_KEYS: [&str; 2] = ["port1", "port2"];

/// Whether two ROM paths are the same file as the C# `OrdinalIgnoreCase` compares them.
fn same_path(a: &str, b: &str) -> bool {
    a.eq_ignore_ascii_case(b)
}
