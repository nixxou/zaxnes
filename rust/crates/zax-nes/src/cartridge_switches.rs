//! NES20DB lot 10i: a cartridge's switches (DIP switches, solder pads, front toggles) and the
//! settings they make.
//!
//! The settings come from NintendulatorNRS's `dip.cfg` (2026-11, GPL-2 or later, by its
//! authors; `data/dip.cfg`, unchanged), keyed by the CRC-32 of the PRG-ROM: 721 games, each with
//! settings (a mask, a default and a name) and their named choices. The parser follows
//! NintendulatorNRS's `Wordify.cpp` and `DIPSwitch.cpp` `parseDIP`: `;` comments, `"` quotes,
//! `\` escapes, then `game`, `setting` and `choice` levels with `crc`, `mask`, `default`, `value`
//! and `name` fields.
//!
//! The switch word itself lives in [`crate::cartridges::CartridgeMemory`]: `None` until a game
//! of the table is loaded or the player sets one, and a board with switches reads it live (or
//! its own default when it is `None`), so a change acts when the real cartridge would see it.
use std::sync::OnceLock;

/// One named value of a setting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SwitchChoice {
    pub value: u32,
    pub name: String,
}

/// A setting: the switches of `mask`, their default and their choices.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SwitchSetting {
    pub name: String,
    pub mask: u32,
    pub default: u32,
    pub choices: Vec<SwitchChoice>,
}

/// A game of the table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SwitchGame {
    pub name: String,
    pub crcs: Vec<u32>,
    pub settings: Vec<SwitchSetting>,
}

impl SwitchGame {
    /// The switch word of every setting at its default (`Game::getDefaultValue`).
    #[must_use]
    pub fn default_value(&self) -> u32 {
        self.settings
            .iter()
            .fold(0, |word, setting| word | (setting.default & setting.mask))
    }

    /// Whether the player has anything to choose (NintendulatorNRS shows its window then).
    #[must_use]
    pub fn has_choices(&self) -> bool {
        self.settings.len() > 1 || self.settings.first().is_some_and(|s| s.choices.len() > 1)
    }
}

/// `Wordify.cpp`: words, `;` to the end of the line a comment, `"` quoting, `\` escaping.
fn words(text: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut word = String::new();
    let (mut comment, mut quote, mut escape) = (false, false, false);
    for original in text.chars() {
        let c = match original {
            '\r' => '\n',
            '\t' => ' ',
            other => other,
        };
        if c == '\n' && comment {
            comment = false;
        }
        if comment && c != '\n' {
        } else if c == '"' && !escape {
            quote = !quote;
        } else if c == ';' && !escape && !quote {
            comment = true;
        } else if c == '\\' && !escape {
            escape = true;
        } else if (c == ' ' || c == '\n') && !escape && !quote {
            if !word.is_empty() {
                words.push(std::mem::take(&mut word));
            }
        } else {
            word.push(original);
            escape = false;
        }
        if original == '\n' {
            quote = false;
        }
    }
    if !word.is_empty() {
        words.push(word);
    }
    words
}

/// `wcstoul(word, NULL, 0)`: hexadecimal after `0x`, octal after a leading 0, else decimal.
fn number(word: &str) -> u32 {
    let parsed = if let Some(hex) = word.strip_prefix("0x").or_else(|| word.strip_prefix("0X")) {
        u32::from_str_radix(hex, 16)
    } else if word.len() > 1 && word.starts_with('0') {
        u32::from_str_radix(&word[1..], 8)
    } else {
        word.parse()
    };
    parsed.unwrap_or(0)
}

/// `parseDIP`.
#[must_use]
pub fn parse(text: &str) -> Vec<SwitchGame> {
    let mut games = Vec::new();
    let mut game = SwitchGame { name: String::new(), crcs: Vec::new(), settings: Vec::new() };
    let mut setting =
        SwitchSetting { name: String::new(), mask: 0, default: 0, choices: Vec::new() };
    let mut choice = SwitchChoice { value: 0, name: String::new() };
    let mut level = "";
    let mut field = "";
    let close_choice = |setting: &mut SwitchSetting, choice: &mut SwitchChoice| {
        if !choice.name.is_empty() {
            setting.choices.push(std::mem::replace(
                choice,
                SwitchChoice { value: 0, name: String::new() },
            ));
        }
    };
    let close_setting = |game: &mut SwitchGame, setting: &mut SwitchSetting| {
        if !setting.name.is_empty() {
            game.settings.push(std::mem::replace(
                setting,
                SwitchSetting { name: String::new(), mask: 0, default: 0, choices: Vec::new() },
            ));
        }
    };
    for word in words(text) {
        match word.as_str() {
            "game" => {
                close_choice(&mut setting, &mut choice);
                close_setting(&mut game, &mut setting);
                if !game.name.is_empty() {
                    games.push(std::mem::replace(
                        &mut game,
                        SwitchGame { name: String::new(), crcs: Vec::new(), settings: Vec::new() },
                    ));
                }
                level = "game";
            }
            "setting" => {
                close_choice(&mut setting, &mut choice);
                close_setting(&mut game, &mut setting);
                level = "setting";
            }
            "choice" => {
                close_choice(&mut setting, &mut choice);
                level = "choice";
            }
            "value" | "crc" | "mask" | "default" | "name" if field.is_empty() => {
                field = match word.as_str() {
                    "value" => "value",
                    "crc" => "crc",
                    "mask" => "mask",
                    "default" => "default",
                    _ => "name",
                };
            }
            _ if !field.is_empty() => {
                match (field, level) {
                    ("value", "choice") => choice.value = number(&word),
                    ("default", "setting") => setting.default = number(&word),
                    ("mask", "setting") => setting.mask = number(&word),
                    ("crc", "game") => game.crcs.push(number(&word)),
                    ("name", "choice") => choice.name = word,
                    ("name", "setting") => setting.name = word,
                    ("name", "game") => game.name = word,
                    _ => {}
                }
                field = "";
            }
            // NintendulatorNRS stops on a syntax error; the shipped table has none.
            _ => {}
        }
    }
    close_choice(&mut setting, &mut choice);
    close_setting(&mut game, &mut setting);
    if !game.name.is_empty() {
        games.push(game);
    }
    games
}

