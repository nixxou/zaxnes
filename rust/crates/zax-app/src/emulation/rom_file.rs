//! Reading a ROM from disk, bare or in a `.zip` or `.7z` archive (SPEC-07 REQ-LOOP-023).
//!
//! A bare file is read as it always was: one comparison of its extension, then the file. An
//! archive is opened only when a game is loaded or studied, never while one runs: its game ends
//! up in the same bytes in memory as a bare file's.
//!
//! One game of an archive holding several (lot LAUNCH-OUTSIDE) is named as a file of the archive
//! read as a folder, `<archive>/<entry>`: its options, its saves and its states are its own, named
//! after the entry.

use std::fs;
use std::io::{Cursor, Read, Seek};
use std::path::{Path, PathBuf};

use zip::ZipArchive;

mod extras;

/// Notification text of a damaged zip.
pub const CORRUPTED_ZIP_MESSAGE: &str = "Corrupted zip file";
/// Notification text of an archive that cannot be extracted.
pub const UNCOMPRESSION_FAILED_MESSAGE: &str = "Uncompression is not successful";
/// Notification text of a file that is not a ROM.
pub const INVALID_ROM_MESSAGE: &str = "Invalid rom file.";
/// Notification text of a RAR archive (owner decision: zip and 7z only).
pub const RAR_UNSUPPORTED_MESSAGE: &str = "RAR archives are not supported: use zip or 7z";

/// The extensions of the games Zaxnes loads, bare or in an archive.
pub const GAME_EXTENSIONS: [&str; 6] = ["nes", "unf", "unif", "studybox", "fds", "qd"];
/// The archives a game can come in.
pub const ARCHIVE_EXTENSIONS: [&str; 2] = ["zip", "7z"];
/// A 3D profile packed with the game: it wins over the profile chosen for the ROM.
pub const PROFILE_EXTENSION: &str = "3dn";
/// A hack pack packed with the game: it takes the place of the catalogue's pack for it.
pub const PACK_EXTENSION: &str = "zxpk";

/// The first bytes of a zip.
const ZIP_MAGIC: &[u8] = b"PK\x03\x04";
/// The first bytes of a 7z.
const SEVEN_ZIP_MAGIC: &[u8] = &[b'7', b'z', 0xBC, 0xAF, 0x27, 0x1C];

/// The largest file read out of an archive.
const MAX_ENTRY_BYTES: u64 = 64 * 1024 * 1024;

/// A ROM read from disk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RomData {
    /// The bytes of the image.
    pub image: Vec<u8>,
    /// The name the core loads it under.
    pub name: String,
}

/// A file found beside the game in its archive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackedFile {
    /// Its name in the archive, without the folders.
    pub name: String,
    /// Its bytes.
    pub bytes: Vec<u8>,
}

/// What a ROM file holds: the game and, from an archive, a profile and a hack pack.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameContent {
    /// The game.
    pub rom: RomData,
    /// The first `.3dn` of the archive.
    pub profile: Option<PackedFile>,
    /// The first `.zxpk` of the archive.
    pub pack: Option<PackedFile>,
    /// Lot SYSTEMS: the archive's floppy images and tapes (`.ima`, `.img`, `.tape`), offered to
    /// the machine the archive's game runs on beside those of its `systems` folders.
    pub media: Vec<PackedFile>,
}

/// The extensions of the media an archive may carry beside its game (lot SYSTEMS).
pub const MEDIA_EXTENSIONS: [&str; 4] = ["ima", "img", "ddi", "tape"];

/// The lower-case extension of `name`.
fn extension_of(name: &str) -> String {
    Path::new(name)
        .extension()
        .map(|extension| extension.to_string_lossy().to_lowercase())
        .unwrap_or_default()
}

fn has_extension(path: &Path, known: &[&str]) -> bool {
    path.extension().is_some_and(|extension| {
        known
            .iter()
            .any(|known| extension.eq_ignore_ascii_case(known))
    })
}

/// Whether `path` is an archive Zaxnes opens (by its extension).
#[must_use]
pub fn is_archive(path: &Path) -> bool {
    has_extension(path, &ARCHIVE_EXTENSIONS)
}

/// Whether `path` names a game or an archive (by its extension): what the lists of ROMs show.
#[must_use]
pub fn is_rom_file(path: &Path) -> bool {
    has_extension(path, &GAME_EXTENSIONS) || is_archive(path)
}

/// The archive and the entry `path` names when it is a game of an archive read as a folder
/// (`<archive>/<entry>`, the entry with `/` between its folders); none for a file of the disk.
#[must_use]
pub fn archive_member(path: &Path) -> Option<(PathBuf, String)> {
    if path.is_file() {
        return None;
    }
    let archive = path
        .ancestors()
        .skip(1)
        .find(|folder| is_archive(folder) && folder.is_file())?;
    let entry: Vec<String> = path
        .strip_prefix(archive)
        .ok()?
        .components()
        .map(|part| part.as_os_str().to_string_lossy().into_owned())
        .collect();
    (!entry.is_empty()).then(|| (archive.to_path_buf(), entry.join("/")))
}

/// The file of the disk that holds `path`: the archive of a game of an archive, else `path`.
#[must_use]
pub fn container_of(path: &Path) -> PathBuf {
    archive_member(path).map_or_else(|| path.to_path_buf(), |(archive, _)| archive)
}

/// The path of the game `entry` of the archive `archive` (see [`archive_member`]).
#[must_use]
pub fn member_path(archive: &Path, entry: &str) -> PathBuf {
    entry
        .split(['/', '\\'])
        .filter(|part| !part.is_empty())
        .fold(archive.to_path_buf(), |path, part| path.join(part))
}

/// The entries of the archive `path` that have a game's extension, in the archive's order.
///
/// # Errors
/// As [`read`].
pub fn games_in(path: &Path) -> Result<Vec<String>, String> {
    let Some(archive) = open_archive(path)? else {
        return Ok(Vec::new());
    };
    let names = archive.names();
    Ok(names
        .into_iter()
        .filter(|name| GAME_EXTENSIONS.contains(&extension_of(name).as_str()))
        .collect())
}

