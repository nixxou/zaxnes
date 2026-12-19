//! Every binding set of the program: one keyboard per player, one set per pad type and, for a
//! pad that has them, its exceptions on top of its type (SPEC-08 §2, REQ-INP-025, lot
//! CONTROLLER); and who plays with what.

use super::binding_set::BindingSet;
use super::binding_target::BindingTarget;
use super::default_bindings;
use super::hotkey::HotkeyButton;
use crate::emulation::game_ports::FourPlayers;
use super::input_action::{InputAction, PLAYER_COUNT};
use super::pad_lights::{DEFAULT_FREE_LIGHT, DEFAULT_PLAYER_LIGHTS, LIGHT_PLAYERS};
use super::pad_model::{
    difference, face_controls, overlay, same_bindings, FaceLayout, PlayerSource,
    DEFAULT_AUTO_ENTRIES,
};
use super::pad_signature::{self, PriorityEntry};
use super::zapper_config::{
    GunCalibration, TriggerControl, TriggerDevice, ZapperAction, ZapperConfig, ZapperSlot,
    STANDARD_AXES,
};
use zax_platform::input::pad_type::ALL as PAD_TYPES;
use zax_platform::input::{standard_gamepad, PadType, PhysicalControl};

/// The four halves of the left stick and the direction each plays when the stick also plays
/// the d-pad. The vertical axis counts upwards (SPEC-08 §4.3).
pub const LEFT_STICK_DIRECTIONS: [(i32, i32, InputAction); 4] = [
    (standard_gamepad::LEFT_STICK_X, -1, InputAction::LEFT),
    (standard_gamepad::LEFT_STICK_X, 1, InputAction::RIGHT),
    (standard_gamepad::LEFT_STICK_Y, 1, InputAction::UP),
    (standard_gamepad::LEFT_STICK_Y, -1, InputAction::DOWN),
];

/// What a pad type is set to.
#[derive(Debug, Clone)]
struct TypeEntry {
    /// The bindings every pad of the type plays with.
    set: BindingSet,
    /// The face layout the player chose; `None` leaves the defaults of the device as they are.
    layout: Option<FaceLayout>,
    /// Whether the left stick also plays the d-pad.
    left_stick_dpad: bool,
}

/// A pad the program remembers.
#[derive(Debug, Clone)]
struct PadEntry {
    identity: String,
    /// The type of the pad; `None` for a pad an earlier version saved and that has not been
    /// seen since, whose set stands whole until then.
    pad_type: Option<PadType>,
    /// What the pad plays with: its type's set with its exceptions on top.
    set: BindingSet,
    /// Whether the set was saved whole before the pads had a Hotkey button (a schema 1 file)
    /// and the pad has not been seen since: it gets the Hotkey shortcuts of the device's
    /// defaults when its type is known, where it binds nothing of its own to them.
    pre_hotkey: bool,
}

/// The keyboards, the pad types, the remembered gamepads and the players.
// Its flags are independent settings of the player, not the states of one machine.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone)]
pub struct InputBindings {
    keyboards: [BindingSet; PLAYER_COUNT],
    types: [TypeEntry; PAD_TYPES.len()],
    gamepads: Vec<PadEntry>,
    last_gamepads: [Option<String>; PLAYER_COUNT],
    sources: [PlayerSource; PLAYER_COUNT],
    /// What the player wants of the adapter for players three and four.
    four_players: FourPlayers,
    /// Lot MIC: how the Famicom's microphone is heard besides its action.
    microphone: super::microphone::MicrophoneConfig,
    /// Whether the games made for the Konami Hyper Shot get one (else the pads play alone).
    konami_hyper_shot: bool,
    /// The pachinko controller of the games made for it.
    pachinko: super::pachinko::PachinkoConfig,
    /// Whether the games made for the Oeka Kids tablet get it, its pen on the pointer.
    tablet: bool,
    /// What turns the Arkanoid paddle's knob.
    paddle: super::paddle::PaddleConfig,
    /// The entries (pad types and signatures) an Auto player takes its pad from, strongest
    /// first; `None` is the default of the device.
    auto_priority: Option<Vec<PriorityEntry>>,
    keyboard_plays_player_one: bool,
    pause_on_unplug: bool,
    /// Whether a connected pad ranked higher in the priority list takes an Auto player's place
    /// from the pad it has (owner request, 2026-12-02).
    priority_takes_over: bool,
    /// Whether the pads with a light are lit in their player's colour (owner request,
    /// 2026-12-02).
    pad_lights: bool,
    /// The colour of each player's pad, the multitap's players included.
    player_lights: [[u8; 3]; LIGHT_PLAYERS],
    /// The colour of a pad that plays nobody.
    free_light: [u8; 3],
    /// The button of the pad that makes the "Hotkey + control" shortcuts (P4).
    hotkey_button: HotkeyButton,
    /// The Zapper and the second Zapper ([`ZapperSlot::index`]).
    zappers: [ZapperConfig; ZapperSlot::ALL.len()],
    /// Whether the Zappers were read from the file (else the former settings give the first).
    zappers_saved: bool,
    /// The calibration of each gun that reports a point of the screen, by its device path.
    gun_calibrations: Vec<(String, GunCalibration)>,
    /// The Wii Remotes' Bluetooth passthrough: its settings and its pairings (lot WIIMOTE).
    passthrough: super::wiimote_passthrough::PassthroughConfig,
    structure_revision: u64,
    device: DeviceDefaults,
}

/// The device whose defaults the pads get.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DeviceDefaults {
    /// None chosen yet: the table of SPEC-08 §4.3 (`default_bindings::create_gamepad`).
    Standard,
    /// A handheld console (`default_bindings::handheld_gamepad_set`).
    Handheld,
    /// The Android package: the handheld's and the rollback
    /// (`default_bindings::create_android_gamepad`).
    Android,
    /// The desktop, which plays as its console mode: the handheld's by the positions of its
    /// buttons rather than by their labels (`default_bindings::create_desktop_console_gamepad`).
    DesktopConsole,
}

impl Default for InputBindings {
    fn default() -> Self {
        Self::new()
    }
}

