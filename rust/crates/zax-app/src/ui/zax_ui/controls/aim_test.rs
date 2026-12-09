//! The fullscreen screens of the accessories (lot CONTROLLER, P5b), drawn over everything in
//! place of the Controls window:
//!
//! - the **aim test**: the game picture framed (the picture of the game in play, where the
//!   camera shows it, or a neutral frame without a game), the sides the overscan cuts hatched,
//!   the four corners of the Zapper's zone, its sight, a green dot per shot, and a strip at the
//!   bottom with the trigger and off-screen states, the stick and the NES pixel aimed at;
//! - the **calibration** of a gun: the four corners of the window, aimed at one after the
//!   other.
//!
//! Escape, or View and Menu held together on a pad, leaves either.

use crate::input::zapper_config::REMOTE_CALIBRATION;
use imgui::{Condition, Ui, WindowFlags};
use zax_platform::input::raw_mouse::{RawMice, RawMouseState, BUTTON_LEFT};

use super::capture::mouse_bits;
use super::ACCENT;
use crate::input::zapper_aim::{
    uses_raw_devices, zone_rect, AimFrame, AimTarget, NoRawDevices, RawDevices,
};
use crate::input::zapper_config::{AimMode, ZapperConfig};
use crate::ui::controls::accessories::{self, PICTURE};
use crate::ui::controls::capture::zapper_name;
use crate::ui::controls::ControlsModel;
use crate::ui::strings;
use crate::ui::zax_ui::UiFrame;

/// Height of the strip at the bottom of the test screen.
const STRIP: f32 = 64.0;
const WHITE: [f32; 4] = [1.0, 1.0, 1.0, 1.0];
const GREEN: [f32; 4] = [0.25, 0.95, 0.35, 1.0];
const HATCH: [f32; 4] = [1.0, 0.45, 0.3, 0.75];
/// Length of the arms of a corner of the calibration screen.
const CORNER_ARM: f32 = 48.0;

/// The system's `RawInput` devices for the test screen, each read once a frame.
struct TestRaw {
    mice: RawMice,
    frame: Vec<(String, RawMouseState)>,
}

impl RawDevices for TestRaw {
    fn state(&mut self, id: &str) -> RawMouseState {
        if let Some((_, state)) = self.frame.iter().find(|(known, _)| known == id) {
            return *state;
        }
        let state = self.mice.take(id).unwrap_or_default();
        self.frame.push((id.to_owned(), state));
        state
    }
}

/// Where the game picture is on the display.
enum Picture<'a> {
    /// A neutral frame: left, top, width, height.
    Neutral([f32; 4]),
    /// The picture of the game in play, through its camera.
    Game(&'a crate::application::AppHost, [f32; 2]),
}

impl Picture<'_> {
    fn point(&self, pixel: [f32; 2]) -> Option<[f32; 2]> {
        match self {
            Self::Neutral(picture) => Some(accessories::point_of_pixel(*picture, pixel)),
            Self::Game(host, display) => host.picture_point(*display, pixel),
        }
    }
}

/// The sides of the picture the overscan cuts: those of the game in play, or what the settings
/// cut of an NTSC picture without a game.
fn overscan_cut(frame: &UiFrame<'_>) -> [i32; 4] {
    if frame.host.current_game_id().is_some() {
        return frame.host.overscan_cut();
    }
    let cut = crate::overscan::Overscan::from_settings(frame.host.settings(), true).in_force(0);
    [cut.left, cut.top, cut.right, cut.bottom]
}

fn line(list: &imgui::DrawListMut<'_>, from: [f32; 2], to: [f32; 2], colour: [f32; 4], width: f32) {
    list.add_line(from, to, colour).thickness(width).build();
}

/// A cross with a dark edge, its centre left clear: the sight.
fn draw_sight(list: &imgui::DrawListMut<'_>, [x, y]: [f32; 2]) {
    const ARM: f32 = 12.0;
    const GAP: f32 = 3.0;
    for (width, colour) in [(4.0, [0.0, 0.0, 0.0, 0.8]), (2.0, WHITE)] {
        for (dx, dy) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
            line(
                list,
                [x + dx * GAP, y + dy * GAP],
                [x + dx * ARM, y + dy * ARM],
                colour,
                width,
            );
        }
    }
}

