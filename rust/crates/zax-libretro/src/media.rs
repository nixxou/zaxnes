//! LIBRETRO-PORTABLE L9: the machines' media in the core, as the application's lot SYSTEMS
//! (`zax-app/src/emulation/host/media_open.rs`, `floppies.rs`, `tapes.rs`). Their folders are
//! `<system>/Zaxnes/systems/<id>/bios|tapes|floppies` (the application's `systems/` tree under the
//! core's `Zaxnes/` folder). A floppy or a tape opened as the content starts its machine from the
//! BIOS (a computer) or the host cartridge (Family BASIC, the PEC-586) of its `bios` folder; the
//! frontend's disk menu then lists the machine's media: the content's, an archive's, the folder's.

use std::path::{Path, PathBuf};

use zax_gamedb::systems::{self, Media};

/// The extensions of a floppy image: raw, or a `DiskDupe` image the core decodes.
pub const FLOPPY_EXTENSIONS: [&str; 3] = ["ima", "img", "ddi"];
/// The extension of a tape (`MesenCE`'s format).
pub const TAPE_EXTENSION: &str = "tape";

/// What a machine's media are.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Floppy,
    Tape,
}

/// The kind of medium of the file `name`, by its extension.
#[must_use]
pub fn kind_of(name: &str) -> Option<Kind> {
    let extension = Path::new(name)
        .extension()?
        .to_string_lossy()
        .to_lowercase();
    if FLOPPY_EXTENSIONS.contains(&extension.as_str()) {
        Some(Kind::Floppy)
    } else if extension == TAPE_EXTENSION {
        Some(Kind::Tape)
    } else {
        None
    }
}

/// Whether the floppy image `bytes` is an SB-2000 disk: its system's files are on it.
#[must_use]
pub fn is_sb2000_disk(bytes: &[u8]) -> bool {
    [&b"SB-WIN"[..], b"SBDOS", b"SB-DOS", b"SUBOR"]
        .iter()
        .any(|mark| bytes.windows(mark.len()).any(|window| window == *mark))
}

/// The folder `media` of the machine `id` under the frontend's system folder.
#[must_use]
pub fn folder(system: &Path, id: &str, media: Media) -> PathBuf {
    system
        .join("Zaxnes")
        .join(systems::SYSTEMS_FOLDER)
        .join(id)
        .join(media.folder())
}

/// Creates every machine's folders, empty, as the application does at start-up; a folder that
/// cannot be made is left out.
pub fn create_folders(system: &Path) {
    for machine in systems::MACHINES {
        for media in machine.media {
            let _ = std::fs::create_dir_all(folder(system, machine.id, *media));
        }
    }
}

/// A bare BIOS file as the core runs it: the Bit-79's (20 KiB) and the Doctor PC Jr.'s
/// (32 KiB) under the header their board needs (the application's `bit79_image`); any other
/// file as it is.
#[must_use]
pub fn bios_image(bytes: Vec<u8>) -> Vec<u8> {
    if bytes.len() == 20 * 1024 && !bytes.starts_with(b"NES\x1A") {
        if let Ok(image) = zax_nes::rom::package_bit79(&bytes) {
            return image;
        }
    }
    if bytes.len() == 32 * 1024 {
        if let Ok(image) = zax_nes::rom::package_drpcjr(&bytes) {
            return image;
        }
    }
    bytes
}

/// The file a machine starts from, as its image and its file name: the first BIOS of its
/// `bios` folder whose data the table knows, or for a machine hosted by a cartridge (no BIOS of
/// its own), the first `.nes` there. None when the folder has none.
#[must_use]
pub fn start_file(system: &Path, id: &str) -> Option<(Vec<u8>, String)> {
    let machine = systems::machine(id)?;
    let mut files: Vec<PathBuf> = std::fs::read_dir(folder(system, id, Media::Bios))
        .ok()?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_file())
        .collect();
    files.sort();
    files.into_iter().find_map(|path| {
        let name = path.file_name()?.to_string_lossy().into_owned();
        if machine.bios.is_empty() {
            let is_nes = Path::new(&name)
                .extension()
                .is_some_and(|extension| extension.eq_ignore_ascii_case("nes"));
            return is_nes.then(|| std::fs::read(&path).ok().map(|bytes| (bytes, name)))?;
        }
        let bytes = std::fs::read(&path).ok()?;
        let image = bios_image(bytes);
        let crc = zax_nes::builtin_patches::data_crc(&image);
        machine.bios_of_crc(crc).map(|_| (image, name))
    })
}

