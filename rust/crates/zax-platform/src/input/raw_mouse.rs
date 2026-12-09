//! Lot LIGHTGUN (owner request, 2026-11-29): every mouse and light gun of the system read on its
//! own, through Windows RawInput, so that one device can aim the Zapper while another mouse
//! drives the interface, and two guns can be told apart.
//!
//! Light guns (Sinden, GUN4IR, AimTrak, Blamcon, Fusion…) present themselves as mice, most of
//! them in absolute mode: their position is a point of the screen. An ordinary mouse moves by
//! steps. Both are kept per device: the last absolute position in screen pixels, the steps
//! since they were last taken, and the buttons held.
//!
//! The devices are read on a thread of their own, by a message-only window registered for the
//! mice with `RIDEV_INPUTSINK` (input arrives whether or not the program has the focus, as a gun
//! needs). Nothing of this runs until [`RawMice::start`] is called: the program asks for it
//! only when a Zapper aims with a RawInput device. On other systems [`RawMice::start`] gives a
//! reader with no device.
//!
//! The Win32 calls are `unsafe` by nature (an operating system interface, not a performance
//! choice); they stay in this file, each with its reason.

// The Win32 names (RawInput, `WM_INPUT`, GUN4IR…) are prose here, not code.
#![allow(clippy::doc_markdown)]

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

/// One mouse or gun the system knows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawMouseInfo {
    /// What tells it apart for good: its device path.
    pub id: String,
    /// What it calls itself (the HID product string), or its vendor and product numbers.
    pub name: String,
}

/// What one device did since its state was last taken.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct RawMouseState {
    /// The last absolute position it reported, in screen pixels (a light gun); none for a
    /// device that only moves by steps.
    pub absolute: Option<[f32; 2]>,
    /// The screen that position is a point of (left, top, width, height in pixels): the
    /// primary screen, or the whole desktop for a device that reports on it.
    pub screen: Option<[f32; 4]>,
    /// The steps it moved since the state was last taken, in mouse counts.
    pub moved: [f32; 2],
    /// The buttons held: bit 0 left, 1 right, 2 middle, 3 and 4 the side buttons.
    pub buttons: u8,
}

/// The left button: the trigger of a gun.
pub const BUTTON_LEFT: u8 = 1;
/// The right button: the shot off the screen (reload) of most guns.
pub const BUTTON_RIGHT: u8 = 1 << 1;
/// The middle button.
pub const BUTTON_MIDDLE: u8 = 1 << 2;

#[derive(Debug, Default)]
struct Shared {
    /// Per device handle: its path and its state.
    states: HashMap<isize, (String, RawMouseState)>,
    devices: Vec<RawMouseInfo>,
    error: Option<String>,
}

/// The mice and guns of the system, read in the background.
#[derive(Debug, Clone, Default)]
pub struct RawMice {
    shared: Arc<Mutex<Shared>>,
    running: bool,
}

impl RawMice {
    /// Starts reading every mouse and gun of the system on a thread of its own.
    #[must_use]
    pub fn start() -> Self {
        let shared = Arc::new(Mutex::new(Shared::default()));
        #[cfg(windows)]
        let running = windows::start(Arc::clone(&shared));
        #[cfg(not(windows))]
        let running = false;
        Self { shared, running }
    }

    fn shared(&self) -> std::sync::MutexGuard<'_, Shared> {
        self.shared.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Whether the devices are being read (Windows, and the reading could start).
    #[must_use]
    pub const fn running(&self) -> bool {
        self.running
    }

    /// Why the reading stopped, if it did.
    #[must_use]
    pub fn error(&self) -> Option<String> {
        self.shared().error.clone()
    }

    /// The mice and guns connected now.
    #[must_use]
    pub fn devices(&self) -> Vec<RawMouseInfo> {
        self.shared().devices.clone()
    }

    /// The buttons the device `id` holds now (bit 0 left, 1 right, 2 middle), nothing taken
    /// from its steps: what a test of the device shows. None while it has not reported anything.
    #[must_use]
    pub fn buttons(&self, id: &str) -> Option<u8> {
        self.shared()
            .states
            .values()
            .find(|(path, _)| path == id)
            .map(|(_, state)| state.buttons)
    }

    /// Whether the device `id` reported a point of the screen (a light gun) rather than steps
    /// only (a mouse), nothing taken from its steps; none while it has not reported anything.
    #[must_use]
    pub fn reports_point(&self, id: &str) -> Option<bool> {
        self.shared()
            .states
            .values()
            .find(|(path, _)| path == id)
            .map(|(_, state)| state.absolute.is_some())
    }

