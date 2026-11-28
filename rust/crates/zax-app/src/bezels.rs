//! Lot BEZELS (owner request, 2026-11-27): the bezels of The Bezel Project
//! (<https://github.com/thebezelproject>), drawn around the 2D picture.
//!
//! The game database says which ROM images have one ([`crate::gamedb::Rom::bezel`]): its folder,
//! `NES` or `Famicom`, and its name, the image's first No-Intro name. They are kept in the
//! [`FOLDER`] of the user data, `bezels/NES/<name>.png` and `bezels/Famicom/<name>.png`, as the
//! project lays them out. A bezel missing there is downloaded from the project's repository the
//! first time it is wanted ([`Downloader::request`]); the options can download them all at once
//! ([`Downloader::download_all`]). Nothing is asked of the network for an image the database
//! gives no bezel.
//!
//! A bezel of one's own (owner request, 2026-11-28) goes in [`CUSTOM`], named after the ROM file
//! (`bezels/Custom/<file name without extension>.png`): it is taken before the database's, for
//! any ROM, a homebrew or a test ROM the database does not know. Never downloaded.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use zax_achievements::{HttpRequest, Transport};

pub mod geometry;
pub mod layout;
pub mod mega_bezel;
pub mod show;

/// The folder of the bezels in the user data.
pub const FOLDER: &str = "bezels";

/// The folder of the bezels of one's own, under [`FOLDER`].
pub const CUSTOM: &str = "Custom";

/// Where the project's repositories are read from: `<BASE><folder>/master/...`.
const BASE_URL: &str = "https://raw.githubusercontent.com/thebezelproject/bezelproject-";

/// What the requests say they come from (no user detail).
const USER_AGENT: &str = "Zaxnes";

/// How many bezels are downloaded at once by [`Downloader::download_all`].
const PARALLEL_DOWNLOADS: usize = 4;

/// The start of every PNG file.
const PNG_SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";

/// One bezel of the project.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Bezel {
    /// Its folder: `NES` or `Famicom`.
    pub folder: &'static str,
    /// Its file name without `.png`.
    pub name: &'static str,
}

impl Bezel {
    /// The bezel of the ROM image of data CRC `data_crc`, if the database gives it one.
    #[must_use]
    pub fn of_rom(data_crc: u32) -> Option<Self> {
        let (folder, name) = crate::gamedb::rom(data_crc)?.bezel()?;
        Some(Self { folder, name })
    }

    /// The bezel of one's own of the ROM file `rom` in the user data folder `root`, if there is
    /// one (`bezels/Custom/<file name without extension>.png`).
    #[must_use]
    pub fn own(root: &Path, rom: &Path) -> Option<Self> {
        let stem = rom.file_stem()?.to_str()?;
        let bezel = Self {
            folder: CUSTOM,
            name: intern(stem),
        };
        bezel.file(root).is_file().then_some(bezel)
    }

    /// Every bezel the database gives an image, each once, sorted.
    #[must_use]
    pub fn all() -> Vec<Self> {
        let set: BTreeSet<Self> = crate::gamedb::roms()
            .iter()
            .filter_map(crate::gamedb::Rom::bezel)
            .map(|(folder, name)| Self { folder, name })
            .collect();
        set.into_iter().collect()
    }

    /// Its address in the project's repository.
    #[must_use]
    pub fn url(&self) -> String {
        format!(
            "{BASE_URL}{folder}/master/retroarch/overlay/GameBezels/{folder}/{}.png",
            encode(self.name),
            folder = self.folder
        )
    }

    /// Its file under the user data folder `root`.
    #[must_use]
    pub fn file(&self, root: &Path) -> PathBuf {
        root.join(FOLDER)
            .join(self.folder)
            .join(format!("{}.png", self.name))
    }
}

/// `name` kept for the rest of the run, once whatever the times it is asked (the names of the
/// bezels of one's own: one per ROM file played).
fn intern(name: &str) -> &'static str {
    static NAMES: Mutex<BTreeSet<&'static str>> = Mutex::new(BTreeSet::new());
    let mut names = NAMES.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(known) = names.get(name) {
        return known;
    }
    let kept: &'static str = Box::leak(name.to_owned().into_boxed_str());
    names.insert(kept);
    kept
}

/// `name` as a part of a URL path: every byte but the unreserved ones (RFC 3986) as `%XX`.
fn encode(name: &str) -> String {
    use std::fmt::Write as _;
    let mut out = String::with_capacity(name.len() * 3);
    for byte in name.bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
            out.push(char::from(byte));
        } else {
            let _ = write!(out, "%{byte:02X}");
        }
    }
    out
}

