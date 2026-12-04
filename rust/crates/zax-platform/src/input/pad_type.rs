//! The type of a gamepad (lot CONTROLLER): what the bindings are configured for. A pad plays
//! with the bindings of its type; a precise pad may hold exceptions on top.

/// The type of a gamepad.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum PadType {
    /// An Xbox pad, or any pad seen through `XInput`.
    Xbox,
    /// A `PlayStation` pad (`DualShock`, `DualSense`).
    PlayStation,
    /// A Nintendo pad (Switch Pro, Joy-Con) or an 8BitDo pad.
    Nintendo,
    /// A Wii Remote the program reads itself (lot WIIMOTE), alone or with its extension.
    WiiRemote,
    /// Any other pad SDL has a mapping for: it answers to the standard numbering.
    Generic,
    /// A pad without a mapping: raw button and axis indices.
    Unmapped,
    /// The pad of the handheld console the program runs on.
    Handheld,
}

/// Every pad type, in the order the interface lists them.
pub const ALL: [PadType; 7] = [
    PadType::Xbox,
    PadType::PlayStation,
    PadType::Nintendo,
    PadType::WiiRemote,
    PadType::Generic,
    PadType::Unmapped,
    PadType::Handheld,
];

/// USB vendor of Microsoft.
const VENDOR_MICROSOFT: u16 = 0x045e;
/// USB vendor of Sony.
const VENDOR_SONY: u16 = 0x054c;
/// USB vendor of Nintendo.
const VENDOR_NINTENDO: u16 = 0x057e;
/// USB vendor of 8BitDo.
const VENDOR_8BITDO: u16 = 0x2dc8;
/// USB vendor of Valve (Steam Deck, Steam virtual gamepad).
const VENDOR_VALVE: u16 = 0x28de;

/// The fragments of a name that give a pad's type away, lower case, strongest first.
const NAME_MARKERS: [(&str, PadType); 22] = [
    ("steam deck", PadType::Handheld),
    ("retroid", PadType::Handheld),
    ("odin", PadType::Handheld),
    ("anbernic", PadType::Handheld),
    ("ayaneo", PadType::Handheld),
    ("rog ally", PadType::Handheld),
    ("legion go", PadType::Handheld),
    ("msi claw", PadType::Handheld),
    ("dualsense", PadType::PlayStation),
    ("dualshock", PadType::PlayStation),
    ("playstation", PadType::PlayStation),
    ("ps3", PadType::PlayStation),
    ("ps4", PadType::PlayStation),
    ("ps5", PadType::PlayStation),
    ("sony", PadType::PlayStation),
    ("nintendo", PadType::Nintendo),
    ("switch", PadType::Nintendo),
    ("joy-con", PadType::Nintendo),
    ("8bitdo", PadType::Nintendo),
    ("xbox", PadType::Xbox),
    ("xinput", PadType::Xbox),
    ("x-box", PadType::Xbox),
];

impl PadType {
    /// The persisted name of the type.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Xbox => "xbox",
            Self::PlayStation => "playstation",
            Self::Nintendo => "nintendo",
            Self::WiiRemote => "wiiremote",
            Self::Generic => "generic",
            Self::Unmapped => "unmapped",
            Self::Handheld => "handheld",
        }
    }

    /// Reads a persisted name, ignoring case.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        ALL.into_iter()
            .find(|kind| kind.key().eq_ignore_ascii_case(text.trim()))
    }

    /// Whether a pad of this type answers to the standard numbering of
    /// [`standard_gamepad`](super::standard_gamepad).
    #[must_use]
    pub const fn is_standard(self) -> bool {
        !matches!(self, Self::Unmapped)
    }
}

/// The USB vendor and product SDL wrote in a joystick GUID (its 32 hexadecimal digits), when it
/// holds them: bus, checksum, vendor, zero, product, zero, version, each a little-endian word.
#[must_use]
pub fn vendor_product(guid: &str) -> Option<(u16, u16)> {
    if guid.len() != 32 || !guid.is_ascii() {
        return None;
    }
    let word = |at: usize| -> Option<u16> {
        let low = u16::from_str_radix(guid.get(at..at + 2)?, 16).ok()?;
        let high = u16::from_str_radix(guid.get(at + 2..at + 4)?, 16).ok()?;
        Some(high << 8 | low)
    };
    // The vendor and the product are each followed by a zero word in the layout that has them.
    if word(12)? != 0 || word(20)? != 0 {
        return None;
    }
    let vendor = word(8)?;
    (vendor != 0).then_some((vendor, word(16)?))
}

/// The type of a pad from what SDL says of it: its `name`, its `guid` (32 hexadecimal digits, or
/// empty) and whether it has a `mapped` layout (a game controller rather than a raw joystick).
///
/// A raw joystick is [`PadType::Unmapped`] whatever its name: its indices mean nothing known. A
/// mapped pad is told by its name first (an 8BitDo pad in its `XInput` mode says "Xbox", and
/// plays as one), then by its USB vendor, and is [`PadType::Generic`] otherwise.
#[must_use]
pub fn classify(name: &str, guid: &str, mapped: bool) -> PadType {
    if !mapped {
        return PadType::Unmapped;
    }
    let lower = name.to_lowercase();
    if let Some((_, kind)) = NAME_MARKERS
        .iter()
        .find(|(marker, _)| lower.contains(marker))
    {
        return *kind;
    }
    // The XInput backend of SDL on Windows writes "xinput" in ASCII at the start of the GUID.
    if guid.to_lowercase().starts_with("78696e707574") {
        return PadType::Xbox;
    }
    match vendor_product(guid).map(|(vendor, _)| vendor) {
        Some(VENDOR_MICROSOFT) => PadType::Xbox,
        Some(VENDOR_SONY) => PadType::PlayStation,
        Some(VENDOR_NINTENDO | VENDOR_8BITDO) => PadType::Nintendo,
        Some(VENDOR_VALVE) => PadType::Handheld,
        _ => PadType::Generic,
    }
}

