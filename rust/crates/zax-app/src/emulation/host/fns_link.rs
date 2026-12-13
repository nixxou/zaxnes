//! Lot FNS-MODEM: the Famicom Network System's modem connected to the world, and the server
//! Zaxnes can run for it.
//!
//! Once a tick, with the core between two frames: what the modem asks (dial, answer, hang up)
//! opens or closes a [`LinkClient`] to the server the settings name, the bytes it sent go out,
//! and what the client heard goes back in as line events and received bytes. The built-in
//! server ([`Server`]) follows its settings: started, restarted or stopped as they change.

use std::sync::Arc;

use zax_fns_server::services::jrapat::accounts::Book;
use zax_fns_server::services::jrapat::data::RaceDb;
use zax_fns_server::{
    ClientEvent, JraPatConfig, LinkClient, Server, ServerConfig, Verdict, DEFAULT_PORT,
};
use zax_nes::cartridges::mappers::{LineEvent, LineRequest};
use zax_settings::catalogue::SettingId;

use super::{EmulationHost, GameCatalog, GameView};
use crate::ui::{keys, strings};

/// What the modem's call is doing, for the Network tab.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
enum CallState {
    #[default]
    Idle,
    Calling(String),
    Waiting(String),
    Connected,
}

/// The modem's connection and the built-in server.
#[derive(Default)]
pub(crate) struct FnsLink {
    client: Option<LinkClient>,
    call: CallState,
    server: Option<Server>,
    /// The configuration the server runs with (or failed with), to see a change.
    server_config: Option<ServerConfig>,
    server_error: Option<String>,
    /// The JRA-PAT race database last summed up, by the folder it was read from.
    jrapat_database: Option<(String, Result<Option<JraPatDatabase>, String>)>,
    /// Lot SMC-LIVE: the fetch the Super Mario Club page started, its last error, and the
    /// summary of the cache file by its modification time.
    smc_fetch: Option<std::thread::JoinHandle<Result<(), String>>>,
    smc_error: Option<String>,
    smc_summary: Option<(std::time::SystemTime, SmcLive)>,
}

/// Lot SMC-LIVE: what the Super Mario Club page says of the live pages.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SmcLive {
    /// When they were fetched (`yyyy-mm-dd hh:mm` UTC), empty before the first fetch.
    pub fetched: String,
    pub upcoming: usize,
    pub recent: usize,
    pub news: usize,
    /// A fetch is running.
    pub fetching: bool,
    /// The last fetch's error, if it failed.
    pub error: Option<String>,
}

/// What the JRA-PAT tab says of the race database.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JraPatDatabase {
    pub days: usize,
    pub races: usize,
    pub first: String,
    pub last: String,
}

/// The file of the JRA-PAT accounts, in the user data.
const JRAPAT_BOOK: &str = "fns/jrapat-book.json";

/// Lot SMC-LIVE: the file Super Mario Club's live pages are kept in, in the user data.
const SMC_LIVE_CACHE: &str = "fns/smc-live.json";

/// `yyyy-mm-dd hh:mm` (UTC) of seconds since 1970.
fn utc_minute(seconds: u64) -> String {
    let days = seconds / 86_400;
    let minute = seconds % 86_400 / 60;
    // Howard Hinnant's `civil_from_days`.
    let z = i64::try_from(days).unwrap_or(0) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!(
        "{y:04}-{m:02}-{d:02} {:02}:{:02} UTC",
        minute / 60,
        minute % 60
    )
}

/// `number=service` pairs separated by `;` (or new lines), as the Network tab keeps them.
fn parse_numbers(text: &str) -> std::collections::BTreeMap<String, String> {
    text.split([';', '\n'])
        .filter_map(|pair| {
            let (number, service) = pair.split_once('=')?;
            let (number, service) = (number.trim(), service.trim());
            (!number.is_empty() && !service.is_empty())
                .then(|| (number.to_owned(), service.to_owned()))
        })
        .collect()
}

impl<C: GameCatalog, V: GameView> EmulationHost<C, V> {
    /// Whether the game loaded has the Famicom Network System's modem: no savestate, no
    /// rollback for it (owner request), its line being a real connection.
    pub(super) fn has_fns_game(&self) -> bool {
        self.session
            .as_ref()
            .and_then(|session| session.core().zaxnes())
            .is_some_and(zax_nes::NesCore::is_fns)
    }

