//! The "Visualiser" section of the Controls window, drawn (owner request, 2026-12-09): a tab per device, the device
//! drawn with its assigned controls tinted and the pressed ones lit, and what each control does
//! beside it, layer by layer, the way a laptop keyboard prints its Fn functions.
//! [`crate::ui::assignment_view`] holds what it shows.

use imgui::{DrawListMut, Ui};
use zax_platform::input::{
    labels, standard_gamepad as pad, GamepadDevice, Key, PadType, PhysicalControl,
};

use crate::emulation::game_ports::Accessory;
use crate::input::input_action::InputAction;
use crate::input::raw_names;
use crate::input::zapper_config::ZapperSlot;
use crate::ui::assignment_view::Source;
use crate::ui::assignment_view::{
    self, ControlLines, DeviceLines, GameContext, Line, ModifierKey, Modifiers, MouseView, Origin,
    PadView, Palette, Side, HOTKEY_COLOUR, MOUSE_BUTTONS,
};
use crate::ui::controls::shortcuts::{Column, GameAccessories};
use crate::ui::controls::{ControlsModel, ControlsSection};
use crate::ui::strings;
use crate::ui::zax_ui::UiFrame;

const BODY: [f32; 4] = [0.14, 0.16, 0.2, 1.0];
const BODY_EDGE: [f32; 4] = [0.23, 0.26, 0.32, 1.0];
const FREE: [f32; 4] = [0.1, 0.12, 0.15, 1.0];
const FREE_EDGE: [f32; 4] = [0.23, 0.26, 0.32, 1.0];
const ASSIGNED: [f32; 4] = [0.18, 0.29, 0.42, 1.0];
const ASSIGNED_EDGE: [f32; 4] = [0.29, 0.64, 1.0, 1.0];
const PRESSED: [f32; 4] = [0.29, 0.64, 1.0, 1.0];
const PRESSED_EDGE: [f32; 4] = [0.75, 0.88, 1.0, 1.0];
const GAME: [f32; 4] = [0.3, 0.9, 1.0, 1.0];
const TEXT: [f32; 4] = [0.87, 0.89, 0.93, 1.0];
const DIM: [f32; 4] = [0.45, 0.49, 0.55, 1.0];
const LEADER: [f32; 4] = [0.36, 0.4, 0.47, 1.0];
const BOX: [f32; 4] = [0.11, 0.13, 0.16, 1.0];
const BOX_EDGE: [f32; 4] = [0.17, 0.2, 0.25, 1.0];
/// Under the line the pointer is on: it can be clicked.
const HOVERED_LINE: [f32; 4] = [1.0, 1.0, 1.0, 0.08];

/// Width of a callout.
const CALLOUT: f32 = 300.0;

/// A place of the drawn device: the controls it stands for and where it is drawn.
struct Spot {
    /// Its name in the callout.
    name: String,
    /// The controls it stands for (a d-pad, a stick: several).
    controls: Vec<PhysicalControl>,
    /// Where it is, relative to the centre of the picture.
    at: [f32; 2],
    /// Its shape.
    shape: Shape,
    /// Whether its callout goes on the left.
    left: bool,
}

#[derive(Clone, Copy)]
enum Shape {
    Circle(f32),
    Rect(f32, f32),
    Cross(f32),
}

/// The section, drawn in the Controls window. A click on a line goes to where it is set
/// ([`ControlsModel::reveal`]).
pub(crate) fn draw(ui: &Ui, model: &mut ControlsModel, frame: &mut UiFrame<'_>) {
    let layer = &mut model.assignments_layer;
    let game = game_context(frame);
    match frame.host.current_game_title() {
        Some(title) if game.in_game => {
            ui.text(strings::format(&strings::get("assign.for_game"), &[title]));
        }
        _ => ui.text(strings::get("assign.global")),
    }
    ui.same_line();
    ui.checkbox(
        strings::format(
            &strings::get("assign.show_layer"),
            &[&assignment_view::hotkey_name(
                frame.input.bindings().hotkey_button(),
            )],
        ),
        layer,
    );
    ui.text_disabled(strings::get("assign.legend"));
    let bindings = frame.input.bindings();
    let keyboard = assignment_view::keyboard(bindings, &game);
    let pads: Vec<(PadView, DeviceLines)> = pad_views(frame)
        .into_iter()
        .map(|view| {
            let lines = assignment_view::pad(bindings, &view, &game);
            (view, lines)
        })
        .filter(|(_, lines)| !lines.is_empty())
        .collect();
    let palette =
        Palette::of_devices(std::iter::once(&keyboard).chain(pads.iter().map(|(_, lines)| lines)));
    let hotkey = assignment_view::hotkey_name(bindings.hotkey_button());
    draw_legend(ui, &palette, &hotkey);
    let look = Look {
        palette: &palette,
        active: Modifiers::default(),
        hotkey: &hotkey,
    };
    let force_layer = *layer;
    let mut clicked: Option<Source> = None;
    if let Some(_bar) = ui.tab_bar("##assign_tabs") {
        if let Some(_tab) = ui.tab_item(strings::get("assign.tab.keyboard")) {
            let keyboard_look = KeyboardLook {
                palette: &palette,
                hotkey: &hotkey,
                iso: None,
            };
            clicked = clicked.take().or(draw_keyboard(
                ui,
                frame,
                &keyboard,
                keyboard_look,
                &mut model.assignments_key,
            ));
        }
        for (index, (view, lines)) in pads.iter().enumerate() {
            let title = pad_title(frame, view);
            if let Some(_tab) = ui.tab_item(format!("{title}##pad{index}")) {
                clicked = clicked
                    .take()
                    .or(draw_pad(ui, frame, view, lines, look, force_layer));
            }
        }
        for (index, (view, title)) in mouse_views(frame, &game).into_iter().enumerate() {
            if let Some(_tab) = ui.tab_item(format!("{title}##mouse{index}")) {
                clicked = clicked.take().or(draw_mouse(ui, frame, &game, &view, look));
            }
        }
    }
    if let Some(source) = clicked {
        model.reveal(source);
    }
}

#[allow(clippy::too_many_lines)] // one fact of the game after the other
fn game_context(frame: &mut UiFrame<'_>) -> GameContext {
    use crate::emulation::commands::{Command, CommandArgs};
    use crate::input::zapper_aim::AimDevice;
    let zapper_ports = frame.host.zapper_ports();
    // The pads of players 1 and 2 the Zappers aim with (`sample_zappers`).
    let player_pads: [Option<String>; 2] = [0, 1].map(|player| {
        frame
            .input
            .pads()
            .device(frame.hub, player)
            .map(|device| device.identity().to_owned())
    });
    let mut aim_missing = [false; 2];
    for port in (0..2).filter(|port| zapper_ports[*port]) {
        let config = frame
            .input
            .bindings()
            .zapper_of_port(port, zapper_ports)
            .clone();
        aim_missing[port] = frame.host.zapper_aimer.aim_device(
            &config,
            frame.hub,
            [player_pads[0].as_deref(), player_pads[1].as_deref()],
        ) == AimDevice::Missing;
    }
    let main = frame
        .input
        .bindings()
        .zapper(crate::input::zapper_config::ZapperSlot::Main)
        .clone();
    let main_aim_missing = frame.host.zapper_aimer.aim_device(
        &main,
        frame.hub,
        [player_pads[0].as_deref(), player_pads[1].as_deref()],
    ) == AimDevice::Missing;
    let host = &frame.host;
    let accessory = host.game_accessory();
    GameContext {
        in_game: host.current_rom_path().is_some(),
        zapper_ports,
        accessories: GameAccessories {
            microphone: host.microphone_game(),
            pachinko: host.expects_pachinko(),
            paddle: host.has_paddle(),
        },
        konami_hyper_shot: host.expects_konami_hyper_shot(),
        button_box: host.expected_button_box(),
        mat: matches!(
            accessory,
            Accessory::PowerPad { .. } | Accessory::FamilyTrainer { .. }
        ),
        snes_mouse: matches!(accessory, Accessory::SnesMouse),
        vs_cabinet: host.can_execute(
            crate::emulation::commands::Command::InsertCoin1,
            &crate::emulation::commands::CommandArgs::default(),
        ),
        disk_drive: host.can_execute(
            crate::emulation::commands::Command::SwitchDiskSide,
            &crate::emulation::commands::CommandArgs::default(),
        ),
        hyper_shot: host.expects_hyper_shot(),
        tablet: host.expects_tablet(),
        keyboard_plays_player_one: frame.input.bindings().keyboard_plays_player_one()
            || frame.input.pads().device(frame.hub, 0).is_none(),
        four_players: frame.input.four_players,
        // A Zapper carries its own byte; these accessories replace port 2 whole
        // (`InputPorts::read`).
        port_taken: [
            zapper_ports[0],
            zapper_ports[1]
                || matches!(
                    accessory,
                    Accessory::VausNes | Accessory::SnesMouse | Accessory::PowerPad { .. }
                ),
        ],
        aim_missing,
        console_moved: crate::input::hotkey::ConsoleShortcut::ALL
            .into_iter()
            .filter(|shortcut| frame.input.console_button_moved(*shortcut))
            .map(|shortcut| {
                let control =
                    shortcut.control(frame.input.bindings().console_buttons_by_position());
                let takers = (0..crate::input::input_action::PLAYER_COUNT)
                    .filter(|player| {
                        frame
                            .input
                            .pad_layer_of(*player)
                            .is_some_and(|layer| layer.is_taken(control))
                    })
                    .collect();
                (shortcut, takers)
            })
            .collect(),
        main_aim_missing,
        select_start_menu: host
            .settings()
            .get(zax_settings::catalogue::SettingId::InputEmulatedMenuButton)
            .as_bool(),
        retroarch_keys: crate::input::key_layout::layout()
            == crate::input::key_layout::KeyLayout::RetroArch,
        head_on: host.scene().two_dimensional_mode && host.scene().picture_head_on,
        robot_camera: host.robot_camera(),
        robot: host.can_execute(Command::ToggleRobotCamera, &CommandArgs::default()),
        editor: host.can_execute(Command::CopyAgentPrompt, &CommandArgs::default()),
    }
}

