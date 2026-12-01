//! The real USB identity of the pads XInput serves (owner request, 2026-12-01).
//!
//! The public XInput API (`XInputGetCapabilities`) gives a pad's type and sub-type (gamepad, wheel,
//! arcade stick…) but not its vendor and product ids. `xinput1_4.dll` (Windows 8 and later) also
//! exports an undocumented `XInputGetCapabilitiesEx`, by ordinal 108 only, which appends the
//! vendor, product and revision ids to the same structure. Both are resolved at run time from
//! the system DLL, so nothing links against XInput and an older Windows simply reports the ids as
//! unknown.
//!
//! Behind an emulation layer (DS4Windows/ViGEm, Steam Input, x360ce…) the slot shows the virtual
//! pad, usually `045E:028E` (an Xbox 360 pad): [`XInputSlot::probably_virtual`] flags it when the
//! caller knows of another physical pad.

// XInput is a name of the system here, not code.
#![allow(clippy::doc_markdown)]

/// XInput's `XINPUT_DEVSUBTYPE_*` values and their names.
pub const SUB_TYPES: [(u8, &str); 10] = [
    (0x01, "Gamepad"),
    (0x02, "Wheel"),
    (0x03, "ArcadeStick"),
    (0x04, "FlightStick"),
    (0x05, "DancePad"),
    (0x06, "Guitar"),
    (0x07, "GuitarAlternate"),
    (0x08, "DrumKit"),
    (0x0B, "GuitarBass"),
    (0x13, "ArcadePad"),
];

/// The name of an `XINPUT_DEVSUBTYPE_*` value.
#[must_use]
pub fn sub_type_name(sub_type: u8) -> &'static str {
    SUB_TYPES
        .iter()
        .find(|(value, _)| *value == sub_type)
        .map_or("Unknown", |(_, name)| name)
}

/// The `XINPUT_DEVSUBTYPE_*` value of a name of [`SUB_TYPES`], ignoring case.
#[must_use]
pub fn sub_type_from_name(name: &str) -> Option<u8> {
    SUB_TYPES
        .iter()
        .find(|(_, known)| known.eq_ignore_ascii_case(name.trim()))
        .map(|(value, _)| *value)
}

/// The vendor and product of the virtual Xbox 360 pad emulation layers present.
pub const VIRTUAL_XBOX_360: (u16, u16) = (0x045E, 0x028E);

/// USB ids read through the hidden call.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UsbIds {
    pub vendor: u16,
    pub product: u16,
    pub revision: u16,
}

/// One occupied XInput slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct XInputSlot {
    /// 0 to 3.
    pub slot: u32,
    /// `XINPUT_DEVSUBTYPE_*` ([`sub_type_name`]).
    pub sub_type: u8,
    /// `XINPUT_CAPS_*` flags.
    pub flags: u16,
    /// The ids, `None` when the hidden call is missing or failed (never a fake zero).
    pub ids: Option<UsbIds>,
}

impl XInputSlot {
    /// Whether this slot is probably an emulation layer's virtual pad: it reports the Xbox 360
    /// ids while `other_physical_pad` says another, non-Xbox-360 pad is plugged.
    #[must_use]
    pub fn probably_virtual(&self, other_physical_pad: bool) -> bool {
        other_physical_pad
            && self
                .ids
                .is_some_and(|ids| (ids.vendor, ids.product) == VIRTUAL_XBOX_360)
    }
}

/// Whether the hidden call could be resolved on this system.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExSupport {
    /// `xinput1_4.dll` and its ordinal 108 were found.
    Available,
    /// `xinput1_4.dll` is missing (Windows 7 and older) or has no ordinal 108.
    Missing,
}

/// The occupied XInput slots, and whether the ids could be asked at all. Empty on other systems.
#[must_use]
pub fn slots() -> (Vec<XInputSlot>, ExSupport) {
    imp::slots()
}

