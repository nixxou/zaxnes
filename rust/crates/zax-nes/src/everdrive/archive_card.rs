//! An `EverDrive` card made of the archive a game came in, over a writable card (lot
//! EVERDRIVE-ARCHIVE).
//!
//! A release that streams its data from the SD card (*Former Dawn* for the N8 Pro reads its
//! `worlds/*.chr`) ships as a zip of the ROM and those files. [`ArchiveCard`] shows the archive's
//! folder holding the game as the card, **read-only**, under the player's own card, which takes
//! every write: a file of the archive the game writes to is copied to the card below first, so
//! the archive is never changed. A file is only decompressed when the game opens it.
//!
//! **The jail holds.** Every name of the archive goes through [`SdPath::parse`] before it is
//! shown, so an entry named `../x` or `C:/x` is simply not on the card, and the game's own paths
//! are parsed by the cart before they reach this type. The card's size, its file count and each
//! file's size are bounded, so an archive that inflates to more than it says cannot fill the
//! memory: a file that decompresses to more than its directory said is refused.

use std::collections::BTreeMap;

use super::sd::{Entry, Fr, SdBackend, SdPath, DEFAULT_QUOTA};

/// What the card needs of an archive: its files and their sizes, and a file's bytes.
pub trait ArchiveSource: Send {
    /// The files (not the folders), each with the path the archive gives it (folders separated
    /// by `/` or `\`) and its size as the archive's directory says.
    fn files(&self) -> Vec<(String, u64)>;
    /// The bytes of the file `name` (one of [`Self::files`]'s names), `None` when it cannot be
    /// read.
    fn load(&mut self, name: &str) -> Option<Vec<u8>>;
}

/// The largest file of an archive the card shows.
pub const MAX_ARCHIVE_FILE: u64 = 64 * 1024 * 1024;
/// The most files of an archive the card shows.
const MAX_ARCHIVE_FILES: usize = 8192;
/// The most decompressed bytes kept at once; past it, the oldest files are dropped.
const CACHE_BUDGET: u64 = 128 * 1024 * 1024;

/// One file of the archive on the card.
struct Lower {
    path: SdPath,
    size: u64,
    source: String,
}

/// The archive under the player's card.
pub struct ArchiveCard {
    files: BTreeMap<String, Lower>,
    dirs: BTreeMap<String, SdPath>,
    source: Box<dyn ArchiveSource>,
    /// Decompressed files, by key, and the order they were loaded in.
    cache: BTreeMap<String, Vec<u8>>,
    loaded: Vec<String>,
    cached: u64,
    upper: Box<dyn SdBackend>,
}

impl std::fmt::Debug for ArchiveCard {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ArchiveCard")
            .field("files", &self.files.len())
            .field("cached", &self.cached)
            .finish_non_exhaustive()
    }
}

impl ArchiveCard {
    /// The files of `source` below its folder `folder` (the one holding the game, `""` for the
    /// archive's root) as the card's root, over `upper`. Names the jail refuses, files larger
    /// than [`MAX_ARCHIVE_FILE`] and files past [`MAX_ARCHIVE_FILES`] or [`DEFAULT_QUOTA`] in all
    /// are left out.
    #[must_use]
    pub fn new(source: Box<dyn ArchiveSource>, folder: &str, upper: Box<dyn SdBackend>) -> Self {
        let prefix = SdPath::parse(folder.as_bytes()).unwrap_or_default();
        let depth = prefix.parts().len();
        let mut files = BTreeMap::new();
        let mut dirs = BTreeMap::new();
        let mut total = 0_u64;
        for (name, size) in source.files() {
            let Ok(path) = SdPath::parse(name.as_bytes()) else {
                continue;
            };
            let inside = path.parts().len() > depth
                && path.parts()[..depth]
                    .iter()
                    .zip(prefix.parts())
                    .all(|(a, b)| a.eq_ignore_ascii_case(b));
            if !inside || size > MAX_ARCHIVE_FILE || files.len() >= MAX_ARCHIVE_FILES {
                continue;
            }
            if total + size > DEFAULT_QUOTA {
                continue;
            }
            let mut relative = SdPath::root();
            for part in &path.parts()[depth..] {
                relative = relative.join(part);
            }
            let mut folder = SdPath::root();
            for part in &relative.parts()[..relative.parts().len() - 1] {
                folder = folder.join(part);
                dirs.insert(folder.key(), folder.clone());
            }
            if dirs.contains_key(&relative.key()) {
                continue;
            }
            total += size;
            files.insert(
                relative.key(),
                Lower {
                    path: relative,
                    size,
                    source: name,
                },
            );
        }
        Self {
            files,
            dirs,
            source,
            cache: BTreeMap::new(),
            loaded: Vec::new(),
            cached: 0,
            upper,
        }
    }

