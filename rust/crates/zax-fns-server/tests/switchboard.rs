//! The server end to end, over real sockets on this machine: the echo service, two consoles
//! calling each other, and the verdicts when nothing answers.
#![allow(clippy::unwrap_used)]

use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use zax_fns_server::link::Verdict;
use zax_fns_server::{ClientEvent, LinkClient, Server, ServerConfig};

fn server() -> Server {
    let config = ServerConfig {
        listen: "127.0.0.1:0".into(),
        fallback: None,
        ..ServerConfig::default()
    };
    Server::start(config, Arc::new(|_: &str| {})).unwrap()
}

/// Polls `client` until `done` says the events gathered are enough, for up to 5 s.
fn gather(client: &mut LinkClient, done: impl Fn(&[ClientEvent]) -> bool) -> Vec<ClientEvent> {
    let start = Instant::now();
    let mut events = Vec::new();
    while !done(&events) && start.elapsed() < Duration::from_secs(5) {
        events.extend(client.poll());
        thread::sleep(Duration::from_millis(5));
    }
    events
}

fn data(events: &[ClientEvent]) -> Vec<u8> {
    events
        .iter()
        .filter_map(|e| match e {
            ClientEvent::Data(bytes) => Some(bytes.clone()),
            _ => None,
        })
        .flatten()
        .collect()
}

#[test]
fn the_echo_service_sends_com_then_echoes() {
    let server = server();
    let mut client = LinkClient::dial(&server.address().to_string(), "0000");
    let events = gather(&mut client, |e| data(e).ends_with(b"COM\r\n"));
    assert_eq!(Some(&ClientEvent::Connected), events.first());
    client.send(b"HELLO\x03");
    let events = gather(&mut client, |e| data(e) == b"HELLO\x03");
    assert_eq!(b"HELLO\x03".to_vec(), data(&events));
}

#[test]
fn two_consoles_call_each_other() {
    let server = server();
    let address = server.address().to_string();
    let mut answering = LinkClient::answer(&address, "5555");
    thread::sleep(Duration::from_millis(200));
    let mut dialing = LinkClient::dial(&address, "55-55");
    assert!(gather(&mut dialing, |e| !e.is_empty()).contains(&ClientEvent::Connected));
    assert!(gather(&mut answering, |e| !e.is_empty()).contains(&ClientEvent::Connected));
    dialing.send(b"PING");
    assert_eq!(
        b"PING".to_vec(),
        data(&gather(&mut answering, |e| data(e).len() >= 4))
    );
    answering.send(b"PONG");
    assert_eq!(
        b"PONG".to_vec(),
        data(&gather(&mut dialing, |e| data(e).len() >= 4))
    );
    dialing.hang_up();
    assert!(
        gather(&mut answering, |e| e.contains(&ClientEvent::Closed)).contains(&ClientEvent::Closed)
    );
}

#[test]
fn nothing_answers_an_unknown_number() {
    let server = server();
    let mut client = LinkClient::dial(&server.address().to_string(), "1234");
    let events = gather(&mut client, |e| !e.is_empty());
    assert_eq!(vec![ClientEvent::Failed(Some(Verdict::NoAnswer))], events);
}

/// A caller outside the allowed addresses is hung up on before its greeting is read.
#[test]
fn a_caller_not_allowed_is_refused() {
    let config = ServerConfig {
        listen: "127.0.0.1:0".into(),
        allowed: "203.0.113.0/24".into(),
        ..ServerConfig::default()
    };
    let server = Server::start(config, Arc::new(|_: &str| {})).unwrap();
    let mut client = LinkClient::dial(&server.address().to_string(), "0000");
    let events = gather(&mut client, |e| !e.is_empty());
    assert!(!events.contains(&ClientEvent::Connected), "{events:?}");
}

/// A list of allowed addresses the server cannot read stops it from starting.
#[test]
fn a_wrong_allowed_list_is_an_error() {
    let config = ServerConfig {
        listen: "127.0.0.1:0".into(),
        allowed: "local, nowhere".into(),
        ..ServerConfig::default()
    };
    assert!(Server::start(config, Arc::new(|_: &str| {})).is_err());
}

#[test]
fn no_server_is_a_failed_call() {
    let mut client = LinkClient::dial("127.0.0.1:1", "0000");
    let events = gather(&mut client, |e| !e.is_empty());
    assert_eq!(vec![ClientEvent::Failed(None)], events);
}

/// Super Mario Club over the network: any other number leads to it, it sends the "COM" CPU2
/// waits for, then answers the card's login frame with "0002".
#[test]
fn super_mario_club_answers_a_login() {
    let config = ServerConfig {
        listen: "127.0.0.1:0".into(),
        ..ServerConfig::default()
    };
    let server = Server::start(config, Arc::new(|_: &str| {})).unwrap();
    let mut client = LinkClient::dial(&server.address().to_string(), "0570123456");
    gather(&mut client, |e| data(e).ends_with(b"COM\r\n"));
    client.send(&zax_fns_server::smc::card_frame(b"0001000000F3437974000100200"));
    let reply = data(&gather(&mut client, |e| data(e).ends_with(b"\x03")));
    assert_eq!(b"10035000400002", &reply[..14]);
}
