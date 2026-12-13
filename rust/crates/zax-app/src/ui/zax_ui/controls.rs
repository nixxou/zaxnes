//! The Controls window (lot CONTROLLER, P5): one window for everything that is a control, a
//! navigation on the left and the section on the right. What each section shows and the edits
//! its buttons make are in [`crate::ui::controls`]; this file and its modules only draw.
//!
//! The accessories, the shortcuts, the capture dialog and the fullscreen screens (the aim test,
//! the calibration of a gun) each have their module.

mod accessories;
mod aim_test;
pub(super) mod assignments;
mod capture;
mod pairing;
mod passthrough;
mod shortcuts;
mod signatures;

use imgui::{
    ColorEditFlags, Condition, TabItem, TabItemFlags, TableColumnFlags, TableColumnSetup,
    TableFlags, TreeNodeFlags, Ui, WindowFlags,
};
use zax_platform::input::PadType;

use super::{centre, play, UiFrame, ZaxUi};
use crate::audio::UiSound;
use crate::emulation::game_ports::{PortDevice, RobChoice};
use crate::input::pad_model::FaceLayout;
use crate::input::port_notices;
use crate::ui::controls::{
    self, ControlsModel, ControlsSection, DeviceInputs, DeviceKind, GameView, PadScope, PadTab,
    PortCard,
};
use crate::ui::strings;

pub(crate) use self::capture::{edit_with_shortcuts, listened, raw_buttons};

/// The fullscreen screen of the accessories in progress (the aim test, the calibration of a
/// gun), for the console interface's Controls screen, which shows the same ones.
pub(crate) fn draw_fullscreen(ui: &Ui, model: &mut ControlsModel, frame: &mut UiFrame<'_>) {
    aim_test::draw(ui, model, frame);
}

const WINDOW_SIZE: [f32; 2] = [1180.0, 760.0];

/// The least size of the window (owner request, 2026-12-09: it was too small), within the
/// display. The "Visualiser" section fits a smaller window (owner request, 2026-12-09): its
/// pictures follow the window's size, and a narrow one lists the controls instead.
const MINIMUM_SIZE: [f32; 2] = [1000.0, 680.0];
const VISUALISER_MINIMUM: [f32; 2] = [560.0, 400.0];

/// The colours of the two sides of the Visualiser: the player's devices, the console's.
const SIDE_DEVICES: [f32; 4] = [0.29, 0.64, 1.0, 1.0];
const SIDE_CONSOLE: [f32; 4] = [0.95, 0.55, 0.18, 1.0];

/// The text on the side of the Visualiser shown.
const SIDE_TEXT: [f32; 4] = [0.07, 0.08, 0.1, 1.0];

/// Width of the navigation on the left.
const NAVIGATION_WIDTH: f32 = 210.0;

/// The accent of the interface (the console mode's yellow): the AUTO badge, what is retained,
/// the controls pressed in a test.
const ACCENT: [f32; 4] = [1.0, 0.835, 0.18, 1.0];

/// The background of the row the "Visualiser" section sent the player to.
pub(crate) const REVEAL_ROW: [f32; 4] = [0.55, 0.45, 0.1, 0.6];

/// The colour of a device tag.
const TAG: [f32; 4] = [0.55, 0.8, 1.0, 1.0];

/// Width of a combo of the window.
const COMBO_WIDTH: f32 = 300.0;

