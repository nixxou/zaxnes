//! `--ui-shots <dir>`: a fixed plan of screens, each arranged, given a few frames to settle, then
//! photographed. The tool the author checks the look of the interface with (AMD-035 §1: the
//! capture set shows the Interface tab, where the language is chosen).

use std::path::PathBuf;

use super::controls::{ControlsSection, GalleryItem};
use super::handheld::{HandheldUi, Screen as HandheldScreen};
use super::options::OptionsTab;
use super::text;
use super::zax_ui::ZaxUi;
use zax_platform::input::PadType;

/// Frames a screen is drawn before it is photographed, so menus and tabs have opened.
pub const SETTLE_FRAMES: usize = 4;

/// One screen of the plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Screen {
    Welcome,
    FileMenu,
    Options,
    OptionsInterface,
    /// The RetroAchievements tab (Rust-only).
    OptionsAchievements,
    /// A section of the Controls window (lot CONTROLLER).
    Controls(ControlsSection),
    ProfileChooser,
    About,
    /// The window of the game's achievements (Rust-only).
    AchievementList,
    /// The shaders window (Rust-only).
    Shaders,
    /// Another tab of the options window, for the review of every row before a release.
    Tab(OptionsTab),
    /// Another menu of the bar: 1 Emulation, 2 Video, 3 Audio, 4 Tools.
    Menu(u8),
    /// A screen of the handheld interface.
    Handheld(HandheldScreen),
    /// One picture of the Visualiser drawn alone.
    Gallery(GalleryItem),
    /// The cartridge's switches over the game (lot NES20DB 10i, Ctrl+D).
    CartridgeSwitches,
}

const DESKTOP_PLAN: [(&str, Screen); 26] = [
    ("options-image-nes", Screen::Tab(OptionsTab::NesPicture)),
    ("options-rendu-3d", Screen::Tab(OptionsTab::Render3d)),
    ("options-lumiere", Screen::Tab(OptionsTab::Light)),
    ("options-camera", Screen::Tab(OptionsTab::Camera)),
    ("options-audio", Screen::Tab(OptionsTab::Audio)),
    ("options-emulation", Screen::Tab(OptionsTab::Emulation)),
    ("menu-emulation", Screen::Menu(1)),
    ("menu-video", Screen::Menu(2)),
    ("menu-audio", Screen::Menu(3)),
    ("menu-outils", Screen::Menu(4)),
    ("accueil", Screen::Welcome),
    ("menu-fichier", Screen::FileMenu),
    ("options", Screen::Options),
    ("options-interface", Screen::OptionsInterface),
    ("options-retroachievements", Screen::OptionsAchievements),
    ("controles", Screen::Controls(ControlsSection::Overview)),
    ("controles-ce-jeu", Screen::Controls(ControlsSection::Game)),
    (
        "controles-joueurs",
        Screen::Controls(ControlsSection::Players),
    ),
    ("controles-touches", Screen::Controls(ControlsSection::Pads)),
    (
        "controles-accessoires",
        Screen::Controls(ControlsSection::Accessories),
    ),
    (
        "controles-raccourcis",
        Screen::Controls(ControlsSection::Shortcuts),
    ),
    ("profil", Screen::ProfileChooser),
    ("a-propos", Screen::About),
    ("succes", Screen::AchievementList),
    ("shaders", Screen::Shaders),
    ("interrupteurs-cartouche", Screen::CartridgeSwitches),
];

/// The FNS server's tab and the modem's places in the Controls window alone (lot FNS-MODEM):
/// `ZAXNES_SHOTS_PLAN=network`. `ZAXNES_SHOTS_SERVER` (`jrapat`, `smc`) picks the server's
/// page, `ZAXNES_SHOTS_ACCESSORY=modem` the accessory.
const NETWORK_PLAN: [(&str, Screen); 5] = [
    ("options-serveur", Screen::Tab(OptionsTab::Network)),
    ("visualiser-console", Screen::Controls(ControlsSection::Console)),
    ("visualiser-appareils", Screen::Controls(ControlsSection::Assignments)),
    ("controles-ce-jeu", Screen::Controls(ControlsSection::Game)),
    (
        "controles-accessoires",
        Screen::Controls(ControlsSection::Accessories),
    ),
];

/// The handheld screens, photographed at the size of the window (640x480 for the devices).
const HANDHELD_PLAN: [(&str, Screen); 11] = [
    ("handheld-accueil", Screen::Handheld(HandheldScreen::Home)),
    (
        "handheld-profils",
        Screen::Handheld(HandheldScreen::Profiles),
    ),
    (
        "handheld-options",
        Screen::Handheld(HandheldScreen::Options),
    ),
    (
        "handheld-options-jeu",
        Screen::Handheld(HandheldScreen::GameOptions),
    ),
    (
        "handheld-commandes",
        Screen::Handheld(HandheldScreen::Controls),
    ),
    ("handheld-menu", Screen::Handheld(HandheldScreen::Overlay)),
    (
        "handheld-etats-charger",
        Screen::Handheld(HandheldScreen::States),
    ),
    (
        "handheld-etats-sauver",
        Screen::Handheld(HandheldScreen::States),
    ),
    (
        "handheld-retroachievements",
        Screen::Handheld(HandheldScreen::Achievements),
    ),
    (
        "handheld-clavier",
        Screen::Handheld(HandheldScreen::Keyboard),
    ),
    (
        "handheld-succes",
        Screen::Handheld(HandheldScreen::AchievementList),
    ),
];

