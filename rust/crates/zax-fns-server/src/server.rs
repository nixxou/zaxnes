//! The switchboard: accepts calls, leads each number to a service or to a waiting console.

use std::collections::HashMap;
use std::io::{self, Read, Write};
use std::net::{Shutdown, SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use crate::allow::AllowList;
use crate::config::ServerConfig;
use crate::link::{read_line, Greeting, Verdict};
use crate::services::{self as service, Reply, Service};

/// How long a caller has to send its greeting.
const GREETING_TIMEOUT: Duration = Duration::from_secs(10);
/// A call with nothing on it for this long is hung up.
const IDLE_TIMEOUT: Duration = Duration::from_secs(30 * 60);

/// A line of the server's log, given to the logger the server was started with.
pub type Logger = Arc<dyn Fn(&str) + Send + Sync>;

struct Shared {
    config: ServerConfig,
    allowed: AllowList,
    services: Vec<Box<dyn Service>>,
    /// Consoles waiting for a call, by number.
    waiting: Mutex<HashMap<String, TcpStream>>,
    stop: AtomicBool,
    log: Logger,
}

/// A running server; dropping it stops it.
pub struct Server {
    shared: Arc<Shared>,
    address: SocketAddr,
    accept: Option<thread::JoinHandle<()>>,
}

impl Server {
    /// Starts a server on `config.listen` with the built-in services.
    ///
    /// # Errors
    ///
    /// The address cannot be listened on.
    pub fn start(config: ServerConfig, log: Logger) -> io::Result<Self> {
        let services = service::built_in(&config)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        let allowed = AllowList::parse(&config.allowed)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidInput, e))?;
        let listener = TcpListener::bind(&config.listen)?;
        listener.set_nonblocking(true)?;
        let address = listener.local_addr()?;
        let shared = Arc::new(Shared {
            config,
            allowed,
            services,
            waiting: Mutex::new(HashMap::new()),
            stop: AtomicBool::new(false),
            log,
        });
        (shared.log)(&format!(
            "listening on {address}, calls allowed from: {}",
            shared.config.allowed
        ));
        let accept_shared = Arc::clone(&shared);
        let accept = thread::Builder::new()
            .name("fns-accept".into())
            .spawn(move || accept_loop(&listener, &accept_shared))?;
        Ok(Self {
            shared,
            address,
            accept: Some(accept),
        })
    }

    /// The address the server listens on (its port, when the configuration asked for 0).
    #[must_use]
    pub const fn address(&self) -> SocketAddr {
        self.address
    }

    /// Stops accepting calls; calls in progress end when their consoles hang up.
    pub fn stop(&mut self) {
        self.shared.stop.store(true, Ordering::Relaxed);
        if let Some(accept) = self.accept.take() {
            let _ = accept.join();
        }
        let mut waiting = self
            .shared
            .waiting
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        for (_, stream) in waiting.drain() {
            let _ = stream.shutdown(Shutdown::Both);
        }
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        self.stop();
    }
}

fn accept_loop(listener: &TcpListener, shared: &Arc<Shared>) {
    while !shared.stop.load(Ordering::Relaxed) {
        match listener.accept() {
            Ok((stream, peer)) if !shared.allowed.allows(peer.ip()) => {
                (shared.log)(&format!("{peer}: refused, not in the allowed addresses"));
                let _ = stream.shutdown(Shutdown::Both);
            }
            Ok((stream, peer)) => {
                let for_call = Arc::clone(shared);
                let spawned = thread::Builder::new()
                    .name("fns-call".into())
                    .spawn(move || {
                        if let Err(error) = call(stream, &for_call) {
                            (for_call.log)(&format!("{peer}: {error}"));
                        }
                    });
                if spawned.is_err() {
                    (shared.log)("could not start a call thread");
                }
            }
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(50));
            }
            Err(error) => {
                (shared.log)(&format!("accept: {error}"));
                thread::sleep(Duration::from_millis(200));
            }
        }
    }
}

