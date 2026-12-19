#![deny(unsafe_code)]

//! zax-libretro: Zaxnes as a libretro core, for `RetroArch` and the other libretro frontends.
//!
//! Step 1 (owner request, 2026-11-12): the NES in 2D, its widescreen hacks and their options,
//! the frontend's states, rewind and run-ahead, the battery RAM and the work RAM that
//! RetroAchievements reads. Step 2: the 3D of a game with a profile, with the frontend's OpenGL.
//!
//! [`core`], [`options`], [`ports`], [`profiles`] and [`three_d`] are safe Rust; [`ffi`], the C interface, is the crate's only
//! `unsafe` code.

pub mod archive;
pub mod core;
pub mod expansion;
#[allow(unsafe_code)]
pub mod ffi;
pub mod fns;
pub mod hd_pack;
pub mod keyboard;
pub mod head_on_pull;
pub mod machine;
pub mod media;
pub mod options;
pub mod overscan;
pub mod picture;
pub mod ports;
pub mod profiles;
pub mod scene_settings;
pub mod sights;
pub mod three_d;
