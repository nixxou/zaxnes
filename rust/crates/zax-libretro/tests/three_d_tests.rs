//! The 3D of the core drawn into an offscreen OpenGL context, the way the frontend's framebuffer
//! receives it: `FlappyZaxNes` (the demo kept in `zax-app/demo`, out of git) and, from
//! `ZAXNES_LIBRETRO_ROMS`, Faxanadu with its bundled profile. A missing ROM, profile or OpenGL
//! skips the test with a line saying so; `ZAXNES_LIBRETRO_SHOTS` names a folder for the pictures.

use std::path::{Path, PathBuf};
use std::rc::Rc;

use zax_libretro::core::{Core, Options};
use zax_libretro::profiles;
use zax_render::offscreen::{ContextApi, OffscreenContext};
use zax_render::SceneRenderer;

const SIZE: (i32, i32) = (640, 360);

fn rom(name: &str) -> Option<Vec<u8>> {
    let demo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../zax-app/demo");
    let mut folders = vec![demo];
    if let Some(list) = std::env::var_os("ZAXNES_LIBRETRO_ROMS") {
        folders.extend(std::env::split_paths(&list));
    }
    folders
        .iter()
        .find_map(|folder| std::fs::read(folder.join(name)).ok())
}

/// A game loaded in 3D, or none with a line saying why.
fn three_d(name: &str) -> Option<Core> {
    three_d_with(name, Options::default())
}

fn three_d_with(name: &str, options: Options) -> Option<Core> {
    let Some(image) = rom(name) else {
        eprintln!("skipped: no {name}");
        return None;
    };
    let mut core = Core::load(&image, name, options).ok()?;
    // FlappyZaxNes's profile is not in the core (owner decision): the tests take the demo's.
    let demo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../zax-app/demo/flappyzaxnes.3dn");
    let own = (name == "FlappyZaxNes.nes")
        .then(|| std::fs::read(&demo).ok())
        .flatten()
        .and_then(|bytes| zax_profiles::format::load(&bytes, None, None).ok());
    let Some(document) = own.or_else(|| profiles::find(name, &image, None)) else {
        eprintln!("skipped: no profile for {name}");
        return None;
    };
    let tiles = document.hash_state().map(|state| state.tiles.clone());
    core.start_three_d(&document.profile, tiles, |line| eprintln!("{line}"))
        .ok()?;
    Some(core)
}

struct Gpu {
    context: OffscreenContext,
    renderer: SceneRenderer,
}

fn gpu() -> Option<Gpu> {
    let context = OffscreenContext::new(SIZE.0, SIZE.1, ContextApi::DesktopCore)
        .map_err(|error| eprintln!("skipped: no OpenGL ({error})"))
        .ok()?;
    let renderer = SceneRenderer::new(Rc::clone(&context.gl()), None).ok()?;
    Some(Gpu { context, renderer })
}

/// Draws the game's 3D and gives the picture as RGBA rows, the top one first.
fn draw(gpu: &mut Gpu, core: &mut Core) -> Vec<u8> {
    let target = gpu.context.target();
    let Some(three_d) = core.three_d_mut() else {
        return Vec::new();
    };
    let (scene, frame) = three_d.scene_and_frame();
    if gpu.renderer.render(&target, scene, &frame).is_err() {
        return Vec::new();
    }
    gpu.context.finish();
    gpu.context.read_pixels()
}

fn shot(rgba: &[u8], name: &str) {
    let Some(folder) = std::env::var_os("ZAXNES_LIBRETRO_SHOTS") else {
        return;
    };
    let path = Path::new(&folder).join(format!("{name}.png"));
    let Ok(file) = std::fs::File::create(&path) else {
        return;
    };
    let width = u32::try_from(SIZE.0).unwrap_or(1);
    let height = u32::try_from(SIZE.1).unwrap_or(1);
    let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    if let Ok(mut writer) = encoder.write_header() {
        let _ = writer.write_image_data(rgba);
    }
}

/// Runs `frames` frames with `input(frame)`, the camera following at 60 frames a second.
fn play(core: &mut Core, frames: u32, input: impl Fn(u32) -> u16) {
    for frame in 0..frames {
        core.run(input(frame));
        if let Some(three_d) = core.three_d_mut() {
            three_d.advance(1.0 / 60.0, (0.0, 0.0), 0.0);
        }
    }
}

fn varied(rgba: &[u8]) -> bool {
    rgba.get(..4)
        .is_some_and(|first| rgba.chunks_exact(4).any(|pixel| pixel != first))
}

