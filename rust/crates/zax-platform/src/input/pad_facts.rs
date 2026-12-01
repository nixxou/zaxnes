//! What the system says of a pad (lot CONTROLLER, pad signatures): its SDL name, USB ids, GUID
//! and path, and, when XInput serves it, its XInput slot, sub-type and real ids.
//!
//! A fact the system did not give is unknown (`None`, an empty GUID), never a fake zero: a
//! signature's criterion on an unknown fact does not match.
//!
//! # How an SDL device is tied to its XInput slot
//!
//! Two ways, and nothing else ([`link_xinput`]):
//!
//! 1. **SDL's own XInput backend** (SDL 2.26, `SDL_xinputjoystick.c`): such a device has `'x'`
//!    as byte 14 of its GUID and the XInput sub-type as byte 15, the path `XInput#<slot>`, and
//!    `SDL_JoystickGetDevicePlayerIndex` returns its XInput user index. The slot is exact.
//! 2. **By the USB ids** for a device SDL reads another way (its RAWINPUT or HIDAPI drivers,
//!    whose player index says nothing of XInput): when as many SDL pads as XInput slots report
//!    the same real vendor and product, and those slots all have the same sub-type, the pads
//!    are those slots'. With one pad the slot number is known; with several identical pads the
//!    sub-type and the ids are known and the slot number is not.
//!
//! A pad neither way reaches is not known to be an XInput device: its XInput facts stay unknown.

// XInput, RAWINPUT and HIDAPI are names of the system here, not code.
#![allow(clippy::doc_markdown)]

use super::pad_type::PadType;
use super::xinput_ids::{UsbIds, XInputSlot, VIRTUAL_XBOX_360};

/// What XInput says of a pad it serves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct XInputFacts {
    /// The slot, 0 to 3; `None` when several identical pads share the facts and which slot is
    /// which pad's cannot be told.
    pub slot: Option<u32>,
    /// `XINPUT_DEVSUBTYPE_*` ([`super::xinput_ids::sub_type_name`]).
    pub sub_type: u8,
    /// The real ids, `None` when the hidden call gave nothing.
    pub ids: Option<UsbIds>,
    /// Whether the slot is probably an emulation layer's virtual pad (the Xbox 360 ids while
    /// another physical pad is plugged in); `None` when the ids are unknown.
    pub probably_virtual: Option<bool>,
}

/// What the system says of one pad.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PadFacts {
    /// The name SDL gives.
    pub name: String,
    /// The USB vendor SDL reports.
    pub vendor: Option<u16>,
    /// The USB product SDL reports.
    pub product: Option<u16>,
    /// The product version SDL reports.
    pub revision: Option<u16>,
    /// SDL's GUID, 32 hexadecimal digits in lower case; empty when unknown.
    pub guid: String,
    /// The path of the device.
    pub path: Option<String>,
    /// Whether SDL has a mapping for it (a game controller rather than a raw joystick).
    pub mapped: bool,
    /// Its pad type.
    pub pad_type: PadType,
    /// SDL's player index of the device.
    pub player_index: Option<u32>,
    /// What XInput says of it; `None` when it is not known to be an XInput device.
    pub xinput: Option<XInputFacts>,
}

impl PadFacts {
    /// The facts of a pad of which only the name, the mapping and the type are known.
    #[must_use]
    pub fn basic(name: &str, mapped: bool, pad_type: PadType) -> Self {
        Self {
            name: name.to_owned(),
            vendor: None,
            product: None,
            revision: None,
            guid: String::new(),
            path: None,
            mapped,
            pad_type,
            player_index: None,
            xinput: None,
        }
    }

    /// The facts SDL gives, the ids as it reports them: a vendor and a product both zero are
    /// unknown ids.
    #[must_use]
    pub fn from_sdl(name: &str, guid: &str, mapped: bool, ids: (u16, u16, u16)) -> Self {
        let known = ids.0 != 0 || ids.1 != 0;
        Self {
            vendor: known.then_some(ids.0),
            product: known.then_some(ids.1),
            revision: known.then_some(ids.2),
            guid: guid.to_lowercase(),
            ..Self::basic(name, mapped, super::pad_type::classify(name, guid, mapped))
        }
    }

