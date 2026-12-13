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
use crate::input::zapper_config::{ButtonBox, ZapperAction, ZapperSlot, BUTTON_BOXES};
use crate::ui::assignment_view::Source;
use crate::ui::assignment_view::{
    self, ControlLines, DeviceLines, GameContext, Line, ModifierKey, Modifiers, MouseView, Origin,
    PadView, Palette, Side, HOTKEY_COLOUR, MOUSE_BUTTONS,
};
use crate::ui::assignment_view::{BarcodeReader, ConsoleGroup, Part};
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

impl Shape {
    /// The shape at the scale of its picture.
    fn scaled(self, scale: f32) -> Self {
        match self {
            Self::Circle(radius) => Self::Circle(radius * scale),
            Self::Rect(w, h) => Self::Rect(w * scale, h * scale),
            Self::Cross(arm) => Self::Cross(arm * scale),
        }
    }
}

/// The room a picture takes at scale 1, its callouts apart.
const PICTURE_SIZE: [f32; 2] = [480.0, 400.0];

/// The narrowest callout: its lines are cut to fit.
const MIN_CALLOUT: f32 = 190.0;

/// Under this scale a picture is too small to read: its controls are listed instead.
const MIN_SCALE: f32 = 0.5;

/// A large window draws the pictures larger, up to this.
const MAX_SCALE: f32 = 1.4;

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
    wrapped_disabled(ui, &strings::get("assign.legend"));
    let bindings = frame.input.bindings();
    let keyboard = assignment_view::keyboard(bindings, &game);
    let pads: Vec<(PadView, DeviceLines)> = pad_views(frame)
        .into_iter()
        .map(|view| {
            let lines = pad_lines(frame, &view, &game);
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
            pachinko: host.expects_lever(),
            paddle: host.has_paddle(),
        },
        konami_hyper_shot: host.expects_konami_hyper_shot(),
        button_box: host.expected_button_box(),
        mat: matches!(
            accessory,
            Accessory::PowerPad { .. } | Accessory::FamilyTrainer { .. }
        ),
        snes_mouse: matches!(accessory, Accessory::SnesMouse),
        family_trainer: matches!(accessory, Accessory::FamilyTrainer { .. }),
        mat_side_b: matches!(
            accessory,
            Accessory::PowerPad { side_b: true } | Accessory::FamilyTrainer { side_b: true }
        ),
        paddle_famicom: matches!(accessory, Accessory::VausFamicom),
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
        keyboard: host.typing_keyboard(),
        typing: host.keyboard_typing(),
        moguraa: host.expects_moguraa(),
        city_patrolman: host.expects_city_patrolman(),
        abl_pinball: host.expects_abl_pinball(),
        other_mouse: if host.um6578_ps2().is_some() {
            Some(assignment_view::OtherMouse::Ps2)
        } else if host.subor_mouse().is_some() {
            Some(assignment_view::OtherMouse::Subor)
        } else {
            None
        },
        barcode: if host.expects_barcode_battler() {
            Some(BarcodeReader::Battler)
        } else if host.reads_barcodes() {
            Some(BarcodeReader::Datach)
        } else {
            None
        },
    }
}

/// The name of the camera the settings name (`named`); none without one, or in a build without
/// the camera.
fn camera_name(named: &str) -> Option<String> {
    #[cfg(feature = "camera")]
    {
        crate::barcode_camera::chosen_device(named).map(|device| device.name)
    }
    #[cfg(not(feature = "camera"))]
    {
        let _ = named;
        None
    }
}

