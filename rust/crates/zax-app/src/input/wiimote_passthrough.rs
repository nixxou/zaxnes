//! The Wii Remotes' Bluetooth passthrough as the program runs it (lot WIIMOTE, W4): what the
//! player set (the adapter, whether it is on, the file shared with Dolphin), the pairings kept,
//! and what follows them from frame to frame: the adapter opened or let go, the pairings saved
//! when a remote is paired, the driver put on or taken off the adapter.

use std::sync::mpsc::{channel, Receiver};

use serde_json::{Map, Value};
use zax_platform::input::wiimote::passthrough::link_keys::{self, Address, LinkKey};
use zax_platform::input::wiimote::passthrough::{driver, AdapterInfo, Pairings};
use zax_platform::input::GamepadHub;

/// What the player set, and the pairings.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PassthroughConfig {
    /// Whether the adapter is taken by the program.
    pub enabled: bool,
    /// The adapter, `vvvv:pppp`; empty: none chosen.
    pub adapter: String,
    /// Dolphin's configuration file whose pairings are shared; empty: the program's own.
    pub dolphin_ini: String,
    /// The pairings kept by the program.
    pub keys: Pairings,
    /// Not the adapter's: whether the program keeps looking for Wii Remotes to link with
    /// Windows' own Bluetooth (`wiimote_pairing`), kept here with the other Wii Remote settings.
    pub system_search: bool,
    /// Not the adapter's either: how a Wii Remote without an extension is held.
    pub hold: zax_platform::input::wiimote::device::Hold,
    /// Whether the Wii Remotes connected to Windows' Bluetooth are left on when the program
    /// closes; they are turned off otherwise.
    pub keep_on_exit: bool,
}

impl PassthroughConfig {
    /// The settings of `node`; anything missing or wrong keeps its default.
    #[must_use]
    pub fn read(node: &Value) -> Self {
        let text = |name: &str| {
            node.get(name)
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned()
        };
        Self {
            enabled: node.get("enabled").and_then(Value::as_bool) == Some(true),
            adapter: text("adapter"),
            dolphin_ini: text("dolphinIni"),
            keys: link_keys::parse_entry(&text("linkKeys")),
            system_search: node.get("systemSearch").and_then(Value::as_bool) == Some(true),
            hold: zax_platform::input::wiimote::device::Hold::from_key(&text("remoteHold")),
            keep_on_exit: node.get("keepOnExit").and_then(Value::as_bool) == Some(true),
        }
    }

    /// The settings as they are kept.
    #[must_use]
    pub fn write(&self) -> Value {
        let mut node = Map::new();
        node.insert("enabled".to_owned(), self.enabled.into());
        node.insert("adapter".to_owned(), self.adapter.clone().into());
        node.insert("systemSearch".to_owned(), self.system_search.into());
        node.insert("remoteHold".to_owned(), self.hold.key().into());
        node.insert("keepOnExit".to_owned(), self.keep_on_exit.into());
        node.insert("dolphinIni".to_owned(), self.dolphin_ini.clone().into());
        node.insert(
            "linkKeys".to_owned(),
            link_keys::write_entry(&self.keys).into(),
        );
        Value::Object(node)
    }

    /// The adapter chosen, as the hub opens it.
    #[must_use]
    pub fn adapter_info(&self) -> Option<AdapterInfo> {
        let (vendor, product) = driver::parse_ids(&self.adapter)?;
        Some(AdapterInfo {
            vendor,
            product,
            name: self.adapter.clone(),
            driver: None,
        })
    }

    /// The pairings the adapter starts with: Dolphin's when its file is shared and can be read,
    /// with the program's own for the remotes Dolphin does not know.
    #[must_use]
    pub fn starting_keys(&self) -> Pairings {
        let mut keys = self.keys.clone();
        if let Some(theirs) = self.read_dolphin() {
            for (address, key) in theirs {
                link_keys::remember(&mut keys, address, key);
            }
        }
        keys
    }

    fn read_dolphin(&self) -> Option<Pairings> {
        if self.dolphin_ini.is_empty() {
            return None;
        }
        let ini = std::fs::read_to_string(&self.dolphin_ini).ok()?;
        Some(link_keys::read_dolphin(&ini))
    }

    /// Writes `keys` into Dolphin's file when it is shared; why it could not be, if so.
    fn write_dolphin(&self, keys: &[(Address, LinkKey)]) -> Result<(), String> {
        if self.dolphin_ini.is_empty() {
            return Ok(());
        }
        let ini = std::fs::read_to_string(&self.dolphin_ini).map_err(|error| error.to_string())?;
        let written = link_keys::write_dolphin(&ini, keys);
        if written == ini {
            return Ok(());
        }
        std::fs::write(&self.dolphin_ini, written).map_err(|error| error.to_string())
    }
}

