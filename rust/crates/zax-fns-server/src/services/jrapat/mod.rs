//! JRA-PAT, the Japan Racing Association's betting service (1988-), rebuilt from the
//! cartridge's own code (owner dump, rev 6). See `docs/progress/FNS-MODEM.md`.
//!
//! The cartridge dials its centre and sends at once (no "COM" wait). Each message is a digit
//! string ([`codec`]); its first two digits are its type, the reply's type is checked by the
//! cartridge (`$9805`), `99` and `98` being the centre's own errors (`$9A13`).
//!
//! Known so far:
//!
//! | Request | Reply | What |
//! |---------|-------|------|
//! | `01` | `02` | The day's betting guidelines (bank 3 `$9580`) |
//! | `11` | `12` | Subscriber registration (bank 3 `$9759`) |

pub mod codec;

use super::{Reply, Service, Session};
use codec::{FrameReader, Message};

/// The JRA-PAT centre.
pub struct JraPat;

impl Service for JraPat {
    fn id(&self) -> &'static str {
        "jrapat"
    }

    fn open(&self) -> Box<dyn Session> {
        Box::new(JraPatSession::default())
    }
}

#[derive(Default)]
struct JraPatSession {
    reader: FrameReader,
}

impl Session for JraPatSession {
    fn connected(&mut self) -> Vec<Reply> {
        Vec::new()
    }

    fn received(&mut self, bytes: &[u8]) -> Vec<Reply> {
        self.reader
            .push(bytes)
            .into_iter()
            .filter_map(|message| match message {
                Message::Digits(digits) => answer(&digits),
                // The cartridge sends again when it hears nothing.
                Message::Garbled => None,
            })
            .map(|digits| Reply::now(codec::frame(&digits)))
            .collect()
    }
}

/// The reply to one request, `None` for a request not known yet.
fn answer(request: &str) -> Option<String> {
    match request.get(..2)? {
        "01" => Some(guidelines(request)),
        "11" => Some(registration(request)),
        _ => None,
    }
}

/// The day's betting guidelines (投票要項).
///
/// The request: `01` and 20 zeros.
///
/// The reply (bank 3 `$9580`): `02`, the header, 114 digits (`$6B0C`), 580 digits kept in one
/// of three slots (`$6B7E`, `$6DC3`, `$7008`) chosen by the 115th body digit (`1`-`3`).
///
/// Of the 114 digits: the time they are valid from, `yymmddhhmm` (shown "'yy年mm月dd日
/// hh:mm現在"), then four 15-digit records (the same check as the registration's, `$9B1C`).
/// The rest is not known yet.
fn guidelines(_request: &str) -> String {
    let mut reply = String::from("02");
    reply.push_str(&"0".repeat(36));
    let mut body = "0".repeat(114 + 580);
    body.replace_range(0..10, &japan_time_now());
    body.replace_range(11..12, "1");
    body.replace_range(41..42, "1");
    body.replace_range(114..115, "1");
    reply.push_str(&body);
    reply
}

/// The current time in Japan (UTC+9), `yymmddhhmm`.
fn japan_time_now() -> String {
    let seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
        + 9 * 3600;
    let (year, month, day) = civil_from_days(seconds / 86_400);
    let minutes = seconds % 86_400 / 60;
    format!(
        "{:02}{month:02}{day:02}{:02}{:02}",
        year % 100,
        minutes / 60,
        minutes % 60
    )
}

/// Year, month and day of a day count since 1970-01-01 (Howard Hinnant's algorithm).
fn civil_from_days(days: u64) -> (u64, u64, u64) {
    let z = days + 719_468;
    let era = z / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + u64::from(month <= 2);
    (year, month, day)
}

/// Subscriber registration.
///
/// The request: `11`, `20`, `2013`, 14 zeros, the subscriber number (8 digits), the password
/// on 8 digits, `08`, the date the player typed (`yyyymmdd`), `00000`.
///
/// The reply (102 digits, bank 3 `$9776`): `12`, a 36-digit header the cartridge keeps
/// (`$7261`) whose first four digits are the result code (`$A6DD` through `$60AA`: `0000` is
/// success, other codes are looked up in a table of the centre's messages), four 15-digit
/// records, four digits it sums into a check (`$978C`). Records 1 and
/// 2 may not both start `00`, nor records 3 and 4 (`$9AAC`): the meaning of the records is not
/// known yet, the first and the third are given `01`.
fn registration(_request: &str) -> String {
    let mut reply = String::from("12");
    reply.push_str(&"0".repeat(36));
    for record in 0..4 {
        let lead = if record % 2 == 0 { "01" } else { "00" };
        reply.push_str(lead);
        reply.push_str(&"0".repeat(13));
    }
    reply.push_str("0000");
    reply
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registration_is_accepted_shape() {
        let reply = answer("11202013000000000000001234567800001234081970010100000").unwrap();
        assert_eq!(reply.len(), 102);
        assert!(reply.starts_with("12"));
        assert_eq!(&reply[38..40], "01");
        assert_eq!(&reply[68..70], "01");
    }

    #[test]
    fn days_become_dates() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(10_957), (2000, 1, 1));
        assert_eq!(civil_from_days(20_800), (2026, 12, 13));
    }

    #[test]
    fn guidelines_have_their_shape() {
        let reply = answer("0100000000000000000000").unwrap();
        assert_eq!(reply.len(), 38 + 114 + 580);
        assert!(reply.starts_with("020000"));
        assert_eq!(&reply[152..153], "1");
    }

    #[test]
    fn a_session_answers_a_frame() {
        let mut session = JraPat.open();
        assert_eq!(session.connected(), Vec::new());
        let request = codec::frame("11202013000000000000001234567800001234081970010100000");
        let (first, rest) = request.split_at(10);
        assert_eq!(session.received(first), Vec::new());
        let replies = session.received(rest);
        assert_eq!(replies.len(), 1);
        let mut reader = FrameReader::default();
        let Message::Digits(digits) = reader.push(&replies[0].bytes).remove(0) else {
            panic!("garbled reply");
        };
        assert!(digits.starts_with("12"));
    }
}
