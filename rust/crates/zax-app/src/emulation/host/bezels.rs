//! Lot BEZELS (owner request, 2026-11-27): the host's bezel downloader, which the interface asks
//! to download every bezel at once and the display asks for the game's bezel
//! ([`crate::bezels`]). It is made the first time it is wanted: nothing goes to the network
//! before.

use std::sync::Arc;

use crate::bezels::{Bezel, Downloader};
use crate::emulation::game_catalog::GameCatalog;
use crate::ui::{keys, strings};

use super::{EmulationHost, GameView};

/// How many bezels between two notifications of the download of them all.
const REPORT_EVERY: usize = 250;

/// About what a bezel of the project weighs, in kilobytes (705 MB for 3028 in November 2026), for
/// the size the confirmation gives.
const BEZEL_KILOBYTES: usize = 233;

/// The window of the download of every bezel: how far it is, with its button (Cancel while it
/// runs, Close once over).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BezelWindow {
    /// The bezels the database names.
    pub total: usize,
    /// Those done: already there, downloaded, or failed.
    pub done: usize,
    /// Those that failed.
    pub failed: usize,
    /// Cancelled: it stops once the bezels being downloaded are.
    pub stopping: bool,
    /// Over: finished or stopped.
    pub over: bool,
}

/// What the last notification of the download of every bezel said.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct BezelReport {
    done: usize,
    over: bool,
    /// Cancelled from its window.
    stopping: bool,
}

impl<C: GameCatalog, V: GameView> EmulationHost<C, V> {
    /// The bezel downloader.
    pub fn bezel_downloader(&mut self) -> &mut Downloader {
        let root = self.paths.root.clone();
        self.bezel_downloader.get_or_insert_with(|| {
            Downloader::new(Arc::new(zax_achievements::UreqTransport::new()), root)
        })
    }

    /// Whether every bezel is being downloaded.
    #[must_use]
    pub fn bezels_downloading(&self) -> bool {
        self.bezel_downloader
            .as_ref()
            .and_then(Downloader::progress)
            .is_some_and(|progress| !progress.over)
    }

    /// Downloads every bezel the game database names that is not in the user data yet, once the
    /// user agreed to a question saying how much that is; stops the download in progress (its
    /// window then says so until it is over).
    pub fn download_all_bezels(&mut self) {
        if self.bezels_downloading() {
            self.cancel_all_bezels();
            return;
        }
        let count = Bezel::all().len();
        let megabytes = (count * BEZEL_KILOBYTES).div_ceil(1024 * 50) * 50;
        let message = strings::format(
            &strings::get(keys::BEZELS_CONFIRM_MESSAGE),
            &[&count.to_string(), &megabytes.to_string()],
        );
        self.confirm(super::games::ConfirmationRequest {
            title: strings::get(keys::BEZELS_CONFIRM_TITLE),
            message,
            confirm_label: strings::get(keys::BEZELS_CONFIRM_DOWNLOAD),
            cancel_label: strings::get(keys::BUTTON_CANCEL),
            alternative: None,
            action: super::games::ConfirmedAction::DownloadAllBezels,
        });
    }

    /// Starts the download of every bezel, its window shown.
    pub(super) fn start_all_bezels(&mut self) {
        if self.bezels_downloading() {
            self.bezel_window = true;
            return;
        }
        self.bezel_downloader().download_all();
        self.bezel_report = BezelReport::default();
        self.bezel_window = true;
    }

    /// Stops the download of every bezel after the bezels being downloaded.
    fn cancel_all_bezels(&mut self) {
        self.bezel_downloader().cancel_all();
        self.bezel_report.stopping = true;
        if !self.bezel_window {
            self.bezel_report.over = true;
            self.notifications
                .show_normal(&strings::get(keys::BEZELS_DOWNLOAD_STOPPED));
        }
    }

    /// The window of the download of every bezel, while it is shown.
    #[must_use]
    pub fn bezel_window(&self) -> Option<BezelWindow> {
        if !self.bezel_window {
            return None;
        }
        let progress = self
            .bezel_downloader
            .as_ref()
            .and_then(Downloader::progress)?;
        Some(BezelWindow {
            total: progress.total,
            done: progress.done,
            failed: progress.failed,
            stopping: self.bezel_report.stopping && !progress.over,
            over: progress.over,
        })
    }

    /// The window's button: Cancel while the download runs (the window stays until it stops),
    /// Close once it is over.
    pub fn bezel_window_button(&mut self) {
        match self.bezel_window() {
            Some(window) if !window.over => {
                if !window.stopping {
                    self.cancel_all_bezels();
                }
            }
            Some(_) => self.bezel_window = false,
            None => {}
        }
    }

    /// Tells how the download of every bezel goes: every few hundred bezels, and once at the end.
    pub fn report_bezel_download(&mut self) {
        let Some(progress) = self
            .bezel_downloader
            .as_ref()
            .and_then(Downloader::progress)
        else {
            return;
        };
        if self.bezel_report.over {
            return;
        }
        // The window shows it all.
        if self.bezel_window {
            self.bezel_report.over = progress.over;
            return;
        }
        let (done, total) = (progress.done.to_string(), progress.total.to_string());
        if progress.over {
            self.bezel_report.over = true;
            if progress.failed == 0 {
                let text = strings::format(&strings::get(keys::BEZELS_DOWNLOADED), &[&total]);
                self.notifications.show_normal(&text);
            } else {
                let failed = progress.failed.to_string();
                let text = strings::format(
                    &strings::get(keys::BEZELS_DOWNLOAD_FAILED),
                    &[&failed, &total],
                );
                self.notifications.show_error(&text);
            }
        } else if progress.done >= self.bezel_report.done + REPORT_EVERY {
            self.bezel_report.done = progress.done;
            let text = strings::format(&strings::get(keys::BEZELS_DOWNLOADING), &[&done, &total]);
            self.notifications.show_normal(&text);
        }
    }
}
