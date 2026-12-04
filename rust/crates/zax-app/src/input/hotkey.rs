//! The pad's Hotkey button (lot CONTROLLER, phase P4): which button it is, the "Hotkey +
//! control" shortcuts, the shortcuts an accessory of the game in play moves to Hotkey +
//! control, and how the console menu opens on Guide meanwhile.
//!
//! The rules, all fixed (no setting but the choice of the button):
//!
//! 1. A pad shortcut may be bound to a control alone or to **Hotkey + control**
//!    ([`PhysicalControl::hotkey`]). While the Hotkey button is held, a control a combination
//!    uses only runs that combination: its shortcut bound to the control alone waits.
//! 2. When a Zapper of the game in play takes a control of a pad (a trigger of its actions, an
//!    axis of its aim) that a shortcut of that pad uses, that shortcut is **moved** to Hotkey +
//!    control for that game only, and the Zapper has the control alone. Nothing is written: the
//!    move lasts as long as the Zapper is plugged and set that way.
//! 3. The console menu opens on Guide ([`MenuRule`]): at once on the press when no combination
//!    could follow; on the release of a Guide pressed alone when the pad has combinations (a
//!    press that another control joins is the combination, never the menu); on a **double
//!    press** of Guide alone while a shortcut is moved, so that a Guide held to reach a moved
//!    shortcut never opens the menu by mistake: the first press alone shows a notice, and a
//!    second press within [`DOUBLE_PRESS_SECONDS`] opens the menu (as Escape does to quit).

use zax_platform::input::{standard_gamepad, PhysicalControl};

use super::binding_set::BindingSet;
use super::binding_target::BindingTarget;
use super::input_action::InputAction;

/// The button of the pad that makes the "Hotkey + control" shortcuts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum HotkeyButton {
    /// Guide / Home / PS: the default.
    #[default]
    Guide,
    /// View / Back / Select / Share.
    View,
    /// The left stick's click.
    LeftStick,
    /// No Hotkey button: the combinations never run.
    None,
}

impl HotkeyButton {
    /// Every choice, in the order of the window.
    pub const ALL: [Self; 4] = [Self::Guide, Self::View, Self::LeftStick, Self::None];

    /// The persisted name of the choice.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Guide => "guide",
            Self::View => "view",
            Self::LeftStick => "l3",
            Self::None => "none",
        }
    }

    /// Reads a persisted name.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|button| button.key().eq_ignore_ascii_case(text.trim()))
    }

    /// The control of a pad with a mapping the button is, none for no button.
    #[must_use]
    pub fn control(self) -> Option<PhysicalControl> {
        let code = match self {
            Self::Guide => standard_gamepad::GUIDE,
            Self::View => standard_gamepad::BACK,
            Self::LeftStick => standard_gamepad::LEFT_STICK,
            Self::None => return None,
        };
        Some(PhysicalControl::button(code))
    }
}

/// The buttons of the pad the console interface reads by itself in game (`ui/handheld`), beside
/// the bindings: what the desktop's console mode and a handheld always had.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ConsoleShortcut {
    /// Guide: the console menu.
    Menu,
    /// The top face button: the camera's default view.
    DefaultView,
    /// The left face button, a short press: 2D or 3D.
    TwoDimensional,
    /// The left face button, held: the 2D picture seen head on.
    HeadOn,
    /// L2: held, keeps the camera; a short press puts it back.
    CameraMemory,
}

impl ConsoleShortcut {
    /// Every fixed button of the console.
    pub const ALL: [Self; 5] = [
        Self::Menu,
        Self::DefaultView,
        Self::TwoDimensional,
        Self::HeadOn,
        Self::CameraMemory,
    ];

    /// The stable name of the shortcut.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Menu => "console.menu",
            Self::DefaultView => "console.default_view",
            Self::TwoDimensional => "console.two_dimensional",
            Self::HeadOn => "console.head_on",
            Self::CameraMemory => "console.camera_memory",
        }
    }

    /// The control of a pad with a mapping the shortcut is on. `positional`: the face buttons
    /// stand where a handheld has them (the desktop: X is the top button whatever its label);
    /// otherwise by the labels the system reports (a handheld).
    #[must_use]
    pub fn control(self, positional: bool) -> PhysicalControl {
        let (top, left) = if positional {
            (standard_gamepad::NORTH, standard_gamepad::WEST)
        } else {
            (standard_gamepad::WEST, standard_gamepad::NORTH)
        };
        match self {
            Self::Menu => PhysicalControl::button(standard_gamepad::GUIDE),
            Self::DefaultView => PhysicalControl::button(top),
            Self::TwoDimensional | Self::HeadOn => PhysicalControl::button(left),
            Self::CameraMemory => PhysicalControl::trigger(standard_gamepad::LEFT_TRIGGER),
        }
    }
}