    fn wanted_server_config(&self) -> Option<ServerConfig> {
        let on = |id| self.settings.get(id).as_bool();
        if !on(SettingId::NetServerEnabled)
            || (on(SettingId::NetServerOnlyFns) && !self.has_fns_game())
        {
            return None;
        }
        let text = |id| self.settings.get(id).as_text().trim().to_owned();
        let site = text(SettingId::NetSmcSite);
        let listen = self
            .settings
            .get(SettingId::NetServerListen)
            .as_text()
            .trim()
            .to_owned();
        Some(ServerConfig {
            listen: if listen.is_empty() {
                format!("127.0.0.1:{DEFAULT_PORT}")
            } else {
                listen
            },
            allowed: if on(SettingId::NetServerRestrict) {
                text(SettingId::NetServerAllowed)
            } else {
                "*".to_owned()
            },
            numbers: self.wanted_numbers(),
            console_calls: self
                .settings
                .get(SettingId::NetServerConsoleCalls)
                .as_bool(),
            // Beside the game, any number leads to its service (Super Mario Club for a
            // cartridge none is rebuilt for); the numbers are for other programs calling.
            fallback: on(SettingId::NetServerAnyNumber).then(|| {
                self.session
                    .as_ref()
                    .and_then(|session| session.core().zaxnes())
                    .and_then(zax_nes::NesCore::fns_prg_crc)
                    .and_then(zax_fns_server::services::for_cartridge)
                    .unwrap_or("smc")
                    .to_owned()
            }),
            smc_site: (!site.is_empty()).then(|| site.into()),
            smc_live: on(SettingId::NetSmcLive),
            smc_cache: Some(self.paths.root.join(SMC_LIVE_CACHE)),
            jrapat: self.wanted_jrapat_config(),
        })
    }

    /// The numbers: each service's own (its page), then the other numbers of the General page.
    fn wanted_numbers(&self) -> std::collections::BTreeMap<String, String> {
        let mut numbers = std::collections::BTreeMap::new();
        for (id, service) in [
            (SettingId::NetJrapatNumber, "jrapat"),
            (SettingId::NetSmcNumber, "smc"),
        ] {
            let number = self.settings.get(id).as_text().trim().to_owned();
            if !number.is_empty() {
                numbers.insert(number, service.to_owned());
            }
        }
        numbers.extend(parse_numbers(
            self.settings.get(SettingId::NetServerNumbers).as_text(),
        ));
        numbers
    }

    /// The `jrapat` service's part of the server configuration, from the JRA-PAT tab.
    fn wanted_jrapat_config(&self) -> JraPatConfig {
        let text = |id| self.settings.get(id).as_text().trim().to_owned();
        let database = text(SettingId::NetJrapatDatabase);
        JraPatConfig {
            database: (!database.is_empty()).then(|| database.into()),
            book: Some(self.paths.root.join(JRAPAT_BOOK)),
            start: text(SettingId::NetJrapatStart),
            speed: text(SettingId::NetJrapatSpeed).parse().unwrap_or(1),
            balance: text(SettingId::NetJrapatBalance).parse().unwrap_or(100_000),
        }
    }

    /// Lot FNS-MODEM: the JRA-PAT tab's summary of the race database its folder names, read
    /// again only when the folder changes. `None` when no folder is named.
    ///
    /// # Errors
    ///
    /// The database does not load.
    pub fn jrapat_database_summary(&mut self) -> Result<Option<JraPatDatabase>, String> {
        let folder = self
            .settings
            .get(SettingId::NetJrapatDatabase)
            .as_text()
            .trim()
            .to_owned();
        if let Some((read, summary)) = &self.fns.jrapat_database {
            if *read == folder {
                return summary.clone();
            }
        }
        let summary = if folder.is_empty() {
            Ok(None)
        } else {
            RaceDb::load(std::path::Path::new(&folder)).map(|db| {
                let days = db.days();
                Some(JraPatDatabase {
                    days: days.len(),
                    races: db.races.len(),
                    first: days.first().map(ToString::to_string).unwrap_or_default(),
                    last: days.last().map(ToString::to_string).unwrap_or_default(),
                })
            })
        };
        self.fns.jrapat_database = Some((folder, summary.clone()));
        summary
    }

