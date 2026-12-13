//! What a server serves: where it listens and which number leads to which service.

use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::link::{normalize, DEFAULT_PORT};

/// A server's configuration, kept as JSON (the standalone server's `--config` file, and the
/// "Network server" settings of Zaxnes).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ServerConfig {
    /// The address and port to listen on: `0.0.0.0:7451` for everyone, `127.0.0.1:7451` for
    /// this machine only.
    pub listen: String,
    /// Who may call: address ranges, `local` (this machine), `lan` (and the private networks)
    /// or `*` (everyone); see [`crate::allow`]. Only this machine by default.
    pub allowed: String,
    /// Number dialed -> service identifier (`"echo"`, `"smc"`...). A number not listed rings
    /// a console waiting on it, if console-to-console calls are allowed.
    pub numbers: BTreeMap<String, String>,
    /// Whether consoles may wait for calls (`ZFNS/1 ANSWER`) and be called by others.
    pub console_calls: bool,
    /// The service a number not listed and not waited on leads to, if any (`*` in the
    /// numbers of the Network tab). Super Mario Club by default: the number its cartridge
    /// dials is in the cartridge.
    pub fallback: Option<String>,
    /// A folder laid out like `smc-site` (`site.json`, `games.json`, `publishers.json`,
    /// `stores.json`, `pages/`) whose content Super Mario Club serves instead of the built-in
    /// one.
    pub smc_site: Option<std::path::PathBuf>,
    /// Lot SMC-LIVE: whether Super Mario Club serves Nintendo's current games and news (from
    /// nintendo.com, kept in `smc_cache`) instead of its own invented 1991 pages.
    pub smc_live: bool,
    /// The file the live pages are kept in; the system's temporary folder when `None`.
    pub smc_cache: Option<std::path::PathBuf>,
    /// The JRA-PAT centres (`jrapat`): their race database, accounts and virtual clock.
    pub jrapat: JraPatConfig,
}

/// What the `jrapat` service plays: see `docs/JRAPAT-DATA.md`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct JraPatConfig {
    /// The folder of the race database's CSV files; no races without one.
    pub database: Option<std::path::PathBuf>,
    /// The JSON file of the accounts and the clock; kept in memory only without one.
    pub book: Option<std::path::PathBuf>,
    /// The virtual date and time the clock starts at, `yyyy-mm-dd hh:mm`; empty: the
    /// database's first race day, 09:00.
    pub start: String,
    /// Virtual minutes per real minute.
    pub speed: u32,
    /// The yen a new account opens with (and its daily bet limit).
    pub balance: u64,
}

impl Default for JraPatConfig {
    fn default() -> Self {
        Self {
            database: None,
            book: None,
            start: String::new(),
            speed: 1,
            balance: 100_000,
        }
    }
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            listen: format!("0.0.0.0:{DEFAULT_PORT}"),
            allowed: "local".to_owned(),
            numbers: BTreeMap::from([("0000".to_owned(), "echo".to_owned())]),
            console_calls: true,
            fallback: Some("smc".to_owned()),
            smc_site: None,
            smc_live: false,
            smc_cache: None,
            jrapat: JraPatConfig::default(),
        }
    }
}

impl ServerConfig {
    /// The service a dialed number leads to, if any.
    #[must_use]
    pub fn service_for(&self, number: &str) -> Option<&str> {
        let number = normalize(number);
        self.numbers
            .iter()
            .find(|(listed, _)| listed.as_str() != "*" && normalize(listed) == number)
            .map(|(_, service)| service.as_str())
    }

    /// The service for any other number: [`ServerConfig::fallback`], or a `*` entry of the
    /// numbers.
    #[must_use]
    pub fn fallback_service(&self) -> Option<&str> {
        self.fallback
            .as_deref()
            .or_else(|| self.numbers.get("*").map(String::as_str))
    }

    /// Reads a configuration file.
    ///
    /// # Errors
    ///
    /// The file cannot be read or is not a configuration.
    pub fn load(path: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
    }

    /// The configuration as pretty JSON.
    #[must_use]
    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }
}
