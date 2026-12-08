//! The robot's body and what stands around it: a port of Robert's `RobotLogic` (`Robot.cs`,
//! `GyromiteRobot.cs`, `StackUpRobot.cs`; github.com/Aluminite/Robert, GPL-3.0, by Aluminite).
//!
//! Differences from Robert, all listed in `docs/rd/ROB-EVALUATION.md`:
//! - time is what the caller says went by (emulated frames), there is no speed setting;
//! - a toppled gyro no longer freezes the other gyro's spin (a `return` for a `continue`);
//! - "down two" refused by a block can no longer move the arms up.
//!
//! The durations are Robert's and have no other source yet.
//!
//! Positions: the arms have six heights (0 at the bottom, 5 at the top) and five directions
//! (rotation -2 to 2; "column" 0 to 4 is the same thing plus two). Seen from the robot, a higher
//! column is further to its right.

use super::Command;

/// Seconds the arms take to go up or down one height.
pub const VERTICAL_SECONDS: f64 = 1.75;
/// Seconds the arms take to turn to the next column.
pub const ROTATION_SECONDS: f64 = 2.0;
/// Seconds the arms take to open or close fully.
pub const ARMS_SECONDS: f64 = 2.5;
/// Seconds the spinner takes to bring a gyro to full speed.
pub const SPIN_UP_SECONDS: f64 = 23.0;
/// Seconds a gyro at full speed keeps standing once off the spinner.
pub const MAX_SPIN_SECONDS: f64 = 315.0;
/// How long the LED keeps blinking after the last blink command.
const BLINK_TIMEOUT_SECONDS: f64 = 0.25;

const TOP_HEIGHT: i32 = 5;
const COLUMNS: usize = 5;
/// The column of the spinner in Gyromite; the gyro on it stands two heights above the others.
const SPINNER_COLUMN: usize = 0;
/// The columns of the two trays that press pad 2: B then A.
const TRAY_B_COLUMN: usize = 1;
const TRAY_A_COLUMN: usize = 2;
/// How far the arms close on a gyro and on a block.
const GYRO_GRIP: f64 = 0.15;
const BLOCK_GRIP: f64 = 0.7;

/// What the robot is doing; it listens to a new command only while [`Action::Waiting`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Waiting,
    Resetting,
    MovingUp,
    MovingDown,
    RotatingLeft,
    RotatingRight,
    ClosingArms,
    OpeningArms,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Led {
    Off,
    /// Lit while the robot waits.
    Idle,
    Blinking,
}

/// One of the two Gyromite gyros.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gyro {
    /// Fallen over: out of the game until the player's hand puts it back.
    pub toppled: bool,
    /// The column it stands in, or is held over.
    pub column: usize,
    /// Seconds of spin left, [`MAX_SPIN_SECONDS`] at full speed.
    pub spin: f64,
}

/// The five Stack-Up blocks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Block {
    Red,
    Yellow,
    Green,
    Blue,
    White,
}

/// What stands around the robot.
#[derive(Clone, Debug, PartialEq)]
pub enum Accessory {
    /// The robot alone.
    None,
    /// Gyromite: two gyros, the spinner and the two trays.
    Gyros {
        gyros: [Gyro; 2],
        /// Which gyro the arms hold.
        held: Option<usize>,
    },
    /// Stack-Up: five blocks on five columns.
    Blocks {
        /// The stacks, bottom first, column 0 first.
        stacks: [Vec<Block>; COLUMNS],
        /// The stack the arms hold, the gripped block first.
        held: Vec<Block>,
        /// The blocks knocked off, waiting for the player's hand.
        toppled: Vec<Block>,
    },
}

impl Accessory {
    /// Gyromite as the manual sets it up: the gyros on the two holders at the robot's right.
    #[must_use]
    pub fn gyromite() -> Self {
        let gyro = |column| Gyro {
            toppled: false,
            column,
            spin: 0.0,
        };
        Self::Gyros {
            gyros: [gyro(3), gyro(4)],
            held: None,
        }
    }

    /// Stack-Up as Robert sets it up: the five blocks stacked in front of the robot.
    #[must_use]
    pub fn stack_up() -> Self {
        let mut stacks: [Vec<Block>; COLUMNS] = Default::default();
        stacks[2] = vec![
            Block::Green,
            Block::Yellow,
            Block::Blue,
            Block::White,
            Block::Red,
        ];
        Self::Blocks {
            stacks,
            held: Vec::new(),
            toppled: Vec::new(),
        }
    }
}