/// The games of the archive `path` (its entries with a game's extension, in its order) with the
/// CRC-32 of the whole file the archive keeps for each, read from its directory alone.
///
/// # Errors
/// As [`read`].
pub fn games_with_crc(path: &Path) -> Result<Vec<(String, Option<u32>)>, String> {
    Ok(open_archive(path)?.map_or_else(Vec::new, |mut archive| archive.games_with_crc()))
}

/// The games `entries` of the archive `archive`, read in one pass (a solid 7z decodes once),
/// each packaged as [`read`] does it.
///
/// # Errors
/// The archive could not be opened or read.
pub fn read_games(archive: &Path, entries: &[&str]) -> Result<Vec<(String, RomData)>, String> {
    let Some(mut opened) = open_archive(archive)? else {
        return Ok(Vec::new());
    };
    // Lot ZIP-BIOS: the archive's BIOS files, read in the same pass, package its disks.
    let names = opened.names();
    let bioses: Vec<&str> = names
        .iter()
        .filter(|name| is_named_bios(name) && !entries.contains(&name.as_str()))
        .map(String::as_str)
        .collect();
    let wanted: Vec<&str> = entries.iter().copied().chain(bioses.iter().copied()).collect();
    let (packed, files): (Vec<_>, Vec<_>) = opened
        .read(&wanted)?
        .into_iter()
        .partition(|(entry, _)| bioses.contains(&entry.as_str()));
    let packed: Vec<PackedFile> = packed
        .into_iter()
        .map(|(entry, bytes)| PackedFile {
            name: base_name(&entry).to_owned(),
            bytes,
        })
        .collect();
    Ok(files
        .into_iter()
        .filter_map(|(entry, bytes)| {
            let kind = extension_of(&entry);
            let name = format!("{}.{kind}", stem_of(base_name(&entry)));
            package(&kind, bytes, name, archive, &packed)
                .ok()
                .map(|rom| (entry, rom))
        })
        .collect())
}

/// The paths of the games of the archive `path` when it holds more than one (lot
/// LAUNCH-OUTSIDE: the list shows them instead of playing the first); none otherwise.
#[must_use]
pub fn several_games(path: &Path) -> Option<Vec<PathBuf>> {
    if !is_archive(path) {
        return None;
    }
    let games = games_in(path).ok()?;
    (games.len() > 1).then(|| games.iter().map(|entry| member_path(path, entry)).collect())
}

/// The archive at `path`, by its extension; none for a file that is not one.
fn open_archive(path: &Path) -> Result<Option<Archive<fs::File>>, String> {
    let extension = path
        .extension()
        .map(|extension| extension.to_string_lossy().to_lowercase());
    match extension.as_deref() {
        Some("zip") => Ok(Some(Archive::zip(open(path)?)?)),
        Some("7z") => Ok(Some(Archive::seven_zip(open(path)?)?)),
        _ => Ok(None),
    }
}

/// Reads the ROM at `path`; from an archive, its game (see [`read_content`]).
///
/// # Errors
/// The text to show the user: the file system's own message for a missing or unreadable file
/// (REQ-LOOP-023), or one of the fixed messages of this module.
pub fn read(path: &Path) -> Result<RomData, String> {
    read_content(path).map(|content| content.rom)
}

/// Reads what the file at `path` holds: a bare game, or the game of a `.zip` or `.7z` (its first
/// entry with a game's extension, in the archive's order; its first other file when none has
/// one), with the archive's first `.3dn` and first `.zxpk`. A `.rar` is refused.
///
/// # Errors
/// As [`read`].
pub fn read_content(path: &Path) -> Result<GameContent, String> {
    // Lot LAUNCH-OUTSIDE: one game of an archive, named after its entry.
    if let Some((archive, entry)) = archive_member(path) {
        return match open_archive(&archive)? {
            Some(opened) => read_archive(&archive, opened, Some(&entry)),
            None => Err(UNCOMPRESSION_FAILED_MESSAGE.to_owned()),
        };
    }
    let extension = path
        .extension()
        .map(|extension| extension.to_string_lossy().to_lowercase());
    let rom = match extension.as_deref() {
        Some("zip") => return read_archive(path, Archive::zip(open(path)?)?, None),
        Some("7z") => return read_archive(path, Archive::seven_zip(open(path)?)?, None),
        Some("rar") => return Err(RAR_UNSUPPORTED_MESSAGE.to_owned()),
        Some(kind @ ("studybox" | "fds" | "qd")) => {
            let bytes = fs::read(path).map_err(|error| error.to_string())?;
            package(kind, bytes, file_name(path), path, &[])?
        }
        _ => {
            let image = fs::read(path).map_err(|error| error.to_string())?;
            // An archive under another name (a frontend's file without its extension): known by
            // its first bytes, a comparison of four bytes for any other game.
            if image.starts_with(ZIP_MAGIC) {
                return read_archive(path, Archive::zip(Cursor::new(image))?, None);
            }
            if image.starts_with(SEVEN_ZIP_MAGIC) {
                return read_archive(path, Archive::seven_zip(Cursor::new(image))?, None);
            }
            // A Famicom Network System cartridge gets the kanji ROM as from an archive.
            package("nes", image, file_name(path), path, &[])?
        }
    };
    Ok(GameContent {
        rom,
        profile: None,
        pack: None,
        media: Vec::new(),
    })
}

