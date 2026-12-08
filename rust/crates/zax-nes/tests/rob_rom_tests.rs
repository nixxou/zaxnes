//! R.O.B. against the real games (lot ROB): the robot of `zax_nes::rob` in front of the picture
//! our core draws. Needs `ZAXNES_ROB_ROMS`, a folder holding `gyromite.nes` (Gyromite ~ Gyro
//! [World][!]); without it the tests say so and pass.

#![allow(clippy::unwrap_used, clippy::print_stderr)]

use zax_nes::rob::{Accessory, Action, Command, Rob};
use zax_nes::NesCore;

const FRAME: f64 = 1.0 / 60.0988;
const START: u16 = 0x08;
const SELECT: u16 = 0x04;
const UP: u16 = 0x10;
const DOWN: u16 = 0x20;
const LEFT: u16 = 0x40;
const RIGHT: u16 = 0x80;
const B: u16 = 0x02;

struct Bench {
    core: NesCore,
    rob: Rob,
    frame: u32,
    /// Whether the trays reach pad 2 (a robot with its trays unplugged otherwise).
    trays: bool,
}

impl Bench {
    fn gyromite() -> Option<Self> {
        let Some(folder) = std::env::var_os("ZAXNES_ROB_ROMS") else {
            eprintln!("ZAXNES_ROB_ROMS is not set: R.O.B. ROM test skipped");
            return None;
        };
        let image = std::fs::read(std::path::Path::new(&folder).join("gyromite.nes")).unwrap();
        let mut core = NesCore::new();
        let _ = core.load_rom(&image, "gyromite");
        Some(Self {
            core,
            rob: Rob::new(Accessory::gyromite()),
            frame: 0,
            trays: true,
        })
    }

    /// Runs `frames` frames with `pad` held on pad 1; the trays hold pad 2.
    fn run(&mut self, pad: u16, frames: u32) {
        for _ in 0..frames {
            let trays = if self.trays {
                self.rob.pad_two_bits()
            } else {
                0
            };
            self.core.run_frame(pad | trays);
            let light = zax_nes::rob::brightness(self.core.ppu());
            let batch = self.core.frame_batch();
            let published = zax_nes::rob::brightness_of(batch.records, &batch.palette);
            assert!(
                (light - published).abs() < 1e-9,
                "frame {}: {light} != {published}",
                self.frame
            );
            self.rob.end_frame(self.core.ppu(), FRAME);
            self.frame += 1;
        }
    }

    fn press(&mut self, pad: u16) {
        self.run(pad, 6);
        self.run(0, 30);
    }

    /// Title, then the second entry of the menu: the DIRECT screen.
    fn enter_direct(&mut self) {
        self.run(0, 120);
        self.press(START);
        self.run(0, 60);
        self.press(SELECT);
        self.press(START);
        self.run(0, 60);
    }
}

#[test]
fn direct_screen_buttons_reach_the_robot() {
    let Some(mut bench) = Bench::gyromite() else {
        return;
    };
    bench.enter_direct();
    // Let the robot finish switching on (eight seconds).
    bench.run(0, 500);
    assert_eq!(Action::Waiting, bench.rob.robot().action());

    let expected = [
        (0x10, "Up", Command::UpTwo),
        (0x20, "Down", Command::DownTwo),
        (0x40, "Left", Command::Left),
        (0x80, "Right", Command::Right),
        (0x01, "A", Command::OpenArms),
        (0x02, "B", Command::CloseArms),
    ];
    for (pad, name, command) in expected {
        bench.run(pad, 6);
        bench.run(0, 30);
        let seen = bench.rob.last_command();
        eprintln!("{name}: {seen:?}");
        assert_eq!(Some(command), seen, "{name}");
        // Whatever it started, let it finish.
        bench.run(0, 400);
    }
}

#[test]
fn in_game_a_start_hands_the_pad_to_the_robot() {
    let Some(mut bench) = Bench::gyromite() else {
        return;
    };
    // Title, then the third entry: GAME A.
    bench.run(0, 120);
    bench.press(START);
    bench.run(0, 60);
    bench.press(SELECT);
    bench.press(SELECT);
    bench.press(START);
    bench.run(0, 600);
    assert_eq!(
        None,
        bench.rob.last_command(),
        "a command before any was asked for"
    );
    bench.press(START);
    bench.run(0, 60);
    bench.run(0x40, 6);
    bench.run(0, 60);
    eprintln!("after Start, Left: {:?}", bench.rob.last_command());
    assert_eq!(Some(Command::Left), bench.rob.last_command());
}

/// A digest of the background the game shows (both nametables), for telling two runs apart.
fn background(core: &NesCore) -> u64 {
    core.ppu()
        .vram()
        .iter()
        .fold(0xCBF2_9CE4_8422_2325_u64, |hash, &byte| {
            (hash ^ u64::from(byte)).wrapping_mul(0x100_0000_01B3)
        })
}

/// GAME A, the pad handed to the robot, then the robot carries the gyro of column 3 down onto
/// the B tray and holds it there: returns the background then, and the robot's pad 2 bits.
fn carry_a_gyro_to_the_b_tray(trays: bool) -> Option<(u64, u16)> {
    let mut bench = Bench::gyromite()?;
    bench.trays = trays;
    bench.run(0, 120);
    bench.press(START);
    bench.run(0, 60);
    bench.press(SELECT);
    bench.press(SELECT);
    bench.press(START);
    bench.run(0, 600);
    // In the game each command is one press of Start (the pad goes to the robot) then the
    // command. Each waits for the robot to finish the one before (it ignores what comes while
    // it moves): four seconds covers the longest, two heights at 1.75 s each.
    for pad in [RIGHT, DOWN, DOWN, B, UP, UP, LEFT, LEFT, DOWN, DOWN] {
        bench.press(START);
        bench.run(pad, 6);
        bench.run(0, 240);
        eprintln!(
            "pad {pad:02X}: last {:?}, height {} rotation {} arms {:.2}",
            bench.rob.last_command(),
            bench.rob.robot().height(),
            bench.rob.robot().rotation(),
            bench.rob.robot().arms()
        );
    }
    eprintln!(
        "robot: height {} rotation {} arms {} action {:?}",
        bench.rob.robot().height(),
        bench.rob.robot().rotation(),
        bench.rob.robot().arms(),
        bench.rob.robot().action()
    );
    // Five seconds of the gyro holding the tray down.
    bench.run(0, 300);
    Some((background(&bench.core), bench.rob.pad_two_bits()))
}

#[test]
fn a_gyro_on_the_b_tray_moves_the_game() {
    let Some((with_trays, bits)) = carry_a_gyro_to_the_b_tray(true) else {
        return;
    };
    let (without_trays, _) = carry_a_gyro_to_the_b_tray(false).unwrap();
    assert_eq!(
        0x200, bits,
        "the gyro held on the B tray presses B of pad 2"
    );
    assert_ne!(
        with_trays, without_trays,
        "the game did not react to pad 2's B"
    );
}