/// Forgets the remote `address`: it leaves the pairings kept (Dolphin's file too, when it is
/// shared) and the adapter starts again without it.
pub fn forget(config: &mut PassthroughConfig, address: Address, runner: &mut PassthroughRunner) {
    let mut keys = config.starting_keys();
    keys.retain(|(kept, _)| *kept != address);
    if let Err(error) = config.write_dolphin(&keys) {
        runner.error = Some(error);
    }
    config.keys = keys;
    runner.retry();
}

/// Dolphin's configuration file where it usually is, when it is there.
#[must_use]
pub fn find_dolphin_ini() -> Option<String> {
    let under = |variable: &str, folders: &[&str]| {
        let mut path = std::path::PathBuf::from(std::env::var_os(variable)?);
        path.extend(folders);
        path.extend(["Dolphin Emulator", "Config", "Dolphin.ini"]);
        path.is_file().then(|| path.to_string_lossy().into_owned())
    };
    under("USERPROFILE", &["Documents"]).or_else(|| under("APPDATA", &[]))
}

/// A driver action in progress, or its report.
#[derive(Debug)]
enum DriverJob {
    Running(Receiver<Result<String, String>>),
    Done(Result<String, String>),
}

/// What follows the settings from frame to frame.
#[derive(Debug, Default)]
pub struct PassthroughRunner {
    /// The settings the adapter was last opened (or tried) for.
    tried: Option<(String, String)>,
    /// Why the adapter could not be opened, or the pairings not written to Dolphin's file.
    error: Option<String>,
    driver: Option<DriverJob>,
    /// The SYNC button was pressed: asked of the adapter at the next frame.
    sync_asked: bool,
}

impl PassthroughRunner {
    /// One frame: the adapter is opened when the settings ask for it and let go when they stop
    /// (or while its driver is changed). The pairings that changed are returned, to be kept.
    pub fn follow(
        &mut self,
        config: &PassthroughConfig,
        hub: &mut dyn GamepadHub,
    ) -> Option<Pairings> {
        if let Some(DriverJob::Running(report)) = &self.driver {
            if let Ok(report) = report.try_recv() {
                self.driver = Some(DriverJob::Done(report));
                // The adapter is tried again with its new driver.
                self.tried = None;
            }
        }
        let busy = matches!(self.driver, Some(DriverJob::Running(_)));
        let wanted = config
            .adapter_info()
            .filter(|_| config.enabled && !busy)
            .map(|info| (info, (config.adapter.clone(), config.dolphin_ini.clone())));
        let open = hub.passthrough_status().is_some();
        match wanted {
            None => {
                if open {
                    hub.close_passthrough();
                }
                self.tried = None;
                if !busy {
                    self.error = None;
                }
            }
            Some((info, settings)) if self.tried.as_ref() != Some(&settings) => {
                self.error = hub.open_passthrough(&info, config.starting_keys()).err();
                self.tried = Some(settings);
            }
            Some(_) => {}
        }
        if std::mem::take(&mut self.sync_asked) {
            hub.sync_passthrough();
        }
        let keys = hub.take_passthrough_keys()?;
        if let Err(error) = config.write_dolphin(&keys) {
            self.error = Some(error);
        }
        Some(keys)
    }