/// The game `bytes` of the kind `kind` (an extension), named `name`: a disk image or a tape is
/// packaged with its BIOS, taken from `packed` (the BIOS files of its archive) else looked for
/// from `beside` (the file, or the archive it came out of).
fn package(
    kind: &str,
    bytes: Vec<u8>,
    name: String,
    beside: &Path,
    packed: &[PackedFile],
) -> Result<RomData, String> {
    let find = |machine: &str, bios: &str| {
        packed
            .iter()
            .find(|file| file.name.eq_ignore_ascii_case(bios))
            .map(|file| file.bytes.clone())
            .or_else(|| find_bios(beside, machine, bios))
    };
    let image = match kind {
        "studybox" => {
            let bios = find(crate::systems::STUDY_BOX, STUDY_BOX_BIOS)
                .ok_or_else(|| STUDY_BOX_BIOS_MISSING_MESSAGE.to_owned())?;
            zax_nes::rom::package_study_box(&bytes, &bios)?
        }
        "fds" | "qd" => {
            let bios = find(crate::systems::FDS, FDS_BIOS)
                .ok_or_else(|| FDS_BIOS_MISSING_MESSAGE.to_owned())?;
            zax_nes::rom::package_fds(&bytes, &bios, kind == "qd")?
        }
        // NES20DB step 6: a Famicom Network System cartridge reads the adapter's kanji ROM; the
        // player's copy goes behind its ROMs when there is one (the glyphs are blank without).
        _ if zax_nes::rom::wants_kanji_rom(&bytes) => {
            find(crate::systems::FNS, FNS_KANJI_ROM)
                .and_then(|kanji| zax_nes::rom::package_fns(&bytes, &kanji))
                .unwrap_or(bytes)
        }
        _ => bit79_image(bytes),
    };
    Ok(RomData { image, name })
}

/// NES20DB lot 10b: the Bit-79's BIOS (`BIT79.BIN`, a bare 20 KiB file) under the header the core
/// runs the machine from; any other file as it is.
fn bit79_image(bytes: Vec<u8>) -> Vec<u8> {
    if bytes.len() == 20 * 1024 && !bytes.starts_with(b"NES\x1A") {
        if let Ok(image) = zax_nes::rom::package_bit79(&bytes) {
            return image;
        }
    }
    // NES20DB lot 10c: the Doctor PC Jr.'s BIOS, a bare 32 KiB file.
    if bytes.len() == 32 * 1024 {
        if let Ok(image) = zax_nes::rom::package_drpcjr(&bytes) {
            return image;
        }
    }
    bytes
}

/// Whether the archive entry `name` is a BIOS a game of another kind reads, by its file name:
/// the Disk System's, the Study Box's or the Famicom Network System's kanji ROM (lot ZIP-BIOS).
fn is_named_bios(name: &str) -> bool {
    let name = base_name(name);
    [FDS_BIOS, STUDY_BOX_BIOS, FNS_KANJI_ROM]
        .iter()
        .any(|bios| name.eq_ignore_ascii_case(bios))
}

/// The entry of the archive that is its game: `wanted`, else its first file with a game's
/// extension, else a computer's BIOS (which starts with the archive's media), else the first file
/// that is neither a profile, a pack, a medium nor a BIOS another game reads, read as a `.nes`
/// (what the zip reader always did with its first entry).
fn choose_game<R: Read + Seek>(
    archive: &mut Archive<R>,
    names: &[String],
    wanted: Option<&str>,
) -> Result<String, String> {
    let extra = |name: &str| [PROFILE_EXTENSION, PACK_EXTENSION].contains(&extension_of(name).as_str());
    wanted
        .and_then(|entry| names.iter().find(|name| *name == entry))
        .or_else(|| {
            names
                .iter()
                .find(|name| GAME_EXTENSIONS.contains(&extension_of(name).as_str()))
        })
        .cloned()
        .or_else(|| machine_bios_entry(archive, names))
        .or_else(|| {
            names
                .iter()
                .find(|name| {
                    !extra(name)
                        && !MEDIA_EXTENSIONS.contains(&extension_of(name).as_str())
                        && !is_named_bios(name)
                })
                .or_else(|| names.iter().find(|name| !extra(name)))
                .cloned()
        })
        .ok_or_else(|| UNCOMPRESSION_FAILED_MESSAGE.to_owned())
}

/// Lot ZIP-BIOS: in an archive with no game's extension, the entry that is a computer's BIOS
/// (the machine table knows its data, or its name and size), which then starts with the
/// archive's floppies and tapes; none when there is none.
fn machine_bios_entry<R: Read + Seek>(archive: &mut Archive<R>, names: &[String]) -> Option<String> {
    let candidates: Vec<&str> = names
        .iter()
        .filter(|name| {
            let kind = extension_of(name);
            ![PROFILE_EXTENSION, PACK_EXTENSION].contains(&kind.as_str())
                && !MEDIA_EXTENSIONS.contains(&kind.as_str())
                && !is_named_bios(name)
        })
        .map(String::as_str)
        .collect();
    if candidates.len() < 2 {
        return None;
    }
    let files = archive.read(&candidates).ok()?;
    files.into_iter().find_map(|(name, bytes)| {
        let data_crc = zax_nes::builtin_patches::data_crc(&bytes);
        let size = bytes.len() as u64;
        let known = zax_gamedb::systems::machine_of_bios(data_crc).is_some()
            || zax_gamedb::systems::MACHINES.iter().any(|machine| {
                machine.bios.iter().any(|bios| {
                    bios.data_crc.is_none()
                        && bios.size == size
                        && bios.file.eq_ignore_ascii_case(base_name(&name))
                })
            });
        known.then_some(name)
    })
}

/// The Famicom Network System adapter's kanji ROM, which the player supplies (NES20DB step 6).
pub const FNS_KANJI_ROM: &str = "LH5323M1.bin";

/// The BIOS a Study Box tape runs with (lot MAPPERS-P, as Mesen 2 names it).
pub const STUDY_BOX_BIOS: &str = "StudyBox.bin";

/// Text of a Study Box tape without its BIOS.
pub const STUDY_BOX_BIOS_MISSING_MESSAGE: &str =
    "StudyBox.bin (256 KiB) is needed: put it beside the tape or in systems/study-box/bios";

/// The Famicom Disk System's BIOS, which the player supplies (lot FDS, as Mesen 2 names it).
pub const FDS_BIOS: &str = "disksys.rom";

