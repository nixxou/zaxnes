//! Lot CONTROLLER, pad signatures: the criteria over what the system says of a pad (each one,
//! and an unknown fact never matching), the priority list read top to bottom with the first
//! entry that matches a pad taking it, the entries never reached, `input.json`, the draft of
//! the Controls window and the lists of both interfaces. The pads are fake devices with the
//! facts injected, the XInput slots included: no hardware is needed.
#![allow(clippy::expect_used, clippy::unwrap_used)] // test code
#![allow(clippy::too_many_lines, clippy::assert_is_empty, clippy::panic)] // one scenario per test
#![allow(clippy::doc_markdown)] // XInput is a name of the system here, not code

mod common;
mod ui_harness;

use common::{FakeGamepad, FakeGamepadHub, TemporaryRoot};
use time::OffsetDateTime;
use ui_harness::{UiHarness, UiLanguageScope};
use zax_app::input::gamepad_assignment::GamepadAssignment;
use zax_app::input::pad_signature::{
    never_reached, rank_of, GuidMatch, PadSignature, PriorityEntry, SignatureCriteria,
};
use zax_app::input::{DesktopInputSource, InputBindings};
use zax_app::persistence::input_binding_store::{
    FileInputBindingStore, InputBindingStore, NullInputBindingStore,
};
use zax_app::ui::controls::signatures::{self, DraftProblem, SignatureDraft};
use zax_app::ui::controls::{self, ControlsSection};
use zax_app::ui::handheld::controls::{Row, RowId};
use zax_app::ui::handheld::pad::{PadButton, PadState};
use zax_app::ui::handheld::{HandheldUi, Screen};
use zax_app::ui::strings::UiLanguage;
use zax_app::ui::zax_ui::UiFrame;
use zax_app::user_data_paths::UserDataPaths;
use zax_platform::input::pad_facts::link_xinput;
use zax_platform::input::xinput_ids::{UsbIds, XInputSlot};
use zax_platform::input::{GamepadHub, PadFacts, PadType};

// ------------------------------------------------------------------ the pads

/// A pad SDL reads by its USB ids, as SDL 2.26 describes one (driver byte `r`).
fn usb(name: &str, vendor: u16, product: u16, revision: u16) -> PadFacts {
    let guid = format!(
        "03000000{:02x}{:02x}0000{:02x}{:02x}0000{:02x}{:02x}7200",
        vendor & 0xff,
        vendor >> 8,
        product & 0xff,
        product >> 8,
        revision & 0xff,
        revision >> 8,
    );
    PadFacts {
        path: Some(format!("\\\\?\\HID#VID_{vendor:04X}&PID_{product:04X}")),
        ..PadFacts::from_sdl(name, &guid, true, (vendor, product, revision))
    }
}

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

fn ds4() -> PadFacts {
    usb("PS4 Controller", 0x054c, 0x09cc, 0x0100)
}

/// A physical DS4 and the Xbox 360 pad an emulation layer shows for it, with XInput slot 0.
fn ds4_and_its_virtual_pad() -> (PadFacts, PadFacts) {
    let mut pads = vec![ds4(), usb("Xbox 360 Controller", 0x045e, 0x028e, 0x0114)];
    link_xinput(&mut pads, &[slot(0, 0x01, Some((0x045e, 0x028e)))]);
    let virtual_pad = pads.pop().unwrap();
    (pads.pop().unwrap(), virtual_pad)
}

/// An arcade stick XInput serves in slot 1.
fn arcade_stick() -> PadFacts {
    let mut pads = vec![usb("HORI Fighting Stick", 0x0f0d, 0x0063, 0x0200)];
    link_xinput(&mut pads, &[slot(1, 0x03, Some((0x0f0d, 0x0063)))]);
    pads.pop().unwrap()
}

/// An Xbox pad XInput serves in slot 0.
fn xbox_pad() -> PadFacts {
    let mut pads = vec![usb("Xbox One Controller", 0x045e, 0x02ea, 0x0408)];
    link_xinput(&mut pads, &[slot(0, 0x01, Some((0x045e, 0x02ea)))]);
    pads.pop().unwrap()
}

fn signature(name: &str, criteria: SignatureCriteria) -> PriorityEntry {
    PriorityEntry::Signature(PadSignature {
        name: name.to_owned(),
        criteria,
    })
}

fn desktop() -> InputBindings {
    let mut bindings = InputBindings::new();
    bindings.use_desktop_console_defaults();
    bindings
}

fn hub_of(pads: &[&PadFacts]) -> FakeGamepadHub {
    let mut hub = FakeGamepadHub::default();
    for facts in pads {
        hub.plug(&FakeGamepad::with_facts(facts));
    }
    hub
}

/// Who plays each player once the pads are given, from nothing.
fn players(hub: &FakeGamepadHub, bindings: &mut InputBindings) -> [Option<String>; 2] {
    let mut pads = GamepadAssignment::new();
    pads.skip_startup_delay(hub, bindings);
    pads.update(hub, bindings, 1.0);
    [0, 1].map(|player| {
        pads.device(hub, player)
            .map(|device| device.identity().to_owned())
    })
}

/// The entries with `entry` put at the top.
fn with_on_top(bindings: &mut InputBindings, entry: PriorityEntry) {
    let mut list = bindings.auto_entries().to_vec();
    list.insert(0, entry);
    bindings.set_auto_entries(Some(list));
}

// ------------------------------------------------------------------ criteria

