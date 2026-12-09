//! The robot on the screen (lot ROB): its model posed from the state of `zax_nes::rob`, lit,
//! drawn by [`super::raster`] into one picture with a depth buffer and shown as one image of the
//! interface, so that it shows the same with every renderer and on every platform. And the
//! player's hand, which puts a fallen gyro or block back.
//!
//! The poses follow Robert's `RobotVisual.cs`: 60 degrees per column, 1.4 cm per height step,
//! 10 degrees of arm opening.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_3, PI};

use imgui::{DrawListMut, MouseButton, TextureId, Ui};
use zax_nes::rob::{robot, Accessory, Block, Rob};
use zax_platform::ui_image::{PictureUpdate, FIRST_PICTURE_ID};

use super::model::{Affine, Model, Surface, Texture};
use super::raster::{self, Lens, Paint, Triangle};

/// The interface texture id of the robot's picture, and of the model compared with it: after
/// the players' sights (`FIRST_PICTURE_ID + 2` to `+ 65`), which they once overlapped.
const SCENE_ID: usize = FIRST_PICTURE_ID + 66;
const COMPARED_ID: usize = FIRST_PICTURE_ID + 67;
/// The largest picture drawn, in pixels: a larger panel shows it stretched.
const MOST_PIXELS: f32 = 1280.0 * 1000.0;

/// Metres per height step, and the arms' lowest point, as Robert's visual has them.
const HEIGHT_STEP: f32 = 0.014;
/// How far, in points, the pointer may move between press and release for a click of the hand.
const HAND_CLICK_SLOP: f32 = 6.0;
const LOWEST: f32 = -0.07;
/// Degrees of arm opening when fully open.
const ARM_DEGREES: f32 = 10.0;
/// Where a standing gyro and a standing block sit, before their column's turn.
const GYRO_BASE: [f32; 3] = [0.13, 0.072, 0.0];
const BLOCK_BASE: [f32; 3] = [0.13, 0.084, 0.0];
/// The point the camera looks at and turns around: a little in front of the robot, toward the
/// trough and the controller on its left, so the whole Gyromite kit is in view.
const TARGET: [f32; 3] = [0.05, 0.09, -0.06];
/// How far below the arms' held-object point a held gyro's origin hangs.
const HELD_GYRO_DROP: f32 = -0.012;
/// The blinking dot under a held gyro's stem: its radius on the table, in metres, and how many
/// times a second it comes on.
const MARKER_RADIUS: f32 = 0.0035;
const MARKER_BLINKS: f32 = 8.0;
/// How fast the stripes of a gyro at full speed are drawn turning, in turns a second: far below
/// the real speed, which would only flicker at the screen's rate.
const SHOWN_SPIN: f32 = 6.0;

/// Where the light comes from: Robert's two lights, and a little from the eye.
const LIGHTS: [[f32; 3]; 2] = [[0.5, 0.707, 0.5], [-0.5, 0.707, -0.5]];
/// The height under which a face gets darker towards the table, in metres.
const GROUND_SHADOW: f32 = 0.05;

/// The rectangle of the window the robot is drawn in, in interface points.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Panel {
    pub min: [f32; 2],
    pub max: [f32; 2],
}

impl Panel {
    /// Whether `point` is inside.
    #[must_use]
    pub fn contains(&self, point: [f32; 2]) -> bool {
        (self.min[0]..self.max[0]).contains(&point[0])
            && (self.min[1]..self.max[1]).contains(&point[1])
    }
}

/// What the player's hand holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Held {
    Gyro(usize),
    Block(Block),
}

/// The view of the robot: its camera, the gyros' drawn turn, the hand.
#[derive(Debug, Clone, PartialEq)]
pub struct RobotView {
    yaw: f32,
    pitch: f32,
    distance: f32,
    gyro_angles: [f32; 2],
    hand: Option<Held>,
    /// Where the left button went down, to tell a click of the hand from a drag.
    pressed_at: Option<[f32; 2]>,
    /// Draws a blinking white dot on the table under a held gyro's stem, to aim the drop.
    pub show_stem_marker: bool,
    /// The room's options (lot ROB, owner request 2026-12-08).
    options: RoomOptions,
    /// Real time, in seconds, that makes the dot blink.
    clock: f32,
}

impl Default for RobotView {
    fn default() -> Self {
        // For captures: `ZAXNES_ROB_CAMERA=yaw,pitch,distance` (radians, metres) starts the view
        // elsewhere.
        let start = std::env::var("ZAXNES_ROB_CAMERA")
            .ok()
            .map(|text| text.split(',').filter_map(|v| v.trim().parse::<f32>().ok()).collect::<Vec<_>>())
            .filter(|values| values.len() == 3);
        let [yaw, pitch, distance] = start.map_or([2.356, 0.5, 0.92], |v| [v[0], v[1], v[2]]);
        Self {
            // Robert's camera: from the front right of the robot, a third of the way up.
            yaw,
            pitch,
            distance,
            gyro_angles: [0.0; 2],
            hand: None,
            pressed_at: None,
            show_stem_marker: true,
            options: RoomOptions::default(),
            clock: 0.0,
        }
    }
}

struct Camera {
    eye: [f32; 3],
    right: [f32; 3],
    up: [f32; 3],
    forward: [f32; 3],
    focal: f32,
    centre: [f32; 2],
    /// The mean colour of the television's picture, which lights the room.
    tv: [f32; 3],
    /// The room's own light and the television's, as factors of their usual strength.
    room_light: f32,
    tv_strength: f32,
}

/// What the room shows and how it is lit: the options `video.rob_*`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[allow(clippy::struct_excessive_bools)] // One switch per option of the settings.
pub struct RoomOptions {
    /// The floor and walls; without them, a plain dark floor.
    pub room: bool,
    /// The cabinet and the television.
    pub tv: bool,
    /// The game on the television's screen (computed only when the screen is in view).
    pub tv_screen: bool,
    /// The room's own light and the television's, as factors of their usual strength.
    pub room_light: f32,
    pub tv_light: f32,
    /// Whether a flash the robot sees lights the room with the screen's colour.
    pub flash_light: bool,
    /// The blinking dot under a held gyro's stem.
    pub stem_marker: bool,
    /// Left and right the other way round when the view is turned (drag, camera controls).
    pub invert_turn: bool,
}

impl Default for RoomOptions {
    fn default() -> Self {
        Self {
            room: true,
            tv: true,
            tv_screen: true,
            room_light: 1.0,
            tv_light: 1.0,
            flash_light: true,
            stem_marker: true,
            invert_turn: false,
        }
    }
}

/// How much of the room's own light is left: the room is dim, the television lights it.
const AMBIENT: f32 = 0.42;
/// How strongly the television's picture lights what faces it, a metre away: on purpose far
/// stronger than a real set, so the light shows.
const TV_STRENGTH: f32 = 4.0;
/// The glow of the tube even on a black picture: the screen always gives some light.
const TV_GLOW: [f32; 3] = [0.30, 0.33, 0.40];
/// How much a flash the robot sees adds to that glow, times the screen's mean colour.
const FLASH_GAIN: f32 = 1.6;