    /// The state of the device `id` (all of them together when `id` is empty), its steps
    /// emptied: none while it has not reported anything.
    #[must_use]
    pub fn take(&self, id: &str) -> Option<RawMouseState> {
        let mut shared = self.shared();
        let mut result: Option<RawMouseState> = None;
        for (path, state) in shared.states.values_mut() {
            if !id.is_empty() && path != id {
                continue;
            }
            let taken = *state;
            state.moved = [0.0, 0.0];
            let merged = result.get_or_insert_with(RawMouseState::default);
            if taken.absolute.is_some() {
                merged.absolute = taken.absolute;
                merged.screen = taken.screen;
            }
            merged.moved[0] += taken.moved[0];
            merged.moved[1] += taken.moved[1];
            merged.buttons |= taken.buttons;
        }
        result
    }
}

/// The new button state from the previous one and a report's button transitions
/// (`usButtonFlags`): each button has a down bit and the up bit after it.
#[must_use]
pub fn apply_button_flags(buttons: u8, flags: u16) -> u8 {
    let mut buttons = buttons;
    for button in 0..5u8 {
        let down = 1u16 << (2 * button);
        let up = down << 1;
        if flags & down != 0 {
            buttons |= 1 << button;
        }
        if flags & up != 0 {
            buttons &= !(1 << button);
        }
    }
    buttons
}

/// The vendor and product of a HID device path (`…VID_046D&PID_C52B…`), for a name when the
/// device gives none.
#[must_use]
pub fn vendor_product(path: &str) -> Option<String> {
    let upper = path.to_ascii_uppercase();
    let at = |key: &str| {
        let start = upper.find(key)? + key.len();
        upper.get(start..start + 4).map(str::to_owned)
    };
    Some(format!("VID {} PID {}", at("VID_")?, at("PID_")?))
}

#[cfg(windows)]
mod windows {
    use std::sync::{Arc, Mutex, PoisonError};

    use windows_sys::Win32::Devices::HumanInterfaceDevice::HidD_GetProductString;
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, HWND, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::Storage::FileSystem::{
        CreateFileW, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
    };
    use windows_sys::Win32::UI::Input::{
        GetRawInputData, GetRawInputDeviceInfoW, GetRawInputDeviceList, RegisterRawInputDevices,
        HRAWINPUT, MOUSE_MOVE_ABSOLUTE, MOUSE_VIRTUAL_DESKTOP, RAWINPUT, RAWINPUTDEVICE,
        RAWINPUTDEVICELIST, RAWINPUTHEADER, RIDEV_DEVNOTIFY, RIDEV_INPUTSINK, RIDI_DEVICENAME,
        RID_INPUT, RIM_TYPEMOUSE,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DispatchMessageW, GetMessageW, GetSystemMetrics, HWND_MESSAGE, MSG,
        SM_CXSCREEN, SM_CXVIRTUALSCREEN, SM_CYSCREEN, SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN,
        SM_YVIRTUALSCREEN, WM_INPUT, WM_INPUT_DEVICE_CHANGE,
    };

    use super::{RawMouseInfo, RawMouseState, Shared};

    /// The "STATIC" window class, which needs no registration: the window only receives
    /// messages, read by the loop below, never drawn.
    const STATIC_CLASS: [u16; 7] = [
        b'S' as u16,
        b'T' as u16,
        b'A' as u16,
        b'T' as u16,
        b'I' as u16,
        b'C' as u16,
        0,
    ];
    /// The HID usage of a mouse (generic desktop page 1, usage 2).
    const USAGE_PAGE_GENERIC: u16 = 1;
    const USAGE_MOUSE: u16 = 2;

    fn lock(shared: &Mutex<Shared>) -> std::sync::MutexGuard<'_, Shared> {
        shared.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Starts the reading thread; whether it could.
    pub(super) fn start(shared: Arc<Mutex<Shared>>) -> bool {
        std::thread::Builder::new()
            .name("zaxnes-raw-mice".to_owned())
            .spawn(move || {
                if let Err(error) = run(&shared) {
                    lock(&shared).error = Some(error);
                }
            })
            .is_ok()
    }