impl ZaxUi {
    pub(super) fn draw_controls(&mut self, ui: &Ui, frame: &mut UiFrame<'_>) {
        capture::follow(ui, &mut self.controls, frame);
        // The aim test and the calibration of a gun take the whole display.
        if self.controls.fullscreen() {
            aim_test::draw(ui, &mut self.controls, frame);
            return;
        }
        let mut open = self.state.controls;
        // Under the capture dialog the window stays behind it, even clicked.
        let flags = if self.controls.capture().is_some() {
            WindowFlags::NO_COLLAPSE | WindowFlags::NO_BRING_TO_FRONT_ON_FOCUS
        } else {
            WindowFlags::NO_COLLAPSE
        };
        let display = ui.io().display_size;
        let wanted = if matches!(
            self.controls.section,
            ControlsSection::Assignments | ControlsSection::Console
        ) {
            VISUALISER_MINIMUM
        } else {
            MINIMUM_SIZE
        };
        let minimum = [
            wanted[0].min(display[0] * 0.95),
            wanted[1].min(display[1] * 0.95),
        ];
        // Opened the first time within the display.
        let first = [
            WINDOW_SIZE[0].min(display[0] * 0.95),
            WINDOW_SIZE[1].min(display[1] * 0.95),
        ];
        let window = ui
            .window(strings::get("controls.title"))
            .size(first, Condition::FirstUseEver)
            .size_constraints(minimum, [f32::MAX, f32::MAX])
            .position(centre(ui, first[0], first[1]), Condition::FirstUseEver)
            .flags(flags)
            .opened(&mut open)
            .begin();
        if let Some(_window) = window {
            let model = &mut self.controls;
            // The capture dialog is over the window: nothing else answers meanwhile.
            let _disabled = ui.begin_disabled(model.capture().is_some());
            ui.child_window("##navigation")
                .size([NAVIGATION_WIDTH, 0.0])
                .border(true)
                .build(|| draw_navigation(ui, model));
            ui.same_line();
            ui.child_window("##section").size([0.0, 0.0]).build(|| {
                // The two sides of the Visualiser are one section, under its title.
                let shown = if model.section == ControlsSection::Console {
                    ControlsSection::Assignments
                } else {
                    model.section
                };
                ui.text_colored(ACCENT, shown.title());
                if shown != ControlsSection::Overview {
                    ui.same_line();
                    ui.text_disabled(shown.scope());
                }
                // Sent here from the "Visualiser" section: the way back.
                let back = if model.back_section == ControlsSection::Console {
                    ControlsSection::Console
                } else {
                    ControlsSection::Assignments
                };
                if model.from_assignments && model.section != back {
                    let label = strings::get(if back == ControlsSection::Console {
                        "controls.back_to_console"
                    } else {
                        "controls.back_to_assignments"
                    });
                    let width = ui.calc_text_size(&label)[0] + 16.0;
                    ui.same_line_with_pos(ui.window_content_region_max()[0] - width);
                    if ui.small_button(&label) {
                        model.go_to(back);
                        model.from_assignments = false;
                        model.reveal = None;
                    }
                }
                ui.separator();
                if matches!(
                    model.section,
                    ControlsSection::Assignments | ControlsSection::Console
                ) && model.gallery.is_none()
                {
                    draw_visualiser_sides(ui, model);
                }
                match model.section {
                    ControlsSection::Overview => draw_overview(ui, model),
                    ControlsSection::Game => draw_game(ui, model, frame),
                    ControlsSection::Players => draw_players(ui, model, frame),
                    ControlsSection::Pads => draw_pads(ui, model, frame),
                    ControlsSection::Accessories => accessories::draw(ui, model, frame),
                    ControlsSection::Shortcuts => shortcuts::draw(ui, model, frame),
                    ControlsSection::Assignments => {
                        if let Some(item) = model.gallery {
                            assignments::draw_gallery(ui, frame, item);
                        } else {
                            assignments::draw(ui, model, frame);
                        }
                    }
                    ControlsSection::Console => assignments::draw_console(ui, model, frame),
                }
                model.reveal_tick();
            });
        }
        capture::draw(ui, &mut self.controls, frame);
        // Lot BARCODE: the reader's window, asked for by its accessory tab.
        if std::mem::take(&mut self.controls.barcode_requested) {
            self.open_barcode();
        }
        if let Some(folder) = self.controls.reveal_folder.take() {
            self.effects.push(super::UiEffect::RevealFolder(folder));
        }
        if !open {
            self.controls.close();
        }
        self.state.controls = open;
    }
}