#[cfg(windows)]
mod imp {
    use super::{ExSupport, UsbIds, XInputSlot};
    use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};

    /// `XINPUT_CAPABILITIES`, layout-identical.
    #[repr(C)]
    #[derive(Default, Clone, Copy)]
    struct Caps {
        kind: u8,
        sub_type: u8,
        flags: u16,
        buttons: u16,
        left_trigger: u8,
        right_trigger: u8,
        thumb_lx: i16,
        thumb_ly: i16,
        thumb_rx: i16,
        thumb_ry: i16,
        left_motor: u16,
        right_motor: u16,
    }

    /// What `XInputGetCapabilitiesEx` fills: the capabilities and the ids.
    #[repr(C)]
    #[derive(Default, Clone, Copy)]
    struct CapsEx {
        caps: Caps,
        vendor: u16,
        product: u16,
        revision: u16,
        unknown: u32,
    }

    type GetCaps = unsafe extern "system" fn(u32, u32, *mut Caps) -> u32;
    type GetCapsEx = unsafe extern "system" fn(u32, u32, u32, *mut CapsEx) -> u32;

    /// `XINPUT_FLAG_GAMEPAD`.
    const FLAG_GAMEPAD: u32 = 1;
    const ERROR_SUCCESS: u32 = 0;
    const EX_ORDINAL: usize = 108;

    pub(super) fn slots() -> (Vec<XInputSlot>, ExSupport) {
        let name: Vec<u16> = "xinput1_4.dll\0".encode_utf16().collect();
        // SAFETY: a NUL-terminated wide string; the module stays loaded for the process.
        let module = unsafe { LoadLibraryW(name.as_ptr()) };
        if module.is_null() {
            return (Vec::new(), ExSupport::Missing);
        }
        // SAFETY: a valid module and a NUL-terminated ANSI name.
        let Some(get_caps) =
            (unsafe { GetProcAddress(module, c"XInputGetCapabilities".as_ptr().cast()) })
        else {
            return (Vec::new(), ExSupport::Missing);
        };
        // SAFETY: the export has this documented signature.
        let get_caps: GetCaps = unsafe { std::mem::transmute(get_caps) };
        // An ordinal is passed as the low word of the name pointer (MAKEINTRESOURCE).
        // SAFETY: a valid module; GetProcAddress accepts an ordinal in place of a name.
        let get_caps_ex = unsafe { GetProcAddress(module, EX_ORDINAL as *const u8) }
            // SAFETY: ordinal 108 of xinput1_4.dll is XInputGetCapabilitiesEx with this signature.
            .map(|address| unsafe { std::mem::transmute::<_, GetCapsEx>(address) });
        let support = if get_caps_ex.is_some() {
            ExSupport::Available
        } else {
            ExSupport::Missing
        };
        let mut found = Vec::new();
        for slot in 0..4 {
            let mut caps = Caps::default();
            // SAFETY: a valid out pointer to a layout-identical structure.
            if unsafe { get_caps(slot, FLAG_GAMEPAD, &raw mut caps) } != ERROR_SUCCESS {
                continue;
            }
            let ids = get_caps_ex.and_then(|ex| {
                let mut extended = CapsEx::default();
                // SAFETY: a valid out pointer; the first argument is 1 as the call expects.
                (unsafe { ex(1, slot, 0, &raw mut extended) } == ERROR_SUCCESS).then_some(UsbIds {
                    vendor: extended.vendor,
                    product: extended.product,
                    revision: extended.revision,
                })
            });
            found.push(XInputSlot {
                slot,
                sub_type: caps.sub_type,
                flags: caps.flags,
                ids,
            });
        }
        (found, support)
    }
}

#[cfg(not(windows))]
mod imp {
    use super::{ExSupport, XInputSlot};

    pub(super) fn slots() -> (Vec<XInputSlot>, ExSupport) {
        (Vec::new(), ExSupport::Missing)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_slot_is_virtual_only_with_the_xbox_360_ids_and_another_pad() {
        let slot = |vendor, product| XInputSlot {
            slot: 0,
            sub_type: 1,
            flags: 0,
            ids: Some(UsbIds {
                vendor,
                product,
                revision: 0,
            }),
        };
        assert!(slot(0x045E, 0x028E).probably_virtual(true));
        assert!(!slot(0x045E, 0x028E).probably_virtual(false));
        assert!(!slot(0x045E, 0x02FF).probably_virtual(true));
        let unknown = XInputSlot {
            ids: None,
            ..slot(0, 0)
        };
        assert!(!unknown.probably_virtual(true));
        assert_eq!("ArcadeStick", sub_type_name(3));
        assert_eq!("Unknown", sub_type_name(0x7f));
        assert_eq!(Some(0x13), sub_type_from_name("arcadepad"));
        assert_eq!(None, sub_type_from_name("Unknown"));
    }
}