/// Text of a disk image without its BIOS.
pub const FDS_BIOS_MISSING_MESSAGE: &str = "disksys.rom (8 KiB, the Disk System's BIOS) is \
     needed: put it beside the disk image or in systems/fds/bios";

/// The BIOS file `bios` of the machine `machine`, read from beside the game `path`, then in the
/// machine's `systems/<machine>/bios` folder (lot SYSTEMS), then, as before that folder, beside
/// the executable and in the executable's `firmware` folder.
fn find_bios(path: &Path, machine: &str, bios: &str) -> Option<Vec<u8>> {
    let executable = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(Path::to_path_buf));
    let candidates = [
        path.parent().map(|folder| folder.join(bios)),
        crate::systems::folder(machine, crate::systems::Media::Bios)
            .map(|folder| folder.join(bios)),
        executable.as_ref().map(|folder| folder.join(bios)),
        executable
            .as_ref()
            .map(|folder| folder.join("firmware").join(bios)),
    ];
    candidates
        .iter()
        .flatten()
        .find_map(|candidate| fs::read(candidate).ok())
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn open(path: &Path) -> Result<fs::File, String> {
    fs::File::open(path).map_err(|error| error.to_string())
}

/// An archive open for reading, from its file or from its bytes.
enum Archive<R: Read + Seek> {
    Zip(ZipArchive<R>),
    SevenZip(sevenz_rust2::ArchiveReader<R>),
}

impl<R: Read + Seek> Archive<R> {
    fn zip(file: R) -> Result<Self, String> {
        ZipArchive::new(file)
            .map(Self::Zip)
            .map_err(|_| CORRUPTED_ZIP_MESSAGE.to_owned())
    }

    fn seven_zip(file: R) -> Result<Self, String> {
        let mut reader = sevenz_rust2::ArchiveReader::new(file, sevenz_rust2::Password::empty())
            .map_err(|_| UNCOMPRESSION_FAILED_MESSAGE.to_owned())?;
        // One thread: a ROM is small, and the web build has none to spare.
        reader.set_thread_count(1);
        Ok(Self::SevenZip(reader))
    }

    /// The names of its files (not its folders), in its order.
    fn names(&self) -> Vec<String> {
        match self {
            Self::Zip(archive) => (0..archive.len())
                .filter_map(|index| archive.name_for_index(index))
                .filter(|name| !name.ends_with('/'))
                .map(str::to_owned)
                .collect(),
            Self::SevenZip(reader) => reader
                .archive()
                .files
                .iter()
                .filter(|entry| !entry.is_directory && entry.has_stream)
                .map(|entry| entry.name.clone())
                .collect(),
        }
    }

    /// The files (not the folders) with the size the archive's directory gives each, in its
    /// order, without decompressing anything.
    fn sizes(&mut self) -> Vec<(String, u64)> {
        match self {
            Self::Zip(archive) => (0..archive.len())
                .filter_map(|index| {
                    let file = archive.by_index_raw(index).ok()?;
                    let name = file.name().to_owned();
                    (!name.ends_with('/')).then(|| (name, file.size()))
                })
                .collect(),
            Self::SevenZip(reader) => reader
                .archive()
                .files
                .iter()
                .filter(|entry| !entry.is_directory && entry.has_stream)
                .map(|entry| (entry.name.clone(), entry.size))
                .collect(),
        }
    }

    /// The files with a game's extension and the CRC-32 the archive keeps for each (none when
    /// it keeps none), without decompressing anything.
    fn games_with_crc(&mut self) -> Vec<(String, Option<u32>)> {
        let is_game = |name: &str| GAME_EXTENSIONS.contains(&extension_of(name).as_str());
        match self {
            Self::Zip(archive) => (0..archive.len())
                .filter_map(|index| {
                    let file = archive.by_index_raw(index).ok()?;
                    let name = file.name().to_owned();
                    (!name.ends_with('/') && is_game(&name)).then(|| (name, Some(file.crc32())))
                })
                .collect(),
            Self::SevenZip(reader) => reader
                .archive()
                .files
                .iter()
                .filter(|entry| !entry.is_directory && entry.has_stream && is_game(&entry.name))
                .map(|entry| {
                    let crc = entry
                        .has_crc
                        .then(|| u32::try_from(entry.crc).ok())
                        .flatten();
                    (entry.name.clone(), crc)
                })
                .collect(),
        }
    }

    /// The bytes of the files `wanted`, by name, in one pass (a solid 7z decodes in order: the
    /// pass stops once every wanted file is read).
    fn read(&mut self, wanted: &[&str]) -> Result<Vec<(String, Vec<u8>)>, String> {
        let mut found = Vec::new();
        match self {
            Self::Zip(archive) => {
                for name in wanted {
                    let entry = archive
                        .by_name(name)
                        .map_err(|_| UNCOMPRESSION_FAILED_MESSAGE.to_owned())?;
                    if entry.size() > MAX_ENTRY_BYTES {
                        return Err(UNCOMPRESSION_FAILED_MESSAGE.to_owned());
                    }
                    let mut bytes = Vec::with_capacity(usize::try_from(entry.size()).unwrap_or(0));
                    entry
                        .take(MAX_ENTRY_BYTES)
                        .read_to_end(&mut bytes)
                        .map_err(|_| UNCOMPRESSION_FAILED_MESSAGE.to_owned())?;
                    found.push(((*name).to_owned(), bytes));
                }
            }
            Self::SevenZip(reader) => {
                reader
                    .for_each_entries_with_decision(|entry, data| {
                        if !wanted.contains(&entry.name.as_str()) {
                            return Ok(sevenz_rust2::EntryDecision::Continue);
                        }
                        if entry.size > MAX_ENTRY_BYTES {
                            return Err(std::io::Error::other("entry too large").into());
                        }
                        let mut bytes =
                            Vec::with_capacity(usize::try_from(entry.size).unwrap_or(0));
                        data.read_to_end(&mut bytes)?;
                        found.push((entry.name.clone(), bytes));
                        Ok(if found.len() == wanted.len() {
                            sevenz_rust2::EntryDecision::Stop
                        } else {
                            sevenz_rust2::EntryDecision::Continue
                        })
                    })
                    .map_err(|_| UNCOMPRESSION_FAILED_MESSAGE.to_owned())?;
            }
        }
        Ok(found)
    }
}

