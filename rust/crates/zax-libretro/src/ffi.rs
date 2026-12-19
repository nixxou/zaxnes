//! The libretro API: the `retro_*` functions `RetroArch` calls, and the frontend's callbacks.
//!
//! This is the one module of the crate with `unsafe` (owner decision, 2026-11-12, as for the C
//! layers of `zax-achievements` and `zax-android`): a C interface hands raw pointers both ways.
//! It only moves data between them and [`Core`]; every decision is made in safe code.
//!
//! The structures and numbers are those of `libretro.h` (API version 1). The game and the
//! OpenGL renderer live in thread-local storage: the frontend calls a core from one thread, and
//! the Lua runtime and the GL objects are not to be shared between threads anyway.

use std::cell::RefCell;
use std::ffi::{c_char, c_uint, c_void, CStr, CString};
use std::num::NonZeroU32;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::{Mutex, PoisonError};

use zax_render::target::RenderTarget;
use zax_render::SceneRenderer;

use crate::core::{Core, Options, MAX_HEIGHT, MAX_WIDTH, SAMPLE_RATE};
use crate::options;
use crate::profiles;
use crate::three_d::CameraNews;

const API_VERSION: c_uint = 1;

const ENVIRONMENT_SET_MESSAGE: c_uint = 6;
const ENVIRONMENT_GET_SYSTEM_DIRECTORY: c_uint = 9;
const ENVIRONMENT_SET_PIXEL_FORMAT: c_uint = 10;
const ENVIRONMENT_SET_INPUT_DESCRIPTORS: c_uint = 11;
const ENVIRONMENT_SET_DISK_CONTROL_INTERFACE: c_uint = 13;
const ENVIRONMENT_SET_HW_RENDER: c_uint = 14;
const ENVIRONMENT_GET_DISK_CONTROL_INTERFACE_VERSION: c_uint = 57;
const ENVIRONMENT_SET_DISK_CONTROL_EXT_INTERFACE: c_uint = 58;
const ENVIRONMENT_GET_VARIABLE: c_uint = 15;
const ENVIRONMENT_SET_VARIABLES: c_uint = 16;
const ENVIRONMENT_GET_VARIABLE_UPDATE: c_uint = 17;
const ENVIRONMENT_GET_LOG_INTERFACE: c_uint = 27;
const ENVIRONMENT_SET_SYSTEM_AV_INFO: c_uint = 32;
const ENVIRONMENT_SET_GEOMETRY: c_uint = 37;
const ENVIRONMENT_GET_CORE_OPTIONS_VERSION: c_uint = 52;
const ENVIRONMENT_SET_CORE_OPTIONS_V2: c_uint = 67;
/// `RETRO_ENVIRONMENT_SET_CONTENT_INFO_OVERRIDE`.
const ENVIRONMENT_SET_CONTENT_INFO_OVERRIDE: c_uint = 65;
/// `RETRO_NUM_CORE_OPTION_VALUES_MAX`: the values of an option, its closing null pair included.
const OPTION_VALUES_MAX: usize = 128;

const PIXEL_FORMAT_XRGB8888: c_uint = 1;
const HW_CONTEXT_OPENGL_CORE: c_uint = 3;
const DEVICE_JOYPAD: c_uint = crate::ports::DEVICE_JOYPAD;
/// `RETRO_DEVICE_LIGHTGUN`, the device class the Zapper is read from.
const DEVICE_LIGHTGUN: c_uint = crate::ports::DEVICE_LIGHTGUN;
/// `RETRO_DEVICE_MOUSE`, the device class the paddle and the Super NES mouse are read from.
const DEVICE_MOUSE: c_uint = crate::ports::DEVICE_MOUSE;
const ENVIRONMENT_SET_CONTROLLER_INFO: c_uint = 35;
const ENVIRONMENT_SET_MEMORY_MAPS: c_uint = 0x24 | 0x1_0000;
const ENVIRONMENT_SET_SUPPORT_ACHIEVEMENTS: c_uint = 0x2A | 0x1_0000;
/// `RETRO_MEMDESC_SYSTEM_RAM` and `RETRO_MEMDESC_SAVE_RAM`.
const MEMDESC_SYSTEM_RAM: u64 = 1 << 2;
const MEMDESC_SAVE_RAM: u64 = 1 << 3;
const LIGHTGUN_TRIGGER: c_uint = 2;
const LIGHTGUN_SCREEN_X: c_uint = 13;
const LIGHTGUN_SCREEN_Y: c_uint = 14;
const LIGHTGUN_IS_OFFSCREEN: c_uint = 15;
const LIGHTGUN_RELOAD: c_uint = 16;
/// What a Zapper port reads while its trigger is released, and held.
const ZAPPER_RELEASED: u8 = 0x10;
const ZAPPER_PRESSED: u8 = 0x00;
const DEVICE_ANALOG: c_uint = 5;
const ANALOG_RIGHT: c_uint = 1;
/// `RETRO_DEVICE_INDEX_ANALOG_BUTTON`: the analog value of a pad's button.
const ANALOG_BUTTON: c_uint = 2;
/// The `RetroPad`'s west and north buttons, and its shoulders.
const JOYPAD_Y: c_uint = 1;
const JOYPAD_X: c_uint = 9;
const JOYPAD_L: c_uint = 10;
const JOYPAD_R: c_uint = 11;
const JOYPAD_L2: c_uint = 12;
const JOYPAD_R2: c_uint = 13;
const JOYPAD_L3: c_uint = 14;
const JOYPAD_R3: c_uint = 15;
/// The keys of the camera (`RETROK_*`): the keypad, + and -.
const RETROK_KP2: c_uint = 258;
const RETROK_KP4: c_uint = 260;
const RETROK_KP5: c_uint = 261;
const RETROK_KP6: c_uint = 262;
const RETROK_KP8: c_uint = 264;
const RETROK_KP_MINUS: c_uint = 269;
const RETROK_KP_PLUS: c_uint = 270;
const RETROK_MINUS: c_uint = 45;
const RETROK_EQUALS: c_uint = 61;
const RETROK_PLUS: c_uint = 43;

/// `RETRO_DEVICE_KEYBOARD`, read for the VS. System cabinet.
const DEVICE_KEYBOARD: c_uint = 3;
/// `RETROK_5`, `RETROK_6` and `RETROK_9`: coin 1, coin 2 and service, MAME's keys (and the
/// application's, `default_bindings.rs`).
const KEY_COIN_1: c_uint = 53;
const KEY_COIN_2: c_uint = 54;
const KEY_SERVICE: c_uint = 57;
const MEMORY_SAVE_RAM: c_uint = 0;
const MEMORY_SYSTEM_RAM: c_uint = 2;
const REGION_NTSC: c_uint = 0;
const REGION_PAL: c_uint = 1;
const LOG_INFO: c_uint = 1;
/// `RETRO_LOG_WARN`.
const LOG_WARN: c_uint = 2;
const LOG_ERROR: c_uint = 3;
/// The widest and tallest the 3D is drawn at.
const MAX_3D: (c_uint, c_uint) = (3840, 2160);

/// The libretro joypad buttons in the NES pad's bit order: A, B, Select, Start, Up, Down,
/// Left, Right (`RETRO_DEVICE_ID_JOYPAD_*`).
const PAD: [(c_uint, &CStr); 8] = [
    (8, c"A"),
    (0, c"B"),
    (2, c"Select"),
    (3, c"Start"),
    (4, c"Up"),
    (5, c"Down"),
    (6, c"Left"),
    (7, c"Right"),
];

/// The other controls of the 3D, named in the frontend's input menu: the application's own
/// places (HOWTO-RUN, the gamepad table): west 2D / 3D, north the default view, LB / RB the
/// camera farther / nearer, L2 keeps and puts back its angle, the right stick turns it.
const CAMERA: [(c_uint, c_uint, c_uint, &CStr); 7] = [
    (DEVICE_ANALOG, ANALOG_RIGHT, 0, c"Camera: turn"),
    (DEVICE_ANALOG, ANALOG_RIGHT, 1, c"Camera: tilt"),
    (DEVICE_JOYPAD, 0, JOYPAD_L, c"Camera: farther"),
    (DEVICE_JOYPAD, 0, JOYPAD_R, c"Camera: nearer"),
    (DEVICE_JOYPAD, 0, JOYPAD_Y, c"2D / 3D (hold: 2D head on)"),
    (
        DEVICE_JOYPAD,
        0,
        JOYPAD_L2,
        c"Camera: put back (hold: keep)",
    ),
    (DEVICE_JOYPAD, 0, JOYPAD_X, c"Default view"),
];

/// The VS. System cabinet on pad 1 (the keyboard's 5, 6 and 9 work too).
const CABINET: [(c_uint, c_uint, c_uint, &CStr); 2] = [
    (DEVICE_JOYPAD, 0, JOYPAD_L3, c"VS. System: coin 1 (key 5)"),
    (DEVICE_JOYPAD, 0, JOYPAD_R3, c"VS. System: coin 2 (key 6)"),
];

type EnvironmentFn = unsafe extern "C" fn(cmd: c_uint, data: *mut c_void) -> bool;
type VideoRefreshFn =
    unsafe extern "C" fn(data: *const c_void, width: c_uint, height: c_uint, pitch: usize);
type AudioSampleFn = unsafe extern "C" fn(left: i16, right: i16);
type AudioSampleBatchFn = unsafe extern "C" fn(data: *const i16, frames: usize) -> usize;
type InputPollFn = unsafe extern "C" fn();
type InputStateFn =
    unsafe extern "C" fn(port: c_uint, device: c_uint, index: c_uint, id: c_uint) -> i16;
type LogFn = unsafe extern "C" fn(level: c_uint, format: *const c_char, ...);
type HwContextFn = unsafe extern "C" fn();
type HwFramebufferFn = unsafe extern "C" fn() -> usize;
type HwProcAddressFn = unsafe extern "C" fn(symbol: *const c_char) -> *const c_void;

