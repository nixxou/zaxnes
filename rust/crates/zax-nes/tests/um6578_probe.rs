//! Lot UM6578: runs the UM6578 images of a directory given in `ZAXNES_UM6578_DIR` and dumps
//! their screens (palette indices, 256x240) to `ZAXNES_UM6578_OUT`, pressing Start now and
//! then. For checking by eye; ignored without images.
#![allow(clippy::unwrap_used, clippy::expect_used)] // test code

use zax_nes::NesCore;

#[test]
#[ignore = "needs UM6578 images"]
fn um6578_images_draw() {
    let (Ok(dir), Ok(out)) = (
        std::env::var("ZAXNES_UM6578_DIR"),
        std::env::var("ZAXNES_UM6578_OUT"),
    ) else {
        return;
    };
    let frames: u32 = std::env::var("ZAXNES_UM6578_FRAMES")
        .ok()
        .and_then(|f| f.parse().ok())
        .unwrap_or(600);
    for entry in std::fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().and_then(|e| e.to_str()) != Some("nes") {
            continue;
        }
        let name = path.file_stem().unwrap().to_string_lossy().to_string();
        let mut core = NesCore::new();
        let image = std::fs::read(&path).unwrap();
        let loaded = core.load_rom(&image, &format!("{name}.nes"));
        assert!(loaded.success, "{name}: {:?}", loaded.error);
        let gun = name.contains("Patrolman");
        if gun {
            core.set_city_patrolman(true);
        }
        for frame in 0..frames {
            // Start for a few frames every two seconds; the gun sweeps and fires.
            let mut input = if frame % 120 >= 110 { 0x09 } else { 0 };
            if gun {
                let x = i32::try_from(frame * 3 % 256).unwrap();
                let y = 60 + i32::try_from(frame % 120).unwrap();
                core.input_ports_mut()
                    .set_zapper_position(1, zax_nes::input::ZapperPosition::new(x, y))
                    .unwrap();
                // Port 2's Zapper byte reads 0x10 while the trigger is released.
                if frame % 40 < 34 {
                    input |= 0x1000;
                }
            }
            core.run_frame(input);
            if frame % 60 == 0 {
                let ppu = core.bus().ppu();
                eprintln!(
                    "{name} f{frame} pc={:04X} ctrl={:02X} mask={:02X} jam={} r2008={:02X} pal0={:02X},{:02X},{:02X}",
                    core.cpu().pc,
                    ppu.control(),
                    ppu.mask(),
                    core.cpu().jammed(),
                    ppu.um6578_mode_and_palette().map_or(0xEE, |m| m.0),
                    ppu.um6578_mode_and_palette().map_or(0xEE, |m| m.1[0]),
                    ppu.um6578_mode_and_palette().map_or(0xEE, |m| m.1[1]),
                    ppu.um6578_mode_and_palette().map_or(0xEE, |m| m.1[2]),
                );
            }
            if frame == 120 {
                let pc = core.cpu().pc;
                let bytes: Vec<String> = (pc.wrapping_sub(0x30)..pc.wrapping_add(0x30))
                    .map(|a| format!("{:02X}", core.read_memory(a)))
                    .collect();
                eprintln!(
                    "{name} around {:04X}: {}",
                    pc.wrapping_sub(0x30),
                    bytes.join(" ")
                );
                let pal = core.bus().ppu().um6578_mode_and_palette().map(|m| m.1);
                eprintln!("{name} palette {pal:02X?}");
                let regs: Vec<String> = (0x4032..=0x4036)
                    .map(|a| format!("{:02X}", core.read_memory(a)))
                    .collect();
                eprintln!(
                    "{name} irq regs {} p={:02X}",
                    regs.join(" "),
                    core.cpu().p()
                );
            }
            if frame % 200 == 199 {
                let mut picture = Vec::new();
                core.pixel_frame_indices_into(&mut picture);
                std::fs::write(format!("{out}/{name}-{frame}.bin"), &picture).unwrap();
            }
        }
    }
}

/// Lot SB2000: boots the SB-2000's BIOS image given in `ZAXNES_SB2000` with the disk image of
/// `ZAXNES_SB2000_DISK` (if set) in drive A, and dumps its screens to `ZAXNES_UM6578_OUT`.
#[test]
#[ignore = "needs the SB-2000's BIOS"]
fn sb2000_boots() {
    let (Ok(rom), Ok(out)) = (
        std::env::var("ZAXNES_SB2000"),
        std::env::var("ZAXNES_UM6578_OUT"),
    ) else {
        return;
    };
    let frames: u32 = std::env::var("ZAXNES_UM6578_FRAMES")
        .ok()
        .and_then(|f| f.parse().ok())
        .unwrap_or(600);
    let mut core = NesCore::new();
    let loaded = core.load_rom(&std::fs::read(&rom).unwrap(), "SB-2000.nes");
    assert!(loaded.success, "{:?}", loaded.error);
    assert!(core.has_floppy_drive());
    if let Ok(disk) = std::env::var("ZAXNES_SB2000_DISK") {
        assert!(core
            .insert_floppy(std::fs::read(disk).unwrap(), false)
            .is_ok());
    }
    for frame in 0..frames {
        let input = if frame % 120 >= 110 { 0x08 } else { 0 };
        core.run_frame(input);
        if frame % 60 == 0 {
            let ppu = core.bus().ppu();
            eprintln!(
                "sb2000 f{frame} pc={:04X} ctrl={:02X} mask={:02X} mode={:02X}",
                core.cpu().pc,
                ppu.control(),
                ppu.mask(),
                ppu.um6578_mode_and_palette().map_or(0xEE, |m| m.0),
            );
        }
        if frame % 100 == 99 {
            let mut picture = Vec::new();
            core.pixel_frame_indices_into(&mut picture);
            std::fs::write(format!("{out}/sb2000-{frame}.bin"), &picture).unwrap();
        }
    }
}
