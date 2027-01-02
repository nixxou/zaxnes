//! Where the program keeps its user data (SPEC-09 §2): the per-user folder, the portable
//! `userdata` folder next to the executable, or an explicit root, and the files inside it.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use time::format_description::FormatItem;
use time::macros::format_description;
use time::OffsetDateTime;

/// Name of the per-user folder.
pub const PRODUCT_NAME: &str = "Zaxnes";
/// Name of the folder of the previous product, whose content is migrated once (AMD-029 §2).
pub const LEGACY_PRODUCT_NAME: &str = "Sen";
/// A file of this name next to the executable switches to the portable mode.
pub const PORTABLE_MARKER_NAME: &str = "portable.txt";
/// Folder of the portable mode, next to the executable.
pub const PORTABLE_FOLDER_NAME: &str = "userdata";
/// Folder of the profiles, in the user root and next to the executable.
pub const PROFILES_FOLDER_NAME: &str = "profiles";

const CORRUPT_STAMP: &[FormatItem<'static>] =
    format_description!("[year][month][day]-[hour][minute][second]");

/// Where the root of the user data was found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UserDataRootKind {
    /// The per-user application data folder.
    LocalAppData,
    /// The `userdata` folder next to the executable, chosen by a `portable.txt` marker.
    Portable,
    /// A root given on the command line (`--userdata`).
    Explicit,
}

/// The extension of a battery RAM file.
pub const BATTERY_EXTENSION: &str = "srm";
/// The extension of a flash save file (lot MAPPERS-P).
pub const FLASH_EXTENSION: &str = "flash";
/// The extension of the file of ASCII's Turbo File, the save storage some games plug.
pub const TURBO_FILE_EXTENSION: &str = "turbofile";
/// The extension of the file of IGS's Battle Box, the save storage some games plug.
pub const BATTLE_BOX_EXTENSION: &str = "battlebox";

/// The folders and files of the user data.
#[derive(Debug, Clone)]
pub struct UserDataPaths {
    /// Root folder.
    pub root: PathBuf,
    /// How the root was chosen.
    pub kind: UserDataRootKind,
    /// `settings.json`.
    pub settings_file: PathBuf,
    /// `input.json`.
    pub input_file: PathBuf,
    /// `library.json`.
    pub library_file: PathBuf,
    /// Folder of the save states.
    pub saves_directory: PathBuf,
    /// Index of the save slots.
    pub save_index_file: PathBuf,
    /// Folder of the battery-backed RAM files.
    pub battery_directory: PathBuf,
    /// Folder of the user's profiles.
    pub profiles_directory: PathBuf,
    /// Folder of the executable.
    pub executable_directory: PathBuf,
    /// Folder of the profiles shipped with the program.
    pub program_profiles_directory: PathBuf,
    /// Folder of the cover art.
    pub covers_directory: PathBuf,
    /// Folder of the logs.
    pub logs_directory: PathBuf,
    /// Folder of the movies (`.zmv`).
    pub movies_directory: PathBuf,
    /// Folder of the resolved-tile caches of the "3dh" profiles (AMD-062 REQ-PROF-082).
    pub tiles_directory: PathBuf,
    /// Whether the root accepts writes (REQ-PERS-073).
    pub is_writable: bool,
    /// The legacy root this root was copied from, when it was.
    pub migrated_from: Option<PathBuf>,
    /// The notification text shown when a write is attempted on a read-only root.
    pub unwritable_message: Option<String>,
}

impl UserDataPaths {
    fn new(root: PathBuf, kind: UserDataRootKind, executable_directory: PathBuf) -> Self {
        let saves_directory = root.join("saves");
        Self {
            settings_file: root.join("settings.json"),
            input_file: root.join("input.json"),
            library_file: root.join("library.json"),
            save_index_file: saves_directory.join("index.json"),
            saves_directory,
            battery_directory: root.join("battery"),
            profiles_directory: root.join(PROFILES_FOLDER_NAME),
            program_profiles_directory: executable_directory.join(PROFILES_FOLDER_NAME),
            covers_directory: root.join("covers"),
            logs_directory: root.join("logs"),
            movies_directory: root.join("movies"),
            tiles_directory: root.join("tiles"),
            root,
            kind,
            executable_directory,
            is_writable: false,
            migrated_from: None,
            unwritable_message: None,
        }
    }

    /// The save state file of `slot_id` for the ROM whose file name, without its extension, is
    /// `rom` (owner request): `<rom>.ss<n>`, the quick slot's `<rom>.ss0`.
    #[must_use]
    pub fn slot_state_file(&self, rom: &str, slot_id: &str) -> PathBuf {
        self.saves_directory
            .join(format!("{rom}.{}", slot_extension(slot_id)))
    }

    /// The thumbnail of `slot_id` for the ROM `rom`: `<rom>.ss<n>.png`.
    #[must_use]
    pub fn slot_thumbnail_file(&self, rom: &str, slot_id: &str) -> PathBuf {
        self.saves_directory
            .join(format!("{rom}.{}.png", slot_extension(slot_id)))
    }

