//! The marks of a movie (owner request, 2026-12-26: "entourer en rouge un problème"): while the
//! game is paused the pens are offered, and what is drawn is attached to the frame on screen of
//! the movie being recorded or played, as a note is, with a picture of the view as the player
//! saw it, the strokes over it. The movie keeps them (`zax_nes::movie`, version 2); played back,
//! the game pauses on a marked frame and shows its drawings and notes.
//!
//! How it runs, tick by tick (`host/movies.rs`):
//! - the player's strokes begin while paused: the frame on screen is the one they lie on;
//! - while paused, the application takes a picture of the view (at the window's size, the
//!   strokes drawn into it) each time the strokes change, so the picture is ready when the
//!   drawing is attached (the picture is the view itself, read from the renderer, without the
//!   windows of the interface);
//! - the game leaves that frame (resumed, a frame step, a seek, the movie stopped): the strokes
//!   and the picture are attached to the frame and wiped from the view;
//! - a note written with `Ctrl+M` takes the strokes and the picture along with its text.

/// The picture taken of the view for the drawing under way.
#[derive(Debug, Clone, Default)]
pub struct MarkPicture {
    /// The core's frame count when it was taken.
    pub frame_count: i64,
    /// The count of changes of the strokes when it was taken.
    pub changes: u64,
    /// The PNG file.
    pub png: Vec<u8>,
}

/// What the host keeps of the marks between ticks.
#[derive(Debug, Clone, Default)]
pub struct MarkState {
    /// The core's frame count the player's strokes lie on, once they began.
    pub drawing_frame: Option<i64>,
    /// The latest picture of the view.
    pub picture: Option<MarkPicture>,
    /// Whether a note's prompt is open: its picture is wanted even without a stroke.
    pub note_prompt: bool,
    /// The core's frame count the shown marks were read for.
    pub shown_frame: Option<i64>,
}

impl MarkState {
    /// The picture, when it was taken on `frame_count` after the `changes`th change of the
    /// strokes.
    #[must_use]
    pub fn picture_for(&self, frame_count: i64, changes: u64) -> Option<&[u8]> {
        self.picture
            .as_ref()
            .filter(|picture| picture.frame_count == frame_count && picture.changes == changes)
            .map(|picture| picture.png.as_slice())
    }
}

/// The marked frame a playback passed over or reached from `from` (excluded) to `to`
/// (included): the first one, when the movie went forward by a few frames as it plays (not a
/// seek, which jumps).
#[must_use]
pub fn mark_passed(marked: &[u32], from: u32, to: u32) -> Option<u32> {
    const PLAYED_STEP: u32 = 12;
    if to <= from || to - from > PLAYED_STEP {
        return None;
    }
    marked
        .iter()
        .copied()
        .find(|&frame| frame > from && frame <= to)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_picture_is_the_latest_one_only() {
        let state = MarkState {
            picture: Some(MarkPicture {
                frame_count: 40,
                changes: 3,
                png: vec![1, 2],
            }),
            ..MarkState::default()
        };
        assert_eq!(state.picture_for(40, 3), Some([1, 2].as_slice()));
        assert_eq!(state.picture_for(40, 4), None);
        assert_eq!(state.picture_for(41, 3), None);
    }

    #[test]
    fn a_playback_stops_on_the_marks_it_passes() {
        let marked = [10, 20, 500];
        assert_eq!(mark_passed(&marked, 9, 10), Some(10));
        assert_eq!(mark_passed(&marked, 10, 11), None);
        assert_eq!(mark_passed(&marked, 15, 22), Some(20));
        // A seek jumps over marks without stopping on them.
        assert_eq!(mark_passed(&marked, 0, 400), None);
        assert_eq!(mark_passed(&marked, 30, 20), None);
    }
}
