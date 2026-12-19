//! Lot CONTROLLER, phase P7: the devices of the two ports in the libretro core. What the core
//! declares to the frontend, what the frontend's device chooses, the automatic choice (the VS.
//! System cabinet, the game database, the 3dSen profile, two controllers, in the application's
//! order) and the frontend's light gun read as a Zapper, with and without the overscan cut.
//!
//! No commercial ROM is in a test: a synthetic image is given the data CRC of a row of the game
//! database (the method of `zax-nes`'s `vs_system_tests` and of `zax-app`'s `game_ports_tests`).

// The fixtures below are helpers of tests: they panic on what cannot happen.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use zax_libretro::core::{Core, Options};
use zax_libretro::ports::{
    self, Gun, DEVICE_AUTO, DEVICE_JOYPAD, DEVICE_LIGHTGUN, DEVICE_NES_PAD, DEVICE_NONE,
    DEVICE_ZAPPER,
};
use zax_nes::ControllerPortType;
use zax_ports::{PortDevice, PortNote, PortSource};

/// Duck Hunt (Japan): a Zapper on port 2 in the game database.
const DUCK_HUNT: u32 = 0x2459_8791;
/// Chiller (USA) (Unl): two Zappers.
const CHILLER: u32 = 0xB79F_2651;

const PAD: ControllerPortType = ControllerPortType::Controller;
const ZAPPER: ControllerPortType = ControllerPortType::Zapper;
const EMPTY: ControllerPortType = ControllerPortType::Empty;

// ------------------------------------------------------------------ fixtures

/// A mapper 0 image that shows a white picture and loops.
fn rom() -> Vec<u8> {
    #[rustfmt::skip]
    let code = [
        0x78, 0xD8, 0xA2, 0xFF, 0x9A,             // SEI CLD LDX #$FF TXS
        0x2C, 0x02, 0x20, 0x10, 0xFB,             // vblank: BIT $2002 / BPL
        0x2C, 0x02, 0x20, 0x10, 0xFB,             // a second one
        0xA9, 0x3F, 0x8D, 0x06, 0x20,             // $2006 = $3F
        0xA9, 0x00, 0x8D, 0x06, 0x20,             // $2006 = $00
        0xA9, 0x30, 0x8D, 0x07, 0x20,             // $3F00 = $30 (white)
        0xA9, 0x00, 0x8D, 0x06, 0x20, 0x8D, 0x06, 0x20, // v = $0000
        0xA9, 0x00, 0x8D, 0x01, 0x20,             // $2001 = 0
        0x4C, 0x2B, 0xC0,                         // JMP to itself ($C02B)
    ];
    let mut prg = vec![0xEA_u8; 0x4000];
    prg[..code.len()].copy_from_slice(&code);
    prg[0x3FFA..].copy_from_slice(&[0x2B, 0xC0, 0x00, 0xC0, 0x2B, 0xC0]);
    let mut image = vec![b'N', b'E', b'S', 0x1A, 1, 1, 0, 0];
    image.resize(16, 0);
    image.extend_from_slice(&prg);
    image.extend_from_slice(&[0_u8; 0x2000]);
    image
}

/// The CRC-32 table of the polynomial `$EDB88320` (`builtin_patches::data_crc`'s).
fn crc_table() -> [u32; 256] {
    let mut table = [0u32; 256];
    for (index, entry) in table.iter_mut().enumerate() {
        let mut value = u32::try_from(index).unwrap();
        for _ in 0..8 {
            value = if value & 1 == 0 {
                value >> 1
            } else {
                (value >> 1) ^ 0xEDB8_8320
            };
        }
        *entry = value;
    }
    table
}

/// Sets the four bytes of `data` at `at` so that the CRC-32 of the whole of `data` is `wanted`.
fn force_crc32(data: &mut [u8], at: usize, wanted: u32) {
    let table = crc_table();
    let index_of = |register: u32| {
        table
            .iter()
            .position(|entry| entry >> 24 == register >> 24)
            .unwrap()
    };
    let mut register = wanted ^ 0xFFFF_FFFF;
    for &byte in data[at + 4..].iter().rev() {
        let index = index_of(register);
        register =
            ((register ^ table[index]) << 8) | u32::from(u8::try_from(index).unwrap() ^ byte);
    }
    let mut indices = [0usize; 4];
    for slot in (0..4).rev() {
        indices[slot] = index_of(register);
        register = (register ^ table[indices[slot]]) << 8;
    }
    let mut state = 0xFFFF_FFFFu32;
    for &byte in &data[..at] {
        state = (state >> 8) ^ table[usize::from(state.to_le_bytes()[0] ^ byte)];
    }
    for slot in 0..4 {
        let byte = u8::try_from(indices[slot]).unwrap() ^ state.to_le_bytes()[0];
        data[at + slot] = byte;
        state = (state >> 8) ^ table[usize::from(state.to_le_bytes()[0] ^ byte)];
    }
}

/// The synthetic image, its data hashing to `wanted`: it stands for the image of that CRC in
/// the game database.
fn rom_of_crc(wanted: u32) -> Vec<u8> {
    let mut image = rom();
    // Four bytes of the PRG the program never reaches, well below the vectors.
    force_crc32(&mut image[16..], 0x1000, wanted);
    assert_eq!(wanted, zax_nes::builtin_patches::data_crc(&image));
    image
}