/// Lot BARCODE: the camera that reads the cards, as a device of the console's side, when the
/// game reads cards and the camera is chosen: its name, and its one line.
fn barcode_camera_lines(frame: &UiFrame<'_>, game: &GameContext) -> Option<(String, DeviceLines)> {
    use zax_settings::catalogue::SettingId;
    game.barcode?;
    let settings = frame.host.settings();
    if !settings.get(SettingId::InputBarcodeCamera).as_bool() {
        return None;
    }
    let name = camera_name(settings.get(SettingId::InputBarcodeCameraDevice).as_text())?;
    let lines = DeviceLines {
        controls: Vec::new(),
        notes: vec![Line {
            layer: Modifiers::default(),
            text: strings::get("assign.barcode.reads"),
            origin: assignment_view::Origin::Global,
            source: Source::Fixed("assign.fixed.barcode_camera"),
            target: assignment_view::Target::Barcode,
        }],
    };
    Some((
        strings::format(&strings::get("assign.barcode.camera"), &[&name]),
        lines,
    ))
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
        layer_active(self.active, layer)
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
    // A part of a console device (the knob turned one way, an action of a tab).
    if control.code >= 100 && control.kind == Kind::Button {
        if let Some(name) = console_part_name(control) {
            return name;
        }
    }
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

/// The places of a Wii Remote held sideways, and of its Nunchuk when it has one.
fn wii_spots(nunchuk: bool) -> Vec<Spot> {
    let nunchuk_controls = nunchuk_controls();
    let mut spots = remote_spots();
    if !nunchuk {
        spots.retain(|spot| {
            !spot
                .controls
                .iter()
                .any(|control| nunchuk_controls.contains(control))
        });
    }
    spots
}

/// What a Wii Remote holds now: its extension says which of its controls exist.
#[derive(Clone, Copy, PartialEq, Eq)]
enum WiiHeld {
    Alone,
    Nunchuk,
    Classic,
}

/// What the pad `device` holds, when it is a Wii Remote.
fn wii_held(device: Option<&dyn GamepadDevice>) -> Option<WiiHeld> {
    use zax_platform::input::wiimote::session::ExtensionState;
    let remote = device?.wii_remote()?;
    Some(match remote.state().extension {
        Some(ExtensionState::Nunchuk(..)) => WiiHeld::Nunchuk,
        Some(ExtensionState::Classic(..)) => WiiHeld::Classic,
        _ => WiiHeld::Alone,
    })
}

/// The controls a Nunchuk gives a Wii Remote, on the standard numbering.
fn nunchuk_controls() -> Vec<PhysicalControl> {
    vec![
        PhysicalControl::axis_negative(pad::LEFT_STICK_X),
        PhysicalControl::axis_positive(pad::LEFT_STICK_X),
        PhysicalControl::axis_negative(pad::LEFT_STICK_Y),
        PhysicalControl::axis_positive(pad::LEFT_STICK_Y),
        PhysicalControl::button(pad::LEFT_BUMPER),
        PhysicalControl::trigger(pad::LEFT_TRIGGER),
    ]
}

/// The controls of a Wii Remote alone, on the standard numbering.
fn remote_controls() -> Vec<PhysicalControl> {
    [
        pad::D_PAD_UP,
        pad::D_PAD_DOWN,
        pad::D_PAD_LEFT,
        pad::D_PAD_RIGHT,
        pad::SOUTH,
        pad::EAST,
        pad::NORTH,
        pad::WEST,
        pad::BACK,
        pad::START,
        pad::GUIDE,
    ]
    .into_iter()
    .map(PhysicalControl::button)
    .collect()
}

/// The lines of a pad as it is plugged now: a Wii Remote without a Nunchuk loses the lines of
/// the Nunchuk's controls, which cannot act (owner report, 2026-12-09).
fn pad_lines(frame: &UiFrame<'_>, view: &PadView, game: &GameContext) -> DeviceLines {
    let mut lines = assignment_view::pad(frame.input.bindings(), view, game);
    let present = match wii_held(device_of(frame, view)) {
        Some(WiiHeld::Alone) => remote_controls(),
        Some(WiiHeld::Nunchuk) => {
            let mut controls = remote_controls();
            controls.extend(nunchuk_controls());
            controls
        }
        // A Classic Controller has every control of a standard pad; an unplugged remote is
        // shown with all its settings.
        Some(WiiHeld::Classic) | None => return lines,
    };
    let present: Vec<PhysicalControl> = present.iter().map(|control| control.plain()).collect();
    lines
        .controls
        .retain(|entry| present.contains(&entry.control.plain()));
    lines
}

/// How a pad is drawn: its places, and its body (a Wii Remote, with its Nunchuk or not).
#[derive(Clone, Copy, PartialEq, Eq)]
enum PadBody {
    Pad,
    Wii { nunchuk: bool },
}

/// The picture of a pad as it is plugged: a Wii Remote is drawn with what it holds, a Classic
/// Controller as a pad; a pad without a mapping has raw codes, not the standard pad's places,
/// and is listed only.
fn pad_picture(frame: &UiFrame<'_>, view: &PadView) -> (Vec<Spot>, PadBody) {
    let device = device_of(frame, view);
    let detected = device.map_or(view.column.pad_type, GamepadDevice::pad_type);
    if detected == PadType::WiiRemote {
        return match wii_held(device) {
            Some(WiiHeld::Classic) => (pad_spots(PadType::Nintendo), PadBody::Pad),
            Some(WiiHeld::Alone) => (wii_spots(false), PadBody::Wii { nunchuk: false }),
            Some(WiiHeld::Nunchuk) | None => (wii_spots(true), PadBody::Wii { nunchuk: true }),
        };
    }
    if view.standard {
        (pad_spots(detected), PadBody::Pad)
    } else {
        (Vec::new(), PadBody::Pad)
    }
}

/// Every place of a Wii Remote and of its Nunchuk.
fn remote_spots() -> Vec<Spot> {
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
            "-".to_owned(),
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
    let (spots, body) = pad_picture(frame, view);
    let picture = |p: &Pen<'_, '_>| match body {
        PadBody::Wii { nunchuk } => draw_wii_body(p, nunchuk),
        PadBody::Pad => draw_pad_body(p),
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
    draw_battery(ui, device);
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

fn draw_pad_body(p: &Pen<'_, '_>) {
    p.disc([-165.0, 45.0], 75.0, BODY);
    p.disc([165.0, 45.0], 75.0, BODY);
    p.fill([-230.0, -115.0], [230.0, 40.0], BODY, 60.0);
    p.edge([-230.0, -115.0], [230.0, 40.0], BODY_EDGE, 60.0, 2.0);
}

fn draw_wii_body(p: &Pen<'_, '_>, nunchuk: bool) {
    // The remote held sideways, the Nunchuk below it when it has one.
    p.fill([-210.0, -80.0], [210.0, 0.0], BODY, 30.0);
    p.edge([-210.0, -80.0], [210.0, 0.0], BODY_EDGE, 30.0, 2.0);
    if nunchuk {
        p.fill([-100.0, 80.0], [40.0, 150.0], BODY, 30.0);
    }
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
    picture: &dyn Fn(&Pen<'_, '_>),
) -> Option<Source> {
    let line_height = ui.text_line_height_with_spacing();
    let origin = ui.cursor_screen_pos();
    let avail = ui.content_region_avail();
    // The window's room sets the callouts' width and the picture's scale: a narrow window
    // lists the controls instead.
    let callout = (avail[0] * 0.27).clamp(MIN_CALLOUT, CALLOUT);
    let width_scale = (avail[0] - 2.0 * callout) / PICTURE_SIZE[0];
    if width_scale < MIN_SCALE {
        return draw_spot_list(ui, spots, lines, look);
    }
    let height_scale = ((avail[1] - 10.0) / PICTURE_SIZE[1]).max(MIN_SCALE);
    let scale = width_scale.min(height_scale).min(MAX_SCALE);
    let width = avail[0];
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
    let height = column_height(true)
        .max(column_height(false))
        .max(PICTURE_SIZE[1] * scale + 20.0);
    ui.dummy([width, height]);
    let area_hovered = ui.is_item_hovered();
    let mouse = ui.io().mouse_pos;
    let mut clicked = None;
    let list = ui.get_window_draw_list();
    let centre = [
        origin[0] + width * 0.5,
        origin[1] + height * 0.5 + 40.0 * scale.min(1.0),
    ];
    picture(&Pen::new(&list, centre, scale));
    let mut top = [origin[1], origin[1]];
    for (spot, found) in spots.iter().zip(&collected) {
        let at = [
            centre[0] + spot.at[0] * scale,
            centre[1] + spot.at[1] * scale,
        ];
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
        draw_shape(&list, at, spot.shape.scaled(scale), fill, edge);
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
            origin[0] + width - callout
        };
        let y = top[side];
        top[side] += box_height + 6.0;
        let box_edge = if pressed > 0.34 {
            PRESSED_EDGE
        } else {
            BOX_EDGE
        };
        list.add_rect([x, y], [x + callout, y + box_height], BOX)
            .filled(true)
            .rounding(5.0)
            .build();
        list.add_rect([x, y], [x + callout, y + box_height], box_edge)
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
            let b = [x + callout - 2.0, row + line_height - 1.0];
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
            draw_line(ui, &list, [x + 8.0, row], callout - 16.0, line, look);
        }
        let from = if spot.left {
            [x + callout, y + box_height * 0.5]
        } else {
            [x, y + box_height * 0.5]
        };
        let leader = if pressed > 0.34 { PRESSED } else { LEADER };
        let elbow = [
            at[0] + (if spot.left { -30.0 } else { 30.0 }) * scale,
            from[1],
        ];
        list.add_line(from, elbow, leader).build();
        list.add_line(elbow, at, leader).build();
    }
    clicked
}

/// A device too narrow to draw: each place of the picture with its lines, as text. Returns
/// where the line clicked is set.
fn draw_spot_list(ui: &Ui, spots: &[Spot], lines: &DeviceLines, look: Look<'_>) -> Option<Source> {
    let mut clicked = None;
    for spot in spots {
        ui.text_colored(TEXT, &spot.name);
        ui.indent();
        let found = spot_lines(spot, lines);
        if found.is_empty() {
            ui.text_disabled(strings::get("assign.free"));
        }
        for line in &found {
            clicked = clicked.take().or(draw_text_line(ui, line, look));
        }
        ui.unindent();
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
        Source::Modem => format!(
            "{} > {}",
            section(ControlsSection::Accessories),
            strings::get(crate::ui::keys::NET_MODEM_HEADING)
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
        Source::Fixed("assign.fixed.barcode_camera") => format!(
            "{} > {}",
            section(ControlsSection::Accessories),
            strings::get("controls.barcode")
        ),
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
    let down = mouse_down(ui, frame, view);
    let value = |control: PhysicalControl| mouse_value(down, control);
    let picture = |p: &Pen<'_, '_>| {
        p.fill([-60.0, -110.0], [60.0, 90.0], BODY, 55.0);
        p.edge([-60.0, -110.0], [60.0, 90.0], BODY_EDGE, 55.0, 2.0);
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
    let avail = ui.content_region_avail()[0];
    let unit = (avail / 23.0).clamp(30.0, 52.0);
    let key_height = 4.0 * line_height + 6.0;
    let origin = ui.cursor_screen_pos();
    // Too narrow for the keys: only their list, under.
    let rows = if avail >= 23.0 * 30.0 {
        keyboard_rows(iso.unwrap_or_else(iso_keyboard))
    } else {
        Vec::new()
    };
    #[allow(clippy::cast_precision_loss)] // six rows
    let height = rows.len() as f32 * (key_height + 4.0);
    ui.dummy([(unit * 23.0).min(avail), height]);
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

fn draw_nes_body(p: &Pen<'_, '_>) {
    p.fill([-220.0, -70.0], [220.0, 70.0], BODY, 8.0);
    p.edge([-220.0, -70.0], [220.0, 70.0], BODY_EDGE, 8.0, 2.0);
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
    wrapped_disabled(ui, &strings::get("assign.console.legend"));
    let mice = mouse_views(frame, &game);
    let mice_down: Vec<[bool; 3]> = mice
        .iter()
        .map(|(view, _)| mouse_down(ui, frame, view))
        .collect();
    let bindings = frame.input.bindings();
    let keyboard = assignment_view::keyboard(bindings, &game);
    let pads: Vec<(PadView, DeviceLines, String, Vec<Spot>)> = pad_views(frame)
        .into_iter()
        .map(|view| {
            let lines = pad_lines(frame, &view, &game);
            let title = pad_title(frame, &view);
            // As the device view draws it.
            let (spots, _) = pad_picture(frame, &view);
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
    let camera = barcode_camera_lines(frame, &game);
    let no_label = |_: PhysicalControl| String::new();
    let mut devices = vec![assignment_view::ConsoleDevice {
        name: strings::get("assign.tab.keyboard"),
        lines: &keyboard,
        label: &key_label,
    }];
    if let Some((name, lines)) = &camera {
        devices.push(assignment_view::ConsoleDevice {
            name: name.clone(),
            lines,
            label: &no_label,
        });
    }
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
    // What reaches the console now (owner report, 2026-12-09: pressing a key lit nothing on
    // this side): each device kept to its controls held, in the layer held, through the same
    // view.
    let hotkey_button = bindings.hotkey_button();
    let live_keyboard = held_lines(&keyboard, keyboard_held(frame), &|control| {
        control.is_keyboard()
            && frame
                .keyboard
                .is_some_and(|keyboard| keyboard.is_down(control.code))
    });
    let live_pads: Vec<DeviceLines> = pads
        .iter()
        .map(|(view, lines, _, _)| {
            let device = device_of(frame, view);
            let value =
                |control: PhysicalControl| device.map_or(0.0, |device| device.value(control));
            // As the device view: the layer button on a pad with a mapping, or Guide on any.
            let layer = (view.standard
                || hotkey_button == crate::input::hotkey::HotkeyButton::Guide)
                && hotkey_button
                    .control()
                    .is_some_and(|control| value(control) > 0.5);
            let active = if layer {
                Modifiers::HOTKEY
            } else {
                Modifiers::default()
            };
            held_lines(lines, active, &|control| value(control) > 0.5)
        })
        .collect();
    let live_mice: Vec<DeviceLines> = mice_down
        .iter()
        .zip(&mouse_lines)
        .map(|(down, (lines, _))| {
            held_lines(lines, Modifiers::default(), &|control| {
                mouse_value(*down, control) > 0.5
            })
        })
        .collect();
    let mut live_devices = vec![assignment_view::ConsoleDevice {
        name: String::new(),
        lines: &live_keyboard,
        label: &key_label,
    }];
    for (lines, label) in live_pads.iter().zip(&pad_labels) {
        live_devices.push(assignment_view::ConsoleDevice {
            name: String::new(),
            lines,
            label: label.as_ref(),
        });
    }
    for lines in &live_mice {
        live_devices.push(assignment_view::ConsoleDevice {
            name: String::new(),
            lines,
            label: &mouse_label,
        });
    }
    let live = assignment_view::console_view(&live_devices, shown_players);
    let lit = |lines: Option<&DeviceLines>, control: PhysicalControl| {
        if lines.is_some_and(|lines| lines.of(control).is_some()) {
            1.0
        } else {
            0.0
        }
    };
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
                let held = live
                    .players
                    .iter()
                    .find(|(own, _)| own == player)
                    .map(|(_, lines)| lines);
                clicked = clicked.take().or(draw_device(
                    ui,
                    &nes_spots(),
                    lines,
                    look,
                    &|control| lit(held, control),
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
                // Lot UM6578: City Patrolman's gun.
                assignment_view::ConsoleGroup::Accessory(ZapperSlot::Main)
                    if game.city_patrolman =>
                {
                    strings::get("assign.slot.city_patrolman")
                }
                // The mice the PC mouse moves beside the pads.
                assignment_view::ConsoleGroup::Accessory(ZapperSlot::Mouse)
                    if !game.snes_mouse && game.other_mouse.is_some() =>
                {
                    strings::get(match game.other_mouse {
                        Some(assignment_view::OtherMouse::Subor) => "assign.console.subor_mouse",
                        _ => "assign.console.ps2_mouse",
                    })
                }
                assignment_view::ConsoleGroup::Accessory(ZapperSlot::Mouse)
                    if game.tablet && !game.snes_mouse =>
                {
                    strings::get("assign.console.tablet")
                }
                // NES20DB step 7e: ABL Pinball's controller, in the pachinko's tab.
                assignment_view::ConsoleGroup::Accessory(ZapperSlot::Paddle)
                    if game.abl_pinball =>
                {
                    strings::get("assign.console.abl_pinball")
                }
                assignment_view::ConsoleGroup::Accessory(ZapperSlot::Paddle)
                    if game.accessories.pachinko && !game.accessories.paddle =>
                {
                    strings::get("assign.console.pachinko")
                }
                assignment_view::ConsoleGroup::Accessory(ZapperSlot::Mat) if game.moguraa => {
                    strings::get("assign.console.moguraa")
                }
                // Lot FNS-MODEM: a network cartridge's box is the network controller.
                assignment_view::ConsoleGroup::Accessory(ZapperSlot::ButtonBoxes)
                    if game.button_box == Some(ButtonBox::NetworkController) =>
                {
                    strings::get("controls.box.network")
                }
                assignment_view::ConsoleGroup::Accessory(slot) => {
                    strings::get(&format!("assign.slot.{}", slot.key()))
                }
                assignment_view::ConsoleGroup::Microphone => strings::get("assign.microphone"),
                assignment_view::ConsoleGroup::Robot => strings::get("assign.console.robot"),
                assignment_view::ConsoleGroup::Barcode => barcode_title(game.barcode),
                assignment_view::ConsoleGroup::Keyboard => keyboard_title(game.keyboard),
                assignment_view::ConsoleGroup::Emulator => strings::get("assign.console.emulator"),
            };
            // The shots' plan opens the group its variable names (`ZAXNES_SHOTS_GROUP`).
            let flags = if std::env::var("ZAXNES_SHOTS_GROUP")
                .is_ok_and(|wanted| format!("{group:?}").contains(&wanted))
            {
                imgui::TabItemFlags::SET_SELECTED
            } else {
                imgui::TabItemFlags::empty()
            };
            if let Some(_tab) = imgui::TabItem::new(format!("{title}##group{group:?}"))
                .flags(flags)
                .begin(ui)
            {
                // Lot FNS-MODEM: the network controller goes with the adapter's modem, an
                // accessory with no control: its state, and a way to its page.
                if *group == assignment_view::ConsoleGroup::Accessory(ZapperSlot::ButtonBoxes)
                    && game.button_box == Some(ButtonBox::NetworkController)
                {
                    clicked = clicked.take().or(draw_modem_line(ui, frame.host));
                }
                // The device drawn, each of its parts with the real controls on it.
                let picture = view
                    .pictures
                    .iter()
                    .find(|(own, _)| own == group)
                    .map(|(_, lines)| lines);
                if let (Some((mut spots, body)), Some(lines)) =
                    (console_picture(*group, &game), picture)
                {
                    // What no part of the picture stands for, on a spot of its own.
                    let placed: Vec<PhysicalControl> = spots
                        .iter()
                        .flat_map(|spot| spot.controls.clone())
                        .collect();
                    let unplaced: Vec<PhysicalControl> = lines
                        .controls
                        .iter()
                        .map(|entry| entry.control)
                        .filter(|control| !placed.contains(control))
                        .collect();
                    if !unplaced.is_empty() {
                        spots.push(Spot {
                            name: strings::get("assign.other_controls"),
                            controls: unplaced,
                            at: [0.0, 170.0],
                            shape: Shape::Circle(8.0),
                            left: false,
                        });
                    }
                    let held = live
                        .pictures
                        .iter()
                        .find(|(own, _)| own == group)
                        .map(|(_, lines)| lines);
                    clicked = clicked.take().or(draw_device(
                        ui,
                        &spots,
                        lines,
                        look,
                        &|control| lit(held, control),
                        None,
                        &body,
                    ));
                    continue;
                }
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
    // Lot NES20DB 10i: the cartridge, its switches drawn as they are now and flipped here.
    if super::super::cartridge_switches::current(frame.host).is_some() {
        ui.spacing();
        ui.separator();
        super::super::cartridge_switches::draw_picture(ui, frame.host);
    }
    if let Some(source) = clicked {
        model.reveal(source);
    }
}

/// Lot FNS-MODEM: the modem's line of the network controller's tab: what its call does, the
/// server it dials, and a button to its page of the accessories.
fn draw_modem_line(ui: &Ui, host: &crate::application::AppHost) -> Option<Source> {
    use zax_settings::catalogue::SettingId;
    let state = host
        .fns_modem_state()
        .unwrap_or_else(|| strings::get(crate::ui::keys::NET_MODEM_NO_GAME));
    let server = host.settings().get(SettingId::NetModemServer).as_text().trim().to_owned();
    let server = if server.is_empty() {
        strings::get("controls.modem.own_server")
    } else {
        server
    };
    ui.text(strings::format(
        &strings::get("controls.modem.line"),
        &[&state, &server],
    ));
    ui.same_line();
    let open = ui.small_button(strings::get("controls.modem.open"));
    ui.spacing();
    open.then_some(Source::Modem)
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
        GalleryItem::ConsoleDevice(rank) => draw_gallery_device(ui, frame, rank, &hotkey),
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

// ------------------------------------------------------------------ the console's devices

/// The colours of the console's devices.
const NES_GREY: [f32; 4] = [0.62, 0.62, 0.6, 1.0];
const NES_DARK: [f32; 4] = [0.18, 0.18, 0.19, 1.0];
const MAT_WHITE: [f32; 4] = [0.86, 0.88, 0.9, 1.0];
const MAT_LINE: [f32; 4] = [0.35, 0.55, 0.85, 1.0];
const PAD_BLUE: [f32; 4] = [0.2, 0.5, 0.85, 1.0];
const PAD_RED: [f32; 4] = [0.85, 0.22, 0.2, 1.0];
/// Lot BARCODE: the Datach's base unit, a card, the Barcode Battler II and its screen.
const DATACH_GREY: [f32; 4] = [0.3, 0.31, 0.34, 1.0];
const CARD_WHITE: [f32; 4] = [0.93, 0.93, 0.9, 1.0];
const BATTLER_WHITE: [f32; 4] = [0.82, 0.82, 0.78, 1.0];
const BATTLER_SCREEN: [f32; 4] = [0.45, 0.53, 0.4, 1.0];
const ZAPPER_ORANGE: [f32; 4] = [0.95, 0.55, 0.18, 1.0];

/// The spot of a part of a console device.
fn part_spot(part: Part, name: String, at: [f32; 2], shape: Shape, left: bool) -> Spot {
    Spot {
        name,
        controls: vec![part.control()],
        at,
        shape,
        left,
    }
}

/// The spot of an action of an accessory's tab, named as its tab names it.
fn action_spot(action: ZapperAction, at: [f32; 2], shape: Shape, left: bool) -> Spot {
    part_spot(
        Part::Action(action),
        crate::ui::controls::capture::zapper_action_name(action),
        at,
        shape,
        left,
    )
}

/// A picture of the console's side: the device's body drawn around its centre.
type Body = fn(&Pen<'_, '_>);

/// The picture of a console device of the game in play, and its spots; none for the
/// emulator, which is no device.
fn console_picture(group: ConsoleGroup, game: &GameContext) -> Option<(Vec<Spot>, Body)> {
    use crate::input::zapper_config::{GunButton, RunnerButton};
    let text = |key: &str| strings::get(key);
    Some(match group {
        ConsoleGroup::Accessory(ZapperSlot::Main | ZapperSlot::Second) => {
            let mut spots = vec![
                action_spot(
                    ZapperAction::Trigger,
                    [-40.0, 40.0],
                    Shape::Rect(14.0, 26.0),
                    true,
                ),
                if game.city_patrolman {
                    // City Patrolman's reload: the shot off the screen (FIDELITY-LEADS UM5).
                    part_spot(
                        Part::Action(ZapperAction::Offscreen),
                        text("assign.part.reload"),
                        [190.0, -60.0],
                        Shape::Circle(12.0),
                        false,
                    )
                } else {
                    action_spot(
                        ZapperAction::Offscreen,
                        [190.0, -60.0],
                        Shape::Circle(12.0),
                        false,
                    )
                },
                part_spot(
                    Part::Aim,
                    text("assign.part.aim"),
                    [150.0, -60.0],
                    Shape::Circle(16.0),
                    false,
                ),
            ];
            let bandai = group == ConsoleGroup::Accessory(ZapperSlot::Main)
                && game.hyper_shot
                && game.zapper_ports == [false, true];
            if bandai {
                // The Hyper Shot's own buttons, on the side of its body.
                let buttons = [
                    (GunButton::Up, [-20.0, -80.0]),
                    (GunButton::Down, [-20.0, -40.0]),
                    (GunButton::Left, [-40.0, -60.0]),
                    (GunButton::Right, [0.0, -60.0]),
                    (GunButton::Grenade, [60.0, -60.0]),
                    (GunButton::Select, [30.0, -30.0]),
                    (GunButton::Start, [70.0, -30.0]),
                ];
                for (button, at) in buttons {
                    spots.push(action_spot(
                        ZapperAction::Button(button),
                        at,
                        Shape::Circle(9.0),
                        at[0] < 20.0,
                    ));
                }
                (spots, draw_hyper_shot_body)
            } else {
                (spots, draw_zapper_body)
            }
        }
        ConsoleGroup::Accessory(ZapperSlot::Mat) => {
            // Twelve places in three rows of four; side A has no corner.
            let spots = (0..12_u8)
                .filter(|place| game.mat_side_b || game.moguraa || ![0, 3, 8, 11].contains(place))
                .map(|place| {
                    let column = f32::from(place % 4);
                    let row = f32::from(place / 4);
                    // A small mark on the button's edge: the button and its number show.
                    action_spot(
                        ZapperAction::Mat(place),
                        [-126.0 + column * 100.0, -76.0 + row * 100.0],
                        Shape::Circle(9.0),
                        place % 4 < 2,
                    )
                })
                .collect();
            let body: Body = match (game.family_trainer, game.mat_side_b) {
                _ if game.moguraa => draw_moguraa,
                (false, false) => draw_power_pad_a,
                (false, true) => draw_power_pad_b,
                (true, false) => draw_family_trainer_a,
                (true, true) => draw_family_trainer_b,
            };
            (spots, body)
        }
        ConsoleGroup::Accessory(ZapperSlot::Paddle) if game.abl_pinball => {
            let spot =
                |part, key: &str, at, shape, left| part_spot(part, text(key), at, shape, left);
            let spots = vec![
                spot(
                    Part::FlipperLeft,
                    "assign.abl.left",
                    [-170.0, 0.0],
                    Shape::Circle(22.0),
                    true,
                ),
                spot(
                    Part::FlipperRight,
                    "assign.abl.right",
                    [170.0, 0.0],
                    Shape::Circle(22.0),
                    false,
                ),
                spot(
                    Part::Nudge,
                    "assign.abl.nudge",
                    [0.0, -55.0],
                    Shape::Circle(16.0),
                    true,
                ),
                spot(
                    Part::AblSelect,
                    "assign.abl.select",
                    [-40.0, 40.0],
                    Shape::Circle(10.0),
                    true,
                ),
                spot(
                    Part::AblStart,
                    "assign.abl.start",
                    [40.0, 40.0],
                    Shape::Circle(10.0),
                    false,
                ),
                spot(
                    Part::Lever,
                    "assign.abl.plunger",
                    [110.0, 55.0],
                    Shape::Circle(16.0),
                    false,
                ),
                spot(
                    Part::LeverFull,
                    "assign.abl.plunger_full",
                    [150.0, 70.0],
                    Shape::Circle(10.0),
                    false,
                ),
            ];
            (spots, draw_abl_pinball_body)
        }
        ConsoleGroup::Accessory(ZapperSlot::Paddle)
            if game.accessories.pachinko && !game.accessories.paddle =>
        {
            let spots = vec![
                part_spot(
                    Part::Lever,
                    text("assign.part.lever"),
                    [80.0, 0.0],
                    Shape::Circle(40.0),
                    false,
                ),
                part_spot(
                    Part::LeverFull,
                    text("assign.part.lever_full"),
                    [140.0, 50.0],
                    Shape::Circle(12.0),
                    false,
                ),
            ];
            (spots, draw_pachinko_body)
        }
        ConsoleGroup::Accessory(ZapperSlot::Paddle) => {
            let spots = vec![
                Spot {
                    name: text("assign.part.knob"),
                    controls: vec![
                        Part::KnobLeft.control(),
                        Part::KnobRight.control(),
                        Part::Knob.control(),
                    ],
                    at: [70.0, 10.0],
                    shape: Shape::Circle(34.0),
                    left: false,
                },
                part_spot(
                    Part::PaddleButton,
                    text("assign.part.paddle_button"),
                    [-90.0, -20.0],
                    Shape::Circle(16.0),
                    true,
                ),
            ];
            let body: Body = if game.paddle_famicom {
                draw_vaus_famicom
            } else {
                draw_vaus_nes
            };
            (spots, body)
        }
        ConsoleGroup::Accessory(ZapperSlot::Mouse) if game.tablet && !game.snes_mouse => {
            let spots = vec![
                part_spot(
                    Part::Aim,
                    text("assign.part.pen"),
                    [40.0, -20.0],
                    Shape::Circle(14.0),
                    false,
                ),
                part_spot(
                    Part::PenTouch,
                    text("assign.part.pen_touch"),
                    [-60.0, 40.0],
                    Shape::Circle(10.0),
                    true,
                ),
            ];
            (spots, draw_tablet_body)
        }
        ConsoleGroup::Accessory(ZapperSlot::Mouse) => {
            let spots = vec![
                part_spot(
                    Part::MouseLeft,
                    text("assign.mouse.left"),
                    [-26.0, -60.0],
                    Shape::Rect(40.0, 50.0),
                    true,
                ),
                part_spot(
                    Part::MouseRight,
                    text("assign.mouse.right"),
                    [26.0, -60.0],
                    Shape::Rect(40.0, 50.0),
                    false,
                ),
                part_spot(
                    Part::Aim,
                    text("assign.mouse.motion"),
                    [0.0, 40.0],
                    Shape::Cross(16.0),
                    false,
                ),
            ];
            (spots, draw_snes_mouse_body)
        }
        ConsoleGroup::Accessory(ZapperSlot::KonamiHyperShot) => {
            let spots = RunnerButton::ALL
                .into_iter()
                .enumerate()
                .map(|(index, button)| {
                    #[allow(clippy::cast_precision_loss)] // four buttons
                    let index = index as f32;
                    let pad = (index / 2.0).floor();
                    let x = -170.0 + pad * 210.0 + (index % 2.0) * 90.0;
                    action_spot(
                        ZapperAction::Runner(button),
                        [x, 0.0],
                        Shape::Circle(24.0),
                        pad < 1.0,
                    )
                })
                .collect();
            (spots, draw_konami_body)
        }
        ConsoleGroup::Accessory(ZapperSlot::ButtonBoxes) => {
            let device = game.button_box?;
            let start = BUTTON_BOXES
                .iter()
                .find(|(entry, _)| *entry == device)
                .map_or(0, |(_, start)| *start);
            let place = |button: u8| ZapperAction::Box(start + button);
            match device {
                ButtonBox::PartyTap => {
                    let spots = (0..6_u8)
                        .map(|button| {
                            action_spot(
                                place(button),
                                [-200.0 + f32::from(button) * 80.0, 0.0],
                                Shape::Circle(26.0),
                                button < 3,
                            )
                        })
                        .collect();
                    (spots, draw_party_tap_body)
                }
                ButtonBox::ExcitingBoxing => {
                    // Left hook, move right, move left, right hook, left jab, body, right jab,
                    // straight.
                    let places = [
                        [-70.0, -40.0],
                        [70.0, 120.0],
                        [-70.0, 120.0],
                        [70.0, -40.0],
                        [-40.0, -100.0],
                        [0.0, 40.0],
                        [40.0, -100.0],
                        [0.0, -40.0],
                    ];
                    let spots = places
                        .into_iter()
                        .enumerate()
                        .map(|(button, at)| {
                            action_spot(
                                place(u8::try_from(button).unwrap_or_default()),
                                at,
                                Shape::Circle(18.0),
                                at[0] < 0.0 || (at[0] == 0.0 && button == 5),
                            )
                        })
                        .collect();
                    (spots, draw_boxing_body)
                }
                ButtonBox::JissenMahjong => {
                    // Tiles A to N on a row, the calls under them.
                    let spots = (0..21_u8)
                        .map(|button| {
                            let (x, y) = if button < 14 {
                                (-195.0 + f32::from(button) * 30.0, -30.0)
                            } else {
                                (-150.0 + f32::from(button - 14) * 50.0, 40.0)
                            };
                            action_spot(place(button), [x, y], Shape::Rect(24.0, 36.0), x < 0.0)
                        })
                        .collect();
                    (spots, draw_mahjong_body)
                }
                ButtonBox::NetworkController => {
                    // The HVC-051 as it is: 1 2 3 * C / 4 5 6 # . / 7 8 9 and a long 0, 通信終了
                    // above B and A at its right. Its cross, Select, Start, B and A are the
                    // first pad's, drawn on its body only.
                    let keys: [(u8, f32, f32); 15] = [
                        (1, -83.0, -51.0), (2, -42.0, -51.0), (3, -3.0, -51.0),
                        (10, 37.0, -51.0), (13, 77.0, -51.0),
                        (4, -83.0, -3.0), (5, -42.0, -3.0), (6, -3.0, -3.0),
                        (11, 37.0, -3.0), (12, 77.0, -3.0),
                        (7, -83.0, 45.0), (8, -42.0, 45.0), (9, -3.0, 45.0),
                        (0, 58.0, 45.0), (14, 169.0, -28.0),
                    ];
                    let spots = keys
                        .into_iter()
                        .map(|(button, x, y)| {
                            let shape = match button {
                                0 => Shape::Rect(64.0, 32.0),
                                14 => Shape::Rect(48.0, 18.0),
                                _ => Shape::Circle(18.0),
                            };
                            action_spot(place(button), [x, y], shape, x < -15.0)
                        })
                        .collect();
                    (spots, draw_network_controller_body)
                }
            }
        }
        ConsoleGroup::Microphone => (
            vec![part_spot(
                Part::Other,
                text("assign.microphone"),
                [60.0, 20.0],
                Shape::Circle(26.0),
                false,
            )],
            draw_microphone_pad_body,
        ),
        ConsoleGroup::Robot => (
            vec![part_spot(
                Part::Other,
                text("assign.console.robot"),
                [0.0, -110.0],
                Shape::Rect(60.0, 36.0),
                false,
            )],
            draw_robot_body,
        ),
        ConsoleGroup::Barcode => match game.barcode {
            Some(BarcodeReader::Battler) => (
                vec![part_spot(
                    Part::Other,
                    text("assign.barcode.slot"),
                    [0.0, -104.0],
                    Shape::Rect(176.0, 14.0),
                    false,
                )],
                draw_barcode_battler_body,
            ),
            _ => (
                vec![part_spot(
                    Part::Other,
                    text("assign.barcode.slot"),
                    [0.0, -15.0],
                    Shape::Rect(346.0, 14.0),
                    false,
                )],
                draw_datach_body,
            ),
        },
        ConsoleGroup::Keyboard => (
            vec![part_spot(
                Part::Other,
                text("assign.keyboard.keys"),
                [-15.0, 60.0],
                Shape::Rect(190.0, 18.0),
                false,
            )],
            match game.keyboard {
                Some(crate::emulation::host::TypingKeyboard::Family) | None => {
                    draw_family_keyboard_body
                }
                _ => draw_pc_keyboard_body,
            },
        ),
        ConsoleGroup::Emulator => return None,
    })
}

/// Lot KEYBOARDS: the name of the game's keyboard.
fn keyboard_title(keyboard: Option<crate::emulation::host::TypingKeyboard>) -> String {
    use crate::emulation::host::TypingKeyboard;
    strings::get(match keyboard {
        Some(TypingKeyboard::Subor) => "assign.keyboard.subor",
        Some(TypingKeyboard::Pec586) => "assign.keyboard.pec586",
        Some(TypingKeyboard::Um6578) => "assign.keyboard.um6578",
        Some(TypingKeyboard::Yuxing) => "assign.keyboard.yuxing",
        Some(TypingKeyboard::Bit79) => "assign.keyboard.bit79",
        Some(TypingKeyboard::DrPcJr) => "assign.keyboard.drpcjr",
        _ => "assign.keyboard.family",
    })
}

/// Rows of keys between `top` and `bottom`, `columns` a row.
fn draw_key_rows(p: &Pen<'_, '_>, rows: u8, columns: u8, top: f32, key: f32) {
    for row in 0..rows {
        let shift = f32::from(row) * key * 0.25;
        for column in 0..columns {
            let x = -f32::from(columns) * key * 0.5 + f32::from(column) * key + shift;
            let y = top + f32::from(row) * key;
            p.body(
                [x + 2.0, y + 2.0],
                [x + key - 2.0, y + key - 2.0],
                NES_GREY,
                2.0,
            );
        }
    }
}

fn draw_family_keyboard_body(p: &Pen<'_, '_>) {
    // HVC-007: a red-trimmed grey keyboard, rows of keys, the arrow keys on the right.
    p.body([-200.0, -70.0], [200.0, 90.0], NES_DARK, 8.0);
    p.fill([-200.0, -70.0], [200.0, -60.0], PAD_RED, 4.0);
    draw_key_rows(p, 4, 13, -40.0, 22.0);
    p.body([-110.0, 50.0], [80.0, 70.0], NES_GREY, 3.0);
    for (x, y) in [(160.0, 30.0), (140.0, 50.0), (180.0, 50.0), (160.0, 70.0)] {
        p.disc([x, y], 8.0, NES_GREY);
    }
    p.text([-190.0, -56.0], NES_GREY, "Family BASIC");
}

fn draw_pc_keyboard_body(p: &Pen<'_, '_>) {
    // A PC keyboard: function keys, five rows, the space bar, the keypad on the right.
    p.body([-220.0, -80.0], [220.0, 90.0], NES_DARK, 8.0);
    p.body([-110.0, 52.0], [80.0, 70.0], NES_GREY, 3.0);
    draw_key_rows(p, 1, 12, -70.0, 18.0);
    draw_key_rows(p, 5, 14, -40.0, 20.0);
    for row in 0..5_u8 {
        for column in 0..4_u8 {
            let (x, y) = (
                150.0 + f32::from(column) * 16.0,
                -40.0 + f32::from(row) * 20.0,
            );
            p.body([x, y], [x + 14.0, y + 18.0], NES_GREY, 2.0);
        }
    }
}

fn draw_moguraa(p: &Pen<'_, '_>) {
    // Tsukuda's mat: twelve holes in three rows of four, a mole in each.
    draw_mat(p, &[Some(PAD_RED); 12], "Pokkun Moguraa");
}

/// Lot BARCODE: the name of the game's barcode reader.
fn barcode_title(reader: Option<BarcodeReader>) -> String {
    strings::get(match reader {
        Some(BarcodeReader::Battler) => "assign.barcode.battler",
        _ => "assign.barcode.datach",
    })
}

/// A white card's bars, between `left` and `right`, from `top` to `bottom`.
fn draw_card_bars(p: &Pen<'_, '_>, left: f32, right: f32, top: f32, bottom: f32) {
    // An EAN's look: guards, then bars of one to three widths.
    let widths = [
        1.0, 1.0, 2.0, 1.0, 3.0, 1.0, 2.0, 2.0, 1.0, 1.0, 3.0, 2.0, 1.0, 1.0,
    ];
    let mut x = left;
    for (index, width) in widths.iter().cycle().enumerate() {
        let width = width * 1.6;
        if x + width > right {
            break;
        }
        if index % 2 == 0 {
            p.fill([x, top], [x + width, bottom], NES_DARK, 0.0);
        }
        x += width + 1.6;
    }
}

fn draw_datach_body(p: &Pen<'_, '_>) {
    // The base unit, the data pack in its top, the reader's slit across the front and a card
    // swiped through it.
    p.body([-180.0, -50.0], [180.0, 80.0], DATACH_GREY, 8.0);
    p.body([-60.0, -90.0], [50.0, -46.0], NES_GREY, 4.0);
    p.fill([-170.0, -20.0], [170.0, -10.0], NES_DARK, 2.0);
    p.body([60.0, -76.0], [170.0, -14.0], CARD_WHITE, 3.0);
    draw_card_bars(p, 68.0, 162.0, -70.0, -24.0);
    p.text([-160.0, 40.0], NES_GREY, "DATACH");
}

fn draw_barcode_battler_body(p: &Pen<'_, '_>) {
    // The hand-held reader: its screen, its buttons, the slit along its top and a card in it.
    p.body([-90.0, -110.0], [90.0, 160.0], BATTLER_WHITE, 12.0);
    p.fill([-80.0, -108.0], [80.0, -100.0], NES_DARK, 2.0);
    p.body([-75.0, -170.0], [75.0, -104.0], CARD_WHITE, 3.0);
    draw_card_bars(p, -66.0, 66.0, -162.0, -112.0);
    p.fill([-60.0, -80.0], [60.0, 0.0], BATTLER_SCREEN, 4.0);
    for (x, y) in [
        (-40.0, 40.0),
        (0.0, 40.0),
        (40.0, 40.0),
        (-20.0, 90.0),
        (20.0, 90.0),
    ] {
        p.disc([x, y], 12.0, NES_DARK);
    }
}

/// Draws a picture around its centre at a scale: the pictures follow the size of the window.
/// Places and sizes are given as at scale 1, around the centre.
pub(crate) struct Pen<'a, 'b> {
    list: &'a DrawListMut<'b>,
    centre: [f32; 2],
    scale: f32,
}

impl<'a, 'b> Pen<'a, 'b> {
    fn new(list: &'a DrawListMut<'b>, centre: [f32; 2], scale: f32) -> Self {
        Self {
            list,
            centre,
            scale,
        }
    }

    /// A place of the picture on the screen.
    fn at(&self, x: f32, y: f32) -> [f32; 2] {
        [
            self.centre[0] + x * self.scale,
            self.centre[1] + y * self.scale,
        ]
    }

    fn len(&self, length: f32) -> f32 {
        length * self.scale
    }

    /// A line width: thinner with the picture, never under a pixel.
    fn width(&self, width: f32) -> f32 {
        (width * self.scale).max(1.0)
    }

    /// A filled rectangle with the edge of the bodies.
    fn body(&self, a: [f32; 2], b: [f32; 2], fill: [f32; 4], rounding: f32) {
        self.fill(a, b, fill, rounding);
        self.edge(a, b, BODY_EDGE, rounding, 2.0);
    }

    fn fill(&self, a: [f32; 2], b: [f32; 2], colour: [f32; 4], rounding: f32) {
        self.list
            .add_rect(self.at(a[0], a[1]), self.at(b[0], b[1]), colour)
            .filled(true)
            .rounding(self.len(rounding))
            .build();
    }

    fn edge(&self, a: [f32; 2], b: [f32; 2], colour: [f32; 4], rounding: f32, width: f32) {
        self.list
            .add_rect(self.at(a[0], a[1]), self.at(b[0], b[1]), colour)
            .rounding(self.len(rounding))
            .thickness(self.width(width))
            .build();
    }

    fn disc(&self, at: [f32; 2], radius: f32, colour: [f32; 4]) {
        self.list
            .add_circle(self.at(at[0], at[1]), self.len(radius), colour)
            .filled(true)
            .build();
    }

    fn ring(&self, at: [f32; 2], radius: f32, colour: [f32; 4], width: f32) {
        self.list
            .add_circle(self.at(at[0], at[1]), self.len(radius), colour)
            .thickness(self.width(width))
            .build();
    }

    fn line(&self, a: [f32; 2], b: [f32; 2], colour: [f32; 4], width: f32) {
        self.list
            .add_line(self.at(a[0], a[1]), self.at(b[0], b[1]), colour)
            .thickness(self.width(width))
            .build();
    }

    fn polygon(&self, points: &[[f32; 2]], colour: [f32; 4]) {
        let points: Vec<[f32; 2]> = points.iter().map(|p| self.at(p[0], p[1])).collect();
        self.list.add_polyline(points, colour).filled(true).build();
    }

    /// A text on the picture, at its own size: left out of a picture too small for it.
    fn text(&self, at: [f32; 2], colour: [f32; 4], text: impl AsRef<str>) {
        if self.scale >= TEXT_SCALE {
            self.list.add_text(self.at(at[0], at[1]), colour, text);
        }
    }
}

/// Under this scale a picture's own texts are left out: they would cover it.
const TEXT_SCALE: f32 = 0.75;

fn draw_zapper_body(p: &Pen<'_, '_>) {
    // The barrel, the body, the grip.
    p.body([-20.0, -80.0], [210.0, -40.0], ZAPPER_ORANGE, 10.0);
    p.body([-110.0, -95.0], [0.0, -20.0], ZAPPER_ORANGE, 14.0);
    p.polygon(
        &[
            [-110.0, -30.0],
            [-60.0, -30.0],
            [-90.0, 110.0],
            [-140.0, 110.0],
        ],
        ZAPPER_ORANGE,
    );
    p.ring([-40.0, 30.0], 34.0, BODY_EDGE, 3.0);
}

fn draw_hyper_shot_body(p: &Pen<'_, '_>) {
    draw_zapper_body(p);
    // Its pad of buttons on the side.
    p.body([-60.0, -100.0], [100.0, -10.0], NES_DARK, 8.0);
}

/// A mat: its sheet, its grid, its circles of `colours` (the twelve places, row by row; none
/// for a place it does not have), its title.
fn draw_mat(p: &Pen<'_, '_>, colours: &[Option<[f32; 4]>; 12], title: &str) {
    p.body([-220.0, -190.0], [220.0, 190.0], MAT_WHITE, 12.0);
    for step in 0..=11 {
        #[allow(clippy::cast_precision_loss)] // a dozen lines
        let offset = -200.0 + step as f32 * 36.0;
        p.line([offset, -180.0], [offset, 180.0], MAT_LINE, 1.0);
        p.line([-210.0, offset * 0.9], [210.0, offset * 0.9], MAT_LINE, 1.0);
    }
    p.text([-200.0, -180.0], NES_DARK, title);
    let numbered = colours.iter().filter(|own| own.is_some()).count() == 12;
    for (place, colour) in colours.iter().enumerate() {
        if let Some(colour) = colour {
            #[allow(clippy::cast_precision_loss)] // twelve places
            let (column, row) = ((place % 4) as f32, (place / 4) as f32);
            let centre = [-150.0 + column * 100.0, -100.0 + row * 100.0];
            p.disc([centre[0] + 4.0, centre[1] + 4.0], 34.0, NES_DARK);
            p.disc(centre, 34.0, *colour);
            if numbered && p.scale >= TEXT_SCALE {
                let at = p.at(centre[0], centre[1]);
                p.list.add_text(
                    [at[0] - 6.0, at[1] - 8.0],
                    NES_DARK,
                    (place + 1).to_string(),
                );
            }
        }
    }
}

fn side_a() -> [Option<[f32; 4]>; 12] {
    let (b, r) = (Some(PAD_BLUE), Some(PAD_RED));
    [None, b, b, None, b, r, r, b, None, b, b, None]
}

fn side_b() -> [Option<[f32; 4]>; 12] {
    let (b, r) = (Some(PAD_BLUE), Some(PAD_RED));
    [b, b, r, r, b, b, r, r, b, b, r, r]
}

fn draw_power_pad_a(p: &Pen<'_, '_>) {
    draw_mat(p, &side_a(), "Power Pad - A");
}

fn draw_power_pad_b(p: &Pen<'_, '_>) {
    draw_mat(p, &side_b(), "Power Pad - B");
}

fn draw_family_trainer_a(p: &Pen<'_, '_>) {
    draw_mat(p, &side_a(), "Family Trainer - A");
}

fn draw_family_trainer_b(p: &Pen<'_, '_>) {
    draw_mat(p, &side_b(), "Family Trainer - B");
}

fn draw_vaus_nes(p: &Pen<'_, '_>) {
    // A grey box, its knob on the right, its button on the left.
    p.body([-150.0, -60.0], [150.0, 70.0], NES_GREY, 10.0);
    p.text([-140.0, 50.0], NES_DARK, "Vaus (NES)");
    p.disc([70.0, 10.0], 40.0, NES_DARK);
}

fn draw_vaus_famicom(p: &Pen<'_, '_>) {
    // A black box, a red knob and a red button, as the Famicom's.
    p.body([-140.0, -80.0], [140.0, 80.0], NES_DARK, 8.0);
    p.text([-130.0, 60.0], MAT_WHITE, "Vaus (Famicom)");
    p.disc([70.0, 10.0], 40.0, PAD_RED);
    p.disc([-90.0, -20.0], 20.0, PAD_RED);
}

fn draw_pachinko_body(p: &Pen<'_, '_>) {
    p.body([-140.0, -80.0], [160.0, 90.0], NES_GREY, 12.0);
    p.text([-130.0, -70.0], NES_DARK, "Pachinko");
    p.disc([80.0, 0.0], 48.0, NES_DARK);
    p.line([80.0, 0.0], [120.0, 40.0], MAT_WHITE, 6.0);
}

/// ABL Pinball's controller: a long box with a flipper button at each end, the nudge between,
/// Select and Start, and the plunger's knob at the right (`NintendulatorNRS`'s six inputs).
fn draw_abl_pinball_body(p: &Pen<'_, '_>) {
    p.body([-200.0, -80.0], [200.0, 85.0], NES_DARK, 14.0);
    p.text([-190.0, -75.0], MAT_WHITE, "ABL Pinball");
    p.disc([-170.0, 0.0], 24.0, PAD_RED);
    p.disc([170.0, 0.0], 24.0, PAD_RED);
    p.disc([0.0, -55.0], 18.0, NES_GREY);
    p.disc([-40.0, 40.0], 11.0, NES_GREY);
    p.disc([40.0, 40.0], 11.0, NES_GREY);
    p.line([110.0, 55.0], [150.0, 70.0], MAT_WHITE, 6.0);
    p.disc([150.0, 70.0], 11.0, NES_GREY);
}

fn draw_tablet_body(p: &Pen<'_, '_>) {
    p.body([-180.0, -110.0], [180.0, 110.0], NES_GREY, 10.0);
    p.body([-150.0, -85.0], [150.0, 85.0], MAT_WHITE, 4.0);
    p.text([-170.0, -105.0], NES_DARK, "Oeka Kids");
    // The pen, from its tip.
    p.line([40.0, -20.0], [140.0, -100.0], NES_DARK, 8.0);
}

fn draw_snes_mouse_body(p: &Pen<'_, '_>) {
    p.fill([-60.0, -110.0], [60.0, 90.0], NES_GREY, 55.0);
    p.edge([-60.0, -110.0], [60.0, 90.0], BODY_EDGE, 55.0, 2.0);
}

fn draw_konami_body(p: &Pen<'_, '_>) {
    // Two pads of two buttons each.
    for pad in [0.0_f32, 1.0] {
        let x = -215.0 + pad * 210.0;
        p.body([x, -60.0], [x + 180.0, 60.0], NES_DARK, 10.0);
        p.text([x + 10.0, 35.0], MAT_WHITE, format!("{}", pad as u8 + 1));
    }
}

fn draw_party_tap_body(p: &Pen<'_, '_>) {
    p.body([-240.0, -50.0], [240.0, 50.0], NES_GREY, 12.0);
    p.text([-230.0, -45.0], NES_DARK, "Party Tap");
}

fn draw_boxing_body(p: &Pen<'_, '_>) {
    // The punching bag, its sensors on its front, the mat under it.
    p.fill([-110.0, -150.0], [110.0, 80.0], PAD_RED, 60.0);
    p.body([-140.0, 95.0], [140.0, 150.0], NES_GREY, 6.0);
}

fn draw_mahjong_body(p: &Pen<'_, '_>) {
    p.body([-220.0, -80.0], [220.0, 80.0], NES_GREY, 8.0);
    p.text([-210.0, -75.0], NES_DARK, "Jissen Mahjong");
}

fn draw_network_controller_body(p: &Pen<'_, '_>) {
    // The HVC-051: a long black body, the first pad's controls at its ends.
    p.body([-230.0, -100.0], [233.0, 105.0], NES_DARK, 22.0);
    p.text([92.0, -92.0], MAT_WHITE, "FAMICOM NETWORK");
    // Select and Start (前ページ, 次ページ), the cross.
    p.fill([-204.0, -62.0], [-173.0, -46.0], NES_GREY, 8.0);
    p.fill([-160.0, -62.0], [-129.0, -46.0], NES_GREY, 8.0);
    p.fill([-196.0, 6.0], [-139.0, 28.0], NES_GREY, 4.0);
    p.fill([-177.0, -16.0], [-158.0, 50.0], NES_GREY, 4.0);
    // B (目次) and A (実行).
    p.disc([142.0, 38.0], 25.0, NES_GREY);
    p.disc([196.0, 38.0], 25.0, NES_GREY);
    p.text([138.0, 66.0], MAT_WHITE, "B");
    p.text([192.0, 66.0], MAT_WHITE, "A");
    p.text([-102.0, 82.0], MAT_WHITE, "Nintendo");
}

fn draw_microphone_pad_body(p: &Pen<'_, '_>) {
    // The Famicom's second pad: no Select nor Start, a microphone and its volume.
    p.body([-170.0, -60.0], [170.0, 70.0], PAD_RED, 6.0);
    p.body([-155.0, -45.0], [155.0, 55.0], NES_GREY, 4.0);
    p.fill([-130.0, -6.0], [-70.0, 6.0], NES_DARK, 0.0);
    p.fill([-106.0, -30.0], [-94.0, 30.0], NES_DARK, 0.0);
    for ring in [10.0, 18.0, 26.0] {
        p.ring([60.0, 20.0], ring, NES_DARK, 2.0);
    }
}

fn draw_robot_body(p: &Pen<'_, '_>) {
    // The base, the column, the arms, the head.
    p.body([-120.0, 120.0], [120.0, 160.0], NES_GREY, 10.0);
    p.body([-20.0, -80.0], [20.0, 120.0], NES_GREY, 6.0);
    p.body([-110.0, -10.0], [110.0, 10.0], NES_GREY, 6.0);
    p.body([-130.0, -20.0], [-110.0, 30.0], NES_DARK, 4.0);
    p.body([110.0, -20.0], [130.0, 30.0], NES_DARK, 4.0);
    p.body([-40.0, -140.0], [40.0, -80.0], NES_GREY, 8.0);
}

/// The name of the part of a console device whose "control" is `control`
/// ([`Part::control`]), for the parts that share a spot.
fn console_part_name(control: PhysicalControl) -> Option<String> {
    let named = [
        (Part::KnobLeft, "assign.dir.left"),
        (Part::KnobRight, "assign.dir.right"),
        (Part::Knob, "assign.part.knob"),
        (Part::PaddleButton, "assign.part.paddle_button"),
        (Part::Lever, "assign.part.lever"),
        (Part::LeverFull, "assign.part.lever_full"),
        (Part::MouseLeft, "assign.mouse.left"),
        (Part::MouseRight, "assign.mouse.right"),
        (Part::PenTouch, "assign.part.pen_touch"),
        (Part::Aim, "assign.part.aim"),
        (Part::Other, "assign.other_controls"),
    ];
    named
        .iter()
        .find(|(part, _)| part.control() == control)
        .map(|(_, key)| strings::get(key))
}

/// The console's devices of the gallery, by rank: the game each is in, and its group.
fn gallery_device(rank: u8) -> Option<(GameContext, ConsoleGroup)> {
    let game = GameContext {
        in_game: true,
        keyboard_plays_player_one: true,
        ..GameContext::default()
    };
    let zapper = GameContext {
        zapper_ports: [false, true],
        port_taken: [false, true],
        ..game.clone()
    };
    let mat = |family_trainer: bool, mat_side_b: bool| GameContext {
        mat: true,
        family_trainer,
        mat_side_b,
        port_taken: [false, !family_trainer],
        ..game.clone()
    };
    let accessories = |paddle: bool, pachinko: bool, microphone: bool| GameAccessories {
        paddle,
        pachinko,
        microphone,
    };
    let boxed = |device: ButtonBox| GameContext {
        button_box: Some(device),
        ..game.clone()
    };
    Some(match rank {
        0 => (zapper, ConsoleGroup::Accessory(ZapperSlot::Main)),
        1 => (
            GameContext {
                hyper_shot: true,
                ..zapper
            },
            ConsoleGroup::Accessory(ZapperSlot::Main),
        ),
        2 => (mat(false, false), ConsoleGroup::Accessory(ZapperSlot::Mat)),
        3 => (mat(false, true), ConsoleGroup::Accessory(ZapperSlot::Mat)),
        4 => (mat(true, false), ConsoleGroup::Accessory(ZapperSlot::Mat)),
        5 => (mat(true, true), ConsoleGroup::Accessory(ZapperSlot::Mat)),
        6 | 7 => (
            GameContext {
                accessories: accessories(true, false, false),
                paddle_famicom: rank == 7,
                port_taken: [false, rank == 6],
                ..game
            },
            ConsoleGroup::Accessory(ZapperSlot::Paddle),
        ),
        8 => (
            GameContext {
                accessories: accessories(false, true, false),
                ..game
            },
            ConsoleGroup::Accessory(ZapperSlot::Paddle),
        ),
        9 => (
            GameContext {
                snes_mouse: true,
                port_taken: [false, true],
                ..game
            },
            ConsoleGroup::Accessory(ZapperSlot::Mouse),
        ),
        10 => (
            GameContext {
                tablet: true,
                ..game
            },
            ConsoleGroup::Accessory(ZapperSlot::Mouse),
        ),
        11 => (
            GameContext {
                konami_hyper_shot: true,
                ..game
            },
            ConsoleGroup::Accessory(ZapperSlot::KonamiHyperShot),
        ),
        12 => (
            boxed(ButtonBox::PartyTap),
            ConsoleGroup::Accessory(ZapperSlot::ButtonBoxes),
        ),
        13 => (
            boxed(ButtonBox::ExcitingBoxing),
            ConsoleGroup::Accessory(ZapperSlot::ButtonBoxes),
        ),
        14 => (
            boxed(ButtonBox::JissenMahjong),
            ConsoleGroup::Accessory(ZapperSlot::ButtonBoxes),
        ),
        15 => (
            GameContext {
                accessories: accessories(false, false, true),
                ..game
            },
            ConsoleGroup::Microphone,
        ),
        16 => (
            GameContext {
                robot: true,
                ..game
            },
            ConsoleGroup::Robot,
        ),
        17 => (
            GameContext {
                barcode: Some(BarcodeReader::Datach),
                ..game
            },
            ConsoleGroup::Barcode,
        ),
        18 => (
            GameContext {
                barcode: Some(BarcodeReader::Battler),
                ..game
            },
            ConsoleGroup::Barcode,
        ),
        19 | 20 => (
            GameContext {
                keyboard: Some(if rank == 19 {
                    crate::emulation::host::TypingKeyboard::Family
                } else {
                    crate::emulation::host::TypingKeyboard::Subor
                }),
                ..game
            },
            ConsoleGroup::Keyboard,
        ),
        21 => (
            GameContext {
                moguraa: true,
                ..mat(true, false)
            },
            ConsoleGroup::Accessory(ZapperSlot::Mat),
        ),
        // Lot UM6578: City Patrolman's gun, the PS/2 mouse, the PS/2 keyboard.
        22 => (
            GameContext {
                city_patrolman: true,
                ..zapper
            },
            ConsoleGroup::Accessory(ZapperSlot::Main),
        ),
        23 => (
            GameContext {
                other_mouse: Some(assignment_view::OtherMouse::Ps2),
                ..game
            },
            ConsoleGroup::Accessory(ZapperSlot::Mouse),
        ),
        24 => (
            GameContext {
                keyboard: Some(crate::emulation::host::TypingKeyboard::Um6578),
                other_mouse: Some(assignment_view::OtherMouse::Ps2),
                ..game
            },
            ConsoleGroup::Keyboard,
        ),
        // NES20DB step 7e: ABL Pinball's controller, in the pachinko's tab.
        25 => (
            GameContext {
                abl_pinball: true,
                accessories: accessories(false, true, false),
                ..game
            },
            ConsoleGroup::Accessory(ZapperSlot::Paddle),
        ),
        _ => return None,
    })
}

/// One console device of the gallery, with the real controls on it as the bindings stand, in
/// the game it belongs to.
fn draw_gallery_device(ui: &Ui, frame: &mut UiFrame<'_>, rank: u8, hotkey: &str) {
    let Some((game, group)) = gallery_device(rank) else {
        return;
    };
    let bindings = frame.input.bindings();
    let keyboard = assignment_view::keyboard(bindings, &game);
    let view = PadView {
        column: Column {
            pad_type: PadType::Xbox,
            identity: None,
        },
        player: Some(0),
        standard: true,
        sdl: true,
        stored_type: PadType::Xbox,
        shakes: true,
    };
    let pad = assignment_view::pad(bindings, &view, &game);
    let mouse = assignment_view::mouse(bindings, &game, &MouseView::System);
    let spots_of_pad = pad_spots(PadType::Xbox);
    let key_label = |control: PhysicalControl| {
        Key::from_code(control.code)
            .and_then(Key::printed_text)
            .unwrap_or_else(|| labels::of(control))
    };
    let pad_label = |control: PhysicalControl| pad_control_name(&spots_of_pad, control);
    let mouse_label = mouse_control_name;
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
        assignment_view::ConsoleDevice {
            name: strings::get("assign.tab.pointer"),
            lines: &mouse,
            label: &mouse_label,
        },
    ];
    let console = assignment_view::console_view(&devices, 2);
    let empty = DeviceLines::default();
    let lines = console
        .pictures
        .iter()
        .find(|(own, _)| *own == group)
        .map_or(&empty, |(_, lines)| lines);
    let Some((spots, body)) = console_picture(group, &game) else {
        return;
    };
    let palette = Palette::of_devices([lines]);
    draw_legend(ui, &palette, hotkey);
    let look = Look {
        palette: &palette,
        active: Modifiers::default(),
        hotkey,
    };
    let _ = draw_device(ui, &spots, lines, look, &|_| 0.0, None, &body);
}

/// A greyed explanation that goes to the line in a narrow window.
fn wrapped_disabled(ui: &Ui, text: &str) {
    let colour = ui.style_color(imgui::StyleColor::TextDisabled);
    let _colour = ui.push_style_color(imgui::StyleColor::Text, colour);
    ui.text_wrapped(text);
}

/// The battery of a Wii Remote, under its picture on the right (owner request, 2026-12-09): a
/// gauge and its level, red when the remote says it is nearly empty. The level is read when the
/// remote connects, then every [`STATUS_PERIOD`](zax_platform::input::wiimote::session::STATUS_PERIOD).
fn draw_battery(ui: &Ui, device: Option<&dyn GamepadDevice>) {
    let Some(state) = device
        .and_then(GamepadDevice::wii_remote)
        .map(|remote| remote.state())
    else {
        return;
    };
    let Some(level) = state.battery else {
        return;
    };
    let colour = if state.battery_low || level < 0.2 {
        [0.95, 0.3, 0.25, 1.0]
    } else if level < 0.5 {
        [1.0, 0.8, 0.2, 1.0]
    } else {
        [0.35, 0.85, 0.4, 1.0]
    };
    let text = format!("{} {:.0} %", strings::get("assign.battery"), level * 100.0);
    let line = ui.text_line_height();
    let gauge = [34.0, line - 2.0];
    let total = ui.calc_text_size(&text)[0] + 8.0 + gauge[0] + 4.0;
    let avail = ui.content_region_avail()[0];
    let cursor = ui.cursor_pos();
    ui.set_cursor_pos([cursor[0] + (avail - total).max(0.0), cursor[1]]);
    ui.text_colored(colour, &text);
    ui.same_line_with_spacing(0.0, 8.0);
    let a = ui.cursor_screen_pos();
    ui.dummy([gauge[0] + 4.0, line]);
    let list = ui.get_window_draw_list();
    let top = a[1] + 1.0;
    let b = [a[0] + gauge[0], top + gauge[1]];
    list.add_rect([a[0], top], b, colour)
        .rounding(3.0)
        .thickness(1.5)
        .build();
    list.add_rect(
        [b[0], top + gauge[1] * 0.3],
        [b[0] + 3.0, top + gauge[1] * 0.7],
        colour,
    )
    .filled(true)
    .build();
    let inner = (gauge[0] - 6.0) * level.clamp(0.0, 1.0);
    if inner > 0.5 {
        list.add_rect(
            [a[0] + 3.0, top + 3.0],
            [a[0] + 3.0 + inner, b[1] - 3.0],
            colour,
        )
        .filled(true)
        .rounding(1.5)
        .build();
    }
}

/// Whether a line of `layer` acts while `active` is held: the layer alone when nothing is, the
/// Hotkey layer when it is, else the keyboard layer of exactly those modifiers.
fn layer_active(active: Modifiers, layer: Modifiers) -> bool {
    if active.is_base() {
        layer.is_base()
    } else if active.hotkey {
        layer.hotkey
    } else {
        layer.accepts(active)
    }
}

/// The keyboard modifiers held now, each on its side.
fn keyboard_held(frame: &UiFrame<'_>) -> Modifiers {
    let down = |key: Key| {
        frame
            .keyboard
            .is_some_and(|keyboard| keyboard.is_down(key as i32))
    };
    let side = |left: Key, right: Key| {
        if down(left) {
            Some(Side::Left)
        } else if down(right) {
            Some(Side::Right)
        } else {
            None
        }
    };
    Modifiers {
        hotkey: false,
        control: side(Key::ControlLeft, Key::ControlRight),
        shift: side(Key::ShiftLeft, Key::ShiftRight),
        alt: side(Key::AltLeft, Key::AltRight),
    }
}

/// A device's lines kept to the controls `down` now and to the layer `active`: what it sends
/// at this moment.
fn held_lines(
    lines: &DeviceLines,
    active: Modifiers,
    down: &dyn Fn(PhysicalControl) -> bool,
) -> DeviceLines {
    DeviceLines {
        controls: lines
            .controls
            .iter()
            .filter(|entry| down(entry.control))
            .map(|entry| ControlLines {
                control: entry.control,
                lines: entry
                    .lines
                    .iter()
                    .filter(|line| layer_active(active, line.layer))
                    .cloned()
                    .collect(),
            })
            .filter(|entry| !entry.lines.is_empty())
            .collect(),
        notes: Vec::new(),
    }
}

/// The left, middle and right buttons of a mouse, held now.
fn mouse_down(ui: &Ui, frame: &mut UiFrame<'_>, view: &MouseView) -> [bool; 3] {
    match view {
        MouseView::System => {
            let io = ui.io();
            [io.mouse_down[0], io.mouse_down[2], io.mouse_down[1]]
        }
        MouseView::Raw(id) => {
            let buttons = frame.host.zapper_aimer.raw_mice().buttons(id).unwrap_or(0);
            [buttons & 1 != 0, buttons & 4 != 0, buttons & 2 != 0]
        }
    }
}

/// The value of a mouse button "control" ([`assignment_view::mouse_control`]), 0 or 1.
fn mouse_value(down: [bool; 3], control: PhysicalControl) -> f32 {
    MOUSE_BUTTONS
        .iter()
        .position(|button| assignment_view::mouse_control(*button) == control)
        .map_or(0.0, |index| if down[index] { 1.0 } else { 0.0 })
}
