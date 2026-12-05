//! Lot WIIMOTE: a Wii Remote aims a Zapper with its IR camera. The remote here is the real
//! state machine fed with hand-built data reports, behind a minimal pad, so that the whole path
//! is exercised: the camera's points, the tracking, the homography, the calibration, the
//! triggers on the remote's buttons, the persisted settings.

use zax_app::input::zapper_aim::{
    AimFrame, AimTarget, NoRawDevices, ZapperAimer, REMOTE_POINT_SCALE,
};
use zax_app::input::zapper_config::{
    AimMode, GunCalibration, IrLayout, PadRef, ZapperConfig, REMOTE_CALIBRATION,
};
use zax_platform::input::standard_gamepad as pad;
use zax_platform::input::wiimote::device::{collect_active, map, value, Mapped};
use zax_platform::input::wiimote::{report, Remote};
use zax_platform::input::{GamepadDevice, GamepadHub, PadType, PhysicalControl};

/// A Wii Remote pad over the real state machine, without any transport.
struct TestRemote {
    remote: Remote,
    mapped: Mapped,
}

impl TestRemote {
    /// A remote past its start-up, its camera on.
    fn ready() -> Self {
        let mut remote = Remote::new();
        let _ = remote.take_output();
        // The calibration read: nothing usable, the defaults stay.
        let mut reply = [0u8; 22];
        reply[0] = report::IN_READ;
        reply[3] = 0x90;
        remote.feed(&reply);
        remote.feed(&[report::IN_STATUS, 0, 0, 0, 0, 0, 0x80]);
        remote.set_camera(Some(2));
        for _ in 0..5 {
            remote.feed(&[report::IN_ACK, 0, 0, report::OUT_WRITE, 0]);
        }
        Self {
            remote,
            mapped: Mapped::default(),
        }
    }

    /// One data report: the buttons, the accelerometer flat, the four spots in basic mode.
    #[allow(clippy::cast_possible_truncation)] // each byte is masked first
    fn show(&mut self, buttons: u16, spots: [(u16, u16); 4]) {
        let mut data = [0u8; 22];
        data[0] = report::MODE_BUTTONS_ACCEL_IR10_EXT6;
        data[1..3].copy_from_slice(&buttons.to_le_bytes());
        // Held flat: X and Y at zero g, Z at one g (the defaults' 512 and 616).
        data[3] = 0x80;
        data[4] = 0x80;
        data[5] = 0x9a;
        for (group, pair) in spots.chunks(2).enumerate() {
            let at = 6 + group * 5;
            let ((x1, y1), (x2, y2)) = (pair[0], pair[1]);
            data[at] = (x1 & 0xff) as u8;
            data[at + 1] = (y1 & 0xff) as u8;
            data[at + 2] = (((y1 >> 8) & 3) << 6
                | ((x1 >> 8) & 3) << 4
                | ((y2 >> 8) & 3) << 2
                | ((x2 >> 8) & 3)) as u8;
            data[at + 3] = (x2 & 0xff) as u8;
            data[at + 4] = (y2 & 0xff) as u8;
        }
        self.remote.feed(&data);
        self.mapped = map(self.remote.state());
    }
}

impl GamepadDevice for TestRemote {
    fn identity(&self) -> &'static str {
        "Wii Remote"
    }

    fn display_name(&self) -> &'static str {
        "Wii Remote"
    }

    fn is_standard(&self) -> bool {
        true
    }

    fn pad_type(&self) -> PadType {
        PadType::WiiRemote
    }

    fn value(&self, control: PhysicalControl) -> f32 {
        value(&self.mapped, control)
    }

    fn collect_active_controls(&self, controls: &mut Vec<PhysicalControl>) {
        collect_active(&self.mapped, controls);
    }

    fn wii_remote(&self) -> Option<&Remote> {
        Some(&self.remote)
    }
}

struct OneRemote(Vec<Box<dyn GamepadDevice>>);

impl GamepadHub for OneRemote {
    fn devices(&self) -> &[Box<dyn GamepadDevice>] {
        &self.0
    }

    fn devices_mut(&mut self) -> &mut [Box<dyn GamepadDevice>] {
        &mut self.0
    }

    fn poll(&mut self) {}
}

fn frame(hub: &dyn GamepadHub) -> AimFrame<'_> {
    AimFrame {
        size: [1000.0, 800.0],
        window: Some([0.0, 0.0, 1000.0, 800.0]),
        hub,
        player_pads: [Some("Wii Remote"), None],
        keyboard: None,
        pointer: [0.0, 0.0],
        mouse_buttons: 0,
        cut: [0; 4],
        seconds: 1.0 / 60.0,
        hotkey: None,
        hotkey_held: false,
    }
}

