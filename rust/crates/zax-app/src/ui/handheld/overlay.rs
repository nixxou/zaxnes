//! The in-game menu as data: the rows, the selection, the slot chosen for the states and the
//! camera preset. A press of a button answers with the [`OverlayCommand`] it means.

use super::pad::PadButton;
use super::states::StatesMode;
use crate::emulation::speed_setting::BOOSTS;
use crate::persistence::save_slots::EXPOSED_SLOT_COUNT;

/// A row of the menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverlayItem {
    /// Back to the game.
    Resume,
    /// Save the state in the chosen slot.
    SaveState,
    /// Load the state of the chosen slot.
    LoadState,
    /// The game speed, x1 to x10 (owner request): left and right change it at once.
    Speed,
    /// The camera preset.
    Camera,
    /// Lot ROB: whose view the camera's controls move, the game's or the robot's.
    RobotCamera,
    /// Lot MIC: a breath into the Famicom's microphone, for the games that read it.
    Microphone,
    /// The options.
    Options,
    /// The widescreen of the game (owner request): A turns it on with everything or off, A held
    /// shows its settings.
    Widescreen,
    /// The hacks of the game, its aids (Rust-only, owner request).
    Hacks,
    /// The cheats of the game (lot CHEATS).
    Cheats,
    /// The game's achievements (Rust-only, owner request): shown while RetroAchievements is on.
    Achievements,
    /// Stop the game and show the ROM list.
    QuitToList,
    /// Web build: the page's ROM dialogue (owner request).
    WebOpenRom,
    /// Web build: the page's dialogue that imports 3D profiles and 3dSen data.
    WebImportProfile,
    /// Web build: the page's view of what the browser keeps.
    WebManageCache,
    /// Leave the application (not in the web build: a page has no launcher to go back to).
    ExitToLauncher,
}

/// The rows, in order.
pub const ITEMS: [OverlayItem; 17] = [
    OverlayItem::Resume,
    OverlayItem::SaveState,
    OverlayItem::LoadState,
    OverlayItem::Speed,
    OverlayItem::Camera,
    OverlayItem::RobotCamera,
    OverlayItem::Microphone,
    OverlayItem::Options,
    OverlayItem::Widescreen,
    OverlayItem::Hacks,
    OverlayItem::Cheats,
    OverlayItem::Achievements,
    OverlayItem::QuitToList,
    OverlayItem::WebOpenRom,
    OverlayItem::WebImportProfile,
    OverlayItem::WebManageCache,
    OverlayItem::ExitToLauncher,
];

/// The views of the camera the menu offers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CameraPreset {
    /// The camera orbits the scene (third person).
    Orbit,
    /// The camera looks from the player (first person).
    FirstPerson,
    /// The view comes back to its starting place.
    ResetView,
}

impl CameraPreset {
    /// The presets, in the order the row cycles through them.
    pub const ALL: [Self; 3] = [Self::Orbit, Self::FirstPerson, Self::ResetView];

    /// The preset `step` places further, wrapping round.
    #[must_use]
    pub fn stepped(self, step: i32) -> Self {
        let count = i32::try_from(Self::ALL.len()).unwrap_or(1);
        let here = Self::ALL
            .iter()
            .position(|preset| *preset == self)
            .and_then(|index| i32::try_from(index).ok())
            .unwrap_or(0);
        let next = usize::try_from((here + step).rem_euclid(count)).unwrap_or(0);
        Self::ALL[next]
    }
}

