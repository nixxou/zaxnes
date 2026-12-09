//! One Wii Remote, whatever carries its reports (lot WIIMOTE, W1): the start-up it needs (its
//! accelerometer calibration, its extension, its IR camera, its data mode), what it reports, and
//! what the program sets on it (lights, rumble, camera). A plain state machine: the transport
//! feeds it the input reports, takes the output reports it queues, and gives it the time.

use std::collections::VecDeque;

use super::extension::{self, Classic, Kind, Nunchuk, NunchukCalibration};
use super::ir::{self, Point};
use super::report::{self, Space};

/// How long a write or a read may wait for its answer before the next step goes on, in seconds.
const ANSWER_TIMEOUT: f32 = 0.5;

/// The EEPROM address of the remote's accelerometer calibration (10 bytes).
const EEPROM_ACCEL_CALIBRATION: u32 = 0x0016;

/// What the remote's accelerometer reads at zero g and at one g, 10 bits, X Y Z.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AccelCalibration {
    /// At zero g.
    pub zero: [u16; 3],
    /// At one g.
    pub one_g: [u16; 3],
}

impl Default for AccelCalibration {
    /// Typical values, until the remote's own are read.
    fn default() -> Self {
        Self {
            zero: [512, 512, 512],
            one_g: [616, 616, 616],
        }
    }
}

impl AccelCalibration {
    /// The calibration of the 10 EEPROM bytes at 0x16; the defaults when they make no sense.
    #[must_use]
    pub fn parse(bytes: &[u8]) -> Self {
        let [x0, y0, z0, low0, x1, y1, z1, low1, ..] = bytes else {
            return Self::default();
        };
        let ten = |high: u8, low: u8, shift: u8| {
            (u16::from(high) << 2) | u16::from((low >> shift) & 0x03)
        };
        let calibration = Self {
            zero: [ten(*x0, *low0, 4), ten(*y0, *low0, 2), ten(*z0, *low0, 0)],
            one_g: [ten(*x1, *low1, 4), ten(*y1, *low1, 2), ten(*z1, *low1, 0)],
        };
        if calibration
            .zero
            .iter()
            .zip(calibration.one_g)
            .any(|(zero, one)| one <= *zero)
        {
            return Self::default();
        }
        calibration
    }

    /// `raw` in g, each axis by its own zero and one-g values.
    #[must_use]
    pub fn to_g(&self, raw: [u16; 3]) -> [f32; 3] {
        std::array::from_fn(|axis| {
            let span = f32::from(self.one_g[axis]) - f32::from(self.zero[axis]);
            (f32::from(raw[axis]) - f32::from(self.zero[axis])) / span
        })
    }
}

/// The plugged extension and what it reports.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtensionState {
    /// Being started and identified.
    Starting,
    /// The Nunchuk, its calibration and its data.
    Nunchuk(NunchukCalibration, Nunchuk),
    /// A Classic Controller (or Pro) and its data.
    Classic(Kind, Classic),
    /// An extension the program does not read (a `MotionPlus`, an unknown one).
    Other(Kind),
}

/// What the remote reports, as of the last input report.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct RemoteState {
    /// The core buttons held, [`report::buttons`].
    pub buttons: u16,
    /// The accelerometer, raw 10 bits, X Y Z.
    pub accelerometer: [u16; 3],
    /// The accelerometer in g, by the remote's calibration.
    pub acceleration: [f32; 3],
    /// The IR spots the camera sees.
    pub ir: [Option<Point>; 4],
    /// The extension, if one is plugged.
    pub extension: Option<ExtensionState>,
    /// The battery level, 0 to 1, once a status was read.
    pub battery: Option<f32>,
    /// Whether the battery is nearly empty.
    pub battery_low: bool,
}

/// What a queued step waits for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Purpose {
    AccelCalibration,
    ExtensionId,
    ExtensionCalibration,
}

/// One step of the remote's start-up or of a change.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Step {
    /// An output report sent at once.
    Send(Vec<u8>),
    /// A write, acknowledged before the next step.
    Write(Space, u32, Vec<u8>),
    /// A read, answered before the next step.
    Read(Space, u32, u16, Purpose),
    /// The data mode, chosen when the step comes (the camera and the extension decide it).
    ReportMode,
}