/// Lot EVERDRIVE-ARCHIVE: the archive a game came in, as the files of the `EverDrive`'s card. The
/// archive is opened again for each file the game opens (once: the card keeps what it read), so
/// nothing is held open while the game runs.
pub struct ArchiveFiles {
    path: PathBuf,
    files: Vec<(String, u64)>,
}

impl zax_nes::everdrive::archive_card::ArchiveSource for ArchiveFiles {
    fn files(&self) -> Vec<(String, u64)> {
        self.files.clone()
    }

    fn load(&mut self, name: &str) -> Option<Vec<u8>> {
        let mut archive = open_archive(&self.path).ok()??;
        archive.read(&[name]).ok()?.into_iter().next().map(|(_, bytes)| bytes)
    }
}

/// Lot EVERDRIVE-ARCHIVE: when the game at `path` comes out of an archive, that archive's files,
/// the folder of the archive holding the game (`""` at its root) and the game's own file name:
/// what the `EverDrive` shows as its card. `None` for a game that is not in an archive.
#[must_use]
pub fn everdrive_source(path: &Path) -> Option<(ArchiveFiles, String, String)> {
    let (archive, wanted) = match archive_member(path) {
        Some((archive, entry)) => (archive, Some(entry)),
        None if is_archive(path) => (path.to_path_buf(), None),
        None => return None,
    };
    let files = open_archive(&archive).ok()??.sizes();
    let game = match wanted {
        Some(entry) => files.iter().find(|(name, _)| *name == entry)?.0.clone(),
        None => files
            .iter()
            .find(|(name, _)| GAME_EXTENSIONS.contains(&extension_of(name).as_str()))?
            .0
            .clone(),
    };
    let plain = game.replace('\\', "/");
    let (folder, name) = plain
        .rsplit_once('/')
        .map_or((String::new(), plain.clone()), |(folder, name)| {
            (folder.to_owned(), name.to_owned())
        });
    Some((ArchiveFiles { path: archive, files }, folder, name))
}

/// `name` without its extension.
fn stem_of(name: &str) -> &str {
    name.rsplit_once('.').map_or(name, |(stem, _)| stem)
}

/// Lot HD-PACK: the files of the Mesen HD pack of the game `game` (an entry of the archive at
/// `path`, `image` its bytes) in that archive (a `.zip` or `.7z`, or a file whose first bytes say
/// it is one). A pack of an archive is a folder holding a `hires.txt` (the archive's root for one
/// at its top), and it goes with a game by the rules of the archive's other extra files
/// ([`extras::choose`]: the folder named as the game first, then one whose region or timing tags
/// are all the game's, then an untagged one; never another game's own). The text and pictures of
/// the folder chosen, beside its `hires.txt` or below, by their names in the archive; `None` when
/// none goes with the game.
///
/// # Errors
/// The archive cannot be opened or decoded.
pub fn read_hd_pack_files(
    path: &Path,
    game: &str,
    image: &[u8],
) -> Result<Option<NamedFiles>, String> {
    let extension = path
        .extension()
        .map(|extension| extension.to_string_lossy().to_lowercase());
    let zip = match extension.as_deref() {
        Some("zip") => true,
        Some("7z") => false,
        _ => {
            let mut head = [0u8; 6];
            let mut file = open(path)?;
            let read = file.read(&mut head).map_err(|error| error.to_string())?;
            let head = &head[..read];
            if head.starts_with(ZIP_MAGIC) {
                true
            } else if head.starts_with(SEVEN_ZIP_MAGIC) {
                false
            } else {
                return Ok(None);
            }
        }
    };
    if zip {
        hd_pack_files(Archive::zip(open(path)?)?, game, image)
    } else {
        hd_pack_files(Archive::seven_zip(open(path)?)?, game, image)
    }
}

/// Files read from an archive: each one's name and bytes.
pub type NamedFiles = Vec<(String, Vec<u8>)>;

/// The name a pack folder of an archive goes by for [`extras::choose`]: the folder's path with a
/// made-up extension (`Game (Europe)/` is `Game (Europe).hdpack`), the root's `hires.hdpack`.
fn hd_pack_name(prefix: &str) -> String {
    let folder = prefix.trim_end_matches('/');
    if folder.is_empty() {
        "hires.hdpack".to_owned()
    } else {
        format!("{folder}.hdpack")
    }
}

fn hd_pack_files<R: Read + Seek>(
    mut archive: Archive<R>,
    game: &str,
    image: &[u8],
) -> Result<Option<NamedFiles>, String> {
    let names = archive.names();
    let lower = |name: &str| name.replace('\\', "/").to_lowercase();
    // Every folder holding a `hires.txt`, in the archive's order.
    let mut prefixes: Vec<String> = Vec::new();
    for name in &names {
        let name = name.replace('\\', "/");
        let low = name.to_lowercase();
        if low == "hires.txt" || low.ends_with("/hires.txt") {
            let prefix = name[..name.len() - "hires.txt".len()].to_owned();
            if !prefixes.contains(&prefix) {
                prefixes.push(prefix);
            }
        }
    }
    let candidates: Vec<String> = prefixes.iter().map(|prefix| hd_pack_name(prefix)).collect();
    let candidate_names: Vec<&str> = candidates.iter().map(String::as_str).collect();
    let games: Vec<&str> = names
        .iter()
        .filter(|name| GAME_EXTENSIONS.contains(&extension_of(name).as_str()))
        .map(String::as_str)
        .collect();
    let traits = extras::RomTraits::of(image);
    let Some(chosen) = extras::choose(&candidate_names, game, &games, &traits) else {
        return Ok(None);
    };
    let Some(at) = candidates.iter().position(|name| name == chosen) else {
        return Ok(None);
    };
    let prefix = prefixes[at].to_lowercase();
    // The text and pictures; the sounds of a pack are not played. A pack nested in the folder of
    // another (a folder below with its own `hires.txt`) is that pack's, not this one's.
    let nested: Vec<String> = prefixes
        .iter()
        .map(|other| other.to_lowercase())
        .filter(|other| other.len() > prefix.len() && other.starts_with(&prefix))
        .collect();
    let wanted: Vec<&str> = names
        .iter()
        .filter(|name| {
            let name = lower(name);
            name.starts_with(&prefix)
                && !nested.iter().any(|other| name.starts_with(other.as_str()))
                && [".txt", ".png"].iter().any(|kind| name.ends_with(kind))
        })
        .map(String::as_str)
        .collect();
    let mut files = archive.read(&wanted)?;
    // The pack's names are its own: the folder it sits in is not part of them.
    let cut = prefixes[at].len();
    for (name, _) in &mut files {
        let plain = name.replace('\\', "/");
        plain.get(cut..).unwrap_or(&plain).clone_into(name);
    }
    Ok(Some(files))
}