#[test]
fn each_criterion_matches_its_fact_and_nothing_else() {
    let pad = ds4();
    let stick = arcade_stick();
    let (_, virtual_pad) = ds4_and_its_virtual_pad();
    let none = SignatureCriteria::default();
    let cases: Vec<(&str, SignatureCriteria, SignatureCriteria, &PadFacts)> = vec![
        (
            "SDL vendor",
            SignatureCriteria {
                sdl_vendor: Some(0x054c),
                ..none.clone()
            },
            SignatureCriteria {
                sdl_vendor: Some(0x045e),
                ..none.clone()
            },
            &pad,
        ),
        (
            "SDL product",
            SignatureCriteria {
                sdl_product: Some(0x09cc),
                ..none.clone()
            },
            SignatureCriteria {
                sdl_product: Some(0x05c4),
                ..none.clone()
            },
            &pad,
        ),
        (
            "SDL revision",
            SignatureCriteria {
                sdl_revision: Some(0x0100),
                ..none.clone()
            },
            SignatureCriteria {
                sdl_revision: Some(0x0101),
                ..none.clone()
            },
            &pad,
        ),
        (
            "name, whatever the case",
            SignatureCriteria {
                name_contains: Some("ps4 CONTROL".to_owned()),
                ..none.clone()
            },
            SignatureCriteria {
                name_contains: Some("ps5".to_owned()),
                ..none.clone()
            },
            &pad,
        ),
        (
            "whole GUID",
            SignatureCriteria {
                guid: Some((GuidMatch::Equals, pad.guid.to_uppercase())),
                ..none.clone()
            },
            SignatureCriteria {
                guid: Some((GuidMatch::Equals, "4c05".to_owned())),
                ..none.clone()
            },
            &pad,
        ),
        (
            "fragment of the GUID",
            SignatureCriteria {
                guid: Some((GuidMatch::Contains, "4C050000CC09".to_owned())),
                ..none.clone()
            },
            SignatureCriteria {
                guid: Some((GuidMatch::Contains, "5e04".to_owned())),
                ..none.clone()
            },
            &pad,
        ),
        (
            "XInput real vendor",
            SignatureCriteria {
                xinput_vendor: Some(0x0f0d),
                ..none.clone()
            },
            SignatureCriteria {
                xinput_vendor: Some(0x045e),
                ..none.clone()
            },
            &stick,
        ),
        (
            "XInput real product",
            SignatureCriteria {
                xinput_product: Some(0x0063),
                ..none.clone()
            },
            SignatureCriteria {
                xinput_product: Some(0x028e),
                ..none.clone()
            },
            &stick,
        ),
        (
            "XInput sub-type",
            SignatureCriteria {
                xinput_sub_type: Some(0x03),
                ..none.clone()
            },
            SignatureCriteria {
                xinput_sub_type: Some(0x01),
                ..none.clone()
            },
            &stick,
        ),
        (
            "probably virtual",
            SignatureCriteria {
                probably_virtual: Some(true),
                ..none.clone()
            },
            SignatureCriteria {
                probably_virtual: Some(false),
                ..none.clone()
            },
            &virtual_pad,
        ),
    ];
    for (what, right, wrong, facts) in cases {
        assert!(right.matches(facts), "{what}");
        assert!(!wrong.matches(facts), "{what}, another value");
        assert_eq!(1, right.count());
    }
    // The stick is real: "not virtual" matches it, "virtual" does not.
    let real = SignatureCriteria {
        probably_virtual: Some(false),
        ..none.clone()
    };
    assert!(real.matches(&stick));

    // All the criteria set must match: one wrong among right ones is enough to miss.
    let all = SignatureCriteria {
        sdl_vendor: Some(0x0f0d),
        sdl_product: Some(0x0063),
        name_contains: Some("hori".to_owned()),
        xinput_sub_type: Some(0x03),
        probably_virtual: Some(false),
        ..none.clone()
    };
    assert!(all.matches(&stick));
    let one_wrong = SignatureCriteria {
        xinput_sub_type: Some(0x02),
        ..all
    };
    assert!(!one_wrong.matches(&stick));
}

#[test]
fn an_unknown_fact_never_matches_and_an_empty_signature_matches_nothing() {
    // A pad of which only the name is known.
    let bare = PadFacts::basic("Mystery Pad", true, PadType::Generic);
    let none = SignatureCriteria::default();
    assert!(!none.matches(&bare), "no criterion: no pad");
    assert!(none.is_empty());
    for criteria in [
        SignatureCriteria {
            sdl_vendor: Some(0),
            ..none.clone()
        },
        SignatureCriteria {
            sdl_product: Some(0),
            ..none.clone()
        },
        SignatureCriteria {
            sdl_revision: Some(0),
            ..none.clone()
        },
        SignatureCriteria {
            guid: Some((GuidMatch::Contains, "0".to_owned())),
            ..none.clone()
        },
        SignatureCriteria {
            xinput_vendor: Some(0),
            ..none.clone()
        },
        SignatureCriteria {
            xinput_product: Some(0),
            ..none.clone()
        },
        SignatureCriteria {
            xinput_sub_type: Some(0),
            ..none.clone()
        },
        // Not known to be an XInput device: neither virtual nor real.
        SignatureCriteria {
            probably_virtual: Some(false),
            ..none.clone()
        },
        SignatureCriteria {
            probably_virtual: Some(true),
            ..none.clone()
        },
    ] {
        assert!(!criteria.matches(&bare), "{criteria:?}");
    }
    // The name is known: it matches.
    let by_name = SignatureCriteria {
        name_contains: Some("mystery".to_owned()),
        ..none.clone()
    };
    assert!(by_name.matches(&bare));

    // An XInput slot whose real ids the system did not give: its sub-type is known, its ids
    // and whether it is virtual are not.
    let mut pads = vec![PadFacts {
        path: Some("XInput#2".to_owned()),
        ..PadFacts::from_sdl(
            "XInput Controller #3",
            "03000000000000000000000000007801",
            true,
            (0, 0, 0),
        )
    }];
    link_xinput(&mut pads, &[slot(2, 0x01, None)]);
    let no_ids = &pads[0];
    assert_eq!(Some(2), no_ids.xinput.and_then(|xinput| xinput.slot));
    let sub_type = SignatureCriteria {
        xinput_sub_type: Some(0x01),
        ..none.clone()
    };
    assert!(sub_type.matches(no_ids));
    for is_virtual in [true, false] {
        let criteria = SignatureCriteria {
            probably_virtual: Some(is_virtual),
            ..none.clone()
        };
        assert!(!criteria.matches(no_ids));
    }
    let real_vendor = SignatureCriteria {
        xinput_vendor: Some(0x045e),
        ..none
    };
    assert!(!real_vendor.matches(no_ids));
}

