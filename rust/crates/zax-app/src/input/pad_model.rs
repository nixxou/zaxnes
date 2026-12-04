//! The small types of the controls model (lot CONTROLLER): how the face buttons of a pad type
//! are laid out, where a player's pad comes from, and the differences between two binding sets.

use zax_platform::input::{standard_gamepad, PadType, PhysicalControl};

use super::binding_set::BindingSet;
use super::binding_target::BindingTarget;
use super::pad_signature::PriorityEntry;

/// The pad types an Auto player takes its pad from on a device that plays with pads, strongest
/// first: the first connected pad of the highest type takes player one, the next one player
/// two. A pad without a mapping is not in the list: it only takes a player when it is used.
pub const DEFAULT_AUTO_PRIORITY: [PadType; 6] = [
    PadType::Handheld,
    PadType::Xbox,
    PadType::PlayStation,
    PadType::Nintendo,
    PadType::WiiRemote,
    PadType::Generic,
];

/// [`DEFAULT_AUTO_PRIORITY`] as the entries of the priority list.
pub static DEFAULT_AUTO_ENTRIES: [PriorityEntry; 6] = [
    PriorityEntry::Type(PadType::Handheld),
    PriorityEntry::Type(PadType::Xbox),
    PriorityEntry::Type(PadType::PlayStation),
    PriorityEntry::Type(PadType::Nintendo),
    PriorityEntry::Type(PadType::WiiRemote),
    PriorityEntry::Type(PadType::Generic),
];

/// How NES A and B sit on the face buttons of a pad type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FaceLayout {
    /// By position, as on the NES pad: A on the right button, B on the bottom one.
    ByPosition,
    /// By label: A on the button the pad calls A, B on the one it calls B.
    ByLabel,
}

impl FaceLayout {
    /// The persisted name of the layout.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::ByPosition => "position",
            Self::ByLabel => "label",
        }
    }

    /// Reads a persisted name.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        [Self::ByPosition, Self::ByLabel]
            .into_iter()
            .find(|layout| layout.key().eq_ignore_ascii_case(text.trim()))
    }
}

/// Whether SDL numbers the face buttons of `pad_type` by their labels the Nintendo way: its
/// button A is the right one and its button B the bottom one, where the other pads have A at
/// the bottom and B on the right. An Android handheld reports its buttons that way too.
#[must_use]
pub const fn nintendo_labels(pad_type: PadType) -> bool {
    match pad_type {
        PadType::Nintendo => true,
        PadType::Handheld => cfg!(target_os = "android"),
        _ => false,
    }
}

/// The controls of NES A and NES B on a pad of `pad_type` laid out as `layout`.
#[must_use]
pub fn face_controls(pad_type: PadType, layout: FaceLayout) -> (PhysicalControl, PhysicalControl) {
    let labelled = (
        PhysicalControl::button(standard_gamepad::SOUTH),
        PhysicalControl::button(standard_gamepad::EAST),
    );
    match layout {
        FaceLayout::ByLabel => labelled,
        FaceLayout::ByPosition if nintendo_labels(pad_type) => labelled,
        FaceLayout::ByPosition => (labelled.1, labelled.0),
    }
}

/// Where the pad of a player comes from.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum PlayerSource {
    /// The program chooses: the pad the player had, then the connected pads by type priority,
    /// then the first pad used.
    #[default]
    Auto,
    /// This precise pad, by its identity, and no other.
    Pad(String),
    /// No pad.
    Nobody,
}

/// What happened to the pads of the players since the events were last taken.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PadEvent {
    /// A pad started playing `player`.
    Assigned {
        /// The player, 0 or 1.
        player: usize,
        /// The identity of the pad.
        identity: String,
        /// The name of the pad, for a notice.
        name: String,
    },
    /// The pad that played `player` was unplugged.
    Unplugged {
        /// The player, 0 or 1.
        player: usize,
        /// The identity of the pad.
        identity: String,
    },
}

/// Whether two sets hold the same bindings, in whatever order.
#[must_use]
pub fn same_bindings(left: &BindingSet, right: &BindingSet) -> bool {
    left.bindings().len() == right.bindings().len()
        && left
            .bindings()
            .iter()
            .all(|binding| right.bindings().contains(binding))
}

/// What `set` changes over `base`: every target bound differently, and every target `base`
/// binds that `set` leaves empty, as [`PhysicalControl::NONE`].
#[must_use]
pub fn difference(set: &BindingSet, base: &BindingSet) -> Vec<(BindingTarget, PhysicalControl)> {
    let mut changes: Vec<(BindingTarget, PhysicalControl)> = set
        .bindings()
        .iter()
        .filter(|(target, control)| base.get(target) != *control)
        .cloned()
        .collect();
    changes.extend(
        base.bindings()
            .iter()
            .filter(|(target, _)| !set.get(target).is_bound())
            .map(|(target, _)| (target.clone(), PhysicalControl::NONE)),
    );
    changes
}

/// The bindings of `base` with `changes` on top: a change to [`PhysicalControl::NONE`] empties
/// its target.
#[must_use]
pub fn overlay(
    base: &BindingSet,
    changes: &[(BindingTarget, PhysicalControl)],
) -> Vec<(BindingTarget, PhysicalControl)> {
    let mut bindings: Vec<(BindingTarget, PhysicalControl)> = base.bindings().to_vec();
    for (target, control) in changes {
        let position = bindings
            .iter()
            .position(|(candidate, _)| candidate == target);
        match (position, control.is_bound()) {
            (Some(position), true) => bindings[position].1 = *control,
            (Some(position), false) => {
                bindings.remove(position);
            }
            (None, true) => bindings.push((target.clone(), *control)),
            (None, false) => {}
        }
    }
    bindings
}
