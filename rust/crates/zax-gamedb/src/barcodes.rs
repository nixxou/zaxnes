//! Lot BARCODE (owner request, 2026-12-09): the known barcodes of the games that read cards, for
//! the list beside the reader's window. Each game's list is a text file of
//! `crates/zax-gamedb/data/barcodes/`, one card a line: `code<TAB>name<TAB>what it gives`, `#` for a
//! comment. A game is found by the data CRC of its ROM image (the game database's key).

/// One known card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnownCode {
    /// Its digits, as printed under the bars.
    pub code: String,
    /// What the card is called (the character or object printed on it).
    pub name: String,
    /// What it gives in the game, when it is known.
    pub details: String,
}

/// The lists, by data CRC of the game's ROM image: (CRC, the file's text).
const LISTS: &[(u32, &str)] = &[
    // Dragon Ball Z: Gekitou Tenkaichi Budoukai.
    (
        0x19E8_1461,
        include_str!("../data/barcodes/dragon_ball_z_datach.tsv"),
    ),
    // SD Gundam: Gundam Wars.
    (
        0x0BE0_A328,
        include_str!("../data/barcodes/sd_gundam_wars_datach.tsv"),
    ),
    // Ultraman Club: Supokon Fight!!
    (
        0x5B45_7641,
        include_str!("../data/barcodes/ultraman_club_datach.tsv"),
    ),
];

/// Whether `text` is the digits of a card: 13 or 8, or 12 or 7 with the check digit left
/// out (`zax_nes::barcode::parse` makes the card of them).
#[must_use]
pub fn is_code(text: &str) -> bool {
    matches!(text.len(), 7 | 8 | 12 | 13) && text.bytes().all(|byte| byte.is_ascii_digit())
}

/// Reads one list: the lines that hold a code, the comments and blank lines left out.
#[must_use]
pub fn parse(text: &str) -> Vec<KnownCode> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .filter_map(|line| {
            let mut fields = line.split('\t');
            let code = fields.next()?.trim();
            is_code(code).then_some(())?;
            Some(KnownCode {
                code: code.to_owned(),
                name: fields.next().unwrap_or_default().trim().to_owned(),
                details: fields.next().unwrap_or_default().trim().to_owned(),
            })
        })
        .collect()
}

/// The known cards of the game whose ROM image has the data CRC `data_crc`; empty when none
/// were published.
#[must_use]
pub fn known(data_crc: u32) -> Vec<KnownCode> {
    LISTS
        .iter()
        .find(|(crc, _)| *crc == data_crc)
        .map_or_else(Vec::new, |(_, text)| parse(text))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_keeps_its_codes_and_leaves_the_rest() {
        let text = "# a comment\n\n4901234567894\tGoku\tAttack 50\nnot a code\tX\n96385074\tPan";
        let codes = parse(text);
        assert_eq!(2, codes.len());
        assert_eq!("Goku", codes[0].name);
        assert_eq!("Attack 50", codes[0].details);
        assert_eq!("", codes[1].details);
    }

    #[test]
    fn every_bundled_list_reads_whole() {
        for (crc, text) in LISTS {
            let lines = text
                .lines()
                .filter(|line| !line.trim().is_empty() && !line.starts_with('#'))
                .count();
            assert_eq!(lines, parse(text).len(), "{crc:08X}: a line is not a code");
        }
        assert_eq!(36, known(0x19E8_1461).len());
        assert_eq!(76, known(0x0BE0_A328).len());
        assert_eq!(38, known(0x5B45_7641).len());
    }
}