/// A NES 2.0 image of a VS. System game whose header names the device `byte15` (`$04` the
/// sticks, `$07` the VS. Zapper).
fn vs_rom(byte15: u8) -> Vec<u8> {
    let mut image = rom();
    image[7] = 0x09; // VS. System, NES 2.0.
    image[15] = byte15;
    image
}

/// Square pixels and no widescreen margin: the picture is the console's 256 by 240.
fn plain() -> Options {
    Options {
        widescreen: false,
        pixel_aspect: 2,
        ..Options::default()
    }
}

fn load(image: &[u8]) -> Core {
    Core::load(image, "ports.nes", plain()).expect("the test image loads")
}

fn sources(core: &Core) -> [PortSource; 2] {
    core.port_plan().ports.map(|port| port.source)
}

// ------------------------------------------------------------------ what the core declares

/// Each port offers Auto, a NES pad, the Zapper, the accessories (release audit, 2026-12-19)
/// and nothing. Auto is the plain pad a frontend plugs by default; the Zapper is a subclass of
/// the light gun, the NES pad and the mat ones of the pad, the paddle and the mouse ones of the
/// mouse.
#[test]
fn the_ports_offer_auto_a_pad_the_zapper_the_accessories_and_nothing() {
    let names: Vec<&str> = ports::PORT_DEVICES
        .iter()
        .map(|(name, _)| name.to_str().unwrap())
        .collect();
    assert_eq!(
        vec![
            "Auto",
            "NES pad",
            "Zapper",
            "Arkanoid paddle",
            "SNES mouse",
            "Power Pad / Family Trainer",
            "Nothing"
        ],
        names
    );
    let ids: Vec<u32> = ports::PORT_DEVICES.iter().map(|(_, id)| *id).collect();
    assert_eq!(
        vec![
            DEVICE_AUTO,
            DEVICE_NES_PAD,
            DEVICE_ZAPPER,
            ports::DEVICE_PADDLE,
            ports::DEVICE_SNES_MOUSE,
            ports::DEVICE_MAT,
            DEVICE_NONE
        ],
        ids
    );
    assert_eq!(0x0102, ports::DEVICE_PADDLE);
    assert_eq!(0x0202, ports::DEVICE_SNES_MOUSE);
    assert_eq!(0x0201, ports::DEVICE_MAT);
    assert_eq!(
        DEVICE_JOYPAD, DEVICE_AUTO,
        "what a frontend plugs by default"
    );
    assert_eq!(DEVICE_JOYPAD, DEVICE_NES_PAD & 0xFF);
    assert_ne!(DEVICE_JOYPAD, DEVICE_NES_PAD);
    assert_eq!(DEVICE_LIGHTGUN, DEVICE_ZAPPER & 0xFF);
    assert_ne!(DEVICE_LIGHTGUN, DEVICE_ZAPPER);
    // `RETRO_DEVICE_SUBCLASS(base, id)` of `libretro.h`.
    assert_eq!(0x0101, DEVICE_NES_PAD);
    assert_eq!(0x0104, DEVICE_ZAPPER);
    let mut unique = ids.clone();
    unique.sort_unstable();
    unique.dedup();
    assert_eq!(ids.len(), unique.len(), "one identifier per device");
}

/// What a frontend's device chooses for a port: Auto chooses nothing, the others are the
/// player's choice; a plain light gun (a setting saved before this phase) is the Zapper.
#[test]
fn a_frontend_device_is_a_choice_and_auto_is_none() {
    assert_eq!(None, ports::choice_of(DEVICE_AUTO));
    assert_eq!(
        Some(PortDevice::Controller),
        ports::choice_of(DEVICE_NES_PAD)
    );
    assert_eq!(Some(PortDevice::Zapper), ports::choice_of(DEVICE_ZAPPER));
    assert_eq!(Some(PortDevice::Zapper), ports::choice_of(DEVICE_LIGHTGUN));
    assert_eq!(Some(PortDevice::Nothing), ports::choice_of(DEVICE_NONE));
    assert_eq!(Some(PortDevice::Paddle), ports::choice_of(ports::DEVICE_PADDLE));
    assert_eq!(Some(PortDevice::Mouse), ports::choice_of(ports::DEVICE_SNES_MOUSE));
    assert_eq!(Some(PortDevice::Mat), ports::choice_of(ports::DEVICE_MAT));
    // A plain mouse is the Super NES mouse; a device the core never declared (an analog pad)
    // leaves the port to the game.
    assert_eq!(Some(PortDevice::Mouse), ports::choice_of(2));
    assert_eq!(None, ports::choice_of(5));
}

// ------------------------------------------------------------------ the accessories

/// Arkanoid (USA): the NES paddle on port 2 in the game database.
const ARKANOID: u32 = 0x32FB_0583;
/// Gauntlet II (USA): the Four Score.
const GAUNTLET_II: u32 = 0x1B71_CCDB;
/// World Class Track Meet (USA, rev0): the Power Pad, side B up.
const TRACK_MEET: u32 = 0x5734_EB9E;