fn remote_zapper() -> ZapperConfig {
    let mut config = ZapperConfig::default();
    config.mode = AimMode::WiiRemote;
    config.pad = PadRef::Player(0);
    config.ir_layout = IrLayout::Square;
    // The geometry is checked frame by frame: the aim as it comes.
    config.ir_smoothing = false;
    config
}

fn close(left: [f32; 2], right: [f32; 2], tolerance: f32) -> bool {
    (left[0] - right[0]).hypot(left[1] - right[1]) <= tolerance
}

/// The square's emitters around the camera's centre (512, 384): the remote points at their
/// middle, then to the right of it (the spots move left in the camera).
#[test]
fn the_remote_aims_the_zapper_through_its_camera() {
    let mut remote = TestRemote::ready();
    remote.show(0, [(312, 234), (712, 234), (312, 534), (712, 534)]);
    let hub = OneRemote(vec![Box::new(remote)]);
    let config = remote_zapper();
    let mut aimer = ZapperAimer::default();
    let aim = aimer.sample_with(0, &config, None, &frame(&hub), &mut NoRawDevices);
    let AimTarget::Pointer(point) = aim.target else {
        unreachable!("the remote aims through the window");
    };
    // The middle of the emitters is the middle of the window without a calibration.
    assert!(close(point, [500.0, 400.0], 2.0), "{point:?}");
    assert!(!aim.trigger);

    let mut remote = TestRemote::ready();
    remote.show(
        report::buttons::B,
        [(112, 234), (512, 234), (112, 534), (512, 534)],
    );
    let hub = OneRemote(vec![Box::new(remote)]);
    let aim = aimer.sample_with(0, &config, None, &frame(&hub), &mut NoRawDevices);
    let AimTarget::Pointer(point) = aim.target else {
        unreachable!("the remote aims through the window");
    };
    // The camera's centre is on the right-hand emitters: the right edge of the frame.
    assert!(close(point, [1000.0, 400.0], 2.0), "{point:?}");
    // B is the trigger by default.
    assert!(aim.trigger);
    assert!(hub.0[0].value(PhysicalControl::button(pad::WEST)) > 0.5);
}

/// The calibration screen reads the remote's point; the calibration it makes takes the
/// emitter frame to the screen.
#[test]
fn the_calibration_takes_the_emitters_to_the_screen() {
    let mut remote = TestRemote::ready();
    remote.show(0, [(312, 234), (712, 234), (312, 534), (712, 534)]);
    let hub = OneRemote(vec![Box::new(remote)]);
    let config = remote_zapper();
    let mut aimer = ZapperAimer::default();
    let (point, pulled) = aimer.remote_point(&config, &hub, [Some("Wii Remote"), None]);
    let Some(point) = point else {
        unreachable!("four emitters seen");
    };
    assert!(close(point, [REMOTE_POINT_SCALE / 2.0; 2], 1.0));
    assert!(!pulled);

    // Emitters wider than the screen: the screen's corners were seen at a quarter in.
    let scale = REMOTE_POINT_SCALE;
    let Some(calibration) = GunCalibration::new(
        [
            [0.25 * scale, 0.25 * scale],
            [0.75 * scale, 0.25 * scale],
            [0.75 * scale, 0.75 * scale],
            [0.25 * scale, 0.75 * scale],
        ],
        [0.0, 0.0, 1000.0, 800.0],
    ) else {
        unreachable!("the corners enclose a square");
    };
    let mut remote = TestRemote::ready();
    // Pointing at three quarters across the emitters: the screen's right edge.
    remote.show(0, [(212, 234), (612, 234), (212, 534), (612, 534)]);
    let hub = OneRemote(vec![Box::new(remote)]);
    let aim = aimer.sample_with(
        0,
        &config,
        Some(&calibration),
        &frame(&hub),
        &mut NoRawDevices,
    );
    let AimTarget::Pointer(point) = aim.target else {
        unreachable!("the remote aims through the window");
    };
    assert!(close(point, [1000.0, 400.0], 3.0), "{point:?}");
    assert_eq!(REMOTE_CALIBRATION, config.calibration_key());
}

/// The settings of a remote that aims survive their file; an unknown layout keeps the default.
#[test]
fn the_remote_settings_are_kept() {
    let mut config = remote_zapper();
    config.ir_layout = IrLayout::Diamond;
    config.ir_sensitivity = 4;
    let read = ZapperConfig::read(&config.write());
    assert_eq!(AimMode::WiiRemote, read.mode);
    assert_eq!(IrLayout::Diamond, read.ir_layout);
    assert_eq!(4, read.ir_sensitivity);
    let mut node = config.write();
    node["irLayout"] = "hexagon".into();
    node["irSensitivity"] = 99.into();
    let read = ZapperConfig::read(&node);
    assert_eq!(IrLayout::Square, read.ir_layout);
    assert_eq!(4, read.ir_sensitivity);
}