/// The mice the window has a tab for: each `RawInput` device found, and the system pointer
/// when an accessory of the game uses it.
fn mouse_views(frame: &mut UiFrame<'_>, game: &GameContext) -> Vec<(MouseView, String)> {
    let mut views = Vec::new();
    let bindings = frame.input.bindings();
    if !assignment_view::mouse(bindings, game, &MouseView::System).is_empty() {
        views.push((MouseView::System, strings::get("assign.tab.pointer")));
    }
    // The mice only serve the accessories of a game: outside one, RawInput is not even read.
    if !game.in_game {
        return views;
    }
    let devices = frame.host.zapper_aimer.raw_mice().devices();
    let bindings = frame.input.bindings();
    for device in &devices {
        let view = MouseView::Raw(device.id.clone());
        // Only a mouse that does something now.
        if !assignment_view::mouse(bindings, game, &view).is_empty() {
            views.push((view, raw_names::of(&device.id, &devices)));
        }
    }
    views
}

/// The pads the window has a tab for: each connected pad.
fn pad_views(frame: &UiFrame<'_>) -> Vec<PadView> {
    let mut views: Vec<PadView> = Vec::new();
    for device in frame.hub.devices() {
        if views.iter().any(|view| {
            view.column
                .identity
                .as_deref()
                .is_some_and(|identity| identity.eq_ignore_ascii_case(device.identity()))
        }) {
            continue;
        }
        views.push(PadView {
            column: Column {
                // The type the editors file the pad under: the one its bindings keep.
                pad_type: crate::ui::controls::kept_type(frame.input.bindings(), device.as_ref()),
                identity: Some(device.identity().to_owned()),
            },
            player: frame.input.pads().player_of(frame.hub, device.identity()),
            standard: device.is_standard(),
            sdl: device.wii_remote().is_none(),
            shakes: device.acceleration().is_some(),
            stored_type: crate::ui::controls::kept_type(frame.input.bindings(), device.as_ref()),
        });
    }
    views
}

fn pad_title(frame: &UiFrame<'_>, view: &PadView) -> String {
    let Some(device) = device_of(frame, view) else {
        return view.column.identity.clone().unwrap_or_default();
    };
    match view.player {
        Some(player) => strings::format(
            &strings::get("assign.tab.player"),
            &[device.display_name(), &(player + 1).to_string()],
        ),
        None => device.display_name().to_owned(),
    }
}

fn device_of<'a>(frame: &'a UiFrame<'_>, view: &PadView) -> Option<&'a dyn GamepadDevice> {
    let identity = view.column.identity.as_deref()?;
    frame
        .hub
        .devices()
        .iter()
        .map(AsRef::as_ref)
        .find(|device| device.identity().eq_ignore_ascii_case(identity))
}

// ------------------------------------------------------------------ text helpers

/// `text` cut to `width` pixels, with an ellipsis when it had to be cut.
fn fit(ui: &Ui, text: &str, width: f32) -> String {
    if ui.calc_text_size(text)[0] <= width {
        return text.to_owned();
    }
    let mut cut: String = text.to_owned();
    while !cut.is_empty() && ui.calc_text_size(format!("{cut}..."))[0] > width {
        cut.pop();
    }
    format!("{cut}...")
}

/// How the lines are drawn: the colour of each layer, the layer held now (the control alone
/// when none), the name of the pad's Hotkey button.
#[derive(Clone, Copy)]
struct Look<'a> {
    palette: &'a Palette,
    active: Modifiers,
    hotkey: &'a str,
}

impl Look<'_> {
    /// The colour of `layer`: the pad's gold for the Hotkey, the palette's otherwise.
    fn colour(&self, layer: Modifiers) -> [f32; 4] {
        self.palette
            .colour(layer)
            .unwrap_or(if layer.hotkey { HOTKEY_COLOUR } else { TEXT })
    }

    /// Whether `layer` is the one held now.
    fn is_active(&self, layer: Modifiers) -> bool {
        if self.active.is_base() {
            layer.is_base()
        } else if self.active.hotkey {
            layer.hotkey
        } else {
            layer.accepts(self.active)
        }
    }
}

fn dim(colour: [f32; 4]) -> [f32; 4] {
    [colour[0] * 0.55, colour[1] * 0.55, colour[2] * 0.55, 1.0]
}

/// The colours of a line: its layer's name and its text, dimmed when another layer is held.
fn line_colours(line: &Line, look: Look<'_>) -> ([f32; 4], [f32; 4]) {
    let layer = look.colour(line.layer);
    let text = match (line.origin, line.layer.is_base()) {
        (Origin::Game, _) => GAME,
        (Origin::Global, true) => TEXT,
        (Origin::Global, false) => layer,
    };
    if look.is_active(line.layer) {
        (layer, text)
    } else {
        (dim(layer), dim(text))
    }
}

/// Draws `line` at `at`, at most `width` wide.
fn draw_line(
    ui: &Ui,
    list: &DrawListMut<'_>,
    at: [f32; 2],
    width: f32,
    line: &Line,
    look: Look<'_>,
) {
    let (prefix_colour, colour) = line_colours(line, look);
    let mut x = at[0];
    if !line.layer.is_base() {
        let prefix = format!("{} + ", line.layer.label(look.hotkey));
        list.add_text([x, at[1]], prefix_colour, &prefix);
        x += ui.calc_text_size(&prefix)[0];
    }
    let text = fit(ui, &line.text, width - (x - at[0]));
    list.add_text([x, at[1]], colour, &text);
}

/// The legend: a chip in its colour for each layer the assignments use.
fn draw_legend(ui: &Ui, palette: &Palette, hotkey: &str) {
    let size = ui.text_line_height();
    let chip = |colour: [f32; 4], fill: [f32; 4], label: &str| {
        let at = ui.cursor_screen_pos();
        ui.dummy([size, size]);
        let list = ui.get_window_draw_list();
        list.add_rect(at, [at[0] + size, at[1] + size], fill)
            .filled(true)
            .rounding(3.0)
            .build();
        list.add_rect(at, [at[0] + size, at[1] + size], colour)
            .rounding(3.0)
            .build();
        ui.same_line();
        ui.text_colored(colour, label);
        ui.same_line_with_spacing(0.0, 18.0);
    };
    chip(
        ASSIGNED_EDGE,
        ASSIGNED,
        &strings::get("assign.legend.alone"),
    );
    for (layer, colour) in &palette.entries {
        chip(*colour, dim(*colour), &layer.label(hotkey));
    }
    ui.new_line();
}

/// The lines of a spot: those of each of its controls, prefixed with the control's name when
/// the spot stands for several.
fn spot_lines(spot: &Spot, lines: &DeviceLines) -> Vec<Line> {
    let mut found = Vec::new();
    for control in &spot.controls {
        let Some(ControlLines { lines: own, .. }) = lines.of(*control) else {
            continue;
        };
        for line in own {
            let mut line = line.clone();
            if spot.controls.len() > 1 {
                line.text = format!("{} : {}", short_label(*control), line.text);
            }
            if !found.contains(&line) {
                found.push(line);
            }
        }
    }
    found
}