/// The Visualiser's pictures, each alone with the global bindings: chosen with the environment
/// variable `ZAXNES_SHOTS_PLAN=visualiser` (the owner's review, 2026-12-09).
const VISUALISER_PLAN: [(&str, Screen); 39] = [
    (
        "visualiser-xbox",
        Screen::Gallery(GalleryItem::Pad(PadType::Xbox)),
    ),
    (
        "visualiser-playstation",
        Screen::Gallery(GalleryItem::Pad(PadType::PlayStation)),
    ),
    (
        "visualiser-nintendo",
        Screen::Gallery(GalleryItem::Pad(PadType::Nintendo)),
    ),
    (
        "visualiser-wii-remote",
        Screen::Gallery(GalleryItem::Pad(PadType::WiiRemote)),
    ),
    (
        "visualiser-generique",
        Screen::Gallery(GalleryItem::Pad(PadType::Generic)),
    ),
    (
        "visualiser-sans-mapping",
        Screen::Gallery(GalleryItem::Pad(PadType::Unmapped)),
    ),
    (
        "visualiser-console-portable",
        Screen::Gallery(GalleryItem::Pad(PadType::Handheld)),
    ),
    (
        "visualiser-clavier-iso",
        Screen::Gallery(GalleryItem::Keyboard { iso: true }),
    ),
    (
        "visualiser-clavier-ansi",
        Screen::Gallery(GalleryItem::Keyboard { iso: false }),
    ),
    ("visualiser-souris", Screen::Gallery(GalleryItem::Mouse)),
    (
        "visualiser-console-manette-nes",
        Screen::Gallery(GalleryItem::NesPad),
    ),
    (
        "visualiser-section",
        Screen::Controls(ControlsSection::Assignments),
    ),
    (
        "visualiser-console-section",
        Screen::Controls(ControlsSection::Console),
    ),
    (
        "visualiser-console-zapper",
        Screen::Gallery(GalleryItem::ConsoleDevice(0)),
    ),
    (
        "visualiser-console-hyper-shot-bandai",
        Screen::Gallery(GalleryItem::ConsoleDevice(1)),
    ),
    (
        "visualiser-console-power-pad-a",
        Screen::Gallery(GalleryItem::ConsoleDevice(2)),
    ),
    (
        "visualiser-console-power-pad-b",
        Screen::Gallery(GalleryItem::ConsoleDevice(3)),
    ),
    (
        "visualiser-console-family-trainer-a",
        Screen::Gallery(GalleryItem::ConsoleDevice(4)),
    ),
    (
        "visualiser-console-family-trainer-b",
        Screen::Gallery(GalleryItem::ConsoleDevice(5)),
    ),
    (
        "visualiser-console-vaus-nes",
        Screen::Gallery(GalleryItem::ConsoleDevice(6)),
    ),
    (
        "visualiser-console-vaus-famicom",
        Screen::Gallery(GalleryItem::ConsoleDevice(7)),
    ),
    (
        "visualiser-console-pachinko",
        Screen::Gallery(GalleryItem::ConsoleDevice(8)),
    ),
    (
        "visualiser-console-souris-snes",
        Screen::Gallery(GalleryItem::ConsoleDevice(9)),
    ),
    (
        "visualiser-console-tablette-oeka-kids",
        Screen::Gallery(GalleryItem::ConsoleDevice(10)),
    ),
    (
        "visualiser-console-hyper-shot-konami",
        Screen::Gallery(GalleryItem::ConsoleDevice(11)),
    ),
    (
        "visualiser-console-party-tap",
        Screen::Gallery(GalleryItem::ConsoleDevice(12)),
    ),
    (
        "visualiser-console-exciting-boxing",
        Screen::Gallery(GalleryItem::ConsoleDevice(13)),
    ),
    (
        "visualiser-console-jissen-mahjong",
        Screen::Gallery(GalleryItem::ConsoleDevice(14)),
    ),
    (
        "visualiser-console-micro",
        Screen::Gallery(GalleryItem::ConsoleDevice(15)),
    ),
    (
        "visualiser-console-rob",
        Screen::Gallery(GalleryItem::ConsoleDevice(16)),
    ),
    (
        "visualiser-console-datach",
        Screen::Gallery(GalleryItem::ConsoleDevice(17)),
    ),
    (
        "visualiser-console-barcode-battler",
        Screen::Gallery(GalleryItem::ConsoleDevice(18)),
    ),
    (
        "visualiser-console-family-keyboard",
        Screen::Gallery(GalleryItem::ConsoleDevice(19)),
    ),
    (
        "visualiser-console-subor-keyboard",
        Screen::Gallery(GalleryItem::ConsoleDevice(20)),
    ),
    (
        "visualiser-console-moguraa",
        Screen::Gallery(GalleryItem::ConsoleDevice(21)),
    ),
    (
        "visualiser-console-city-patrolman",
        Screen::Gallery(GalleryItem::ConsoleDevice(22)),
    ),
    (
        "visualiser-console-ps2-mouse",
        Screen::Gallery(GalleryItem::ConsoleDevice(23)),
    ),
    (
        "visualiser-console-um6578-keyboard",
        Screen::Gallery(GalleryItem::ConsoleDevice(24)),
    ),
    (
        "visualiser-console-abl-pinball",
        Screen::Gallery(GalleryItem::ConsoleDevice(25)),
    ),
];