/// Whether `target` is a shortcut, which an accessory may move to Hotkey + control: a command,
/// a hotkey or a movement of the camera. The eight NES buttons are not.
#[must_use]
pub fn is_shortcut(target: &BindingTarget) -> bool {
    match target {
        BindingTarget::Empty => false,
        BindingTarget::Command(_) => true,
        BindingTarget::Action(action) => {
            let shortcuts = InputAction::HOTKEY_MASK.bits() | InputAction::CAMERA_MASK.bits();
            action.bits() & shortcuts != 0
        }
    }
}

/// What the Hotkey button changes on one pad, for one sample.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PadLayer {
    /// Whether the Hotkey button of the pad is held.
    pub hotkey_held: bool,
    /// The controls (alone) the Zappers of the game in play take on this pad.
    taken: Vec<PhysicalControl>,
    /// The controls (alone) a combination of the pad uses: bound with the Hotkey, or moved.
    combos: Vec<PhysicalControl>,
    /// Whether a shortcut of the pad is moved to Hotkey + control.
    moved: bool,
}

impl PadLayer {
    /// The layer of a pad that plays with `set`: `taken` are the controls the Zappers of the
    /// game take on it, `console` the controls of the console's fixed buttons it answers to.
    #[must_use]
    pub fn new(
        set: Option<&BindingSet>,
        console: &[PhysicalControl],
        hotkey_held: bool,
        taken: Vec<PhysicalControl>,
    ) -> Self {
        let mut layer = Self {
            hotkey_held,
            taken,
            combos: Vec::new(),
            moved: false,
        };
        let bindings = set.map_or(&[][..], BindingSet::bindings);
        for (target, control) in bindings {
            let moved = layer.is_moved(target, *control);
            layer.moved |= moved;
            if (control.hotkey || moved) && !layer.combos.contains(&control.plain()) {
                layer.combos.push(control.plain());
            }
        }
        for control in console {
            if layer.taken.contains(control) {
                layer.moved = true;
                if !layer.combos.contains(control) {
                    layer.combos.push(*control);
                }
            }
        }
        layer
    }

    /// Whether the binding of `target` to `control` is moved to Hotkey + control: a shortcut
    /// bound to a control alone that a Zapper of the game takes.
    #[must_use]
    pub fn is_moved(&self, target: &BindingTarget, control: PhysicalControl) -> bool {
        !control.hotkey && is_shortcut(target) && self.taken.contains(&control)
    }

    /// Whether a console button on `control` (alone) is moved to Hotkey + control.
    #[must_use]
    pub fn is_taken(&self, control: PhysicalControl) -> bool {
        self.taken.contains(&control.plain())
    }

    /// Whether a shortcut of the pad is moved to Hotkey + control.
    #[must_use]
    pub const fn has_moves(&self) -> bool {
        self.moved
    }

    /// Whether the pad has a combination: bound with the Hotkey, or moved.
    #[must_use]
    pub fn has_combos(&self) -> bool {
        !self.combos.is_empty()
    }

    /// Whether `control` (alone) is one a combination of the pad uses.
    #[must_use]
    pub fn uses_in_a_combo(&self, control: PhysicalControl) -> bool {
        self.combos.contains(&control.plain())
    }

    /// Whether the binding of `target` to `control` runs, its control (alone) being `pressed`.
    #[must_use]
    pub fn fires(&self, target: &BindingTarget, control: PhysicalControl, pressed: bool) -> bool {
        if !pressed {
            return false;
        }
        if control.hotkey || self.is_moved(target, control) {
            return self.hotkey_held;
        }
        // The Hotkey held: a control a combination uses is that combination's alone.
        !(self.hotkey_held && self.combos.contains(&control))
    }

