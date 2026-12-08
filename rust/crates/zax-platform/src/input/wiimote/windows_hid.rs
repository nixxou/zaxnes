//! The Windows HID path to a Wii Remote (lot WIIMOTE, W2): a remote paired in Windows' Bluetooth
//! settings is a HID device; the program finds it through `RawInput`'s device list, reads its
//! input reports without blocking (one overlapped read kept pending, drained each frame) and
//! writes its output reports, as Dolphin's `WiimoteReal/IOWin.cpp` does: `WriteFile`, and
//! `HidD_SetOutputReport` when the stack refuses it.
//!
//! The Win32 calls are `unsafe` by nature (an operating system interface): each one is wrapped
//! here with what makes it sound, and nothing else in the module is.
//!
//! On Linux the same path is the kernel's `hidraw` (the `linux` module below, safe code only):
//! a remote paired by the system (`BlueZ`) is `/dev/hidrawN`, found through
//! `/sys/class/hidraw`, read without blocking and written report by report. The user needs
//! the right to open that device (a udev rule, `docs/progress/WIIMOTE.md`).

/// A Wii Remote Windows knows: its HID device path and its product id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    /// The device path, to open it.
    pub path: String,
    /// The product id ([`super::PRODUCT_REMOTE`] or [`super::PRODUCT_REMOTE_TR`]).
    pub product: u16,
}

#[cfg(windows)]
pub use imp::{list, HidRemote};

#[cfg(target_os = "linux")]
pub use linux::{list, HidRemote};

#[cfg(not(any(windows, target_os = "linux")))]
pub use stub::{list, HidRemote};

/// The bus, vendor and product of a HID device, from the `HID_ID=bus:vendor:product` line of
/// its `uevent` file in sysfs (hexadecimal, the bus on four digits and the two others on eight).
#[cfg(any(target_os = "linux", test))]
fn hid_id(uevent: &str) -> Option<(u16, u16, u16)> {
    let ids = uevent
        .lines()
        .find_map(|line| line.trim().strip_prefix("HID_ID="))?;
    let mut parts = ids.split(':').map(|part| u32::from_str_radix(part, 16).ok());
    let (bus, vendor, product) = (parts.next()??, parts.next()??, parts.next()??);
    Some((
        u16::try_from(bus).ok()?,
        u16::try_from(vendor).ok()?,
        u16::try_from(product).ok()?,
    ))
}

#[cfg(target_os = "linux")]
mod linux {
    use std::fs::File;
    use std::io::{ErrorKind, Read, Write};
    use std::os::unix::fs::OpenOptionsExt;

    use super::{hid_id, Found};
    use crate::input::wiimote::is_remote;

    /// `O_NONBLOCK` on Linux, for every architecture Zaxnes is built for (x86-64, `AArch64`).
    const NONBLOCK: i32 = 0o4000;
    /// The size of the read buffer: a remote's input reports are 22 bytes.
    const READ_SIZE: usize = 64;
    /// How many failed reads or writes in a row make the remote lost.
    const MAX_FAILURES: u32 = 8;

    /// The Wii Remotes among the kernel's `hidraw` devices.
    #[must_use]
    pub fn list() -> Vec<Found> {
        let Ok(entries) = std::fs::read_dir("/sys/class/hidraw") else {
            return Vec::new();
        };
        let mut found: Vec<Found> = entries
            .flatten()
            .filter_map(|entry| {
                let uevent = std::fs::read_to_string(entry.path().join("device/uevent")).ok()?;
                let (_, vendor, product) = hid_id(&uevent)?;
                is_remote(vendor, product).then(|| Found {
                    path: format!("/dev/{}", entry.file_name().to_string_lossy()),
                    product,
                })
            })
            .collect();
        found.sort_by(|left, right| left.path.cmp(&right.path));
        found
    }

    /// A Wii Remote open through `hidraw`.
    #[derive(Debug)]
    pub struct HidRemote {
        file: File,
        failures: u32,
    }

    impl HidRemote {
        /// Opens the device `path` for reading and writing, without blocking; none when the
        /// user may not (no udev rule) or the remote is gone.
        #[must_use]
        pub fn open(path: &str) -> Option<Self> {
            let file = std::fs::OpenOptions::new()
                .read(true)
                .write(true)
                .custom_flags(NONBLOCK)
                .open(path)
                .ok()?;
            Some(Self { file, failures: 0 })
        }

