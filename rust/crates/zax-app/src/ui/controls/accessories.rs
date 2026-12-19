//! The "Accessories" section of the Controls window as data (lot CONTROLLER, P5b): the two
//! Zappers, each with what aims it, its pad and axes, its zone, its triggers, the calibration of
//! a gun and the fullscreen aim test. Nothing here draws.

// RawInput is a name of the system here, not code.
#![allow(clippy::doc_markdown)]

use crate::input::zapper_config::IrLayout;
use zax_platform::input::raw_mouse::RawMouseInfo;
use zax_platform::input::{
    labels, standard_gamepad as pad, GamepadDevice, GamepadHub, Key, KeyboardDevice,
    PhysicalControl,
};

use super::capture::{aiming_identity, mouse_button_name, zapper_action_name};
use crate::input::gamepad_assignment::GamepadAssignment;
use crate::input::raw_names;
use crate::input::zapper_aim::{self, AimFrame, AimTarget, RawDevices, ZapperAim, ZapperAimer};
use crate::input::zapper_config::{
    axis_count, axis_value, AimMode, AimZone, DetectionStep, GunCalibration, ModeFamily, PadRef,
    TriggerBinding, TriggerControl, TriggerDevice, ZapperAction, ZapperConfig, ZapperSlot, CORNERS,
    MAX_TRIGGERS, STANDARD_AXES,
};
use crate::ui::strings;

fn text(key: &str) -> String {
    strings::get(key)
}

fn text_with(key: &str, args: &[&str]) -> String {
    strings::format(&strings::get(key), args)
}

/// The name of an aim mode.
#[must_use]
pub fn mode_name(mode: AimMode) -> String {
    text(match mode {
        AimMode::System => "controls.zapper.mode.pointer",
        AimMode::Raw => "controls.zapper.mode.raw",
        AimMode::StickAbsolute => "controls.zapper.mode.stick_absolute",
        AimMode::StickRelative => "controls.zapper.mode.stick_relative",
        AimMode::WiiRemote => "controls.zapper.mode.wiiremote",
        AimMode::Touch => "controls.zapper.mode.touch",
    })
}

/// What an aim mode does, in one line.
#[must_use]
pub fn mode_help(mode: AimMode) -> String {
    text(match mode {
        AimMode::System => "controls.zapper.mode.pointer.help",
        AimMode::Raw => "controls.zapper.mode.raw.help",
        AimMode::StickAbsolute => "controls.zapper.mode.stick_absolute.help",
        AimMode::StickRelative => "controls.zapper.mode.stick_relative.help",
        AimMode::WiiRemote => "controls.zapper.mode.wiiremote.help",
        AimMode::Touch => "controls.zapper.mode.touch.help",
    })
}

/// The name of an aim zone.
#[must_use]
pub fn zone_name(zone: AimZone) -> String {
    text(match zone {
        AimZone::Visible => "controls.zapper.zone.visible",
        AimZone::Picture => "controls.zapper.zone.picture",
        AimZone::Window => "controls.zapper.zone.window",
    })
}

/// What an aim zone covers, in one line.
#[must_use]
pub fn zone_help(zone: AimZone) -> String {
    text(match zone {
        AimZone::Visible => "controls.zapper.zone.visible.help",
        AimZone::Picture => "controls.zapper.zone.picture.help",
        AimZone::Window => "controls.zapper.zone.window.help",
    })
}

/// Whether the zone is a setting of `mode`: a stick and a mouse that moves a sight travel in
/// it; the system pointer aims through the window.
#[must_use]
pub const fn has_zone(mode: AimMode) -> bool {
    // The Wii Remote aims through the window, as a gun that reports a point of the screen.
    !matches!(mode, AimMode::System | AimMode::Touch | AimMode::WiiRemote)
}

/// The name of an IR emitter layout.
#[must_use]
pub fn ir_layout_name(layout: IrLayout) -> String {
    text(match layout {
        IrLayout::Square => "controls.zapper.ir.square",
        IrLayout::Diamond => "controls.zapper.ir.diamond",
        IrLayout::Bar => "controls.zapper.ir.bar",
    })
}

