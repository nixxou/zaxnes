//! Lot FNS-MODEM: the Famicom Network System's modem in the libretro core. The frontend has no
//! place for a server address, so the environment gives it: `ZAXNES_FNS_SERVER` (`host:port`,
//! default `127.0.0.1:7451`, a `zaxnes-fns-server` or a Zaxnes running its server) and
//! `ZAXNES_FNS_NUMBER` (the number this console answers to, default `1234`).

use zax_fns_server::{ClientEvent, LinkClient, Verdict, DEFAULT_PORT};
use zax_nes::cartridges::mappers::{LineEvent, LineRequest};
use zax_nes::NesCore;

/// The modem's connection, if a call is placed, up or awaited.
#[derive(Default)]
pub struct FnsLink {
    client: Option<LinkClient>,
}

fn server() -> String {
    std::env::var("ZAXNES_FNS_SERVER")
        .ok()
        .filter(|address| !address.trim().is_empty())
        .map_or_else(
            || format!("127.0.0.1:{DEFAULT_PORT}"),
            |address| {
                if address.contains(':') {
                    address
                } else {
                    format!("{address}:{DEFAULT_PORT}")
                }
            },
        )
}

impl FnsLink {
    /// Once a frame: what the modem asks, its bytes, and what the line did.
    pub fn advance(&mut self, nes: &mut NesCore) {
        let Some(modem) = nes.fns_modem() else {
            self.client = None;
            return;
        };
        for request in modem.take_requests() {
            match request {
                LineRequest::Dial(number) => {
                    self.client = Some(LinkClient::dial(&server(), &number));
                }
                LineRequest::Answer => {
                    let number =
                        std::env::var("ZAXNES_FNS_NUMBER").unwrap_or_else(|_| "1234".to_owned());
                    self.client = Some(LinkClient::answer(&server(), &number));
                }
                LineRequest::HangUp => self.client = None,
            }
        }
        let Some(client) = self.client.as_mut() else {
            return;
        };
        client.send(&modem.take_tx());
        let mut ended = false;
        for event in client.poll() {
            match event {
                ClientEvent::Connected => modem.line_event(LineEvent::Connected),
                ClientEvent::Data(bytes) => modem.push_rx(&bytes),
                ClientEvent::Failed(verdict) => {
                    let status = match verdict {
                        Some(Verdict::Busy) => 0x09,
                        Some(Verdict::NoAnswer) => 0x0D,
                        _ => 0x0E,
                    };
                    modem.line_event(LineEvent::Failed(status));
                    ended = true;
                }
                ClientEvent::Closed => {
                    modem.line_event(LineEvent::Closed);
                    ended = true;
                }
            }
        }
        if ended {
            self.client = None;
        }
    }
}
