//! Built-in services: what answers a number on the server's side, one module per service.
//!
//! A [`Service`] opens a [`Session`] per call. The session sees the call's bytes as the far end
//! of the modem would (what the cartridge's CPU2 sent, at 1200 bit/s), and answers bytes.
//!
//! **Adding a service** (one per cartridge: JRA-PAT, a Famicom Trade broker...): a module
//! `services/<id>/` with a type implementing [`Service`] (its `id` is what the numbers of the
//! configuration name) and a [`Session`] per call; one line in [`built_in`]; a test that replays
//! the cartridge's requests. The cartridge's own code is the specification: what it sends, and
//! what it checks in the replies.

pub mod echo;
pub mod jrapat;
pub mod smc;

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

    /// A new call from the caller's own number, when the caller said it (`ZFNS/1 DIAL n FROM
    /// m`): services that keep accounts per line tell their callers apart with it.
    fn open_for(&self, caller: Option<&str>) -> Box<dyn Session> {
        let _ = caller;
        self.open()
    }
}

/// Every built-in service, by identifier; Super Mario Club with the configuration's own site
/// when it names one.
///
/// The service a Famicom Network System cartridge calls, by the CRC-32 of its PRG ROM: what a
/// server run beside the game answers whatever number the cartridge dials. `None` for a
/// cartridge no service is rebuilt for.
#[must_use]
pub const fn for_cartridge(prg_crc: u32) -> Option<&'static str> {
    match prg_crc {
        // JRA-PAT rev 6, and its English translation built as a ROM (the hack pack leaves the
        // original's PRG as it is).
        0xE4F4_FAFA | 0x071C_DA52 => Some("jrapat"),
        // Super Mario Club, and its English translation built as a ROM (the pack leaves the
        // original's PRG as it is).
        0x28AF_8896 | 0x971D_1D61 => Some("smc"),
        _ => None,
    }
}

/// Lot SMC-LIVE: the file Super Mario Club's live pages are kept in.
#[must_use]
pub fn smc_cache(config: &crate::ServerConfig) -> std::path::PathBuf {
    config
        .smc_cache
        .clone()
        .unwrap_or_else(|| std::env::temp_dir().join("zaxnes-smc-live.json"))
}

/// # Errors
///
/// The configuration's site does not load.
pub fn built_in(config: &crate::ServerConfig) -> Result<Vec<Box<dyn Service>>, String> {
    let mut services: Vec<Box<dyn Service>> = vec![
        Box::new(echo::Echo),
        Box::new(jrapat::JraPat::new(&config.jrapat)),
    ];
    let smc = if config.smc_live {
        let base = match &config.smc_site {
            Some(folder) => smc::Site::folder_files(folder)?,
            None => smc::Site::built_in_files(),
        };
        smc::Smc::live(base, smc_cache(config), true)?
    } else {
        match &config.smc_site {
            Some(folder) => smc::Smc::with_site(smc::Site::from_folder(folder)?),
            None => smc::Smc::new()?,
        }
    };
    services.push(Box::new(smc));
    Ok(services)
}