/// The table's text.
const TEXT: &str = include_str!("../data/dip.cfg");

/// The table, parsed once.
fn table() -> &'static [SwitchGame] {
    static TABLE: OnceLock<Vec<SwitchGame>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut games = parse(TEXT);
        for game in &mut games {
            for &(crc, mask, default) in HARDWARE_DEFAULTS {
                if game.crcs.contains(&crc) {
                    for setting in &mut game.settings {
                        if setting.mask == mask {
                            setting.default = default;
                        }
                    }
                }
            }
        }
        games
    })
}

/// Defaults that differ from NintendulatorNRS's table because the known cartridges are wired
/// otherwise: `(PRG CRC-32, setting mask, default)`.
///
/// * *Dragon Ball Z 5* (mapper 12): the table defaults to English, but nesdev finds the value
///   "hard-wired (to Chinese text in all known copies)", and FCEUX and Nestopia answer Chinese;
///   Zaxnes answered Chinese before the switches existed, so the default stays there.
const HARDWARE_DEFAULTS: &[(u32, u32, u32)] = &[(0x9533_65D9, 1, 1)];

/// Whether `text` holds the hexadecimal number `value` written `0x...`, in either case: a scan
/// of the text without parsing it. Any hexadecimal number counts, so a mask or a value equal to
/// `value` answers `true` too, which only costs a parse.
fn mentions(text: &str, value: u32) -> bool {
    let bytes = text.as_bytes();
    let mut at = 0;
    while let Some(offset) = bytes[at..]
        .windows(2)
        .position(|pair| pair == b"0x" || pair == b"0X")
    {
        let mut number: u32 = 0;
        let mut digits = 0;
        let mut next = at + offset + 2;
        while let Some(digit) = bytes.get(next).and_then(|byte| char::from(*byte).to_digit(16)) {
            if digits == 8 {
                break;
            }
            number = (number << 4) | digit;
            digits += 1;
            next += 1;
        }
        if digits > 0 && number == value {
            return true;
        }
        at = next;
    }
    false
}

/// The settings of the game whose PRG-ROM has the CRC-32 `prg_crc`. A game the table does not
/// name is answered by a scan of its text: the table is parsed only for one it names, so that
/// loading any other game costs no parse (the parse is about 30 million instructions).
#[must_use]
pub fn definition(prg_crc: u32) -> Option<&'static SwitchGame> {
    if !mentions(TEXT, prg_crc) {
        return None;
    }
    table().iter().find(|game| game.crcs.contains(&prg_crc))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The scan finds every CRC the table names, and not a CRC it does not.
    #[test]
    fn the_scan_finds_the_table_s_crcs() {
        for game in table() {
            for crc in &game.crcs {
                assert!(mentions(TEXT, *crc), "{} {crc:08X}", game.name);
            }
        }
        assert!(!mentions(TEXT, 0xDEAD_BEEF));
        assert!(definition(0xDEAD_BEEF).is_none());
    }

    /// Dragon Ball Z 5 keeps the Chinese text of every known copy by default.
    #[test]
    fn a_hardware_default_overrides_the_table_s() {
        let game = definition(0x9533_65D9).expect("Dragon Ball Z 5");
        assert_eq!(game.default_value(), 1);
    }

    #[test]
    fn the_shipped_table_parses_whole() {
        let games = table();
        assert_eq!(games.len(), 721);
        let top_gun = definition(0x8C0C_2DF5).expect("Vs. Top Gun");
        assert_eq!(top_gun.name, "Vs. Top Gun");
        assert_eq!(top_gun.settings[0].name, "Coinage");
        assert_eq!(top_gun.settings[0].choices.len(), 8);
        // Demo Sounds defaults to On ($80).
        assert_eq!(top_gun.default_value(), 0x80);
        for game in games {
            assert!(!game.crcs.is_empty(), "{}", game.name);
            for setting in &game.settings {
                assert_ne!(setting.mask, 0, "{} {}", game.name, setting.name);
            }
        }
    }

    #[test]
    fn quotes_comments_and_escapes() {
        let games = parse("; c\ngame name \"A \\\"b\\\"\" crc 0x10 ; x\n setting mask 3 default 1 name s\n choice value 1 name one\n");
        assert_eq!(games[0].name, "A \"b\"");
        assert_eq!(games[0].crcs, [0x10]);
        assert_eq!(games[0].settings[0].choices[0].name, "one");
    }
}
