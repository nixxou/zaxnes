//! JRA-PAT, the Japan Racing Association's betting service (1988-), rebuilt from the
//! cartridge's own code (owner dump, rev 6). The protocol is in `docs/JRAPAT-PROTOCOL.md`;
//! what the centres serve, in `docs/JRAPAT-DATA.md`.
//!
//! The cartridge dials its centre and sends at once (no "COM" wait). The betting centre's
//! messages are digit strings ([`codec`]), the information centre's are text frames ([`info`]);
//! the first two digits of a message are its type.
//!
//! The centres answer from the player's race database ([`data`]) at a virtual date
//! ([`clock`]), with one account per subscriber ([`accounts`]). The requests carry no
//! subscriber number: a registration ties the caller's line (the number it gives, `ZFNS/1 DIAL n
//! FROM m`) to the subscriber, and later calls from that line use that account.

pub mod accounts;
pub mod clock;
pub mod codec;
pub mod data;
pub mod info;
mod replies;
pub mod text;

use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};

use super::{Reply, Service, Session};
use crate::JraPatConfig;
use accounts::Book;
use clock::{Clock, Moment};
use codec::{FrameReader, Message};
use data::{Date, RaceDb};

/// The JRA-PAT centres.
#[derive(Clone)]
pub struct JraPat {
    centre: Arc<Mutex<Centre>>,
}

/// What every call shares: the database, the clock, the accounts.
pub(crate) struct Centre {
    pub(crate) db: RaceDb,
    pub(crate) clock: Clock,
    /// The file of the accounts; `None`: they live in [`Centre::memory`] only.
    book_path: Option<PathBuf>,
    memory: Book,
    /// The configured start, as the book keeps it to resume.
    start: String,
    /// The yen a new account opens with.
    pub(crate) balance: u64,
}

impl Default for JraPat {
    fn default() -> Self {
        Self::new(&JraPatConfig::default())
    }
}

impl JraPat {
    /// The centres the configuration describes. A database that does not load leaves them
    /// without races (said on standard error); a book that does not load starts empty.
    #[must_use]
    pub fn new(config: &JraPatConfig) -> Self {
        let db = config
            .database
            .as_deref()
            .map_or_else(RaceDb::default, |folder| {
                RaceDb::load(folder).unwrap_or_else(|error| {
                    eprintln!("jrapat: {error}");
                    RaceDb::default()
                })
            });
        let book = config
            .book
            .as_deref()
            .map(|path| Book::load(path).unwrap_or_default())
            .unwrap_or_default();
        let start = Moment::parse(&config.start)
            .or_else(|| {
                db.days().first().map(|&date| Moment {
                    date,
                    minute: 9 * 60,
                })
            })
            .unwrap_or_else(japan_now);
        let start_text = start.to_string();
        // The same start as last time: go on from the virtual time reached.
        let from = if book.start == start_text {
            Moment::parse(&book.now)
                .filter(|now| *now > start)
                .unwrap_or(start)
        } else {
            start
        };
        let centre = Centre {
            db,
            clock: Clock::new(from, f64::from(config.speed.max(1))),
            book_path: config.book.clone(),
            memory: Book::default(),
            start: start_text,
            balance: config.balance,
        };
        Self {
            centre: Arc::new(Mutex::new(centre)),
        }
    }
}

impl Centre {
    /// Runs `change` on the accounts, as their file holds them now, and writes them back with
    /// the clock's time.
    fn with_book<T>(&mut self, change: impl FnOnce(&mut Self, &mut Book) -> T) -> T {
        let mut book = match &self.book_path {
            Some(path) => Book::load(path).unwrap_or_else(|error| {
                eprintln!("jrapat: {error}");
                Book::default()
            }),
            None => std::mem::take(&mut self.memory),
        };
        let out = change(self, &mut book);
        book.start.clone_from(&self.start);
        book.now = self.clock.now().to_string();
        match &self.book_path {
            Some(path) => {
                if let Err(error) = book.save(path) {
                    eprintln!("jrapat: {error}");
                }
            }
            None => self.memory = book,
        }
        out
    }
}