impl Camera {
    /// The light the television's screen gives a face at `centre` turned to `normal`, by colour:
    /// strongest straight in front of the screen, falling off with the distance.
    fn tv_light(&self, centre: [f32; 3], normal: [f32; 3]) -> [f32; 3] {
        let to_screen = sub(SCREEN_CENTRE, centre);
        let distance = dot(to_screen, to_screen).sqrt().max(0.05);
        let direction = scale(to_screen, 1.0 / distance);
        // The screen faces -x: it lights what is on that side, most what is in front of it.
        let facing = dot(normal, direction).max(0.0) * direction[0].max(0.0);
        let strength = TV_STRENGTH * self.tv_strength * facing / (1.0 + 0.6 * distance * distance);
        std::array::from_fn(|k| (TV_GLOW[k] + self.tv[k]) * strength)
    }

    /// Where `point` is on the screen and how far in front of the eye, `None` behind it.
    fn project(&self, point: [f32; 3]) -> Option<([f32; 2], f32)> {
        let d = sub(point, self.eye);
        let z = dot(d, self.forward);
        if z < 0.01 {
            return None;
        }
        let x = dot(d, self.right) / z * self.focal;
        let y = dot(d, self.up) / z * self.focal;
        Some(([self.centre[0] + x, self.centre[1] - y], z))
    }

    /// `point` in the camera's space: x right, y up, z forward.
    fn view(&self, point: [f32; 3]) -> [f32; 3] {
        let d = sub(point, self.eye);
        [dot(d, self.right), dot(d, self.up), dot(d, self.forward)]
    }
}

/// The triangles of one frame of the scene, and what the hand can pick up in it.
struct Scene<'a> {
    model: &'static Model,
    camera: &'a Camera,
    items: Vec<Triangle>,
    targets: Vec<(Held, [f32; 3])>,
    /// Where on the table the stem marker is drawn, when it shows.
    marker: Option<[f32; 3]>,
    /// The robot and its table as they stand, or reflected left for right
    /// (`RoomOptions::invert_turn`).
    mirror: Affine,
}

impl Scene<'_> {
    fn add(&mut self, world: &Affine, path: &str, lit: bool) {
        if let Some(surfaces) = self.model.surfaces(path) {
            let world = self.mirror.then(world);
            add_surfaces(&mut self.items, self.camera, &world, surfaces, lit);
        }
    }

    /// What the hand can pick up at `point` of the robot's table.
    fn target(&mut self, held: Held, point: [f32; 3]) {
        self.targets.push((held, self.mirror.point(point)));
    }

    /// The robot posed as `robot` stands; returns where its arms hold things.
    fn add_robot(&mut self, robot: &robot::Robot) -> Affine {
        let model = self.model;
        let base = chain(model, "Robot/BaseAndHead");
        self.add(&base, "Robot/BaseAndHead", false);
        let led = base.then(&model.local("Robot/BaseAndHead/LED"));
        self.add(&led, "Robot/BaseAndHead/LED", robot.led_on());
        let turn = Affine::rotation_y(-narrow(robot.rotation()) * FRAC_PI_3);
        let lift = narrow(robot.height()) * HEIGHT_STEP + LOWEST;
        self.add(
            &turn.then(&model.local("Robot/Rotation/Spine")),
            "Robot/Rotation/Spine",
            false,
        );
        let height = turn.then(&Affine::translation(0.0, lift, 0.0));
        self.add(
            &height.then(&model.local("Robot/Rotation/Height/Shoulders")),
            "Robot/Rotation/Height/Shoulders",
            false,
        );
        let arms = arms_at(model, robot.rotation(), robot.height());
        let opening = (narrow(robot.arms()) * ARM_DEGREES).to_radians();
        for (name, sign) in [("LeftArm", 1.0), ("RightArm", -1.0)] {
            let path = format!("Robot/Rotation/Height/Arms/{name}");
            let local =
                Affine::rotation_y(sign * opening).with_translation(model.local(&path).origin());
            self.add(&arms.then(&local), &path, false);
        }
        held_at(model, robot.rotation(), robot.height())
    }

    /// The spinner, the trays, the holders and the two gyros.
    fn add_gyromite(&mut self, robot: &robot::Robot, view: &RobotView, held_at: &Affine) {
        let Accessory::Gyros { gyros, held } = robot.accessory() else {
            return;
        };
        let model = self.model;
        for path in [
            "Robot/GyroHolders/Spinner/Top",
            "Robot/GyroHolders/Spinner/Cube",
            "Robot/GyroHolders/Right1",
            "Robot/GyroHolders/Right2",
            "Robot/GyroHolders/Struts",
            "Robot/GyroHolders/TrayFrame",
            "Robot/GyroHolders/Levers",
            "Robot/GyroHolders/Pad",
        ] {
            self.add(&chain(model, path), path, false);
        }
        // A pressed tray: its cap sinks, its lever's end dips and pushes the pad's button in
        // (the pad stands with its face toward the levers, its buttons pressed along -z).
        let (a, b) = robot.buttons();
        for (cap, end, button, pressed) in [
            (
                "Robot/GyroHolders/AButton",
                "Robot/GyroHolders/LeverAEnd",
                "Robot/GyroHolders/PadA",
                a,
            ),
            (
                "Robot/GyroHolders/BButton",
                "Robot/GyroHolders/LeverBEnd",
                "Robot/GyroHolders/PadB",
                b,
            ),
        ] {
            let (sink, dip, push) = if pressed {
                (
                    Affine::translation(0.0, -0.004, 0.0),
                    Affine::translation(0.0, -0.002, -0.0015),
                    Affine::translation(0.0, 0.0, -0.0015),
                )
            } else {
                (Affine::IDENTITY, Affine::IDENTITY, Affine::IDENTITY)
            };
            self.add(&sink.then(&chain(model, cap)), cap, false);
            self.add(&dip.then(&chain(model, end)), end, false);
            self.add(&push.then(&chain(model, button)), button, false);
        }
        for (index, gyro) in gyros.iter().enumerate() {
            let spin = Affine::rotation_y(view.gyro_angles[index]);
            let world = if *held == Some(index) {
                let hanging = held_at.then(&Affine::translation(0.0, HELD_GYRO_DROP, 0.0));
                if view.show_stem_marker && view.options.stem_marker && (view.clock * MARKER_BLINKS * 2.0).floor() % 2.0 < 1.0 {
                    let stem = self.mirror.point(hanging.origin());
                    self.marker = Some([stem[0], 0.0005, stem[2]]);
                }
                hanging.then(&spin)
            } else if gyro.toppled {
                if view.hand == Some(Held::Gyro(index)) {
                    continue;
                }
                let place = fallen_gyro(gyro.column, index);
                self.target(Held::Gyro(index), place.origin());
                place
            } else {
                let position = stand_of_gyro(gyro.column);
                Affine::translation(position[0], position[1], position[2]).then(&spin)
            };
            let path = if index == 0 {
                "Robot/Gyros/Gyro1"
            } else {
                "Robot/Gyros/Gyro2"
            };
            self.add(&world, path, false);
        }
    }

    /// The five holders and the five blocks.
    fn add_stack_up(&mut self, robot: &robot::Robot, view: &RobotView, held_at: &Affine) {
        let Accessory::Blocks {
            stacks,
            held,
            toppled,
        } = robot.accessory()
        else {
            return;
        };
        for name in ["Right2", "Right1", "Center", "Left1", "Left2"] {
            let path = format!("Robot/BlockHolders/{name}");
            self.add(&chain(self.model, &path), &path, false);
        }
        for (column, stack) in stacks.iter().enumerate() {
            for (level, block) in stack.iter().enumerate() {
                let position = block_point(column, level);
                let world = Affine::translation(position[0], position[1], position[2]);
                self.add(&world, block_path(*block), false);
            }
        }
        for (level, block) in held.iter().enumerate() {
            let lift = Affine::translation(0.0, HEIGHT_STEP * small(level), 0.0);
            self.add(&held_at.then(&lift), block_path(*block), false);
        }
        for (index, block) in toppled.iter().enumerate() {
            if view.hand == Some(Held::Block(*block)) {
                continue;
            }
            let place = fallen_block(index);
            self.target(Held::Block(*block), place.origin());
            self.add(&place, block_path(*block), false);
        }
    }
}