/// The machine the medium `bytes` of the kind `kind` belongs to: an SB-2000 disk by its system's
/// files, else the only machine whose start file is in place (for a tape, Family BASIC before
/// the PEC-586, the commoner). The message says which folder to fill when none can start.
///
/// # Errors
/// No machine, or several floppy machines, could start the medium.
pub fn machine_for(system: &Path, kind: Kind, bytes: &[u8]) -> Result<&'static str, String> {
    let candidates: &[&'static str] = match kind {
        Kind::Floppy => {
            if is_sb2000_disk(bytes) {
                return Ok(systems::SB2000);
            }
            &[
                systems::SB2000,
                systems::YUXING,
                systems::SB97,
                systems::BBK,
                systems::DRPCJR,
            ]
        }
        Kind::Tape => &[systems::FAMILY_BASIC, systems::PEC586, systems::BIT79],
    };
    let ready: Vec<&'static str> = candidates
        .iter()
        .copied()
        .filter(|id| start_file(system, id).is_some())
        .collect();
    match (ready.as_slice(), kind) {
        ([one], _) | ([one, ..], Kind::Tape) => Ok(one),
        ([], _) => Err(format!(
            "no machine to run it: put its BIOS (or for a tape the Family BASIC cartridge) in \
             Zaxnes/systems/<{}>/bios of the system folder",
            candidates.join("|")
        )),
        _ => Err(format!(
            "several machines could run this floppy ({}): open its machine's BIOS, then the \
             floppy from the disk menu, or put the floppy in that machine's floppies folder",
            ready.join(", ")
        )),
    }
}

/// The machine of the computer or host cartridge `nes` runs, with its kind of media: a floppy
/// drive's computer, or a Data Recorder's (the folders the application chooses).
#[must_use]
pub fn machine_of(
    nes: &zax_nes::NesCore,
    recorder: Option<zax_nes::input::TapeWiring>,
) -> Option<(&'static str, Kind)> {
    use zax_nes::input::TapeWiring;
    if nes.has_floppy_drive() {
        let id = if nes.is_sb2000() {
            systems::SB2000
        } else if nes.has_yuxing_keyboard() {
            systems::YUXING
        } else if nes.is_subor_card() {
            systems::SB97
        } else if nes.is_bbk() {
            systems::BBK
        } else if nes.is_drpcjr() {
            systems::DRPCJR
        } else {
            return None;
        };
        return Some((id, Kind::Floppy));
    }
    let id = match recorder? {
        TapeWiring::Family => systems::FAMILY_BASIC,
        TapeWiring::Pec586 | TapeWiring::Pec586Board | TapeWiring::Pec586BoardLarge => {
            systems::PEC586
        }
        TapeWiring::Bit79 => systems::BIT79,
    };
    Some((id, Kind::Tape))
}

/// One medium of the disk menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Medium {
    /// What the menu calls it: its file name.
    pub label: String,
    /// Its bytes (empty for the new recording).
    pub bytes: Vec<u8>,
    /// Where a floppy the machine wrote to is written back; none for a tape.
    pub write_to: Option<PathBuf>,
    /// The last entry of a tape machine's menu: a new recording.
    pub new_recording: bool,
}

/// Where the machine's writes to the floppy file `path` go: the file itself, but for a
/// `DiskDupe` image, a raw `.img` of the same name beside it (as the application).
#[must_use]
pub fn writable_copy(path: &Path) -> PathBuf {
    if path
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("ddi"))
    {
        path.with_extension("img")
    } else {
        path.to_path_buf()
    }
}

