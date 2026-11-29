//! Lot LIBRETRO-MORE (owner request, 2026-11-29): the Mesen HD pack of the game, in 2D, as the
//! application's lot HD-PACK draws it (`zax-app/src/hd_pack.rs`).
//!
//! A pack is a folder holding a `hires.txt`, in `<system>/Zaxnes/hdpacks`. The folder named like
//! the ROM is taken: its exact name first (letters and digits, case ignored), then the name
//! without its tags, then a single folder one of them starts with; the No-Intro names the game
//! database gives for the ROM's data CRC count as its names too. The pack is read on a thread of
//! its own (a pack can weigh hundreds of megabytes) and drawn by [`zax_hdpacks::compose`] each
//! frame it is in force.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::sync::Arc;

use zax_core_api::TileRecord;
use zax_hdpacks::compose::{ChrIndex, Composer};
use zax_hdpacks::{FolderFiles, FrameInput, HdPack};

/// The folder of the system folder the packs are looked for in.
pub const FOLDER: &str = "Zaxnes/hdpacks";

/// The largest scale the frontend was told the picture can grow by (its largest geometry).
pub const MAX_SCALE: u32 = 4;

/// A pack ready to draw, with the CHR ROM index its tile numbers need.
#[derive(Debug)]
pub struct Loaded {
    pub pack: HdPack,
    pub chr: ChrIndex,
    /// Where it was read from, for the log.
    pub source: String,
}

type Loading = Receiver<Result<Loaded, String>>;

/// The pack of the game, read in the background, and what drawing it keeps between frames.
#[derive(Default)]
pub struct HdPacks {
    /// Whether a pack was looked for since the game loaded.
    looked: bool,
    loading: Option<Loading>,
    loaded: Option<Arc<Loaded>>,
    composer: Composer,
    records: Vec<TileRecord>,
    /// The last HD picture, RGBA.
    pub rgba: Vec<u8>,
    /// Why the pack was turned off while drawing, for the log.
    failed: Option<String>,
}

impl std::fmt::Debug for HdPacks {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("HdPacks")
            .field("looked", &self.looked)
            .field("loaded", &self.loaded.as_ref().map(|loaded| &loaded.source))
            .finish_non_exhaustive()
    }
}

impl HdPacks {
    /// Looks once for the pack of the ROM `rom_name` (whose data CRC is `crc` and CHR ROM `chr`)
    /// in `system`'s pack folder, and starts reading the one found; what happened, for the log.
    pub fn start(
        &mut self,
        system: &Path,
        rom_name: &str,
        crc: u32,
        chr: Vec<u8>,
    ) -> Option<String> {
        if self.looked {
            return None;
        }
        self.looked = true;
        let folder = find(&system.join(FOLDER), rom_name, crc)?;
        let (send, receive) = mpsc::channel();
        let source = folder.display().to_string();
        let spawned = std::thread::Builder::new()
            .name("zaxnes-hd-pack".to_owned())
            .spawn(move || {
                let loaded = zax_hdpacks::pack::load(&FolderFiles(folder))
                    .map_err(|error| format!("{source}: {error}"))
                    .and_then(|pack| {
                        if pack.scale > MAX_SCALE {
                            return Err(format!(
                                "{source}: scale {} (the core draws up to {MAX_SCALE})",
                                pack.scale
                            ));
                        }
                        pack.decode_tile_pictures();
                        let chr = if pack.uses_indices {
                            ChrIndex::new(&chr)
                        } else {
                            ChrIndex::default()
                        };
                        Ok(Loaded { pack, chr, source })
                    });
                let _ = send.send(loaded);
            });
        match spawned {
            Ok(_) => {
                self.loading = Some(receive);
                None
            }
            Err(error) => Some(format!("HD pack: {error}")),
        }
    }

    /// Takes the pack read in the background once it is; what happened, for the log.
    pub fn poll(&mut self) -> Option<Result<String, String>> {
        if let Some(failure) = self.failed.take() {
            return Some(Err(failure));
        }
        let loading = self.loading.as_ref()?;
        let outcome = match loading.try_recv() {
            Ok(Ok(loaded)) => {
                let text = format!("HD pack {} (scale {})", loaded.source, loaded.pack.scale);
                self.loaded = Some(Arc::new(loaded));
                Ok(text)
            }
            Ok(Err(error)) => Err(format!("HD pack: {error}")),
            Err(TryRecvError::Empty) => return None,
            Err(TryRecvError::Disconnected) => Err("HD pack: its reading stopped".to_owned()),
        };
        self.loading = None;
        Some(outcome)
    }

    /// The scale of the pack in force, none before it is read.
    #[must_use]
    pub fn scale(&self) -> Option<u32> {
        self.loaded.as_ref().map(|loaded| loaded.pack.scale.max(1))
    }