/// The orders [`Robot::save`] numbers the actions, the LED's states and the blocks in.
const ACTIONS: [Action; 8] = [
    Action::Waiting,
    Action::Resetting,
    Action::MovingUp,
    Action::MovingDown,
    Action::RotatingLeft,
    Action::RotatingRight,
    Action::ClosingArms,
    Action::OpeningArms,
];
const LEDS: [Led; 3] = [Led::Off, Led::Idle, Led::Blinking];
const BLOCKS: [Block; 5] = [
    Block::Red,
    Block::Yellow,
    Block::Green,
    Block::Blue,
    Block::White,
];

/// A small count as a saved number.
fn count(value: usize) -> f64 {
    f64::from(u8::try_from(value).unwrap_or(u8::MAX))
}

fn flag(value: bool) -> f64 {
    f64::from(u8::from(value))
}

/// Where `value` is in `list`, as a saved number.
fn place_of<T: PartialEq>(list: &[T], value: &T) -> f64 {
    count(list.iter().position(|item| item == value).unwrap_or(0))
}

/// The place below `limit` a saved number stands for, none for anything else.
fn place(value: f64, limit: usize) -> Option<usize> {
    (0..limit).find(|&place| (count(place) - value).abs() < 0.25)
}

/// The whole number, of a height or a column's turn, a saved number stands for.
fn whole(value: f64) -> Option<i32> {
    (-8..=8).find(|&whole| (f64::from(whole) - value).abs() < 0.25)
}

/// The robot's body.
#[derive(Clone, Debug, PartialEq)]
pub struct Robot {
    action: Action,
    height: f64,
    rotation: f64,
    arms: f64,
    target: i32,
    reset_reached_right: bool,
    led: Led,
    led_on: bool,
    /// How fast the motors run, 1 for the real robot's (the host's option; see `set_speed`).
    speed: f64,
    blink_phase: f64,
    since_blink_command: f64,
    accessory: Accessory,
}

impl Robot {
    /// A robot just switched on: arms open, mid-height (at the top for Stack-Up), resetting.
    #[must_use]
    pub fn new(accessory: Accessory) -> Self {
        let height = if matches!(accessory, Accessory::Blocks { .. }) {
            5.0
        } else {
            3.0
        };
        Self {
            action: Action::Resetting,
            height,
            rotation: 0.0,
            arms: 1.0,
            target: 0,
            reset_reached_right: false,
            led: Led::Off,
            led_on: false,
            speed: 1.0,
            blink_phase: 0.0,
            since_blink_command: 0.0,
            accessory,
        }
    }

    /// What the robot is doing.
    #[must_use]
    pub const fn action(&self) -> Action {
        self.action
    }

    /// The arms' height, 0 at the bottom to 5 at the top.
    #[must_use]
    pub const fn height(&self) -> f64 {
        self.height
    }

    /// The arms' direction, -2 (the robot's left) to 2.
    #[must_use]
    pub const fn rotation(&self) -> f64 {
        self.rotation
    }

    /// How open the arms are, 0 closed to 1 open.
    #[must_use]
    pub const fn arms(&self) -> f64 {
        self.arms
    }

    /// Whether the LED on the head is lit.
    #[must_use]
    pub const fn led_on(&self) -> bool {
        self.led_on
    }

    /// What stands around the robot, and what it holds.
    #[must_use]
    pub const fn accessory(&self) -> &Accessory {
        &self.accessory
    }

    /// Whether the trays hold A and B of pad 2 down.
    #[must_use]
    pub fn buttons(&self) -> (bool, bool) {
        let Accessory::Gyros { gyros, held } = &self.accessory else {
            return (false, false);
        };
        let pressed = |column: usize| {
            (0..2).any(|index| {
                gyros[index].column == column && self.gyro_height(index, gyros, *held) == Some(1)
            })
        };
        (pressed(TRAY_A_COLUMN), pressed(TRAY_B_COLUMN))
    }

