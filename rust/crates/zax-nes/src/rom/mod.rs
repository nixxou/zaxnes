//! The iNES / NES 2.0 loader (port of `src/Zax.Nes/Rom`).

pub mod cartdb;
mod ines_header;
mod stale;
mod region_exceptions;
mod rom_image;
mod unif;

/// Lot FDS: a `.fds`/`.qd` disk image and `disksys.rom` as the image the core runs.
#[cfg(feature = "board-fds")]
pub use crate::cartridges::mappers::fds::package as package_fds;
/// Lot MAPPERS-P: a `.studybox` tape and its BIOS as the image the core runs.
#[cfg(feature = "board-186")]
pub use crate::cartridges::mappers::study_box::package as package_study_box;
#[cfg(feature = "board-bit79")]
pub use crate::cartridges::mappers::bit79::package as package_bit79;
#[cfg(feature = "board-drpcjr")]
pub use crate::cartridges::mappers::drpcjr::package as package_drpcjr;
/// NES20DB step 6: a Famicom Network System cartridge and the adapter's kanji ROM.
#[cfg(feature = "board-fns")]
pub use crate::cartridges::mappers::fns_2me::{
    package as package_fns, wants_kanji_rom, KANJI_ROM_SIZE,
};
pub use ines_header::InesHeader;
pub use stale::Nes20Policy;
pub use region_exceptions::region_exception;
pub use rom_image::{RomImage, RomLoadError};
// The outcome of a load is on the `Engine` trait, so it lives in `zax-core-api` since lot
// FCEUX-23 step 2; re-exported here at the path it was at.
pub use zax_core_api::{RomLoadFailure, RomLoadResult};
