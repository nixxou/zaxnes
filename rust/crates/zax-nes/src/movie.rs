//! Movies (Rust-only, owner request): a machine state to start from and the input word of every
//! frame after it, so that a game played once can be replayed exactly, by the application or the
//! harness, with notes the player wrote on given frames.
//!
//! File (`.zmv`): the signature `ZAXMOVIE`, a format version (u32), then four sections, each a
//! u32 length and its bytes: a JSON header (free form, for people and tools: game, ROM
//! fingerprint, built-in patch, its version and options, application version, date), the start
//! state (a core state block with its ROM image, see `NesCore::save_state`), the inputs (the
//! `run_frame` word of each frame, u16), and the annotations (a u32 count, then for each the frame
//! (u32), a byte 1 when the frame was later abandoned, and its UTF-8 text as a u32 length and its
//! bytes). Every number is little-endian.
//!
//! Version 2 (owner request, 2026-12-26: drawings to point at a problem) adds two sections to
//! every annotation, after its text: its drawings (a u32 count of strokes, then for each the pen
//! (u8), a u32 count of points and the points as two u16, x then y, 0 to 65535 across the view
//! from its top left corner) and the picture the player saw when writing it (a PNG file, empty
//! for none). Version 1 files are still read, without drawings or pictures.
//!
//! Frames are counted from the start state: frame `n` is the picture after `n` input words, and
//! an annotation on frame `n` was written while that picture was on screen.

/// BizHawk's `.bk2`, the zip archive its movies are.
#[cfg(feature = "bk2")]
pub mod bk2;
pub mod fcm;
pub mod fm2;
/// The movie files a TAS tool writes, reduced to what an engine replays (from the harness's
/// `movie-sync`, so that the application reads a `.bk2` with the same reader).
#[cfg(feature = "bk2")]
pub mod tas;

/// The kind of an FCEUX or FCE Ultra movie file, by its extension: `.fm2` (text) or `.fcm`
/// (binary). `None` for any other file.
#[must_use]
pub fn fceu_kind(path: &std::path::Path) -> Option<&'static str> {
    let extension = path.extension()?.to_string_lossy().to_ascii_lowercase();
    match extension.as_str() {
        "fm2" => Some("fm2"),
        "fcm" => Some("fcm"),
        _ => None,
    }
}

/// Reads an FCEUX `.fm2` or FCE Ultra `.fcm` movie (by the extension of `path`) from `bytes`.
/// `None` when `path` names neither.
#[must_use]
pub fn read_fceu(path: &std::path::Path, bytes: &[u8]) -> Option<Result<fm2::Fm2Movie, String>> {
    Some(match fceu_kind(path)? {
        "fcm" => fcm::parse(bytes).map_err(|error| error.to_string()),
        _ => fm2::Fm2Movie::parse(bytes).map_err(|error| error.to_string()),
    })
}

/// The signature that opens a movie file.
pub const SIGNATURE: &[u8; 8] = b"ZAXMOVIE";
/// The format version this build writes and reads.
pub const VERSION: u32 = 2;
/// The first version, still read: annotations without drawings or pictures.
pub const VERSION_1: u32 = 1;

/// A stroke drawn over the view on a frame: the pen (the application's numbering) and the points,
/// 0 to 65535 across the view from its top left corner.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MovieStroke {
    /// The pen.
    pub pen: u8,
    /// The points, in order, x then y.
    pub points: Vec<[u16; 2]>,
}

/// A note the player wrote on a frame, the drawings they made on it and the picture they saw.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Annotation {
    /// The frame, counted from the start state.
    pub frame: u32,
    /// Whether the recording went back before this frame afterwards (a save state loaded): the
    /// note was written on frames the movie no longer holds.
    pub abandoned: bool,
    /// The note (empty for a drawing alone).
    pub text: String,
    /// The strokes drawn over the view.
    pub strokes: Vec<MovieStroke>,
    /// The view as the player saw it, the strokes over it, as a PNG file (empty: none).
    pub picture: Vec<u8>,
}

