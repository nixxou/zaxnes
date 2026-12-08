//! Aiming with the Wii Remote's IR camera (lot WIIMOTE, W3): which camera spot is which emitter,
//! a hidden emitter rebuilt, the perspective between the emitters and the camera (a 4-point
//! homography, as `OpenFIRE`'s `OpenFIRE_Perspective` after Johnny Lee's `WiiWhiteboard`), and the
//! calibration that turns the result into a place on the screen.
//!
//! Three emitter layouts: the **square** (two bars, one above and one below the screen, or four
//! emitters at the corners: `OpenFIRE`'s preferred layout), the **diamond** (four emitters at the
//! middle of the screen's edges) and the **bar** (one Wii sensor bar: two spots, relative aim).
//!
//! The aim goes through two frames. The **emitter frame**: the emitters at fixed coordinates
//! (the square's corners at 0 and 1, the diamond's points at the middle of that square's edges),
//! where the homography puts the camera's centre. The **screen**: 0 to 1 across and down the
//! picture, given by the calibration shots (centre, then the middle of each edge). The camera's
//! own orientation (mirrored or not) is absorbed by the calibration.

use super::ir::{Point, CAMERA_HEIGHT, CAMERA_WIDTH};

/// A point in floating coordinates.
pub type Vec2 = [f32; 2];

/// How the emitters sit around the screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Layout {
    /// Four emitters at the corners of a rectangle (two bars above and below the screen).
    #[default]
    Square,
    /// Four emitters at the middle of the screen's edges.
    Diamond,
    /// One sensor bar: two spots.
    Bar,
}

/// The emitters' places in the emitter frame, in the order [`Tracker`] gives them: the square's
/// top left, top right, bottom left, bottom right; the diamond's top, right, bottom, left.
#[must_use]
pub const fn emitter_frame(layout: Layout) -> [Vec2; 4] {
    match layout {
        Layout::Square | Layout::Bar => [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]],
        Layout::Diamond => [[0.5, 0.0], [1.0, 0.5], [0.5, 1.0], [0.0, 0.5]],
    }
}

/// The camera's centre, where the remote points.
#[must_use]
pub fn camera_centre() -> Vec2 {
    [
        f32::from(CAMERA_WIDTH) / 2.0,
        f32::from(CAMERA_HEIGHT) / 2.0,
    ]
}

/// A plane-to-plane perspective: `[x y 1]` times the 3x3 matrix, divided by its third term.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Homography {
    m: [[f32; 3]; 3],
}

impl Homography {
    /// The perspective that takes each of `from` to the same place of `to`; none when three of
    /// the points are in line.
    #[must_use]
    #[allow(clippy::many_single_char_names)] // the usual names of the equations
    pub fn between(from: [Vec2; 4], to: [Vec2; 4]) -> Option<Self> {
        // Eight equations, eight unknowns (the ninth term is 1).
        let mut a = [[0.0f64; 9]; 8];
        for (index, (source, target)) in from.iter().zip(to.iter()).enumerate() {
            let (x, y) = (f64::from(source[0]), f64::from(source[1]));
            let (u, v) = (f64::from(target[0]), f64::from(target[1]));
            a[index * 2] = [x, y, 1.0, 0.0, 0.0, 0.0, -u * x, -u * y, u];
            a[index * 2 + 1] = [0.0, 0.0, 0.0, x, y, 1.0, -v * x, -v * y, v];
        }
        let h = solve(&mut a)?;
        // The terms are bounded by the camera's and the frame's sizes.
        #[allow(clippy::cast_possible_truncation)]
        let term = |index: usize| h[index] as f32;
        Some(Self {
            m: [
                [term(0), term(1), term(2)],
                [term(3), term(4), term(5)],
                [term(6), term(7), 1.0],
            ],
        })
    }

    /// Where `point` goes; none at the horizon.
    #[must_use]
    pub fn map(&self, point: Vec2) -> Option<Vec2> {
        let [x, y] = point;
        let w = self.m[2][0] * x + self.m[2][1] * y + self.m[2][2];
        if w.abs() < f32::EPSILON {
            return None;
        }
        Some([
            (self.m[0][0] * x + self.m[0][1] * y + self.m[0][2]) / w,
            (self.m[1][0] * x + self.m[1][1] * y + self.m[1][2]) / w,
        ])
    }
}

/// Gauss-Jordan elimination with partial pivoting of the 8 x 9 augmented system.
fn solve(a: &mut [[f64; 9]; 8]) -> Option<[f64; 8]> {
    for column in 0..8 {
        let pivot = (column..8)
            .max_by(|left, right| a[*left][column].abs().total_cmp(&a[*right][column].abs()))?;
        if a[pivot][column].abs() < 1e-9 {
            return None;
        }
        a.swap(column, pivot);
        let head = a[column];
        for (row, line) in a.iter_mut().enumerate() {
            if row == column {
                continue;
            }
            let factor = line[column] / head[column];
            for (value, top) in line.iter_mut().zip(head.iter()) {
                *value -= factor * top;
            }
        }
    }
    Some(std::array::from_fn(|row| a[row][8] / a[row][row]))
}

/// The roll of the remote from its acceleration in g (X across, Z up out of its face): 0 held
/// flat, positive turned clockwise as the player sees it.
#[must_use]
pub fn roll(acceleration: [f32; 3]) -> f32 {
    acceleration[0].atan2(acceleration[2])
}

/// The accelerometer's roll made usable while the remote moves: a reading taken while the remote
/// is shaken (its acceleration far from 1 g) is not gravity and is left out, the others are
/// smoothed.
#[derive(Debug, Clone, Copy, Default)]
pub struct RollFilter {
    roll: Option<f32>,
}

impl RollFilter {
    /// How far from 1 g a reading may be and still count as gravity.
    const GRAVITY_MARGIN: f32 = 0.2;
    /// The share of a new reading taken at each frame.
    const BLEND: f32 = 0.3;