/// Auto plugs the accessory the game database names, as the application does; the frontend's
/// device puts another one, or a pad, in its place.
#[test]
fn auto_plugs_the_accessory_of_the_game_database() {
    use zax_ports::Accessory;
    let mut arkanoid = load(&rom_of_crc(ARKANOID));
    assert_eq!(Accessory::VausNes, arkanoid.accessory());
    assert_eq!(PortDevice::Paddle, arkanoid.port_plan().devices()[1]);
    arkanoid.set_port_device(1, ports::choice_of(DEVICE_NES_PAD));
    assert_eq!(Accessory::None, arkanoid.accessory());
    arkanoid.set_port_device(1, ports::choice_of(ports::DEVICE_SNES_MOUSE));
    assert_eq!(Accessory::SnesMouse, arkanoid.accessory());

    let track = load(&rom_of_crc(TRACK_MEET));
    assert_eq!(Accessory::PowerPad { side_b: true }, track.accessory());

    let mut unknown = load(&rom());
    assert_eq!(Accessory::None, unknown.accessory());
    unknown.set_port_device(1, ports::choice_of(ports::DEVICE_MAT));
    assert_eq!(Accessory::PowerPad { side_b: true }, unknown.accessory());
    unknown.set_port_device(1, ports::choice_of(ports::DEVICE_PADDLE));
    assert_eq!(Accessory::VausNes, unknown.accessory());
}

/// The adapter for players three and four: the game database's under Auto, every game's under
/// On, none under Off, nor while a port holds anything but a pad.
#[test]
fn four_players_follow_the_option_and_the_game_database() {
    use zax_ports::{FourPlayers, Multitap};
    let mut gauntlet = load(&rom_of_crc(GAUNTLET_II));
    assert_eq!(Multitap::FourScore, gauntlet.multitap());
    let off = Options {
        four_players: FourPlayers::Off,
        ..plain()
    };
    let _ = gauntlet.set_options(off);
    assert_eq!(Multitap::None, gauntlet.multitap());

    let mut unknown = load(&rom());
    assert_eq!(Multitap::None, unknown.multitap());
    let on = Options {
        four_players: FourPlayers::On,
        ..plain()
    };
    let _ = unknown.set_options(on);
    assert_eq!(Multitap::FourScore, unknown.multitap());
    unknown.set_port_device(1, ports::choice_of(DEVICE_ZAPPER));
    assert_eq!(Multitap::None, unknown.multitap());
}

/// LIBRETRO-PORTABLE L1: a stick aims the Zapper, absolute (its place is the aim, the middle at
/// rest) or relative (it moves a sight that stays); the options name the choices.
#[test]
fn a_stick_aims_the_zapper_absolute_or_relative() {
    use zax_libretro::ports::ZapperAim;
    use zax_ports::aim::StickAim;
    assert_eq!(Some(ZapperAim::LightGun), ZapperAim::parse("Light gun"));
    assert_eq!(
        Some(ZapperAim::Stick {
            pad: 1,
            aim: StickAim::Relative
        }),
        ZapperAim::parse("Pad 2 stick, relative")
    );
    assert_eq!(None, ZapperAim::parse("Wii Remote"));
    let mut core = load(&rom_of_crc(DUCK_HUNT));
    assert_eq!((0.5, 0.5), core.stick_aim(1, StickAim::Absolute, [0.0, 0.0]));
    let (x, y) = core.stick_aim(1, StickAim::Absolute, [1.0, -1.0]);
    assert!((x - 1.0).abs() < 1e-3 && y.abs() < 1e-3, "the top right corner");
    // A stick inside the dead zone (15 % by default) aims the middle.
    assert_eq!((0.5, 0.5), core.stick_aim(1, StickAim::Absolute, [0.1, 0.0]));
    // Relative: held down, the sight goes down and stays there once the stick is let go.
    let mut last = core.stick_aim(0, StickAim::Relative, [0.0, 0.0]);
    for _ in 0..30 {
        last = core.stick_aim(0, StickAim::Relative, [0.0, 1.0]);
    }
    assert!(last.1 > 0.9, "{last:?}");
    assert_eq!(last, core.stick_aim(0, StickAim::Relative, [0.0, 0.0]));
}