/// A short name of a control of a spot that has several.
fn short_label(control: PhysicalControl) -> String {
    use zax_platform::input::PhysicalControlKind as Kind;
    let key = match control.kind {
        Kind::Button => match control.code {
            pad::D_PAD_UP => Some("assign.dir.up"),
            pad::D_PAD_DOWN => Some("assign.dir.down"),
            pad::D_PAD_LEFT => Some("assign.dir.left"),
            pad::D_PAD_RIGHT => Some("assign.dir.right"),
            pad::LEFT_STICK | pad::RIGHT_STICK => Some("assign.dir.click"),
            _ => None,
        },
        // The vertical axes (odd) count upwards.
        Kind::Axis => Some(match (control.code % 2 == 1, control.direction > 0) {
            (true, true) => "assign.dir.up",
            (true, false) => "assign.dir.down",
            (false, true) => "assign.dir.right",
            (false, false) => "assign.dir.left",
        }),
        _ => None,
    };
    key.map_or_else(|| labels::of(control), strings::get)
}

// ------------------------------------------------------------------ pads

fn face_names(pad_type: PadType) -> [&'static str; 4] {
    // South, east, west, north.
    match pad_type {
        PadType::PlayStation => ["Croix", "Rond", "Carré", "Triangle"],
        PadType::Nintendo => ["B", "A", "Y", "X"],
        _ => ["A", "B", "X", "Y"],
    }
}

#[allow(clippy::too_many_lines)] // one spot per button
fn pad_spots(pad_type: PadType) -> Vec<Spot> {
    let [south, east, west, north] = face_names(pad_type);
    let (lb, rb, lt, rt, back, start) = match pad_type {
        PadType::PlayStation => ("L1", "R1", "L2", "R2", "Share", "Options"),
        PadType::Nintendo => ("L", "R", "ZL", "ZR", "−", "+"),
        _ => ("LB", "RB", "LT", "RT", "View", "Menu"),
    };
    let button = |code| vec![PhysicalControl::button(code)];
    let stick = |x, y, click| {
        vec![
            PhysicalControl::axis_negative(y),
            PhysicalControl::axis_positive(y),
            PhysicalControl::axis_negative(x),
            PhysicalControl::axis_positive(x),
            PhysicalControl::button(click),
        ]
    };
    let spot = |name: &str, controls, at, shape, left| Spot {
        name: name.to_owned(),
        controls,
        at,
        shape,
        left,
    };
    vec![
        spot(
            lt,
            vec![PhysicalControl::trigger(pad::LEFT_TRIGGER)],
            [-150.0, -175.0],
            Shape::Rect(56.0, 22.0),
            true,
        ),
        spot(
            lb,
            button(pad::LEFT_BUMPER),
            [-150.0, -135.0],
            Shape::Rect(70.0, 16.0),
            true,
        ),
        spot(
            &strings::get("assign.pad.left_stick"),
            stick(pad::LEFT_STICK_X, pad::LEFT_STICK_Y, pad::LEFT_STICK),
            [-145.0, -25.0],
            Shape::Circle(28.0),
            true,
        ),
        spot(
            &strings::get("assign.pad.d_pad"),
            vec![
                PhysicalControl::button(pad::D_PAD_UP),
                PhysicalControl::button(pad::D_PAD_DOWN),
                PhysicalControl::button(pad::D_PAD_LEFT),
                PhysicalControl::button(pad::D_PAD_RIGHT),
            ],
            [-75.0, 55.0],
            Shape::Cross(22.0),
            true,
        ),
        spot(
            back,
            button(pad::BACK),
            [-42.0, -40.0],
            Shape::Circle(9.0),
            true,
        ),
        spot(
            "Guide",
            button(pad::GUIDE),
            [0.0, -80.0],
            Shape::Circle(15.0),
            true,
        ),
        spot(
            rt,
            vec![PhysicalControl::trigger(pad::RIGHT_TRIGGER)],
            [150.0, -175.0],
            Shape::Rect(56.0, 22.0),
            false,
        ),
        spot(
            rb,
            button(pad::RIGHT_BUMPER),
            [150.0, -135.0],
            Shape::Rect(70.0, 16.0),
            false,
        ),
        spot(
            north,
            button(pad::NORTH),
            [150.0, -62.0],
            Shape::Circle(13.0),
            false,
        ),
        spot(
            west,
            button(pad::WEST),
            [120.0, -32.0],
            Shape::Circle(13.0),
            false,
        ),
        spot(
            east,
            button(pad::EAST),
            [180.0, -32.0],
            Shape::Circle(13.0),
            false,
        ),
        spot(
            south,
            button(pad::SOUTH),
            [150.0, -2.0],
            Shape::Circle(13.0),
            false,
        ),
        spot(
            start,
            button(pad::START),
            [42.0, -40.0],
            Shape::Circle(9.0),
            false,
        ),
        spot(
            &strings::get("assign.pad.right_stick"),
            stick(pad::RIGHT_STICK_X, pad::RIGHT_STICK_Y, pad::RIGHT_STICK),
            [75.0, 55.0],
            Shape::Circle(28.0),
            false,
        ),
    ]
}

fn wii_spots() -> Vec<Spot> {
    let button = |code| vec![PhysicalControl::button(code)];
    let spot = |name: String, controls, at, shape, left| Spot {
        name,
        controls,
        at,
        shape,
        left,
    };
    vec![
        spot(
            strings::get("assign.wii.d_pad"),
            vec![
                PhysicalControl::button(pad::D_PAD_UP),
                PhysicalControl::button(pad::D_PAD_DOWN),
                PhysicalControl::button(pad::D_PAD_LEFT),
                PhysicalControl::button(pad::D_PAD_RIGHT),
            ],
            [-150.0, -40.0],
            Shape::Cross(22.0),
            true,
        ),
        spot(
            "B".to_owned(),
            button(pad::WEST),
            [-95.0, 10.0],
            Shape::Rect(30.0, 14.0),
            true,
        ),
        spot(
            "A".to_owned(),
            button(pad::NORTH),
            [-95.0, -40.0],
            Shape::Circle(14.0),
            true,
        ),
        spot(
            "−".to_owned(),
            button(pad::BACK),
            [-20.0, -55.0],
            Shape::Circle(8.0),
            true,
        ),
        spot(
            "Home".to_owned(),
            button(pad::GUIDE),
            [0.0, -40.0],
            Shape::Circle(10.0),
            true,
        ),
        spot(
            strings::get("assign.wii.nunchuk_stick"),
            vec![
                PhysicalControl::axis_negative(pad::LEFT_STICK_Y),
                PhysicalControl::axis_positive(pad::LEFT_STICK_Y),
                PhysicalControl::axis_negative(pad::LEFT_STICK_X),
                PhysicalControl::axis_positive(pad::LEFT_STICK_X),
            ],
            [-60.0, 110.0],
            Shape::Circle(22.0),
            true,
        ),
        spot(
            "+".to_owned(),
            button(pad::START),
            [20.0, -25.0],
            Shape::Circle(8.0),
            false,
        ),
        spot(
            "1".to_owned(),
            button(pad::SOUTH),
            [100.0, -40.0],
            Shape::Circle(13.0),
            false,
        ),
        spot(
            "2".to_owned(),
            button(pad::EAST),
            [150.0, -40.0],
            Shape::Circle(13.0),
            false,
        ),
        spot(
            "C".to_owned(),
            button(pad::LEFT_BUMPER),
            [10.0, 100.0],
            Shape::Circle(10.0),
            false,
        ),
        spot(
            "Z".to_owned(),
            vec![PhysicalControl::trigger(pad::LEFT_TRIGGER)],
            [10.0, 130.0],
            Shape::Rect(30.0, 16.0),
            false,
        ),
    ]
}

