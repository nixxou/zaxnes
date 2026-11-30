//! The Controls window (lot CONTROLLER, P5): one window for everything that is a control, a
//! navigation on the left and the section on the right. What each section shows and the edits
//! its buttons make are in [`crate::ui::controls`]; this file only draws.
//!
//! P5a: the overview, "This game", "Players and controllers" and "Controller buttons". The
//! accessories and the shortcuts still open their former windows from here until P5b.

use imgui::{Condition, Direction, TableFlags, TreeNodeFlags, Ui, WindowFlags};
use zax_platform::input::PadType;

use super::{centre, play, UiFrame, ZaxUi};
use crate::audio::UiSound;
use crate::emulation::game_ports::PortDevice;
use crate::input::control_capture::CaptureStep;
use crate::input::pad_model::FaceLayout;
use crate::input::port_notices;
use crate::ui::controls::{
    self, ControlsModel, ControlsSection, DeviceInputs, DeviceKind, GameView, PadScope, PadTab,
    PortCard,
};
use crate::ui::strings;

const WINDOW_SIZE: [f32; 2] = [900.0, 620.0];

/// Width of the navigation on the left.
const NAVIGATION_WIDTH: f32 = 210.0;

/// The accent of the interface (the console mode's yellow): the AUTO badge, what is retained,
/// the controls pressed in a test.
const ACCENT: [f32; 4] = [1.0, 0.835, 0.18, 1.0];

/// Width of a combo of the window.
const COMBO_WIDTH: f32 = 300.0;

/// The former windows a section still opens until P5b.
#[derive(Default)]
struct Asked {
    light_gun: bool,
    shortcuts: bool,
    key_config: bool,
}

impl ZaxUi {
    pub(super) fn draw_controls(&mut self, ui: &Ui, frame: &mut UiFrame<'_>) {
        self.follow_controls_capture(frame);
        let mut open = self.state.controls;
        let mut asked = Asked::default();
        let window = ui
            .window(strings::get("controls.title"))
            .size(WINDOW_SIZE, Condition::FirstUseEver)
            .position(
                centre(ui, WINDOW_SIZE[0], WINDOW_SIZE[1]),
                Condition::FirstUseEver,
            )
            .flags(WindowFlags::NO_COLLAPSE)
            .opened(&mut open)
            .begin();
        if let Some(_window) = window {
            let model = &mut self.controls;
            ui.child_window("##navigation")
                .size([NAVIGATION_WIDTH, 0.0])
                .border(true)
                .build(|| draw_navigation(ui, model));
            ui.same_line();
            ui.child_window("##section").size([0.0, 0.0]).build(|| {
                ui.text_colored(ACCENT, model.section.title());
                if model.section != ControlsSection::Overview {
                    ui.same_line();
                    ui.text_disabled(model.section.scope());
                }
                ui.separator();
                match model.section {
                    ControlsSection::Overview => draw_overview(ui, model),
                    ControlsSection::Game => draw_game(ui, model, frame),
                    ControlsSection::Players => draw_players(ui, model, frame),
                    ControlsSection::Pads => draw_pads(ui, model, frame),
                    ControlsSection::Accessories => {
                        ui.text_wrapped(strings::get("controls.accessories.soon"));
                        asked.light_gun = ui.button(strings::get("zapper.open"));
                    }
                    ControlsSection::Shortcuts => {
                        ui.text_wrapped(strings::get("controls.shortcuts.soon"));
                        asked.shortcuts = ui.button(strings::get("shortcuts.open"));
                        asked.key_config = ui.button(strings::get("cmd.tools.key_config"));
                    }
                }
            });
        }
        self.state.light_gun |= asked.light_gun;
        self.state.shortcuts |= asked.shortcuts;
        self.state.key_config |= asked.key_config;
        if !open {
            self.controls.close();
        }
        self.state.controls = open;
    }

