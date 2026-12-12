//! Lot SYSTEMS, step 5 (owner's point 4): a floppy image or a tape opened as a game. Neither says
//! which machine it belongs to, so the machine is found from where the file is (a
//! `systems/<id>/...` folder), else from its content (an SB-2000 disk carries its system's
//! files), else from the only machine whose BIOS is there to run it. The machine is then started
//! from its BIOS (a computer) or its own cartridge (Family BASIC, the PEC-586) in
//! `systems/<id>/bios`, and the medium follows: a floppy goes in the drive, a tape waits in the
//! tape panel for the player to type `LOAD` and press Play.

use std::path::{Path, PathBuf};

use super::{EmulationHost, GameCatalog, GameView};
use crate::systems::{self, Media};

/// A medium opened as a game, waiting for its machine to start.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct PendingMedium {
    pub path: PathBuf,
    pub media: Media,
}

/// The kind of medium of `path`, by its extension.
fn media_of(path: &Path) -> Option<Media> {
    let extension = path.extension()?.to_string_lossy().to_lowercase();
    match extension.as_str() {
        "ima" | "img" | "ddi" => Some(Media::Floppies),
        "tape" => Some(Media::Tapes),
        _ => None,
    }
}

/// Whether the floppy image `bytes` is an SB-2000 disk: its system's files are on it.
fn is_sb2000_disk(bytes: &[u8]) -> bool {
    [&b"SB-WIN"[..], b"SBDOS", b"SB-DOS", b"SUBOR"]
        .iter()
        .any(|mark| bytes.windows(mark.len()).any(|window| window == *mark))
}

impl<C: GameCatalog, V: GameView> EmulationHost<C, V> {
    /// Opens `path` if it is a floppy image or a tape, and answers whether it was one.
    pub(super) fn open_medium(&mut self, path: &str) -> bool {
        let file = Path::new(path);
        let Some(media) = media_of(file) else {
            return false;
        };
        match self.machine_for_medium(file, media) {
            Err(message) => self.show_notification(&message, true),
            Ok(id) => match self.machine_start_file(id) {
                None => {
                    let name = systems::machine(id).map_or(id, |machine| machine.name);
                    let message = crate::ui::strings::format(
                        &crate::ui::strings::get("systems.start_missing"),
                        &[name, id],
                    );
                    self.show_notification(&message, true);
                }
                Some(start) => {
                    self.pending_medium = Some(PendingMedium {
                        path: file.to_path_buf(),
                        media,
                    });
                    self.open_rom_from_command_line(&start.to_string_lossy());
                }
            },
        }
        true
    }

    /// The machine the medium `path` of the kind `media` belongs to.
    fn machine_for_medium(&self, path: &Path, media: Media) -> Result<&'static str, String> {
        // In a machine's folder: that machine.
        let systems_root = self.paths.root.join(systems::SYSTEMS_FOLDER);
        if let Ok(inside) = path.strip_prefix(&systems_root) {
            if let Some(id) = inside.iter().next().and_then(|first| first.to_str()) {
                if let Some(machine) = systems::machine(id) {
                    return Ok(machine.id);
                }
            }
        }
        let candidates: &[&'static str] = match media {
            Media::Floppies => &[
                systems::SB2000,
                systems::YUXING,
                systems::SB97,
                systems::BBK,
            ],
            Media::Tapes => &[systems::FAMILY_BASIC, systems::PEC586],
            Media::Bios => &[],
        };
        if media == Media::Floppies {
            let bytes = std::fs::read(path).map_err(|error| error.to_string())?;
            if is_sb2000_disk(&bytes) {
                return Ok(systems::SB2000);
            }
        }
        // The machines able to start now; Family BASIC first for a tape, the commoner.
        let ready: Vec<&'static str> = candidates
            .iter()
            .copied()
            .filter(|id| self.machine_start_file(id).is_some())
            .collect();
        match ready.as_slice() {
            [one] => Ok(one),
            [first, ..] if media == Media::Tapes => Ok(first),
            _ => Err(crate::ui::strings::get("systems.which_machine")),
        }
    }

    /// The file a machine starts from: its first recognised BIOS in `systems/<id>/bios`, or for a
    /// machine whose host is a cartridge (no BIOS of its own), the first game file there.
    fn machine_start_file(&self, id: &str) -> Option<PathBuf> {
        let machine = systems::machine(id)?;
        let folder = systems::folder_in(&self.paths.root, id, Media::Bios);
        if !machine.bios.is_empty() {
            return systems::scan_bios(machine, &folder)
                .into_iter()
                .find(|found| found.known.is_some())
                .map(|found| found.path);
        }
        let mut games: Vec<PathBuf> = std::fs::read_dir(&folder)
            .ok()?
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|path| {
                path.extension().is_some_and(|extension| {
                    ["nes", "zip", "7z"]
                        .iter()
                        .any(|known| extension.eq_ignore_ascii_case(known))
                })
            })
            .collect();
        games.sort();
        games.into_iter().next()
    }

    /// Once the machine a medium was opened with runs: the floppy goes in its drive, the tape is
    /// offered in the tape panel. Dropped if the game that started has neither.
    pub(super) fn apply_pending_medium(&mut self) {
        if self.loading || self.session.is_none() {
            return;
        }
        let Some(pending) = self.pending_medium.take() else {
            return;
        };
        match pending.media {
            Media::Floppies if self.has_floppy_drive() => {
                if let Err(error) = self.insert_floppy(&pending.path) {
                    self.show_notification(&error, true);
                }
            }
            Media::Tapes if self.expects_data_recorder() => {
                self.opened_tape = Some(pending.path);
                self.show_notification(&crate::ui::strings::get("systems.tape_ready"), false);
            }
            _ => {}
        }
    }

    /// A tape opened as a game, offered in the tape panel beside the machine's folder ones.
    #[must_use]
    pub fn opened_tape(&self) -> Option<&Path> {
        self.opened_tape.as_deref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_medium_is_known_by_its_extension() {
        assert_eq!(Some(Media::Floppies), media_of(Path::new("a/01WPS.IMA")));
        assert_eq!(Some(Media::Tapes), media_of(Path::new("b.tape")));
        assert_eq!(None, media_of(Path::new("c.nes")));
    }

    #[test]
    fn an_sb2000_disk_carries_its_system() {
        let mut disk = vec![0u8; 4096];
        disk[1000..1010].copy_from_slice(b"SB-WIN.EXE");
        assert!(is_sb2000_disk(&disk));
        assert!(!is_sb2000_disk(&[0u8; 4096]));
    }
}