    /// Takes a command. Returns whether the robot was idle and listened; a command it listened
    /// to may still move nothing (something in the way).
    pub fn start(&mut self, command: Command) -> bool {
        if self.action != Action::Waiting {
            return false;
        }
        match command {
            Command::Reset => {
                self.reset_reached_right = false;
                self.action = Action::Resetting;
            }
            Command::UpOne | Command::UpTwo => {
                let steps = if command == Command::UpOne { 1.0 } else { 2.0 };
                self.target = round(self.height + steps).min(TOP_HEIGHT);
                self.action = Action::MovingUp;
            }
            Command::DownOne | Command::DownTwo => {
                let steps = if command == Command::DownOne {
                    1.0
                } else {
                    2.0
                };
                self.start_down(round(self.height - steps).max(0));
            }
            Command::Left => {
                self.start_rotation(round(self.rotation - 1.0).max(-2), Action::RotatingLeft);
            }
            Command::Right => {
                self.start_rotation(round(self.rotation + 1.0).min(2), Action::RotatingRight);
            }
            Command::CloseArms => {
                if !self.holds_something() {
                    self.action = Action::ClosingArms;
                }
            }
            Command::OpenArms => self.action = Action::OpeningArms,
            Command::BlinkLed => {
                self.since_blink_command = 0.0;
                self.led = Led::Blinking;
            }
            Command::LedOn => self.led = Led::Idle,
        }
        true
    }

    /// How fast the motors run: 1 is the robot as it is; more makes its movements and the
    /// spinner's run-up that many times faster, which no real robot does (a comfort option of
    /// the host, off by default). A spinning gyro slows down as ever. Kept between 1 and 8.
    pub fn set_speed(&mut self, speed: f64) {
        self.speed = if speed.is_finite() {
            speed.clamp(1.0, 8.0)
        } else {
            1.0
        };
    }

    /// The motors' speed ([`Self::set_speed`]).
    #[must_use]
    pub const fn speed(&self) -> f64 {
        self.speed
    }

    /// The player's hand, without choosing: the first fallen gyro goes back on the first of
    /// the two holders that takes it; the first fallen block on the first empty column.
    /// Whether something was put back.
    pub fn put_fallen_back(&mut self) -> bool {
        match &self.accessory {
            Accessory::None => false,
            Accessory::Gyros { gyros, .. } => {
                let Some(index) = gyros.iter().position(|gyro| gyro.toppled) else {
                    return false;
                };
                (TRAY_A_COLUMN + 1..COLUMNS).any(|column| self.put_gyro_back(index, column))
            }
            Accessory::Blocks {
                stacks, toppled, ..
            } => {
                let (Some(&block), Some(column)) =
                    (toppled.first(), stacks.iter().position(Vec::is_empty))
                else {
                    return false;
                };
                self.put_block_back(block, column)
            }
        }
    }

    /// The robot's state as numbers, for the host's savestates ([`Self::load`] reads them
    /// back): what it is doing, where its body is, its LED, then what stands around it. The
    /// motors' speed is the host's option and is not part of it.
    #[must_use]
    pub fn save(&self) -> Vec<f64> {
        let mut out = vec![
            place_of(&ACTIONS, &self.action),
            self.height,
            self.rotation,
            self.arms,
            f64::from(self.target),
            flag(self.reset_reached_right),
            place_of(&LEDS, &self.led),
            flag(self.led_on),
            self.blink_phase,
            self.since_blink_command,
        ];
        match &self.accessory {
            Accessory::None => {}
            Accessory::Gyros { gyros, held } => {
                for gyro in gyros {
                    out.extend([flag(gyro.toppled), count(gyro.column), gyro.spin]);
                }
                out.push(held.map_or(-1.0, count));
            }
            Accessory::Blocks {
                stacks,
                held,
                toppled,
            } => {
                for list in stacks.iter().chain([held, toppled]) {
                    out.push(count(list.len()));
                    out.extend(list.iter().map(|block| place_of(&BLOCKS, block)));
                }
            }
        }
        out
    }

    /// Puts the robot as [`Self::save`] wrote it. Refused, the robot left as it is, when the
    /// numbers are not those of a robot with the same set around it.
    pub fn load(&mut self, values: &[f64]) -> bool {
        let mut values = values.iter().copied();
        let mut next = || values.next().filter(|value| value.is_finite());
        let Some(robot) = self.loaded(&mut next) else {
            return false;
        };
        if values.next().is_some() {
            return false;
        }
        *self = robot;
        true
    }

