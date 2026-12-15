//! The `EverDrive` N8 Pro's SD card, as a host folder or as memory (lot EVERDRIVE).
//!
//! **A jail.** A path the game sends is parsed by [`SdPath::parse`] before any backend sees it:
//! no `..`, no drive but `FatFs`'s `0:`, no character FAT refuses, no reserved Windows device name,
//! trailing dots and spaces stripped as `FatFs` strips them. [`HostCard`] then resolves the parsed
//! path inside its root itself, refuses every symbolic link or junction on the way, checks the
//! final path against the canonical root, and bounds the card's total size and file count. The
//! game can therefore reach nothing outside the folder, and cannot fill the host's disk.

use std::collections::BTreeMap;
use std::fs;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

/// `FatFs`'s results, as the MCU returns them in its status byte (`FRESULT`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Fr {
    /// `FR_DISK_ERR`: the host refused the operation.
    DiskErr = 1,
    /// `FR_NOT_READY`: no card (or a host without a file system).
    NotReady = 3,
    /// `FR_NO_FILE`.
    NoFile = 4,
    /// `FR_NO_PATH`: a folder on the way does not exist.
    NoPath = 5,
    /// `FR_INVALID_NAME`: refused by the jail.
    InvalidName = 6,
    /// `FR_DENIED`: a link, a full card, a write to a read-only file, a folder not empty.
    Denied = 7,
    /// `FR_EXIST`.
    Exist = 8,
    /// `FR_INVALID_OBJECT`: no file open.
    InvalidObject = 9,
}

/// The longest path the jail accepts, in bytes, and the deepest.
pub const MAX_PATH: usize = 512;
const MAX_DEPTH: usize = 32;
const MAX_NAME: usize = 255;

/// A path inside the card: its components, each a valid FAT long name.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SdPath(Vec<String>);

impl SdPath {
    /// The card's root.
    #[must_use]
    pub const fn root() -> Self {
        Self(Vec::new())
    }

    /// The path the game sent, or why the jail refuses it.
    ///
    /// # Errors
    /// [`Fr::InvalidName`] for anything that could leave the card or that FAT cannot name.
    pub fn parse(raw: &[u8]) -> Result<Self, Fr> {
        if raw.len() > MAX_PATH {
            return Err(Fr::InvalidName);
        }
        let text = std::str::from_utf8(raw).map_err(|_| Fr::InvalidName)?;
        // `FatFs`'s volume prefix: `0:` is the only volume the cart has.
        let text = text.strip_prefix("0:").unwrap_or(text);
        let mut parts = Vec::new();
        for whole in text.split(['/', '\\']) {
            // `a//b`, `./a`, a leading `/`: nothing to add.
            if whole.is_empty() || whole == "." {
                continue;
            }
            // `FatFs` strips trailing dots and spaces from a long name, as Windows does; a name made
            // only of them (`..`, `...`, `  `) is refused, never read as the folder above.
            let part = whole.trim_end_matches(['.', ' ']);
            if part.is_empty() {
                return Err(Fr::InvalidName);
            }
            if part.len() > MAX_NAME || !valid_name(part) {
                return Err(Fr::InvalidName);
            }
            parts.push(part.to_owned());
        }
        if parts.len() > MAX_DEPTH {
            return Err(Fr::InvalidName);
        }
        Ok(Self(parts))
    }

    /// The components.
    #[must_use]
    pub fn parts(&self) -> &[String] {
        &self.0
    }

    /// The folder holding this path (the root holds itself).
    #[must_use]
    pub fn parent(&self) -> Self {
        let mut parts = self.0.clone();
        parts.pop();
        Self(parts)
    }

    /// This folder's entry `name` (an already valid name).
    #[must_use]
    pub fn join(&self, name: &str) -> Self {
        let mut parts = self.0.clone();
        parts.push(name.to_owned());
        Self(parts)
    }

    /// Whether this is the root.
    #[must_use]
    pub fn is_root(&self) -> bool {
        self.0.is_empty()
    }

    /// The key two paths that FAT sees as the same share (FAT ignores case).
    #[must_use]
    pub fn key(&self) -> String {
        self.0
            .iter()
            .map(|part| part.to_ascii_lowercase())
            .collect::<Vec<_>>()
            .join("/")
    }