/// Why a bezel could not be had.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FetchError {
    /// The server could not be reached, or answered with this HTTP status.
    Server(i32),
    /// The answer was not a PNG.
    NotPng,
    /// The file could not be written.
    Write(String),
}

impl std::fmt::Display for FetchError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Server(status) => write!(formatter, "the server answered {status}"),
            Self::NotPng => formatter.write_str("the answer is not a PNG"),
            Self::Write(error) => write!(formatter, "it could not be written: {error}"),
        }
    }
}

/// Downloads `bezel` into the user data folder `root`, through a file of its own renamed once
/// whole, so that a cut download never leaves half a picture.
///
/// # Errors
///
/// When the server does not give it, gives something else than a PNG, or the file cannot be
/// written.
pub fn fetch(transport: &dyn Transport, bezel: Bezel, root: &Path) -> Result<PathBuf, FetchError> {
    let response = transport.send(&HttpRequest {
        url: bezel.url(),
        post_data: None,
        content_type: None,
        user_agent: USER_AGENT.to_owned(),
    });
    if response.status != 200 {
        return Err(FetchError::Server(response.status));
    }
    if !response.body.starts_with(PNG_SIGNATURE) {
        return Err(FetchError::NotPng);
    }
    let file = bezel.file(root);
    let write = || -> std::io::Result<()> {
        if let Some(folder) = file.parent() {
            std::fs::create_dir_all(folder)?;
        }
        let part = file.with_extension("png.part");
        std::fs::write(&part, &response.body)?;
        std::fs::rename(&part, &file)
    };
    write().map_err(|error| FetchError::Write(error.to_string()))?;
    Ok(file)
}

/// Where a bezel stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BezelState {
    /// On disk, at this path.
    Ready(PathBuf),
    /// Being downloaded.
    Downloading,
    /// Not had in this run: the download failed (it is tried again at the next launch).
    Unavailable,
}

/// How [`Downloader::download_all`] goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Progress {
    /// The bezels the database names.
    pub total: usize,
    /// Those done: already there, downloaded, or failed.
    pub done: usize,
    /// Those that failed.
    pub failed: usize,
    /// Whether it is over (finished or cancelled).
    pub over: bool,
}

#[derive(Default)]
struct Shared {
    downloading: BTreeSet<Bezel>,
    failed: BTreeSet<Bezel>,
}

/// The bezels being downloaded, on threads of their own.
pub struct Downloader {
    transport: Arc<dyn Transport>,
    root: PathBuf,
    shared: Arc<Mutex<Shared>>,
    all: Option<AllDownload>,
}

struct AllDownload {
    total: usize,
    done: Arc<AtomicUsize>,
    failed: Arc<AtomicUsize>,
    cancel: Arc<AtomicBool>,
    over: Arc<AtomicBool>,
}

impl Downloader {
    /// A downloader into the user data folder `root`, through `transport`.
    #[must_use]
    pub fn new(transport: Arc<dyn Transport>, root: PathBuf) -> Self {
        Self {
            transport,
            root,
            shared: Arc::new(Mutex::new(Shared::default())),
            all: None,
        }
    }

    /// The user data folder the bezels are kept in.
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    fn shared(&self) -> std::sync::MutexGuard<'_, Shared> {
        self.shared.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Where `bezel` stands; a bezel neither on disk, nor being downloaded, nor failed in this
    /// run starts downloading.
    #[must_use]
    pub fn request(&self, bezel: Bezel) -> BezelState {
        let file = bezel.file(&self.root);
        if file.is_file() {
            return BezelState::Ready(file);
        }
        let mut shared = self.shared();
        if shared.failed.contains(&bezel) {
            return BezelState::Unavailable;
        }
        if shared.downloading.insert(bezel) {
            drop(shared);
            let transport = Arc::clone(&self.transport);
            let root = self.root.clone();
            let shared = Arc::clone(&self.shared);
            std::thread::spawn(move || {
                let result = fetch(transport.as_ref(), bezel, &root);
                let mut shared = shared.lock().unwrap_or_else(PoisonError::into_inner);
                shared.downloading.remove(&bezel);
                if result.is_err() {
                    shared.failed.insert(bezel);
                }
            });
        }
        BezelState::Downloading
    }