fn draw_pad(
    ui: &Ui,
    frame: &UiFrame<'_>,
    view: &PadView,
    lines: &DeviceLines,
    look: Look<'_>,
    force_layer: bool,
) -> Option<Source> {
    let bindings = frame.input.bindings();
    let device = device_of(frame, view);
    let value = |control: PhysicalControl| device.map_or(0.0, |device| device.value(control));
    let hotkey = bindings.hotkey_button();
    let layer_control = hotkey.control();
    // `hotkey_held_on`: the button on a pad with a mapping, or Guide on any pad.
    let held = force_layer
        || ((view.standard || hotkey == crate::input::hotkey::HotkeyButton::Guide)
            && layer_control.is_some_and(|control| value(control) > 0.5));
    let look = Look {
        active: if held {
            Modifiers::HOTKEY
        } else {
            Modifiers::default()
        },
        ..look
    };
    // The picture and its names follow the pad as it is, its settings the type it is filed
    // under.
    let detected = device.map_or(view.column.pad_type, GamepadDevice::pad_type);
    let wii = detected == PadType::WiiRemote;
    // A pad without a mapping has raw codes, not the standard pad's places: listed only.
    let spots = if wii {
        wii_spots()
    } else if view.standard {
        pad_spots(detected)
    } else {
        Vec::new()
    };
    let picture = |list: &DrawListMut<'_>, centre: [f32; 2]| {
        if wii {
            draw_wii_body(list, centre);
        } else {
            draw_pad_body(list, centre);
        }
    };
    // What the pad does as a whole, on no one control.
    let mut noted = None;
    if !lines.notes.is_empty() {
        ui.text(strings::get("assign.device_notes"));
        ui.indent();
        for line in &lines.notes {
            noted = noted.take().or(draw_text_line(ui, line, look));
        }
        ui.unindent();
        ui.separator();
    }
    let drawn = if spots.is_empty() {
        None
    } else {
        draw_device(
            ui,
            &spots,
            lines,
            look,
            &|control| value(control),
            layer_control,
            &picture,
        )
    };
    let mut clicked = noted.or(drawn);
    // The controls no place of the picture stands for, listed under it.
    let placed: Vec<PhysicalControl> = spots
        .iter()
        .flat_map(|spot| spot.controls.iter().map(|control| control.plain()))
        .collect();
    let others: Vec<&ControlLines> = lines
        .controls
        .iter()
        .filter(|entry| !placed.contains(&entry.control))
        .collect();
    if !others.is_empty() {
        ui.separator();
        ui.text(strings::get("assign.other_controls"));
        for entry in others {
            ui.text_colored(TEXT, labels::of(entry.control));
            ui.indent();
            for line in &entry.lines {
                clicked = clicked.take().or(draw_text_line(ui, line, look));
            }
            ui.unindent();
        }
    }
    clicked
}

fn draw_pad_body(list: &DrawListMut<'_>, c: [f32; 2]) {
    let at = |x: f32, y: f32| [c[0] + x, c[1] + y];
    list.add_circle(at(-165.0, 45.0), 75.0, BODY)
        .filled(true)
        .build();
    list.add_circle(at(165.0, 45.0), 75.0, BODY)
        .filled(true)
        .build();
    list.add_rect(at(-230.0, -115.0), at(230.0, 40.0), BODY)
        .filled(true)
        .rounding(60.0)
        .build();
    list.add_rect(at(-230.0, -115.0), at(230.0, 40.0), BODY_EDGE)
        .rounding(60.0)
        .thickness(2.0)
        .build();
}

fn draw_wii_body(list: &DrawListMut<'_>, c: [f32; 2]) {
    let at = |x: f32, y: f32| [c[0] + x, c[1] + y];
    // The remote held sideways, the Nunchuk below it.
    list.add_rect(at(-210.0, -80.0), at(210.0, 0.0), BODY)
        .filled(true)
        .rounding(30.0)
        .build();
    list.add_rect(at(-210.0, -80.0), at(210.0, 0.0), BODY_EDGE)
        .rounding(30.0)
        .thickness(2.0)
        .build();
    list.add_rect(at(-100.0, 80.0), at(40.0, 150.0), BODY)
        .filled(true)
        .rounding(30.0)
        .build();
}

