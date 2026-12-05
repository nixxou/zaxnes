//! Looks for Wii Remotes to link with Windows' own Bluetooth, a few times, and says what it did
//! (lot WIIMOTE). Set `ZAXNES_WIIMOTE_TRACE` to a file to see every device the search meets.

use zax_platform::input::wiimote::windows_pair;

fn main() {
    println!("adapter: {}", windows_pair::has_radio());
    for known in windows_pair::remembered() {
        println!("known: {known:?}");
    }
    let rounds = std::env::args()
        .nth(1)
        .and_then(|text| text.parse().ok())
        .unwrap_or(4_u32);
    for index in 0..rounds {
        println!("round {index}: {:?}", windows_pair::round(&[]));
    }
}