    /// The capture of the window, once per frame: the devices are the capture's while it
    /// listens and until the control that ended it is released, and the control pressed is
    /// bound.
    fn follow_controls_capture(&mut self, frame: &mut UiFrame<'_>) {
        let (keyboard, hub, seconds) = (frame.keyboard, frame.hub, frame.real_seconds);
        let model = &mut self.controls;
        if model.capture().is_some() {
            let step = frame
                .input
                .edit(|bindings, _, _| model.update_capture(bindings, seconds, keyboard, hub));
            if matches!(step, Some(CaptureStep::Captured(_))) {
                play(frame.host, UiSound::Confirm);
            }
        }
        if model.holds_devices(keyboard, hub) {
            frame.input.hold_for_capture();
        }
    }
}

fn draw_navigation(ui: &Ui, model: &mut ControlsModel) {
    for section in ControlsSection::ALL {
        if ui
            .selectable_config(section.title())
            .selected(model.section == section)
            .build()
        {
            model.go_to(section);
        }
    }
}

fn draw_overview(ui: &Ui, model: &mut ControlsModel) {
    ui.text_wrapped(strings::get("controls.overview.intro"));
    ui.spacing();
    let flags = TableFlags::ROW_BG | TableFlags::BORDERS_INNER_H | TableFlags::SIZING_STRETCH_PROP;
    if let Some(_table) = ui.begin_table_with_flags("##sections", 3, flags) {
        for section in ControlsSection::DESCRIBED {
            ui.table_next_row();
            ui.table_next_column();
            if ui.button(format!("{}##{}", section.title(), section.key())) {
                model.go_to(section);
            }
            ui.table_next_column();
            ui.text_wrapped(section.summary());
            ui.table_next_column();
            ui.text_disabled(section.scope());
        }
    }
    ui.spacing();
    ui.text_colored(ACCENT, strings::get("controls.rules"));
    for (index, rule) in controls::RULES.into_iter().enumerate() {
        ui.text_wrapped(format!("{}. {}", index + 1, strings::get(rule)));
    }
}

// ------------------------------------------------------------------ this game

fn draw_game(ui: &Ui, model: &mut ControlsModel, frame: &mut UiFrame<'_>) {
    let Some(plan) = frame.host.game_port_plan() else {
        ui.text_wrapped(strings::get("controls.game.none"));
        return;
    };
    let choice = frame.host.game_ports_choice();
    let pads = [0, 1].map(|player| frame.input.assigned_pad(player).map(str::to_owned));
    let aims = port_notices::zapper_aims(
        plan.zappers(),
        frame.input.bindings(),
        &mut frame.host.zapper_aimer,
        frame.hub,
        [pads[0].as_deref(), pads[1].as_deref()],
    );
    let drivers = [0, 1].map(|port| {
        controls::port_driver(
            port,
            plan.ports[port].value,
            frame.input.bindings(),
            frame.input.pads(),
            frame.hub,
            aims[port].as_ref(),
        )
    });
    let view = controls::game_view(&plan, choice, drivers);
    if let Some(title) = frame.host.current_game_title() {
        ui.text(title);
    }

    draw_console(ui, &view, frame);
    for card in &view.cards {
        draw_port_card(ui, card, model, frame);
    }

    // The Four Score: not in this lot, and never with a Zapper.
    ui.separator();
    {
        let _disabled = ui.begin_disabled(true);
        let mut plugged = false;
        ui.checkbox(strings::get("controls.four_score"), &mut plugged);
    }
    ui.same_line();
    ui.text_disabled(&view.four_score_reason);

    if ui.collapsing_header(strings::get("controls.why"), TreeNodeFlags::empty()) {
        draw_why(ui, &view);
    }
    let disabled = ui.begin_disabled(!view.has_choice);
    if ui.button(strings::get("controls.game.reset")) {
        frame.host.reset_game_ports();
        play(frame.host, UiSound::Confirm);
    }
    drop(disabled);
}