#[repr(C)]
pub struct SystemInfo {
    library_name: *const c_char,
    library_version: *const c_char,
    valid_extensions: *const c_char,
    need_fullpath: bool,
    block_extract: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GameGeometry {
    base_width: c_uint,
    base_height: c_uint,
    max_width: c_uint,
    max_height: c_uint,
    aspect_ratio: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SystemTiming {
    fps: f64,
    sample_rate: f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SystemAvInfo {
    geometry: GameGeometry,
    timing: SystemTiming,
}

#[repr(C)]
pub struct GameInfo {
    path: *const c_char,
    data: *const c_void,
    size: usize,
    meta: *const c_char,
}

#[repr(C)]
struct Variable {
    key: *const c_char,
    value: *const c_char,
}

/// `struct retro_core_option_value`.
#[repr(C)]
#[derive(Clone, Copy)]
struct OptionValue {
    value: *const c_char,
    label: *const c_char,
}

/// `struct retro_core_option_v2_category`.
#[repr(C)]
struct OptionCategory {
    key: *const c_char,
    desc: *const c_char,
    info: *const c_char,
}

/// `struct retro_core_option_v2_definition`.
#[repr(C)]
struct OptionDefinition {
    key: *const c_char,
    desc: *const c_char,
    desc_categorized: *const c_char,
    info: *const c_char,
    info_categorized: *const c_char,
    category_key: *const c_char,
    values: [OptionValue; OPTION_VALUES_MAX],
    default_value: *const c_char,
}

/// `struct retro_core_options_v2`.
#[repr(C)]
struct OptionsV2 {
    categories: *mut OptionCategory,
    definitions: *mut OptionDefinition,
}

/// `struct retro_controller_description`.
#[repr(C)]
#[derive(Clone, Copy)]
struct ControllerDescription {
    desc: *const c_char,
    id: c_uint,
}

/// `struct retro_controller_info`.
#[repr(C)]
struct ControllerInfo {
    types: *const ControllerDescription,
    num_types: c_uint,
}

#[repr(C)]
struct InputDescriptor {
    port: c_uint,
    device: c_uint,
    index: c_uint,
    id: c_uint,
    description: *const c_char,
}

#[repr(C)]
struct LogCallback {
    log: Option<LogFn>,
}

/// `struct retro_hw_render_callback`.
#[repr(C)]
struct HwRenderCallback {
    context_type: c_uint,
    context_reset: Option<HwContextFn>,
    get_current_framebuffer: Option<HwFramebufferFn>,
    get_proc_address: Option<HwProcAddressFn>,
    depth: bool,
    stencil: bool,
    bottom_left_origin: bool,
    version_major: c_uint,
    version_minor: c_uint,
    cache_context: bool,
    context_destroy: Option<HwContextFn>,
    debug_context: bool,
}

/// The frontend's callbacks.
#[derive(Clone, Copy)]
struct Frontend {
    environment: Option<EnvironmentFn>,
    video_refresh: Option<VideoRefreshFn>,
    audio_sample_batch: Option<AudioSampleBatchFn>,
    input_poll: Option<InputPollFn>,
    input_state: Option<InputStateFn>,
    log: Option<LogFn>,
    framebuffer: Option<HwFramebufferFn>,
    proc_address: Option<HwProcAddressFn>,
}

static FRONTEND: Mutex<Frontend> = Mutex::new(Frontend {
    environment: None,
    video_refresh: None,
    audio_sample_batch: None,
    input_poll: None,
    input_state: None,
    log: None,
    framebuffer: None,
    proc_address: None,
});

/// The renderer of the 3D, on the frontend's OpenGL context, and the framebuffer it draws into.
struct Gl {
    renderer: SceneRenderer,
    context: Rc<glow::Context>,
    target: Option<OwnTarget>,
    /// LIBRETRO-PORTABLE L7: the texture of R.O.B.'s panel and the framebuffer it is read
    /// through, made the first time the robot stands beside the 3D.
    rob_panel: Option<(glow::Texture, glow::Framebuffer)>,
}

/// The core's own framebuffer: the 3D is drawn there with OpenGL's bottom-left origin, then
/// copied upside down into the frontend's, which is declared with a top-left origin as the 2D
/// frames are. So the 2D and the 3D reach the frontend the same way up: a shader preset needs
/// no flip of its own for this core under `glcore` (GitHub issue #2).
struct OwnTarget {
    framebuffer: glow::Framebuffer,
    colour: glow::Renderbuffer,
    depth: glow::Renderbuffer,
    size: (u32, u32),
}

impl OwnTarget {
    /// A framebuffer of `width` x `height`, colour, depth and stencil; none when OpenGL refuses.
    fn new(gl: &glow::Context, (width, height): (u32, u32)) -> Option<Self> {
        use glow::HasContext as _;
        let (w, h) = (
            i32::try_from(width).unwrap_or(1),
            i32::try_from(height).unwrap_or(1),
        );
        // SAFETY: OpenGL calls on the frontend's context, current during `retro_run`; every
        // object made here is deleted by `delete` before the context goes.
        unsafe {
            let framebuffer = gl.create_framebuffer().ok()?;
            let colour = gl.create_renderbuffer().ok()?;
            let depth = gl.create_renderbuffer().ok()?;
            gl.bind_renderbuffer(glow::RENDERBUFFER, Some(colour));
            gl.renderbuffer_storage(glow::RENDERBUFFER, glow::RGBA8, w, h);
            gl.bind_renderbuffer(glow::RENDERBUFFER, Some(depth));
            gl.renderbuffer_storage(glow::RENDERBUFFER, glow::DEPTH24_STENCIL8, w, h);
            gl.bind_renderbuffer(glow::RENDERBUFFER, None);
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(framebuffer));
            gl.framebuffer_renderbuffer(
                glow::FRAMEBUFFER,
                glow::COLOR_ATTACHMENT0,
                glow::RENDERBUFFER,
                Some(colour),
            );
            gl.framebuffer_renderbuffer(
                glow::FRAMEBUFFER,
                glow::DEPTH_STENCIL_ATTACHMENT,
                glow::RENDERBUFFER,
                Some(depth),
            );
            let complete =
                gl.check_framebuffer_status(glow::FRAMEBUFFER) == glow::FRAMEBUFFER_COMPLETE;
            gl.bind_framebuffer(glow::FRAMEBUFFER, None);
            let target = Self {
                framebuffer,
                colour,
                depth,
                size: (width, height),
            };
            if complete {
                Some(target)
            } else {
                target.delete(gl);
                None
            }
        }
    }

    fn delete(self, gl: &glow::Context) {
        use glow::HasContext as _;
        // SAFETY: objects this core made on the context still current.
        unsafe {
            gl.delete_framebuffer(self.framebuffer);
            gl.delete_renderbuffer(self.colour);
            gl.delete_renderbuffer(self.depth);
        }
    }
}

thread_local! {
    /// The game loaded. Boxed so that the memory handed out by [`retro_get_memory_data`] stays
    /// where it is until the game is unloaded.
    static GAME: RefCell<Option<Box<Core>>> = const { RefCell::new(None) };
    /// LIBRETRO-PORTABLE L3: the file of the game's Turbo File or Battle Box, the content last
    /// written and the frames since.
    static STORAGE: RefCell<Option<(PathBuf, Vec<u8>, u32)>> = const { RefCell::new(None) };
    /// LIBRETRO-PORTABLE L9: the disk menu of a computer's floppies or a Data Recorder's tapes.
    static SHELF: RefCell<Option<crate::media::Shelf>> = const { RefCell::new(None) };
    /// LIBRETRO-PORTABLE L8: the card the option last swiped, and whether pad 1's R3 is held.
    static BARCODE: RefCell<(String, bool)> = const { RefCell::new((String::new(), false)) };
    /// The 3D renderer, from the frontend's `context_reset` to its `context_destroy`.
    static GL: RefCell<Option<Gl>> = const { RefCell::new(None) };
}

/// The device the frontend plugged into each port, kept for a game loaded after.
static PORT_DEVICES: Mutex<[c_uint; 2]> = Mutex::new([DEVICE_JOYPAD; 2]);

/// The Famicom Disk System's drive as the frontend's disk menu sees it (lot LIBRETRO-MORE): the
/// tray open, and the side chosen while it is (each side of a disk is one "image").
static TRAY: Mutex<(bool, usize)> = Mutex::new((false, 0));

/// `retro_memory_descriptor`.
#[repr(C)]
struct MemoryDescriptor {
    flags: u64,
    ptr: *mut c_void,
    offset: usize,
    start: usize,
    select: usize,
    disconnect: usize,
    len: usize,
    addrspace: *const c_char,
}

/// `retro_memory_map`.
#[repr(C)]
struct MemoryMap {
    descriptors: *const MemoryDescriptor,
    num_descriptors: c_uint,
}

thread_local! {
    /// The descriptors the frontend was given, kept while the game is loaded (the frontend reads
    /// them through the pointer it was given).
    static MEMORY_MAP: RefCell<Vec<MemoryDescriptor>> = const { RefCell::new(Vec::new()) };
}

/// The game's memory as RetroAchievements reads it (lot LIBRETRO-MORE, as `FCEUmm` and Mesen
/// declare it): the console's 2 KiB at `$0000` and the cartridge's work RAM at `$6000` (the
/// Disk System's 32 KiB up to `$DFFF`). Called once the game is in its box: the memory must not
/// move afterwards, and does not (a state is read into it).
fn declare_memory_map() {
    let descriptors = with_game(|core| {
        let disk = core.disk_sides() > 0;
        let battery = !core.save_ram().is_empty();
        let ram = core.system_ram();
        let mut descriptors = vec![MemoryDescriptor {
            flags: MEMDESC_SYSTEM_RAM,
            ptr: ram.as_mut_ptr().cast(),
            offset: 0,
            start: 0x0000,
            select: 0,
            disconnect: 0,
            len: ram.len(),
            addrspace: std::ptr::null(),
        }];
        let work = core.work_ram();
        let len = work.len().min(if disk { 0x8000 } else { 0x2000 });
        if len > 0 {
            descriptors.push(MemoryDescriptor {
                flags: if battery { MEMDESC_SAVE_RAM } else { 0 },
                ptr: work.as_mut_ptr().cast(),
                offset: 0,
                start: 0x6000,
                select: 0,
                disconnect: 0,
                len,
                addrspace: std::ptr::null(),
            });
        }
        descriptors
    })
    .unwrap_or_default();
    MEMORY_MAP.with(|map| {
        let mut map = map.borrow_mut();
        *map = descriptors;
        let mut memory = MemoryMap {
            descriptors: map.as_ptr(),
            num_descriptors: c_uint::try_from(map.len()).unwrap_or(0),
        };
        environment(ENVIRONMENT_SET_MEMORY_MAPS, &mut memory);
    });
    let mut supported = true;
    environment(ENVIRONMENT_SET_SUPPORT_ACHIEVEMENTS, &mut supported);
}

/// The BIOS a disk image runs with, in the frontend's system folder (as Mesen and `FCEUmm`).
const FDS_BIOS: &str = "disksys.rom";

/// `retro_disk_control_ext_callback`; its first seven functions are
/// `retro_disk_control_callback`, the interface of version 0.
#[repr(C)]
struct DiskControl {
    set_eject_state: unsafe extern "C" fn(bool) -> bool,
    get_eject_state: unsafe extern "C" fn() -> bool,
    get_image_index: unsafe extern "C" fn() -> c_uint,
    set_image_index: unsafe extern "C" fn(c_uint) -> bool,
    get_num_images: unsafe extern "C" fn() -> c_uint,
    replace_image_index: unsafe extern "C" fn(c_uint, *const GameInfo) -> bool,
    add_image_index: unsafe extern "C" fn() -> bool,
    set_initial_image: unsafe extern "C" fn(c_uint, *const c_char) -> bool,
    get_image_path: unsafe extern "C" fn(c_uint, *mut c_char, usize) -> bool,
    get_image_label: unsafe extern "C" fn(c_uint, *mut c_char, usize) -> bool,
}

static DISK_CONTROL: DiskControl = DiskControl {
    set_eject_state: disk_set_eject_state,
    get_eject_state: disk_get_eject_state,
    get_image_index: disk_get_image_index,
    set_image_index: disk_set_image_index,
    get_num_images: disk_get_num_images,
    replace_image_index: disk_replace_image_index,
    add_image_index: disk_add_image_index,
    set_initial_image: disk_set_initial_image,
    get_image_path: disk_get_image_path,
    get_image_label: disk_get_image_label,
};

fn tray() -> std::sync::MutexGuard<'static, (bool, usize)> {
    TRAY.lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Opens the tray (the disk comes out) or closes it on the side chosen.
unsafe extern "C" fn disk_set_eject_state(ejected: bool) -> bool {
    if let Some(done) = with_shelf(|shelf, core| report(shelf.set_ejected(core, ejected))) {
        return done;
    }
    let side = {
        let mut tray = tray();
        tray.0 = ejected;
        tray.1
    };
    with_game(|core| {
        if ejected {
            core.eject_disk();
        } else {
            core.insert_disk(side);
        }
    })
    .is_some()
}

unsafe extern "C" fn disk_get_eject_state() -> bool {
    if let Some(ejected) = with_shelf(|shelf, _| shelf.ejected) {
        return ejected;
    }
    tray().0
}

/// The side chosen while the tray is open or the disk is going in, else the one in the drive
/// (the BIOS and the drive's automatic changes turn sides on their own).
unsafe extern "C" fn disk_get_image_index() -> c_uint {
    if let Some(chosen) = with_shelf(|shelf, _| shelf.chosen) {
        return c_uint::try_from(chosen).unwrap_or(0);
    }
    let (ejected, chosen) = *tray();
    let side = if ejected {
        chosen
    } else {
        with_game(|core| core.disk_side())
            .flatten()
            .unwrap_or(chosen)
    };
    c_uint::try_from(side).unwrap_or(0)
}

/// Chooses the side to put in; with the tray shut (a frontend that does not open it first), the
/// side goes in at once.
unsafe extern "C" fn disk_set_image_index(index: c_uint) -> bool {
    let Ok(side) = usize::try_from(index) else {
        return false;
    };
    if let Some(done) = with_shelf(|shelf, core| match shelf.choose(core, side) {
        Ok(known) => known,
        Err(message) => report(Err(message)),
    }) {
        return done;
    }
    let sides = with_game(|core| core.disk_sides()).unwrap_or(0);
    if side >= sides {
        return false;
    }
    let ejected = {
        let mut tray = tray();
        tray.1 = side;
        tray.0
    };
    if !ejected {
        with_game(|core| core.insert_disk(side));
    }
    true
}

unsafe extern "C" fn disk_get_num_images() -> c_uint {
    if let Some(count) = with_shelf(|shelf, _| shelf.media.len()) {
        return c_uint::try_from(count).unwrap_or(0);
    }
    with_game(|core| core.disk_sides())
        .and_then(|sides| c_uint::try_from(sides).ok())
        .unwrap_or(0)
}

/// A disk's sides come from the one image loaded: none is added or replaced. A machine's media
/// take the file the frontend appends (LIBRETRO-PORTABLE L9).
unsafe extern "C" fn disk_replace_image_index(index: c_uint, info: *const GameInfo) -> bool {
    let Ok(index) = usize::try_from(index) else {
        return false;
    };
    // SAFETY: the frontend passes a readable structure, or none.
    let info = unsafe { info.as_ref() };
    let file = info.and_then(|info| {
        let path = (!info.path.is_null())
            // SAFETY: a NUL-terminated path.
            .then(|| PathBuf::from(unsafe { CStr::from_ptr(info.path) }.to_string_lossy().into_owned()))?;
        let bytes = if info.data.is_null() {
            std::fs::read(&path).ok()?
        } else {
            // SAFETY: `data` is `size` readable bytes for the call.
            unsafe { std::slice::from_raw_parts(info.data.cast::<u8>(), info.size) }.to_vec()
        };
        Some((path, bytes))
    });
    with_shelf(|shelf, _| match &file {
        Some((path, bytes)) => {
            let name = path
                .file_name()
                .map_or_else(String::new, |name| name.to_string_lossy().into_owned());
            shelf.replace(index, &name, bytes.clone(), Some(path))
        }
        // No file: the place is taken away, as `libretro.h` asks.
        None if index < shelf.media.len() && !shelf.media[index].new_recording => {
            shelf.media.remove(index);
            shelf.chosen = shelf.chosen.min(shelf.media.len().saturating_sub(1));
            true
        }
        None => false,
    })
    .unwrap_or(false)
}

unsafe extern "C" fn disk_add_image_index() -> bool {
    with_shelf(|shelf, _| {
        shelf.add();
        true
    })
    .unwrap_or(false)
}

unsafe extern "C" fn disk_set_initial_image(_index: c_uint, _path: *const c_char) -> bool {
    false
}

unsafe extern "C" fn disk_get_image_path(_index: c_uint, _path: *mut c_char, _len: usize) -> bool {
    false
}

/// "Disk 1 side A", "Disk 1 side B", "Disk 2 side A" ...
unsafe extern "C" fn disk_get_image_label(index: c_uint, label: *mut c_char, len: usize) -> bool {
    if label.is_null() || len == 0 {
        return false;
    }
    let shelf_label = with_shelf(|shelf, _| {
        usize::try_from(index)
            .ok()
            .and_then(|index| shelf.label(index))
            .map(str::to_owned)
    });
    let text = match shelf_label {
        Some(Some(text)) => text,
        Some(None) => return false,
        None => format!(
            "Disk {} side {}",
            index / 2 + 1,
            if index % 2 == 0 { 'A' } else { 'B' }
        ),
    };
    let bytes = text.as_bytes();
    let count = bytes.len().min(len - 1);
    // SAFETY: the frontend gives `len` writable bytes at `label`; `count + 1 <= len`.
    unsafe {
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), label.cast::<u8>(), count);
        *label.add(count) = 0;
    }
    true
}

/// LIBRETRO-PORTABLE L9: runs `act` on the disk menu of the machine's media and the game,
/// none when the game has no such menu.
fn with_shelf<R>(act: impl FnOnce(&mut crate::media::Shelf, &mut Core) -> R) -> Option<R> {
    SHELF.with(|shelf| {
        let mut shelf = shelf.borrow_mut();
        let shelf = shelf.as_mut()?;
        with_game(|core| act(shelf, core))
    })
}

/// What a medium's change came to: `true`, or `false` with the message shown.
fn report(result: Result<(), String>) -> bool {
    match result {
        Ok(()) => true,
        Err(message) => {
            log(LOG_WARN, &message);
            show_text(&message, 4.0);
            false
        }
    }
}

/// Gives the frontend the disk menu, for a disk image: the extended interface when it has it.
fn declare_disk_control() {
    *tray() = (false, 0);
    let mut version: c_uint = 0;
    let extended =
        environment(ENVIRONMENT_GET_DISK_CONTROL_INTERFACE_VERSION, &mut version) && version >= 1;
    let mut control = std::ptr::from_ref(&DISK_CONTROL);
    let command = if extended {
        ENVIRONMENT_SET_DISK_CONTROL_EXT_INTERFACE
    } else {
        ENVIRONMENT_SET_DISK_CONTROL_INTERFACE
    };
    // The frontend reads the structure through the pointer `control` holds; both interfaces
    // begin the same way, so the first API reads the first seven functions only.
    let _ = environment_pointer(command, &mut control);
}

/// [`environment`] for a command whose data is the address of a structure the core keeps.
fn environment_pointer<T>(cmd: c_uint, data: &mut *const T) -> bool {
    let Some(callback) = frontend().environment else {
        return false;
    };
    // SAFETY: `*data` points to the `'static` structure `libretro.h` gives for `cmd`.
    unsafe { callback(cmd, (*data).cast_mut().cast()) }
}