    /// The path as the card shows it, `/a/b`.
    #[must_use]
    pub fn display(&self) -> String {
        format!("/{}", self.0.join("/"))
    }
}

/// Whether `name` is a long name FAT accepts and no host can read as something else.
fn valid_name(name: &str) -> bool {
    if name
        .chars()
        .any(|c| c < ' ' || c == '\u{7F}' || matches!(c, '"' | '*' | ':' | '<' | '>' | '?' | '|'))
    {
        return false;
    }
    // Windows' device names, with or without an extension, open the device and not a file.
    let stem = name
        .split('.')
        .next()
        .unwrap_or(name)
        .trim_end()
        .to_ascii_uppercase();
    let reserved = matches!(
        stem.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) || ((stem.starts_with("COM") || stem.starts_with("LPT"))
        && stem.len() == 4
        && stem.as_bytes()[3].is_ascii_digit());
    !reserved
}

/// One entry of the card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// The name as stored.
    pub name: String,
    /// A folder.
    pub is_dir: bool,
    /// Bytes (0 for a folder).
    pub size: u64,
    /// FAT date and time of the last change.
    pub date: u16,
    pub time: u16,
}

/// What the MCU needs of a card. Every path has passed the jail already; every method fails
/// with the `FatFs` code the MCU returns.
#[allow(clippy::missing_errors_doc)]
pub trait SdBackend: Send {
    /// The entry at `path`, `None` when there is none.
    fn stat(&mut self, path: &SdPath) -> Result<Option<Entry>, Fr>;
    /// The entries of the folder `path`.
    fn list(&mut self, path: &SdPath) -> Result<Vec<Entry>, Fr>;
    /// Up to `buf.len()` bytes of the file `path` from `offset`; how many.
    fn read(&mut self, path: &SdPath, offset: u64, buf: &mut [u8]) -> Result<usize, Fr>;
    /// `data` into the file `path` at `offset`, growing it as needed.
    fn write(&mut self, path: &SdPath, offset: u64, data: &[u8]) -> Result<(), Fr>;
    /// Creates the file `path`, or empties it when `truncate`.
    fn create(&mut self, path: &SdPath, truncate: bool) -> Result<(), Fr>;
    /// Creates the folder `path`.
    fn mkdir(&mut self, path: &SdPath) -> Result<(), Fr>;
    /// Deletes the file or the empty folder `path`.
    fn remove(&mut self, path: &SdPath) -> Result<(), Fr>;
    /// Moves `from` to `to`.
    fn rename(&mut self, from: &SdPath, to: &SdPath) -> Result<(), Fr>;
    /// Bytes still free.
    fn free(&mut self) -> u64;
}

/// How much a card may hold: the default host card's quota.
pub const DEFAULT_QUOTA: u64 = 512 * 1024 * 1024;
const MAX_FILES: usize = 8192;

/// A card held in memory: the tests', and a host without a file system's.
#[derive(Debug, Default)]
pub struct MemoryCard {
    files: BTreeMap<String, (SdPath, Vec<u8>)>,
    dirs: BTreeMap<String, SdPath>,
    quota: u64,
}

impl MemoryCard {
    /// An empty card of `quota` bytes.
    #[must_use]
    pub fn new(quota: u64) -> Self {
        Self {
            quota,
            ..Self::default()
        }
    }

    /// Puts `data` at `path` (test setup), creating its folders; nothing for a path the jail
    /// refuses.
    pub fn insert(&mut self, path: &str, data: &[u8]) {
        let Ok(path) = SdPath::parse(path.as_bytes()) else {
            return;
        };
        if path.is_root() {
            return;
        }
        let mut folder = SdPath::root();
        for part in &path.parts()[..path.parts().len() - 1] {
            folder = folder.join(part);
            self.dirs.insert(folder.key(), folder.clone());
        }
        self.files.insert(path.key(), (path, data.to_vec()));
    }

    /// The file at `path` (tests).
    #[must_use]
    pub fn get(&self, path: &str) -> Option<&[u8]> {
        let path = SdPath::parse(path.as_bytes()).ok()?;
        self.files.get(&path.key()).map(|(_, data)| data.as_slice())
    }

    fn used(&self) -> u64 {
        self.files.values().map(|(_, data)| data.len() as u64).sum()
    }

    fn folder_exists(&self, path: &SdPath) -> bool {
        path.is_root() || self.dirs.contains_key(&path.key())
    }
}

