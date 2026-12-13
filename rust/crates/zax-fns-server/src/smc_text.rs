//! Super Mario Club's content encoding: the text of a content page (half-width, the card's
//! escapes), the tokens a page is made of, and the menu record. A Rust port of the builders of
//! `ThroatyMumbo`'s `SMC-Server` `content.py` (MIT), which reverse-engineered them from the
//! cartridge; the card-side checkers are not ported.

use crate::smc_halfwidth::HALFWIDTH;

/// The escape byte of the card's text streams.
pub const ESC: u8 = 0x5C;
/// `\` `$FE`: the end of a text.
pub const END: [u8; 2] = [ESC, 0xFE];
/// `\` `$F0`: a new row.
pub const NEWROW: [u8; 2] = [ESC, 0xF0];
pub const ETX: u8 = 0x03;
pub const EOT: u8 = 0x04;
const SLASH: u8 = b'/';
const STAR: u8 = b'*';

pub const STYLE_PLAIN: u8 = 0x02;
pub const STYLE_NARROW: u8 = 0x04;
pub const STYLE_EMPHASIS: u8 = 0x10;
pub const PANE_ALWAYS: u8 = 0x40;

/// `STYLE_PALETTE(n)`.
#[must_use]
pub const fn style_palette(n: u8) -> u8 {
    (n & 3) << 5
}

/// `PANE(n)`.
#[must_use]
pub const fn pane(n: u8) -> u8 {
    n & 0x1F
}

/// The named glyphs `{NAME}` of a text, and the `HW` table.
fn glyph(name: &str) -> Option<[u8; 2]> {
    let hardware = [
        ("SFCD", 0x40),
        ("SF", 0x41),
        ("FC-crown", 0x42),
        ("FC", 0x43),
        ("GB-crown", 0x44),
        ("GB", 0x45),
    ];
    if let Some((_, low)) = hardware.iter().find(|(n, _)| *n == name) {
        return Some([0x85, *low]);
    }
    let numerals = ["I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X"];
    numerals
        .iter()
        .position(|n| *n == name)
        .map(|i| [0x85, 0x46 + u8::try_from(i).unwrap_or(0)])
}

/// `content.HW`: a hardware name's glyph pair.
#[must_use]
pub fn hardware(name: &str) -> Option<Vec<u8>> {
    ["SFCD", "SF", "FC-crown", "FC", "GB-crown", "GB"]
        .contains(&name)
        .then(|| glyph(name).map(Vec::from))
        .flatten()
}

/// `content.halfwidth`: a text in the content page's font (ASCII and JIS X 0201 katakana, one
/// byte a glyph, a few pairs), `\` `$FE` after it when `terminate`.
///
/// # Errors
///
/// A character the font cannot draw.
pub fn halfwidth(text: &str, terminate: bool) -> Result<Vec<u8>, String> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let ch = chars[i];
        if ch == '{' {
            if let Some(end) = chars[i..].iter().position(|&c| c == '}') {
                let name: String = chars[i + 1..i + end].iter().collect();
                if let Some(pair) = glyph(&name) {
                    out.extend_from_slice(&pair);
                    i += end + 1;
                    continue;
                }
            }
        }
        match ch {
            '\n' => out.extend_from_slice(&NEWROW),
            '\\' => out.extend_from_slice(&[ESC, ESC]),
            ' '..='~' => out.push(u8::try_from(u32::from(ch)).unwrap_or(b'?')),
            _ => match HALFWIDTH.binary_search_by_key(&ch, |(c, _)| *c) {
                Ok(index) => out.extend_from_slice(HALFWIDTH[index].1),
                Err(_) => return Err(format!("{ch:?} has no JIS X 0201 form")),
            },
        }
        i += 1;
    }
    if terminate {
        out.extend_from_slice(&END);
    }
    Ok(out)
}

fn strip_end(body: &[u8]) -> &[u8] {
    body.strip_suffix(&END).unwrap_or(body)
}

/// `content.cells`: the screen cells a text takes.
#[must_use]
pub fn cells(body: &[u8]) -> usize {
    let body = strip_end(body);
    let (mut n, mut i) = (0, 0);
    while i < body.len() {
        if body[i] == ESC && i + 1 < body.len() {
            n += usize::from(body[i + 1] == ESC);
            i += 2;
            continue;
        }
        n += 1;
        i += 1;
    }
    n
}

/// `content.cells` of a text not yet encoded.
///
/// # Errors
///
/// A character the font cannot draw.
pub fn text_cells(text: &str) -> Result<usize, String> {
    Ok(cells(&halfwidth(text, false)?))
}