/// The disk image `image` (`.fds`, or `.qd` when `qd`) packaged with the BIOS, as the core runs
/// it: the BIOS of the system folder, as RetroArch keeps BIOS, else of
/// `<system>/Zaxnes/systems/fds/bios`, the desktop program's layout (lot SYSTEMS, whose folder is
/// created here, empty, when missing); a message for the player when it is in neither.
fn package_disk(image: &[u8], qd: bool, packed: &[(String, Vec<u8>)]) -> Result<Vec<u8>, String> {
    if let Some(bios) = packed_bios(packed, FDS_BIOS) {
        return zax_nes::rom::package_fds(image, &bios, qd);
    }
    let system = system_directory();
    let machine_folder = system.as_ref().map(|folder| {
        folder
            .join("Zaxnes")
            .join("systems")
            .join("fds")
            .join("bios")
    });
    if let Some(folder) = &machine_folder {
        let _ = std::fs::create_dir_all(folder);
    }
    let bios = system
        .iter()
        .chain(machine_folder.iter())
        .find_map(|folder| std::fs::read(folder.join(FDS_BIOS)).ok())
        .ok_or_else(|| {
            format!(
                "{FDS_BIOS} (8 KiB, the Disk System's BIOS) is needed in the system folder or in \
                 Zaxnes/systems/fds/bios there"
            )
        })?;
    zax_nes::rom::package_fds(image, &bios, qd)
}

/// A Famicom Network System cartridge `image` with the adapter's kanji ROM, `LH5323M1.bin`
/// from the system folder or from `<system>/Zaxnes/systems/fns/bios`; `None` without it.
fn package_kanji(image: &[u8], packed: &[(String, Vec<u8>)]) -> Option<Vec<u8>> {
    if let Some(kanji) = packed_bios(packed, KANJI_ROM) {
        return zax_nes::rom::package_fns(image, &kanji);
    }
    let system = system_directory()?;
    let machine_folder = system.join("Zaxnes").join("systems").join("fns").join("bios");
    let _ = std::fs::create_dir_all(&machine_folder);
    [system, machine_folder]
        .iter()
        .find_map(|folder| std::fs::read(folder.join(KANJI_ROM)).ok())
        .and_then(|kanji| zax_nes::rom::package_fns(image, &kanji))
}

/// The Famicom Network System adapter's kanji ROM.
const KANJI_ROM: &str = "LH5323M1.bin";

/// Lot ZIP-BIOS: the BIOS `file` among the BIOS files `packed` with the content in its archive,
/// which wins over the system folder's.
fn packed_bios(packed: &[(String, Vec<u8>)], file: &str) -> Option<Vec<u8>> {
    packed
        .iter()
        .find(|(name, _)| crate::archive::base_name(name).eq_ignore_ascii_case(file))
        .map(|(_, bytes)| bytes.clone())
}

/// Whether the archive entry `name` is a BIOS a game of another kind reads, by its file name.
fn is_named_bios(name: &str) -> bool {
    let name = crate::archive::base_name(name);
    [FDS_BIOS, "StudyBox.bin", KANJI_ROM]
        .iter()
        .any(|bios| name.eq_ignore_ascii_case(bios))
}

/// Whether `bytes`, named `name`, is a computer's BIOS the machine table knows (by its data, or
/// by its name and size).
fn is_machine_bios(name: &str, bytes: &[u8]) -> bool {
    let data_crc = zax_nes::builtin_patches::data_crc(bytes);
    let size = bytes.len() as u64;
    zax_gamedb::systems::machine_of_bios(data_crc).is_some()
        || zax_gamedb::systems::MACHINES.iter().any(|machine| {
            machine.bios.iter().any(|bios| {
                bios.data_crc.is_none()
                    && bios.size == size
                    && bios.file.eq_ignore_ascii_case(crate::archive::base_name(name))
            })
        })
}

/// The device types a port offers (`ports::PORT_DEVICES`). The frontend keeps a pointer to
/// them: static.
struct PortTypes([ControllerDescription; crate::ports::PORT_DEVICES.len()]);
// SAFETY: read-only data, pointers to static C strings.
unsafe impl Sync for PortTypes {}
static PORT_TYPES: PortTypes = PortTypes({
    let mut types = [ControllerDescription {
        desc: std::ptr::null(),
        id: 0,
    }; crate::ports::PORT_DEVICES.len()];
    let mut at = 0;
    while at < types.len() {
        let (name, id) = crate::ports::PORT_DEVICES[at];
        types[at] = ControllerDescription {
            desc: name.as_ptr(),
            id,
        };
        at += 1;
    }
    types
});

/// The device types of ports 3 and 4 (`ports::EXTRA_PORT_DEVICES`), static as `PORT_TYPES`.
struct ExtraPortTypes([ControllerDescription; crate::ports::EXTRA_PORT_DEVICES.len()]);
// SAFETY: read-only data, pointers to static C strings.
unsafe impl Sync for ExtraPortTypes {}
static EXTRA_PORT_TYPES: ExtraPortTypes = ExtraPortTypes({
    let (name, id) = crate::ports::EXTRA_PORT_DEVICES[0];
    [ControllerDescription {
        desc: name.as_ptr(),
        id,
    }]
});

/// Declares the ports' devices: on ports 1 and 2 Auto (the game decides), a pad, the Zapper,
/// the accessories, nothing; on ports 3 and 4 the pads of players three and four.
fn declare_controllers() {
    #[allow(clippy::cast_possible_truncation)] // Seven devices.
    let port = || ControllerInfo {
        types: PORT_TYPES.0.as_ptr(),
        num_types: PORT_TYPES.0.len() as c_uint,
    };
    #[allow(clippy::cast_possible_truncation)] // One device.
    let extra = || ControllerInfo {
        types: EXTRA_PORT_TYPES.0.as_ptr(),
        num_types: EXTRA_PORT_TYPES.0.len() as c_uint,
    };
    let mut ports = [
        port(),
        port(),
        extra(),
        extra(),
        ControllerInfo {
            types: std::ptr::null(),
            num_types: 0,
        },
    ];
    // The data is the array itself, ended by an empty entry; the frontend copies it (but not
    // the types it points to).
    if let Some(first) = ports.first_mut() {
        environment(ENVIRONMENT_SET_CONTROLLER_INFO, first);
    }
}

/// Plugs into `core` the devices the frontend chose; its "Auto" leaves a port to the game.
fn plug_devices(core: &mut Core) {
    let devices = *PORT_DEVICES.lock().unwrap_or_else(PoisonError::into_inner);
    for (port, device) in devices.iter().enumerate() {
        core.set_port_device(port, crate::ports::choice_of(*device));
    }
}

/// Says in the frontend's log what each port holds and where that comes from.
fn log_ports(core: &Core) {
    use zax_ports::{PortDevice, PortSource};
    let plan = core.port_plan();
    let line = plan
        .ports
        .iter()
        .enumerate()
        .map(|(port, sourced)| {
            let device = match sourced.value {
                PortDevice::Controller => "NES pad",
                PortDevice::Zapper => "Zapper",
                PortDevice::Nothing => "nothing",
                PortDevice::Paddle => "Arkanoid paddle",
                PortDevice::Mouse => "SNES mouse",
                PortDevice::Mat => "mat",
            };
            let source = match sourced.source {
                PortSource::Player => "the frontend's device",
                PortSource::VsCabinet => "the VS. System cabinet",
                PortSource::Database => "the game database",
                PortSource::Profile => "the 3dSen profile",
                PortSource::ConsoleDefault => "the default",
            };
            format!("port {}: {device} ({source})", port + 1)
        })
        .collect::<Vec<_>>()
        .join(", ");
    log(LOG_INFO, &line);
}

/// Reads the light guns of the Zapper ports and aims them; their trigger goes in the input
/// word, as the console reads it. Each Zapper reads the gun of its own port: its place on the
/// game's viewport, which is the picture the core shows (the sides the overscan options cut
/// already left out, the 3D picture in 3D).
fn aim_zappers(frontend: &Frontend, core: &mut Core, word: &mut u16) {
    let zappers = core.zappers();
    for (port, plugged) in zappers.into_iter().enumerate() {
        if !plugged {
            continue;
        }
        let index = c_uint::try_from(port).unwrap_or(0);
        // A lone Zapper (on port 2 for most games) is player one's: it reads the frontend's
        // first light gun, which RetroArch takes from the first mouse; port 2's would read a
        // second mouse (its Mouse Index 1), which a player with one mouse does not have.
        let gun_index = if zappers == [true; 2] { index } else { 0 };
        let pulled = match core.options().zapper_aim[port] {
            crate::ports::ZapperAim::LightGun => {
                let read = |id| pressed(frontend, gun_index, DEVICE_LIGHTGUN, 0, id);
                let gun = crate::ports::Gun {
                    x: read(LIGHTGUN_SCREEN_X),
                    y: read(LIGHTGUN_SCREEN_Y),
                    offscreen: read(LIGHTGUN_IS_OFFSCREEN) != 0,
                    trigger: read(LIGHTGUN_TRIGGER) != 0,
                    reload: read(LIGHTGUN_RELOAD) != 0,
                };
                core.aim_zapper(port, gun.point());
                // A probe of the aim, for the owner's checks: with a file `debug-aim` in
                // `<system>/Zaxnes`, each frame of a shot appends to `aim.log` where the pointer
                // is, the console pixel it aims at and the sprites shown.
                if gun.trigger {
                    debug_aim(core, port, gun.point());
                }
                gun.pulls()
            }
            // LIBRETRO-PORTABLE L1: the left stick of the chosen pad, R2 the trigger, L2 the
            // shot off the screen (the application's defaults of a stick).
            crate::ports::ZapperAim::Stick { pad, aim } => {
                let pad = c_uint::from(pad);
                let axis = |id| {
                    f32::from(pressed(frontend, pad, DEVICE_ANALOG, ANALOG_LEFT, id)) / 32767.0
                };
                let stick = [axis(ANALOG_X), axis(ANALOG_Y)];
                let button = |id| pressed(frontend, pad, DEVICE_JOYPAD, 0, id) != 0;
                let away = button(JOYPAD_L2);
                let point = core.stick_aim(port, aim, stick);
                core.aim_zapper(port, (!away).then_some(point));
                button(JOYPAD_R2) || away
            }
        };
        let byte = if pulled {
            ZAPPER_PRESSED
        } else {
            ZAPPER_RELEASED
        };
        let shift = port * 8;
        *word = (*word & !(0xFF << shift)) | (u16::from(byte) << shift);
    }
}

fn frontend() -> Frontend {
    *FRONTEND.lock().unwrap_or_else(PoisonError::into_inner)
}

fn set_frontend(change: impl FnOnce(&mut Frontend)) {
    change(&mut FRONTEND.lock().unwrap_or_else(PoisonError::into_inner));
}

/// Runs `operation` on the game loaded, when there is one.
fn with_game<R>(operation: impl FnOnce(&mut Core) -> R) -> Option<R> {
    GAME.with(|game| game.borrow_mut().as_deref_mut().map(operation))
}

/// Asks the frontend `cmd`, with `data` as `libretro.h` says for it.
fn environment<T>(cmd: c_uint, data: &mut T) -> bool {
    let Some(callback) = frontend().environment else {
        return false;
    };
    // SAFETY: `data` is the structure `libretro.h` gives for `cmd`, alive for the call.
    unsafe { callback(cmd, std::ptr::from_mut(data).cast()) }
}

/// `struct retro_message`.
#[repr(C)]
struct Message {
    msg: *const c_char,
    frames: c_uint,
}

/// Shows `text` on the frontend's screen for two seconds.
fn show(text: &'static CStr) {
    let mut message = Message {
        msg: text.as_ptr(),
        frames: 120,
    };
    environment(ENVIRONMENT_SET_MESSAGE, &mut message);
}

/// Shows a script's notification `text` for `seconds` on the frontend's screen.
fn show_text(text: &str, seconds: f32) {
    let Ok(text) = CString::new(text.replace('\0', "")) else {
        return;
    };
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // A few seconds.
    let frames = (seconds.clamp(0.5, 30.0) * 60.0) as c_uint;
    let mut message = Message {
        msg: text.as_ptr(),
        frames,
    };
    // The frontend copies the text.
    environment(ENVIRONMENT_SET_MESSAGE, &mut message);
}

fn log(level: c_uint, message: &str) {
    let Some(callback) = frontend().log else {
        return;
    };
    let Ok(text) = CString::new(format!("[Zaxnes] {message}\n")) else {
        return;
    };
    // SAFETY: a printf-style call with "%s" and one NUL-terminated string.
    unsafe { callback(level, c"%s".as_ptr(), text.as_ptr()) };
}

/// The scripts' log.
fn log_line(line: &str) {
    log(LOG_INFO, line);
}

/// The value of core option `key`, as the frontend has it.
fn variable(key: &str) -> Option<String> {
    let key = CString::new(key).ok()?;
    let mut variable = Variable {
        key: key.as_ptr(),
        value: std::ptr::null(),
    };
    if !environment(ENVIRONMENT_GET_VARIABLE, &mut variable) || variable.value.is_null() {
        return None;
    }
    // SAFETY: the frontend answered with a NUL-terminated string, valid until the next call.
    let value = unsafe { CStr::from_ptr(variable.value) };
    Some(value.to_string_lossy().into_owned())
}

/// The frontend's system folder.
fn system_directory() -> Option<PathBuf> {
    let mut folder: *const c_char = std::ptr::null();
    if !environment(ENVIRONMENT_GET_SYSTEM_DIRECTORY, &mut folder) || folder.is_null() {
        return None;
    }
    // SAFETY: a NUL-terminated path the frontend keeps.
    let folder = unsafe { CStr::from_ptr(folder) };
    Some(PathBuf::from(folder.to_string_lossy().into_owned()))
}

/// Declares the core options, the game's hack options with them: in their submenus when the
/// frontend knows the options of version 2, else as the flat list of the first API.
fn declare_options(
    hacks: &[zax_nes::builtin_patches::HackOption],
    switches: Option<&zax_nes::cartridge_switches::SwitchGame>,
    barcodes: Option<&[zax_gamedb::barcodes::KnownCode]>,
) {
    // LIBRETRO-PORTABLE L2: the players' sights, read once, are values of an option.
    crate::sights::ensure(system_directory().as_deref());
    let mut list = options::declarations(hacks);
    // Lot NES20DB 10i: the cartridge's switches, as the switch table names them.
    list.extend(options::switch_declarations(switches));
    // LIBRETRO-PORTABLE L8: the cards of a game that reads barcodes.
    list.extend(options::barcode_declarations(barcodes));
    let mut version: c_uint = 0;
    if environment(ENVIRONMENT_GET_CORE_OPTIONS_VERSION, &mut version)
        && version >= 2
        && declare_options_v2(&list)
    {
        return;
    }
    declare_variables(&list);
}

/// A C string of `text`, empty when it holds a NUL.
fn c_text(text: &str) -> CString {
    CString::new(text).unwrap_or_default()
}

/// The strings of one option: key, name, name in its submenu, explanation, submenu, default;
/// then each value with its label.
type OptionTexts = ([CString; 6], Vec<(CString, Option<CString>)>);

