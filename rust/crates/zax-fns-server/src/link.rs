//! The link protocol between Zaxnes (a console's modem) and a server.
//!
//! One TCP connection is one call. The caller sends a greeting line, the server answers with a
//! verdict line, then the connection carries the call's bytes both ways, raw, until either
//! side closes it (the hang-up):
//!
//! ```text
//! caller:  ZFNS/1 DIAL 0570001234\n        ZFNS/1 ANSWER 0312345678\n
//!          ZFNS/1 DIAL 0570001234 FROM 1234\n  (the caller's own number, for services that
//!                                              keep accounts per line)
//! server:  CONNECT\n | BUSY\n | NO ANSWER\n RING\n (when a call comes), or BUSY\n
//! ```
//!
//! Lines end with `\n` (a `\r` before it is ignored) and are at most [`MAX_LINE`] bytes.

use std::io::{self, Read};

/// The port a server listens on when nothing else is said.
pub const DEFAULT_PORT: u16 = 7451;

/// The longest greeting or verdict line.
pub const MAX_LINE: usize = 128;

/// What a caller asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Greeting {
    /// A call to this number.
    Dial(String),
    /// A call to this number from the caller's own number.
    DialFrom(String, String),
    /// Waiting for a call to this number.
    Answer(String),
}

/// What the server says of a greeting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// The number answered: the call's bytes follow.
    Connect,
    /// A call came in for the number waited on: the call's bytes follow.
    Ring,
    /// The number is in a call, or someone already waits on it.
    Busy,
    /// Nothing answers that number.
    NoAnswer,
}

/// Keeps the digits and `*#ABC` of a dialed number, what a modem would send down the line.
#[must_use]
pub fn normalize(number: &str) -> String {
    number
        .chars()
        .filter(|c| c.is_ascii_digit() || matches!(c, '*' | '#' | 'A' | 'B' | 'C'))
        .collect()
}

impl Greeting {
    /// The line to send, `\n` included.
    #[must_use]
    pub fn line(&self) -> String {
        match self {
            Self::Dial(number) => format!("ZFNS/1 DIAL {}\n", normalize(number)),
            Self::DialFrom(number, from) => {
                format!("ZFNS/1 DIAL {} FROM {}\n", normalize(number), normalize(from))
            }
            Self::Answer(number) => format!("ZFNS/1 ANSWER {}\n", normalize(number)),
        }
    }

    /// Reads a greeting line.
    ///
    /// # Errors
    ///
    /// An I/O error, or a line that is not a greeting.
    pub fn parse(line: &str) -> Result<Self, String> {
        let mut words = line.split_whitespace();
        if words.next() != Some("ZFNS/1") {
            return Err(format!("not a ZFNS/1 greeting: {line:?}"));
        }
        let verb = words.next().unwrap_or_default();
        let number = normalize(words.next().unwrap_or_default());
        if number.is_empty() {
            return Err("no number".into());
        }
        let from = match (words.next(), words.next()) {
            (Some("FROM"), Some(from)) => Some(normalize(from)).filter(|f| !f.is_empty()),
            _ => None,
        };
        match verb {
            "DIAL" => Ok(from.map_or_else(|| Self::Dial(number.clone()), |f| Self::DialFrom(number.clone(), f))),
            "ANSWER" => Ok(Self::Answer(number)),
            other => Err(format!("unknown verb {other:?}")),
        }
    }
}

impl Verdict {
    /// The line to send, `\n` included.
    #[must_use]
    pub const fn line(self) -> &'static str {
        match self {
            Self::Connect => "CONNECT\n",
            Self::Ring => "RING\n",
            Self::Busy => "BUSY\n",
            Self::NoAnswer => "NO ANSWER\n",
        }
    }

    /// Reads a verdict line.
    ///
    /// # Errors
    ///
    /// A line that is not a verdict.
    pub fn parse(line: &str) -> Result<Self, String> {
        match line.trim() {
            "CONNECT" => Ok(Self::Connect),
            "RING" => Ok(Self::Ring),
            "BUSY" => Ok(Self::Busy),
            "NO ANSWER" => Ok(Self::NoAnswer),
            other => Err(format!("not a verdict: {other:?}")),
        }
    }
}

/// Reads one line, byte by byte so that nothing of the call's data after it is consumed.
///
/// # Errors
///
/// An I/O error, a connection closed before the line ended, or a line too long.
pub fn read_line(stream: &mut impl Read) -> io::Result<String> {
    let mut line = Vec::new();
    let mut byte = [0];
    loop {
        if stream.read(&mut byte)? == 0 {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "closed before the line ended",
            ));
        }
        match byte[0] {
            b'\n' => break,
            b'\r' => {}
            other => line.push(other),
        }
        if line.len() > MAX_LINE {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "line too long"));
        }
    }
    String::from_utf8(line).map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "not UTF-8"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greetings_round_trip() {
        for greeting in [
            Greeting::Dial("0570-00-1234".into()),
            Greeting::Answer("#12".into()),
        ] {
            let line = greeting.line();
            let parsed = Greeting::parse(line.trim_end()).unwrap_or(Greeting::Dial(String::new()));
            assert_eq!(
                normalize(match &greeting {
                    Greeting::Dial(n) | Greeting::Answer(n) | Greeting::DialFrom(n, _) => n,
                }),
                match parsed {
                    Greeting::Dial(n) | Greeting::Answer(n) | Greeting::DialFrom(n, _) => n,
                }
            );
        }
        assert_eq!(
            Greeting::parse(Greeting::DialFrom("03-1".into(), "12 34".into()).line().trim_end()),
            Ok(Greeting::DialFrom("031".into(), "1234".into()))
        );
        assert!(Greeting::parse("HELLO").is_err());
        assert!(Greeting::parse("ZFNS/1 DIAL").is_err());
    }

    #[test]
    fn verdicts_round_trip() {
        for verdict in [
            Verdict::Connect,
            Verdict::Ring,
            Verdict::Busy,
            Verdict::NoAnswer,
        ] {
            assert_eq!(Ok(verdict), Verdict::parse(verdict.line()));
        }
    }

    #[test]
    fn a_line_leaves_the_data_after_it() {
        let mut input: &[u8] = b"CONNECT\r\n\x03data";
        assert_eq!("CONNECT", read_line(&mut input).unwrap_or_default());
        assert_eq!(b"\x03data", input);
    }
}
