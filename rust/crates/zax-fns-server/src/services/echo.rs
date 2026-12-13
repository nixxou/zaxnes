//! The test service.

use super::{Reply, Service, Session};

/// The test service: sends the "COM" preamble, then sends back every byte it receives. With
/// FCNS-Messenger dialing it, what is typed comes back.
pub struct Echo;

struct EchoSession;

impl Session for EchoSession {
    fn connected(&mut self) -> Vec<Reply> {
        vec![Reply::now(b"\r\nCOM\r\n".to_vec())]
    }

    fn received(&mut self, bytes: &[u8]) -> Vec<Reply> {
        vec![Reply::now(bytes.to_vec())]
    }
}

impl Service for Echo {
    fn id(&self) -> &'static str {
        "echo"
    }

    fn open(&self) -> Box<dyn Session> {
        Box::new(EchoSession)
    }
}