impl SdBackend for MemoryCard {
    fn stat(&mut self, path: &SdPath) -> Result<Option<Entry>, Fr> {
        if path.is_root() {
            return Ok(Some(dir_entry(String::new())));
        }
        if !self.folder_exists(&path.parent()) {
            return Err(Fr::NoPath);
        }
        let key = path.key();
        if let Some((stored, data)) = self.files.get(&key) {
            return Ok(Some(file_entry(stored, data.len() as u64)));
        }
        Ok(self
            .dirs
            .get(&key)
            .map(|stored| dir_entry(stored.parts().last().cloned().unwrap_or_default())))
    }

    fn list(&mut self, path: &SdPath) -> Result<Vec<Entry>, Fr> {
        if !self.folder_exists(path) {
            return Err(Fr::NoPath);
        }
        let depth = path.parts().len() + 1;
        let prefix = path.key();
        let inside =
            |stored: &SdPath| stored.parts().len() == depth && stored.parent().key() == prefix;
        let mut entries: Vec<Entry> = self
            .dirs
            .values()
            .filter(|stored| inside(stored))
            .map(|stored| dir_entry(stored.parts().last().cloned().unwrap_or_default()))
            .collect();
        entries.extend(
            self.files
                .values()
                .filter(|(stored, _)| inside(stored))
                .map(|(stored, data)| file_entry(stored, data.len() as u64)),
        );
        Ok(entries)
    }

    fn read(&mut self, path: &SdPath, offset: u64, buf: &mut [u8]) -> Result<usize, Fr> {
        let (_, data) = self.files.get(&path.key()).ok_or(Fr::NoFile)?;
        let start = usize::try_from(offset)
            .unwrap_or(usize::MAX)
            .min(data.len());
        let count = buf.len().min(data.len() - start);
        buf[..count].copy_from_slice(&data[start..start + count]);
        Ok(count)
    }

    fn write(&mut self, path: &SdPath, offset: u64, data: &[u8]) -> Result<(), Fr> {
        let used = self.used();
        let (_, file) = self.files.get_mut(&path.key()).ok_or(Fr::NoFile)?;
        let start = usize::try_from(offset).map_err(|_| Fr::Denied)?;
        let end = start.checked_add(data.len()).ok_or(Fr::Denied)?;
        let growth = end.saturating_sub(file.len()) as u64;
        if used + growth > self.quota {
            return Err(Fr::Denied);
        }
        if file.len() < end {
            file.resize(end, 0);
        }
        file[start..end].copy_from_slice(data);
        Ok(())
    }

    fn create(&mut self, path: &SdPath, truncate: bool) -> Result<(), Fr> {
        if !self.folder_exists(&path.parent()) {
            return Err(Fr::NoPath);
        }
        let key = path.key();
        if self.dirs.contains_key(&key) {
            return Err(Fr::Denied);
        }
        if let Some((_, data)) = self.files.get_mut(&key) {
            if truncate {
                data.clear();
            }
            return Ok(());
        }
        if self.files.len() + self.dirs.len() >= MAX_FILES {
            return Err(Fr::Denied);
        }
        self.files.insert(key, (path.clone(), Vec::new()));
        Ok(())
    }

    fn mkdir(&mut self, path: &SdPath) -> Result<(), Fr> {
        if !self.folder_exists(&path.parent()) {
            return Err(Fr::NoPath);
        }
        let key = path.key();
        if path.is_root() || self.dirs.contains_key(&key) || self.files.contains_key(&key) {
            return Err(Fr::Exist);
        }
        if self.files.len() + self.dirs.len() >= MAX_FILES {
            return Err(Fr::Denied);
        }
        self.dirs.insert(key, path.clone());
        Ok(())
    }

    fn remove(&mut self, path: &SdPath) -> Result<(), Fr> {
        let key = path.key();
        if self.files.remove(&key).is_some() {
            return Ok(());
        }
        if !self.dirs.contains_key(&key) {
            return Err(Fr::NoFile);
        }
        let prefix = format!("{key}/");
        if self
            .files
            .keys()
            .chain(self.dirs.keys())
            .any(|other| other.starts_with(&prefix))
        {
            return Err(Fr::Denied);
        }
        self.dirs.remove(&key);
        Ok(())
    }