fn call(mut stream: TcpStream, shared: &Shared) -> io::Result<()> {
    stream.set_nonblocking(false)?;
    stream.set_nodelay(true)?;
    stream.set_read_timeout(Some(GREETING_TIMEOUT))?;
    let peer = stream.peer_addr()?;
    let greeting = Greeting::parse(&read_line(&mut stream)?)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    stream.set_read_timeout(Some(IDLE_TIMEOUT))?;
    match greeting {
        Greeting::Dial(number) => dial(stream, &number, None, peer, shared),
        Greeting::DialFrom(number, from) => dial(stream, &number, Some(&from), peer, shared),
        Greeting::Answer(number) => {
            if !shared.config.console_calls {
                stream.write_all(Verdict::NoAnswer.line().as_bytes())?;
                return Ok(());
            }
            let mut waiting = shared
                .waiting
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            if waiting.contains_key(&number) || shared.config.service_for(&number).is_some() {
                drop(waiting);
                stream.write_all(Verdict::Busy.line().as_bytes())?;
                return Ok(());
            }
            (shared.log)(&format!("{peer} waits for calls to {number}"));
            waiting.insert(number, stream);
            Ok(())
        }
    }
}

fn dial(
    mut stream: TcpStream,
    number: &str,
    from: Option<&str>,
    peer: SocketAddr,
    shared: &Shared,
) -> io::Result<()> {
    let service_id = shared.config.service_for(number).map(str::to_owned);
    if let Some(id) = service_id {
        return serve(stream, &id, number, from, peer, shared);
    }
    let answerer = shared
        .waiting
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .remove(number);
    if let Some(mut other) = answerer {
        if other.write_all(Verdict::Ring.line().as_bytes()).is_ok() {
            stream.write_all(Verdict::Connect.line().as_bytes())?;
            (shared.log)(&format!("{peer} called {number}: console to console"));
            bridge(stream, other)?;
            (shared.log)(&format!("{peer}: the call to {number} ended"));
            return Ok(());
        }
    }
    if let Some(id) = shared.config.fallback_service().map(str::to_owned) {
        return serve(stream, &id, number, from, peer, shared);
    }
    (shared.log)(&format!("{peer} called {number}: no answer"));
    stream.write_all(Verdict::NoAnswer.line().as_bytes())
}

fn serve(
    mut stream: TcpStream,
    id: &str,
    number: &str,
    from: Option<&str>,
    peer: SocketAddr,
    shared: &Shared,
) -> io::Result<()> {
    let Some(service) = shared.services.iter().find(|s| s.id() == id) else {
        (shared.log)(&format!(
            "{number} leads to {id:?}, which this server does not have"
        ));
        return stream.write_all(Verdict::NoAnswer.line().as_bytes());
    };
    stream.write_all(Verdict::Connect.line().as_bytes())?;
    (shared.log)(&format!("{peer} called {number}: service {id}"));
    let mut session = service.open_for(from);
    send(&mut stream, session.connected())?;
    let mut buffer = [0; 512];
    loop {
        let read = match stream.read(&mut buffer) {
            Ok(0) => break,
            Ok(read) => read,
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => break,
            Err(error) if error.kind() == io::ErrorKind::TimedOut => break,
            Err(error) => return Err(error),
        };
        send(&mut stream, session.received(&buffer[..read]))?;
    }
    (shared.log)(&format!("{peer}: the call to {number} ended"));
    let _ = stream.shutdown(Shutdown::Both);
    Ok(())
}

fn send(stream: &mut TcpStream, replies: Vec<Reply>) -> io::Result<()> {
    for reply in replies {
        if !reply.delay.is_zero() {
            thread::sleep(reply.delay);
        }
        stream.write_all(&reply.bytes)?;
    }
    stream.flush()
}

/// Two consoles on one line: each one's bytes go to the other until either hangs up.
fn bridge(a: TcpStream, b: TcpStream) -> io::Result<()> {
    let (a2, b2) = (a.try_clone()?, b.try_clone()?);
    let forward = thread::Builder::new()
        .name("fns-bridge".into())
        .spawn(move || pump(a2, b2))?;
    pump(b, a);
    let _ = forward.join();
    Ok(())
}

fn pump(mut from: TcpStream, mut to: TcpStream) {
    let mut buffer = [0; 512];
    while let Ok(read) = from.read(&mut buffer) {
        if read == 0 || to.write_all(&buffer[..read]).is_err() {
            break;
        }
    }
    let _ = from.shutdown(Shutdown::Both);
    let _ = to.shutdown(Shutdown::Both);
}