/// Draws a device: its picture, its spots tinted, the callouts on both sides with their leader
/// lines. `value` reads a control (0 to 1); `layer_control` is the layer button. Returns where
/// the line clicked is set.
#[allow(clippy::too_many_lines)] // one picture, drawn spot by spot
fn draw_device(
    ui: &Ui,
    spots: &[Spot],
    lines: &DeviceLines,
    look: Look<'_>,
    value: &dyn Fn(PhysicalControl) -> f32,
    layer_control: Option<PhysicalControl>,
    picture: &dyn Fn(&DrawListMut<'_>, [f32; 2]),
) -> Option<Source> {
    let line_height = ui.text_line_height_with_spacing();
    let origin = ui.cursor_screen_pos();
    let width = ui.content_region_avail()[0].max(2.0 * CALLOUT + 480.0);
    let collected: Vec<Vec<Line>> = spots.iter().map(|spot| spot_lines(spot, lines)).collect();
    #[allow(clippy::cast_precision_loss)] // a handful of lines
    let height_of = |found: &[Line]| (found.len().max(1) as f32 + 1.0) * line_height + 8.0;
    let column_height = |left: bool| {
        spots
            .iter()
            .zip(&collected)
            .filter(|(spot, _)| spot.left == left)
            .map(|(_, found)| height_of(found) + 6.0)
            .sum::<f32>()
    };
    let height = column_height(true).max(column_height(false)).max(420.0);
    ui.dummy([width, height]);
    let area_hovered = ui.is_item_hovered();
    let mouse = ui.io().mouse_pos;
    let mut clicked = None;
    let list = ui.get_window_draw_list();
    let centre = [origin[0] + width * 0.5, origin[1] + height * 0.5 + 40.0];
    picture(&list, centre);
    let mut top = [origin[1], origin[1]];
    for (spot, found) in spots.iter().zip(&collected) {
        let at = [centre[0] + spot.at[0], centre[1] + spot.at[1]];
        let pressed = spot
            .controls
            .iter()
            .map(|c| value(*c))
            .fold(0.0_f32, f32::max);
        let is_layer = layer_control.is_some_and(|control| spot.controls.contains(&control));
        let (fill, edge) = if pressed > 0.34 {
            (PRESSED, PRESSED_EDGE)
        } else if is_layer {
            (dim(HOTKEY_COLOUR), HOTKEY_COLOUR)
        } else if found.is_empty() {
            (FREE, FREE_EDGE)
        } else {
            (ASSIGNED, ASSIGNED_EDGE)
        };
        draw_shape(&list, at, spot.shape, fill, edge);
        // An analog control shows how far it is pressed.
        if spot.controls.len() == 1
            && spot.controls[0].kind == zax_platform::input::PhysicalControlKind::Trigger
            && pressed > 0.0
        {
            list.add_text(
                [at[0] - 14.0, at[1] - 36.0],
                TEXT,
                format!("{:.0} %", pressed * 100.0),
            );
        }
        // The callout.
        let side = usize::from(!spot.left);
        let box_height = height_of(found);
        let x = if spot.left {
            origin[0]
        } else {
            origin[0] + width - CALLOUT
        };
        let y = top[side];
        top[side] += box_height + 6.0;
        let box_edge = if pressed > 0.34 {
            PRESSED_EDGE
        } else {
            BOX_EDGE
        };
        list.add_rect([x, y], [x + CALLOUT, y + box_height], BOX)
            .filled(true)
            .rounding(5.0)
            .build();
        list.add_rect([x, y], [x + CALLOUT, y + box_height], box_edge)
            .rounding(5.0)
            .build();
        list.add_text([x + 8.0, y + 4.0], TEXT, &spot.name);
        if found.is_empty() {
            list.add_text(
                [x + 8.0, y + 4.0 + line_height],
                DIM,
                strings::get("assign.free"),
            );
        }
        for (index, line) in found.iter().enumerate() {
            #[allow(clippy::cast_precision_loss)] // a handful of lines
            let row = y + 4.0 + (index as f32 + 1.0) * line_height;
            // A line under the pointer says where it is set; a click goes there.
            let a = [x + 2.0, row - 1.0];
            let b = [x + CALLOUT - 2.0, row + line_height - 1.0];
            if area_hovered
                && mouse[0] >= a[0]
                && mouse[0] < b[0]
                && mouse[1] >= a[1]
                && mouse[1] < b[1]
            {
                list.add_rect(a, b, HOVERED_LINE)
                    .filled(true)
                    .rounding(3.0)
                    .build();
                ui.tooltip_text(go_text(&line.source));
                if line.source.opens() && ui.is_mouse_clicked(imgui::MouseButton::Left) {
                    clicked = Some(line.source.clone());
                }
            }
            draw_line(ui, &list, [x + 8.0, row], CALLOUT - 16.0, line, look);
        }
        let from = if spot.left {
            [x + CALLOUT, y + box_height * 0.5]
        } else {
            [x, y + box_height * 0.5]
        };
        let leader = if pressed > 0.34 { PRESSED } else { LEADER };
        let elbow = [at[0] + if spot.left { -30.0 } else { 30.0 }, from[1]];
        list.add_line(from, elbow, leader).build();
        list.add_line(elbow, at, leader).build();
    }
    clicked
}

/// Where `source` sets its line, in words ("Shortcuts", "Accessories > Paddle").
fn source_text(source: &Source) -> String {
    let section = |section: ControlsSection| section.title();
    match source {
        Source::Shortcut {
            column: Some(Column {
                identity: Some(_), ..
            }),
            ..
        } => strings::format(
            &strings::get("assign.from.shortcut_pad"),
            &[&section(ControlsSection::Shortcuts)],
        ),
        Source::Shortcut { .. } => section(ControlsSection::Shortcuts),
        Source::HotkeyButton => strings::format(
            &strings::get("assign.from.hotkey"),
            &[&section(ControlsSection::Shortcuts)],
        ),
        Source::Keyboard { player, .. } => strings::format(
            &strings::get("assign.from.keyboard"),
            &[&section(ControlsSection::Pads), &(player + 1).to_string()],
        ),
        Source::Pad {
            pad_type,
            exception,
            ..
        } => strings::format(
            &strings::get(if exception.is_some() {
                "assign.from.pad_exception"
            } else {
                "assign.from.pad"
            }),
            &[
                &section(ControlsSection::Pads),
                &crate::ui::controls::pad_type_name(*pad_type),
            ],
        ),
        Source::Accessory(slot) => format!(
            "{} > {}",
            section(ControlsSection::Accessories),
            strings::get(&format!("assign.slot.{}", slot.key()))
        ),
        Source::Microphone { column } => {
            let place = format!(
                "{} > {}",
                section(ControlsSection::Accessories),
                strings::get("assign.microphone")
            );
            if column
                .as_ref()
                .is_some_and(|column| column.identity.is_some())
            {
                strings::format(&strings::get("assign.from.shortcut_pad"), &[&place])
            } else {
                place
            }
        }
        Source::LeftStick { pad_type } => strings::format(
            &strings::get("assign.from.left_stick"),
            &[
                &section(ControlsSection::Pads),
                &crate::ui::controls::pad_type_name(*pad_type),
            ],
        ),
        Source::File => strings::get("assign.from.file"),
        Source::Fixed("assign.fixed.aim_missing") => strings::get("assign.from.aim_missing"),
        Source::Fixed("assign.fixed.select_start") => strings::get("assign.from.select_start"),
        Source::Fixed("assign.fixed.console") => strings::get("assign.from.console"),
        Source::Fixed(_) => strings::get("assign.from.fixed"),
    }
}

/// The tooltip of a line: where it is set, and that a click goes there.
fn go_text(source: &Source) -> String {
    match source {
        Source::File => return strings::get("assign.file_only"),
        Source::Fixed(key) => return strings::get(key),
        _ => {}
    }
    strings::format(&strings::get("assign.go"), &[&source_text(source)])
}

fn draw_shape(list: &DrawListMut<'_>, at: [f32; 2], shape: Shape, fill: [f32; 4], edge: [f32; 4]) {
    match shape {
        Shape::Circle(radius) => {
            list.add_circle(at, radius, fill).filled(true).build();
            list.add_circle(at, radius, edge).thickness(1.5).build();
        }
        Shape::Rect(w, h) => {
            let a = [at[0] - w * 0.5, at[1] - h * 0.5];
            let b = [at[0] + w * 0.5, at[1] + h * 0.5];
            list.add_rect(a, b, fill).filled(true).rounding(6.0).build();
            list.add_rect(a, b, edge)
                .rounding(6.0)
                .thickness(1.5)
                .build();
        }
        Shape::Cross(arm) => {
            let t = arm * 0.45;
            for (a, b) in [
                ([at[0] - t, at[1] - arm], [at[0] + t, at[1] + arm]),
                ([at[0] - arm, at[1] - t], [at[0] + arm, at[1] + t]),
            ] {
                list.add_rect(a, b, fill).filled(true).build();
                list.add_rect(a, b, edge).thickness(1.5).build();
            }
        }
    }
}

// ------------------------------------------------------------------ mouse

fn draw_mouse(
    ui: &Ui,
    frame: &mut UiFrame<'_>,
    game: &GameContext,
    view: &MouseView,
    look: Look<'_>,
) -> Option<Source> {
    let lines = assignment_view::mouse(frame.input.bindings(), game, view);
    let names = [
        "assign.mouse.left",
        "assign.mouse.middle",
        "assign.mouse.right",
    ];
    let places = [[-28.0, -60.0], [0.0, -70.0], [28.0, -60.0]];
    let mut spots: Vec<Spot> = MOUSE_BUTTONS
        .iter()
        .zip(names)
        .zip(places)
        .map(|((button, name), at)| Spot {
            name: strings::get(name),
            controls: vec![assignment_view::mouse_control(*button)],
            at,
            shape: if *button == MOUSE_BUTTONS[1] {
                Shape::Rect(10.0, 26.0)
            } else {
                Shape::Rect(40.0, 50.0)
            },
            left: *button != MOUSE_BUTTONS[2],
        })
        .collect();
    spots.push(Spot {
        name: strings::get("assign.mouse.wheel"),
        controls: vec![assignment_view::mouse_wheel()],
        at: [0.0, -40.0],
        shape: Shape::Circle(7.0),
        left: true,
    });
    spots.push(Spot {
        name: strings::get("assign.mouse.motion"),
        controls: vec![assignment_view::mouse_motion()],
        at: [0.0, 40.0],
        shape: Shape::Cross(16.0),
        left: false,
    });
    let down = match view {
        MouseView::System => {
            let io = ui.io();
            [io.mouse_down[0], io.mouse_down[2], io.mouse_down[1]]
        }
        MouseView::Raw(id) => {
            let buttons = frame.host.zapper_aimer.raw_mice().buttons(id).unwrap_or(0);
            [buttons & 1 != 0, buttons & 4 != 0, buttons & 2 != 0]
        }
    };
    let value = |control: PhysicalControl| {
        MOUSE_BUTTONS
            .iter()
            .position(|button| assignment_view::mouse_control(*button) == control)
            .map_or(0.0, |index| if down[index] { 1.0 } else { 0.0 })
    };
    let picture = |list: &DrawListMut<'_>, c: [f32; 2]| {
        list.add_rect(
            [c[0] - 60.0, c[1] - 110.0],
            [c[0] + 60.0, c[1] + 90.0],
            BODY,
        )
        .filled(true)
        .rounding(55.0)
        .build();
        list.add_rect(
            [c[0] - 60.0, c[1] - 110.0],
            [c[0] + 60.0, c[1] + 90.0],
            BODY_EDGE,
        )
        .rounding(55.0)
        .thickness(2.0)
        .build();
    };
    draw_device(ui, &spots, &lines, look, &value, None, &picture)
}

// ------------------------------------------------------------------ keyboard

/// One key of the drawn keyboard: its key (none for a gap), its width and height in units.
type KeyCap = (Option<Key>, f32, f32);

const fn k(key: Key) -> KeyCap {
    (Some(key), 1.0, 1.0)
}

const fn w(key: Key, width: f32) -> KeyCap {
    (Some(key), width, 1.0)
}

const fn gap(width: f32) -> KeyCap {
    (None, width, 1.0)
}

/// Whether the keyboard of the system is an ISO one: an AZERTY or QWERTZ layout, which has a
/// key beside left Shift and a tall Enter.
fn iso_keyboard() -> bool {
    Key::Q.printed_letter() == Some('A') || Key::Y.printed_letter() == Some('Z')
}

/// The rows of the drawn keyboard, ANSI or ISO (`iso`).
fn keyboard_rows(iso: bool) -> Vec<Vec<KeyCap>> {
    let mut rows = ansi_rows();
    if iso {
        let replace = |row: &mut Vec<KeyCap>, key: Key, with: &[KeyCap]| {
            if let Some(index) = row.iter().position(|cap| cap.0 == Some(key)) {
                row.splice(index..=index, with.iter().copied());
            }
        };
        replace(
            &mut rows[2],
            Key::BackSlash,
            &[gap(0.25), (Some(Key::Enter), 1.25, 2.0)],
        );
        replace(&mut rows[3], Key::Enter, &[k(Key::BackSlash), gap(1.25)]);
        replace(
            &mut rows[4],
            Key::ShiftLeft,
            &[w(Key::ShiftLeft, 1.25), k(Key::World1)],
        );
    }
    rows
}

