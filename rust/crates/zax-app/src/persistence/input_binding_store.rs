//! The bindings file `input.json` (SPEC-09 REQ-PERS-065 to REQ-PERS-075).
//!
//! Schema 2 (lot CONTROLLER) keeps, beside the keyboards: what each pad type changes over the
//! defaults of the device (`padTypes`), each pad's type and its exceptions over that type
//! (`gamepads`), and the players (`players`, `autoPriority`, `keyboardPlaysPlayerOne`,
//! `pauseOnUnplug`; an entry of `autoPriority` is the name of a pad type or an object, a pad
//! signature: its `signature` name and the criteria it sets, all optional), and the Zappers (`zappers`, `gunCalibrations`). Schema 1 kept one whole set per pad: such a set is read whole, takes the
//! type its name gives away, or the one the pad shows the first time it is seen, and from then on
//! only what differs from that type stays, as the pad's exceptions.

use crate::input::pad_lights;
use serde_json::{Map, Value};
use time::OffsetDateTime;
use zax_platform::input::pad_type::{self, PadType};
use zax_platform::input::PhysicalControl;

use crate::input::binding_target::BindingTarget;
use crate::input::input_action::PLAYER_COUNT;
use crate::input::pad_model::overlay;
use crate::input::pad_signature::{GuidMatch, PadSignature, PriorityEntry, SignatureCriteria};
use crate::input::zapper_config::{GunCalibration, ZapperConfig, ZapperSlot};
use crate::input::{BindingSet, FaceLayout, InputBindings, PlayerSource};
use crate::user_data_paths::{set_aside_corrupt_file, write_atomic, UserDataPaths};

/// Schema version of the file.
pub const SCHEMA_VERSION: i64 = 2;
/// Notification text of an unreadable file.
pub const UNREADABLE_MESSAGE: &str = "Input bindings were unreadable and have been reset.";
/// Notification text of a file written by a newer version.
pub const NEWER_VERSION_MESSAGE: &str = "Input bindings were created by a newer version.";

/// Where the bindings are read from and written to.
pub trait InputBindingStore {
    /// Replaces `bindings` with what the store holds.
    fn load(&mut self, bindings: &mut InputBindings);

    /// Writes `bindings`.
    fn save(&mut self, bindings: &InputBindings);

    /// The notification to show after the last load or save, if any.
    fn message(&self) -> Option<&str>;
}

/// A store that keeps nothing.
#[derive(Debug, Clone, Copy, Default)]
pub struct NullInputBindingStore;

impl InputBindingStore for NullInputBindingStore {
    fn load(&mut self, _bindings: &mut InputBindings) {}

    fn save(&mut self, _bindings: &InputBindings) {}

    fn message(&self) -> Option<&str> {
        None
    }
}

/// The store backed by `input.json` in the user data folder.
#[derive(Debug)]
pub struct FileInputBindingStore {
    paths: UserDataPaths,
    now: fn() -> OffsetDateTime,
    message: Option<String>,
    is_read_only_session: bool,
}

impl FileInputBindingStore {
    /// Creates a store over `paths`, taking the time of a quarantined file from `now`.
    #[must_use]
    pub fn new(paths: UserDataPaths, now: fn() -> OffsetDateTime) -> Self {
        Self {
            paths,
            now,
            message: None,
            is_read_only_session: false,
        }
    }

    /// Whether the file came from a newer version and is therefore never overwritten.
    #[must_use]
    pub const fn is_read_only_session(&self) -> bool {
        self.is_read_only_session
    }
}