    /// Lot SMC-LIVE: the state of Super Mario Club's live pages, for its page: the cache
    /// file read again only when it changes, the page's fetch collected once it ends.
    pub fn smc_live(&mut self) -> SmcLive {
        if self
            .fns
            .smc_fetch
            .as_ref()
            .is_some_and(std::thread::JoinHandle::is_finished)
        {
            if let Some(fetch) = self.fns.smc_fetch.take() {
                self.fns.smc_error = match fetch.join() {
                    Ok(Ok(())) => None,
                    Ok(Err(error)) => Some(error),
                    Err(_) => Some("the fetch stopped".to_owned()),
                };
            }
        }
        let path = self.paths.root.join(SMC_LIVE_CACHE);
        let mut summary = match std::fs::metadata(&path).and_then(|m| m.modified()) {
            Ok(modified) => match &self.fns.smc_summary {
                Some((read, summary)) if *read == modified => summary.clone(),
                _ => {
                    let summary = zax_fns_server::services::smc::live::LiveData::load(&path)
                        .map(|data| SmcLive {
                            fetched: utc_minute(data.fetched),
                            upcoming: data.upcoming.len(),
                            recent: data.recent.len(),
                            news: data.news.len(),
                            ..SmcLive::default()
                        })
                        .unwrap_or_default();
                    self.fns.smc_summary = Some((modified, summary.clone()));
                    summary
                }
            },
            Err(_) => SmcLive::default(),
        };
        summary.fetching = self.fns.smc_fetch.is_some();
        summary.error.clone_from(&self.fns.smc_error);
        summary
    }

    /// Lot SMC-LIVE: fetches Super Mario Club's live pages now, in the background (the page's
    /// Refresh); a running server takes them at its next call.
    pub fn refresh_smc_live(&mut self) {
        if self.fns.smc_fetch.is_some() {
            return;
        }
        let path = self.paths.root.join(SMC_LIVE_CACHE);
        self.fns.smc_error = None;
        self.fns.smc_fetch = std::thread::Builder::new()
            .name("smc-live-refresh".into())
            .spawn(move || zax_fns_server::services::smc::live::fetch()?.save(&path))
            .ok();
    }

    /// Lot FNS-MODEM: the JRA-PAT accounts as their file holds them now (empty when it cannot
    /// be read).
    #[must_use]
    pub fn jrapat_book(&self) -> Book {
        Book::load(&self.paths.root.join(JRAPAT_BOOK)).unwrap_or_default()
    }

    /// Lot FNS-MODEM: writes the JRA-PAT accounts back (the tab's credit, reset, delete).
    pub fn save_jrapat_book(&self, book: &Book) {
        if let Err(error) = book.save(&self.paths.root.join(JRAPAT_BOOK)) {
            (self.log)(&format!("JRA-PAT accounts: {error}"));
        }
    }

    /// Starts, restarts or stops the built-in server when its settings changed.
    fn follow_fns_server(&mut self) {
        let wanted = self.wanted_server_config();
        if wanted == self.fns.server_config {
            return;
        }
        self.fns.server = None;
        self.fns.server_error = None;
        if let Some(config) = &wanted {
            // The server's own lines (calls taken, refused, services' errors) go to the log.
            let log = Arc::new(|line: &str| eprintln!("FNS server: {line}"));
            match Server::start(config.clone(), log) {
                Ok(server) => self.fns.server = Some(server),
                Err(error) => self.fns.server_error = Some(error.to_string()),
            }
        }
        self.fns.server_config = wanted;
    }

    /// Where the modem dials: the address the settings name, or the built-in server's.
    fn modem_server_address(&self) -> String {
        let named = self
            .settings
            .get(SettingId::NetModemServer)
            .as_text()
            .trim()
            .to_owned();
        if !named.is_empty() {
            return if named.contains(':') {
                named
            } else {
                format!("{named}:{DEFAULT_PORT}")
            };
        }
        self.fns.server.as_ref().map_or_else(
            || format!("127.0.0.1:{DEFAULT_PORT}"),
            |server| format!("127.0.0.1:{}", server.address().port()),
        )
    }

