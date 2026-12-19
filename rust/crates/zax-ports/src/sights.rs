//! The default sights of the Zappers (owner request, 2026-12-19): red for player one, blue for
//! player two, as the pads' lights are. They are PNG files the application and the libretro
//! core put in the player's `crosshairs` folder when they are not there yet, so that changing
//! the picture is changing the file; the setting that names no picture uses them.

use std::path::Path;

/// The setting's value that asks for the cross the program draws itself (not a file name: the
/// sights are `.png` files).
pub const BUILT_IN_CROSS: &str = "cross";

/// The file names of the default sights, player one's then player two's.
pub const DEFAULT_FILES: [&str; 2] = ["player1.png", "player2.png"];

/// The pictures of the default sights, as the files hold them.
pub const DEFAULT_PNGS: [&[u8]; 2] = [
    include_bytes!("../assets/sights/player1.png"),
    include_bytes!("../assets/sights/player2.png"),
];

/// The default sight's file name for the Zapper `index` (0 the first player's, 1 the
/// second's; the ones after take the first's).
#[must_use]
pub fn default_file(index: usize) -> &'static str {
    DEFAULT_FILES[usize::from(index == 1)]
}

/// Writes the default sights into `folder` (made if needed), each one only when no file of
/// that name is there: a file the player changed stays. Errors are left out: without the
/// files the plain cross is drawn.
pub fn install_defaults(folder: &Path) {
    let _ = std::fs::create_dir_all(folder);
    for (name, png) in DEFAULT_FILES.iter().zip(DEFAULT_PNGS) {
        let path = folder.join(name);
        if !path.exists() {
            let _ = std::fs::write(path, png);
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)] // test code
mod tests {
    use super::*;

    #[test]
    fn the_defaults_are_written_once_and_a_changed_file_is_kept() {
        let folder = std::env::temp_dir().join(format!("zax-sights-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        install_defaults(&folder);
        for (name, png) in DEFAULT_FILES.iter().zip(DEFAULT_PNGS) {
            assert_eq!(png, std::fs::read(folder.join(name)).unwrap().as_slice());
            assert!(png.starts_with(b"\x89PNG"));
        }
        std::fs::write(folder.join(DEFAULT_FILES[0]), b"mine").unwrap();
        install_defaults(&folder);
        assert_eq!(b"mine".as_slice(), std::fs::read(folder.join(DEFAULT_FILES[0])).unwrap());
        assert_eq!("player2.png", default_file(1));
        assert_eq!("player1.png", default_file(3));
        let _ = std::fs::remove_dir_all(&folder);
    }
}