    /// The robot [`Self::load`] reads, with this one's set and speed.
    fn loaded(&self, next: &mut impl FnMut() -> Option<f64>) -> Option<Self> {
        let mut robot = self.clone();
        robot.action = *ACTIONS.get(place(next()?, ACTIONS.len())?)?;
        robot.height = next()?.clamp(0.0, f64::from(TOP_HEIGHT));
        robot.rotation = next()?.clamp(-2.0, 2.0);
        robot.arms = next()?.clamp(0.0, 1.0);
        robot.target = whole(next()?)?;
        robot.reset_reached_right = next()? > 0.5;
        robot.led = *LEDS.get(place(next()?, LEDS.len())?)?;
        robot.led_on = next()? > 0.5;
        robot.blink_phase = next()?;
        robot.since_blink_command = next()?;
        match &mut robot.accessory {
            Accessory::None => {}
            Accessory::Gyros { gyros, held } => {
                for gyro in gyros.iter_mut() {
                    *gyro = Gyro {
                        toppled: next()? > 0.5,
                        column: place(next()?, COLUMNS)?,
                        spin: next()?.clamp(0.0, MAX_SPIN_SECONDS),
                    };
                }
                let holder = next()?;
                *held = if holder < -0.5 {
                    None
                } else {
                    Some(place(holder, 2)?)
                };
            }
            Accessory::Blocks {
                stacks,
                held,
                toppled,
            } => {
                let mut total = 0;
                for list in stacks.iter_mut().chain([held, toppled]) {
                    list.clear();
                    for _ in 0..place(next()?, BLOCKS.len() + 1)? {
                        list.push(*BLOCKS.get(place(next()?, BLOCKS.len())?)?);
                    }
                    total += list.len();
                }
                if total != BLOCKS.len() {
                    return None;
                }
            }
        }
        Some(robot)
    }

    /// Lets `seconds` go by.
    pub fn tick(&mut self, seconds: f64) {
        let motors = seconds * self.speed;
        let vertical = motors / VERTICAL_SECONDS;
        let rotation = motors / ROTATION_SECONDS;
        let arms = motors / ARMS_SECONDS;
        match self.action {
            Action::Waiting => {}
            Action::Resetting => self.tick_reset(vertical, rotation, arms),
            Action::MovingUp => {
                self.height = (self.height + vertical).min(f64::from(self.target));
                if self.height >= f64::from(self.target) {
                    self.action = Action::Waiting;
                }
            }
            Action::MovingDown => {
                self.height = (self.height - vertical).max(f64::from(self.target));
                if self.height <= f64::from(self.target) {
                    self.action = Action::Waiting;
                }
            }
            Action::RotatingLeft => {
                self.rotation = (self.rotation - rotation).max(f64::from(self.target));
                if self.rotation <= f64::from(self.target) {
                    self.topple_on_rotation();
                    self.action = Action::Waiting;
                }
            }
            Action::RotatingRight => {
                self.rotation = (self.rotation + rotation).min(f64::from(self.target));
                if self.rotation >= f64::from(self.target) {
                    self.topple_on_rotation();
                    self.action = Action::Waiting;
                }
            }
            Action::ClosingArms => self.tick_close(arms),
            Action::OpeningArms => self.tick_open(arms),
        }
        self.tick_led(seconds);
        self.tick_gyros(seconds);
    }

    /// The player's hand: stands toppled gyro `index` up again in `column`. Refused when the
    /// gyro has not fallen, or when the other gyro or the arms are in the way.
    pub fn put_gyro_back(&mut self, index: usize, column: usize) -> bool {
        let (column_now, height_now, arms) = (self.column(), self.height_step(), self.arms);
        let Accessory::Gyros { gyros, held } = &mut self.accessory else {
            return false;
        };
        if index >= 2 || column >= COLUMNS || !gyros[index].toppled {
            return false;
        }
        let other = gyros[1 - index];
        let other_there = !other.toppled && other.column == column && *held != Some(1 - index);
        let reach = if held.is_some() { 3 } else { 0 };
        let arms_there =
            column_now == column && arms <= 0.1 && height_now <= rest_height(column) + reach;
        if other_there || arms_there {
            return false;
        }
        gyros[index] = Gyro {
            toppled: false,
            column,
            spin: 0.0,
        };
        true
    }

    /// The player's hand: puts toppled `block` on top of `column`. Refused when that block has
    /// not fallen.
    pub fn put_block_back(&mut self, block: Block, column: usize) -> bool {
        let Accessory::Blocks {
            stacks, toppled, ..
        } = &mut self.accessory
        else {
            return false;
        };
        let Some(position) = toppled.iter().position(|&fallen| fallen == block) else {
            return false;
        };
        if column >= COLUMNS {
            return false;
        }
        toppled.remove(position);
        stacks[column].push(block);
        true
    }

    fn column(&self) -> usize {
        usize::try_from(round(self.rotation) + 2)
            .unwrap_or(0)
            .min(COLUMNS - 1)
    }

    fn height_step(&self) -> i32 {
        round(self.height)
    }

    fn holds_something(&self) -> bool {
        match &self.accessory {
            Accessory::None => false,
            Accessory::Gyros { held, .. } => held.is_some(),
            Accessory::Blocks { held, .. } => !held.is_empty(),
        }
    }

