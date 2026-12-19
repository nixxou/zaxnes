//! Lot SYSTEMS (owner request, 2026-12-10, `docs/progress/SYSTEMS.md`): the machines that need a
//! BIOS, tapes or floppies, and their folders in the user data root, `systems/<id>/bios`,
//! `systems/<id>/tapes`, `systems/<id>/floppies`. The folders are created, empty, at start-up.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

pub use zax_gamedb::systems::*;

/// A file found in a machine's `bios` folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoundBios {
    /// Where it is.
    pub path: PathBuf,
    /// Its size in bytes.
    pub size: u64,
    /// The CRC-32 and the MD5 (hex) of its data.
    pub data_crc: u32,
    pub data_md5: String,
    /// The known BIOS it is: by its digest, or by its name and size when the BIOS has no known
    /// digest.
    pub known: Option<&'static KnownBios>,
}

/// The files of `folder`, each with its digests and the known BIOS of `machine` it is.
#[must_use]
pub fn scan_bios(machine: &Machine, folder: &Path) -> Vec<FoundBios> {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return Vec::new();
    };
    let paths: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_file())
        .collect();
    found_bios(machine, paths)
}

/// The known BIOS of `machine` in `folder` by their expected file names only: a folder with
/// other files (the program's own) is not read through.
#[must_use]
pub fn scan_known_bios(machine: &Machine, folder: &Path) -> Vec<FoundBios> {
    let paths = machine
        .bios
        .iter()
        .map(|bios| folder.join(bios.file))
        .filter(|path| path.is_file())
        .collect();
    found_bios(machine, paths)
}

/// `paths` with their digests and the known BIOS of `machine` each one is.
fn found_bios(machine: &Machine, paths: Vec<PathBuf>) -> Vec<FoundBios> {
    let mut found: Vec<FoundBios> = paths
        .into_iter()
        .filter_map(|path| {
            let bytes = std::fs::read(&path).ok()?;
            let data_crc = zax_nes::builtin_patches::data_crc(&bytes);
            let data_md5 = hex(&zax_nes::builtin_patches::data_md5(&bytes));
            let size = bytes.len() as u64;
            let name = path.file_name()?.to_string_lossy().into_owned();
            let known = machine.bios_of_crc(data_crc).or_else(|| {
                machine.bios.iter().find(|bios| {
                    bios.data_crc.is_none()
                        && bios.size == size
                        && bios.file.eq_ignore_ascii_case(&name)
                })
            });
            Some(FoundBios {
                path,
                size,
                data_crc,
                data_md5,
                known,
            })
        })
        .collect();
    found.sort_by(|a, b| a.path.cmp(&b.path));
    found
}

/// Lowercase hex of `bytes`.
fn hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut text, byte| {
        use std::fmt::Write as _;
        let _ = write!(text, "{byte:02x}");
        text
    })
}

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
    let _ = std::fs::create_dir_all(
        root.join(SYSTEMS_FOLDER)
            .join(EVERDRIVE_SD[0])
            .join(EVERDRIVE_SD[1]),
    );
    for machine in MACHINES {
        for media in machine.media {
            let _ = std::fs::create_dir_all(folder_in(root, machine.id, *media));
        }
    }
}

/// The EverDrive N8 Pro's SD card (lot EVERDRIVE), `systems/everdrive/sd`.
pub const EVERDRIVE_SD: [&str; 2] = ["everdrive", "sd"];

/// [`EVERDRIVE_SD`] under the user data root, once that is known.
#[must_use]
pub fn everdrive_sd() -> Option<PathBuf> {
    SYSTEMS_ROOT
        .get()
        .map(|systems| systems.join(EVERDRIVE_SD[0]).join(EVERDRIVE_SD[1]))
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

    #[test]
    fn a_yuxing_bios_is_known_by_its_data_whatever_its_header() {
        let (machine, bios) = machine_of_bios(0x6085_FEE8).unwrap();
        assert_eq!((YUXING, "YX-98"), (machine.id, bios.label));
        assert_eq!(SB2000, machine_of_bios(0x8D16_78BC).unwrap().0.id);
        assert!(machine_of_bios(0x1234_5678).is_none());
    }

    #[test]
    fn a_bios_without_a_digest_is_known_by_its_name_and_size() {
        let folder = std::env::temp_dir().join(format!("zaxnes-bios-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("disksys.rom"), vec![0u8; 8192]).unwrap();
        std::fs::write(folder.join("other.bin"), vec![0u8; 100]).unwrap();
        let found = scan_bios(machine(FDS).unwrap(), &folder);
        assert_eq!(2, found.len());
        assert_eq!(Some("disksys.rom"), found[0].known.map(|bios| bios.file));
        assert!(found[1].known.is_none());
        let _ = std::fs::remove_dir_all(folder);
    }
}