/// Where the emitters of `layout` go, as shares of the screen's width and height: the marks of
/// the placement guide. The square's are a third in from each side, above and below (the
/// alignment page of the `OpenFIRE` and Samco guns); the diamond's, the middle of each edge;
/// the bar's, the middle of the top edge.
#[must_use]
pub fn emitter_places(layout: IrLayout) -> &'static [[f32; 2]] {
    const THIRD: f32 = 1.0 / 3.0;
    match layout {
        IrLayout::Square => &[
            [THIRD, 0.0],
            [1.0 - THIRD, 0.0],
            [THIRD, 1.0],
            [1.0 - THIRD, 1.0],
        ],
        IrLayout::Diamond => &[[0.5, 0.0], [1.0, 0.5], [0.5, 1.0], [0.0, 0.5]],
        IrLayout::Bar => &[[0.5, 0.0]],
    }
}

/// What the placement guide says about `layout`.
#[must_use]
pub fn emitter_guide_text(layout: IrLayout) -> String {
    strings::get(match layout {
        IrLayout::Square => "controls.zapper.ir.guide.square",
        IrLayout::Diamond => "controls.zapper.ir.guide.diamond",
        IrLayout::Bar => "controls.zapper.ir.guide.bar",
    })
}

/// What an IR emitter layout is, in one line.
#[must_use]
pub fn ir_layout_help(layout: IrLayout) -> String {
    text(match layout {
        IrLayout::Square => "controls.zapper.ir.square.help",
        IrLayout::Diamond => "controls.zapper.ir.diamond.help",
        IrLayout::Bar => "controls.zapper.ir.bar.help",
    })
}

/// The camera's sensitivity level as shown, 1 to 5.
#[must_use]
pub fn ir_sensitivity_name(level: usize) -> String {
    text_with("controls.zapper.ir.level", &[&(level + 1).to_string()])
}

/// The IR spots the Wii Remote of the Zapper `config` sees now, in camera units, for the live
/// view; none when its remote is not there.
#[must_use]
pub fn ir_spots(
    config: &ZapperConfig,
    pads: &GamepadAssignment,
    hub: &dyn GamepadHub,
) -> Option<[Option<zax_platform::input::wiimote::ir::Point>; 4]> {
    let device = aiming_pad(config, pads, hub)?;
    Some(device.wii_remote()?.state().ir)
}

// ------------------------------------------------------------------ the pad

/// One choice of the pad combo of a Zapper.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PadChoice {
    /// What choosing it sets.
    pub pad: PadRef,
    /// The line shown.
    pub label: String,
}

fn same_pad(left: &PadRef, right: &PadRef) -> bool {
    match (left, right) {
        (PadRef::Pad(left), PadRef::Pad(right)) => left.eq_ignore_ascii_case(right),
        _ => left == right,
    }
}

/// The choices of the pad combo of `config`, and the rank of the one in force: the pad of each
/// player (with the pad it is now), each connected pad, and the precise pad chosen when it is
/// unplugged.
#[must_use]
pub fn pad_choices(
    config: &ZapperConfig,
    pads: &GamepadAssignment,
    hub: &dyn GamepadHub,
) -> (usize, Vec<PadChoice>) {
    let mut choices: Vec<PadChoice> = (0..2)
        .map(|player| {
            let number = (player + 1).to_string();
            let label = match pads.device(hub, player) {
                Some(device) => text_with(
                    "controls.zapper.pad.player_now",
                    &[&number, device.display_name()],
                ),
                None => text_with("controls.zapper.pad.player", &[&number]),
            };
            PadChoice {
                pad: PadRef::Player(player),
                label,
            }
        })
        .collect();
    for device in hub.devices() {
        let pad = PadRef::Pad(device.identity().to_owned());
        if !choices.iter().any(|choice| same_pad(&choice.pad, &pad)) {
            choices.push(PadChoice {
                pad,
                label: device.display_name().to_owned(),
            });
        }
    }
    if let PadRef::Pad(identity) = &config.pad {
        if !choices
            .iter()
            .any(|choice| same_pad(&choice.pad, &config.pad))
        {
            choices.push(PadChoice {
                pad: config.pad.clone(),
                label: text_with("controls.player.unplugged", &[identity]),
            });
        }
    }
    let selected = choices
        .iter()
        .position(|choice| same_pad(&choice.pad, &config.pad))
        .unwrap_or(0);
    (selected, choices)
}