/// LIBRETRO-PORTABLE L2: a PNG of `<system>/Zaxnes/crosshairs` is a choice of the sight
/// option, and the Zapper's crosshair is that picture, where the Zapper aims.
#[test]
fn a_players_sight_is_drawn_where_the_zapper_aims() {
    let system = std::env::temp_dir().join(format!("zaxnes-sights-{}", std::process::id()));
    let folder = system.join("Zaxnes").join("crosshairs");
    std::fs::create_dir_all(&folder).unwrap();
    // A red ring of 48 pixels, clear inside and out.
    let side = 48_u32;
    let mut rgba = vec![0_u8; (side * side * 4) as usize];
    for y in 0..side {
        for x in 0..side {
            let (dx, dy) = (x as f32 - 23.5, y as f32 - 23.5);
            let distance = dx.hypot(dy);
            if (16.0..=23.0).contains(&distance) {
                let at = ((y * side + x) * 4) as usize;
                rgba[at..at + 4].copy_from_slice(&[255, 0, 0, 255]);
            }
        }
    }
    let mut bytes = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut bytes, side, side);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.write_header().unwrap().write_image_data(&rgba).unwrap();
    }
    std::fs::write(folder.join("ring.png"), bytes).unwrap();
    zax_libretro::sights::ensure(Some(&system));
    // The players' default sights are written beside it.
    assert_eq!(
        vec!["player1.png".to_owned(), "player2.png".to_owned(), "ring.png".to_owned()],
        zax_libretro::sights::names()
    );
    let declared = zax_libretro::options::declarations(&[]);
    let sight = declared
        .iter()
        .find(|declaration| declaration.key == "zaxnes_zapper_sight_2")
        .unwrap();
    let values: Vec<&str> = sight.values.iter().map(|(value, _)| value.as_str()).collect();
    assert_eq!(
        vec!["Player colour", "Cross", "player1.png", "player2.png", "ring.png"],
        values
    );

    let options = Options {
        zapper_sight: [String::new(), "ring.png".to_owned()],
        ..plain()
    };
    let mut core = Core::load(&rom_of_crc(DUCK_HUNT), "ports.nes", options).unwrap();
    for _ in 0..4 {
        core.aim_zapper(1, Some((0.5, 0.5)));
        core.run(0);
    }
    let (pixels, width, _) = core.picture();
    let red = pixels
        .iter()
        .filter(|pixel| **pixel & 0x00FF_FFFF == 0x00FF_0000)
        .count();
    // The ring is 16 pixels across on 240 lines: some tens of its pixels red, the middle not.
    assert!(red > 20, "{red} red pixels");
    let middle = pixels[(120 * width + 128) as usize];
    assert_ne!(0x00FF_0000, middle & 0x00FF_FFFF);

    // The default, the player's colour: the lone Zapper is player one's, red.
    // Against the built-in cross, which draws no red.
    let reddish = |sight: &str| {
        let options = Options {
            zapper_sight: [sight.to_owned(), sight.to_owned()],
            ..plain()
        };
        let mut core = Core::load(&rom_of_crc(DUCK_HUNT), "ports.nes", options).unwrap();
        for _ in 0..4 {
            core.aim_zapper(1, Some((0.5, 0.5)));
            core.run(0);
        }
        let (pixels, _, _) = core.picture();
        pixels
            .iter()
            .filter(|pixel| {
                let [b, g, r, _] = pixel.to_le_bytes();
                r > 200 && g < 90 && b < 90
            })
            .count()
    };
    assert!(reddish("") > reddish("cross") + 20);
    let _ = std::fs::remove_dir_all(&system);
}

/// Hyper Sports (Japan, rev1): the Konami Hyper Shot.
const HYPER_SPORTS: u32 = 0x6AE7_62AE;
/// Pachinko Daisakusen 2 (Japan): the pachinko controller.
const PACHINKO: u32 = 0x44F9_2026;
/// Oeka Kids: Anpanman to Oekaki Shiyou!! (Japan): the tablet.
const OEKA_KIDS: u32 = 0x9D04_8EA4;
/// Best Play Pro Yakyuu (Japan): the Turbo File.
const BEST_PLAY: u32 = 0x3BBF_F3A6;

/// What a test's frontend holds: keys, pad buttons, a pointer.
#[derive(Default)]
struct Held {
    keys: Vec<u32>,
    pads: Vec<(u32, u32)>,
    pointer: Option<(f32, f32)>,
    click: bool,
}

impl zax_libretro::expansion::Reads for Held {
    fn pad(&self, port: u32, id: u32) -> bool {
        self.pads.contains(&(port, id))
    }
    fn depth(&self, port: u32, id: u32) -> f32 {
        f32::from(u8::from(self.pad(port, id)))
    }
    fn key(&self, id: u32) -> bool {
        self.keys.contains(&id)
    }
    fn pointer(&self) -> Option<(f32, f32)> {
        self.pointer
    }
    fn click(&self) -> bool {
        self.click
    }
}

