//! Lot BEZELS (owner request, 2026-11-29): downloading every bezel asks first, saying it is the
//! whole NES and Famicom set of The Bezel Project and how much that is; declining downloads
//! nothing and shows no window. Nothing here goes to the network.

#![allow(clippy::expect_used, clippy::unwrap_used)] // test code

mod common;
mod ui_harness;

use ui_harness::UiHarness;
use zax_app::bezels::Bezel;

#[test]
fn downloading_every_bezel_asks_first_and_declining_downloads_nothing() {
    let mut harness = UiHarness::new(&["Game"]);
    harness.host.download_all_bezels();
    let request = harness
        .host
        .pending_confirmation()
        .expect("the question")
        .clone();
    let count = Bezel::all().len().to_string();
    assert!(request.message.contains(&count), "{}", request.message);
    assert!(
        request.message.contains("The Bezel Project"),
        "{}",
        request.message
    );
    assert_ne!("", request.cancel_label);
    assert!(!harness.host.bezels_downloading());
    harness.host.cancel_pending();
    assert!(harness.host.pending_confirmation().is_none());
    assert!(!harness.host.bezels_downloading());
    assert!(harness.host.bezel_window().is_none());
    // The window's button without a window does nothing.
    harness.host.bezel_window_button();
    assert!(harness.host.bezel_window().is_none());
}
