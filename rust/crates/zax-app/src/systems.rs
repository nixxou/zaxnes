//! Lot SYSTEMS (owner request, 2026-12-10, `docs/progress/SYSTEMS.md`): the machines that need a
//! BIOS, tapes or floppies, and their folders in the user data root, `systems/<id>/bios`,
//! `systems/<id>/tapes`, `systems/<id>/floppies`. The folders are created, empty, at start-up.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// The name of the folder of the machines, in the user data root.
pub const SYSTEMS_FOLDER: &str = "systems";

/// A kind of file a machine keeps in a folder of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Media {
    /// Its BIOS, or the cartridge that hosts its tapes.
    Bios,
    /// Its tapes.
    Tapes,
    /// Its 3.5" floppy images.
    Floppies,
}

impl Media {
    /// The folder's name.
    #[must_use]
    pub const fn folder(self) -> &'static str {
        match self {
            Self::Bios => "bios",
            Self::Tapes => "tapes",
            Self::Floppies => "floppies",
        }
    }
}

/// A BIOS a machine runs, as the player supplies it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KnownBios {
    /// What it is, for the player.
    pub label: &'static str,
    /// The file name looked for.
    pub file: &'static str,
    /// The file's size in bytes, header included.
    pub size: u64,
    /// The CRC-32 of its data (`zax_nes::builtin_patches::data_crc`: an iNES header left out),
    /// when measured on a real dump; `None` when no reference dump was at hand.
    pub data_crc: Option<u32>,
    /// The MD5 of the same data, lowercase hex, with the same proviso.
    pub data_md5: Option<&'static str>,
}

/// A machine and the folders it has.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Machine {
    /// The folder's name, `systems/<id>`.
    pub id: &'static str,
    /// Its name, for the player.
    pub name: &'static str,
    /// The kinds of files it keeps.
    pub media: &'static [Media],
    /// The BIOS it runs; any one of them will do. Empty for the machines whose host is a
    /// cartridge of their own (Family BASIC, the PEC-586).
    pub bios: &'static [KnownBios],
    /// Whether it boots with nothing but its BIOS (a computer), rather than from a medium or a
    /// cartridge opened as a game.
    pub boots_alone: bool,
}

impl Machine {
    /// The known BIOS whose data CRC is `data_crc`.
    #[must_use]
    pub fn bios_of_crc(&self, data_crc: u32) -> Option<&'static KnownBios> {
        self.bios
            .iter()
            .find(|bios| bios.data_crc == Some(data_crc))
    }
}

/// A Yuxing BIOS (1 MiB of PRG behind its 16-byte header), measured on the owner's dumps.
const fn yuxing(label: &'static str, file: &'static str, crc: u32, md5: &'static str) -> KnownBios {
    KnownBios {
        label,
        file,
        size: 1_048_592,
        data_crc: Some(crc),
        data_md5: Some(md5),
    }
}

/// The Famicom Disk System.
pub const FDS: &str = "fds";
/// The Study Box.
pub const STUDY_BOX: &str = "study-box";
/// The Famicom Network System (its adapter's kanji ROM).
pub const FNS: &str = "fns";
/// The Family BASIC keyboard and the Data Recorder.
pub const FAMILY_BASIC: &str = "family-basic";
/// The Dongda PEC-586.
pub const PEC586: &str = "pec586";
/// The Bit-79 (NES20DB lot 10b): its BIOS boots BASIC; its tapes.
pub const BIT79: &str = "bit79";
/// Subor's SB-2000.
pub const SB2000: &str = "sb2000";
/// The Yuxing computers.
pub const YUXING: &str = "yuxing";
/// Subor's SB-97: the learning card of mapper 518 with the computer's floppy drive.
pub const SB97: &str = "sb97";
/// The BBK computers (步步高, mapper 171 with CHR-RAM).
pub const BBK: &str = "bbk";
/// Bung's Doctor PC Jr. (NES20DB lot 10c): its BIOS boots MC-DOS from its floppies.
pub const DRPCJR: &str = "drpcjr";

