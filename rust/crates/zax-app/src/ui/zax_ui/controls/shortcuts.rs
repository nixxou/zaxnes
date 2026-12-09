//! The "Shortcuts" section of the Controls window, drawn (lot CONTROLLER, P5b): the pad's
//! Hotkey button, the fixed rule, the search, then the groups with a keyboard column and a pad
//! column. [`crate::ui::controls::shortcuts`] holds what it shows.

use imgui::{ItemHoveredFlags, TableColumnFlags, TableColumnSetup, TableFlags, TreeNodeFlags, Ui};
use zax_platform::input::PhysicalControl;
use zax_settings::catalogue::SettingId;
use zax_settings::values::SettingValue;

use super::capture::edit_with_shortcuts;
use super::{ACCENT, COMBO_WIDTH};
use crate::audio::UiSound;
use crate::input::hotkey::HotkeyButton;
use crate::input::key_layout::KeyLayout;
use crate::ui::controls::capture::CaptureTarget;
use crate::ui::controls::shortcuts::{self, Column, ShortcutLine};
use crate::ui::controls::ControlsModel;
use crate::ui::shortcut_table::{self, Activation, ShortcutRow, ShortcutTable};
use crate::ui::strings;
use crate::ui::zax_ui::{play, UiFrame};

/// What a row asks for, carried out once the table is drawn.
pub(super) enum Asked {
    Capture(CaptureTarget),
    ClearKeyboard(usize, usize),
    DefaultKeyboard(usize, usize),
    SetPad(usize, usize, PhysicalControl),
}

#[allow(clippy::too_many_lines)] // the groups, a table each, and what their rows ask for
pub(super) fn draw(ui: &Ui, model: &mut ControlsModel, frame: &mut UiFrame<'_>) {
    draw_hotkey(ui, frame);

    let column = shortcuts::column_in_force(
        model.shortcut_column.as_ref(),
        frame.input.pads(),
        frame.hub,
        frame.input.bindings(),
    );
    let player = shortcuts::column_player(
        &column,
        frame.input.pads(),
        frame.hub,
        frame.input.bindings(),
    );
    let tables = shortcuts::tables(
        frame.input.bindings(),
        &column,
        player,
        frame.host.zapper_ports(),
        crate::ui::controls::shortcuts::GameAccessories {
            microphone: frame.host.microphone_game(),
            pachinko: frame.host.expects_pachinko(),
            paddle: frame.host.has_paddle(),
        },
        crate::ui::controls::shortcuts::device_standard(&column, frame.hub),
    );
    let now = &tables.now;
    draw_rule(ui, now);
    ui.separator();
    draw_bar(ui, model, frame, &column);

    let groups = shortcuts::lines(&tables, &model.search);
    let can_capture_pad = column.identity.is_some()
        || !crate::ui::controls::pads_of_type(frame.hub, frame.input.bindings(), column.pad_type)
            .is_empty();
    let mut asked: Option<Asked> = None;
    // Sent here from the "Visualiser" section: the row is highlighted, its group opened and
    // scrolled to.
    let revealed = model.reveal.clone();
    let mut scroll = revealed.is_some() && model.take_reveal_scroll();
    ui.child_window("##shortcut_groups").build(|| {
        if groups.is_empty() {
            ui.text_disabled(strings::get("controls.shortcuts.nothing_found"));
        }
        for (group_index, (group, found)) in groups.iter().enumerate() {
            let holds = |line: &ShortcutLine| {
                revealed
                    .as_ref()
                    .is_some_and(|reveal| reveal.is_shortcut(&line.row.id))
            };
            let mut header = ui.tree_node_config(group.title()).flags(
                TreeNodeFlags::FRAMED
                    | TreeNodeFlags::NO_TREE_PUSH_ON_OPEN
                    | TreeNodeFlags::NO_AUTO_OPEN_ON_LOG
                    | TreeNodeFlags::DEFAULT_OPEN,
            );
            if scroll && found.iter().any(holds) {
                header = header.opened(true, imgui::Condition::Always);
            }
            if header.push().is_none() {
                continue;
            }
            let _id = ui.push_id_usize(group_index);
            let flags =
                TableFlags::ROW_BG | TableFlags::BORDERS_INNER_H | TableFlags::SIZING_STRETCH_PROP;
            let Some(_table) = ui.begin_table_with_flags("##shortcuts", 3, flags) else {
                continue;
            };
            // The same widths in every group, whatever its rows hold.
            for (name, weight) in [
                ("controls.shortcuts.shortcut", 2.0),
                ("controls.shortcuts.keyboard", 2.0),
                ("controls.shortcuts.pad", 2.4),
            ] {
                ui.table_setup_column_with(TableColumnSetup {
                    flags: TableColumnFlags::WIDTH_STRETCH,
                    init_width_or_weight: weight,
                    ..TableColumnSetup::new(strings::get(name))
                });
            }
            ui.table_headers_row();
            for (index, line) in found.iter().enumerate() {
                let _id = ui.push_id_usize(index);
                ui.table_next_row();
                if holds(line) {
                    ui.table_set_bg_color(
                        imgui::TableBgTarget::ROW_BG0,
                        crate::ui::zax_ui::controls::REVEAL_ROW,
                    );
                    if std::mem::take(&mut scroll) {
                        ui.set_scroll_here_y_with_ratio(0.5);
                    }
                }
                ui.table_next_column();
                ui.text(&line.row.name);
                if line.row.activation == Activation::Hold {
                    ui.same_line();
                    ui.text_disabled(strings::get("controls.shortcuts.held"));
                }
                ui.table_next_column();
                if let Some(request) = draw_keyboard_cell(ui, frame, line, group_index, index) {
                    asked = Some(request);
                }
                ui.table_next_column();
                if let Some(request) = draw_pad_cell(
                    ui,
                    frame,
                    line,
                    now,
                    &column,
                    can_capture_pad,
                    (group_index, index),
                ) {
                    asked = Some(request);
                }
            }
        }
    });

    if let Some(asked) = asked {
        let row = |group: usize, index: usize| {
            groups
                .get(group)
                .and_then(|(_, found)| found.get(index))
                .map(|line| line.row.clone())
        };
        carry_out(model, frame, &column, asked, row);
    }
}

