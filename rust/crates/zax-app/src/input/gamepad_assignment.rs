//! Which gamepad plays which player (SPEC-08 §2.4, REQ-INP-023 to REQ-INP-025, lot CONTROLLER).
//!
//! A player pinned to a pad has that pad and no other; a player set to nobody has none. An Auto
//! player takes, in that order: the pad it used last, reconnected after a short delay at
//! start-up; the first connected pad of the highest type of the priority list; the first pad to
//! show activity. When `InputBindings::priority_takes_over` is on, a free connected pad ranked
//! higher than an Auto player's pad takes its place, unless the player chose that pad itself.

use zax_platform::input::{GamepadDevice, GamepadHub, PhysicalControl};

use super::binding_set::BindingSet;
use super::input_action::{BASE_PLAYERS, PLAYER_COUNT};
use super::input_bindings::InputBindings;
use super::pad_model::{PadEvent, PlayerSource};
use super::pad_signature;

/// How long the program waits at start-up before it reconnects the pads it remembers, in real
/// seconds, so that the SDL hot-plug events have arrived.
pub const STARTUP_DELAY_SECONDS: f32 = 0.5;

/// How many events wait to be taken at most; the oldest go first.
const MAX_EVENTS: usize = 16;

/// How many times a higher ranked pad may take a place in one update: each take gives a player
/// a strictly better pad, so the passes end well before, this only bounds them.
const MAX_TAKE_OVERS: usize = 16;

fn same_identity(left: &str, right: &str) -> bool {
    left.to_lowercase() == right.to_lowercase()
}

/// The player each connected pad is assigned to.
#[derive(Debug, Clone, Default)]
pub struct GamepadAssignment {
    assigned: [Option<String>; PLAYER_COUNT],
    /// The pad each Auto player chose itself (`assign`): a higher ranked pad does not take it.
    chosen: [Option<String>; PLAYER_COUNT],
    /// The pad each player really had, connected, at the end of the last update.
    playing: [Option<String>; PLAYER_COUNT],
    /// The rank in the priority list of the pad each player had at the end of the last update
    /// (`usize::MAX` for a pad no entry matches).
    playing_rank: [usize; PLAYER_COUNT],
    /// For each player whose pad was unplugged during this run, that pad's rank: the place
    /// waits for it unless a later player's pad ranks lower (the pad back would take it again).
    waiting: [Option<usize>; PLAYER_COUNT],
    events: Vec<PadEvent>,
    /// Whether players three and four play: an adapter for four is plugged. They have no pad
    /// otherwise, whatever they are set to.
    four_players: bool,
    since_start: f32,
    startup_done: bool,
}

impl GamepadAssignment {
    /// Creates an assignment with nobody assigned.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Players three and four play, or do not: without them their pads are free again.
    pub fn set_four_players(&mut self, playing: bool) {
        if self.four_players == playing {
            return;
        }
        self.four_players = playing;
        if !playing {
            for player in BASE_PLAYERS..PLAYER_COUNT {
                self.assigned[player] = None;
                self.chosen[player] = None;
                self.waiting[player] = None;
                // Their pads are not "unplugged": no event, no pause.
                self.playing[player] = None;
            }
        }
    }

    /// Whether players three and four play.
    #[must_use]
    pub const fn four_players(&self) -> bool {
        self.four_players
    }

    /// How many players play.
    const fn players(&self) -> usize {
        if self.four_players {
            PLAYER_COUNT
        } else {
            BASE_PLAYERS
        }
    }

    /// Whether the start-up reconnection has happened.
    #[must_use]
    pub const fn startup_complete(&self) -> bool {
        self.startup_done
    }

    /// The identity of the pad assigned to `player`, whether or not it is connected.
    #[must_use]
    pub fn assigned_identity(&self, player: usize) -> Option<&str> {
        self.assigned.get(player).and_then(Option::as_deref)
    }