    fn rename(&mut self, from: &SdPath, to: &SdPath) -> Result<(), Fr> {
        if !self.folder_exists(&to.parent()) {
            return Err(Fr::NoPath);
        }
        if self.stat(to)?.is_some() {
            return Err(Fr::Exist);
        }
        let (_, data) = self.files.remove(&from.key()).ok_or(Fr::NoFile)?;
        self.files.insert(to.key(), (to.clone(), data));
        Ok(())
    }

    fn free(&mut self) -> u64 {
        self.quota.saturating_sub(self.used())
    }
}

fn dir_entry(name: String) -> Entry {
    Entry {
        name,
        is_dir: true,
        size: 0,
        date: FAT_EPOCH_DATE,
        time: 0,
    }
}

fn file_entry(path: &SdPath, size: u64) -> Entry {
    Entry {
        name: path.parts().last().cloned().unwrap_or_default(),
        is_dir: false,
        size,
        date: FAT_EPOCH_DATE,
        time: 0,
    }
}

/// 2020-01-01, a fixed FAT date for the memory card (FAT counts years from 1980).
const FAT_EPOCH_DATE: u16 = (40 << 9) | (1 << 5) | 1;

/// A card that is a host folder.
#[derive(Debug)]
pub struct HostCard {
    root: PathBuf,
    quota: u64,
    used: Option<(u64, usize)>,
}

impl HostCard {
    /// The folder `root`, created when missing, holding at most `quota` bytes.
    ///
    /// # Errors
    /// When the folder cannot be created or resolved.
    pub fn open(root: &Path, quota: u64) -> std::io::Result<Self> {
        fs::create_dir_all(root)?;
        let root = root.canonicalize()?;
        Ok(Self {
            root,
            quota,
            used: None,
        })
    }

    /// The canonical root.
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// The host path of `path`, each existing component matched without regard to case as FAT
    /// does, a missing one kept as given; refused when anything on the way is a link or not a
    /// folder, or when the result is not inside the root.
    fn resolve(&self, path: &SdPath) -> Result<PathBuf, Fr> {
        if path.is_root() {
            return Ok(self.root.clone());
        }
        let mut host = self.root.clone();
        let count = path.parts().len();
        for (index, part) in path.parts().iter().enumerate() {
            let found = fs::read_dir(&host)
                .map_err(|_| Fr::NoPath)?
                .filter_map(Result::ok)
                .find(|entry| {
                    entry
                        .file_name()
                        .to_string_lossy()
                        .eq_ignore_ascii_case(part)
                });
            if let Some(entry) = found {
                let kind = entry.file_type().map_err(|_| Fr::DiskErr)?;
                if kind.is_symlink() || is_reparse_point(&entry.path()) {
                    return Err(Fr::Denied);
                }
                if index + 1 < count && !kind.is_dir() {
                    return Err(Fr::NoPath);
                }
                host.push(entry.file_name());
            } else {
                if index + 1 < count {
                    return Err(Fr::NoPath);
                }
                host.push(part);
            }
        }
        // The last check, on the folder holding the target (the target itself may not exist).
        let parent = host
            .parent()
            .map_or_else(|| self.root.clone(), Path::to_path_buf);
        let canonical = parent.canonicalize().map_err(|_| Fr::NoPath)?;
        if !canonical.starts_with(&self.root) || !host.starts_with(&self.root) {
            return Err(Fr::Denied);
        }
        Ok(host)
    }

    /// Bytes and entries the card holds, counted once and then kept up to date.
    fn usage(&mut self) -> (u64, usize) {
        if let Some(used) = self.used {
            return used;
        }
        let mut bytes = 0;
        let mut entries = 0;
        let mut stack = vec![self.root.clone()];
        while let Some(folder) = stack.pop() {
            let Ok(list) = fs::read_dir(&folder) else {
                continue;
            };
            for entry in list.filter_map(Result::ok) {
                let Ok(meta) = fs::symlink_metadata(entry.path()) else {
                    continue;
                };
                entries += 1;
                if meta.is_dir() {
                    stack.push(entry.path());
                } else if meta.is_file() {
                    bytes += meta.len();
                }
            }
        }
        self.used = Some((bytes, entries));
        (bytes, entries)
    }

    fn grow(&mut self, bytes: u64, entries: usize) {
        if let Some((used, count)) = self.used.as_mut() {
            *used += bytes;
            *count += entries;
        }
    }