/// The machines, whose folders are created at start-up. Digests only from real dumps
/// (`docs/progress/SYSTEMS.md`).
pub const MACHINES: &[Machine] = &[
    Machine {
        id: FDS,
        name: "Famicom Disk System",
        media: &[Media::Bios],
        bios: &[KnownBios {
            label: "Disk System BIOS",
            file: "disksys.rom",
            size: 8192,
            data_crc: None,
            data_md5: None,
        }],
        boots_alone: false,
    },
    Machine {
        id: FNS,
        name: "Famicom Network System",
        media: &[Media::Bios],
        bios: &[KnownBios {
            label: "Network adapter kanji ROM (LH5323M1)",
            file: "LH5323M1.bin",
            size: 262_144,
            data_crc: None,
            data_md5: None,
        }],
        boots_alone: false,
    },
    Machine {
        id: STUDY_BOX,
        name: "Study Box",
        media: &[Media::Bios],
        bios: &[KnownBios {
            label: "Study Box BIOS",
            file: "StudyBox.bin",
            size: 262_144,
            data_crc: None,
            data_md5: None,
        }],
        boots_alone: false,
    },
    Machine {
        id: FAMILY_BASIC,
        name: "Family BASIC + Data Recorder",
        media: &[Media::Bios, Media::Tapes],
        bios: &[],
        boots_alone: false,
    },
    Machine {
        id: PEC586,
        name: "Dongda PEC-586",
        media: &[Media::Bios, Media::Tapes],
        bios: &[],
        boots_alone: false,
    },
    Machine {
        id: BIT79,
        name: "Bit Corp Bit-79",
        media: &[Media::Bios, Media::Tapes],
        bios: &[KnownBios {
            label: "Bit-79 BIOS (BASIC and font)",
            file: "BIT79.BIN",
            size: 20_480,
            data_crc: Some(0x3756_8BAF),
            data_md5: Some("7b64cbc96d768af3d36bbe6a0f0d7256"),
        }],
        boots_alone: true,
    },
    Machine {
        id: SB2000,
        name: "Subor SB-2000",
        media: &[Media::Bios, Media::Floppies],
        bios: &[KnownBios {
            label: "SB-2000 rev1",
            file: "SB-2000 (rev1).nes",
            size: 524_304,
            data_crc: Some(0x8D16_78BC),
            data_md5: Some("7a267b0b91860ca1b3f1cbbb7a9cdc3e"),
        }],
        boots_alone: true,
    },
    Machine {
        id: SB97,
        name: "Subor SB-97",
        media: &[Media::Bios, Media::Floppies],
        bios: &[KnownBios {
            label: "Learning card V5.0 (SB-96, SB-97)",
            file: "SB-97 V5.0.nes",
            size: 1_048_592,
            data_crc: Some(0x40A4_C574),
            data_md5: Some("eadeb80892f04329374e26eb92df8821"),
        }],
        boots_alone: true,
    },
    Machine {
        id: BBK,
        name: "BBK floppy computer",
        media: &[Media::Bios, Media::Floppies],
        bios: &[KnownBios {
            label: "BBK floppy model 1 BIOS",
            file: "bbk_bios10.nes",
            size: 131_088,
            data_crc: Some(0xB3D1_1A3C),
            data_md5: Some("cdeea00cd7b19efc53068a11f35e6e41"),
        }],
        boots_alone: true,
    },
    Machine {
        id: DRPCJR,
        name: "Bung Doctor PC Jr.",
        media: &[Media::Bios, Media::Floppies],
        bios: &[
            KnownBios {
                label: "Disk System V1.5a (Game Genie module)",
                file: "DRPCJR.BIN",
                size: 32_768,
                data_crc: Some(0x98F2_033B),
                data_md5: Some("d64b52dc968efc7575fbd792ab791c20"),
            },
            KnownBios {
                label: "Disk System V1.0a",
                file: "DrPCJrBIOS.BIN",
                size: 32_768,
                data_crc: Some(0xC8FB_EF89),
                data_md5: Some("e20de172fcbdf8be0fc0d64e8b8fdb13"),
            },
        ],
        boots_alone: true,
    },
    Machine {
        id: YUXING,
        name: "Yuxing computers",
        media: &[Media::Bios, Media::Floppies],
        bios: &[
            yuxing(
                "YX-98",
                "YX-98.nes",
                0x6085_FEE8,
                "523b3ad9a5c72f66a459a3b7af376483",
            ),
            yuxing(
                "YX-D",
                "YX-D.nes",
                0x2B1B_969E,
                "fe68a0224617875cbc22c92f7cff0188",
            ),
            yuxing(
                "D V8.3",
                "D V8.3.nes",
                0xA70F_D0F3,
                "6212086f1c850a7ac211262abbf0558d",
            ),
            yuxing(
                "YX-F v1",
                "YX-F_v1.nes",
                0x5C6C_E13E,
                "bbbbdb7038cab7855ac176dd660849f2",
            ),
            yuxing(
                "YX-F v1 (VCD)",
                "YX-F_v1_Fix.nes",
                0x6F17_123D,
                "43fcd09d93abd347e8a468d4b23aa89a",
            ),
            yuxing(
                "YX-F v2",
                "YX-F_v2.nes",
                0x2A1E_4D89,
                "450419d29676c224a1f22bf4b6d3a480",
            ),
            yuxing(
                "YX-F v2 (VCD)",
                "YX-F_v2_Fix.nes",
                0x1965_BE8A,
                "e03f7b1a3d0001677efc73a00c919e3a",
            ),
        ],
        boots_alone: true,
    },
];

/// The machine of the folder `id`.
#[must_use]
pub fn machine(id: &str) -> Option<&'static Machine> {
    MACHINES.iter().find(|machine| machine.id == id)
}

/// The machine whose known BIOS has the data CRC `data_crc`, and that BIOS: a `.nes` opened as a
/// game is a machine's BIOS when this answers.
#[must_use]
pub fn machine_of_bios(data_crc: u32) -> Option<(&'static Machine, &'static KnownBios)> {
    MACHINES
        .iter()
        .find_map(|machine| machine.bios_of_crc(data_crc).map(|bios| (machine, bios)))
}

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