    /// How many files of the archive the card shows.
    #[must_use]
    pub fn archive_files(&self) -> usize {
        self.files.len()
    }

    fn lower_dir(&self, path: &SdPath) -> bool {
        path.is_root() || self.dirs.contains_key(&path.key())
    }

    /// The entry the archive has at `path`.
    fn lower_entry(&self, path: &SdPath) -> Option<Entry> {
        let key = path.key();
        if let Some(file) = self.files.get(&key) {
            return Some(entry(&file.path, false, file.size));
        }
        self.dirs.get(&key).map(|dir| entry(dir, true, 0))
    }

    /// The entry the card above has at `path`; `None` also when a folder on the way is missing
    /// there (it may be the archive's).
    fn upper_entry(&mut self, path: &SdPath) -> Result<Option<Entry>, Fr> {
        match self.upper.stat(path) {
            Err(Fr::NoPath) => Ok(None),
            other => other,
        }
    }

    /// The bytes of the archive's file `key`, decompressed once.
    fn lower_bytes(&mut self, key: &str) -> Result<&[u8], Fr> {
        if !self.cache.contains_key(key) {
            let file = self.files.get(key).ok_or(Fr::NoFile)?;
            let bytes = self.source.load(&file.source).ok_or(Fr::DiskErr)?;
            // The directory's size is what the bounds were checked against.
            if bytes.len() as u64 != file.size {
                return Err(Fr::DiskErr);
            }
            while self.cached + file.size > CACHE_BUDGET && !self.loaded.is_empty() {
                let oldest = self.loaded.remove(0);
                if let Some(dropped) = self.cache.remove(&oldest) {
                    self.cached -= dropped.len() as u64;
                }
            }
            self.cached += bytes.len() as u64;
            self.loaded.push(key.to_owned());
            self.cache.insert(key.to_owned(), bytes);
        }
        self.cache.get(key).map(Vec::as_slice).ok_or(Fr::DiskErr)
    }

    /// Makes the folders of the archive on the way to `path` on the card above.
    fn raise_folders(&mut self, path: &SdPath) -> Result<(), Fr> {
        let mut folder = SdPath::root();
        for part in &path.parts()[..path.parts().len().saturating_sub(1)] {
            folder = folder.join(part);
            if self.upper_entry(&folder)?.is_none() {
                if !self.lower_dir(&folder) {
                    return Err(Fr::NoPath);
                }
                self.upper.mkdir(&folder)?;
            }
        }
        Ok(())
    }

    /// Copies the archive's file at `path` to the card above, unless that card has one.
    fn raise_file(&mut self, path: &SdPath) -> Result<(), Fr> {
        if self.upper_entry(path)?.is_some() {
            return Ok(());
        }
        let key = path.key();
        if !self.files.contains_key(&key) {
            return Ok(());
        }
        self.raise_folders(path)?;
        let bytes = self.lower_bytes(&key)?.to_vec();
        self.upper.create(path, true)?;
        self.upper.write(path, 0, &bytes)
    }
}

fn entry(path: &SdPath, is_dir: bool, size: u64) -> Entry {
    Entry {
        name: path.parts().last().cloned().unwrap_or_default(),
        is_dir,
        size,
        // 2020-01-01, as the memory card's.
        date: (40 << 9) | (1 << 5) | 1,
        time: 0,
    }
}