#[allow(clippy::too_many_lines)] // one entry per key
fn ansi_rows() -> Vec<Vec<KeyCap>> {
    use Key as K;
    vec![
        vec![
            k(K::Escape),
            gap(1.0),
            k(K::F1),
            k(K::F2),
            k(K::F3),
            k(K::F4),
            gap(0.5),
            k(K::F5),
            k(K::F6),
            k(K::F7),
            k(K::F8),
            gap(0.5),
            k(K::F9),
            k(K::F10),
            k(K::F11),
            k(K::F12),
            gap(0.5),
            k(K::PrintScreen),
            k(K::ScrollLock),
            k(K::Pause),
        ],
        vec![
            k(K::GraveAccent),
            k(K::Number1),
            k(K::Number2),
            k(K::Number3),
            k(K::Number4),
            k(K::Number5),
            k(K::Number6),
            k(K::Number7),
            k(K::Number8),
            k(K::Number9),
            k(K::Number0),
            k(K::Minus),
            k(K::Equal),
            w(K::Backspace, 2.0),
            gap(0.5),
            k(K::Insert),
            k(K::Home),
            k(K::PageUp),
            gap(0.5),
            k(K::NumLock),
            k(K::KeypadDivide),
            k(K::KeypadMultiply),
            k(K::KeypadSubtract),
        ],
        vec![
            w(K::Tab, 1.5),
            k(K::Q),
            k(K::W),
            k(K::E),
            k(K::R),
            k(K::T),
            k(K::Y),
            k(K::U),
            k(K::I),
            k(K::O),
            k(K::P),
            k(K::LeftBracket),
            k(K::RightBracket),
            w(K::BackSlash, 1.5),
            gap(0.5),
            k(K::Delete),
            k(K::End),
            k(K::PageDown),
            gap(0.5),
            k(K::Keypad7),
            k(K::Keypad8),
            k(K::Keypad9),
            (Some(K::KeypadAdd), 1.0, 2.0),
        ],
        vec![
            w(K::CapsLock, 1.75),
            k(K::A),
            k(K::S),
            k(K::D),
            k(K::F),
            k(K::G),
            k(K::H),
            k(K::J),
            k(K::K),
            k(K::L),
            k(K::Semicolon),
            k(K::Apostrophe),
            w(K::Enter, 2.25),
            gap(4.0),
            k(K::Keypad4),
            k(K::Keypad5),
            k(K::Keypad6),
        ],
        vec![
            w(K::ShiftLeft, 2.25),
            k(K::Z),
            k(K::X),
            k(K::C),
            k(K::V),
            k(K::B),
            k(K::N),
            k(K::M),
            k(K::Comma),
            k(K::Period),
            k(K::Slash),
            w(K::ShiftRight, 2.75),
            gap(1.5),
            k(K::Up),
            gap(1.5),
            k(K::Keypad1),
            k(K::Keypad2),
            k(K::Keypad3),
            (Some(K::KeypadEnter), 1.0, 2.0),
        ],
        vec![
            w(K::ControlLeft, 1.25),
            w(K::SuperLeft, 1.25),
            w(K::AltLeft, 1.25),
            w(K::Space, 6.25),
            w(K::AltRight, 1.25),
            w(K::SuperRight, 1.25),
            w(K::Menu, 1.25),
            w(K::ControlRight, 1.25),
            gap(0.5),
            k(K::Left),
            k(K::Down),
            k(K::Right),
            gap(0.5),
            w(K::Keypad0, 2.0),
            k(K::KeypadDecimal),
        ],
    ]
}

/// A short name for a keycap.
fn key_name(key: Key) -> String {
    use Key as K;
    // What the key prints in the layout of the system: AZERTY shows A where QWERTY has Q.
    if let Some(printed) = key.printed_text() {
        return printed;
    }
    let name = match key {
        K::World1 => "<",
        K::Escape => "Échap",
        K::Backspace => "Retour",
        K::Enter => "Entrée",
        K::ShiftLeft => "Maj G",
        K::ShiftRight => "Maj D",
        K::ControlLeft => "Ctrl G",
        K::ControlRight => "Ctrl D",
        K::AltLeft => "Alt",
        K::AltRight => "Alt Gr",
        K::SuperLeft | K::SuperRight => "Win",
        K::CapsLock => "Verr. maj",
        K::Space => "Espace",
        K::Up => "Haut",
        K::Down => "Bas",
        K::Left => "Gche",
        K::Right => "Dte",
        K::PrintScreen => "Impr",
        K::ScrollLock => "Arrêt",
        K::Pause => "Pause",
        K::Insert => "Inser",
        K::Delete => "Suppr",
        K::Home => "Début",
        K::End => "Fin",
        K::PageUp => "Pg prec",
        K::PageDown => "Pg suiv",
        K::NumLock => "Num",
        K::GraveAccent => "`",
        K::Minus | K::KeypadSubtract => "-",
        K::Equal => "=",
        K::LeftBracket => "[",
        K::RightBracket => "]",
        K::BackSlash => "\\",
        K::Semicolon => ";",
        K::Apostrophe => "'",
        K::Comma => ",",
        K::Period | K::KeypadDecimal => ".",
        K::Slash | K::KeypadDivide => "/",
        K::KeypadMultiply => "*",
        K::KeypadAdd => "+",
        K::KeypadEnter => "Entr.",
        K::Menu => "Menu",
        other => {
            let name = other.name();
            return name
                .strip_prefix("Number")
                .or_else(|| name.strip_prefix("Keypad"))
                .unwrap_or(name)
                .to_owned();
        }
    };
    name.to_owned()
}

/// The modifier `key` is, and its side.
const fn modifier_of(key: Key) -> Option<(ModifierKey, Side)> {
    match key {
        Key::ControlLeft => Some((ModifierKey::Control, Side::Left)),
        Key::ControlRight => Some((ModifierKey::Control, Side::Right)),
        Key::ShiftLeft => Some((ModifierKey::Shift, Side::Left)),
        Key::ShiftRight => Some((ModifierKey::Shift, Side::Right)),
        Key::AltLeft => Some((ModifierKey::Alt, Side::Left)),
        Key::AltRight => Some((ModifierKey::Alt, Side::Right)),
        _ => None,
    }
}

/// The colours of the keyboard's layers and the pad's Hotkey name.
#[derive(Clone, Copy)]
struct KeyboardLook<'a> {
    palette: &'a Palette,
    hotkey: &'a str,
    /// The layout drawn: ISO or ANSI; none: the system's.
    iso: Option<bool>,
}

/// The keyboard; a click on a key keeps its lines listed under it (`pinned`), a click on one
/// of them goes to where it is set.
#[allow(clippy::too_many_lines)] // one picture, drawn key by key
fn draw_keyboard(
    ui: &Ui,
    frame: &UiFrame<'_>,
    lines: &DeviceLines,
    colours: KeyboardLook<'_>,
    pinned: &mut Option<i32>,
) -> Option<Source> {
    let KeyboardLook {
        palette,
        hotkey,
        iso,
    } = colours;
    let down = |key: Key| {
        frame
            .keyboard
            .is_some_and(|keyboard| keyboard.is_down(key as i32))
    };
    // The modifiers held, each on its side.
    let held_side = |left: Key, right: Key| {
        if down(left) {
            Some(Side::Left)
        } else if down(right) {
            Some(Side::Right)
        } else {
            None
        }
    };
    let held = Modifiers {
        hotkey: false,
        control: held_side(Key::ControlLeft, Key::ControlRight),
        shift: held_side(Key::ShiftLeft, Key::ShiftRight),
        alt: held_side(Key::AltLeft, Key::AltRight),
    };
    let look = Look {
        palette,
        active: held,
        hotkey,
    };
    let line_height = ui.text_line_height();
    let unit = (ui.content_region_avail()[0] / 23.0).clamp(30.0, 52.0);
    let key_height = 4.0 * line_height + 6.0;
    let origin = ui.cursor_screen_pos();
    let rows = keyboard_rows(iso.unwrap_or_else(iso_keyboard));
    #[allow(clippy::cast_precision_loss)] // six rows
    let height = rows.len() as f32 * (key_height + 4.0);
    ui.dummy([unit * 23.0, height]);
    let area_hovered = ui.is_item_hovered();
    let list = ui.get_window_draw_list();
    let mouse = ui.io().mouse_pos;
    let mut hovered: Option<Key> = None;
    for (row_index, row) in rows.iter().enumerate() {
        let mut x = origin[0];
        #[allow(clippy::cast_precision_loss)]
        let y = origin[1] + row_index as f32 * (key_height + 4.0);
        for (key, width, tall) in row {
            let size = [width * unit - 4.0, tall * (key_height + 4.0) - 4.0];
            if let Some(key) = key {
                let a = [x, y];
                let b = [x + size[0], y + size[1]];
                if area_hovered
                    && mouse[0] >= a[0]
                    && mouse[0] < b[0]
                    && mouse[1] >= a[1]
                    && mouse[1] < b[1]
                {
                    hovered = Some(*key);
                    if ui.is_mouse_clicked(imgui::MouseButton::Left) {
                        *pinned = Some(*key as i32);
                    }
                }
                let entry = lines.of(PhysicalControl::key(*key as i32));
                let pressed = down(*key);
                // A modifier takes the colour of the layer it stands for
                // (`assignment_view::modifier_key_layer`).
                let modifier = modifier_of(*key).and_then(|(modifier, side)| {
                    assignment_view::modifier_key_layer(palette, modifier, side, held)
                        .map(|layer| look.colour(layer))
                });
                let (fill, edge) = match (modifier, pressed) {
                    (Some(colour), true) => (colour, [1.0, 1.0, 1.0, 1.0]),
                    (Some(colour), false) => (dim(dim(colour)), colour),
                    (None, true) => (PRESSED, PRESSED_EDGE),
                    (None, false) if entry.is_some() => (ASSIGNED, ASSIGNED_EDGE),
                    (None, false) => (FREE, FREE_EDGE),
                };
                list.add_rect(a, b, fill).filled(true).rounding(4.0).build();
                list.add_rect(a, b, edge).rounding(4.0).build();
                if *pinned == Some(*key as i32) {
                    list.add_rect(a, b, [1.0, 1.0, 1.0, 1.0])
                        .rounding(4.0)
                        .thickness(2.0)
                        .build();
                }
                let name_colour = if pressed && modifier.is_some() {
                    BOX
                } else {
                    DIM
                };
                list.add_text([x + 3.0, y + 2.0], name_colour, key_name(*key));
                if let Some(entry) = entry {
                    // The layer held first, then the key alone, then the other layers.
                    let mut shown: Vec<&Line> = entry.lines.iter().collect();
                    shown.sort_by_key(|line| {
                        (
                            !look.is_active(line.layer),
                            !line.layer.is_base(),
                            line.layer,
                        )
                    });
                    let mut row_y = y + 2.0 + line_height;
                    for line in shown {
                        if row_y + line_height > y + size[1] {
                            break;
                        }
                        let (_, colour) = line_colours(line, look);
                        let text = fit(ui, &line.text, size[0] - 6.0);
                        list.add_text([x + 3.0, row_y], colour, text);
                        row_y += line_height;
                    }
                }
            }
            x += width * unit;
        }
    }
    // The panel under the keyboard draws on the window's draw list too: imgui lends it once.
    drop(list);
    ui.separator();
    let mut clicked = None;
    // What the key pointed at does, in full; else the key clicked last; else every key.
    let shown = hovered
        .or_else(|| pinned.and_then(Key::from_code))
        .and_then(|key| lines.of(PhysicalControl::key(key as i32)).map(|e| (key, e)));
    if let Some((key, entry)) = shown {
        ui.text(key_name(key));
        ui.same_line();
        ui.text_disabled(strings::get("assign.click_line"));
        for line in &entry.lines {
            clicked = clicked.take().or(draw_text_line(ui, line, look));
        }
    } else {
        ui.text_disabled(strings::get("assign.hover"));
        ui.text(strings::get("assign.all_keys"));
        ui.child_window("##all_keys").build(|| {
            for entry in &lines.controls {
                let name = Key::from_code(entry.control.code)
                    .filter(|_| entry.control.is_keyboard())
                    .map_or_else(|| labels::of(entry.control), key_name);
                ui.text_colored(TEXT, name);
                ui.indent();
                for line in &entry.lines {
                    clicked = clicked.take().or(draw_text_line(ui, line, look));
                }
                ui.unindent();
            }
        });
    }
    clicked
}

