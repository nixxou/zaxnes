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

/// The interface texture id of the robot's picture, and of the model compared with it.
const SCENE_ID: usize = FIRST_PICTURE_ID + 8;
const COMPARED_ID: usize = FIRST_PICTURE_ID + 9;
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
    /// Real time, in seconds, that makes the dot blink.
    clock: f32,
}

impl Default for RobotView {
    fn default() -> Self {
        Self {
            // Robert's camera: from the front right of the robot, a third of the way up.
            yaw: 2.356,
            pitch: 0.5,
            distance: 0.92,
            gyro_angles: [0.0; 2],
            hand: None,
            pressed_at: None,
            show_stem_marker: true,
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
}

impl Camera {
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
}

impl Scene<'_> {
    fn add(&mut self, world: &Affine, path: &str, lit: bool) {
        if let Some(surfaces) = self.model.surfaces(path) {
            add_surfaces(&mut self.items, self.camera, world, surfaces, lit);
        }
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
                if view.show_stem_marker && (view.clock * MARKER_BLINKS * 2.0).floor() % 2.0 < 1.0 {
                    let stem = hanging.origin();
                    self.marker = Some([stem[0], 0.0005, stem[2]]);
                }
                hanging.then(&spin)
            } else if gyro.toppled {
                if view.hand == Some(Held::Gyro(index)) {
                    continue;
                }
                let place = fallen_gyro(gyro.column, index);
                self.targets.push((Held::Gyro(index), place.origin()));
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
            self.targets.push((Held::Block(*block), place.origin()));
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
        panel: Panel,
        seconds: f32,
    ) -> Vec<PictureUpdate> {
        self.turn_gyros(rob, seconds);
        self.clock = (self.clock + seconds) % 3600.0;
        let mut updates = Vec::with_capacity(2);
        // A model to compare with (`ZAXNES_ROB_COMPARE`) takes the left half, posed alike.
        let panel = if let Some(other) = Model::compared() {
            let middle = f32::midpoint(panel.min[0], panel.max[0]);
            let left = Panel {
                min: panel.min,
                max: [middle, panel.max[1]],
            };
            updates.push(self.draw_model(ui, rob, other, left, COMPARED_ID).2);
            Panel {
                min: [middle, panel.min[1]],
                max: panel.max,
            }
        } else {
            panel
        };
        let (camera, targets, update) = self.draw_model(ui, rob, Model::get(), panel, SCENE_ID);
        updates.push(update);
        self.use_hand(ui, rob, panel, &camera, &targets);
        updates
    }

    /// Draws `model` posed as `rob` stands, in `panel`, as the picture `id`; returns the camera,
    /// what the hand can pick up and the picture.
    fn draw_model(
        &self,
        ui: &Ui,
        rob: &Rob,
        model: &'static Model,
        panel: Panel,
        id: usize,
    ) -> (Camera, Vec<(Held, [f32; 3])>, PictureUpdate) {
        let camera = self.camera(panel);
        let (triangles, targets) = self.scene(rob, model, &camera);
        let scale = ui.io().display_framebuffer_scale[0].max(1.0);
        let picture = picture(&triangles, &camera, panel, scale);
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
        add_floor(&mut items, camera);
        if let Some(point) = marker {
            add_marker(&mut items, camera, point);
        }
        (items, targets)
    }

    /// Right drag turns around the robot, the wheel comes closer.
    /// Turns the view around the robot as the game's camera turns for a drag: `right` and `up`
    /// pixels, 0.1 degree each (REQ-INP-091's rate).
    pub fn orbit(&mut self, right: f32, up: f32) {
        let step = 0.1_f32.to_radians();
        self.yaw -= right * step;
        self.pitch = (self.pitch - up * step).clamp(0.05, 1.45);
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
                    let column = (0..5).find(|&column| near(stand_point(rob, column)));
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
            // A little darker near the table, as the light it gets is partly blocked there.
            let light = light * (0.8 + 0.2 * centre[1] / GROUND_SHADOW).clamp(0.8, 1.0);
            let base = std::array::from_fn::<f32, 4, _>(|k| look.color[k] * triangle.tint[k]);
            let mut color = [
                (base[0] * light).min(1.0),
                (base[1] * light).min(1.0),
                (base[2] * light).min(1.0),
                1.0,
            ];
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

/// The table the robot stands on.
fn add_floor(items: &mut Vec<Triangle>, camera: &Camera) {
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
    raster::render(triangles, lens, width, height)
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
                let picture = picture(&triangles, &camera, panel, 1.0);
                assert!(picture.is_whole());
            }
            let ms = start.elapsed().as_secs_f64() * 1000.0 / f64::from(frames);
            let scene = building.as_secs_f64() * 1000.0 / f64::from(frames);
            eprintln!(
                "panel {width}x700, {count} triangles: {ms:.2} ms a frame ({scene:.2} ms the scene)"
            );
        }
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
        let picture = picture(&triangles, &camera, panel, 1.0);
        assert_eq!((200, 200), (picture.width, picture.height));
        let middle = (100 * 200 + 100) * 4;
        assert_eq!(255, picture.rgba[middle + 3]);
        assert_eq!(0, picture.rgba[3]);
    }
}