#[test]
fn the_remote_calibration_is_a_perspective_of_its_four_corners() {
    use zax_app::input::zapper_config::GunCalibration;
    use zax_platform::input::wiimote::aim::Homography;
    // What the remote reports is a perspective view of the screen: uneven corners.
    let screen = [[0.0, 0.0], [1920.0, 0.0], [1920.0, 1080.0], [0.0, 1080.0]];
    let reported = [
        [210.0, 180.0],
        [830.0, 240.0],
        [760.0, 700.0],
        [150.0, 610.0],
    ];
    let (Some(view), Some(calibration)) = (
        Homography::between(screen, reported),
        GunCalibration::new(reported, [0.0, 0.0, 1920.0, 1080.0]),
    ) else {
        unreachable!("four points in general position");
    };
    for target in [
        [960.0, 540.0],
        [300.0, 200.0],
        [1700.0, 950.0],
        [1200.0, 100.0],
    ] {
        let Some(point) = view.map(target) else {
            unreachable!("inside the view");
        };
        let found = calibration.apply_perspective(point);
        assert!(
            (found[0] - target[0]).hypot(found[1] - target[1]) < 0.5,
            "{target:?} found at {found:?}"
        );
    }
    // The bilinear patch is off inside such a shape: the reason for the perspective.
    let Some(middle) = view.map([300.0, 200.0]) else {
        unreachable!("inside the view");
    };
    let patch = calibration.apply(middle);
    assert!((patch[0] - 300.0).hypot(patch[1] - 200.0) > 5.0);
}

/// The placement guide: the square's emitters a third in from each side, above and below; the
/// diamond's at the middle of each edge; and the guide is a fullscreen screen that Escape leaves.
#[test]
fn the_placement_guide_marks_where_the_emitters_go() {
    use zax_app::ui::controls::accessories::emitter_places;
    use zax_app::ui::controls::ControlsModel;
    let square = emitter_places(IrLayout::Square);
    assert_eq!(4, square.len());
    for [across, down] in square {
        assert!((across - 1.0 / 3.0).abs() < 1e-6 || (across - 2.0 / 3.0).abs() < 1e-6);
        assert!(down.abs() < 1e-6 || (down - 1.0).abs() < 1e-6);
    }
    assert_eq!(
        &[[0.5, 0.0], [1.0, 0.5], [0.5, 1.0], [0.0, 0.5]],
        emitter_places(IrLayout::Diamond)
    );
    assert_eq!(1, emitter_places(IrLayout::Bar).len());

    let mut model = ControlsModel::default();
    assert!(!model.fullscreen());
    model.begin_emitter_guide(IrLayout::Diamond);
    assert!(model.fullscreen());
    model.leave_fullscreen();
    assert!(!model.fullscreen());
}

/// One frame of a remote that sees `spots`, through the aimer.
fn sampled(
    aimer: &mut ZapperAimer,
    config: &ZapperConfig,
    spots: [(u16, u16); 4],
) -> zax_app::input::zapper_aim::ZapperAim {
    let mut remote = TestRemote::ready();
    remote.show(0, spots);
    let hub = OneRemote(vec![Box::new(remote)]);
    aimer.sample_with(0, config, None, &frame(&hub), &mut NoRawDevices)
}

/// The camera sees nothing: every spot at the protocol's "none".
const NOTHING: [(u16, u16); 4] = [(1023, 1023); 4];

/// A remote swept out of the screen is away at once (the reload gesture); one whose camera is
/// hidden while it aims at the middle holds its aim a moment first.
#[test]
fn a_remote_that_loses_the_emitters_is_away_from_the_screen() {
    let config = remote_zapper();
    let across = |left: u16| {
        [
            (left, 234),
            (left + 400, 234),
            (left, 534),
            (left + 400, 534),
        ]
    };

    let mut aimer = ZapperAimer::default();
    for left in [312, 212, 112] {
        assert!(!sampled(&mut aimer, &config, across(left)).offscreen);
    }
    assert!(sampled(&mut aimer, &config, NOTHING).offscreen);
    // Back in view: on the screen again.
    assert!(!sampled(&mut aimer, &config, across(312)).offscreen);

    let mut aimer = ZapperAimer::default();
    for _ in 0..3 {
        assert!(!sampled(&mut aimer, &config, across(312)).offscreen);
    }
    for _ in 0..10 {
        assert!(!sampled(&mut aimer, &config, NOTHING).offscreen);
    }
    for _ in 0..15 {
        let _ = sampled(&mut aimer, &config, NOTHING);
    }
    assert!(sampled(&mut aimer, &config, NOTHING).offscreen);
}