        /// Adds every input report received since the last call to `reports`.
        pub fn read_reports(&mut self, reports: &mut Vec<Vec<u8>>) {
            let mut buffer = [0_u8; READ_SIZE];
            loop {
                match self.file.read(&mut buffer) {
                    Ok(0) => break,
                    Ok(length) => {
                        self.failures = 0;
                        reports.push(buffer[..length].to_vec());
                    }
                    Err(error) if error.kind() == ErrorKind::WouldBlock => break,
                    Err(error) if error.kind() == ErrorKind::Interrupted => {}
                    Err(_) => {
                        self.failures += 1;
                        break;
                    }
                }
            }
        }

        /// Writes one output report (its id first). Whether the kernel took it whole.
        pub fn write(&mut self, report: &[u8]) -> bool {
            let written = matches!(self.file.write(report), Ok(length) if length == report.len());
            if written {
                self.failures = 0;
            } else {
                self.failures += 1;
            }
            written
        }

        /// Whether the remote stopped answering (switched off, out of range).
        #[must_use]
        pub const fn is_lost(&self) -> bool {
            self.failures >= MAX_FAILURES
        }
    }
}

#[cfg(test)]
mod tests {
    use super::hid_id;

    /// The ids of a Wii Remote as sysfs gives them, and lines that are not ids.
    #[test]
    fn the_hid_id_line_of_sysfs_is_read() {
        let uevent = "DRIVER=wiimote\nHID_ID=0005:0000057E:00000306\nHID_NAME=Nintendo RVL-CNT-01\n";
        assert_eq!(Some((5, 0x057E, 0x0306)), hid_id(uevent));
        assert_eq!(Some((3, 0x046D, 0xC52B)), hid_id("HID_ID=0003:0000046D:0000C52B"));
        assert_eq!(None, hid_id("HID_NAME=Something"));
        assert_eq!(None, hid_id("HID_ID=0005:zz:00000306"));
        assert_eq!(None, hid_id("HID_ID=0005:0000057E"));
    }
}

#[cfg(not(any(windows, target_os = "linux")))]
mod stub {
    use super::Found;

    /// No Wii Remote outside Windows on this path.
    #[must_use]
    pub const fn list() -> Vec<Found> {
        Vec::new()
    }

    /// A remote never opened.
    #[derive(Debug)]
    pub struct HidRemote;

    impl HidRemote {
        /// Never opens.
        #[must_use]
        pub const fn open(_path: &str) -> Option<Self> {
            None
        }

        /// Nothing to read.
        pub const fn read_reports(&mut self, _reports: &mut Vec<Vec<u8>>) {}

        /// Nothing written.
        pub const fn write(&mut self, _report: &[u8]) -> bool {
            false
        }

        /// Always lost.
        #[must_use]
        pub const fn is_lost(&self) -> bool {
            true
        }
    }
}

#[cfg(windows)]
mod imp {
    use super::Found;
    use crate::input::wiimote::is_remote;
    use windows_sys::Win32::Devices::HumanInterfaceDevice::HidD_SetOutputReport;
    use windows_sys::Win32::Foundation::{
        CloseHandle, GetLastError, ERROR_IO_INCOMPLETE, ERROR_IO_PENDING, GENERIC_READ,
        GENERIC_WRITE, HANDLE, INVALID_HANDLE_VALUE,
    };
    use windows_sys::Win32::Storage::FileSystem::{
        CreateFileW, ReadFile, WriteFile, FILE_FLAG_OVERLAPPED, FILE_SHARE_READ, FILE_SHARE_WRITE,
        OPEN_EXISTING,
    };
    use windows_sys::Win32::System::IO::{CancelIoEx, GetOverlappedResult, OVERLAPPED};
    use windows_sys::Win32::UI::Input::{
        GetRawInputDeviceInfoW, GetRawInputDeviceList, RAWINPUTDEVICELIST, RIDI_DEVICEINFO,
        RIDI_DEVICENAME, RID_DEVICE_INFO, RIM_TYPEHID,
    };

