//! The Bluetooth link keys of the remotes paired in passthrough (lot WIIMOTE, W4), and Dolphin's
//! way of keeping them: the entry `LinkKeys` of the section `[BluetoothPassthrough]` of
//! `Dolphin.ini`, `MAC=key` pairs separated by commas (Dolphin `BTReal.cpp`,
//! `LoadLinkKeys`/`SaveLinkKeys`). Zaxnes reads and writes that entry so that both programs keep
//! the same pairings, leaving every other byte of the file as it was.
//!
//! The MAC is written in display order (`AA:BB:CC:DD:EE:FF`) and an address travels over HCI in
//! the reverse order; Dolphin reverses it when it reads the entry. That reversal and the key's
//! byte order are taken from Dolphin's code as read on 2026-12-04, to be checked against a real
//! `Dolphin.ini`.

/// A Bluetooth device address in HCI order (the display order reversed).
pub type Address = [u8; 6];
/// A link key, 16 bytes.
pub type LinkKey = [u8; 16];

/// The section of `Dolphin.ini` that holds the keys.
pub const DOLPHIN_SECTION: &str = "BluetoothPassthrough";
/// The entry of that section.
pub const DOLPHIN_ENTRY: &str = "LinkKeys";

/// `address` as `AA:BB:CC:DD:EE:FF` (display order).
#[must_use]
pub fn display(address: Address) -> String {
    address
        .iter()
        .rev()
        .map(|byte| format!("{byte:02X}"))
        .collect::<Vec<_>>()
        .join(":")
}

/// The address written `AA:BB:CC:DD:EE:FF`, in HCI order.
#[must_use]
pub fn parse_address(text: &str) -> Option<Address> {
    let bytes: Vec<u8> = text
        .trim()
        .split(':')
        .map(|part| u8::from_str_radix(part, 16).ok())
        .collect::<Option<_>>()?;
    let mut address: Address = bytes.try_into().ok()?;
    address.reverse();
    Some(address)
}

fn parse_key(text: &str) -> Option<LinkKey> {
    let text = text.trim();
    if text.len() != 32 || !text.is_ascii() {
        return None;
    }
    let mut key = [0u8; 16];
    for (index, byte) in key.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&text[index * 2..index * 2 + 2], 16).ok()?;
    }
    Some(key)
}

/// The keys of an entry `MAC=key,MAC=key`; unreadable pairs are skipped.
#[must_use]
pub fn parse_entry(value: &str) -> Vec<(Address, LinkKey)> {
    value
        .split(',')
        .filter_map(|pair| {
            let (address, key) = pair.split_once('=')?;
            Some((parse_address(address)?, parse_key(key)?))
        })
        .collect()
}

/// The entry of `keys`.
#[must_use]
pub fn write_entry(keys: &[(Address, LinkKey)]) -> String {
    keys.iter()
        .map(|(address, key)| {
            const HEX: &[u8; 16] = b"0123456789abcdef";
            let key: String = key
                .iter()
                .flat_map(|byte| [HEX[usize::from(byte >> 4)], HEX[usize::from(byte & 0x0f)]])
                .map(char::from)
                .collect();
            format!("{}={key}", display(*address))
        })
        .collect::<Vec<_>>()
        .join(",")
}

fn is_section(line: &str) -> Option<&str> {
    let line = line.trim();
    line.strip_prefix('[')?.strip_suffix(']').map(str::trim)
}

fn entry_value<'a>(line: &'a str, name: &str) -> Option<&'a str> {
    let (key, value) = line.split_once('=')?;
    key.trim()
        .eq_ignore_ascii_case(name)
        .then_some(value.trim())
}

/// The keys `Dolphin.ini`'s text holds.
#[must_use]
pub fn read_dolphin(ini: &str) -> Vec<(Address, LinkKey)> {
    let mut in_section = false;
    for line in ini.lines() {
        if let Some(section) = is_section(line) {
            in_section = section.eq_ignore_ascii_case(DOLPHIN_SECTION);
        } else if in_section {
            if let Some(value) = entry_value(line, DOLPHIN_ENTRY) {
                return parse_entry(value);
            }
        }
    }
    Vec::new()
}