/// What the menu asks the application to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverlayCommand {
    /// Close the menu and go on.
    Resume,
    /// Open the save state screen, to save or to load, on this numbered slot.
    ChooseState(StatesMode, i32),
    /// Run the game this many tenths of its speed (10 to 100).
    SetSpeed(i32),
    /// Apply this camera preset.
    SetCamera(CameraPreset),
    /// Lot ROB: the camera's controls go from the game to the robot, or back.
    RobotCamera,
    /// Lot MIC: back to the game, the microphone hearing a breath.
    Microphone,
    /// Show the options.
    Options,
    /// A went down on the widescreen: released, it turns it on or off; held, it shows its
    /// settings.
    Widescreen,
    /// Show the hacks of the game.
    Hacks,
    /// Show the game's cheats (lot CHEATS).
    Cheats,
    /// Show the game's achievements.
    Achievements,
    /// Stop the game, back to the ROM list.
    QuitToList,
    /// Web build: show this dialogue of the page, the menu staying open behind it.
    WebDialog(crate::web_bridge::WebDialog),
    /// Leave the application.
    ExitToLauncher,
}

/// The menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)] // One switch per row shown only for some games.
pub struct OverlayModel {
    selected: usize,
    slot: i32,
    camera: CameraPreset,
    /// The game speed in tenths, one of [`BOOSTS`].
    speed: i32,
    /// Whether the achievements' row shows (RetroAchievements on).
    achievements: bool,
    /// Lot ROB: whether the row of the robot's view shows (a robot stands by the game).
    robot: bool,
    /// Lot MIC: whether the microphone's row shows (the game reads it).
    microphone: bool,
    /// Whether the menu is the web build's: its page's rows, no exit to a launcher.
    web: bool,
}

impl Default for OverlayModel {
    fn default() -> Self {
        Self::new()
    }
}

