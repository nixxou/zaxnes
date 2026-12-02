//! The priority list with its pad signatures and the "Advanced" area that makes them (lot
//! CONTROLLER), in the "Players and controllers" section of the Controls window. What is shown
//! and the edits are in [`crate::ui::controls::signatures`]; this file only draws.

use imgui::{Direction, TableColumnFlags, TableColumnSetup, TableFlags, TreeNodeFlags, Ui};
use zax_platform::input::xinput_ids::SUB_TYPES;

use super::{UiFrame, ACCENT, COMBO_WIDTH};
use crate::input::pad_signature::{GuidMatch, PriorityEntry};
use crate::ui::controls::signatures::{self, IdField, SignatureDraft};
use crate::ui::controls::{self, ControlsModel};
use crate::ui::strings;

/// The colour of the "never reached" warning.
const WARNING: [f32; 4] = [1.0, 0.55, 0.3, 1.0];

/// Width of the box of a USB id.
const ID_WIDTH: f32 = 70.0;

/// What a button of the list asked for.
enum ListEdit {
    Move(usize, bool),
    Edit(usize),
    Delete(usize),
}

/// The priority list: pad types and signatures, top first, with the arrows, the warning of an
/// entry never reached, and "Edit" and "Delete" on a signature.
pub(super) fn draw_priority(ui: &Ui, model: &mut ControlsModel, frame: &mut UiFrame<'_>) {
    ui.text(strings::get("controls.priority"));
    ui.text_disabled(strings::get("controls.priority.help"));
    let rows = signatures::priority_rows(frame.input.bindings());
    let mut edit = None;
    for (index, row) in rows.iter().enumerate() {
        let _id = ui.push_id_usize(index);
        let top = ui.begin_disabled(index == 0);
        let up = ui.arrow_button("##up", Direction::Up);
        drop(top);
        ui.same_line();
        let bottom = ui.begin_disabled(index + 1 == rows.len());
        let down = ui.arrow_button("##down", Direction::Down);
        drop(bottom);
        ui.same_line();
        ui.text(format!("{}. {}", index + 1, row.label));
        if up || down {
            edit = Some(ListEdit::Move(index, up));
        }
        if row.signature {
            ui.same_line();
            if ui.small_button(strings::get("controls.signature.edit")) {
                edit = Some(ListEdit::Edit(index));
            }
            ui.same_line();
            if ui.small_button(strings::get("controls.signature.delete")) {
                edit = Some(ListEdit::Delete(index));
            }
            ui.indent();
            ui.text_disabled(&row.detail);
            ui.unindent();
        }
        if let Some(warning) = &row.warning {
            ui.indent();
            ui.text_colored(WARNING, warning);
            ui.unindent();
        }
    }
    match edit {
        Some(ListEdit::Move(index, up)) => {
            // The draft of a signature being edited follows its rank no more: it is given up.
            model.signature = None;
            frame
                .input
                .edit(|bindings, _, _| signatures::move_entry(bindings, index, up));
        }
        Some(ListEdit::Edit(index)) => {
            model.signature = frame
                .input
                .bindings()
                .auto_entries()
                .get(index)
                .and_then(PriorityEntry::signature)
                .map(|signature| SignatureDraft::from_signature(index, signature));
        }
        Some(ListEdit::Delete(index)) => {
            model.signature = None;
            frame
                .input
                .edit(|bindings, _, _| signatures::delete_signature(bindings, index));
        }
        None => {}
    }
    let outside: Vec<String> = controls::outside_priority(frame.input.bindings())
        .into_iter()
        .map(controls::pad_type_name)
        .collect();
    if !outside.is_empty() {
        ui.text_disabled(strings::format(
            &strings::get("controls.priority.outside"),
            &[&outside.join(", ")],
        ));
    }
    let mut take_over = frame.input.bindings().priority_takes_over();
    if ui.checkbox(strings::get("controls.priority.take_over"), &mut take_over) {
        frame
            .input
            .edit(|bindings, _, _| bindings.set_priority_takes_over(take_over));
    }
    if ui.is_item_hovered() {
        ui.tooltip_text(strings::get("controls.priority.take_over.help"));
    }
    if signatures::can_reset_priority(frame.input.bindings())
        && ui.small_button(strings::get("controls.priority.reset"))
    {
        model.signature = None;
        frame
            .input
            .edit(|bindings, _, _| signatures::reset_priority(bindings));
    }
    draw_advanced(ui, model, frame);
}