/// Every type [`classify`] may give a **mapped** pad whose name contains `fragment` (any name
/// when `None`), whatever its GUID: the type of the first marker the fragment holds and of
/// every stronger marker, which the rest of the name may hold; every mapped type when the
/// fragment holds none. What tells whether a pad signature can be reached under type entries.
#[must_use]
pub fn possible_mapped_types(fragment: Option<&str>) -> Vec<PadType> {
    let lower = fragment.unwrap_or_default().to_lowercase();
    let forced = NAME_MARKERS
        .iter()
        .position(|(marker, _)| lower.contains(marker));
    let mut types: Vec<PadType> = match forced {
        Some(last) => NAME_MARKERS
            .iter()
            .take(last + 1)
            .map(|(_, kind)| *kind)
            .collect(),
        // A Wii Remote is read by the program itself, never through SDL.
        None => ALL
            .into_iter()
            .filter(|kind| kind.is_standard() && *kind != PadType::WiiRemote)
            .collect(),
    };
    types.sort_unstable();
    types.dedup();
    types
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_types_a_name_fragment_leaves_possible() {
        assert_eq!(possible_mapped_types(Some("Steam Deck")), [PadType::Handheld]);
        // A stronger marker may sit elsewhere in the name.
        assert_eq!(
            possible_mapped_types(Some("DualSense")),
            [PadType::PlayStation, PadType::Handheld]
        );
        let any = possible_mapped_types(Some("pad"));
        assert_eq!(any, possible_mapped_types(None));
        assert_eq!(any.len(), 5);
        assert!(!any.contains(&PadType::Unmapped));
        // Whatever the fragment leaves possible, the classification stays inside it.
        for name in ["Sony DualSense", "Steam Deck DualSense", "DualSense Xbox"] {
            assert!(possible_mapped_types(Some("dualsense")).contains(&classify(name, "", true)));
        }
    }

    #[test]
    fn a_raw_joystick_is_unmapped_whatever_its_name() {
        assert_eq!(classify("Xbox Controller", "", false), PadType::Unmapped);
        assert!(!PadType::Unmapped.is_standard());
        assert!(PadType::Generic.is_standard());
    }

    #[test]
    fn the_name_gives_the_type() {
        for (name, expected) in [
            ("Xbox Series X Controller", PadType::Xbox),
            ("XInput Controller", PadType::Xbox),
            ("Controller (XBOX 360 For Windows)", PadType::Xbox),
            ("PS4 Controller", PadType::PlayStation),
            ("DualSense Wireless Controller", PadType::PlayStation),
            (
                "Sony Interactive Entertainment Controller",
                PadType::PlayStation,
            ),
            ("Nintendo Switch Pro Controller", PadType::Nintendo),
            ("8BitDo SN30 Pro", PadType::Nintendo),
            ("Steam Deck Controller", PadType::Handheld),
            ("Retroid Pocket Controller", PadType::Handheld),
            ("Logitech Dual Action", PadType::Generic),
            ("", PadType::Generic),
        ] {
            assert_eq!(classify(name, "", true), expected, "{name}");
        }
    }

    #[test]
    fn the_usb_vendor_gives_the_type_of_a_pad_with_a_plain_name() {
        // Bus 0003, checksum 0000, vendor, 0000, product, 0000, version and driver.
        let guid = |vendor: &str| format!("03000000{vendor}0000ea02000000000000");
        assert_eq!(vendor_product(&guid("5e04")), Some((0x045e, 0x02ea)));
        assert_eq!(classify("Controller", &guid("5e04"), true), PadType::Xbox);
        assert_eq!(
            classify("Wireless Controller", &guid("4c05"), true),
            PadType::PlayStation
        );
        assert_eq!(
            classify("Pro Controller", &guid("7e05"), true),
            PadType::Nintendo
        );
        assert_eq!(classify("Pro 2", &guid("c82d"), true), PadType::Nintendo);
        assert_eq!(classify("Gamepad", &guid("de28"), true), PadType::Handheld);
        assert_eq!(classify("Gamepad", &guid("6d04"), true), PadType::Generic);
        // The XInput GUID: "xinput" in ASCII, no vendor.
        assert_eq!(
            classify("Controller", "78696e70757401000000000000000000", true),
            PadType::Xbox
        );
        assert_eq!(vendor_product("not a guid"), None);
        assert_eq!(vendor_product("78696e70757401000000000000000000"), None);
    }

    #[test]
    fn a_type_round_trips_through_its_name() {
        for kind in ALL {
            assert_eq!(PadType::parse(kind.key()), Some(kind));
        }
        assert_eq!(PadType::parse(" XBOX "), Some(PadType::Xbox));
        assert_eq!(PadType::parse("mouse"), None);
    }
}