impl InputBindingStore for FileInputBindingStore {
    fn load(&mut self, bindings: &mut InputBindings) {
        self.message = None;
        self.is_read_only_session = false;
        if !self.paths.input_file.is_file() {
            // REQ-PERS-075: first launch starts on the default bindings, no dialogue required.
            return;
        }
        let root = std::fs::read(&self.paths.input_file)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
            .and_then(|value| match value {
                Value::Object(map) => Some(map),
                _ => None,
            });
        let Some(root) = root else {
            set_aside_corrupt_file(&self.paths.input_file, (self.now)());
            self.message = Some(UNREADABLE_MESSAGE.to_owned());
            return;
        };
        if try_int(root.get("schemaVersion")).is_some_and(|version| version > SCHEMA_VERSION) {
            self.is_read_only_session = true;
            self.message = Some(NEWER_VERSION_MESSAGE.to_owned());
        }
        bindings.reset_all();
        read_keyboards(&root, bindings);
        if try_int(root.get("schemaVersion")).is_some_and(|version| version >= 2) {
            read_pad_types(&root, bindings);
            read_gamepads(&root, bindings);
            read_players(&root, bindings);
        } else {
            read_former_gamepads(&root, bindings);
        }
        read_last_gamepads(&root, bindings);
        read_zappers(&root, bindings);
    }

    fn save(&mut self, bindings: &InputBindings) {
        if !self.paths.is_writable || self.is_read_only_session {
            return;
        }
        let mut keyboards = Map::new();
        for player in 0..PLAYER_COUNT {
            keyboards.insert(player.to_string(), write_set(bindings.keyboard(player)));
        }
        let mut pad_types = Map::new();
        for kind in pad_type::ALL {
            pad_types.insert(kind.key().to_owned(), write_pad_type(bindings, kind));
        }
        let mut gamepads = Map::new();
        for identity in bindings.gamepad_identities() {
            gamepads.insert(identity.to_owned(), write_gamepad(bindings, identity));
        }
        let mut last = Map::new();
        for player in 0..PLAYER_COUNT {
            let identity = bindings
                .last_gamepad(player)
                .map_or(Value::Null, |identity| Value::String(identity.to_owned()));
            last.insert(player.to_string(), identity);
        }
        let mut root = Map::new();
        root.insert("schemaVersion".to_owned(), Value::from(SCHEMA_VERSION));
        root.insert("keyboard".to_owned(), Value::Object(keyboards));
        root.insert("padTypes".to_owned(), Value::Object(pad_types));
        root.insert("gamepads".to_owned(), Value::Object(gamepads));
        root.insert("lastGamepad".to_owned(), Value::Object(last));
        write_players(&mut root, bindings);
        write_zappers(&mut root, bindings);
        let text = format!("{:#}", Value::Object(root));
        if let Err(error) = write_atomic(&self.paths.input_file, text.as_bytes()) {
            self.message = Some(
                self.paths
                    .unwritable_message
                    .clone()
                    .unwrap_or_else(|| error.to_string()),
            );
        }
    }

    fn message(&self) -> Option<&str> {
        self.message.as_deref()
    }
}

fn read_keyboards(root: &Map<String, Value>, bindings: &mut InputBindings) {
    let Some(Value::Object(keyboards)) = root.get("keyboard") else {
        return;
    };
    for player in 0..PLAYER_COUNT {
        if let Some(Value::Object(entries)) = keyboards.get(&player.to_string()) {
            bindings.keyboard_mut(player).replace(read_set(entries));
        }
    }
}

/// The pads of a schema 1 file: one whole set each.
fn read_former_gamepads(root: &Map<String, Value>, bindings: &mut InputBindings) {
    let Some(Value::Object(gamepads)) = root.get("gamepads") else {
        return;
    };
    for (identity, node) in gamepads {
        let Value::Object(entries) = node else {
            continue;
        };
        if identity.trim().is_empty() {
            continue;
        }
        // The set is read whole: a remembered set is authoritative and must not be mixed with
        // the §4.3 defaults (REQ-INP-025). The file does not say whether the pad had a mapping:
        // only a name that gives a type away settles it now, the pad itself does otherwise.
        let named =
            Some(pad_type::classify(identity, "", true)).filter(|kind| *kind != PadType::Generic);
        bindings.insert_loaded_gamepad(identity, None, read_set(entries), true);
        if let Some(kind) = named {
            bindings.gamepad_of_type_mut(identity, kind);
        }
    }
}