impl RobotView {
    /// Draws `rob` in `panel`, lets the hand act on it, and returns the pictures the interface
    /// must be given first (the robot's, drawn anew each frame). `seconds` of real time went by.
    pub fn draw(
        &mut self,
        ui: &Ui,
        rob: &mut Rob,
        screen: Screen<'_>,
        panel: Panel,
        seconds: f32,
    ) -> Vec<PictureUpdate> {
        self.turn_gyros(rob, seconds);
        self.clock = (self.clock + seconds) % 3600.0;
        // The room's light stays steady; only a flash the robot itself sees (the sensor's own
        // test) lights it with the screen's colour, so the game's flashes show and nothing else
        // flickers.
        let flash = zax_nes::rob::brightness_of(screen.records, screen.palette)
            >= zax_nes::rob::LIGHT_THRESHOLD;
        let tv = if flash && self.options.flash_light {
            mean_color(screen).map(|value| value * FLASH_GAIN)
        } else {
            [0.0; 3]
        };
        let mut updates = Vec::with_capacity(2);
        // A model to compare with (`ZAXNES_ROB_COMPARE`) takes the left half, posed alike.
        let panel = if let Some(other) = Model::compared() {
            let middle = f32::midpoint(panel.min[0], panel.max[0]);
            let left = Panel {
                min: panel.min,
                max: [middle, panel.max[1]],
            };
            updates.push(self.draw_model(ui, rob, (screen, tv), other, left, COMPARED_ID).2);
            Panel {
                min: [middle, panel.min[1]],
                max: panel.max,
            }
        } else {
            panel
        };
        let (camera, targets, update) =
            self.draw_model(ui, rob, (screen, tv), Model::get(), panel, SCENE_ID);
        updates.push(update);
        self.use_hand(ui, rob, panel, &camera, &targets);
        updates
    }