    fn forget_usage(&mut self) {
        self.used = None;
    }
}

/// Whether `path` is a Windows reparse point (a junction, which `is_symlink` does not report).
#[cfg(windows)]
fn is_reparse_point(path: &Path) -> bool {
    use std::os::windows::fs::MetadataExt;
    const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
    fs::symlink_metadata(path)
        .is_ok_and(|meta| meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0)
}

#[cfg(not(windows))]
fn is_reparse_point(_path: &Path) -> bool {
    false
}

fn host_entry(name: String, meta: &fs::Metadata) -> Entry {
    let (date, time) = meta
        .modified()
        .ok()
        .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or((FAT_EPOCH_DATE, 0), |since| fat_stamp(since.as_secs()));
    Entry {
        name,
        is_dir: meta.is_dir(),
        size: if meta.is_dir() { 0 } else { meta.len() },
        date,
        time,
    }
}

/// FAT's date and time of `seconds` since 1970 (UTC; the cart has no time zone).
#[must_use]
pub fn fat_stamp(seconds: u64) -> (u16, u16) {
    let (year, month, day, hour, minute, second) = civil(seconds);
    let year = year.clamp(1980, 2107) - 1980;
    let date = u16::try_from((year << 9) | (month << 5) | day).unwrap_or(FAT_EPOCH_DATE);
    let time = u16::try_from((hour << 11) | (minute << 5) | (second / 2)).unwrap_or(0);
    (date, time)
}

/// Year, month, day, hour, minute and second of `seconds` since 1970, UTC (Howard Hinnant's
/// `civil_from_days`).
#[must_use]
pub fn civil(seconds: u64) -> (u64, u64, u64, u64, u64, u64) {
    let days = seconds / 86_400;
    let rest = seconds % 86_400;
    let z = days + 719_468;
    let era = z / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + u64::from(month <= 2);
    (year, month, day, rest / 3600, rest / 60 % 60, rest % 60)
}

impl SdBackend for HostCard {
    fn stat(&mut self, path: &SdPath) -> Result<Option<Entry>, Fr> {
        let host = self.resolve(path)?;
        match fs::symlink_metadata(&host) {
            Ok(meta) => Ok(Some(host_entry(
                path.parts().last().cloned().unwrap_or_default(),
                &meta,
            ))),
            Err(_) => Ok(None),
        }
        .map(|entry| {
            // The resolved name, as stored on the card.
            entry.map(|mut entry| {
                if let Some(name) = host.file_name() {
                    if !path.is_root() {
                        entry.name = name.to_string_lossy().into_owned();
                    }
                }
                entry
            })
        })
    }

    fn list(&mut self, path: &SdPath) -> Result<Vec<Entry>, Fr> {
        let host = self.resolve(path)?;
        let list = fs::read_dir(&host).map_err(|_| Fr::NoPath)?;
        Ok(list
            .filter_map(Result::ok)
            .filter_map(|entry| {
                let meta = fs::symlink_metadata(entry.path()).ok()?;
                // Links are not shown: they could only be refused when opened.
                if meta.file_type().is_symlink() || is_reparse_point(&entry.path()) {
                    return None;
                }
                let name = entry.file_name().into_string().ok()?;
                SdPath::parse(name.as_bytes()).ok()?;
                Some(host_entry(name, &meta))
            })
            .collect())
    }

    fn read(&mut self, path: &SdPath, offset: u64, buf: &mut [u8]) -> Result<usize, Fr> {
        let host = self.resolve(path)?;
        let mut file = fs::File::open(host).map_err(|_| Fr::NoFile)?;
        file.seek(SeekFrom::Start(offset))
            .map_err(|_| Fr::DiskErr)?;
        let mut done = 0;
        while done < buf.len() {
            match file.read(&mut buf[done..]) {
                Ok(0) => break,
                Ok(count) => done += count,
                Err(_) => return Err(Fr::DiskErr),
            }
        }
        Ok(done)
    }