impl SdBackend for ArchiveCard {
    fn stat(&mut self, path: &SdPath) -> Result<Option<Entry>, Fr> {
        if let Some(found) = self.upper_entry(path)? {
            return Ok(Some(found));
        }
        if path.is_root() {
            return Ok(Some(entry(path, true, 0)));
        }
        if let Some(found) = self.lower_entry(path) {
            return Ok(Some(found));
        }
        if self.lower_dir(&path.parent()) || self.upper_entry(&path.parent())?.is_some() {
            Ok(None)
        } else {
            Err(Fr::NoPath)
        }
    }

    fn list(&mut self, path: &SdPath) -> Result<Vec<Entry>, Fr> {
        let lower = self.lower_dir(path);
        let mut entries: Vec<Entry> = match self.upper.list(path) {
            Ok(entries) => entries,
            Err(_) if lower => Vec::new(),
            Err(error) => return Err(error),
        };
        if lower {
            let depth = path.parts().len() + 1;
            let parent = path.key();
            let inside =
                |stored: &SdPath| stored.parts().len() == depth && stored.parent().key() == parent;
            let mut below: Vec<Entry> = self
                .dirs
                .values()
                .filter(|dir| inside(dir))
                .map(|dir| entry(dir, true, 0))
                .collect();
            below.extend(
                self.files
                    .values()
                    .filter(|file| inside(&file.path))
                    .map(|file| entry(&file.path, false, file.size)),
            );
            for found in below {
                if !entries
                    .iter()
                    .any(|shown| shown.name.eq_ignore_ascii_case(&found.name))
                {
                    entries.push(found);
                }
            }
        }
        Ok(entries)
    }

    fn read(&mut self, path: &SdPath, offset: u64, buf: &mut [u8]) -> Result<usize, Fr> {
        if self.upper_entry(path)?.is_some() {
            return self.upper.read(path, offset, buf);
        }
        let data = self.lower_bytes(&path.key())?;
        let start = usize::try_from(offset)
            .unwrap_or(usize::MAX)
            .min(data.len());
        let count = buf.len().min(data.len() - start);
        buf[..count].copy_from_slice(&data[start..start + count]);
        Ok(count)
    }

    fn write(&mut self, path: &SdPath, offset: u64, data: &[u8]) -> Result<(), Fr> {
        self.raise_file(path)?;
        self.upper.write(path, offset, data)
    }

    fn create(&mut self, path: &SdPath, truncate: bool) -> Result<(), Fr> {
        if self.dirs.contains_key(&path.key()) {
            return Err(Fr::Denied);
        }
        if truncate {
            self.raise_folders(path)?;
        } else {
            self.raise_file(path)?;
            self.raise_folders(path)?;
        }
        self.upper.create(path, truncate)
    }

    fn mkdir(&mut self, path: &SdPath) -> Result<(), Fr> {
        if path.is_root() || self.lower_entry(path).is_some() {
            return Err(Fr::Exist);
        }
        self.raise_folders(path)?;
        self.upper.mkdir(path)
    }

    /// The archive's own files and folders cannot be deleted or moved: the card above can only
    /// lose what it holds.
    fn remove(&mut self, path: &SdPath) -> Result<(), Fr> {
        if self.lower_entry(path).is_some() {
            return Err(Fr::Denied);
        }
        self.upper.remove(path)
    }

    fn rename(&mut self, from: &SdPath, to: &SdPath) -> Result<(), Fr> {
        if self.lower_entry(from).is_some() {
            return Err(Fr::Denied);
        }
        if self.lower_entry(to).is_some() {
            return Err(Fr::Exist);
        }
        self.raise_folders(to)?;
        self.upper.rename(from, to)
    }

    fn free(&mut self) -> u64 {
        self.upper.free()
    }
}

#[cfg(test)]
mod tests {
    use super::super::sd::MemoryCard;
    use super::*;

    struct Files(
        Vec<(String, Vec<u8>)>,
        std::sync::Arc<std::sync::atomic::AtomicUsize>,
    );