    /// Byte `index` of the GUID.
    fn guid_byte(&self, index: usize) -> Option<u8> {
        if self.guid.len() != 32 || !self.guid.is_ascii() {
            return None;
        }
        u8::from_str_radix(self.guid.get(index * 2..index * 2 + 2)?, 16).ok()
    }

    /// Whether SDL reads the pad through its own XInput backend.
    #[must_use]
    pub fn sdl_xinput_backend(&self) -> bool {
        self.guid_byte(14) == Some(b'x')
            || self.guid.starts_with("78696e707574")
            || self.backend_slot_from_path().is_some()
    }

    fn backend_slot_from_path(&self) -> Option<u32> {
        let slot: u32 = self
            .path
            .as_deref()?
            .strip_prefix("XInput#")?
            .parse()
            .ok()?;
        (slot < 4).then_some(slot)
    }

    /// The XInput slot of a pad of SDL's XInput backend: the one its path names, else its
    /// player index.
    fn backend_slot(&self) -> Option<u32> {
        if !self.sdl_xinput_backend() {
            return None;
        }
        self.backend_slot_from_path()
            .or(self.player_index.filter(|slot| *slot < 4))
    }

    /// Whether the pad is plainly a physical pad that is not an Xbox 360 one: what makes a slot
    /// with the Xbox 360 ids probably virtual.
    fn other_physical_pad(&self) -> bool {
        !self.sdl_xinput_backend()
            && matches!((self.vendor, self.product), (Some(vendor), Some(product))
                if (vendor, product) != VIRTUAL_XBOX_360)
    }
}