/// The console of the game: Auto with what it gives, or the player's choice.
fn draw_console(ui: &Ui, view: &GameView, frame: &mut UiFrame<'_>) {
    let auto = strings::format(
        &strings::get("controls.console.auto"),
        &[&controls::console_name(view.console)],
    );
    let shown = view
        .console_choice
        .map_or_else(|| auto.clone(), controls::console_name);
    ui.set_next_item_width(COMBO_WIDTH);
    if let Some(_combo) = ui.begin_combo(strings::get("controls.game.console"), &shown) {
        if ui
            .selectable_config(&auto)
            .selected(view.console_choice.is_none())
            .build()
        {
            frame.host.set_game_console(None);
        }
        for console in controls::CONSOLES {
            if ui
                .selectable_config(controls::console_name(console))
                .selected(view.console_choice == Some(console))
                .build()
            {
                frame.host.set_game_console(Some(console));
            }
        }
    }
}

/// The card of one port: its device, where it comes from, who drives it.
fn draw_port_card(ui: &Ui, card: &PortCard, model: &mut ControlsModel, frame: &mut UiFrame<'_>) {
    let _id = ui.push_id_usize(card.port);
    ui.separator();
    let port = strings::format(
        &strings::get("controls.port"),
        &[&(card.port + 1).to_string()],
    );
    ui.text(&port);
    if card.automatic {
        ui.same_line();
        ui.text_colored(ACCENT, strings::get("controls.auto_badge"));
    }
    ui.set_next_item_width(COMBO_WIDTH);
    if let Some(_combo) = ui.begin_combo("##device", controls::device_name(card.device)) {
        for device in controls::PORT_DEVICES {
            if ui
                .selectable_config(controls::device_name(device))
                .selected(device == card.device)
                .build()
            {
                frame.host.set_game_port(card.port, Some(device));
                play(frame.host, UiSound::Confirm);
            }
        }
    }
    ui.text_disabled(&card.source_line);
    ui.text(strings::format(
        &strings::get("controls.game.driven_by"),
        &[&card.driver],
    ));
    if card.device != PortDevice::Nothing {
        ui.same_line();
        if ui.small_button(format!("{}##link", card.link.title())) {
            model.go_to(card.link);
        }
    }
}

/// "Why this choice": what each of the five sources says of each port, the retained one
/// marked.
fn draw_why(ui: &Ui, view: &GameView) {
    let flags = TableFlags::ROW_BG | TableFlags::BORDERS_INNER_H;
    if let Some(_table) = ui.begin_table_with_flags("##why", 3, flags) {
        ui.table_setup_column(strings::get("controls.why.source"));
        for port in 1..=2 {
            ui.table_setup_column(strings::format(
                &strings::get("controls.port"),
                &[&port.to_string()],
            ));
        }
        ui.table_headers_row();
        for row in &view.sources {
            ui.table_next_row();
            ui.table_next_column();
            ui.text(&row.name);
            if let Some(note) = &row.note {
                ui.text_disabled(note);
            }
            for port in 0..2 {
                ui.table_next_column();
                match row.ports[port] {
                    Some(device) if row.retained[port] => ui.text_colored(
                        ACCENT,
                        format!(
                            "{} ({})",
                            controls::device_name(device),
                            strings::get("controls.why.retained")
                        ),
                    ),
                    Some(device) => ui.text(controls::device_name(device)),
                    None => ui.text_disabled(strings::get("controls.why.nothing")),
                }
            }
        }
    }
}

// ------------------------------------------------------- players and devices

fn draw_players(ui: &Ui, model: &mut ControlsModel, frame: &mut UiFrame<'_>) {
    for player in 0..crate::input::input_action::PLAYER_COUNT {
        let (selected, choices) = controls::player_choices(
            frame.input.bindings(),
            frame.input.pads(),
            frame.hub,
            player,
        );
        let label = strings::format(
            &strings::get("controls.player"),
            &[&(player + 1).to_string()],
        );
        let shown = choices
            .get(selected)
            .map_or_else(String::new, |choice| choice.label.clone());
        ui.set_next_item_width(COMBO_WIDTH);
        if let Some(_combo) = ui.begin_combo(&label, &shown) {
            for (index, choice) in choices.iter().enumerate() {
                let entry = format!("{}##{index}", choice.label);
                if ui
                    .selectable_config(&entry)
                    .selected(index == selected)
                    .build()
                {
                    let source = choice.source.clone();
                    frame
                        .input
                        .edit(|bindings, _, _| controls::set_player(bindings, player, source));
                    play(frame.host, UiSound::Confirm);
                }
            }
        }
    }
    let mut keyboard = frame.input.bindings().keyboard_plays_player_one();
    if ui.checkbox(strings::get("controls.players.keyboard"), &mut keyboard) {
        frame
            .input
            .edit(|bindings, _, _| bindings.set_keyboard_plays_player_one(keyboard));
    }
    let mut pause = frame.input.bindings().pause_on_unplug();
    if ui.checkbox(strings::get("controls.players.pause"), &mut pause) {
        frame
            .input
            .edit(|bindings, _, _| bindings.set_pause_on_unplug(pause));
    }

    ui.separator();
    draw_priority(ui, frame);
    ui.separator();
    draw_devices(ui, model, frame);
}