    /// Draws `model` posed as `rob` stands, in `panel`, as the picture `id`, the television
    /// showing `screen` (only when its screen is in view) and lighting the room with `tv`;
    /// returns the camera, what the hand can pick up and the picture.
    fn draw_model(
        &self,
        ui: &Ui,
        rob: &Rob,
        (screen, tv): (Screen<'_>, [f32; 3]),
        model: &'static Model,
        panel: Panel,
        id: usize,
    ) -> (Camera, Vec<(Held, [f32; 3])>, PictureUpdate) {
        let mut camera = self.camera(panel);
        camera.tv = tv;
        camera.room_light = self.options.room_light;
        camera.tv_strength = self.options.tv_light;
        let options = self.options;
        let shown = (options.tv && options.tv_screen && screen_in_view(&camera, panel))
            .then(|| screen_image(screen));
        let (mut triangles, targets) = self.scene(rob, model, &camera);
        if options.tv {
            add_screen(&mut triangles, &camera, shown.is_some());
        }
        let scale = ui.io().display_framebuffer_scale[0].max(1.0);
        let picture = picture(&triangles, &camera, panel, scale, shown.as_ref());
        ui.get_background_draw_list()
            .add_image(TextureId::new(id), panel.min, panel.max)
            .build();
        (
            camera,
            targets,
            PictureUpdate {
                id,
                picture: Some(picture),
            },
        )
    }

    /// The triangles of `model` posed as `rob` stands, seen by `camera`, the table included;
    /// and what the hand can pick up.
    fn scene(
        &self,
        rob: &Rob,
        model: &'static Model,
        camera: &Camera,
    ) -> (Vec<Triangle>, Vec<(Held, [f32; 3])>) {
        let mut scene = Scene {
            model,
            camera,
            items: Vec::with_capacity(16_384),
            targets: Vec::new(),
            marker: None,
            mirror: self.mirror(),
        };
        let robot = rob.robot();
        let held_at = scene.add_robot(robot);
        scene.add_gyromite(robot, self, &held_at);
        scene.add_stack_up(robot, self, &held_at);
        let Scene {
            mut items,
            targets,
            marker,
            ..
        } = scene;
        if self.options.room {
            add_floor(&mut items, camera);
        } else {
            add_plain_floor(&mut items, camera);
        }
        if self.options.tv {
            add_television(&mut items, camera);
        }
        if let Some(point) = marker {
            add_marker(&mut items, camera, point);
        }
        (items, targets)
    }

    /// The room's options, read from the settings each frame.
    pub fn set_options(&mut self, options: RoomOptions) {
        self.options = options;
    }

    /// Turns the view around the robot as the game's camera turns for a drag: `right` and `up`
    /// pixels, 0.1 degree each (REQ-INP-091's rate).
    pub fn orbit(&mut self, right: f32, up: f32) {
        let step = 0.1_f32.to_radians();
        self.yaw -= right * step;
        self.pitch = (self.pitch - up * step).clamp(0.05, 1.45);
    }

    /// The robot and its table reflected left for right when its arm's left and right are
    /// inverted (owner request): the robot faces +x, its left and right lie along z, its axis
    /// at z = 0. The arm then turns the other way for the same command, and the spinner, the
    /// trays, the holders and what stands on them go to the other side with it, so the game
    /// finds them where its commands send the arm. The room, the television and the view stay.
    fn mirror(&self) -> Affine {
        if self.options.invert_turn {
            Affine([[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, -1.0, 0.0]])
        } else {
            Affine::IDENTITY
        }
    }

    /// Comes closer (`notches` > 0) or goes back, as the wheel and a pinch zoom the game.
    pub fn zoom(&mut self, notches: f32) {
        self.distance = (self.distance * 0.9_f32.powf(notches)).clamp(0.25, 1.6);
    }

    fn camera(&self, panel: Panel) -> Camera {
        let target = TARGET;
        let (sy, cy) = self.yaw.sin_cos();
        let (sp, cp) = self.pitch.sin_cos();
        let eye = add3(target, scale([sy * cp, sp, -cy * cp], self.distance));
        let forward = normalize(sub(target, eye));
        let right = normalize(cross(forward, [0.0, 1.0, 0.0]));
        let up = cross(right, forward);
        let height = panel.max[1] - panel.min[1];
        let width = panel.max[0] - panel.min[0];
        // A vertical field of 40 degrees, wider when the panel is narrow.
        let half = (20.0_f32).to_radians().tan();
        let focal = (height.min(width * 1.3) / 2.0) / half;
        Camera {
            eye,
            right,
            up,
            forward,
            focal,
            centre: [
                f32::midpoint(panel.min[0], panel.max[0]),
                f32::midpoint(panel.min[1], panel.max[1]),
            ],
            tv: [0.0; 3],
            room_light: 1.0,
            tv_strength: 1.0,
        }
    }

    fn turn_gyros(&mut self, rob: &Rob, seconds: f32) {
        if let Accessory::Gyros { gyros, .. } = rob.robot().accessory() {
            for (angle, gyro) in self.gyro_angles.iter_mut().zip(gyros) {
                let speed = narrow(gyro.spin / robot::MAX_SPIN_SECONDS) * SHOWN_SPIN * 2.0 * PI;
                *angle = (*angle + speed * seconds) % (2.0 * PI);
            }
        }
    }

    /// The hand: a fallen gyro or block is picked up with a click, and put on a stand or column
    /// with another; a click elsewhere lets it fall again.
    fn use_hand(
        &mut self,
        ui: &Ui,
        rob: &mut Rob,
        panel: Panel,
        camera: &Camera,
        targets: &[(Held, [f32; 3])],
    ) {
        let io = ui.io();
        let mouse = io.mouse_pos;
        let inside = panel.contains(mouse) && !io.want_capture_mouse;
        if !inside {
            return;
        }
        let near = |point: [f32; 3]| {
            camera
                .project(point)
                .is_some_and(|(screen, _)| distance(screen, mouse) < 26.0)
        };
        // A click, not the end of a drag (a drag turns the view).
        if ui.is_mouse_clicked(MouseButton::Left) {
            self.pressed_at = Some(mouse);
        }
        let clicked = ui.is_mouse_released(MouseButton::Left)
            && self
                .pressed_at
                .take()
                .is_some_and(|pressed| distance(pressed, mouse) < HAND_CLICK_SLOP);
        if clicked {
            match self.hand {
                None => {
                    self.hand = targets
                        .iter()
                        .find(|(_, point)| near(*point))
                        .map(|(held, _)| *held);
                }
                Some(held) => {
                    let mirror = self.mirror();
                    let column = (0..5)
                        .find(|&column| near(mirror.point(stand_point(rob, column))));
                    let placed = column.is_some_and(|column| match held {
                        Held::Gyro(index) => rob.robot_mut().put_gyro_back(index, column),
                        Held::Block(block) => rob.robot_mut().put_block_back(block, column),
                    });
                    if placed || column.is_none() {
                        self.hand = None;
                    }
                }
            }
        }
        ui.set_mouse_cursor(None);
        let list = ui.get_foreground_draw_list();
        if let Some(held) = self.hand {
            let colour = match held {
                Held::Gyro(_) => [0.75, 0.75, 0.78, 1.0],
                Held::Block(block) => block_colour(block),
            };
            list.add_circle([mouse[0] + 14.0, mouse[1] + 20.0], 9.0, colour)
                .filled(true)
                .build();
            list.add_circle(
                [mouse[0] + 14.0, mouse[1] + 20.0],
                9.0,
                [0.0, 0.0, 0.0, 1.0],
            )
            .build();
        }
        draw_hand(&list, mouse);
    }
}

/// Where the arms are, turned to `rotation` (-2 to 2) and raised to `height` (0 to 5).
fn arms_at(model: &Model, rotation: f64, height: f64) -> Affine {
    let turn = Affine::rotation_y(-narrow(rotation) * FRAC_PI_3);
    let lift = narrow(height) * HEIGHT_STEP + LOWEST;
    turn.then(&Affine::translation(0.0, lift, 0.0))
        .then(&model.local("Robot/Rotation/Height/Arms"))
}

/// Where the arms hold a gyro or a block: the axis of a held gyro's stem goes through it.
fn held_at(model: &Model, rotation: f64, height: f64) -> Affine {
    arms_at(model, rotation, height).then(&model.local("Robot/Rotation/Height/Arms/HeldObject"))
}

/// The world transform of the node at `path`: its ancestors' local transforms, then its own.
fn chain(model: &Model, path: &str) -> Affine {
    let mut world = Affine::IDENTITY;
    let mut at = 0;
    while let Some(next) = path[at..].find('/').map(|found| at + found) {
        world = world.then(&model.local(&path[..next]));
        at = next + 1;
    }
    world.then(&model.local(path))
}

/// `point` turned to `column` (column 2 straight ahead, a higher one to the robot's right).
fn column_point(column: usize, point: [f32; 3]) -> [f32; 3] {
    #[allow(clippy::cast_precision_loss)] // 0 to 4.
    let angle = -(column as f32 - 2.0) * FRAC_PI_3;
    Affine::rotation_y(angle).point(point)
}

/// Where the hand puts something in `column`: on the stand, or on top of the stack.
fn stand_point(rob: &Rob, column: usize) -> [f32; 3] {
    match rob.robot().accessory() {
        Accessory::Blocks { stacks, .. } => {
            block_point(column, stacks.get(column).map_or(0, Vec::len))
        }
        _ => stand_of_gyro(column),
    }
}

/// Where a gyro stands in `column`: on the spinner, a tray or a holder.
fn stand_of_gyro(column: usize) -> [f32; 3] {
    let rest = if column == 0 { 3.0 } else { 1.0 };
    column_point(
        column,
        [
            GYRO_BASE[0],
            GYRO_BASE[1] + HEIGHT_STEP * rest,
            GYRO_BASE[2],
        ],
    )
}

/// Where the block `level` blocks up a stack of `column` sits.
fn block_point(column: usize, level: usize) -> [f32; 3] {
    column_point(
        column,
        [
            BLOCK_BASE[0],
            BLOCK_BASE[1] + HEIGHT_STEP * small(level),
            BLOCK_BASE[2],
        ],
    )
}

/// A count of a few things (columns, levels, blocks) as a coordinate.
#[allow(clippy::cast_precision_loss)] // Never more than a handful.
const fn small(count: usize) -> f32 {
    count as f32
}

/// A position of the simulation (heights, turns, openings of a few units) for drawing.
#[allow(clippy::cast_possible_truncation)] // Small values; f32 is plenty to draw them.
const fn narrow(value: f64) -> f32 {
    value as f32
}

/// A fallen gyro, on its side on the table beyond the column it fell from.
fn fallen_gyro(column: usize, index: usize) -> Affine {
    #[allow(clippy::cast_precision_loss)] // 0 or 1.
    let side = index as f32 * 0.045 - 0.0225;
    let position = column_point(column, [0.21, 0.036, side]);
    #[allow(clippy::cast_precision_loss)] // 0 to 4.
    let facing = Affine::rotation_y(-(column as f32 - 2.0) * FRAC_PI_3);
    Affine::translation(position[0], position[1], position[2])
        .then(&facing)
        .then(&Affine::rotation_x(FRAC_PI_2))
}

/// A knocked-over block, on the table in front of the robot.
fn fallen_block(index: usize) -> Affine {
    #[allow(clippy::cast_precision_loss)] // At most five.
    let k = index as f32;
    Affine::translation(0.23, 0.005, -0.1 + k * 0.05).then(&Affine::rotation_y(k * 0.7))
}

const fn block_path(block: Block) -> &'static str {
    match block {
        Block::Red => "Robot/Blocks/Red",
        Block::Yellow => "Robot/Blocks/Yellow",
        Block::Green => "Robot/Blocks/Green",
        Block::Blue => "Robot/Blocks/Blue",
        Block::White => "Robot/Blocks/White",
    }
}

const fn block_colour(block: Block) -> [f32; 4] {
    match block {
        Block::Red => [0.81, 0.27, 0.24, 1.0],
        Block::Yellow => [0.84, 0.85, 0.09, 1.0],
        Block::Green => [0.2, 0.67, 0.2, 1.0],
        Block::Blue => [0.21, 0.38, 0.81, 1.0],
        Block::White => [0.8, 0.8, 0.8, 1.0],
    }
}