/// `SET_CORE_OPTIONS_V2`: the submenus and the options with their explanations. The frontend
/// copies everything during the call, so the strings only live as long as it.
fn declare_options_v2(list: &[options::Declaration]) -> bool {
    let null = std::ptr::null::<c_char>();
    let category_texts: Vec<[CString; 3]> = options::CATEGORIES
        .iter()
        .map(|category| {
            [
                c_text(category.key),
                c_text(category.label),
                c_text(category.info),
            ]
        })
        .collect();
    let mut categories: Vec<OptionCategory> = category_texts
        .iter()
        .map(|[key, desc, info]| OptionCategory {
            key: key.as_ptr(),
            desc: desc.as_ptr(),
            info: info.as_ptr(),
        })
        .collect();
    categories.push(OptionCategory {
        key: null,
        desc: null,
        info: null,
    });
    // Every string of the options, kept until the call is over.
    let texts: Vec<OptionTexts> = list
        .iter()
        .map(|option| {
            (
                [
                    c_text(&option.key),
                    c_text(&option.label),
                    c_text(&option.label_in_category),
                    c_text(&option.info),
                    c_text(option.category),
                    c_text(option.default_value()),
                ],
                option
                    .values
                    .iter()
                    .take(OPTION_VALUES_MAX - 1)
                    .map(|(value, label)| (c_text(value), label.as_deref().map(c_text)))
                    .collect(),
            )
        })
        .collect();
    let empty = OptionValue {
        value: null,
        label: null,
    };
    let mut definitions: Vec<OptionDefinition> = texts
        .iter()
        .map(
            |([key, desc, in_category, info, category, default], values)| {
                let mut slots = [empty; OPTION_VALUES_MAX];
                for (slot, (value, label)) in slots.iter_mut().zip(values) {
                    *slot = OptionValue {
                        value: value.as_ptr(),
                        label: label.as_ref().map_or(null, |label| label.as_ptr()),
                    };
                }
                OptionDefinition {
                    key: key.as_ptr(),
                    desc: desc.as_ptr(),
                    desc_categorized: in_category.as_ptr(),
                    info: info.as_ptr(),
                    info_categorized: null,
                    category_key: if category.is_empty() {
                        null
                    } else {
                        category.as_ptr()
                    },
                    values: slots,
                    default_value: default.as_ptr(),
                }
            },
        )
        .collect();
    definitions.push(OptionDefinition {
        key: null,
        desc: null,
        desc_categorized: null,
        info: null,
        info_categorized: null,
        category_key: null,
        values: [empty; OPTION_VALUES_MAX],
        default_value: null,
    });
    let mut options = OptionsV2 {
        categories: categories.as_mut_ptr(),
        definitions: definitions.as_mut_ptr(),
    };
    environment(ENVIRONMENT_SET_CORE_OPTIONS_V2, &mut options)
}

/// `SET_VARIABLES`: the flat list of the first API, `"Name; default|other|..."`.
fn declare_variables(list: &[options::Declaration]) {
    let declared: Vec<(CString, CString)> = list
        .iter()
        .map(|option| (c_text(&option.key), c_text(&option.legacy())))
        .collect();
    let mut variables: Vec<Variable> = declared
        .iter()
        .map(|(key, text)| Variable {
            key: key.as_ptr(),
            value: text.as_ptr(),
        })
        .collect();
    variables.push(Variable {
        key: std::ptr::null(),
        value: std::ptr::null(),
    });
    // The data is the array itself, ended by a null entry (`const struct retro_variable *`).
    if let Some(first) = variables.first_mut() {
        environment(ENVIRONMENT_SET_VARIABLES, first);
    }
}

fn read_options(hacks: &[zax_nes::builtin_patches::HackOption]) -> Options {
    options::read(&variable, hacks)
}

fn hack_list(core: &Core) -> Vec<zax_nes::builtin_patches::HackOption> {
    core.hack_options()
        .into_iter()
        .map(|(option, _)| option)
        .collect()
}

fn av_info(core: Option<&Core>) -> SystemAvInfo {
    let (width, height, max, aspect, fps) = core.map_or(
        (
            256,
            240,
            (MAX_WIDTH, MAX_HEIGHT * crate::hd_pack::MAX_SCALE),
            4.0 / 3.0,
            60.098_8,
        ),
        |core| {
            if core.is_three_d() {
                let (width, height) = core.three_d_size();
                let aspect = core.three_d_aspect();
                (width, height, MAX_3D, aspect, core.frames_per_second())
            } else {
                let (width, height) = core.picture_size();
                (
                    width,
                    height,
                    // An HD pack's picture grows by its scale (lot LIBRETRO-MORE).
                    (MAX_WIDTH, MAX_HEIGHT * crate::hd_pack::MAX_SCALE),
                    core.aspect_ratio(),
                    core.frames_per_second(),
                )
            }
        },
    );
    SystemAvInfo {
        geometry: GameGeometry {
            base_width: width,
            base_height: height,
            max_width: max.0,
            max_height: max.1,
            aspect_ratio: aspect,
        },
        timing: SystemTiming {
            fps,
            sample_rate: f64::from(SAMPLE_RATE),
        },
    }
}

#[no_mangle]
pub extern "C" fn retro_api_version() -> c_uint {
    API_VERSION
}

#[no_mangle]
pub extern "C" fn retro_set_environment(callback: Option<EnvironmentFn>) {
    set_frontend(|frontend| frontend.environment = callback);
    let mut logging = LogCallback { log: None };
    let log = environment(ENVIRONMENT_GET_LOG_INTERFACE, &mut logging)
        .then_some(logging.log)
        .flatten();
    set_frontend(|frontend| frontend.log = log);
    declare_options(&[], None, None);
    declare_controllers();
    ask_archive_paths();
}

/// `struct retro_system_content_info_override`.
#[repr(C)]
struct ContentInfoOverride {
    extensions: *const c_char,
    need_fullpath: bool,
    persistent_data: bool,
}

/// LIBRETRO-PORTABLE L9: the archives come as their path, the core reading them itself
/// (`block_extract`): RetroArch 1.22 hands no archive over in memory to a core that blocks its
/// extraction. The other contents still come in memory.
fn ask_archive_paths() {
    let mut overrides = ARCHIVE_PATHS.0.as_ptr();
    let _ = environment_pointer(ENVIRONMENT_SET_CONTENT_INFO_OVERRIDE, &mut overrides);
}

/// The overrides `ask_archive_paths` gives, kept for as long as the frontend may read them.
struct ArchivePaths([ContentInfoOverride; 2]);

// SAFETY: two static C strings (or none) and booleans, never written.
unsafe impl Sync for ArchivePaths {}

static ARCHIVE_PATHS: ArchivePaths = ArchivePaths([
    ContentInfoOverride {
        extensions: c"zip|7z".as_ptr(),
        need_fullpath: true,
        persistent_data: false,
    },
    ContentInfoOverride {
        extensions: std::ptr::null(),
        need_fullpath: false,
        persistent_data: false,
    },
]);

#[no_mangle]
pub extern "C" fn retro_set_video_refresh(callback: Option<VideoRefreshFn>) {
    set_frontend(|frontend| frontend.video_refresh = callback);
}

#[no_mangle]
pub extern "C" fn retro_set_audio_sample(_callback: Option<AudioSampleFn>) {}

#[no_mangle]
pub extern "C" fn retro_set_audio_sample_batch(callback: Option<AudioSampleBatchFn>) {
    set_frontend(|frontend| frontend.audio_sample_batch = callback);
}

#[no_mangle]
pub extern "C" fn retro_set_input_poll(callback: Option<InputPollFn>) {
    set_frontend(|frontend| frontend.input_poll = callback);
}

#[no_mangle]
pub extern "C" fn retro_set_input_state(callback: Option<InputStateFn>) {
    set_frontend(|frontend| frontend.input_state = callback);
}

#[no_mangle]
pub extern "C" fn retro_init() {}

#[no_mangle]
pub extern "C" fn retro_deinit() {
    GAME.with(|game| *game.borrow_mut() = None);
}

/// # Safety
///
/// `info` points to a `retro_system_info` the frontend owns.
#[no_mangle]
pub unsafe extern "C" fn retro_get_system_info(info: *mut SystemInfo) {
    // SAFETY: the frontend passes a writable structure; the strings are static.
    if let Some(info) = unsafe { info.as_mut() } {
        *info = SystemInfo {
            library_name: c"Zaxnes".as_ptr(),
            library_version: concat!(env!("CARGO_PKG_VERSION"), "\0").as_ptr().cast(),
            valid_extensions: c"nes|unf|unif|fds|qd|studybox|ima|img|ddi|tape|zip|7z".as_ptr(),
            need_fullpath: false,
            // LIBRETRO-PORTABLE L9: the core reads its archives, their media with the game.
            block_extract: true,
        };
    }
}

/// # Safety
///
/// `info` points to a `retro_system_av_info` the frontend owns.
#[no_mangle]
pub unsafe extern "C" fn retro_get_system_av_info(info: *mut SystemAvInfo) {
    let av = GAME.with(|game| av_info(game.borrow().as_deref()));
    // SAFETY: the frontend passes a writable structure.
    if let Some(info) = unsafe { info.as_mut() } {
        *info = av;
    }
}

#[no_mangle]
pub extern "C" fn retro_set_controller_port_device(port: c_uint, device: c_uint) {
    let Ok(port) = usize::try_from(port) else {
        return;
    };
    if let Some(slot) = PORT_DEVICES
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .get_mut(port)
    {
        *slot = device;
    }
    with_game(plug_devices);
}

#[no_mangle]
pub extern "C" fn retro_reset() {
    with_game(Core::reset);
}

/// Applies the options the frontend changed, and tells it what that changed.
fn follow_options(core: &mut Core) {
    let mut updated = false;
    if !environment(ENVIRONMENT_GET_VARIABLE_UPDATE, &mut updated) || !updated {
        return;
    }
    let changed = core.set_options(read_options(&hack_list(core)));
    if changed.hack_options {
        declare_options(&hack_list(core), core.switch_game(), core.barcode_cards());
        let again = read_options(&hack_list(core));
        core.set_options(again);
    }
    // Lot NES20DB 10i: the board reads most switches at reset, which the player makes.
    if let Some(game) = core.switch_game() {
        core.set_switches(options::read_switches(&variable, game), false);
    }
    // LIBRETRO-PORTABLE L8: a card chosen is swiped at once.
    if core.reads_barcodes() {
        if let Some(card) = variable(options::BARCODE) {
            swipe_card(core, &card, false);
        }
    }
    if changed.timing {
        let mut av = av_info(Some(core));
        environment(ENVIRONMENT_SET_SYSTEM_AV_INFO, &mut av);
        core.take_new_size();
    }
}

/// Whether button `id` of pad `port` is down.
fn pressed(frontend: &Frontend, port: c_uint, device: c_uint, index: c_uint, id: c_uint) -> i16 {
    let Some(state) = frontend.input_state else {
        return 0;
    };
    // SAFETY: the frontend's input callback, called as `libretro.h` says.
    unsafe { state(port, device, index, id) }
}

fn input_word(frontend: &Frontend) -> u16 {
    let mut word = 0_u16;
    for port in 0..2_u16 {
        for (bit, (id, _)) in PAD.iter().enumerate() {
            if pressed(frontend, c_uint::from(port), DEVICE_JOYPAD, 0, *id) != 0 {
                word |= 1 << (usize::from(port) * 8 + bit);
            }
        }
    }
    word
}

/// Lot LIBRETRO-MORE: looks for the game's HD pack once it is asked for, and logs its reading.
fn follow_hd_pack(core: &mut Core) {
    if core.hd_pack_wanted() {
        let found = system_directory().and_then(|system| core.start_hd_pack(&system));
        if let Some(text) = found {
            log(LOG_ERROR, &text);
        }
    }
    match core.poll_hd_pack() {
        Some(Ok(text)) => log(LOG_INFO, &text),
        Some(Err(text)) => log(LOG_ERROR, &text),
        None => {}
    }
}

/// The VS. System cabinet's coins and service button, as levels: the keyboard's 5, 6 and 9 or
/// pad 1's L3 and R3 (lot LIBRETRO-MORE, owner request 2026-11-29). Nothing for a NES game.
fn feed_cabinet(frontend: &Frontend, core: &mut Core) {
    if !core.has_coin_slot() {
        return;
    }
    let key = |id| pressed(frontend, 0, DEVICE_KEYBOARD, 0, id) != 0;
    let pad = |id| pressed(frontend, 0, DEVICE_JOYPAD, 0, id) != 0;
    core.set_cabinet(
        [
            key(KEY_COIN_1) || pad(JOYPAD_L3),
            key(KEY_COIN_2) || pad(JOYPAD_R3),
        ],
        key(KEY_SERVICE),
    );
}

/// Lot FNS-MODEM: the Famicom Network Controller's keypad, from the keyboard as in the
/// application: the digits of the row or of the keypad, keypad `*` and `/` for `*` and `#`, the
/// full stop or the keypad's, Backspace for `C`, End for end of communication (`RETROK_*`).
fn feed_fns_keypad(frontend: &Frontend, core: &mut Core) {
    if !core.is_fns() {
        return;
    }
    let key = |id: c_uint| pressed(frontend, 0, DEVICE_KEYBOARD, 0, id) != 0;
    let mut word = 0u16;
    for digit in 0..10u16 {
        let id = c_uint::from(digit);
        if key(48 + id) || key(256 + id) {
            word |= 1 << digit;
        }
    }
    for (ids, bit) in [
        (&[268][..], 10),
        (&[267][..], 11),
        (&[46, 266][..], 12),
        (&[8][..], 13),
        (&[279][..], 15),
    ] {
        if ids.iter().any(|&id| key(id)) {
            word |= 1 << bit;
        }
    }
    core.set_fns_keypad(word);
}

/// NES20DB step 7e: ABL Pinball's plunger, drawn by pad 1's R2 (as deep as it is pressed where
/// the frontend gives its depth). Nothing for another game.
fn feed_abl_pinball(frontend: &Frontend, core: &mut Core) {
    if !core.has_abl_pinball() {
        return;
    }
    let depth = f32::from(pressed(
        frontend,
        0,
        DEVICE_ANALOG,
        ANALOG_BUTTON,
        JOYPAD_R2,
    )) / 32767.0;
    let full = pressed(frontend, 0, DEVICE_JOYPAD, 0, JOYPAD_R2) != 0;
    core.set_abl_plunger(if depth > 0.0 {
        depth
    } else {
        f32::from(u8::from(full))
    });
}

/// `RETRO_DEVICE_ID_MOUSE_*`.
const MOUSE_X: c_uint = 0;
const MOUSE_Y: c_uint = 1;
const MOUSE_LEFT: c_uint = 2;
const MOUSE_RIGHT: c_uint = 3;
/// `RETRO_DEVICE_INDEX_ANALOG_LEFT` and its X axis.
const ANALOG_LEFT: c_uint = 0;
const ANALOG_X: c_uint = 0;
const ANALOG_Y: c_uint = 1;
/// `RETRO_DEVICE_ID_JOYPAD_A` and `_B`.
const JOYPAD_A: c_uint = 8;
const JOYPAD_B: c_uint = 0;