// ------------------------------------------------------------------ the list

#[test]
fn the_first_entry_that_matches_a_pad_takes_it() {
    let (ds4, virtual_pad) = ds4_and_its_virtual_pad();
    // The virtual pad was plugged in first.
    let hub = hub_of(&[&virtual_pad, &ds4]);
    assert_eq!(PadType::Xbox, hub.devices()[0].pad_type());
    assert_eq!(PadType::PlayStation, hub.devices()[1].pad_type());

    // By the types alone, Xbox / XInput is above PlayStation: the virtual pad is player one.
    let mut bindings = desktop();
    assert_eq!(
        [
            Some("Xbox 360 Controller".to_owned()),
            Some("PS4 Controller".to_owned())
        ],
        players(&hub, &mut bindings)
    );

    // A signature of the DS4 on top: it is the first entry that matches the DS4.
    let ds4_signature = signature(
        "My DS4",
        SignatureCriteria {
            sdl_vendor: Some(0x054c),
            sdl_product: Some(0x09cc),
            ..SignatureCriteria::default()
        },
    );
    let mut bindings = desktop();
    with_on_top(&mut bindings, ds4_signature.clone());
    let entries = bindings.auto_entries().to_vec();
    assert_eq!(Some(0), rank_of(&entries, hub.devices()[1].as_ref()));
    assert_eq!(Some(2), rank_of(&entries, hub.devices()[0].as_ref()));
    assert_eq!(
        [
            Some("PS4 Controller".to_owned()),
            Some("Xbox 360 Controller".to_owned())
        ],
        players(&hub, &mut bindings)
    );

    // The same signature under the PlayStation type is useless: the type is the first entry
    // that matches the DS4, and the order is the types' again.
    let mut bindings = desktop();
    let mut list = bindings.auto_entries().to_vec();
    list.push(ds4_signature);
    bindings.set_auto_entries(Some(list));
    let entries = bindings.auto_entries().to_vec();
    let playstation = entries
        .iter()
        .position(|entry| *entry == PriorityEntry::Type(PadType::PlayStation))
        .unwrap();
    assert_eq!(
        Some(playstation),
        rank_of(&entries, hub.devices()[1].as_ref())
    );
    assert_eq!(
        Some("Xbox 360 Controller".to_owned()),
        players(&hub, &mut bindings)[0]
    );

    // "Probably virtual" on top of a list where PlayStation is first: the virtual pad still
    // comes first, by its signature.
    let mut bindings = desktop();
    bindings.set_auto_entries(Some(vec![
        signature(
            "The virtual pad",
            SignatureCriteria {
                probably_virtual: Some(true),
                ..SignatureCriteria::default()
            },
        ),
        PriorityEntry::Type(PadType::PlayStation),
        PriorityEntry::Type(PadType::Xbox),
    ]));
    assert_eq!(
        Some("Xbox 360 Controller".to_owned()),
        players(&hub, &mut bindings)[0]
    );
}

#[test]
fn an_arcade_stick_is_ranked_by_its_xinput_sub_type() {
    let (pad, stick) = (xbox_pad(), arcade_stick());
    // Both are "Xbox / XInput" pads; the pad was plugged in first.
    let hub = hub_of(&[&pad, &stick]);
    assert_eq!(PadType::Xbox, hub.devices()[1].pad_type());
    let mut bindings = desktop();
    assert_eq!(
        Some("Xbox One Controller".to_owned()),
        players(&hub, &mut bindings)[0]
    );

    let mut bindings = desktop();
    with_on_top(
        &mut bindings,
        signature(
            "Sticks",
            SignatureCriteria {
                xinput_sub_type: Some(0x03),
                ..SignatureCriteria::default()
            },
        ),
    );
    assert_eq!(
        [
            Some("HORI Fighting Stick".to_owned()),
            Some("Xbox One Controller".to_owned())
        ],
        players(&hub, &mut bindings)
    );
    // The pad keeps the bindings of its type: a signature only ranks.
    assert_eq!(
        Some(PadType::Xbox),
        bindings.pad_type_of("HORI Fighting Stick")
    );
}

#[test]
fn a_pad_no_entry_matches_waits_to_be_used() {
    let stick = arcade_stick();
    let hub = hub_of(&[&stick]);
    let mut bindings = desktop();
    // A list of one signature that is not the stick's.
    bindings.set_auto_entries(Some(vec![signature(
        "Wheels",
        SignatureCriteria {
            xinput_sub_type: Some(0x02),
            ..SignatureCriteria::default()
        },
    )]));
    assert_eq!([None, None], players(&hub, &mut bindings));
}

#[test]
fn the_list_drops_what_says_nothing() {
    let mut bindings = desktop();
    bindings.set_auto_entries(Some(vec![
        PriorityEntry::Type(PadType::Xbox),
        signature("Empty", SignatureCriteria::default()),
        signature(
            "  Blank texts ",
            SignatureCriteria {
                name_contains: Some("   ".to_owned()),
                guid: Some((GuidMatch::Contains, String::new())),
                ..SignatureCriteria::default()
            },
        ),
        PriorityEntry::Type(PadType::Xbox),
        signature(
            " Kept ",
            SignatureCriteria {
                name_contains: Some(" hori ".to_owned()),
                ..SignatureCriteria::default()
            },
        ),
    ]));
    let entries = bindings.auto_entries();
    assert_eq!(2, entries.len());
    assert_eq!(PriorityEntry::Type(PadType::Xbox), entries[0]);
    let kept = entries[1].signature().unwrap();
    assert_eq!("Kept", kept.name);
    assert_eq!(Some("hori".to_owned()), kept.criteria.name_contains);
    // The types alone, for what only reads them.
    assert_eq!(vec![PadType::Xbox], bindings.auto_priority());
}

// ------------------------------------------------------------------ never reached

