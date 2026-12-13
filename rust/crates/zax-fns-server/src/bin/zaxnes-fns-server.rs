//! `zaxnes-fns-server`: the Famicom Network System server of Zaxnes, alone, to run on a
//! machine online. Consoles (Zaxnes with a Famicom Network System cartridge) dial its address.
//!
//! ```text
//! zaxnes-fns-server [--listen ADDRESS:PORT] [--allow RANGES] [--config FILE] [--site FOLDER]
//!                   [--smc-live [CACHE]] [--print-config]
//! ```
//!
//! Without `--config` it serves the default configuration (every address, port 7451, the
//! echo test service on 0000, console-to-console calls allowed, calls from this machine
//! only). `--allow` says who may call: `local`, `lan`, `*` or address ranges such as
//! `203.0.113.0/24`, separated by commas. `--print-config` writes that
//! configuration as JSON, to start a file from. `--site` serves Super Mario Club from a folder
//! laid out like the crate's `smc-site` instead of the built-in content. `--smc-live` serves
//! Nintendo's current games and news instead (fetched from nintendo.com every 6 hours, kept
//! in CACHE, by default a file of the temporary folder); `--site` is then the base they are laid
//! over.

use std::process::ExitCode;
use std::sync::Arc;

use zax_fns_server::{Server, ServerConfig};

fn main() -> ExitCode {
    let mut config = ServerConfig::default();
    let mut args = std::env::args().skip(1).peekable();
    let mut listen = None;
    let mut allow = None;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--config" => match args.next().map(|p| ServerConfig::load(p.as_ref())) {
                Some(Ok(loaded)) => config = loaded,
                Some(Err(error)) => {
                    eprintln!("{error}");
                    return ExitCode::FAILURE;
                }
                None => return usage(),
            },
            "--site" => match args.next() {
                Some(folder) => config.smc_site = Some(folder.into()),
                None => return usage(),
            },
            "--smc-live" => {
                config.smc_live = true;
                if args.peek().is_some_and(|next| !next.starts_with("--")) {
                    config.smc_cache = args.next().map(Into::into);
                }
            }
            "--allow" => match args.next() {
                Some(ranges) => allow = Some(ranges),
                None => return usage(),
            },
            "--listen" => match args.next() {
                Some(address) => listen = Some(address),
                None => return usage(),
            },
            "--print-config" => {
                println!("{}", config.to_json());
                return ExitCode::SUCCESS;
            }
            _ => return usage(),
        }
    }
    if let Some(address) = listen {
        config.listen = address;
    }
    if let Some(ranges) = allow {
        config.allowed = ranges;
    }
    let log = Arc::new(|line: &str| println!("{line}"));
    match Server::start(config, log) {
        Ok(_server) => loop {
            std::thread::park();
        },
        Err(error) => {
            eprintln!("cannot listen: {error}");
            ExitCode::FAILURE
        }
    }
}

fn usage() -> ExitCode {
    eprintln!(
        "usage: zaxnes-fns-server [--listen ADDRESS:PORT] [--allow RANGES] [--config FILE] \
         [--site FOLDER] [--smc-live [CACHE]] [--print-config]"
    );
    ExitCode::FAILURE
}