    /// Downloads every bezel the database names that is not on disk yet, a few at a time; a
    /// second call while one runs does nothing.
    pub fn download_all(&mut self) {
        if self
            .all
            .as_ref()
            .is_some_and(|all| !all.over.load(Ordering::Acquire))
        {
            return;
        }
        let bezels = Bezel::all();
        let all = AllDownload {
            total: bezels.len(),
            done: Arc::new(AtomicUsize::new(0)),
            failed: Arc::new(AtomicUsize::new(0)),
            cancel: Arc::new(AtomicBool::new(false)),
            over: Arc::new(AtomicBool::new(false)),
        };
        let (done, failed, cancel, over) = (
            Arc::clone(&all.done),
            Arc::clone(&all.failed),
            Arc::clone(&all.cancel),
            Arc::clone(&all.over),
        );
        let transport = Arc::clone(&self.transport);
        let root = self.root.clone();
        let shared = Arc::clone(&self.shared);
        let next = Arc::new(AtomicUsize::new(0));
        std::thread::spawn(move || {
            std::thread::scope(|scope| {
                for _ in 0..PARALLEL_DOWNLOADS {
                    scope.spawn(|| loop {
                        if cancel.load(Ordering::Acquire) {
                            return;
                        }
                        let Some(&bezel) = bezels.get(next.fetch_add(1, Ordering::AcqRel)) else {
                            return;
                        };
                        if !bezel.file(&root).is_file()
                            && fetch(transport.as_ref(), bezel, &root).is_err()
                        {
                            failed.fetch_add(1, Ordering::AcqRel);
                        } else {
                            // Had now: a game that wanted it and failed earlier gets it.
                            shared
                                .lock()
                                .unwrap_or_else(PoisonError::into_inner)
                                .failed
                                .remove(&bezel);
                        }
                        done.fetch_add(1, Ordering::AcqRel);
                    });
                }
            });
            over.store(true, Ordering::Release);
        });
        self.all = Some(all);
    }

    /// Stops [`Self::download_all`] after the bezels being downloaded.
    pub fn cancel_all(&self) {
        if let Some(all) = &self.all {
            all.cancel.store(true, Ordering::Release);
        }
    }