#[test]
fn the_demo_draws_in_3d() {
    let Some(mut core) = three_d("FlappyZaxNes.nes") else {
        return;
    };
    let Some(mut gpu) = gpu() else {
        return;
    };
    play(&mut core, 240, |_| 0);
    let picture = draw(&mut gpu, &mut core);
    assert!(varied(&picture));
    shot(&picture, "3d-flappy");
    // The camera turned by the right stick for half a second.
    if let Some(three_d) = core.three_d_mut() {
        for _ in 0..30 {
            three_d.advance(1.0 / 60.0, (1.0, 0.0), 0.0);
        }
    }
    let turned = draw(&mut gpu, &mut core);
    assert_ne!(picture, turned, "the stick turns the camera");
    shot(&turned, "3d-flappy-turned");
}

#[test]
fn faxanadu_plays_in_3d() {
    let Some(mut core) = three_d("Faxanadu [USA][!!].nes") else {
        return;
    };
    let Some(mut gpu) = gpu() else {
        return;
    };
    // The title, Start, then walk right through Eolis.
    play(&mut core, 1800, |frame| {
        let start = matches!(frame % 300, 250..=255);
        let right = frame >= 1000;
        u16::from(start) << 3 | u16::from(right) << 7
    });
    let picture = draw(&mut gpu, &mut core);
    assert!(varied(&picture));
    shot(&picture, "3d-faxanadu");
}

#[test]
fn the_render_options_reach_the_scene_at_once() {
    let Some(mut core) = three_d("FlappyZaxNes.nes") else {
        return;
    };
    play(&mut core, 60, |_| 0);
    let mut options = core.options().clone();
    options.render.anti_alias = 3;
    options.render.enhanced = true;
    options.render.reflections = true;
    options.render.skybox = 2;
    core.set_options(options);
    let scene = core.three_d_mut().expect("in 3D").scene();
    assert_eq!(scene.settings.anti_alias(), 3);
    assert!(scene.settings.style.enhanced && scene.settings.style.reflections);
    assert_eq!(
        scene.settings.skybox,
        zax_render::scene::SkyboxKind::Fantasy
    );
    // Drawn so, without an error.
    let Some(mut gpu) = gpu() else {
        return;
    };
    play(&mut core, 60, |_| 0);
    let picture = draw(&mut gpu, &mut core);
    assert!(varied(&picture));
    shot(&picture, "3d-flappy-enhanced");
}

#[test]
fn y_and_l2_work_as_in_the_application() {
    use zax_libretro::three_d::CameraNews;
    let Some(mut core) = three_d("FlappyZaxNes.nes") else {
        return;
    };
    play(&mut core, 30, |_| 0);
    let frame = 1.0 / 60.0;
    let three_d = core.three_d_mut().expect("in 3D");
    // A short press of Y: 2D, another: 3D.
    for held in [true, true, false] {
        three_d.buttons(frame, held, false);
    }
    assert!(three_d.flat);
    for held in [true, false] {
        three_d.buttons(frame, held, false);
    }
    assert!(!three_d.flat);
    // Y held: 2D head on, staying so once let go.
    for _ in 0..40 {
        three_d.buttons(frame, true, false);
    }
    three_d.buttons(frame, false, false);
    assert!(three_d.flat && three_d.scene().picture_head_on);
    three_d.flat = false;
    // L2 held keeps the camera; turned, a short press puts it back.
    let news: Vec<_> = (0..40)
        .filter_map(|_| three_d.buttons(frame, false, true))
        .collect();
    assert_eq!(news, [CameraNews::Kept]);
    assert_eq!(three_d.buttons(frame, false, false), None);
    let kept = three_d.scene().camera.current().angles;
    for _ in 0..30 {
        three_d.advance(frame, (1.0, 0.0), 0.0);
    }
    assert_ne!(three_d.scene().camera.current().angles, kept);
    three_d.buttons(frame, false, true);
    assert_eq!(
        three_d.buttons(frame, false, false),
        Some(CameraNews::Restored)
    );
    assert_eq!(three_d.scene().camera.current().angles, kept);
}

#[test]
fn the_optimised_lua_plays_the_same() {
    let options = Options {
        optimized_lua: true,
        ..Options::default()
    };
    let (Some(mut fast), Some(mut plain)) = (
        three_d_with("FlappyZaxNes.nes", options),
        three_d("FlappyZaxNes.nes"),
    ) else {
        return;
    };
    let input = |frame: u32| u16::from(frame % 40 < 3) | u16::from(frame == 100) << 3;
    play(&mut fast, 400, input);
    play(&mut plain, 400, input);
    assert_eq!(fast.system_ram(), plain.system_ram());
}