/// The band `[x0, y0, x1, y1]` of the picture (NES pixels) hatched with slanted lines.
fn hatch(list: &imgui::DrawListMut<'_>, picture: &Picture<'_>, band: [f32; 4]) {
    let [x0, y0, x1, y1] = band;
    let height = y1 - y0;
    if height <= 0.0 || x1 <= x0 {
        return;
    }
    let mut start = x0 - height;
    while start < x1 {
        // The part of the slanted line that lies within the band.
        let from = ((x0 - start) / height).clamp(0.0, 1.0);
        let to = ((x1 - start) / height).clamp(0.0, 1.0);
        if from < to {
            let ends = [from, to].map(|t| picture.point([start + t * height, y0 + t * height]));
            if let [Some(a), Some(b)] = ends {
                line(list, a, b, HATCH, 1.0);
            }
        }
        start += 6.0;
    }
}

/// A corner mark at the pixel `corner`, its arms towards the inside (`inwards`, in pixels).
fn corner_mark(
    list: &imgui::DrawListMut<'_>,
    picture: &Picture<'_>,
    corner: [f32; 2],
    inwards: [f32; 2],
) {
    let ends = [
        picture.point(corner),
        picture.point([corner[0] + inwards[0], corner[1]]),
        picture.point([corner[0], corner[1] + inwards[1]]),
    ];
    if let [Some(at), Some(across), Some(down)] = ends {
        line(list, at, across, ACCENT, 3.0);
        line(list, at, down, ACCENT, 3.0);
    }
}

pub(super) fn draw(ui: &Ui, model: &mut ControlsModel, frame: &mut UiFrame<'_>) {
    if accessories::leave_asked(frame.keyboard, frame.hub) {
        model.leave_fullscreen();
        return;
    }
    // An empty window over the whole display takes the pointer: a click of the test (the mouse
    // is a trigger) reaches neither the menu bar nor the game under the screen.
    let _blocker = ui
        .window("##controls_fullscreen")
        .position([0.0, 0.0], Condition::Always)
        .size(ui.io().display_size, Condition::Always)
        .flags(
            WindowFlags::NO_DECORATION
                | WindowFlags::NO_BACKGROUND
                | WindowFlags::NO_MOVE
                | WindowFlags::NO_SAVED_SETTINGS
                | WindowFlags::NO_NAV,
        )
        .begin();
    if let Some(layout) = model.emitter_guide {
        draw_emitter_guide(ui, layout);
    } else if model.calibration.is_some() {
        draw_calibration(ui, model, frame);
    } else if model.aim_test.is_some() {
        draw_aim_test(ui, model, frame);
    }
}

