//! The passthrough as the pads' hub sees it (lot WIIMOTE, W4): one adapter open, the remotes it
//! carries turned into pads, the pairings to save.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;

use super::link_keys::{self, Address, LinkKey};
use super::usb::{Adapter, AdapterEvent, AdapterInfo, Ask};
use crate::input::wiimote::device::{RemoteLink, WiimoteDevice};

/// What the passthrough is doing, for its page.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HostStatus {
    /// The adapter open.
    pub adapter: Option<AdapterInfo>,
    /// Its Bluetooth address, once it is up.
    pub address: Option<Address>,
    /// The remotes connected now.
    pub remotes: Vec<Address>,
    /// The remotes paired.
    pub paired: Vec<Address>,
    /// Why it stopped, when it did.
    pub failed: Option<String>,
}

/// A remote's reports over the adapter.
#[derive(Debug)]
struct UsbLink {
    handle: u16,
    inbox: Receiver<Vec<u8>>,
    asks: Sender<Ask>,
    lost: Arc<AtomicBool>,
}

impl RemoteLink for UsbLink {
    fn read_reports(&mut self, reports: &mut Vec<Vec<u8>>) {
        reports.extend(self.inbox.try_iter());
    }

    fn write(&mut self, report: &[u8]) -> bool {
        self.asks
            .send(Ask::Hid {
                handle: self.handle,
                // Over Bluetooth a report has its own length, not the HID path's padding.
                report: report
                    .first()
                    .and_then(|id| report.get(..crate::input::wiimote::report::output_length(*id)))
                    .unwrap_or(report)
                    .to_vec(),
            })
            .is_ok()
    }

    fn is_lost(&self) -> bool {
        self.lost.load(Ordering::SeqCst)
    }
}

#[derive(Debug)]
struct Carried {
    handle: u16,
    address: Address,
    inbox: Sender<Vec<u8>>,
    lost: Arc<AtomicBool>,
}

/// The remotes an adapter carries, apart from the adapter itself: what its events make of them.
#[derive(Debug)]
pub struct Remotes {
    address: Option<Address>,
    keys: Vec<(Address, LinkKey)>,
    keys_changed: bool,
    carried: Vec<Carried>,
    /// The remotes' output reports, on their way to the adapter.
    asks: (Sender<Ask>, Receiver<Ask>),
    failed: Option<String>,
}

impl Remotes {
    /// No remote yet, the pairings `keys`.
    #[must_use]
    pub fn new(keys: Vec<(Address, LinkKey)>) -> Self {
        Self {
            address: None,
            keys,
            keys_changed: false,
            carried: Vec::new(),
            asks: channel(),
            failed: None,
        }
    }

    /// What the remotes asked of the adapter since the last call.
    pub fn take_asks(&mut self) -> Vec<Ask> {
        self.asks.1.try_iter().collect()
    }

    /// One event of the adapter; a remote that came is returned as a pad, with the address that
    /// names it.
    pub fn on_event(&mut self, event: AdapterEvent) -> Option<(String, WiimoteDevice)> {
        match event {
            AdapterEvent::Ready(address) => self.address = Some(address),
            AdapterEvent::Connected { handle, address } => {
                let (inbox, reports) = channel();
                let lost = Arc::new(AtomicBool::new(false));
                let link = UsbLink {
                    handle,
                    inbox: reports,
                    asks: self.asks.0.clone(),
                    lost: lost.clone(),
                };
                self.carried.push(Carried {
                    handle,
                    address,
                    inbox,
                    lost,
                });
                let path = link_keys::display(address);
                let device = WiimoteDevice::over(Box::new(link), "Wii Remote", None, &path);
                return Some((path, device));
            }
            AdapterEvent::Disconnected { handle } => {
                self.carried.retain(|carried| {
                    if carried.handle == handle {
                        carried.lost.store(true, Ordering::SeqCst);
                    }
                    carried.handle != handle
                });
            }
            AdapterEvent::Input { handle, report } => {
                if let Some(carried) = self.carried.iter().find(|c| c.handle == handle) {
                    // A pad dropped by the hub stops taking its reports.
                    let _ = carried.inbox.send(report);
                }
            }
            AdapterEvent::Keys(keys) => {
                self.keys = keys;
                self.keys_changed = true;
            }
            AdapterEvent::Failed(why) => {
                self.failed = Some(why);
                self.lose_all();
            }
        }
        None
    }

    fn lose_all(&mut self) {
        for carried in self.carried.drain(..) {
            carried.lost.store(true, Ordering::SeqCst);
        }
    }
}