/// Lights the triangles of `surfaces` placed by `world` and puts them in the camera's space.
fn add_surfaces(
    items: &mut Vec<Triangle>,
    camera: &Camera,
    world: &Affine,
    surfaces: &[Surface],
    lit: bool,
) {
    for surface in surfaces {
        let look = surface.look;
        for triangle in &surface.triangles {
            let corners = triangle.corners.map(|corner| world.point(corner));
            let mut normal = normalize(cross(
                sub(corners[1], corners[0]),
                sub(corners[2], corners[0]),
            ));
            if let Some(stored) = triangle.normal {
                if dot(normal, world.vector(stored)) < 0.0 {
                    normal = scale(normal, -1.0);
                }
            }
            let centre = scale(add3(add3(corners[0], corners[1]), corners[2]), 1.0 / 3.0);
            let to_eye = normalize(sub(camera.eye, centre));
            // Every face is drawn from both sides, lit on the side seen: the normals Robert's
            // file stores do not say reliably which side is the front.
            if dot(normal, to_eye) < 0.0 {
                normal = scale(normal, -1.0);
            }
            let light = 0.36
                + 0.5
                    * LIGHTS
                        .iter()
                        .map(|l| dot(normal, normalize(*l)).max(0.0))
                        .sum::<f32>()
                + 0.22 * dot(normal, to_eye).max(0.0);
            // A little darker near the floor, as the light it gets is partly blocked there.
            let light = light * (0.8 + 0.2 * centre[1] / GROUND_SHADOW).clamp(0.8, 1.0);
            let base = std::array::from_fn::<f32, 4, _>(|k| look.color[k] * triangle.tint[k]);
            let glow = camera.tv_light(centre, normal);
            let mut color = [
                (base[0] * (light * AMBIENT * camera.room_light + glow[0])).min(1.0),
                (base[1] * (light * AMBIENT * camera.room_light + glow[1])).min(1.0),
                (base[2] * (light * AMBIENT * camera.room_light + glow[2])).min(1.0),
                1.0,
            ];
            let light = light * AMBIENT * camera.room_light + (glow[0] + glow[1] + glow[2]) / 3.0;
            if let (true, Some(emission)) = (lit, look.emission) {
                color = [
                    emission[0],
                    emission[1].max(0.25),
                    emission[2].max(0.2),
                    1.0,
                ];
            }
            items.push(Triangle {
                corners: corners.map(|corner| camera.view(corner)),
                uvs: triangle.uvs,
                paint: Paint {
                    color,
                    texture: look.texture,
                    overlay: look.overlay.map(|texture| (texture, light.min(1.0))),
                },
            });
        }
    }
}

/// The room's half width (the robot stands in its middle), its walls' height, in metres.
const ROOM_HALF: f32 = 1.7;
const WALL_HEIGHT: f32 = 2.4;
/// The parquet's boards: width, length, the dark gap between them.
const BOARD_WIDTH: f32 = 0.09;
const BOARD_LENGTH: f32 = 0.72;
const BOARD_GAP: f32 = 0.0012;
const BASEBOARD: (f32, f32) = (0.08, 0.012); // height, depth

/// How bright the room's own light leaves its walls, floor and furniture (before the
/// television's).
const ROOM_LIGHT: f32 = 0.40;

/// One flat quad of `color`, its corners in the world (going round), lit by the room and the
/// television: cut in cells a quarter metre at most, so that the television's light fades
/// across it.
#[allow(clippy::many_single_char_names)] // Corners and cells of a quad.
fn add_quad(items: &mut Vec<Triangle>, camera: &Camera, corners: [[f32; 3]; 4], color: [f32; 4]) {
    let [a, b, c, d] = corners;
    let length = |p: [f32; 3], q: [f32; 3]| {
        let e = sub(q, p);
        dot(e, e).sqrt()
    };
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // 1 to 12.
    let cells = |metres: f32| ((metres / 0.25).ceil() as usize).clamp(1, 12);
    let (along, across) = (cells(length(a, b).max(length(d, c))), cells(length(a, d).max(length(b, c))));
    let mut normal = normalize(cross(sub(b, a), sub(d, a)));
    let middle = scale(add3(add3(a, b), add3(c, d)), 0.25);
    if dot(normal, sub(camera.eye, middle)) < 0.0 {
        normal = scale(normal, -1.0);
    }
    #[allow(clippy::cast_precision_loss)] // Up to 12 cells.
    let at = |i: usize, j: usize| {
        let (u, v) = (i as f32 / along as f32, j as f32 / across as f32);
        let top = add3(a, scale(sub(b, a), u));
        let bottom = add3(d, scale(sub(c, d), u));
        add3(top, scale(sub(bottom, top), v))
    };
    for i in 0..along {
        for j in 0..across {
            let cell = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
            let centre = scale(add3(add3(cell[0], cell[1]), add3(cell[2], cell[3])), 0.25);
            let glow = camera.tv_light(centre, normal);
            let paint = Paint {
                color: [
                    (color[0] * (ROOM_LIGHT * camera.room_light + glow[0])).min(1.0),
                    (color[1] * (ROOM_LIGHT * camera.room_light + glow[1])).min(1.0),
                    (color[2] * (ROOM_LIGHT * camera.room_light + glow[2])).min(1.0),
                    1.0,
                ],
                texture: Texture::White,
                overlay: None,
            };
            let [p, q, r, t] = cell.map(|corner| camera.view(corner));
            for corners in [[p, q, r], [p, r, t]] {
                items.push(Triangle {
                    corners,
                    uvs: [[0.0; 2]; 3],
                    paint,
                });
            }
        }
    }
}

/// A number from 0 to 1 that looks random, the same for the same `seed`.
fn shade_of(seed: u32) -> f32 {
    let mut x = seed.wrapping_mul(0x9E37_79B9) ^ 0x85EB_CA6B;
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    #[allow(clippy::cast_precision_loss)] // 16 bits.
    let value = (x & 0xFFFF) as f32 / 65535.0;
    value
}

/// A box from `lo` to `hi` (world), its faces shaded as lit from above and from the room.
fn add_box(items: &mut Vec<Triangle>, camera: &Camera, lo: [f32; 3], hi: [f32; 3], color: [f32; 4]) {
    let tone = |factor: f32| [color[0] * factor, color[1] * factor, color[2] * factor, 1.0];
    let [x0, y0, z0] = lo;
    let [x1, y1, z1] = hi;
    let faces = [
        ([[x0, y1, z0], [x1, y1, z0], [x1, y1, z1], [x0, y1, z1]], 1.0),  // top
        ([[x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0]], 0.86), // toward -x
        ([[x1, y0, z0], [x1, y1, z0], [x1, y1, z1], [x1, y0, z1]], 0.62), // toward +x
        ([[x0, y0, z0], [x0, y1, z0], [x1, y1, z0], [x1, y0, z0]], 0.74), // toward -z
        ([[x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]], 0.70), // toward +z
    ];
    for (corners, factor) in faces {
        add_quad(items, camera, corners, tone(factor));
    }
}

/// Where the television's screen is: its middle, half width and half height; it faces -x,
/// toward the robot, which looks along +x at rest.
const SCREEN_CENTRE: [f32; 3] = [ROOM_HALF - 0.41, 0.46, 0.0];
const SCREEN_HALF: (f32, f32) = (0.19, 0.1425);

