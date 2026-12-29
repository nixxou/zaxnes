//! The marks of a movie (owner request, 2026-12-26): the pens offered on pause, a drawing attached
//! to the frame on screen with the picture taken of the view, a note taking the strokes along, the
//! ROM's file name and CRC-32 in the header, and a played movie stopping on its marked frames with
//! their drawings shown.

#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)] // test code

mod common;

use common::LoopHarness;
use zax_app::emulation::annotations::Pen;
use zax_app::emulation::commands::{Command, CommandArgs};
use zax_app::emulation::emulation_state::EmulationState;
use zax_nes::movie::Movie;

/// FCEUX keeps one machine per process: the tests of this file take turns.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn lock() -> std::sync::MutexGuard<'static, ()> {
    SERIAL
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn draw(harness: &mut LoopHarness, pen: Pen, from: [f32; 2], to: [f32; 2]) {
    let annotations = harness.host.annotations_mut();
    annotations.pen = Some(pen);
    annotations.begin(from);
    annotations.extend(to);
    annotations.end();
}

fn frame_count(harness: &LoopHarness) -> i64 {
    harness.host.session().expect("a session").core().frame_count()
}

/// Records a movie with a drawing on one frame and a note on another, and gives it back as read
/// from its file, with the frames they lie on.
fn recorded() -> (LoopHarness, std::path::PathBuf, Movie) {
    let mut harness = LoopHarness::create();
    harness.launch_rom_with_script("marks", &common::SyntheticRom::counter(), None);
    harness.settle();
    harness.run_frames(10);
    harness.run(Command::ToggleMovieRecording);
    harness.run_frames(30);

    // Paused: the pens are offered, a drawing is made, its picture is wanted and taken.
    harness.run(Command::Pause);
    assert!(harness.host.pens_offered());
    assert!(!harness.host.wants_mark_picture(), "nothing drawn yet");
    draw(&mut harness, Pen::Red, [0.2, 0.2], [0.6, 0.4]);
    harness.tick_frame();
    assert!(harness.host.wants_mark_picture());
    harness.host.set_mark_picture(Some(b"\x89PNG first".to_vec()));
    assert!(!harness.host.wants_mark_picture());
    // A second stroke asks for a new picture.
    draw(&mut harness, Pen::Blue, [0.5, 0.5], [0.7, 0.7]);
    assert!(harness.host.wants_mark_picture());
    harness.host.set_mark_picture(Some(b"\x89PNG second".to_vec()));
    let drawn_at = frame_count(&harness);
    harness.tick_frame();
    assert!(!harness.host.annotations().is_empty(), "kept while paused");

    // Resumed: the drawing goes to the movie and leaves the view.
    harness.run(Command::Resume);
    harness.tick_frame();
    assert!(harness.host.annotations().is_empty());
    harness.run_frames(20);

    // A note with a stroke drawn first: both go to that frame.
    harness.run(Command::Pause);
    draw(&mut harness, Pen::White, [0.1, 0.9], [0.3, 0.9]);
    harness.run(Command::AnnotateMovie);
    harness.host.set_mark_picture(Some(b"\x89PNG note".to_vec()));
    harness.run_with(Command::AnnotateMovie, CommandArgs::of_text("ici"));
    assert!(harness.host.annotations().is_empty());
    let noted_at = frame_count(&harness);
    harness.run(Command::Resume);
    harness.run_frames(20);
    harness.run(Command::ToggleMovieRecording);

    let file = harness
        .host
        .movie_files()
        .into_iter()
        .next()
        .expect("the movie was saved");
    let movie = Movie::read(&std::fs::read(&file).unwrap()).expect("a movie");
    let start = movie.annotations[0].frame;
    assert!(drawn_at > 0 && noted_at > drawn_at && start > 0);
    (harness, file, movie)
}

#[test]
fn a_drawing_and_a_note_are_attached_to_their_frames_with_the_picture() {
    let _serial = lock();
    let (_harness, _file, movie) = recorded();
    assert_eq!(movie.annotations.len(), 2);
    let drawing = &movie.annotations[0];
    assert_eq!(drawing.text, "");
    assert_eq!(drawing.strokes.len(), 2);
    assert_eq!(drawing.strokes[0].pen, Pen::Red.number());
    assert_eq!(drawing.picture, b"\x89PNG second", "the latest picture");
    let note = &movie.annotations[1];
    assert_eq!(note.text, "ici");
    assert_eq!(note.strokes.len(), 1);
    assert_eq!(note.strokes[0].pen, Pen::White.number());
    assert_eq!(note.picture, b"\x89PNG note");
    assert!(note.frame > drawing.frame);

    let header: serde_json::Value = serde_json::from_str(&movie.header).unwrap();
    assert_eq!(header["romFile"], "marks.nes");
    let image = common::SyntheticRom::counter();
    assert_eq!(
        header["romCrc32"],
        format!("{:08X}", zax_nes::builtin_patches::crc32(&image))
    );
    assert_eq!(
        header["romDataCrc32"],
        format!("{:08X}", zax_nes::builtin_patches::crc32(&image[16..]))
    );
}

#[test]
fn a_played_movie_stops_on_its_marks_and_shows_their_drawings() {
    let _serial = lock();
    let (mut harness, file, movie) = recorded();
    let marked = movie.annotations[0].frame;
    harness.run_with(
        Command::PlayMovie,
        CommandArgs::of_text(&file.to_string_lossy()),
    );
    let mut stopped = None;
    for _ in 0..200 {
        harness.tick_frame();
        if harness.host.state() == EmulationState::Paused {
            stopped = harness.host.movie_position().map(|(frame, _)| frame);
            break;
        }
    }
    assert_eq!(stopped, Some(marked), "the movie stops on its first mark");
    assert_eq!(harness.host.annotations().all_strokes().count(), 2);
    assert!(harness.host.annotations().is_empty(), "shown, not the player's own");

    // Resumed: the drawing leaves with the frame, and the movie stops on the note's.
    harness.run(Command::Resume);
    harness.tick_frame();
    harness.tick_frame();
    assert_eq!(harness.host.annotations().all_strokes().count(), 0);
    let mut stopped = None;
    for _ in 0..200 {
        harness.tick_frame();
        if harness.host.state() == EmulationState::Paused {
            stopped = harness.host.movie_position().map(|(frame, _)| frame);
            break;
        }
    }
    assert_eq!(stopped, Some(movie.annotations[1].frame));
    let _ = std::fs::remove_file(&file);
}
