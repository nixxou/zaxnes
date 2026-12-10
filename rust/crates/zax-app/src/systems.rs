//! Lot SYSTEMS (owner request, 2026-12-10, `docs/progress/SYSTEMS.md`): the machines that need a
//! BIOS, tapes or floppies, and their folders in the user data root, `systems/<id>/bios`,
//! `systems/<id>/tapes`, `systems/<id>/floppies`. The folders are created, empty, at start-up.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// The name of the folder of the machines, in the user data root.
pub const SYSTEMS_FOLDER: &str = "systems";

/// A kind of file a machine keeps in a folder of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Media {
    /// Its BIOS, or the cartridge that hosts its tapes.
    Bios,
    /// Its tapes.
    Tapes,
    /// Its 3.5" floppy images.
    Floppies,
}

impl Media {
    /// The folder's name.
    #[must_use]
    pub const fn folder(self) -> &'static str {
        match self {
            Self::Bios => "bios",
            Self::Tapes => "tapes",
            Self::Floppies => "floppies",
        }
    }
}

/// A machine and the folders it has.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Machine {
    /// The folder's name, `systems/<id>`.
    pub id: &'static str,
    /// The kinds of files it keeps.
    pub media: &'static [Media],
}

/// The Famicom Disk System.
pub const FDS: &str = "fds";
/// The Study Box.
pub const STUDY_BOX: &str = "study-box";
/// The Family BASIC keyboard and the Data Recorder.
pub const FAMILY_BASIC: &str = "family-basic";
/// The Dongda PEC-586.
pub const PEC586: &str = "pec586";
/// The Bit-79 (its tapes; the machine itself is not emulated yet).
pub const BIT79: &str = "bit79";
/// Subor's SB-2000.
pub const SB2000: &str = "sb2000";
/// The Yuxing computers.
pub const YUXING: &str = "yuxing";

/// The machines whose folders are created at start-up.
pub const MACHINES: &[Machine] = &[
    Machine {
        id: FDS,
        media: &[Media::Bios],
    },
    Machine {
        id: STUDY_BOX,
        media: &[Media::Bios],
    },
    Machine {
        id: FAMILY_BASIC,
        media: &[Media::Bios, Media::Tapes],
    },
    Machine {
        id: PEC586,
        media: &[Media::Bios, Media::Tapes],
    },
    Machine {
        id: SB2000,
        media: &[Media::Bios, Media::Floppies],
    },
    Machine {
        id: YUXING,
        media: &[Media::Bios, Media::Floppies],
    },
];

/// The folder of the machines, set once the user data root is known: what the code that has no
/// [`crate::user_data_paths::UserDataPaths`] at hand (the reading of a disk image's BIOS) uses.
static SYSTEMS_ROOT: OnceLock<PathBuf> = OnceLock::new();

/// The folder `media` of the machine `id` under the user data root `root`.
#[must_use]
pub fn folder_in(root: &Path, id: &str, media: Media) -> PathBuf {
    root.join(SYSTEMS_FOLDER).join(id).join(media.folder())
}

/// Creates every machine's folders under `root`, empty; remembers `root` for [`folder`]. A folder
/// that cannot be created is left out: the program runs without it.
pub fn create_folders(root: &Path) {
    let _ = SYSTEMS_ROOT.set(root.join(SYSTEMS_FOLDER));
    for machine in MACHINES {
        for media in machine.media {
            let _ = std::fs::create_dir_all(folder_in(root, machine.id, *media));
        }
    }
}

/// The folder `media` of the machine `id`, once the user data root is known.
#[must_use]
pub fn folder(id: &str, media: Media) -> Option<PathBuf> {
    SYSTEMS_ROOT
        .get()
        .map(|systems| systems.join(id).join(media.folder()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_machine_gets_its_folders() {
        let root = std::env::temp_dir().join(format!("zaxnes-systems-{}", std::process::id()));
        create_folders(&root);
        for machine in MACHINES {
            for media in machine.media {
                assert!(folder_in(&root, machine.id, *media).is_dir());
            }
        }
        assert!(folder_in(&root, SB2000, Media::Floppies).ends_with("systems/sb2000/floppies"));
        let _ = std::fs::remove_dir_all(root);
    }
}
