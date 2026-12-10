//! Lot MAPPERS-R: runs one image given in `ZAXNES_PROBE_ROM` for `ZAXNES_PROBE_FRAMES` frames
//! (600 by default), pressing Start now and then, and dumps its screens (palette indices,
//! 256x240) to `ZAXNES_PROBE_OUT` every 100 frames. For checking a board by eye; ignored without
//! an image. `ZAXNES_PROBE_DISK` puts a floppy image in the drive of a computer that has one;
//! `ZAXNES_PROBE_KEYS`, `first-last:bit,...`, holds Yuxing keyboard key `bit` (row * 8 + column)
//! over those frames.
#![allow(clippy::unwrap_used, clippy::expect_used)] // test code

use zax_nes::NesCore;

#[test]
#[ignore = "needs an image"]
fn image_draws() {
    let (Ok(rom), Ok(out)) = (
        std::env::var("ZAXNES_PROBE_ROM"),
        std::env::var("ZAXNES_PROBE_OUT"),
    ) else {
        return;
    };
    let frames: u32 = std::env::var("ZAXNES_PROBE_FRAMES")
        .ok()
        .and_then(|f| f.parse().ok())
        .unwrap_or(600);
    let path = std::path::Path::new(&rom);
    let name = path.file_stem().unwrap().to_string_lossy().to_string();
    let mut core = NesCore::new();
    let image = std::fs::read(path).unwrap();
    let loaded = core.load_rom(&image, &format!("{name}.nes"));
    assert!(loaded.success, "{name}: {:?}", loaded.error);
    if let Ok(disk) = std::env::var("ZAXNES_PROBE_DISK") {
        let inserted = core.insert_floppy(std::fs::read(disk).unwrap(), false);
        eprintln!("{name}: disk inserted: {}", inserted.is_ok());
    }
    let presses: Vec<(u32, u32, u32)> = std::env::var("ZAXNES_PROBE_KEYS")
        .unwrap_or_default()
        .split(',')
        .filter_map(|press| {
            let (frames, bit) = press.split_once(':')?;
            let (first, last) = frames.split_once('-')?;
            Some((first.parse().ok()?, last.parse().ok()?, bit.parse().ok()?))
        })
        .collect();
    for frame in 0..frames {
        let input = if presses.is_empty() && frame % 120 >= 110 {
            0x08
        } else {
            0
        };
        let keys = presses
            .iter()
            .filter(|(first, last, _)| (*first..=*last).contains(&frame))
            .fold(0u128, |keys, (_, _, bit)| keys | (1 << bit));
        core.set_yuxing_keys(keys);
        core.run_frame(input);
        if frame % 60 == 0 {
            let ppu = core.bus().ppu();
            eprintln!(
                "{name} f{frame} pc={:04X} ctrl={:02X} mask={:02X} jam={}",
                core.cpu().pc,
                ppu.control(),
                ppu.mask(),
                core.cpu().jammed(),
            );
        }
        if frame % 100 == 99 {
            let mut picture = Vec::new();
            core.pixel_frame_indices_into(&mut picture);
            std::fs::write(format!("{out}/probe-{frame}.bin"), &picture).unwrap();
        }
    }
}