    /// The size of the read buffer: a remote's input reports are 22 bytes.
    const READ_SIZE: usize = 64;

    /// How many failed reads or writes in a row make the remote lost.
    const MAX_FAILURES: u32 = 8;

    fn size_of_u32<T>() -> u32 {
        u32::try_from(std::mem::size_of::<T>()).unwrap_or(u32::MAX)
    }

    /// The Wii Remotes in `RawInput`'s HID device list.
    #[must_use]
    pub fn list() -> Vec<Found> {
        let mut count = 0u32;
        let item = size_of_u32::<RAWINPUTDEVICELIST>();
        // SAFETY: a count query (null list).
        unsafe {
            GetRawInputDeviceList(std::ptr::null_mut(), &raw mut count, item);
        }
        let mut entries = vec![
            RAWINPUTDEVICELIST {
                hDevice: std::ptr::null_mut(),
                dwType: 0,
            };
            count as usize
        ];
        // SAFETY: `entries` holds `count` entries of the size given.
        let got = unsafe { GetRawInputDeviceList(entries.as_mut_ptr(), &raw mut count, item) };
        if got == u32::MAX {
            return Vec::new();
        }
        entries.truncate(got as usize);
        entries
            .iter()
            .filter(|entry| entry.dwType == RIM_TYPEHID)
            .filter_map(|entry| {
                let (vendor, product) = hid_ids(entry.hDevice)?;
                if !is_remote(vendor, product) {
                    return None;
                }
                Some(Found {
                    path: device_path(entry.hDevice)?,
                    product,
                })
            })
            .collect()
    }

    /// The vendor and product of a `RawInput` HID device.
    fn hid_ids(device: HANDLE) -> Option<(u16, u16)> {
        // SAFETY: a plain-data struct, all zeros is a valid value.
        let mut info: RID_DEVICE_INFO = unsafe { std::mem::zeroed() };
        info.cbSize = size_of_u32::<RID_DEVICE_INFO>();
        let mut size = info.cbSize;
        // SAFETY: `info` is as large as `size` says, its `cbSize` set as the call requires.
        let got = unsafe {
            GetRawInputDeviceInfoW(
                device,
                RIDI_DEVICEINFO,
                (&raw mut info).cast(),
                &raw mut size,
            )
        };
        if got == u32::MAX || got == 0 || info.dwType != RIM_TYPEHID {
            return None;
        }
        // SAFETY: the device is a HID one, so the union holds its HID part.
        let hid = unsafe { info.Anonymous.hid };
        Some((
            u16::try_from(hid.dwVendorId).ok()?,
            u16::try_from(hid.dwProductId).ok()?,
        ))
    }

    /// The device path of a `RawInput` device handle.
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

    fn open_handle(path: &str, flags: u32) -> Option<HANDLE> {
        let wide: Vec<u16> = path.encode_utf16().chain(std::iter::once(0)).collect();
        // SAFETY: a NUL-terminated path, shared access, no security attributes nor template.
        let handle = unsafe {
            CreateFileW(
                wide.as_ptr(),
                GENERIC_READ | GENERIC_WRITE,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                std::ptr::null(),
                OPEN_EXISTING,
                flags,
                std::ptr::null_mut(),
            )
        };
        (handle != INVALID_HANDLE_VALUE && !handle.is_null()).then_some(handle)
    }

    /// An open Wii Remote: one handle read with one overlapped read always pending, one handle
    /// written synchronously.
    pub struct HidRemote {
        read: HANDLE,
        write: HANDLE,
        /// The pending read's state and buffer: boxed so that they stay where the system writes
        /// them until the read is over.
        overlapped: Box<OVERLAPPED>,
        buffer: Box<[u8; READ_SIZE]>,
        pending: bool,
        failures: u32,
    }