/// The pad that aims `config` now, when it is connected.
#[must_use]
pub fn aiming_pad<'h>(
    config: &ZapperConfig,
    pads: &GamepadAssignment,
    hub: &'h dyn GamepadHub,
) -> Option<&'h dyn GamepadDevice> {
    let identity = aiming_identity(config, pads)?;
    hub.devices()
        .iter()
        .find(|device| device.identity().eq_ignore_ascii_case(identity))
        .map(AsRef::as_ref)
}

// ------------------------------------------------------------------ the axes

/// The name of the axis `index`: its number, and what it is on a pad with a mapping
/// ("Axis 0 · left stick X").
#[must_use]
pub fn axis_name(index: i32, standard: bool) -> String {
    let number = index.to_string();
    let known = match index {
        _ if !standard => None,
        pad::LEFT_STICK_X => Some("controls.zapper.axis.left_x"),
        pad::LEFT_STICK_Y => Some("controls.zapper.axis.left_y"),
        pad::RIGHT_STICK_X => Some("controls.zapper.axis.right_x"),
        pad::RIGHT_STICK_Y => Some("controls.zapper.axis.right_y"),
        4 => Some("controls.zapper.axis.left_trigger"),
        5 => Some("controls.zapper.axis.right_trigger"),
        _ => None,
    };
    match known {
        Some(key) => text_with("controls.zapper.axis.named", &[&number, &text(key)]),
        None => text_with("controls.zapper.axis", &[&number]),
    }
}

/// The axes an aim can be on: those of `device`, or those of a pad with a mapping while the
/// aiming pad is not connected. Each with its name.
#[must_use]
pub fn axis_choices(device: Option<&dyn GamepadDevice>) -> Vec<(i32, String)> {
    let standard = device.is_none_or(GamepadDevice::is_standard);
    let count = device.map_or(STANDARD_AXES, axis_count);
    (0..count)
        .map(|index| (index, axis_name(index, standard)))
        .collect()
}

/// What the live stick view shows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StickView {
    /// Where the stick is, -1 to 1 each way (to the right and downwards), as its two axes read
    /// with their inversions.
    pub position: [f32; 2],
    /// The same with the dead zone taken out: what the aim uses.
    pub aim: [f32; 2],
    /// The dead zone, as a share of the travel.
    pub dead_zone: f32,
}

/// The stick of `device` as `config` reads it; at rest without a device.
#[must_use]
pub fn stick_view(config: &ZapperConfig, device: Option<&dyn GamepadDevice>) -> StickView {
    let axis = |which: usize| -> f32 {
        let value = device.map_or(0.0, |device| axis_value(device, config.axes[which].index));
        if config.axes[which].invert {
            -value
        } else {
            value
        }
    };
    let position = [axis(0).clamp(-1.0, 1.0), axis(1).clamp(-1.0, 1.0)];
    StickView {
        position,
        aim: zapper_aim::dead_zone(position, config.dead_zone),
        dead_zone: config.dead_zone,
    }
}

/// What the detection of the axes asks for now.
#[must_use]
pub fn detection_text(step: DetectionStep) -> String {
    text(match step {
        DetectionStep::PushRight => "controls.zapper.detect.right",
        DetectionStep::Release => "controls.zapper.detect.release",
        DetectionStep::PushDown => "controls.zapper.detect.down",
        DetectionStep::Done => "controls.zapper.detect.done",
    })
}

// ------------------------------------------------------------- RawInput device