fn read_pad_types(root: &Map<String, Value>, bindings: &mut InputBindings) {
    let Some(Value::Object(types)) = root.get("padTypes") else {
        return;
    };
    for (key, node) in types {
        let (Some(kind), Value::Object(entry)) = (PadType::parse(key), node) else {
            continue;
        };
        let layout = match entry.get("faceLayout") {
            Some(Value::String(text)) => FaceLayout::parse(text),
            _ => None,
        };
        let left_stick = !matches!(entry.get("leftStickDpad"), Some(Value::Bool(false)));
        let changes = match entry.get("changes") {
            Some(Value::Object(changes)) => read_changes(changes),
            _ => Vec::new(),
        };
        bindings.load_type(kind, layout, left_stick, &changes);
    }
}

/// The pads of a schema 2 file: a type and the exceptions over it, or a whole set for a pad
/// whose type is not known yet.
fn read_gamepads(root: &Map<String, Value>, bindings: &mut InputBindings) {
    let Some(Value::Object(gamepads)) = root.get("gamepads") else {
        return;
    };
    for (identity, node) in gamepads {
        let Value::Object(entry) = node else {
            continue;
        };
        if identity.trim().is_empty() {
            continue;
        }
        let kind = match entry.get("type") {
            Some(Value::String(text)) => PadType::parse(text),
            _ => None,
        };
        let set = match (kind, entry.get("exceptions"), entry.get("bindings")) {
            (Some(kind), Some(Value::Object(exceptions)), _) => {
                overlay(bindings.type_set(kind), &read_changes(exceptions))
            }
            (Some(kind), None, None) => bindings.type_set(kind).bindings().to_vec(),
            (_, _, Some(Value::Object(entries))) => read_set(entries),
            _ => continue,
        };
        // A whole set stands for a pad without a type, even when the file names one.
        let kind = kind.filter(|_| !matches!(entry.get("bindings"), Some(Value::Object(_))));
        let pre_hotkey = matches!(entry.get("preHotkey"), Some(Value::Bool(true)));
        bindings.insert_loaded_gamepad(identity, kind, set, pre_hotkey);
    }
}

