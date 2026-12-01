//! The priority list and its pad signatures as the Controls window shows them (lot
//! CONTROLLER): the rows of the mixed list with the "never reached" warning, what the system
//! says of a detected pad, and the draft of a signature being created or edited. Nothing here
//! draws.

// XInput is a name of the system here, not code.
#![allow(clippy::doc_markdown)]

use zax_platform::input::xinput_ids::sub_type_name;
use zax_platform::input::{GamepadHub, PadFacts};

use super::{pad_type_name, text, text_with};
use crate::input::pad_signature::{
    never_reached, GuidMatch, PadSignature, PriorityEntry, SignatureCriteria,
};
use crate::input::InputBindings;

/// The sub-type a draft shows before any is chosen: a gamepad.
const DEFAULT_SUB_TYPE: u8 = 0x01;

/// One row of the priority list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PriorityRow {
    /// The pad type's name, or "Signature: name".
    pub label: String,
    /// Whether the entry is a signature (it can be edited and deleted).
    pub signature: bool,
    /// The criteria of a signature in one line; empty for a pad type.
    pub detail: String,
    /// "never reached: X above catches it", when an entry above always catches what this one
    /// would.
    pub warning: Option<String>,
}

/// How a USB id reads.
#[must_use]
pub fn id_text(id: u16) -> String {
    format!("{id:04X}")
}

/// How a sub-type reads: its XInput name, its number when XInput has none.
#[must_use]
pub fn sub_type_text(sub_type: u8) -> String {
    match sub_type_name(sub_type) {
        "Unknown" => format!("0x{sub_type:02X}"),
        name => name.to_owned(),
    }
}

fn yes_no(yes: bool) -> String {
    text(if yes {
        "controls.fact.yes"
    } else {
        "controls.fact.no"
    })
}

/// The name of an entry of the list.
#[must_use]
pub fn entry_label(entry: &PriorityEntry) -> String {
    match entry {
        PriorityEntry::Type(pad_type) => pad_type_name(*pad_type),
        PriorityEntry::Signature(signature) => {
            text_with("controls.priority.signature", &[&signature.name])
        }
    }
}

/// The criteria in one line: "SDL VID 054C · name contains « dual »".
#[must_use]
pub fn criteria_summary(criteria: &SignatureCriteria) -> String {
    let mut parts: Vec<String> = Vec::new();
    let mut push = |key: &str, value: String| parts.push(format!("{} {value}", text(key)));
    if let Some(id) = criteria.sdl_vendor {
        push("controls.criterion.sdl_vendor", id_text(id));
    }
    if let Some(id) = criteria.sdl_product {
        push("controls.criterion.sdl_product", id_text(id));
    }
    if let Some(id) = criteria.sdl_revision {
        push("controls.criterion.sdl_revision", id_text(id));
    }
    if let Some(fragment) = &criteria.name_contains {
        push("controls.criterion.name", format!("\"{fragment}\""));
    }
    if let Some((mode, guid)) = &criteria.guid {
        let key = match mode {
            GuidMatch::Equals => "controls.criterion.guid_equals",
            GuidMatch::Contains => "controls.criterion.guid_contains",
        };
        push(key, guid.clone());
    }
    if let Some(id) = criteria.xinput_vendor {
        push("controls.criterion.xinput_vendor", id_text(id));
    }
    if let Some(id) = criteria.xinput_product {
        push("controls.criterion.xinput_product", id_text(id));
    }
    if let Some(sub_type) = criteria.xinput_sub_type {
        push("controls.criterion.sub_type", sub_type_text(sub_type));
    }
    if let Some(is_virtual) = criteria.probably_virtual {
        push("controls.criterion.virtual", yes_no(is_virtual));
    }
    parts.join(" \u{b7} ")
}

/// The priority list as the window shows it, top first: pad types and signatures, each with
/// the warning of an entry that is never reached.
#[must_use]
pub fn priority_rows(bindings: &InputBindings) -> Vec<PriorityRow> {
    let entries = bindings.auto_entries();
    let reached = never_reached(entries);
    entries
        .iter()
        .zip(reached)
        .map(|(entry, catchers)| PriorityRow {
            label: entry_label(entry),
            signature: entry.signature().is_some(),
            detail: entry.signature().map_or_else(String::new, |signature| {
                criteria_summary(&signature.criteria)
            }),
            warning: catchers.map(|catchers| {
                let names: Vec<String> = catchers
                    .into_iter()
                    .filter_map(|rank| entries.get(rank))
                    .map(entry_label)
                    .collect();
                text_with("controls.priority.never", &[&names.join(", ")])
            }),
        })
        .collect()
}