    /// The height gyro `index` is at: the arms' when held, its stand's otherwise, none when it
    /// has fallen.
    fn gyro_height(&self, index: usize, gyros: &[Gyro; 2], held: Option<usize>) -> Option<i32> {
        if held == Some(index) {
            Some(self.height_step())
        } else if gyros[index].toppled {
            None
        } else {
            Some(rest_height(gyros[index].column))
        }
    }

    fn start_down(&mut self, target: i32) {
        let (column, height_now, arms) = (self.column(), self.height_step(), self.arms);
        let reached = match &self.accessory {
            Accessory::None => Some(target),
            Accessory::Gyros { gyros, held } => {
                // Holding a gyro needs four more heights of clearance.
                let top = rest_height(column);
                let clearance = if held.is_some() { 4 } else { 0 };
                let blocked = target < top + clearance
                    && (0..2).any(|index| {
                        !gyros[index].toppled
                            && gyros[index].column == column
                            && *held != Some(index)
                    });
                // Robert's stated inaccuracy, kept until the real outcome is known: the arms
                // never go below a stand's top (height 0, or 2 over the spinner).
                (!blocked && target >= top).then_some(target)
            }
            Accessory::Blocks { stacks, .. } => {
                let free = |height: i32| {
                    usize::try_from(height).is_ok_and(|height| stacks[column].len() <= height)
                };
                // Open arms pass around a stack; closed ones stop on it, one height short when
                // that is enough.
                if arms >= 1.0 || free(target) {
                    Some(target)
                } else {
                    (target + 1 < height_now && free(target + 1)).then_some(target + 1)
                }
            }
        };
        if let Some(target) = reached {
            self.target = target;
            self.action = Action::MovingDown;
        }
    }

    fn start_rotation(&mut self, target: i32, action: Action) {
        let (height_now, column) = (self.height_step(), self.column());
        let holding = self.holds_something();
        let allowed = match &self.accessory {
            Accessory::None => true,
            Accessory::Gyros { .. } => {
                // Not with a gyro held low, and never into the spinner from below it.
                let low = holding && height_now <= rest_height(column) + 1;
                let under_spinner = target == -2 && self.height < if holding { 5.0 } else { 3.0 };
                !low && !under_spinner
            }
            Accessory::Blocks { .. } => !(holding && height_now == 0),
        };
        if !allowed || target == round(self.rotation) {
            return;
        }
        self.topple_on_rotation();
        self.target = target;
        self.action = action;
    }

    fn tick_reset(&mut self, vertical: f64, rotation: f64, arms: f64) {
        self.height = (self.height + vertical).min(5.0);
        self.arms = (self.arms + arms).min(1.0);
        if !self.reset_reached_right {
            self.rotation = (self.rotation + rotation).min(2.0);
            self.reset_reached_right = self.rotation >= 2.0;
        } else if self.rotation > 0.0 {
            self.rotation = (self.rotation - rotation).max(0.0);
        }
        if self.reset_reached_right && self.height >= 5.0 && self.rotation <= 0.0 {
            self.action = Action::Waiting;
        }
    }

    fn tick_close(&mut self, step: f64) {
        self.arms = (self.arms - step).max(0.0);
        let (column, height_now) = (self.column(), self.height_step());
        let arms = self.arms;
        let mut gripped = None;
        match &mut self.accessory {
            Accessory::None => {}
            Accessory::Gyros { gyros, held } => {
                if arms <= GYRO_GRIP {
                    let found = (0..2).find(|&index| {
                        !gyros[index].toppled
                            && gyros[index].column == column
                            && rest_height(column) == height_now
                    });
                    if found.is_some() {
                        *held = found;
                        gripped = Some(GYRO_GRIP);
                    }
                }
            }
            Accessory::Blocks { stacks, held, .. } => {
                let from = usize::try_from(height_now).unwrap_or(0);
                if arms <= BLOCK_GRIP && stacks[column].len() > from {
                    // The gripped block and everything stacked on it come along.
                    held.extend(stacks[column].drain(from..));
                    gripped = Some(BLOCK_GRIP);
                }
            }
        }
        if let Some(grip) = gripped {
            self.arms = grip;
            self.action = Action::Waiting;
        } else if self.arms <= 0.0 {
            self.action = Action::Waiting;
        }
    }

