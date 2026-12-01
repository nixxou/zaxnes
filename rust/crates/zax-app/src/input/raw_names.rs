//! The name a `RawInput` mouse or gun is shown under (lot CONTROLLER, owner report). A device
//! that gives no product name is known by its path alone
//! (`\\?\ACPI#PNP0F13#4&22f5829e&0#{378de44c-...}`), which is no name to read: it is shown as
//! what it is (a PS/2 mouse or touchpad) or as "`RawInput` mouse n", the path being kept for a
//! tooltip.

use zax_platform::input::raw_mouse::RawMouseInfo;

use crate::ui::strings;

/// Whether the device gave no name of its own: the system's list then names it by its path.
#[must_use]
pub fn is_unnamed(device: &RawMouseInfo) -> bool {
    device.name.trim().is_empty() || device.name == device.id
}

/// Whether `path` is the one of a PS/2 pointing device: the mouse port or the touchpad of a
/// laptop, which ACPI lists under the `PNP0F..` identifiers.
#[must_use]
pub fn is_ps2(path: &str) -> bool {
    path.to_ascii_uppercase().contains("ACPI#PNP0F")
}

/// The name of the device whose path is `id`, among the `devices` found: its own name; for a
/// device without one, "Mouse or touchpad (PS/2)" or "`RawInput` mouse n", `n` being its rank
/// among the nameless devices that are not PS/2 ones. A device that is not in the list (it is
/// unplugged) is named from its path alone, without a rank.
#[must_use]
pub fn of(id: &str, devices: &[RawMouseInfo]) -> String {
    let found = devices.iter().find(|device| device.id == id);
    if let Some(device) = found.filter(|device| !is_unnamed(device)) {
        return device.name.clone();
    }
    if is_ps2(id) {
        return strings::get("controls.raw.ps2");
    }
    let rank = devices
        .iter()
        .filter(|device| is_unnamed(device) && !is_ps2(&device.id))
        .position(|device| device.id == id);
    match rank {
        Some(rank) => strings::format(
            &strings::get("controls.raw.numbered"),
            &[&(rank + 1).to_string()],
        ),
        None => strings::get("controls.raw.unnamed"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn device(id: &str, name: &str) -> RawMouseInfo {
        RawMouseInfo {
            id: id.to_owned(),
            name: name.to_owned(),
        }
    }

    #[test]
    fn a_device_without_a_name_is_never_shown_by_its_path() {
        let touchpad = r"\\?\ACPI#PNP0F13#4&22f5829e&0#{378de44c-56ef-11d1-bc8c-00a0c91405dd}";
        let first = r"\\?\ROOT#RDP_MOU#0000#{378de44c-56ef-11d1-bc8c-00a0c91405dd}";
        let second = r"\\?\ROOT#OTHER#0001#{378de44c-56ef-11d1-bc8c-00a0c91405dd}";
        let devices = [
            device(touchpad, touchpad),
            device("hid-gun", "GUN4IR Pro"),
            device(first, first),
            device(second, ""),
        ];
        assert_eq!("GUN4IR Pro", of("hid-gun", &devices));
        for id in [touchpad, first, second, "gone"] {
            let name = of(id, &devices);
            assert!(!name.contains('#') && !name.contains('\\'), "{name}");
            assert_ne!("", name);
        }
        assert_eq!(strings::get("controls.raw.ps2"), of(touchpad, &devices));
        assert!(of(first, &devices).ends_with('1'), "{}", of(first, &devices));
        assert!(of(second, &devices).ends_with('2'), "{}", of(second, &devices));
        assert_eq!(strings::get("controls.raw.unnamed"), of("gone", &devices));
        assert!(is_ps2(touchpad) && !is_ps2(first));
    }
}
