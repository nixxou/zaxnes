#![forbid(unsafe_code)]

//! zax-nes: the NES core (port of `src/Zax.Nes`).

pub mod apu;
pub mod barcode;
pub mod builtin_patches;
pub mod cartridges;
pub mod cartridge_switches;
pub mod composite;
pub mod cpu;
pub mod everdrive;
mod engine_impl;
#[cfg(feature = "board-532")]
mod ersan2_overlay;
pub mod fidplus;
pub mod hack_pack;
pub mod input;
pub mod movie;
mod nametable_mirroring;
mod nes_bus;
pub mod nes_colors;
mod nes_core;
pub mod pack_files;
mod power_on_ram;
pub mod ppu;
mod region_timing;
pub use power_on_ram::{Mmc3Revision, PowerOnPpuRam, PowerOnRam, BLARGG_POWER_UP_PALETTE};
pub mod rob;
pub mod rom;
pub mod state;
pub mod tv;
mod video_info;
#[cfg(feature = "board-vs-system")]
pub mod vs;
pub mod wide;
pub mod wide_decode;

pub use input::{ControllerPortType, ZapperPosition};
pub use nametable_mirroring::NametableMirroring;
pub use nes_bus::NesBus;
pub use nes_core::{NesCore, VideoCallback, ZapperPositionSource};
pub use region_timing::RegionTiming;
pub use video_info::VideoInfo;

// The types both engines share moved to `zax-core-api` in lot FCEUX-23 step 2. They are
// re-exported here at the paths they were at — including inside `rom`, `state`, `apu` and `input`
// — so that nothing outside has to change on account of the move; a consumer that only needs a
// type should nonetheless name `zax_core_api` directly, which is what step 2 did to the
// application, the renderer and the harness.
pub use zax_core_api::{
    FrameBatch, NesRegion, NoRomLoaded, PaletteSnapshot, StateLoaded, TileRecord, VisibleRows,
    STANDARD_ROWS,
};