    fn run(shared: &Mutex<Shared>) -> Result<(), String> {
        // SAFETY: a message-only child of HWND_MESSAGE of the predefined STATIC class; the
        // class name is a NUL-terminated UTF-16 constant and every other pointer is null.
        let window: HWND = unsafe {
            CreateWindowExW(
                0,
                STATIC_CLASS.as_ptr(),
                std::ptr::null(),
                0,
                0,
                0,
                0,
                0,
                HWND_MESSAGE,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null(),
            )
        };
        if window.is_null() {
            return Err("RawInput: the message window could not be made".to_owned());
        }
        let device = RAWINPUTDEVICE {
            usUsagePage: USAGE_PAGE_GENERIC,
            usUsage: USAGE_MOUSE,
            dwFlags: RIDEV_INPUTSINK | RIDEV_DEVNOTIFY,
            hwndTarget: window,
        };
        // SAFETY: one RAWINPUTDEVICE, read during the call; its size is the struct's.
        let registered = unsafe {
            RegisterRawInputDevices(&raw const device, 1, size_of_u32::<RAWINPUTDEVICE>())
        };
        if registered == 0 {
            return Err("RawInput: the mice could not be registered".to_owned());
        }
        refresh_devices(shared);
        let mut message = MSG::default();
        let mut buffer: Vec<u8> = Vec::new();
        loop {
            // SAFETY: `message` is a valid MSG this thread owns; null window: any message of
            // this thread's queue.
            let got = unsafe { GetMessageW(&raw mut message, std::ptr::null_mut(), 0, 0) };
            if got <= 0 {
                return Ok(());
            }
            match message.message {
                WM_INPUT => read_input(shared, message.lParam as HRAWINPUT, &mut buffer),
                WM_INPUT_DEVICE_CHANGE => refresh_devices(shared),
                _ => {}
            }
            // SAFETY: the message GetMessageW just filled.
            unsafe {
                DispatchMessageW(&raw const message);
            }
        }
    }

    #[allow(clippy::cast_possible_truncation)] // the sizes of a few Win32 structures
    const fn size_of_u32<T>() -> u32 {
        std::mem::size_of::<T>() as u32
    }

    /// Reads one WM_INPUT report into the device's state.
    fn read_input(shared: &Mutex<Shared>, handle: HRAWINPUT, buffer: &mut Vec<u8>) {
        let header = size_of_u32::<RAWINPUTHEADER>();
        let mut size = 0u32;
        // SAFETY: a size query (null data); `size` is written.
        unsafe {
            GetRawInputData(
                handle,
                RID_INPUT,
                std::ptr::null_mut(),
                &raw mut size,
                header,
            );
        }
        let wanted = (size as usize).max(std::mem::size_of::<RAWINPUT>());
        if buffer.len() < wanted {
            buffer.resize(wanted, 0);
        }
        // SAFETY: `buffer` holds at least `size` bytes, as the query asked.
        let read = unsafe {
            GetRawInputData(
                handle,
                RID_INPUT,
                buffer.as_mut_ptr().cast(),
                &raw mut size,
                header,
            )
        };
        if read == u32::MAX || (read as usize) < std::mem::size_of::<RAWINPUTHEADER>() {
            return;
        }
        // SAFETY: the buffer holds a RAWINPUT the call wrote (at least its size, as the buffer
        // was made); an unaligned read copies it out.
        let input: RAWINPUT = unsafe { std::ptr::read_unaligned(buffer.as_ptr().cast()) };
        if input.header.dwType != RIM_TYPEMOUSE || input.header.hDevice.is_null() {
            return;
        }
        // SAFETY: a mouse report: the union holds the mouse variant.
        let mouse = unsafe { input.data.mouse };
        // SAFETY: the button flags are the low half of the union, always written.
        let flags = unsafe { mouse.Anonymous.Anonymous.usButtonFlags };
        let key = input.header.hDevice as isize;
        let mut shared = lock(shared);
        let (_, state) = shared.states.entry(key).or_insert_with(|| {
            (
                device_path(input.header.hDevice).unwrap_or_default(),
                RawMouseState::default(),
            )
        });
        #[allow(clippy::cast_precision_loss)] // screen sizes and mouse counts
        if mouse.usFlags & MOUSE_MOVE_ABSOLUTE != 0 {
            let (left, top, width, height) = if mouse.usFlags & MOUSE_VIRTUAL_DESKTOP != 0 {
                // SAFETY: GetSystemMetrics takes no pointer.
                unsafe {
                    (
                        GetSystemMetrics(SM_XVIRTUALSCREEN),
                        GetSystemMetrics(SM_YVIRTUALSCREEN),
                        GetSystemMetrics(SM_CXVIRTUALSCREEN),
                        GetSystemMetrics(SM_CYVIRTUALSCREEN),
                    )
                }
            } else {
                // SAFETY: as above.
                unsafe {
                    (
                        0,
                        0,
                        GetSystemMetrics(SM_CXSCREEN),
                        GetSystemMetrics(SM_CYSCREEN),
                    )
                }
            };
            let x = left as f32 + mouse.lLastX as f32 / 65535.0 * width as f32;
            let y = top as f32 + mouse.lLastY as f32 / 65535.0 * height as f32;
            state.absolute = Some([x, y]);
            state.screen = Some([left as f32, top as f32, width as f32, height as f32]);
        } else {
            state.moved[0] += mouse.lLastX as f32;
            state.moved[1] += mouse.lLastY as f32;
        }
        state.buttons = super::apply_button_flags(state.buttons, flags);
    }