impl Service for JraPat {
    fn id(&self) -> &'static str {
        "jrapat"
    }

    fn open(&self) -> Box<dyn Session> {
        self.open_for(None)
    }

    fn open_for(&self, caller: Option<&str>) -> Box<dyn Session> {
        Box::new(JraPatSession {
            frame: Vec::new(),
            centre: Arc::clone(&self.centre),
            line: caller.unwrap_or_default().to_owned(),
        })
    }
}

struct JraPatSession {
    /// The frame being gathered, from its `$02` to its `$0D`.
    frame: Vec<u8>,
    centre: Arc<Mutex<Centre>>,
    /// The caller's own number (empty when it did not say).
    line: String,
}

impl Session for JraPatSession {
    fn connected(&mut self) -> Vec<Reply> {
        Vec::new()
    }

    fn received(&mut self, bytes: &[u8]) -> Vec<Reply> {
        let mut replies = Vec::new();
        for &byte in bytes {
            if self.frame.is_empty() && byte != codec::STX {
                continue;
            }
            self.frame.push(byte);
            if byte == codec::CR {
                if let Some(frame) = self.whole_frame() {
                    let mut centre = self.centre.lock().unwrap_or_else(PoisonError::into_inner);
                    replies.extend(answer_frame(&mut centre, &self.line, &frame).map(Reply::now));
                }
            } else if self.frame.len() > MAX_FRAME {
                self.frame.clear();
            }
        }
        replies
    }
}

/// The longest frame kept while gathering: the information centre's requests are short.
const MAX_FRAME: usize = 4096;

impl JraPatSession {
    /// The frame a `$0D` just ended, if it ends one. The betting centre's frames end with
    /// `>` and hold no `$02` but the first. The information centre's messages are bytes, `$02`
    /// and `$0D` among them (the bracket quinella's payouts carry a `$02`): its frame ends with
    /// `$03` and four hex digits, and starts at the `$02` whose checksum holds; any other
    /// `$0D` is inside a message.
    fn whole_frame(&mut self) -> Option<Vec<u8>> {
        let frame = &self.frame;
        let n = frame.len();
        let starts = || {
            frame
                .iter()
                .enumerate()
                .filter(|&(_, &b)| b == codec::STX)
                .map(|(at, _)| at)
        };
        if n >= 2 && frame[n - 2] == codec::END {
            let start = starts().next_back().unwrap_or(0);
            let whole = frame[start..].to_vec();
            self.frame.clear();
            return Some(whole);
        }
        let checked = n >= 6
            && frame[n - 6] == info::ETX
            && frame[n - 5..n - 1].iter().all(u8::is_ascii_hexdigit);
        if !checked {
            return None;
        }
        // A garbled information frame gets no answer: the cartridge sends it again.
        let whole = starts()
            .find(|&at| info::message(&frame[at..]).is_some())
            .map(|start| frame[start..].to_vec());
        self.frame.clear();
        whole
    }
}

/// The reply to a whole frame. The information centre's frames carry a `$03`, which the betting
/// centre's never do (its table has no `$03`).
fn answer_frame(centre: &mut Centre, line: &str, frame: &[u8]) -> Option<Vec<u8>> {
    if frame.contains(&info::ETX) {
        let request = info::message(frame)?;
        if std::env::var_os("JRAPAT_LOG").is_some() {
            eprintln!("jrapat info request {request:02X?}");
        }
        let mut reply = centre.with_book(|centre, book| {
            replies::settle(centre, book);
            replies::information(centre, request)
        })?;
        probe_info(&mut reply);
        if let Ok(body) = std::env::var("JRAPAT_INFO_BODY") {
            if reply.get(..2) == body.as_bytes().get(..2) {
                reply.truncate(38);
                reply.extend_from_slice(&body.as_bytes()[2..]);
            }
        }
        return Some(info::frame(&reply));
    }
    // The cartridge sends again when it hears nothing: a garbled frame gets no answer.
    match FrameReader::default().push(frame).pop()? {
        Message::Digits(digits) => {
            if std::env::var_os("JRAPAT_LOG").is_some() {
                eprintln!("jrapat betting request {digits}");
            }
            let mut reply = centre.with_book(|centre, book| {
                replies::settle(centre, book);
                replies::betting(centre, book, line, &digits)
            })?;
            probe_betting(&mut reply);
            Some(codec::frame(&reply))
        }
        Message::Garbled => None,
    }
}