/// The media of the machine's disk menu: `first` (the content), then `packed` (an archive's,
/// written back to the machine's folder), then the files of the machine's folder not already
/// there; for a tape machine, the new recording last.
#[must_use]
pub fn shelf(
    system: Option<&Path>,
    id: &str,
    kind: Kind,
    first: Option<Medium>,
    packed: Vec<(String, Vec<u8>)>,
) -> Vec<Medium> {
    let media = match kind {
        Kind::Floppy => Media::Floppies,
        Kind::Tape => Media::Tapes,
    };
    let own = system.map(|system| folder(system, id, media));
    let mut list: Vec<Medium> = first.into_iter().collect();
    for (name, bytes) in packed {
        let name = crate::archive::base_name(&name).to_owned();
        let write_to = own.as_ref().map(|folder| writable_copy(&folder.join(&name)));
        // A copy the machine wrote to wins over the archive's, which is never rewritten.
        let bytes = write_to
            .as_ref()
            .and_then(|copy| std::fs::read(copy).ok())
            .unwrap_or(bytes);
        list.push(Medium {
            label: name,
            bytes,
            write_to: (kind == Kind::Floppy).then_some(write_to).flatten(),
            new_recording: false,
        });
    }
    if let Some(folder) = &own {
        let mut files: Vec<PathBuf> = std::fs::read_dir(folder)
            .map(|entries| {
                entries
                    .filter_map(Result::ok)
                    .map(|entry| entry.path())
                    .filter(|path| {
                        path.file_name()
                            .and_then(|name| kind_of(&name.to_string_lossy()))
                            == Some(kind)
                    })
                    .collect()
            })
            .unwrap_or_default();
        files.sort();
        for path in files {
            let label = path
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default();
            if list.iter().any(|medium| medium.label.eq_ignore_ascii_case(&label)) {
                continue;
            }
            let Ok(bytes) = std::fs::read(&path) else {
                continue;
            };
            list.push(Medium {
                label,
                bytes,
                write_to: (kind == Kind::Floppy).then(|| writable_copy(&path)),
                new_recording: false,
            });
        }
    }
    if kind == Kind::Tape {
        list.push(Medium {
            label: "New recording".to_owned(),
            bytes: Vec::new(),
            write_to: None,
            new_recording: true,
        });
    }
    list
}

/// The file a recording stopped now is written to: `<tapes folder>/<game> <seconds>.tape`.
#[must_use]
pub fn recording_path(system: &Path, id: &str, game: &str) -> PathBuf {
    let seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_secs());
    folder(system, id, Media::Tapes).join(format!("{game} {seconds}.{TAPE_EXTENSION}"))
}

/// Writes `bytes` to `path` through a file beside it renamed over it, so that a crash leaves the
/// old file or the new one, never half of one.
fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let temporary = path.with_extension("zaxnes-writing");
    std::fs::write(&temporary, bytes)?;
    std::fs::rename(&temporary, path)
}

/// The disk menu of a machine's media: the list, the medium chosen, whether the drive's tray is
/// open (a floppy out, the tape stopped), and the one in the machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shelf {
    pub machine: &'static str,
    pub kind: Kind,
    pub media: Vec<Medium>,
    pub chosen: usize,
    pub ejected: bool,
    pub inserted: Option<usize>,
    /// The game's file name without its extension: a new recording is named after it.
    pub game: String,
    pub system: Option<PathBuf>,
}

impl Shelf {
    /// The menu of `media`, the tray open and nothing in the machine.
    #[must_use]
    pub fn new(
        machine: &'static str,
        kind: Kind,
        media: Vec<Medium>,
        game: &str,
        system: Option<PathBuf>,
    ) -> Self {
        Self {
            machine,
            kind,
            media,
            chosen: 0,
            ejected: true,
            inserted: None,
            game: game.to_owned(),
            system,
        }
    }

    /// The label of medium `index`.
    #[must_use]
    pub fn label(&self, index: usize) -> Option<&str> {
        self.media.get(index).map(|medium| medium.label.as_str())
    }

