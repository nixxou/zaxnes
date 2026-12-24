//! The actions a player can trigger and the masks they travel in (SPEC-08 REQ-INP-002).

use zax_render::controls::CameraAction;

use crate::flags::flag_set;

flag_set! {
    /// A set of input actions: the eight NES buttons, the six camera movements and the five
    /// hotkeys.
    pub struct InputAction(u32) {
        const A = 0x01;
        const B = 0x02;
        const SELECT = 0x04;
        const START = 0x08;
        const UP = 0x10;
        const DOWN = 0x20;
        const LEFT = 0x40;
        const RIGHT = 0x80;
        const ZOOM_IN = 0x100;
        const ZOOM_OUT = 0x200;
        const ROT_LEFT = 0x400;
        const ROT_RIGHT = 0x800;
        const ROT_UP = 0x1000;
        const ROT_DOWN = 0x2000;
        const MENU = 0x4000;
        const ROLL_BACK = 0x8000;
        const FAST_FORWARD = 0x10000;
        const QUICK_SAVE = 0x20000;
        const QUICK_LOAD = 0x40000;
        /// Soft reset — the RESET button of the console (AMD-044 REQ-INP-125). The next free
        /// code of the extended-action table, with no default keyboard or gamepad binding.
        const SOFT_RESET = 0x80000;
        // Lot MAPPERS-N: the VS. System cabinet (coin slots 1 and 2, service button).
        const COIN_1 = 0x10_0000;
        const COIN_2 = 0x20_0000;
        const SERVICE = 0x40_0000;
        /// Lot MIC: the microphone of the Famicom's second controller hears the player while
        /// this is held.
        const MICROPHONE = 0x80_0000;
        /// The eight bits the NES controller sees.
        const CONTROLLER_BYTE = 0xFF;
        /// The six camera movements.
        const CAMERA_MASK = 0x100 | 0x200 | 0x400 | 0x800 | 0x1000 | 0x2000;
        /// The six hotkeys (AMD-044 REQ-INP-125 adds the soft reset).
        const HOTKEY_MASK = 0x4000
            | 0x8000
            | 0x10000
            | 0x20000
            | 0x40000
            | 0x80000
            | 0x10_0000
            | 0x20_0000
            | 0x40_0000;
    }
}

/// Number of bindable actions: the 19 of SPEC-08 §4.1 plus the soft reset AMD-044 REQ-INP-125
/// adds to the extended-action table.
pub const COUNT: usize = 24;
/// Number of players.
pub const PLAYER_COUNT: usize = 4;
/// The players of a console without an adapter for four.
pub const BASE_PLAYERS: usize = 2;

/// Every bindable action, in the order of the key configuration window.
pub const ALL: [InputAction; COUNT] = [
    InputAction::LEFT,
    InputAction::RIGHT,
    InputAction::UP,
    InputAction::DOWN,
    InputAction::A,
    InputAction::B,
    InputAction::SELECT,
    InputAction::START,
    InputAction::ROT_LEFT,
    InputAction::ROT_RIGHT,
    InputAction::ROT_UP,
    InputAction::ROT_DOWN,
    InputAction::ZOOM_IN,
    InputAction::ZOOM_OUT,
    InputAction::MENU,
    InputAction::ROLL_BACK,
    InputAction::FAST_FORWARD,
    InputAction::QUICK_SAVE,
    InputAction::QUICK_LOAD,
    InputAction::SOFT_RESET,
    InputAction::COIN_1,
    InputAction::COIN_2,
    InputAction::SERVICE,
    InputAction::MICROPHONE,
];

/// A and B together (issue #4): one control pressing both buttons. Not a bit of its own, so
/// not in [`ALL`]; bound to nothing by default.
pub const AB: InputAction = InputAction::from_bits(InputAction::A.bits() | InputAction::B.bits());

/// The persisted name of a single action or of [`AB`], or the empty string for anything else.
#[must_use]
pub fn name_of(action: InputAction) -> &'static str {
    if action == AB {
        return "AB";
    }
    const NAMES: [&str; COUNT] = [
        "Left",
        "Right",
        "Up",
        "Down",
        "A",
        "B",
        "Select",
        "Start",
        "RotLeft",
        "RotRight",
        "RotUp",
        "RotDown",
        "ZoomIn",
        "ZoomOut",
        "Menu",
        "RollBack",
        "FastForward",
        "QuickSave",
        "QuickLoad",
        "SoftReset",
        "Coin1",
        "Coin2",
        "Service",
        "Microphone",
    ];
    ALL.iter()
        .position(|candidate| *candidate == action)
        .map_or("", |index| NAMES[index])
}

/// The action named `name`, ignoring case.
#[must_use]
pub fn parse(name: &str) -> Option<InputAction> {
    if name.trim().is_empty() {
        return None;
    }
    if name.eq_ignore_ascii_case("AB") {
        return Some(AB);
    }
    ALL.iter()
        .copied()
        .find(|action| name_of(*action).eq_ignore_ascii_case(name))
}

/// The byte the NES controller sees.
#[must_use]
pub const fn controller_byte(mask: InputAction) -> u8 {
    (mask.bits() & InputAction::CONTROLLER_BYTE.bits()).to_le_bytes()[0]
}

/// The camera movements of `mask`, for the renderer's controls.
#[must_use]
pub fn to_camera_actions(mask: InputAction) -> CameraAction {
    let mut actions = CameraAction::NONE;
    for (action, camera) in [
        (InputAction::ROT_LEFT, CameraAction::ROTATE_LEFT),
        (InputAction::ROT_RIGHT, CameraAction::ROTATE_RIGHT),
        (InputAction::ROT_UP, CameraAction::ROTATE_UP),
        (InputAction::ROT_DOWN, CameraAction::ROTATE_DOWN),
        (InputAction::ZOOM_IN, CameraAction::ZOOM_IN),
        (InputAction::ZOOM_OUT, CameraAction::ZOOM_OUT),
    ] {
        if mask.contains(action) {
            actions = actions | camera;
        }
    }
    actions
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A+B (issue #4) is kept by its own name and presses both buttons of the controller.
    #[test]
    fn a_plus_b_has_a_name_and_presses_both_buttons() {
        assert_eq!("AB", name_of(AB));
        assert_eq!(Some(AB), parse("ab"));
        assert_eq!(0x03, controller_byte(AB));
        assert!(!ALL.contains(&AB), "not a bit of its own");
    }
}