#[allow(clippy::too_many_lines)] // one optional entry after another
fn read_players(root: &Map<String, Value>, bindings: &mut InputBindings) {
    if let Some(Value::Object(players)) = root.get("players") {
        for player in 0..PLAYER_COUNT {
            let Some(Value::Object(entry)) = players.get(&player.to_string()) else {
                continue;
            };
            let source = match (entry.get("source"), entry.get("pad")) {
                (Some(Value::String(source)), Some(Value::String(pad)))
                    if source.eq_ignore_ascii_case("pad") && !pad.trim().is_empty() =>
                {
                    PlayerSource::Pad(pad.clone())
                }
                (Some(Value::String(source)), _) if source.eq_ignore_ascii_case("nobody") => {
                    PlayerSource::Nobody
                }
                _ => PlayerSource::Auto,
            };
            bindings.set_player_source(player, source);
        }
    }
    if let Some(Value::Array(priority)) = root.get("autoPriority") {
        let priority: Vec<PriorityEntry> = priority
            .iter()
            .filter_map(|node| match node {
                Value::String(text) => PadType::parse(text).map(PriorityEntry::Type),
                Value::Object(signature) => {
                    Some(PriorityEntry::Signature(read_signature(signature)))
                }
                _ => None,
            })
            .collect();
        bindings.set_auto_entries(Some(priority));
    }
    if let Some(Value::Bool(enabled)) = root.get("keyboardPlaysPlayerOne") {
        bindings.set_keyboard_plays_player_one(*enabled);
    }
    if let Some(Value::String(button)) = root.get("hotkeyButton") {
        if let Some(button) = crate::input::HotkeyButton::parse(button) {
            bindings.set_hotkey_button(button);
        }
    }
    if let Some(wish) = root
        .get("fourPlayers")
        .and_then(Value::as_str)
        .and_then(crate::emulation::game_ports::FourPlayers::parse)
    {
        bindings.set_four_players(wish);
    }
    if let Some(Value::Object(entry)) = root.get("microphone") {
        let mut config = crate::input::microphone::MicrophoneConfig::default();
        if let Some(Value::Bool(on)) = entry.get("shake") {
            config.shake = *on;
        }
        if let Some(Value::Bool(on)) = entry.get("voice") {
            config.voice = *on;
        }
        #[allow(clippy::cast_possible_truncation)] // a strength and a level, near 1
        if let Some(value) = entry.get("shakeStrength").and_then(Value::as_f64) {
            config.shake_strength = value as f32;
        }
        #[allow(clippy::cast_possible_truncation)]
        if let Some(value) = entry.get("voiceLevel").and_then(Value::as_f64) {
            config.voice_level = value as f32;
        }
        bindings.set_microphone(config);
    }
    if let Some(Value::Object(entry)) = root.get("pachinko") {
        let mut config = crate::input::pachinko::PachinkoConfig::default();
        if let Some(Value::Bool(plugged)) = entry.get("plugged") {
            config.off = !*plugged;
        }
        if let Some(lever) = entry
            .get("lever")
            .and_then(Value::as_str)
            .and_then(crate::input::pachinko::LeverSource::parse)
        {
            config.lever = lever;
        }
        bindings.set_pachinko(config);
    }
    if let Some(Value::Object(entry)) = root.get("paddle") {
        let mut config = crate::input::paddle::PaddleConfig::default();
        if let Some(source) = entry
            .get("source")
            .and_then(Value::as_str)
            .and_then(crate::input::paddle::KnobSource::parse)
        {
            config.source = source;
        }
        #[allow(clippy::cast_possible_truncation)] // a speed of a few travels a second
        if let Some(speed) = entry.get("speed").and_then(Value::as_f64) {
            config.speed = speed as f32;
        }
        if let Some(Value::String(device)) = entry.get("axisDevice") {
            config.axis_device.clone_from(device);
        }
        if let Some(axis) = entry.get("axis").and_then(Value::as_i64) {
            config.axis = i32::try_from(axis).unwrap_or(0);
        }
        if let Some(Value::Bool(invert)) = entry.get("invert") {
            config.invert = *invert;
        }
        if let Some(Value::String(device)) = entry.get("rawDevice") {
            config.raw_device.clone_from(device);
        }
        #[allow(clippy::cast_possible_truncation)]
        if let Some(speed) = entry.get("rawSpeed").and_then(Value::as_f64) {
            config.raw_speed = speed as f32;
        }
        bindings.set_paddle(config);
    }
    if let Some(Value::Bool(plugged)) = root.get("oekaKidsTablet") {
        bindings.set_tablet(*plugged);
    }
    if let Some(Value::Bool(plugged)) = root.get("konamiHyperShot") {
        bindings.set_konami_hyper_shot(*plugged);
    }
    if let Some(Value::Bool(enabled)) = root.get("pauseOnUnplug") {
        bindings.set_pause_on_unplug(*enabled);
    }
    if let Some(Value::Bool(enabled)) = root.get("priorityTakesOver") {
        bindings.set_priority_takes_over(*enabled);
    }
    if let Some(Value::Bool(enabled)) = root.get("padLights") {
        bindings.set_pad_lights(*enabled);
    }
    if let Some(Value::Array(colors)) = root.get("playerLights") {
        for (player, color) in colors.iter().enumerate() {
            if let Some(color) = color.as_str().and_then(pad_lights::from_hex) {
                bindings.set_player_light(player, color);
            }
        }
    }
    if let Some(color) = root
        .get("freeLight")
        .and_then(Value::as_str)
        .and_then(pad_lights::from_hex)
    {
        bindings.set_free_light(color);
    }
}

/// A USB id as the file holds it: four hexadecimal digits, `0x` allowed before them.
fn read_id(node: Option<&Value>) -> Option<u16> {
    let text = node?.as_str()?.trim();
    let digits = text
        .strip_prefix("0x")
        .or_else(|| text.strip_prefix("0X"))
        .unwrap_or(text);
    u16::from_str_radix(digits, 16).ok()
}

fn write_id(id: u16) -> Value {
    Value::String(format!("{id:04X}"))
}

