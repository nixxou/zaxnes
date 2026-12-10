//! Lot KEYBOARDS: types on the Family BASIC keyboard of a real image, given in
//! `ZAXNES_FAMILY_BASIC`, and dumps the screen (palette indices, 256x240) to
//! `ZAXNES_FAMILY_BASIC_OUT`. For checking by eye; ignored without an image.
#![allow(clippy::unwrap_used, clippy::expect_used)] // test code

use zax_nes::input::FamilyKey;
use zax_nes::NesCore;

fn type_key(core: &mut NesCore, keys: &[FamilyKey]) {
    let down = keys
        .iter()
        .fold(0_u128, |down, key| down | (1 << key.number()));
    core.input_ports_mut().set_family_keys(down);
    for _ in 0..4 {
        core.run_frame(0);
    }
    core.input_ports_mut().set_family_keys(0);
    for _ in 0..4 {
        core.run_frame(0);
    }
}

#[test]
#[ignore = "needs a Family BASIC image"]
fn family_basic_answers_a_typed_line() {
    let (Ok(rom), Ok(out)) = (
        std::env::var("ZAXNES_FAMILY_BASIC"),
        std::env::var("ZAXNES_FAMILY_BASIC_OUT"),
    ) else {
        return;
    };
    let mut core = NesCore::new();
    let image = std::fs::read(&rom).unwrap();
    let _ = core.load_rom(&image, "Family BASIC.nes");
    core.plug_keyboard_devices(true, Some(zax_nes::input::TapeWiring::Family));
    for _ in 0..240 {
        core.run_frame(0);
    }
    // Family BASIC V3 asks questions at start: Return through them.
    use FamilyKey as K;
    for _ in 0..4 {
        type_key(&mut core, &[K::Return]);
        for _ in 0..30 {
            core.run_frame(0);
        }
    }
    let line = [K::P, K::R, K::I, K::N, K::T, K::Space, K::Num1, K::Num2];
    for key in line {
        type_key(&mut core, &[key]);
    }
    // * is Shift + : on the JIS keyboard.
    type_key(&mut core, &[K::LeftShift, K::Colon]);
    type_key(&mut core, &[K::Num3]);
    type_key(&mut core, &[K::Return]);
    for _ in 0..60 {
        core.run_frame(0);
    }
    // The tape: a line saved while recording, the program cleared, loaded back from the tape.
    let typed = |core: &mut NesCore, keys: &[&[FamilyKey]]| {
        for key in keys {
            type_key(core, key);
        }
    };
    typed(
        &mut core,
        &[
            &[K::Num1],
            &[K::Num0],
            &[K::Space],
            &[K::P],
            &[K::R],
            &[K::I],
            &[K::N],
            &[K::T],
            &[K::Space],
            &[K::Num7],
            &[K::Return],
        ],
    );
    assert!(core.record_tape());
    typed(
        &mut core,
        &[
            &[K::S],
            &[K::A],
            &[K::V],
            &[K::E],
            &[K::Space],
            &[K::LeftShift, K::Num2],
            &[K::A],
            &[K::LeftShift, K::Num2],
            &[K::Return],
        ],
    );
    for _ in 0..3600 {
        core.run_frame(0);
    }
    let tape = core.stop_tape().unwrap();
    println!("tape: {} bytes", tape.len());
    typed(&mut core, &[&[K::N], &[K::E], &[K::W], &[K::Return]]);
    assert!(core.play_tape(&tape));
    typed(
        &mut core,
        &[&[K::L], &[K::O], &[K::A], &[K::D], &[K::Return]],
    );
    for _ in 0..3000 {
        core.run_frame(0);
    }
    typed(
        &mut core,
        &[&[K::L], &[K::I], &[K::S], &[K::T], &[K::Return]],
    );
    for _ in 0..30 {
        core.run_frame(0);
    }
    let mut picture = Vec::new();
    core.pixel_frame_indices_into(&mut picture);
    std::fs::write(out, &picture).unwrap();
}