/// `JRAPAT_PROBE="type@offset:digits;..."`: digits written over a betting reply's body, to map
/// its fields on screen.
fn probe_betting(reply: &mut String) {
    let Ok(probe) = std::env::var("JRAPAT_PROBE") else {
        return;
    };
    for part in probe.split(';') {
        let (kind, part) = part.split_once('@').unwrap_or(("", part));
        if !kind.is_empty() && !reply.starts_with(kind) {
            continue;
        }
        if let Some((at, digits)) = part.split_once(':') {
            let Ok(at) = at.parse::<usize>() else {
                continue;
            };
            if reply.len() >= 38 + at + digits.len() {
                reply.replace_range(38 + at..38 + at + digits.len(), digits);
            }
        }
    }
}

/// `JRAPAT_INFO_PROBE="offset:text"` and `JRAPAT_INFO_HEX="offset:hex;..."`: bytes written over
/// an information reply's body, to map its fields on screen.
fn probe_info(reply: &mut [u8]) {
    let mut put = |at: usize, bytes: &[u8]| {
        if let Some(target) = reply.get_mut(38 + at..38 + at + bytes.len()) {
            target.copy_from_slice(bytes);
        }
    };
    if let Ok(probe) = std::env::var("JRAPAT_INFO_PROBE") {
        if let Some((at, text)) = probe.split_once(':') {
            if let Ok(at) = at.parse() {
                put(at, text.as_bytes());
            }
        }
    }
    if let Ok(probe) = std::env::var("JRAPAT_INFO_HEX") {
        for part in probe.split(';') {
            let Some((at, hex)) = part.split_once(':') else {
                continue;
            };
            let bytes: Option<Vec<u8>> = hex
                .as_bytes()
                .chunks(2)
                .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).ok()?, 16).ok())
                .collect();
            if let (Ok(at), Some(bytes)) = (at.parse(), bytes) {
                put(at, &bytes);
            }
        }
    }
}

/// The time in Japan now (UTC+9), the clock's start when nothing else gives one.
fn japan_now() -> Moment {
    let seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
        + 9 * 3600;
    Moment {
        date: Date::from_days(i64::try_from(seconds / 86_400).unwrap_or(0)),
        minute: u16::try_from(seconds % 86_400 / 60).unwrap_or(0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_session_answers_a_frame() {
        let mut session = JraPat::default().open();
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

    #[test]
    fn an_information_frame_may_hold_stx_and_cr() {
        let mut session = JraPat::default().open();
        // The bracket quinella's payouts: its bet type is `$02`, and a `$0D` field.
        let mut message = b"33".to_vec();
        message.extend_from_slice(&[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x30, 0, 0, 0, 0, 0, 0x02]);
        message.extend_from_slice(&[0, 0x0D, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x21, 0x23, 0x18]);
        message.extend_from_slice(&[0x13, 0x32, 0x32, 0x2F, 0x30, 0x31, 0x32, 0x32, 0x33, 0x36]);
        let frame = info::frame(&message);
        let mut replies = session.received(&[0x02, 0x41]);
        replies.extend(session.received(&frame));
        assert_eq!(replies.len(), 1);
        let reply = info::message(&replies[0].bytes).unwrap();
        assert!(reply.starts_with(b"37"));
    }
}
