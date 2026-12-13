//! Lot FNS-MODEM: two consoles in one call, end to end, with a real program on the 6502: SMB-FCNS
//! (by `ThroatyMumbo`, MIT), Super Mario Bros. played over the Famicom Network System's modem. Its
//! CPU2 driver is the one real cards use; here each console's modem is wired to the other's
//! the way the server's switchboard bridges two consoles.
//!
//! The image is built locally (`make` in SMB-FCNS, with the game's own ROM) and is not in the
//! repository: set `ZAXNES_SMBFCNS` to its path. Without it the test returns at once.
#![cfg(feature = "board-fns")]
#![allow(clippy::unwrap_used, clippy::expect_used)]

use zax_nes::cartridges::mappers::{LineEvent, LineRequest};
use zax_nes::NesCore;

const SELECT: u16 = 0x04;
const START: u16 = 0x08;
const A: u16 = 0x01;
const UP: u16 = 0x10;
const DOWN: u16 = 0x20;

/// The iNES image SMB-FCNS builds, made a NES 2.0 mapper 1 submapper 6 image with its 32 KiB
/// of battery RAM, as the Famicom Network System's cards are.
fn fns_image(raw: &[u8]) -> Vec<u8> {
    let mut image = raw.to_vec();
    image[6] = (image[6] & 0xF0) | 0x02;
    image[7] = (image[7] & 0xF0) | 0x08;
    image[8] = 0x60;
    image[9] = 0;
    image[10] = 0x90;
    image[11] = 0x07;
    image
}

struct Console {
    core: NesCore,
    calling: Option<String>,
    answering: bool,
    sent: usize,
}

impl Console {
    fn new(image: &[u8]) -> Self {
        let mut core = NesCore::new();
        let load = core.load_rom(image, "smbfcns.nes");
        assert!(load.success, "{:?}", load.error);
        Self {
            core,
            calling: None,
            answering: false,
            sent: 0,
        }
    }

    fn frames(&mut self, count: usize, input: u16) {
        for _ in 0..count {
            self.core.run_frame(input);
        }
    }

    fn press(&mut self, button: u16) {
        self.frames(3, button);
        self.frames(12, 0);
    }
}

/// One frame of the line between the two: requests, the connection, the bytes.
fn wire(a: &mut Console, b: &mut Console) {
    for console in [&mut *a, &mut *b] {
        let modem = console.core.fns_modem().unwrap();
        for request in modem.take_requests() {
            match request {
                LineRequest::Dial(number) => console.calling = Some(number),
                LineRequest::Answer => console.answering = true,
                LineRequest::HangUp => {
                    console.calling = None;
                    console.answering = false;
                }
            }
        }
    }
    let ring = |caller: &mut Console, callee: &mut Console| {
        if caller.calling.is_some() && callee.answering {
            caller.calling = None;
            callee.answering = false;
            caller
                .core
                .fns_modem()
                .unwrap()
                .line_event(LineEvent::Connected);
            callee
                .core
                .fns_modem()
                .unwrap()
                .line_event(LineEvent::Connected);
        }
    };
    ring(a, b);
    ring(b, a);
    let from_a = a.core.fns_modem().unwrap().take_tx();
    let from_b = b.core.fns_modem().unwrap().take_tx();
    a.sent += from_a.len();
    b.sent += from_b.len();
    b.core.fns_modem().unwrap().push_rx(&from_a);
    a.core.fns_modem().unwrap().push_rx(&from_b);
}

#[test]
fn two_consoles_play_smb_over_the_modem() {
    let Ok(path) = std::env::var("ZAXNES_SMBFCNS") else {
        return;
    };
    let image = fns_image(&std::fs::read(path).unwrap());
    let mut dialer = Console::new(&image);
    let mut answerer = Console::new(&image);
    // To SMB's title, two players, Start: the call screen. The answerer picks "answer" first.
    for console in [&mut answerer, &mut dialer] {
        console.frames(180, 0);
        console.press(SELECT);
        console.press(START);
        console.frames(60, 0);
    }
    answerer.press(DOWN);
    answerer.press(A);
    dialer.press(UP);
    dialer.press(A);
    for _ in 0..1800 {
        dialer.core.run_frame(0);
        answerer.core.run_frame(0);
        wire(&mut dialer, &mut answerer);
    }
    // SMB's OperMode ($0770): 1 is the game itself, reached only once the link started it.
    for console in [&mut dialer, &mut answerer] {
        assert_eq!(1, console.core.read_memory(0x0770), "SMB is in its game");
    }
    // The dialer is player one: it holds Right, and Mario walks right on both screens, the
    // answerer's from the inputs the line brings (later, by the line's delay).
    let x = |console: &mut Console| console.core.read_memory(0x0086);
    let before = (x(&mut dialer), x(&mut answerer));
    for _ in 0..90 {
        dialer.core.run_frame(0x80);
        answerer.core.run_frame(0);
        wire(&mut dialer, &mut answerer);
    }
    let after = (x(&mut dialer), x(&mut answerer));
    assert!(
        after.0 > before.0 + 40,
        "Mario walks on the dialer: {before:?} -> {after:?}"
    );
    assert!(
        after.1 > before.1 + 40,
        "and on the answerer: {before:?} -> {after:?}"
    );
    let up = |console: &mut Console| console.core.fns_modem().unwrap().in_call();
    assert!(
        up(&mut dialer) && up(&mut answerer),
        "the call is up on both"
    );
    assert!(
        dialer.sent > 0 && answerer.sent > 0,
        "bytes cross both ways: {} and {}",
        dialer.sent,
        answerer.sent
    );
}