    fn write(&mut self, path: &SdPath, offset: u64, data: &[u8]) -> Result<(), Fr> {
        let host = self.resolve(path)?;
        let length = fs::symlink_metadata(&host).map_err(|_| Fr::NoFile)?.len();
        let end = offset.checked_add(data.len() as u64).ok_or(Fr::Denied)?;
        let growth = end.saturating_sub(length);
        if self.usage().0 + growth > self.quota {
            return Err(Fr::Denied);
        }
        let mut file = fs::OpenOptions::new()
            .write(true)
            .open(host)
            .map_err(|_| Fr::Denied)?;
        file.seek(SeekFrom::Start(offset))
            .map_err(|_| Fr::DiskErr)?;
        file.write_all(data).map_err(|_| Fr::DiskErr)?;
        self.grow(growth, 0);
        Ok(())
    }

    fn create(&mut self, path: &SdPath, truncate: bool) -> Result<(), Fr> {
        if path.is_root() {
            return Err(Fr::Denied);
        }
        let host = self.resolve(path)?;
        match fs::symlink_metadata(&host) {
            Ok(meta) if meta.is_dir() => Err(Fr::Denied),
            Ok(_) => {
                if truncate {
                    fs::OpenOptions::new()
                        .write(true)
                        .truncate(true)
                        .open(&host)
                        .map_err(|_| Fr::Denied)?;
                    self.forget_usage();
                }
                Ok(())
            }
            Err(_) => {
                if self.usage().1 >= MAX_FILES {
                    return Err(Fr::Denied);
                }
                fs::OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(&host)
                    .map_err(|_| Fr::Denied)?;
                self.grow(0, 1);
                Ok(())
            }
        }
    }

    fn mkdir(&mut self, path: &SdPath) -> Result<(), Fr> {
        if path.is_root() {
            return Err(Fr::Exist);
        }
        let host = self.resolve(path)?;
        if fs::symlink_metadata(&host).is_ok() {
            return Err(Fr::Exist);
        }
        if self.usage().1 >= MAX_FILES {
            return Err(Fr::Denied);
        }
        fs::create_dir(&host).map_err(|_| Fr::Denied)?;
        self.grow(0, 1);
        Ok(())
    }

    fn remove(&mut self, path: &SdPath) -> Result<(), Fr> {
        if path.is_root() {
            return Err(Fr::Denied);
        }
        let host = self.resolve(path)?;
        let meta = fs::symlink_metadata(&host).map_err(|_| Fr::NoFile)?;
        // `remove_dir` refuses a folder that is not empty: `FatFs`'s `FR_DENIED`.
        let done = if meta.is_dir() {
            fs::remove_dir(&host)
        } else {
            fs::remove_file(&host)
        };
        done.map_err(|_| Fr::Denied)?;
        self.forget_usage();
        Ok(())
    }

    fn rename(&mut self, from: &SdPath, to: &SdPath) -> Result<(), Fr> {
        if from.is_root() || to.is_root() {
            return Err(Fr::Denied);
        }
        let source = self.resolve(from)?;
        let target = self.resolve(to)?;
        fs::symlink_metadata(&source).map_err(|_| Fr::NoFile)?;
        if fs::symlink_metadata(&target).is_ok() {
            return Err(Fr::Exist);
        }
        fs::rename(source, target).map_err(|_| Fr::Denied)
    }