/// Release audit (2026-12-19): the accessory of port 2, read from the frontend's devices of
/// port 2 (its mouse, its pad), and the pads of players three and four from ports 3 and 4
/// while the game has their adapter. The paddle also turns with pad 1's left stick and its L2
/// and R2, as the application's (one player plays Arkanoid with pad 1 alone).
/// LIBRETRO-PORTABLE L8: pad 1's R3 swipes the chosen card again.
fn swipe_card_again(frontend: &Frontend, core: &mut Core) {
    if core.reads_barcodes() {
        let held = pressed(frontend, 0, DEVICE_JOYPAD, 0, JOYPAD_R3) != 0;
        let pressed_now = BARCODE.with(|barcode| {
            let mut barcode = barcode.borrow_mut();
            let edge = held && !barcode.1;
            barcode.1 = held;
            edge.then(|| barcode.0.clone())
        });
        if let Some(card) = pressed_now {
            swipe_card(core, &card, true);
        }
    }
}

fn feed_accessories(frontend: &Frontend, core: &mut Core) {
    use zax_ports::{Accessory, Multitap};
    const PORT_TWO: c_uint = 1;
    swipe_card_again(frontend, core);
    let mouse = |id| pressed(frontend, PORT_TWO, DEVICE_MOUSE, 0, id);
    match core.accessory() {
        Accessory::None => {}
        Accessory::VausNes | Accessory::VausFamicom => {
            let pad = |port, id| pressed(frontend, port, DEVICE_JOYPAD, 0, id) != 0;
            let stick = |port| pressed(frontend, port, DEVICE_ANALOG, ANALOG_LEFT, ANALOG_X);
            let either = |id| pad(0, id) || pad(PORT_TWO, id);
            let stick_x = if stick(PORT_TWO) == 0 { stick(0) } else { stick(PORT_TWO) };
            core.feed_paddle(crate::ports::PaddleInput {
                mouse_dx: mouse(MOUSE_X),
                stick_x,
                left: either(JOYPAD_L2),
                right: either(JOYPAD_R2),
                button: mouse(MOUSE_LEFT) != 0 || pad(PORT_TWO, JOYPAD_A) || pad(PORT_TWO, JOYPAD_B),
            });
        }
        Accessory::SnesMouse => {
            let buttons = u8::from(mouse(MOUSE_LEFT) != 0) | (u8::from(mouse(MOUSE_RIGHT) != 0) << 1);
            core.feed_mouse(i32::from(mouse(MOUSE_X)), i32::from(mouse(MOUSE_Y)), buttons);
        }
        Accessory::PowerPad { .. } | Accessory::FamilyTrainer { .. } => {
            core.feed_mat(crate::ports::mat_word(|id| {
                pressed(frontend, PORT_TWO, DEVICE_JOYPAD, 0, id) != 0
            }));
        }
    }
    if core.multitap() != Multitap::None {
        let mut word = 0_u16;
        for (player, port) in [2, 3].into_iter().enumerate() {
            for (bit, (id, _)) in PAD.iter().enumerate() {
                if pressed(frontend, port, DEVICE_JOYPAD, 0, *id) != 0 {
                    word |= 1 << (player * 8 + bit);
                }
            }
        }
        core.feed_extra_pads(word);
    }
}

/// The camera controls of pad 1, applied to the 3D for one frame of `seconds`.
fn steer(frontend: &Frontend, core: &mut Core, seconds: f32) {
    let axis = |id| f32::from(pressed(frontend, 0, DEVICE_ANALOG, ANALOG_RIGHT, id)) / 32768.0;
    let dead = |value: f32| if value.abs() < 0.2 { 0.0 } else { value };
    let turn = (dead(axis(0)), dead(axis(1)));
    // The keyboard too (owner request, 2026-12-19): the keypad turns and tilts the camera, its
    // + and - (and the main keyboard's, which RetroArch leaves free: its keypad +/- are the
    // volume) bring it nearer and farther, 5 the default view; not in a game typed on.
    let typing = core.keyboard_devices().kind.is_some();
    let key = |id: c_uint| !typing && pressed(frontend, 0, DEVICE_KEYBOARD, 0, id) != 0;
    let keys = |minus: c_uint, plus: c_uint| f32::from(i8::from(key(plus)) - i8::from(key(minus)));
    let turn = (
        (turn.0 + keys(RETROK_KP4, RETROK_KP6)).clamp(-1.0, 1.0),
        (turn.1 + keys(RETROK_KP8, RETROK_KP2)).clamp(-1.0, 1.0),
    );
    let nearer = key(RETROK_KP_PLUS) || key(RETROK_EQUALS) || key(RETROK_PLUS);
    let farther = key(RETROK_KP_MINUS) || key(RETROK_MINUS);
    let default_view_key = key(RETROK_KP5);
    // One function a button (owner decision, 2026-12-19): the accessory of the game keeps the
    // buttons of pad 1 it reads, the camera leaves them; the right stick always turns it.
    let taken = camera_buttons_taken(core);
    let button = |id| !taken.contains(&id) && pressed(frontend, 0, DEVICE_JOYPAD, 0, id) != 0;
    let zoom = f32::from(i8::from(button(JOYPAD_L) || farther) - i8::from(button(JOYPAD_R) || nearer));
    let recall = button(JOYPAD_L2);
    if let Some(three_d) = core.three_d_mut() {
        match three_d.buttons(seconds, button(JOYPAD_Y), recall) {
            Some(CameraNews::Kept) => show(c"Camera kept"),
            Some(CameraNews::Restored) => show(c"Camera put back"),
            None => {}
        }
        if button(JOYPAD_X) || default_view_key {
            three_d.reset_view();
        }
        three_d.advance(seconds, turn, zoom);
        for (text, shown) in three_d.take_notices() {
            show_text(&text, shown);
        }
    }
}

/// The buttons of pad 1 the camera of the 3D leaves to the game's accessory: L2 to a Zapper
/// aimed with pad 1's stick (its shot off the screen) and to the Arkanoid paddle (it turns the
/// knob), L, R, X and Y to the Exciting Boxing controller.
fn camera_buttons_taken(core: &Core) -> Vec<c_uint> {
    let mut taken = Vec::new();
    let zapper_on_pad_one = core
        .zappers()
        .into_iter()
        .zip(core.options().zapper_aim)
        .any(|(plugged, aim)| {
            plugged && matches!(aim, crate::ports::ZapperAim::Stick { pad: 0, .. })
        });
    let paddle = matches!(
        core.accessory(),
        zax_ports::Accessory::VausNes | zax_ports::Accessory::VausFamicom
    );
    if zapper_on_pad_one || paddle {
        taken.push(JOYPAD_L2);
    }
    if core.expansion_accessory() == Some(zax_gamedb::Expansion::ExcitingBoxing) {
        taken.extend([JOYPAD_L, JOYPAD_R, JOYPAD_X, JOYPAD_Y]);
    }
    taken
}

/// LIBRETRO-PORTABLE L7: R.O.B.'s panel (0RGB pixels, rows from the top) copied into the
/// frontend's framebuffer on the right of the 3D, which is `left` pixels wide: through a texture
/// read by a framebuffer of its own, as OpenGL's core profile draws no pixels directly. The
/// frontend's framebuffer is declared top-left, as the panel's rows are: no flip.
fn draw_rob_panel(
    gl: &mut Gl,
    frontend_framebuffer: Option<glow::NativeFramebuffer>,
    (pixels, width, height): &(Vec<u32>, u32, u32),
    left: i32,
) {
    use glow::HasContext as _;
    let (w, h) = (
        i32::try_from(*width).unwrap_or(0),
        i32::try_from(*height).unwrap_or(0),
    );
    if w == 0 || h == 0 || pixels.len() < (*width as usize) * (*height as usize) {
        return;
    }
    let context = &gl.context;
    // SAFETY: OpenGL calls on the frontend's current context; the texture and framebuffer are
    // this core's and are deleted with the context (`context_destroy`). The pixels are read
    // while `pixels` lives, `width` x `height` of them as checked above.
    unsafe {
        if gl.rob_panel.is_none() {
            let (Ok(texture), Ok(framebuffer)) =
                (context.create_texture(), context.create_framebuffer())
            else {
                return;
            };
            gl.rob_panel = Some((texture, framebuffer));
        }
        let Some((texture, framebuffer)) = gl.rob_panel else {
            return;
        };
        let bytes: Vec<u8> = pixels.iter().flat_map(|pixel| pixel.to_le_bytes()).collect();
        let nearest = i32::try_from(glow::NEAREST).unwrap_or(0);
        context.bind_texture(glow::TEXTURE_2D, Some(texture));
        context.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, nearest);
        context.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAG_FILTER, nearest);
        context.pixel_store_i32(glow::UNPACK_ALIGNMENT, 4);
        // 0RGB little-endian: the bytes B, G, R, 0.
        context.tex_image_2d(
            glow::TEXTURE_2D,
            0,
            i32::try_from(glow::RGBA8).unwrap_or(0),
            w,
            h,
            0,
            glow::BGRA,
            glow::UNSIGNED_BYTE,
            glow::PixelUnpackData::Slice(Some(&bytes)),
        );
        context.bind_texture(glow::TEXTURE_2D, None);
        context.bind_framebuffer(glow::READ_FRAMEBUFFER, Some(framebuffer));
        context.framebuffer_texture_2d(
            glow::READ_FRAMEBUFFER,
            glow::COLOR_ATTACHMENT0,
            glow::TEXTURE_2D,
            Some(texture),
            0,
        );
        context.bind_framebuffer(glow::DRAW_FRAMEBUFFER, frontend_framebuffer);
        context.blit_framebuffer(
            0,
            0,
            w,
            h,
            left,
            0,
            left + w,
            h,
            glow::COLOR_BUFFER_BIT,
            glow::NEAREST,
        );
        context.bind_framebuffer(glow::FRAMEBUFFER, frontend_framebuffer);
    }
}

/// Draws the 3D into the frontend's framebuffer and hands it over; false when there is no
/// renderer yet (the frontend has not reset the context).
fn draw_three_d(frontend: &Frontend, core: &mut Core) -> bool {
    let (width, height) = core.three_d_size();
    let eye_size = core.three_d_eye_size();
    let side_by_side = core.sbs_3d() != 0;
    let fraction = core.eye_fraction();
    let Some(framebuffer) = frontend.framebuffer else {
        return false;
    };
    // SAFETY: the frontend's callback, called while its context is current.
    let id = unsafe { framebuffer() };
    let frontend_framebuffer =
        NonZeroU32::new(u32::try_from(id).unwrap_or(0)).map(glow::NativeFramebuffer);
    let crosshairs = core.three_d_sights();
    let rob_panel = core
        .rob_panel_3d()
        .map(|(pixels, width, height)| (pixels.to_vec(), width, height));
    let Some(three_d) = core.three_d_mut() else {
        return false;
    };
    let drawn = GL.with(|gl| {
        use glow::HasContext as _;
        let mut gl = gl.borrow_mut();
        let gl = gl.as_mut()?;
        if gl
            .target
            .as_ref()
            .is_none_or(|target| target.size != eye_size)
        {
            if let Some(old) = gl.target.take() {
                old.delete(&gl.context);
            }
            gl.target = OwnTarget::new(&gl.context, eye_size);
        }
        let own = gl.target.as_ref()?.framebuffer;
        let target = RenderTarget {
            framebuffer: Some(own.0),
            width: i32::try_from(eye_size.0).unwrap_or(1),
            height: i32::try_from(eye_size.1).unwrap_or(1),
        };
        let (scene, frame) = three_d.scene_and_frame();
        let (w, h) = (target.width, target.height);
        // Lot SBS: the left eye, then the right one beside it (the application's `draw_eyes`:
        // the shadow map made for the left is kept for the right); one picture without.
        let eyes: &[f32] = if side_by_side {
            &[-fraction, fraction]
        } else {
            &[0.0]
        };
        let mut eye_scene = scene.clone();
        let mut result = Ok(());
        for (index, eye) in eyes.iter().enumerate() {
            eye_scene.stereo_eye = *eye;
            let drawn = gl.renderer.render(&target, &eye_scene, &frame);
            if drawn.is_err() {
                result = drawn;
                break;
            }
            let x = w * i32::try_from(index).unwrap_or(0);
            // SAFETY: OpenGL calls on the frontend's current context: the core's framebuffer
            // copied upside down into the frontend's, which stays bound for it.
            unsafe {
                gl.context
                    .bind_framebuffer(glow::READ_FRAMEBUFFER, Some(own));
                gl.context
                    .bind_framebuffer(glow::DRAW_FRAMEBUFFER, frontend_framebuffer);
                gl.context.blit_framebuffer(
                    0,
                    0,
                    w,
                    h,
                    x,
                    h,
                    x + w,
                    0,
                    glow::COLOR_BUFFER_BIT,
                    glow::NEAREST,
                );
                gl.context
                    .bind_framebuffer(glow::FRAMEBUFFER, frontend_framebuffer);
            }
        }
        if let Some(panel) = &rob_panel {
            draw_rob_panel(gl, frontend_framebuffer, panel, w);
        }
        // The sights over the 3D alone (not R.O.B.'s panel beside it).
        let full = (
            w * i32::try_from(eyes.len()).unwrap_or(1),
            i32::try_from(height).unwrap_or(h),
        );
        draw_crosshairs(&gl.context, &crosshairs, full);
        Some(result)
    });
    match drawn {
        Some(Ok(())) => {}
        Some(Err(error)) => log(LOG_ERROR, &format!("3D: {error}")),
        None => return false,
    }
    if let Some(refresh) = frontend.video_refresh {
        // RETRO_HW_FRAME_BUFFER_VALID: the frame is in the frontend's framebuffer.
        // SAFETY: the frontend's video callback, with the marker `libretro.h` defines.
        unsafe { refresh(usize::MAX as *const c_void, width, height, 0) };
    }
    true
}