    impl std::fmt::Debug for HidRemote {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.debug_struct("HidRemote")
                .field("pending", &self.pending)
                .field("failures", &self.failures)
                .finish_non_exhaustive()
        }
    }

    impl HidRemote {
        /// Opens the remote at `path`.
        #[must_use]
        pub fn open(path: &str) -> Option<Self> {
            let read = open_handle(path, FILE_FLAG_OVERLAPPED)?;
            let Some(write) = open_handle(path, 0) else {
                // SAFETY: the handle opened just above, closed once.
                unsafe {
                    CloseHandle(read);
                }
                return None;
            };
            Some(Self {
                read,
                write,
                // SAFETY: a plain-data struct, all zeros is the documented starting value.
                overlapped: Box::new(unsafe { std::mem::zeroed() }),
                buffer: Box::new([0; READ_SIZE]),
                pending: false,
                failures: 0,
            })
        }

        /// Whether the remote stopped answering (switched off, out of range).
        #[must_use]
        pub const fn is_lost(&self) -> bool {
            self.failures >= MAX_FAILURES
        }

        /// Appends every input report that arrived since the last call to `reports`, report id
        /// first.
        pub fn read_reports(&mut self, reports: &mut Vec<Vec<u8>>) {
            // The driver keeps the reports that came meanwhile: several reads finish at once.
            for _ in 0..64 {
                if !self.pending && !self.start_read() {
                    return;
                }
                let mut read = 0u32;
                // SAFETY: the read handle and its pending overlapped state; no wait.
                let done = unsafe {
                    GetOverlappedResult(self.read, &raw const *self.overlapped, &raw mut read, 0)
                };
                if done == 0 {
                    // SAFETY: no argument.
                    if unsafe { GetLastError() } != ERROR_IO_INCOMPLETE {
                        self.pending = false;
                        self.failures += 1;
                    }
                    return;
                }
                self.pending = false;
                self.failures = 0;
                self.take(read, reports);
            }
        }

        /// Starts a read (its result, at once or later, comes through `GetOverlappedResult`);
        /// false on an error.
        fn start_read(&mut self) -> bool {
            // SAFETY: a plain-data struct, reset to zeros before each read as required.
            *self.overlapped = unsafe { std::mem::zeroed() };
            // SAFETY: the buffer and the overlapped state are boxed and stay alive and in place
            // until the read is over (`Drop` cancels and waits for it); no byte count is asked,
            // as for any overlapped read.
            let ok = unsafe {
                ReadFile(
                    self.read,
                    self.buffer.as_mut_ptr(),
                    u32::try_from(READ_SIZE).unwrap_or(0),
                    std::ptr::null_mut(),
                    &raw mut *self.overlapped,
                )
            };
            // SAFETY: no argument.
            if ok != 0 || unsafe { GetLastError() } == ERROR_IO_PENDING {
                self.pending = true;
                true
            } else {
                self.failures += 1;
                false
            }
        }

        fn take(&self, read: u32, reports: &mut Vec<Vec<u8>>) {
            let length = (read as usize).min(READ_SIZE);
            if length > 0 {
                reports.push(self.buffer[..length].to_vec());
            }
        }

        /// Writes one output report (report id first); whether the remote took it.
        pub fn write(&mut self, report: &[u8]) -> bool {
            let Ok(length) = u32::try_from(report.len()) else {
                return false;
            };
            let mut written = 0u32;
            // SAFETY: `report` is alive for the call; the handle is synchronous.
            let ok = unsafe {
                WriteFile(
                    self.write,
                    report.as_ptr(),
                    length,
                    &raw mut written,
                    std::ptr::null_mut(),
                )
            };
            if ok != 0 {
                self.failures = 0;
                return true;
            }
            // Some stacks refuse the interrupt channel: the control channel then.
            // SAFETY: `report` is alive for the call.
            let ok = unsafe { HidD_SetOutputReport(self.write, report.as_ptr().cast(), length) };
            if ok {
                self.failures = 0;
            } else {
                self.failures += 1;
            }
            ok
        }
    }

    impl Drop for HidRemote {
        fn drop(&mut self) {
            if self.pending {
                let mut read = 0u32;
                // SAFETY: the pending read is cancelled, then waited for, so the buffer and the
                // overlapped state are no longer used when they are freed.
                unsafe {
                    CancelIoEx(self.read, &raw const *self.overlapped);
                    GetOverlappedResult(self.read, &raw const *self.overlapped, &raw mut read, 1);
                }
            }
            // SAFETY: the two handles opened by `open`, closed once.
            unsafe {
                CloseHandle(self.read);
                CloseHandle(self.write);
            }
        }
    }
}
