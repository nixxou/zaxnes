//! Pad signatures and the priority list they sit in (lot CONTROLLER).
//!
//! The priority list an Auto player takes its pad from is read top to bottom, and **the first
//! entry that matches a pad takes it**. An entry is a pad type or a signature: a name and a set
//! of criteria over what the system says of a pad
//! ([`PadFacts`](zax_platform::input::PadFacts)), all of which must match. A fact the system
//! did not give never matches a criterion, and a signature without a criterion matches no pad.
//!
//! A signature only ranks a pad: the pad still plays with the bindings of its pad type (and its
//! own exceptions). It has no binding set of its own.
//!
//! An entry under another that always catches what it would catch is never reached
//! ([`never_reached`]).

// XInput is a name of the system here, not code.
#![allow(clippy::doc_markdown)]

use zax_platform::input::pad_type::{self, PadType};
use zax_platform::input::{GamepadDevice, PadFacts};

/// How the GUID of a pad is compared.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GuidMatch {
    /// The whole GUID, ignoring case.
    Equals,
    /// A fragment of the GUID, ignoring case.
    Contains,
}

/// The criteria of a signature. Each one set must match; one left `None` is not looked at.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SignatureCriteria {
    /// The USB vendor SDL reports.
    pub sdl_vendor: Option<u16>,
    /// The USB product SDL reports.
    pub sdl_product: Option<u16>,
    /// The product version SDL reports.
    pub sdl_revision: Option<u16>,
    /// A fragment of the name SDL gives, ignoring case.
    pub name_contains: Option<String>,
    /// SDL's GUID, whole or a fragment.
    pub guid: Option<(GuidMatch, String)>,
    /// The real vendor of the pad's XInput slot.
    pub xinput_vendor: Option<u16>,
    /// The real product of the pad's XInput slot.
    pub xinput_product: Option<u16>,
    /// The sub-type of the pad's XInput slot (`XINPUT_DEVSUBTYPE_*`).
    pub xinput_sub_type: Option<u8>,
    /// Whether the pad's XInput slot is probably an emulation layer's virtual pad.
    pub probably_virtual: Option<bool>,
}

impl SignatureCriteria {
    /// The criteria without the texts that say nothing: an empty fragment is no criterion.
    #[must_use]
    pub fn normalised(mut self) -> Self {
        self.name_contains = self
            .name_contains
            .map(|text| text.trim().to_owned())
            .filter(|text| !text.is_empty());
        self.guid = self
            .guid
            .map(|(mode, text)| (mode, text.trim().to_lowercase()))
            .filter(|(_, text)| !text.is_empty());
        self
    }

    /// How many criteria are set.
    #[must_use]
    pub fn count(&self) -> usize {
        [
            self.sdl_vendor.is_some(),
            self.sdl_product.is_some(),
            self.sdl_revision.is_some(),
            self.name_contains.is_some(),
            self.guid.is_some(),
            self.xinput_vendor.is_some(),
            self.xinput_product.is_some(),
            self.xinput_sub_type.is_some(),
            self.probably_virtual.is_some(),
        ]
        .into_iter()
        .filter(|set| *set)
        .count()
    }

    /// Whether no criterion is set: such a signature matches no pad.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.count() == 0
    }

    /// Whether one of the criteria is about the pad's XInput slot: only a pad XInput serves
    /// can match then.
    #[must_use]
    pub const fn asks_xinput(&self) -> bool {
        self.xinput_vendor.is_some()
            || self.xinput_product.is_some()
            || self.xinput_sub_type.is_some()
            || self.probably_virtual.is_some()
    }

    /// Whether a pad of these `facts` matches: every criterion set, each against a known fact.
    #[must_use]
    pub fn matches(&self, facts: &PadFacts) -> bool {
        fn same<T: PartialEq + Copy>(wanted: Option<T>, fact: Option<T>) -> bool {
            wanted.is_none_or(|wanted| fact == Some(wanted))
        }
        if self.is_empty() {
            return false;
        }
        let xinput = facts.xinput;
        let real_ids = xinput.and_then(|xinput| xinput.ids);
        same(self.sdl_vendor, facts.vendor)
            && same(self.sdl_product, facts.product)
            && same(self.sdl_revision, facts.revision)
            && self.name_contains.as_ref().is_none_or(|fragment| {
                !fragment.is_empty() && facts.name.to_lowercase().contains(&fragment.to_lowercase())
            })
            && self.guid.as_ref().is_none_or(|(mode, text)| {
                let (guid, text) = (facts.guid.to_lowercase(), text.to_lowercase());
                !guid.is_empty()
                    && !text.is_empty()
                    && match mode {
                        GuidMatch::Equals => guid == text,
                        GuidMatch::Contains => guid.contains(&text),
                    }
            })
            && same(self.xinput_vendor, real_ids.map(|ids| ids.vendor))
            && same(self.xinput_product, real_ids.map(|ids| ids.product))
            && same(self.xinput_sub_type, xinput.map(|xinput| xinput.sub_type))
            && same(
                self.probably_virtual,
                xinput.and_then(|xinput| xinput.probably_virtual),
            )
    }

    /// Whether every pad these criteria match is matched by `above` too: `above` asks nothing
    /// these do not ask at least as strictly.
    #[must_use]
    pub fn implies(&self, above: &Self) -> bool {
        fn kept<T: PartialEq>(above: Option<&T>, below: Option<&T>) -> bool {
            above.is_none_or(|above| below == Some(above))
        }
        if self.is_empty() || above.is_empty() {
            return false;
        }
        let name = above.name_contains.as_ref().is_none_or(|wide| {
            self.name_contains
                .as_ref()
                .is_some_and(|narrow| narrow.to_lowercase().contains(&wide.to_lowercase()))
        });
        let guid = above.guid.as_ref().is_none_or(|(wide_mode, wide)| {
            self.guid.as_ref().is_some_and(|(narrow_mode, narrow)| {
                let (wide, narrow) = (wide.to_lowercase(), narrow.to_lowercase());
                match wide_mode {
                    GuidMatch::Contains => narrow.contains(&wide),
                    GuidMatch::Equals => *narrow_mode == GuidMatch::Equals && narrow == wide,
                }
            })
        });
        name && guid
            && kept(above.sdl_vendor.as_ref(), self.sdl_vendor.as_ref())
            && kept(above.sdl_product.as_ref(), self.sdl_product.as_ref())
            && kept(above.sdl_revision.as_ref(), self.sdl_revision.as_ref())
            && kept(above.xinput_vendor.as_ref(), self.xinput_vendor.as_ref())
            && kept(above.xinput_product.as_ref(), self.xinput_product.as_ref())
            && kept(
                above.xinput_sub_type.as_ref(),
                self.xinput_sub_type.as_ref(),
            )
            && kept(
                above.probably_virtual.as_ref(),
                self.probably_virtual.as_ref(),
            )
    }

    /// Every pad type a pad these criteria match may have.
    ///
    /// A criterion about the XInput slot leaves one: a pad XInput serves is always typed
    /// [`PadType::Xbox`] (`pad_facts::link_xinput`). Otherwise the pad may be a raw joystick
    /// (no criterion tells a mapped pad from one), a pad XInput serves, or any type its name
    /// leaves possible (`pad_type::possible_mapped_types`).
    #[must_use]
    pub fn possible_types(&self) -> Vec<PadType> {
        if self.asks_xinput() {
            return vec![PadType::Xbox];
        }
        let mut types = pad_type::possible_mapped_types(self.name_contains.as_deref());
        for extra in [PadType::Unmapped, PadType::Xbox] {
            if !types.contains(&extra) {
                types.push(extra);
            }
        }
        types
    }
}