/// The low television cabinet against the wall the robot faces, and a cathode-ray television on
/// it, its screen toward the robot.
fn add_television(items: &mut Vec<Triangle>, camera: &Camera) {
    const WOOD: [f32; 4] = [0.36, 0.23, 0.13, 1.0];
    const WOOD_DARK: [f32; 4] = [0.22, 0.14, 0.08, 1.0];
    const PLASTIC: [f32; 4] = [0.22, 0.22, 0.23, 1.0];
    const BEZEL: [f32; 4] = [0.13, 0.13, 0.14, 1.0];
    const TOP: f32 = 0.20;
    let back = ROOM_HALF - 0.02;
    let front = back - 0.42;
    // The cabinet, low: a top, two sides, a plinth, two doors with their knobs.
    add_box(items, camera, [front, TOP - 0.025, -0.45], [back, TOP, 0.45], WOOD);
    for z in [-0.45, 0.43] {
        add_box(items, camera, [front, 0.02, z], [back, TOP - 0.025, z + 0.02], WOOD);
    }
    add_box(items, camera, [front + 0.02, 0.0, -0.43], [back, 0.025, 0.43], WOOD_DARK);
    add_box(items, camera, [front + 0.02, 0.025, -0.43], [back, TOP - 0.025, 0.43], WOOD_DARK);
    for (z0, z1) in [(-0.428, -0.004), (0.004, 0.428)] {
        add_box(items, camera, [front - 0.006, 0.03, z0], [front + 0.02, TOP - 0.03, z1], WOOD);
        let knob = if z0 < 0.0 { z1 - 0.03 } else { z0 + 0.03 };
        add_box(
            items,
            camera,
            [front - 0.018, 0.10, knob - 0.008],
            [front - 0.006, 0.115, knob + 0.008],
            WOOD_DARK,
        );
    }
    // The television on it: the front with its bezel, the tube's housing tapering to the back,
    // the control strip under the screen (the screen itself is `add_screen`'s).
    let [sx, sy, _] = SCREEN_CENTRE;
    let (half_w, half_h) = SCREEN_HALF;
    let face = sx - 0.012;
    let (bottom, top) = (TOP, sy + half_h + 0.05);
    add_box(items, camera, [face, bottom, -0.25], [face + 0.012, top, 0.25], BEZEL);
    add_box(items, camera, [face + 0.012, bottom, -0.25], [face + 0.26, top, 0.25], PLASTIC);
    add_box(items, camera, [face + 0.26, bottom + 0.05, -0.17], [back - 0.02, top - 0.06, 0.17], PLASTIC);
    let strip = sy - half_h - 0.02;
    add_box(items, camera, [face - 0.004, bottom + 0.012, -half_w], [face, strip, half_w], PLASTIC);
    for k in 0..4_u8 {
        let z = -0.16 + f32::from(k) * 0.025;
        add_box(
            items,
            camera,
            [face - 0.010, bottom + 0.02, z],
            [face - 0.004, bottom + 0.035, z + 0.015],
            BEZEL,
        );
    }
}

/// Without the room: a plain dark disc of floor under the robot and its kit.
fn add_plain_floor(items: &mut Vec<Triangle>, camera: &Camera) {
    const SEGMENTS: usize = 48;
    const RADIUS: f32 = 0.37;
    #[allow(clippy::cast_precision_loss)] // 48 segments.
    let edge = |k: usize| {
        let angle = k as f32 / SEGMENTS as f32 * 2.0 * PI;
        camera.view([RADIUS * angle.cos(), 0.0, RADIUS * angle.sin()])
    };
    let centre = camera.view([0.0, 0.0, 0.0]);
    for k in 0..SEGMENTS {
        items.push(Triangle {
            corners: [centre, edge(k), edge(k + 1)],
            uvs: [[0.0; 2]; 3],
            paint: Paint {
                color: [0.27, 0.24, 0.22, 1.0],
                texture: Texture::White,
                overlay: None,
            },
        });
    }
}

/// The room the robot stands in, on the floor in front of the television (where the player is):
/// a parquet of staggered oak boards, light walls with a white baseboard.
fn add_floor(items: &mut Vec<Triangle>, camera: &Camera) {
    // The gaps: one dark plane just under the boards.
    add_quad(
        items,
        camera,
        [
            [-ROOM_HALF, -0.001, -ROOM_HALF],
            [ROOM_HALF, -0.001, -ROOM_HALF],
            [ROOM_HALF, -0.001, ROOM_HALF],
            [-ROOM_HALF, -0.001, ROOM_HALF],
        ],
        [0.16, 0.10, 0.06, 1.0],
    );
    let mut row = 0_u32;
    let mut z = -ROOM_HALF;
    while z < ROOM_HALF {
        let z1 = (z + BOARD_WIDTH).min(ROOM_HALF);
        // Each row starts its boards a different way along, as boards are laid.
        let mut x = -ROOM_HALF - BOARD_LENGTH * shade_of(row * 7 + 3);
        let mut board = 0_u32;
        while x < ROOM_HALF {
            let x0 = x.max(-ROOM_HALF);
            let x1 = (x + BOARD_LENGTH).min(ROOM_HALF);
            let tone = shade_of(row * 131 + board);
            let color = [
                0.50 + 0.10 * tone,
                0.33 + 0.07 * tone,
                0.19 + 0.04 * tone,
                1.0,
            ];
            add_quad(
                items,
                camera,
                [
                    [x0 + BOARD_GAP, 0.0, z + BOARD_GAP],
                    [x0 + BOARD_GAP, 0.0, z1 - BOARD_GAP],
                    [x1 - BOARD_GAP, 0.0, z1 - BOARD_GAP],
                    [x1 - BOARD_GAP, 0.0, z + BOARD_GAP],
                ],
                color,
            );
            x += BOARD_LENGTH;
            board += 1;
        }
        z = z1;
        row += 1;
    }
    // The four walls, each a little differently lit, and their baseboards.
    let (base_high, base_deep) = BASEBOARD;
    let h = ROOM_HALF;
    for (side, light) in [(0, 0.92), (1, 0.80), (2, 0.70), (3, 0.84)] {
        // The wall's corners along it, its inward direction.
        let (start, end, inward): ([f32; 2], [f32; 2], [f32; 2]) = match side {
            0 => ([-h, -h], [h, -h], [0.0, 1.0]),
            1 => ([h, -h], [h, h], [-1.0, 0.0]),
            2 => ([h, h], [-h, h], [0.0, -1.0]),
            _ => ([-h, h], [-h, -h], [1.0, 0.0]),
        };
        let wall = [0.78 * light, 0.72 * light, 0.62 * light, 1.0];
        add_quad(
            items,
            camera,
            [
                [start[0], 0.0, start[1]],
                [end[0], 0.0, end[1]],
                [end[0], WALL_HEIGHT, end[1]],
                [start[0], WALL_HEIGHT, start[1]],
            ],
            wall,
        );
        let at = |point: [f32; 2], y: f32| {
            [
                point[0] + inward[0] * base_deep,
                y,
                point[1] + inward[1] * base_deep,
            ]
        };
        let white = 0.93 * light;
        add_quad(
            items,
            camera,
            [at(start, 0.0), at(end, 0.0), at(end, base_high), at(start, base_high)],
            [white, white, white * 0.97, 1.0],
        );
        add_quad(
            items,
            camera,
            [
                at(start, base_high),
                at(end, base_high),
                [end[0], base_high, end[1]],
                [start[0], base_high, start[1]],
            ],
            [white * 1.05, white * 1.05, white, 1.0],
        );
    }
}