/// A line as widgets (not on the draw list), for the list under the keyboard, with where it is
/// set; a click on it asks to go there.
fn draw_text_line(ui: &Ui, line: &Line, look: Look<'_>) -> Option<Source> {
    let (prefix, colour) = line_colours(line, look);
    let group = ui.begin_group();
    if !line.layer.is_base() {
        ui.text_colored(prefix, format!("{} +", line.layer.label(look.hotkey)));
        ui.same_line();
    }
    ui.text_colored(colour, &line.text);
    ui.same_line();
    ui.text_disabled(format!("  ({})", source_text(&line.source)));
    group.end();
    if ui.is_item_hovered() {
        let min = ui.item_rect_min();
        let max = ui.item_rect_max();
        ui.get_window_draw_list()
            .add_rect(min, max, HOVERED_LINE)
            .filled(true)
            .rounding(3.0)
            .build();
        ui.tooltip_text(go_text(&line.source));
        if line.source.opens() && ui.is_mouse_clicked(imgui::MouseButton::Left) {
            return Some(line.source.clone());
        }
    }
    None
}

// ------------------------------------------------------------------ the console's side

/// The name of a control of a pad as the Visualiser draws it: its place on the picture of the
/// pad as it is detected, else its generic name.
fn pad_control_name(spots: &[Spot], control: PhysicalControl) -> String {
    spots
        .iter()
        .find(|spot| spot.controls.contains(&control))
        .map_or_else(
            || labels::of(control),
            |spot| {
                if spot.controls.len() > 1 {
                    format!("{} {}", spot.name, short_label(control))
                } else {
                    spot.name.clone()
                }
            },
        )
}

/// The name of a mouse "control" ([`assignment_view::mouse_control`] and the others).
fn mouse_control_name(control: PhysicalControl) -> String {
    let key = if control == assignment_view::mouse_motion() {
        "assign.mouse.motion"
    } else if control == assignment_view::mouse_wheel() {
        "assign.mouse.wheel"
    } else if control == assignment_view::mouse_control(MOUSE_BUTTONS[1]) {
        "assign.mouse.middle"
    } else if control == assignment_view::mouse_control(MOUSE_BUTTONS[2]) {
        "assign.mouse.right"
    } else {
        "assign.mouse.left"
    };
    strings::get(key)
}

/// The spots of the NES pad of the reverse view, its buttons as
/// [`assignment_view::nes_control`]s.
fn nes_spots() -> Vec<Spot> {
    let spot = |button: InputAction, at: [f32; 2], shape: Shape, left: bool| Spot {
        name: crate::ui::controls::nes_button_name(button),
        controls: vec![assignment_view::nes_control(button)],
        at,
        shape,
        left,
    };
    vec![
        spot(
            InputAction::UP,
            [-150.0, -26.0],
            Shape::Rect(22.0, 24.0),
            true,
        ),
        spot(
            InputAction::LEFT,
            [-176.0, 0.0],
            Shape::Rect(24.0, 22.0),
            true,
        ),
        spot(
            InputAction::DOWN,
            [-150.0, 26.0],
            Shape::Rect(22.0, 24.0),
            true,
        ),
        spot(
            InputAction::RIGHT,
            [-124.0, 0.0],
            Shape::Rect(24.0, 22.0),
            true,
        ),
        spot(
            InputAction::SELECT,
            [-30.0, 14.0],
            Shape::Rect(34.0, 12.0),
            false,
        ),
        spot(
            InputAction::START,
            [30.0, 14.0],
            Shape::Rect(34.0, 12.0),
            false,
        ),
        spot(InputAction::B, [118.0, 8.0], Shape::Circle(18.0), false),
        spot(InputAction::A, [168.0, 8.0], Shape::Circle(18.0), false),
    ]
}

fn draw_nes_body(list: &DrawListMut<'_>, c: [f32; 2]) {
    let a = [c[0] - 220.0, c[1] - 70.0];
    let b = [c[0] + 220.0, c[1] + 70.0];
    list.add_rect(a, b, BODY).filled(true).rounding(8.0).build();
    list.add_rect(a, b, BODY_EDGE)
        .rounding(8.0)
        .thickness(2.0)
        .build();
}