    /// The roll after this frame's `acceleration` (g); 0 until a steady reading came.
    pub fn update(&mut self, acceleration: [f32; 3]) -> f32 {
        let [x, y, z] = acceleration;
        let strength = (x * x + y * y + z * z).sqrt();
        if (strength - 1.0).abs() <= Self::GRAVITY_MARGIN {
            let reading = roll(acceleration);
            self.roll = Some(match self.roll {
                Some(held) => held + turn_between(held, reading) * Self::BLEND,
                None => reading,
            });
        }
        self.roll.unwrap_or(0.0)
    }
}

/// Steadies the aim without holding it back: a low-pass whose cut-off rises with the speed of the
/// aim (the "one euro" filter of Casiez, Roussel and Vogel). A still hand is smoothed, a flick
/// passes almost untouched.
#[derive(Debug, Clone, Copy, Default)]
pub struct AimFilter {
    /// The filtered aim and its filtered speed (units a second).
    state: Option<(Vec2, Vec2)>,
}

impl AimFilter {
    /// The cut-off of a still aim, hertz.
    const SLOW_CUTOFF: f32 = 2.0;
    /// How much the cut-off rises per unit a second of aim speed (the aim in screen widths).
    const SPEED_GAIN: f32 = 60.0;
    /// The cut-off of the speed's own smoothing, hertz.
    const SPEED_CUTOFF: f32 = 1.0;

    /// The aim to use for `aim`, `seconds` after the last one.
    pub fn update(&mut self, aim: Vec2, seconds: f32) -> Vec2 {
        let seconds = seconds.clamp(0.001, 0.1);
        let Some((held, speed)) = self.state else {
            self.state = Some((aim, [0.0, 0.0]));
            return aim;
        };
        let share = |cutoff: f32| {
            let time = 1.0 / (std::f32::consts::TAU * cutoff);
            seconds / (seconds + time)
        };
        let mut out = held;
        let mut pace = speed;
        for axis in 0..2 {
            let raw_speed = (aim[axis] - held[axis]) / seconds;
            pace[axis] += (raw_speed - speed[axis]) * share(Self::SPEED_CUTOFF);
            let cutoff = Self::SLOW_CUTOFF + Self::SPEED_GAIN * pace[axis].abs();
            out[axis] += (aim[axis] - held[axis]) * share(cutoff);
        }
        self.state = Some((out, pace));
        out
    }

    /// Forgets the aim: the next one is taken as it comes.
    pub fn reset(&mut self) {
        self.state = None;
    }
}

/// The shortest turn from `from` to `to`, radians, between minus and plus half a turn.
fn turn_between(from: f32, to: f32) -> f32 {
    let turn = (to - from).rem_euclid(std::f32::consts::TAU);
    if turn > std::f32::consts::PI {
        turn - std::f32::consts::TAU
    } else {
        turn
    }
}

/// The roll read from the four spots themselves: the direction of the shape's level lines (a
/// square's top and bottom edges, a diamond's left-to-right diagonal). The shape has two such
/// directions, a quarter turn apart, each known up to half a turn: the one nearest to `hint`
/// (the accelerometer's roll) is taken, so the hint may be wrong by up to an eighth of a turn.
/// None when the spots do not make a four-sided shape.
fn shape_roll(layout: Layout, visible: &[Vec2], hint: f32) -> Option<f32> {
    let [a, b, c, d] = around(visible)?;
    // A direction known up to half a turn, as the angle of the sum of two segments read twice.
    let level = |first: (Vec2, Vec2), second: (Vec2, Vec2)| -> f32 {
        let doubled = [first, second]
            .iter()
            .fold([0.0_f32, 0.0], |sum, (from, to)| {
                let angle = 2.0 * (to[1] - from[1]).atan2(to[0] - from[0]);
                let length = distance(*from, *to);
                [sum[0] + length * angle.cos(), sum[1] + length * angle.sin()]
            });
        doubled[1].atan2(doubled[0]) / 2.0
    };
    let candidates = match layout {
        // The two pairs of opposite sides.
        Layout::Square | Layout::Bar => [level((a, b), (d, c)), level((b, c), (a, d))],
        // The two diagonals.
        Layout::Diamond => [level((a, c), (a, c)), level((b, d), (b, d))],
    };
    candidates
        .iter()
        .flat_map(|angle| [*angle, *angle + std::f32::consts::PI])
        .map(|angle| hint + turn_between(hint, angle))
        .min_by(|left, right| (left - hint).abs().total_cmp(&(right - hint).abs()))
}

/// Four spots in the order they come around their centre; none when two of them are at the
/// same place.
fn around(visible: &[Vec2]) -> Option<[Vec2; 4]> {
    let mut spots: [Vec2; 4] = visible.try_into().ok()?;
    let centre = centroid(&spots);
    spots.sort_by(|left, right| {
        let angle = |point: &Vec2| (point[1] - centre[1]).atan2(point[0] - centre[0]);
        angle(left).total_cmp(&angle(right))
    });
    let apart = (0..4).all(|index| distance(spots[index], spots[(index + 1) % 4]) >= 1.0);
    apart.then_some(spots)
}

/// The two spots furthest apart; none when they are at the same place.
fn furthest_pair(spots: &[Vec2]) -> Option<(Vec2, Vec2)> {
    let mut best: Option<(f32, Vec2, Vec2)> = None;
    for (index, first) in spots.iter().enumerate() {
        for second in &spots[index + 1..] {
            let apart = distance(*first, *second);
            if best.is_none_or(|(most, _, _)| apart > most) {
                best = Some((apart, *first, *second));
            }
        }
    }
    best.filter(|(apart, _, _)| *apart >= 1.0)
        .map(|(_, first, second)| (first, second))
}