    /// Lists the mice again (a device came or went).
    fn refresh_devices(shared: &Mutex<Shared>) {
        let mut count = 0u32;
        let item = size_of_u32::<RAWINPUTDEVICELIST>();
        // SAFETY: a count query (null list).
        unsafe {
            GetRawInputDeviceList(std::ptr::null_mut(), &raw mut count, item);
        }
        let mut list = vec![RAWINPUTDEVICELIST::default(); count as usize];
        // SAFETY: `list` holds `count` entries.
        let got = unsafe { GetRawInputDeviceList(list.as_mut_ptr(), &raw mut count, item) };
        if got == u32::MAX {
            return;
        }
        list.truncate(got as usize);
        let devices: Vec<RawMouseInfo> = list
            .iter()
            .filter(|entry| entry.dwType == RIM_TYPEMOUSE)
            .filter_map(|entry| {
                let id = device_path(entry.hDevice)?;
                let name = product_name(&id)
                    .or_else(|| super::vendor_product(&id))
                    .unwrap_or_else(|| id.clone());
                Some(RawMouseInfo { id, name })
            })
            .collect();
        lock(shared).devices = devices;
    }

    /// The device path of a RawInput device handle.
    fn device_path(device: HANDLE) -> Option<String> {
        let mut length = 0u32;
        // SAFETY: a length query (null data), in characters.
        unsafe {
            GetRawInputDeviceInfoW(
                device,
                RIDI_DEVICENAME,
                std::ptr::null_mut(),
                &raw mut length,
            );
        }
        if length == 0 {
            return None;
        }
        let mut name = vec![0u16; length as usize + 1];
        // SAFETY: `name` holds `length` characters and one more.
        let got = unsafe {
            GetRawInputDeviceInfoW(
                device,
                RIDI_DEVICENAME,
                name.as_mut_ptr().cast(),
                &raw mut length,
            )
        };
        if got == u32::MAX || got == 0 {
            return None;
        }
        let end = name.iter().position(|&c| c == 0).unwrap_or(name.len());
        Some(String::from_utf16_lossy(&name[..end]))
    }

    /// The HID product string of the device at `path`, when it gives one.
    fn product_name(path: &str) -> Option<String> {
        let wide: Vec<u16> = path.encode_utf16().chain(std::iter::once(0)).collect();
        // SAFETY: a NUL-terminated path; no access asked (enough for the product string),
        // shared, no security attributes nor template.
        let file = unsafe {
            CreateFileW(
                wide.as_ptr(),
                0,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                std::ptr::null(),
                OPEN_EXISTING,
                0,
                std::ptr::null_mut(),
            )
        };
        if file == INVALID_HANDLE_VALUE || file.is_null() {
            return None;
        }
        let mut text = [0u16; 128];
        // SAFETY: `text` holds its length in bytes; the handle was just opened.
        let got = unsafe {
            HidD_GetProductString(file, text.as_mut_ptr().cast(), size_of_u32::<[u16; 128]>())
        };
        // SAFETY: the handle opened above, closed once.
        unsafe {
            CloseHandle(file);
        }
        if !got {
            return None;
        }
        let end = text.iter().position(|&c| c == 0).unwrap_or(text.len());
        let name = String::from_utf16_lossy(&text[..end]).trim().to_owned();
        (!name.is_empty()).then_some(name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn button_transitions_set_and_clear_their_bit() {
        // Left down, then right down, then left up.
        let held = apply_button_flags(0, 0x0001);
        assert_eq!(BUTTON_LEFT, held);
        let held = apply_button_flags(held, 0x0004);
        assert_eq!(BUTTON_LEFT | BUTTON_RIGHT, held);
        let held = apply_button_flags(held, 0x0002);
        assert_eq!(BUTTON_RIGHT, held);
        // The middle button's pair.
        assert_eq!(BUTTON_MIDDLE, apply_button_flags(0, 0x0010));
    }

    #[test]
    fn a_device_path_gives_its_vendor_and_product() {
        assert_eq!(
            Some("VID 046D PID C52B".to_owned()),
            vendor_product(r"\\?\HID#VID_046D&PID_C52B&MI_01&Col01#8&1d0e1a4e&0&0000#{378de44c}")
        );
        assert_eq!(None, vendor_product(r"\\?\Root#RDP_MOU#0000#{378de44c}"));
    }

    #[test]
    fn nothing_is_taken_from_a_reader_that_never_started() {
        let mice = RawMice::default();
        assert_eq!(None, mice.take(""));
        assert_eq!(0, mice.devices().len());
    }
}
