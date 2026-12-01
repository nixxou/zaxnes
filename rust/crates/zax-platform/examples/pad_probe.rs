//! Lists what the system says of the pads: every SDL joystick (name, vendor, product, GUID,
//! SDL controller type, path) and every XInput slot with its real ids (`input::xinput_ids`).
//! `cargo run -p zax-platform --features bundled --example pad_probe`

// A diagnostic tool: it may stop on an SDL failure, and XInput is a name of the system.
#![allow(clippy::expect_used, clippy::doc_markdown, clippy::cast_lossless)]

use zax_platform::input::xinput_ids::{self, sub_type_name, VIRTUAL_XBOX_360};

fn text(pointer: *const std::os::raw::c_char) -> String {
    if pointer.is_null() {
        return "-".to_owned();
    }
    // SAFETY: SDL returns NUL-terminated strings it owns.
    unsafe { std::ffi::CStr::from_ptr(pointer) }
        .to_string_lossy()
        .into_owned()
}

fn main() {
    let sdl = sdl2::init().expect("SDL");
    let _joysticks = sdl.joystick().expect("joystick");
    let _controllers = sdl.game_controller().expect("game controller");
    let mut pump = sdl.event_pump().expect("events");
    for _ in 0..30 {
        pump.pump_events();
        std::thread::sleep(std::time::Duration::from_millis(50));
    }

    // SAFETY: plain SDL queries on an initialised joystick subsystem, by device index.
    let count = unsafe { sdl2::sys::SDL_NumJoysticks() };
    println!("SDL {count} joystick(s):");
    let mut physical_non_x360 = false;
    for index in 0..count {
        // SAFETY: as above.
        unsafe {
            let vendor = sdl2::sys::SDL_JoystickGetDeviceVendor(index);
            let product = sdl2::sys::SDL_JoystickGetDeviceProduct(index);
            let version = sdl2::sys::SDL_JoystickGetDeviceProductVersion(index);
            let guid = sdl2::sys::SDL_JoystickGetDeviceGUID(index);
            let mut guid_text = [0 as std::os::raw::c_char; 64];
            sdl2::sys::SDL_JoystickGetGUIDString(guid, guid_text.as_mut_ptr(), 64);
            let mapped = sdl2::sys::SDL_IsGameController(index) == sdl2::sys::SDL_bool::SDL_TRUE;
            let kind = sdl2::sys::SDL_GameControllerTypeForIndex(index) as i32;
            if (vendor, product) != VIRTUAL_XBOX_360 && vendor != 0 {
                physical_non_x360 = true;
            }
            println!(
                "  #{index} {:?} VID=0x{vendor:04X} PID=0x{product:04X} REV=0x{version:04X} mapped={mapped} sdl_type={kind}",
                text(sdl2::sys::SDL_JoystickNameForIndex(index)),
            );
            println!(
                "      guid={} path={}",
                text(guid_text.as_ptr()),
                text(sdl2::sys::SDL_JoystickPathForIndex(index)),
            );
        }
    }

    let (slots, support) = xinput_ids::slots();
    println!(
        "XInput (XInputGetCapabilitiesEx: {support:?}), {} slot(s):",
        slots.len()
    );
    for slot in &slots {
        let ids = slot.ids.map_or_else(
            || "VID/PID/REV unknown".to_owned(),
            |ids| {
                format!(
                    "VID=0x{:04X} PID=0x{:04X} REV=0x{:04X}",
                    ids.vendor, ids.product, ids.revision
                )
            },
        );
        let flag = if slot.probably_virtual(physical_non_x360) {
            "  <- probably virtual"
        } else {
            ""
        };
        println!(
            "  slot {} {} (sub-type 0x{:02X}, flags 0x{:04X}) {ids}{flag}",
            slot.slot + 1,
            sub_type_name(slot.sub_type),
            slot.sub_type,
            slot.flags,
        );
    }
}