/// The choices of the RawInput device combo of `config`, and the rank of the one in force:
/// every mouse and gun together, each device found, and the device chosen when it is not there.
/// Each as its path (empty for all of them) and its name, which is never the path
/// ([`crate::input::raw_names`]): the path is for a tooltip.
#[must_use]
pub fn raw_choices(
    config: &ZapperConfig,
    devices: &[RawMouseInfo],
) -> (usize, Vec<(String, String)>) {
    let mut choices = vec![(String::new(), text("controls.zapper.raw.all"))];
    choices.extend(
        devices
            .iter()
            .map(|device| (device.id.clone(), raw_names::of(&device.id, devices))),
    );
    if !config.raw_device.is_empty() && !devices.iter().any(|device| device.id == config.raw_device)
    {
        choices.push((
            config.raw_device.clone(),
            text_with(
                "controls.player.unplugged",
                &[&raw_names::of(&config.raw_device, devices)],
            ),
        ));
    }
    let selected = choices
        .iter()
        .position(|(id, _)| *id == config.raw_device)
        .unwrap_or(0);
    (selected, choices)
}

// ------------------------------------------------------------------ the triggers

/// What the names of the devices of a trigger are read from.
#[derive(Clone, Copy)]
pub struct TagContext<'a> {
    /// Who plays with which pad.
    pub pads: &'a GamepadAssignment,
    /// The connected pads.
    pub hub: &'a dyn GamepadHub,
    /// The RawInput devices found.
    pub raw: &'a [RawMouseInfo],
}

fn pad_tag(identity: &str, hub: &dyn GamepadHub) -> String {
    hub.devices()
        .iter()
        .find(|device| device.identity().eq_ignore_ascii_case(identity))
        .map_or_else(
            || identity.to_owned(),
            |device| device.display_name().to_owned(),
        )
}

fn raw_tag(path: &str, raw: &[RawMouseInfo]) -> String {
    if path.is_empty() {
        return text("controls.zapper.raw.all");
    }
    raw_names::of(path, raw)
}

fn player_tag(player: usize) -> String {
    text_with("controls.tag.player_pad", &[&(player + 1).to_string()])
}

/// The device of `trigger` of the Zapper `config`, as its tag names it.
#[must_use]
pub fn device_tag(
    trigger: &TriggerBinding,
    config: &ZapperConfig,
    context: &TagContext<'_>,
) -> String {
    match &trigger.device {
        TriggerDevice::AimDevice => match config.mode {
            AimMode::System => text("controls.tag.mouse"),
            AimMode::Touch => text("controls.tag.touch"),
            AimMode::Raw => raw_tag(&config.raw_device, context.raw),
            AimMode::StickAbsolute | AimMode::StickRelative | AimMode::WiiRemote => {
                match &config.pad {
                    PadRef::Player(player) => player_tag(*player),
                    PadRef::Pad(identity) => pad_tag(identity, context.hub),
                }
            }
        },
        TriggerDevice::PlayerPad(player) => player_tag(*player),
        TriggerDevice::Pad(identity) => pad_tag(identity, context.hub),
        TriggerDevice::Keyboard => text("controls.tag.keyboard"),
        TriggerDevice::Raw(path) => raw_tag(path, context.raw),
        TriggerDevice::SystemMouse => text("controls.tag.mouse"),
    }
}

/// The control of a trigger, by name.
#[must_use]
pub fn control_name(control: TriggerControl) -> String {
    match control {
        TriggerControl::Physical(control) => labels::of(control),
        TriggerControl::Mouse(button) => mouse_button_name(button),
    }
}

/// One trigger of an action, as the table shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TriggerCell {
    /// The device, as a tag.
    pub tag: String,
    /// The control.
    pub control: String,
}

/// One action of a Zapper with its triggers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionRow {
    /// The action.
    pub action: ZapperAction,
    /// Its name.
    pub name: String,
    /// Its triggers, at most two.
    pub cells: Vec<TriggerCell>,
    /// Whether it can take one more.
    pub can_add: bool,
}

/// The two actions of `config` with their triggers.
#[must_use]
pub fn action_rows(config: &ZapperConfig, context: &TagContext<'_>) -> [ActionRow; 2] {
    let actions = config.actions();
    [ZapperAction::Trigger, ZapperAction::Offscreen].map(|action| {
        let cells: Vec<TriggerCell> = actions
            .of(action)
            .iter()
            .map(|trigger| TriggerCell {
                tag: device_tag(trigger, config, context),
                control: control_name(trigger.control),
            })
            .collect();
        ActionRow {
            action,
            name: zapper_action_name(action),
            can_add: cells.len() < MAX_TRIGGERS,
            cells,
        }
    })
}