fn same_identity(left: &str, right: &str) -> bool {
    left.to_lowercase() == right.to_lowercase()
}

fn type_index(pad_type: PadType) -> usize {
    PAD_TYPES
        .iter()
        .position(|candidate| *candidate == pad_type)
        .unwrap_or(0)
}

/// Gives `set` the `bindings` when it does not hold them already, so that a set that does not
/// change is not written again.
fn replace_if_different(set: &mut BindingSet, bindings: &[(BindingTarget, PhysicalControl)]) {
    let same = set.bindings().len() == bindings.len()
        && bindings
            .iter()
            .all(|binding| set.bindings().contains(binding));
    if !same {
        set.replace(bindings.iter().cloned());
    }
}

impl InputBindings {
    /// Creates the bindings of a first launch: the default keyboards, no gamepad.
    #[must_use]
    pub fn new() -> Self {
        Self {
            keyboards: std::array::from_fn(default_bindings::create_keyboard),
            types: PAD_TYPES.map(|pad_type| TypeEntry {
                set: default_bindings::create_gamepad(pad_type.is_standard()),
                layout: None,
                left_stick_dpad: true,
            }),
            gamepads: Vec::new(),
            last_gamepads: std::array::from_fn(|_| None),
            sources: std::array::from_fn(|_| PlayerSource::Auto),
            four_players: FourPlayers::Auto,
            microphone: super::microphone::MicrophoneConfig::default(),
            konami_hyper_shot: true,
            tablet: true,
            paddle: super::paddle::PaddleConfig {
                source: super::paddle::KnobSource::Triggers,
                speed: 1.5,
                axis_device: String::new(),
                axis: 0,
                invert: false,
                raw_device: String::new(),
                raw_speed: 1.0,
            },
            pachinko: super::pachinko::PachinkoConfig {
                off: false,
                lever: super::pachinko::LeverSource::Trigger,
            },
            auto_priority: None,
            keyboard_plays_player_one: true,
            pause_on_unplug: true,
            priority_takes_over: true,
            pad_lights: true,
            player_lights: DEFAULT_PLAYER_LIGHTS,
            free_light: DEFAULT_FREE_LIGHT,
            hotkey_button: HotkeyButton::default(),
            zappers: std::array::from_fn(|_| ZapperConfig::default()),
            zappers_saved: false,
            gun_calibrations: Vec::new(),
            passthrough: super::wiimote_passthrough::PassthroughConfig::default(),
            structure_revision: 0,
            device: DeviceDefaults::Standard,
        }
    }

    /// Gives the pads the handheld defaults from now on. A pad whose saved set is still the
    /// desktop default, which an earlier version gave every pad, gets them at once; a set the
    /// player changed is kept.
    pub fn use_handheld_defaults(&mut self) {
        let former = [
            default_bindings::create_gamepad(true),
            // P4: the handheld's default before the Hotkey shortcuts.
            default_bindings::create_handheld_gamepad(true),
        ];
        self.switch_defaults(&former, DeviceDefaults::Handheld);
    }

    /// Gives the pads the defaults of the Android package from now on: the handheld's and the
    /// rollback on the right stick's click, as the desktop's console mode has it (owner request).
    /// A pad whose saved set is still the desktop's or the handheld's default gets them at once; a
    /// set the player changed is kept.
    pub fn use_android_defaults(&mut self) {
        let former = [
            default_bindings::create_gamepad(true),
            default_bindings::create_handheld_gamepad(true),
            // P4: Android's default before the Hotkey shortcuts, and the handheld's with them.
            default_bindings::create_android_gamepad(true),
            default_bindings::with_hotkey_shortcuts(
                default_bindings::create_handheld_gamepad(true),
                true,
            ),
        ];
        self.switch_defaults(&former, DeviceDefaults::Android);
    }

    /// Gives the pads the defaults of the desktop's console mode from now on: those of a
    /// handheld, the face buttons where a handheld has them, the rollback on the right stick's
    /// click (owner request). A pad whose saved set is still a default of an earlier version (the
    /// desktop's, the handheld's, the console's without the rollback, or the one that had NES A
    /// and B on the pad's A and B) gets them at once; a set the player changed is kept.
    pub fn use_desktop_console_defaults(&mut self) {
        let mut by_labels = default_bindings::create_handheld_gamepad(true);
        by_labels.set_action(
            InputAction::ROLL_BACK,
            PhysicalControl::button(standard_gamepad::RIGHT_STICK),
        );
        let former = [
            default_bindings::create_gamepad(true),
            default_bindings::create_handheld_gamepad(true),
            default_bindings::create_former_desktop_console_gamepad(true),
            by_labels,
            // P4: the console's default before the Hotkey shortcuts, and the handheld's with
            // them.
            default_bindings::create_desktop_console_gamepad(true),
            default_bindings::with_hotkey_shortcuts(
                default_bindings::create_handheld_gamepad(true),
                true,
            ),
        ];
        self.switch_defaults(&former, DeviceDefaults::DesktopConsole);
    }