#[test]
fn an_xinput_signature_under_the_xbox_type_is_never_reached() {
    let virtual_signature = signature(
        "The virtual pad",
        SignatureCriteria {
            probably_virtual: Some(true),
            ..SignatureCriteria::default()
        },
    );
    let types = [
        PriorityEntry::Type(PadType::Handheld),
        PriorityEntry::Type(PadType::Xbox),
        PriorityEntry::Type(PadType::PlayStation),
    ];
    // Under "Xbox / XInput": every pad XInput serves is of that type, which catches it.
    let mut under = types.to_vec();
    under.push(virtual_signature.clone());
    assert_eq!(vec![None, None, None, Some(vec![1])], never_reached(&under));
    // Between Handheld and Xbox: reached.
    let mut above = types.to_vec();
    above.insert(1, virtual_signature.clone());
    assert!(never_reached(&above).iter().all(Option::is_none));
    // And it is what happens: the virtual pad is the Xbox type's in the first list.
    let (_, virtual_pad) = ds4_and_its_virtual_pad();
    let hub = hub_of(&[&virtual_pad]);
    assert_eq!(Some(1), rank_of(&under, hub.devices()[0].as_ref()));
    assert_eq!(Some(1), rank_of(&above, hub.devices()[0].as_ref()));

    // Each XInput criterion alone is enough.
    for criteria in [
        SignatureCriteria {
            xinput_vendor: Some(0x0f0d),
            ..SignatureCriteria::default()
        },
        SignatureCriteria {
            xinput_product: Some(0x0063),
            ..SignatureCriteria::default()
        },
        SignatureCriteria {
            xinput_sub_type: Some(0x03),
            ..SignatureCriteria::default()
        },
    ] {
        let list = [PriorityEntry::Type(PadType::Xbox), signature("S", criteria)];
        assert_eq!(vec![None, Some(vec![0])], never_reached(&list));
    }
}

#[test]
fn a_signature_under_a_wider_signature_is_never_reached() {
    let sony = signature(
        "Sony",
        SignatureCriteria {
            sdl_vendor: Some(0x054c),
            ..SignatureCriteria::default()
        },
    );
    let ds4 = signature(
        "DS4",
        SignatureCriteria {
            sdl_vendor: Some(0x054c),
            sdl_product: Some(0x09cc),
            ..SignatureCriteria::default()
        },
    );
    // The narrow one under the wide one: caught.
    assert_eq!(
        vec![None, Some(vec![0])],
        never_reached(&[sony.clone(), ds4.clone()])
    );
    // The narrow one first: both are reached.
    assert_eq!(
        vec![None, None],
        never_reached(&[ds4.clone(), sony.clone()])
    );
    // The same twice.
    assert_eq!(
        vec![None, Some(vec![0])],
        never_reached(&[ds4.clone(), ds4.clone()])
    );

    // Texts: a longer fragment is narrower; a whole GUID is narrower than a fragment of it.
    let by_text = |name: Option<&str>, guid: Option<(GuidMatch, &str)>| {
        signature(
            "T",
            SignatureCriteria {
                name_contains: name.map(str::to_owned),
                guid: guid.map(|(mode, text)| (mode, text.to_owned())),
                ..SignatureCriteria::default()
            },
        )
    };
    assert_eq!(
        vec![None, Some(vec![0])],
        never_reached(&[
            by_text(Some("stick"), None),
            by_text(Some("Fighting Stick"), None)
        ])
    );
    assert_eq!(
        vec![None, None],
        never_reached(&[
            by_text(Some("Fighting Stick"), None),
            by_text(Some("stick"), None)
        ])
    );
    assert_eq!(
        vec![None, Some(vec![0])],
        never_reached(&[
            by_text(None, Some((GuidMatch::Contains, "4c05"))),
            by_text(None, Some((GuidMatch::Equals, "030000004c050000cc09"))),
        ])
    );
    assert_eq!(
        vec![None, None],
        never_reached(&[
            by_text(None, Some((GuidMatch::Equals, "030000004c050000cc09"))),
            by_text(None, Some((GuidMatch::Contains, "030000004c050000cc09"))),
        ])
    );
    // Different facts: neither catches the other.
    assert_eq!(
        vec![None, None],
        never_reached(&[by_text(Some("stick"), None), sony])
    );
}

#[test]
fn a_signature_is_only_flagged_when_every_type_its_pads_may_have_is_above() {
    // By USB ids: the pad may be a raw joystick or a pad XInput serves as well as a
    // PlayStation pad, so PlayStation above does not always catch it.
    let ds4 = signature(
        "DS4",
        SignatureCriteria {
            sdl_vendor: Some(0x054c),
            sdl_product: Some(0x09cc),
            ..SignatureCriteria::default()
        },
    );
    let default: Vec<PriorityEntry> = desktop().auto_entries().to_vec();
    let mut list = default.clone();
    list.push(ds4.clone());
    assert_eq!(
        None,
        never_reached(&list)[6],
        "a raw joystick is in no entry"
    );
    // With every type above, nothing is left for it.
    let mut all = default;
    all.push(PriorityEntry::Type(PadType::Unmapped));
    all.push(ds4);
    // The Wii Remote's entry is not among them: a signature never names a Wii Remote.
    assert_eq!(Some(vec![0, 1, 2, 3, 5, 6]), never_reached(&all)[7]);

    // A name that gives the type away leaves three: handheld by name, a raw joystick, XInput.
    let deck = signature(
        "Deck",
        SignatureCriteria {
            name_contains: Some("Steam Deck".to_owned()),
            ..SignatureCriteria::default()
        },
    );
    let list = [
        PriorityEntry::Type(PadType::Unmapped),
        PriorityEntry::Type(PadType::Handheld),
        PriorityEntry::Type(PadType::Xbox),
        deck.clone(),
    ];
    assert_eq!(Some(vec![0, 1, 2]), never_reached(&list)[3]);
    let list = [
        PriorityEntry::Type(PadType::Handheld),
        PriorityEntry::Type(PadType::Xbox),
        deck,
    ];
    assert_eq!(None, never_reached(&list)[2]);
    // A pad type is never flagged.
    assert!(never_reached(desktop().auto_entries())
        .iter()
        .all(Option::is_none));
}

