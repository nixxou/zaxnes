//! Built-in services: what answers a number on the server's side.
//!
//! A [`Service`] opens a [`Session`] per call. The session sees the call's bytes as the far end
//! of the modem would (what the cartridge's CPU2 sent, at 1200 bit/s), and answers bytes.

use std::time::Duration;

/// Bytes to send, and how long to wait before sending them (some far ends pace their blocks).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reply {
    pub delay: Duration,
    pub bytes: Vec<u8>,
}

impl Reply {
    /// Bytes sent at once.
    #[must_use]
    pub fn now(bytes: impl Into<Vec<u8>>) -> Self {
        Self {
            delay: Duration::ZERO,
            bytes: bytes.into(),
        }
    }
}

/// One call to a service.
pub trait Session: Send {
    /// What the service sends as soon as the call is up (Super Mario Club's far end sends
    /// `\r\nCOM\r\n`, which CPU2 waits for).
    fn connected(&mut self) -> Vec<Reply>;

    /// Bytes from the console; the replies to send.
    fn received(&mut self, bytes: &[u8]) -> Vec<Reply>;
}

/// A service a number can lead to.
pub trait Service: Send + Sync {
    /// Its identifier in the configuration (`"echo"`, `"smc"`...).
    fn id(&self) -> &'static str;

    /// A new call.
    fn open(&self) -> Box<dyn Session>;
}

/// The test service: sends the "COM" preamble, then sends back every byte it receives. With
/// FCNS-Messenger dialing it, what is typed comes back.
pub struct Echo;

struct EchoSession;

impl Session for EchoSession {
    fn connected(&mut self) -> Vec<Reply> {
        vec![Reply::now(b"\r\nCOM\r\n".to_vec())]
    }

    fn received(&mut self, bytes: &[u8]) -> Vec<Reply> {
        vec![Reply::now(bytes.to_vec())]
    }
}

impl Service for Echo {
    fn id(&self) -> &'static str {
        "echo"
    }

    fn open(&self) -> Box<dyn Session> {
        Box::new(EchoSession)
    }
}

/// Every built-in service, by identifier; Super Mario Club with the configuration's own site
/// when it names one.
///
/// # Errors
///
/// The configuration's site does not load.
pub fn built_in(config: &crate::ServerConfig) -> Result<Vec<Box<dyn Service>>, String> {
    let mut services: Vec<Box<dyn Service>> = vec![Box::new(Echo)];
    let smc = match &config.smc_site {
        Some(folder) => crate::smc::Smc::with_site(crate::smc::Site::from_folder(folder)?),
        None => crate::smc::Smc::new()?,
    };
    services.push(Box::new(smc));
    Ok(services)
}