/// What a frame of the plan asks of the application.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShotStep {
    /// Keep drawing.
    Wait,
    /// Write the window to this file.
    Capture(PathBuf),
}

/// The plan and where it stands.
#[derive(Debug)]
pub struct UiShots {
    plan: &'static [(&'static str, Screen)],
    directory: PathBuf,
    index: usize,
    frame: usize,
}

impl UiShots {
    /// A plan whose files go to `directory`, created if need be: the screens of the handheld
    /// interface when `handheld`, those of the desktop one otherwise.
    ///
    /// # Errors
    /// The folder could not be created.
    pub fn new(directory: &str, handheld: bool) -> std::io::Result<Self> {
        let directory = PathBuf::from(directory);
        std::fs::create_dir_all(&directory)?;
        Ok(Self {
            plan: if handheld {
                &HANDHELD_PLAN
            } else if std::env::var("ZAXNES_SHOTS_PLAN").is_ok_and(|plan| plan == "visualiser") {
                &VISUALISER_PLAN
            } else if std::env::var("ZAXNES_SHOTS_PLAN").is_ok_and(|plan| plan == "network") {
                &NETWORK_PLAN
            } else {
                &DESKTOP_PLAN
            },
            directory,
            index: 0,
            frame: 0,
        })
    }

    /// Whether every screen has been photographed.
    #[must_use]
    pub const fn finished(&self) -> bool {
        self.index >= self.plan.len()
    }

    /// The number of frames the whole plan takes.
    #[must_use]
    pub const fn total_frames(&self) -> usize {
        self.plan.len() * (SETTLE_FRAMES + 1)
    }

    /// Called once per frame, after the interface was drawn: arranges the screen on its first
    /// frame, and asks for the capture once it has settled.
    pub fn advance(&mut self, ui: &mut ZaxUi, handheld: Option<&mut HandheldUi>) -> ShotStep {
        let Some((name, screen)) = self.plan.get(self.index).copied() else {
            return ShotStep::Wait;
        };
        if self.frame == 0 {
            match (screen, handheld) {
                (Screen::Handheld(screen), Some(handheld)) => handheld.arrange_for_capture(screen),
                (screen, _) => arrange(ui, screen),
            }
        }
        self.frame += 1;
        if self.frame <= SETTLE_FRAMES {
            return ShotStep::Wait;
        }
        self.index += 1;
        self.frame = 0;
        ShotStep::Capture(self.directory.join(format!("{name}.png")))
    }
}

fn arrange(ui: &mut ZaxUi, screen: Screen) {
    ui.state.close_all();
    ui.force_open_menu = None;
    ui.controls.gallery = None;
    match screen {
        // The welcome screen is what shows with nothing open, and only the handheld interface
        // can show its own screens.
        Screen::Welcome | Screen::Handheld(_) => {}
        Screen::FileMenu => ui.force_open_menu = Some(text::menu_file()),
        Screen::Options => ui.state.options = true,
        Screen::OptionsInterface => {
            ui.state.options = true;
            ui.force_options_tab = Some(OptionsTab::Interface);
        }
        Screen::OptionsAchievements => {
            ui.state.options = true;
            ui.force_options_tab = Some(OptionsTab::Achievements);
        }
        Screen::Controls(section) => ui.open_controls_on(section),
        Screen::Gallery(item) => {
            ui.open_controls_on(ControlsSection::Assignments);
            ui.controls.gallery = Some(item);
        }
        Screen::ProfileChooser => ui.open_profile_chooser_for_capture(),
        Screen::About => ui.state.about = true,
        Screen::AchievementList => ui.state.achievements = true,
        Screen::Shaders => ui.state.shaders = true,
        Screen::CartridgeSwitches => ui.state.cartridge_switches = true,
        Screen::Tab(tab) => {
            ui.state.options = true;
            ui.force_options_tab = Some(tab);
        }
        Screen::Menu(menu) => {
            ui.force_open_menu = Some(match menu {
                1 => text::menu_emulation(),
                2 => text::menu_video(),
                3 => text::menu_audio(),
                _ => text::menu_tools(),
            });
        }
    }
}
