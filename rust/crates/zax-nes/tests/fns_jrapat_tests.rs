//! Lot FNS-MODEM: JRA-PAT against the server's `jrapat` service, end to end: the cartridge's own
//! code registers a subscriber over the modem.
//!
//! Neither the cartridge nor the kanji ROM is in the repository: set `ZAXNES_JRAPAT` to the
//! dump (rev 6, iNES 1.0, CRC E4F4FAFA) and `ZAXNES_FNS_KANJI` to the LH5323M1 image. Without
//! them the test returns at once.
#![cfg(feature = "board-fns")]
#![allow(clippy::unwrap_used, clippy::expect_used)]

use zax_fns_server::services::jrapat::JraPat;
use zax_fns_server::services::Service;
use zax_nes::cartridges::mappers::{LineEvent, LineRequest};
use zax_nes::NesCore;

const A: u16 = 0x01;
const LEFT: u16 = 0x40;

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

/// The pad's word and the keypad's at one frame of the script.
fn inputs(frame: usize) -> (u16, u16) {
    // Title, the "registration needed" screen, the form, then Yes on the confirmation.
    let pad = [(400, A), (1600, A), (1700, LEFT), (1730, A)]
        .iter()
        .find(|(at, _)| frame >= *at && frame < *at + 6)
        .map_or(0, |p| p.1);
    // Subscriber 12345678, password 1234, date 1970/01/01, centre 0312345678; the form moves
    // from field to field by itself.
    const DIGITS: &str = "123456781234197001010312345678";
    let keypad = frame
        .checked_sub(950)
        .filter(|since| since % 20 < 4 && since / 20 < DIGITS.len())
        .map_or(0, |since| 1 << (DIGITS.as_bytes()[since / 20] - b'0'));
    (pad, keypad)
}

#[test]
fn jra_pat_registers_a_subscriber() {
    let (Ok(dump), Ok(kanji)) = (
        std::env::var("ZAXNES_JRAPAT"),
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
        "jrapat.nes",
    );
    assert!(load.success, "{:?}", load.error);

    let mut session = JraPat.open();
    let mut dialed = None;
    let mut connect_at = None;
    let mut hung_up = None;
    let mut replies = 0;
    for frame in 0..2600 {
        let (pad, keypad) = inputs(frame);
        core.input_ports_mut().set_fns_keypad(Some(keypad));
        core.run_frame(pad);
        let modem = core.fns_modem().unwrap();
        for request in modem.take_requests() {
            match request {
                LineRequest::Dial(number) => {
                    dialed = Some(number);
                    connect_at = Some(frame + 30);
                }
                LineRequest::HangUp => hung_up = hung_up.or(Some(frame)),
                LineRequest::Answer => panic!("JRA-PAT does not answer calls"),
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
            for reply in session.received(&sent) {
                replies += 1;
                modem.push_rx(&reply.bytes);
            }
        }
    }
    assert_eq!(dialed.as_deref(), Some("0312345678"));
    assert_eq!(replies, 1, "one request, one reply");
    assert!(hung_up.is_some(), "the cartridge hangs up once registered");
    // The reply's result code (`$A6DD` reads it into `$0595`/`$0596`) is `0000`, and no error
    // code ("39...") was written for the error screen (`$0680`): "registration complete".
    let ram = core.bus_mut().ram_mut();
    assert_eq!((ram[0x595], ram[0x596]), (0, 0));
    assert_ne!(&ram[0x680..0x682], b"39");
}