/// What Zaxnes's host does once a frame (`emulation/host/fns_link.rs`): the modem's requests
/// open or close a call to the server, its bytes go out, the call's events come back.
struct Line {
    client: Option<zax_fns_server::LinkClient>,
    address: String,
    number: &'static str,
}

impl Line {
    fn advance(&mut self, core: &mut NesCore) {
        use zax_fns_server::ClientEvent;
        let modem = core.fns_modem().unwrap();
        for request in modem.take_requests() {
            self.client = match request {
                LineRequest::Dial(number) => {
                    Some(zax_fns_server::LinkClient::dial(&self.address, &number))
                }
                LineRequest::Answer => Some(zax_fns_server::LinkClient::answer(
                    &self.address,
                    self.number,
                )),
                LineRequest::HangUp => None,
            };
        }
        let Some(client) = self.client.as_mut() else {
            return;
        };
        client.send(&modem.take_tx());
        for event in client.poll() {
            match event {
                ClientEvent::Connected => modem.line_event(LineEvent::Connected),
                ClientEvent::Data(bytes) => modem.push_rx(&bytes),
                ClientEvent::Failed(_) => modem.line_event(LineEvent::Failed(0x0D)),
                ClientEvent::Closed => modem.line_event(LineEvent::Closed),
            }
        }
    }
}

/// The same game, through the real server on this machine: the answering console waits on the
/// number SMB-FCNS dials, the switchboard joins the two calls, and the bytes cross sockets.
#[test]
fn two_consoles_play_smb_through_the_server() {
    let Ok(path) = std::env::var("ZAXNES_SMBFCNS") else {
        return;
    };
    let config = zax_fns_server::ServerConfig {
        listen: "127.0.0.1:0".into(),
        fallback: None,
        ..zax_fns_server::ServerConfig::default()
    };
    let server = zax_fns_server::Server::start(config, std::sync::Arc::new(|_: &str| {})).unwrap();
    let address = server.address().to_string();
    let image = fns_image(&std::fs::read(path).unwrap());
    let mut dialer = Console::new(&image);
    let mut answerer = Console::new(&image);
    // SMB-FCNS dials "B1 0356026222": every digit counts, "10356026222".
    let mut lines = [
        Line {
            client: None,
            address: address.clone(),
            number: "1234",
        },
        Line {
            client: None,
            address,
            number: "10356026222",
        },
    ];
    for console in [&mut answerer, &mut dialer] {
        console.frames(180, 0);
        console.press(SELECT);
        console.press(START);
        console.frames(60, 0);
    }
    answerer.press(DOWN);
    answerer.press(A);
    lines[1].advance(&mut answerer.core);
    // The answerer's wait reaches the server before the dial does.
    std::thread::sleep(std::time::Duration::from_millis(300));
    dialer.press(UP);
    dialer.press(A);
    for _ in 0..1800 {
        dialer.core.run_frame(0);
        answerer.core.run_frame(0);
        lines[0].advance(&mut dialer.core);
        lines[1].advance(&mut answerer.core);
        // Real time for the sockets: a frame's worth, roughly.
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    for console in [&mut dialer, &mut answerer] {
        assert_eq!(1, console.core.read_memory(0x0770), "SMB is in its game");
    }
    let x = |console: &mut Console| console.core.read_memory(0x0086);
    let before = (x(&mut dialer), x(&mut answerer));
    for _ in 0..120 {
        dialer.core.run_frame(0x80);
        answerer.core.run_frame(0);
        lines[0].advance(&mut dialer.core);
        lines[1].advance(&mut answerer.core);
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    let after = (x(&mut dialer), x(&mut answerer));
    assert!(
        after.0 > before.0 + 40,
        "Mario walks on the dialer: {before:?} -> {after:?}"
    );
    assert!(
        after.1 > before.1 + 40,
        "and on the answerer: {before:?} -> {after:?}"
    );
}