/// A signature: what tells some pads apart from the others of their type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PadSignature {
    /// The name the player gave it.
    pub name: String,
    /// What a pad must show.
    pub criteria: SignatureCriteria,
}

/// One entry of the priority list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PriorityEntry {
    /// Every pad of a type.
    Type(PadType),
    /// The pads a signature matches.
    Signature(PadSignature),
}

impl PriorityEntry {
    /// Whether the entry matches `device`.
    #[must_use]
    pub fn matches(&self, device: &dyn GamepadDevice) -> bool {
        match self {
            Self::Type(pad_type) => device.pad_type() == *pad_type,
            Self::Signature(signature) => signature.criteria.matches(&device.facts()),
        }
    }

    /// The signature of the entry.
    #[must_use]
    pub const fn signature(&self) -> Option<&PadSignature> {
        match self {
            Self::Signature(signature) => Some(signature),
            Self::Type(_) => None,
        }
    }
}

/// The rank of the first entry of `entries` that matches `device`: the entry that takes it.
#[must_use]
pub fn rank_of(entries: &[PriorityEntry], device: &dyn GamepadDevice) -> Option<usize> {
    entries.iter().position(|entry| entry.matches(device))
}

/// The list without what says nothing: a type named twice counts once (the first), a signature
/// without a criterion goes, a signature's texts are trimmed.
#[must_use]
pub fn normalised(entries: Vec<PriorityEntry>) -> Vec<PriorityEntry> {
    let mut list: Vec<PriorityEntry> = Vec::new();
    for entry in entries {
        match entry {
            PriorityEntry::Type(pad_type) => {
                if !list.contains(&PriorityEntry::Type(pad_type)) {
                    list.push(PriorityEntry::Type(pad_type));
                }
            }
            PriorityEntry::Signature(signature) => {
                let criteria = signature.criteria.normalised();
                if !criteria.is_empty() {
                    list.push(PriorityEntry::Signature(PadSignature {
                        name: signature.name.trim().to_owned(),
                        criteria,
                    }));
                }
            }
        }
    }
    list
}

/// For each entry of `entries`, the entries above it that always catch what it would catch
/// (their ranks, top first), or `None` when the entry can be reached.
///
/// A signature is never reached when:
///
/// - a signature above asks nothing it does not ask at least as strictly
///   ([`SignatureCriteria::implies`]); or
/// - every pad type a pad it matches may have ([`SignatureCriteria::possible_types`]) is an
///   entry above: a signature with an XInput criterion under "Xbox / XInput", for one.
///
/// A pad type is never flagged: no signature catches every pad of a type, and a type is in
/// the list once. The rule only says "never reached" when that is certain; an entry it does not
/// flag may still catch nothing in practice (a signature by USB ids under the type its pads
/// have, when no such pad is ever a raw joystick).
#[must_use]
pub fn never_reached(entries: &[PriorityEntry]) -> Vec<Option<Vec<usize>>> {
    entries
        .iter()
        .enumerate()
        .map(|(rank, entry)| {
            let signature = entry.signature()?;
            let above = entries.get(..rank)?;
            if let Some(catcher) = above.iter().position(|other| {
                other
                    .signature()
                    .is_some_and(|other| signature.criteria.implies(&other.criteria))
            }) {
                return Some(vec![catcher]);
            }
            let catchers: Option<Vec<usize>> = signature
                .criteria
                .possible_types()
                .into_iter()
                .map(|pad_type| {
                    above
                        .iter()
                        .position(|other| *other == PriorityEntry::Type(pad_type))
                })
                .collect();
            catchers.map(|mut catchers| {
                catchers.sort_unstable();
                catchers
            })
        })
        .collect()
}