/// `RetroArch`'s run-ahead of one frame: each frame runs, is saved, the next one runs ahead
/// with the same buttons and is shown, and the state comes back.
#[test]
fn the_frontends_run_ahead_keeps_the_game_on_its_course() {
    let name = "Faxanadu [USA][!!].nes";
    let (Some(mut ahead), Some(mut plain)) = (three_d(name), three_d(name)) else {
        return;
    };
    let input = |frame: u32| {
        let start = matches!(frame % 300, 250..=255);
        let right = frame >= 1000;
        u16::from(start) << 3 | u16::from(right) << 7
    };
    let mut state = vec![0; ahead.state_size()];
    for frame in 0..1500 {
        plain.run(input(frame));
        ahead.run(input(frame));
        assert!(ahead.save_state(&mut state));
        ahead.run(input(frame));
        assert!(ahead.load_state(&state));
    }
    assert_eq!(ahead.system_ram(), plain.system_ram());
    let Some(mut gpu) = gpu() else {
        return;
    };
    let picture = draw(&mut gpu, &mut ahead);
    assert!(varied(&picture));
    shot(&picture, "3d-faxanadu-run-ahead");
}

#[test]
fn a_3d_state_comes_back() {
    let Some(mut core) = three_d("FlappyZaxNes.nes") else {
        return;
    };
    play(&mut core, 120, |_| 0);
    let mut state = vec![0; core.state_size()];
    assert!(core.save_state(&mut state));
    play(&mut core, 60, |frame| u16::from(frame % 20 < 2));
    assert!(core.load_state(&state));
    let mut again = vec![0; core.state_size()];
    assert!(core.save_state(&mut again));
    assert_eq!(
        state, again,
        "the machine and the scripts' PData as they were"
    );
}

#[test]
fn a_zapper_aims_through_the_camera_in_3d() {
    let Some(mut core) = three_d("FlappyZaxNes.nes") else {
        return;
    };
    play(&mut core, 60, |_| 0);
    let size = core.three_d_size();
    let three_d = core.three_d_mut().expect("in 3D");
    let middle = three_d
        .aim((0.5, 0.5), size)
        .expect("the middle meets the picture");
    assert!(middle.is_on_screen(), "{middle:?}");
    let left = three_d
        .aim((0.25, 0.5), size)
        .expect("the left meets the picture");
    let lower = three_d
        .aim((0.5, 0.75), size)
        .expect("the bottom meets the picture");
    assert!(left.x < middle.x, "{left:?} {middle:?}");
    assert!(lower.y > middle.y, "{lower:?} {middle:?}");

    // In 2D (Y), the picture head on: the aim goes through the view it is drawn with, the
    // middle of the screen the middle of the picture (owner's Duck Hunt, 2026-12-19: through
    // the 3D camera it fell beside the sight).
    let frame = 1.0 / 60.0;
    for held in [true, true, false] {
        three_d.buttons(frame, held, false);
    }
    assert!(three_d.flat);
    play(&mut core, 2, |_| 0);
    let three_d = core.three_d_mut().expect("in 3D");
    for _ in 0..60 {
        three_d.advance(frame, (0.0, 0.0), 0.0);
    }
    let middle = three_d.aim((0.5, 0.5), size).expect("the middle meets the picture");
    assert!(
        (middle.x - 128).abs() <= 1 && (middle.y - 120).abs() <= 1,
        "{middle:?}"
    );
}

/// Lot SBS in the core (LIBRETRO-MORE): side by side, the frontend gets both eyes next to each
/// other, each at the size of the 3D without it; Half SBS keeps one eye's shape, Full SBS is
/// twice as wide.
#[test]
fn side_by_side_gives_the_frontend_both_eyes() {
    let Some(plain) = three_d("FlappyZaxNes.nes") else {
        return;
    };
    let one = plain.three_d_size();
    let shape = plain.three_d_aspect();
    for (layout, aspect) in [(1, shape), (2, shape * 2.0)] {
        let options = Options {
            sbs_3d: layout,
            ..Options::default()
        };
        let Some(core) = three_d_with("FlappyZaxNes.nes", options) else {
            return;
        };
        assert_eq!(one, core.three_d_eye_size());
        assert_eq!((one.0 * 2, one.1), core.three_d_size());
        assert!(
            (core.three_d_aspect() - aspect).abs() < 1e-3,
            "layout {layout}"
        );
        assert_eq!(0.035, core.eye_fraction());
    }
}