/// LIBRETRO-PORTABLE L3: the expansion port's accessory of the game database is plugged and
/// read; off, the game keeps its pads; the Turbo File keeps what is given.
#[test]
fn the_expansion_accessories_of_the_game_database_are_plugged() {
    use zax_gamedb::Expansion;
    use zax_libretro::expansion::{feed, pad};
    let mut sports = load(&rom_of_crc(HYPER_SPORTS));
    assert_eq!(Some(Expansion::KonamiHyperShot), sports.expansion_accessory());
    // Pad 1's B (bit 1) is player one's Run, and leaves the pad.
    let mut word = 0b10_u16;
    feed(&mut sports, &Held::default(), &mut word);
    assert_eq!(0, word);
    assert_eq!(Some(0b0001), sports.ports_mut().konami_hyper_shot());
    let off = Options {
        expansion_accessories: false,
        ..plain()
    };
    let _ = sports.set_options(off);
    assert_eq!(None, sports.expansion_accessory());
    assert_eq!(None, sports.ports_mut().konami_hyper_shot());
    let mut word = 0b10_u16;
    feed(&mut sports, &Held::default(), &mut word);
    assert_eq!(0b10, word, "the pads keep their buttons");

    let mut pachinko = load(&rom_of_crc(PACHINKO));
    let held = Held {
        pads: vec![(0, pad::R2)],
        ..Held::default()
    };
    feed(&mut pachinko, &held, &mut 0);
    assert_eq!(Some(99), pachinko.ports_mut().pachinko());

    let mut tablet = load(&rom_of_crc(OEKA_KIDS));
    tablet.run(0);
    let held = Held {
        pointer: Some((0.5, 0.75)),
        click: true,
        ..Held::default()
    };
    feed(&mut tablet, &held, &mut 0);
    let pen = tablet.ports_mut().tablet().unwrap();
    assert_eq!((128, 180), (pen.x, pen.y));
    assert!(pen.touch && pen.click);

    // The microphone: pad 2's L3.
    let mut any = load(&rom());
    let held = Held {
        pads: vec![(1, pad::L3)],
        ..Held::default()
    };
    feed(&mut any, &held, &mut 0);
    assert!(any.ports_mut().microphone());

    let mut turbo = load(&rom_of_crc(BEST_PLAY));
    assert_eq!(Some(Expansion::TurboFile), turbo.storage_accessory());
    turbo.plug_storage(&[1, 2, 3]);
    let content = turbo.storage_content().unwrap();
    assert_eq!(zax_nes::input::TURBO_FILE_BYTES, content.len());
    assert_eq!([1, 2, 3, 0], content[..4]);
}

/// Gyromite (World): R.O.B. with its gyro set in the game database.
const GYROMITE: u32 = 0x023A_5A32;

/// LIBRETRO-PORTABLE L4: R.O.B. stands in front of the screen for the games made for it, its
/// picture on the right of the game's, three times the game's size; off, the game is alone.
#[test]
fn rob_is_drawn_beside_the_games_made_for_it() {
    let mut gyromite = load(&rom_of_crc(GYROMITE));
    assert!(gyromite.has_rob());
    gyromite.run(0);
    let (pixels, width, height) = gyromite.picture();
    assert_eq!(720, height);
    assert!(width > 768 + 300, "{width}");
    assert_eq!((width * height) as usize, pixels.len());
    // The game's picture three times its size on the left; the robot's room on the right.
    let alone = Options {
        rob: false,
        ..plain()
    };
    let mut game = Core::load(&rom_of_crc(GYROMITE), "ports.nes", alone).unwrap();
    game.run(0);
    let (game_pixels, game_width, _) = game.picture();
    let white = game_pixels[(120 * game_width + 128) as usize];
    assert_eq!(white, pixels[(360 * width + 384) as usize]);
    let right = &pixels[(360 * width + 768) as usize..((360 + 1) * width) as usize];
    assert!(right.iter().any(|pixel| *pixel != white));
    // The pointer over the panel shows the hand there.
    gyromite.set_rob_pointer(Some((0.9, 0.5)), false);
    gyromite.run(0);
    assert_eq!((width, height), gyromite.picture_size());
    let off = Options {
        rob: false,
        ..plain()
    };
    let _ = gyromite.set_options(off);
    assert!(!gyromite.has_rob());
    gyromite.run(0);
    assert_eq!((256, 240), gyromite.picture_size());
    assert!(!load(&rom()).has_rob());
}

/// War Game (Family BASIC conversion): the Family BASIC keyboard and its Data Recorder.
const FAMILY_BASIC_GAME: u32 = 0x03C5_9C6C;
/// Solitaire (Bravesoft): Subor's mouse, three bytes.
const SUBOR_MOUSE_GAME: u32 = 0x0493_A8F6;

/// LIBRETRO-PORTABLE L5: the keyboard devices the application gives a game, the libretro core
/// gives it too; the frontend's keys are typed on its keyboard.
#[test]
fn the_keyboard_games_get_their_keyboard_tape_and_mouse() {
    use zax_ports::keyboards::TypingKeyboard;
    let mut basic = load(&rom_of_crc(FAMILY_BASIC_GAME));
    let devices = *basic.keyboard_devices();
    assert_eq!(Some(TypingKeyboard::Family), devices.kind);
    assert_eq!(Some(zax_nes::input::TapeWiring::Family), devices.recorder);
    let keys = zax_ports::keyboards::keys_down_of(
        TypingKeyboard::Family,
        &zax_libretro::keyboard::Frontend(|retrok| retrok == 97),
    );
    assert_eq!(1, keys.count_ones());
    basic.feed_keyboard(keys);
    basic.run(0);
    let mouse = load(&rom_of_crc(SUBOR_MOUSE_GAME));
    assert_eq!(
        Some(zax_nes::input::SuborMouseProtocol::Bytes3x8),
        mouse.keyboard_devices().subor_mouse
    );
    assert_eq!(None, load(&rom()).keyboard_devices().kind);
}