/// Moves the entry at `index` of the priority list one place up (`up`) or down. Nothing at the
/// ends of the list.
pub fn move_entry(bindings: &mut InputBindings, index: usize, up: bool) {
    let mut list = bindings.auto_entries().to_vec();
    let other = if up {
        index.checked_sub(1)
    } else {
        index.checked_add(1)
    };
    let Some(other) = other.filter(|other| *other < list.len() && index < list.len()) else {
        return;
    };
    list.swap(index, other);
    bindings.set_auto_entries(Some(list));
}

/// Deletes the signature at `index` of the priority list. A pad type stays.
pub fn delete_signature(bindings: &mut InputBindings, index: usize) {
    let mut list = bindings.auto_entries().to_vec();
    if list
        .get(index)
        .is_some_and(|entry| entry.signature().is_some())
    {
        list.remove(index);
        bindings.set_auto_entries(Some(list));
    }
}

/// What "Default priority" gives: the signatures first, in their order, then the pad types of
/// the device's default; the device's default itself when there is no signature.
fn default_order(bindings: &InputBindings) -> Option<Vec<PriorityEntry>> {
    let mut list: Vec<PriorityEntry> = bindings
        .auto_entries()
        .iter()
        .filter(|entry| entry.signature().is_some())
        .cloned()
        .collect();
    if list.is_empty() {
        return None;
    }
    list.extend(bindings.default_auto_entries().iter().cloned());
    Some(list)
}

/// Whether "Default priority" would change the list.
#[must_use]
pub fn can_reset_priority(bindings: &InputBindings) -> bool {
    match default_order(bindings) {
        Some(list) => bindings.auto_entries() != list.as_slice(),
        None => bindings.has_chosen_auto_priority(),
    }
}

/// "Default priority": the pad types back in the device's order, under the signatures, which
/// stay.
pub fn reset_priority(bindings: &mut InputBindings) {
    let list = default_order(bindings);
    bindings.set_auto_entries(list);
}

/// A connected pad and what the system says of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetectedPad {
    /// Its name, numbered when another connected pad has the same.
    pub label: String,
    /// The facts.
    pub facts: PadFacts,
}

/// The connected pads, each on its own (two identical pads are two rows: their XInput facts
/// may differ).
#[must_use]
pub fn detected_pads(hub: &dyn GamepadHub) -> Vec<DetectedPad> {
    let devices = hub.devices();
    devices
        .iter()
        .enumerate()
        .map(|(index, device)| {
            let name = device.display_name();
            let twins = devices
                .iter()
                .filter(|other| other.display_name() == name)
                .count();
            let rank = devices
                .iter()
                .take(index + 1)
                .filter(|other| other.display_name() == name)
                .count();
            DetectedPad {
                label: if twins > 1 {
                    format!("{name} ({rank})")
                } else {
                    name.to_owned()
                },
                facts: device.facts().into_owned(),
            }
        })
        .collect()
}

/// Everything the system says of a pad, a line per fact; what it did not say reads "unknown".
#[must_use]
pub fn fact_lines(facts: &PadFacts) -> Vec<(String, String)> {
    let unknown = || text("controls.fact.unknown");
    let id = |id: Option<u16>| id.map_or_else(unknown, id_text);
    let mut lines = vec![
        (text("controls.fact.name"), facts.name.clone()),
        (text("controls.fact.vendor"), id(facts.vendor)),
        (text("controls.fact.product"), id(facts.product)),
        (text("controls.fact.revision"), id(facts.revision)),
        (
            text("controls.fact.guid"),
            if facts.guid.is_empty() {
                unknown()
            } else {
                facts.guid.clone()
            },
        ),
        (
            text("controls.fact.path"),
            facts.path.clone().unwrap_or_else(unknown),
        ),
        (text("controls.fact.mapped"), yes_no(facts.mapped)),
        (text("controls.fact.type"), pad_type_name(facts.pad_type)),
        (
            text("controls.fact.player"),
            facts
                .player_index
                .map_or_else(unknown, |index| index.to_string()),
        ),
    ];
    match facts.xinput {
        None => lines.push((
            text("controls.fact.xinput"),
            text("controls.fact.not_xinput"),
        )),
        Some(xinput) => {
            lines.push((
                text("controls.fact.xslot"),
                xinput
                    .slot
                    .map_or_else(unknown, |slot| (slot + 1).to_string()),
            ));
            lines.push((text("controls.fact.xsub"), sub_type_text(xinput.sub_type)));
            lines.push((
                text("controls.fact.xvendor"),
                id(xinput.ids.map(|ids| ids.vendor)),
            ));
            lines.push((
                text("controls.fact.xproduct"),
                id(xinput.ids.map(|ids| ids.product)),
            ));
            lines.push((
                text("controls.fact.xrevision"),
                id(xinput.ids.map(|ids| ids.revision)),
            ));
            lines.push((
                text("controls.fact.virtual"),
                xinput.probably_virtual.map_or_else(unknown, yes_no),
            ));
        }
    }
    lines
}