    /// How [`Self::download_all`] goes, if it was started.
    #[must_use]
    pub fn progress(&self) -> Option<Progress> {
        self.all.as_ref().map(|all| Progress {
            total: all.total,
            done: all.done.load(Ordering::Acquire),
            failed: all.failed.load(Ordering::Acquire),
            over: all.over.load(Ordering::Acquire),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A bezel of one's own, named after the ROM file, is taken; none without its file.
    #[test]
    fn a_bezel_of_ones_own_goes_by_the_rom_file() {
        let root = std::env::temp_dir().join(format!("zaxnes-bezel-own-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let rom = Path::new("roms/Scaling Test (USA).nes");
        assert_eq!(None, Bezel::own(&root, rom));
        let file = root.join(FOLDER).join(CUSTOM).join("Scaling Test (USA).png");
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, b"png").unwrap();
        let bezel = Bezel::own(&root, rom).unwrap();
        assert_eq!((CUSTOM, "Scaling Test (USA)"), (bezel.folder, bezel.name));
        assert_eq!(file, bezel.file(&root));
        let _ = std::fs::remove_dir_all(&root);
    }
    use zax_achievements::HttpResponse;

    /// Answers a PNG for every address, except those holding `missing`; counts the requests.
    struct FakeServer {
        missing: &'static str,
        requests: AtomicUsize,
    }

    impl Transport for FakeServer {
        fn send(&self, request: &HttpRequest) -> HttpResponse {
            self.requests.fetch_add(1, Ordering::AcqRel);
            if request.url.contains(self.missing) {
                return HttpResponse {
                    status: 404,
                    body: b"404: Not Found".to_vec(),
                };
            }
            let mut body = PNG_SIGNATURE.to_vec();
            body.extend_from_slice(request.url.as_bytes());
            HttpResponse { status: 200, body }
        }
    }

    fn server(missing: &'static str) -> Arc<FakeServer> {
        Arc::new(FakeServer {
            missing,
            requests: AtomicUsize::new(0),
        })
    }

    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("zaxnes-bezels-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    const SMB: Bezel = Bezel {
        folder: "NES",
        name: "Super Mario Bros. (World)",
    };

    #[test]
    fn a_bezel_has_its_address_and_its_file() {
        assert_eq!(
            "https://raw.githubusercontent.com/thebezelproject/bezelproject-NES/master/retroarch/\
             overlay/GameBezels/NES/Super%20Mario%20Bros.%20%28World%29.png",
            SMB.url()
        );
        let buckeroo = Bezel {
            folder: "NES",
            name: "Ren & Stimpy Show, The - Buckeroo$! (USA)",
        };
        assert!(buckeroo
            .url()
            .ends_with("/Ren%20%26%20Stimpy%20Show%2C%20The%20-%20Buckeroo%24%21%20%28USA%29.png"));
        assert_eq!(
            Path::new("data")
                .join("bezels")
                .join("NES")
                .join("Super Mario Bros. (World).png"),
            SMB.file(Path::new("data"))
        );
    }

    /// The database gives Super Mario Bros. its bezel, a Japanese image the Famicom one, and the
    /// whole list names each bezel once.
    #[test]
    fn the_database_names_the_bezels() {
        let smb = crate::gamedb::roms()
            .iter()
            .find(|rom| rom.no_intro_names.contains(&"Super Mario Bros. (World)"))
            .unwrap();
        assert_eq!(Some(SMB), Bezel::of_rom(smb.data_crc));
        let japanese = crate::gamedb::roms()
            .iter()
            .find(|rom| rom.has_bezel && rom.region == "Japan")
            .unwrap();
        assert_eq!("Famicom", Bezel::of_rom(japanese.data_crc).unwrap().folder);
        let all = Bezel::all();
        assert!(all.len() > 2900, "{}", all.len());
        assert!(all.windows(2).all(|pair| pair[0] < pair[1]));
    }

    #[test]
    fn a_fetch_keeps_a_png_only() {
        let root = folder("fetch");
        let path = fetch(server("nothing").as_ref(), SMB, &root).unwrap();
        assert!(std::fs::read(&path).unwrap().starts_with(PNG_SIGNATURE));
        assert!(!path.with_extension("png.part").exists());
        let missing = fetch(server("Mario").as_ref(), SMB, &root.join("other"));
        assert_eq!(Err(FetchError::Server(404)), missing);
        assert!(!SMB.file(&root.join("other")).exists());
        let _ = std::fs::remove_dir_all(&root);
    }

    fn wait_for(mut done: impl FnMut() -> bool) {
        for _ in 0..500 {
            if done() {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        panic!("too long");
    }

    /// A bezel not on disk downloads once; a failed one is not asked again in the run.
    #[test]
    fn a_request_downloads_once_and_remembers_a_failure() {
        let root = folder("request");
        let fake = server("Castlevania");
        let downloader = Downloader::new(fake.clone(), root.clone());
        assert_eq!(BezelState::Downloading, downloader.request(SMB));
        wait_for(|| matches!(downloader.request(SMB), BezelState::Ready(_)));
        assert_eq!(1, fake.requests.load(Ordering::Acquire));

        let castlevania = Bezel {
            folder: "NES",
            name: "Castlevania (USA)",
        };
        let _ = downloader.request(castlevania);
        wait_for(|| downloader.request(castlevania) == BezelState::Unavailable);
        let _ = downloader.request(castlevania);
        assert_eq!(2, fake.requests.load(Ordering::Acquire));
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Every bezel of the database downloads, the ones on disk skipped.
    #[test]
    fn download_all_fetches_what_is_missing() {
        let root = folder("all");
        let fake = server("/Castlevania%20%28USA%29.png");
        let mut downloader = Downloader::new(fake.clone(), root.clone());
        std::fs::create_dir_all(SMB.file(&root).parent().unwrap()).unwrap();
        std::fs::write(SMB.file(&root), PNG_SIGNATURE).unwrap();
        downloader.download_all();
        wait_for(|| downloader.progress().is_some_and(|progress| progress.over));
        let progress = downloader.progress().unwrap();
        let total = Bezel::all().len();
        assert_eq!(
            (total, total, 1),
            (progress.total, progress.done, progress.failed)
        );
        assert_eq!(total - 1, fake.requests.load(Ordering::Acquire));
        let _ = std::fs::remove_dir_all(&root);
    }
}

/// Every bezel the database names is in a copy of the project's repositories:
/// `ZAXNES_BEZELS=<folder holding NES and Famicom> cargo test -p zax-app --lib -- --ignored
/// every_bezel_of_the_database_is_in_the_project`.
#[cfg(test)]
#[test]
#[ignore = "needs ZAXNES_BEZELS, a copy of the project's NES and Famicom folders"]
fn every_bezel_of_the_database_is_in_the_project() {
    let folder = PathBuf::from(std::env::var_os("ZAXNES_BEZELS").expect("set ZAXNES_BEZELS"));
    let missing: Vec<Bezel> = Bezel::all()
        .into_iter()
        .filter(|bezel| {
            !folder
                .join(bezel.folder)
                .join(format!("{}.png", bezel.name))
                .is_file()
        })
        .collect();
    assert!(missing.is_empty(), "{missing:#?}");
}