/// The roll of four named emitters: the direction from the left ones to the right ones.
fn named_roll(layout: Layout, named: [Vec2; 4]) -> f32 {
    let across = match layout {
        // Top left to top right, and bottom left to bottom right.
        Layout::Square | Layout::Bar => [
            named[1][0] - named[0][0] + named[3][0] - named[2][0],
            named[1][1] - named[0][1] + named[3][1] - named[2][1],
        ],
        // Left to right.
        Layout::Diamond => [named[1][0] - named[3][0], named[1][1] - named[3][1]],
    };
    across[1].atan2(across[0])
}

fn rotate(point: Vec2, centre: Vec2, angle: f32) -> Vec2 {
    let (sin, cos) = angle.sin_cos();
    let (dx, dy) = (point[0] - centre[0], point[1] - centre[1]);
    [
        centre[0] + dx * cos - dy * sin,
        centre[1] + dx * sin + dy * cos,
    ]
}

fn centroid(points: &[Vec2]) -> Vec2 {
    // At most four points.
    #[allow(clippy::cast_precision_loss)]
    let count = points.len().max(1) as f32;
    let sum = points.iter().fold([0.0, 0.0], |sum, point| {
        [sum[0] + point[0], sum[1] + point[1]]
    });
    [sum[0] / count, sum[1] / count]
}

fn distance(left: Vec2, right: Vec2) -> f32 {
    (left[0] - right[0]).hypot(left[1] - right[1])
}

/// Follows the four emitters from frame to frame: each camera spot named after the emitter it is,
/// a hidden one rebuilt from the others and from the last frame.
#[derive(Debug, Clone, Default)]
pub struct Tracker {
    layout: Layout,
    /// The four emitters of the last frame, in camera coordinates.
    last: Option<[Vec2; 4]>,
    /// How many of them the camera really saw in the last frame.
    seen: usize,
    /// The accelerometer's roll, steadied ([`Tracker::follow`]).
    roll: RollFilter,
    /// How many frames in a row the roll given was more than three eighths of a turn away from
    /// the roll of the shape followed.
    against: u32,
    /// The roll given with the last frame, to know how far the remote rolled since.
    last_roll: Option<f32>,
}

impl Tracker {
    /// A tracker for `layout`.
    #[must_use]
    pub const fn new(layout: Layout) -> Self {
        Self {
            layout,
            last: None,
            seen: 0,
            roll: RollFilter { roll: None },
            against: 0,
            last_roll: None,
        }
    }

    /// The four emitters of the last frame, in camera coordinates (rows counted from the
    /// top), the hidden ones where the tracker puts them (they may be outside the camera's
    /// frame); none while the emitters are not followed.
    #[must_use]
    pub const fn emitters(&self) -> Option<[Vec2; 4]> {
        self.last
    }

    /// The layout followed.
    #[must_use]
    pub const fn layout(&self) -> Layout {
        self.layout
    }

    /// How many emitters the camera really saw in the last frame.
    #[must_use]
    pub const fn seen(&self) -> usize {
        self.seen
    }

    /// [`Tracker::update`] with the roll taken from the remote's `acceleration` (g), steadied by
    /// a [`RollFilter`].
    pub fn follow(
        &mut self,
        spots: &[Option<Point>; 4],
        acceleration: [f32; 3],
    ) -> Option<[Vec2; 4]> {
        let roll = self.roll.update(acceleration);
        // The camera counts its rows from the bottom (seen on hardware, 2026-12-05: the aim came
        // out upside down): the spots are turned into a picture's rows, from the top.
        let spots = spots.map(|spot| {
            spot.map(|point| Point {
                x: point.x,
                // Around the camera's centre row (384).
                y: 768_u16.saturating_sub(point.y),
            })
        });
        self.update(&spots, roll)
    }

    /// The emitters of this frame, in camera coordinates, in the layout's order (see
    /// [`emitter_frame`]); none when too few are seen. `roll` straightens the spots before they
    /// are named; with four spots it only has to be right within an eighth of a turn, the shape
    /// of the spots gives the rest, and only when the emitters come into view: while they are
    /// followed, the roll of the last frame's shape is the reference ([`Self::reference_roll`]).
    /// A bar gives its two spots, left then right, twice.
    pub fn update(&mut self, spots: &[Option<Point>; 4], roll: f32) -> Option<[Vec2; 4]> {
        let visible: Vec<Vec2> = spots
            .iter()
            .flatten()
            .map(|point| [f32::from(point.x), f32::from(point.y)])
            .collect();
        self.seen = visible.len();
        // How far the remote rolled since the last frame, for a shape carried by one spot.
        let rolled = self
            .last_roll
            .map_or(0.0, |before| turn_between(before, roll));
        self.last_roll = Some(roll);
        let found = match self.layout {
            Layout::Bar => self.bar(&visible, roll),
            Layout::Square | Layout::Diamond if visible.len() == 4 => {
                Some(self.name_four(&visible, roll))
            }
            Layout::Square | Layout::Diamond if !visible.is_empty() => {
                self.rebuild(&visible, rolled)
            }
            Layout::Square | Layout::Diamond => None,
        };
        self.last = found;
        found
    }

    /// The bar's two spots, left then right once straightened, repeated. A sensor bar's ends are
    /// clusters of emitters that the camera may see as several spots from close by: the two
    /// spots furthest apart are its ends. With one end out of the camera's sight, the other
    /// carries the last frame's bar with it.
    fn bar(&mut self, visible: &[Vec2], roll: f32) -> Option<[Vec2; 4]> {
        let (first, second) = match visible {
            [] => return None,
            [only] => return self.bar_from_one_end(*only),
            _ => furthest_pair(visible)?,
        };
        let roll = self.reference_roll(roll);
        let centre = centroid(&[first, second]);
        let straight_first = rotate(first, centre, -roll);
        let straight_second = rotate(second, centre, -roll);
        let (left, right) = if straight_first[0] <= straight_second[0] {
            (first, second)
        } else {
            (second, first)
        };
        Some([left, right, left, right])
    }

