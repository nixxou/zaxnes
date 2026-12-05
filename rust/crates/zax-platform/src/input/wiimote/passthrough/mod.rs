//! The Bluetooth passthrough (lot WIIMOTE, W4): a USB Bluetooth adapter given to the program
//! (`WinUSB` or `libusbK` through Zadig, as for Dolphin), driven by its own minimal host stack, so
//! that the remotes stay paired across Dolphin and Zaxnes and do without Windows' Bluetooth.
//!
//! `hci`, `stack` and `link_keys` need no USB access: the HCI commands and events, the stack's
//! state machine and the link keys with Dolphin's file format. `usb` carries them to the adapter
//! (the `nusb` library, approved by the owner on 2026-12-05); `host` turns its remotes into pads.

pub mod driver;
pub mod hci;
pub mod host;
pub mod link_keys;
pub mod stack;
pub mod usb;

pub use host::{Host, HostStatus};
pub use stack::{Stack, StackEvent};
pub use usb::AdapterInfo;

/// The remotes paired with an adapter: each one's address and link key.
pub type Pairings = Vec<(link_keys::Address, link_keys::LinkKey)>;

/// The Wii's own Bluetooth module (the reference adapter).
pub const WII_MODULE: (u16, u16) = (0x057e, 0x0305);