/// A movie.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Movie {
    /// The JSON header.
    pub header: String,
    /// The core state block the movie starts from.
    pub start_state: Vec<u8>,
    /// The input word of each frame from there.
    pub inputs: Vec<u16>,
    /// The notes, in the order they were written.
    pub annotations: Vec<Annotation>,
}

impl Movie {
    /// The movie as a file.
    #[must_use]
    pub fn write(&self) -> Vec<u8> {
        let mut file = Vec::with_capacity(
            SIGNATURE.len()
                + 20
                + self.header.len()
                + self.start_state.len()
                + (2 * self.inputs.len()),
        );
        file.extend_from_slice(SIGNATURE);
        file.extend_from_slice(&VERSION.to_le_bytes());
        put_section(&mut file, self.header.as_bytes());
        put_section(&mut file, &self.start_state);
        let inputs: Vec<u8> = self
            .inputs
            .iter()
            .flat_map(|word| word.to_le_bytes())
            .collect();
        put_section(&mut file, &inputs);
        let mut notes = Vec::new();
        notes.extend_from_slice(&length(self.annotations.len()).to_le_bytes());
        for note in &self.annotations {
            notes.extend_from_slice(&note.frame.to_le_bytes());
            notes.push(u8::from(note.abandoned));
            put_section(&mut notes, note.text.as_bytes());
            let mut strokes = Vec::new();
            strokes.extend_from_slice(&length(note.strokes.len()).to_le_bytes());
            for stroke in &note.strokes {
                strokes.push(stroke.pen);
                strokes.extend_from_slice(&length(stroke.points.len()).to_le_bytes());
                for [x, y] in &stroke.points {
                    strokes.extend_from_slice(&x.to_le_bytes());
                    strokes.extend_from_slice(&y.to_le_bytes());
                }
            }
            put_section(&mut notes, &strokes);
            put_section(&mut notes, &note.picture);
        }
        put_section(&mut file, &notes);
        file
    }

    /// Reads a movie file, or `None` when it is not one this build reads.
    #[must_use]
    pub fn read(file: &[u8]) -> Option<Self> {
        let rest = file.strip_prefix(SIGNATURE.as_slice())?;
        let (version, mut rest) = take_u32(rest)?;
        if version != VERSION && version != VERSION_1 {
            return None;
        }
        let header = take_section(&mut rest)?;
        let start_state = take_section(&mut rest)?;
        let inputs = take_section(&mut rest)?;
        let mut notes = take_section(&mut rest)?;
        if !rest.is_empty() || inputs.len() % 2 != 0 {
            return None;
        }
        let (count, after) = take_u32(notes)?;
        notes = after;
        let mut annotations = Vec::new();
        for _ in 0..count {
            let (frame, after) = take_u32(notes)?;
            let (&abandoned, mut after) = after.split_first()?;
            let text = take_section(&mut after)?;
            let (strokes, picture) = if version == VERSION_1 {
                (Vec::new(), Vec::new())
            } else {
                let strokes = read_strokes(take_section(&mut after)?)?;
                (strokes, take_section(&mut after)?.to_vec())
            };
            notes = after;
            annotations.push(Annotation {
                frame,
                abandoned: abandoned != 0,
                text: String::from_utf8(text.to_vec()).ok()?,
                strokes,
                picture,
            });
        }
        if !notes.is_empty() {
            return None;
        }
        Some(Self {
            header: String::from_utf8(header.to_vec()).ok()?,
            start_state: start_state.to_vec(),
            inputs: inputs
                .chunks_exact(2)
                .map(|word| u16::from_le_bytes([word[0], word[1]]))
                .collect(),
            annotations,
        })
    }
}

/// Whether a movie is being recorded or played.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MovieMode {
    /// The player's inputs are recorded.
    Recording,
    /// The movie's inputs replace the player's.
    Playing,
}