/// LIBRETRO-PORTABLE: every option the lot adds is declared to the frontend.
#[test]
fn the_lots_options_are_declared() {
    let keys: Vec<String> = zax_libretro::options::declarations(&[])
        .into_iter()
        .map(|declaration| declaration.key)
        .collect();
    for key in [
        "zaxnes_mxm_flicker_fix",
        "zaxnes_four_players",
        "zaxnes_zapper_aim_1",
        "zaxnes_zapper_aim_2",
        "zaxnes_zapper_stick_speed",
        "zaxnes_zapper_stick_dead_zone",
        "zaxnes_zapper_sight_1",
        "zaxnes_zapper_sight_2",
        "zaxnes_expansion_accessories",
        "zaxnes_rob",
        "zaxnes_rob_room",
        "zaxnes_rob_invert",
        "zaxnes_emu_mxm_fast",
        "zaxnes_emu_rainbow_network",
        "zaxnes_emu_everdrive",
    ] {
        assert!(keys.iter().any(|own| own == key), "{key}");
    }
}

/// The paddle's knob: the mouse turns it by its travel, the stick and L2 / R2 by steps, never
/// past either end. The mat's buttons come from the `RetroPad`'s in their order.
#[test]
fn the_paddle_turns_and_the_mat_reads_the_pad() {
    use zax_libretro::ports::{mat_word, turn_knob, PaddleInput, MAT_BUTTONS};
    let still = PaddleInput::default();
    assert!((turn_knob(0.5, still) - 0.5).abs() < 1e-6);
    let mouse = PaddleInput {
        mouse_dx: 32,
        ..still
    };
    assert!((turn_knob(0.5, mouse) - 0.6).abs() < 1e-6);
    let right = PaddleInput {
        right: true,
        ..still
    };
    assert!(turn_knob(0.5, right) > 0.5);
    assert!((turn_knob(1.0, right) - 1.0).abs() < 1e-6);
    let left = PaddleInput {
        left: true,
        ..still
    };
    assert!(turn_knob(0.0, left).abs() < 1e-6);
    // A stick inside its dead zone turns nothing.
    let drift = PaddleInput {
        stick_x: 0x0800,
        ..still
    };
    assert!((turn_knob(0.5, drift) - 0.5).abs() < 1e-6);

    assert_eq!(0, mat_word(|_| false));
    assert_eq!(0x0FFF, mat_word(|_| true));
    // Button 1 is the RetroPad's B (id 0), button 12 its Start (id 3).
    assert_eq!(1, mat_word(|id| id == 0));
    assert_eq!(1 << 11, mat_word(|id| id == 3));
    let mut ids = MAT_BUTTONS.to_vec();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(12, ids.len(), "one RetroPad button a mat button");
}

// ------------------------------------------------------------------ the automatic choice

/// A game nothing is known of has two controllers.
#[test]
fn an_unknown_game_has_two_controllers() {
    let core = load(&rom());
    assert_eq!([PAD, PAD], core.port_types());
    assert_eq!([PortSource::ConsoleDefault; 2], sources(&core));
    assert_eq!([None, None], core.chosen_devices());
    assert_eq!([false, false], core.zappers());
}

/// Duck Hunt starts with its Zapper on port 2, Chiller with two, from the game database.
#[test]
fn auto_plugs_the_zappers_of_the_game_database() {
    let core = load(&rom_of_crc(DUCK_HUNT));
    assert_eq!([PAD, ZAPPER], core.port_types());
    assert_eq!([PortSource::Database; 2], sources(&core));
    assert_eq!([false, true], core.zappers());

    let core = load(&rom_of_crc(CHILLER));
    assert_eq!([ZAPPER, ZAPPER], core.port_types());
    assert_eq!([PortSource::Database; 2], sources(&core));
    assert_eq!([true, true], core.zappers());
}

/// The frontend's device wins over the game database, port by port, and can change during
/// play; back on Auto the database speaks again.
#[test]
fn the_frontends_device_wins_and_changes_during_play() {
    let mut core = load(&rom_of_crc(DUCK_HUNT));
    core.run(0);
    core.set_port_device(1, ports::choice_of(DEVICE_NES_PAD));
    assert_eq!([PAD, PAD], core.port_types());
    assert_eq!(
        [PortSource::Database, PortSource::Player],
        sources(&core),
        "port 1 is still the database's"
    );
    core.run(0);
    core.set_port_device(0, ports::choice_of(DEVICE_ZAPPER));
    assert_eq!([ZAPPER, PAD], core.port_types());
    core.run(0);
    core.set_port_device(0, ports::choice_of(DEVICE_NONE));
    assert_eq!([EMPTY, PAD], core.port_types());
    assert_eq!([false, false], core.zappers());
    core.run(0);
    core.set_port_device(0, ports::choice_of(DEVICE_AUTO));
    core.set_port_device(1, ports::choice_of(DEVICE_AUTO));
    assert_eq!([PAD, ZAPPER], core.port_types());
    assert_eq!([PortSource::Database; 2], sources(&core));
}

/// A Zapper plugged by the frontend into a game the database does not name.
#[test]
fn the_frontend_plugs_a_zapper_into_any_game() {
    let mut core = load(&rom());
    core.set_port_device(1, ports::choice_of(DEVICE_ZAPPER));
    assert_eq!([PAD, ZAPPER], core.port_types());
    assert_eq!(
        [PortSource::ConsoleDefault, PortSource::Player],
        sources(&core)
    );
}

