//! The Wii Remotes paired with Windows' own Bluetooth by the program (lot WIIMOTE, owner request
//! of 2026-12-05): a search on a thread of its own, started by the player or kept going, that
//! links the remotes found; what it last did, and the remotes Windows remembers.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};

use zax_platform::input::wiimote::windows_pair::{self, Address, How, Known};

/// How long a search the player starts lasts.
const SEARCH: Duration = Duration::from_secs(25);
/// How long a remote just linked is left alone by the next looks: it may still be connecting.
const SETTLING: Duration = Duration::from_secs(15);
/// The rest between two looks.
const REST: Duration = Duration::from_millis(500);
/// How long the list of the remotes Windows remembers is kept before it is read again.
const KNOWN_AGE: Duration = Duration::from_secs(3);

/// What the search last did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Note {
    /// Windows has no Bluetooth adapter of its own.
    NoRadio,
    /// A remote was linked.
    Linked(Address, How),
    /// A remote answered but could not be linked; the system's error code.
    Failed(Address, u32),
    /// The search the player started ended with no remote.
    Nothing,
}

/// The search's thread.
#[derive(Debug)]
struct Worker {
    stop: Arc<AtomicBool>,
    notes: Receiver<Note>,
}

impl Drop for Worker {
    fn drop(&mut self) {
        // The thread ends after the look in progress.
        self.stop.store(true, Ordering::Relaxed);
    }
}

/// The search and what it knows.
#[derive(Debug, Default)]
pub struct PairingRunner {
    worker: Option<Worker>,
    until: Option<Instant>,
    note: Option<Note>,
    known: Vec<Known>,
    radio: bool,
    known_at: Option<Instant>,
}

impl PairingRunner {
    /// Each frame: the search started or stopped (`always`: kept going whatever the player
    /// asked), its notes taken.
    pub fn follow(&mut self, always: bool) {
        let now = Instant::now();
        if self.until.is_some_and(|until| now >= until) {
            self.until = None;
            self.note.get_or_insert(Note::Nothing);
        }
        let wanted = always || self.until.is_some();
        if wanted && self.worker.is_none() {
            self.worker = Some(start());
        } else if !wanted {
            self.worker = None;
        }
        let Some(worker) = &self.worker else {
            return;
        };
        while let Ok(note) = worker.notes.try_recv() {
            self.note = Some(note);
            if matches!(note, Note::Linked(..)) {
                // What the player asked for is done.
                self.until = None;
                self.known_at = None;
            }
        }
    }

    /// The player asks for a search.
    pub fn search(&mut self) {
        self.until = Some(Instant::now() + SEARCH);
        self.note = None;
    }

    /// Whether a search the player asked for is going on.
    #[must_use]
    pub const fn searching(&self) -> bool {
        self.until.is_some()
    }

    /// What the search last did.
    #[must_use]
    pub const fn note(&self) -> Option<Note> {
        self.note
    }

    /// Whether Windows has a Bluetooth adapter, and the remotes it remembers; read again every
    /// few seconds.
    pub fn known(&mut self) -> (bool, &[Known]) {
        let now = Instant::now();
        if self
            .known_at
            .is_none_or(|at| now.duration_since(at) >= KNOWN_AGE)
        {
            self.known_at = Some(now);
            self.radio = windows_pair::has_radio();
            self.known = windows_pair::remembered();
        }
        (self.radio, &self.known)
    }

    /// Makes Windows forget a remote.
    pub fn forget(&mut self, address: Address) {
        let _ = windows_pair::forget(address);
        self.known_at = None;
    }
}

fn start() -> Worker {
    let stop = Arc::new(AtomicBool::new(false));
    let (sender, notes) = channel();
    let flag = Arc::clone(&stop);
    let spawned = std::thread::Builder::new()
        .name("wiimote-pairing".to_owned())
        .spawn(move || look(&flag, &sender));
    if spawned.is_err() {
        stop.store(true, Ordering::Relaxed);
    }
    Worker { stop, notes }
}

/// The thread: one look after another until it is told to stop.
fn look(stop: &AtomicBool, notes: &Sender<Note>) {
    let mut recent: Vec<(Address, Instant)> = Vec::new();
    while !stop.load(Ordering::Relaxed) {
        recent.retain(|(_, at)| at.elapsed() < SETTLING);
        let settling: Vec<Address> = recent.iter().map(|(address, _)| *address).collect();
        let mut rest = REST;
        let sent = match windows_pair::round(&settling) {
            None => {
                // No adapter: no hurry to look again.
                rest = Duration::from_secs(5);
                notes.send(Note::NoRadio).is_ok()
            }
            Some(round) => {
                let mut sent = true;
                for (address, how) in round.linked {
                    recent.push((address, Instant::now()));
                    sent &= notes.send(Note::Linked(address, how)).is_ok();
                }
                if let Some((address, code)) = round.failed {
                    sent &= notes.send(Note::Failed(address, code)).is_ok();
                }
                sent
            }
        };
        if !sent {
            break;
        }
        let rested = Instant::now();
        while rested.elapsed() < rest && !stop.load(Ordering::Relaxed) {
            std::thread::sleep(Duration::from_millis(100));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_search_that_is_not_asked_for_does_not_run() {
        let mut runner = PairingRunner::default();
        runner.follow(false);
        assert!(!runner.searching());
        assert!(runner.worker.is_none());
        assert_eq!(None, runner.note());
    }

    #[test]
    fn a_search_that_ran_out_says_it_found_nothing() {
        let mut runner = PairingRunner {
            until: Some(Instant::now()),
            ..PairingRunner::default()
        };
        runner.follow(false);
        assert!(!runner.searching());
        assert_eq!(Some(Note::Nothing), runner.note());
    }
}
