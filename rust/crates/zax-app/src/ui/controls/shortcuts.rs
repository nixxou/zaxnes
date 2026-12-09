//! The "Shortcuts" section of the Controls window as data (lot CONTROLLER, P5b): the table of
//! [`shortcut_table`] group by group with its search, the pad whose column is shown, the badge
//! of the shortcuts an accessory moves to Hotkey + control, and the edits of its buttons.
//! Nothing here draws.

use zax_platform::input::{GamepadHub, PadType, PhysicalControl};

use super::{pad_type_name, pads_of_type, PadTab};
use crate::input::default_bindings;
use crate::input::gamepad_assignment::GamepadAssignment;
use crate::input::hotkey::MenuRule;
use crate::input::input_action::PLAYER_COUNT;
use crate::input::key_layout::KeyLayout;
use crate::input::InputBindings;
use crate::ui::menu_shortcuts;
use crate::ui::shortcut_table::{
    self, PadColumn, ShortcutGroup, ShortcutRow, ShortcutTable, INPUT_SHORTCUTS,
};
use crate::ui::strings;

fn text(key: &str) -> String {
    strings::get(key)
}

fn text_with(key: &str, args: &[&str]) -> String {
    strings::format(&strings::get(key), args)
}

/// The pad whose column the page shows: every pad of a type, or one pad.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Column {
    /// The type.
    pub pad_type: PadType,
    /// One pad of it, by its identity; none for every pad of the type.
    pub identity: Option<String>,
}

/// One choice of the column combo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ColumnChoice {
    /// What choosing it shows.
    pub column: Column,
    /// The line shown.
    pub label: String,
}

/// The choices of the column combo: each pad type, each connected pad after its type.
#[must_use]
pub fn column_choices(hub: &dyn GamepadHub, bindings: &InputBindings) -> Vec<ColumnChoice> {
    let mut choices = Vec::new();
    for pad_type in PadTab::ALL.into_iter().filter_map(PadTab::pad_type) {
        choices.push(ColumnChoice {
            column: Column {
                pad_type,
                identity: None,
            },
            label: pad_type_name(pad_type),
        });
        for (identity, name) in pads_of_type(hub, bindings, pad_type) {
            choices.push(ColumnChoice {
                column: Column {
                    pad_type,
                    identity: Some(identity),
                },
                label: text_with("controls.pads.this_pad", &[&name]),
            });
        }
    }
    choices
}

/// The column shown before any choice: the type of the pad that plays player one, the first
/// type of the window without one.
#[must_use]
pub fn default_column(
    pads: &GamepadAssignment,
    hub: &dyn GamepadHub,
    bindings: &InputBindings,
) -> Column {
    let pad_type = (0..PLAYER_COUNT)
        .find_map(|player| pads.device(hub, player))
        .map_or(PadType::Xbox, |device| super::kept_type(bindings, device));
    Column {
        pad_type,
        identity: None,
    }
}

/// The column in force: `chosen`, unless its pad is gone, in which case its type's.
#[must_use]
pub fn column_in_force(
    chosen: Option<&Column>,
    pads: &GamepadAssignment,
    hub: &dyn GamepadHub,
    bindings: &InputBindings,
) -> Column {
    let Some(chosen) = chosen else {
        return default_column(pads, hub, bindings);
    };
    let there = chosen.identity.as_ref().is_none_or(|identity| {
        pads_of_type(hub, bindings, chosen.pad_type)
            .iter()
            .any(|(candidate, _)| candidate.eq_ignore_ascii_case(identity))
    });
    Column {
        pad_type: chosen.pad_type,
        identity: chosen.identity.clone().filter(|_| there),
    }
}

/// The player the pads of `column` play: its pad's, or the first player whose pad is of its
/// type.
#[must_use]
pub fn column_player(
    column: &Column,
    pads: &GamepadAssignment,
    hub: &dyn GamepadHub,
    bindings: &InputBindings,
) -> Option<usize> {
    match &column.identity {
        Some(identity) => pads.player_of(hub, identity),
        None => (0..PLAYER_COUNT).find(|player| {
            pads.device(hub, *player)
                .is_some_and(|device| super::kept_type(bindings, device) == column.pad_type)
        }),
    }
}

/// The tables the page reads: the shortcuts as they are now, and as they are in the games of
/// each accessory, for the badge.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShortcutTables {
    /// As they are now: the Zappers and accessories of the game in play.
    pub now: ShortcutTable,
    /// In a game with a Zapper on port 2.
    pub with_zapper: ShortcutTable,
    /// Lot MIC: in a game that reads the microphone.
    pub with_microphone: ShortcutTable,
    /// In a game made for the pachinko controller.
    pub with_pachinko: ShortcutTable,
    /// In a game with the Arkanoid paddle.
    pub with_paddle: ShortcutTable,
}