/// `content.clip`: the first `n` cells of a text.
#[must_use]
pub fn clip(body: &[u8], n: usize, terminate: bool) -> Vec<u8> {
    let body = strip_end(body);
    let (mut out, mut used, mut i) = (Vec::new(), 0, 0);
    while i < body.len() {
        let (wide, step) = if body[i] == ESC && i + 1 < body.len() {
            (usize::from(body[i + 1] == ESC), 2)
        } else if (0x81..=0x9F).contains(&body[i]) || (0xE0..=0xEB).contains(&body[i]) {
            (2, 2)
        } else {
            (1, 1)
        };
        if used + wide > n {
            break;
        }
        out.extend_from_slice(&body[i..(i + step).min(body.len())]);
        used += wide;
        i += step;
    }
    if terminate {
        out.extend_from_slice(&END);
    }
    out
}

/// `content.wrapped`: a text broken into rows of `width` cells at its spaces.
///
/// # Errors
///
/// A character the font cannot draw.
pub fn wrapped(text: &str, width: usize, terminate: bool) -> Result<Vec<u8>, String> {
    let body = halfwidth(text, false)?;
    Ok(wrap_bytes(&body, width, terminate))
}

fn wrap_bytes(body: &[u8], width: usize, terminate: bool) -> Vec<u8> {
    // (cells of one glyph: (bytes, width)), forced: the word starts a row.
    type Word = (Vec<(Vec<u8>, usize)>, bool);
    let body = strip_end(body);
    let mut words: Vec<Word> = Vec::new();
    let (mut word, mut forced): (Vec<(Vec<u8>, usize)>, bool) = (Vec::new(), false);
    let mut i = 0;
    while i < body.len() {
        let b = body[i];
        if b == ESC && i + 1 < body.len() {
            let next = body[i + 1];
            if next == 0xF0 {
                words.push((std::mem::take(&mut word), forced));
                forced = true;
                i += 2;
                continue;
            }
            word.push((body[i..i + 2].to_vec(), usize::from(next == ESC)));
            i += 2;
            continue;
        }
        if b == b' ' {
            words.push((std::mem::take(&mut word), forced));
            forced = false;
            i += 1;
            continue;
        }
        word.push((vec![b], 1));
        i += 1;
    }
    words.push((word, forced));
    let mut lines: Vec<Vec<u8>> = Vec::new();
    let (mut line, mut used) = (Vec::new(), 0usize);
    for (glyphs, force) in words {
        if force {
            lines.push(std::mem::take(&mut line));
            used = 0;
        }
        if glyphs.is_empty() {
            continue;
        }
        let w: usize = glyphs.iter().map(|(_, c)| c).sum();
        if used > 0 && used + 1 + w <= width {
            line.push(b' ');
            used += 1;
        } else if used > 0 {
            lines.push(std::mem::take(&mut line));
            used = 0;
        }
        if w <= width {
            for (bytes, _) in &glyphs {
                line.extend_from_slice(bytes);
            }
            used += w;
            continue;
        }
        for (bytes, cw) in glyphs {
            if used + cw > width {
                lines.push(std::mem::take(&mut line));
                used = 0;
            }
            line.extend_from_slice(&bytes);
            used += cw;
        }
    }
    lines.push(line);
    let mut out = lines.join(&NEWROW[..]);
    if terminate {
        out.extend_from_slice(&END);
    }
    out
}

/// `content.text_token`: a text at a place of the screen.
///
/// # Errors
///
/// A text without its end marker, or a place outside the screen.
pub fn text_token(
    body: &[u8],
    col: u8,
    row: u8,
    width: u8,
    cond: u8,
    style: u8,
) -> Result<Vec<u8>, String> {
    if !body.ends_with(&END) {
        return Err("text must end with the $5C $FE marker".into());
    }
    if col > 31 || row > 127 || !(1..=32).contains(&width) || cond > 127 {
        return Err("a text token out of the screen".into());
    }
    let mut token = vec![
        0x80,
        0x80 | cond,
        0x80 | col,
        0x80 | row,
        0x80 | (width - 1),
        0x80 | (style & 0x7F),
        0x80,
        0x80,
    ];
    token.extend_from_slice(body);
    Ok(token)
}

/// `content.para_token`: a paragraph, wrapped to its width.
///
/// # Errors
///
/// A character the font cannot draw, or a place outside the screen.
pub fn para_token(
    text: &str,
    col: u8,
    row: u8,
    width: u8,
    height: u8,
    style: u8,
) -> Result<Vec<u8>, String> {
    let body = wrapped(text, usize::from(width), true)?;
    if col > 31 || row > 31 || !(1..=31).contains(&width) || !(1..=31).contains(&height) {
        return Err("a paragraph out of the screen".into());
    }
    let mut token = vec![
        0xA0,
        0x80 | col,
        0x80 | row,
        0x80 | width,
        0x80 | height,
        0x80 | style,
    ];
    token.extend_from_slice(&body);
    Ok(token)
}