/// A signature of the priority list. A criterion the file does not hold, or holds in a way
/// that cannot be read, is not set; a signature left without any is dropped by the bindings.
fn read_signature(node: &Map<String, Value>) -> PadSignature {
    let text = |key: &str| {
        node.get(key)
            .and_then(Value::as_str)
            .map(str::to_owned)
            .filter(|text| !text.trim().is_empty())
    };
    let sub_type = node.get("xinputSubType").and_then(|value| match value {
        Value::String(name) => zax_platform::input::xinput_ids::sub_type_from_name(name)
            .or_else(|| read_id(Some(value)).and_then(|id| u8::try_from(id).ok())),
        Value::Number(number) => number.as_u64().and_then(|id| u8::try_from(id).ok()),
        _ => None,
    });
    PadSignature {
        name: text("signature").unwrap_or_default(),
        criteria: SignatureCriteria {
            sdl_vendor: read_id(node.get("sdlVendor")),
            sdl_product: read_id(node.get("sdlProduct")),
            sdl_revision: read_id(node.get("sdlRevision")),
            name_contains: text("nameContains"),
            guid: text("guidEquals")
                .map(|guid| (GuidMatch::Equals, guid))
                .or_else(|| text("guidContains").map(|guid| (GuidMatch::Contains, guid))),
            xinput_vendor: read_id(node.get("xinputVendor")),
            xinput_product: read_id(node.get("xinputProduct")),
            xinput_sub_type: sub_type,
            probably_virtual: node.get("probablyVirtual").and_then(Value::as_bool),
        },
    }
}

fn write_signature(signature: &PadSignature) -> Value {
    let criteria = &signature.criteria;
    let mut node = Map::new();
    node.insert(
        "signature".to_owned(),
        Value::String(signature.name.clone()),
    );
    for (key, id) in [
        ("sdlVendor", criteria.sdl_vendor),
        ("sdlProduct", criteria.sdl_product),
        ("sdlRevision", criteria.sdl_revision),
        ("xinputVendor", criteria.xinput_vendor),
        ("xinputProduct", criteria.xinput_product),
    ] {
        if let Some(id) = id {
            node.insert(key.to_owned(), write_id(id));
        }
    }
    if let Some(fragment) = &criteria.name_contains {
        node.insert("nameContains".to_owned(), Value::String(fragment.clone()));
    }
    if let Some((mode, guid)) = &criteria.guid {
        let key = match mode {
            GuidMatch::Equals => "guidEquals",
            GuidMatch::Contains => "guidContains",
        };
        node.insert(key.to_owned(), Value::String(guid.clone()));
    }
    if let Some(sub_type) = criteria.xinput_sub_type {
        // By its name where XInput has one, so that the file reads; by its number otherwise.
        let name = zax_platform::input::xinput_ids::sub_type_name(sub_type);
        let value = if zax_platform::input::xinput_ids::sub_type_from_name(name) == Some(sub_type) {
            Value::String(name.to_owned())
        } else {
            Value::Number(sub_type.into())
        };
        node.insert("xinputSubType".to_owned(), value);
    }
    if let Some(is_virtual) = criteria.probably_virtual {
        node.insert("probablyVirtual".to_owned(), Value::Bool(is_virtual));
    }
    Value::Object(node)
}

fn read_last_gamepads(root: &Map<String, Value>, bindings: &mut InputBindings) {
    let Some(Value::Object(last)) = root.get("lastGamepad") else {
        return;
    };
    for player in 0..PLAYER_COUNT {
        let identity = match last.get(&player.to_string()) {
            Some(Value::String(identity)) if !identity.trim().is_empty() => Some(identity.as_str()),
            _ => None,
        };
        bindings.set_last_gamepad(player, identity);
    }
}

fn write_pad_type(bindings: &InputBindings, kind: PadType) -> Value {
    let mut entry = Map::new();
    if bindings.has_chosen_face_layout(kind) {
        entry.insert(
            "faceLayout".to_owned(),
            Value::String(bindings.face_layout(kind).key().to_owned()),
        );
    }
    entry.insert(
        "leftStickDpad".to_owned(),
        Value::Bool(bindings.left_stick_dpad(kind)),
    );
    entry.insert(
        "changes".to_owned(),
        write_changes(&bindings.type_changes(kind)),
    );
    Value::Object(entry)
}