/// Which accessories of the game in play take pad controls besides its Zappers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct GameAccessories {
    /// It reads the Famicom's microphone.
    pub microphone: bool,
    /// It is made for the pachinko controller.
    pub pachinko: bool,
    /// It has the Arkanoid paddle.
    pub paddle: bool,
}

/// Whether the pad of `column`, when it is one connected pad, has a mapping, which gives it
/// the console's fixed buttons; none for a type's column.
#[must_use]
pub fn device_standard(column: &Column, hub: &dyn GamepadHub) -> Option<bool> {
    let identity = column.identity.as_deref()?;
    hub.devices()
        .iter()
        .find(|device| device.identity().eq_ignore_ascii_case(identity))
        .map(|device| device.is_standard())
}

/// The tables of the page ([`ShortcutTables`]); `device_standard` from [`device_standard`].
#[must_use]
pub fn tables(
    bindings: &InputBindings,
    column: &Column,
    player: Option<usize>,
    zapper_ports: [bool; 2],
    accessories: GameAccessories,
    device_standard: Option<bool>,
) -> ShortcutTables {
    let pad =
        |player: Option<usize>, zapper_ports: [bool; 2], accessories: GameAccessories| PadColumn {
            pad_type: column.pad_type,
            identity: column.identity.as_deref(),
            player,
            zapper_ports,
            microphone: accessories.microphone,
            pachinko: accessories.pachinko,
            paddle: accessories.paddle,
            device_standard,
        };
    let none = GameAccessories::default();
    // Without a player the pad is taken to be player one's, as a new pad would be.
    let first = player.or(Some(0));
    let microphone = GameAccessories {
        microphone: true,
        ..none
    };
    let pachinko = GameAccessories {
        pachinko: true,
        ..none
    };
    let paddle = GameAccessories {
        paddle: true,
        ..none
    };
    ShortcutTables {
        now: shortcut_table::table(bindings, Some(&pad(player, zapper_ports, accessories))),
        with_zapper: shortcut_table::table(bindings, Some(&pad(first, [false, true], none))),
        with_microphone: shortcut_table::table(
            bindings,
            Some(&pad(first, [false, false], microphone)),
        ),
        with_pachinko: shortcut_table::table(bindings, Some(&pad(first, [false, false], pachinko))),
        with_paddle: shortcut_table::table(bindings, Some(&pad(first, [false, false], paddle))),
    }
}

/// Lot MIC: the row of the microphone's held action in `column`, as it is in the game in play.
#[must_use]
pub fn microphone_row(
    bindings: &InputBindings,
    column: &Column,
    player: Option<usize>,
) -> ShortcutRow {
    shortcut_table::microphone_row(
        bindings,
        Some(&PadColumn {
            pad_type: column.pad_type,
            identity: column.identity.as_deref(),
            player,
            zapper_ports: [false, false],
            microphone: false,
            pachinko: false,
            paddle: false,
            device_standard: None,
        }),
    )
}

/// One shortcut of the page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShortcutLine {
    /// The shortcut.
    pub row: ShortcutRow,
    /// The badge of a shortcut an accessory moves: "Guide + R2 in this game", "Guide + R2 in
    /// Zapper games", "Guide + L3 in microphone games".
    pub badge: Option<String>,
}

fn badge_of(row: &ShortcutRow, tables: &ShortcutTables) -> Option<String> {
    let spelled = |row: &ShortcutRow, table: &ShortcutTable| {
        row.pad
            .iter()
            .find(|binding| binding.moved)
            .map(|binding| binding.text(table.hotkey))
    };
    if let Some(combination) = spelled(row, &tables.now) {
        return Some(text_with("controls.shortcuts.badge.game", &[&combination]));
    }
    let in_games = |table: &ShortcutTable, key: &str| {
        table
            .row(&row.id)
            .and_then(|row| spelled(row, table))
            .map(|combination| text_with(key, &[&combination]))
    };
    in_games(&tables.with_zapper, "controls.shortcuts.badge.zapper")
        .or_else(|| {
            in_games(
                &tables.with_microphone,
                "controls.shortcuts.badge.microphone",
            )
        })
        .or_else(|| in_games(&tables.with_pachinko, "controls.shortcuts.badge.pachinko"))
        .or_else(|| in_games(&tables.with_paddle, "controls.shortcuts.badge.paddle"))
}