    fn free(&mut self) -> u64 {
        self.quota.saturating_sub(self.usage().0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_jail_refuses_every_way_out() {
        for bad in [
            "..",
            "../x",
            "a/../../x",
            "a/..",
            "...",
            "a\\..\\b",
            "C:/Windows",
            "c:\\x",
            "1:/x",
            "a:b",
            "con",
            "CON.txt",
            "a/nul.bin",
            "com1",
            "lpt9.dat",
            "a?b",
            "a*",
            "a<b",
            "a|b",
            "a\"b",
            "a\u{1}b",
        ] {
            assert_eq!(SdPath::parse(bad.as_bytes()), Err(Fr::InvalidName), "{bad}");
        }
        assert_eq!(SdPath::parse(&[0xFF, b'a']), Err(Fr::InvalidName));
        assert_eq!(
            SdPath::parse(&vec![b'a'; MAX_PATH + 1]),
            Err(Fr::InvalidName)
        );
    }

    #[test]
    fn the_jail_keeps_what_fatfs_accepts() {
        let path = SdPath::parse(b"0:/EDN8//sysdata/./registry.bin").unwrap();
        assert_eq!(path.display(), "/EDN8/sysdata/registry.bin");
        // `FatFs` strips trailing dots and spaces.
        assert_eq!(SdPath::parse(b"name. . ").unwrap().display(), "/name");
        assert_eq!(SdPath::parse(b"/").unwrap(), SdPath::root());
        assert_eq!(SdPath::parse(b"").unwrap(), SdPath::root());
        assert_eq!(
            SdPath::parse(b"Com10/console.txt").unwrap().parts().len(),
            2
        );
        assert_eq!(
            SdPath::parse(b"a/b").unwrap().key(),
            SdPath::parse(b"A\\B").unwrap().key()
        );
    }

    #[test]
    fn a_memory_card_holds_folders_and_files() {
        let mut card = MemoryCard::new(64);
        card.insert("EDN8/x.bin", b"abc");
        let x = SdPath::parse(b"edn8/X.BIN").unwrap();
        assert_eq!(card.stat(&x).unwrap().unwrap().size, 3);
        let mut buf = [0; 8];
        assert_eq!(card.read(&x, 1, &mut buf).unwrap(), 2);
        assert_eq!(&buf[..2], b"bc");
        assert_eq!(card.write(&x, 0, &[0; 100]), Err(Fr::Denied));
        assert_eq!(
            card.remove(&SdPath::parse(b"edn8").unwrap()),
            Err(Fr::Denied)
        );
        assert_eq!(card.list(&SdPath::root()).unwrap().len(), 1);
    }

    #[test]
    fn a_host_card_stays_inside_its_root() {
        let base = std::env::temp_dir().join(format!("zax-everdrive-jail-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let outside = base.join("outside.txt");
        fs::create_dir_all(&base).unwrap();
        fs::write(&outside, b"secret").unwrap();
        let mut card = HostCard::open(&base.join("sd"), 1024).unwrap();
        let file = SdPath::parse(b"Dir/File.txt").unwrap();
        assert_eq!(card.create(&file, false), Err(Fr::NoPath));
        card.mkdir(&SdPath::parse(b"dir").unwrap()).unwrap();
        card.create(&file, false).unwrap();
        card.write(&file, 0, b"hello").unwrap();
        // Found again without regard to case.
        let mut buf = [0; 5];
        card.read(&SdPath::parse(b"DIR/file.TXT").unwrap(), 0, &mut buf)
            .unwrap();
        assert_eq!(&buf, b"hello");
        assert!(base.join("sd").join("dir").join("File.txt").exists());
        // The quota holds.
        assert_eq!(card.write(&file, 0, &[0; 2048]), Err(Fr::Denied));
        // Nothing outside was touched.
        assert_eq!(fs::read(&outside).unwrap(), b"secret");
        let _ = fs::remove_dir_all(&base);
    }

    #[cfg(windows)]
    #[test]
    fn a_host_card_refuses_a_junction_out() {
        let base =
            std::env::temp_dir().join(format!("zax-everdrive-junction-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(base.join("sd")).unwrap();
        fs::create_dir_all(base.join("away")).unwrap();
        // A junction needs no privilege, unlike a symbolic link.
        let made = std::process::Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .arg(base.join("sd").join("link"))
            .arg(base.join("away"))
            .output()
            .is_ok_and(|out| out.status.success());
        if made {
            let mut card = HostCard::open(&base.join("sd"), 1024).unwrap();
            let through = SdPath::parse(b"link/x.txt").unwrap();
            assert_eq!(card.create(&through, false), Err(Fr::Denied));
            assert!(
                card.list(&SdPath::root()).unwrap().is_empty(),
                "a junction is not listed"
            );
            assert!(!base.join("away").join("x.txt").exists());
            let _ = fs::remove_dir(base.join("sd").join("link"));
        }
        let _ = fs::remove_dir_all(&base);
    }

    #[cfg(unix)]
    #[test]
    fn a_host_card_refuses_a_link_out() {
        let base = std::env::temp_dir().join(format!("zax-everdrive-link-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(base.join("sd")).unwrap();
        fs::create_dir_all(base.join("away")).unwrap();
        std::os::unix::fs::symlink(base.join("away"), base.join("sd").join("link")).unwrap();
        let mut card = HostCard::open(&base.join("sd"), 1024).unwrap();
        let through = SdPath::parse(b"link/x.txt").unwrap();
        assert_eq!(card.create(&through, false), Err(Fr::Denied));
        assert!(!base.join("away").join("x.txt").exists());
        let _ = fs::remove_dir_all(&base);
    }
}