/// The white dot on the table under a held gyro's stem.
fn add_marker(items: &mut Vec<Triangle>, camera: &Camera, point: [f32; 3]) {
    const SEGMENTS: usize = 16;
    #[allow(clippy::cast_precision_loss)] // 16 segments.
    let edge = |k: usize| {
        let angle = k as f32 / SEGMENTS as f32 * 2.0 * PI;
        camera.view([
            point[0] + MARKER_RADIUS * angle.cos(),
            point[1],
            point[2] + MARKER_RADIUS * angle.sin(),
        ])
    };
    let centre = camera.view(point);
    for k in 0..SEGMENTS {
        items.push(Triangle {
            corners: [centre, edge(k), edge(k + 1)],
            uvs: [[0.0; 2]; 3],
            paint: Paint {
                color: [1.0, 1.0, 1.0, 1.0],
                texture: Texture::White,
                overlay: None,
            },
        });
    }
}

/// The scene drawn for `panel`, whose interface points are `scale` pixels, at most
/// [`MOST_PIXELS`].
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss
)] // Pixel counts of a screen.
fn picture(
    triangles: &[Triangle],
    camera: &Camera,
    panel: Panel,
    scale: f32,
    screen: Option<&raster::Image>,
) -> zax_platform::ui_image::UiPicture {
    let points = [
        (panel.max[0] - panel.min[0]).max(1.0),
        (panel.max[1] - panel.min[1]).max(1.0),
    ];
    let scale = scale.min((MOST_PIXELS / (points[0] * points[1])).sqrt());
    let width = (points[0] * scale).round().max(1.0) as usize;
    let height = (points[1] * scale).round().max(1.0) as usize;
    let lens = Lens {
        focal: camera.focal * width as f32 / points[0],
        centre: [
            (camera.centre[0] - panel.min[0]) * width as f32 / points[0],
            (camera.centre[1] - panel.min[1]) * height as f32 / points[1],
        ],
    };
    raster::render(triangles, lens, width, height, screen)
}

/// The last frame the console showed, for the television in the robot's room.
#[derive(Clone, Copy)]
pub struct Screen<'a> {
    pub records: &'a [zax_core_api::TileRecord],
    pub palette: &'a [u8; 32],
}

/// The RGB of NES colour `index`, as the 3D scene shows it, 0 to 1.
fn nes_rgb(index: u8) -> [f32; 3] {
    let color = zax_engine3d::palette::scene_color(usize::from(index));
    [color.r, color.g, color.b].map(|value| f32::from(value) / 255.0)
}

/// The mean colour of the picture on the screen, from 8 x 8 points spread over it: the light
/// the television gives the room.
fn mean_color(screen: Screen<'_>) -> [f32; 3] {
    let mut sum = [0.0_f32; 3];
    for row in 0..8 {
        for column in 0..8 {
            let index = zax_nes::rob::color_at(
                screen.records,
                screen.palette,
                16 + column * 32,
                15 + row * 30,
            );
            for (total, value) in sum.iter_mut().zip(nes_rgb(index)) {
                *total += value;
            }
        }
    }
    sum.map(|value| value / 64.0)
}

/// Whether the television's screen shows on the panel: its front seen, part of it inside.
fn screen_in_view(camera: &Camera, panel: Panel) -> bool {
    let [sx, sy, _] = SCREEN_CENTRE;
    let (half_w, half_h) = SCREEN_HALF;
    if camera.eye[0] >= sx {
        return false;
    }
    let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
        .map(|(z, y)| camera.project([sx, sy + y * half_h, z * half_w]));
    if corners.iter().any(Option::is_none) {
        // A corner behind the eye: the screen is right in front of it.
        return corners.iter().any(Option::is_some);
    }
    let points: Vec<[f32; 2]> = corners.iter().flatten().map(|(point, _)| *point).collect();
    let low = |axis: usize| points.iter().map(|p| p[axis]).fold(f32::INFINITY, f32::min);
    let high = |axis: usize| points.iter().map(|p| p[axis]).fold(f32::NEG_INFINITY, f32::max);
    low(0) < panel.max[0] && high(0) > panel.min[0] && low(1) < panel.max[1] && high(1) > panel.min[1]
}

/// The console's picture as the television shows it: every other line a little darker.
fn screen_image(screen: Screen<'_>) -> raster::Image {
    let (width, height) = zax_nes::rob::PICTURE_SIZE;
    let mut indices = Vec::with_capacity(width * height);
    zax_nes::rob::picture(screen.records, screen.palette, &mut indices);
    let table: [[u8; 3]; 64] = std::array::from_fn(|index| {
        let color = zax_engine3d::palette::scene_color(index);
        [color.r, color.g, color.b]
    });
    let mut rgba = Vec::with_capacity(width * height * 4);
    for (at, &index) in indices.iter().enumerate() {
        let [r, g, b] = table[usize::from(index & 0x3F)];
        let dim = |value: u8| if (at / width) % 2 == 1 { value - value / 5 } else { value };
        rgba.extend_from_slice(&[dim(r), dim(g), dim(b), 255]);
    }
    raster::Image::new(width, height, rgba)
}

/// The television's screen: the console's picture when it is in view, else the glass lit by
/// the picture's mean colour.
fn add_screen(items: &mut Vec<Triangle>, camera: &Camera, shown: bool) {
    let [sx, sy, _] = SCREEN_CENTRE;
    let (half_w, half_h) = SCREEN_HALF;
    let x = sx - 0.013;
    // Seen from the front (from -x, looking along +x), +z is on the right: the picture's left
    // is at -z.
    let corners = [
        [x, sy + half_h, -half_w],
        [x, sy + half_h, half_w],
        [x, sy - half_h, half_w],
        [x, sy - half_h, -half_w],
    ]
    .map(|corner| camera.view(corner));
    let uvs = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
    let paint = if shown {
        Paint {
            color: [1.0; 4],
            texture: Texture::Screen,
            overlay: None,
        }
    } else {
        let [r, g, b] = camera.tv;
        Paint {
            color: [0.06 + r * 0.8, 0.07 + g * 0.8, 0.07 + b * 0.8, 1.0],
            texture: Texture::White,
            overlay: None,
        }
    };
    for (a, b, c) in [(0, 1, 2), (0, 2, 3)] {
        items.push(Triangle {
            corners: [corners[a], corners[b], corners[c]],
            uvs: [uvs[a], uvs[b], uvs[c]],
            paint,
        });
    }
}

