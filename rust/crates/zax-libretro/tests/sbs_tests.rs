//! Lot SBS in the core (LIBRETRO-MORE): a Famicom 3D System game's two pictures side by side in
//! 2D. The game is a synthetic one that says the eye of each field on OUT1 of `$4016`, as those
//! games do for their shutter glasses.

use zax_libretro::core::{Core, Options};

/// A 32 KiB NROM image: the reset waits for the PPU, turns the NMI on and loops; each NMI flips
/// OUT1 of `$4016`.
fn alternating_eyes() -> Vec<u8> {
    let mut image = vec![0u8; 16 + 32 * 1024 + 8 * 1024];
    image[..4].copy_from_slice(b"NES\x1A");
    image[4] = 2;
    image[5] = 1;
    let program: [(usize, &[u8]); 2] = [
        // $8000: SEI, CLD, two waits for the vertical blank (BIT $2002, BPL), LDA #$80,
        // STA $2000, then JMP to itself.
        (
            0x0000,
            &[
                0x78, 0xD8, 0x2C, 0x02, 0x20, 0x10, 0xFB, 0x2C, 0x02, 0x20, 0x10, 0xFB, 0xA9, 0x80,
                0x8D, 0x00, 0x20, 0x4C, 0x11, 0x80,
            ],
        ),
        // $8040: LDA $10, EOR #$02, STA $10, STA $4016, RTI.
        (
            0x0040,
            &[0xA5, 0x10, 0x49, 0x02, 0x85, 0x10, 0x8D, 0x16, 0x40, 0x40],
        ),
    ];
    for (at, code) in program {
        image[16 + at..16 + at + code.len()].copy_from_slice(code);
    }
    let vectors = 16 + 32 * 1024 - 6;
    image[vectors..vectors + 6].copy_from_slice(&[0x40, 0x80, 0x00, 0x80, 0x00, 0x80]);
    image
}

fn played(options: Options) -> Core {
    let core = Core::load(&alternating_eyes(), "eyes.nes", options);
    let Ok(mut core) = core else {
        unreachable!("the image loads: {:?}", core.err());
    };
    for _ in 0..30 {
        core.run(0);
    }
    core
}

#[test]
fn a_famicom_3d_system_game_shows_its_two_eyes_side_by_side() {
    let half = played(Options::default());
    let (_, width, height) = half.picture();
    assert_eq!(
        (512, 240),
        (width, height),
        "both eyes, Half SBS by default"
    );
    let one_eye = half.aspect_ratio();

    let full = played(Options {
        sbs_famicom: 2,
        ..Options::default()
    });
    assert_eq!(512, full.picture().1);
    assert!(
        (full.aspect_ratio() - one_eye * 2.0).abs() < 1e-3,
        "Full SBS twice as wide"
    );

    let left = played(Options {
        sbs_famicom: 0,
        ..Options::default()
    });
    assert_eq!(256, left.picture().1, "the left eye alone");
}