    /// Lot FNS-MODEM: the built-in server's state for the Network tab: its address, `None`
    /// when it does not run, the reason when it cannot.
    ///
    /// # Errors
    ///
    /// The server could not listen on the address its settings name.
    pub fn fns_server_status(&self) -> Result<Option<String>, String> {
        if let Some(error) = &self.fns.server_error {
            return Err(error.clone());
        }
        Ok(self.fns.server.as_ref().map(|s| s.address().to_string()))
    }

    /// Lot FNS-MODEM: what the modem's call is doing, `None` when the game has no modem.
    #[must_use]
    pub fn fns_modem_state(&self) -> Option<String> {
        if !self.has_fns_game() {
            return None;
        }
        Some(match &self.fns.call {
            CallState::Idle => strings::get(keys::NET_MODEM_IDLE),
            CallState::Calling(number) => {
                strings::format(&strings::get(keys::NET_MODEM_CALLING), &[number])
            }
            CallState::Waiting(number) => {
                strings::format(&strings::get(keys::NET_MODEM_WAITING), &[number])
            }
            CallState::Connected => strings::get(keys::NET_MODEM_CONNECTED),
        })
    }

    /// Lot FNS-MODEM: once a tick, between frames.
    pub(super) fn advance_fns_link(&mut self) {
        self.follow_fns_server();
        let address = self.modem_server_address();
        let own_number = self
            .settings
            .get(SettingId::NetModemNumber)
            .as_text()
            .to_owned();
        let Some(modem) = self
            .session
            .as_mut()
            .and_then(|session| session.core_mut().zaxnes_mut())
            .and_then(zax_nes::NesCore::fns_modem)
        else {
            if self.fns.client.take().is_some() {
                self.fns.call = CallState::Idle;
            }
            return;
        };
        for request in modem.take_requests() {
            match request {
                LineRequest::Dial(number) => {
                    (self.log)(&format!("FNS modem: dials {number} at {address}"));
                    self.fns.client = Some(LinkClient::dial_from(&address, &number, &own_number));
                    self.fns.call = CallState::Calling(number);
                }
                LineRequest::Answer => {
                    self.fns.client = Some(LinkClient::answer(&address, &own_number));
                    self.fns.call = CallState::Waiting(own_number.clone());
                }
                LineRequest::HangUp => {
                    self.fns.client = None;
                    self.fns.call = CallState::Idle;
                }
            }
        }
        let Some(client) = self.fns.client.as_mut() else {
            return;
        };
        client.send(&modem.take_tx());
        for event in client.poll() {
            match event {
                ClientEvent::Connected => {
                    (self.log)("FNS modem: connected");
                    self.fns.call = CallState::Connected;
                    modem.line_event(LineEvent::Connected);
                }
                ClientEvent::Data(bytes) => modem.push_rx(&bytes),
                ClientEvent::Failed(verdict) => {
                    // The connection statuses of CPU2: $09 busy, $0D no answer, $0E a line or
                    // server problem.
                    let status = match verdict {
                        Some(Verdict::Busy) => 0x09,
                        Some(Verdict::NoAnswer) => 0x0D,
                        _ => 0x0E,
                    };
                    (self.log)(&format!("FNS modem: the call failed ({verdict:?})"));
                    modem.line_event(LineEvent::Failed(status));
                    self.fns.call = CallState::Idle;
                }
                ClientEvent::Closed => {
                    (self.log)("FNS modem: the far end hung up");
                    modem.line_event(LineEvent::Closed);
                    self.fns.call = CallState::Idle;
                }
            }
        }
        if self.fns.call == CallState::Idle {
            self.fns.client = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::parse_numbers;

    #[test]
    fn numbers_are_pairs() {
        let numbers = parse_numbers("0000=echo; 0570-00=smc;broken; =x\n1=y");
        assert_eq!(Some(&"echo".to_owned()), numbers.get("0000"));
        assert_eq!(Some(&"smc".to_owned()), numbers.get("0570-00"));
        assert_eq!(Some(&"y".to_owned()), numbers.get("1"));
        assert_eq!(3, numbers.len());
    }
}