/// Ties each pad of `pads` (every connected one) to its XInput slot of `slots` where that can
/// be told (see the module's documentation), and types a pad XInput serves [`PadType::Xbox`]:
/// "Xbox / XInput" is any pad seen through XInput. Only a mapped pad is ever tied, so a pad
/// with XInput facts is always of that type (the priority list's "never reached" rule relies on
/// it).
pub fn link_xinput(pads: &mut [PadFacts], slots: &[XInputSlot]) {
    let other_physical = pads.iter().any(PadFacts::other_physical_pad);
    let facts_of = |slot: &XInputSlot, number: Option<u32>| XInputFacts {
        slot: number,
        sub_type: slot.sub_type,
        ids: slot.ids,
        probably_virtual: slot.ids.map(|_| slot.probably_virtual(other_physical)),
    };
    let mut free: Vec<&XInputSlot> = slots.iter().collect();
    // SDL's XInput backend: the slot is exact.
    for pad in pads.iter_mut() {
        // SDL maps every pad of its XInput backend; one it would not map is left alone, so that
        // a pad with XInput facts is always a mapped one.
        let Some(number) = pad.backend_slot().filter(|_| pad.mapped) else {
            continue;
        };
        if let Some(at) = free.iter().position(|slot| slot.slot == number) {
            pad.xinput = Some(facts_of(free.remove(at), Some(number)));
        } else if let Some(sub_type) = pad
            .guid_byte(15)
            .filter(|_| pad.guid_byte(14) == Some(b'x'))
        {
            // The slot answered SDL and not us (unplugged in between): what the GUID holds.
            pad.xinput = Some(XInputFacts {
                slot: Some(number),
                sub_type,
                ids: None,
                probably_virtual: None,
            });
        }
    }
    // The others, by their USB ids.
    let mut pairs: Vec<(u16, u16)> = free
        .iter()
        .filter_map(|slot| slot.ids.map(|ids| (ids.vendor, ids.product)))
        .collect();
    pairs.sort_unstable();
    pairs.dedup();
    for (vendor, product) in pairs {
        let same: Vec<&XInputSlot> = free
            .iter()
            .copied()
            .filter(|slot| {
                slot.ids
                    .is_some_and(|ids| (ids.vendor, ids.product) == (vendor, product))
            })
            .collect();
        let candidates: Vec<usize> = pads
            .iter()
            .enumerate()
            .filter(|(_, pad)| {
                pad.xinput.is_none()
                    && pad.mapped
                    && !pad.sdl_xinput_backend()
                    && (pad.vendor, pad.product) == (Some(vendor), Some(product))
            })
            .map(|(index, _)| index)
            .collect();
        let Some(first) = same.first() else {
            continue;
        };
        if candidates.len() != same.len() || same.iter().any(|slot| slot.sub_type != first.sub_type)
        {
            continue;
        }
        let alone = same.len() == 1;
        for index in candidates {
            if let Some(pad) = pads.get_mut(index) {
                let mut facts = facts_of(first, alone.then_some(first.slot));
                if !alone && same.iter().any(|slot| slot.ids != first.ids) {
                    // Identical pads of different revisions: which is which is not known.
                    facts.ids = None;
                    facts.probably_virtual = None;
                }
                pad.xinput = Some(facts);
            }
        }
    }
    for pad in pads.iter_mut() {
        if pad.mapped && pad.xinput.is_some() {
            pad.pad_type = PadType::Xbox;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slot(number: u32, sub_type: u8, ids: Option<(u16, u16)>) -> XInputSlot {
        XInputSlot {
            slot: number,
            sub_type,
            flags: 0,
            ids: ids.map(|(vendor, product)| UsbIds {
                vendor,
                product,
                revision: 0x0114,
            }),
        }
    }

    /// A pad of SDL's XInput backend in `slot`, as SDL 2.26 describes it.
    fn backend_pad(number: u32, sub_type: u8) -> PadFacts {
        let guid = format!("0300000000000000000000000000{:02x}{sub_type:02x}", b'x');
        PadFacts {
            path: Some(format!("XInput#{number}")),
            player_index: Some(number),
            ..PadFacts::from_sdl(
                &format!("XInput Controller #{}", number + 1),
                &guid,
                true,
                (0, 0, 0),
            )
        }
    }

    fn usb_pad(name: &str, vendor: u16, product: u16) -> PadFacts {
        let guid = format!(
            "03000000{:02x}{:02x}0000{:02x}{:02x}000000007200",
            vendor & 0xff,
            vendor >> 8,
            product & 0xff,
            product >> 8
        );
        PadFacts::from_sdl(name, &guid, true, (vendor, product, 0x0100))
    }

    #[test]
    fn sdl_ids_both_zero_are_unknown() {
        let facts = PadFacts::from_sdl("Pad", "", true, (0, 0, 0));
        assert_eq!(
            (facts.vendor, facts.product, facts.revision),
            (None, None, None)
        );
        let facts = PadFacts::from_sdl("Pad", "", true, (0x054c, 0x09cc, 0));
        assert_eq!(facts.revision, Some(0));
    }

    #[test]
    fn a_pad_of_the_xinput_backend_has_the_slot_its_path_names() {
        let mut pads = vec![backend_pad(1, 1)];
        // The path wins over a player index that would disagree.
        pads[0].player_index = Some(3);
        link_xinput(
            &mut pads,
            &[
                slot(0, 1, Some((0x045e, 0x02ea))),
                slot(1, 3, Some((0x0f0d, 0x0063))),
            ],
        );
        let xinput = pads[0].xinput.expect("linked");
        assert_eq!(xinput.slot, Some(1));
        assert_eq!(xinput.sub_type, 3);
        assert_eq!(xinput.ids.map(|ids| ids.vendor), Some(0x0f0d));
        assert_eq!(xinput.probably_virtual, Some(false));
        assert_eq!(pads[0].pad_type, PadType::Xbox);
    }

    #[test]
    fn without_a_path_the_player_index_is_the_slot() {
        let mut pads = vec![backend_pad(2, 1)];
        pads[0].path = None;
        link_xinput(&mut pads, &[slot(2, 1, None)]);
        let xinput = pads[0].xinput.expect("linked");
        assert_eq!(xinput.slot, Some(2));
        assert_eq!(xinput.ids, None);
        assert_eq!(xinput.probably_virtual, None);
    }

    #[test]
    fn a_backend_pad_whose_slot_is_gone_keeps_the_sub_type_of_its_guid() {
        let mut pads = vec![backend_pad(0, 3)];
        link_xinput(&mut pads, &[]);
        let xinput = pads[0].xinput.expect("from the GUID");
        assert_eq!(
            (xinput.slot, xinput.sub_type, xinput.ids),
            (Some(0), 3, None)
        );
    }

    #[test]
    fn the_virtual_pad_beside_a_physical_ds4_is_probably_virtual() {
        let mut pads = vec![
            usb_pad("PS4 Controller", 0x054c, 0x09cc),
            usb_pad("Xbox 360 Controller", 0x045e, 0x028e),
        ];
        link_xinput(&mut pads, &[slot(0, 1, Some((0x045e, 0x028e)))]);
        assert_eq!(pads[0].xinput, None, "the DS4 is not an XInput device");
        assert_eq!(pads[0].pad_type, PadType::PlayStation);
        let xinput = pads[1].xinput.expect("linked by its ids");
        assert_eq!(xinput.slot, Some(0));
        assert_eq!(xinput.probably_virtual, Some(true));
    }

    #[test]
    fn an_xbox_360_pad_alone_is_not_virtual() {
        let mut pads = vec![usb_pad("Xbox 360 Controller", 0x045e, 0x028e)];
        link_xinput(&mut pads, &[slot(0, 1, Some((0x045e, 0x028e)))]);
        assert_eq!(
            pads[0].xinput.and_then(|xinput| xinput.probably_virtual),
            Some(false)
        );
    }

    #[test]
    fn a_pad_xinput_serves_is_typed_xbox_whatever_its_name() {
        let mut pads = vec![usb_pad("8BitDo Pro 2", 0x2dc8, 0x3106)];
        assert_eq!(pads[0].pad_type, PadType::Nintendo);
        link_xinput(&mut pads, &[slot(0, 1, Some((0x2dc8, 0x3106)))]);
        assert_eq!(pads[0].pad_type, PadType::Xbox);
    }

    #[test]
    fn two_identical_pads_share_the_facts_without_a_slot() {
        let mut pads = vec![
            usb_pad("Xbox One Controller", 0x045e, 0x02ea),
            usb_pad("Xbox One Controller", 0x045e, 0x02ea),
        ];
        link_xinput(
            &mut pads,
            &[
                slot(0, 1, Some((0x045e, 0x02ea))),
                slot(1, 1, Some((0x045e, 0x02ea))),
            ],
        );
        for pad in &pads {
            let xinput = pad.xinput.expect("linked");
            assert_eq!(xinput.slot, None);
            assert_eq!(xinput.sub_type, 1);
            assert_eq!(xinput.ids.map(|ids| ids.product), Some(0x02ea));
        }
    }

    #[test]
    fn what_cannot_be_told_stays_unknown() {
        // Two pads for one slot; a slot without ids; a raw joystick with a slot's ids.
        let mut pads = vec![
            usb_pad("Pad", 0x0f0d, 0x0063),
            usb_pad("Pad", 0x0f0d, 0x0063),
        ];
        link_xinput(&mut pads, &[slot(0, 3, Some((0x0f0d, 0x0063)))]);
        assert!(pads.iter().all(|pad| pad.xinput.is_none()));

        let mut pads = vec![usb_pad("Pad", 0x0f0d, 0x0063)];
        link_xinput(&mut pads, &[slot(0, 3, None)]);
        assert_eq!(pads[0].xinput, None);

        let mut pads = vec![usb_pad("Pad", 0x0f0d, 0x0063)];
        pads[0].mapped = false;
        pads[0].pad_type = PadType::Unmapped;
        link_xinput(&mut pads, &[slot(0, 3, Some((0x0f0d, 0x0063)))]);
        assert_eq!(pads[0].xinput, None);
        assert_eq!(pads[0].pad_type, PadType::Unmapped);
    }

    #[test]
    fn an_arcade_stick_shows_its_sub_type() {
        let mut pads = vec![usb_pad("HORI Fighting Stick", 0x0f0d, 0x0063)];
        link_xinput(&mut pads, &[slot(1, 0x03, Some((0x0f0d, 0x0063)))]);
        let xinput = pads[0].xinput.expect("linked");
        assert_eq!(
            super::super::xinput_ids::sub_type_name(xinput.sub_type),
            "ArcadeStick"
        );
        assert_eq!(xinput.slot, Some(1));
    }
}
