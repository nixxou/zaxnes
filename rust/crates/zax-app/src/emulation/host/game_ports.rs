//! Lot CONTROLLER, phase P3: the ports of the game in play. The host fills what the five
//! sources know ([`crate::emulation::game_ports`]), holds the devices the stronger ones chose
//! in the session, keeps the player's choice in `games.json` by the data CRC of the ROM image,
//! and tells the application when the devices of a game are to be announced.

use zax_gamedb::Expansion;

use super::{EmulationHost, GameView};
use crate::emulation::game_catalog::GameCatalog;
use crate::emulation::game_ports::{
    self, ConsoleKind, GamePorts, PortDevice, PortInputs, PortPlan, RobChoice, RobSet,
};

/// What the host keeps of the ports of the game in play.
#[derive(Debug, Clone, Default)]
pub(super) struct GamePortsState {
    /// The data CRC of the ROM image the choice below is kept by; none for a ROM whose hash
    /// is not known (its choice then lasts as long as the game).
    pub(super) crc: Option<u32>,
    /// What the player chose for this game.
    choice: GamePorts,
    /// The devices of the game are to be announced ([`EmulationHost::take_ports_notice`]).
    notice: bool,
    /// Lot ROB: the camera's controls were given back to the game's view (asked for during
    /// the game, forgotten with it): they are the robot's while one stands there.
    game_camera: bool,
}

/// The devices of a game, to be announced on screen: asked for once after the game started or
/// after its devices changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PortsNotice {
    /// The title of the game.
    pub title: String,
    /// The ports as they are now.
    pub plan: PortPlan,
}

impl<C: GameCatalog, V: GameView> EmulationHost<C, V> {
    /// The ports of the game in play: the console, each port's device with its source, and
    /// what each of the five sources says. `None` outside a game.
    #[must_use]
    pub fn game_port_plan(&self) -> Option<PortPlan> {
        self.session.as_ref()?;
        Some(game_ports::resolve(&self.game_port_inputs()))
    }

    /// What the player chose for the ports of the game in play (everything automatic outside
    /// a game).
    #[must_use]
    pub const fn game_ports_choice(&self) -> GamePorts {
        self.game_ports.choice
    }

    /// The player plugs `device` into `port` (0 or 1) for the game in play, or leaves the port
    /// to the automatic choice (`None`). Kept for the game, in force at once.
    pub fn set_game_port(&mut self, port: usize, device: Option<PortDevice>) {
        let mut choice = self.game_ports.choice;
        let Some(slot) = choice.ports.get_mut(port) else {
            return;
        };
        *slot = device;
        self.set_game_ports_choice(choice);
    }

    /// The player chooses the console of the game in play, or leaves it automatic (`None`).
    pub fn set_game_console(&mut self, console: Option<ConsoleKind>) {
        let mut choice = self.game_ports.choice;
        choice.console = console;
        self.set_game_ports_choice(choice);
    }

    /// The player plugs the adapter for players three and four for the game in play
    /// (`Some(true)`), takes it away (`Some(false)`), or leaves it to the general setting.
    pub fn set_game_four_players(&mut self, plugged: Option<bool>) {
        let mut choice = self.game_ports.choice;
        choice.four_players = plugged;
        self.set_game_ports_choice(choice);
    }

    /// Lot ROB: the player puts R.O.B. in front of the screen for the game in play, with one
    /// of its sets, takes it away, or leaves it to the game database (`None`).
    pub fn set_game_rob(&mut self, rob: Option<RobChoice>) {
        let mut choice = self.game_ports.choice;
        choice.rob = rob;
        self.set_game_ports_choice(choice);
    }

    /// Lot ROB: the set R.O.B. stands with in front of the game in play, none when it is not
    /// there (or outside a game).
    #[must_use]
    pub fn game_rob(&self) -> Option<RobSet> {
        self.rob_with(self.game_ports.choice.rob)
    }

    /// Lot ROB: what the game in play has of R.O.B. when the player chooses nothing for it.
    #[must_use]
    pub fn game_rob_automatic(&self) -> Option<RobSet> {
        self.rob_with(None)
    }