fn field_header(lead: u8, cond: u8, col: u8, row: u8, width: u8, style: u8) -> Vec<u8> {
    vec![
        lead,
        0x80,
        0x80 | cond,
        0x80 | col,
        0x80 | row,
        0x80 | width,
        0x80 | style,
        0x80,
    ]
}

/// `content.input_token`: a text field, blank.
#[must_use]
pub fn input_token(width: u8, col: u8, row: u8, style: u8) -> Vec<u8> {
    let mut token = field_header(0xC0, 1, col, row, width, style);
    token.push(0x80 | (width + 1));
    token.extend(std::iter::repeat_n(b' ', usize::from(width)));
    token
}

/// `content.number_token`: a field of `digits` digits, `value` or zeros.
#[must_use]
pub fn number_token(digits: u8, col: u8, row: u8, style: u8, value: Option<&[u8]>) -> Vec<u8> {
    let mut token = field_header(0xC1, 1, col, row, digits, style);
    token.extend_from_slice(&[0x80, 0x80 | (digits + 2), 0x80]);
    match value {
        Some(value) => token.extend_from_slice(value),
        None => token.extend(std::iter::repeat_n(b'0', usize::from(digits))),
    }
    token
}

/// `content.group`.
#[must_use]
pub fn group(children: &[u8], b1: u8) -> Vec<u8> {
    let mut out = vec![b'(', b1];
    out.extend_from_slice(children);
    out.push(b')');
    out
}

/// `content.option_group`: alternatives, the first selected.
#[must_use]
pub fn option_group(alternatives: &[Vec<u8>], selected: u8) -> Vec<u8> {
    group(&alternatives.join(&b';'), 0x80 | selected)
}

/// `content.build_content`: a content page's header and tokens.
#[must_use]
pub fn build_content(tokens: &[u8], b0: u8, b1: u8, extra: &[u8]) -> Vec<u8> {
    let mut out = vec![b0, b1];
    out.extend_from_slice(extra);
    out.extend_from_slice(tokens);
    out
}

/// Shift-JIS (cp932) as the card's message path reads it: `message.encode`.
#[must_use]
pub fn sjis(text: &str, terminate: bool) -> Vec<u8> {
    let mut out = Vec::new();
    for ch in text.chars() {
        if ch == '\n' {
            out.extend_from_slice(&NEWROW);
            continue;
        }
        let mut buffer = [0; 4];
        let (bytes, _, _) = encoding_rs::SHIFT_JIS.encode(ch.encode_utf8(&mut buffer));
        if bytes.as_ref() == b"\\" {
            out.extend_from_slice(&[ESC, ESC]);
        } else {
            out.extend_from_slice(&bytes);
        }
    }
    if terminate {
        out.extend_from_slice(&END);
    }
    out
}

/// `content.submenu_record`: a menu line, its page code and title.
///
/// # Errors
///
/// A code that is not three bytes, or a title too long or with a `/`.
pub fn submenu_record(code: &str, title: &str) -> Result<Vec<u8>, String> {
    if code.len() != 3 {
        return Err("the page code is 3 bytes".into());
    }
    let body = sjis(title, false);
    if body.len() > 22 {
        return Err(format!("title {title:?} is over 22 bytes"));
    }
    let mut record = code.as_bytes().to_vec();
    record.extend_from_slice(&body);
    record.resize(25, b' ');
    if record.contains(&SLASH) {
        return Err("'/' ends the field early".into());
    }
    Ok(record)
}

/// A menu entry: its 16-byte name and its lines.
pub struct MenuEntry {
    pub name: Vec<u8>,
    pub items: Vec<Vec<u8>>,
}

/// `content.build_record`: the menu record of the "0005" reply, unterminated.
///
/// # Errors
///
/// A menu of no entry or more than 16, an entry of no line or more than 8.
pub fn build_record(entries: &[MenuEntry]) -> Result<Vec<u8>, String> {
    if !(1..=16).contains(&entries.len()) {
        return Err("1..16 entries".into());
    }
    let (mut f1, mut f2, mut f3) = (Vec::new(), Vec::new(), Vec::new());
    for entry in entries {
        f1.push(0x80);
        f2.extend_from_slice(&entry.name);
        f1.push(0x7F);
        if !(1..=8).contains(&entry.items.len()) {
            return Err("1..8 lines an entry".into());
        }
        for item in &entry.items {
            f1.push(0x80);
            f3.extend_from_slice(item);
            f1.push(0x7F);
        }
        f1.push(STAR);
    }
    if let Some(last) = f1.last_mut() {
        *last = SLASH;
    }
    let mut record = f1;
    record.extend_from_slice(&f2);
    record.push(SLASH);
    record.extend_from_slice(&f3);
    record.push(SLASH);
    record.push(SLASH);
    if record.iter().any(|&b| b == ETX || b == EOT) {
        return Err("a stray terminator in the record".into());
    }
    Ok(record)
}