/// A criterion of the draft that is a USB id: ticked or not, and its four hexadecimal digits
/// as typed.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct IdField {
    /// Whether the criterion is set.
    pub on: bool,
    /// The digits.
    pub text: String,
}

impl IdField {
    fn of(id: Option<u16>, on: bool) -> Self {
        Self {
            on: on && id.is_some(),
            text: id.map_or_else(String::new, id_text),
        }
    }

    /// The id typed, `0x` allowed before it.
    fn value(&self) -> Option<u16> {
        let typed = self.text.trim();
        let digits = typed
            .strip_prefix("0x")
            .or_else(|| typed.strip_prefix("0X"))
            .unwrap_or(typed);
        u16::from_str_radix(digits, 16).ok()
    }
}

/// Why a draft cannot be kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DraftProblem {
    /// It has no name.
    NoName,
    /// No criterion is ticked, or the ticked texts are empty.
    NoCriterion,
    /// A ticked id is not hexadecimal digits; the text key of its criterion.
    BadId(&'static str),
}

impl DraftProblem {
    /// The sentence shown.
    #[must_use]
    pub fn message(&self) -> String {
        match self {
            Self::NoName => text("controls.signature.problem.name"),
            Self::NoCriterion => text("controls.signature.problem.criterion"),
            Self::BadId(key) => text_with("controls.signature.problem.id", &[&text(key)]),
        }
    }
}

/// A signature being created from a detected pad, or edited.
// One tick per criterion: they are what the form shows, not states of one thing.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignatureDraft {
    /// The rank in the priority list of the signature edited; `None` for a new one, which goes
    /// to the top of the list.
    pub editing: Option<usize>,
    /// The pad the signature is made from, as it was when the draft began.
    pub facts: Option<PadFacts>,
    /// The name.
    pub name: String,
    /// The USB vendor SDL reports.
    pub sdl_vendor: IdField,
    /// The USB product SDL reports.
    pub sdl_product: IdField,
    /// The product version SDL reports.
    pub sdl_revision: IdField,
    /// Whether the name criterion is set.
    pub name_on: bool,
    /// The fragment of the name.
    pub name_contains: String,
    /// Whether the GUID criterion is set.
    pub guid_on: bool,
    /// The whole GUID or a fragment.
    pub guid_mode: GuidMatch,
    /// The GUID text.
    pub guid: String,
    /// The real vendor of the XInput slot.
    pub xinput_vendor: IdField,
    /// The real product of the XInput slot.
    pub xinput_product: IdField,
    /// Whether the sub-type criterion is set.
    pub sub_type_on: bool,
    /// The sub-type.
    pub sub_type: u8,
    /// Whether the "probably virtual" criterion is set.
    pub virtual_on: bool,
    /// What it asks: virtual or not.
    pub is_virtual: bool,
}

impl SignatureDraft {
    /// A new signature from a detected pad: every criterion holds what the pad shows, and the
    /// ones ticked are what tells the model apart: SDL's vendor and product when it reports
    /// them, else the real ids of the XInput slot, else its sub-type, else the name.
    #[must_use]
    pub fn from_facts(facts: &PadFacts) -> Self {
        let xinput = facts.xinput;
        let real = xinput.and_then(|xinput| xinput.ids);
        let by_sdl = facts.vendor.is_some() && facts.product.is_some();
        let by_real = !by_sdl && real.is_some();
        let by_sub_type = !by_sdl && !by_real && xinput.is_some();
        Self {
            editing: None,
            facts: Some(facts.clone()),
            name: facts.name.clone(),
            sdl_vendor: IdField::of(facts.vendor, by_sdl),
            sdl_product: IdField::of(facts.product, by_sdl),
            sdl_revision: IdField::of(facts.revision, false),
            name_on: !by_sdl && !by_real && !by_sub_type,
            name_contains: facts.name.clone(),
            guid_on: false,
            guid_mode: GuidMatch::Equals,
            guid: facts.guid.clone(),
            xinput_vendor: IdField::of(real.map(|ids| ids.vendor), by_real),
            xinput_product: IdField::of(real.map(|ids| ids.product), by_real),
            sub_type_on: by_sub_type,
            sub_type: xinput.map_or(DEFAULT_SUB_TYPE, |xinput| xinput.sub_type),
            virtual_on: false,
            is_virtual: xinput
                .and_then(|xinput| xinput.probably_virtual)
                .unwrap_or(false),
        }
    }