    /// Whether a console button on `control` (alone) runs, the button being `pressed`.
    #[must_use]
    pub fn console_fires(&self, control: PhysicalControl, pressed: bool) -> bool {
        if !pressed {
            return false;
        }
        if self.is_taken(control) {
            return self.hotkey_held;
        }
        !(self.hotkey_held && self.combos.contains(&control.plain()))
    }
}

/// What the input layer says of the Hotkey on the last sample, both players' pads together.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[allow(clippy::struct_excessive_bools)] // four independent facts of one sample
pub struct HotkeyStatus {
    /// Whether the Hotkey button of a player's pad is held.
    pub held: bool,
    /// Whether another control of that pad is pressed with it.
    pub combined: bool,
    /// Whether a pad in play has a combination: bound with the Hotkey, or moved.
    pub combos: bool,
    /// Whether a shortcut is moved to Hotkey + control in the game in play.
    pub moved: bool,
}

/// How long after the first press of Guide alone a second press still opens the console menu,
/// in real seconds: the time of the notice that says so, as for Escape (owner request,
/// 2026-12-04; 0.4 s missed quick presses).
pub const DOUBLE_PRESS_SECONDS: f32 = 2.0;

/// How the console menu opens on Guide.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MenuRule {
    /// On the press, at once: Guide is not the Hotkey button, or no combination could follow.
    OnPress,
    /// On the release of a Guide pressed alone: the pad has Hotkey combinations, and a press
    /// another control joins is the combination.
    OnRelease,
    /// On a double press of Guide alone: a shortcut is moved to Hotkey + control in the game
    /// in play, a single press only serves as Hotkey.
    DoublePress,
}

impl MenuRule {
    /// The rule in force: `guide_is_hotkey` (the Hotkey button is Guide), and what the input
    /// layer says of the pads in play.
    #[must_use]
    pub const fn of(guide_is_hotkey: bool, status: HotkeyStatus) -> Self {
        if !guide_is_hotkey {
            Self::OnPress
        } else if status.moved {
            Self::DoublePress
        } else if status.combos {
            Self::OnRelease
        } else {
            Self::OnPress
        }
    }
}

/// Follows Guide in game and says when the console menu opens ([`MenuRule`]).
// Its flags are independent facts of one press of Guide.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, Copy, Default)]
pub struct GuideMenu {
    down: bool,
    /// Whether the press in progress began outside the game (a menu that closed on it): its
    /// release opens nothing.
    stale: bool,
    /// Whether another control was pressed during the press in progress.
    combined: bool,
    /// Real seconds since a press of Guide alone was released, while a second one may follow.
    released: Option<f32>,
    /// Whether a first press alone has just armed the double press: the notice is due.
    armed: bool,
}