/// What the step in progress waits for.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Waiting {
    Ack { report: u8, left: f32 },
    Read { purpose: Purpose, left: f32 },
}

/// One Wii Remote.
#[derive(Debug, Clone)]
pub struct Remote {
    state: RemoteState,
    calibration: AccelCalibration,
    steps: VecDeque<Step>,
    waiting: Option<Waiting>,
    outbox: Vec<Vec<u8>>,
    leds: u8,
    rumble: bool,
    /// Whether the IR camera is wanted, and its sensitivity level.
    camera: Option<usize>,
    /// Whether the camera is on now (its start-up was sent).
    camera_on: bool,
    /// The extension flag of the last status.
    extension_plugged: bool,
    /// The steps that got no answer in time, for the interface.
    timeouts: u32,
    /// Seconds since the last status asked: the battery level is read again now and then.
    since_status: f32,
}

/// How often the status is asked again, for the battery level the interface shows (owner
/// request, 2026-12-09). The data reports stop until the mode is sent back, a few milliseconds
/// in which the buttons keep their last state.
pub const STATUS_PERIOD: f32 = 300.0;

impl Default for Remote {
    fn default() -> Self {
        Self::new()
    }
}

impl Remote {
    /// A remote just connected: its start-up is queued (status, calibration, data mode).
    #[must_use]
    pub fn new() -> Self {
        let mut remote = Self {
            state: RemoteState::default(),
            calibration: AccelCalibration::default(),
            steps: VecDeque::new(),
            waiting: None,
            outbox: Vec::new(),
            leds: 0,
            rumble: false,
            camera: None,
            camera_on: false,
            extension_plugged: false,
            timeouts: 0,
            since_status: 0.0,
        };
        remote.steps.push_back(Step::Send(report::leds(0)));
        remote.steps.push_back(Step::Read(
            Space::Eeprom,
            EEPROM_ACCEL_CALIBRATION,
            10,
            Purpose::AccelCalibration,
        ));
        remote.steps.push_back(Step::Send(report::status_request()));
        remote.advance();
        remote
    }

    /// What the remote reports.
    #[must_use]
    pub const fn state(&self) -> &RemoteState {
        &self.state
    }

    /// The accelerometer calibration in use.
    #[must_use]
    pub const fn calibration(&self) -> &AccelCalibration {
        &self.calibration
    }

    /// How many steps got no answer in time since the start.
    #[must_use]
    pub const fn timeouts(&self) -> u32 {
        self.timeouts
    }

    /// Whether the start-up and the changes asked are all done.
    #[must_use]
    pub fn is_ready(&self) -> bool {
        self.waiting.is_none() && self.steps.is_empty()
    }

    /// The output reports to send now, in order, rumble bit set.
    pub fn take_output(&mut self) -> Vec<Vec<u8>> {
        let mut out = std::mem::take(&mut self.outbox);
        for report in &mut out {
            report::with_rumble(report, self.rumble);
        }
        out
    }

    /// Lights the player lights `lights` (bit 0 the first).
    pub fn set_leds(&mut self, lights: u8) {
        let lights = lights & 0x0f;
        if self.leds != lights {
            self.leds = lights;
            self.outbox.push(report::leds(lights));
        }
    }

    /// The rumble on or off.
    pub fn set_rumble(&mut self, on: bool) {
        if self.rumble != on {
            self.rumble = on;
            self.outbox.push(report::rumble());
        }
    }

    /// The IR camera wanted at the sensitivity `level` (0 to 4), or off.
    pub fn set_camera(&mut self, level: Option<usize>) {
        if self.camera == level {
            return;
        }
        self.camera = level;
        if let Some(level) = level {
            for step in ir::start_up(level, ir::MODE_BASIC) {
                self.steps.push_back(camera_step(step));
            }
            self.camera_on = true;
        } else {
            for step in ir::shut_down() {
                self.steps.push_back(camera_step(step));
            }
            self.camera_on = false;
            self.state.ir = [None; 4];
        }
        self.steps.push_back(Step::ReportMode);
        self.advance();
    }

