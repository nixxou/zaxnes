//! The HD pack in the core (lot LIBRETRO-MORE): a pack named like the ROM in
//! `<system>/Zaxnes/hdpacks` is read and draws the picture at its scale. The ROM comes from
//! `ZAXNES_LIBRETRO_ROMS` and the pack from `ZAXNES_HD_PACK` (a folder holding a `hires.txt`
//! made for that ROM); a missing one skips the test with a line saying so.

use std::path::PathBuf;

use zax_libretro::core::{Core, Options};

const ROM: &str = "Castlevania [USA][!!].nes";

fn rom(name: &str) -> Option<Vec<u8>> {
    let list = std::env::var_os("ZAXNES_LIBRETRO_ROMS")?;
    std::env::split_paths(&list).find_map(|folder| std::fs::read(folder.join(name)).ok())
}

/// Copies the folder `from` into `to`, files only, one level of folders.
fn copy_folder(from: &std::path::Path, to: &std::path::Path) -> Option<()> {
    std::fs::create_dir_all(to).ok()?;
    for entry in std::fs::read_dir(from).ok()? {
        let path = entry.ok()?.path();
        let target = to.join(path.file_name()?);
        if path.is_dir() {
            copy_folder(&path, &target)?;
        } else {
            std::fs::copy(&path, &target).ok()?;
        }
    }
    Some(())
}

#[test]
fn an_hd_pack_draws_the_picture_at_its_scale() {
    // On a stack of 1 MiB, the frontend's main thread on Windows.
    let run = std::thread::Builder::new()
        .stack_size(1 << 20)
        .spawn(draw_at_scale)
        .map(std::thread::JoinHandle::join);
    assert!(matches!(run, Ok(Ok(()))), "the drawing thread failed");
}

fn draw_at_scale() {
    let (Some(image), Some(pack)) = (rom(ROM), std::env::var_os("ZAXNES_HD_PACK")) else {
        eprintln!("skipped: no {ROM} or no ZAXNES_HD_PACK");
        return;
    };
    let system = std::env::temp_dir().join(format!("zax-libretro-hd-{}", std::process::id()));
    let folder = system
        .join(zax_libretro::hd_pack::FOLDER)
        .join("Castlevania [USA][!!]");
    assert!(copy_folder(&PathBuf::from(pack), &folder).is_some());
    // The options of a frontend's file when `ZAXNES_OPT` names one (as RetroArch saved them).
    let options = std::env::var_os("ZAXNES_OPT")
        .and_then(|path| std::fs::read_to_string(path).ok())
        .map_or_else(
            || Options {
                hd_pack: true,
                three_d: false,
                widescreen: false,
                ..Options::default()
            },
            |text| {
                let value = |key: &str| {
                    text.lines()
                        .filter_map(|line| line.split_once(" = "))
                        .find(|(name, _)| *name == key)
                        .map(|(_, value)| value.trim_matches('"').to_owned())
                };
                zax_libretro::options::read(&value, &[])
            },
        );
    let core = Core::load(&image, ROM, options);
    let Ok(mut core) = core else {
        unreachable!("the ROM loads: {:?}", core.err());
    };
    assert!(core.hd_pack_wanted());
    assert_eq!(None, core.start_hd_pack(&system));
    // As the frontend: frames run while the pack is read, polled once a frame.
    let mut read = None;
    for _ in 0..900 {
        if read.is_none() {
            read = core.poll_hd_pack();
        }
        core.run(0);
        let (pixels, width, height) = core.picture();
        assert_eq!(
            pixels.len(),
            width as usize * height as usize,
            "{width} x {height}"
        );
    }
    let _ = std::fs::remove_dir_all(&system);
    assert!(matches!(read, Some(Ok(_))), "{read:?}");
    let (_, width, height) = core.picture();
    assert_eq!((1024, 960), (width, height));
}