impl OverlayModel {
    /// The menu on "Resume", slot 1, the orbiting camera.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            selected: 0,
            slot: 1,
            camera: CameraPreset::Orbit,
            speed: 10,
            achievements: false,
            robot: false,
            microphone: false,
            web: crate::web_bridge::active(),
        }
    }

    /// Makes the menu the web build's or not (tests; the build decides otherwise).
    pub const fn set_web(&mut self, web: bool) {
        self.web = web;
    }

    /// Shows the achievements' row or not (RetroAchievements on or off).
    pub const fn set_achievements(&mut self, shown: bool) {
        self.achievements = shown;
    }

    /// Lot ROB: shows the row of the robot's view or not (a robot stands by the game or not).
    pub const fn set_robot(&mut self, shown: bool) {
        self.robot = shown;
    }

    /// Lot MIC: shows the microphone's row or not (the game reads it or not).
    pub const fn set_microphone(&mut self, shown: bool) {
        self.microphone = shown;
    }

    /// The rows shown, in order.
    #[must_use]
    pub fn items(&self) -> Vec<OverlayItem> {
        ITEMS
            .into_iter()
            .filter(|item| self.achievements || *item != OverlayItem::Achievements)
            .filter(|item| self.robot || *item != OverlayItem::RobotCamera)
            .filter(|item| self.microphone || *item != OverlayItem::Microphone)
            .filter(|item| match item {
                OverlayItem::WebOpenRom
                | OverlayItem::WebImportProfile
                | OverlayItem::WebManageCache => self.web,
                OverlayItem::ExitToLauncher => !self.web,
                _ => true,
            })
            .collect()
    }

    /// The selected row.
    #[must_use]
    pub fn selected(&self) -> OverlayItem {
        let items = self.items();
        items[self.selected.min(items.len() - 1)]
    }

    /// The index of the selected row.
    #[must_use]
    pub const fn selected_index(&self) -> usize {
        self.selected
    }

    /// The numbered slot the states use.
    #[must_use]
    pub const fn slot(&self) -> i32 {
        self.slot
    }

    /// The camera preset shown on its row.
    #[must_use]
    pub const fn camera(&self) -> CameraPreset {
        self.camera
    }

    /// The game speed shown on its row, in tenths.
    #[must_use]
    pub const fn speed(&self) -> i32 {
        self.speed
    }

    /// Shows `tenths` on the speed row (the speed the game runs at).
    pub const fn set_speed(&mut self, tenths: i32) {
        self.speed = tenths;
    }

    /// Makes `slot` the numbered slot the state rows show (the last one used).
    pub const fn set_slot(&mut self, slot: i32) {
        self.slot = slot;
    }

    /// Opens the menu again on its first row; the slot and the camera stay.
    pub const fn reopen(&mut self) {
        self.selected = 0;
    }

    /// One press of a button.
    pub fn handle(&mut self, button: PadButton) -> Option<OverlayCommand> {
        match button {
            PadButton::Up => {
                let count = self.items().len();
                self.selected = (self.selected + count - 1) % count;
            }
            PadButton::Down => self.selected = (self.selected + 1) % self.items().len(),
            PadButton::Left => return self.step(-1),
            PadButton::Right => return self.step(1),
            PadButton::A => return Some(self.activate()),
            PadButton::B | PadButton::Menu => return Some(OverlayCommand::Resume),
            _ => {}
        }
        None
    }

    /// Left and right change the value of the row that has one; a new camera preset is applied
    /// at once, so the view behind the menu shows it.
    fn step(&mut self, step: i32) -> Option<OverlayCommand> {
        match self.selected() {
            OverlayItem::SaveState | OverlayItem::LoadState => {
                let count = i32::try_from(EXPOSED_SLOT_COUNT).unwrap_or(1);
                self.slot = (self.slot - 1 + step).rem_euclid(count) + 1;
                None
            }
            OverlayItem::Camera => Some(OverlayCommand::SetCamera(self.step_camera(step))),
            OverlayItem::Speed => {
                let here = BOOSTS
                    .iter()
                    .position(|tenths| *tenths >= self.speed)
                    .unwrap_or(0);
                let next = here
                    .saturating_add_signed(isize::try_from(step).unwrap_or(0))
                    .min(BOOSTS.len() - 1);
                self.speed = BOOSTS[next];
                Some(OverlayCommand::SetSpeed(self.speed))
            }
            _ => None,
        }
    }

    /// Moves the camera preset `step` places on and returns it.
    pub fn step_camera(&mut self, step: i32) -> CameraPreset {
        self.camera = self.camera.stepped(step);
        self.camera
    }

    fn activate(&self) -> OverlayCommand {
        match self.selected() {
            OverlayItem::Resume => OverlayCommand::Resume,
            OverlayItem::SaveState => OverlayCommand::ChooseState(StatesMode::Save, self.slot),
            OverlayItem::LoadState => OverlayCommand::ChooseState(StatesMode::Load, self.slot),
            // A goes back to the normal speed.
            OverlayItem::Speed => OverlayCommand::SetSpeed(10),
            OverlayItem::Camera => OverlayCommand::SetCamera(self.camera),
            OverlayItem::RobotCamera => OverlayCommand::RobotCamera,
            OverlayItem::Microphone => OverlayCommand::Microphone,
            OverlayItem::Options => OverlayCommand::Options,
            OverlayItem::Widescreen => OverlayCommand::Widescreen,
            OverlayItem::Hacks => OverlayCommand::Hacks,
            OverlayItem::Cheats => OverlayCommand::Cheats,
            OverlayItem::Achievements => OverlayCommand::Achievements,
            OverlayItem::QuitToList => OverlayCommand::QuitToList,
            OverlayItem::WebOpenRom => OverlayCommand::WebDialog(crate::web_bridge::WebDialog::Rom),
            OverlayItem::WebImportProfile => {
                OverlayCommand::WebDialog(crate::web_bridge::WebDialog::Profile)
            }
            OverlayItem::WebManageCache => {
                OverlayCommand::WebDialog(crate::web_bridge::WebDialog::Storage)
            }
            OverlayItem::ExitToLauncher => OverlayCommand::ExitToLauncher,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn go_to(model: &mut OverlayModel, item: OverlayItem) {
        while model.selected() != item {
            model.handle(PadButton::Down);
        }
    }

    #[test]
    fn the_web_menu_has_the_page_s_rows_and_no_exit() {
        let mut model = OverlayModel::new();
        model.set_web(true);
        let items = model.items();
        assert!(!items.contains(&OverlayItem::ExitToLauncher));
        assert_eq!(Some(&OverlayItem::WebManageCache), items.last());
        go_to(&mut model, OverlayItem::WebImportProfile);
        assert_eq!(
            Some(OverlayCommand::WebDialog(
                crate::web_bridge::WebDialog::Profile
            )),
            model.handle(PadButton::A)
        );
        model.set_web(false);
        assert!(!model.items().contains(&OverlayItem::WebOpenRom));
    }

    #[test]
    fn the_selection_wraps_and_back_resumes() {
        let mut model = OverlayModel::new();
        assert_eq!(None, model.handle(PadButton::Up));
        assert_eq!(OverlayItem::ExitToLauncher, model.selected());
        assert_eq!(None, model.handle(PadButton::Down));
        assert_eq!(OverlayItem::Resume, model.selected());
        assert_eq!(Some(OverlayCommand::Resume), model.handle(PadButton::B));
        assert_eq!(Some(OverlayCommand::Resume), model.handle(PadButton::Menu));
    }

    #[test]
    fn the_slot_steps_on_the_state_rows_only_and_wraps() {
        let mut model = OverlayModel::new();
        model.handle(PadButton::Right);
        assert_eq!(1, model.slot(), "Resume has no value");
        go_to(&mut model, OverlayItem::SaveState);
        model.handle(PadButton::Right);
        assert_eq!(
            Some(OverlayCommand::ChooseState(StatesMode::Save, 2)),
            model.handle(PadButton::A)
        );
        model.handle(PadButton::Left);
        model.handle(PadButton::Left);
        assert_eq!(10, model.slot());
        go_to(&mut model, OverlayItem::LoadState);
        assert_eq!(
            Some(OverlayCommand::ChooseState(StatesMode::Load, 10)),
            model.handle(PadButton::A)
        );
    }

    #[test]
    fn every_row_answers_its_command() {
        let mut model = OverlayModel::new();
        for (item, command) in [
            (OverlayItem::Speed, OverlayCommand::SetSpeed(10)),
            (OverlayItem::Options, OverlayCommand::Options),
            (OverlayItem::QuitToList, OverlayCommand::QuitToList),
            (OverlayItem::ExitToLauncher, OverlayCommand::ExitToLauncher),
        ] {
            go_to(&mut model, item);
            assert_eq!(Some(command), model.handle(PadButton::A));
        }
    }

    #[test]
    fn the_speed_row_steps_from_one_to_ten_without_wrapping() {
        let mut model = OverlayModel::new();
        go_to(&mut model, OverlayItem::Speed);
        assert_eq!(
            Some(OverlayCommand::SetSpeed(10)),
            model.handle(PadButton::Left)
        );
        assert_eq!(10, model.speed());
        assert_eq!(
            Some(OverlayCommand::SetSpeed(15)),
            model.handle(PadButton::Right)
        );
        for _ in 0..20 {
            model.handle(PadButton::Right);
        }
        assert_eq!(100, model.speed());
        assert_eq!(
            Some(OverlayCommand::SetSpeed(10)),
            model.handle(PadButton::A)
        );
    }

    #[test]
    fn the_camera_row_cycles_the_presets() {
        let mut model = OverlayModel::new();
        go_to(&mut model, OverlayItem::Camera);
        assert_eq!(
            Some(OverlayCommand::SetCamera(CameraPreset::FirstPerson)),
            model.handle(PadButton::Right)
        );
        assert_eq!(
            Some(OverlayCommand::SetCamera(CameraPreset::FirstPerson)),
            model.handle(PadButton::A)
        );
        model.handle(PadButton::Left);
        model.handle(PadButton::Left);
        assert_eq!(CameraPreset::ResetView, model.camera());
    }

    #[test]
    fn reopening_returns_to_the_first_row_and_keeps_the_slot() {
        let mut model = OverlayModel::new();
        go_to(&mut model, OverlayItem::LoadState);
        model.handle(PadButton::Right);
        model.reopen();
        assert_eq!(OverlayItem::Resume, model.selected());
        assert_eq!(2, model.slot());
    }
}