    /// Chooses the medium `index`; with the tray shut, it goes in at once in place of the one
    /// there. `false` for an index past the list.
    ///
    /// # Errors
    /// The medium could not go in (see [`Shelf::set_ejected`]).
    pub fn choose(&mut self, core: &mut crate::core::Core, index: usize) -> Result<bool, String> {
        if index >= self.media.len() {
            return Ok(false);
        }
        self.chosen = index;
        if !self.ejected {
            self.take_out(core)?;
            self.put_in(core)?;
        }
        Ok(true)
    }

    /// Opens the tray (the medium comes out: a floppy is written back if the machine wrote to
    /// it, a recording is saved as a new tape) or shuts it on the medium chosen (a floppy goes in
    /// the drive, a tape plays, the new recording records).
    ///
    /// # Errors
    /// What could not be done, for the player: the medium refused, or a file not written.
    pub fn set_ejected(&mut self, core: &mut crate::core::Core, ejected: bool) -> Result<(), String> {
        if ejected == self.ejected {
            return Ok(());
        }
        self.ejected = ejected;
        if ejected {
            self.take_out(core)
        } else {
            self.put_in(core)
        }
    }

    /// The medium in the machine comes out.
    fn take_out(&mut self, core: &mut crate::core::Core) -> Result<(), String> {
        let Some(index) = self.inserted.take() else {
            return Ok(());
        };
        match self.kind {
            Kind::Floppy => {
                let disk = core.eject_floppy();
                self.write_back(index, disk.as_ref())
            }
            Kind::Tape => self.keep_recording(core.stop_tape()),
        }
    }

    /// The medium chosen goes in.
    fn put_in(&mut self, core: &mut crate::core::Core) -> Result<(), String> {
        let index = self.chosen;
        let Some(medium) = self.media.get(index) else {
            return Ok(());
        };
        match self.kind {
            Kind::Floppy => {
                // The drive is empty: the tray was opened first, which took the last disk out.
                let _empty = core
                    .insert_floppy(medium.bytes.clone())
                    .map_err(|why| format!("{}: {why}", medium.label))?;
                self.inserted = Some(index);
            }
            Kind::Tape => {
                let started = if medium.new_recording {
                    core.record_tape()
                } else {
                    core.play_tape(&medium.bytes)
                };
                if !started {
                    return Err("the game has no Data Recorder".to_owned());
                }
                self.inserted = Some(index);
            }
        }
        Ok(())
    }

    /// The floppy `index` came out as `disk`: its bytes kept, and written to its file when the
    /// machine wrote to it.
    fn write_back(
        &mut self,
        index: usize,
        disk: Option<&zax_nes::cartridges::mappers::FloppyDisk>,
    ) -> Result<(), String> {
        let (Some(disk), Some(medium)) = (disk, self.media.get_mut(index)) else {
            return Ok(());
        };
        if !disk.modified() {
            return Ok(());
        }
        medium.bytes = disk.bytes().to_vec();
        match &medium.write_to {
            Some(path) => write_atomic(path, &medium.bytes)
                .map_err(|error| format!("{}: {error}", path.display())),
            None => Ok(()),
        }
    }

    /// A recording stopped: written as a new tape of the machine's folder, put in the list
    /// before the new recording.
    fn keep_recording(&mut self, samples: Option<Vec<u8>>) -> Result<(), String> {
        let (Some(samples), Some(system)) = (samples, &self.system) else {
            return Ok(());
        };
        let path = recording_path(system, self.machine, &self.game);
        write_atomic(&path, &samples).map_err(|error| format!("{}: {error}", path.display()))?;
        let label = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        let at = self.media.len().saturating_sub(1);
        self.media.insert(
            at,
            Medium {
                label,
                bytes: samples,
                write_to: None,
                new_recording: false,
            },
        );
        if self.chosen >= at {
            self.chosen += 1;
        }
        Ok(())
    }