    /// The robot of the game in play were the player's choice for it `player`: that choice,
    /// else, while the general setting has it, what the game database names, or failing that
    /// what the game's image or name says.
    fn rob_with(&self, player: Option<RobChoice>) -> Option<RobSet> {
        let session = self.session.as_ref()?;
        let general = self
            .settings
            .get(zax_settings::catalogue::SettingId::VideoRobEnabled)
            .as_bool();
        let mut inputs = self.game_port_inputs();
        inputs.player.rob = player;
        game_ports::rob(general, &inputs).or_else(|| {
            (general && player.is_none())
                .then(|| session.rob_found())
                .flatten()
        })
    }

    /// Lot MIC: whether the game in play reads the Famicom's microphone.
    #[must_use]
    pub fn microphone_game(&self) -> bool {
        self.session
            .as_ref()
            .is_some_and(crate::game_session::GameSession::microphone_game)
    }

    /// Lot MIC: a breath into the microphone, asked for in the in-game menu.
    pub fn blow_microphone(&mut self) {
        if let Some(session) = self.session.as_mut() {
            session.blow();
        }
    }

    /// Lot ROB: the player's hand without the mouse (`Command::RobPutBack`): a fallen gyro or
    /// block goes back on a free place.
    pub(super) fn rob_put_back(&mut self) {
        if let Some(rob) = self
            .session
            .as_mut()
            .and_then(crate::game_session::GameSession::rob_mut)
        {
            rob.robot_mut().put_fallen_back();
        }
    }

    /// Lot ROB: whether the camera's controls (pad, keys) move the robot's view instead of the
    /// game's: a robot is there, and the player did not give them back to the game (owner
    /// request: the robot's by default).
    #[must_use]
    pub fn robot_camera(&self) -> bool {
        !self.game_ports.game_camera && self.game_rob().is_some()
    }

    /// Lot ROB: the camera's controls go from the game to the robot, or back.
    pub(super) fn toggle_robot_camera(&mut self) {
        self.game_ports.game_camera = self.robot_camera();
    }

    /// Lot ROB: the robot is put in front of the screen, or taken away, as [`Self::game_rob`]
    /// has it now. Asked for every frame: the general setting may change during the game.
    pub fn follow_game_rob(&mut self) {
        let set = self.game_rob();
        let speed = self
            .settings
            .get(zax_settings::catalogue::SettingId::VideoRobSpeed)
            .as_float();
        if let Some(session) = &mut self.session {
            session.set_rob(set);
            if let Some(rob) = session.rob_mut() {
                rob.robot_mut().set_speed(f64::from(speed));
            }
        }
    }

    /// "Back to automatic for this game": the player's choice of console and ports is
    /// forgotten.
    pub fn reset_game_ports(&mut self) {
        self.set_game_ports_choice(GamePorts::default());
    }

    /// The player's choice for the game in play becomes `choice`: written down by the data CRC
    /// of its ROM image, and in force at once. Nothing happens outside a game.
    pub fn set_game_ports_choice(&mut self, choice: GamePorts) {
        if self.session.is_none() || self.game_ports.choice == choice {
            return;
        }
        let before = self.game_port_plan().map(|plan| plan.devices());
        self.game_ports.choice = choice;
        if let (Some(crc), Some(store)) = (self.game_ports.crc, &mut self.settings_store) {
            store.games_mut().set_ports_for(crc, choice);
            store.schedule_write(self.elapsed);
        }
        self.hold_game_ports();
        let after = self.game_port_plan().map(|plan| plan.devices());
        if before != after {
            for zapper in &mut self.zappers {
                zapper.reset();
            }
            self.game_ports.notice = true;
        }
    }

    /// The adapter for players three and four of the game in play, as the player's `wish` has
    /// it ([`game_ports::multitap`]); none outside a game.
    #[must_use]
    pub fn game_multitap(&self, wish: game_ports::FourPlayers) -> game_ports::Multitap {
        if self.session.is_none() {
            return game_ports::Multitap::None;
        }
        // What the player chose for this game goes before the general setting.
        let wish = match self.game_ports.choice.four_players {
            Some(true) => game_ports::FourPlayers::On,
            Some(false) => game_ports::FourPlayers::Off,
            None => wish,
        };
        let inputs = self.game_port_inputs();
        game_ports::multitap(wish, &inputs, &game_ports::resolve(&inputs))
    }

    /// The accessory of the game in play ([`game_ports::accessory`]); none outside a game.
    #[must_use]
    pub fn game_accessory(&self) -> game_ports::Accessory {
        if self.session.is_none() {
            return game_ports::Accessory::None;
        }
        let inputs = self.game_port_inputs();
        game_ports::accessory(&inputs, &game_ports::resolve(&inputs))
    }