/// `ini` with its keys replaced by `keys`: the entry rewritten in place, added to its section,
/// or the section added at the end; every other line kept as it was, line ends included.
#[must_use]
pub fn write_dolphin(ini: &str, keys: &[(Address, LinkKey)]) -> String {
    let ending = if ini.contains("\r\n") { "\r\n" } else { "\n" };
    let entry = format!("{DOLPHIN_ENTRY} = {}", write_entry(keys));
    let mut out = String::with_capacity(ini.len() + entry.len() + 32);
    let mut in_section = false;
    let mut written = false;
    for line in ini.split_inclusive('\n') {
        let content = line.trim_end_matches(['\r', '\n']);
        let end = &line[content.len()..];
        if let Some(section) = is_section(content) {
            if in_section && !written {
                // The section ends without the entry: it goes at its end.
                out.push_str(&entry);
                out.push_str(ending);
                written = true;
            }
            in_section = section.eq_ignore_ascii_case(DOLPHIN_SECTION);
        } else if in_section && !written && entry_value(content, DOLPHIN_ENTRY).is_some() {
            out.push_str(&entry);
            out.push_str(if end.is_empty() { ending } else { end });
            written = true;
            continue;
        }
        out.push_str(line);
    }
    if !written {
        if !out.is_empty() && !out.ends_with('\n') {
            out.push_str(ending);
        }
        if !in_section {
            out.push('[');
            out.push_str(DOLPHIN_SECTION);
            out.push(']');
            out.push_str(ending);
        }
        out.push_str(&entry);
        out.push_str(ending);
    }
    out
}

/// Adds or replaces the key of `address` in `keys`.
pub fn remember(keys: &mut Vec<(Address, LinkKey)>, address: Address, key: LinkKey) {
    match keys.iter_mut().find(|(known, _)| *known == address) {
        Some(entry) => entry.1 = key,
        None => keys.push((address, key)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEY: &str = "00112233445566778899aabbccddeeff";

    #[test]
    fn addresses_and_entries_read_back() {
        let address = parse_address("00:1F:32:AA:BB:CC");
        assert_eq!(address, Some([0xcc, 0xbb, 0xaa, 0x32, 0x1f, 0x00]));
        assert_eq!(address.map(display).as_deref(), Some("00:1F:32:AA:BB:CC"));
        let keys = parse_entry(&format!(
            "00:1F:32:AA:BB:CC={KEY}, broken, 11:22:33:44:55:66=zz"
        ));
        assert_eq!(keys.len(), 1);
        assert_eq!(keys[0].1[1], 0x11);
        assert_eq!(write_entry(&keys), format!("00:1F:32:AA:BB:CC={KEY}"));
    }

    #[test]
    fn dolphin_ini_is_read_and_rewritten_in_place() {
        let ini = format!(
            "[General]\r\nISOPaths = 1\r\n[BluetoothPassthrough]\r\nEnabled = True\r\nLinkKeys = 00:1F:32:AA:BB:CC={KEY}\r\n[Core]\r\nCPUCore = 1\r\n"
        );
        let mut keys = read_dolphin(&ini);
        assert_eq!(keys.len(), 1);
        remember(&mut keys, [1, 2, 3, 4, 5, 6], [7; 16]);
        let written = write_dolphin(&ini, &keys);
        assert!(written.starts_with(
            "[General]\r\nISOPaths = 1\r\n[BluetoothPassthrough]\r\nEnabled = True\r\nLinkKeys = "
        ));
        assert!(written.ends_with("\r\n[Core]\r\nCPUCore = 1\r\n"));
        assert_eq!(read_dolphin(&written), keys);
        // No entry yet: it goes at the end of its section; no section: one is added.
        let without = "[BluetoothPassthrough]\nEnabled = True\n[Core]\nX = 1\n";
        let written = write_dolphin(without, &keys);
        assert!(written.contains("Enabled = True\nLinkKeys = "));
        assert!(written.ends_with("[Core]\nX = 1\n"));
        let empty = write_dolphin("[Core]\nX = 1", &keys);
        assert!(empty.starts_with("[Core]\nX = 1\n[BluetoothPassthrough]\nLinkKeys = "));
        assert_eq!(read_dolphin(&empty), keys);
    }
}