    fn tick_open(&mut self, step: f64) {
        self.arms = (self.arms + step).min(1.0);
        let column = self.column();
        let arms = self.arms;
        match &mut self.accessory {
            Accessory::None => {}
            Accessory::Gyros { gyros, held } => {
                if let Some(index) = held.filter(|_| arms > 0.1) {
                    // Let go: the gyro stands where it is released, or falls on the other one.
                    gyros[index].column = column;
                    let other = gyros[1 - index];
                    if !other.toppled && other.column == column {
                        gyros[index].toppled = true;
                    }
                    *held = None;
                }
            }
            Accessory::Blocks { stacks, held, .. } => {
                if arms > BLOCK_GRIP {
                    // Let go: the held stack drops onto whatever is below.
                    stacks[column].append(held);
                }
            }
        }
        if self.arms >= 1.0 {
            self.action = Action::Waiting;
        }
    }

    /// What the arms, and what they hold, knock over in the column they are in: called when a
    /// rotation leaves a column and when it arrives in one.
    fn topple_on_rotation(&mut self) {
        let (column, height_now) = (self.column(), self.height_step());
        match &mut self.accessory {
            Accessory::None => {}
            Accessory::Gyros { gyros, held } => {
                let reach = if held.is_some() { 3 } else { 0 };
                for (index, gyro) in gyros.iter_mut().enumerate() {
                    if *held != Some(index)
                        && !gyro.toppled
                        && gyro.column == column
                        && height_now <= rest_height(column) + reach
                    {
                        gyro.toppled = true;
                    }
                }
            }
            Accessory::Blocks {
                stacks,
                held,
                toppled,
            } => {
                let level = usize::try_from(height_now).unwrap_or(0);
                // The held stack sweeps the block just below it; the arms sweep the block at
                // their own height. Either way the whole column goes.
                let swept_below = !held.is_empty() && level >= 1 && stacks[column].len() >= level;
                if swept_below || stacks[column].len() > level {
                    toppled.append(&mut stacks[column]);
                }
            }
        }
    }

    fn tick_led(&mut self, seconds: f64) {
        match self.led {
            Led::Off => self.led_on = false,
            Led::Idle => self.led_on = self.action == Action::Waiting,
            Led::Blinking => {
                if self.since_blink_command > BLINK_TIMEOUT_SECONDS {
                    self.led = Led::Off;
                    self.led_on = false;
                    self.blink_phase = 0.0;
                    self.since_blink_command = 0.0;
                    return;
                }
                self.led_on = self.blink_phase < 1.0 / 3.0;
                self.blink_phase = (self.blink_phase + seconds) % 0.5;
                self.since_blink_command += seconds;
            }
        }
    }

    fn tick_gyros(&mut self, seconds: f64) {
        let (column, height) = (self.column(), self.height);
        // The spinner is a motor too.
        let run_up = seconds * self.speed;
        let Accessory::Gyros { gyros, held } = &mut self.accessory else {
            return;
        };
        for (index, gyro) in gyros.iter_mut().enumerate() {
            let is_held = *held == Some(index);
            if is_held {
                gyro.column = column;
            }
            if gyro.toppled {
                gyro.spin = 0.0;
                continue;
            }
            // A held gyro touches its stand only once lowered onto it.
            let on_stand = !is_held || height <= f64::from(rest_height(gyro.column));
            if gyro.column == SPINNER_COLUMN && on_stand {
                gyro.spin = (gyro.spin + MAX_SPIN_SECONDS * run_up / SPIN_UP_SECONDS)
                    .min(MAX_SPIN_SECONDS);
            } else if gyro.column > TRAY_A_COLUMN && on_stand {
                // The two holders stop a gyro at once.
                gyro.spin = 0.0;
            } else {
                gyro.spin = (gyro.spin - seconds).max(0.0);
                let on_tray = gyro.column == TRAY_B_COLUMN || gyro.column == TRAY_A_COLUMN;
                if !is_held && on_tray && gyro.spin <= 0.0 {
                    // A gyro left on a tray falls over when it stops spinning.
                    gyro.toppled = true;
                }
            }
        }
    }
}

/// The height at which a gyro rests in `column`: 3 on the spinner, 1 anywhere else.
const fn rest_height(column: usize) -> i32 {
    if column == SPINNER_COLUMN {
        3
    } else {
        1
    }
}

