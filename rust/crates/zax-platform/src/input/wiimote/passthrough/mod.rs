//! The Bluetooth passthrough (lot WIIMOTE, W4): a USB Bluetooth adapter given to the program
//! (`WinUSB` or `libusbK` through Zadig, as for Dolphin), driven by its own minimal host stack, so
//! that the remotes stay paired across Dolphin and Zaxnes and do without Windows' Bluetooth.
//!
//! This module holds what needs no USB access: the HCI commands and events, the stack's state
//! machine and the link keys with Dolphin's file format. The USB transport waits for the owner's
//! approval of a USB library.

pub mod hci;
pub mod link_keys;
pub mod stack;

pub use stack::{Stack, StackEvent};

/// The Wii's own Bluetooth module (the reference adapter).
pub const WII_MODULE: (u16, u16) = (0x057e, 0x0305);