fn draw_navigation(ui: &Ui, model: &mut ControlsModel) {
    // The console's side of the Visualiser is chosen in the section, not here.
    for section in ControlsSection::ALL {
        if section == ControlsSection::Console {
            continue;
        }
        let selected = model.section == section
            || (section == ControlsSection::Assignments
                && model.section == ControlsSection::Console);
        if ui
            .selectable_config(section.title())
            .selected(selected)
            .build()
        {
            // Leaving by the navigation ends the trip from the "Visualiser" section.
            model.from_assignments = false;
            model.reveal = None;
            if section == ControlsSection::Assignments {
                // Back on the side shown last.
                if !selected {
                    model.go_to(model.visualiser());
                }
            } else {
                model.go_to(section);
            }
        }
    }
}

/// The two sides of the Visualiser (owner request, 2026-12-09), two large buttons over the
/// whole width: what the player's devices do, what drives the console's. The one shown is
/// filled with its colour.
fn draw_visualiser_sides(ui: &Ui, model: &mut ControlsModel) {
    let sides = [
        (
            ControlsSection::Assignments,
            "assign.side.devices",
            SIDE_DEVICES,
        ),
        (
            ControlsSection::Console,
            "assign.side.console",
            SIDE_CONSOLE,
        ),
    ];
    let gap = 8.0;
    let half = ((ui.content_region_avail()[0] - gap) * 0.5).max(40.0);
    let line = ui.text_line_height();
    let titles = sides.map(|(_, key, _)| strings::get(key));
    let hints = sides.map(|(_, key, _)| strings::get(&format!("{key}.hint")));
    // The hints under the titles, when both fit.
    let with_hints = hints
        .iter()
        .chain(&titles)
        .all(|text| ui.calc_text_size(text)[0] + 24.0 <= half);
    let height = if with_hints {
        2.0 * line + 22.0
    } else {
        line + 18.0
    };
    for (index, (section, _, colour)) in sides.iter().enumerate() {
        if index > 0 {
            ui.same_line_with_spacing(0.0, gap);
        }
        let a = ui.cursor_screen_pos();
        let clicked = ui.invisible_button(format!("##side{index}"), [half, height]);
        let hovered = ui.is_item_hovered();
        let shown = model.section == *section;
        let fill = if shown {
            *colour
        } else {
            [
                colour[0],
                colour[1],
                colour[2],
                if hovered { 0.28 } else { 0.1 },
            ]
        };
        let text = if shown { SIDE_TEXT } else { *colour };
        let b = [a[0] + half, a[1] + height];
        let list = ui.get_window_draw_list();
        list.add_rect(a, b, fill).filled(true).rounding(8.0).build();
        list.add_rect(a, b, *colour)
            .rounding(8.0)
            .thickness(2.0)
            .build();
        let centred = |text: &str| {
            let size = ui.calc_text_size(text)[0];
            (a[0] + (half - size) * 0.5).max(a[0] + 8.0)
        };
        let title = &titles[index];
        list.add_text([centred(title), a[1] + 9.0], text, title);
        if with_hints {
            let hint = &hints[index];
            let faded = [text[0], text[1], text[2], 0.75];
            list.add_text([centred(hint), a[1] + 13.0 + line], faded, hint);
        }
        if clicked && !shown {
            model.go_to(*section);
        }
    }
    ui.spacing();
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

    // What is plugged is left to Zaxnes, or the player's: said first, with the way back.
    if view.has_choice {
        ui.text_colored(ACCENT, strings::get("controls.game.manual"));
        ui.same_line();
        if ui.small_button(format!("{}##top", strings::get("controls.game.reset"))) {
            frame.host.reset_game_ports();
            play(frame.host, UiSound::Confirm);
        }
    } else {
        ui.text_disabled(strings::get("controls.game.all_auto"));
    }

    draw_console(ui, &view, frame);
    for card in &view.cards {
        draw_port_card(ui, card, model, frame);
    }
    ui.separator();
    draw_game_four_players(ui, &view, frame);
    draw_game_rob(ui, frame);
    // Lot FNS-MODEM: a Famicom Network System cartridge's modem: its call, and its page of
    // the accessories.
    if let Some(state) = frame.host.fns_modem_state() {
        ui.separator();
        ui.text(state);
        ui.same_line();
        if ui.small_button(strings::get("controls.modem.open")) {
            model.reveal(crate::ui::assignment_view::Source::Modem);
        }
    }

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

/// The adapter for four players of this game: as the general setting says, or the player's
/// choice for this game; then what the game has now.
fn draw_game_four_players(ui: &Ui, view: &GameView, frame: &mut UiFrame<'_>) {
    let general = frame.input.bindings().four_players();
    let chosen = frame.host.game_ports_choice().four_players;
    let follow = strings::format(
        &strings::get("controls.game.four_players.general"),
        &[&controls::four_players_name(general)],
    );
    let name = |choice: Option<bool>| match choice {
        None => follow.clone(),
        Some(true) => strings::get("controls.game.four_players.on"),
        Some(false) => strings::get("controls.game.four_players.off"),
    };
    ui.set_next_item_width(COMBO_WIDTH);
    if let Some(_combo) = ui.begin_combo(strings::get("controls.four_players"), name(chosen)) {
        for choice in [None, Some(false), Some(true)] {
            if ui
                .selectable_config(name(choice))
                .selected(choice == chosen)
                .build()
            {
                frame.host.set_game_four_players(choice);
                play(frame.host, UiSound::Confirm);
            }
        }
    }
    if chosen.is_none() {
        ui.same_line();
        ui.text_colored(ACCENT, strings::get("controls.auto_badge"));
    }
    ui.text(controls::multitap_line(frame.host.game_multitap(general)));
    ui.same_line();
    ui.text_disabled(&view.four_score_reason);
}

/// R.O.B. for this game (lot ROB): left to Zaxnes, with what that gives, or the player's
/// choice: not there, or there with one of its two sets.
fn draw_game_rob(ui: &Ui, frame: &mut UiFrame<'_>) {
    let chosen = frame.host.game_ports_choice().rob;
    let auto = strings::format(
        &strings::get("controls.console.auto"),
        &[&controls::rob_name(frame.host.game_rob_automatic())],
    );
    let name = |choice: Option<RobChoice>| match choice {
        None => auto.clone(),
        Some(RobChoice::Off) => controls::rob_name(None),
        Some(RobChoice::With(set)) => controls::rob_name(Some(set)),
    };
    ui.set_next_item_width(COMBO_WIDTH);
    if let Some(_combo) = ui.begin_combo(strings::get("controls.rob"), name(chosen)) {
        for choice in std::iter::once(None).chain(RobChoice::ALL.into_iter().map(Some)) {
            if ui
                .selectable_config(name(choice))
                .selected(choice == chosen)
                .build()
            {
                frame.host.set_game_rob(choice);
                play(frame.host, UiSound::Confirm);
            }
        }
    }
    if chosen.is_none() {
        ui.same_line();
        ui.text_colored(ACCENT, strings::get("controls.auto_badge"));
    }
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
    let auto = strings::get("controls.port.auto");
    let shown = if card.automatic {
        strings::format(
            &strings::get("controls.console.auto"),
            &[&controls::device_name(card.device)],
        )
    } else {
        controls::device_name(card.device)
    };
    if let Some(_combo) = ui.begin_combo("##device", &shown) {
        // Back to what Zaxnes plugs by itself, for this port alone.
        if ui.selectable_config(&auto).selected(card.automatic).build() {
            frame.host.set_game_port(card.port, None);
            play(frame.host, UiSound::Confirm);
        }
        for device in controls::PORT_DEVICES {
            if ui
                .selectable_config(controls::device_name(device))
                .selected(!card.automatic && device == card.device)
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

/// The pad lights: on or off, the colour of each player and of a pad without a player.
fn draw_lights(ui: &Ui, frame: &mut UiFrame<'_>) {
    let mut lights = frame.input.bindings().pad_lights();
    if ui.checkbox(strings::get("controls.lights"), &mut lights) {
        frame
            .input
            .edit(|bindings, _, _| bindings.set_pad_lights(lights));
    }
    if ui.is_item_hovered() {
        ui.tooltip_text(strings::get("controls.lights.help"));
    }
    if !lights {
        return;
    }
    ui.indent();
    for player in 0..crate::input::input_action::PLAYER_COUNT {
        let label = strings::format(
            &strings::get("controls.lights.player"),
            &[&(player + 1).to_string()],
        );
        let stored = frame.input.bindings().player_light(player);
        if let Some(color) = light_picker(ui, &format!("{label}##light{player}"), stored) {
            frame
                .input
                .edit(|bindings, _, _| bindings.set_player_light(player, color));
        }
        ui.same_line();
    }
    let stored = frame.input.bindings().free_light();
    let label = format!("{}##light-free", strings::get("controls.lights.free"));
    if let Some(color) = light_picker(ui, &label, stored) {
        frame
            .input
            .edit(|bindings, _, _| bindings.set_free_light(color));
    }
    ui.unindent();
}

/// A colour button that opens a picker; the new colour when it changed.
fn light_picker(ui: &Ui, label: &str, stored: [u8; 3]) -> Option<[u8; 3]> {
    let mut value = stored.map(|channel| f32::from(channel) / 255.0);
    if !ui
        .color_edit3_config(label, &mut value)
        .flags(ColorEditFlags::NO_INPUTS)
        .build()
    {
        return None;
    }
    // The channel is clamped to 0..=255 before the cast.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let color = value.map(|channel| (channel.clamp(0.0, 1.0) * 255.0).round() as u8);
    (color != stored).then_some(color)
}

/// The adapter for players three and four: left to the game, never plugged, or always.
fn draw_four_players(ui: &Ui, frame: &mut UiFrame<'_>) {
    let wish = frame.input.bindings().four_players();
    ui.set_next_item_width(COMBO_WIDTH);
    if let Some(_combo) = ui.begin_combo(
        strings::get("controls.four_players"),
        controls::four_players_name(wish),
    ) {
        for choice in crate::emulation::game_ports::FourPlayers::ALL {
            if ui
                .selectable_config(controls::four_players_name(choice))
                .selected(choice == wish)
                .build()
            {
                frame
                    .input
                    .edit(|bindings, _, _| bindings.set_four_players(choice));
                play(frame.host, UiSound::Confirm);
            }
        }
    }
    if ui.is_item_hovered() {
        ui.tooltip_text(strings::get("controls.four_players.help"));
    }
    if frame.host.current_game_title().is_some() {
        ui.same_line();
        ui.text_disabled(controls::multitap_line(frame.host.game_multitap(wish)));
    }
}

fn draw_players(ui: &Ui, model: &mut ControlsModel, frame: &mut UiFrame<'_>) {
    use crate::input::input_action::BASE_PLAYERS;
    for player in 0..crate::input::input_action::PLAYER_COUNT {
        // Players three and four come after the adapter that brings them.
        if player == BASE_PLAYERS {
            draw_four_players(ui, frame);
        }
        let without = player >= BASE_PLAYERS
            && frame.input.bindings().four_players()
                == crate::emulation::game_ports::FourPlayers::Off;
        let _disabled = ui.begin_disabled(without);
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
    draw_lights(ui, frame);

    ui.separator();
    signatures::draw_priority(ui, model, frame);
    ui.separator();
    draw_devices(ui, model, frame);
    ui.separator();
    pairing::draw(ui, frame);
    passthrough::draw(ui, model, frame);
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
    // The type, the role and the button are as wide as what they hold, so that none is cut;
    // the name has the rest of the width and goes on a second line when it is long.
    let flags = TableFlags::ROW_BG | TableFlags::BORDERS_INNER_H | TableFlags::SIZING_FIXED_FIT;
    if let Some(_table) = ui.begin_table_with_flags("##devices", 4, flags) {
        ui.table_setup_column_with(TableColumnSetup {
            flags: TableColumnFlags::WIDTH_STRETCH,
            ..TableColumnSetup::new(strings::get("controls.devices.device"))
        });
        for name in ["controls.devices.type", "controls.devices.role"] {
            ui.table_setup_column_with(TableColumnSetup {
                flags: TableColumnFlags::WIDTH_FIXED,
                ..TableColumnSetup::new(strings::get(name))
            });
        }
        ui.table_setup_column_with(TableColumnSetup {
            flags: TableColumnFlags::WIDTH_FIXED,
            ..TableColumnSetup::new("")
        });
        ui.table_headers_row();
        for (index, row) in rows.iter().enumerate() {
            let _id = ui.push_id_usize(index);
            ui.table_next_row();
            ui.table_next_column();
            ui.text_wrapped(&row.name);
            // The path of a RawInput device, which is not a name to read, on demand.
            if row.kind == DeviceKind::RawMouse && ui.is_item_hovered() {
                ui.tooltip_text(&row.id);
            }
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
    model.follow_pads(frame.hub, frame.input.bindings());
    if let Some(_bar) = ui.tab_bar("##pad_types") {
        let pending = model.reveal_tab_pending();
        let target = model.reveal.as_ref().and_then(controls::Reveal::pad_tab);
        for tab in PadTab::ALL {
            let wanted = pending && target == Some(tab);
            let flags = if wanted {
                TabItemFlags::SET_SELECTED
            } else {
                TabItemFlags::empty()
            };
            if let Some(_item) = TabItem::new(tab.title()).flags(flags).begin(ui) {
                // The tab bar follows a reveal a frame late: the tab still shown meanwhile
                // must not take the model back.
                if pending && target.is_some() && !wanted {
                    continue;
                }
                if wanted {
                    model.reveal_tab_reached();
                }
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
    let pads = controls::pads_of_type(frame.hub, frame.input.bindings(), pad_type);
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
    // The option a line of the "Visualiser" section was set by, shown a moment.
    if model
        .reveal
        .as_ref()
        .is_some_and(|reveal| !reveal.tab_pending && reveal.is_left_stick())
    {
        let min = ui.item_rect_min();
        let max = ui.item_rect_max();
        ui.get_window_draw_list()
            .add_rect(
                [min[0] - 3.0, min[1] - 2.0],
                [max[0] + 3.0, max[1] + 2.0],
                REVEAL_ROW,
            )
            .thickness(2.0)
            .rounding(3.0)
            .build();
        if model.take_reveal_scroll() {
            ui.set_scroll_here_y_with_ratio(0.5);
        }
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
    let can_capture = model
        .capture_device(frame.hub, frame.input.bindings())
        .is_some();
    let flags = TableFlags::ROW_BG | TableFlags::BORDERS_INNER_H | TableFlags::SIZING_STRETCH_PROP;
    let Some(_table) = ui.begin_table_with_flags("##nes_buttons", 3, flags) else {
        return;
    };
    ui.table_setup_column(strings::get("controls.pads.button"));
    ui.table_setup_column(strings::get("controls.pads.control"));
    ui.table_setup_column("");
    ui.table_headers_row();
    let revealed = model
        .reveal
        .as_ref()
        .filter(|reveal| !reveal.tab_pending)
        .cloned();
    for (index, row) in rows.iter().enumerate() {
        let _id = ui.push_id_usize(index);
        ui.table_next_row();
        if revealed
            .as_ref()
            .is_some_and(|reveal| reveal.is_nes_button(row.action))
        {
            ui.table_set_bg_color(imgui::TableBgTarget::ROW_BG0, REVEAL_ROW);
            if model.take_reveal_scroll() {
                ui.set_scroll_here_y_with_ratio(0.5);
            }
        }
        ui.table_next_column();
        ui.text(&row.name);
        ui.table_next_column();
        ui.text(&row.label);
        if row.exception {
            ui.same_line();
            ui.text_colored(ACCENT, strings::get("controls.pads.exception"));
        }
        ui.table_next_column();
        // A pad type no connected pad has cannot be pressed.
        let disabled = ui.begin_disabled(!can_capture);
        if ui.small_button(strings::get("controls.change")) {
            model.begin_capture(row.action, frame.input.bindings(), frame.hub);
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
