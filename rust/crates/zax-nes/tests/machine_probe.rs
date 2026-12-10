//! Lot MAPPERS-R: runs one image given in `ZAXNES_PROBE_ROM` for `ZAXNES_PROBE_FRAMES` frames
//! (600 by default), pressing Start now and then, and dumps its screens (palette indices,
//! 256x240) to `ZAXNES_PROBE_OUT` every 100 frames. For checking a board by eye; ignored without
//! an image.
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
    for frame in 0..frames {
        let input = if frame % 120 >= 110 { 0x08 } else { 0 };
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
