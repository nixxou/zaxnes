//! R.O.B. in the application (lot ROB, `docs/rd/ROB-EVALUATION.md`): which games it stands in
//! front of, the window split (the game on the left, the robot on the right), the drawing of the
//! robot and the player's hand.
//!
//! The robot itself, its sensor and its body, is `zax_nes::rob`. It is an accessory outside the
//! console: a savestate, a rewind or a reset of the console leaves it where it is, as they would
//! leave the real one.

pub mod model;
pub mod raster;
pub mod view;

use zax_nes::rob::Accessory;

use crate::emulation::game_ports::RobSet;

/// The data CRC (`zax_nes::builtin_patches::data_crc`) of Gyromite (World), the ROM also sold
/// as Robot Gyro.
const GYROMITE_CRCS: [u32; 1] = [0x023A_5A32];
/// The data CRC of Stack-Up (World), also sold as Robot Block.
const STACK_UP_CRCS: [u32; 1] = [0xDF67_DAA1];

/// The robot's set for the game of `image` (file `name`), or `None` when the game does not
/// use the robot. Known dumps by their data CRC; another dump by its file name. The game
/// database names the known dumps too (`zax_gamedb::Expansion::RobGyro`, `RobBlock`); this is
/// what is left for a dump it does not hold.
#[must_use]
pub fn set_for(image: &[u8], name: &str) -> Option<RobSet> {
    let crc = zax_nes::builtin_patches::data_crc(image);
    let name = name.to_ascii_lowercase();
    let named = |words: &[&str]| words.iter().any(|word| name.contains(word));
    if GYROMITE_CRCS.contains(&crc) || named(&["gyromite", "robot gyro"]) {
        Some(RobSet::Gyro)
    } else if STACK_UP_CRCS.contains(&crc) || named(&["stack-up", "stack up", "robot block"]) {
        Some(RobSet::Blocks)
    } else {
        None
    }
}

/// The robot's set-up with `set`.
#[must_use]
pub fn accessory_of(set: RobSet) -> Accessory {
    match set {
        RobSet::Gyro => Accessory::gyromite(),
        RobSet::Blocks => Accessory::stack_up(),
    }
}

/// The name of the robot's member among a savestate's extensions
/// (`crate::persistence::save_state_file::extensions_bytes`).
pub const STATE_EXTENSION: &str = "rob";
/// The version of that member's layout.
const STATE_VERSION: u64 = 1;

/// The name a savestate gives the set the robot stands with.
const fn set_name(accessory: &Accessory) -> &'static str {
    match accessory {
        Accessory::None => "none",
        Accessory::Gyros { .. } => "gyro",
        Accessory::Blocks { .. } => "blocks",
    }
}

/// The robot's state for a savestate: the layout's version, its set, and its numbers
/// (`zax_nes::rob::Rob::save`).
#[must_use]
pub fn state_json(rob: &zax_nes::rob::Rob) -> serde_json::Value {
    serde_json::json!({
        "version": STATE_VERSION,
        "set": set_name(rob.robot().accessory()),
        "state": rob.save(),
    })
}

/// Puts the robot as a savestate has it. Refused, the robot left as it stands, for another
/// version, another set or numbers that are not a robot's.
pub fn restore_state(rob: &mut zax_nes::rob::Rob, state: &serde_json::Value) -> bool {
    let same_layout = state.get("version").and_then(serde_json::Value::as_u64) == Some(STATE_VERSION);
    let same_set = state.get("set").and_then(serde_json::Value::as_str)
        == Some(set_name(rob.robot().accessory()));
    let numbers: Option<Vec<f64>> = state
        .get("state")
        .and_then(serde_json::Value::as_array)
        .and_then(|values| values.iter().map(serde_json::Value::as_f64).collect());
    match numbers {
        Some(numbers) if same_layout && same_set => rob.load(&numbers),
        _ => false,
    }
}

/// The share of the window's width the game keeps while the robot is shown: a 4:3 picture as
/// tall as the view, but never more than this share, so that the robot keeps some room.
const GAME_SHARE_MAX: f32 = 0.62;

/// The width of the game's view, out of a view of `width` by `height`, when the robot is shown
/// on its right.
#[must_use]
#[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)] // Screen sizes.
pub fn game_width(width: i32, height: i32) -> i32 {
    let four_three = (height as f32 * 4.0 / 3.0).round() as i32;
    let most = (width as f32 * GAME_SHARE_MAX).round() as i32;
    four_three.min(most).clamp(1, width.max(1))
}