/// A movie being recorded or played, frame by frame. The clock is the core's frame count, which
/// save states hold: loading one (or rolling back) while recording takes the movie back to that
/// frame, the inputs after it are dropped and recording goes on from there; while playing, the
/// movie goes on from that frame.
#[derive(Debug, Clone)]
pub struct MovieRun {
    mode: MovieMode,
    /// The core's frame count at the start state.
    start_frame: i64,
    movie: Movie,
    /// Whether a played movie ran out of inputs.
    played_out: bool,
    /// Whether annotations were added since the run started.
    annotated: bool,
}

impl MovieRun {
    /// Records from the state `start_state`, taken at the core's frame count `start_frame`.
    #[must_use]
    pub fn record(start_frame: i64, start_state: Vec<u8>) -> Self {
        Self {
            mode: MovieMode::Recording,
            start_frame,
            movie: Movie {
                start_state,
                ..Movie::default()
            },
            played_out: false,
            annotated: false,
        }
    }

    /// Plays `movie`, its start state loaded in the core at the frame count `start_frame`.
    #[must_use]
    pub const fn play(start_frame: i64, movie: Movie) -> Self {
        Self {
            mode: MovieMode::Playing,
            start_frame,
            movie,
            played_out: false,
            annotated: false,
        }
    }

    /// Recording or playing.
    #[must_use]
    pub const fn mode(&self) -> MovieMode {
        self.mode
    }

    /// The movie so far.
    #[must_use]
    pub const fn movie(&self) -> &Movie {
        &self.movie
    }

    /// The movie, the run ending.
    #[must_use]
    pub fn into_movie(self) -> Movie {
        self.movie
    }

    /// Whether a played movie ran out of inputs.
    #[must_use]
    pub const fn played_out(&self) -> bool {
        self.played_out
    }

    /// Whether annotations were added since the run started.
    #[must_use]
    pub const fn annotated(&self) -> bool {
        self.annotated
    }

    /// The frame of the movie at the core's frame count `frame_count` (before the start state:
    /// none).
    #[must_use]
    pub fn frame_at(&self, frame_count: i64) -> Option<u32> {
        u32::try_from(frame_count - self.start_frame).ok()
    }

    /// The movie's word for the frame about to run at the core's frame count `frame_count`, with
    /// nothing changed: `None` outside the movie or while recording.
    #[must_use]
    pub fn word_at(&self, frame_count: i64) -> Option<u16> {
        if self.mode != MovieMode::Playing {
            return None;
        }
        let frame = self.frame_at(frame_count)?;
        self.movie.inputs.get(frame as usize).copied()
    }

    /// A played movie taken back inside its frames (a seek): it is no longer played out.
    pub fn rewind(&mut self) {
        self.played_out = false;
    }

    /// The input word of the frame about to run at the core's frame count `frame_count`, the
    /// player's being `word`: recorded, or replaced by the movie's.
    pub fn input(&mut self, frame_count: i64, word: u16) -> u16 {
        let Some(frame) = self.frame_at(frame_count) else {
            // Before the start state (an older save state): the movie has no say.
            if self.mode == MovieMode::Playing {
                self.played_out = true;
            }
            return word;
        };
        let index = frame as usize;
        match self.mode {
            MovieMode::Recording => {
                if index < self.movie.inputs.len() {
                    self.movie.inputs.truncate(index);
                    for note in &mut self.movie.annotations {
                        note.abandoned |= note.frame > frame;
                    }
                }
                // A state from after the end (another movie's): its frames are blank here.
                self.movie.inputs.resize(index, 0);
                self.movie.inputs.push(word);
                word
            }
            MovieMode::Playing => {
                if let Some(&recorded) = self.movie.inputs.get(index) {
                    recorded
                } else {
                    self.played_out = true;
                    word
                }
            }
        }
    }