    /// Advances the waits by `seconds`: a step without an answer in time is given up.
    pub fn tick(&mut self, seconds: f32) {
        self.since_status += seconds;
        if self.since_status >= STATUS_PERIOD && self.is_ready() {
            self.since_status = 0.0;
            self.steps.push_back(Step::Send(report::status_request()));
            self.advance();
        }
        let expired = match &mut self.waiting {
            Some(Waiting::Ack { left, .. } | Waiting::Read { left, .. }) => {
                *left -= seconds;
                *left <= 0.0
            }
            None => false,
        };
        if expired {
            self.timeouts += 1;
            if let Some(Waiting::Read {
                purpose: Purpose::ExtensionId | Purpose::ExtensionCalibration,
                ..
            }) = self.waiting
            {
                // The extension did not answer: it is left as unknown.
                self.state.extension = Some(ExtensionState::Other(Kind::Unknown([0; 6])));
            }
            self.waiting = None;
            self.advance();
        }
    }

    /// One input report from the remote, report id first.
    pub fn feed(&mut self, input: &[u8]) {
        let Some(&id) = input.first() else {
            return;
        };
        if input.len() >= 3 {
            self.state.buttons = report::core_buttons(input);
        }
        match id {
            report::IN_STATUS => self.on_status(input),
            report::IN_READ => self.on_read(input),
            report::IN_ACK => {
                if let Some((answered, _)) = report::ack(input) {
                    if matches!(self.waiting, Some(Waiting::Ack { report, .. }) if report == answered)
                    {
                        self.waiting = None;
                    }
                }
            }
            _ => self.on_data(id, input),
        }
        self.advance();
    }

    fn on_status(&mut self, input: &[u8]) {
        let Some(status) = report::status(input) else {
            return;
        };
        // About 200 with new batteries.
        self.state.battery = Some((f32::from(status.battery) / 200.0).min(1.0));
        self.state.battery_low = status.battery_low;
        if status.extension != self.extension_plugged {
            self.extension_plugged = status.extension;
            if status.extension {
                self.state.extension = Some(ExtensionState::Starting);
                self.steps.extend([
                    Step::Write(Space::Registers, extension::REG_INIT_1, vec![0x55]),
                    Step::Write(Space::Registers, extension::REG_INIT_2, vec![0x00]),
                    Step::Read(Space::Registers, extension::REG_ID, 6, Purpose::ExtensionId),
                ]);
            } else {
                self.state.extension = None;
            }
        }
        // A status stops the data reports: the mode is sent again (WiiBrew).
        self.steps.push_back(Step::ReportMode);
    }

    fn on_read(&mut self, input: &[u8]) {
        let Some(reply) = report::read_reply(input) else {
            return;
        };
        let Some(Waiting::Read { purpose, .. }) = self.waiting else {
            return;
        };
        self.waiting = None;
        let ok = reply.error == 0;
        match purpose {
            Purpose::AccelCalibration => {
                if ok {
                    self.calibration = AccelCalibration::parse(&reply.data);
                }
            }
            Purpose::ExtensionId => {
                let kind = <[u8; 6]>::try_from(reply.data.as_slice())
                    .ok()
                    .filter(|_| ok)
                    .map_or(Kind::Unknown([0; 6]), extension::identify);
                self.state.extension = Some(match kind {
                    Kind::Nunchuk => {
                        self.steps.push_front(Step::Read(
                            Space::Registers,
                            extension::REG_CALIBRATION,
                            16,
                            Purpose::ExtensionCalibration,
                        ));
                        ExtensionState::Nunchuk(NunchukCalibration::default(), Nunchuk::default())
                    }
                    Kind::Classic | Kind::ClassicPro => {
                        ExtensionState::Classic(kind, Classic::default())
                    }
                    other => ExtensionState::Other(other),
                });
            }
            Purpose::ExtensionCalibration => {
                if let Some(ExtensionState::Nunchuk(calibration, _)) = &mut self.state.extension {
                    if ok {
                        *calibration = NunchukCalibration::parse(&reply.data);
                    }
                }
            }
        }
    }