fn draw_priority(ui: &Ui, frame: &mut UiFrame<'_>) {
    ui.text(strings::get("controls.priority"));
    ui.text_disabled(strings::get("controls.priority.help"));
    let list = controls::priority(frame.input.bindings());
    for (index, pad_type) in list.iter().enumerate() {
        let _id = ui.push_id_usize(index);
        let top = ui.begin_disabled(index == 0);
        let up = ui.arrow_button("##up", Direction::Up);
        drop(top);
        ui.same_line();
        let bottom = ui.begin_disabled(index + 1 == list.len());
        let down = ui.arrow_button("##down", Direction::Down);
        drop(bottom);
        ui.same_line();
        ui.text(format!(
            "{}. {}",
            index + 1,
            controls::pad_type_name(*pad_type)
        ));
        if up || down {
            frame
                .input
                .edit(|bindings, _, _| controls::move_priority(bindings, index, up));
        }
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
    if frame.input.bindings().has_chosen_auto_priority()
        && ui.small_button(strings::get("controls.priority.reset"))
    {
        frame
            .input
            .edit(|bindings, _, _| bindings.set_auto_priority(None));
    }
}

fn draw_devices(ui: &Ui, model: &mut ControlsModel, frame: &mut UiFrame<'_>) {
    ui.text(strings::get("controls.devices"));
    let raw = frame.host.zapper_aimer.raw_mice().devices();
    let rows = controls::device_rows(
        frame.input.bindings(),
        &DeviceInputs {
            pads: frame.input.pads(),
            hub: frame.hub,
            raw: &raw,
            zapper_ports: frame.host.zapper_ports(),
        },
    );
    let flags = TableFlags::ROW_BG | TableFlags::BORDERS_INNER_H | TableFlags::SIZING_STRETCH_PROP;
    if let Some(_table) = ui.begin_table_with_flags("##devices", 4, flags) {
        ui.table_setup_column(strings::get("controls.devices.device"));
        ui.table_setup_column(strings::get("controls.devices.type"));
        ui.table_setup_column(strings::get("controls.devices.role"));
        ui.table_setup_column("");
        ui.table_headers_row();
        for (index, row) in rows.iter().enumerate() {
            let _id = ui.push_id_usize(index);
            ui.table_next_row();
            ui.table_next_column();
            ui.text(&row.name);
            ui.table_next_column();
            ui.text(&row.type_name);
            ui.table_next_column();
            ui.text(row.role_line());
            ui.table_next_column();
            let tested = model.is_tested(row.kind, &row.id);
            let label = strings::get(if tested {
                "controls.test.stop"
            } else {
                "controls.test"
            });
            if ui.small_button(&label) {
                model.toggle_test(row.kind, &row.id);
            }
        }
    }
    let Some((kind, id)) = model.tested.clone() else {
        return;
    };
    let Some(row) = rows.iter().find(|row| row.kind == kind && row.id == id) else {
        // Unplugged during its test.
        model.tested = None;
        return;
    };
    let pressed = match kind {
        DeviceKind::Keyboard => frame
            .keyboard
            .map_or_else(Vec::new, controls::pressed_on_keyboard),
        DeviceKind::Pad => controls::pressed_on_pad(frame.hub, &id),
        DeviceKind::RawMouse => {
            controls::raw_button_names(frame.host.zapper_aimer.raw_mice().buttons(&id).unwrap_or(0))
        }
    };
    ui.text(strings::format(
        &strings::get("controls.test.of"),
        &[&row.name],
    ));
    ui.same_line();
    if pressed.is_empty() {
        ui.text_disabled(strings::get("controls.test.nothing"));
    } else {
        ui.text_colored(ACCENT, pressed.join("   "));
    }
}

// ------------------------------------------------------------------ pad keys

fn draw_pads(ui: &Ui, model: &mut ControlsModel, frame: &mut UiFrame<'_>) {
    model.follow_pads(frame.hub);
    if let Some(_bar) = ui.tab_bar("##pad_types") {
        for tab in PadTab::ALL {
            if let Some(_item) = ui.tab_item(tab.title()) {
                model.select_tab(tab);
                match tab {
                    PadTab::Keyboard => draw_keyboard_choice(ui, model),
                    PadTab::Type(pad_type) => draw_type_settings(ui, model, frame, pad_type),
                }
                draw_nes_table(ui, model, frame);
                draw_pad_buttons(ui, model, frame);
                ui.spacing();
                ui.text_disabled(strings::get("controls.pads.note"));
            }
        }
    }
}

fn player_name(player: usize) -> String {
    strings::format(
        &strings::get("controls.player"),
        &[&(player + 1).to_string()],
    )
}

fn draw_keyboard_choice(ui: &Ui, model: &mut ControlsModel) {
    ui.set_next_item_width(COMBO_WIDTH);
    let label = strings::get("controls.pads.keyboard_set");
    if let Some(_combo) = ui.begin_combo(&label, player_name(model.keyboard_player)) {
        for player in 0..crate::input::input_action::PLAYER_COUNT {
            if ui
                .selectable_config(player_name(player))
                .selected(player == model.keyboard_player)
                .build()
            {
                model.keyboard_player = player;
                model.cancel_capture();
            }
        }
    }
}

fn draw_type_settings(
    ui: &Ui,
    model: &mut ControlsModel,
    frame: &mut UiFrame<'_>,
    pad_type: PadType,
) {
    // Settings for: every pad of the type, or one connected pad of it (its exceptions).
    let pads = controls::pads_of_type(frame.hub, pad_type);
    let every = strings::get("controls.pads.every");
    let this_pad = |name: &str| strings::format(&strings::get("controls.pads.this_pad"), &[name]);
    let shown = match &model.scope {
        PadScope::EveryPad => every.clone(),
        PadScope::Pad(identity) => pads
            .iter()
            .find(|(candidate, _)| candidate.eq_ignore_ascii_case(identity))
            .map_or_else(|| this_pad(identity), |(_, name)| this_pad(name)),
    };
    ui.set_next_item_width(COMBO_WIDTH);
    if let Some(_combo) = ui.begin_combo(strings::get("controls.pads.settings_for"), &shown) {
        if ui
            .selectable_config(&every)
            .selected(model.scope == PadScope::EveryPad)
            .build()
        {
            model.select_scope(PadScope::EveryPad);
        }
        for (index, (identity, name)) in pads.iter().enumerate() {
            let scope = PadScope::Pad(identity.clone());
            if ui
                .selectable_config(format!("{}##pad_{index}", this_pad(name)))
                .selected(model.scope == scope)
                .build()
            {
                model.select_scope(scope);
            }
        }
    }
    if pads.is_empty() {
        ui.same_line();
        ui.text_disabled(strings::get("controls.pads.none_connected"));
    }

    // The face layout and the left stick belong to the type.
    let of_type = model.scope == PadScope::EveryPad;
    let disabled = ui.begin_disabled(!of_type || !pad_type.is_standard());
    let layout = frame.input.bindings().face_layout(pad_type);
    ui.set_next_item_width(COMBO_WIDTH);
    if let Some(_combo) = ui.begin_combo(
        strings::get("controls.pads.layout"),
        controls::face_layout_name(layout),
    ) {
        for choice in [FaceLayout::ByPosition, FaceLayout::ByLabel] {
            if ui
                .selectable_config(controls::face_layout_name(choice))
                .selected(choice == layout)
                .build()
            {
                frame
                    .input
                    .edit(|bindings, _, _| bindings.set_face_layout(pad_type, choice));
                play(frame.host, UiSound::Confirm);
            }
        }
    }
    let mut left_stick = frame.input.bindings().left_stick_dpad(pad_type);
    if ui.checkbox(strings::get("controls.pads.left_stick"), &mut left_stick) {
        frame
            .input
            .edit(|bindings, _, _| bindings.set_left_stick_dpad(pad_type, left_stick));
    }
    drop(disabled);
}

fn draw_nes_table(ui: &Ui, model: &mut ControlsModel, frame: &mut UiFrame<'_>) {
    let rows = controls::nes_rows(
        frame.input.bindings(),
        model.tab(),
        &model.scope,
        model.keyboard_player,
    );
    let can_capture = model.capture_device(frame.hub).is_some();
    let capturing = model
        .capture()
        .map(|capture| (capture.action, capture.seconds_left()));
    let flags = TableFlags::ROW_BG | TableFlags::BORDERS_INNER_H | TableFlags::SIZING_STRETCH_PROP;
    let Some(_table) = ui.begin_table_with_flags("##nes_buttons", 3, flags) else {
        return;
    };
    ui.table_setup_column(strings::get("controls.pads.button"));
    ui.table_setup_column(strings::get("controls.pads.control"));
    ui.table_setup_column("");
    ui.table_headers_row();
    for (index, row) in rows.iter().enumerate() {
        let _id = ui.push_id_usize(index);
        ui.table_next_row();
        ui.table_next_column();
        ui.text(&row.name);
        ui.table_next_column();
        match capturing {
            Some((action, seconds)) if action == row.action => ui.text_colored(
                ACCENT,
                strings::format(
                    &strings::get("controls.capture.press"),
                    &[&seconds.to_string()],
                ),
            ),
            _ => {
                ui.text(&row.label);
                if row.exception {
                    ui.same_line();
                    ui.text_colored(ACCENT, strings::get("controls.pads.exception"));
                }
            }
        }
        ui.table_next_column();
        // One capture at a time; a pad type no connected pad has cannot be pressed.
        let disabled = ui.begin_disabled(!can_capture || capturing.is_some());
        if ui.small_button(strings::get("controls.change")) {
            model.begin_capture(row.action, frame.hub);
        }
        drop(disabled);
        if !can_capture
            && ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED)
        {
            ui.tooltip_text(strings::get("controls.pads.none_connected"));
        }
    }
}