    /// One end of the bar seen: it is the end of the last frame nearest to it, and the other end
    /// keeps its place from it (the bar's length and angle of the last frame).
    fn bar_from_one_end(&self, seen: Vec2) -> Option<[Vec2; 4]> {
        let [left, right, ..] = self.last?;
        let across = [right[0] - left[0], right[1] - left[1]];
        let (left, right) = if distance(seen, left) <= distance(seen, right) {
            (seen, [seen[0] + across[0], seen[1] + across[1]])
        } else {
            ([seen[0] - across[0], seen[1] - across[1]], seen)
        };
        Some([left, right, left, right])
    }

    /// The roll the naming starts from. While the emitters are followed it is the roll of the
    /// last frame's shape: the names carry on from frame to frame whatever the accelerometer
    /// says, so that a remote turned far over, or an accelerometer read the wrong way round,
    /// keeps its names. `given` (the accelerometer's) is used when the emitters come into view,
    /// and again when it has said for half a second that the shape is followed upside down.
    fn reference_roll(&mut self, given: f32) -> f32 {
        /// Frames of disagreement before the roll given is believed (the remote reports a
        /// hundred times a second).
        const PATIENCE: u32 = 50;
        let Some(kept) = self.last.map(|last| named_roll(self.layout, last)) else {
            self.against = 0;
            return given;
        };
        if turn_between(kept, given).abs() > 0.75 * std::f32::consts::PI {
            self.against += 1;
        } else {
            self.against = 0;
        }
        if self.against > PATIENCE {
            self.against = 0;
            given
        } else {
            kept
        }
    }

    /// Four spots named by their place around their centre once straightened.
    fn name_four(&mut self, visible: &[Vec2], roll: f32) -> [Vec2; 4] {
        let roll = self.reference_roll(roll);
        let roll = shape_roll(self.layout, visible, roll).unwrap_or(roll);
        let centre = centroid(visible);
        let straight: Vec<Vec2> = visible
            .iter()
            .map(|point| rotate(*point, centre, -roll))
            .collect();
        let mut named = [[0.0; 2]; 4];
        let mut taken = [false; 4];
        let mut order: Vec<usize> = (0..visible.len()).collect();
        match self.layout {
            Layout::Diamond => {
                // Top, right, bottom, left: the extreme spot in each direction.
                let keys: [fn(Vec2) -> f32; 4] = [|p| p[1], |p| -p[0], |p| -p[1], |p| p[0]];
                for (slot, key) in keys.iter().enumerate() {
                    order.sort_by(|left, right| {
                        key(straight[*left]).total_cmp(&key(straight[*right]))
                    });
                    if let Some(&index) = order.iter().find(|index| !taken[**index]) {
                        taken[index] = true;
                        named[slot] = visible[index];
                    }
                }
            }
            Layout::Square | Layout::Bar => {
                // The two highest are the top ones, each pair ordered left to right.
                order.sort_by(|left, right| straight[*left][1].total_cmp(&straight[*right][1]));
                let (top, bottom) = order.split_at(2);
                for (pair, slots) in [(top, [0, 1]), (bottom, [2, 3])] {
                    let (first, second) = (pair[0], pair[1]);
                    let (left, right) = if straight[first][0] <= straight[second][0] {
                        (first, second)
                    } else {
                        (second, first)
                    };
                    named[slots[0]] = visible[left];
                    named[slots[1]] = visible[right];
                }
            }
        }
        named
    }

    /// Two or three spots: each named after the nearest emitter of the last frame, the others
    /// moved with them (three: the last frame's shape carried by the affine map of the three seen,
    /// or the parallelogram's corner when they are in line; two: the last shape moved, turned and
    /// scaled with the two seen; one: the last shape moved with it and turned by `rolled`, how
    /// far the remote rolled since the last frame: a remote that turns without moving slides
    /// and turns what its camera sees, so the emitters out of sight are still where the shape
    /// has them, which is what aiming at a corner of the screen needs).
    fn rebuild(&self, visible: &[Vec2], rolled: f32) -> Option<[Vec2; 4]> {
        let last = self.last?;
        // Each spot to the nearest emitter not yet taken.
        let mut slots: Vec<(usize, Vec2)> = Vec::new();
        for spot in visible.iter().take(3) {
            let slot = (0..4)
                .filter(|slot| slots.iter().all(|(taken, _)| taken != slot))
                .min_by(|left, right| {
                    distance(last[*left], *spot).total_cmp(&distance(last[*right], *spot))
                })?;
            slots.push((slot, *spot));
        }
        let mut named = last;
        for (slot, spot) in &slots {
            named[*slot] = *spot;
        }
        if let [(a, pa), (b, pb), (c, pc)] = slots[..] {
            let missing = (0..4).find(|slot| ![a, b, c].contains(slot))?;
            if let Some(carried) =
                affine_carry([last[a], last[b], last[c]], [pa, pb, pc], last[missing])
            {
                named[missing] = carried;
                return Some(named);
            }
            // The missing one is the corner opposite to the one between the other two.
            let opposite = opposite(self.layout, missing);
            let (between, ends) = if a == opposite {
                (pa, [pb, pc])
            } else if b == opposite {
                (pb, [pa, pc])
            } else {
                (pc, [pa, pb])
            };
            named[missing] = [
                ends[0][0] + ends[1][0] - between[0],
                ends[0][1] + ends[1][1] - between[1],
            ];
            return Some(named);
        }
        if let [(a, pa)] = slots[..] {
            let old = last[a];
            for slot in 0..4 {
                let moved = rotate(last[slot], old, rolled);
                named[slot] = [pa[0] + moved[0] - old[0], pa[1] + moved[1] - old[1]];
            }
            return Some(named);
        }
        let [(a, pa), (b, pb)] = slots[..] else {
            return None;
        };
        // Two: the last shape moved, turned and scaled so that its two emitters land on them.
        let (old_a, old_b) = (last[a], last[b]);
        let old = [old_b[0] - old_a[0], old_b[1] - old_a[1]];
        let new = [pb[0] - pa[0], pb[1] - pa[1]];
        let old_length = old[0].hypot(old[1]);
        if old_length < 1.0 {
            return None;
        }
        let scale = new[0].hypot(new[1]) / old_length;
        let turn = new[1].atan2(new[0]) - old[1].atan2(old[0]);
        for slot in 0..4 {
            if slot == a || slot == b {
                continue;
            }
            let moved = rotate(last[slot], old_a, turn);
            named[slot] = [
                pa[0] + (moved[0] - old_a[0]) * scale,
                pa[1] + (moved[1] - old_a[1]) * scale,
            ];
        }
        Some(named)
    }
}