/// Carries out what a row of the page asked for.
pub(super) fn carry_out(
    model: &mut ControlsModel,
    frame: &mut UiFrame<'_>,
    column: &Column,
    asked: Asked,
    row: impl Fn(usize, usize) -> Option<ShortcutRow>,
) {
    match asked {
        Asked::Capture(target) => {
            model.begin(target, frame.input.bindings(), frame.hub);
        }
        Asked::ClearKeyboard(group, index) => {
            if let Some(row) = row(group, index) {
                edit_with_shortcuts(frame, |bindings, text, _| {
                    shortcuts::clear_keyboard(&row, bindings, text);
                });
            }
        }
        Asked::DefaultKeyboard(group, index) => {
            if let Some(row) = row(group, index) {
                edit_with_shortcuts(frame, |bindings, text, _| {
                    shortcuts::default_keyboard(&row, bindings, text);
                });
            }
        }
        Asked::SetPad(group, index, control) => {
            if let Some(row) = row(group, index) {
                frame
                    .input
                    .edit(|bindings, _, _| shortcuts::set_pad(&row, bindings, column, control));
            }
        }
    }
}

/// The line above the table: the pad whose column is shown, the search, and the reset of the
/// layout.
fn draw_bar(ui: &Ui, model: &mut ControlsModel, frame: &mut UiFrame<'_>, column: &Column) {
    draw_column_choice(ui, model, frame, column);
    ui.same_line();
    ui.set_next_item_width(220.0);
    ui.input_text("##search", &mut model.search)
        .hint(strings::get("controls.shortcuts.search"))
        .build();
    ui.same_line();
    if ui.button(strings::get("controls.shortcuts.reset_layout")) {
        let pad_type = column.pad_type;
        edit_with_shortcuts(frame, |bindings, text, _| {
            shortcuts::reset_layout(bindings, text, pad_type);
        });
        frame.host.update_settings(|settings| {
            settings.set(
                SettingId::UiKeyLayout,
                SettingValue::Enum(KeyLayout::RetroArch.value()),
            );
        });
        play(frame.host, UiSound::Confirm);
    }
    if ui.is_item_hovered() {
        ui.tooltip_text(strings::get("controls.shortcuts.reset_layout.help"));
    }
}

/// The Hotkey button of the pads.
fn draw_hotkey(ui: &Ui, frame: &mut UiFrame<'_>) {
    let current = frame.input.bindings().hotkey_button();
    ui.set_next_item_width(COMBO_WIDTH);
    if let Some(_combo) = ui.begin_combo(
        strings::get("controls.shortcuts.hotkey"),
        shortcut_table::hotkey_label(current),
    ) {
        for button in HotkeyButton::ALL {
            if ui
                .selectable_config(shortcut_table::hotkey_label(button))
                .selected(button == current)
                .build()
            {
                frame
                    .input
                    .edit(|bindings, _, _| bindings.set_hotkey_button(button));
                play(frame.host, UiSound::Confirm);
            }
        }
    }
}

/// The fixed rule, and how the console menu opens as things stand.
fn draw_rule(ui: &Ui, table: &ShortcutTable) {
    ui.text_colored(ACCENT, strings::get("controls.shortcuts.rule.title"));
    ui.text_wrapped(strings::get("controls.shortcuts.rule"));
    ui.text_disabled(shortcuts::menu_rule_text(table.menu_rule));
}