fn draw_pad_buttons(ui: &Ui, model: &mut ControlsModel, frame: &mut UiFrame<'_>) {
    let tab = model.tab();
    if model.capture().is_some() {
        if ui.button(strings::get("controls.capture.cancel")) {
            model.cancel_capture();
        }
        return;
    }
    // Copy from another type: the types that number their controls the same way.
    if let (PadTab::Type(pad_type), PadScope::EveryPad) = (tab, &model.scope) {
        let sources = controls::copy_sources(pad_type);
        let disabled = ui.begin_disabled(sources.is_empty());
        if ui.button(strings::get("controls.pads.copy")) {
            ui.open_popup("##copy_from");
        }
        drop(disabled);
        ui.popup("##copy_from", || {
            for source in &sources {
                if ui
                    .selectable_config(controls::pad_type_name(*source))
                    .build()
                {
                    let from = *source;
                    frame
                        .input
                        .edit(|bindings, _, _| controls::copy_type(bindings, pad_type, from));
                    play(frame.host, UiSound::Confirm);
                }
            }
        });
        ui.same_line();
    }
    let label = strings::get(match (&tab, &model.scope) {
        (PadTab::Type(_), PadScope::Pad(_)) => "controls.pads.clear_exceptions",
        _ => "controls.pads.reset",
    });
    if ui.button(&label) {
        let (scope, player) = (model.scope.clone(), model.keyboard_player);
        frame
            .input
            .edit(|bindings, _, _| controls::reset_tab(bindings, tab, &scope, player));
        play(frame.host, UiSound::Confirm);
    }
}
