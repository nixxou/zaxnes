//! Lot SMC-LIVE: Super Mario Club against the server's `smc` service, end to end: the
//! cartridge's own code registers a member number, picks its connection, dials, logs in with
//! its PIN and walks the site's menus, each page served by the service, in English (the
//! built-in translation pack).
//!
//! Neither the cartridge nor the kanji ROM is in the repository: set `ZAXNES_SMC` to the dump
//! (iNES 1.0, CRC FA6F1C3F) and `ZAXNES_FNS_KANJI` to the LH5323M1 image. Without them the
//! test returns at once.
#![cfg(feature = "board-fns")]
#![allow(clippy::unwrap_used, clippy::expect_used)]

use zax_fns_server::services::smc::Smc;
use zax_fns_server::services::Service;
use zax_nes::cartridges::mappers::{LineEvent, LineRequest};
use zax_nes::NesCore;

const A: u16 = 0x01;
const B: u16 = 0x02;
const START: u16 = 0x08;
const DOWN: u16 = 0x20;

/// The dump made a NES 2.0 mapper 1 submapper 6 image with the network system's RAM, the
/// kanji ROM appended as its CHR-ROM.
fn image(dump: &[u8], kanji: &[u8]) -> Vec<u8> {
    let mut image = dump.to_vec();
    image[6] = (image[6] & 0xF0) | 0x02;
    image[7] = (image[7] & 0xF0) | 0x08;
    image[8] = 0x60;
    image[9] = 0;
    image[10] = 0x90;
    image[11] = 0x07;
    image.extend_from_slice(kanji);
    image
}

/// When the menus start: the login is over by then.
const MENUS: usize = 6400;

/// The pad's word and the keypad's at one frame of the script.
fn inputs(frame: usize) -> (u16, u16) {
    // Title, member number form, its Execute, the connection form (DDX-TP), its confirmation,
    // the welcome; after the PIN, Execute. Then B for the contents, down twice to "By Genre",
    // A; B again, down once, A ("Full Calendar").
    let pad = [
        (300, START),
        (600, A),
        (900, A),
        (1000, A),
        (1300, A),
        (1600, A),
        (1900, A),
        (2200, A),
        (2500, A),
        (2800, A),
        (5300, A),
        (MENUS, B),
        (6900, DOWN),
        (7200, DOWN),
        (7500, A),
        (8400, B),
        (8800, DOWN),
        (9100, A),
    ]
    .iter()
    .find(|(at, _)| frame >= *at && frame < *at + 6)
    .map_or(0, |p| p.1);
    // Member number 12345678, then PIN 1234, one key every 14 frames.
    let typed = |start: usize, digits: &str| {
        frame
            .checked_sub(start)
            .filter(|since| since % 14 < 6 && since / 14 < digits.len())
            .map(|since| 1 << (digits.as_bytes()[since / 14] - b'0'))
    };
    let keypad = typed(700, "12345678")
        .or_else(|| typed(5100, "1234"))
        .unwrap_or(0);
    (pad, keypad)
}

#[test]
fn super_mario_club_logs_in_and_walks_the_menus() {
    let (Ok(dump), Ok(kanji)) = (
        std::env::var("ZAXNES_SMC"),
        std::env::var("ZAXNES_FNS_KANJI"),
    ) else {
        return;
    };
    let mut core = NesCore::new();
    let load = core.load_rom(
        &image(
            &std::fs::read(dump).unwrap(),
            &std::fs::read(kanji).unwrap(),
        ),
        "smc.nes",
    );
    assert!(load.success, "{:?}", load.error);
    // The English translation's pack takes the packaged cartridge by its signatures, on by
    // default: the run below plays the translated game (its records keep their places).
    assert!(
        core.hack_options().iter().any(|option| option.key == "english"),
        "the translation pack does not apply"
    );

    let service = Smc::new().unwrap();
    let mut session = service.open();
    let mut dialed = Vec::new();
    let mut connect_at = None;
    let mut hang_ups = 0;
    // Replies before the PIN (the welcome), during the login, in the menus.
    let mut replies = [0; 3];
    for frame in 0..9800 {
        let (pad, keypad) = inputs(frame);
        core.input_ports_mut().set_fns_keypad(Some(keypad));
        core.run_frame(pad);
        let modem = core.fns_modem().unwrap();
        for request in modem.take_requests() {
            match request {
                LineRequest::Dial(number) => {
                    dialed.push(number);
                    session = service.open();
                    connect_at = Some(frame + 30);
                }
                LineRequest::HangUp => hang_ups += 1,
                LineRequest::Answer => panic!("Super Mario Club does not answer calls"),
            }
        }
        if connect_at == Some(frame) {
            modem.line_event(LineEvent::Connected);
            for reply in session.connected() {
                modem.push_rx(&reply.bytes);
            }
        }
        let sent = modem.take_tx();
        if !sent.is_empty() {
            let stage = match frame {
                f if f < 5100 => 0,
                f if f < MENUS => 1,
                _ => 2,
            };
            for reply in session.received(&sent) {
                replies[stage] += 1;
                modem.push_rx(&reply.bytes);
            }
        }
    }
    // DDX-TP's access number, as the cartridge has it.
    assert_eq!(dialed, ["1630607814413"]);
    assert_eq!(hang_ups, 0, "the call holds through the menus");
    assert!(
        replies.iter().all(|&n| n > 0),
        "replies by stage: {replies:?}"
    );
}
