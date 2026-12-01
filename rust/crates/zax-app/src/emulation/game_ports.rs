//! Lot CONTROLLER, phase P3 ("This game"): what the two ports of the console hold for the game
//! in play, and where each choice comes from. The model is the crate `zax-ports` (phase P7:
//! the libretro core resolves its ports with the same function); the host fills what the
//! sources know (`emulation/host/game_ports.rs`).

pub use zax_ports::*;