pub(super) fn draw_column_choice(
    ui: &Ui,
    model: &mut ControlsModel,
    frame: &UiFrame<'_>,
    column: &Column,
) {
    let choices = shortcuts::column_choices(frame.hub, frame.input.bindings());
    let shown = choices
        .iter()
        .find(|choice| choice.column == *column)
        .map_or_else(String::new, |choice| choice.label.clone());
    ui.set_next_item_width(220.0);
    if let Some(_combo) = ui.begin_combo(strings::get("controls.shortcuts.column"), &shown) {
        for (index, choice) in choices.iter().enumerate() {
            if ui
                .selectable_config(format!("{}##column_{index}", choice.label))
                .selected(choice.column == *column)
                .build()
            {
                model.shortcut_column = Some(choice.column.clone());
            }
        }
    }
}

/// The keys of a shortcut, and its buttons.
pub(super) fn draw_keyboard_cell(
    ui: &Ui,
    frame: &UiFrame<'_>,
    line: &ShortcutLine,
    group: usize,
    index: usize,
) -> Option<Asked> {
    let row = &line.row;
    let _id = ui.push_id("keyboard");
    let mut asked = None;
    if row.keyboard.is_empty() {
        ui.text_disabled(strings::get("controls.role.none"));
    }
    for (place, binding) in row.keyboard.iter().enumerate() {
        if place > 0 {
            ui.same_line();
            ui.text_disabled("/");
            ui.same_line();
        }
        if binding.fixed {
            ui.text_disabled(format!(
                "{} {}",
                binding.text,
                strings::get("controls.shortcuts.fixed")
            ));
        } else {
            ui.text(&binding.text);
        }
    }
    if !row.keyboard_editable {
        return None;
    }
    ui.same_line();
    if ui.small_button(strings::get("controls.change")) {
        let target = match (row.menu, row.input) {
            (Some(action), _) => Some(CaptureTarget::ShortcutChord { action }),
            (None, Some(action)) => Some(CaptureTarget::ShortcutKey { action }),
            (None, None) => None,
        };
        asked = target.map(Asked::Capture);
    }
    if row.keyboard.iter().any(|binding| !binding.fixed) {
        ui.same_line();
        if ui.small_button(strings::get("controls.remove")) {
            asked = Some(Asked::ClearKeyboard(group, index));
        }
    }
    if shortcuts::keyboard_changed(row, frame.input.bindings()) {
        ui.same_line();
        if ui.small_button(strings::get("controls.default")) {
            asked = Some(Asked::DefaultKeyboard(group, index));
        }
    }
    asked
}

/// The pad controls of a shortcut, its badge when an accessory moves it, and its buttons.
pub(super) fn draw_pad_cell(
    ui: &Ui,
    frame: &UiFrame<'_>,
    line: &ShortcutLine,
    table: &ShortcutTable,
    column: &Column,
    can_capture: bool,
    (group, index): (usize, usize),
) -> Option<Asked> {
    let row = &line.row;
    let _id = ui.push_id("pad");
    let mut asked = None;
    if row.pad.is_empty() {
        ui.text_disabled(strings::get("controls.role.none"));
    }
    for (place, binding) in row.pad.iter().enumerate() {
        if place > 0 {
            ui.same_line();
            ui.text_disabled("/");
            ui.same_line();
        }
        if binding.fixed {
            ui.text_disabled(format!(
                "{} {}",
                binding.text(table.hotkey),
                strings::get("controls.shortcuts.fixed")
            ));
        } else {
            ui.text(binding.text(table.hotkey));
        }
    }
    if let Some(badge) = &line.badge {
        ui.same_line();
        ui.text_colored(ACCENT, format!("[{badge}]"));
    }
    let (true, Some(action)) = (row.pad_editable, row.input) else {
        return None;
    };
    ui.same_line();
    let disabled = ui.begin_disabled(!can_capture);
    if ui.small_button(strings::get("controls.change")) {
        asked = Some(Asked::Capture(CaptureTarget::ShortcutPad {
            action,
            pad_type: column.pad_type,
            identity: column.identity.clone(),
        }));
    }
    drop(disabled);
    if !can_capture && ui.is_item_hovered_with_flags(ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
        ui.tooltip_text(strings::get("controls.pads.none_connected"));
    }
    let bound = row.pad.iter().find(|binding| !binding.fixed);
    if bound.is_some() {
        ui.same_line();
        if ui.small_button(strings::get("controls.remove")) {
            asked = Some(Asked::SetPad(group, index, PhysicalControl::NONE));
        }
    }
    let default = shortcuts::default_pad(row, frame.input.bindings(), column.pad_type);
    if bound.map_or(PhysicalControl::NONE, |binding| binding.control) != default {
        ui.same_line();
        if ui.small_button(strings::get("controls.default")) {
            asked = Some(Asked::SetPad(group, index, default));
        }
    }
    asked
}
