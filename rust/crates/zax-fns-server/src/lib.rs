//! Lot FNS-MODEM: the far end of the Famicom Network System's modem.
//!
//! The Famicom Network System dialed servers over the phone at 1200 bit/s (Super Mario Club,
//! JRA-PAT, the Famicom Trade brokers...). They are all gone. Zaxnes emulates the adapter's
//! communication controller (`zax_nes::cartridges::mappers::FnsModem`) and, instead of a phone
//! line, opens a TCP connection to a server built from this crate, which answers the number
//! dialed:
//!
//! * with a **built-in service** ([`service`]), the far end of one of the old services rebuilt
//!   from the cartridges' own code;
//! * or with **another console**: a Zaxnes that asked to answer that number, the two bridged
//!   byte for byte (what two consoles on one phone line do, as FCNS-Messenger and SMB-FCNS
//!   use it).
//!
//! [`services`] holds one module per service; [`link`] is the protocol between Zaxnes and the server, [`server`] the switchboard,
//! [`client`] the side Zaxnes dials with, [`config`] what a server serves. The binary
//! `zaxnes-fns-server` runs a server alone, to put online without Zaxnes.

pub mod allow;
pub mod client;
pub mod config;
pub mod link;
pub mod server;
pub mod services;

pub use services::smc;

pub use client::{ClientEvent, LinkClient};
pub use config::{JraPatConfig, ServerConfig};
pub use link::{Greeting, Verdict, DEFAULT_PORT};
pub use server::Server;