#[test]
fn the_rows_of_the_list_name_the_entry_above_that_catches() {
    let _french = UiLanguageScope::new(UiLanguage::French);
    let mut bindings = desktop();
    let mut list = bindings.auto_entries().to_vec();
    list.push(signature(
        "Mon stick",
        SignatureCriteria {
            xinput_sub_type: Some(0x03),
            xinput_vendor: Some(0x0f0d),
            ..SignatureCriteria::default()
        },
    ));
    bindings.set_auto_entries(Some(list));
    let rows = signatures::priority_rows(&bindings);
    assert_eq!(7, rows.len());
    let row = &rows[6];
    assert!(row.signature);
    assert_eq!("Signature : Mon stick", row.label);
    assert_eq!(
        "VID r\u{e9}el XInput 0F0D \u{b7} Sous-type XInput ArcadeStick",
        row.detail
    );
    assert_eq!(
        Some("jamais atteinte : Xbox / XInput au-dessus l'attrape".to_owned()),
        row.warning
    );
    assert!(rows[..6]
        .iter()
        .all(|row| !row.signature && row.warning.is_none() && row.detail.is_empty()));

    // Moved above the Xbox type (five places up), the warning goes.
    for index in [6, 5, 4, 3, 2] {
        signatures::move_entry(&mut bindings, index, true);
    }
    let rows = signatures::priority_rows(&bindings);
    assert_eq!("Signature : Mon stick", rows[1].label);
    assert!(rows.iter().all(|row| row.warning.is_none()));
    // The ends of the list stop a move.
    signatures::move_entry(&mut bindings, 0, true);
    signatures::move_entry(&mut bindings, 6, false);
    assert_eq!(rows, signatures::priority_rows(&bindings));
}

// ------------------------------------------------------------------ input.json

fn store(paths: &UserDataPaths) -> FileInputBindingStore {
    FileInputBindingStore::new(paths.clone(), OffsetDateTime::now_utc)
}

#[test]
fn the_signatures_and_the_mixed_list_come_back_from_the_file() {
    let root = TemporaryRoot::new("zax-signatures");
    let paths = UserDataPaths::resolve(Some(root.path()), None, None);
    let full = signature(
        "Everything",
        SignatureCriteria {
            sdl_vendor: Some(0x054c),
            sdl_product: Some(0x09cc),
            sdl_revision: Some(0x0100),
            name_contains: Some("PS4".to_owned()),
            guid: Some((GuidMatch::Contains, "4c05".to_owned())),
            xinput_vendor: Some(0x045e),
            xinput_product: Some(0x028e),
            xinput_sub_type: Some(0x13),
            probably_virtual: Some(true),
        },
    );
    let whole_guid = signature(
        "By GUID",
        SignatureCriteria {
            guid: Some((
                GuidMatch::Equals,
                "030000004c050000cc09000000017200".to_owned(),
            )),
            ..SignatureCriteria::default()
        },
    );
    // A sub-type XInput has no name for, and "not virtual".
    let odd = signature(
        "Odd",
        SignatureCriteria {
            xinput_sub_type: Some(0x7f),
            probably_virtual: Some(false),
            ..SignatureCriteria::default()
        },
    );
    let list = vec![
        full,
        PriorityEntry::Type(PadType::PlayStation),
        whole_guid,
        PriorityEntry::Type(PadType::Xbox),
        odd,
    ];
    let mut bindings = desktop();
    bindings.set_auto_entries(Some(list.clone()));
    store(&paths).save(&bindings);

    let text = std::fs::read_to_string(&paths.input_file).unwrap();
    let file: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(2, file["schemaVersion"]);
    let saved = file["autoPriority"].as_array().unwrap();
    assert_eq!(5, saved.len());
    assert_eq!("Everything", saved[0]["signature"]);
    assert_eq!("054C", saved[0]["sdlVendor"]);
    assert_eq!("ArcadePad", saved[0]["xinputSubType"]);
    assert_eq!(true, saved[0]["probablyVirtual"]);
    assert_eq!("playstation", saved[1]);
    assert_eq!(0x7f, saved[4]["xinputSubType"]);
    // A criterion that is not set is not written.
    assert!(saved[2].get("sdlVendor").is_none());
    assert!(saved[2].get("probablyVirtual").is_none());

    let mut loaded = desktop();
    store(&paths).load(&mut loaded);
    assert_eq!(list.as_slice(), loaded.auto_entries());
    assert!(loaded.has_chosen_auto_priority());
}

#[test]
fn a_file_without_signatures_and_a_damaged_signature_still_read() {
    let root = TemporaryRoot::new("zax-signatures");
    let paths = UserDataPaths::resolve(Some(root.path()), None, None);
    std::fs::create_dir_all(paths.input_file.parent().unwrap()).unwrap();

    // The list as it was before the signatures: names of types alone.
    let file = serde_json::json!({
        "schemaVersion": 2,
        "autoPriority": ["playstation", "xbox"],
    });
    std::fs::write(&paths.input_file, format!("{file:#}")).unwrap();
    let mut bindings = desktop();
    store(&paths).load(&mut bindings);
    assert_eq!(
        vec![PadType::PlayStation, PadType::Xbox],
        bindings.auto_priority()
    );
    assert_eq!(2, bindings.auto_entries().len());

    // No list at all: the device's default.
    let file = serde_json::json!({ "schemaVersion": 2 });
    std::fs::write(&paths.input_file, format!("{file:#}")).unwrap();
    let mut bindings = desktop();
    store(&paths).load(&mut bindings);
    assert!(!bindings.has_chosen_auto_priority());
    assert_eq!(6, bindings.auto_entries().len());

    // Criteria that cannot be read are not set; a signature left with none goes; ids are read
    // with or without 0x, a sub-type by its name or its number.
    let file = serde_json::json!({
        "schemaVersion": 2,
        "autoPriority": [
            { "signature": "Nothing readable", "sdlVendor": "zz", "probablyVirtual": "yes" },
            { "signature": "Half", "sdlVendor": "0x054c", "sdlProduct": 12, "xinputSubType": "wheel" },
            { "sdlProduct": "9CC", "xinputSubType": 3 },
            "xbox",
            42,
        ],
    });
    std::fs::write(&paths.input_file, format!("{file:#}")).unwrap();
    let mut bindings = desktop();
    store(&paths).load(&mut bindings);
    let entries = bindings.auto_entries();
    assert_eq!(3, entries.len());
    let half = entries[0].signature().unwrap();
    assert_eq!("Half", half.name);
    assert_eq!(
        SignatureCriteria {
            sdl_vendor: Some(0x054c),
            xinput_sub_type: Some(0x02),
            ..SignatureCriteria::default()
        },
        half.criteria
    );
    let unnamed = entries[1].signature().unwrap();
    assert_eq!("", unnamed.name);
    assert_eq!(Some(0x09cc), unnamed.criteria.sdl_product);
    assert_eq!(Some(0x03), unnamed.criteria.xinput_sub_type);
    assert_eq!(PriorityEntry::Type(PadType::Xbox), entries[2]);
}