    /// Changes the defaults of the device to those of `device`. A pad type still at its defaults, or
    /// at one of the `former` ones, takes the new defaults; a pad without exceptions, or still at
    /// a `former` default, follows its type; everything the player changed is kept.
    fn switch_defaults(&mut self, former: &[BindingSet], device: DeviceDefaults) {
        // A former default, alone or with the Hotkey shortcuts a set from before the Hotkey
        // button was given when its pad's type was found (`resolve_type`).
        let is_former = |set: &BindingSet| {
            former.iter().any(|default| {
                same_bindings(set, default)
                    || same_bindings(
                        set,
                        &default_bindings::with_hotkey_shortcuts(default.clone(), true),
                    )
            })
        };
        let type_follows = PAD_TYPES.map(|pad_type| {
            let set = &self.types[type_index(pad_type)].set;
            same_bindings(set, &self.default_type_set(pad_type))
                || (pad_type.is_standard() && is_former(set))
        });
        let pad_follows: Vec<bool> = self
            .gamepads
            .iter()
            .map(|pad| {
                is_former(&pad.set)
                    || pad.pad_type.is_some_and(|pad_type| {
                        same_bindings(&pad.set, &self.types[type_index(pad_type)].set)
                    })
            })
            .collect();
        self.device = device;
        for (pad_type, follows) in PAD_TYPES.into_iter().zip(type_follows) {
            if follows {
                let defaults = self.default_type_set(pad_type);
                replace_if_different(
                    &mut self.types[type_index(pad_type)].set,
                    defaults.bindings(),
                );
            }
        }
        let untyped = self.default_gamepad(true);
        for (position, follows) in pad_follows.into_iter().enumerate() {
            if !follows {
                continue;
            }
            let bindings = match self.gamepads[position].pad_type {
                Some(pad_type) => self.types[type_index(pad_type)].set.bindings().to_vec(),
                None => untyped.bindings().to_vec(),
            };
            replace_if_different(&mut self.gamepads[position].set, &bindings);
        }
        // A Zapper still at a default of another device takes this one's.
        let zapper = self.default_zapper();
        for slot in ZapperSlot::ALL.into_iter().filter(|slot| slot.is_zapper()) {
            let config = &self.zappers[slot.index()];
            if *config != zapper && is_default_zapper(config) {
                self.set_zapper(slot, zapper.clone());
            }
        }
    }

    /// What a Zapper starts with on this device: a handheld has no mouse, so its pad's stick
    /// moves a sight (owner request); elsewhere the system pointer aims, a finger on Android
    /// without a sight under it (owner request, 2026-12-19).
    #[must_use]
    pub fn default_zapper(&self) -> ZapperConfig {
        match self.device {
            DeviceDefaults::Handheld => ZapperConfig::stick_sight(),
            DeviceDefaults::Android => ZapperConfig::finger(),
            _ => ZapperConfig::default(),
        }
    }

    /// The default set of a `standard` pad (or an empty one) on this device. A device that
    /// chose its defaults has the Hotkey shortcuts too (P4: quick save and quick load on
    /// Hotkey + R1 and Hotkey + L1); the table of SPEC-08 §4.3 alone has none.
    fn default_gamepad(&self, standard: bool) -> BindingSet {
        let set = match self.device {
            DeviceDefaults::DesktopConsole => {
                default_bindings::create_desktop_console_gamepad(standard)
            }
            DeviceDefaults::Android => default_bindings::create_android_gamepad(standard),
            DeviceDefaults::Handheld => default_bindings::create_handheld_gamepad(standard),
            DeviceDefaults::Standard => return default_bindings::create_gamepad(standard),
        };
        default_bindings::with_hotkey_shortcuts(set, standard)
    }

    /// Whether the console's fixed face buttons stand where a handheld has them rather than
    /// by their labels ([`super::hotkey::ConsoleShortcut::control`]): the desktop.
    #[must_use]
    pub fn console_buttons_by_position(&self) -> bool {
        self.device == DeviceDefaults::DesktopConsole
    }

    /// The default set of `pad_type` on this device: the device's defaults, NES A and B placed
    /// by the face layout of the type when the device or the player gives one.
    #[must_use]
    pub fn default_type_set(&self, pad_type: PadType) -> BindingSet {
        let mut set = self.default_gamepad(pad_type.is_standard());
        if !pad_type.is_standard() {
            return set;
        }
        let layout = self.types[type_index(pad_type)]
            .layout
            .or((self.device == DeviceDefaults::DesktopConsole).then_some(FaceLayout::ByPosition));
        if let Some(layout) = layout {
            let (a, b) = face_controls(pad_type, layout);
            set.set_action(InputAction::A, a);
            set.set_action(InputAction::B, b);
        }
        set
    }

    /// How many changes the bindings went through: the sets' own changes plus the gamepads
    /// added or forgotten, the last-used pads and the players' settings. The persistence layer
    /// writes when it moved.
    #[must_use]
    pub fn revision(&self) -> u64 {
        self.structure_revision
            + self.keyboards.iter().map(BindingSet::revision).sum::<u64>()
            + self
                .types
                .iter()
                .map(|entry| entry.set.revision())
                .sum::<u64>()
            + self
                .gamepads
                .iter()
                .map(|pad| pad.set.revision())
                .sum::<u64>()
    }

    /// The identities of the gamepads that have a set, in the order they were added.
    pub fn gamepad_identities(&self) -> impl Iterator<Item = &str> {
        self.gamepads.iter().map(|pad| pad.identity.as_str())
    }

    /// The keyboard set of `player` (0 or 1; a larger number reads as player two).
    #[must_use]
    pub fn keyboard(&self, player: usize) -> &BindingSet {
        &self.keyboards[player.min(PLAYER_COUNT - 1)]
    }

    /// The keyboard set of `player`, for editing.
    pub fn keyboard_mut(&mut self, player: usize) -> &mut BindingSet {
        &mut self.keyboards[player.min(PLAYER_COUNT - 1)]
    }

    // ---- Pad types ----

    /// The set every pad of `pad_type` plays with.
    #[must_use]
    pub fn type_set(&self, pad_type: PadType) -> &BindingSet {
        &self.types[type_index(pad_type)].set
    }

    /// Edits the set of `pad_type` ("every pad of this type"). The pads of the type follow, each
    /// keeping its own exceptions.
    pub fn edit_type_set<R>(
        &mut self,
        pad_type: PadType,
        edit: impl FnOnce(&mut BindingSet) -> R,
    ) -> R {
        let index = type_index(pad_type);
        let exceptions: Vec<(usize, Vec<(BindingTarget, PhysicalControl)>)> = self
            .gamepads
            .iter()
            .enumerate()
            .filter(|(_, pad)| pad.pad_type == Some(pad_type))
            .map(|(position, pad)| (position, difference(&pad.set, &self.types[index].set)))
            .collect();
        let result = edit(&mut self.types[index].set);
        for (position, changes) in exceptions {
            let bindings = overlay(&self.types[index].set, &changes);
            replace_if_different(&mut self.gamepads[position].set, &bindings);
        }
        result
    }