impl GuideMenu {
    /// Nothing pressed.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            down: false,
            stale: false,
            combined: false,
            released: None,
            armed: false,
        }
    }

    /// Whether a first press of Guide alone armed the double press since the last call: the
    /// interface says that a second press opens the menu.
    pub const fn take_armed(&mut self) -> bool {
        let armed = self.armed;
        self.armed = false;
        armed
    }

    /// One frame outside the game (a menu is shown): nothing opens, and a Guide still held
    /// when the game is back does not count.
    pub const fn idle(&mut self, guide: bool) {
        self.down = guide;
        self.stale = guide;
        self.combined = false;
        self.released = None;
    }

    /// One frame in game: `guide` is held, `combined` says another control of the pad is
    /// pressed. Returns whether the console menu opens now.
    pub fn update(&mut self, guide: bool, combined: bool, seconds: f32, rule: MenuRule) -> bool {
        let was_down = std::mem::replace(&mut self.down, guide);
        if guide && !was_down {
            // The press.
            self.stale = false;
            self.combined = combined;
            let second = self
                .released
                .take()
                .is_some_and(|since| since <= DOUBLE_PRESS_SECONDS);
            return match rule {
                MenuRule::OnPress => self.opened(),
                MenuRule::DoublePress if second && !combined => self.opened(),
                MenuRule::DoublePress | MenuRule::OnRelease => false,
            };
        }
        if guide {
            self.combined |= combined;
            return false;
        }
        if was_down {
            // The release.
            let alone = !self.stale && !self.combined;
            self.stale = false;
            self.combined = false;
            return match rule {
                MenuRule::OnRelease if alone => true,
                MenuRule::DoublePress if alone => {
                    self.released = Some(0.0);
                    self.armed = true;
                    false
                }
                _ => false,
            };
        }
        if let Some(since) = &mut self.released {
            *since += seconds;
            // Another control pressed between the two presses breaks the double press.
            if combined || *since > DOUBLE_PRESS_SECONDS {
                self.released = None;
            }
        }
        false
    }

    /// The menu opens on the press in progress: its release opens nothing more.
    const fn opened(&mut self) -> bool {
        self.stale = true;
        self.released = None;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: f32 = 1.0 / 60.0;

    fn run(menu: &mut GuideMenu, rule: MenuRule, frames: &[(bool, bool)]) -> Vec<usize> {
        frames
            .iter()
            .enumerate()
            .filter(|(_, (guide, combined))| menu.update(*guide, *combined, FRAME, rule))
            .map(|(index, _)| index)
            .collect()
    }

    #[test]
    fn on_press_opens_at_once_and_once() {
        let mut menu = GuideMenu::new();
        let frames = [(false, false), (true, false), (true, false), (false, false)];
        assert_eq!(vec![1], run(&mut menu, MenuRule::OnPress, &frames));
    }

    #[test]
    fn on_release_opens_for_a_press_alone_only() {
        let mut menu = GuideMenu::new();
        let alone = [(true, false), (true, false), (false, false)];
        assert_eq!(vec![2], run(&mut menu, MenuRule::OnRelease, &alone));
        let combo = [(true, false), (true, true), (true, false), (false, false)];
        assert_eq!(
            Vec::<usize>::new(),
            run(&mut menu, MenuRule::OnRelease, &combo)
        );
    }

    #[test]
    fn a_guide_held_when_the_game_is_back_opens_nothing() {
        let mut menu = GuideMenu::new();
        menu.idle(true);
        let frames = [(true, false), (false, false), (false, false)];
        assert_eq!(
            Vec::<usize>::new(),
            run(&mut menu, MenuRule::OnRelease, &frames)
        );
        assert_eq!(
            Vec::<usize>::new(),
            run(&mut menu, MenuRule::DoublePress, &frames)
        );
    }

    #[test]
    fn a_double_press_arms_a_notice_then_opens_within_the_window() {
        let rule = MenuRule::DoublePress;
        let mut menu = GuideMenu::new();
        let tap = |menu: &mut GuideMenu| {
            menu.update(true, false, FRAME, rule) | menu.update(false, false, FRAME, rule)
        };
        let wait = |menu: &mut GuideMenu, seconds: f32| {
            let mut opened = false;
            let mut left = seconds;
            while left > 0.0 {
                opened |= menu.update(false, false, FRAME, rule);
                left -= FRAME;
            }
            opened
        };
        // A first press alone opens nothing and asks for the notice, once.
        assert!(!tap(&mut menu));
        assert!(menu.take_armed());
        assert!(!menu.take_armed());
        // A second press a second later opens the menu, without a notice.
        assert!(!wait(&mut menu, 1.0));
        assert!(tap(&mut menu));
        assert!(!menu.take_armed());
        // Past the window, the second press is a first one again.
        assert!(!tap(&mut menu));
        assert!(menu.take_armed());
        assert!(!wait(&mut menu, DOUBLE_PRESS_SECONDS + 0.5));
        assert!(!tap(&mut menu));
        assert!(menu.take_armed());
        // Another control pressed between the two presses breaks the double press.
        assert!(!menu.update(false, true, FRAME, rule));
        assert!(!tap(&mut menu));
    }

    #[test]
    fn the_rule_follows_the_hotkey_button_and_the_pads() {
        let status = |combos, moved| HotkeyStatus {
            held: false,
            combined: false,
            combos,
            moved,
        };
        assert_eq!(MenuRule::OnPress, MenuRule::of(false, status(true, true)));
        assert_eq!(MenuRule::OnPress, MenuRule::of(true, status(false, false)));
        assert_eq!(MenuRule::OnRelease, MenuRule::of(true, status(true, false)));
        assert_eq!(
            MenuRule::DoublePress,
            MenuRule::of(true, status(true, true))
        );
    }
}