    /// Whether the game in play has the Arkanoid paddle.
    #[must_use]
    pub fn has_paddle(&self) -> bool {
        matches!(
            self.game_accessory(),
            game_ports::Accessory::VausNes | game_ports::Accessory::VausFamicom
        )
    }

    /// Whether the game in play is one the game database names Epoch's Barcode Battler II for
    /// (Barcode World, lot BARCODE).
    #[must_use]
    pub fn expects_barcode_battler(&self) -> bool {
        self.session.is_some()
            && self
                .game_ports
                .crc
                .is_some_and(|crc| zax_gamedb::expansion(crc) == Expansion::BarcodeBattler)
    }

    /// Lot BARCODE: whether the game in play reads barcodes: a Datach game (the reader is in its
    /// base unit) or Barcode World (the Barcode Battler II on the expansion port).
    #[must_use]
    pub fn reads_barcodes(&self) -> bool {
        self.expects_barcode_battler()
            || self
                .session
                .as_ref()
                .is_some_and(|session| session.core().reads_barcodes())
    }

    /// Lot BARCODE: swipes the code `text` (8 or 13 digits, 7 or 12 with the check digit
    /// added, [`zax_nes::barcode::parse`]) through the game's reader. `false` when the text is
    /// not a code or the game has no reader.
    pub fn swipe_barcode(&mut self, text: &str) -> bool {
        let Some(digits) = zax_nes::barcode::parse(text) else {
            return false;
        };
        let battler = self.expects_barcode_battler();
        let Some(session) = self.session.as_mut() else {
            return false;
        };
        if battler {
            if let Some(ports) = session.core_mut().input_ports_mut() {
                ports.set_barcode_battler(true);
            }
        }
        session.core_mut().swipe_barcode(&digits)
    }

    /// Whether the game in play is one the game database names IGS's Battle Box for.
    #[must_use]
    pub fn expects_battle_box(&self) -> bool {
        self.session.is_some()
            && self
                .game_ports
                .crc
                .is_some_and(|crc| zax_gamedb::expansion(crc) == Expansion::BattleBox)
    }

    /// Whether the game in play is one the game database names ASCII's Turbo File for.
    #[must_use]
    pub fn expects_turbo_file(&self) -> bool {
        self.session.is_some()
            && self
                .game_ports
                .crc
                .is_some_and(|crc| zax_gamedb::expansion(crc) == Expansion::TurboFile)
    }

    /// Whether the game in play is one the game database names the Oeka Kids tablet for.
    #[must_use]
    pub fn expects_tablet(&self) -> bool {
        self.session.is_some()
            && self
                .game_ports
                .crc
                .is_some_and(|crc| zax_gamedb::expansion(crc) == Expansion::OekaKids)
    }

    /// The box of buttons the game database names for the game in play; the network
    /// controller's keypad for a Famicom Network System cartridge (lot FNS-MODEM).
    #[must_use]
    pub fn expected_button_box(&self) -> Option<zax_nes::input::ButtonBox> {
        use zax_nes::input::ButtonBox;
        let session = self.session.as_ref()?;
        if session.core().zaxnes().is_some_and(zax_nes::NesCore::is_fns) {
            return Some(ButtonBox::NetworkController);
        }
        match zax_gamedb::expansion(self.game_ports.crc?) {
            Expansion::PartyTap => Some(ButtonBox::PartyTap),
            Expansion::ExcitingBoxing => Some(ButtonBox::ExcitingBoxing),
            Expansion::JissenMahjong => Some(ButtonBox::JissenMahjong),
            _ => None,
        }
    }

    /// Whether the game in play is one the game database names the pachinko controller for.
    #[must_use]
    pub fn expects_pachinko(&self) -> bool {
        self.session.is_some()
            && self
                .game_ports
                .crc
                .is_some_and(|crc| zax_gamedb::expansion(crc) == Expansion::Pachinko)
    }

    /// Whether the game in play is ABL Pinball, made for its own controller (NES20DB step 7e):
    /// its buttons are player one's pad, its plunger the pachinko lever's settings.
    #[must_use]
    pub fn expects_abl_pinball(&self) -> bool {
        self.session.is_some()
            && self
                .game_ports
                .crc
                .is_some_and(|crc| zax_gamedb::expansion(crc) == Expansion::AblPinball)
    }

