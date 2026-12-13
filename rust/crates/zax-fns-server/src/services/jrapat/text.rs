//! The text fields of the replies: Shift-JIS bytes, padded with spaces to a fixed width.
//! Horse and jockey names go half-width (the cartridge draws half-width katakana with their
//! voicing marks, `$DE` `$DF`, as one cell); race names go as they are (full-width kanji and
//! kana take two bytes).

/// Full-width katakana from ァ (U+30A1) to ヶ (U+30F6), as half-width katakana.
const KATAKANA: [&str; 86] = [
    "ｧ", "ｱ", "ｨ", "ｲ", "ｩ", "ｳ", "ｪ", "ｴ", "ｫ", "ｵ", "ｶ", "ｶﾞ", "ｷ", "ｷﾞ", "ｸ", "ｸﾞ", "ｹ", "ｹﾞ", "ｺ",
    "ｺﾞ", "ｻ", "ｻﾞ", "ｼ", "ｼﾞ", "ｽ", "ｽﾞ", "ｾ", "ｾﾞ", "ｿ", "ｿﾞ", "ﾀ", "ﾀﾞ", "ﾁ", "ﾁﾞ", "ｯ", "ﾂ", "ﾂﾞ", "ﾃ",
    "ﾃﾞ", "ﾄ", "ﾄﾞ", "ﾅ", "ﾆ", "ﾇ", "ﾈ", "ﾉ", "ﾊ", "ﾊﾞ", "ﾊﾟ", "ﾋ", "ﾋﾞ", "ﾋﾟ", "ﾌ", "ﾌﾞ", "ﾌﾟ", "ﾍ", "ﾍﾞ",
    "ﾍﾟ", "ﾎ", "ﾎﾞ", "ﾎﾟ", "ﾏ", "ﾐ", "ﾑ", "ﾒ", "ﾓ", "ｬ", "ﾔ", "ｭ", "ﾕ", "ｮ", "ﾖ", "ﾗ", "ﾘ", "ﾙ", "ﾚ",
    "ﾛ", "ﾜ", "ﾜ", "ｲ", "ｴ", "ｦ", "ﾝ", "ｳﾞ", "ｶ", "ｹ",
];

/// A name in half-width form: katakana (and hiragana, as katakana) to their half-width
/// forms, `ー` to `ｰ`, full-width ASCII to ASCII, lower case to upper case.
#[must_use]
pub fn halfwidth(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        let code = u32::from(c);
        match code {
            0x3041..=0x3096 => out.push_str(KATAKANA[(code - 0x3041) as usize]),
            0x30A1..=0x30F6 => out.push_str(KATAKANA[(code - 0x30A1) as usize]),
            0x30FC => out.push('ｰ'),
            0x30FB => out.push('･'),
            0x3000 => out.push(' '),
            0xFF01..=0xFF5E => out.push(char::from_u32(code - 0xFEE0).unwrap_or(' ')),
            _ => out.push(c.to_ascii_uppercase()),
        }
    }
    out
}

/// `text` in Shift-JIS, cut to `width` bytes without splitting a character, padded with spaces.
#[must_use]
pub fn field(text: &str, width: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(width);
    for c in text.chars() {
        let mut buffer = [0; 4];
        let (bytes, _, unmappable) = encoding_rs::SHIFT_JIS.encode(c.encode_utf8(&mut buffer));
        if unmappable {
            continue;
        }
        if out.len() + bytes.len() > width {
            break;
        }
        out.extend_from_slice(&bytes);
    }
    out.resize(width, b' ');
    out
}

/// A name for a half-width field: [`halfwidth`], then [`field`]. A voicing mark is one cell
/// on the card but one byte here: the field counts bytes.
#[must_use]
pub fn name(text: &str, width: usize) -> Vec<u8> {
    field(&halfwidth(text), width)
}

/// `value` on `width` digits (its last digits when it is longer).
#[must_use]
pub fn digits(value: u64, width: usize) -> Vec<u8> {
    let text = format!("{value:0width$}");
    text.as_bytes()[text.len() - width..].to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_go_halfwidth() {
        assert_eq!(halfwidth("ディープインパクト"), "ﾃﾞｨｰﾌﾟｲﾝﾊﾟｸﾄ");
        assert_eq!(halfwidth("Deep Impact"), "DEEP IMPACT");
        assert_eq!(name("ｱｲ", 4), vec![0xB1, 0xB2, b' ', b' ']);
        assert_eq!(field("日本ダービー", 5), [0x93, 0xFA, 0x96, 0x7B, b' ']);
        assert_eq!(digits(42, 4), b"0042");
        assert_eq!(digits(12_345, 3), b"345");
    }
}