    /// Writes `text` on the frame on screen, the core's frame count being `frame_count`.
    /// Returns the frame, or `None` before the start state.
    pub fn annotate(&mut self, frame_count: i64, text: &str) -> Option<u32> {
        self.mark(frame_count, text, Vec::new(), Vec::new())
    }

    /// Writes on the frame on screen (the core's frame count being `frame_count`) a note `text`
    /// (may be empty), the strokes drawn over it and the picture the player saw (a PNG, may be
    /// empty). Returns the frame, or `None` before the start state.
    pub fn mark(
        &mut self,
        frame_count: i64,
        text: &str,
        strokes: Vec<MovieStroke>,
        picture: Vec<u8>,
    ) -> Option<u32> {
        let frame = self.frame_at(frame_count)?;
        self.movie.annotations.push(Annotation {
            frame,
            abandoned: false,
            text: text.to_owned(),
            strokes,
            picture,
        });
        self.annotated = true;
        Some(frame)
    }

    /// The annotations still held on the frame on screen (the core's frame count being
    /// `frame_count`), in the order they were written.
    pub fn marks_at(&self, frame_count: i64) -> impl Iterator<Item = &Annotation> {
        let frame = self.frame_at(frame_count);
        self.movie
            .annotations
            .iter()
            .filter(move |note| Some(note.frame) == frame && !note.abandoned)
    }

    /// The frames that hold annotations, abandoned ones left out, in order, each once.
    #[must_use]
    pub fn marked_frames(&self) -> Vec<u32> {
        let mut frames: Vec<u32> = self
            .movie
            .annotations
            .iter()
            .filter(|note| !note.abandoned)
            .map(|note| note.frame)
            .collect();
        frames.sort_unstable();
        frames.dedup();
        frames
    }

    /// The movie's header, to complete a played movie's before it is written back.
    pub const fn header_mut(&mut self) -> &mut String {
        &mut self.movie.header
    }
}

/// The strokes of an annotation's drawing section.
fn read_strokes(mut bytes: &[u8]) -> Option<Vec<MovieStroke>> {
    let (count, rest) = take_u32(bytes)?;
    bytes = rest;
    let mut strokes = Vec::new();
    for _ in 0..count {
        let (&pen, rest) = bytes.split_first()?;
        let (points, rest) = take_u32(rest)?;
        let size = usize::try_from(points).ok()?.checked_mul(4)?;
        let (data, rest) = rest.split_at_checked(size)?;
        bytes = rest;
        strokes.push(MovieStroke {
            pen,
            points: data
                .chunks_exact(4)
                .map(|p| {
                    [
                        u16::from_le_bytes([p[0], p[1]]),
                        u16::from_le_bytes([p[2], p[3]]),
                    ]
                })
                .collect(),
        });
    }
    bytes.is_empty().then_some(strokes)
}

fn length(length: usize) -> u32 {
    u32::try_from(length).unwrap_or(u32::MAX)
}

fn put_section(file: &mut Vec<u8>, section: &[u8]) {
    file.extend_from_slice(&length(section.len()).to_le_bytes());
    file.extend_from_slice(section);
}

fn take_u32(bytes: &[u8]) -> Option<(u32, &[u8])> {
    let (head, rest) = bytes.split_at_checked(4)?;
    Some((u32::from_le_bytes(head.try_into().ok()?), rest))
}

