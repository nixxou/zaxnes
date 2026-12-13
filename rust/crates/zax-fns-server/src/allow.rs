//! Who may call the server: a list of address ranges ([`ServerConfig::allowed`]).
//!
//! The list is words separated by commas, semicolons or spaces:
//!
//! - `local`: this machine only (`127.0.0.0/8` and `::1`), the default;
//! - `lan`: `local` and the private networks (`10.0.0.0/8`, `172.16.0.0/12`,
//!   `192.168.0.0/16`, `169.254.0.0/16`, `fc00::/7`, `fe80::/10`);
//! - `*`: everyone;
//! - an address (`203.0.113.7`, `2001:db8::1`) or a range (`203.0.113.0/24`, `2001:db8::/32`).
//!
//! [`ServerConfig::allowed`]: crate::ServerConfig::allowed

use std::net::IpAddr;

/// A parsed list of allowed ranges.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AllowList {
    ranges: Vec<(IpAddr, u8)>,
    everyone: bool,
}

const LOCAL: [(&str, u8); 2] = [("127.0.0.0", 8), ("::1", 128)];
const PRIVATE: [(&str, u8); 6] = [
    ("10.0.0.0", 8),
    ("172.16.0.0", 12),
    ("192.168.0.0", 16),
    ("169.254.0.0", 16),
    ("fc00::", 7),
    ("fe80::", 10),
];

impl AllowList {
    /// Parses a list.
    ///
    /// # Errors
    ///
    /// A word is neither a keyword, an address nor a range.
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut list = Self {
            ranges: Vec::new(),
            everyone: false,
        };
        let known = |list: &mut Self, ranges: &[(&str, u8)]| {
            for (address, bits) in ranges {
                if let Ok(address) = address.parse() {
                    list.ranges.push((address, *bits));
                }
            }
        };
        for word in text
            .split(|c: char| c == ',' || c == ';' || c.is_whitespace())
            .filter(|w| !w.is_empty())
        {
            match word.to_ascii_lowercase().as_str() {
                "*" => list.everyone = true,
                "local" => known(&mut list, &LOCAL),
                "lan" => {
                    known(&mut list, &LOCAL);
                    known(&mut list, &PRIVATE);
                }
                _ => list.ranges.push(range(word)?),
            }
        }
        Ok(list)
    }

    /// Whether `address` may call.
    #[must_use]
    pub fn allows(&self, address: IpAddr) -> bool {
        if self.everyone {
            return true;
        }
        let address = address.to_canonical();
        self.ranges
            .iter()
            .any(|&(base, bits)| within(address, base, bits))
    }
}

fn range(word: &str) -> Result<(IpAddr, u8), String> {
    let bad = || format!("allowed addresses: \"{word}\" is not an address nor a range");
    let (address, bits) = match word.split_once('/') {
        Some((address, bits)) => (address, Some(bits.parse::<u8>().map_err(|_| bad())?)),
        None => (word, None),
    };
    let address: IpAddr = address.parse().map_err(|_| bad())?;
    let most = if address.is_ipv4() { 32 } else { 128 };
    let bits = bits.unwrap_or(most);
    if bits > most {
        return Err(bad());
    }
    Ok((address.to_canonical(), bits))
}

fn within(address: IpAddr, base: IpAddr, bits: u8) -> bool {
    let (a, b, width) = match (address, base) {
        (IpAddr::V4(a), IpAddr::V4(b)) => (u128::from(a.to_bits()), u128::from(b.to_bits()), 32),
        (IpAddr::V6(a), IpAddr::V6(b)) => (a.to_bits(), b.to_bits(), 128),
        _ => return false,
    };
    if bits == 0 {
        return true;
    }
    let shift = width - u32::from(bits);
    a >> shift == b >> shift
}

#[cfg(test)]
mod tests {
    use super::AllowList;

    fn allows(list: &str, address: &str) -> bool {
        AllowList::parse(list)
            .unwrap()
            .allows(address.parse().unwrap())
    }

    #[test]
    fn local_is_this_machine_only() {
        assert!(allows("local", "127.0.0.1"));
        assert!(allows("local", "::1"));
        assert!(allows("local", "::ffff:127.0.0.1"));
        assert!(!allows("local", "192.168.1.10"));
    }

    #[test]
    fn lan_adds_the_private_networks() {
        assert!(allows("lan", "192.168.1.10"));
        assert!(allows("lan", "172.20.0.3"));
        assert!(!allows("lan", "172.32.0.3"));
        assert!(!allows("lan", "8.8.8.8"));
    }

    #[test]
    fn ranges_addresses_and_everyone() {
        assert!(allows("local, 203.0.113.0/24", "203.0.113.200"));
        assert!(!allows("local, 203.0.113.0/24", "203.0.114.1"));
        assert!(allows("198.51.100.7", "198.51.100.7"));
        assert!(allows("2001:db8::/32", "2001:db8:1::5"));
        assert!(allows("*", "8.8.8.8"));
        assert!(!allows("", "127.0.0.1"));
        assert!(AllowList::parse("local; nowhere").is_err());
        assert!(AllowList::parse("10.0.0.0/33").is_err());
    }
}