#[allow(clippy::too_many_lines)] // one screen, drawn top to bottom
fn draw_aim_test(ui: &Ui, model: &mut ControlsModel, frame: &mut UiFrame<'_>) {
    let Some(test) = model.aim_test.as_mut() else {
        return;
    };
    let Some(slot) = test.slot else {
        return;
    };
    let display = ui.io().display_size;
    let config: ZapperConfig = frame.input.bindings().zapper(slot).clone();
    let calibration = frame
        .input
        .bindings()
        .gun_calibration(config.calibration_key())
        .copied();
    let cut = overscan_cut(frame);
    let pads = [0, 1].map(|player| frame.input.assigned_pad(player).map(str::to_owned));
    let aim_frame = AimFrame {
        size: display,
        window: frame.window_rect,
        hub: frame.hub,
        player_pads: [pads[0].as_deref(), pads[1].as_deref()],
        keyboard: frame.keyboard,
        pointer: ui.io().mouse_pos,
        mouse_buttons: mouse_bits(ui),
        cut,
        seconds: frame.real_seconds,
        hotkey: frame.input.bindings().hotkey_button().control(),
        hotkey_held: false,
    };
    let aim = if uses_raw_devices(&config) {
        let mut raw = TestRaw {
            mice: frame.host.zapper_aimer.raw_mice().clone(),
            frame: Vec::new(),
        };
        test.update(&config, calibration.as_ref(), &aim_frame, &mut raw)
    } else {
        test.update(&config, calibration.as_ref(), &aim_frame, &mut NoRawDevices)
    };

    // The picture of the game in play where its camera shows it, a neutral frame otherwise.
    let corners = [[0.0, 0.0], [PICTURE[0], 0.0], PICTURE, [0.0, PICTURE[1]]];
    let in_game = frame.host.current_game_id().is_some()
        && corners
            .iter()
            .all(|corner| frame.host.picture_point(display, *corner).is_some());
    let neutral = accessories::neutral_picture(display, STRIP);
    let picture = if in_game {
        Picture::Game(&*frame.host, display)
    } else {
        Picture::Neutral(neutral)
    };

    let list = ui.get_foreground_draw_list();
    if in_game {
        list.add_rect([0.0, 0.0], display, [0.0, 0.0, 0.0, 0.25])
            .filled(true)
            .build();
    } else {
        list.add_rect([0.0, 0.0], display, [0.03, 0.03, 0.05, 1.0])
            .filled(true)
            .build();
        list.add_rect(
            [neutral[0], neutral[1]],
            [neutral[0] + neutral[2], neutral[1] + neutral[3]],
            [0.13, 0.15, 0.2, 1.0],
        )
        .filled(true)
        .build();
    }
    // The frame of the picture.
    for index in 0..corners.len() {
        let ends = [corners[index], corners[(index + 1) % corners.len()]].map(|c| picture.point(c));
        if let [Some(a), Some(b)] = ends {
            line(&list, a, b, WHITE, 2.0);
        }
    }
    // What the overscan cuts, hatched.
    #[allow(clippy::cast_precision_loss)] // 0 to 255
    let [left, top, right, bottom] = cut.map(|side| side.max(0) as f32);
    hatch(&list, &picture, [0.0, 0.0, PICTURE[0], top]);
    hatch(
        &list,
        &picture,
        [0.0, PICTURE[1] - bottom, PICTURE[0], PICTURE[1]],
    );
    hatch(&list, &picture, [0.0, top, left, PICTURE[1] - bottom]);
    hatch(
        &list,
        &picture,
        [PICTURE[0] - right, top, PICTURE[0], PICTURE[1] - bottom],
    );
    // The four corners of the zone the aim travels in (the whole picture for the window).
    let [x, y, width, height] =
        zone_rect(config.zone, cut).unwrap_or([0.0, 0.0, PICTURE[0], PICTURE[1]]);
    for (corner, inwards) in [
        ([x, y], [16.0, 16.0]),
        ([x + width, y], [-16.0, 16.0]),
        ([x + width, y + height], [-16.0, -16.0]),
        ([x, y + height], [16.0, -16.0]),
    ] {
        corner_mark(&list, &picture, corner, inwards);
    }
    // Where a target is on the display, and the NES pixel it is.
    #[allow(clippy::cast_precision_loss)] // 0 to 255
    let place = |target: AimTarget| match target {
        AimTarget::Pointer(point) => Some(point),
        AimTarget::Pixel(pixel) => picture.point([pixel.x as f32 + 0.5, pixel.y as f32 + 0.5]),
    };
    for shot in &test.shots {
        if let Some(point) = place(*shot) {
            list.add_circle(point, 4.0, GREEN).filled(true).build();
        }
    }
    if let Some(point) = place(aim.target) {
        draw_sight(&list, point);
    }

    // The strip.
    let strip_top = display[1] - STRIP;
    list.add_rect([0.0, strip_top], display, [0.0, 0.0, 0.0, 0.85])
        .filled(true)
        .build();
    let state = |held: bool| {
        strings::get(if held {
            "controls.test.on"
        } else {
            "controls.test.off"
        })
    };
    let stick = if config.mode.is_stick() {
        let device = accessories::aiming_pad(&config, frame.input.pads(), frame.hub);
        let view = accessories::stick_view(&config, device);
        format!("{:+.2}  {:+.2}", view.position[0], view.position[1])
    } else {
        strings::get("controls.role.none")
    };
    let pixel = match aim.target {
        AimTarget::Pixel(pixel) => format!("{}, {}", pixel.x, pixel.y),
        AimTarget::Pointer(point) if !in_game => accessories::pixel_of_point(neutral, point)
            .map_or_else(
                || strings::get("controls.test.outside"),
                |[x, y]| format!("{x}, {y}"),
            ),
        AimTarget::Pointer(_) => strings::get("controls.test.through_camera"),
    };
    let first = format!(
        "{}  \u{b7}  {}  \u{b7}  {}",
        zapper_name(slot),
        accessories::mode_name(config.mode),
        if config.mode == AimMode::System {
            strings::get("controls.zapper.zone.window")
        } else {
            accessories::zone_name(config.zone)
        }
    );
    let second = strings::format(
        &strings::get("controls.test.strip"),
        &[
            &state(aim.trigger),
            &state(aim.offscreen),
            &stick,
            &pixel,
            &test.shots.len().to_string(),
        ],
    );
    list.add_text([16.0, strip_top + 8.0], ACCENT, first);
    list.add_text([16.0, strip_top + 26.0], WHITE, second);
    list.add_text(
        [16.0, strip_top + 44.0],
        [0.7, 0.7, 0.7, 1.0],
        strings::get("controls.test.leave"),
    );
}