/// Issue #2 (Starman99x): a bezel shader made for 4:3 squashes the 3D unless the core gives a
/// 4:3 picture. With the 3D shape at 4:3, the size and the shape the frontend is told stay 4:3
/// whatever the resolution and the console's pixel shape (the lot SCALING's `pixel_aspect` is
/// the 2D picture's, never the 3D's). `FlappyZaxNes` is widened, so "widescreen" is 16:9 on it.
#[test]
fn the_3d_stays_4_3_for_bezel_shaders() {
    use zax_libretro::core::ThreeDAspect;
    for shape in [ThreeDAspect::FourThree] {
        for resolution in [(426, 240), (1280, 720), (1920, 1080)] {
            for pixel_aspect in [0_u8, 1, 2] {
                let options = Options {
                    three_d_aspect: shape,
                    resolution,
                    pixel_aspect,
                    ..Options::default()
                };
                let Some(core) = three_d_with("FlappyZaxNes.nes", options) else {
                    return;
                };
                let (width, height) = core.three_d_size();
                assert_eq!(resolution.1, height, "{shape:?} {resolution:?}");
                #[allow(clippy::cast_precision_loss)] // Screen sizes.
                let drawn = width as f32 / height as f32;
                let case = format!("{shape:?} {resolution:?} pixel aspect {pixel_aspect}");
                assert!((drawn - 4.0 / 3.0).abs() < 0.01, "{case}: {width}x{height}");
                assert!((core.three_d_aspect() - 4.0 / 3.0).abs() < 0.01, "{case}");
            }
        }
    }
}

/// The Zapper aims at the pixel drawn under the sight whatever the shape of the console's
/// pixels, in 3D and in 2D head on: each pixel placed on the screen as the renderer draws it
/// (`Scene::frame_view`, the opposite way of the aim) is the pixel aimed at there (owner's Duck
/// Hunt, 2026-12-19: the 2D picture was aimed through the 3D camera).
#[test]
fn the_zapper_aims_at_the_pixel_drawn_whatever_the_pixel_shape() {
    // Where the 2D picture's pixel 220 is drawn, for each shape: the shape reaches the scene.
    let mut drawn_edge = Vec::new();
    for pixel_aspect in [0_u8, 1, 2] {
        let options = Options {
            pixel_aspect,
            ..Options::default()
        };
        let Some(mut core) = three_d_with("FlappyZaxNes.nes", options) else {
            return;
        };
        play(&mut core, 60, |_| 0);
        let size = core.three_d_size();
        let frame = 1.0 / 60.0;
        for flat in [false, true] {
            let three_d = core.three_d_mut().expect("in 3D");
            if flat {
                for held in [true, true, false] {
                    three_d.buttons(frame, held, false);
                }
            }
            play(&mut core, 30, |_| 0);
            let three_d = core.three_d_mut().expect("in 3D");
            let scene = three_d.scene();
            #[allow(clippy::cast_precision_loss)]
            let target = [size.0 as f32, size.1 as f32];
            let view = scene.frame_view(scene.projection_aspect(target[0] / target[1]));
            for pixel in [[40.5_f32, 60.5], [128.5, 120.5], [220.5, 200.5]] {
                let Some(at) = zax_render::zapper::pointer_of_pixel(
                    &view,
                    target,
                    pixel,
                    zax_render::numerics::Vector3::ZERO,
                    1.0,
                    scene.effective_bend(),
                ) else {
                    continue;
                };
                let aimed = three_d
                    .aim((at[0] / target[0], at[1] / target[1]), size)
                    .expect("on the picture");
                if flat && pixel[0] > 200.0 {
                    drawn_edge.push((pixel_aspect, at[0]));
                }
                #[allow(clippy::cast_possible_truncation)]
                let wanted = (pixel[0] as i32, pixel[1] as i32);
                assert!(
                    (aimed.x - wanted.0).abs() <= 1 && (aimed.y - wanted.1).abs() <= 1,
                    "pixel aspect {pixel_aspect}, 2D {flat}: {pixel:?} drawn at {at:?} aims {aimed:?}"
                );
            }
        }
    }
    assert_eq!(3, drawn_edge.len(), "{drawn_edge:?}");
    if let [(_, auto), (_, ntsc), (_, square)] = drawn_edge[..] {
        assert!((ntsc - square).abs() > 1.0, "8:7 is drawn wider than square: {drawn_edge:?}");
        assert!((auto - ntsc).abs() < 0.5, "Auto is the NTSC console's 8:7: {drawn_edge:?}");
    }
}
