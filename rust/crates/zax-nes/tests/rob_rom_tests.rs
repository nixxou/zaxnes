//! R.O.B. against the real games (lot ROB): the robot of `zax_nes::rob` in front of the picture
//! our core draws. Needs `ZAXNES_ROB_ROMS`, a folder holding `gyromite.nes` (Gyromite ~ Gyro
//! [World][!]); without it the tests say so and pass.

#![allow(clippy::unwrap_used, clippy::print_stderr)]

use zax_nes::rob::{Accessory, Action, Command, Rob};
use zax_nes::NesCore;

const FRAME: f64 = 1.0 / 60.0988;
const START: u16 = 0x08;
const SELECT: u16 = 0x04;

struct Bench {
    core: NesCore,
    rob: Rob,
    frame: u32,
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
        })
    }

    /// Runs `frames` frames with `pad` held on pad 1; the trays hold pad 2.
    fn run(&mut self, pad: u16, frames: u32) {
        for _ in 0..frames {
            self.core.run_frame(pad | self.rob.pad_two_bits());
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