    /// A free place at the end of the list (the frontend's "append disc"), before the new
    /// recording of a tape machine; its index.
    pub fn add(&mut self) -> usize {
        let at = if self.kind == Kind::Tape {
            self.media.len().saturating_sub(1)
        } else {
            self.media.len()
        };
        self.media.insert(
            at,
            Medium {
                label: String::new(),
                bytes: Vec::new(),
                write_to: None,
                new_recording: false,
            },
        );
        if self.chosen >= at && self.kind == Kind::Tape && self.media.len() > 1 {
            self.chosen += 1;
        }
        at
    }

    /// Puts the file `bytes` of `path` (or `name`) at `index`; `false` past the list or on the
    /// new recording.
    pub fn replace(&mut self, index: usize, name: &str, bytes: Vec<u8>, path: Option<&Path>) -> bool {
        let kind = self.kind;
        let Some(medium) = self.media.get_mut(index) else {
            return false;
        };
        if medium.new_recording {
            return false;
        }
        *medium = Medium {
            label: name.to_owned(),
            bytes,
            write_to: (kind == Kind::Floppy).then(|| path.map(writable_copy)).flatten(),
            new_recording: false,
        };
        true
    }

    /// The game ends: the floppy written back, a recording saved.
    ///
    /// # Errors
    /// As [`Shelf::set_ejected`].
    pub fn close(&mut self, core: &mut crate::core::Core) -> Result<(), String> {
        self.ejected = true;
        self.take_out(core)
    }
}
#[cfg(test)]
#[allow(clippy::unwrap_used)] // test code
mod tests {
    use super::*;

    #[test]
    fn a_medium_is_known_by_its_extension_and_a_disk_by_its_system() {
        assert_eq!(Some(Kind::Floppy), kind_of("disks/01WPS.IMA"));
        assert_eq!(Some(Kind::Floppy), kind_of("a.ddi"));
        assert_eq!(Some(Kind::Tape), kind_of("b.tape"));
        assert_eq!(None, kind_of("c.nes"));
        let mut disk = vec![0_u8; 4096];
        disk[1000..1010].copy_from_slice(b"SB-WIN.EXE");
        assert!(is_sb2000_disk(&disk));
        assert!(!is_sb2000_disk(&[0_u8; 4096]));
        assert_eq!(PathBuf::from("x/a.img"), writable_copy(Path::new("x/a.ddi")));
    }

    #[test]
    fn the_shelf_lists_the_content_the_archive_and_the_folder_once() {
        let system = std::env::temp_dir().join(format!("zaxnes-media-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&system);
        create_folders(&system);
        let floppies = folder(&system, systems::SB2000, Media::Floppies);
        std::fs::write(floppies.join("b.ima"), b"folder b").unwrap();
        std::fs::write(floppies.join("a.ima"), b"folder a").unwrap();
        std::fs::write(floppies.join("notes.txt"), b"not a disk").unwrap();
        let first = Medium {
            label: "game.ima".to_owned(),
            bytes: b"content".to_vec(),
            write_to: None,
            new_recording: false,
        };
        let list = shelf(
            Some(&system),
            systems::SB2000,
            Kind::Floppy,
            Some(first),
            vec![("disks/a.ima".to_owned(), b"archive a".to_vec())],
        );
        let labels: Vec<&str> = list.iter().map(|medium| medium.label.as_str()).collect();
        assert_eq!(vec!["game.ima", "a.ima", "b.ima"], labels);
        // The folder's a.ima is the copy the machine wrote to the archive's: it wins.
        assert_eq!(b"folder a".as_slice(), list[1].bytes.as_slice());
        assert_eq!(Some(floppies.join("a.ima")), list[1].write_to);

        let tapes = shelf(Some(&system), systems::FAMILY_BASIC, Kind::Tape, None, Vec::new());
        assert_eq!(1, tapes.len());
        assert!(tapes[0].new_recording);
        // No BIOS in place: no machine starts a floppy, and the message names the folders.
        let refused = machine_for(&system, Kind::Floppy, &[0_u8; 4096]).unwrap_err();
        assert!(refused.contains("sb2000"), "{refused}");
        let _ = std::fs::remove_dir_all(&system);
    }
}
