//! Lot BEZELS (owner request, 2026-11-27): the host's bezel downloader, which the interface asks
//! to download every bezel at once and the display asks for the game's bezel
//! ([`crate::bezels`]). It is made the first time it is wanted: nothing goes to the network
//! before.

use std::sync::Arc;

use crate::bezels::Downloader;
use crate::emulation::game_catalog::GameCatalog;
use crate::ui::{keys, strings};

use super::{EmulationHost, GameView};

/// How many bezels between two notifications of the download of them all.
const REPORT_EVERY: usize = 250;

/// What the last notification of the download of every bezel said.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct BezelReport {
    done: usize,
    over: bool,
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

    /// Downloads every bezel the game database names that is not in the user data yet, or stops
    /// the download in progress; the notifications follow it ([`Self::report_bezel_download`]).
    pub fn download_all_bezels(&mut self) {
        if self.bezels_downloading() {
            self.bezel_downloader().cancel_all();
            self.bezel_report.over = true;
            self.notifications
                .show_normal(&strings::get(keys::BEZELS_DOWNLOAD_STOPPED));
            return;
        }
        self.bezel_downloader().download_all();
        self.bezel_report = BezelReport::default();
        self.notifications
            .show_normal(&strings::get(keys::BEZELS_DOWNLOAD_STARTED));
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