    fn on_data(&mut self, id: u8, input: &[u8]) {
        let Some(layout) = report::layout(id) else {
            return;
        };
        if layout.accelerometer {
            if let Some(raw) = report::accelerometer(input) {
                self.state.accelerometer = raw;
                self.state.acceleration = self.calibration.to_g(raw);
            }
        }
        if let Some(bytes) = layout.ir.and_then(|at| report::slice(input, at)) {
            self.state.ir = if !self.camera_on {
                [None; 4]
            } else if bytes.len() >= 12 {
                ir::extended_points(bytes)
            } else {
                ir::basic_points(bytes)
            };
        }
        if let Some(bytes) = layout.extension.and_then(|at| report::slice(input, at)) {
            match &mut self.state.extension {
                Some(ExtensionState::Nunchuk(_, data)) => {
                    if let Some(read) = extension::nunchuk(bytes) {
                        *data = read;
                    }
                }
                Some(ExtensionState::Classic(_, data)) => {
                    if let Some(read) = extension::classic(bytes) {
                        *data = read;
                    }
                }
                _ => {}
            }
        }
    }

    /// Sends the queued steps until one waits for an answer.
    fn advance(&mut self) {
        while self.waiting.is_none() {
            let Some(step) = self.steps.pop_front() else {
                return;
            };
            match step {
                Step::Send(output) => self.outbox.push(output),
                Step::ReportMode => {
                    // Several changes may each ask for it: the last one is enough.
                    if self.steps.contains(&Step::ReportMode) {
                        continue;
                    }
                    let mode = if self.camera_on {
                        report::MODE_BUTTONS_ACCEL_IR10_EXT6
                    } else {
                        report::MODE_BUTTONS_ACCEL_EXT16
                    };
                    self.outbox.push(report::report_mode(mode));
                }
                Step::Write(space, address, data) => {
                    self.outbox.push(report::write(space, address, &data));
                    self.waiting = Some(Waiting::Ack {
                        report: report::OUT_WRITE,
                        left: ANSWER_TIMEOUT,
                    });
                }
                Step::Read(space, address, size, purpose) => {
                    self.outbox.push(report::read(space, address, size));
                    self.waiting = Some(Waiting::Read {
                        purpose,
                        left: ANSWER_TIMEOUT,
                    });
                }
            }
        }
    }
}

