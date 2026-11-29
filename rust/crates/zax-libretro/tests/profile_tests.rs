//! The 3D profile a ROM gets: by its file name first, else by the profiles the game database
//! names for its data CRC (lot LIBRETRO-MORE; GitHub issue #2, *Adventure Island (USA)* not
//! finding `Hudson s Adventure Island (U)`). The ROM comes from `ZAXNES_LIBRETRO_ROMS`; a missing
//! one skips the test with a line saying so.

use std::path::{Path, PathBuf};

use zax_libretro::profiles;

const ROM: &str = "Adventure Island (USA).nes";

fn rom(name: &str) -> Option<Vec<u8>> {
    let list = std::env::var_os("ZAXNES_LIBRETRO_ROMS")?;
    std::env::split_paths(&list).find_map(|folder| std::fs::read(folder.join(name)).ok())
}

/// A system folder whose profile folder holds a copy of the bundled `Metal Force.3dn` named
/// after the game's 3dSen profile.
fn system_folder() -> Option<PathBuf> {
    let system =
        std::env::temp_dir().join(format!("zax-libretro-profile-crc-{}", std::process::id()));
    let folder = system.join(profiles::FOLDER);
    std::fs::create_dir_all(&folder).ok()?;
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../profiles/Metal Force.3dn");
    std::fs::copy(source, folder.join("Hudson s Adventure Island (U).3dn")).ok()?;
    Some(system)
}

#[test]
fn a_rom_named_otherwise_finds_its_profile_by_its_crc() {
    let Some(image) = rom(ROM) else {
        eprintln!("skipped: no {ROM}");
        return;
    };
    let system = system_folder().expect("the system folder");
    let found = profiles::find_titled("my copy.nes", &image, Some(&system));
    let by_name = profiles::find_titled("Faxanadu (USA).nes", &image, Some(&system));
    let _ = std::fs::remove_dir_all(&system);
    let (title, _) = found.expect("the database's profile");
    assert_eq!(
        "Metal Force", title,
        "the profile named after the game's 3dSen one"
    );
    // A profile that suits the file name wins over the database's (owner, 2026-11-29).
    let (title, _) = by_name.expect("the profile of the name");
    assert_eq!("Faxanadu", title);
}