    /// The save state file of `slot_id` as the slots shared by every game had it
    /// (`<slot>.state`), before the files were named after the ROM.
    #[must_use]
    pub fn legacy_slot_state_file(&self, slot_id: &str) -> PathBuf {
        self.saves_directory.join(format!("{slot_id}.state"))
    }

    /// The thumbnail of `slot_id` as the shared slots had it (`<slot>.png`).
    #[must_use]
    pub fn legacy_slot_thumbnail_file(&self, slot_id: &str) -> PathBuf {
        self.saves_directory.join(format!("{slot_id}.png"))
    }

    /// The save state of the resume point (AMD-053 REQ-LOOP-076): `resume.state`. It is a store
    /// of its own, common to every game and distinct from the 36 numbered slots and the quick
    /// slot, which are the files of a ROM (Q-102).
    #[must_use]
    pub fn resume_state_file(&self) -> PathBuf {
        self.saves_directory.join("resume.state")
    }

    /// The thumbnail of the resume point: `resume.png`.
    #[must_use]
    pub fn resume_thumbnail_file(&self) -> PathBuf {
        self.saves_directory.join("resume.png")
    }

    /// The battery RAM file `<name>.srm`: the ROM's file name without its extension (owner
    /// request), or, as the files were named before, the ROM's fingerprint.
    #[must_use]
    pub fn battery_file(&self, name: &str) -> PathBuf {
        self.save_file(name, BATTERY_EXTENSION)
    }

    /// The flash save of the ROM `name` (lot MAPPERS-P): `<name>.flash` beside its RAM file,
    /// the changed sectors of a board whose save medium is its flash chip.
    #[must_use]
    pub fn flash_file(&self, name: &str) -> PathBuf {
        self.save_file(name, FLASH_EXTENSION)
    }

    /// `<name>.<extension>` in the cartridge saves' folder.
    #[must_use]
    pub fn save_file(&self, name: &str, extension: &str) -> PathBuf {
        self.battery_directory.join(format!("{name}.{extension}"))
    }

    /// Movie `number` of the ROM `rom`: `<rom>.mv<number>` (owner request).
    #[must_use]
    pub fn movie_file(&self, rom: &str, number: u32) -> PathBuf {
        self.movies_directory.join(format!("{rom}.mv{number}"))
    }

    /// The resolved-tile cache of the profile `id`: `tiles/<id>.tiles` (AMD-062 REQ-PROF-082).
    #[must_use]
    pub fn tile_cache_file(&self, id: &str) -> PathBuf {
        self.tiles_directory
            .join(zax_profiles::hash::tile_cache::file_name(id))
    }

    /// Resolves the root, in this order: the explicit root, the portable folder when the marker
    /// is next to the executable, the per-user folder (migrating the legacy one first). The
    /// folders are then created and probed for writing.
    ///
    /// `executable_directory` and `local_app_data_directory` default to the running executable's
    /// folder and the platform's per-user data folder; tests pass their own.
    #[must_use]
    pub fn resolve(
        explicit_root: Option<&Path>,
        executable_directory: Option<&Path>,
        local_app_data_directory: Option<&Path>,
    ) -> Self {
        let base =
            executable_directory.map_or_else(default_executable_directory, Path::to_path_buf);
        let explicit_root = explicit_root.filter(|root| !root.as_os_str().is_empty());
        let local = || {
            local_app_data_directory
                .map(Path::to_path_buf)
                .or_else(default_local_app_data)
                .unwrap_or_else(|| base.clone())
        };
        let mut paths = match explicit_root {
            Some(root) => Self::new(absolute(root), UserDataRootKind::Explicit, base),
            None if base.join(PORTABLE_MARKER_NAME).is_file() => {
                // Owner request: the Windows package is portable by default, and a portable
                // folder starts on its own: nothing is read from the per-user folder (owner
                // request, 2026-11-12). A folder that takes no writes (Program Files) leaves the
                // data in the per-user folder.
                let mut paths = Self::new(
                    base.join(PORTABLE_FOLDER_NAME),
                    UserDataRootKind::Portable,
                    base.clone(),
                );
                paths.ensure_directories();
                if paths.is_writable {
                    return paths;
                }
                Self::per_user(&local(), base)
            }
            None => Self::per_user(&local(), base),
        };
        paths.ensure_directories();
        paths
    }

    /// The per-user root under `local`, the legacy root copied into it first.
    fn per_user(local: &Path, base: PathBuf) -> Self {
        let mut paths = Self::new(
            local.join(PRODUCT_NAME),
            UserDataRootKind::LocalAppData,
            base,
        );
        // Before `ensure_directories`, which would create the new root and make it look as if it
        // had always been there (AMD-029 §2).
        let legacy = local.join(LEGACY_PRODUCT_NAME);
        if try_copy_legacy_root(&legacy, &paths.root) {
            paths.migrated_from = Some(legacy);
        }
        paths
    }

