//! Lists the Bluetooth adapters the passthrough could use and the driver each one has (lot
//! WIIMOTE). Reads only: nothing is opened or changed.
//!
//! `cargo run --example wiimote_adapters -p zax-platform --features bundled`

use zax_platform::input::wiimote::passthrough::usb;

fn main() {
    let adapters = usb::list();
    if adapters.is_empty() {
        println!("no Bluetooth adapter found");
    }
    for adapter in adapters {
        println!(
            "{}  {}  driver: {}  {}",
            adapter.key(),
            adapter.name,
            adapter.driver.as_deref().unwrap_or("unknown"),
            if adapter.ready() {
                "ready for the passthrough"
            } else {
                "needs WinUSB"
            }
        );
    }
}