#[no_mangle]
pub extern "C" fn retro_run() {
    let frontend = frontend();
    with_game(|core| {
        follow_options(core);
        if let Some(poll) = frontend.input_poll {
            // SAFETY: the frontend's poll callback, called once a frame.
            unsafe { poll() };
        }
        let mut word = input_word(&frontend);
        aim_zappers(&frontend, core, &mut word);
        feed_cabinet(&frontend, core);
        feed_abl_pinball(&frontend, core);
        feed_fns_keypad(&frontend, core);
        feed_accessories(&frontend, core);
        // LIBRETRO-PORTABLE L3: the expansion port's accessory, which may take pad buttons.
        crate::expansion::feed(core, &FrontendReads(&frontend), &mut word);
        // LIBRETRO-PORTABLE L5: the frontend's keyboard on the game's keyboard, its mouse as the
        // computers' mice.
        let devices = *core.keyboard_devices();
        if crate::keyboard::any(&devices) {
            let keys = devices.kind.map_or(0, |kind| {
                zax_ports::keyboards::keys_down_of(
                    kind,
                    &crate::keyboard::Frontend(|retrok| {
                        pressed(&frontend, 0, DEVICE_KEYBOARD, 0, retrok) != 0
                    }),
                )
            });
            core.feed_keyboard(keys);
            if devices.subor_mouse.is_some() || devices.ps2.is_some() || core.is_bbk() {
                let mouse = |id| pressed(&frontend, 0, DEVICE_MOUSE, 0, id);
                let buttons =
                    u8::from(mouse(MOUSE_LEFT) != 0) | (u8::from(mouse(MOUSE_RIGHT) != 0) << 1);
                core.feed_computer_mouse(
                    i32::from(mouse(MOUSE_X)),
                    i32::from(mouse(MOUSE_Y)),
                    buttons,
                );
            }
        }
        // LIBRETRO-PORTABLE L4: the pointer is the player's hand over R.O.B.'s panel.
        if core.has_rob() {
            use crate::expansion::Reads as _;
            let reads = FrontendReads(&frontend);
            core.set_rob_pointer(reads.pointer(), reads.click());
        }
        follow_hd_pack(core);
        core.run(word);
        keep_storage(core, false);
        #[allow(clippy::cast_possible_truncation)] // A frame's length.
        let seconds = (1.0 / core.frames_per_second()) as f32;
        if core.is_three_d() {
            steer(&frontend, core, seconds);
            if !draw_three_d(&frontend, core) {
                if let Some(refresh) = frontend.video_refresh {
                    // SAFETY: a null frame asks the frontend to show the last one again.
                    unsafe { refresh(std::ptr::null(), 0, 0, 0) };
                }
            }
        } else {
            if core.take_new_size() {
                let mut geometry = av_info(Some(core)).geometry;
                environment(ENVIRONMENT_SET_GEOMETRY, &mut geometry);
            }
            if let Some(refresh) = frontend.video_refresh {
                let (pixels, width, height) = core.picture();
                // SAFETY: `pixels` holds `width * height` pixels of 4 bytes, alive for the call.
                unsafe {
                    refresh(
                        pixels.as_ptr().cast(),
                        width,
                        height,
                        usize::try_from(width).unwrap_or(0) * 4,
                    );
                };
            }
        }
        if let Some(batch) = frontend.audio_sample_batch {
            let mut sound = core.sound();
            while sound.len() >= 2 {
                // SAFETY: `sound` holds `len / 2` stereo frames, alive for the call.
                let taken = unsafe { batch(sound.as_ptr(), sound.len() / 2) };
                if taken == 0 {
                    break;
                }
                sound = sound.get(taken * 2..).unwrap_or(&[]);
            }
        }
    });
}

#[no_mangle]
pub extern "C" fn retro_serialize_size() -> usize {
    with_game(|core| core.state_size()).unwrap_or(0)
}

/// # Safety
///
/// `data` points to `size` writable bytes.
#[no_mangle]
pub unsafe extern "C" fn retro_serialize(data: *mut c_void, size: usize) -> bool {
    if data.is_null() {
        return false;
    }
    // SAFETY: the frontend hands `size` writable bytes.
    let out = unsafe { std::slice::from_raw_parts_mut(data.cast::<u8>(), size) };
    with_game(|core| core.save_state(out)).unwrap_or(false)
}

/// # Safety
///
/// `data` points to `size` readable bytes.
#[no_mangle]
pub unsafe extern "C" fn retro_unserialize(data: *const c_void, size: usize) -> bool {
    if data.is_null() {
        return false;
    }
    // SAFETY: the frontend hands `size` readable bytes.
    let state = unsafe { std::slice::from_raw_parts(data.cast::<u8>(), size) };
    with_game(|core| core.load_state(state)).unwrap_or(false)
}

#[no_mangle]
pub extern "C" fn retro_cheat_reset() {
    with_game(Core::reset_cheats);
}

/// # Safety
///
/// `code` is null or a NUL-terminated string alive for the call.
#[no_mangle]
pub unsafe extern "C" fn retro_cheat_set(index: c_uint, enabled: bool, code: *const c_char) {
    if code.is_null() {
        return;
    }
    // SAFETY: the frontend hands a NUL-terminated string, alive for the call.
    let code = unsafe { std::ffi::CStr::from_ptr(code) }.to_string_lossy();
    with_game(|core| core.set_cheat(index, enabled, &code));
}

/// Draws a crosshair at each point (0 to 1 across and down) of the frontend's framebuffer, bound
/// and declared top-left: a white cross with a black edge, its size following the height.
fn draw_crosshairs(
    gl: &glow::Context,
    points: &[(f32, f32, Option<std::sync::Arc<zax_hdpacks::image::Rgba>>)],
    (width, height): (i32, i32),
) {
    use glow::HasContext as _;
    if points.is_empty() {
        return;
    }
    let unit = (height / 240).max(1);
    // SAFETY: OpenGL calls on the frontend's current context, its framebuffer bound; the
    // scissor test is put back as it was.
    unsafe {
        let scissor = gl.is_enabled(glow::SCISSOR_TEST);
        gl.enable(glow::SCISSOR_TEST);
        #[allow(clippy::cast_possible_truncation, clippy::cast_precision_loss)]
        for (x, y, sight) in points {
            let (cx, cy) = ((x * width as f32) as i32, (y * height as f32) as i32);
            // LIBRETRO-PORTABLE L2: the player's sight, its opaque pixels a rectangle a run of
            // one colour (rows from the top, as the cross's: the framebuffer is declared so).
            if let Some(sight) = sight {
                let size = crate::sights::drawn_size(sight, u32::try_from(height).unwrap_or(720));
                let (w, h) = (
                    i32::try_from(size.0).unwrap_or(1),
                    i32::try_from(size.1).unwrap_or(1),
                );
                for (rx, ry, length, [r, g, b]) in crate::sights::opaque_runs(sight, size) {
                    let (rx, ry, length) = (
                        i32::try_from(rx).unwrap_or(0),
                        i32::try_from(ry).unwrap_or(0),
                        i32::try_from(length).unwrap_or(0),
                    );
                    let top = cy - h / 2 + ry;
                    gl.clear_color(
                        f32::from(r) / 255.0,
                        f32::from(g) / 255.0,
                        f32::from(b) / 255.0,
                        1.0,
                    );
                    gl.scissor(cx - w / 2 + rx, top, length, 1);
                    gl.clear(glow::COLOR_BUFFER_BIT);
                }
                continue;
            }
            // Arms from 2 to 6 units off the centre, 1 unit thick; the edge one unit around.
            let arms = [
                (cx + 2 * unit, cy, 4 * unit, unit),
                (cx - 6 * unit, cy, 4 * unit, unit),
                (cx, cy + 2 * unit, unit, 4 * unit),
                (cx, cy - 6 * unit, unit, 4 * unit),
            ];
            for (colour, grow) in [(0.0, unit), (1.0, 0)] {
                gl.clear_color(colour, colour, colour, 1.0);
                for (ax, ay, aw, ah) in arms {
                    gl.scissor(ax - grow, ay - grow, aw + 2 * grow, ah + 2 * grow);
                    gl.clear(glow::COLOR_BUFFER_BIT);
                }
            }
        }
        if !scissor {
            gl.disable(glow::SCISSOR_TEST);
        }
    }
}

/// The frontend made its OpenGL context (again): the renderer is made on it.
extern "C" fn context_reset() {
    let Some(proc_address) = frontend().proc_address else {
        log(LOG_ERROR, "3D: the frontend gave no get_proc_address");
        return;
    };
    // SAFETY: the frontend's loader, called with NUL-terminated names while its context is
    // current, as glow asks.
    let gl = Rc::new(unsafe {
        glow::Context::from_loader_function_cstr(|name| proc_address(name.as_ptr()))
    });
    match SceneRenderer::new(Rc::clone(&gl), None) {
        Ok(renderer) => {
            GL.with(|slot| {
                *slot.borrow_mut() = Some(Gl {
                    renderer,
                    context: gl,
                    target: None,
                    rob_panel: None,
                });
            });
            log(LOG_INFO, "3D renderer ready");
        }
        Err(error) => log(LOG_ERROR, &format!("3D renderer refused: {error}")),
    }
}

/// The frontend is about to destroy its context: the renderer goes first.
extern "C" fn context_destroy() {
    GL.with(|slot| {
        if let Some(mut gl) = slot.borrow_mut().take() {
            if let Some(target) = gl.target.take() {
                target.delete(&gl.context);
            }
            if let Some((texture, framebuffer)) = gl.rob_panel.take() {
                use glow::HasContext as _;
                // SAFETY: objects this core made on the context still current.
                unsafe {
                    gl.context.delete_framebuffer(framebuffer);
                    gl.context.delete_texture(texture);
                }
            }
        }
    });
}

/// Asks the frontend for an OpenGL 3.3 core context, depth and stencil included.
fn request_opengl() -> bool {
    let mut callback = HwRenderCallback {
        context_type: HW_CONTEXT_OPENGL_CORE,
        context_reset: Some(context_reset),
        get_current_framebuffer: None,
        get_proc_address: None,
        depth: true,
        stencil: true,
        // The core flips its 3D itself (`OwnTarget`): top-left, as its 2D frames.
        bottom_left_origin: false,
        version_major: 3,
        version_minor: 3,
        cache_context: false,
        context_destroy: Some(context_destroy),
        debug_context: false,
    };
    if !environment(ENVIRONMENT_SET_HW_RENDER, &mut callback) {
        return false;
    }
    let (framebuffer, proc_address) = (callback.get_current_framebuffer, callback.get_proc_address);
    set_frontend(|frontend| {
        frontend.framebuffer = framebuffer;
        frontend.proc_address = proc_address;
    });
    true
}

/// Starts the 3D of `core` when the options ask for it and a profile suits the ROM.
fn start_three_d(core: &mut Core, name: &str, image: &[u8]) {
    // The import folder first (owner request, 2026-11-20), whatever the options: what was put
    // there is imported once, before a profile is looked for.
    if let Some(system) = system_directory() {
        for (ok, text) in profiles::import_waiting(&system) {
            log(
                if ok { LOG_INFO } else { LOG_ERROR },
                &format!("import: {text}"),
            );
        }
    }
    if !core.options().three_d {
        return;
    }
    let Some((title, document)) = profiles::find_titled(name, image, system_directory().as_deref())
    else {
        log(LOG_INFO, &format!("{name}: no 3D profile, 2D"));
        return;
    };
    let tiles = document.hash_state().map(|state| state.tiles.clone());
    if let Err(error) = core.start_three_d(&document.profile, tiles, log_line) {
        log(
            LOG_ERROR,
            &format!("{title}: the profile is refused ({error}), 2D"),
        );
        return;
    }
    if request_opengl() {
        log(LOG_INFO, &format!("3D with the profile {title}"));
    } else {
        core.stop_three_d();
        log(LOG_ERROR, "the frontend has no OpenGL 3.3 core context: 2D");
    }
}

/// # Safety
///
/// `info` points to a `retro_game_info` whose data is `size` readable bytes.
#[no_mangle]
#[allow(clippy::too_many_lines)] // The frontend's entry point: its steps one after the other.
pub unsafe extern "C" fn retro_load_game(info: *const GameInfo) -> bool {
    // SAFETY: the frontend passes a readable structure.
    let Some(info) = (unsafe { info.as_ref() }) else {
        return false;
    };
    // LIBRETRO-PORTABLE L9: an archive comes as its path (`ask_archive_paths`): read here.
    let read_here;
    let image = if info.data.is_null() {
        let path = (!info.path.is_null())
            // SAFETY: a NUL-terminated path.
            .then(|| PathBuf::from(unsafe { CStr::from_ptr(info.path) }.to_string_lossy().into_owned()));
        if let Some(Ok(bytes)) = path.map(std::fs::read) {
            read_here = bytes;
            read_here.as_slice()
        } else {
            log(LOG_ERROR, "the content came without its data, and its file cannot be read");
            return false;
        }
    } else {
        // SAFETY: `data` is `size` readable bytes for the call.
        unsafe { std::slice::from_raw_parts(info.data.cast::<u8>(), info.size) }
    };
    let content_path = (!info.path.is_null())
        // SAFETY: a NUL-terminated path.
        .then(|| PathBuf::from(unsafe { CStr::from_ptr(info.path) }.to_string_lossy().into_owned()));
    let name = content_path
        .as_deref()
        .and_then(std::path::Path::file_name)
        .map_or_else(|| "game.nes".to_owned(), |name| name.to_string_lossy().into_owned());
    // LIBRETRO-PORTABLE L9: an archive's game and media; a floppy or a tape started on its
    // machine.
    let unpacked = match unpack_content(image, &name, content_path.as_deref()) {
        Ok(unpacked) => unpacked,
        Err(message) => {
            log(LOG_ERROR, &format!("{name}: {message}"));
            show_text(&format!("{name}: {message}"), 8.0);
            return false;
        }
    };
    let image = unpacked.image.as_slice();
    let name = unpacked.name.clone();
    let mut format = PIXEL_FORMAT_XRGB8888;
    if !environment(ENVIRONMENT_SET_PIXEL_FORMAT, &mut format) {
        log(LOG_ERROR, "the frontend refuses XRGB8888 pixels");
        return false;
    }
    describe_input();
    let kind = std::path::Path::new(&name)
        .extension()
        .map(|extension| extension.to_string_lossy().to_lowercase());
    let packaged;
    let image = match kind.as_deref() {
        Some(kind @ ("fds" | "qd")) => match package_disk(image, kind == "qd", &unpacked.bioses) {
            Ok(disk) => {
                packaged = disk;
                packaged.as_slice()
            }
            Err(message) => {
                log(LOG_ERROR, &format!("{name}: {message}"));
                return false;
            }
        },
        // NES20DB step 6: a Famicom Network System cartridge with the adapter's kanji ROM
        // behind it when the player has one (blank glyphs without).
        _ if zax_nes::rom::wants_kanji_rom(image) => match package_kanji(image, &unpacked.bioses) {
            Some(with_kanji) => {
                packaged = with_kanji;
                packaged.as_slice()
            }
            None => image,
        },
        _ => image,
    };
    let mut core = match Core::load(image, &name, read_options(&[])) {
        Ok(core) => core,
        Err(message) => {
            log(LOG_ERROR, &format!("{name}: {message}"));
            return false;
        }
    };
    declare_controllers();
    plug_devices(&mut core);
    if core.disk_sides() > 0 {
        declare_disk_control();
    }
    // LIBRETRO-PORTABLE L9: a computer's floppies or a Data Recorder's tapes in the disk menu.
    open_shelf(&mut core, &name, unpacked.first, unpacked.packed);
    let hacks = hack_list(&core);
    // LIBRETRO-PORTABLE L8: the player's own cards for the game, beside the built-in ones.
    add_barcode_lists(&mut core, &name);
    declare_options(&hacks, core.switch_game(), core.barcode_cards());
    core.set_options(read_options(&hacks));
    // Lot NES20DB 10i: the switches the options keep for the game, read from the power-on.
    if let Some(game) = core.switch_game() {
        core.set_switches(options::read_switches(&variable, game), true);
    }
    // LIBRETRO-PORTABLE L3: the Turbo File or Battle Box of the game, with its saved content.
    open_storage(&mut core, &name);
    // LIBRETRO-PORTABLE L6: the EverDrive N8 Pro, its SD card the application's folder.
    let sd = system_directory().map(|system| {
        system
            .join("Zaxnes")
            .join("systems")
            .join("everdrive")
            .join("sd")
    });
    if let Some(sd) = &sd {
        let _ = std::fs::create_dir_all(sd);
    }
    core.attach_everdrive(sd.as_deref(), &name);
    // Lot MAPPERS-U: a board written from NintendulatorNRS alone says so, as in the application.
    if let Some(mapper) = core.untested_mapper() {
        let text =
            format!("Mapper {mapper}: board written from NintendulatorNRS, never tested on a real dump.");
        log(LOG_WARN, &text);
        show_text(&text, 6.0);
    }
    log(
        LOG_INFO,
        &format!(
            "{name} loaded{}",
            core.patch_name()
                .map(|patch| format!(", hack: {patch}"))
                .unwrap_or_default()
        ),
    );
    start_three_d(&mut core, &name, image);
    log_ports(&core);
    GAME.with(|game| *game.borrow_mut() = Some(Box::new(core)));
    declare_memory_map();
    true
}

