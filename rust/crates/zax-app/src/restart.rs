//! A restart of the program asked for from the interface (owner request, 2026-11-29: the in-game
//! menu's Exit held): the program closes as for a quit, then starts again with its command line.

use std::sync::atomic::{AtomicBool, Ordering};

static REQUESTED: AtomicBool = AtomicBool::new(false);

/// Whether this platform can start the program again: a desktop one (Android and the web page
/// have their own life cycle).
#[must_use]
pub const fn offered() -> bool {
    cfg!(not(any(target_os = "android", target_os = "emscripten")))
}

/// Asks for a restart once the program has closed.
pub fn request() {
    REQUESTED.store(true, Ordering::SeqCst);
}

/// Whether a restart was asked for.
#[must_use]
pub fn requested() -> bool {
    REQUESTED.load(Ordering::SeqCst)
}

/// Starts the program again with the command line it had, once this one has let its folder go.
pub fn start_again() {
    if !offered() || !requested() {
        return;
    }
    let Ok(executable) = std::env::current_exe() else {
        crate::app_log::error("restart: the program's path is unknown");
        return;
    };
    if let Err(error) = std::process::Command::new(&executable)
        .args(std::env::args_os().skip(1))
        .spawn()
    {
        crate::app_log::error(&format!("restart: {error}"));
    }
}