fn take_section<'a>(bytes: &mut &'a [u8]) -> Option<&'a [u8]> {
    let (length, rest) = take_u32(bytes)?;
    let (section, rest) = rest.split_at_checked(usize::try_from(length).ok()?)?;
    *bytes = rest;
    Some(section)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_movie_reads_back() {
        let movie = Movie {
            header: "{\"game\":\"x\"}".to_owned(),
            start_state: vec![1, 2, 3],
            inputs: vec![0, 0x0108, 0xFFFF],
            annotations: vec![Annotation {
                frame: 2,
                abandoned: true,
                text: "ici, une épine".to_owned(),
                ..Annotation::default()
            }],
        };
        assert_eq!(Movie::read(&movie.write()), Some(movie.clone()));
        let mut truncated = movie.write();
        truncated.pop();
        assert_eq!(Movie::read(&truncated), None);
        assert_eq!(Movie::read(b"ZAXMOVIX"), None);
    }

    #[test]
    fn drawings_and_pictures_read_back() {
        let movie = Movie {
            header: "{}".to_owned(),
            start_state: vec![9],
            inputs: vec![1, 2],
            annotations: vec![
                Annotation {
                    frame: 1,
                    abandoned: false,
                    text: String::new(),
                    strokes: vec![
                        MovieStroke {
                            pen: 0,
                            points: vec![[0, 0], [65535, 32768]],
                        },
                        MovieStroke {
                            pen: 3,
                            points: vec![[100, 200]],
                        },
                    ],
                    picture: b"\x89PNG fake".to_vec(),
                },
                Annotation {
                    frame: 0,
                    text: "note".to_owned(),
                    ..Annotation::default()
                },
            ],
        };
        let file = movie.write();
        assert_eq!(&file[8..12], &VERSION.to_le_bytes());
        assert_eq!(Movie::read(&file), Some(movie));
    }

    #[test]
    fn a_version_1_movie_is_still_read() {
        let mut file = SIGNATURE.to_vec();
        file.extend_from_slice(&VERSION_1.to_le_bytes());
        put_section(&mut file, b"{}");
        put_section(&mut file, &[7]);
        put_section(&mut file, &[1, 0]);
        let mut notes = 1u32.to_le_bytes().to_vec();
        notes.extend_from_slice(&0u32.to_le_bytes());
        notes.push(0);
        put_section(&mut notes, b"old");
        put_section(&mut file, &notes);
        let movie = Movie::read(&file).unwrap();
        assert_eq!(movie.inputs, [1]);
        assert_eq!(movie.annotations[0].text, "old");
        assert!(movie.annotations[0].strokes.is_empty());
        assert!(movie.annotations[0].picture.is_empty());
    }

    #[test]
    fn marks_are_found_on_their_frame() {
        let mut run = MovieRun::record(10, Vec::new());
        for frame in 10..20 {
            run.input(frame, 0);
        }
        let stroke = MovieStroke {
            pen: 1,
            points: vec![[5, 5]],
        };
        assert_eq!(run.mark(13, "", vec![stroke.clone()], vec![1]), Some(3));
        assert_eq!(run.annotate(16, "b"), Some(6));
        assert_eq!(run.marks_at(13).count(), 1);
        assert_eq!(run.marks_at(13).next().unwrap().strokes, [stroke]);
        assert_eq!(run.marks_at(14).count(), 0);
        assert_eq!(run.marked_frames(), [3, 6]);
        // Taken back before frame 6: its note is abandoned and no longer shown.
        run.input(15, 0);
        assert_eq!(run.marks_at(16).count(), 0);
        assert_eq!(run.marked_frames(), [3]);
    }

    #[test]
    fn loading_an_older_state_while_recording_takes_the_movie_back() {
        let mut run = MovieRun::record(100, Vec::new());
        for (frame, word) in (100..110).zip(1..) {
            assert_eq!(run.input(frame, word), word);
        }
        assert_eq!(run.annotate(108, "note"), Some(8));
        // A state saved at frame count 105 is loaded: frames 5.. are played again.
        run.input(105, 50);
        assert_eq!(run.movie().inputs, [1, 2, 3, 4, 5, 50]);
        assert!(run.movie().annotations[0].abandoned);

        let mut play = MovieRun::play(100, run.into_movie());
        assert_eq!(play.input(100, 0), 1);
        assert_eq!(play.input(105, 0), 50);
        assert!(!play.played_out());
        assert_eq!(play.input(106, 7), 7);
        assert!(play.played_out());
    }
}