#[allow(clippy::cast_possible_truncation)] // Heights and rotations stay within -2..=7.
fn round(value: f64) -> i32 {
    value.round() as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One NTSC frame.
    const FRAME: f64 = 1.0 / 60.0988;

    /// Sends `command` and lets the robot finish it; returns the frames it took.
    fn run(robot: &mut Robot, command: Command) -> u32 {
        assert!(robot.start(command), "{command:?} not listened to");
        settle(robot)
    }

    fn settle(robot: &mut Robot) -> u32 {
        let mut frames = 0;
        while robot.action() != Action::Waiting {
            robot.tick(FRAME);
            frames += 1;
            assert!(frames < 10_000, "the robot never stops");
        }
        frames
    }

    fn ready(accessory: Accessory) -> Robot {
        let mut robot = Robot::new(accessory);
        settle(&mut robot);
        robot
    }

    /// The hand without choosing puts a fallen gyro on a free holder, and nothing when none
    /// has fallen; faster motors move the body sooner and leave a gyro's spin alone.
    #[test]
    fn a_fallen_gyro_goes_back_on_a_free_holder_and_the_motors_can_run_faster() {
        let mut robot = Robot::new(Accessory::gyromite());
        assert!(!robot.put_fallen_back());
        if let Accessory::Gyros { gyros, .. } = &mut robot.accessory {
            gyros[0].toppled = true;
        }
        assert!(robot.put_fallen_back());
        let Accessory::Gyros { gyros, .. } = robot.accessory() else {
            panic!("gyros");
        };
        assert!(!gyros[0].toppled);
        assert_ne!(gyros[0].column, gyros[1].column);
        assert!(gyros[0].column > TRAY_A_COLUMN);

        let moved = |speed: f64| {
            let mut robot = Robot::new(Accessory::gyromite());
            robot.set_speed(speed);
            let before = (robot.height(), robot.rotation(), robot.arms());
            robot.tick(0.5);
            let after = (robot.height(), robot.rotation(), robot.arms());
            (after.0 - before.0).abs() + (after.1 - before.1).abs() + (after.2 - before.2).abs()
        };
        assert!(moved(1.0) > 0.0);
        assert!((moved(2.0) - 2.0 * moved(1.0)).abs() < 1e-9);
        let mut robot = Robot::new(Accessory::gyromite());
        robot.set_speed(100.0);
        assert!((robot.speed() - 8.0).abs() < f64::EPSILON);
    }

    /// A robot saved in the middle of a movement comes back exactly, with either set; numbers
    /// that are not a robot's, or another set's, are refused and leave it as it was.
    #[test]
    fn a_saved_robot_comes_back_as_it_was() {
        for accessory in [Accessory::gyromite(), Accessory::stack_up()] {
            let mut robot = Robot::new(accessory.clone());
            robot.tick(1.3);
            if let Accessory::Gyros { gyros, held } = &mut robot.accessory {
                gyros[1].toppled = true;
                gyros[0].spin = 12.5;
                *held = Some(0);
            }
            if let Accessory::Blocks { stacks, toppled, .. } = &mut robot.accessory {
                let block = stacks[2].pop().expect("a block");
                toppled.push(block);
            }
            let saved = robot.save();
            let mut other = Robot::new(accessory);
            assert!(other.load(&saved));
            assert_eq!(robot, other);
            assert_eq!(saved, other.save());

            let before = other.clone();
            assert!(!other.load(&saved[..saved.len() - 1]));
            assert!(!other.load(&[f64::NAN; 4]));
            let mut bad = saved.clone();
            bad[0] = 99.0;
            assert!(!other.load(&bad));
            assert_eq!(before, other);
        }
        let gyros = Robot::new(Accessory::gyromite()).save();
        assert!(!Robot::new(Accessory::stack_up()).load(&gyros));
    }

    #[test]
    fn switching_on_ends_arms_up_open_and_centred() {
        let mut robot = Robot::new(Accessory::None);
        let frames = settle(&mut robot);
        assert_eq!(
            (5.0, 0.0, 1.0),
            (robot.height(), robot.rotation(), robot.arms())
        );
        // Right to the end then back: four rotation steps of two seconds.
        assert!((480..=482).contains(&frames), "{frames} frames");
    }

    #[test]
    fn a_busy_robot_does_not_listen() {
        let mut robot = ready(Accessory::None);
        assert!(robot.start(Command::DownTwo));
        robot.tick(FRAME);
        assert!(!robot.start(Command::UpOne));
        settle(&mut robot);
        assert_eq!(3.0, robot.height());
    }

    #[test]
    fn durations_are_the_ones_stated() {
        let mut robot = ready(Accessory::None);
        let frames = |seconds: f64| (seconds / FRAME).ceil();
        assert_eq!(
            frames(2.0 * VERTICAL_SECONDS),
            f64::from(run(&mut robot, Command::DownTwo))
        );
        assert_eq!(
            frames(ROTATION_SECONDS),
            f64::from(run(&mut robot, Command::Left))
        );
        assert_eq!(
            frames(ARMS_SECONDS),
            f64::from(run(&mut robot, Command::CloseArms))
        );
    }

    /// Takes the gyro of column 3 and carries it at the top to `column`, then down onto it.
    fn carry_gyro_to(robot: &mut Robot, column: i32) {
        run(robot, Command::Right);
        run(robot, Command::DownTwo);
        run(robot, Command::DownTwo);
        run(robot, Command::CloseArms);
        run(robot, Command::UpTwo);
        run(robot, Command::UpTwo);
        for _ in 0..(3 - column) {
            run(robot, Command::Left);
        }
        run(robot, Command::DownTwo);
        if column != 0 {
            run(robot, Command::DownTwo);
        }
    }

    #[test]
    fn a_gyro_held_on_the_a_tray_presses_a() {
        let mut robot = ready(Accessory::gyromite());
        assert_eq!((false, false), robot.buttons());
        carry_gyro_to(&mut robot, 2);
        assert_eq!(1.0, robot.height());
        assert_eq!((true, false), robot.buttons());
        run(&mut robot, Command::UpOne);
        assert_eq!((false, false), robot.buttons());
    }

    #[test]
    fn a_gyro_left_on_a_tray_without_spin_falls_and_releases_the_button() {
        let mut robot = ready(Accessory::gyromite());
        carry_gyro_to(&mut robot, 1);
        assert_eq!((false, true), robot.buttons());
        run(&mut robot, Command::OpenArms);
        assert_eq!((false, false), robot.buttons());
        let Accessory::Gyros { gyros, held } = robot.accessory() else {
            panic!("gyromite");
        };
        assert!(gyros[0].toppled && held.is_none());
        assert!(robot.put_gyro_back(0, 3));
        assert!(!robot.put_gyro_back(0, 3));
    }

    #[test]
    fn a_spun_gyro_holds_the_button_for_its_spin_then_falls() {
        let mut robot = ready(Accessory::gyromite());
        carry_gyro_to(&mut robot, 0);
        assert_eq!(3.0, robot.height());
        // Ten seconds on the spinner, then to the B tray.
        for _ in 0..601 {
            robot.tick(FRAME);
        }
        run(&mut robot, Command::UpTwo);
        run(&mut robot, Command::Right);
        run(&mut robot, Command::DownTwo);
        run(&mut robot, Command::DownTwo);
        run(&mut robot, Command::OpenArms);
        assert_eq!((false, true), robot.buttons());
        let Accessory::Gyros { gyros, .. } = robot.accessory() else {
            panic!("gyromite");
        };
        let left = gyros[0].spin;
        // Ten seconds of spinner are 137 seconds of spin, less the trip.
        assert!((110.0..137.0).contains(&left), "{left} seconds of spin");
        let mut frames = 0.0;
        while robot.buttons().1 {
            robot.tick(FRAME);
            frames += 1.0;
        }
        assert!((frames * FRAME - left).abs() < 0.05);
    }

    #[test]
    fn stack_up_moves_the_top_block_to_the_next_column() {
        let mut robot = ready(Accessory::stack_up());
        // The stack of five reaches height 4: one down from the top grips the red block.
        run(&mut robot, Command::DownOne);
        run(&mut robot, Command::CloseArms);
        assert_eq!(BLOCK_GRIP, robot.arms());
        run(&mut robot, Command::UpOne);
        run(&mut robot, Command::Right);
        run(&mut robot, Command::DownTwo);
        run(&mut robot, Command::DownTwo);
        run(&mut robot, Command::DownOne);
        run(&mut robot, Command::OpenArms);
        let Accessory::Blocks {
            stacks,
            held,
            toppled,
        } = robot.accessory()
        else {
            panic!("stack-up");
        };
        assert_eq!(vec![Block::Red], stacks[3]);
        assert_eq!(4, stacks[2].len());
        assert!(held.is_empty() && toppled.is_empty());
    }

    #[test]
    fn turning_into_a_stack_knocks_it_over() {
        let mut robot = ready(Accessory::stack_up());
        run(&mut robot, Command::Right);
        run(&mut robot, Command::DownTwo);
        run(&mut robot, Command::Left);
        let Accessory::Blocks {
            stacks, toppled, ..
        } = robot.accessory()
        else {
            panic!("stack-up");
        };
        assert_eq!(0, stacks[2].len());
        assert_eq!(5, toppled.len());
        assert!(robot.put_block_back(Block::Blue, 0));
        assert!(!robot.put_block_back(Block::Blue, 0));
    }
}