fn write_gamepad(bindings: &InputBindings, identity: &str) -> Value {
    let mut entry = Map::new();
    if let Some(kind) = bindings.pad_type_of(identity) {
        entry.insert("type".to_owned(), Value::String(kind.key().to_owned()));
        entry.insert(
            "exceptions".to_owned(),
            write_changes(&bindings.exceptions(identity)),
        );
    } else if let Some(set) = bindings.find_gamepad(identity) {
        // A pad an earlier version saved and that has not been seen since: its set whole.
        entry.insert("type".to_owned(), Value::Null);
        entry.insert("bindings".to_owned(), write_set(set));
        // P4: a set from a schema 1 file, from before the Hotkey button.
        if bindings.is_pre_hotkey(identity) {
            entry.insert("preHotkey".to_owned(), Value::Bool(true));
        }
    }
    Value::Object(entry)
}

fn write_players(root: &mut Map<String, Value>, bindings: &InputBindings) {
    let mut players = Map::new();
    for player in 0..PLAYER_COUNT {
        let mut entry = Map::new();
        let (source, pad) = match bindings.player_source(player) {
            PlayerSource::Auto => ("auto", None),
            PlayerSource::Pad(identity) => ("pad", Some(identity.clone())),
            PlayerSource::Nobody => ("nobody", None),
        };
        entry.insert("source".to_owned(), Value::String(source.to_owned()));
        if let Some(pad) = pad {
            entry.insert("pad".to_owned(), Value::String(pad));
        }
        players.insert(player.to_string(), Value::Object(entry));
    }
    root.insert("players".to_owned(), Value::Object(players));
    // The list is only written when the player chose it: the default follows the device.
    if bindings.has_chosen_auto_priority() {
        let priority = bindings
            .auto_entries()
            .iter()
            .map(|entry| match entry {
                PriorityEntry::Type(kind) => Value::String(kind.key().to_owned()),
                PriorityEntry::Signature(signature) => write_signature(signature),
            })
            .collect();
        root.insert("autoPriority".to_owned(), Value::Array(priority));
    }
    // P4: the Hotkey button, written once chosen (Guide is the default).
    if bindings.hotkey_button() != crate::input::HotkeyButton::default() {
        root.insert(
            "hotkeyButton".to_owned(),
            Value::String(bindings.hotkey_button().key().to_owned()),
        );
    }
    root.insert(
        "keyboardPlaysPlayerOne".to_owned(),
        Value::Bool(bindings.keyboard_plays_player_one()),
    );
    root.insert(
        "fourPlayers".to_owned(),
        Value::String(bindings.four_players().key().to_owned()),
    );
    let microphone = bindings.microphone();
    let mut entry = serde_json::Map::new();
    entry.insert("shake".to_owned(), Value::Bool(microphone.shake));
    entry.insert(
        "shakeStrength".to_owned(),
        serde_json::json!(f64::from(microphone.shake_strength)),
    );
    entry.insert("voice".to_owned(), Value::Bool(microphone.voice));
    entry.insert(
        "voiceLevel".to_owned(),
        serde_json::json!(f64::from(microphone.voice_level)),
    );
    root.insert("microphone".to_owned(), Value::Object(entry));
    let pachinko = bindings.pachinko();
    root.insert(
        "pachinko".to_owned(),
        serde_json::json!({ "plugged": !pachinko.off, "lever": pachinko.lever.key() }),
    );
    root.insert("oekaKidsTablet".to_owned(), Value::Bool(bindings.tablet()));
    let paddle = bindings.paddle();
    root.insert(
        "paddle".to_owned(),
        serde_json::json!({
            "source": paddle.source.key(),
            "speed": f64::from(paddle.speed),
            "axisDevice": paddle.axis_device,
            "axis": paddle.axis,
            "invert": paddle.invert,
            "rawDevice": paddle.raw_device,
            "rawSpeed": f64::from(paddle.raw_speed),
        }),
    );
    root.insert(
        "konamiHyperShot".to_owned(),
        Value::Bool(bindings.konami_hyper_shot()),
    );
    root.insert(
        "pauseOnUnplug".to_owned(),
        Value::Bool(bindings.pause_on_unplug()),
    );
    root.insert(
        "priorityTakesOver".to_owned(),
        Value::Bool(bindings.priority_takes_over()),
    );
    root.insert("padLights".to_owned(), Value::Bool(bindings.pad_lights()));
    root.insert(
        "playerLights".to_owned(),
        Value::Array(
            (0..pad_lights::LIGHT_PLAYERS)
                .map(|player| Value::String(pad_lights::to_hex(bindings.player_light(player))))
                .collect(),
        ),
    );
    root.insert(
        "freeLight".to_owned(),
        Value::String(pad_lights::to_hex(bindings.free_light())),
    );
}