/// The "Visualiser (console)" section (owner request, 2026-12-09): the reverse view, the
/// console's devices with the real controls that drive each now. A click on a line goes to
/// where it is set, as in the other Visualiser.
#[allow(clippy::too_many_lines)] // the devices gathered, then each device of the console drawn
pub(crate) fn draw_console(ui: &Ui, model: &mut ControlsModel, frame: &mut UiFrame<'_>) {
    let game = game_context(frame);
    match frame.host.current_game_title() {
        Some(title) if game.in_game => {
            ui.text(strings::format(&strings::get("assign.for_game"), &[title]));
        }
        _ => ui.text(strings::get("assign.global")),
    }
    ui.text_disabled(strings::get("assign.console.legend"));
    let mice = mouse_views(frame, &game);
    let bindings = frame.input.bindings();
    let keyboard = assignment_view::keyboard(bindings, &game);
    let pads: Vec<(PadView, DeviceLines, String, Vec<Spot>)> = pad_views(frame)
        .into_iter()
        .map(|view| {
            let lines = assignment_view::pad(bindings, &view, &game);
            let title = pad_title(frame, &view);
            let detected =
                device_of(frame, &view).map_or(view.column.pad_type, GamepadDevice::pad_type);
            // As the device view draws it: a pad without a mapping has raw codes, named as such.
            let spots = if detected == PadType::WiiRemote {
                wii_spots()
            } else if view.standard {
                pad_spots(detected)
            } else {
                Vec::new()
            };
            (view, lines, title, spots)
        })
        .filter(|(_, lines, _, _)| !lines.is_empty())
        .collect();
    let mouse_lines: Vec<(DeviceLines, String)> = mice
        .iter()
        .map(|(view, title)| (assignment_view::mouse(bindings, &game, view), title.clone()))
        .collect();
    // No picture of the keyboard here: what the key prints, else its full name (the keypad's
    // keys apart from the others).
    let key_label = |control: PhysicalControl| {
        Key::from_code(control.code)
            .and_then(Key::printed_text)
            .unwrap_or_else(|| labels::of(control))
    };
    let pad_labels: Vec<Box<dyn Fn(PhysicalControl) -> String + '_>> = pads
        .iter()
        .map(|(_, _, _, spots)| {
            Box::new(move |control: PhysicalControl| pad_control_name(spots, control))
                as Box<dyn Fn(PhysicalControl) -> String>
        })
        .collect();
    let mouse_label = mouse_control_name;
    let mut devices = vec![assignment_view::ConsoleDevice {
        name: strings::get("assign.tab.keyboard"),
        lines: &keyboard,
        label: &key_label,
    }];
    for ((_, lines, title, _), label) in pads.iter().zip(&pad_labels) {
        devices.push(assignment_view::ConsoleDevice {
            name: title.clone(),
            lines,
            label: label.as_ref(),
        });
    }
    for (lines, title) in &mouse_lines {
        devices.push(assignment_view::ConsoleDevice {
            name: title.clone(),
            lines,
            label: &mouse_label,
        });
    }
    let shown_players = if game.four_players { 4 } else { 2 };
    let view = assignment_view::console_view(&devices, shown_players);
    let all_lines = view
        .players
        .iter()
        .map(|(_, lines)| lines)
        .chain(std::iter::once(&keyboard));
    let palette = Palette::of_devices(all_lines.chain(pads.iter().map(|(_, lines, _, _)| lines)));
    let hotkey = assignment_view::hotkey_name(bindings.hotkey_button());
    draw_legend(ui, &palette, &hotkey);
    let look = Look {
        palette: &palette,
        active: Modifiers::default(),
        hotkey: &hotkey,
    };
    let mut clicked: Option<Source> = None;
    if let Some(_bar) = ui.tab_bar("##console_tabs") {
        for (player, lines) in &view.players {
            let mut title = strings::format(
                &strings::get("assign.console.pad"),
                &[&(player + 1).to_string()],
            );
            // A port that holds an accessory carries no pad.
            if !game.nes_reaches(*player) {
                title = strings::format(&strings::get("assign.console.pad_off"), &[&title]);
            }
            if let Some(_tab) = ui.tab_item(format!("{title}##nes{player}")) {
                if !game.nes_reaches(*player) {
                    ui.text_disabled(strings::get("assign.console.port_taken"));
                }
                clicked = clicked.take().or(draw_device(
                    ui,
                    &nes_spots(),
                    lines,
                    look,
                    &|_| 0.0,
                    None,
                    &draw_nes_body,
                ));
            }
        }
        for (group, parts) in &view.groups {
            let title = match group {
                // A tab of settings shared by two devices: the one of the game.
                // The game's gun is a Bandai Hyper Shot.
                assignment_view::ConsoleGroup::Accessory(ZapperSlot::Main)
                    if game.hyper_shot && game.zapper_ports == [false, true] =>
                {
                    strings::get("assign.slot.bandai")
                }
                assignment_view::ConsoleGroup::Accessory(ZapperSlot::Mouse)
                    if game.tablet && !game.snes_mouse =>
                {
                    strings::get("assign.console.tablet")
                }
                assignment_view::ConsoleGroup::Accessory(ZapperSlot::Paddle)
                    if game.accessories.pachinko && !game.accessories.paddle =>
                {
                    strings::get("assign.console.pachinko")
                }
                assignment_view::ConsoleGroup::Accessory(slot) => {
                    strings::get(&format!("assign.slot.{}", slot.key()))
                }
                assignment_view::ConsoleGroup::Microphone => strings::get("assign.microphone"),
                assignment_view::ConsoleGroup::Robot => strings::get("assign.console.robot"),
                assignment_view::ConsoleGroup::Emulator => strings::get("assign.console.emulator"),
            };
            if let Some(_tab) = ui.tab_item(format!("{title}##group{group:?}")) {
                ui.child_window("##console_group").build(|| {
                    for (what, lines) in parts {
                        ui.text_colored(TEXT, what);
                        ui.indent();
                        for line in lines {
                            clicked = clicked.take().or(draw_text_line(ui, line, look));
                        }
                        ui.unindent();
                        ui.spacing();
                    }
                });
            }
        }
    }
    if let Some(source) = clicked {
        model.reveal(source);
    }
}

// ------------------------------------------------------------------ the gallery

/// One picture of the Visualiser, drawn alone with the global bindings (`--ui-shots` with the
/// Visualiser's plan: the owner reviews each picture).
pub(crate) fn draw_gallery(
    ui: &Ui,
    frame: &mut UiFrame<'_>,
    item: crate::ui::controls::GalleryItem,
) {
    use crate::ui::controls::GalleryItem;
    let global = GameContext {
        keyboard_plays_player_one: true,
        ..GameContext::default()
    };
    let hotkey = assignment_view::hotkey_name(frame.input.bindings().hotkey_button());
    match item {
        GalleryItem::Pad(pad_type) => {
            let view = PadView {
                column: Column {
                    pad_type,
                    identity: None,
                },
                player: Some(0),
                standard: pad_type != PadType::Unmapped,
                sdl: pad_type != PadType::WiiRemote,
                stored_type: pad_type,
                shakes: false,
            };
            let lines = assignment_view::pad(frame.input.bindings(), &view, &global);
            let palette = Palette::of_devices([&lines]);
            ui.text(crate::ui::controls::pad_type_name(pad_type));
            draw_legend(ui, &palette, &hotkey);
            let look = Look {
                palette: &palette,
                active: Modifiers::default(),
                hotkey: &hotkey,
            };
            let _ = draw_pad(ui, frame, &view, &lines, look, false);
        }
        GalleryItem::Keyboard { iso } => {
            let lines = assignment_view::keyboard(frame.input.bindings(), &global);
            let palette = Palette::of_devices([&lines]);
            draw_legend(ui, &palette, &hotkey);
            let look = KeyboardLook {
                palette: &palette,
                hotkey: &hotkey,
                iso: Some(iso),
            };
            let _ = draw_keyboard(ui, frame, &lines, look, &mut None);
        }
        GalleryItem::Mouse => {
            // A game with a Zapper on port 2, aimed with the pointer.
            let game = GameContext {
                in_game: true,
                zapper_ports: [false, true],
                port_taken: [false, true],
                ..global
            };
            let lines = assignment_view::mouse(frame.input.bindings(), &game, &MouseView::System);
            let palette = Palette::of_devices([&lines]);
            let look = Look {
                palette: &palette,
                active: Modifiers::default(),
                hotkey: &hotkey,
            };
            let _ = draw_mouse(ui, frame, &game, &MouseView::System, look);
        }
        GalleryItem::NesPad => {
            let bindings = frame.input.bindings();
            let keyboard = assignment_view::keyboard(bindings, &global);
            let view = PadView {
                column: Column {
                    pad_type: PadType::Xbox,
                    identity: None,
                },
                player: Some(0),
                standard: true,
                sdl: true,
                stored_type: PadType::Xbox,
                shakes: false,
            };
            let pad = assignment_view::pad(bindings, &view, &global);
            let spots = pad_spots(PadType::Xbox);
            let key_label = |control: PhysicalControl| {
                Key::from_code(control.code)
                    .and_then(Key::printed_text)
                    .unwrap_or_else(|| labels::of(control))
            };
            let pad_label = |control: PhysicalControl| pad_control_name(&spots, control);
            let devices = [
                assignment_view::ConsoleDevice {
                    name: strings::get("assign.tab.keyboard"),
                    lines: &keyboard,
                    label: &key_label,
                },
                assignment_view::ConsoleDevice {
                    name: crate::ui::controls::pad_type_name(PadType::Xbox),
                    lines: &pad,
                    label: &pad_label,
                },
            ];
            let console = assignment_view::console_view(&devices, 2);
            let lines = &console.players[0].1;
            let palette = Palette::of_devices([lines]);
            ui.text(strings::format(&strings::get("assign.console.pad"), &["1"]));
            draw_legend(ui, &palette, &hotkey);
            let look = Look {
                palette: &palette,
                active: Modifiers::default(),
                hotkey: &hotkey,
            };
            let _ = draw_device(
                ui,
                &nes_spots(),
                lines,
                look,
                &|_| 0.0,
                None,
                &draw_nes_body,
            );
        }
    }
}