/// The buttons of the box of buttons `device` that `config` holds, with their triggers.
#[must_use]
pub fn box_rows(
    config: &ZapperConfig,
    context: &TagContext<'_>,
    device: crate::input::zapper_config::ButtonBox,
) -> Vec<ActionRow> {
    use crate::input::zapper_config::BUTTON_BOXES;
    let start = BUTTON_BOXES
        .iter()
        .find(|(entry, _)| *entry == device)
        .map_or(0, |(_, start)| *start);
    let actions = config.actions();
    (start..start + device.buttons())
        .map(|place| {
            let action = ZapperAction::Box(place);
            let cells: Vec<TriggerCell> = actions
                .of(action)
                .iter()
                .map(|trigger| TriggerCell {
                    tag: device_tag(trigger, config, context),
                    control: control_name(trigger.control),
                })
                .collect();
            ActionRow {
                action,
                name: zapper_action_name(action),
                can_add: cells.len() < MAX_TRIGGERS,
                cells,
            }
        })
        .collect()
}

/// How a trigger is spelled: its control and, between brackets, its device.
#[must_use]
pub fn trigger_text(
    trigger: &TriggerBinding,
    config: &ZapperConfig,
    context: &TagContext<'_>,
) -> String {
    let control = control_name(trigger.control);
    let tag = device_tag(trigger, config, context);
    format!("{control} ({tag})")
}

/// The four buttons of the Konami Hyper Shot `config` holds, with their triggers.
#[must_use]
pub fn runner_rows(config: &ZapperConfig, context: &TagContext<'_>) -> Vec<ActionRow> {
    let actions = config.actions();
    crate::input::zapper_config::RunnerButton::ALL
        .into_iter()
        .map(|button| {
            let action = ZapperAction::Runner(button);
            let cells: Vec<TriggerCell> = actions
                .of(action)
                .iter()
                .map(|trigger| TriggerCell {
                    tag: device_tag(trigger, config, context),
                    control: control_name(trigger.control),
                })
                .collect();
            ActionRow {
                action,
                name: zapper_action_name(action),
                can_add: cells.len() < MAX_TRIGGERS,
                cells,
            }
        })
        .collect()
}

/// What a Konami Hyper Shot button bound to nothing is: "B of player 1".
#[must_use]
pub fn runner_default(button: crate::input::zapper_config::RunnerButton) -> String {
    let (player, action) = button.default_button();
    let key = if action == crate::input::InputAction::A {
        "controls.runner.default_a"
    } else {
        "controls.runner.default_b"
    };
    strings::format(&strings::get(key), &[&(player + 1).to_string()])
}

/// The twelve buttons of the mat `config` holds, with their triggers.
#[must_use]
pub fn mat_rows(config: &ZapperConfig, context: &TagContext<'_>) -> Vec<ActionRow> {
    let actions = config.actions();
    (0..crate::input::zapper_config::MAT_BUTTONS)
        .map(|button| {
            let action = ZapperAction::Mat(button);
            let cells: Vec<TriggerCell> = actions
                .of(action)
                .iter()
                .map(|trigger| TriggerCell {
                    tag: device_tag(trigger, config, context),
                    control: control_name(trigger.control),
                })
                .collect();
            ActionRow {
                action,
                name: zapper_action_name(action),
                can_add: cells.len() < MAX_TRIGGERS,
                cells,
            }
        })
        .collect()
}

/// The buttons of the Bandai Hyper Shot `config` is, with their triggers.
#[must_use]
pub fn gun_rows(config: &ZapperConfig, context: &TagContext<'_>) -> Vec<ActionRow> {
    let actions = config.actions();
    crate::input::zapper_config::GunButton::ALL
        .into_iter()
        .map(|button| {
            let action = ZapperAction::Button(button);
            let cells: Vec<TriggerCell> = actions
                .of(action)
                .iter()
                .map(|trigger| TriggerCell {
                    tag: device_tag(trigger, config, context),
                    control: control_name(trigger.control),
                })
                .collect();
            ActionRow {
                action,
                name: zapper_action_name(action),
                can_add: cells.len() < MAX_TRIGGERS,
                cells,
            }
        })
        .collect()
}