    /// Why the adapter could not be opened, or Dolphin's file not written.
    #[must_use]
    pub fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }

    /// The SYNC button: the remotes whose own SYNC button is pressed are paired.
    pub const fn ask_sync(&mut self) {
        self.sync_asked = true;
    }

    /// Tries the adapter again at the next frame (the player plugged it back in, or closed
    /// Dolphin).
    pub fn retry(&mut self) {
        self.tried = None;
    }

    /// Puts `WinUSB` on the adapter (`install`) or gives it back to Windows (`restore`), as
    /// administrator, without holding the interface: Windows asks the player first.
    pub fn start_driver(&mut self, action: &'static str, adapter: &str) {
        let Some((vendor, product)) = driver::parse_ids(adapter) else {
            return;
        };
        let (tell, report) = channel();
        let started = std::thread::Builder::new()
            .name("wiimote-adapter-driver".to_owned())
            .spawn(move || {
                let _ = tell.send(driver::run_elevated(action, vendor, product));
            });
        self.driver = Some(match started {
            Ok(_) => DriverJob::Running(report),
            Err(error) => DriverJob::Done(Err(error.to_string())),
        });
    }

    /// Whether a driver action is in progress.
    #[must_use]
    pub const fn driver_running(&self) -> bool {
        matches!(self.driver, Some(DriverJob::Running(_)))
    }

    /// The report of the last driver action, once it ended.
    #[must_use]
    pub const fn driver_report(&self) -> Option<&Result<String, String>> {
        match &self.driver {
            Some(DriverJob::Done(report)) => Some(report),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use zax_platform::input::wiimote::passthrough::HostStatus;
    use zax_platform::input::GamepadDevice;

    /// A hub that only says what was asked of its passthrough.
    #[derive(Default)]
    struct Hub {
        opened: Vec<(String, usize)>,
        open: bool,
        refuse: bool,
        new_keys: Option<Pairings>,
    }

    impl GamepadHub for Hub {
        fn devices(&self) -> &[Box<dyn GamepadDevice>] {
            &[]
        }

        fn devices_mut(&mut self) -> &mut [Box<dyn GamepadDevice>] {
            &mut []
        }

        fn poll(&mut self) {}

        fn open_passthrough(
            &mut self,
            adapter: &AdapterInfo,
            keys: Pairings,
        ) -> Result<(), String> {
            self.opened.push((adapter.key(), keys.len()));
            if self.refuse {
                return Err("held by another program".to_owned());
            }
            self.open = true;
            Ok(())
        }

        fn close_passthrough(&mut self) {
            self.open = false;
        }

        fn passthrough_status(&self) -> Option<HostStatus> {
            self.open.then(HostStatus::default)
        }

        fn take_passthrough_keys(&mut self) -> Option<Pairings> {
            self.new_keys.take()
        }
    }

    fn config() -> PassthroughConfig {
        PassthroughConfig {
            enabled: true,
            adapter: "057e:0305".to_owned(),
            dolphin_ini: String::new(),
            keys: vec![([1; 6], [2; 16])],
            system_search: false,
            hold: zax_platform::input::wiimote::device::Hold::Auto,
            keep_on_exit: false,
        }
    }

    #[test]
    fn the_settings_survive_their_file() {
        let config = config();
        assert_eq!(config, PassthroughConfig::read(&config.write()));
        assert_eq!(
            PassthroughConfig::default(),
            PassthroughConfig::read(&Value::Null)
        );
    }

    #[test]
    fn the_adapter_is_opened_once_and_let_go_when_turned_off() {
        let mut hub = Hub::default();
        let mut runner = PassthroughRunner::default();
        let mut config = config();
        for _ in 0..3 {
            assert!(runner.follow(&config, &mut hub).is_none());
        }
        assert_eq!(vec![("057e:0305".to_owned(), 1)], hub.opened);
        assert!(hub.open);
        // A remote was paired: the pairings come back to be kept.
        hub.new_keys = Some(vec![([1; 6], [2; 16]), ([3; 6], [4; 16])]);
        assert_eq!(Some(2), runner.follow(&config, &mut hub).map(|k| k.len()));
        config.enabled = false;
        let _ = runner.follow(&config, &mut hub);
        assert!(!hub.open);
    }

    #[test]
    fn an_adapter_that_cannot_be_opened_is_not_tried_every_frame() {
        let mut hub = Hub {
            refuse: true,
            ..Hub::default()
        };
        let mut runner = PassthroughRunner::default();
        let config = config();
        for _ in 0..5 {
            let _ = runner.follow(&config, &mut hub);
        }
        assert_eq!(1, hub.opened.len());
        assert_eq!(Some("held by another program"), runner.error());
        runner.retry();
        let _ = runner.follow(&config, &mut hub);
        assert_eq!(2, hub.opened.len());
    }

    #[test]
    fn the_pairings_are_shared_with_dolphins_file() {
        let folder = std::env::temp_dir().join(format!("zaxnes-dolphin-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&folder);
        let file = folder.join("Dolphin.ini");
        let theirs = vec![([9; 6], [8; 16])];
        let ini = link_keys::write_dolphin("[Core]\nSlotA = 1\n", &theirs);
        assert!(std::fs::write(&file, &ini).is_ok());
        let mut config = config();
        config.dolphin_ini = file.to_string_lossy().into_owned();
        // Dolphin's remote and the program's own both start on the adapter.
        assert_eq!(2, config.starting_keys().len());

        let mut hub = Hub::default();
        let mut runner = PassthroughRunner::default();
        let _ = runner.follow(&config, &mut hub);
        hub.new_keys = Some(vec![([9; 6], [8; 16]), ([5; 6], [6; 16])]);
        let _ = runner.follow(&config, &mut hub);
        let written = std::fs::read_to_string(&file).unwrap_or_default();
        assert_eq!(2, link_keys::read_dolphin(&written).len());
        assert!(written.contains("SlotA = 1"));
        assert_eq!(None, runner.error());
        let _ = std::fs::remove_dir_all(&folder);
    }
}
