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
        "11" => Some(registration(request)),
        _ => None,
    }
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
