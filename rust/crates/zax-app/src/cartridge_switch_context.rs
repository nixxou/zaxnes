//! Lot NES20DB 10i: the switch settings of the game in play, for the screens that are drawn from
//! the settings alone (the handheld interface's game options). The host sets it at each load.

use std::sync::RwLock;

use zax_nes::cartridge_switches::SwitchGame;

/// The game in play's switch settings, `None` with no game or for a game the switch table does
/// not list.
#[cfg(not(test))]
static CURRENT: RwLock<Option<&'static SwitchGame>> = RwLock::new(None);

// In the unit tests each test thread has its own game in play, so a test that sets one cannot
// add rows to the screens another test counts at the same time.
#[cfg(test)]
thread_local! {
    static CURRENT: RwLock<Option<&'static SwitchGame>> = const { RwLock::new(None) };
}

/// Records the switch settings of the game just loaded.
pub fn set_current(game: Option<&'static SwitchGame>) {
    let store = |current: &RwLock<Option<&'static SwitchGame>>| {
        if let Ok(mut current) = current.write() {
            *current = game;
        }
    };
    #[cfg(not(test))]
    store(&CURRENT);
    #[cfg(test)]
    CURRENT.with(store);
}

/// The switch settings of the game in play.
#[must_use]
pub fn current() -> Option<&'static SwitchGame> {
    let read = |current: &RwLock<Option<&'static SwitchGame>>| {
        current.read().ok().and_then(|current| *current)
    };
    #[cfg(not(test))]
    return read(&CURRENT);
    #[cfg(test)]
    CURRENT.with(read)
}

/// The switch word a stored `emu.cartridge_switches` value stands for: the table's default for
/// -1 (or any negative value).
#[must_use]
pub fn word(game: &SwitchGame, stored: i32) -> u32 {
    u32::try_from(stored).unwrap_or_else(|_| game.default_value())
}