/// Takes the trigger at `index` out of `action`.
pub fn remove_trigger(config: &mut ZapperConfig, action: ZapperAction, index: usize) {
    let mut triggers = config.actions().of(action).to_vec();
    if index < triggers.len() {
        triggers.remove(index);
        config.set_triggers(action, &triggers);
    }
}

/// The family of modes whose triggers the table of `config` shows.
#[must_use]
pub const fn family(config: &ZapperConfig) -> ModeFamily {
    config.mode.family()
}

// ------------------------------------------------------------------ calibration

/// The calibration of an absolute gun in progress: the gun is aimed at the four corners of the
/// window, one after the other, and its trigger pulled at each.
#[derive(Debug, Clone, PartialEq)]
pub struct CalibrationFlow {
    /// The Zapper whose gun is calibrated.
    pub slot: ZapperSlot,
    /// The RawInput path of the gun.
    pub device: String,
    corners: Vec<[f32; 2]>,
    /// Whether the trigger was held at the last frame (the first frame counts as held: the
    /// click that started the flow is not a shot).
    was_pulled: bool,
    /// Whether the last four corners enclosed nothing: the flow started again.
    pub failed: bool,
    /// How far inside the screen the four points aimed at stand, as a share of its width and
    /// of its height: 0 for the screen's own corners; more for targets nearer to each
    /// other, so that a camera with a narrow view keeps more emitters in sight.
    pub margin: f32,
}

impl CalibrationFlow {
    /// A calibration of the gun `device` of the Zapper `slot`, at its first corner.
    #[must_use]
    pub const fn new(slot: ZapperSlot, device: String) -> Self {
        Self {
            slot,
            device,
            corners: Vec::new(),
            was_pulled: true,
            failed: false,
            margin: 0.0,
        }
    }

    /// The corner to aim at now: 0 top left, 1 top right, 2 bottom right, 3 bottom left.
    #[must_use]
    pub fn corner(&self) -> usize {
        self.corners.len().min(CORNERS - 1)
    }

    /// One frame: `point` is what the gun reports (none for a device that reports no point of
    /// the screen), `pulled` whether its trigger is held, `target` the rectangle of the screen
    /// whose corners are aimed at (left, top, width, height). Returns the calibration once the
    /// four corners are known.
    pub fn update(
        &mut self,
        point: Option<[f32; 2]>,
        pulled: bool,
        target: [f32; 4],
    ) -> Option<GunCalibration> {
        let shot = pulled && !self.was_pulled;
        self.was_pulled = pulled;
        let (true, Some(point)) = (shot, point) else {
            return None;
        };
        self.corners.push(point);
        if self.corners.len() < CORNERS {
            return None;
        }
        let corners = [
            self.corners[0],
            self.corners[1],
            self.corners[2],
            self.corners[3],
        ];
        self.corners.clear();
        let calibration = GunCalibration::new(corners, target);
        self.failed = calibration.is_none();
        calibration
    }
}

/// `area` (left, top, width, height) with `margin` of its width taken off each side and as much
/// of its height off the top and the bottom: its corners are the four points a calibration
/// with that margin aims at.
#[must_use]
pub fn inset(area: [f32; 4], margin: f32) -> [f32; 4] {
    let margin = margin.clamp(0.0, 0.45);
    [
        area[0] + area[2] * margin,
        area[1] + area[3] * margin,
        area[2] * (1.0 - 2.0 * margin),
        area[3] * (1.0 - 2.0 * margin),
    ]
}

/// The name of the corner `corner` of a calibration.
#[must_use]
pub fn corner_name(corner: usize) -> String {
    text(match corner {
        0 => "controls.zapper.corner.top_left",
        1 => "controls.zapper.corner.top_right",
        2 => "controls.zapper.corner.bottom_right",
        _ => "controls.zapper.corner.bottom_left",
    })
}

// ------------------------------------------------------------------ the aim test