    /// Whether the game in play has a lever the pachinko's settings pull: the pachinko
    /// controller's, or ABL Pinball's plunger.
    #[must_use]
    pub fn expects_lever(&self) -> bool {
        self.expects_pachinko() || self.expects_abl_pinball()
    }

    /// Whether the game in play is one the game database names a Konami Hyper Shot for.
    #[must_use]
    pub fn expects_konami_hyper_shot(&self) -> bool {
        self.session.is_some()
            && self
                .game_ports
                .crc
                .is_some_and(|crc| zax_gamedb::expansion(crc) == Expansion::KonamiHyperShot)
    }

    /// Whether the game in play is City Patrolman, whose gun the game database names (lot
    /// UM6578).
    #[must_use]
    pub fn expects_city_patrolman(&self) -> bool {
        self.session.is_some()
            && self
                .game_ports
                .crc
                .is_some_and(|crc| zax_gamedb::expansion(crc) == Expansion::CityPatrolman)
    }

    /// Whether the game in play is one the game database names a Bandai Hyper Shot for.
    #[must_use]
    pub fn expects_hyper_shot(&self) -> bool {
        self.session.is_some()
            && self
                .game_ports
                .crc
                .is_some_and(|crc| zax_gamedb::expansion(crc) == Expansion::HyperShot)
    }

    /// The menu's "Port 1 / Port 2" items (until the Controls window replaces them): the
    /// player plugs `device` into `port`. A device the automatic choice would give anyway
    /// leaves the port automatic, so that the menu is also the way back to it.
    pub(super) fn choose_port_from_menu(&mut self, port: usize, device: PortDevice) {
        if port > 1 || self.session.is_none() {
            return;
        }
        let mut inputs = self.game_port_inputs();
        inputs.player.ports[port] = None;
        let automatic = game_ports::resolve(&inputs).ports[port].value;
        self.set_game_port(port, (device != automatic).then_some(device));
    }

    /// The devices of the game in play, to be announced: given once after a game started or
    /// after its devices changed.
    pub fn take_ports_notice(&mut self) -> Option<PortsNotice> {
        if !std::mem::take(&mut self.game_ports.notice) {
            return None;
        }
        Some(PortsNotice {
            title: self.current_game_title()?.to_owned(),
            plan: self.game_port_plan()?,
        })
    }

    /// A game starts, or one of its states is loaded: the player's choice for it is read (a
    /// different game forgets the previous one's) and the devices the stronger sources chose
    /// are held in the session before the profile's Start hook. `announce`: the devices are
    /// to be announced (a game that starts, not a state of the game in play).
    pub(super) fn begin_game_ports(&mut self, different_game: bool, announce: bool) {
        let crc = self.current_rom_data_crc();
        if different_game || crc != self.game_ports.crc {
            let choice = match (crc, &self.settings_store) {
                (Some(crc), Some(store)) => store.games().ports_for(crc),
                _ => GamePorts::default(),
            };
            self.game_ports.crc = crc;
            self.game_ports.choice = choice;
        }
        if different_game {
            self.game_ports.game_camera = false;
            for zapper in &mut self.zappers {
                zapper.reset();
            }
        }
        self.hold_game_ports();
        self.game_ports.notice |= announce;
    }

    /// Holds in the session the devices the sources stronger than the profile chose: the
    /// profile's scripts keep the ports left to them.
    pub(super) fn hold_game_ports(&mut self) {
        let locks = game_ports::resolve(&self.game_port_inputs()).locks();
        if let Some(session) = &mut self.session {
            session.set_port_locks(locks);
        }
        self.follow_game_rob();
    }

    /// What the five sources know of the game in play.
    fn game_port_inputs(&self) -> PortInputs {
        let crc = self.game_ports.crc;
        let session = self.session.as_ref();
        PortInputs {
            player: self.game_ports.choice,
            vs: session
                .and_then(|session| session.core().zaxnes())
                .and_then(zax_nes::NesCore::vs_system)
                .map(zax_nes::vs::VsSystem::wiring),
            expansion: crc.map_or(Expansion::Controllers, zax_gamedb::expansion),
            profile: session
                .and_then(crate::game_session::GameSession::script_ports)
                .map(|ports| ports.map(game_ports::device_of)),
            japanese: crc
                .and_then(zax_gamedb::rom)
                .is_some_and(|rom| game_ports::is_japanese(rom.region)),
            suggested: crc
                .and_then(zax_gamedb::suggested_expansion)
                .and_then(game_ports::port_two_device),
        }
    }
}