// ------------------------------------------------------------------ the draft

#[test]
fn a_signature_is_made_from_a_detected_pad_and_goes_to_the_top() {
    let (ds4, virtual_pad) = ds4_and_its_virtual_pad();
    let stick = arcade_stick();
    let hub = hub_of(&[&ds4, &virtual_pad, &stick]);
    let detected = signatures::detected_pads(&hub);
    assert_eq!(
        vec![
            "PS4 Controller",
            "Xbox 360 Controller",
            "HORI Fighting Stick"
        ],
        detected
            .iter()
            .map(|pad| pad.label.as_str())
            .collect::<Vec<_>>()
    );
    assert_eq!(ds4, detected[0].facts);

    // Prefilled from the pad: every value is the pad's, SDL's vendor and product are ticked.
    let mut draft = SignatureDraft::from_facts(&detected[0].facts);
    assert_eq!("PS4 Controller", draft.name);
    assert!(draft.sdl_vendor.on && draft.sdl_product.on);
    assert_eq!(
        ("054C", "09CC"),
        (
            draft.sdl_vendor.text.as_str(),
            draft.sdl_product.text.as_str()
        )
    );
    assert_eq!("0100", draft.sdl_revision.text);
    assert!(!draft.sdl_revision.on && !draft.name_on && !draft.guid_on);
    assert!(!draft.xinput_vendor.on && !draft.sub_type_on && !draft.virtual_on);
    assert_eq!(ds4.guid, draft.guid);
    // The live preview: the connected pads the ticked criteria match now.
    assert_eq!(vec!["PS4 Controller"], draft.matched(&hub));
    draft.sdl_product.on = false;
    draft.sdl_vendor.on = false;
    draft.name_on = true;
    draft.name_contains = "controller".to_owned();
    assert_eq!(
        vec!["PS4 Controller", "Xbox 360 Controller"],
        draft.matched(&hub)
    );
    draft.virtual_on = true;
    draft.is_virtual = true;
    assert_eq!(vec!["Xbox 360 Controller"], draft.matched(&hub));

    // Kept: at the top of the list, which is the player's from then on.
    draft.name = " Virtual pads ".to_owned();
    let mut bindings = desktop();
    draft.save(&mut bindings).unwrap();
    let entries = bindings.auto_entries();
    assert_eq!(7, entries.len());
    let kept = entries[0].signature().unwrap();
    assert_eq!("Virtual pads", kept.name);
    assert_eq!(
        SignatureCriteria {
            name_contains: Some("controller".to_owned()),
            probably_virtual: Some(true),
            ..SignatureCriteria::default()
        },
        kept.criteria
    );
    assert!(bindings.has_chosen_auto_priority());

    // The virtual pad: the real ids of its XInput slot are what SDL gives too, so SDL's are
    // ticked; a pad of SDL's XInput backend has no SDL ids and gets the slot's real ids.
    let from_stick = SignatureDraft::from_facts(&stick);
    assert!(from_stick.sdl_vendor.on && !from_stick.xinput_vendor.on);
    assert_eq!("0F0D", from_stick.xinput_vendor.text);
    assert_eq!(0x03, from_stick.sub_type);
    let mut backend = vec![PadFacts {
        path: Some("XInput#0".to_owned()),
        ..PadFacts::from_sdl(
            "XInput ArcadeStick #1",
            "03000000000000000000000000007803",
            true,
            (0, 0, 0),
        )
    }];
    link_xinput(&mut backend, &[slot(0, 0x03, Some((0x0f0d, 0x0063)))]);
    let from_backend = SignatureDraft::from_facts(&backend[0]);
    assert!(!from_backend.sdl_vendor.on && from_backend.sdl_vendor.text.is_empty());
    assert!(from_backend.xinput_vendor.on && from_backend.xinput_product.on);
    assert_eq!(
        SignatureCriteria {
            xinput_vendor: Some(0x0f0d),
            xinput_product: Some(0x0063),
            ..SignatureCriteria::default()
        },
        from_backend.criteria().unwrap()
    );
    // A pad of which only the name is known gets its name.
    let bare =
        SignatureDraft::from_facts(&PadFacts::basic("Mystery Pad", false, PadType::Unmapped));
    assert!(bare.name_on);
    assert_eq!(
        Some("Mystery Pad".to_owned()),
        bare.criteria().unwrap().name_contains
    );
}