    /// The connected pad assigned to `player`.
    #[must_use]
    pub fn device<'h>(
        &self,
        hub: &'h dyn GamepadHub,
        player: usize,
    ) -> Option<&'h dyn GamepadDevice> {
        find(hub, self.assigned_identity(player)?)
    }

    /// The player the connected pad `identity` plays, if any.
    #[must_use]
    pub fn player_of(&self, hub: &dyn GamepadHub, identity: &str) -> Option<usize> {
        (0..self.players()).find(|player| {
            self.device(hub, *player)
                .is_some_and(|device| same_identity(device.identity(), identity))
        })
    }

    /// The binding set of the pad assigned to `player`: what its identity plays with, its type's
    /// set the first time the pad is seen, remembered at once (REQ-INP-025).
    pub fn gamepad_bindings<'b>(
        &self,
        hub: &dyn GamepadHub,
        bindings: &'b mut InputBindings,
        player: usize,
    ) -> Option<&'b mut BindingSet> {
        let device = self.device(hub, player)?;
        Some(bindings.gamepad_of_type_mut(device.identity(), device.pad_type()))
    }

    /// Advances the start-up delay, then gives each player its pad: the pinned ones, the
    /// connected ones by type priority, the ones that show activity.
    pub fn update(
        &mut self,
        hub: &dyn GamepadHub,
        bindings: &mut InputBindings,
        real_seconds: f32,
    ) {
        if !self.startup_done {
            self.since_start += real_seconds;
            if self.since_start < STARTUP_DELAY_SECONDS {
                return;
            }
            self.apply_sources(hub, bindings);
            self.reconnect_remembered(hub, bindings);
            self.startup_done = true;
        }
        self.apply_sources(hub, bindings);
        self.assign_by_priority(hub, bindings);
        self.assign_active_devices(hub, bindings);
        self.follow_changes(hub, bindings);
    }

    /// The pads plugged in and unplugged under the players since the last call (for the pause
    /// on unplug and the notices).
    pub fn take_events(&mut self) -> Vec<PadEvent> {
        std::mem::take(&mut self.events)
    }

    /// Assigns `device` to `player`, taking it from the other player if it had it, or frees the
    /// player when `device` is `None`. This is the player's own choice, so it moves the player's
    /// source when Auto would undo it: a player pinned or set to nobody is pinned to `device`,
    /// and a player freed while pads are given by type priority is set to nobody.
    pub fn assign(
        &mut self,
        bindings: &mut InputBindings,
        player: usize,
        device: Option<&dyn GamepadDevice>,
    ) {
        let player = player.min(PLAYER_COUNT - 1);
        let Some(device) = device else {
            self.assigned[player] = None;
            self.chosen[player] = None;
            self.waiting[player] = None;
            bindings.set_last_gamepad(player, None);
            if !bindings.auto_entries().is_empty()
                || matches!(bindings.player_source(player), PlayerSource::Pad(_))
            {
                bindings.set_player_source(player, PlayerSource::Nobody);
            }
            return;
        };
        if *bindings.player_source(player) != PlayerSource::Auto {
            bindings.set_player_source(player, PlayerSource::Pad(device.identity().to_owned()));
        } else if bindings
            .pinned_player(device.identity())
            .is_some_and(|pinned| pinned != player)
        {
            // The pad was the other player's own: that player goes back to Auto.
            if let Some(pinned) = bindings.pinned_player(device.identity()) {
                bindings.set_player_source(pinned, PlayerSource::Auto);
            }
        }
        self.chosen[player] = (*bindings.player_source(player) == PlayerSource::Auto)
            .then(|| device.identity().to_owned());
        self.give(bindings, player, device);
    }

    /// Gives `device` to `player` and remembers it, taking it from the other player.
    fn give(&mut self, bindings: &mut InputBindings, player: usize, device: &dyn GamepadDevice) {
        for other in (0..self.players()).filter(|other| *other != player) {
            if self.assigned[other]
                .as_deref()
                .is_some_and(|identity| same_identity(identity, device.identity()))
            {
                self.assigned[other] = None;
                bindings.set_last_gamepad(other, None);
            }
        }
        self.assigned[player] = Some(device.identity().to_owned());
        // REQ-INP-025: whatever the means, the set of this identity is loaded, and created from
        // the defaults the first time, as soon as the pad is assigned.
        bindings.gamepad_of_type_mut(device.identity(), device.pad_type());
        bindings.set_last_gamepad(player, Some(device.identity()));
    }

    /// Does the start-up reconnection now instead of waiting for the delay.
    pub fn skip_startup_delay(&mut self, hub: &dyn GamepadHub, bindings: &mut InputBindings) {
        if self.startup_done {
            return;
        }
        self.apply_sources(hub, bindings);
        self.reconnect_remembered(hub, bindings);
        self.startup_done = true;
        self.follow_changes(hub, bindings);
    }

    /// The pinned players take their pad, connected or not, from whoever had it; the players
    /// set to nobody lose theirs.
    fn apply_sources(&mut self, hub: &dyn GamepadHub, bindings: &mut InputBindings) {
        for player in 0..self.players() {
            match bindings.player_source(player).clone() {
                PlayerSource::Auto => {}
                PlayerSource::Nobody => self.assigned[player] = None,
                PlayerSource::Pad(identity) => {
                    for other in (0..self.players()).filter(|other| *other != player) {
                        if self.assigned[other]
                            .as_deref()
                            .is_some_and(|assigned| same_identity(assigned, &identity))
                        {
                            self.assigned[other] = None;
                        }
                    }
                    if let Some(device) = find(hub, &identity) {
                        bindings.gamepad_of_type_mut(device.identity(), device.pad_type());
                    }
                    self.assigned[player] = Some(identity);
                }
            }
        }
    }

    fn reconnect_remembered(&mut self, hub: &dyn GamepadHub, bindings: &mut InputBindings) {
        for player in 0..self.players() {
            if *bindings.player_source(player) != PlayerSource::Auto {
                continue;
            }
            let Some(identity) = bindings.last_gamepad(player).map(str::to_owned) else {
                continue;
            };
            if self.is_taken(&identity, Some(player)) || bindings.pinned_player(&identity).is_some()
            {
                continue;
            }
            let Some(device) = find(hub, &identity) else {
                continue;
            };
            self.assigned[player] = Some(device.identity().to_owned());
            bindings.gamepad_of_type_mut(device.identity(), device.pad_type());
        }
    }

    /// Each Auto player without a connected pad takes the free connected pad of the highest
    /// entry (pad type or signature) of the priority list, the first plugged in among equals.
    fn assign_by_priority(&mut self, hub: &dyn GamepadHub, bindings: &mut InputBindings) {
        self.fill_by_priority(hub, bindings);
        if !bindings.priority_takes_over() {
            return;
        }
        for _ in 0..MAX_TAKE_OVERS {
            if !self.take_over_once(hub, bindings) {
                return;
            }
            // The pad that lost its place goes to the next free Auto player, if any.
            self.fill_by_priority(hub, bindings);
        }
    }

    /// Each Auto player without a connected pad takes the free connected pad of the highest
    /// entry, as [`Self::assign_by_priority`] says.
    fn fill_by_priority(&mut self, hub: &dyn GamepadHub, bindings: &mut InputBindings) {
        while let Some(player) = self.first_auto_player_without_pad(hub, bindings) {
            let priority = bindings.auto_entries();
            let best = hub
                .devices()
                .iter()
                .map(Box::as_ref)
                .filter(|device| !self.is_taken(device.identity(), None))
                .filter(|device| bindings.pinned_player(device.identity()).is_none())
                // The first entry that matches a pad takes it: that entry's rank is the pad's.
                .filter_map(|device| Some((pad_signature::rank_of(priority, device)?, device)))
                .min_by_key(|(rank, _)| *rank);
            let Some((_, device)) = best else {
                return;
            };
            self.give(bindings, player, device);
        }
    }

    /// Gives the first Auto player whose pad another connected pad outranks the best such pad,
    /// and says whether it did. The other pad is free, or held by a later Auto player, who then
    /// gets the first player's pad: player one has the best pad of the list. A pad no entry
    /// matches is outranked by any pad an entry matches; a pad a player chose itself stays with
    /// that player.
    fn take_over_once(&mut self, hub: &dyn GamepadHub, bindings: &mut InputBindings) -> bool {
        let priority = bindings.auto_entries();
        for player in 0..self.players() {
            if *bindings.player_source(player) != PlayerSource::Auto {
                continue;
            }
            let Some(current) = self.device(hub, player) else {
                // An Auto player without a pad takes the best pad of a later Auto player. When its
                // own pad was unplugged during this run (or just now), only a pad ranked lower
                // than that one moves up: back, the pad takes its place again by its rank; a pad
                // of the same rank would keep it, and the players would have swapped.
                let waited = self.waiting[player].or_else(|| {
                    self.playing[player]
                        .is_some()
                        .then_some(self.playing_rank[player])
                });
                if let Some(device) = self.best_later_pad(hub, bindings, player) {
                    let rank = pad_signature::rank_of(priority, device).unwrap_or(usize::MAX);
                    if waited.is_none_or(|waited| waited < rank) {
                        self.give(bindings, player, device);
                        return true;
                    }
                }
                continue;
            };
            if self.chose(player, current.identity()) {
                continue;
            }
            let current_rank = pad_signature::rank_of(priority, current);
            let better = hub
                .devices()
                .iter()
                .map(Box::as_ref)
                .filter(|device| bindings.pinned_player(device.identity()).is_none())
                .filter_map(|device| {
                    let holder = self.holder(device.identity());
                    let movable = match holder {
                        None => true,
                        Some(other) => {
                            other > player
                                && *bindings.player_source(other) == PlayerSource::Auto
                                && !self.chose(other, device.identity())
                        }
                    };
                    movable.then_some((pad_signature::rank_of(priority, device)?, device, holder))
                })
                .filter(|(rank, _, _)| current_rank.is_none_or(|current| *rank < current))
                .min_by_key(|(rank, _, _)| *rank);
            if let Some((_, device, holder)) = better {
                self.give(bindings, player, device);
                if let Some(other) = holder {
                    self.give(bindings, other, current);
                }
                return true;
            }
        }
        false
    }

    /// The connected pad of the highest entry held by an Auto player after `player` who did not
    /// choose it (a pad no entry matches comes last).
    fn best_later_pad<'h>(
        &self,
        hub: &'h dyn GamepadHub,
        bindings: &InputBindings,
        player: usize,
    ) -> Option<&'h dyn GamepadDevice> {
        let priority = bindings.auto_entries();
        ((player + 1)..self.players())
            .filter(|other| *bindings.player_source(*other) == PlayerSource::Auto)
            .filter_map(|other| {
                let device = self.device(hub, other)?;
                (!self.chose(other, device.identity())).then_some(device)
            })
            .min_by_key(|device| {
                pad_signature::rank_of(priority, *device).unwrap_or(usize::MAX)
            })
    }

    /// Lights each pad with a light in its player's colour, and a pad that plays nobody in the
    /// colour of none, when the player wants it; a pad that changes player changes colour.
    pub fn apply_lights(&self, hub: &mut dyn GamepadHub, bindings: &InputBindings) {
        if !bindings.pad_lights() {
            return;
        }
        // The pad each player plays, by its place in the hub (two pads of one name are told
        // apart by it: the first one plays).
        let held: [Option<usize>; PLAYER_COUNT] = std::array::from_fn(|player| {
            let identity = self.assigned_identity(player)?;
            hub.devices()
                .iter()
                .position(|device| same_identity(device.identity(), identity))
        });
        for (index, device) in hub.devices_mut().iter_mut().enumerate() {
            if !device.has_light() {
                continue;
            }
            match held.iter().position(|place| *place == Some(index)) {
                Some(player) => {
                    device.set_light(bindings.player_light(player), u32::try_from(player).ok());
                }
                None => device.set_light(bindings.free_light(), None),
            }
        }
    }

    /// Whether `player` chose the pad `identity` itself.
    fn chose(&self, player: usize, identity: &str) -> bool {
        self.chosen[player]
            .as_deref()
            .is_some_and(|chosen| same_identity(chosen, identity))
    }

    /// The player that holds the pad `identity`, connected or not.
    fn holder(&self, identity: &str) -> Option<usize> {
        (0..self.players()).find(|player| {
            self.assigned[*player]
                .as_deref()
                .is_some_and(|assigned| same_identity(assigned, identity))
        })
    }

    fn assign_active_devices(&mut self, hub: &dyn GamepadHub, bindings: &mut InputBindings) {
        let Some(mut free) = self.first_auto_player_without_pad(hub, bindings) else {
            return;
        };
        let mut active: Vec<PhysicalControl> = Vec::new();
        for device in hub.devices() {
            if self.is_taken(device.identity(), None)
                || bindings.pinned_player(device.identity()).is_some()
            {
                continue;
            }
            active.clear();
            device.collect_active_controls(&mut active);
            if active.is_empty() {
                continue;
            }
            self.give(bindings, free, device.as_ref());
            match self.first_auto_player_without_pad(hub, bindings) {
                Some(next) => free = next,
                None => return,
            }
        }
    }

    fn first_auto_player_without_pad(
        &self,
        hub: &dyn GamepadHub,
        bindings: &InputBindings,
    ) -> Option<usize> {
        (0..self.players()).find(|player| {
            *bindings.player_source(*player) == PlayerSource::Auto
                && self.device(hub, *player).is_none()
        })
    }

    /// Whether another player than `player` (any player when `None`) holds `identity`.
    fn is_taken(&self, identity: &str, player: Option<usize>) -> bool {
        (0..self.players())
            .filter(|other| Some(*other) != player)
            .any(|other| {
                self.assigned[other]
                    .as_deref()
                    .is_some_and(|assigned| same_identity(assigned, identity))
            })
    }

    /// Notes the pads that came under a player and the ones unplugged under one.
    fn follow_changes(&mut self, hub: &dyn GamepadHub, bindings: &InputBindings) {
        let priority = bindings.auto_entries();
        for player in 0..self.players() {
            let device = self.device(hub, player);
            let now = device.map(|device| device.identity().to_owned());
            let before = self.playing[player].take();
            let same = match (&before, &now) {
                (Some(before), Some(now)) => same_identity(before, now),
                (None, None) => true,
                _ => false,
            };
            if !same {
                if let Some(identity) = before.filter(|identity| find(hub, identity).is_none()) {
                    self.events.push(PadEvent::Unplugged { player, identity });
                    self.waiting[player] = Some(self.playing_rank[player]);
                }
                if let Some(device) = device {
                    self.events.push(PadEvent::Assigned {
                        player,
                        identity: device.identity().to_owned(),
                        name: device.display_name().to_owned(),
                    });
                }
            }
            if let Some(device) = device {
                self.waiting[player] = None;
                self.playing_rank[player] =
                    pad_signature::rank_of(priority, device).unwrap_or(usize::MAX);
            }
            self.playing[player] = now;
        }
        if self.events.len() > MAX_EVENTS {
            let excess = self.events.len() - MAX_EVENTS;
            self.events.drain(..excess);
        }
    }
}

fn find<'h>(hub: &'h dyn GamepadHub, identity: &str) -> Option<&'h dyn GamepadDevice> {
    hub.devices()
        .iter()
        .map(Box::as_ref)
        .find(|device| same_identity(device.identity(), identity))
}