    /// What the player changed in the set of `pad_type` over its defaults.
    #[must_use]
    pub fn type_changes(&self, pad_type: PadType) -> Vec<(BindingTarget, PhysicalControl)> {
        difference(self.type_set(pad_type), &self.default_type_set(pad_type))
    }

    /// Puts `pad_type` back to its defaults: bindings, face layout, left stick. The pads of the
    /// type keep their exceptions.
    pub fn reset_type(&mut self, pad_type: PadType) {
        let entry = &mut self.types[type_index(pad_type)];
        entry.layout = None;
        entry.left_stick_dpad = true;
        self.structure_revision += 1;
        let defaults = self.default_type_set(pad_type);
        self.edit_type_set(pad_type, |set| {
            replace_if_different(set, defaults.bindings());
        });
    }

    /// How NES A and B sit on the face buttons of `pad_type`: what the player chose, otherwise
    /// what the device's defaults do.
    #[must_use]
    pub fn face_layout(&self, pad_type: PadType) -> FaceLayout {
        self.types[type_index(pad_type)].layout.unwrap_or(
            if self.device == DeviceDefaults::DesktopConsole {
                FaceLayout::ByPosition
            } else {
                FaceLayout::ByLabel
            },
        )
    }

    /// Whether the player chose the face layout of `pad_type`, rather than the device.
    #[must_use]
    pub fn has_chosen_face_layout(&self, pad_type: PadType) -> bool {
        self.types[type_index(pad_type)].layout.is_some()
    }

    /// Lays NES A and B out on the face buttons of `pad_type`. Nothing for a pad without a
    /// mapping, whose buttons have no known place.
    pub fn set_face_layout(&mut self, pad_type: PadType, layout: FaceLayout) {
        if !pad_type.is_standard() || self.types[type_index(pad_type)].layout == Some(layout) {
            return;
        }
        self.types[type_index(pad_type)].layout = Some(layout);
        self.structure_revision += 1;
        let (a, b) = face_controls(pad_type, layout);
        self.edit_type_set(pad_type, |set| {
            set.set_action(InputAction::A, a);
            set.set_action(InputAction::B, b);
        });
    }

    /// Whether the left stick of a pad of `pad_type` also plays the d-pad.
    #[must_use]
    pub fn left_stick_dpad(&self, pad_type: PadType) -> bool {
        self.types[type_index(pad_type)].left_stick_dpad
    }

    /// Makes the left stick of the pads of `pad_type` play the d-pad as well, or not.
    pub fn set_left_stick_dpad(&mut self, pad_type: PadType, enabled: bool) {
        let entry = &mut self.types[type_index(pad_type)];
        if entry.left_stick_dpad != enabled {
            entry.left_stick_dpad = enabled;
            self.structure_revision += 1;
        }
    }