/// The base name of an archive entry (after its last folder).
fn base_name(name: &str) -> &str {
    name.rsplit(['/', '\\']).next().unwrap_or(name)
}

/// The game of the archive at `path`, with its profile and its pack: its entry `wanted` when one
/// is asked for (lot LAUNCH-OUTSIDE), which gives the game the entry's name, else its first game.
/// The profile and the pack are the ones [`extras::choose`] gives the game.
fn read_archive<R: Read + Seek>(
    path: &Path,
    mut archive: Archive<R>,
    wanted: Option<&str>,
) -> Result<GameContent, String> {
    let names = archive.names();
    if let Some(entry) = wanted {
        if !names.iter().any(|name| name == entry) {
            return Err(UNCOMPRESSION_FAILED_MESSAGE.to_owned());
        }
    }
    let game = choose_game(&mut archive, &names, wanted)?;
    // Lot ZIP-BIOS: a BIOS packed with the game (the Disk System's, the Study Box's, the kanji
    // ROM) wins over the one beside the archive or in `systems/<id>/bios`.
    let bioses: Vec<&String> = names
        .iter()
        .filter(|name| *name != &game && is_named_bios(name))
        .collect();
    // The profiles and packs are read with the game, in the same pass (a solid 7z decodes in
    // order), and chosen once its region is known (owner request, `extras`).
    let extras: Vec<&String> = names
        .iter()
        .filter(|name| [PROFILE_EXTENSION, PACK_EXTENSION].contains(&extension_of(name).as_str()))
        .collect();
    let media: Vec<&String> = names
        .iter()
        .filter(|name| MEDIA_EXTENSIONS.contains(&extension_of(name).as_str()))
        .collect();
    let to_read: Vec<&str> = std::iter::once(game.as_str())
        .chain(extras.iter().map(|name| name.as_str()))
        .chain(media.iter().map(|name| name.as_str()))
        .chain(bioses.iter().map(|name| name.as_str()))
        .collect();
    let mut files = archive.read(&to_read)?;
    let mut take = |name: &str| {
        files
            .iter()
            .position(|(found, _)| found == name)
            .map(|at| files.swap_remove(at).1)
    };
    let bytes = take(&game).ok_or_else(|| UNCOMPRESSION_FAILED_MESSAGE.to_owned())?;
    if bytes.is_empty() {
        return Err(UNCOMPRESSION_FAILED_MESSAGE.to_owned());
    }
    let games: Vec<&str> = names
        .iter()
        .filter(|name| GAME_EXTENSIONS.contains(&extension_of(name).as_str()))
        .map(String::as_str)
        .collect();
    let traits = extras::RomTraits::of(&bytes);
    let choose = |kind: &str| {
        let candidates: Vec<&str> = extras
            .iter()
            .filter(|name| extension_of(name) == kind)
            .map(|name| name.as_str())
            .collect();
        extras::choose(&candidates, &game, &games, &traits).map(str::to_owned)
    };
    let profile = choose(PROFILE_EXTENSION);
    let pack = choose(PACK_EXTENSION);
    let mut packed = |name: Option<String>| {
        name.and_then(|name| {
            take(&name).map(|bytes| PackedFile {
                name: base_name(&name).to_owned(),
                bytes,
            })
        })
    };
    let profile = packed(profile);
    let pack = packed(pack);
    let media = media
        .iter()
        .filter_map(|name| packed(Some((*name).clone())))
        .collect();
    let packed_bios: Vec<PackedFile> = bioses
        .iter()
        .filter_map(|name| packed(Some((*name).clone())))
        .collect();
    // The game takes the archive's name with its own kind: the saves and states of an archived
    // game are named after the archive, as they were; one game of several, after its entry.
    let stem = match wanted {
        Some(entry) => stem_of(base_name(entry)).to_owned(),
        None => path
            .file_stem()
            .map(|stem| stem.to_string_lossy().into_owned())
            .unwrap_or_default(),
    };
    let kind = extension_of(&game);
    let kind = if GAME_EXTENSIONS.contains(&kind.as_str()) {
        kind
    } else {
        "nes".to_owned()
    };
    let rom = package(&kind, bytes, format!("{stem}.{kind}"), path, &packed_bios)?;
    Ok(GameContent {
        rom,
        profile,
        pack,
        media,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn temp(name: &str) -> std::path::PathBuf {
        let folder = std::env::temp_dir().join(format!("zaxnes-rom-file-{}", std::process::id()));
        fs::create_dir_all(&folder).expect("temp folder");
        folder.join(name)
    }

    fn zip_of(path: &Path, files: &[(&str, &[u8])]) {
        let mut writer = zip::ZipWriter::new(fs::File::create(path).expect("zip"));
        for (name, bytes) in files {
            writer
                .start_file(*name, zip::write::SimpleFileOptions::default())
                .expect("entry");
            writer.write_all(bytes).expect("bytes");
        }
        writer.finish().expect("finish");
    }

    /// Lot EVERDRIVE-ARCHIVE: the folder of the archive holding the game is the card, read on
    /// demand, and the game is named by its own file there.
    #[test]
    fn an_archive_s_files_are_the_everdrive_s_card() {
        use zax_nes::everdrive::archive_card::ArchiveCard;
        use zax_nes::everdrive::sd::{MemoryCard, SdBackend, SdPath};
        let path = temp("Former Dawn N8.zip");
        zip_of(
            &path,
            &[
                ("x/readme.txt", b"outside"),
                ("x/demo/former_dawn.nes", b"NES\x1arom"),
                ("x/demo/worlds/map.chr", b"0123456789"),
            ],
        );
        let (files, folder, game) = everdrive_source(&path).expect("an archive");
        assert_eq!((folder.as_str(), game.as_str()), ("x/demo", "former_dawn.nes"));
        let mut card = ArchiveCard::new(Box::new(files), &folder, Box::new(MemoryCard::new(1 << 20)));
        let mut buf = [0; 3];
        let map = SdPath::parse(b"/worlds/map.chr").expect("path");
        assert_eq!(card.read(&map, 7, &mut buf), Ok(3));
        assert_eq!(&buf, b"789");
        assert_eq!(card.stat(&SdPath::parse(b"readme.txt").expect("path")), Ok(None));
        // One game of an archive read as a folder names the same card.
        let member = member_path(&path, "x/demo/former_dawn.nes");
        assert_eq!(everdrive_source(&member).map(|(_, folder, _)| folder), Some(folder));
        assert!(everdrive_source(&temp("bare.nes")).is_none());
        let _ = fs::remove_file(&path);
    }

    /// Lot HD-PACK: an archive's HD packs go with its games by the rules of its other extra
    /// files: the folder named as the game, else an untagged one, never another game's own.
    #[test]
    fn an_archive_s_hd_pack_goes_with_its_game_as_the_other_extras() {
        let path = temp("Game (Several) hd.zip");
        zip_of(
            &path,
            &[
                ("Game (USA).nes", b"NES\x1ausa"),
                ("Game (Europe).nes", b"NES\x1aeurope"),
                ("Bonus.nes", b"NES\x1abonus"),
                ("Game (USA)/hires.txt", b"<ver>106 usa"),
                ("Game (USA)/tiles.png", b"usa png"),
                ("Game (Europe)/hires.txt", b"<ver>106 europe"),
                ("common/hires.txt", b"<ver>106 common"),
                ("common/sounds/jump.ogg", b"ogg"),
            ],
        );
        let pack = |game: &str| {
            let mut files = read_hd_pack_files(&path, game, b"")
                .expect("read")
                .unwrap_or_default();
            files.sort();
            files
        };
        assert_eq!(
            pack("Game (USA).nes"),
            vec![
                ("hires.txt".to_owned(), b"<ver>106 usa".to_vec()),
                ("tiles.png".to_owned(), b"usa png".to_vec()),
            ]
        );
        assert_eq!(
            pack("Game (Europe).nes"),
            vec![("hires.txt".to_owned(), b"<ver>106 europe".to_vec())]
        );
        // A game without a folder of its own takes the untagged one, without its sounds.
        assert_eq!(
            pack("Bonus.nes"),
            vec![("hires.txt".to_owned(), b"<ver>106 common".to_vec())]
        );
        let _ = fs::remove_file(&path);

        // Only the other game's own pack: none for this one.
        let path = temp("Game (Two) hd.zip");
        zip_of(
            &path,
            &[
                ("Game (USA).nes", b"NES\x1ausa"),
                ("Game (Europe).nes", b"NES\x1aeurope"),
                ("Game (USA)/hires.txt", b"<ver>106 usa"),
            ],
        );
        assert_eq!(
            None,
            read_hd_pack_files(&path, "Game (Europe).nes", b"").expect("read")
        );
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn a_zip_gives_its_first_game_and_its_extras() {
        let path = temp("Game (USA).zip");
        zip_of(
            &path,
            &[
                ("readme.txt", b"hello"),
                ("folder/Game.3dn", b"profile"),
                ("Game.nes", b"NES\x1arom"),
                ("Other.nes", b"other"),
                ("Game.zxpk", b"ZXPKpack"),
            ],
        );
        let content = read_content(&path).expect("content");
        assert_eq!(content.rom.image, b"NES\x1arom");
        assert_eq!(content.rom.name, "Game (USA).nes");
        let profile = content.profile.expect("profile");
        assert_eq!(
            (profile.name.as_str(), profile.bytes.as_slice()),
            ("Game.3dn", &b"profile"[..])
        );
        assert_eq!(content.pack.expect("pack").bytes, b"ZXPKpack");
        assert_eq!(read(&path).expect("rom").image, b"NES\x1arom");
    }

    /// Lot SYSTEMS: an archive's floppies and tapes come with its game, folders left out of
    /// their names.
    #[test]
    fn a_zip_gives_its_floppies_and_tapes() {
        let path = temp("Machine.zip");
        zip_of(
            &path,
            &[
                ("Machine.nes", b"NES\x1arom"),
                ("Floppy disks/01WPS.IMA", b"disk"),
                ("Program.tape", b"tape"),
                ("notes.txt", b"text"),
            ],
        );
        let content = read_content(&path).expect("content");
        let mut names: Vec<&str> = content
            .media
            .iter()
            .map(|file| file.name.as_str())
            .collect();
        names.sort_unstable();
        assert_eq!(names, ["01WPS.IMA", "Program.tape"]);
        assert_eq!(content.rom.image, b"NES\x1arom");
    }

    /// Lot LAUNCH-OUTSIDE: an archive of several games lists them, and each is read as a file
    /// of the archive read as a folder, named after its entry, with its own profile only.
    #[test]
    fn each_game_of_an_archive_reads_as_a_file_of_it() {
        let path = temp("Pack (Several).zip");
        zip_of(
            &path,
            &[
                ("One.nes", b"NES\x1aone"),
                ("sub/Two.nes", b"NES\x1atwo"),
                ("Two.3dn", b"profile"),
                ("readme.txt", b"hello"),
            ],
        );
        assert_eq!(vec!["One.nes", "sub/Two.nes"], games_in(&path).unwrap());
        let games = several_games(&path).expect("several");
        assert_eq!(path.join("One.nes"), games[0]);
        assert_eq!(path.join("sub").join("Two.nes"), games[1]);
        assert_eq!(
            Some((path.clone(), "sub/Two.nes".to_owned())),
            archive_member(&games[1])
        );
        assert_eq!(path, container_of(&games[1]));
        assert_eq!(None, archive_member(&path));

        let one = read_content(&games[0]).expect("one");
        assert_eq!(
            (one.rom.name.as_str(), one.rom.image.as_slice()),
            ("One.nes", &b"NES\x1aone"[..])
        );
        assert!(one.profile.is_none());
        let two = read_content(&games[1]).expect("two");
        assert_eq!(
            (two.rom.name.as_str(), two.rom.image.as_slice()),
            ("Two.nes", &b"NES\x1atwo"[..])
        );
        assert_eq!(two.profile.expect("its profile").name, "Two.3dn");
        assert!(read_content(&path.join("Missing.nes")).is_err());

        let single = temp("Single.zip");
        zip_of(&single, &[("Game.nes", b"NES\x1arom")]);
        assert_eq!(None, several_games(&single));
    }

    /// Lot ZIP-BIOS: a disk image zipped with `disksys.rom` takes that BIOS, which no folder
    /// holds; the BIOS is neither the game nor a medium.
    #[test]
    fn a_zipped_disk_takes_the_bios_of_its_archive() {
        let mut bios = vec![0xA5; 0x2000];
        bios[..3].copy_from_slice(&[0x4C, 0x00, 0xE0]);
        let mut image = b"FDS\x1A\x01".to_vec();
        image.resize(16, 0);
        let mut side = vec![0u8; 65_500];
        side[0] = 0x01;
        side[1..15].copy_from_slice(b"*NINTENDO-HVC*");
        image.extend_from_slice(&side);
        let path = temp("Zipped Disk.zip");
        zip_of(&path, &[("Disksys.rom", &bios), ("Game.fds", &image)]);
        let content = read_content(&path).expect("content");
        assert_eq!(content.rom.name, "Zipped Disk.fds");
        assert_eq!(
            Ok(content.rom.image),
            zax_nes::rom::package_fds(&image, &bios, false)
        );
        assert_eq!(0, content.media.len());
    }

    #[test]
    fn a_zip_without_a_game_extension_gives_its_first_file() {
        let path = temp("odd.zip");
        zip_of(&path, &[("a.3dn", b"p"), ("game.bin", b"data")]);
        let content = read_content(&path).expect("content");
        assert_eq!(content.rom.image, b"data");
        assert_eq!(content.rom.name, "odd.nes");
    }

    #[test]
    fn a_seven_zip_gives_its_first_game_and_its_profile() {
        let path = temp("Game (Japan).7z");
        let mut writer = sevenz_rust2::ArchiveWriter::create(&path).expect("7z");
        for (name, bytes) in [
            ("notes.txt", &b"x"[..]),
            ("Game.fds", b"FDS\x1adisk"),
            ("Game.3dn", b"p"),
        ] {
            writer
                .push_archive_entry(sevenz_rust2::ArchiveEntry::new_file(name), Some(bytes))
                .expect("entry");
        }
        writer.finish().expect("finish");
        // The disk needs its BIOS: without it, the FDS message tells which file is missing.
        assert_eq!(read(&path), Err(FDS_BIOS_MISSING_MESSAGE.to_owned()));
        let folder = path.parent().expect("folder").to_path_buf();
        let path = folder.join("Game2.7z");
        let mut writer = sevenz_rust2::ArchiveWriter::create(&path).expect("7z");
        for (name, bytes) in [("Game.3dn", &b"p"[..]), ("Game.nes", b"NES\x1arom")] {
            writer
                .push_archive_entry(sevenz_rust2::ArchiveEntry::new_file(name), Some(bytes))
                .expect("entry");
        }
        writer.finish().expect("finish");
        let content = read_content(&path).expect("content");
        assert_eq!(content.rom.image, b"NES\x1arom");
        assert_eq!(content.rom.name, "Game2.nes");
        assert_eq!(content.profile.expect("profile").bytes, b"p");
        assert!(content.pack.is_none());
    }

    #[test]
    fn an_archive_without_its_extension_is_known_by_its_bytes() {
        let zipped = temp("named.zip");
        zip_of(&zipped, &[("Game.nes", b"NES\x1arom")]);
        let path = temp("game");
        fs::copy(&zipped, &path).expect("copy");
        let content = read_content(&path).expect("content");
        assert_eq!(content.rom.image, b"NES\x1arom");
        assert_eq!(content.rom.name, "game.nes");
    }

    #[test]
    fn a_rar_is_refused_clearly() {
        let path = temp("game.rar");
        fs::write(&path, b"Rar!").expect("rar");
        assert_eq!(read(&path), Err(RAR_UNSUPPORTED_MESSAGE.to_owned()));
    }

    #[test]
    fn a_bare_rom_has_no_extras() {
        let path = temp("bare.nes");
        fs::write(&path, b"NES\x1a").expect("rom");
        let content = read_content(&path).expect("content");
        assert_eq!(content.rom.name, "bare.nes");
        assert!(content.profile.is_none() && content.pack.is_none());
    }

    #[test]
    fn the_lists_take_archives() {
        assert!(is_rom_file(Path::new("a.7Z")) && is_rom_file(Path::new("a.zip")));
        assert!(is_rom_file(Path::new("a.nes")) && !is_rom_file(Path::new("a.rar")));
    }
}