    /// Draws the HD picture of the frame `nes` just ran, whose indexed picture is `picture`
    /// (`width` x `height`, the widescreen margins included), into [`HdPacks::rgba`]; `rgb` the
    /// colours of the 64 NES colour indices. Returns the scale, none without a pack.
    pub fn compose(
        &mut self,
        nes: &zax_nes::NesCore,
        picture: &[u8],
        (width, height): (usize, usize),
        rgb: &[[u8; 3]; 64],
    ) -> Option<u32> {
        let loaded = Arc::clone(self.loaded.as_ref()?);
        let batch = nes.frame_batch();
        self.records.clear();
        self.records.extend_from_slice(batch.records);
        let memory = |address: u16| nes.read_memory(address);
        #[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)] // A few dozen.
        let input = FrameInput {
            picture,
            width,
            height,
            margin: (width.saturating_sub(256) / 2) as i32,
            margin_y: (height.saturating_sub(240) / 2) as i32,
            records: &self.records,
            palette: batch.palette,
            frame: u64::try_from(nes.frame_count()).unwrap_or(0),
            rgb,
            memory: &memory,
            scroll: nes.playfield_origin(),
        };
        // A defect of the pack's drawing turns the pack off rather than the frontend: a panic
        // must not cross the C boundary.
        let drawn = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            self.composer
                .compose(&loaded.pack, &loaded.chr, &input, &mut self.rgba);
        }));
        if drawn.is_err() {
            self.failed = Some(format!(
                "HD pack {}: its drawing failed on a {width} x {height} picture (margins {}, {}),                  turned off",
                loaded.source, input.margin, input.margin_y
            ));
            self.loaded = None;
            self.composer = Composer::default();
            return None;
        }
        Some(loaded.pack.scale.max(1))
    }
}

/// What names are compared by: letters and digits, lowercase.
fn plain(name: &str) -> String {
    zax_gamedb::normalise(name)
}

/// The pack folder in `folder` for the ROM `rom_name` of data CRC `crc`: see the module.
fn find(folder: &Path, rom_name: &str, crc: u32) -> Option<PathBuf> {
    let packs: Vec<(PathBuf, String)> = std::fs::read_dir(folder)
        .ok()?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.join("hires.txt").is_file())
        .filter_map(|path| {
            let name = path.file_name()?.to_string_lossy().into_owned();
            Some((path, name))
        })
        .collect();
    let stem = Path::new(rom_name)
        .file_stem()
        .map_or_else(String::new, |stem| stem.to_string_lossy().into_owned());
    let mut names = vec![stem];
    if let Some(rom) = zax_gamedb::rom(crc) {
        names.extend(rom.no_intro_names.iter().map(|name| (*name).to_owned()));
    }
    // The exact name, then the name without its tags, then a single folder one starts with.
    for key in [plain as fn(&str) -> String, crate::profiles::normalise] {
        let wanted: Vec<String> = names.iter().map(|name| key(name)).collect();
        if let Some((path, _)) = packs.iter().find(|(_, name)| {
            let name = key(name);
            !name.is_empty() && wanted.contains(&name)
        }) {
            return Some(path.clone());
        }
    }
    let wanted: Vec<String> = names
        .iter()
        .map(|name| crate::profiles::normalise(name))
        .filter(|name| !name.is_empty())
        .collect();
    let mut starting = packs.iter().filter(|(_, name)| {
        let name = crate::profiles::normalise(name);
        !name.is_empty()
            && wanted
                .iter()
                .any(|rom| rom.starts_with(&name) || name.starts_with(rom.as_str()))
    });
    match (starting.next(), starting.next()) {
        (Some((path, _)), None) => Some(path.clone()),
        _ => None,
    }
}

/// The CHR ROM of an iNES image (empty for a CHR-RAM game or another format), as the
/// application reads it.
#[must_use]
pub fn chr_rom(image: &[u8]) -> &[u8] {
    if image.len() < 16 || &image[..4] != b"NES\x1a" {
        return &[];
    }
    let nes2 = image[7] & 0x0C == 0x08;
    let prg_units = usize::from(image[4])
        | if nes2 {
            usize::from(image[9] & 0x0F) << 8
        } else {
            0
        };
    let chr_units = usize::from(image[5])
        | if nes2 {
            usize::from(image[9] >> 4) << 8
        } else {
            0
        };
    let trainer = if image[6] & 0x04 != 0 { 512 } else { 0 };
    let start = 16 + trainer + prg_units * 16 * 1024;
    let end = start + chr_units * 8 * 1024;
    image.get(start..end).unwrap_or(&[])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The folder named like the ROM is found, its tags or not; none without a match.
    #[test]
    fn the_pack_named_like_the_rom_is_found() {
        let folder =
            std::env::temp_dir().join(format!("zax-libretro-hdpacks-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        for name in ["Super Mario Bros. 3", "Contra (USA)", "No pack here"] {
            let pack = folder.join(name);
            std::fs::create_dir_all(&pack).unwrap_or_default();
            if name != "No pack here" {
                std::fs::write(pack.join("hires.txt"), "<ver>100\n").unwrap_or_default();
            }
        }
        let found = |rom: &str| {
            find(&folder, rom, 0).and_then(|path| {
                path.file_name()
                    .map(|name| name.to_string_lossy().into_owned())
            })
        };
        assert_eq!(Some("Contra (USA)".to_owned()), found("Contra (USA).nes"));
        assert_eq!(
            Some("Super Mario Bros. 3".to_owned()),
            found("Super Mario Bros. 3 (USA) (Rev 1).nes")
        );
        assert_eq!(None, found("No pack here.nes"));
        assert_eq!(None, found("Metroid (USA).nes"));
        let _ = std::fs::remove_dir_all(&folder);
    }
}