fn camera_step(step: ir::Step) -> Step {
    match step {
        ir::Step::Send(output) => Step::Send(output),
        ir::Step::Write(address, data) => Step::Write(Space::Registers, address, data),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ack_of(id: u8) -> Vec<u8> {
        vec![report::IN_ACK, 0, 0, id, 0]
    }

    fn read_reply(address: u16, data: &[u8]) -> Vec<u8> {
        let mut reply = vec![0u8; 22];
        reply[0] = report::IN_READ;
        reply[3] = u8::try_from((data.len() - 1) << 4).unwrap_or(0xf0);
        reply[4..6].copy_from_slice(&address.to_be_bytes());
        reply[6..6 + data.len()].copy_from_slice(data);
        reply
    }

    fn ids(out: &[Vec<u8>]) -> Vec<u8> {
        out.iter().map(|report| report[0]).collect()
    }

    #[test]
    fn the_start_up_reads_the_calibration_then_asks_the_status() {
        let mut remote = Remote::new();
        assert_eq!(
            ids(&remote.take_output()),
            vec![report::OUT_LEDS, report::OUT_READ]
        );
        remote.feed(&read_reply(
            0x16,
            &[0x80, 0x80, 0x80, 0x00, 0x9a, 0x9a, 0x9a, 0x00, 0, 0],
        ));
        assert_eq!(remote.calibration().one_g, [0x268, 0x268, 0x268]);
        assert_eq!(ids(&remote.take_output()), vec![report::OUT_STATUS]);
        // Status: no extension; the data mode follows.
        remote.feed(&[report::IN_STATUS, 0, 0, 0x00, 0, 0, 0xc8]);
        let out = remote.take_output();
        assert_eq!(ids(&out), vec![report::OUT_REPORT_MODE]);
        assert_eq!(out[0][2], report::MODE_BUTTONS_ACCEL_EXT16);
        assert!(remote.is_ready());
        assert_eq!(remote.state().battery, Some(1.0));
    }

    #[test]
    fn the_status_is_asked_again_now_and_then_for_the_battery() {
        let mut remote = Remote::new();
        remote.take_output();
        remote.feed(&read_reply(0x16, &[0; 10]));
        remote.take_output();
        remote.feed(&[report::IN_STATUS, 0, 0, 0x00, 0, 0, 0xc8]);
        remote.take_output();
        assert!(remote.is_ready());
        remote.tick(STATUS_PERIOD - 1.0);
        assert!(remote.take_output().is_empty());
        remote.tick(1.0);
        assert_eq!(ids(&remote.take_output()), vec![report::OUT_STATUS]);
        // Half empty now; the data mode is sent back.
        remote.feed(&[report::IN_STATUS, 0, 0, 0x00, 0, 0, 0x64]);
        assert_eq!(ids(&remote.take_output()), vec![report::OUT_REPORT_MODE]);
        assert_eq!(remote.state().battery, Some(0.5));
    }

    #[test]
    fn a_nunchuk_is_started_identified_and_read() {
        let mut remote = Remote::new();
        remote.take_output();
        remote.feed(&read_reply(0x16, &[0; 10]));
        remote.take_output();
        remote.feed(&[report::IN_STATUS, 0, 0, 0x02, 0, 0, 0x80]);
        assert_eq!(ids(&remote.take_output()), vec![report::OUT_WRITE]);
        remote.feed(&ack_of(report::OUT_WRITE));
        assert_eq!(ids(&remote.take_output()), vec![report::OUT_WRITE]);
        remote.feed(&ack_of(report::OUT_WRITE));
        assert_eq!(ids(&remote.take_output()), vec![report::OUT_READ]);
        remote.feed(&read_reply(0xfa, &[0, 0, 0xa4, 0x20, 0, 0]));
        assert_eq!(ids(&remote.take_output()), vec![report::OUT_READ]);
        let mut block = [0u8; 16];
        block[..14].copy_from_slice(&[
            0x80, 0x80, 0x80, 0, 0xb3, 0xb3, 0xb3, 0, 0xe0, 0x20, 0x80, 0xe0, 0x20, 0x80,
        ]);
        remote.feed(&read_reply(0x20, &block));
        assert_eq!(ids(&remote.take_output()), vec![report::OUT_REPORT_MODE]);
        // A data report with the Nunchuk's C held.
        let mut data = [0u8; 22];
        data[0] = 0x35;
        data[6..12].copy_from_slice(&[0x80, 0x80, 0x80, 0x80, 0x80, 0b1111_1101]);
        remote.feed(&data);
        let Some(ExtensionState::Nunchuk(calibration, nunchuk)) = remote.state().extension else {
            unreachable!("a Nunchuk was identified");
        };
        assert_eq!(calibration.one_g, [0x2cc, 0x2cc, 0x2cc]);
        assert!(nunchuk.c && !nunchuk.z);
    }

    #[test]
    fn the_camera_starts_and_its_points_are_read() {
        let mut remote = Remote::new();
        remote.take_output();
        remote.feed(&read_reply(0x16, &[0; 10]));
        remote.feed(&[report::IN_STATUS, 0, 0, 0, 0, 0, 0x80]);
        remote.take_output();
        remote.set_camera(Some(ir::DEFAULT_SENSITIVITY));
        let out = remote.take_output();
        assert_eq!(
            ids(&out),
            vec![
                report::OUT_IR_ENABLE,
                report::OUT_IR_ENABLE_2,
                report::OUT_WRITE
            ]
        );
        for _ in 0..5 {
            remote.feed(&ack_of(report::OUT_WRITE));
        }
        let out = remote.take_output();
        assert_eq!(
            out.last().map(|report| report[2]),
            Some(report::MODE_BUTTONS_ACCEL_IR10_EXT6)
        );
        let mut data = [0u8; 22];
        data[0] = 0x37;
        data[6..16].copy_from_slice(&[
            0x23,
            0x34,
            0b1001_0111,
            0x45,
            0x56,
            0xff,
            0xff,
            0xff,
            0xff,
            0xff,
        ]);
        remote.feed(&data);
        assert_eq!(remote.state().ir[0], Some(Point { x: 0x123, y: 0x234 }));
        assert_eq!(remote.state().ir[2], None);
    }

    #[test]
    fn a_step_without_answer_is_given_up_and_rumble_rides_every_report() {
        let mut remote = Remote::new();
        remote.take_output();
        remote.tick(1.0);
        assert_eq!(remote.timeouts(), 1);
        assert_eq!(ids(&remote.take_output()), vec![report::OUT_STATUS]);
        remote.set_rumble(true);
        remote.set_leds(0b0001);
        let out = remote.take_output();
        assert!(out.iter().all(|report| report[1] & 1 == 1));
        assert_eq!(out[1][1], 0x11);
    }
}