#[test]
fn a_draft_that_cannot_be_kept_says_why_and_changes_nothing() {
    let mut draft = SignatureDraft::from_facts(&ds4());
    let mut bindings = desktop();

    draft.sdl_vendor.text = "sony".to_owned();
    assert_eq!(
        Err(DraftProblem::BadId("controls.criterion.sdl_vendor")),
        draft.save(&mut bindings)
    );
    assert!(draft.matched(&hub_of(&[&ds4()])).is_empty());
    // An id is read with or without 0x, in any case.
    draft.sdl_vendor.text = "0x54c".to_owned();
    assert_eq!(Some(0x054c), draft.criteria().unwrap().sdl_vendor);

    draft.name = "  ".to_owned();
    assert_eq!(Err(DraftProblem::NoName), draft.save(&mut bindings));
    draft.name = "DS4".to_owned();

    draft.sdl_vendor.on = false;
    draft.sdl_product.on = false;
    assert_eq!(Err(DraftProblem::NoCriterion), draft.save(&mut bindings));
    // A ticked text that is empty is no criterion.
    draft.name_on = true;
    draft.name_contains = " ".to_owned();
    assert_eq!(Err(DraftProblem::NoCriterion), draft.save(&mut bindings));

    assert!(!bindings.has_chosen_auto_priority());
    for problem in [
        DraftProblem::NoName,
        DraftProblem::NoCriterion,
        DraftProblem::BadId("controls.criterion.sdl_vendor"),
    ] {
        assert!(!problem.message().is_empty());
    }
}

#[test]
fn a_signature_is_edited_in_place_deleted_and_survives_the_default_priority() {
    let mut bindings = desktop();
    SignatureDraft::from_facts(&ds4())
        .save(&mut bindings)
        .unwrap();
    signatures::move_entry(&mut bindings, 0, false);
    signatures::move_entry(&mut bindings, 1, false);
    assert!(bindings.auto_entries()[2].signature().is_some());

    // Edited: it stays at its rank.
    let mut draft =
        SignatureDraft::from_signature(2, bindings.auto_entries()[2].signature().unwrap());
    assert_eq!(Some(2), draft.editing);
    assert!(draft.sdl_vendor.on && draft.sdl_product.on && !draft.sdl_revision.on);
    assert_eq!("09CC", draft.sdl_product.text);
    draft.name = "Renamed".to_owned();
    draft.sdl_product.on = false;
    draft.save(&mut bindings).unwrap();
    assert_eq!(7, bindings.auto_entries().len());
    let edited = bindings.auto_entries()[2].signature().unwrap();
    assert_eq!("Renamed", edited.name);
    assert_eq!(None, edited.criteria.sdl_product);
    assert_eq!(Some(0x054c), edited.criteria.sdl_vendor);

    // "Default priority": the types back in the device's order, the signature kept on top.
    signatures::move_entry(&mut bindings, 4, true);
    assert!(signatures::can_reset_priority(&bindings));
    signatures::reset_priority(&mut bindings);
    assert!(bindings.auto_entries()[0].signature().is_some());
    assert_eq!(desktop().auto_priority(), bindings.auto_priority());
    assert!(!signatures::can_reset_priority(&bindings));

    // A pad type is not deleted; the signature is, and the list is the default's again.
    signatures::delete_signature(&mut bindings, 1);
    assert_eq!(7, bindings.auto_entries().len());
    signatures::delete_signature(&mut bindings, 0);
    assert_eq!(desktop().auto_entries(), bindings.auto_entries());
    assert!(signatures::can_reset_priority(&bindings));
    signatures::reset_priority(&mut bindings);
    assert!(!bindings.has_chosen_auto_priority());
}

#[test]
fn every_fact_of_a_pad_is_shown_and_what_is_not_known_says_so() {
    let _english = UiLanguageScope::new(UiLanguage::English);
    let (_, virtual_pad) = ds4_and_its_virtual_pad();
    let lines = signatures::fact_lines(&virtual_pad);
    let value = |label: &str| {
        lines
            .iter()
            .find(|(name, _)| name == label)
            .map_or_else(|| panic!("no line {label}"), |(_, value)| value.as_str())
    };
    assert_eq!("Xbox 360 Controller", value("SDL name"));
    assert_eq!("045E", value("SDL VID"));
    assert_eq!("028E", value("SDL PID"));
    assert_eq!("0114", value("SDL REV"));
    assert_eq!(virtual_pad.guid, value("GUID"));
    assert_eq!("yes", value("SDL mapping"));
    assert_eq!("Xbox / XInput", value("Pad type"));
    assert_eq!("unknown", value("SDL player index"));
    assert_eq!("1", value("XInput slot"));
    assert_eq!("Gamepad", value("XInput sub-type"));
    assert_eq!("045E", value("XInput real VID"));
    assert_eq!("028E", value("XInput real PID"));
    assert_eq!("yes", value("Probably virtual"));

    let lines = signatures::fact_lines(&PadFacts::basic("Mystery Pad", false, PadType::Unmapped));
    let unknown = lines.iter().filter(|(_, value)| value == "unknown").count();
    assert_eq!(6, unknown, "ids, GUID, path, player index");
    assert!(lines
        .iter()
        .any(|(name, value)| name == "XInput" && value == "not known to be an XInput device"));
}

// ------------------------------------------------------------------ the interfaces

#[test]
fn the_window_draws_the_mixed_list_and_the_advanced_area_in_both_languages() {
    for language in [UiLanguage::English, UiLanguage::French] {
        let _scope = UiLanguageScope::new(language);
        let mut harness = UiHarness::new(&["Arkanoid"]);
        let mut bindings = desktop();
        let (ds4, virtual_pad) = ds4_and_its_virtual_pad();
        // A signature reached and one never reached.
        SignatureDraft::from_facts(&ds4)
            .save(&mut bindings)
            .unwrap();
        let mut list = bindings.auto_entries().to_vec();
        list.push(signature(
            "The virtual pad",
            SignatureCriteria {
                probably_virtual: Some(true),
                ..SignatureCriteria::default()
            },
        ));
        bindings.set_auto_entries(Some(list));
        harness.input = DesktopInputSource::new(bindings, Box::new(NullInputBindingStore));
        for facts in [&ds4, &virtual_pad, &arcade_stick()] {
            harness.pads.plug(&FakeGamepad::with_facts(facts));
        }
        harness.ui.open_controls_on(ControlsSection::Players);
        harness.draw_frames(2);
        // A new signature being made from each detected pad, then one being edited.
        for pad in signatures::detected_pads(&harness.pads) {
            harness.ui.controls.signature = Some(SignatureDraft::from_facts(&pad.facts));
            harness.draw_frames(2);
        }
        let edited = harness
            .input
            .bindings()
            .auto_entries()
            .first()
            .and_then(PriorityEntry::signature)
            .map(|signature| SignatureDraft::from_signature(0, signature));
        assert!(edited.is_some());
        harness.ui.controls.signature = edited;
        harness.draw_frames(2);
        // A draft that cannot be kept shows why.
        if let Some(draft) = harness.ui.controls.signature.as_mut() {
            draft.name.clear();
        }
        harness.draw_frames(2);
        assert!(harness.ui.controls.signature.is_some());
        // Leaving the section gives the draft up.
        harness.ui.open_controls_on(ControlsSection::Overview);
        assert!(harness.ui.controls.signature.is_none());
        assert_eq!(6, controls::priority(harness.input.bindings()).len());
    }
}