/// The adapter open and its remotes.
#[derive(Debug)]
pub struct Host {
    adapter: Adapter,
    info: AdapterInfo,
    remotes: Remotes,
}

impl Host {
    /// Opens `info` with the pairings `keys`.
    ///
    /// # Errors
    /// What [`Adapter::open`] says.
    pub fn open(info: &AdapterInfo, keys: Vec<(Address, LinkKey)>) -> Result<Self, String> {
        Ok(Self {
            adapter: Adapter::open(info, keys.clone())?,
            info: info.clone(),
            remotes: Remotes::new(keys),
        })
    }

    /// The adapter open.
    #[must_use]
    pub const fn info(&self) -> &AdapterInfo {
        &self.info
    }

    /// One frame: the remotes' reports are handed over; the remotes that came are returned as
    /// pads, each with the address that names it.
    pub fn poll(&mut self) -> Vec<(String, WiimoteDevice)> {
        for ask in self.remotes.take_asks() {
            self.adapter.ask(ask);
        }
        self.adapter
            .events()
            .into_iter()
            .filter_map(|event| self.remotes.on_event(event))
            .collect()
    }

    /// The SYNC button.
    pub fn sync(&self) {
        self.adapter.ask(Ask::Sync);
    }

    /// The pairings, when they changed since the last call: to be saved.
    pub fn take_keys(&mut self) -> Option<Vec<(Address, LinkKey)>> {
        std::mem::take(&mut self.remotes.keys_changed).then(|| self.remotes.keys.clone())
    }

    /// What the passthrough is doing.
    #[must_use]
    pub fn status(&self) -> HostStatus {
        HostStatus {
            adapter: Some(self.info.clone()),
            address: self.remotes.address,
            remotes: self.remotes.carried.iter().map(|c| c.address).collect(),
            paired: self
                .remotes
                .keys
                .iter()
                .map(|(address, _)| *address)
                .collect(),
            failed: self.remotes.failed.clone(),
        }
    }
}

impl Drop for Host {
    fn drop(&mut self) {
        self.remotes.lose_all();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::GamepadDevice;

    #[test]
    fn a_remote_that_connects_is_a_pad_fed_by_its_reports_and_lost_when_it_leaves() {
        let mut remotes = Remotes::new(Vec::new());
        let address = [1, 2, 3, 4, 5, 6];
        assert!(remotes.on_event(AdapterEvent::Ready([9; 6])).is_none());
        let Some((path, mut pad)) =
            remotes.on_event(AdapterEvent::Connected { handle: 7, address })
        else {
            unreachable!("a remote that connects is a pad");
        };
        assert_eq!(link_keys::display(address), path);
        // The pad's start-up reports go to the adapter, for its connection.
        let asks = remotes.take_asks();
        assert_ne!(0, asks.len());
        // The lights' report as a remote takes it over Bluetooth: two bytes, no padding.
        assert!(asks.iter().any(
            |ask| matches!(ask, Ask::Hid { report, .. } if report.as_slice() == [0x11, 0x00])
        ));
        assert!(asks
            .iter()
            .all(|ask| matches!(ask, Ask::Hid { handle: 7, .. })));
        // A status report reaches the pad's state machine, which answers.
        let status = AdapterEvent::Input {
            handle: 7,
            report: vec![
                crate::input::wiimote::report::IN_STATUS,
                0,
                0,
                0,
                0,
                0,
                0x80,
            ],
        };
        assert!(remotes.on_event(status).is_none());
        pad.update();
        assert!(!pad.is_lost());
        assert!(remotes
            .on_event(AdapterEvent::Disconnected { handle: 7 })
            .is_none());
        assert!(pad.is_lost());
    }

    #[test]
    fn the_pairings_that_change_are_kept_and_a_failure_loses_every_remote() {
        let mut remotes = Remotes::new(Vec::new());
        let Some((_, pad)) = remotes.on_event(AdapterEvent::Connected {
            handle: 1,
            address: [1; 6],
        }) else {
            unreachable!("a remote that connects is a pad");
        };
        let _ = remotes.on_event(AdapterEvent::Keys(vec![([1; 6], [2; 16])]));
        assert!(remotes.keys_changed);
        assert_eq!(1, remotes.keys.len());
        let _ = remotes.on_event(AdapterEvent::Failed("unplugged".to_owned()));
        assert!(pad.is_lost());
        assert_eq!(Some("unplugged".to_owned()), remotes.failed);
    }
}