/// A VS. System cabinet keeps its two sticks, a cabinet with a gun included: the core does not
/// emulate the VS. Zapper (the fix of phase P4), and the plan says why.
#[test]
fn a_vs_cabinet_keeps_two_controllers() {
    for byte15 in [0x04, 0x07] {
        let core = load(&vs_rom(byte15));
        assert!(core.is_vs_system(), "device {byte15:#04X}");
        assert_eq!([PAD, PAD], core.port_types(), "device {byte15:#04X}");
        assert_eq!([PortSource::VsCabinet; 2], sources(&core));
    }
    let mut gun = load(&vs_rom(0x07));
    assert_eq!(
        Some(PortNote::VsZapperNotEmulated),
        gun.port_plan().note(PortSource::VsCabinet)
    );
    assert_eq!(
        None,
        load(&vs_rom(0x04)).port_plan().note(PortSource::VsCabinet)
    );
    // The frontend can still plug a Zapper by hand.
    gun.set_port_device(0, Some(PortDevice::Zapper));
    assert_eq!([ZAPPER, PAD], gun.port_types());
}

/// A state carries the devices of when it was made: loading it leaves the ports as the
/// frontend has them now.
#[test]
fn a_state_load_keeps_the_ports_of_now() {
    let mut core = load(&rom_of_crc(DUCK_HUNT));
    core.run(0);
    let mut state = vec![0_u8; core.state_size()];
    assert!(core.save_state(&mut state));
    core.set_port_device(1, Some(PortDevice::Controller));
    assert!(core.load_state(&state));
    assert_eq!([PAD, PAD], core.port_types());
    core.set_port_device(1, None);
    assert_eq!([PAD, ZAPPER], core.port_types());
}

// ------------------------------------------------------------------ the 3dSen profile

fn profile(source: &str) -> zax_profiles::profile::GameProfile {
    let mut profile = zax_profiles::profile::GameProfile::create_empty();
    profile.scripts.push(zax_profiles::script::ProfileScript {
        name: Some("test".to_owned()),
        enabled: true,
        source: Some(source.to_owned()),
        ..zax_profiles::script::ProfileScript::default()
    });
    profile
}

/// A profile's `Setting:SetInputType` plugs its Zapper where no stronger source speaks; the
/// frontend's device wins over it, and the profile's request comes back with Auto.
#[test]
fn a_profile_plugs_its_zapper_under_the_frontends_device() {
    let mut core = load(&rom());
    core.start_three_d(
        &profile("function Start() Setting:SetInputType(0, 1) end\n"),
        None,
        |line| eprintln!("{line}"),
    )
    .expect("the profile starts");
    assert_eq!([PAD, ZAPPER], core.port_types());
    assert_eq!([PortSource::Profile; 2], sources(&core));
    core.run(0);
    core.set_port_device(1, Some(PortDevice::Controller));
    assert_eq!([PAD, PAD], core.port_types());
    assert_eq!([PortSource::Profile, PortSource::Player], sources(&core));
    core.run(0);
    core.set_port_device(1, None);
    assert_eq!([PAD, ZAPPER], core.port_types());
    // Without the profile (the frontend cannot draw the 3D) its request is gone.
    core.stop_three_d();
    assert_eq!([PAD, PAD], core.port_types());
    assert_eq!([PortSource::ConsoleDefault; 2], sources(&core));
}

/// The game database wins over a profile that asks for two controllers, every frame.
#[test]
fn the_database_wins_over_what_a_profile_asks() {
    let mut core = load(&rom_of_crc(DUCK_HUNT));
    core.start_three_d(
        &profile("function Start() Setting:SetInputType(0, 0) end\nfunction Update() Setting:SetInputType(0, 0) end\n"),
        None,
        |line| eprintln!("{line}"),
    )
    .expect("the profile starts");
    assert_eq!([PAD, ZAPPER], core.port_types());
    for _ in 0..3 {
        core.run(0);
        assert_eq!([PAD, ZAPPER], core.port_types());
    }
    assert_eq!([PortSource::Database; 2], sources(&core));
}

// ------------------------------------------------------------------ the light gun

/// The gun's place on the viewport, -0x7fff to 0x7fff, is 0 to 1 across and down the picture.
#[test]
fn the_guns_place_spans_the_picture() {
    let at = |x, y| Gun {
        x,
        y,
        ..Gun::default()
    };
    assert_eq!(Some((0.5, 0.5)), at(0, 0).point());
    assert_eq!(Some((0.0, 0.0)), at(-0x7fff, -0x7fff).point());
    assert_eq!(Some((1.0, 1.0)), at(0x7fff, 0x7fff).point());
    // -0x8000, which a frontend may report at the very edge, stays on the picture.
    assert_eq!(Some((0.0, 1.0)), at(i16::MIN, 0x7fff).point());
    assert!(!at(0, 0).pulls());
}