fn with_frame<R>(harness: &mut UiHarness, act: impl FnOnce(&mut UiFrame<'_>) -> R) -> R {
    let UiHarness {
        host, input, pads, ..
    } = harness;
    act(&mut UiFrame {
        host,
        input,
        hub: pads,
        keyboard: None,
        window_rect: None,
        screen_rect: None,
        real_seconds: 1.0 / 60.0,
        frames_per_second: 60.0,
        profile_line: "",
    })
}

fn press(harness: &mut UiHarness, handheld: &mut HandheldUi, buttons: &[PadButton]) {
    let mut pad = PadState::new();
    for button in buttons {
        pad.set(*button, true);
    }
    with_frame(harness, |frame| handheld.update(&pad, 1.0 / 60.0, frame));
    harness.host.set_modal_window_open(handheld.is_modal());
    harness.pump();
    harness.settle();
}

fn rows(harness: &mut UiHarness, handheld: &mut HandheldUi) -> Vec<Row> {
    with_frame(harness, |frame| handheld.controls_mut().view(frame))
        .rows()
        .cloned()
        .collect()
}

fn selected(harness: &mut UiHarness, handheld: &mut HandheldUi) -> Option<RowId> {
    with_frame(harness, |frame| handheld.controls_mut().view(frame))
        .selected_row()
        .map(|row| row.id.clone())
}

fn select(harness: &mut UiHarness, handheld: &mut HandheldUi, id: &RowId) {
    let count = rows(harness, handheld).len();
    for _ in 0..=count {
        if selected(harness, handheld).as_ref() == Some(id) {
            return;
        }
        press(harness, handheld, &[PadButton::Down]);
    }
    panic!("the row {id:?} cannot be selected");
}

#[test]
fn the_console_screen_shows_the_signatures_moves_and_deletes_them() {
    let _english = UiLanguageScope::new(UiLanguage::English);
    let mut harness = UiHarness::new(&["Castle Quest"]);
    let mut bindings = desktop();
    let mut list = bindings.auto_entries().to_vec();
    list.push(signature(
        "Sticks",
        SignatureCriteria {
            xinput_sub_type: Some(0x03),
            ..SignatureCriteria::default()
        },
    ));
    bindings.set_auto_entries(Some(list));
    harness.input = DesktopInputSource::new(bindings, Box::new(NullInputBindingStore));
    let folder = harness.root.path().join("roms");
    std::fs::create_dir_all(&folder).unwrap();
    let mut handheld = HandheldUi::new(&harness.host, folder, 480.0);
    handheld.arrange_for_capture(Screen::Controls);
    handheld.controls_mut().open(ControlsSection::Players);
    press(&mut harness, &mut handheld, &[]);

    let all = rows(&mut harness, &mut handheld);
    let row = all
        .iter()
        .find(|row| row.id == RowId::Priority(6))
        .expect("the signature's row");
    assert_eq!("7. Signature: Sticks", row.label);
    assert_eq!(Some("NEVER REACHED".to_owned()), row.badge);
    assert!(
        row.note.starts_with(
            "never reached: Xbox / XInput above catches it. XInput sub-type ArcadeStick"
        ),
        "{}",
        row.note
    );
    // The screen says where signatures are made.
    let info = all
        .iter()
        .find(|row| row.label == "Pad signatures")
        .expect("the row about signatures");
    assert_eq!("1 in the list", info.value);
    assert!(info.note.contains("desktop"));
    // A type's row has no badge.
    assert!(all
        .iter()
        .filter(|row| matches!(row.id, RowId::Priority(index) if index < 6))
        .all(|row| row.badge.is_none()));

    // Left raises the signature; above the Xbox type it is reached.
    select(&mut harness, &mut handheld, &RowId::Priority(6));
    for _ in 0..5 {
        press(&mut harness, &mut handheld, &[PadButton::Left]);
        press(&mut harness, &mut handheld, &[]);
    }
    assert_eq!(
        Some(RowId::Priority(1)),
        selected(&mut harness, &mut handheld)
    );
    let all = rows(&mut harness, &mut handheld);
    let row = all.iter().find(|row| row.id == RowId::Priority(1)).unwrap();
    assert_eq!("2. Signature: Sticks", row.label);
    assert_eq!(None, row.badge);

    // X on a pad type deletes nothing; X on the signature deletes it.
    select(&mut harness, &mut handheld, &RowId::Priority(2));
    press(&mut harness, &mut handheld, &[PadButton::X]);
    press(&mut harness, &mut handheld, &[]);
    assert_eq!(7, harness.input.bindings().auto_entries().len());
    press(&mut harness, &mut handheld, &[PadButton::Up]);
    press(&mut harness, &mut handheld, &[]);
    assert_eq!(
        Some(RowId::Priority(1)),
        selected(&mut harness, &mut handheld)
    );
    press(&mut harness, &mut handheld, &[PadButton::X]);
    press(&mut harness, &mut handheld, &[]);
    assert!(harness
        .input
        .bindings()
        .auto_entries()
        .iter()
        .all(|entry| entry.signature().is_none()));
    let all = rows(&mut harness, &mut handheld);
    assert!(all
        .iter()
        .any(|row| row.label == "Pad signatures" && row.value == "0 in the list"));
}