    impl ArchiveSource for Files {
        fn files(&self) -> Vec<(String, u64)> {
            self.0
                .iter()
                .map(|(name, data)| (name.clone(), data.len() as u64))
                .collect()
        }

        fn load(&mut self, name: &str) -> Option<Vec<u8>> {
            self.1.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            self.0
                .iter()
                .find(|(found, _)| found == name)
                .map(|(_, data)| data.clone())
        }
    }

    fn card(
        entries: &[(&str, &[u8])],
    ) -> (ArchiveCard, std::sync::Arc<std::sync::atomic::AtomicUsize>) {
        let loads = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let files = entries
            .iter()
            .map(|(name, data)| ((*name).to_owned(), data.to_vec()))
            .collect();
        let source = Files(files, loads.clone());
        (
            ArchiveCard::new(Box::new(source), "game", Box::new(MemoryCard::new(1 << 20))),
            loads,
        )
    }

    fn path(text: &str) -> SdPath {
        SdPath::parse(text.as_bytes()).unwrap()
    }

    #[test]
    fn the_games_folder_is_the_card_and_nothing_leaves_it() {
        let (mut card, loads) = card(&[
            ("game/fd.nes", b"rom"),
            ("game/worlds/map.chr", b"0123456789"),
            ("other/secret.bin", b"no"),
            ("game/../escape.bin", b"no"),
            ("game/con.txt", b"no"),
        ]);
        assert_eq!(card.archive_files(), 2);
        assert_eq!(
            loads.load(std::sync::atomic::Ordering::Relaxed),
            0,
            "nothing read yet"
        );
        let mut buf = [0; 4];
        assert_eq!(card.read(&path("WORLDS/Map.chr"), 6, &mut buf).unwrap(), 4);
        assert_eq!(&buf, b"6789");
        card.read(&path("worlds/map.chr"), 0, &mut buf).unwrap();
        assert_eq!(
            loads.load(std::sync::atomic::Ordering::Relaxed),
            1,
            "decompressed once"
        );
        assert_eq!(card.stat(&path("secret.bin")).unwrap(), None);
        assert_eq!(card.stat(&path("escape.bin")).unwrap(), None);
        assert_eq!(card.list(&SdPath::root()).unwrap().len(), 2);
        assert!(card.stat(&path("worlds")).unwrap().unwrap().is_dir);
    }

    #[test]
    fn a_write_goes_to_the_card_above_and_the_archive_stays_as_it_was() {
        let (mut card, _) = card(&[("game/worlds/map.chr", b"abcdef")]);
        card.write(&path("worlds/map.chr"), 1, b"XY").unwrap();
        let mut buf = [0; 6];
        card.read(&path("worlds/map.chr"), 0, &mut buf).unwrap();
        assert_eq!(&buf, b"aXYdef");
        // A new file beside the game's, in a folder of the archive.
        card.create(&path("worlds/save.bin"), true).unwrap();
        card.write(&path("worlds/save.bin"), 0, b"s").unwrap();
        assert_eq!(card.list(&path("worlds")).unwrap().len(), 2);
        assert_eq!(card.remove(&path("worlds")), Err(Fr::Denied));
        card.remove(&path("worlds/save.bin")).unwrap();
        assert_eq!(card.mkdir(&path("worlds")), Err(Fr::Exist));
        assert_eq!(card.create(&path("missing/x"), true), Err(Fr::NoPath));
    }

    #[test]
    fn a_file_that_inflates_to_another_size_is_refused() {
        struct Liar;
        impl ArchiveSource for Liar {
            fn files(&self) -> Vec<(String, u64)> {
                vec![("game/x.bin".to_owned(), 4)]
            }
            fn load(&mut self, _name: &str) -> Option<Vec<u8>> {
                Some(vec![0; 4096])
            }
        }
        let mut card = ArchiveCard::new(Box::new(Liar), "game", Box::new(MemoryCard::new(64)));
        let mut buf = [0; 4];
        assert_eq!(card.read(&path("x.bin"), 0, &mut buf), Err(Fr::DiskErr));
    }
}
