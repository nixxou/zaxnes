//! The checks of the game database ([`crate::gamedb`], crate `zax-gamedb`) against what only the
//! application holds: its built-in profiles and its FCEUX-validated list.

use crate::gamedb::{games, rom};

#[test]
fn every_built_in_profile_of_a_game_is_built_in() {
    for game in games().iter().filter(|game| !game.profile.is_empty()) {
        assert!(
            crate::bundled_profiles::PROFILES
                .iter()
                .any(|(name, _)| *name == game.profile)
                || game.profile == crate::demo_game::PROFILE_NAME,
            "{} is not built in",
            game.profile
        );
    }
}

/// Every ROM the FCEUX-validated list names is in the database, so that the list can show it as
/// known.
#[test]
fn every_fceux_validated_rom_is_known() {
    for validated in crate::emulation::fceux_validated::all() {
        assert!(
            rom(validated.crc).is_some(),
            "{} {:08X}",
            validated.game,
            validated.crc
        );
    }
}