/// The placement guide: a line across the display through each emitter's place, a thick mark
/// where it meets the edge the emitter sits on.
fn draw_emitter_guide(ui: &Ui, layout: crate::input::zapper_config::IrLayout) {
    const MARK: f32 = 56.0;
    let display = ui.io().display_size;
    let list = ui.get_foreground_draw_list();
    list.add_rect([0.0, 0.0], display, [0.03, 0.03, 0.05, 1.0])
        .filled(true)
        .build();
    for [across, down] in accessories::emitter_places(layout) {
        let at = [across * display[0], down * display[1]];
        // On the top or bottom edge the line runs down the display; on a side, across it.
        let upright = *down <= 0.0 || *down >= 1.0;
        let (from, to, inwards) = if upright {
            let sign = if *down <= 0.0 { 1.0 } else { -1.0 };
            ([at[0], 0.0], [at[0], display[1]], [0.0, sign * MARK])
        } else {
            let sign = if *across <= 0.0 { 1.0 } else { -1.0 };
            ([0.0, at[1]], [display[0], at[1]], [sign * MARK, 0.0])
        };
        line(&list, from, to, [0.4, 0.4, 0.4, 1.0], 1.0);
        let end = [at[0] + inwards[0], at[1] + inwards[1]];
        line(&list, at, end, ACCENT, 6.0);
    }
    let lines = [
        (ACCENT, accessories::ir_layout_name(layout)),
        (WHITE, accessories::emitter_guide_text(layout)),
        (WHITE, strings::get("controls.zapper.ir.guide.note")),
        (
            [0.7, 0.7, 0.7, 1.0],
            strings::get("controls.zapper.calibration.leave"),
        ),
    ];
    // Off the middle, where the diamond's and the bar's lines cross.
    let mut y = display[1] * 0.62;
    for (colour, text) in lines {
        let width = ui.calc_text_size(&text)[0];
        list.add_text([display[0] * 0.25 - width * 0.5, y], colour, text);
        y += 22.0;
    }
}

/// What the Wii Remote's camera sees, under `top` (the middle of its top edge): the camera's
/// frame inside a wider area, a full dot for each spot seen and a numbered ring where the
/// tracker puts each emitter, in the area around the frame for one out of the camera's sight.
fn draw_camera_view(
    list: &imgui::DrawListMut<'_>,
    top: [f32; 2],
    view: &crate::input::zapper_aim::RemoteView,
) {
    /// Points of the screen for one unit of the camera.
    const SCALE: f32 = 0.25;
    /// The camera's frame, and the area shown around it on each side.
    const CAMERA: [f32; 2] = [1024.0, 768.0];
    const AROUND: [f32; 2] = [512.0, 384.0];
    let size = [
        (CAMERA[0] + 2.0 * AROUND[0]) * SCALE,
        (CAMERA[1] + 2.0 * AROUND[1]) * SCALE,
    ];
    let seen = view.spots.iter().flatten().count();
    let title = strings::format(
        &strings::get("controls.zapper.ir.seen"),
        &[&seen.to_string()],
    );
    list.add_text([top[0] - size[0] * 0.5, top[1]], WHITE, title);
    let origin = [top[0] - size[0] * 0.5, top[1] + 20.0];
    let at = |point: [f32; 2]| {
        [
            origin[0] + ((point[0] + AROUND[0]) * SCALE).clamp(0.0, size[0]),
            origin[1] + ((point[1] + AROUND[1]) * SCALE).clamp(0.0, size[1]),
        ]
    };
    let grey = [0.4, 0.4, 0.4, 1.0];
    list.add_rect(
        origin,
        [origin[0] + size[0], origin[1] + size[1]],
        [0.0, 0.0, 0.0, 0.6],
    )
    .filled(true)
    .build();
    list.add_rect(origin, [origin[0] + size[0], origin[1] + size[1]], grey)
        .build();
    // The camera's own frame, and its centre: where the remote points.
    list.add_rect(at([0.0, 0.0]), at(CAMERA), WHITE).build();
    let middle = at([CAMERA[0] * 0.5, CAMERA[1] * 0.5]);
    line(
        list,
        [middle[0] - 6.0, middle[1]],
        [middle[0] + 6.0, middle[1]],
        grey,
        1.0,
    );
    line(
        list,
        [middle[0], middle[1] - 6.0],
        [middle[0], middle[1] + 6.0],
        grey,
        1.0,
    );
    for (index, emitter) in view.emitters.iter().flatten().enumerate() {
        let centre = at(*emitter);
        list.add_circle(centre, 8.0, WHITE).thickness(2.0).build();
        list.add_text(
            [centre[0] + 10.0, centre[1] - 8.0],
            WHITE,
            (index + 1).to_string(),
        );
    }
    for spot in view.spots.iter().flatten() {
        list.add_circle(at(*spot), 4.0, ACCENT).filled(true).build();
    }
    list.add_text(
        [origin[0], origin[1] + size[1] + 6.0],
        [0.7, 0.7, 0.7, 1.0],
        strings::get("controls.zapper.calibration.ir_legend"),
    );
}