/// Where `point` goes under the affine map that takes each of `from` to `to`; none when `from`
/// is in line.
fn affine_carry(from: [Vec2; 3], to: [Vec2; 3], point: Vec2) -> Option<Vec2> {
    let edge_1 = [from[1][0] - from[0][0], from[1][1] - from[0][1]];
    let edge_2 = [from[2][0] - from[0][0], from[2][1] - from[0][1]];
    let det = edge_1[0] * edge_2[1] - edge_1[1] * edge_2[0];
    if det.abs() < 1.0 {
        return None;
    }
    let offset = [point[0] - from[0][0], point[1] - from[0][1]];
    let u = (offset[0] * edge_2[1] - offset[1] * edge_2[0]) / det;
    let v = (edge_1[0] * offset[1] - edge_1[1] * offset[0]) / det;
    Some([
        to[0][0] + u * (to[1][0] - to[0][0]) + v * (to[2][0] - to[0][0]),
        to[0][1] + u * (to[1][1] - to[0][1]) + v * (to[2][1] - to[0][1]),
    ])
}

/// The emitter across the shape from `slot`.
const fn opposite(layout: Layout, slot: usize) -> usize {
    match layout {
        // Top left / bottom right, top right / bottom left.
        Layout::Square | Layout::Bar => 3 - slot,
        // Top / bottom, right / left.
        Layout::Diamond => (slot + 2) % 4,
    }
}

/// Where the remote points in the emitter frame, from the four named emitters.
#[must_use]
pub fn emitter_aim(layout: Layout, emitters: [Vec2; 4]) -> Option<Vec2> {
    match layout {
        Layout::Bar => {
            // Relative: the camera's centre against the bar's middle, in bar lengths, straightened
            // by the bar's own angle.
            let [left, right, ..] = emitters;
            let length = distance(left, right);
            if length < 1.0 {
                return None;
            }
            let middle = centroid(&[left, right]);
            let angle = (right[1] - left[1]).atan2(right[0] - left[0]);
            let centre = rotate(camera_centre(), middle, -angle);
            Some([
                (centre[0] - middle[0]) / length,
                (centre[1] - middle[1]) / length,
            ])
        }
        Layout::Square | Layout::Diamond => {
            Homography::between(emitters, emitter_frame(layout))?.map(camera_centre())
        }
    }
}

/// The calibration shots: where the aim fell, in the emitter frame, while the player aimed at the
/// screen's centre and at the middle of each edge.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Calibration {
    /// Aiming at the centre.
    pub centre: Vec2,
    /// Aiming at the middle of the left edge (its X is used).
    pub left: f32,
    /// Aiming at the middle of the right edge.
    pub right: f32,
    /// Aiming at the middle of the top edge (its Y is used).
    pub top: f32,
    /// Aiming at the middle of the bottom edge.
    pub bottom: f32,
}

impl Calibration {
    /// The calibration of a square layout whose emitters sit exactly at the picture's corners:
    /// the emitter frame is the screen.
    #[must_use]
    pub const fn identity() -> Self {
        Self {
            centre: [0.5, 0.5],
            left: 0.0,
            right: 1.0,
            top: 0.0,
            bottom: 1.0,
        }
    }

    /// Whether the shots make a usable calibration: each edge on its own side of the centre.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        let across = (self.left - self.centre[0]) * (self.right - self.centre[0]) < 0.0;
        let down = (self.top - self.centre[1]) * (self.bottom - self.centre[1]) < 0.0;
        across && down
    }

    /// `aim` (emitter frame) on the screen, 0 to 1 across and down; beyond when off the screen.
    /// Each half of each axis has its own scale, between the centre and that edge.
    #[must_use]
    pub fn to_screen(&self, aim: Vec2) -> Vec2 {
        [
            half_scale(aim[0], self.left, self.centre[0], self.right),
            half_scale(aim[1], self.top, self.centre[1], self.bottom),
        ]
    }
}