    /// The directions the left stick of the pad `identity` plays beside its bindings: those of
    /// the halves its set binds to nothing, when its type has the left stick play the d-pad. A
    /// pad without a mapping has no known left stick.
    pub fn left_stick_directions(
        &self,
        identity: &str,
    ) -> impl Iterator<Item = (PhysicalControl, InputAction)> + '_ {
        let pad = self.find_entry(identity).filter(|pad| {
            pad.pad_type
                .is_some_and(|pad_type| pad_type.is_standard() && self.left_stick_dpad(pad_type))
        });
        LEFT_STICK_DIRECTIONS
            .into_iter()
            .map(|(axis, direction, action)| (PhysicalControl::axis(axis, direction), action))
            .filter(move |(half, _)| {
                pad.is_some_and(|pad| {
                    pad.set
                        .bindings()
                        .iter()
                        .all(|(_, control)| control != half)
                })
            })
    }

    // ---- Pads ----

    fn find_entry(&self, identity: &str) -> Option<&PadEntry> {
        self.gamepads
            .iter()
            .find(|pad| same_identity(&pad.identity, identity))
    }

    /// Whether `identity` has a set.
    #[must_use]
    pub fn has_gamepad(&self, identity: &str) -> bool {
        self.find_entry(identity).is_some()
    }

    /// What the pad `identity` plays with, if the program knows it: its type's set with its
    /// exceptions on top.
    #[must_use]
    pub fn find_gamepad(&self, identity: &str) -> Option<&BindingSet> {
        self.find_entry(identity).map(|pad| &pad.set)
    }

    /// The type of the pad `identity`; `None` for an unknown pad, or one an earlier version
    /// saved and that has not been seen since.
    #[must_use]
    pub fn pad_type_of(&self, identity: &str) -> Option<PadType> {
        self.find_entry(identity).and_then(|pad| pad.pad_type)
    }

    /// The exceptions of the pad `identity`: what it changes over its type's set, an emptied
    /// target as [`PhysicalControl::NONE`]. A pad whose type is not known yet has its whole set
    /// for exceptions.
    #[must_use]
    pub fn exceptions(&self, identity: &str) -> Vec<(BindingTarget, PhysicalControl)> {
        self.find_entry(identity)
            .map_or_else(Vec::new, |pad| match pad.pad_type {
                Some(pad_type) => difference(&pad.set, self.type_set(pad_type)),
                None => pad.set.bindings().to_vec(),
            })
    }

    /// Whether the pad `identity` changes anything over its type's set.
    #[must_use]
    pub fn has_exceptions(&self, identity: &str) -> bool {
        !self.exceptions(identity).is_empty()
    }

    /// Drops the exceptions of the pad `identity`: it plays with its type's set again.
    pub fn clear_exceptions(&mut self, identity: &str) {
        let Some(position) = self
            .gamepads
            .iter()
            .position(|pad| same_identity(&pad.identity, identity))
        else {
            return;
        };
        let bindings = match self.gamepads[position].pad_type {
            Some(pad_type) => self.type_set(pad_type).bindings().to_vec(),
            None => self.default_gamepad(true).bindings().to_vec(),
        };
        replace_if_different(&mut self.gamepads[position].set, &bindings);
    }

    /// The set of `identity`, created with the defaults of a `standard` pad (or empty) when the
    /// pad is new: [`Self::gamepad_of_type_mut`] for a generic pad or one without a mapping.
    pub fn gamepad_mut(&mut self, identity: &str, standard: bool) -> &mut BindingSet {
        let pad_type = if standard {
            PadType::Generic
        } else {
            PadType::Unmapped
        };
        self.gamepad_of_type_mut(identity, pad_type)
    }

    /// What the pad `identity` plays with, for editing "this pad only": a change made there is
    /// an exception of the pad. A new pad starts on the set of `pad_type`. A pad an earlier
    /// version saved takes `pad_type` the first time it is seen: still at the defaults, it
    /// follows its type; otherwise only what differs from its type stays, as its exceptions.
    pub fn gamepad_of_type_mut(&mut self, identity: &str, pad_type: PadType) -> &mut BindingSet {
        let existing = self
            .gamepads
            .iter()
            .position(|pad| same_identity(&pad.identity, identity));
        let position = if let Some(position) = existing {
            if self.gamepads[position].pad_type.is_none() {
                self.resolve_type(position, pad_type);
            }
            position
        } else {
            let mut set = BindingSet::new(super::binding_target::BindingDeviceKind::Gamepad);
            set.replace(self.type_set(pad_type).bindings().iter().cloned());
            self.gamepads.push(PadEntry {
                identity: identity.to_owned(),
                pad_type: Some(pad_type),
                set,
                pre_hotkey: false,
            });
            self.structure_revision += 1;
            self.gamepads.len() - 1
        };
        &mut self.gamepads[position].set
    }

    /// Gives the pad at `position`, saved without a type, its type.
    fn resolve_type(&mut self, position: usize, pad_type: PadType) {
        self.gamepads[position].pad_type = Some(pad_type);
        self.structure_revision += 1;
        // P4: a set from before the Hotkey button never chose to leave the Hotkey shortcuts
        // empty; it gets those of the device's defaults.
        let pre_hotkey = std::mem::take(&mut self.gamepads[position].pre_hotkey);
        if pre_hotkey && pad_type.is_standard() && self.device != DeviceDefaults::Standard {
            let set = &mut self.gamepads[position].set;
            for (action, control) in default_bindings::hotkey_gamepad_set() {
                if !set.get_action(action).is_bound() {
                    set.set_action(action, control);
                }
            }
        }
        // A set an earlier version left at the defaults of every pad is no exception.
        let untouched = same_bindings(
            &self.gamepads[position].set,
            &self.default_gamepad(pad_type.is_standard()),
        );
        if untouched {
            let bindings = self.type_set(pad_type).bindings().to_vec();
            replace_if_different(&mut self.gamepads[position].set, &bindings);
        }
    }

    /// Whether the pad `identity` holds a whole set from before the Hotkey button, its type
    /// not known yet (the persistence layer keeps the fact).
    #[must_use]
    pub fn is_pre_hotkey(&self, identity: &str) -> bool {
        self.find_entry(identity)
            .is_some_and(|pad| pad.pad_type.is_none() && pad.pre_hotkey)
    }

    /// Remembers a pad read from the file: its type when the file knows it, and its bindings.
    /// `pre_hotkey`: the set was saved whole before the pads had a Hotkey button.
    pub(crate) fn insert_loaded_gamepad(
        &mut self,
        identity: &str,
        pad_type: Option<PadType>,
        bindings: Vec<(BindingTarget, PhysicalControl)>,
        pre_hotkey: bool,
    ) {
        let mut set = BindingSet::new(super::binding_target::BindingDeviceKind::Gamepad);
        set.replace(bindings);
        self.gamepads
            .retain(|pad| !same_identity(&pad.identity, identity));
        self.gamepads.push(PadEntry {
            identity: identity.to_owned(),
            pad_type,
            set,
            pre_hotkey: pre_hotkey && pad_type.is_none(),
        });
        self.structure_revision += 1;
    }

    /// Sets what the file says of `pad_type`: its face layout, its left stick, and the changes
    /// of its set over the defaults.
    pub(crate) fn load_type(
        &mut self,
        pad_type: PadType,
        layout: Option<FaceLayout>,
        left_stick_dpad: bool,
        changes: &[(BindingTarget, PhysicalControl)],
    ) {
        let entry = &mut self.types[type_index(pad_type)];
        entry.layout = layout.filter(|_| pad_type.is_standard());
        entry.left_stick_dpad = left_stick_dpad;
        self.structure_revision += 1;
        let bindings = overlay(&self.default_type_set(pad_type), changes);
        replace_if_different(&mut self.types[type_index(pad_type)].set, &bindings);
    }

    /// The pad `player` used last.
    #[must_use]
    pub fn last_gamepad(&self, player: usize) -> Option<&str> {
        self.last_gamepads[player.min(PLAYER_COUNT - 1)].as_deref()
    }

    /// Remembers the pad `player` used last.
    pub fn set_last_gamepad(&mut self, player: usize, identity: Option<&str>) {
        let slot = &mut self.last_gamepads[player.min(PLAYER_COUNT - 1)];
        let unchanged = match (slot.as_deref(), identity) {
            (Some(current), Some(next)) => same_identity(current, next),
            (None, None) => true,
            _ => false,
        };
        if unchanged {
            return;
        }
        *slot = identity.map(str::to_owned);
        self.structure_revision += 1;
    }

    // ---- Players ----

    /// Where the pad of `player` comes from.
    #[must_use]
    pub fn player_source(&self, player: usize) -> &PlayerSource {
        &self.sources[player.min(PLAYER_COUNT - 1)]
    }

    /// Sets where the pad of `player` comes from. A pad pinned to a player is unpinned from the
    /// other one, who goes back to Auto.
    pub fn set_player_source(&mut self, player: usize, source: PlayerSource) {
        let player = player.min(PLAYER_COUNT - 1);
        let source = match source {
            PlayerSource::Pad(identity) if identity.trim().is_empty() => PlayerSource::Auto,
            other => other,
        };
        if self.sources[player] == source {
            return;
        }
        if let PlayerSource::Pad(identity) = &source {
            for other in (0..PLAYER_COUNT).filter(|other| *other != player) {
                let same = matches!(&self.sources[other], PlayerSource::Pad(pinned)
                    if same_identity(pinned, identity));
                if same {
                    self.sources[other] = PlayerSource::Auto;
                }
            }
        }
        self.sources[player] = source;
        self.structure_revision += 1;
    }

    /// The player the pad `identity` is pinned to.
    #[must_use]
    pub fn pinned_player(&self, identity: &str) -> Option<usize> {
        self.sources.iter().position(
            |source| matches!(source, PlayerSource::Pad(pinned) if same_identity(pinned, identity)),
        )
    }

    /// The priority list an Auto player takes its pad from, read top to bottom: the first entry
    /// that matches a pad takes it, and the first connected pad of the highest entry takes
    /// player one, the next one player two. An entry is a pad type or a pad signature
    /// ([`pad_signature`]). A pad no entry matches, and every pad when the list is empty, only
    /// takes a player when it is used (REQ-INP-023). Empty until a device's defaults are chosen
    /// (`use_..._defaults`).
    #[must_use]
    pub fn auto_entries(&self) -> &[PriorityEntry] {
        match &self.auto_priority {
            Some(priority) => priority,
            None => self.default_auto_entries(),
        }
    }

    /// The priority list of the device, which stands until the player chooses one: its pad
    /// types, no signature.
    #[must_use]
    pub fn default_auto_entries(&self) -> &'static [PriorityEntry] {
        if self.device == DeviceDefaults::Standard {
            &[]
        } else {
            &DEFAULT_AUTO_ENTRIES
        }
    }

    /// The pad types of the priority list, strongest first, without its signatures.
    #[must_use]
    pub fn auto_priority(&self) -> Vec<PadType> {
        self.auto_entries()
            .iter()
            .filter_map(|entry| match entry {
                PriorityEntry::Type(pad_type) => Some(*pad_type),
                PriorityEntry::Signature(_) => None,
            })
            .collect()
    }

    /// Whether the player chose the priority list, rather than the device.
    #[must_use]
    pub const fn has_chosen_auto_priority(&self) -> bool {
        self.auto_priority.is_some()
    }

    /// Sets the priority list; a type named twice counts once and a signature without a
    /// criterion goes. `None` goes back to the default of the device.
    pub fn set_auto_entries(&mut self, entries: Option<Vec<PriorityEntry>>) {
        let entries = entries.map(pad_signature::normalised);
        if self.auto_priority != entries {
            self.auto_priority = entries;
            self.structure_revision += 1;
        }
    }

    /// Sets the priority list to pad types alone (its signatures go); a type named twice counts
    /// once. `None` goes back to the default of the device.
    pub fn set_auto_priority(&mut self, priority: Option<&[PadType]>) {
        self.set_auto_entries(
            priority.map(|priority| priority.iter().copied().map(PriorityEntry::Type).collect()),
        );
    }

    /// Whether the keyboard plays player one beside that player's pad. When it does not, the
    /// keyboard's NES buttons are player one's only while no pad plays that player; its camera
    /// keys and shortcuts always work.
    #[must_use]
    pub const fn keyboard_plays_player_one(&self) -> bool {
        self.keyboard_plays_player_one
    }

    /// Makes the keyboard play player one beside that player's pad, or not.
    pub fn set_keyboard_plays_player_one(&mut self, enabled: bool) {
        if self.keyboard_plays_player_one != enabled {
            self.keyboard_plays_player_one = enabled;
            self.structure_revision += 1;
        }
    }

    /// What the player wants of the adapter for players three and four.
    #[must_use]
    pub const fn four_players(&self) -> FourPlayers {
        self.four_players
    }

    /// Sets what the player wants of the adapter for players three and four.
    pub fn set_four_players(&mut self, wish: FourPlayers) {
        if self.four_players != wish {
            self.four_players = wish;
            self.structure_revision += 1;
        }
    }

    /// Lot MIC: how the Famicom's microphone is heard besides its action.
    #[must_use]
    pub const fn microphone(&self) -> &super::microphone::MicrophoneConfig {
        &self.microphone
    }

    /// Lot MIC: sets how the Famicom's microphone is heard, within its ranges.
    pub fn set_microphone(&mut self, config: super::microphone::MicrophoneConfig) {
        let config = config.clamped();
        if self.microphone != config {
            self.microphone = config;
            self.structure_revision += 1;
        }
    }

    /// Whether the games made for the Konami Hyper Shot get one.
    #[must_use]
    pub const fn konami_hyper_shot(&self) -> bool {
        self.konami_hyper_shot
    }

    /// Plugs the Konami Hyper Shot in the games made for it, or not.
    pub fn set_konami_hyper_shot(&mut self, plugged: bool) {
        if self.konami_hyper_shot != plugged {
            self.konami_hyper_shot = plugged;
            self.structure_revision += 1;
        }
    }

    /// What turns the Arkanoid paddle's knob.
    #[must_use]
    pub const fn paddle(&self) -> &super::paddle::PaddleConfig {
        &self.paddle
    }

    /// Sets what turns the Arkanoid paddle's knob, its speed within its range.
    pub fn set_paddle(&mut self, config: super::paddle::PaddleConfig) {
        let config = config.clamped();
        if self.paddle != config {
            self.paddle = config;
            self.structure_revision += 1;
        }
    }

    /// Whether the games made for the Oeka Kids tablet get it.
    #[must_use]
    pub const fn tablet(&self) -> bool {
        self.tablet
    }

    /// Plugs the Oeka Kids tablet in the games made for it, or not.
    pub fn set_tablet(&mut self, plugged: bool) {
        if self.tablet != plugged {
            self.tablet = plugged;
            self.structure_revision += 1;
        }
    }

    /// The pachinko controller of the games made for it.
    #[must_use]
    pub const fn pachinko(&self) -> super::pachinko::PachinkoConfig {
        self.pachinko
    }

    /// Sets the pachinko controller of the games made for it.
    pub fn set_pachinko(&mut self, config: super::pachinko::PachinkoConfig) {
        if self.pachinko != config {
            self.pachinko = config;
            self.structure_revision += 1;
        }
    }

    /// Whether the game pauses when the pad of a player is unplugged.
    #[must_use]
    pub const fn pause_on_unplug(&self) -> bool {
        self.pause_on_unplug
    }

    /// Makes the game pause when the pad of a player is unplugged, or not.
    pub fn set_pause_on_unplug(&mut self, enabled: bool) {
        if self.pause_on_unplug != enabled {
            self.pause_on_unplug = enabled;
            self.structure_revision += 1;
        }
    }

    /// Whether a connected pad ranked higher in the priority list than an Auto player's pad
    /// takes that player's place; the pad it replaces goes to the next free Auto player.
    #[must_use]
    pub const fn priority_takes_over(&self) -> bool {
        self.priority_takes_over
    }

    /// Lets a higher ranked pad take an Auto player's place, or not.
    pub fn set_priority_takes_over(&mut self, enabled: bool) {
        if self.priority_takes_over != enabled {
            self.priority_takes_over = enabled;
            self.structure_revision += 1;
        }
    }

    // ---- Pad lights ----

    /// Whether the pads with a light are lit in their player's colour; when not, the program
    /// leaves their lights alone.
    #[must_use]
    pub const fn pad_lights(&self) -> bool {
        self.pad_lights
    }

    /// Lights the pads in their player's colour, or leaves them alone.
    pub fn set_pad_lights(&mut self, enabled: bool) {
        if self.pad_lights != enabled {
            self.pad_lights = enabled;
            self.structure_revision += 1;
        }
    }

    /// The colour of `player`'s pad (zero based); a player beyond the last has the colour of a
    /// pad that plays nobody.
    #[must_use]
    pub fn player_light(&self, player: usize) -> [u8; 3] {
        self.player_lights
            .get(player)
            .copied()
            .unwrap_or(self.free_light)
    }

    /// Sets the colour of `player`'s pad.
    pub fn set_player_light(&mut self, player: usize, color: [u8; 3]) {
        if let Some(light) = self.player_lights.get_mut(player) {
            if *light != color {
                *light = color;
                self.structure_revision += 1;
            }
        }
    }

    /// The colour of a pad that plays nobody.
    #[must_use]
    pub const fn free_light(&self) -> [u8; 3] {
        self.free_light
    }

    /// Sets the colour of a pad that plays nobody.
    pub fn set_free_light(&mut self, color: [u8; 3]) {
        if self.free_light != color {
            self.free_light = color;
            self.structure_revision += 1;
        }
    }

    // ---- Hotkey ----

    /// The button of the pad that makes the "Hotkey + control" shortcuts.
    #[must_use]
    pub const fn hotkey_button(&self) -> HotkeyButton {
        self.hotkey_button
    }

    /// Chooses the Hotkey button of the pads.
    pub fn set_hotkey_button(&mut self, button: HotkeyButton) {
        if self.hotkey_button != button {
            self.hotkey_button = button;
            self.structure_revision += 1;
        }
    }

    /// The controls (alone) the Zappers of the game in play take on the pad `identity`, which
    /// plays `player` (if it plays one): the triggers of their actions that are on this pad,
    /// and the axes its stick aims with. `plugged` says which ports hold a Zapper. A shortcut
    /// of the pad on one of them is moved to Hotkey + control meanwhile
    /// ([`super::hotkey::PadLayer`]).
    #[must_use]
    pub fn zapper_pad_controls(
        &self,
        identity: &str,
        player: Option<usize>,
        plugged: [bool; 2],
    ) -> Vec<PhysicalControl> {
        let mut controls: Vec<PhysicalControl> = Vec::new();
        let mut add = |control: PhysicalControl| {
            if !controls.contains(&control) {
                controls.push(control);
            }
        };
        for port in (0..2).filter(|port| plugged[*port]) {
            let zapper = self.zapper_of_port(port, plugged);
            let aims = zapper.aims_with_pad(identity, player);
            let actions = zapper.actions();
            for action in [ZapperAction::Trigger, ZapperAction::Offscreen] {
                for trigger in actions.of(action) {
                    let on_pad = match &trigger.device {
                        TriggerDevice::AimDevice => aims,
                        TriggerDevice::PlayerPad(owner) => player == Some(*owner),
                        TriggerDevice::Pad(owner) => owner.eq_ignore_ascii_case(identity),
                        TriggerDevice::Keyboard
                        | TriggerDevice::Raw(_)
                        | TriggerDevice::SystemMouse => false,
                    };
                    if let (true, TriggerControl::Physical(control)) = (on_pad, trigger.control) {
                        if control.is_gamepad() {
                            add(control.plain());
                        }
                    }
                }
            }
            if aims {
                for axis in zapper.axes {
                    if axis.index < standard_gamepad::AXIS_COUNT {
                        add(PhysicalControl::axis_negative(axis.index));
                        add(PhysicalControl::axis_positive(axis.index));
                    } else if axis.index < STANDARD_AXES {
                        add(PhysicalControl::trigger(
                            axis.index - standard_gamepad::AXIS_COUNT,
                        ));
                    }
                }
            }
        }
        controls
    }

    // ---- Zappers ----

    /// What the Zapper `slot` is set to.
    #[must_use]
    pub const fn zapper(&self, slot: ZapperSlot) -> &ZapperConfig {
        &self.zappers[slot.index()]
    }

    /// The Zapper the gun of `port` is, given which ports hold one, and what it is set to.
    #[must_use]
    pub const fn zapper_of_port(&self, port: usize, plugged: [bool; 2]) -> &ZapperConfig {
        self.zapper(ZapperSlot::of_port(port, plugged))
    }

    /// Sets the Zapper `slot` (its values brought within their bounds).
    pub fn set_zapper(&mut self, slot: ZapperSlot, mut config: ZapperConfig) {
        config.clamp();
        if self.zappers[slot.index()] != config {
            self.zappers[slot.index()] = config;
            self.structure_revision += 1;
        }
    }

    /// Changes the Zapper `slot`.
    pub fn edit_zapper<R>(
        &mut self,
        slot: ZapperSlot,
        edit: impl FnOnce(&mut ZapperConfig) -> R,
    ) -> R {
        let mut config = self.zappers[slot.index()].clone();
        let result = edit(&mut config);
        self.set_zapper(slot, config);
        result
    }

    /// Whether the Zappers come from the file, rather than being a first launch's.
    #[must_use]
    pub const fn zappers_saved(&self) -> bool {
        self.zappers_saved
    }

    /// The Zapper `slot` as the file holds it (the persistence layer).
    pub fn load_zapper(&mut self, slot: ZapperSlot, config: ZapperConfig) {
        self.set_zapper(slot, config);
        self.zappers_saved = true;
    }

    /// The calibration of the gun `device` (its `RawInput` path), if it has one.
    #[must_use]
    pub fn gun_calibration(&self, device: &str) -> Option<&GunCalibration> {
        self.gun_calibrations
            .iter()
            .find(|(id, _)| id == device)
            .map(|(_, calibration)| calibration)
    }

    /// The guns that have a calibration, with it.
    pub fn gun_calibrations(&self) -> impl Iterator<Item = (&str, &GunCalibration)> {
        self.gun_calibrations
            .iter()
            .map(|(id, calibration)| (id.as_str(), calibration))
    }

    /// The Wii Remotes' Bluetooth passthrough: its settings and its pairings.
    #[must_use]
    pub const fn passthrough(&self) -> &super::wiimote_passthrough::PassthroughConfig {
        &self.passthrough
    }

    /// Sets the passthrough.
    pub fn set_passthrough(&mut self, passthrough: super::wiimote_passthrough::PassthroughConfig) {
        if self.passthrough != passthrough {
            self.passthrough = passthrough;
            self.structure_revision += 1;
        }
    }

    /// Gives the gun `device` its calibration, or takes it away.
    pub fn set_gun_calibration(&mut self, device: &str, calibration: Option<GunCalibration>) {
        if self.gun_calibration(device) == calibration.as_ref() {
            return;
        }
        self.gun_calibrations.retain(|(id, _)| id != device);
        if let Some(calibration) = calibration {
            self.gun_calibrations.push((device.to_owned(), calibration));
        }
        self.structure_revision += 1;
    }

    /// Whether the left stick of the pad `identity`, which plays `player` (if it plays one),
    /// aims a Zapper of the running game: `plugged` says which ports hold one. Its left stick
    /// then leaves the d-pad alone.
    #[must_use]
    pub fn left_stick_aims_zapper(
        &self,
        identity: &str,
        player: Option<usize>,
        plugged: [bool; 2],
    ) -> bool {
        (0..2).filter(|port| plugged[*port]).any(|port| {
            let zapper = self.zapper_of_port(port, plugged);
            zapper.aims_with_left_stick() && zapper.aims_with_pad(identity, player)
        })
    }

    // ---- Resets ----

    /// Puts `player`'s keyboard back to its defaults.
    pub fn reset_keyboard(&mut self, player: usize) {
        let defaults = default_bindings::create_keyboard(player);
        self.keyboard_mut(player)
            .replace(defaults.bindings().iter().cloned());
    }

    /// Puts the pad `identity` back to what its type plays with (the defaults of a `standard`
    /// pad for a new one): its exceptions go.
    pub fn reset_gamepad(&mut self, identity: &str, standard: bool) {
        self.gamepad_mut(identity, standard);
        let Some(pad_type) = self.pad_type_of(identity) else {
            return;
        };
        let bindings = self.type_set(pad_type).bindings().to_vec();
        self.gamepad_of_type_mut(identity, pad_type)
            .replace(bindings);
    }

    /// Puts everything back to a first launch: default keyboards, pad types at the defaults of
    /// the device, no pad remembered, both players on Auto, the Zappers on the pointer.
    pub fn reset_all(&mut self) {
        for player in 0..PLAYER_COUNT {
            self.reset_keyboard(player);
            self.last_gamepads[player] = None;
            self.sources[player] = PlayerSource::Auto;
        }
        // The revisions of the sets that go must not make the total fall back on a value the
        // persistence layer has already seen.
        self.structure_revision += self
            .gamepads
            .iter()
            .map(|pad| pad.set.revision())
            .sum::<u64>();
        self.gamepads.clear();
        for pad_type in PAD_TYPES {
            let entry = &mut self.types[type_index(pad_type)];
            entry.layout = None;
            entry.left_stick_dpad = true;
            let defaults = self.default_type_set(pad_type);
            replace_if_different(
                &mut self.types[type_index(pad_type)].set,
                defaults.bindings(),
            );
        }
        self.auto_priority = None;
        self.keyboard_plays_player_one = true;
        self.pause_on_unplug = true;
        self.four_players = FourPlayers::Auto;
        self.microphone = super::microphone::MicrophoneConfig::default();
        self.konami_hyper_shot = true;
        self.pachinko = super::pachinko::PachinkoConfig::default();
        self.tablet = true;
        self.paddle = super::paddle::PaddleConfig::default();
        self.priority_takes_over = true;
        self.pad_lights = true;
        self.player_lights = DEFAULT_PLAYER_LIGHTS;
        self.free_light = DEFAULT_FREE_LIGHT;
        self.hotkey_button = HotkeyButton::default();
        let zapper = self.default_zapper();
        self.zappers = std::array::from_fn(|index| {
            if ZapperSlot::ALL[index].is_zapper() {
                zapper.clone()
            } else {
                ZapperConfig::default()
            }
        });
        self.zappers_saved = false;
        self.gun_calibrations.clear();
        self.structure_revision += 1;
    }
}

/// Whether `config` is what some device starts a Zapper with.
fn is_default_zapper(config: &ZapperConfig) -> bool {
    // And the pointer without its sight, Android's default for a day before the touch screen
    // had its own mode.
    let without_sight = |mut default: ZapperConfig| {
        default.sight = false;
        default
    };
    *config == ZapperConfig::default()
        || *config == ZapperConfig::stick_sight()
        || *config == ZapperConfig::finger()
        || *config == without_sight(ZapperConfig::default())
        || *config == without_sight(ZapperConfig::finger())
}