/// The "Advanced" area: a signature made from a detected pad, and the draft being created or
/// edited.
fn draw_advanced(ui: &Ui, model: &mut ControlsModel, frame: &mut UiFrame<'_>) {
    // Open from the start for who has signatures; closed for the others, who do not need it.
    let has_signatures = frame
        .input
        .bindings()
        .auto_entries()
        .iter()
        .any(|entry| entry.signature().is_some());
    let flags = if has_signatures {
        TreeNodeFlags::DEFAULT_OPEN
    } else {
        TreeNodeFlags::empty()
    };
    if ui.collapsing_header(strings::get("controls.signature.advanced"), flags) {
        draw_detected(ui, model, frame);
    }
    // The draft shows whether or not the area is open: "Edit" in the list must show it.
    let mut close = false;
    if let Some(draft) = model.signature.as_mut() {
        ui.separator();
        close = draw_draft(ui, draft, frame);
    }
    if close {
        model.signature = None;
    }
}

/// What the area holds: what a signature is, the detected pads, what the system says of the
/// one chosen and the button that makes a signature from it.
fn draw_detected(ui: &Ui, model: &mut ControlsModel, frame: &UiFrame<'_>) {
    ui.text_wrapped(strings::get("controls.signature.help"));
    let pads = signatures::detected_pads(frame.hub);
    if pads.is_empty() {
        ui.text_disabled(strings::get("controls.signature.none_detected"));
    } else {
        model.signature_pad = model.signature_pad.min(pads.len() - 1);
        let shown = pads
            .get(model.signature_pad)
            .map_or_else(String::new, |pad| pad.label.clone());
        ui.set_next_item_width(COMBO_WIDTH);
        if let Some(_combo) = ui.begin_combo(strings::get("controls.signature.device"), &shown) {
            for (index, pad) in pads.iter().enumerate() {
                let entry = format!("{}##{index}", pad.label);
                if ui
                    .selectable_config(&entry)
                    .selected(index == model.signature_pad)
                    .build()
                {
                    model.signature_pad = index;
                }
            }
        }
        ui.same_line();
        if ui.button(strings::get("controls.signature.create")) {
            model.signature = pads
                .get(model.signature_pad)
                .map(|pad| SignatureDraft::from_facts(&pad.facts));
        }
        // Without a draft, what the system says of the pad chosen is shown on its own.
        if model.signature.is_none() {
            if let Some(pad) = pads.get(model.signature_pad) {
                draw_facts(ui, &signatures::fact_lines(&pad.facts));
            }
        }
    }
}

fn draw_facts(ui: &Ui, lines: &[(String, String)]) {
    let flags = TableFlags::ROW_BG | TableFlags::SIZING_FIXED_FIT;
    if let Some(_table) = ui.begin_table_with_flags("##facts", 2, flags) {
        ui.table_setup_column_with(TableColumnSetup {
            flags: TableColumnFlags::WIDTH_FIXED,
            ..TableColumnSetup::new("")
        });
        ui.table_setup_column_with(TableColumnSetup {
            flags: TableColumnFlags::WIDTH_STRETCH,
            ..TableColumnSetup::new("")
        });
        for (label, value) in lines {
            ui.table_next_row();
            ui.table_next_column();
            ui.text_disabled(label);
            ui.table_next_column();
            ui.text_wrapped(value);
        }
    }
}

fn id_row(ui: &Ui, key: &str, field: &mut IdField) {
    let _id = ui.push_id(key);
    ui.checkbox(strings::get(key), &mut field.on);
    ui.same_line();
    ui.set_next_item_width(ID_WIDTH);
    ui.input_text("##id", &mut field.text)
        .chars_hexadecimal(true)
        .build();
}

