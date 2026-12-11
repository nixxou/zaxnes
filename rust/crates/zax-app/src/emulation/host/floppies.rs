//! Lots SB2000 and MAPPERS-R: the floppy drive of the computers that have one (the SB-2000,
//! mapper 602; the Yuxing computers, mapper 169). Raw 3.5" images (`.ima`, `.img`) live in the
//! machine's folder, `systems/sb2000/floppies` and `systems/yuxing/floppies` (lot SYSTEMS), since
//! one machine's software does not run on the other; the disk in the drive is written back to its file when it
//! comes out (ejected, or another disk put in) if the machine wrote to it.

use std::path::{Path, PathBuf};

use super::{EmulationHost, GameCatalog, GameView};
use crate::user_data_paths::write_atomic;

/// The extensions of a raw floppy image.
const FLOPPY_EXTENSIONS: [&str; 2] = ["ima", "img"];

impl<C: GameCatalog, V: GameView> EmulationHost<C, V> {
    /// Whether the game in play runs on a computer with a floppy drive.
    #[must_use]
    pub fn has_floppy_drive(&self) -> bool {
        self.session
            .as_ref()
            .and_then(|session| session.core().zaxnes())
            .is_some_and(zax_nes::NesCore::has_floppy_drive)
    }

    /// Lot SYSTEMS: the machine of `systems` the game in play is, when it boots alone (a
    /// computer started from its BIOS).
    #[must_use]
    pub fn current_machine(&self) -> Option<&'static str> {
        let core = self
            .session
            .as_ref()
            .and_then(|session| session.core().zaxnes())?;
        if core.is_sb2000() {
            Some(crate::systems::SB2000)
        } else if core.has_yuxing_keyboard() {
            Some(crate::systems::YUXING)
        } else if core.is_subor_card() {
            Some(crate::systems::SB97)
        } else if core.is_bbk() {
            Some(crate::systems::BBK)
        } else {
            None
        }
    }

    /// The folder of the floppy images of the game in play's machine:
    /// `systems/sb2000/floppies`, `systems/yuxing/floppies`, or the `systems` folder for a game
    /// without a drive.
    #[must_use]
    pub fn floppies_folder(&self) -> PathBuf {
        use crate::systems::{folder_in, Media};
        let core = self
            .session
            .as_ref()
            .and_then(|session| session.core().zaxnes());
        if core.is_some_and(zax_nes::NesCore::is_sb2000) {
            folder_in(&self.paths.root, crate::systems::SB2000, Media::Floppies)
        } else if core.is_some_and(zax_nes::NesCore::has_yuxing_keyboard) {
            folder_in(&self.paths.root, crate::systems::YUXING, Media::Floppies)
        } else if core.is_some_and(zax_nes::NesCore::is_subor_card) {
            folder_in(&self.paths.root, crate::systems::SB97, Media::Floppies)
        } else if core.is_some_and(zax_nes::NesCore::is_bbk) {
            folder_in(&self.paths.root, crate::systems::BBK, Media::Floppies)
        } else {
            self.paths.root.join(crate::systems::SYSTEMS_FOLDER)
        }
    }

    /// The floppy images of the folder, by name.
    #[must_use]
    pub fn floppy_files(&self) -> Vec<PathBuf> {
        let mut files: Vec<PathBuf> = std::fs::read_dir(self.floppies_folder())
            .map(|entries| {
                entries
                    .filter_map(Result::ok)
                    .map(|entry| entry.path())
                    .filter(|path| {
                        path.extension().is_some_and(|extension| {
                            FLOPPY_EXTENSIONS
                                .iter()
                                .any(|known| extension.eq_ignore_ascii_case(known))
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();
        files.sort();
        files
    }

    /// The file of the disk in the drive, none when the drive is empty.
    #[must_use]
    pub fn floppy_in_drive(&self) -> Option<&Path> {
        self.floppy_path.as_deref()
    }

    /// Puts the image of `path` in the drive; the disk that was there comes out first, written
    /// back to its file if the machine wrote to it.
    ///
    /// # Errors
    /// The file could not be read or is not a floppy image, the game has no drive, or the disk
    /// that came out could not be written back.
    pub fn insert_floppy(&mut self, path: &Path) -> Result<(), String> {
        let image = std::fs::read(path).map_err(|error| error.to_string())?;
        let core = self
            .session
            .as_mut()
            .and_then(|session| session.core_mut().zaxnes_mut())
            .ok_or_else(|| crate::ui::strings::get("controls.floppy.no_drive"))?;
        let previous = core
            .insert_floppy(image, false)
            .map_err(|_| crate::ui::strings::get("controls.floppy.not_a_disk"))?;
        let previous_path = self.floppy_path.replace(path.to_path_buf());
        write_back(previous_path.as_deref(), previous.as_ref())
    }

    /// Takes the disk out of the drive, written back to its file if the machine wrote to it.
    ///
    /// # Errors
    /// The disk could not be written back.
    pub fn eject_floppy(&mut self) -> Result<(), String> {
        let disk = self
            .session
            .as_mut()
            .and_then(|session| session.core_mut().zaxnes_mut())
            .and_then(zax_nes::NesCore::eject_floppy);
        let path = self.floppy_path.take();
        write_back(path.as_deref(), disk.as_ref())
    }
}

impl<C: GameCatalog, V: GameView> EmulationHost<C, V> {
    /// Lot SYSTEMS: the archive's floppy images, by name, but for those a file of the machine's
    /// folder replaces (a copy the machine wrote to, which wins over the archive).
    #[must_use]
    pub fn archive_floppies(&self) -> Vec<String> {
        self.archive_media_of(&["ima", "img"], &self.floppies_folder())
    }

    /// Lot SYSTEMS: the archive's tapes, by name, but for those of the machine's folder.
    #[must_use]
    pub fn archive_tapes(&self) -> Vec<String> {
        self.archive_media_of(&[super::TAPE_EXTENSION], &self.tapes_folder())
    }

    fn archive_media_of(&self, extensions: &[&str], folder: &Path) -> Vec<String> {
        self.archive_media
            .iter()
            .filter(|file| {
                Path::new(&file.name).extension().is_some_and(|extension| {
                    extensions
                        .iter()
                        .any(|known| extension.eq_ignore_ascii_case(known))
                })
            })
            .filter(|file| !folder.join(&file.name).is_file())
            .map(|file| file.name.clone())
            .collect()
    }

    fn archive_bytes(&self, name: &str) -> Option<Vec<u8>> {
        self.archive_media
            .iter()
            .find(|file| file.name == name)
            .map(|file| file.bytes.clone())
    }

    /// Puts the archive's floppy `name` in the drive. What the machine writes to it goes to a
    /// copy of the same name in the machine's floppies folder, which then wins over the
    /// archive's; the archive is never rewritten.
    ///
    /// # Errors
    /// As [`Self::insert_floppy`].
    pub fn insert_archive_floppy(&mut self, name: &str) -> Result<(), String> {
        let image = self
            .archive_bytes(name)
            .ok_or_else(|| crate::ui::strings::get("controls.floppy.not_a_disk"))?;
        let target = self.floppies_folder().join(name);
        let core = self
            .session
            .as_mut()
            .and_then(|session| session.core_mut().zaxnes_mut())
            .ok_or_else(|| crate::ui::strings::get("controls.floppy.no_drive"))?;
        let previous = core
            .insert_floppy(image, false)
            .map_err(|_| crate::ui::strings::get("controls.floppy.not_a_disk"))?;
        let previous_path = self.floppy_path.replace(target);
        write_back(previous_path.as_deref(), previous.as_ref())
    }

    /// Plays the archive's tape `name`.
    ///
    /// # Errors
    /// The game has no Data Recorder.
    pub fn play_archive_tape(&mut self, name: &str) -> Result<(), String> {
        let samples = self
            .archive_bytes(name)
            .ok_or_else(|| crate::ui::strings::get("keyboard.no_recorder"))?;
        self.stop_tape()?;
        let core = self
            .session
            .as_mut()
            .and_then(|session| session.core_mut().zaxnes_mut())
            .ok_or_else(|| crate::ui::strings::get("keyboard.no_recorder"))?;
        if core.play_tape(&samples) {
            Ok(())
        } else {
            Err(crate::ui::strings::get("keyboard.no_recorder"))
        }
    }
}

/// Writes `disk` to `path` when the machine wrote to it.
fn write_back(
    path: Option<&Path>,
    disk: Option<&zax_nes::cartridges::mappers::FloppyDisk>,
) -> Result<(), String> {
    match (path, disk) {
        (Some(path), Some(disk)) if disk.modified() => {
            write_atomic(path, disk.bytes()).map_err(|error| error.to_string())
        }
        _ => Ok(()),
    }
}