/// The page: the groups in their order, each with the shortcuts the search `query` finds (a
/// group it finds nothing in is left out).
#[must_use]
pub fn lines(tables: &ShortcutTables, query: &str) -> Vec<(ShortcutGroup, Vec<ShortcutLine>)> {
    let now = &tables.now;
    ShortcutGroup::ALL
        .into_iter()
        .map(|group| {
            let found = now
                .group(group)
                .filter(|row| row.matches(query, now.hotkey))
                .map(|row| ShortcutLine {
                    row: row.clone(),
                    badge: badge_of(row, tables),
                })
                .collect::<Vec<_>>();
            (group, found)
        })
        .filter(|(_, found)| !found.is_empty())
        .collect()
}

/// How the console menu opens on Guide as things stand, in one line.
#[must_use]
pub fn menu_rule_text(rule: MenuRule) -> String {
    text(match rule {
        MenuRule::OnPress => "controls.shortcuts.menu.press",
        MenuRule::OnRelease => "controls.shortcuts.menu.release",
        MenuRule::DoublePress => "controls.shortcuts.menu.double",
    })
}

/// "None" on the keyboard side of `row`: the shortcut has no key left (`shortcuts` is the text
/// of `ui.shortcuts`).
pub fn clear_keyboard(row: &ShortcutRow, bindings: &mut InputBindings, shortcuts: &mut String) {
    if let Some(action) = row.menu {
        *shortcuts = menu_shortcuts::with_binding(shortcuts, action, &[]);
    }
    if let Some(action) = row.input {
        bindings
            .keyboard_mut(0)
            .set_action(action, PhysicalControl::NONE);
    }
}

/// "Default" on the keyboard side of `row`: its keys of the layout in force.
pub fn default_keyboard(row: &ShortcutRow, bindings: &mut InputBindings, shortcuts: &mut String) {
    if let Some(action) = row.menu {
        *shortcuts = menu_shortcuts::without_binding(shortcuts, action);
    }
    if let Some(action) = row.input {
        let key = default_key(crate::input::key_layout::layout(), action);
        bindings.keyboard_mut(0).set_action(action, key);
    }
}

fn default_key(layout: KeyLayout, action: crate::input::InputAction) -> PhysicalControl {
    default_bindings::player_one_keyboard(layout)
        .iter()
        .find(|(candidate, _)| *candidate == action)
        .map_or(PhysicalControl::NONE, |(_, key)| {
            PhysicalControl::key(key.code())
        })
}

/// Whether the keyboard side of `row` is not what the layout in force gives it.
#[must_use]
pub fn keyboard_changed(row: &ShortcutRow, bindings: &InputBindings) -> bool {
    row.menu.is_some_and(menu_shortcuts::is_rebound)
        || row.input.is_some_and(|action| {
            bindings.keyboard(0).get_action(action)
                != default_key(crate::input::key_layout::layout(), action)
        })
}

/// Binds the pad control of the shortcut `row` in `column` (an unbound control clears it).
pub fn set_pad(
    row: &ShortcutRow,
    bindings: &mut InputBindings,
    column: &Column,
    control: PhysicalControl,
) {
    let Some(action) = row.input else {
        return;
    };
    match &column.identity {
        Some(identity) => {
            bindings
                .gamepad_of_type_mut(identity, column.pad_type)
                .set_action(action, control);
        }
        None => {
            bindings.edit_type_set(column.pad_type, |set| set.set_action(action, control));
        }
    }
}

/// The pad control the shortcut `row` has by default on the pads of `pad_type`.
#[must_use]
pub fn default_pad(
    row: &ShortcutRow,
    bindings: &InputBindings,
    pad_type: PadType,
) -> PhysicalControl {
    row.input.map_or(PhysicalControl::NONE, |action| {
        bindings.default_type_set(pad_type).get_action(action)
    })
}

/// "Default RetroArch layout": every keyboard shortcut back on the keys of the `RetroArch`
/// layout (the menu shortcuts, and the shortcuts of player one's keyboard set), and the pad
/// shortcuts of the pads of `pad_type` back on their defaults. The NES buttons are left alone.
pub fn reset_layout(bindings: &mut InputBindings, shortcuts: &mut String, pad_type: PadType) {
    shortcuts.clear();
    for (action, _, _) in INPUT_SHORTCUTS {
        let key = default_key(KeyLayout::RetroArch, action);
        bindings.keyboard_mut(0).set_action(action, key);
    }
    let defaults = bindings.default_type_set(pad_type);
    bindings.edit_type_set(pad_type, |set| {
        for (action, _, _) in INPUT_SHORTCUTS {
            set.set_action(action, defaults.get_action(action));
        }
    });
}