    /// Creates the folders and probes the root for writing, which sets
    /// [`is_writable`](Self::is_writable) (REQ-PERS-073).
    pub fn ensure_directories(&mut self) {
        self.is_writable = self.create_and_probe().is_ok();
        if self.is_writable {
            // Lot SYSTEMS: every machine's folders, empty, for the player to fill.
            crate::systems::create_folders(&self.root);
        }
        self.unwritable_message = (!self.is_writable)
            .then(|| format!("User data folder is not writable: {}", self.root.display()));
    }

    fn create_and_probe(&self) -> io::Result<()> {
        for folder in [
            &self.root,
            &self.saves_directory,
            &self.battery_directory,
            &self.profiles_directory,
            &self.logs_directory,
        ] {
            fs::create_dir_all(folder)?;
        }
        let probe = self.root.join(".write-probe");
        fs::write(&probe, [])?;
        fs::remove_file(probe)
    }
}

/// Copies `legacy_root` to `new_root` when the new one does not exist yet (AMD-029 §2). Returns
/// whether it did. A half-copied root is still usable (what is missing takes its defaults, and
/// the old root is untouched), so a failure only reports false.
#[must_use]
pub fn try_copy_legacy_root(legacy_root: &Path, new_root: &Path) -> bool {
    if new_root.exists() || !legacy_root.is_dir() {
        return false;
    }
    // The same folder under two spellings would copy a tree onto itself.
    if same_folder(legacy_root, new_root) {
        return false;
    }
    copy_tree(legacy_root, new_root).is_ok()
}

fn same_folder(left: &Path, right: &Path) -> bool {
    let normal = |path: &Path| {
        absolute(path)
            .to_string_lossy()
            .trim_end_matches(['/', '\\'])
            .to_lowercase()
    };
    normal(left) == normal(right)
}

fn copy_tree(source: &Path, destination: &Path) -> io::Result<()> {
    fs::create_dir_all(destination)?;
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let target = destination.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_tree(&entry.path(), &target)?;
        } else if !target.exists() {
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

/// Writes `contents` to `path` through a temporary file beside it, then a replace
/// (REQ-PERS-021).
///
/// # Errors
/// The folder or the file could not be written.
pub fn write_atomic(path: &Path, contents: &[u8]) -> io::Result<()> {
    let directory = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty());
    if let Some(directory) = directory {
        fs::create_dir_all(directory)?;
    }
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(".tmp");
    let temporary = path.with_file_name(name);
    fs::write(&temporary, contents)?;
    fs::rename(temporary, path)
}

/// The extension of the state file of `slot_id`: `ss<n>`, the quick slot's `ss0`.
#[must_use]
pub fn slot_extension(slot_id: &str) -> String {
    if slot_id == crate::persistence::save_slots::QUICK_SLOT_ID {
        "ss0".to_owned()
    } else {
        format!("ss{slot_id}")
    }
}

/// The name the files of the ROM `rom_path` are given (owner request): its file name without
/// its extension (an archive's for a ROM in one).
#[must_use]
pub fn rom_file_stem(rom_path: &str) -> Option<String> {
    Path::new(rom_path)
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .filter(|stem| !stem.is_empty())
}

/// Sets an unreadable file aside as `<path>.corrupt-<timestamp>` (REQ-PERS-022). Nothing else
/// can be done when that fails: the caller carries on with defaults.
pub fn set_aside_corrupt_file(path: &Path, now: OffsetDateTime) {
    if !path.is_file() {
        return;
    }
    let Ok(stamp) = now.format(CORRUPT_STAMP) else {
        return;
    };
    let mut target = path.as_os_str().to_os_string();
    target.push(format!(".corrupt-{stamp}"));
    if fs::rename(path, PathBuf::from(target)).is_err() {
        // The caller carries on with defaults whether or not the file could be moved.
    }
}

/// Deletes `path` when it is a file. A file that cannot be removed stays, which every caller
/// tolerates (as C#).
pub fn remove_file_if_present(path: &Path) {
    if path.is_file() && fs::remove_file(path).is_err() {
        // Left in place: the next write replaces it.
    }
}

fn absolute(path: &Path) -> PathBuf {
    std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf())
}

fn default_executable_directory() -> PathBuf {
    zax_nes::pack_files::program_directory().unwrap_or_else(|| PathBuf::from("."))
}

fn default_local_app_data() -> Option<PathBuf> {
    let from_env = |name: &str| {
        std::env::var_os(name)
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
    };
    // macOS: ~/Library/Application Support, the folder Apple's guidelines give an application's
    // data.
    #[cfg(target_os = "macos")]
    if let Some(home) = from_env("HOME") {
        return Some(home.join("Library").join("Application Support"));
    }
    from_env("LOCALAPPDATA")
        .or_else(|| from_env("XDG_DATA_HOME"))
        .or_else(|| from_env("HOME").map(|home| home.join(".local").join("share")))
}
