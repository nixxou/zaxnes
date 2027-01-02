//! The 3D profiles made for Zaxnes (`rust/profiles`: *Faxanadu*, *Metal Force*...), inside the
//! executable (owner request; `build.rs` includes them).
//!
//! At each start they go into the user's profiles, each by its own rule (owner request
//! 2027-01-02): a missing file is written again (deleting one brings the original back); a file
//! still as Zaxnes wrote it is brought up to date; a file the player changed is left alone, so a
//! release never overwrites their edits. The marker records, per file, the hash of the bytes
//! written last.

use std::collections::HashMap;
use std::fs;
use std::io;

use crate::user_data_paths::UserDataPaths;

/// The file, in the user data, that records what was installed: one `name<TAB>hash` line per
/// profile (a single hash line before 0.8.3, the whole set's).
pub const MARKER_NAME: &str = "bundled-profiles.txt";

/// Each profile's file name and bytes.
pub const PROFILES: &[(&str, &[u8])] = include!(concat!(env!("OUT_DIR"), "/bundled-profiles.rs"));

/// FNV-1a, 64 bits, in 16 hex digits.
fn hash(bytes: &[u8]) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{hash:016x}")
}

/// The hash recorded for each profile name (none from a marker of before 0.8.3).
fn recorded(text: &str) -> HashMap<&str, &str> {
    text.lines()
        .filter_map(|line| line.split_once('\t'))
        .map(|(name, hash)| (name.trim(), hash.trim()))
        .collect()
}

/// Writes each profile into the user's profiles by the rules of the module; gives the names
/// written now.
///
/// # Errors
///
/// A folder or a file that cannot be written.
pub fn install(paths: &UserDataPaths) -> io::Result<Vec<&'static str>> {
    if PROFILES.is_empty() || !paths.is_writable {
        return Ok(Vec::new());
    }
    let marker = paths.root.join(MARKER_NAME);
    let marker_text = fs::read_to_string(&marker).unwrap_or_default();
    let previous = recorded(&marker_text);
    fs::create_dir_all(&paths.profiles_directory)?;
    let mut written = Vec::new();
    let mut lines = String::new();
    for (name, bytes) in PROFILES {
        let path = paths.profiles_directory.join(name);
        let new_hash = hash(bytes);
        let kept = match fs::read(&path) {
            // Missing: the original again.
            Err(_) => None,
            Ok(current) => {
                let current_hash = hash(&current);
                if current_hash == new_hash {
                    Some(new_hash.clone())
                } else if previous.get(name).is_some_and(|hash| *hash != current_hash) {
                    // Changed by the player since Zaxnes wrote it: theirs stays, and so does the
                    // hash of what Zaxnes wrote, so that it is still known as changed.
                    previous.get(name).map(|hash| (*hash).to_owned())
                } else {
                    // As Zaxnes wrote it (or written before the per-file record, when every
                    // release replaced the whole set): brought up to date.
                    None
                }
            }
        };
        let hash = if let Some(hash) = kept {
            hash
        } else {
            fs::write(&path, bytes)?;
            written.push(*name);
            new_hash
        };
        lines.push_str(&format!("{name}\t{hash}\n"));
    }
    if lines != marker_text {
        fs::write(&marker, lines)?;
    }
    Ok(written)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temporary_paths(tag: &str) -> UserDataPaths {
        let root = std::env::temp_dir().join(format!("zax-bundled-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        UserDataPaths::resolve(Some(&root), None, None)
    }

    /// The first start writes every profile; a second writes nothing.
    #[test]
    fn the_bundled_profiles_are_installed_once() {
        let paths = temporary_paths("once");
        assert_eq!(install(&paths).unwrap().len(), PROFILES.len());
        for (name, bytes) in PROFILES {
            assert_eq!(fs::read(paths.profiles_directory.join(name)).unwrap(), *bytes);
        }
        assert_eq!(install(&paths).unwrap(), Vec::<&str>::new());
        let _ = fs::remove_dir_all(&paths.root);
    }

    /// Rule A (owner, 2027-01-02): a deleted profile comes back at the next start, as shipped.
    #[test]
    fn a_deleted_profile_comes_back() {
        let paths = temporary_paths("deleted");
        install(&paths).unwrap();
        let (name, bytes) = PROFILES[0];
        fs::remove_file(paths.profiles_directory.join(name)).unwrap();
        assert_eq!(install(&paths).unwrap(), vec![name]);
        assert_eq!(fs::read(paths.profiles_directory.join(name)).unwrap(), bytes);
        let _ = fs::remove_dir_all(&paths.root);
    }

    /// A profile the player changed stays theirs, start after start, even when Zaxnes ships a
    /// new version of it (here: the marker says an older version was written).
    #[test]
    fn a_profile_the_player_changed_is_never_overwritten() {
        let paths = temporary_paths("changed");
        install(&paths).unwrap();
        let (name, _) = PROFILES[0];
        let file = paths.profiles_directory.join(name);
        fs::write(&file, b"the player's own profile").unwrap();
        assert_eq!(install(&paths).unwrap(), Vec::<&str>::new());
        let marker = paths.root.join(MARKER_NAME);
        let text = fs::read_to_string(&marker).unwrap();
        fs::write(&marker, text.replacen(&hash(PROFILES[0].1), &hash(b"an older release"), 1))
            .unwrap();
        assert_eq!(install(&paths).unwrap(), Vec::<&str>::new());
        assert_eq!(fs::read(&file).unwrap(), b"the player's own profile");
        let _ = fs::remove_dir_all(&paths.root);
    }

    /// A profile still as an older release wrote it is brought up to date; so is every file of
    /// a marker from before the per-file record (one hash line).
    #[test]
    fn an_untouched_profile_is_brought_up_to_date() {
        let paths = temporary_paths("update");
        fs::create_dir_all(&paths.profiles_directory).unwrap();
        let (name, bytes) = PROFILES[0];
        let file = paths.profiles_directory.join(name);
        fs::write(&file, b"an older release").unwrap();
        fs::write(
            paths.root.join(MARKER_NAME),
            format!("{name}\t{}\n", hash(b"an older release")),
        )
        .unwrap();
        assert!(install(&paths).unwrap().contains(&name));
        assert_eq!(fs::read(&file).unwrap(), bytes);
        fs::write(&file, b"an older release").unwrap();
        fs::write(paths.root.join(MARKER_NAME), "0123456789abcdef\n").unwrap();
        assert!(install(&paths).unwrap().contains(&name));
        assert_eq!(fs::read(&file).unwrap(), bytes);
        let _ = fs::remove_dir_all(&paths.root);
    }
}