/// The draft: the facts of the pad it is made from, its name, its criteria, the connected pads
/// it matches now, and its buttons. Whether it is over (kept or given up).
fn draw_draft(ui: &Ui, draft: &mut SignatureDraft, frame: &mut UiFrame<'_>) -> bool {
    let title = match (&draft.facts, draft.editing) {
        (Some(facts), None) => strings::format(
            &strings::get("controls.signature.new_title"),
            &[&facts.name],
        ),
        _ => strings::get("controls.signature.edit_title"),
    };
    ui.text_colored(ACCENT, title);
    if let Some(facts) = &draft.facts {
        ui.text_disabled(strings::get("controls.signature.facts"));
        draw_facts(ui, &signatures::fact_lines(facts));
    }
    ui.set_next_item_width(COMBO_WIDTH);
    ui.input_text(strings::get("controls.signature.name"), &mut draft.name)
        .build();
    draw_criteria(ui, draft);

    // The live preview, or why the draft cannot be kept.
    let problem = draft.signature().err();
    if let Some(problem) = &problem {
        ui.text_colored(WARNING, problem.message());
    } else {
        let matched = draft.matched(frame.hub);
        if matched.is_empty() {
            ui.text_disabled(strings::get("controls.signature.matches_none"));
        } else {
            ui.text_colored(
                ACCENT,
                strings::format(
                    &strings::get("controls.signature.matches"),
                    &[&matched.join(", ")],
                ),
            );
        }
    }
    let mut over = false;
    let disabled = ui.begin_disabled(problem.is_some());
    let save = strings::get(if draft.editing.is_some() {
        "controls.signature.save_edit"
    } else {
        "controls.signature.save"
    });
    if ui.button(&save) {
        let kept = draft.clone();
        let mut saved = false;
        frame
            .input
            .edit(|bindings, _, _| saved = kept.save(bindings).is_ok());
        over = saved;
    }
    drop(disabled);
    ui.same_line();
    if ui.button(strings::get("controls.signature.cancel")) {
        over = true;
    }
    over
}

/// The criteria of the draft: a tick and a value each.
fn draw_criteria(ui: &Ui, draft: &mut SignatureDraft) {
    ui.text_disabled(strings::get("controls.signature.criteria"));
    id_row(ui, "controls.criterion.sdl_vendor", &mut draft.sdl_vendor);
    id_row(ui, "controls.criterion.sdl_product", &mut draft.sdl_product);
    id_row(
        ui,
        "controls.criterion.sdl_revision",
        &mut draft.sdl_revision,
    );
    ui.checkbox(strings::get("controls.criterion.name"), &mut draft.name_on);
    ui.same_line();
    ui.set_next_item_width(COMBO_WIDTH);
    ui.input_text("##name_contains", &mut draft.name_contains)
        .build();
    ui.checkbox(strings::get("controls.criterion.guid"), &mut draft.guid_on);
    ui.same_line();
    let mode_name = |mode: GuidMatch| {
        strings::get(match mode {
            GuidMatch::Equals => "controls.criterion.guid.equals",
            GuidMatch::Contains => "controls.criterion.guid.contains",
        })
    };
    ui.set_next_item_width(110.0);
    if let Some(_combo) = ui.begin_combo("##guid_mode", mode_name(draft.guid_mode)) {
        for mode in [GuidMatch::Equals, GuidMatch::Contains] {
            if ui
                .selectable_config(mode_name(mode))
                .selected(mode == draft.guid_mode)
                .build()
            {
                draft.guid_mode = mode;
            }
        }
    }
    ui.same_line();
    ui.set_next_item_width(COMBO_WIDTH);
    ui.input_text("##guid", &mut draft.guid).build();
    id_row(
        ui,
        "controls.criterion.xinput_vendor",
        &mut draft.xinput_vendor,
    );
    id_row(
        ui,
        "controls.criterion.xinput_product",
        &mut draft.xinput_product,
    );
    ui.checkbox(
        strings::get("controls.criterion.sub_type"),
        &mut draft.sub_type_on,
    );
    ui.same_line();
    ui.set_next_item_width(160.0);
    if let Some(_combo) = ui.begin_combo("##sub_type", signatures::sub_type_text(draft.sub_type)) {
        for (sub_type, name) in SUB_TYPES {
            if ui
                .selectable_config(name)
                .selected(sub_type == draft.sub_type)
                .build()
            {
                draft.sub_type = sub_type;
            }
        }
    }
    ui.checkbox(
        strings::get("controls.criterion.virtual"),
        &mut draft.virtual_on,
    );
    ui.same_line();
    for (value, key) in [(true, "controls.fact.yes"), (false, "controls.fact.no")] {
        if ui.radio_button_bool(strings::get(key), draft.is_virtual == value) {
            draft.is_virtual = value;
        }
        ui.same_line();
    }
    ui.new_line();
}