/// The Zappers (lot CONTROLLER, P2): `zappers.main` and `zappers.second`, and the calibration
/// of each gun by its device path (`gunCalibrations`).
fn read_zappers(root: &Map<String, Value>, bindings: &mut InputBindings) {
    if let Some(Value::Object(zappers)) = root.get("zappers") {
        for slot in ZapperSlot::ALL {
            let node = zappers.get(slot.key()).unwrap_or(&Value::Null);
            bindings.load_zapper(slot, ZapperConfig::read(node));
        }
    }
    if let Some(Value::Object(calibrations)) = root.get("gunCalibrations") {
        for (device, node) in calibrations {
            bindings.set_gun_calibration(device, GunCalibration::read(node));
        }
    }
    if let Some(node) = root.get("wiimotePassthrough") {
        bindings.set_passthrough(crate::input::wiimote_passthrough::PassthroughConfig::read(node));
    }
}

fn write_zappers(root: &mut Map<String, Value>, bindings: &InputBindings) {
    let mut zappers = Map::new();
    for slot in ZapperSlot::ALL {
        zappers.insert(slot.key().to_owned(), bindings.zapper(slot).write());
    }
    root.insert("zappers".to_owned(), Value::Object(zappers));
    let mut calibrations = Map::new();
    for (device, calibration) in bindings.gun_calibrations() {
        calibrations.insert(device.to_owned(), calibration.write());
    }
    root.insert("gunCalibrations".to_owned(), Value::Object(calibrations));
    root.insert(
        "wiimotePassthrough".to_owned(),
        bindings.passthrough().write(),
    );
}

/// Changes over a base set: a target emptied is written as an empty text.
fn write_changes(changes: &[(BindingTarget, PhysicalControl)]) -> Value {
    let mut entries = Map::new();
    for (target, control) in changes {
        entries.insert(target.key(), Value::String(control.to_string()));
    }
    Value::Object(entries)
}

/// Reads changes over a base set: an empty or unreadable control empties its target.
fn read_changes(entries: &Map<String, Value>) -> Vec<(BindingTarget, PhysicalControl)> {
    entries
        .iter()
        .filter_map(|(key, node)| {
            let target = BindingTarget::parse(key);
            let Value::String(text) = node else {
                return None;
            };
            (!target.is_empty()).then(|| (target, PhysicalControl::parse(text)))
        })
        .collect()
}

fn write_set(set: &BindingSet) -> Value {
    let mut entries = Map::new();
    for (target, control) in set.bindings() {
        entries.insert(target.key(), Value::String(control.to_string()));
    }
    Value::Object(entries)
}

fn read_set(entries: &Map<String, Value>) -> Vec<(BindingTarget, PhysicalControl)> {
    entries
        .iter()
        .filter_map(|(key, node)| {
            let target = BindingTarget::parse(key);
            let Value::String(text) = node else {
                return None;
            };
            let control = PhysicalControl::parse(text);
            (!target.is_empty() && control.is_bound()).then_some((target, control))
        })
        .collect()
}

fn try_int(node: Option<&Value>) -> Option<i64> {
    match node? {
        Value::Number(number) => number.as_i64().or_else(|| {
            // Rounded like the C# `(int)Math.Round(double)`.
            #[allow(clippy::cast_possible_truncation)]
            number.as_f64().map(|value| value.round() as i64)
        }),
        _ => None,
    }
}