/// What a calibration aims at, the four corners of `area` (left, top, width, height, in the
/// window's points): brackets, or `targets`. The one to aim at now (`corner`) stands out.
fn draw_calibration_targets(
    list: &imgui::DrawListMut<'_>,
    area: [f32; 4],
    targets: bool,
    corner: usize,
) {
    let grey = [0.4, 0.4, 0.4, 1.0];
    let [left, top, width, height] = area;
    let (right, bottom) = (left + width, top + height);
    let corners = [
        ([left, top], [CORNER_ARM, CORNER_ARM]),
        ([right, top], [-CORNER_ARM, CORNER_ARM]),
        ([right, bottom], [-CORNER_ARM, -CORNER_ARM]),
        ([left, bottom], [CORNER_ARM, -CORNER_ARM]),
    ];
    for (index, (at, inwards)) in corners.into_iter().enumerate() {
        let (colour, width) = if index == corner {
            (ACCENT, 6.0)
        } else {
            (grey, 2.0)
        };
        if !targets {
            line(list, at, [at[0] + inwards[0], at[1]], colour, width);
            line(list, at, [at[0], at[1] + inwards[1]], colour, width);
            continue;
        }
        // A target: two rings, a cross through them, its number beside.
        let thickness = width * 0.5;
        for radius in [CORNER_ARM * 0.75, CORNER_ARM * 0.35] {
            list.add_circle(at, radius, colour)
                .thickness(thickness)
                .num_segments(48)
                .build();
        }
        line(
            list,
            [at[0] - CORNER_ARM, at[1]],
            [at[0] + CORNER_ARM, at[1]],
            colour,
            thickness,
        );
        line(
            list,
            [at[0], at[1] - CORNER_ARM],
            [at[0], at[1] + CORNER_ARM],
            colour,
            thickness,
        );
        list.add_text(
            [at[0] + CORNER_ARM * 0.8, at[1] - CORNER_ARM],
            colour,
            (index + 1).to_string(),
        );
    }
}

/// The instructions of the calibration screen, in the middle of `display`: the corner to aim at,
/// whether the device reports a point (`has_point`; a Wii Remote, `is_remote`, says what it
/// needs otherwise), and how to give up or that the last try `failed`. Returns where they end.
fn draw_calibration_text(
    list: &imgui::DrawListMut<'_>,
    display: [f32; 2],
    corner: usize,
    (has_point, is_remote, failed, targets): (bool, bool, bool, bool),
) -> f32 {
    let centre = [display[0] * 0.5 - 220.0, display[1] * 0.5 - 30.0];
    let lines = [
        (
            ACCENT,
            strings::format(
                &strings::get(if targets {
                    "controls.zapper.calibration.aim_target"
                } else {
                    "controls.zapper.calibration.aim"
                }),
                &[&accessories::corner_name(corner), &(corner + 1).to_string()],
            ),
        ),
        (
            WHITE,
            strings::get(if has_point {
                "controls.zapper.calibration.pull"
            } else if is_remote {
                "controls.zapper.calibration.no_emitters"
            } else {
                "controls.zapper.calibration.no_point"
            }),
        ),
        (
            [0.7, 0.7, 0.7, 1.0],
            strings::get(if failed {
                "controls.zapper.calibration.failed"
            } else {
                "controls.zapper.calibration.leave"
            }),
        ),
    ];
    let mut y = centre[1];
    for (colour, text) in lines {
        list.add_text([centre[0], y], colour, text);
        y += 20.0;
    }
    y
}