/// How many shots the test screen keeps on screen.
pub const MAX_SHOTS: usize = 64;

/// The fullscreen aim test in progress: the Zapper aimed as it is set, on a sight of its own
/// (the game's is left alone), with a mark where each shot went.
#[derive(Debug, Default)]
pub struct AimTest {
    /// The Zapper under test.
    pub slot: Option<ZapperSlot>,
    aimer: ZapperAimer,
    /// Where each shot went, oldest first.
    pub shots: Vec<AimTarget>,
    /// The aim of the last frame.
    pub last: Option<ZapperAim>,
    was_trigger: bool,
}

impl AimTest {
    /// A test of the Zapper `slot`.
    #[must_use]
    pub fn new(slot: ZapperSlot) -> Self {
        Self {
            slot: Some(slot),
            // The control that opened the test is not a shot.
            was_trigger: true,
            ..Self::default()
        }
    }

    /// One frame: the aim of `config` over `frame` and the RawInput devices `raw`; a pull of
    /// the trigger leaves a mark where it aimed.
    pub fn update(
        &mut self,
        config: &ZapperConfig,
        calibration: Option<&GunCalibration>,
        frame: &AimFrame<'_>,
        raw: &mut dyn RawDevices,
    ) -> ZapperAim {
        let aim = self.aimer.sample_with(0, config, calibration, frame, raw);
        if aim.trigger && !self.was_trigger {
            if self.shots.len() >= MAX_SHOTS {
                self.shots.remove(0);
            }
            self.shots.push(aim.target);
        }
        self.was_trigger = aim.trigger;
        self.last = Some(aim);
        aim
    }
}

/// Whether the player asks to leave the test screen: Escape, or View and Menu held together on
/// a pad with a mapping.
#[must_use]
pub fn leave_asked(keyboard: Option<&dyn KeyboardDevice>, hub: &dyn GamepadHub) -> bool {
    let escape = keyboard.is_some_and(|keyboard| keyboard.is_down(Key::Escape.code()));
    let pad = hub.devices().iter().any(|device| {
        device.is_standard()
            && device.value(PhysicalControl::button(pad::BACK)) > 0.5
            && device.value(PhysicalControl::button(pad::START)) > 0.5
    });
    escape || pad
}

/// The NES picture, in pixels.
pub const PICTURE: [f32; 2] = [256.0, 240.0];

/// Where the test screen frames the game picture when no game shows one: a 4:3 rectangle in the
/// middle of the display, room left under it for the strip (left, top, width, height).
#[must_use]
pub fn neutral_picture(display: [f32; 2], strip: f32) -> [f32; 4] {
    let room = [display[0] * 0.9, ((display[1] - strip) * 0.9).max(1.0)];
    let height = room[1].min(room[0] * 3.0 / 4.0);
    let width = height * 4.0 / 3.0;
    [
        (display[0] - width) * 0.5,
        ((display[1] - strip) - height) * 0.5,
        width,
        height,
    ]
}

/// The point of the display the NES pixel `pixel` (fractions allowed) is at in the framed
/// picture `picture`.
#[must_use]
pub fn point_of_pixel(picture: [f32; 4], pixel: [f32; 2]) -> [f32; 2] {
    [
        picture[0] + pixel[0] / PICTURE[0] * picture[2],
        picture[1] + pixel[1] / PICTURE[1] * picture[3],
    ]
}

/// The NES pixel the point `point` of the display is on in the framed picture `picture`; none
/// outside it.
#[must_use]
pub fn pixel_of_point(picture: [f32; 4], point: [f32; 2]) -> Option<[i32; 2]> {
    let share = [
        (point[0] - picture[0]) / picture[2].max(1.0),
        (point[1] - picture[1]) / picture[3].max(1.0),
    ];
    #[allow(clippy::cast_possible_truncation)] // within the picture
    (0.0..1.0)
        .contains(&share[0])
        .then_some(())
        .filter(|()| (0.0..1.0).contains(&share[1]))
        .map(|()| {
            [
                (share[0] * PICTURE[0]).floor() as i32,
                (share[1] * PICTURE[1]).floor() as i32,
            ]
        })
}