/// Names the pad's buttons and the camera controls for the frontend's input menu.
fn describe_input() {
    let mut descriptors: Vec<InputDescriptor> = (0..2)
        .flat_map(|port| {
            PAD.iter().map(move |(id, name)| InputDescriptor {
                port,
                device: DEVICE_JOYPAD,
                index: 0,
                id: *id,
                description: name.as_ptr(),
            })
        })
        .collect();
    descriptors.extend(
        CAMERA
            .iter()
            .chain(CABINET.iter())
            .map(|(device, index, id, name)| InputDescriptor {
                port: 0,
                device: *device,
                index: *index,
                id: *id,
                description: name.as_ptr(),
            }),
    );
    descriptors.push(InputDescriptor {
        port: 0,
        device: 0,
        index: 0,
        id: 0,
        description: std::ptr::null(),
    });
    // The array itself, ended by a null description.
    if let Some(first) = descriptors.first_mut() {
        environment(ENVIRONMENT_SET_INPUT_DESCRIPTORS, first);
    }
}

#[no_mangle]
pub extern "C" fn retro_load_game_special(
    _game_type: c_uint,
    _info: *const GameInfo,
    _num_info: usize,
) -> bool {
    false
}

/// `RETRO_ENVIRONMENT_GET_SAVE_DIRECTORY`.
const ENVIRONMENT_GET_SAVE_DIRECTORY: c_uint = 31;
/// The frames between two writes of a changed Turbo File or Battle Box (30 s, as the
/// application's cartridge RAM).
const STORAGE_FRAMES: u32 = 1800;

/// The frontend's save folder, else its system folder.
fn save_directory() -> Option<PathBuf> {
    let mut folder: *const c_char = std::ptr::null();
    if !environment(ENVIRONMENT_GET_SAVE_DIRECTORY, &mut folder) || folder.is_null() {
        return system_directory();
    }
    // SAFETY: a NUL-terminated path the frontend keeps.
    let folder = unsafe { CStr::from_ptr(folder) };
    Some(PathBuf::from(folder.to_string_lossy().into_owned()))
}

/// LIBRETRO-PORTABLE L3: plugs the game's Turbo File or Battle Box with its file of the save
/// folder (`<game>.turbofile`, `<game>.battlebox`, the application's names), a new one when
/// there is none.
/// The aim probe (owner's checks, 2026-12-19): appends a line to `<system>/Zaxnes/aim.log`
/// when `<system>/Zaxnes/debug-aim` exists. Off without that file, whatever else.
fn debug_aim(core: &Core, port: usize, point: Option<(f32, f32)>) {
    use std::io::Write as _;
    let Some(folder) = system_directory().map(|system| system.join("Zaxnes")) else {
        return;
    };
    if !folder.join("debug-aim").is_file() {
        return;
    }
    let oam = core.oam();
    let sprites: Vec<String> = oam
        .chunks_exact(4)
        .filter(|sprite| sprite[0] < 0xEF)
        .map(|sprite| format!("{},{}", sprite[3], u16::from(sprite[0]) + 1))
        .collect();
    let line = format!(
        "port {} 3d {} pointer {:?} -> pixel {:?} sprites {}\n",
        port + 1,
        core.is_three_d(),
        point,
        core.zapper_aim(port),
        sprites.join(" ")
    );
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(folder.join("aim.log"))
    {
        let _ = file.write_all(line.as_bytes());
    }
}

/// LIBRETRO-PORTABLE L9: the content once unpacked: the game the core loads, under the name it
/// loads it as, and the media that go with it.
struct Unpacked {
    image: Vec<u8>,
    name: String,
    /// A floppy or a tape opened as the content, first in the disk menu.
    first: Option<crate::media::Medium>,
    /// An archive's floppies and tapes, by their names there.
    packed: Vec<(String, Vec<u8>)>,
    /// Lot ZIP-BIOS: an archive's BIOS files (`disksys.rom`, `StudyBox.bin`, the kanji ROM).
    bioses: Vec<(String, Vec<u8>)>,
}

/// The extensions of a game, as the application's `GAME_EXTENSIONS`.
const GAME_EXTENSIONS: [&str; 6] = ["nes", "unf", "unif", "fds", "qd", "studybox"];

/// The lower-case extension of `name`.
fn extension_of(name: &str) -> String {
    std::path::Path::new(name)
        .extension()
        .map(|extension| extension.to_string_lossy().to_lowercase())
        .unwrap_or_default()
}

/// The content `image` named `name` (from `path`): a `.zip` or `.7z` gives its first game (else
/// its first floppy or tape) and its media, as the application reads one, named after the
/// archive so that the saves follow it; a floppy or a tape starts its machine, whose BIOS or
/// host cartridge is then the game (the application's `media_open.rs`); a Study Box tape gets
/// its BIOS. The message says what is missing.
fn unpack_content(image: &[u8], name: &str, path: Option<&std::path::Path>) -> Result<Unpacked, String> {
    use crate::media::{self, Kind, Medium};
    let system = system_directory();
    if let Some(system) = &system {
        media::create_folders(system);
    }
    let stem = std::path::Path::new(name)
        .file_stem()
        .map_or_else(|| "game".to_owned(), |stem| stem.to_string_lossy().into_owned());
    let (bytes, entry, packed, bioses) = if crate::archive::is_archive(image) {
        let mut files = crate::archive::read_all(image)?;
        // A game; else a computer's BIOS, which starts with the archive's media; else the first
        // floppy or tape.
        let game = files
            .iter()
            .position(|(file, _)| GAME_EXTENSIONS.contains(&extension_of(file).as_str()))
            .or_else(|| {
                files.iter().position(|(file, bytes)| {
                    media::kind_of(file).is_none() && !is_named_bios(file) && is_machine_bios(file, bytes)
                })
            })
            .or_else(|| files.iter().position(|(file, _)| media::kind_of(file).is_some()))
            .ok_or_else(|| "the archive holds no game, floppy or tape".to_owned())?;
        let (entry, bytes) = files.remove(game);
        let (bioses, files): (Vec<_>, Vec<_>) =
            files.into_iter().partition(|(file, _)| is_named_bios(file));
        let packed = files
            .into_iter()
            .filter(|(file, _)| media::kind_of(file).is_some())
            .collect();
        (bytes, Some(entry), packed, bioses)
    } else {
        (image.to_vec(), None, Vec::new(), Vec::new())
    };
    let label = entry
        .as_deref()
        .map_or_else(|| name.to_owned(), |entry| crate::archive::base_name(entry).to_owned());
    if let Some(kind) = media::kind_of(&label) {
        let system = system.ok_or_else(|| "the frontend gives no system folder".to_owned())?;
        let machine = media::machine_for(&system, kind, &bytes)?;
        let (start, _) = media::start_file(&system, machine).ok_or_else(|| {
            format!("put {machine}'s start file in Zaxnes/systems/{machine}/bios of the system folder")
        })?;
        // A floppy is written back to its file, or out of an archive to a copy in the machine's
        // folder, which wins over the archive's next time (the archive is never rewritten).
        let (write_to, bytes) = match (kind, path) {
            (Kind::Floppy, Some(path)) if entry.is_none() => (Some(media::writable_copy(path)), bytes),
            (Kind::Floppy, _) => {
                let copy = media::writable_copy(
                    &media::folder(&system, machine, zax_gamedb::systems::Media::Floppies).join(&label),
                );
                let bytes = std::fs::read(&copy).unwrap_or(bytes);
                (Some(copy), bytes)
            }
            (Kind::Tape, _) => (None, bytes),
        };
        log(LOG_INFO, &format!("{label}: started on {machine}"));
        return Ok(Unpacked {
            image: start,
            name: format!("{stem}.nes"),
            first: Some(Medium {
                label,
                bytes,
                write_to,
                new_recording: false,
            }),
            packed,
            bioses,
        });
    }
    let kind = extension_of(&label);
    let kind = if GAME_EXTENSIONS.contains(&kind.as_str()) {
        kind
    } else {
        "nes".to_owned()
    };
    let image = if kind == "studybox" {
        package_study_box(&bytes, &bioses)?
    } else if entry.is_some() && is_machine_bios(&label, &bytes) {
        // A computer's BIOS packed with its media: as the core runs it.
        media::bios_image(bytes)
    } else {
        bytes
    };
    Ok(Unpacked {
        image,
        name: if entry.is_some() {
            format!("{stem}.{kind}")
        } else {
            name.to_owned()
        },
        first: None,
        packed,
        bioses,
    })
}

/// A Study Box tape with its BIOS `StudyBox.bin` (256 KiB, which the player supplies): in the
/// system folder, else in `<system>/Zaxnes/systems/study-box/bios`.
fn package_study_box(tape: &[u8], packed: &[(String, Vec<u8>)]) -> Result<Vec<u8>, String> {
    const BIOS: &str = "StudyBox.bin";
    if let Some(bios) = packed_bios(packed, BIOS) {
        return zax_nes::rom::package_study_box(tape, &bios);
    }
    let system = system_directory().ok_or_else(|| "the frontend gives no system folder".to_owned())?;
    let bios = std::fs::read(system.join(BIOS))
        .or_else(|_| {
            std::fs::read(crate::media::folder(
                &system,
                zax_gamedb::systems::STUDY_BOX,
                zax_gamedb::systems::Media::Bios,
            )
            .join(BIOS))
        })
        .map_err(|_| {
            format!("{BIOS} (256 KiB) is needed, in the system folder or in Zaxnes/systems/study-box/bios")
        })?;
    zax_nes::rom::package_study_box(tape, &bios)
}

/// LIBRETRO-PORTABLE L9: the disk menu of the machine the game runs (a computer's floppy drive,
/// a Data Recorder): `first` (the content), the archive's `packed` media, then the machine's
/// folder. A floppy opened as the content goes in the drive at once; a tape waits, the tray open,
/// for the player to type LOAD and shut it (Disc Control).
fn open_shelf(
    core: &mut Core,
    name: &str,
    first: Option<crate::media::Medium>,
    packed: Vec<(String, Vec<u8>)>,
) {
    use crate::media::{Kind, Shelf};
    SHELF.with(|shelf| *shelf.borrow_mut() = None);
    let Some((machine, kind)) = core.media_machine() else {
        return;
    };
    let system = system_directory();
    let opened = first.is_some();
    let media = crate::media::shelf(system.as_deref(), machine, kind, first, packed);
    let stem = std::path::Path::new(name)
        .file_stem()
        .map_or_else(|| "game".to_owned(), |stem| stem.to_string_lossy().into_owned());
    let mut shelf = Shelf::new(machine, kind, media, &stem, system);
    if opened && kind == Kind::Floppy {
        let _ = report(shelf.set_ejected(core, false));
    }
    log(
        LOG_INFO,
        &format!("{machine}: {} media in the disk menu", shelf.media.len()),
    );
    if opened && kind == Kind::Tape {
        show_text(
            "Tape ready: type LOAD, then Quick Menu > Disc Control > Insert Disc",
            8.0,
        );
    }
    SHELF.with(|slot| *slot.borrow_mut() = Some(shelf));
    declare_disk_control();
}
/// LIBRETRO-PORTABLE L8: swipes the card `code` of the option when it is a new choice, or
/// `again` (R3); no card swipes nothing. What came of it is shown.
fn swipe_card(core: &mut Core, card: &str, again: bool) {
    let new = BARCODE.with(|barcode| {
        let mut barcode = barcode.borrow_mut();
        let new = barcode.0 != card;
        card.clone_into(&mut barcode.0);
        new
    });
    if card == options::NO_CARD || card.is_empty() || !(new || again) {
        return;
    }
    let name = core
        .barcode_cards()
        .and_then(|cards| cards.iter().find(|known| known.code == card))
        .map_or_else(|| card.to_owned(), |known| known.name.clone());
    if core.swipe_barcode(card) {
        show_text(&format!("Card swiped: {name}"), 2.0);
    } else {
        show_text(&format!("The reader did not take the card {name}"), 3.0);
    }
}

/// LIBRETRO-PORTABLE L8: the player's cards for the game, `<system>/Zaxnes/barcodes/<game>.tsv`
/// or `<CRC>.tsv` (the folder made when missing), after the game's known ones.
fn add_barcode_lists(core: &mut Core, name: &str) {
    if !core.reads_barcodes() {
        return;
    }
    let Some(system) = system_directory() else {
        return;
    };
    let folder = system.join("Zaxnes").join("barcodes");
    let _ = std::fs::create_dir_all(&folder);
    let stem = std::path::Path::new(name)
        .file_stem()
        .map_or_else(String::new, |stem| stem.to_string_lossy().into_owned());
    for file in [format!("{stem}.tsv"), format!("{:08X}.tsv", core.data_crc())] {
        if let Ok(text) = std::fs::read_to_string(folder.join(&file)) {
            let cards = zax_gamedb::barcodes::parse(&text);
            log(LOG_INFO, &format!("{file}: {} cards", cards.len()));
            core.add_barcode_cards(cards);
        }
    }
    // A new game: the card the option holds is not swiped until the player picks one.
    let held = variable(options::BARCODE).unwrap_or_default();
    BARCODE.with(|barcode| barcode.borrow_mut().0 = held);
}

fn open_storage(core: &mut Core, name: &str) {
    let extension = match core.storage_accessory() {
        Some(zax_gamedb::Expansion::TurboFile) => "turbofile",
        Some(zax_gamedb::Expansion::BattleBox) => "battlebox",
        _ => {
            STORAGE.with(|storage| *storage.borrow_mut() = None);
            return;
        }
    };
    let Some(folder) = save_directory() else {
        return;
    };
    let stem = std::path::Path::new(name)
        .file_stem()
        .map_or_else(|| "game".to_owned(), |stem| stem.to_string_lossy().into_owned());
    let path = folder.join(format!("{stem}.{extension}"));
    let saved = std::fs::read(&path).unwrap_or_default();
    core.plug_storage(&saved);
    log(LOG_INFO, &format!("{extension}: {}", path.display()));
    let content = core.storage_content().unwrap_or_default();
    STORAGE.with(|storage| *storage.borrow_mut() = Some((path, content, 0)));
}