/// `value` from the scale where `low` is 0, `middle` 0.5 and `high` 1, each half on its own.
fn half_scale(value: f32, low: f32, middle: f32, high: f32) -> f32 {
    let toward_low = (value - middle) * (low - middle) > 0.0;
    let (end, base) = if toward_low { (low, 0.0) } else { (high, 1.0) };
    let span = end - middle;
    if span.abs() < f32::EPSILON {
        return 0.5;
    }
    0.5 + (value - middle) / span * (base - 0.5)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A perspective camera of the emitters: the emitter frame seen through a homography.
    fn seen(view: &Homography, emitters: [Vec2; 4]) -> [Option<Point>; 4] {
        emitters.map(|emitter| {
            view.map(emitter).map(|[x, y]| {
                // The test views stay on the camera's grid.
                #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
                Point {
                    x: x.round() as u16,
                    y: y.round() as u16,
                }
            })
        })
    }

    fn close(left: Vec2, right: Vec2, tolerance: f32) -> bool {
        distance(left, right) <= tolerance
    }

    /// A view of the emitter frame from the side and slanted: the square's corners land on an
    /// uneven quadrilateral of the camera.
    fn slanted_view() -> Option<Homography> {
        Homography::between(
            emitter_frame(Layout::Square),
            [
                [300.0, 250.0],
                [760.0, 210.0],
                [320.0, 560.0],
                [700.0, 600.0],
            ],
        )
    }

    #[test]
    fn the_homography_maps_its_four_points_and_the_inverse_undoes_it() {
        let Some(view) = slanted_view() else {
            unreachable!("four points in general position");
        };
        let corners = [
            [300.0, 250.0],
            [760.0, 210.0],
            [320.0, 560.0],
            [700.0, 600.0],
        ];
        for (from, to) in emitter_frame(Layout::Square).iter().zip(corners) {
            assert!(view
                .map(*from)
                .is_some_and(|mapped| close(mapped, to, 0.01)));
        }
        let Some(back) = Homography::between(corners, emitter_frame(Layout::Square)) else {
            unreachable!("four points in general position");
        };
        let middle = view.map([0.25, 0.7]).and_then(|point| back.map(point));
        assert!(middle.is_some_and(|point| close(point, [0.25, 0.7], 0.001)));
        assert!(Homography::between(
            [[0.0, 0.0], [1.0, 1.0], [2.0, 2.0], [3.0, 0.0]],
            emitter_frame(Layout::Square)
        )
        .is_none());
    }

    #[test]
    fn the_square_is_named_and_the_aim_survives_perspective_and_a_hidden_emitter() {
        let Some(view) = slanted_view() else {
            unreachable!("four points in general position");
        };
        let spots = seen(&view, emitter_frame(Layout::Square));
        // Shuffled as the camera may give them.
        let shuffled = [spots[3], spots[0], spots[2], spots[1]];
        let mut tracker = Tracker::new(Layout::Square);
        let Some(named) = tracker.update(&shuffled, 0.0) else {
            unreachable!("four spots seen");
        };
        assert!(close(named[0], [300.0, 250.0], 1.0));
        assert!(close(named[3], [700.0, 600.0], 1.0));
        // The camera's centre is where the remote points: find it in the emitter frame and check
        // it against the view.
        let Some(aim) = emitter_aim(Layout::Square, named) else {
            unreachable!("the emitters are not in line");
        };
        assert!(view
            .map(aim)
            .is_some_and(|point| close(point, camera_centre(), 1.5)));
        // One emitter hidden: the parallelogram stands in for it.
        let hidden = [spots[0], spots[1], None, spots[3]];
        let Some(rebuilt) = tracker.update(&hidden, 0.0) else {
            unreachable!("three spots and a last frame");
        };
        assert_eq!(tracker.seen(), 3);
        assert!(close(rebuilt[2], [320.0, 560.0], 1.5));
        let rebuilt_aim = emitter_aim(Layout::Square, rebuilt);
        assert!(rebuilt_aim.is_some_and(|point| close(point, aim, 0.01)));
        // Two: the last shape follows them.
        let two = [spots[0], None, None, spots[3]];
        assert!(tracker.update(&two, 0.0).is_some());
        // One: it carries the shape; none: the emitters are lost.
        assert!(tracker.update(&[spots[0], None, None, None], 0.0).is_some());
        assert!(tracker.update(&[None; 4], 0.0).is_none());
    }

    #[test]
    fn a_rolled_remote_still_names_the_square() {
        // The square seen turned by 30 degrees: without the roll, the top pair would be wrong.
        let corners =
            emitter_frame(Layout::Square).map(|[x, y]| [400.0 + x * 300.0, 250.0 + y * 200.0]);
        let angle = 30.0_f32.to_radians();
        let centre = centroid(&corners);
        let turned = corners.map(|corner| rotate(corner, centre, angle));
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let spots = turned.map(|[x, y]| {
            Some(Point {
                x: x.round() as u16,
                y: y.round() as u16,
            })
        });
        let mut tracker = Tracker::new(Layout::Square);
        let Some(named) = tracker.update(&spots, angle) else {
            unreachable!("four spots seen");
        };
        for (got, want) in named.iter().zip(turned) {
            assert!(close(*got, want, 1.0));
        }
    }

    #[test]
    fn the_diamond_and_the_bar() {
        let diamond =
            emitter_frame(Layout::Diamond).map(|[x, y]| [300.0 + x * 400.0, 200.0 + y * 360.0]);
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let spots = diamond.map(|[x, y]| {
            Some(Point {
                x: x as u16,
                y: y as u16,
            })
        });
        let mut tracker = Tracker::new(Layout::Diamond);
        let shuffled = [spots[2], spots[0], spots[3], spots[1]];
        let Some(named) = tracker.update(&shuffled, 0.0) else {
            unreachable!("four spots seen");
        };
        for (got, want) in named.iter().zip(diamond) {
            assert!(close(*got, want, 1.0));
        }
        // The camera's centre (512, 384) is at 0.53, 0.51 of that diamond's square.
        let aim = emitter_aim(Layout::Diamond, named);
        assert!(aim.is_some_and(|point| close(point, [0.53, 0.511], 0.01)));

        let mut bar = Tracker::new(Layout::Bar);
        let spots = [
            Some(Point { x: 612, y: 384 }),
            Some(Point { x: 412, y: 384 }),
            None,
            None,
        ];
        let Some(named) = bar.update(&spots, 0.0) else {
            unreachable!("two spots seen");
        };
        assert!(close(named[0], [412.0, 384.0], 0.1));
        let aim = emitter_aim(Layout::Bar, named);
        assert!(aim.is_some_and(|point| close(point, [0.0, 0.0], 0.001)));
    }

    #[test]
    fn the_calibration_scales_each_half_and_absorbs_a_mirror() {
        let plain = Calibration::identity();
        assert!(plain.is_valid());
        assert!(close(plain.to_screen([0.25, 0.75]), [0.25, 0.75], 1e-6));
        // A mirrored camera with uneven halves: left at 0.8, right at 0.1, centre at 0.4.
        let mirrored = Calibration {
            centre: [0.4, 0.5],
            left: 0.8,
            right: 0.1,
            top: 0.2,
            bottom: 0.9,
        };
        assert!(mirrored.is_valid());
        assert!(close(mirrored.to_screen([0.4, 0.5]), [0.5, 0.5], 1e-6));
        assert!(close(mirrored.to_screen([0.8, 0.2]), [0.0, 0.0], 1e-6));
        assert!(close(mirrored.to_screen([0.1, 0.9]), [1.0, 1.0], 1e-6));
        assert!(close(mirrored.to_screen([0.6, 0.5]), [0.25, 0.5], 1e-6));
        let broken = Calibration {
            left: 0.2,
            ..mirrored
        };
        assert!(!broken.is_valid());
        assert!((roll([0.0, 0.0, 1.0])).abs() < 1e-6);
        assert!((roll([1.0, 0.0, 0.0]) - std::f32::consts::FRAC_PI_2).abs() < 1e-6);
    }

    /// Spots at whole camera units.
    fn spots_of(points: [Vec2; 4]) -> [Option<Point>; 4] {
        points.map(|[x, y]| {
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            Some(Point {
                x: x.round() as u16,
                y: y.round() as u16,
            })
        })
    }

    /// Aiming at a corner of the screen leaves one emitter in the camera's sight: the shape
    /// seen before goes with it, turned as the remote rolls; nothing seen at all ends it.
    #[test]
    fn one_spot_carries_the_shape_it_was_part_of() {
        let square = [
            [412.0, 284.0],
            [612.0, 284.0],
            [412.0, 484.0],
            [612.0, 484.0],
        ];
        for layout in [Layout::Square, Layout::Diamond] {
            let shape = if layout == Layout::Square {
                square
            } else {
                [[512.0, 284.0], [612.0, 384.0], [512.0, 484.0], [412.0, 384.0]]
            };
            let mut tracker = Tracker::new(layout);
            assert!(tracker.update(&spots_of(shape), 0.0).is_some());
            // The remote turns towards the last emitter: it alone stays in sight, 300 to the
            // left and 200 up of where it was.
            let one = |x: f32, y: f32| {
                let mut spots = spots_of([[x, y]; 4]);
                spots[1] = None;
                spots[2] = None;
                spots[3] = None;
                spots
            };
            // A hundred frames a second: the spot slides a little at a time.
            let mut named = shape;
            for step in 1_u8..=20 {
                let slid = f32::from(step);
                named = tracker
                    .update(&one(shape[3][0] - 15.0 * slid, shape[3][1] - 10.0 * slid), 0.0)
                    .expect("carried");
            }
            let moved = [shape[3][0] - 300.0, shape[3][1] - 200.0];
            assert_eq!(1, tracker.seen());
            for (found, before) in named.iter().zip(shape) {
                assert!(close(*found, [before[0] - 300.0, before[1] - 200.0], 1.0));
            }
            assert_eq!(Some(named), tracker.emitters());
            // The remote rolls by 20 degrees, that emitter still where it was in the picture.
            let rolled = tracker
                .update(&one(moved[0], moved[1]), 20.0_f32.to_radians())
                .expect("carried");
            for (found, before) in rolled.iter().zip(named) {
                assert!(close(*found, rotate(before, moved, 20.0_f32.to_radians()), 1.0));
            }
            // Nothing in sight: the emitters are lost, and one spot alone names nothing.
            assert!(tracker.update(&[None; 4], 0.0).is_none());
            assert!(tracker.update(&one(500.0, 300.0), 0.0).is_none());
        }
    }

    #[test]
    fn four_spots_are_named_with_a_roll_wrong_by_forty_degrees() {
        let centre = [512.0, 384.0];
        // A narrow, tall rectangle (two short bars) and a diamond, each turned by 30 degrees.
        let square = [
            [462.0, 234.0],
            [562.0, 234.0],
            [462.0, 534.0],
            [562.0, 534.0],
        ];
        let diamond = [
            [512.0, 184.0],
            [812.0, 384.0],
            [512.0, 584.0],
            [212.0, 384.0],
        ];
        for (layout, shape) in [(Layout::Square, square), (Layout::Diamond, diamond)] {
            for real in [-30.0_f32, 0.0, 30.0, 60.0] {
                let turned = shape.map(|point| rotate(point, centre, real.to_radians()));
                // Shuffled as the camera may give them.
                let shuffled = [turned[2], turned[0], turned[3], turned[1]];
                for wrong in [-40.0_f32, 0.0, 40.0] {
                    let mut tracker = Tracker::new(layout);
                    let named = tracker.update(&spots_of(shuffled), (real + wrong).to_radians());
                    let named = named.unwrap_or([[0.0; 2]; 4]);
                    for (found, expected) in named.iter().zip(turned) {
                        assert!(
                            close(*found, expected, 1.0),
                            "{layout:?} at {real} degrees, roll off by {wrong}"
                        );
                    }
                }
            }
        }
    }

    /// A rectangle of two short bars around the camera's centre, turned by `degrees`.
    fn turned_bars(degrees: f32) -> [Vec2; 4] {
        [
            [462.0, 234.0],
            [562.0, 234.0],
            [462.0, 534.0],
            [562.0, 534.0],
        ]
        .map(|point| rotate(point, [512.0, 384.0], degrees.to_radians()))
    }

    fn named_as(tracker: &mut Tracker, shape: [Vec2; 4], roll: f32) -> bool {
        let shuffled = [shape[2], shape[0], shape[3], shape[1]];
        let named = tracker
            .update(&spots_of(shuffled), roll)
            .unwrap_or([[0.0; 2]; 4]);
        named
            .iter()
            .zip(shape)
            .all(|(found, expected)| close(*found, expected, 1.5))
    }

    fn bar_spots(points: &[Vec2]) -> [Option<Point>; 4] {
        let mut spots = [None; 4];
        for (spot, [x, y]) in spots.iter_mut().zip(points) {
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let point = Point {
                x: x.round() as u16,
                y: y.round() as u16,
            };
            *spot = Some(point);
        }
        spots
    }

    #[test]
    fn a_bar_seen_as_several_spots_is_its_two_ends() {
        let mut tracker = Tracker::new(Layout::Bar);
        // Each end seen as two spots, as from close by; the camera gives them in any order.
        let spots = bar_spots(&[
            [420.0, 380.0],
            [600.0, 384.0],
            [400.0, 384.0],
            [620.0, 380.0],
        ]);
        let named = tracker.update(&spots, 0.0).unwrap_or([[0.0; 2]; 4]);
        assert!(close(named[0], [400.0, 384.0], 0.1), "{named:?}");
        assert!(close(named[1], [620.0, 380.0], 0.1), "{named:?}");
    }

    #[test]
    fn a_bar_with_one_end_out_of_sight_is_carried_by_the_other() {
        let mut tracker = Tracker::new(Layout::Bar);
        let both = bar_spots(&[[800.0, 300.0], [1000.0, 300.0]]);
        assert!(tracker.update(&both, 0.0).is_some());
        // The remote turns left: the bar slides right, its right end leaves the camera.
        let one = bar_spots(&[[900.0, 310.0]]);
        let named = tracker.update(&one, 0.0).unwrap_or([[0.0; 2]; 4]);
        assert!(close(named[0], [900.0, 310.0], 0.1), "{named:?}");
        assert!(close(named[1], [1100.0, 310.0], 0.1), "{named:?}");
        // The aim goes on moving with the end still seen.
        let aim = emitter_aim(Layout::Bar, named);
        assert!(aim.is_some_and(|[x, _]| x < -2.0), "{aim:?}");
        // Nothing seen: nothing named, and one spot alone does not start a bar.
        assert!(tracker.update(&bar_spots(&[]), 0.0).is_none());
        assert!(tracker.update(&one, 0.0).is_none());
    }

    #[test]
    fn a_bar_keeps_its_ends_when_the_remote_turns_over() {
        let mut tracker = Tracker::new(Layout::Bar);
        for step in 0..=80 {
            let real = (2.0 * f32::from(u8::try_from(step).unwrap_or(0))).to_radians();
            let ends =
                [[412.0, 384.0], [612.0, 384.0]].map(|end| rotate(end, [512.0, 384.0], real));
            // The accelerometer says flat all along.
            let named = tracker
                .update(&bar_spots(&[ends[1], ends[0]]), 0.0)
                .unwrap_or([[0.0; 2]; 4]);
            assert!(close(named[0], ends[0], 1.5), "at step {step}: {named:?}");
        }
    }

    #[test]
    fn the_names_carry_on_whatever_the_accelerometer_says() {
        // Turned little by little, the roll given staying flat, then read the wrong way round.
        let mut tracker = Tracker::new(Layout::Square);
        for step in 0..=60 {
            let real = 2.0 * f32::from(u8::try_from(step).unwrap_or(0));
            assert!(
                named_as(&mut tracker, turned_bars(real), 0.0),
                "flat, at {real}"
            );
        }
        let mut tracker = Tracker::new(Layout::Square);
        for step in 0..=30 {
            let real = 2.0 * f32::from(u8::try_from(step).unwrap_or(0));
            let given = (-real).to_radians();
            assert!(
                named_as(&mut tracker, turned_bars(real), given),
                "inverted, at {real}"
            );
        }
    }

    #[test]
    fn a_shape_followed_upside_down_is_put_right() {
        let mut tracker = Tracker::new(Layout::Square);
        let shape = turned_bars(10.0);
        // The emitters come into view with a roll half a turn out: named upside down.
        assert!(!named_as(&mut tracker, shape, 190.0_f32.to_radians()));
        // The accelerometer then says so for half a second.
        let mut right = false;
        for _ in 0..60 {
            right = named_as(&mut tracker, shape, 10.0_f32.to_radians());
        }
        assert!(right);
    }

    #[test]
    fn the_roll_filter_leaves_out_a_shaken_reading_and_smooths_the_others() {
        let mut filter = RollFilter::default();
        assert!(filter.update([0.0, 0.0, 1.0]).abs() < 1e-6);
        // Shaken: three g across is not gravity.
        assert!(filter.update([3.0, 0.0, 0.5]).abs() < 1e-6);
        // Turned a quarter: the roll goes there by steps.
        let first = filter.update([1.0, 0.0, 0.0]);
        assert!(first > 0.2 && first < 1.0);
        let mut last = first;
        for _ in 0..40 {
            last = filter.update([1.0, 0.0, 0.0]);
        }
        assert!((last - std::f32::consts::FRAC_PI_2).abs() < 0.01);
        // Across the half turn, the short way round.
        let mut wrap = RollFilter::default();
        wrap.update([0.1, 0.0, -1.0]);
        let across = wrap.update([-0.1, 0.0, -1.0]);
        assert!(across > 3.0);
    }

    #[test]
    fn the_aim_filter_steadies_a_still_hand_and_follows_a_flick() {
        let frame = 1.0 / 60.0;
        // A still hand that shakes by a thousandth of the screen.
        let mut filter = AimFilter::default();
        let mut widest: f32 = 0.0;
        for step in 0..120_u16 {
            let shake = if step % 2 == 0 { 0.001 } else { -0.001 };
            let out = filter.update([0.5 + shake, 0.5], frame);
            if step > 30 {
                widest = widest.max((out[0] - 0.5).abs());
            }
        }
        assert!(widest < 0.0005, "the shake is at least halved: {widest}");
        // A flick across half the screen is there within three frames.
        let mut out = [0.0, 0.0];
        for _ in 0..3 {
            out = filter.update([1.0, 0.5], frame);
        }
        assert!(
            (out[0] - 1.0).abs() < 0.02,
            "the flick is followed: {}",
            out[0]
        );
        filter.reset();
        assert!(close(filter.update([0.2, 0.3], frame), [0.2, 0.3], 1e-6));
    }
}