fn draw_calibration(ui: &Ui, model: &mut ControlsModel, frame: &mut UiFrame<'_>) {
    let Some(flow) = model.calibration.as_ref() else {
        return;
    };
    let display = ui.io().display_size;
    let corner = flow.corner();
    let failed = flow.failed;
    let margin = flow.margin;
    let device = flow.device.clone();
    let slot = flow.slot;
    // A Wii Remote reports the point its camera aims at; a gun, its own point of the screen.
    let is_remote = device == REMOTE_CALIBRATION;
    let config = frame.input.bindings().zapper(slot).clone();
    let pads = [0, 1].map(|player| frame.input.assigned_pad(player).map(str::to_owned));
    let pads = [pads[0].as_deref(), pads[1].as_deref()];
    let remote = is_remote.then(|| {
        frame
            .host
            .zapper_aimer
            .remote_point(&config, frame.hub, pads)
    });
    // What its camera sees, shown under the instructions.
    let ir_view = is_remote
        .then(|| {
            frame
                .host
                .zapper_aimer
                .remote_view(&config, frame.hub, pads)
        })
        .flatten();
    let mut state = match remote {
        Some(_) => RawMouseState::default(),
        None => frame
            .host
            .zapper_aimer
            .raw_mice()
            .take(&device)
            .unwrap_or_default(),
    };
    // A gun set to a centred 4:3 area is calibrated in that area, as it aims in game.
    if remote.is_none() {
        state.absolute = crate::input::zapper_config::gun_point(&state, config.gun_area);
    }
    if let Some((point, pulled)) = remote {
        state.absolute = point;
        if pulled {
            state.buttons |= BUTTON_LEFT;
        }
    }

    let list = ui.get_foreground_draw_list();
    list.add_rect([0.0, 0.0], display, [0.03, 0.03, 0.05, 0.92])
        .filled(true)
        .build();
    // What is aimed at, in screen pixels: a gun's, the corners of the window; a Wii Remote's,
    // targets inside the whole screen (the emitters are around the screen, not the window).
    let window = frame
        .window_rect
        .unwrap_or([0.0, 0.0, display[0], display[1]]);
    let target = if margin > 0.0 {
        accessories::inset(frame.screen_rect.unwrap_or(window), margin)
    } else {
        window
    };
    // The same, in the window's own points.
    let scale = [
        display[0] / window[2].max(1.0),
        display[1] / window[3].max(1.0),
    ];
    let shown = [
        (target[0] - window[0]) * scale[0],
        (target[1] - window[1]) * scale[1],
        target[2] * scale[0],
        target[3] * scale[1],
    ];
    let hidden = shown[0] < 0.0
        || shown[1] < 0.0
        || shown[0] + shown[2] > display[0]
        || shown[1] + shown[3] > display[1];
    draw_calibration_targets(&list, shown, margin > 0.0, corner);
    if hidden {
        // A window smaller than the screen cannot show targets placed in the screen.
        list.add_text(
            [display[0] * 0.5 - 220.0, display[1] * 0.5 - 60.0],
            [1.0, 0.45, 0.2, 1.0],
            strings::get("controls.zapper.calibration.full_screen"),
        );
    }
    let has_point = state.absolute.is_some();
    let y = draw_calibration_text(
        &list,
        display,
        corner,
        (has_point, is_remote, failed, margin > 0.0),
    );
    if let Some(view) = &ir_view {
        draw_camera_view(&list, [display[0] * 0.5, y + 16.0], view);
    }
    drop(list);

    let pulled = state.buttons & BUTTON_LEFT != 0;
    let done = frame
        .input
        .edit(|bindings, _, _| model.update_calibration(bindings, state.absolute, pulled, target));
    if done {
        crate::ui::zax_ui::play(frame.host, crate::audio::UiSound::Confirm);
    }
}