/// Writes the Turbo File or Battle Box when its content changed: every [`STORAGE_FRAMES`]
/// frames, or at once with `now`.
fn keep_storage(core: &Core, now: bool) {
    STORAGE.with(|storage| {
        let mut storage = storage.borrow_mut();
        let Some((path, written, frames)) = storage.as_mut() else {
            return;
        };
        *frames += 1;
        if !now && *frames < STORAGE_FRAMES {
            return;
        }
        *frames = 0;
        if let Some(content) = core.storage_content().filter(|content| content != written) {
            match std::fs::write(&*path, &content) {
                Ok(()) => *written = content,
                Err(error) => log(LOG_ERROR, &format!("{}: {error}", path.display())),
            }
        }
    });
}

/// The frontend's devices, as the expansion port's accessories read them (`crate::expansion`).
struct FrontendReads<'a>(&'a Frontend);

impl crate::expansion::Reads for FrontendReads<'_> {
    fn pad(&self, port: u32, id: u32) -> bool {
        pressed(self.0, port, DEVICE_JOYPAD, 0, id) != 0
    }

    fn depth(&self, port: u32, id: u32) -> f32 {
        let depth = f32::from(pressed(self.0, port, DEVICE_ANALOG, ANALOG_BUTTON, id)) / 32767.0;
        if depth > 0.0 {
            depth.min(1.0)
        } else {
            f32::from(u8::from(self.pad(port, id)))
        }
    }

    fn key(&self, id: u32) -> bool {
        pressed(self.0, 0, DEVICE_KEYBOARD, 0, id) != 0
    }

    fn pointer(&self) -> Option<(f32, f32)> {
        let read = |id| pressed(self.0, 0, DEVICE_POINTER, 0, id);
        let along = |value: i16| ((f32::from(value) + 32767.0) / 65534.0).clamp(0.0, 1.0);
        let (x, y) = (read(POINTER_X), read(POINTER_Y));
        // A pointer outside the picture reads -0x8000 (`RETRO_DEVICE_ID_POINTER_IS_OFFSCREEN`
        // is newer than some frontends).
        (x != i16::MIN && y != i16::MIN && read(POINTER_IS_OFFSCREEN) == 0)
            .then(|| (along(x), along(y)))
    }

    fn click(&self) -> bool {
        pressed(self.0, 0, DEVICE_POINTER, 0, POINTER_PRESSED) != 0
            || pressed(self.0, 0, DEVICE_MOUSE, 0, MOUSE_LEFT) != 0
    }
}

/// `RETRO_DEVICE_POINTER` and its ids.
const DEVICE_POINTER: c_uint = 6;
const POINTER_X: c_uint = 0;
const POINTER_Y: c_uint = 1;
const POINTER_PRESSED: c_uint = 2;
const POINTER_IS_OFFSCREEN: c_uint = 15;

#[no_mangle]
pub extern "C" fn retro_unload_game() {
    let _ = with_game(|core| keep_storage(core, true));
    // LIBRETRO-PORTABLE L9: the floppy written back, a recording kept.
    if let Some(result) = with_shelf(crate::media::Shelf::close) {
        let _ = report(result);
    }
    SHELF.with(|shelf| *shelf.borrow_mut() = None);
    STORAGE.with(|storage| *storage.borrow_mut() = None);
    GAME.with(|game| *game.borrow_mut() = None);
    MEMORY_MAP.with(|map| map.borrow_mut().clear());
}

#[no_mangle]
pub extern "C" fn retro_get_region() -> c_uint {
    if with_game(|core| core.is_pal()).unwrap_or(false) {
        REGION_PAL
    } else {
        REGION_NTSC
    }
}

#[no_mangle]
pub extern "C" fn retro_get_memory_data(id: c_uint) -> *mut c_void {
    with_game(|core| {
        let memory = match id {
            MEMORY_SAVE_RAM => core.save_ram(),
            MEMORY_SYSTEM_RAM => core.system_ram(),
            _ => return std::ptr::null_mut(),
        };
        if memory.is_empty() {
            return std::ptr::null_mut();
        }
        // The memory lives in the boxed game, which stays put until it is unloaded.
        memory.as_mut_ptr().cast()
    })
    .unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub extern "C" fn retro_get_memory_size(id: c_uint) -> usize {
    with_game(|core| match id {
        MEMORY_SAVE_RAM => core.save_ram().len(),
        MEMORY_SYSTEM_RAM => core.system_ram().len(),
        _ => 0,
    })
    .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A disk image of two disks (four sides) with an 8 KiB BIOS that loops at `$E000`.
    fn two_disks() -> Vec<u8> {
        let mut bios = vec![0xA5; 0x2000];
        bios[..3].copy_from_slice(&[0x4C, 0x00, 0xE0]);
        for vector in [0x1FFA, 0x1FFC, 0x1FFE] {
            bios[vector..vector + 2].copy_from_slice(&[0x00, 0xE0]);
        }
        let mut image = b"FDS\x1A\x04".to_vec();
        image.resize(16, 0);
        for _ in 0..4 {
            let mut side = vec![0u8; 65_500];
            side[0] = 0x01;
            side[1..15].copy_from_slice(b"*NINTENDO-HVC*");
            side[57] = 0x02;
            image.extend_from_slice(&side);
        }
        zax_nes::rom::package_fds(&image, &bios, false).unwrap_or_default()
    }

    /// Lot ZIP-BIOS: a disk image zipped with `disksys.rom` takes that BIOS, whatever the system
    /// folder holds.
    #[test]
    fn a_zipped_disk_takes_the_bios_of_its_archive() {
        use std::io::Write;
        let mut bios = vec![0xA5; 0x2000];
        bios[..3].copy_from_slice(&[0x4C, 0x00, 0xE0]);
        let mut image = b"FDS\x1A\x01".to_vec();
        image.resize(16, 0);
        let mut side = vec![0u8; 65_500];
        side[0] = 0x01;
        side[1..15].copy_from_slice(b"*NINTENDO-HVC*");
        image.extend_from_slice(&side);
        let mut zipped = std::io::Cursor::new(Vec::new());
        {
            let mut writer = zip::ZipWriter::new(&mut zipped);
            for (name, bytes) in [("Game.fds", &image), ("DISKSYS.ROM", &bios)] {
                let started = writer.start_file(name, zip::write::SimpleFileOptions::default());
                assert!(started.is_ok());
                assert!(writer.write_all(bytes).is_ok());
            }
            assert!(writer.finish().is_ok());
        }
        let Ok(unpacked) = unpack_content(zipped.get_ref(), "Game.zip", None) else {
            unreachable!("the archive unpacks");
        };
        assert_eq!("Game.fds", unpacked.name);
        assert!(unpacked.packed.is_empty(), "the BIOS is no medium");
        let packaged = package_disk(&unpacked.image, false, &unpacked.bioses);
        assert_eq!(
            packaged.ok(),
            zax_nes::rom::package_fds(&image, &bios, false).ok()
        );
    }

    /// The frontend's disk menu (lot LIBRETRO-MORE): four sides, labelled, the tray opened, a
    /// side chosen and the tray closed on it.
    #[test]
    fn the_disk_menu_turns_the_sides() {
        let core = Core::load(&two_disks(), "game.fds", Options::default());
        let Ok(core) = core else {
            unreachable!("the disk image loads: {:?}", core.err());
        };
        GAME.with(|game| *game.borrow_mut() = Some(Box::new(core)));
        // The memory RetroAchievements reads: the console's 2 KiB, the drive's 32 KiB at $6000.
        declare_memory_map();
        let map: Vec<(usize, usize)> = MEMORY_MAP.with(|map| {
            map.borrow()
                .iter()
                .map(|descriptor| (descriptor.start, descriptor.len))
                .collect()
        });
        assert_eq!(vec![(0x0000, 0x800), (0x6000, 0x8000)], map);
        *tray() = (false, 0);
        // SAFETY: the functions as the frontend calls them, on the thread holding the game.
        unsafe {
            assert_eq!(4, disk_get_num_images());
            let mut label = [0 as c_char; 32];
            assert!(disk_get_image_label(3, label.as_mut_ptr(), label.len()));
            let text = CStr::from_ptr(label.as_ptr())
                .to_string_lossy()
                .into_owned();
            assert_eq!("Disk 2 side B", text);
            assert!(disk_set_eject_state(true));
            assert!(disk_get_eject_state());
            assert!(disk_set_image_index(2));
            assert!(!disk_set_image_index(4), "no fifth side");
            assert_eq!(2, disk_get_image_index());
            assert!(disk_set_eject_state(false));
            assert!(!disk_get_eject_state());
            assert_eq!(2, disk_get_image_index(), "the side going in");
        }
        GAME.with(|game| *game.borrow_mut() = None);
    }

    /// What the frontend was told of the ports: for each port, its devices' names and types.
    static DECLARED: Mutex<Vec<Vec<(String, c_uint)>>> = Mutex::new(Vec::new());
    /// The light gun of each port, as the test's frontend reports it.
    static GUNS: Mutex<[crate::ports::Gun; 2]> = Mutex::new(
        [crate::ports::Gun {
            x: 0,
            y: 0,
            offscreen: false,
            trigger: false,
            reload: false,
        }; 2],
    );

    /// A frontend that keeps the controller information it is given.
    unsafe extern "C" fn keep_controllers(cmd: c_uint, data: *mut c_void) -> bool {
        if cmd != ENVIRONMENT_SET_CONTROLLER_INFO {
            return false;
        }
        let mut ports = Vec::new();
        let mut info = data.cast::<ControllerInfo>().cast_const();
        // SAFETY: the array `declare_controllers` passes, ended by an entry without types.
        unsafe {
            while !(*info).types.is_null() {
                let types = std::slice::from_raw_parts((*info).types, (*info).num_types as usize);
                ports.push(
                    types
                        .iter()
                        .map(|kind| {
                            let name = CStr::from_ptr(kind.desc).to_string_lossy().into_owned();
                            (name, kind.id)
                        })
                        .collect(),
                );
                info = info.add(1);
            }
        }
        *DECLARED.lock().unwrap_or_else(PoisonError::into_inner) = ports;
        true
    }

    /// A frontend whose only devices are the light guns of [`GUNS`].
    unsafe extern "C" fn guns_only(
        port: c_uint,
        device: c_uint,
        _index: c_uint,
        id: c_uint,
    ) -> i16 {
        let guns = *GUNS.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(gun) = guns.get(port as usize) else {
            return 0;
        };
        if device != DEVICE_LIGHTGUN {
            return 0;
        }
        match id {
            LIGHTGUN_SCREEN_X => gun.x,
            LIGHTGUN_SCREEN_Y => gun.y,
            LIGHTGUN_IS_OFFSCREEN => i16::from(gun.offscreen),
            LIGHTGUN_TRIGGER => i16::from(gun.trigger),
            LIGHTGUN_RELOAD => i16::from(gun.reload),
            _ => 0,
        }
    }

    /// A mapper 0 image that loops at its reset vector.
    fn looping_rom() -> Vec<u8> {
        let mut prg = vec![0xEA_u8; 0x4000];
        prg[..3].copy_from_slice(&[0x4C, 0x00, 0xC0]);
        prg[0x3FFA..].copy_from_slice(&[0x00, 0xC0, 0x00, 0xC0, 0x00, 0xC0]);
        let mut image = vec![b'N', b'E', b'S', 0x1A, 1, 1, 0, 0];
        image.resize(16, 0);
        image.extend_from_slice(&prg);
        image.extend_from_slice(&[0_u8; 0x2000]);
        image
    }

    /// Lot CONTROLLER, phase P7: the two ports are declared with their four devices, the
    /// frontend's device of a port is plugged at once (during play too), and the Zapper of a
    /// port reads the light gun of that port.
    #[test]
    fn the_frontend_plugs_the_ports_and_its_gun_is_the_zapper() {
        use zax_nes::ControllerPortType::{Controller, Empty, Zapper};
        set_frontend(|frontend| {
            frontend.environment = Some(keep_controllers);
            frontend.input_state = Some(guns_only);
        });
        declare_controllers();
        let declared = DECLARED
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        let port: Vec<(String, c_uint)> = [
            ("Auto", 1),
            ("NES pad", 0x101),
            ("Zapper", 0x104),
            ("Arkanoid paddle", 0x102),
            ("SNES mouse", 0x202),
            ("Power Pad / Family Trainer", 0x201),
            ("Nothing", 0),
        ]
        .into_iter()
        .map(|(name, id)| (name.to_owned(), id))
        .collect();
        // Release audit (2026-12-19): ports 3 and 4 hold the pads of players three and four.
        let extra = vec![("NES pad".to_owned(), 1)];
        assert_eq!(
            vec![port.clone(), port, extra.clone(), extra],
            declared,
            "four ports, then the end"
        );

        let core = Core::load(&looping_rom(), "ports.nes", Options::default());
        let Ok(mut core) = core else {
            unreachable!("the test image loads: {:?}", core.err());
        };
        plug_devices(&mut core);
        GAME.with(|game| *game.borrow_mut() = Some(Box::new(core)));
        let ports = || with_game(|core| core.port_types());
        assert_eq!(
            Some([Controller, Controller]),
            ports(),
            "Auto, unknown game"
        );

        retro_set_controller_port_device(1, crate::ports::DEVICE_ZAPPER);
        assert_eq!(Some([Controller, Zapper]), ports());
        retro_set_controller_port_device(7, crate::ports::DEVICE_ZAPPER);
        assert_eq!(Some([Controller, Zapper]), ports(), "no eighth port");

        let frontend = frontend();
        let read = |gun: crate::ports::Gun| {
            // The lone Zapper of port 2 reads player one's light gun (RetroArch's first mouse).
            GUNS.lock().unwrap_or_else(PoisonError::into_inner)[0] = gun;
            let mut word = 0x00FF_u16;
            let aim = with_game(|core| {
                aim_zappers(&frontend, core, &mut word);
                core.zapper_aim(1)
            });
            (word, aim.flatten())
        };
        let gun = crate::ports::Gun {
            x: 0x7fff,
            y: -0x7fff,
            ..crate::ports::Gun::default()
        };
        // Port 1's pad bits stay; port 2's byte is the Zapper's trigger.
        assert_eq!((0x10FF, Some((255, 0))), read(gun));
        assert_eq!(
            (0x00FF, Some((255, 0))),
            read(crate::ports::Gun {
                trigger: true,
                ..gun
            })
        );
        assert_eq!(
            (0x00FF, None),
            read(crate::ports::Gun {
                reload: true,
                ..gun
            }),
            "a shot off the screen"
        );
        assert_eq!(
            (0x10FF, None),
            read(crate::ports::Gun {
                offscreen: true,
                ..gun
            })
        );

        retro_set_controller_port_device(0, crate::ports::DEVICE_NONE);
        assert_eq!(Some([Empty, Zapper]), ports());
        retro_set_controller_port_device(0, crate::ports::DEVICE_NES_PAD);
        retro_set_controller_port_device(1, crate::ports::DEVICE_AUTO);
        assert_eq!(Some([Controller, Controller]), ports());

        retro_set_controller_port_device(0, crate::ports::DEVICE_AUTO);
        GAME.with(|game| *game.borrow_mut() = None);
        set_frontend(|frontend| {
            frontend.environment = None;
            frontend.input_state = None;
        });
    }
}