/// A pointing white glove, its fingertip at `at`.
fn draw_hand(list: &DrawListMut<'_>, at: [f32; 2]) {
    let white = [0.98, 0.98, 0.96, 1.0];
    let ink = [0.05, 0.05, 0.05, 1.0];
    let p = |x: f32, y: f32| [at[0] + x, at[1] + y];
    for (fill, grow) in [(ink, 1.6), (white, 0.0)] {
        // The index finger, then the palm with the folded fingers, then the thumb and the cuff.
        list.add_rect(p(-3.0 - grow, -grow), p(4.0 + grow, 14.0), fill)
            .filled(true)
            .rounding(3.5 + grow)
            .build();
        list.add_rect(
            p(-4.0 - grow, 9.0 - grow),
            p(15.0 + grow, 25.0 + grow),
            fill,
        )
        .filled(true)
        .rounding(5.0 + grow)
        .build();
        list.add_circle(p(-5.0, 16.0), 4.0 + grow, fill)
            .filled(true)
            .build();
        list.add_rect(
            p(-3.0 - grow, 24.0 - grow),
            p(14.0 + grow, 30.0 + grow),
            fill,
        )
        .filled(true)
        .rounding(2.0)
        .build();
    }
    for x in [4.5, 9.5] {
        list.add_line(p(x, 11.0), p(x, 17.0), ink)
            .thickness(1.2)
            .build();
    }
    list.add_line(p(-3.0, 24.5), p(14.0, 24.5), ink)
        .thickness(1.2)
        .build();
}

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn add3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn scale(a: [f32; 3], s: f32) -> [f32; 3] {
    [a[0] * s, a[1] * s, a[2] * s]
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn normalize(a: [f32; 3]) -> [f32; 3] {
    let length = dot(a, a).sqrt();
    if length > 0.0 {
        scale(a, 1.0 / length)
    } else {
        a
    }
}

fn distance(a: [f32; 2], b: [f32; 2]) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;
    use zax_nes::rob::Accessory;

    /// The robot's frame at the size of a 1280x720 window (the panel right of the game): the
    /// whole of its drawing, the scene and the rasterising. Run in release:
    /// `cargo test --release -p zax-app --features bundled --lib rob::view -- --ignored --nocapture`.
    #[test]
    #[ignore = "a timing, meaningful in release only"]
    fn a_frame_is_drawn_quickly() {
        let rob = Rob::new(Accessory::gyromite());
        let view = RobotView::default();
        let width = 1280.0 - f32::from(u16::try_from(crate::rob::game_width(1280, 700)).unwrap());
        let panel = Panel {
            min: [0.0, 0.0],
            max: [width, 700.0],
        };
        for model in [Model::get(), Model::get()] {
            let start = std::time::Instant::now();
            let frames = 60;
            let mut building = std::time::Duration::ZERO;
            let mut count = 0;
            for _ in 0..frames {
                let begun = std::time::Instant::now();
                let camera = view.camera(panel);
                let (triangles, _) = view.scene(&rob, model, &camera);
                building += begun.elapsed();
                count = triangles.len();
                let picture = picture(&triangles, &camera, panel, 1.0, None);
                assert!(picture.is_whole());
            }
            let ms = start.elapsed().as_secs_f64() * 1000.0 / f64::from(frames);
            let scene = building.as_secs_f64() * 1000.0 / f64::from(frames);
            eprintln!(
                "panel {width}x700, {count} triangles: {ms:.2} ms a frame ({scene:.2} ms the scene)"
            );
        }
    }

    /// Owner request: with left and right of the arm inverted, the robot and its table are
    /// reflected along z (the spinner goes to the other side, and so do the pickable gyros),
    /// while the view's own rotation keeps its direction.
    #[test]
    fn the_inverted_arm_reflects_the_robot_and_its_table_not_the_view() {
        let rob = Rob::new(Accessory::gyromite());
        let mut view = RobotView::default();
        let panel = Panel {
            min: [0.0, 0.0],
            max: [640.0, 480.0],
        };
        let spinner = stand_point(&rob, 0);
        assert!(spinner[2].abs() > 0.05, "the spinner stands off the robot's axis");
        assert_eq!(spinner, view.mirror().point(spinner));
        let (plain, _) = view.scene(&rob, Model::get(), &view.camera(panel));
        view.set_options(RoomOptions {
            invert_turn: true,
            ..RoomOptions::default()
        });
        let mirrored = view.mirror().point(spinner);
        assert_eq!([spinner[0], spinner[1], -spinner[2]], mirrored);
        let (reflected, _) = view.scene(&rob, Model::get(), &view.camera(panel));
        assert_eq!(plain.len(), reflected.len());
        let yaw = view.yaw;
        view.orbit(10.0, 0.0);
        assert!(view.yaw < yaw, "a drag to the right turns the view as without the option");
    }

    /// A held gyro lowered over a column lands dead centre on that column's stand (spinner cup,
    /// B cap, A cap, the two holders), its stem's tip on the stand's top.
    #[test]
    fn every_gyro_stand_is_under_the_held_gyro() {
        let model = Model::get();
        let stands = [
            "Robot/GyroHolders/Spinner/Top",
            "Robot/GyroHolders/BButton",
            "Robot/GyroHolders/AButton",
            "Robot/GyroHolders/Right1",
            "Robot/GyroHolders/Right2",
        ];
        let gyro_bottom = model
            .surfaces("Robot/Gyros/Gyro1")
            .unwrap()
            .iter()
            .flat_map(|s| s.triangles.iter().flat_map(|t| t.corners))
            .map(|c| c[1])
            .fold(f32::INFINITY, f32::min);
        for (column, path) in stands.iter().enumerate() {
            #[allow(clippy::cast_precision_loss)] // 0 to 4.
            let rotation = column as f64 - 2.0;
            let stem = held_at(model, rotation, 3.0)
                .then(&Affine::translation(0.0, HELD_GYRO_DROP, 0.0))
                .origin();
            let world = chain(model, path);
            let corners: Vec<[f32; 3]> = model
                .surfaces(path)
                .unwrap()
                .iter()
                .flat_map(|s| s.triangles.iter().flat_map(|t| t.corners))
                .map(|c| world.point(c))
                .collect();
            let (mut low, mut high) = ([f32::INFINITY; 2], [f32::NEG_INFINITY; 2]);
            for c in &corners {
                for (k, v) in [c[0], c[2]].into_iter().enumerate() {
                    low[k] = low[k].min(v);
                    high[k] = high[k].max(v);
                }
            }
            let centre = [f32::midpoint(low[0], high[0]), f32::midpoint(low[1], high[1])];
            let off = (centre[0] - stem[0]).hypot(centre[1] - stem[2]);
            assert!(off < 0.0005, "column {column}: stand {off} m off the held stem");
            // The stand's top on its axis is where a resting gyro's stem tip is.
            let top = corners
                .iter()
                .filter(|c| (c[0] - centre[0]).hypot(c[2] - centre[1]) < 0.0005)
                .map(|c| c[1])
                .fold(f32::NEG_INFINITY, f32::max);
            let rest = stand_of_gyro(column)[1] + gyro_bottom;
            assert!((top - rest).abs() < 0.0005, "column {column}: top {top}, gyro tip {rest}");
            let resting = stand_of_gyro(column);
            let flat = (resting[0] - stem[0]).hypot(resting[2] - stem[2]);
            assert!(flat < 0.0005, "column {column}: resting gyro {flat} m off");
        }
    }

    #[test]
    fn the_robot_is_drawn_in_the_middle_of_the_panel() {
        let rob = Rob::new(Accessory::gyromite());
        let view = RobotView::default();
        let panel = Panel {
            min: [100.0, 50.0],
            max: [300.0, 250.0],
        };
        let camera = view.camera(panel);
        let (triangles, _) = view.scene(&rob, Model::get(), &camera);
        let picture = picture(&triangles, &camera, panel, 1.0, None);
        assert_eq!((200, 200), (picture.width, picture.height));
        let middle = (100 * 200 + 100) * 4;
        assert_eq!(255, picture.rgba[middle + 3]);
        // The room fills the rest: the floor, the walls.
        assert_eq!(255, picture.rgba[3]);
    }
}
