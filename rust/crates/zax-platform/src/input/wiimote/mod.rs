//! The Wii Remote, handled by the program itself (lot WIIMOTE, `docs/progress/WIIMOTE.md`): its
//! reports, its IR camera, its extensions and one remote's state machine. The transports (the
//! Windows HID path, the Bluetooth passthrough) only carry the reports.

pub mod aim;
pub mod device;
pub mod extension;
pub mod ir;
pub mod passthrough;
pub mod report;
pub mod session;
pub mod windows_hid;
pub mod windows_pair;

pub use device::WiimoteDevice;
pub use session::{Remote, RemoteState};

/// The USB/Bluetooth vendor of Nintendo.
pub const VENDOR_NINTENDO: u16 = 0x057e;
/// The product id of the first Wii Remote (RVL-CNT-01).
pub const PRODUCT_REMOTE: u16 = 0x0306;
/// The product id of the Wii Remote Plus (RVL-CNT-01-TR).
pub const PRODUCT_REMOTE_TR: u16 = 0x0330;

/// Whether the vendor and product ids name a Wii Remote.
#[must_use]
pub const fn is_remote(vendor: u16, product: u16) -> bool {
    vendor == VENDOR_NINTENDO && (product == PRODUCT_REMOTE || product == PRODUCT_REMOTE_TR)
}

/// How often the program looks for Wii Remotes Windows has connected, in seconds.
pub const SCAN_SECONDS: f32 = 2.0;