/// Away from the screen the Zapper sees no light; the reload button is a shot off the screen:
/// the trigger pulled and no light, wherever the gun points.
#[test]
fn offscreen_and_reload_aim_away_from_the_screen() {
    let offscreen = Gun {
        offscreen: true,
        trigger: true,
        ..Gun::default()
    };
    assert_eq!(None, offscreen.point());
    assert!(offscreen.pulls());
    let reload = Gun {
        reload: true,
        ..Gun::default()
    };
    assert_eq!(None, reload.point());
    assert!(reload.pulls(), "the reload button fires");
    let trigger = Gun {
        trigger: true,
        ..Gun::default()
    };
    assert_eq!(Some((0.5, 0.5)), trigger.point());
    assert!(trigger.pulls());

    let mut core = load(&rom_of_crc(DUCK_HUNT));
    core.run(0);
    core.aim_zapper(1, trigger.point());
    assert_eq!(Some((128, 120)), core.zapper_aim(1));
    core.aim_zapper(1, reload.point());
    assert_eq!(None, core.zapper_aim(1));
    core.aim_zapper(1, offscreen.point());
    assert_eq!(None, core.zapper_aim(1));
}

fn gun_at(x: i16, y: i16) -> Option<(f32, f32)> {
    Gun {
        x,
        y,
        ..Gun::default()
    }
    .point()
}

/// With the whole picture shown, the viewport is the console's 256 by 240: its corners are the
/// corner pixels.
#[test]
fn the_gun_aims_the_nes_pixel_under_it() {
    let mut core = load(&rom_of_crc(DUCK_HUNT));
    core.run(0);
    assert_eq!((256, 240), core.picture_size());
    core.aim_zapper(1, gun_at(-0x7fff, -0x7fff));
    assert_eq!(Some((0, 0)), core.zapper_aim(1));
    core.aim_zapper(1, gun_at(0x7fff, 0x7fff));
    assert_eq!(Some((255, 239)), core.zapper_aim(1));
    core.aim_zapper(1, gun_at(0, 0));
    assert_eq!(Some((128, 120)), core.zapper_aim(1));
    core.aim_zapper(1, gun_at(-0x4000, 0x4000));
    assert_eq!(Some((63, 180)), core.zapper_aim(1));
}

/// With sides cut by the overscan options, the viewport is what is left: its corners are the
/// first and last pixels shown, not the picture's.
#[test]
fn the_gun_aims_within_the_overscan_cut() {
    let options = Options {
        // Top, bottom, left, right.
        overscan: [8, 16, 4, 12],
        ..plain()
    };
    let mut core =
        Core::load(&rom_of_crc(DUCK_HUNT), "ports.nes", options).expect("the test image loads");
    core.run(0);
    assert_eq!((240, 216), core.picture_size());
    core.aim_zapper(1, gun_at(-0x7fff, -0x7fff));
    assert_eq!(Some((4, 8)), core.zapper_aim(1));
    core.aim_zapper(1, gun_at(0x7fff, 0x7fff));
    assert_eq!(Some((243, 223)), core.zapper_aim(1));
    core.aim_zapper(1, gun_at(0, 0));
    assert_eq!(Some((124, 116)), core.zapper_aim(1));
}

/// Two Zappers: each port has its own aim.
#[test]
fn two_zappers_aim_each_their_own() {
    let mut core = load(&rom_of_crc(CHILLER));
    core.run(0);
    core.aim_zapper(0, gun_at(-0x7fff, 0));
    core.aim_zapper(1, None);
    assert_eq!(Some((0, 120)), core.zapper_aim(0));
    assert_eq!(None, core.zapper_aim(1));
    core.aim_zapper(1, gun_at(0x7fff, -0x7fff));
    assert_eq!(Some((0, 120)), core.zapper_aim(0));
    assert_eq!(Some((255, 0)), core.zapper_aim(1));
}

/// Barcode World (Japan): Epoch's Barcode Battler II on the expansion port.
const BARCODE_WORLD: u32 = 0x48CA_0EE1;

/// LIBRETRO-PORTABLE L8: a game that reads barcodes has the card option, its cards as values
/// with their names, and a card is swiped through the Barcode Battler II; a game without a
/// reader has neither.
#[test]
fn a_barcode_game_has_its_cards_and_takes_one() {
    let mut core = Core::load(&rom_of_crc(BARCODE_WORLD), "ports.nes", plain()).unwrap();
    assert!(core.reads_barcodes());
    assert_eq!(Some(0), core.barcode_cards().map(<[_]>::len));
    core.add_barcode_cards(zax_gamedb::barcodes::parse(
        "4902370501236\tMy warrior\n4902370501236\tThe same code\n12345670\tA short card",
    ));
    let cards = core.barcode_cards().unwrap();
    assert_eq!(2, cards.len());
    let declared = zax_libretro::options::barcode_declarations(Some(cards));
    let labels: Vec<Option<&str>> = declared[0]
        .values
        .iter()
        .map(|(_, label)| label.as_deref())
        .collect();
    assert_eq!(
        vec![None, Some("My warrior (4902370501236)"), Some("A short card (12345670)")],
        labels
    );
    assert_eq!("None", declared[0].default);
    assert!(core.swipe_barcode("4902370501236"));
    assert!(!core.swipe_barcode("not a code"));

    let duck_hunt = Core::load(&rom_of_crc(DUCK_HUNT), "ports.nes", plain()).unwrap();
    assert!(!duck_hunt.reads_barcodes());
    assert!(duck_hunt.barcode_cards().is_none());
    assert_eq!(0, zax_libretro::options::barcode_declarations(None).len());
}
