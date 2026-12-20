//! `AccuracyCoin`, the accuracy test cartridge by Chris Siebert (MIT, `demo/AccuracyCoin-LICENSE.txt`),
//! shipped with the web version only (owner request, 2026-12-20). At start-up it goes into the ROM
//! folder with options of its own, the emulation of the "Faithful" preset (the standard core, no
//! Fidélité+, no OAMADDR write corruption, run-ahead 1): the site's light defaults stay for the
//! other games, and the test shows what the faithful core scores. Once per version of the ROM, as
//! `FlappyZaxNes`: a player who deletes it or changes its options keeps their choice.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use zax_settings::catalogue::SettingId;
use zax_settings::games::GameOptions;
use zax_settings::values::SettingValue;

use crate::user_data_paths::UserDataPaths;

/// The file name of the ROM in the ROM folder.
pub const ROM_NAME: &str = "AccuracyCoin.nes";
/// The file, in the user data, that records the version installed.
pub const MARKER_NAME: &str = "accuracy-coin.txt";

const ROM: &[u8] = include_bytes!("../demo/AccuracyCoin.nes");

/// The version of the ROM: an FNV-1a hash of the file.
#[must_use]
pub fn version() -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in ROM {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{hash:016x}")
}

/// The options the ROM is installed with: the emulation of the "Faithful" preset.
#[must_use]
pub fn options() -> GameOptions {
    vec![
        (SettingId::EmuFastCore, SettingValue::Bool(false)),
        (SettingId::EmuFidelityPlus, SettingValue::Bool(false)),
        (SettingId::EmuOamaddrWriteCorruption, SettingValue::Bool(false)),
        (SettingId::EmuRunAhead, SettingValue::Int(1)),
    ]
}

/// Writes the ROM into `roms`, unless this version is already installed. Returns the path of
/// the ROM when it was written now, for its options.
///
/// # Errors
///
/// A folder or a file that cannot be written.
pub fn install(paths: &UserDataPaths, roms: &Path) -> io::Result<Option<PathBuf>> {
    let marker = paths.root.join(MARKER_NAME);
    let version = version();
    if !paths.is_writable || fs::read_to_string(&marker).is_ok_and(|text| text.trim() == version) {
        return Ok(None);
    }
    fs::create_dir_all(roms)?;
    let rom = roms.join(ROM_NAME);
    fs::write(&rom, ROM)?;
    fs::write(&marker, format!("{version}\n"))?;
    Ok(Some(std::path::absolute(&rom).unwrap_or(rom)))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The ROM goes in once per version: a second start writes nothing, and a deleted ROM stays
    /// deleted.
    #[test]
    fn the_test_cartridge_is_installed_once_per_version() {
        let root = std::env::temp_dir().join(format!("zax-coin-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let paths = UserDataPaths::resolve(Some(&root), None, None);
        let roms = root.join("roms");
        let rom = install(&paths, &roms).unwrap().unwrap();
        assert_eq!(fs::read(&rom).unwrap(), ROM);
        fs::remove_file(&rom).unwrap();
        assert_eq!(install(&paths, &roms).unwrap(), None);
        assert!(!rom.exists());
        let _ = fs::remove_dir_all(&root);
    }

    /// Its options are the emulation of the "Faithful" preset, read from the preset itself.
    #[test]
    fn its_options_are_the_faithful_preset() {
        let preset = zax_settings::presets::PRESETS
            .iter()
            .find(|preset| preset.key == "faithful")
            .unwrap();
        for (id, value) in options() {
            let (_, wanted, _) = preset
                .values
                .iter()
                .find(|(preset_id, _, _)| *preset_id == id)
                .unwrap();
            assert_eq!(wanted.value(), value, "{id:?}");
        }
    }
}
