//! The caller's side: one call from Zaxnes to a server, run on its own thread so that the
//! emulator only polls ([`LinkClient::poll`]) and sends ([`LinkClient::send`]) once a frame.

use std::io::{self, Read, Write};
use std::net::{Shutdown, TcpStream, ToSocketAddrs};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use crate::link::{read_line, Greeting, Verdict};

/// How long a server has to accept the connection.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);

/// What became of a call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClientEvent {
    /// The number answered (a dial), or a call came in (an answer).
    Connected,
    /// The call was not made: the server's verdict, or `None` when no server could be reached.
    Failed(Option<Verdict>),
    /// Bytes from the far end.
    Data(Vec<u8>),
    /// The far end hung up, or the connection dropped.
    Closed,
}

/// One call in progress.
pub struct LinkClient {
    events: Receiver<ClientEvent>,
    stream: Arc<Mutex<Option<TcpStream>>>,
}

impl LinkClient {
    /// Calls `number` through the server at `address` (`host:port`).
    #[must_use]
    pub fn dial(address: &str, number: &str) -> Self {
        Self::start(address, Greeting::Dial(number.to_owned()))
    }

    /// Calls `number` through the server at `address`, saying the caller's own number `from`
    /// (an empty one is not said).
    #[must_use]
    pub fn dial_from(address: &str, number: &str, from: &str) -> Self {
        if crate::link::normalize(from).is_empty() {
            return Self::dial(address, number);
        }
        Self::start(address, Greeting::DialFrom(number.to_owned(), from.to_owned()))
    }

    /// Waits for calls to `number` at the server at `address`.
    #[must_use]
    pub fn answer(address: &str, number: &str) -> Self {
        Self::start(address, Greeting::Answer(number.to_owned()))
    }

    fn start(address: &str, greeting: Greeting) -> Self {
        let (sender, events) = mpsc::channel();
        let stream = Arc::new(Mutex::new(None));
        let slot = Arc::clone(&stream);
        let address = address.to_owned();
        let spawned = thread::Builder::new()
            .name("fns-link".into())
            .spawn(move || {
                let event = match open(&address, &greeting) {
                    Ok((reader, verdict)) => {
                        if matches!(verdict, Verdict::Connect | Verdict::Ring) {
                            if let Ok(writer) = reader.try_clone() {
                                *slot.lock().unwrap_or_else(PoisonError::into_inner) = Some(writer);
                            }
                            let _ = sender.send(ClientEvent::Connected);
                            receive(reader, &sender);
                            ClientEvent::Closed
                        } else {
                            ClientEvent::Failed(Some(verdict))
                        }
                    }
                    Err(_) => ClientEvent::Failed(None),
                };
                let _ = sender.send(event);
            });
        if spawned.is_err() {
            let (sender, failed) = mpsc::channel();
            let _ = sender.send(ClientEvent::Failed(None));
            return Self {
                events: failed,
                stream,
            };
        }
        Self { events, stream }
    }

    /// What happened since the last poll, never blocking.
    pub fn poll(&mut self) -> Vec<ClientEvent> {
        let mut events = Vec::new();
        while let Ok(event) = self.events.try_recv() {
            events.push(event);
        }
        events
    }

    /// Sends bytes to the far end; nothing happens before the call is up or after it ended.
    pub fn send(&mut self, bytes: &[u8]) {
        if bytes.is_empty() {
            return;
        }
        let mut slot = self.stream.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(stream) = slot.as_mut() {
            if stream.write_all(bytes).is_err() {
                *slot = None;
            }
        }
    }

    /// Hangs up.
    pub fn hang_up(&mut self) {
        if let Some(stream) = self
            .stream
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
        {
            let _ = stream.shutdown(Shutdown::Both);
        }
    }
}

impl Drop for LinkClient {
    fn drop(&mut self) {
        self.hang_up();
    }
}

fn open(address: &str, greeting: &Greeting) -> io::Result<(TcpStream, Verdict)> {
    let mut last = io::Error::new(io::ErrorKind::NotFound, "no address");
    for socket in address.to_socket_addrs()? {
        match TcpStream::connect_timeout(&socket, CONNECT_TIMEOUT) {
            Ok(mut stream) => {
                stream.set_nodelay(true)?;
                stream.write_all(greeting.line().as_bytes())?;
                let verdict = Verdict::parse(&read_line(&mut stream)?)
                    .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
                return Ok((stream, verdict));
            }
            Err(error) => last = error,
        }
    }
    Err(last)
}

fn receive(mut stream: TcpStream, sender: &mpsc::Sender<ClientEvent>) {
    let mut buffer = [0; 512];
    while let Ok(read) = stream.read(&mut buffer) {
        if read == 0
            || sender
                .send(ClientEvent::Data(buffer[..read].to_vec()))
                .is_err()
        {
            break;
        }
    }
}