    /// The signature at rank `index` of the priority list, to edit.
    #[must_use]
    pub fn from_signature(index: usize, signature: &PadSignature) -> Self {
        let criteria = &signature.criteria;
        Self {
            editing: Some(index),
            facts: None,
            name: signature.name.clone(),
            sdl_vendor: IdField::of(criteria.sdl_vendor, true),
            sdl_product: IdField::of(criteria.sdl_product, true),
            sdl_revision: IdField::of(criteria.sdl_revision, true),
            name_on: criteria.name_contains.is_some(),
            name_contains: criteria.name_contains.clone().unwrap_or_default(),
            guid_on: criteria.guid.is_some(),
            guid_mode: criteria
                .guid
                .as_ref()
                .map_or(GuidMatch::Equals, |(mode, _)| *mode),
            guid: criteria
                .guid
                .as_ref()
                .map_or_else(String::new, |(_, guid)| guid.clone()),
            xinput_vendor: IdField::of(criteria.xinput_vendor, true),
            xinput_product: IdField::of(criteria.xinput_product, true),
            sub_type_on: criteria.xinput_sub_type.is_some(),
            sub_type: criteria.xinput_sub_type.unwrap_or(DEFAULT_SUB_TYPE),
            virtual_on: criteria.probably_virtual.is_some(),
            is_virtual: criteria.probably_virtual.unwrap_or(false),
        }
    }

    /// The criteria ticked.
    ///
    /// # Errors
    /// [`DraftProblem`] when a ticked id cannot be read or nothing is ticked.
    pub fn criteria(&self) -> Result<SignatureCriteria, DraftProblem> {
        let id = |field: &IdField, key: &'static str| -> Result<Option<u16>, DraftProblem> {
            if field.on {
                field.value().map(Some).ok_or(DraftProblem::BadId(key))
            } else {
                Ok(None)
            }
        };
        let criteria = SignatureCriteria {
            sdl_vendor: id(&self.sdl_vendor, "controls.criterion.sdl_vendor")?,
            sdl_product: id(&self.sdl_product, "controls.criterion.sdl_product")?,
            sdl_revision: id(&self.sdl_revision, "controls.criterion.sdl_revision")?,
            name_contains: self.name_on.then(|| self.name_contains.clone()),
            guid: self.guid_on.then(|| (self.guid_mode, self.guid.clone())),
            xinput_vendor: id(&self.xinput_vendor, "controls.criterion.xinput_vendor")?,
            xinput_product: id(&self.xinput_product, "controls.criterion.xinput_product")?,
            xinput_sub_type: self.sub_type_on.then_some(self.sub_type),
            probably_virtual: self.virtual_on.then_some(self.is_virtual),
        }
        .normalised();
        if criteria.is_empty() {
            return Err(DraftProblem::NoCriterion);
        }
        Ok(criteria)
    }

    /// The signature as it would be kept.
    ///
    /// # Errors
    /// [`DraftProblem`] when it has no name or its criteria cannot be kept.
    pub fn signature(&self) -> Result<PadSignature, DraftProblem> {
        let name = self.name.trim();
        if name.is_empty() {
            return Err(DraftProblem::NoName);
        }
        Ok(PadSignature {
            name: name.to_owned(),
            criteria: self.criteria()?,
        })
    }

    /// The connected pads the criteria ticked match now (the live preview); none while the
    /// criteria cannot be read.
    #[must_use]
    pub fn matched(&self, hub: &dyn GamepadHub) -> Vec<String> {
        let Ok(criteria) = self.criteria() else {
            return Vec::new();
        };
        detected_pads(hub)
            .into_iter()
            .filter(|pad| criteria.matches(&pad.facts))
            .map(|pad| pad.label)
            .collect()
    }

    /// Keeps the signature: a new one goes to the top of the priority list, an edited one stays
    /// at its rank.
    ///
    /// # Errors
    /// [`DraftProblem`] when the draft cannot be kept; the list is not touched then.
    pub fn save(&self, bindings: &mut InputBindings) -> Result<(), DraftProblem> {
        let entry = PriorityEntry::Signature(self.signature()?);
        let mut list = bindings.auto_entries().to_vec();
        let edited = self
            .editing
            .and_then(|index| list.get_mut(index))
            .filter(|old| old.signature().is_some());
        match edited {
            Some(old) => *old = entry,
            None => list.insert(0, entry),
        }
        bindings.set_auto_entries(Some(list));
        Ok(())
    }
}
